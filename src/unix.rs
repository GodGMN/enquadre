//! macOS and Linux shell. Same shape as Windows (`win.rs`): a light tray process with the
//! hotkey that owns no GPUI, and GPUI processes started on demand.
//!
//! - Tray: `tray-icon` on macOS (menu bar), `ksni` on Linux (StatusNotifierItem over D-Bus,
//!   which avoids GTK). Hotkey: `global-hotkey` (Carbon on macOS, X11 grabs on Linux; Wayland
//!   has no global hotkeys, so there the tray menu or a desktop shortcut running
//!   `Enquadre --capture` starts a capture). Capture: `xcap`. Clipboard: `arboard`, held by
//!   the tray, because on Linux copied data lives only as long as the process that copied it.
//! - `--select`: the capture screen (`select_ui`), fed a `Selection` on stdin. Edit turns it
//!   into the editor in the same process.
//! - `--editor` / `<image>` / `--open`: the editor on a handoff, a file, or a file chosen in a
//!   dialog. `--settings` / `--welcome`: the settings and first-launch windows, which save
//!   shortcuts to the settings file; the tray releases its shortcuts while they are open.
//! Children report copies, regions and saves on a dedicated report pipe (`protocol::Report`)
//! when a tray or standalone `--capture` coordinator started them (`ENQUADRE_REPORT_FD`);
//! stdout stays untouched so library output cannot corrupt reports, and a standalone editor uses
//! GPUI's clipboard directly.

use crate::{
    editor_ui,
    protocol::{Handoff, Rect, Report, Selection},
    render::{self, Format},
    select_ui, settings,
};
use global_hotkey::{GlobalHotKeyManager, hotkey::HotKey};
use gpui::{AppContext, Bounds, Point, WindowBounds, WindowOptions, point, px, size};
use image::RgbaImage;
use std::{
    collections::HashMap,
    ffi::c_int,
    fs::{File, OpenOptions, TryLockError},
    io::PipeReader,
    os::fd::{AsRawFd, FromRawFd, RawFd},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    rc::Rc,
    sync::{Mutex, OnceLock},
};

pub enum Launch {
    Tray,
    /// `--capture`, or with `--copy` / `--save` for the quick shortcuts (Wayland binds these in
    /// the desktop's keyboard settings).
    Capture(settings::Trigger),
    Save,
    Select,
    Editor,
    Open,
    File(PathBuf),
}

/// The shortcut when none is saved. Delete (the Windows default) can't work here: macOS has
/// no Delete key and Linux desktops use it everywhere. These avoid the system screenshot keys
/// (Cmd+Shift+3/4/5/6 on macOS, Print on most Linux desktops).
pub const DEFAULT_HOTKEY: &str = if cfg!(target_os = "macos") {
    "super+shift+Digit1"
} else {
    "super+shift+KeyS"
};

pub fn run(launch: Launch) {
    init_report_writer();
    match launch {
        Launch::Tray => tray::run(),
        // For desktops without global hotkeys (Wayland): bind a shortcut to `Enquadre
        // --capture`. This process owns the clipboard like the tray would, so it waits for the
        // capture screen and then for the copy to be replaced before exiting.
        #[cfg(target_os = "linux")]
        Launch::Capture(trigger) if crate::wayland::is_session() => {
            // When started by the tray, the tray already holds the capture lock.
            let _guard = if reports_to_tray() {
                None
            } else {
                let Some(guard) = begin_capture() else {
                    return;
                };
                Some(guard)
            };
            let saved = settings::load();
            let delay = std::env::var("ENQUADRE_CAPTURE_DELAY").ok().and_then(|delay| delay.parse().ok());
            wait_delay(delay.unwrap_or(saved.delay));
            if let Err(error) = crate::wayland::run(saved.quick_actions(trigger)) {
                eprintln!("Capture failed: {error}");
            }
        }
        Launch::Capture(trigger) => {
            let Some(guard) = begin_capture() else {
                return;
            };
            wait_delay(settings::load().delay);
            if let Some((child, reports, monitor)) = capture(trigger, cursor()) {
                let _ = track_capture(guard, child, reports, Some(monitor)).join();
            }
            hold_clipboard();
        }
        Launch::Select => run_select(),
        Launch::Save => run_save(),
        Launch::Editor => {
            let (sender, receiver) = async_channel::bounded(1);
            std::thread::spawn(move || {
                if let Some(handoff) = Handoff::read(&mut std::io::stdin().lock()) {
                    let _ = sender.send_blocking(handoff);
                }
            });
            run_editor(receiver, false);
        }
        Launch::Open => run_editor(async_channel::bounded(1).1, true),
        Launch::File(path) => match image::open(&path) {
            Ok(image) => {
                let (sender, receiver) = async_channel::bounded(1);
                let _ = sender.try_send(Handoff {
                    image: image.to_rgba8(),
                    name: crate::protocol::file_name(&path),
                    anchor: cursor(),
                    previous: 0,
                });
                run_editor(receiver, false);
            }
            Err(error) => eprintln!("Could not open {}: {error}", path.display()),
        },
    }
}

// ---- shared state -------------------------------------------------------------------------------

struct State {
    /// `None` where global hotkeys don't exist (Wayland).
    hotkeys: Option<GlobalHotKeyManager>,
    hotkey: Option<HotKey>,
    /// The quick-copy and quick-save shortcuts, when they have keys of their own.
    copy_hotkey: Option<HotKey>,
    save_hotkey: Option<HotKey>,
    /// Children that edit shortcut settings. Only the last exit restores registration.
    shortcut_editors: usize,
    /// This process is the tray, which owns the global shortcuts. A standalone `--capture`
    /// listens to its children too, but must not register shortcuts.
    tray: bool,
    clipboard: Option<arboard::Clipboard>,
    /// The last thing this process copied, for `hold_clipboard`.
    held: Option<Clip>,
    /// Reserved throughout the delay, screenshot, and selection.
    capturing: CaptureSlot,
    /// Last region per monitor (by name), for R.
    last: HashMap<String, Rect>,
    /// Newer release found by the background or manual update check.
    available_update: Option<crate::update::Release>,
    /// True while a manual update check is in flight.
    checking_updates: bool,
}

/// Dedicated report pipe fd inherited by children that report back to a coordinator.
const REPORT_FD_ENV: &str = "ENQUADRE_REPORT_FD";
const F_GETFD: c_int = 1;
const F_SETFD: c_int = 2;
const FD_CLOEXEC: c_int = 1;

unsafe extern "C" {
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
}

fn set_cloexec(fd: RawFd) -> std::io::Result<()> {
    if unsafe { fcntl(fd, F_SETFD, FD_CLOEXEC) } == -1 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn clear_cloexec(fd: RawFd) -> std::io::Result<()> {
    if unsafe { fcntl(fd, F_SETFD, 0) } == -1 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Passes `fd` across `exec` for one child process; the parent keeps `FD_CLOEXEC` set.
unsafe fn inherit_report_fd(command: &mut Command, fd: RawFd) {
    command.env(REPORT_FD_ENV, fd.to_string());
    unsafe {
        command.pre_exec(move || clear_cloexec(fd));
    }
}

static REPORT_WRITER: OnceLock<Mutex<File>> = OnceLock::new();

/// Adopts the inherited report pipe at startup and marks it `FD_CLOEXEC` so helper commands
/// (`notify-send`, `osascript`, `date`, after-capture shells) never inherit or corrupt it.
fn init_report_writer() {
    let Some(raw) = std::env::var_os(REPORT_FD_ENV) else {
        return;
    };
    // Called once at the single-threaded entry of `unix::run`.
    unsafe { std::env::remove_var(REPORT_FD_ENV) };
    let Ok(fd) = raw.to_string_lossy().parse::<RawFd>() else {
        return;
    };
    if fd < 3 || unsafe { fcntl(fd, F_GETFD) } == -1 {
        return;
    }
    if set_cloexec(fd).is_ok() {
        let _ = REPORT_WRITER.set(Mutex::new(unsafe { File::from_raw_fd(fd) }));
    }
}

enum Capture {
    Starting { lock: Option<File> },
    Selecting { id: u32, _lock: Option<File> },
}

enum LockOutcome {
    Acquired(File),
    Busy,
    Unavailable,
}

fn try_lock_capture(path: &Path) -> LockOutcome {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(file) = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path) else {
        return LockOutcome::Unavailable;
    };
    match file.try_lock() {
        Ok(()) => LockOutcome::Acquired(file),
        Err(TryLockError::WouldBlock) => LockOutcome::Busy,
        Err(TryLockError::Error(_)) => LockOutcome::Unavailable,
    }
}

/// Guards the capture phase (delay, screenshot, selection) both in-process and across processes
/// via `capture.lock`. Released as soon as the capture screen closes so open editors never block
/// the next capture.
#[derive(Default)]
struct CaptureSlot {
    phase: Option<Capture>,
}

impl CaptureSlot {
    fn begin(&mut self, lock_path: Option<&Path>) -> bool {
        if self.phase.is_some() {
            return false;
        }
        let lock = match lock_path.map(try_lock_capture) {
            Some(LockOutcome::Acquired(file)) => Some(file),
            Some(LockOutcome::Busy) => return false,
            Some(LockOutcome::Unavailable) | None => None,
        };
        self.phase = Some(Capture::Starting { lock });
        true
    }

    fn attach(&mut self, id: u32) {
        let lock = match self.phase.take() {
            Some(Capture::Starting { lock }) => lock,
            other => {
                self.phase = other;
                return;
            }
        };
        self.phase = Some(Capture::Selecting { id, _lock: lock });
    }

    fn abort_starting(&mut self) {
        if matches!(self.phase, Some(Capture::Starting { .. })) {
            self.phase = None;
        }
    }

    fn finish_selection(&mut self, id: u32) -> bool {
        if matches!(self.phase, Some(Capture::Selecting { id: active, .. }) if active == id) {
            self.phase = None;
            true
        } else {
            false
        }
    }

    fn finish_standalone(&mut self) -> bool {
        if matches!(self.phase, Some(Capture::Starting { .. })) {
            self.phase = None;
            true
        } else {
            false
        }
    }
}

/// Releases `Capture::Starting` (and its `capture.lock`) if startup exits early or panics before
/// `track_capture` attaches a child.
struct StartingGuard {
    armed: bool,
}

impl StartingGuard {
    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for StartingGuard {
    fn drop(&mut self) {
        if self.armed {
            state().lock().unwrap().capturing.abort_starting();
        }
    }
}

fn capture_lock_path() -> PathBuf {
    settings::file().with_file_name("capture.lock")
}

fn begin_capture_at(lock_path: Option<&Path>) -> Option<StartingGuard> {
    // Release the state lock before constructing `StartingGuard` (and never construct a guard on
    // failure, because its `Drop` locks `state()` again).
    let acquired = state().lock().unwrap().capturing.begin(lock_path);
    acquired.then(|| StartingGuard { armed: true })
}

fn begin_capture() -> Option<StartingGuard> {
    let path = capture_lock_path();
    begin_capture_at(Some(&path))
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State {
            hotkeys: None,
            hotkey: None,
            copy_hotkey: None,
            save_hotkey: None,
            shortcut_editors: 0,
            tray: false,
            clipboard: arboard::Clipboard::new().ok(),
            held: None,
            capturing: CaptureSlot::default(),
            last: HashMap::new(),
            available_update: None,
            checking_updates: false,
        })
    })
}

