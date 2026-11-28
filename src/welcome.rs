//! The first-launch window (`Enquadre --welcome`): the capture shortcut, Start at login, where
//! Enquadre lives, and on macOS the Screen Recording permission. The tray opens it once, when
//! the settings file says it hasn't been shown, and releases its shortcuts while it is open so
//! the current key can be pressed here too. Every change is saved at once; closing the window
//! in any way keeps the defaults.

use crate::editor_ui::{ACCENT, BG, BUTTON_BOTTOM, BUTTON_HOVER, BUTTON_PRESSED, BUTTON_TOP, EDGE, HOVER, PRESSED, QUIET, RAISED, TEXT, UI_FONT, icon_svg};
#[cfg(target_os = "linux")]
use crate::editor_ui::MONO_FONT;
use crate::settings_ui::{accelerator, hotkey_label, main_accelerator, switch};
use crate::settings;
use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, FocusHandle, FontWeight, KeyDownEvent, SharedString, Window,
    div, linear_color_stop, linear_gradient, px, rgb, rgba, size,
};

const WIDTH: f32 = 400.;

/// What the shortcut row offers on this desktop.
#[derive(Clone, Copy, PartialEq)]
enum Shortcuts {
    /// A key the tray registers (Windows, macOS, X11).
    Global,
    /// Wayland gives apps no global shortcuts: the desktop runs this installation with `--capture`.
    #[cfg(target_os = "linux")]
    Command,
}

struct Welcome {
    shortcuts: Shortcuts,
    keys: FocusHandle,
    problem: Option<String>,
    login: bool,
    /// Count of switch changes, so only a changed switch animates.
    flips: usize,
    #[cfg(target_os = "linux")]
    copied: bool,
}

impl Welcome {
    /// The first full key combination pressed while the shortcut waits becomes the main
    /// shortcut; Escape gives up. The tray registers it when this window closes.
    fn shortcut_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        cx.stop_propagation();
        match stroke.key.as_str() {
            "escape" if !stroke.modifiers.modified() => {
                self.problem = None;
                window.blur();
            }
            "shift" | "control" | "alt" | "platform" | "function" => return,
            _ => match accelerator(stroke).and_then(|keys| save_main_shortcut(&keys)) {
                Ok(()) => {
                    self.problem = None;
                    window.blur();
                }
                Err(problem) => self.problem = Some(problem),
            },
        }
        cx.notify();
    }
}

/// The tray has released its keys. Check the candidate before replacing the saved binding.
fn save_main_shortcut(keys: &str) -> Result<(), String> {
    let unavailable = || format!("{} is unavailable. Choose another shortcut.", hotkey_label(keys));
    #[cfg(windows)]
    let saved = {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey};
        let key = crate::settings_ui::to_virtual_key(keys).ok_or_else(unavailable)?;
        let hwnd = std::ptr::null_mut(); // With no window, the registration belongs to this thread.
        unsafe {
            if RegisterHotKey(hwnd, 1, key.0 | MOD_NOREPEAT, key.1) == 0 {
                return Err(unavailable());
            }
            UnregisterHotKey(hwnd, 1);
        }
        settings::update(|s| s.shortcut = Some(key))
    };
    #[cfg(not(windows))]
    let saved = {
        // global-hotkey can report success if its X11 worker could not connect and already exited.
        #[cfg(target_os = "linux")]
        x11rb::connect(None).map_err(|_| "Could not connect to X11 to check the shortcut.".to_owned())?;
        let hotkey: global_hotkey::hotkey::HotKey = keys.parse().map_err(|_| unavailable())?;
        let manager = global_hotkey::GlobalHotKeyManager::new()
            .map_err(|_| "Could not check the global shortcut.".to_owned())?;
        manager.register(hotkey).map_err(|_| unavailable())?;
        let _ = manager.unregister(hotkey);
        settings::update(|s| s.hotkey = Some(keys.to_owned()))
    };
    saved.map_err(|error| format!("Could not save the shortcut: {error}"))
}