/// Whether this process was started by a tray or `--capture` coordinator that reads its reports.
pub(crate) fn reports_to_tray() -> bool {
    REPORT_WRITER.get().is_some()
}

pub(crate) fn report(message: Report) {
    let _ = send_report(message);
}

fn send_report(message: Report) -> std::io::Result<()> {
    let Some(writer) = REPORT_WRITER.get() else {
        return Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "no report pipe"));
    };
    message.write(&mut *writer.lock().unwrap())
}

/// Registers `accelerator` as the capture shortcut, replacing the current one.
fn set_hotkey(accelerator: &str) -> Result<(), String> {
    register_main(&mut state().lock().unwrap(), accelerator)
}

fn register_main(state: &mut State, accelerator: &str) -> Result<(), String> {
    let hotkey: HotKey = accelerator.parse().map_err(|e| format!("{e}"))?;
    let manager = state.hotkeys.as_ref().ok_or("no global hotkeys in this session")?;
    if let Some(old) = state.hotkey.take() {
        let _ = manager.unregister(old);
    }
    manager.register(hotkey).map_err(|e| format!("{e}"))?;
    state.hotkey = Some(hotkey);
    Ok(())
}

pub fn hotkey_id() -> Option<u32> {
    state().lock().unwrap().hotkey.map(|h| h.id())
}

// ---- capture ------------------------------------------------------------------------------------

/// The pointer in screen coordinates (points on macOS, pixels on Linux).
pub(crate) fn cursor() -> (i32, i32) {
    platform::cursor().unwrap_or((0, 0))
}

/// Waits out the capture delay: a countdown by the pointer (`--countdown`) on X11 and macOS, a
/// plain wait on Wayland, where apps can't put a window by the pointer.
fn wait_delay(seconds: u8) {
    if seconds == 0 {
        return;
    }
    #[cfg(target_os = "linux")]
    if crate::wayland::is_session() {
        return std::thread::sleep(std::time::Duration::from_secs(seconds.into()));
    }
    match spawn_plain(&["--countdown", &seconds.to_string()]) {
        Some(mut child) => {
            let _ = child.wait();
        }
        None => std::thread::sleep(std::time::Duration::from_secs(seconds.into())),
    }
    // About five frames for the compositor to drop the countdown from the screen.
    std::thread::sleep(std::time::Duration::from_millis(80));
}

/// All tray entry points reserve the same slot before counting down or taking the screenshot.
fn start_capture(trigger: settings::Trigger, delay_override: Option<u8>) {
    let Some(guard) = begin_capture() else {
        return;
    };
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        if crate::wayland::is_session() {
            let args: &[&str] = match trigger {
                settings::Trigger::Main => &["--capture"],
                settings::Trigger::Copy => &["--capture", "--copy"],
                settings::Trigger::Save => &["--capture", "--save"],
            };
            if let Some((child, reports)) = spawn_with_delay(args, delay_override) {
                track_capture(guard, child, reports, None);
            }
            return;
        }
        wait_delay(delay_override.unwrap_or_else(|| settings::load().delay));
        #[cfg(target_os = "macos")]
        let position = {
            // AppKit needs the main thread to read the screen coordinates.
            let (send, receive) = std::sync::mpsc::sync_channel(1);
            dispatch2::DispatchQueue::main().exec_async(move || {
                let _ = send.send(cursor());
            });
            receive.recv().expect("main queue dropped cursor query")
        };
        #[cfg(not(target_os = "macos"))]
        let position = cursor();
        if let Some((child, reports, monitor)) = capture(trigger, position) {
            track_capture(guard, child, reports, Some(monitor));
        }
    });
}

fn track_capture(
    mut guard: StartingGuard,
    child: Child,
    reports: PipeReader,
    monitor: Option<String>,
) -> std::thread::JoinHandle<()> {
    {
        let mut state = state().lock().unwrap();
        state.capturing.attach(child.id());
        guard.disarm();
    }
    listen(child, Some(reports), monitor, false)
}

/// Takes a screenshot of the monitor under the pointer and opens the capture screen on it.
fn capture(trigger: settings::Trigger, (x, y): (i32, i32)) -> Option<(Child, PipeReader, String)> {
    let Ok(monitor) = xcap::Monitor::from_point(x, y).or_else(|_| {
        xcap::Monitor::all().and_then(|all| all.into_iter().next().ok_or_else(|| xcap::XCapError::new("no monitor")))
    }) else {
        eprintln!("No monitor to capture.");
        return None;
    };
    let Ok(mut image) = monitor.capture_image() else {
        eprintln!("Could not capture the screen.");
        return None;
    };
    if settings::load().cursor {
        platform::draw_cursor(&mut image, (monitor.x().unwrap_or(0), monitor.y().unwrap_or(0)));
    }
    let (mx, my) = (monitor.x().unwrap_or(0), monitor.y().unwrap_or(0));
    crate::trace("capture-done");
    // Start GPUI while enumerating snap targets, after the desktop has been frozen.
    let (mut child, reports) = spawn(&["--select"])?;
    let (mw, _) = (monitor.width().unwrap_or(image.width()), monitor.height().unwrap_or(image.height()));
    // Image pixels per monitor coordinate: the Retina factor on macOS (monitor sizes are in
    // points), 1 on Linux (sizes are pixels).
    let k = image.width() as f32 / mw.max(1) as f32;
    let scale = if cfg!(target_os = "macos") { k } else { monitor.scale_factor().unwrap_or(1.) };
    let name = monitor.name().unwrap_or_default();
    let targets = snap_targets(&monitor, k);
    let last = state().lock().unwrap().last.get(&name).copied();
    let origin = if cfg!(target_os = "macos") {
        (mx, my)
    } else {
        ((mx as f32 / scale) as i32, (my as f32 / scale) as i32)
    };
    let quick = settings::load().quick_actions(trigger);
    let selection = Selection { image, origin, scale, targets, last, quick };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = selection.write(&mut stdin);
    }
    Some((child, reports, name))
}

/// Visible windows on `monitor`, front to back, in image pixels relative to it.
fn snap_targets(monitor: &xcap::Monitor, k: f32) -> Vec<Rect> {
    let (mx, my) = (monitor.x().unwrap_or(0), monitor.y().unwrap_or(0));
    let (mw, mh) = (monitor.width().unwrap_or(0) as i32, monitor.height().unwrap_or(0) as i32);
    let own = std::process::id();
    let mut windows: Vec<(i32, Rect)> = xcap::Window::all()
        .unwrap_or_default()
        .into_iter()
        .filter(|w| !w.is_minimized().unwrap_or(true) && w.pid().ok() != Some(own))
        .filter_map(|w| {
            let (x, y) = (w.x().ok()? - mx, w.y().ok()? - my);
            let (ww, wh) = (w.width().ok()? as i32, w.height().ok()? as i32);
            let r = [x.max(0), y.max(0), (x + ww).min(mw), (y + wh).min(mh)];
            (r[2] - r[0] > 8 && r[3] - r[1] > 8).then(|| (w.z().unwrap_or(0), r.map(|v| (v as f32 * k) as i32)))
        })
        .collect();
    // Higher z is closer to the front.
    windows.sort_by(|a, b| b.0.cmp(&a.0));
    let mut targets: Vec<Rect> = windows.into_iter().map(|(_, r)| r).collect();
    targets.push([0, 0, (mw as f32 * k) as i32, (mh as f32 * k) as i32]);
    targets
}

/// Starts `Enquadre <args>` with stdin piped and a dedicated report pipe to this process.
fn spawn(args: &[&str]) -> Option<(Child, PipeReader)> {
    spawn_with_delay(args, None)
}

fn spawn_with_delay(args: &[&str], delay: Option<u8>) -> Option<(Child, PipeReader)> {
    let exe = std::env::current_exe().ok()?;
    let (reader, writer) = std::io::pipe()
        .map_err(|error| eprintln!("Could not open report pipe for {}: {error}", args.join(" ")))
        .ok()?;
    let report_fd = writer.as_raw_fd();
    let mut command = Command::new(exe);
    command.args(args).stdin(Stdio::piped());
    unsafe { inherit_report_fd(&mut command, report_fd) };
    if let Some(delay) = delay {
        command.env("ENQUADRE_CAPTURE_DELAY", delay.to_string());
    } else {
        command.env_remove("ENQUADRE_CAPTURE_DELAY");
    }
    let child = command
        .spawn()
        .map_err(|error| eprintln!("Could not start {}: {error}", args.join(" ")))
        .ok()?;
    // Closing the parent's copy of the write end lets `reader` hit EOF once children exit.
    drop(writer);
    Some((child, reader))
}

/// Starts `Enquadre <args>` without a report pipe (countdown, settings, welcome).
fn spawn_plain(args: &[&str]) -> Option<Child> {
    let exe = std::env::current_exe().ok()?;
    Command::new(exe)
        .args(args)
        .env_remove(REPORT_FD_ENV)
        .env_remove("ENQUADRE_CAPTURE_DELAY")
        .spawn()
        .map_err(|error| eprintln!("Could not start {}: {error}", args.join(" ")))
        .ok()
}

/// Reads a child's reports until it exits: copies go to the clipboard and regions are remembered
/// for `monitor`. When the child `edits_shortcuts`, its exit registers the saved shortcuts.
fn listen(
    mut child: Child,
    reports: Option<PipeReader>,
    monitor: Option<String>,
    edits_shortcuts: bool,
) -> std::thread::JoinHandle<()> {
    let id = child.id();
    std::thread::spawn(move || {
        if let Some(mut reports) = reports {
            while let Some(message) = Report::read(&mut reports) {
                match message {
                    Report::SelectionFinished => release_capture(id),
                    Report::Copy(image) => on_copy(Clip::Image(image), false),
                    Report::QuickCopy(image) => on_copy(Clip::Image(image), true),
                    Report::Text(text) => apply_clip(Clip::Text(text)),
                    Report::Saved(path) => after_capture(
                        |command| crate::after::run(command, Path::new(&path)),
                        |link| apply_clip(Clip::Text(link.to_owned())),
                    ),
                    Report::Region(rect) => {
                        if let Some(name) = &monitor {
                            state().lock().unwrap().last.insert(name.clone(), rect);
                        }
                    }
                }
            }
        }
        let _ = child.wait();
        release_capture(id);
        if edits_shortcuts {
            shortcut_editor_closed();
        }
        // A child may have changed settings the menu shows, or the quick-copy shortcut (the
        // settings window does).
        tray::refresh();
    })
}

fn release_capture(id: u32) {
    state().lock().unwrap().capturing.finish_selection(id);
}

/// The capture window is gone, but this process may still have clipboard or save reports.
pub(crate) fn selection_finished() {
    if reports_to_tray() {
        report(Report::SelectionFinished);
    } else {
        state().lock().unwrap().capturing.finish_standalone();
    }
}

/// Runs the after-capture command, if one is set, and hands a link it prints to `deliver`
/// (the clipboard this process holds). The listener runs this after the selector releases its
/// capture slot; a standalone `--capture` still waits for the command before exiting.
fn after_capture(
    run: impl FnOnce(&str) -> Result<Option<String>, String>,
    deliver: impl FnOnce(&str),
) {
    let Some(command) = crate::after::command() else {
        return;
    };
    match run(&command) {
        Ok(Some(link)) => deliver(&link),
        Ok(None) => {}
        Err(error) => notify(&format!("After-capture command failed: {error}")),
    }
}

/// A short system notification: Notification Center on macOS, the desktop's notification
/// daemon (notify-send) on Linux. Best effort: without one, the message goes to stderr only.
pub(crate) fn notify(message: &str) {
    eprintln!("{message}");
    #[cfg(target_os = "macos")]
    let _ = Command::new("osascript")
        .arg("-e")
        .arg(format!("display notification {:?} with title \"Enquadre\"", message))
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("notify-send").args(["--app-name=Enquadre", "--expire-time=3000", "Enquadre", message]).spawn();
}

/// Shows `path` selected in Finder, or in the file manager on Linux (through the freedesktop
/// FileManager1 interface that Nautilus, Dolphin, Nemo and others offer; the folder alone
/// when none does).
fn reveal(path: &Path) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(target_os = "linux")]
    {
        let uri = format!("file://{}", percent_encoding::utf8_percent_encode(&path.to_string_lossy(), percent_encoding::NON_ALPHANUMERIC).to_string().replace("%2F", "/"));
        let shown = Command::new("dbus-send")
            .args(["--session", "--print-reply", "--dest=org.freedesktop.FileManager1", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
            .arg(format!("array:string:{uri}"))
            .arg("string:")
            .output()
            .is_ok_and(|out| out.status.success());
        if !shown && let Some(folder) = path.parent() {
            let _ = Command::new("xdg-open").arg(folder).spawn();
        }
    }
}

/// Saves `image` as a timestamped PNG in the save folder, without a dialog (quick save).
fn quick_save(image: &RgbaImage) -> Result<PathBuf, String> {
    let folder = settings::load().save_folder();
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = save_new_png(image, &folder, &format!("Enquadre {}", chrono_name()))?;
    settings::saved(&path);
    Ok(path)
}

fn save_new_png(image: &RgbaImage, folder: &Path, stem: &str) -> Result<PathBuf, String> {
    use image::ImageEncoder;

    loop {
        let path = crate::protocol::free_path(folder, stem);
        let mut file = match std::fs::File::create_new(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        };
        if let Err(error) = image::codecs::png::PngEncoder::new(&mut file).write_image(
            image.as_raw(), image.width(), image.height(), image::ExtendedColorType::Rgba8,
        ) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error.to_string());
        }
        return Ok(path);
    }
}

#[cfg(test)]
#[test]
fn quick_saves_with_the_same_name_preserve_both_images() {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let folder = std::env::temp_dir().join(format!("enquadre-save-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let first = RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]));
    let second = RgbaImage::from_pixel(1, 1, image::Rgba([4, 5, 6, 255]));
    let stem = "Enquadre 2026-11-27 13.42.15";
    let first_path = save_new_png(&first, &folder, stem).unwrap();
    let second_path = save_new_png(&second, &folder, stem).unwrap();
    let first_saved = image::open(&first_path);
    let second_saved = image::open(&second_path);
    std::fs::remove_file(&first_path).unwrap();
    if second_path != first_path {
        std::fs::remove_file(&second_path).unwrap();
    }
    std::fs::remove_dir(&folder).unwrap();
    assert_ne!(first_path, second_path);
    assert_eq!(first_saved.unwrap().to_rgba8(), first);
    assert_eq!(second_saved.unwrap().to_rgba8(), second);
}

/// Quick copy and/or save from a capture screen process. The after-capture command runs
/// once: on the copy, else on the saved file.
pub(crate) fn quick_finish(image: RgbaImage, quick: settings::QuickActions) {
    let saved = if quick.save {
        quick_save(&image).map_err(|error| notify(&format!("Could not save the capture. {error}"))).ok()
    } else {
        None
    };
    if let Some(path) = &saved {
        notify(&format!("Saved {}", path.file_name().unwrap_or_default().to_string_lossy()));
    }
    if quick.copy {
        return deliver_copy(Clip::Image(image), true);
    }
    if let Some(path) = saved {
        if reports_to_tray() {
            report(Report::Saved(path.to_string_lossy().into_owned()));
        } else {
            after_capture(|command| crate::after::run(command, &path), |link| copy_and_hold(Clip::Text(link.to_owned())));
        }
    }
}

// ---- clipboard ----------------------------------------------------------------------------------
//
// One process owns the clipboard: the tray, or a standalone `--capture` (a Wayland shortcut).
// Its children send copies to it as reports, because on Linux copied data lives only as long as
// the process that copied it. A standalone editor uses GPUI's clipboard (`copy_from_child`).

/// Something copied: an image, or text (recognized words, or an after-capture link).
#[derive(Clone)]
pub(crate) enum Clip {
    Image(RgbaImage),
    Text(String),
}

fn image_data(image: &RgbaImage) -> arboard::ImageData<'_> {
    arboard::ImageData {
        width: image.width() as usize,
        height: image.height() as usize,
        bytes: image.as_raw().into(),
    }
}

/// Puts `clip` on the clipboard this process owns, remembering it for `hold_clipboard`.
fn set_clip(clip: Clip) -> Result<(), arboard::Error> {
    let mut state = state().lock().unwrap();
    let clipboard = state.clipboard.as_mut().ok_or(arboard::Error::ClipboardNotSupported)?;
    match &clip {
        Clip::Image(image) => clipboard.set_image(image_data(image)),
        Clip::Text(text) => clipboard.set_text(text),
    }?;
    state.held = Some(clip);
    Ok(())
}

fn apply_clip(clip: Clip) {
    if let Err(error) = set_clip(clip) {
        notify(&format!("Could not copy to the clipboard. {error}"));
    }
}

/// The owner's copy: sets it, then runs the after-capture command on an image (a link it prints
/// replaces the image).
fn on_copy(clip: Clip, quick: bool) {
    let image = match &clip {
        Clip::Image(image) => Some(image.clone()),
        Clip::Text(_) => None,
    };
    if let Err(error) = set_clip(clip) {
        notify(&format!("Could not copy to the clipboard. {error}"));
        return;
    }
    if let Some(image) = image {
        if quick {
            notify(&format!("Copied {} × {}", image.width(), image.height()));
        }
        after_capture(
            |command| crate::after::run_on_image(command, &image),
            |link| apply_clip(Clip::Text(link.to_owned())),
        );
    }
}

/// Copies from a process about to exit (the Wayland capture screen, the save dialog): through
/// the tray when it started this process, else from here, then waits on Linux until another app
/// takes the clipboard.
pub(crate) fn copy_and_hold(clip: Clip) {
    deliver_copy(clip, false);
}

fn deliver_copy(clip: Clip, quick: bool) {
    if reports_to_tray() {
        let message = match clip {
            Clip::Image(image) if quick => Report::QuickCopy(image),
            Clip::Image(image) => Report::Copy(image),
            Clip::Text(text) => Report::Text(text),
        };
        if let Err(error) = send_report(message) {
            notify(&format!("Could not copy to the tray's clipboard. {error}"));
        }
        return;
    }
    on_copy(clip, quick);
    hold_clipboard();
}

/// Linux: keeps the last copy available until another app owns the clipboard. macOS keeps
/// copies after the copying process exits, so there it returns at once.
fn hold_clipboard() {
    #[cfg(target_os = "linux")]
    {
        use arboard::SetExtLinux;
        let Some(clip) = state().lock().unwrap().held.take() else {
            return;
        };
        let Ok(mut clipboard) = arboard::Clipboard::new() else {
            return;
        };
        let _ = match clip {
            Clip::Image(image) => clipboard.set().wait().image(image_data(&image)),
            Clip::Text(text) => clipboard.set().wait().text(text),
        };
    }
}

/// Starts `Enquadre <arg>` on `image` (an editor or the save dialog) and leaves it running.
pub(crate) fn hand_to(arg: &str, image: RgbaImage, anchor: (i32, i32)) {
    let Some(exe) = std::env::current_exe().ok() else {
        return;
    };
    let mut command = Command::new(exe);
    command.arg(arg).stdin(Stdio::piped());
    // Under the tray, forward the dedicated report pipe so the child's copies go through it.
    let spawned = if let Some(writer) = REPORT_WRITER.get() {
        let guard = writer.lock().unwrap();
        unsafe { inherit_report_fd(&mut command, guard.as_raw_fd()) };
        command.spawn()
    } else {
        command.env_remove(REPORT_FD_ENV);
        command.spawn()
    };
    if let Ok(mut child) = spawned {
        let handoff = Handoff { image, name: crate::protocol::CAPTURE.to_owned(), anchor, previous: 0 };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = handoff.write(&mut stdin);
        }
    }
}