fn start_at_login() -> bool {
    #[cfg(windows)]
    return crate::win::starts_with_windows();
    #[cfg(not(windows))]
    crate::unix::starts_at_login()
}

fn set_start_at_login(on: bool) {
    #[cfg(windows)]
    crate::win::set_start_with_windows(on);
    #[cfg(not(windows))]
    crate::unix::set_start_at_login(on);
}

/// macOS Screen Recording permission: without it, captures show only the wallpaper.
#[cfg(target_os = "macos")]
mod permission {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }

    pub fn granted() -> bool {
        unsafe { CGPreflightScreenCaptureAccess() }
    }

    /// Shows the system prompt the first time; after a refusal macOS only allows changing it
    /// in System Settings, so that pane opens instead.
    pub fn request() {
        if !unsafe { CGRequestScreenCaptureAccess() } {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
                .spawn();
        }
    }
}

fn button(id: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .h(px(32.))
        .px(px(16.))
        .rounded(px(8.))
        .border_1()
        .border_color(rgba(EDGE))
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(13.))
        .cursor_pointer()
        .when(primary, |b| {
            b.bg(linear_gradient(180., linear_color_stop(rgb(BUTTON_TOP), 0.), linear_color_stop(rgb(BUTTON_BOTTOM), 1.)))
                .hover(|s| s.bg(rgb(BUTTON_HOVER)))
                .active(|s| s.bg(rgb(BUTTON_PRESSED)))
        })
        .when(!primary, |b| b.hover(|s| s.bg(rgba(HOVER))).active(|s| s.bg(rgba(PRESSED))))
}