/// Opens the clipboard's image in an editor.
fn edit_clipboard() {
    let image = state()
        .lock()
        .unwrap()
        .clipboard
        .as_mut()
        .and_then(|c| c.get_image().ok())
        .and_then(|data| RgbaImage::from_raw(data.width as u32, data.height as u32, data.bytes.into_owned()));
    let Some(image) = image else {
        return;
    };
    if let Some((mut child, reports)) = spawn(&["--editor"]) {
        let handoff = Handoff { image, name: crate::protocol::CLIPBOARD.to_owned(), anchor: cursor(), previous: 0 };
        if child.stdin.take().is_some_and(|mut stdin| handoff.write(&mut stdin).is_ok()) {
            listen(child, Some(reports), None, false);
        }
    }
}

fn open_image() {
    if let Some((child, reports)) = spawn(&["--open"]) {
        listen(child, Some(reports), None, false);
    }
}

fn open_shortcut_editor(arg: &str) {
    suspend_shortcuts();
    match spawn_plain(&[arg]) {
        Some(child) => {
            listen(child, None, None, true);
        }
        None => shortcut_editor_closed(),
    }
}

fn shortcut_editor_closed() {
    // Carbon hotkey registration belongs to the tray's main thread.
    #[cfg(target_os = "macos")]
    dispatch2::DispatchQueue::main().exec_async(finish_shortcut_editor);
    #[cfg(not(target_os = "macos"))]
    finish_shortcut_editor();
}

fn finish_shortcut_editor() {
    let mut state = state().lock().unwrap();
    state.shortcut_editors -= 1;
    if state.shortcut_editors == 0 {
        register_shortcuts(&mut state, settings::load());
    }
}

// ---- start at login --------------------------------------------------------------------------------

/// The command that starts this copy: the AppImage when running from one, else this exe.
fn launch_path() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
}

fn login_item() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(if cfg!(target_os = "macos") {
        home.join("Library/LaunchAgents/dev.micr.enquadre.plist")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("autostart/enquadre.desktop")
    })
}

/// On when the login item exists and starts this copy (moving the app turns it off).
pub fn starts_at_login() -> bool {
    let (Some(item), Some(exe)) = (login_item(), launch_path()) else {
        return false;
    };
    #[cfg(target_os = "macos")]
    {
        Command::new("/usr/bin/plutil")
            .args(["-extract", "ProgramArguments.0", "raw", "-expect", "string", "-n", "-o", "-"])
            .arg(item)
            .output()
            .is_ok_and(|out| out.status.success() && out.stdout == exe.as_os_str().as_encoded_bytes())
    }
    #[cfg(not(target_os = "macos"))]
    {
        std::fs::read_to_string(item).is_ok_and(|text| text.contains(&autostart_exec(&exe)))
    }
}

/// The autostart entry's Exec value. Inside a Flatpak the binary's path only exists in the
/// sandbox, so the entry starts the app through `flatpak run` instead.
#[cfg(not(target_os = "macos"))]
fn autostart_exec(exe: &std::path::Path) -> String {
    match std::env::var("FLATPAK_ID") {
        Ok(id) => format!("flatpak run {id}"),
        Err(_) => format!("\"{}\"", exe.to_string_lossy()),
    }
}

/// Turns Start at login on or off (the welcome window's switch).
pub(crate) fn set_start_at_login(on: bool) {
    if starts_at_login() != on {
        toggle_login();
    }
}

fn toggle_login() {
    let (Some(item), Some(exe)) = (login_item(), launch_path()) else {
        return;
    };
    if starts_at_login() {
        let _ = std::fs::remove_file(item);
        return;
    }
    let exe = exe.to_string_lossy();
    let text = if cfg!(target_os = "macos") {
        let exe = exe
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\r', "&#13;");
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>dev.micr.enquadre</string>
<key>ProgramArguments</key><array><string>{exe}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#
        )
    } else {
        #[cfg(not(target_os = "macos"))]
        let exe = autostart_exec(std::path::Path::new(&*exe));
        format!("[Desktop Entry]\nType=Application\nName=Enquadre\nExec={exe}\nX-GNOME-Autostart-enabled=true\n")
    };
    if let Some(dir) = item.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(item, text);
}

fn toggle_snap() {
    let _ = settings::update(|saved| saved.snap = !saved.snap);
}

// ---- tray ---------------------------------------------------------------------------------------------

/// The tray menu's entries, shared by both tray implementations.
#[derive(Clone, Copy)]
enum Item {
    Capture,
    Open,
    Paste,
    /// Capture after this many seconds.
    Delay(u8),
    Cursor,
    Snap,
    Magnifier,
    IconOnly,
    Login,
    Settings,
    Update,
    /// Show last saved file.
    Reveal,
    Quit,
}

fn update_label(macos: bool) -> String {
    match &state().lock().unwrap().available_update {
        Some(release) if macos => format!("Update Available (v{})…", release.version),
        Some(release) => format!("Update available (v{})...", release.version),
        None if macos => "Check for Updates".into(),
        None => "Check for updates".into(),
    }
}

fn activate(item: Item) {
    match item {
        Item::Capture => start_capture(settings::Trigger::Main, None),
        Item::Reveal => match settings::load().last_save.filter(|path| path.exists()) {
            Some(path) => reveal(&path),
            None => notify("Nothing saved yet."),
        },
        Item::Open => open_image(),
        Item::Paste => edit_clipboard(),
        Item::Delay(seconds) => start_capture(settings::Trigger::Main, Some(seconds)),
        Item::Cursor => {
            let _ = settings::update(|saved| saved.cursor = !saved.cursor);
        }
        Item::Snap => toggle_snap(),
        Item::Magnifier => {
            let _ = settings::update(|saved| saved.magnifier = !saved.magnifier);
        }
        Item::IconOnly => {
            let _ = settings::update(|saved| saved.icon_only = !saved.icon_only);
        }
        Item::Login => toggle_login(),
        // The tray refreshes its checkmarks when the window closes (see `listen`).
        Item::Settings => open_shortcut_editor("--settings"),
        Item::Update => {
            let existing = state().lock().unwrap().available_update.clone();
            if let Some(release) = existing {
                crate::update::open_release_page(&release.url);
            } else {
                let mut guard = state().lock().unwrap();
                if !guard.checking_updates {
                    guard.checking_updates = true;
                    drop(guard);
                    std::thread::spawn(|| {
                        let outcome = crate::update::check_latest();
                        {
                            let mut guard = state().lock().unwrap();
                            guard.checking_updates = false;
                            if let Ok(crate::update::CheckResult::UpdateAvailable(ref release)) = outcome {
                                guard.available_update = Some(release.clone());
                            }
                        }
                        match outcome {
                            Ok(crate::update::CheckResult::UpdateAvailable(release)) => {
                                tray::refresh();
                                notify(&format!(
                                    "Enquadre v{} is available. Choose Update available in the tray menu to download.",
                                    release.version
                                ));
                            }
                            Ok(crate::update::CheckResult::UpToDate) => {
                                notify(&format!("Enquadre {} is up to date.", env!("CARGO_PKG_VERSION")));
                            }
                            Err(error) => notify(&format!("Could not check for updates: {error}")),
                        }
                    });
                }
            }
        }
        Item::Quit => std::process::exit(0),
    }
    tray::refresh();
}

fn on_hotkey(event: global_hotkey::GlobalHotKeyEvent) {
    if event.state != global_hotkey::HotKeyState::Pressed {
        return;
    }
    let ids = {
        let state = state().lock().unwrap();
        [state.hotkey, state.copy_hotkey, state.save_hotkey].map(|h| h.map(|h| h.id()))
    };
    let trigger = match ids.iter().position(|id| *id == Some(event.id)) {
        Some(0) => settings::Trigger::Main,
        Some(1) => settings::Trigger::Copy,
        Some(2) => settings::Trigger::Save,
        _ => return,
    };
    crate::trace("hotkey-received");
    start_capture(trigger, None);
}

/// Restores the main shortcut and reloads the quick shortcuts after settings changes.
fn register_shortcuts(state: &mut State, saved: settings::Settings) {
    if !state.tray || state.hotkeys.is_none() {
        return;
    }
    if state.hotkey.is_none() {
        let main = saved.hotkey.clone().unwrap_or_else(|| DEFAULT_HOTKEY.to_owned());
        if register_main(state, &main).is_err() {
            // The default stands in until Settings gets a shortcut that works. Startup opens
            // Settings when the saved one is taken, so closing it without a fix ends up here too.
            let label = crate::settings_ui::hotkey_label;
            let message = if main != DEFAULT_HOTKEY && register_main(state, DEFAULT_HOTKEY).is_ok() {
                format!("The capture shortcut {} is taken, so {} captures for now. Choose another in Settings.", label(&main), label(DEFAULT_HOTKEY))
            } else {
                format!("The capture shortcut {} is taken now. Choose another in Settings.", label(&main))
            };
            notify(&message);
        }
    }
    let Some(manager) = state.hotkeys.as_ref() else { return };
    for (slot, trigger, quick) in [
        (&mut state.copy_hotkey, settings::Trigger::Copy, saved.quick_copy),
        (&mut state.save_hotkey, settings::Trigger::Save, saved.quick_save),
    ] {
        if let Some(old) = slot.take() {
            let _ = manager.unregister(old);
        }
        if quick != settings::Quick::Own {
            continue;
        }
        let Some(keys) = crate::settings_ui::quick_accelerator(&saved, trigger) else { continue };
        match keys.parse::<HotKey>().map_err(|e| e.to_string()).and_then(|h| manager.register(h).map(|()| h).map_err(|e| e.to_string())) {
            Ok(hotkey) => *slot = Some(hotkey),
            Err(error) => eprintln!("The quick shortcut {keys} is unavailable: {error}"),
        }
    }
}

/// Releases shortcuts until every shortcut editor has closed.
fn suspend_shortcuts() {
    let mut state = state().lock().unwrap();
    let state = &mut *state;
    state.shortcut_editors += 1;
    let Some(manager) = state.hotkeys.as_ref() else { return };
    for hotkey in [state.hotkey.take(), state.copy_hotkey.take(), state.save_hotkey.take()].into_iter().flatten() {
        let _ = manager.unregister(hotkey);
    }
}

/// One tray per user: a second copy would fight the first over the shortcut. The lock is held
/// for the life of the process.
fn single_instance() -> Option<std::fs::File> {
    let path = settings::file().with_file_name("tray.lock");
    let _ = std::fs::create_dir_all(path.parent()?);
    let file = std::fs::File::create(path).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

fn start_tray() -> Option<std::fs::File> {
    let lock = single_instance()?;
    {
        let mut state = state().lock().unwrap();
        state.tray = true;
        state.hotkeys = GlobalHotKeyManager::new().ok();
    }
    let saved = settings::load().hotkey.unwrap_or_else(|| DEFAULT_HOTKEY.to_owned());
    // Wayland has no global shortcuts, so there nothing can be taken.
    let global = state().lock().unwrap().hotkeys.is_some();
    // A taken saved shortcut opens Settings even though the default can stand in for it:
    // `register_shortcuts` registers the default (and says so) now, and again when Settings
    // closes without a fix.
    let taken = global && set_hotkey(&saved).is_err();
    register_shortcuts(&mut state().lock().unwrap(), settings::load());
    // First launch: the welcome window sets the shortcut; its exit (`listen`) registers it.
    if !settings::load().onboarded {
        open_shortcut_editor("--welcome");
    } else if taken {
        open_shortcut_editor("--settings");
    }
    crate::update::spawn_background_check(|release| {
        state().lock().unwrap().available_update = Some(release.clone());
        tray::refresh();
        notify(&format!(
            "Enquadre v{} is available. Choose Update available in the tray menu to download.",
            release.version
        ));
    });
    Some(lock)
}

fn capture_label() -> String {
    let accelerator = settings::load().hotkey.unwrap_or_else(|| DEFAULT_HOTKEY.to_owned());
    match hotkey_id() {
        Some(_) => format!("Capture ({})", crate::settings_ui::hotkey_label(&accelerator)),
        // On Wayland the desktop binds the key (to `Enquadre --capture`), not Enquadre.
        None => "Capture".to_owned(),
    }
}

/// The tray icon pixels: the Crop mark, square, `px` wide.
fn icon_pixels(px: u32, color_light: bool) -> crate::chrome::Sprite {
    crate::chrome::logo_colored(px, if color_light { "#e07a95" } else { "#000000" })
}

#[cfg(target_os = "linux")]
mod tray {
    //! Linux tray: a StatusNotifierItem through `ksni`, with no GTK.
    use super::*;
    use ksni::blocking::TrayMethods;

    struct Tray;

    static HANDLE: OnceLock<ksni::blocking::Handle<Tray>> = OnceLock::new();

    impl ksni::Tray for Tray {
        fn id(&self) -> String {
            "enquadre".into()
        }
        fn title(&self) -> String {
            "Enquadre".into()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            [22, 32, 48]
                .into_iter()
                .map(|px| {
                    let sprite = icon_pixels(px, true);
                    // ARGB32 in network byte order; the sprite is premultiplied RGBA.
                    let data = sprite
                        .rgba
                        .chunks_exact(4)
                        .flat_map(|p| {
                            let a = u32::from(p[3]);
                            let un = |c: u8| if a == 0 { 0 } else { (u32::from(c) * 255 / a).min(255) as u8 };
                            [p[3], un(p[0]), un(p[1]), un(p[2])]
                        })
                        .collect();
                    ksni::Icon { width: px as i32, height: px as i32, data }
                })
                .collect()
        }
        fn activate(&mut self, _x: i32, _y: i32) {
            std::thread::spawn(|| activate(Item::Capture));
        }
        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::*;
            let saved = settings::load();
            let item = |label: String, which: Item| -> ksni::MenuItem<Self> {
                StandardItem {
                    label,
                    activate: Box::new(move |_: &mut Self| {
                        std::thread::spawn(move || activate(which));
                    }),
                    ..Default::default()
                }
                .into()
            };
            let check = |label: &str, checked: bool, which: Item| -> ksni::MenuItem<Self> {
                CheckmarkItem {
                    label: label.into(),
                    checked,
                    activate: Box::new(move |_: &mut Self| {
                        std::thread::spawn(move || activate(which));
                    }),
                    ..Default::default()
                }
                .into()
            };
            let mut entries = vec![
                item(capture_label(), Item::Capture),
                SubMenu {
                    label: "Delayed capture".into(),
                    submenu: [3, 5, 10]
                        .into_iter()
                        .map(|s| item(format!("In {s} seconds"), Item::Delay(s)))
                        .collect(),
                    ..Default::default()
                }
                .into(),
                item("Open image...".into(), Item::Open),
                item("Show last saved file".into(), Item::Reveal),
                item("Edit clipboard image".into(), Item::Paste),
                MenuItem::Separator,
                check("Snap to windows", saved.snap, Item::Snap),
                check("Magnifier", saved.magnifier, Item::Magnifier),
                check("Icon-only buttons", saved.icon_only, Item::IconOnly),
                check("Include cursor", saved.cursor, Item::Cursor),
                check("Start at login", starts_at_login(), Item::Login),
                item("Settings...".into(), Item::Settings),
            ];
            if !crate::update::install_method().is_managed() {
                entries.push(item(update_label(false), Item::Update));
            }
            entries.push(MenuItem::Separator);
            entries.push(item("Quit".into(), Item::Quit));
            entries
        }
    }

    pub fn refresh() {
        if let Some(handle) = HANDLE.get() {
            handle.update(|_| {});
        }
    }

    pub fn run() {
        let Some(_lock) = start_tray() else {
            return;
        };
        match Tray.spawn() {
            Ok(handle) => {
                let _ = HANDLE.set(handle);
            }
            Err(error) => eprintln!("No system tray ({error}); use the shortcut to capture."),
        }
        let receiver = global_hotkey::GlobalHotKeyEvent::receiver();
        while let Ok(event) = receiver.recv() {
            on_hotkey(event);
        }
    }
}

#[cfg(target_os = "macos")]
mod tray {
    //! macOS tray: a menu bar item through `tray-icon`, on an NSApplication run loop with no
    //! Dock icon. Menu and hotkey handlers run on the main thread, so the menu items (which
    //! AppKit only allows there) live in a thread-local.
    use super::*;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use std::cell::RefCell;
    use tray_icon::{
        TrayIconBuilder,
        menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    };

    struct Items {
        capture: MenuItem,
        snap: CheckMenuItem,
        magnifier: CheckMenuItem,
        icon_only: CheckMenuItem,
        cursor: CheckMenuItem,
        login: CheckMenuItem,
        update: Option<MenuItem>,
        ids: Vec<(tray_icon::menu::MenuId, Item)>,
    }

    thread_local! {
        static ITEMS: RefCell<Option<Items>> = const { RefCell::new(None) };
        static ICON: RefCell<Option<tray_icon::TrayIcon>> = const { RefCell::new(None) };
    }