impl Render for Welcome {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = || div().flex().items_center().justify_between().min_h(px(40.));
        let waiting = self.keys.is_focused(window);
        let shortcut = match self.shortcuts {
            Shortcuts::Global => {
                let keys: Vec<SharedString> = if waiting {
                    vec!["Press keys…".into()]
                } else {
                    main_accelerator(&settings::load())
                        .map(|keys| hotkey_label(&keys).split('+').map(|k| SharedString::from(k.to_owned())).collect())
                        .unwrap_or_default()
                };
                let mut caps = div()
                    .id("keys")
                    .track_focus(&self.keys)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .cursor_pointer()
                    .rounded(px(8.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.problem = None;
                        this.keys.focus(window);
                        cx.notify();
                    }))
                    .on_key_down(cx.listener(Self::shortcut_key));
                for (i, key) in keys.into_iter().enumerate() {
                    if i > 0 {
                        caps = caps.child(div().text_size(px(12.)).text_color(rgb(QUIET)).child("+"));
                    }
                    caps = caps.child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(30.))
                            .min_w(px(32.))
                            .px(px(10.))
                            .justify_center()
                            .rounded(px(7.))
                            .border_1()
                            .border_color(if waiting { rgb(ACCENT).into() } else { rgba(EDGE) })
                            .bg(rgb(if waiting { 0x3a1a26 } else { RAISED }))
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(13.))
                            .child(key),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .child(row().child("Capture shortcut").child(caps))
                    .when_some(self.problem.clone(), |col, problem| {
                        col.child(div().pb(px(4.)).text_size(px(12.)).text_color(rgb(0xff8a8a)).child(problem))
                    })
            }
            #[cfg(target_os = "linux")]
            Shortcuts::Command => {
                let row = match crate::desktop_capture_command(settings::Trigger::Main) {
                    Some(command) => div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .p(px(4.))
                        .pl(px(10.))
                        .rounded(px(8.))
                        .bg(rgb(RAISED))
                        .border_1()
                        .border_color(rgba(EDGE))
                        .child(div().flex_1().min_w_0().truncate().font_family(MONO_FONT).text_size(px(12.)).child(command.clone()))
                        .child(
                            button("copy", false)
                                .h(px(26.))
                                .px(px(10.))
                                .child(if self.copied { "Copied" } else { "Copy" })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(command.clone()));
                                    this.copied = true;
                                    cx.notify();
                                })),
                        ),
                    None => div().text_size(px(12.)).text_color(rgb(0xff8a8a)).child("Could not get the path to Enquadre."),
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .pb(px(6.))
                    .child("Capture shortcut")
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(QUIET))
                            .child("Add a shortcut in your desktop's keyboard settings with this command:"),
                    )
                    .child(row)
            }
        };

        let login_label = if cfg!(target_os = "macos") { "Open at login" } else { "Start at login" };
        let login = div()
            .id("login")
            .flex()
            .items_center()
            .justify_between()
            .min_h(px(40.))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.login = !this.login;
                this.flips += 1;
                set_start_at_login(this.login);
                cx.notify();
            }))
            .child(login_label)
            .child(switch("login", self.login, (self.flips > 0).then_some(self.flips)));

        #[cfg(target_os = "macos")]
        let permission = {
            let granted = permission::granted();
            Some(
                div()
                    .flex()
                    .flex_col()
                    .child(div().h(px(1.)).my(px(10.)).bg(rgba(0x80808a26)))
                    .child(
                        row()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child("Screen recording")
                                    .child(div().text_size(px(12.)).text_color(rgb(QUIET)).child("macOS asks once so Enquadre can see the screen.")),
                            )
                            .child(
                                button("allow", false)
                                    .when(granted, |b| b.cursor_default().text_color(rgb(QUIET)))
                                    .child(if granted { "Allowed" } else { "Allow…" })
                                    .on_click(cx.listener(|_, _, _, cx| {
                                        permission::request();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        };
        #[cfg(not(target_os = "macos"))]
        let permission: Option<gpui::Div> = None;

        let place = if cfg!(target_os = "macos") { "menu bar ↗" } else { "tray ↘" };
        div()
            .size_full()
            .flex()
            .flex_col()
            .px(px(24.))
            .pt(px(24.))
            .pb(px(20.))
            .bg(rgb(BG))
            .font_family(UI_FONT)
            .text_size(px(14.))
            .text_color(rgb(TEXT))
            .child(div().mb(px(16.)).child(icon_svg("logo.svg", 24., ACCENT)))
            .child(shortcut)
            .child(login)
            .children(permission)
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(12.)).text_color(rgb(QUIET)).child(format!("Enquadre lives in your {place}")))
                    .child(
                        button("done", true)
                            .child("Done")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}

/// Runs the welcome window until it is closed. It marks itself shown at once, so a crash or a
/// closed window never brings it back on every launch.
pub fn run() {
    let _ = settings::update(|s| s.onboarded = true);
    // The switch starts on: a tray app that is gone after a restart looks broken.
    set_start_at_login(true);
    #[cfg(target_os = "linux")]
    let shortcuts = if crate::wayland::is_session() { Shortcuts::Command } else { Shortcuts::Global };
    #[cfg(not(target_os = "linux"))]
    let shortcuts = Shortcuts::Global;
    let height = 210.;
    #[cfg(target_os = "linux")]
    let height = if shortcuts == Shortcuts::Command { height + 70. } else { height };
    #[cfg(target_os = "macos")]
    let height = height + 70.;
    crate::editor_ui::application().run(move |cx: &mut App| {
        crate::editor_ui::init(cx);
        cx.on_window_closed(|cx| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(WIDTH), px(height)), cx);
        let options = gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions { title: Some("Enquadre".into()), ..Default::default() }),
            is_resizable: false,
            ..Default::default()
        };
        let _ = cx.open_window(options, |_, cx| {
            cx.new(|cx| Welcome {
                shortcuts,
                keys: cx.focus_handle(),
                problem: None,
                login: start_at_login(),
                flips: 0,
                #[cfg(target_os = "linux")]
                copied: false,
            })
        });
        cx.activate(true);
    });
}