    /// Menu state can only change on the main thread; reports arrive on reader threads, which
    /// hop over through GCD.
    pub fn refresh() {
        if MainThreadMarker::new().is_none() {
            dispatch2::DispatchQueue::main().exec_async(refresh);
            return;
        }
        ITEMS.with_borrow(|items| {
            if let Some(items) = items {
                items.capture.set_text(capture_label());
                items.snap.set_checked(settings::load().snap);
                items.magnifier.set_checked(settings::load().magnifier);
                items.icon_only.set_checked(settings::load().icon_only);
                items.cursor.set_checked(settings::load().cursor);
                items.login.set_checked(starts_at_login());
                if let Some(update) = &items.update {
                    update.set_text(update_label(true));
                }
            }
        });
    }

    pub fn run() {
        let Some(_lock) = start_tray() else {
            return;
        };
        let mtm = MainThreadMarker::new().expect("the tray runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

        let menu = Menu::new();
        let capture = MenuItem::new(capture_label(), true, None);
        let open = MenuItem::new("Open Image…", true, None);
        let reveal = MenuItem::new(if cfg!(target_os = "macos") { "Show Last Saved File in Finder" } else { "Show Last Saved File" }, true, None);
        let paste = MenuItem::new("Edit Clipboard Image", true, None);
        let delays: Vec<MenuItem> = [3, 5, 10]
            .into_iter()
            .map(|s| MenuItem::new(format!("In {s} Seconds"), true, None))
            .collect();
        let delayed = tray_icon::menu::Submenu::with_items(
            "Delayed Capture",
            true,
            &delays.iter().map(|i| i as &dyn tray_icon::menu::IsMenuItem).collect::<Vec<_>>(),
        )
        .expect("submenu");
        let cursor = CheckMenuItem::new("Include Cursor", true, settings::load().cursor, None);
        let snap = CheckMenuItem::new("Snap to windows", true, settings::load().snap, None);
        let magnifier = CheckMenuItem::new("Magnifier", true, settings::load().magnifier, None);
        let icon_only = CheckMenuItem::new("Icon-Only Buttons", true, settings::load().icon_only, None);
        let login = CheckMenuItem::new("Start at Login", true, starts_at_login(), None);
        let settings_file = MenuItem::new("Settings…", true, None);
        let update = (!crate::update::install_method().is_managed())
            .then(|| MenuItem::new(update_label(true), true, None));
        let quit = MenuItem::new("Quit Enquadre", true, None);
        let _ = menu.append_items(&[
            &capture,
            &delayed,
            &open,
            &reveal,
            &paste,
            &PredefinedMenuItem::separator(),
            &snap,
            &magnifier,
            &icon_only,
            &cursor,
            &login,
            &settings_file,
        ]);
        if let Some(ref update_item) = update {
            let _ = menu.append_items(&[update_item as &dyn tray_icon::menu::IsMenuItem]);
        }
        let _ = menu.append_items(&[&PredefinedMenuItem::separator(), &quit]);
        let mut ids = vec![
            (capture.id().clone(), Item::Capture),
            (open.id().clone(), Item::Open),
            (reveal.id().clone(), Item::Reveal),
            (paste.id().clone(), Item::Paste),
            (snap.id().clone(), Item::Snap),
            (cursor.id().clone(), Item::Cursor),
            (delays[0].id().clone(), Item::Delay(3)),
            (delays[1].id().clone(), Item::Delay(5)),
            (delays[2].id().clone(), Item::Delay(10)),
            (magnifier.id().clone(), Item::Magnifier),
            (icon_only.id().clone(), Item::IconOnly),
            (login.id().clone(), Item::Login),
            (settings_file.id().clone(), Item::Settings),
            (quit.id().clone(), Item::Quit),
        ];
        if let Some(ref update_item) = update {
            ids.push((update_item.id().clone(), Item::Update));
        }
        ITEMS.set(Some(Items { capture, snap, magnifier, icon_only, cursor, login, update, ids }));

        // A template image: macOS tints it to match the menu bar.
        let sprite = icon_pixels(44, false);
        let icon = tray_icon::Icon::from_rgba(sprite.rgba, sprite.width, sprite.height).ok();
        let tray = TrayIconBuilder::new().with_menu(Box::new(menu)).with_tooltip("Enquadre");
        let tray = match icon {
            Some(icon) => tray.with_icon_templated(icon),
            None => tray,
        };
        ICON.set(tray.build().ok());

        MenuEvent::set_event_handler(Some(std::sync::Arc::new(|event: MenuEvent| {
            let which = ITEMS.with_borrow(|items| {
                items
                    .as_ref()
                    .and_then(|items| items.ids.iter().find(|(id, _)| *id == event.id).map(|(_, w)| *w))
            });
            if let Some(which) = which {
                activate(which);
            }
        })));
        global_hotkey::GlobalHotKeyEvent::set_event_handler(Some(on_hotkey));
        app.run();
    }
}

#[cfg(target_os = "linux")]
mod platform {
    /// X11: draws the pointer (XFixes cursor image) into a capture of the monitor at `origin`.
    pub fn draw_cursor(image: &mut image::RgbaImage, origin: (i32, i32)) {
        use x11rb::protocol::xfixes::ConnectionExt;
        let Ok((conn, _)) = x11rb::connect(None) else {
            return;
        };
        if conn.xfixes_query_version(5, 0).ok().and_then(|c| c.reply().ok()).is_none() {
            return;
        }
        let Some(cursor) = conn.xfixes_get_cursor_image().ok().and_then(|c| c.reply().ok()) else {
            return;
        };
        let left = i32::from(cursor.x) - i32::from(cursor.xhot) - origin.0;
        let top = i32::from(cursor.y) - i32::from(cursor.yhot) - origin.1;
        for row in 0..i32::from(cursor.height) {
            for col in 0..i32::from(cursor.width) {
                let (x, y) = (left + col, top + row);
                if x < 0 || y < 0 || x >= image.width() as i32 || y >= image.height() as i32 {
                    continue;
                }
                // Premultiplied ARGB.
                let argb = cursor.cursor_image[(row * i32::from(cursor.width) + col) as usize];
                let a = argb >> 24;
                if a == 0 {
                    continue;
                }
                let pixel = image.get_pixel_mut(x as u32, y as u32);
                for (i, shift) in [16, 8, 0].into_iter().enumerate() {
                    let c = (argb >> shift) & 0xff;
                    pixel.0[i] = (c + u32::from(pixel.0[i]) * (255 - a) / 255).min(255) as u8;
                }
            }
        }
    }

    /// The pointer on X11; Wayland doesn't share it, so captures there use the first monitor.
    pub fn cursor() -> Option<(i32, i32)> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::ConnectionExt;
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        let reply = conn.query_pointer(root).ok()?.reply().ok()?;
        Some((reply.root_x.into(), reply.root_y.into()))
    }

    /// Places the X11 capture window fullscreen and above open windows (including editors) using
    /// idempotent `_NET_WM_STATE_ADD` requests instead of GPUI's `toggle_fullscreen`, then
    /// activates it via `_NET_ACTIVE_WINDOW`. Window managers process `MapRequest` asynchronously,
    /// so we briefly retry the idempotent add while the capture window stays open and un-fullscreen.
    pub fn cover_screen(window: &mut gpui::Window, cx: &gpui::App) {
        if !cover_screen_x11(true) && !window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        window.activate_window();
        window
            .spawn(cx, async move |cx| {
                for delay_ms in [25u64, 75, 180] {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(delay_ms))
                        .await;
                    let Ok(fullscreen) = cx.update(|window, _| {
                        let already = window.is_fullscreen();
                        // Re-assert post-map once even if already fullscreen so _NET_WM_STATE_ABOVE
                        // and focus stick after the WM finishes managing the window.
                        if !already || delay_ms == 25 {
                            cover_screen_x11(false);
                            window.activate_window();
                        }
                        already
                    }) else {
                        break;
                    };
                    if fullscreen && delay_ms > 25 {
                        break;
                    }
                }
            })
            .detach();
    }

    fn cover_screen_x11(set_initial_property: bool) -> bool {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{
            Atom, AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt, EventMask,
            PropMode, StackMode,
        };
        use x11rb::wrapper::ConnectionExt as _;

        let Ok((conn, screen)) = x11rb::connect(None) else {
            return false;
        };
        let Some(root) = conn.setup().roots.get(screen).map(|s| s.root) else {
            return false;
        };
        let atom = |name: &[u8]| -> Option<Atom> {
            Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom)
        };
        let (Some(wm_pid), Some(wm_state), Some(fullscreen), Some(above)) = (
            atom(b"_NET_WM_PID"),
            atom(b"_NET_WM_STATE"),
            atom(b"_NET_WM_STATE_FULLSCREEN"),
            atom(b"_NET_WM_STATE_ABOVE"),
        ) else {
            return false;
        };
        let Some(win) = find_own_capture_window(&conn, root, wm_pid) else {
            return false;
        };
        if set_initial_property {
            // If the WM hasn't handled MapRequest yet, EWMH reads _NET_WM_STATE from the property.
            let _ = conn.change_property32(
                PropMode::REPLACE,
                win,
                wm_state,
                AtomEnum::ATOM,
                &[fullscreen, above],
            );
        }
        // If the WM already mapped the window, idempotent _NET_WM_STATE_ADD (= 1) applies both.
        for state_atom in [fullscreen, above] {
            let event = ClientMessageEvent::new(32, win, wm_state, [1, state_atom, 0, 1, 0]);
            let _ = conn.send_event(
                false,
                root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            );
        }
        let _ = conn.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
        let _ = conn.flush();
        true
    }

    /// Locates this process's mapped capture window on X11; GPUI 0.2.2's `X11Window::window_handle`
    /// is `unimplemented!()`, so we match `_NET_WM_PID` and `WM_NAME`.
    fn find_own_capture_window<C: x11rb::connection::Connection>(
        conn: &C,
        root: x11rb::protocol::xproto::Window,
        wm_pid: x11rb::protocol::xproto::Atom,
    ) -> Option<x11rb::protocol::xproto::Window> {
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};

        let pid = std::process::id();
        let mut queue = std::collections::VecDeque::from([(root, 0u8)]);
        while let Some((parent, depth)) = queue.pop_front() {
            let Ok(tree) = conn.query_tree(parent).ok().and_then(|c| c.reply().ok()).ok_or(()) else {
                continue;
            };
            for &child in tree.children.iter().rev() {
                let matches_pid = conn
                    .get_property(false, child, wm_pid, AtomEnum::CARDINAL, 0, 1)
                    .ok()
                    .and_then(|c| c.reply().ok())
                    .and_then(|r| r.value32()?.next())
                    == Some(pid);
                if matches_pid {
                    let name = conn
                        .get_property(false, child, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 64)
                        .ok()
                        .and_then(|c| c.reply().ok())
                        .map(|r| r.value);
                    if name.as_deref() == Some(b"Enquadre capture") {
                        return Some(child);
                    }
                }
                if depth < 2 {
                    queue.push_back((child, depth + 1));
                }
            }
        }
        None
    }
}

#[cfg(target_os = "macos")]
mod platform {
    /// Not drawn on macOS yet: the system screenshot API used here leaves the pointer out.
    pub fn draw_cursor(_: &mut image::RgbaImage, _: (i32, i32)) {}

    use objc2_app_kit::{NSApplication, NSEvent, NSScreen};
    use objc2::MainThreadMarker;

    /// The pointer in points with a top-left origin, matching `xcap`'s monitor coordinates
    /// (AppKit measures from the bottom-left of the primary screen).
    pub fn cursor() -> Option<(i32, i32)> {
        let location = NSEvent::mouseLocation();
        let mtm = MainThreadMarker::new()?;
        let height = NSScreen::screens(mtm).firstObject()?.frame().size.height;
        Some((location.x as i32, (height - location.y) as i32))
    }

    fn native_window(window: &gpui::Window) -> Option<*mut objc2::runtime::AnyObject> {
        use objc2::{msg_send, runtime::AnyObject};
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        // GPUI's own `window_handle` method shadows the raw-window-handle trait's.
        let Ok(RawWindowHandle::AppKit(handle)) = HasWindowHandle::window_handle(window).map(|h| h.as_raw()) else {
            return None;
        };
        let view = handle.ns_view.as_ptr() as *mut AnyObject;
        let ns_window: *mut AnyObject = unsafe { msg_send![view, window] };
        (!ns_window.is_null()).then_some(ns_window)
    }

    /// Makes a GPUI window a borderless panel over the menu bar, Dock and open editor windows,
    /// which GPUI's window options can't express.
    pub fn cover_screen(window: &gpui::Window, _: &gpui::App) {
        use objc2::{msg_send, runtime::AnyObject};
        let Some(ns_window) = native_window(window) else {
            return;
        };
        unsafe {
            let _: () = msg_send![ns_window, setStyleMask: 0usize];
            // NSScreenSaverWindowLevel: above the menu bar, the Dock, and open editor windows.
            let _: () = msg_send![ns_window, setLevel: 1000isize];
            // CanJoinAllSpaces (1 << 0) | FullScreenAuxiliary (1 << 8): stay on the active Space
            // even when another app or editor is fullscreen.
            let behavior: usize = (1 << 0) | (1 << 8);
            let _: () = msg_send![ns_window, setCollectionBehavior: behavior];
            let screen: *mut AnyObject = msg_send![ns_window, screen];
            if !screen.is_null() {
                let frame: objc2_foundation::NSRect = msg_send![screen, frame];
                let _: () = msg_send![ns_window, setFrame: frame, display: true];
            }
            if let Some(mtm) = MainThreadMarker::new() {
                #[allow(deprecated)]
                NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
            }
            let _: () = msg_send![ns_window, orderFrontRegardless];
            let _: () = msg_send![ns_window, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
        }
    }

    /// Orders the level-1000 capture window off screen immediately; GPUI's `MacWindow::drop`
    /// closes the `NSWindow` asynchronously, which can leave it on screen past `selection_finished`.
    pub fn dismiss_window(window: &gpui::Window) {
        use objc2::{msg_send, runtime::AnyObject};
        let Some(ns_window) = native_window(window) else {
            return;
        };
        unsafe {
            let _: () = msg_send![ns_window, orderOut: std::ptr::null::<AnyObject>()];
        }
    }
}

// ---- GPUI processes ---------------------------------------------------------------------------------

/// Editor hooks for macOS and Linux. Copies go to the tray when it started this process (so
/// they outlive it); otherwise to GPUI's clipboard. Saving asks with the platform dialog.
fn hooks() -> editor_ui::Hooks {
    editor_ui::Hooks {
        output: Rc::new(|image, format, _, cx| {
            match format {
                None => copy_from_child(Clip::Image(image), cx),
                Some(format) => save_with_dialog(image, format, cx, |_| {}),
            }
            true
        }),
        // Unix clipboard failures are announced by the tray (or by `deliver_copy`) themselves.
        copy_text: Rc::new(|text, cx| {
            copy_from_child(Clip::Text(text), cx);
            true
        }),
        paste: Rc::new(|cx| {
            let item = cx.read_from_clipboard()?;
            item.entries().iter().find_map(|entry| match entry {
                gpui::ClipboardEntry::Image(image) => image::load_from_memory(&image.bytes).ok().map(|i| i.to_rgba8()),
                _ => None,
            })
        }),
        store_prefs: Rc::new(|line| {
            let _ = settings::update(|saved| saved.editor = Some(line));
        }),
        prefs: settings::load().editor,
    }
}

/// A GPUI process's copy: to the tray when it started this process (so the copy outlives it),
/// else to GPUI's clipboard.
fn copy_from_child(clip: Clip, cx: &mut gpui::App) {
    if reports_to_tray() {
        return copy_and_hold(clip);
    }
    let item = match clip {
        Clip::Text(text) => gpui::ClipboardItem::new_string(text),
        Clip::Image(image) => {
            let mut png = Vec::new();
            if image::DynamicImage::ImageRgba8(image)
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .is_err()
            {
                return;
            }
            gpui::ClipboardItem::new_image(&gpui::Image::from_bytes(gpui::ImageFormat::Png, png))
        }
    };
    cx.write_to_clipboard(item);
}

/// Asks where to save (a timestamped name in the last folder), saves, then calls `done` with
/// whether it worked.
fn save_with_dialog(image: RgbaImage, format: Format, cx: &mut gpui::App, done: impl FnOnce(Option<PathBuf>) + 'static) {
    let folder = settings::load().save_folder();
    let now = chrono_name();
    let name = format!("Enquadre {now}.{}", format.extension());
    let answer = cx.prompt_for_new_path(&folder, Some(&name));
    cx.spawn(async move |_| {
        let saved = match answer.await {
            Ok(Ok(Some(path))) => match render::save(&image, &path, format, settings::load().quality) {
                Ok(()) => {
                    settings::saved(&path);
                    if reports_to_tray() {
                        report(Report::Saved(path.to_string_lossy().into_owned()));
                    }
                    Some(path)
                }
                Err(error) => {
                    eprintln!("Could not save {}: {error}", path.display());
                    None
                }
            },
            _ => None,
        };
        done(saved);
    })
    .detach();
}

/// Local time as "2026-11-27 13.42.15", from `date` to avoid a time-zone dependency.
fn chrono_name() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d %H.%M.%S")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "capture".to_owned())
}

/// Opens an editor window near `anchor` (screen coordinates) and quits when it closes.
fn open_editor_window(image: RgbaImage, name: String, anchor: (i32, i32), cx: &mut gpui::App) {
    let display = cx
        .displays()
        .into_iter()
        .find(|d| d.bounds().contains(&point(px(anchor.0 as f32), px(anchor.1 as f32))))
        .or_else(|| cx.primary_display());
    let (w, h) = editor_ui::preferred_size(image.dimensions(), 1.);
    let area = display.as_ref().map(|d| d.bounds());
    let (w, h) = area.map_or((w, h), |a| (w.min(f32::from(a.size.width) * 0.9), h.min(f32::from(a.size.height) * 0.9)));
    let bounds = match area {
        Some(a) => Bounds::centered_at(a.center(), size(px(w), px(h))),
        None => Bounds::new(point(px(80.), px(80.)), size(px(w), px(h))),
    };
    let mut options = editor_ui::window_options(bounds);
    options.display_id = display.map(|d| d.id());
    let hooks = hooks();
    let _ = cx.open_window(options, |window, cx| {
        #[cfg(target_os = "linux")]
        window.activate_window();
        cx.new(|cx| editor_ui::EditorView::new(image, name.into(), hooks, window, cx))
    });
    cx.activate(true);
}

fn gpui_app(start: impl FnOnce(&mut gpui::App) + 'static) {
    editor_ui::application().run(move |cx| {
        editor_ui::init(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        start(cx);
    });
}

fn run_editor(handoff: async_channel::Receiver<Handoff>, ask: bool) {
    gpui_app(move |cx| {
        if ask {
            let answer = cx.prompt_for_paths(gpui::PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Open".into()),
            });
            cx.spawn(async move |cx| {
                let image = match answer.await {
                    Ok(Ok(Some(paths))) => paths.first().and_then(|p| Some((image::open(p).ok()?, crate::protocol::file_name(p)))),
                    _ => None,
                };
                let _ = cx.update(|cx| match image {
                    Some((image, name)) => open_editor_window(image.to_rgba8(), name, cursor(), cx),
                    None => cx.quit(),
                });
            })
            .detach();
            return;
        }
        cx.spawn(async move |cx| {
            let opened = match handoff.recv().await {
                Ok(Handoff { image, name, anchor, .. }) => cx.update(|cx| open_editor_window(image, name, anchor, cx)).is_ok(),
                Err(_) => false,
            };
            if !opened {
                let _ = cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// `--save`: the save dialog for a handoff's image, then exit.
fn run_save() {
    let Some(handoff) = Handoff::read(&mut std::io::stdin().lock()) else {
        return;
    };
    // No window ever opens here, so nothing would quit the app: exit once the dialog is done.
    gpui_app(move |cx| {
        save_with_dialog(handoff.image, Format::Png, cx, |saved| {
            // Without a tray (a Wayland shortcut's `--capture`), this process runs the
            // after-capture command itself; nothing else is drawing, so blocking is fine.
            if let Some(path) = saved
                && !reports_to_tray()
            {
                after_capture(
                    |command| crate::after::run(command, &path),
                    |link| copy_and_hold(Clip::Text(link.to_owned())),
                );
            }
            std::process::exit(0)
        });
    });
}

/// The capture screen process: reads a `Selection`, covers its monitor, and acts on the choice.
fn run_select() {
    crate::trace("selector-start");
    // Reading and preparing two Retina-sized textures can run alongside GPUI initialization.
    let pixels = std::thread::spawn(|| {
        let selection = Selection::read(&mut std::io::stdin().lock()).ok()?;
        crate::trace("selection-read");
        let frames = select_ui::frames(&selection.image);
        crate::trace("textures-ready");
        Some((selection, frames))
    });
    gpui_app(move |cx| {
        crate::trace("gpui-ready");
        let Some((selection, frames)) = pixels.join().expect("selector image worker panicked") else {
            cx.quit();
            return;
        };
        let origin: Point<gpui::Pixels> = point(px(selection.origin.0 as f32), px(selection.origin.1 as f32));
        let display = cx
            .displays()
            .into_iter()
            .min_by_key(|d| {
                let o = d.bounds().origin;
                ((f32::from(o.x) - f32::from(origin.x)).abs() + (f32::from(o.y) - f32::from(origin.y)).abs()) as i64
            });
        let Some(display) = display else {
            cx.quit();
            return;
        };
        let bounds = display.bounds();
        let anchor = (selection.origin.0, selection.origin.1);
        let scale = selection.scale;
        let on_done: select_ui::DoneHandler = Rc::new(move |outcome, window, cx| {
            use select_ui::Outcome;
            let region = match &outcome {
                Outcome::Copy(_, r) | Outcome::Save(_, r) | Outcome::Edit(_, r) | Outcome::Quick(_, r, _) => Some(*r),
                Outcome::Cancel => None,
            };
            if let Some(r) = region
                && reports_to_tray()
            {
                report(Report::Region(r));
            }
            #[cfg(target_os = "macos")]
            platform::dismiss_window(window);
            window.remove_window();
            if let Outcome::Edit(image, r) = outcome {
                // Keep a window open so the GPUI app doesn't quit with the selector.
                let at = (
                    anchor.0 + (r[2] as f32 / scale) as i32,
                    anchor.1 + (r[3] as f32 / scale) as i32,
                );
                open_editor_window(image, crate::protocol::CAPTURE.to_owned(), at, cx);
                cx.defer(|_| selection_finished());
            } else {
                // GPUI removes the capture window at the end of its update.
                cx.defer(move |cx| {
                    selection_finished();
                    match outcome {
                        Outcome::Cancel => {}
                        Outcome::Copy(image, _) => copy_from_child(Clip::Image(image), cx),
                        Outcome::Quick(image, _, quick) => quick_finish(image, quick),
                        Outcome::Save(image, _) => hand_to("--save", image, anchor),
                        Outcome::Edit(..) => unreachable!(),
                    }
                });
            }
        });
        let options = WindowOptions {
            // Request Windowed on both macOS and X11; `platform::cover_screen` applies the
            // native fullscreen/overlay state once mapped so X11 doesn't send a double toggle.
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Enquadre capture".into()),
                ..Default::default()
            }),
            focus: true,
            // cover_screen orders the borderless macOS window front after sizing it.
            show: !cfg!(target_os = "macos"),
            display_id: Some(display.id()),
            is_movable: false,
            // No window-manager frame: the screen must line up with the screenshot pixel for pixel.
            window_decorations: Some(gpui::WindowDecorations::Client),
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            platform::cover_screen(window, cx);
            crate::trace("window-shown");
            if crate::tracing() {
                // GPUI runs frame callbacks before presenting. The following refresh is an
                // upper bound on the first present, not a measurement of display scanout.
                window.on_next_frame(|window, _| {
                    window.on_next_frame(|_, _| crate::trace("after-first-present"));
                });
            }
            cx.new(|cx| select_ui::SelectView::new(selection, frames, on_done, window, cx))
        });
        if opened.is_err() {
            cx.quit();
        } else {
            crate::trace("first-draw-done");
        }
        cx.activate(true);
    });
}

#[cfg(test)]
mod capture_tests {
    use super::*;

    fn temp_lock_path(name: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("enquadre-{name}-{}-{nonce}.lock", std::process::id()))
    }

    #[test]
    fn capture_slot_blocks_overlap_and_releases_when_editor_opens() {
        let lock = temp_lock_path("slot");
        let mut first = CaptureSlot::default();
        let mut second = CaptureSlot::default();

        assert!(first.begin(Some(&lock)));
        assert!(!first.begin(Some(&lock)));
        assert!(!second.begin(Some(&lock)));

        first.attach(101);
        assert!(!first.begin(Some(&lock)));
        assert!(!second.begin(Some(&lock)));

        // Capture screen closes to open editor #1: slot and cross-process lock release immediately.
        assert!(first.finish_selection(101));
        assert!(second.begin(Some(&lock)));
        second.attach(202);

        // Editor #1 closing later must not release capture #2.
        assert!(!second.finish_selection(101));
        assert!(!first.begin(Some(&lock)));

        assert!(second.finish_selection(202));
        assert!(first.begin(Some(&lock)));
        first.abort_starting();
        let _ = std::fs::remove_file(&lock);
    }

    #[test]
    fn capture_slot_abort_starting_only_clears_starting_phase() {
        let lock = temp_lock_path("abort");
        let mut slot = CaptureSlot::default();
        let mut peer = CaptureSlot::default();

        assert!(slot.begin(Some(&lock)));
        slot.abort_starting();
        assert!(peer.begin(Some(&lock)));
        peer.abort_starting();

        assert!(slot.begin(Some(&lock)));
        slot.attach(303);
        slot.abort_starting();
        assert!(!peer.begin(Some(&lock)));
        assert!(slot.finish_selection(303));
        let _ = std::fs::remove_file(&lock);
    }

    #[test]
    fn standalone_selection_finish_releases_capture_lock_for_next_capture() {
        let lock = temp_lock_path("standalone");
        let mut capture_one = CaptureSlot::default();
        let mut capture_two = CaptureSlot::default();

        assert!(capture_one.begin(Some(&lock)));
        assert!(!capture_two.begin(Some(&lock)));

        assert!(capture_one.finish_standalone());
        assert!(capture_two.begin(Some(&lock)));
        assert!(capture_two.finish_standalone());
        let _ = std::fs::remove_file(&lock);
    }

    #[test]
    fn dedicated_report_pipe_ignores_child_stdout_output() {
        if std::env::var_os("ENQUADRE_TEST_REPORT_CHILD").is_some() {
            println!("unknown appearance: HighContrast");
            init_report_writer();
            assert!(reports_to_tray());
            report(Report::SelectionFinished);
            report(Report::Text("ok".into()));
            return;
        }
        let (mut reader, writer) = std::io::pipe().unwrap();
        let report_fd = writer.as_raw_fd();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "unix::capture_tests::dedicated_report_pipe_ignores_child_stdout_output",
                "--nocapture",
            ])
            .env("ENQUADRE_TEST_REPORT_CHILD", "1")
            .stdout(Stdio::piped());
        unsafe { inherit_report_fd(&mut command, report_fd) };
        let child = command.spawn().unwrap();
        drop(writer);

        assert!(matches!(Report::read(&mut reader), Some(Report::SelectionFinished)));
        assert!(matches!(Report::read(&mut reader), Some(Report::Text(ref t)) if t == "ok"));
        assert!(Report::read(&mut reader).is_none());
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("unknown appearance: HighContrast"));
    }

    #[test]
    fn cloexec_report_fd_is_not_inherited_by_helper_subprocesses() {
        if let Some(raw) = std::env::var_os("ENQUADRE_TEST_CLOEXEC_FD") {
            let fd: RawFd = raw.to_string_lossy().parse().unwrap();
            assert_eq!(unsafe { fcntl(fd, F_GETFD) }, -1);
            return;
        }
        let (mut reader, writer) = std::io::pipe().unwrap();
        let report_fd = writer.as_raw_fd();
        set_cloexec(report_fd).unwrap();

        let mut helper = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "unix::capture_tests::cloexec_report_fd_is_not_inherited_by_helper_subprocesses",
            ])
            .env("ENQUADRE_TEST_CLOEXEC_FD", report_fd.to_string())
            .spawn()
            .unwrap();
        drop(writer);

        // Because FD_CLOEXEC closed the write end in the helper, the reader sees clean EOF immediately.
        assert!(Report::read(&mut reader).is_none());
        assert!(helper.wait().unwrap().success());
    }

    #[test]
    fn begin_capture_rejects_second_press_without_deadlocking() {
        let lock = temp_lock_path("reenter");
        let first = begin_capture_at(Some(&lock));
        assert!(first.is_some());
        // Regression test: dropping a rejected guard must never re-enter the state mutex.
        assert!(begin_capture_at(Some(&lock)).is_none());
        drop(first);
        let second = begin_capture_at(Some(&lock));
        assert!(second.is_some());
        drop(second);
        let _ = std::fs::remove_file(&lock);
    }
}
