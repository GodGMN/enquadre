//! Shortcut-to-capture-screen latency on Windows, measured from outside the tool under test.
//!
//!   enquadre-bench-latency <keys> <runs> [gap-ms]
//!   keys: "+"-joined names, for example ctrl+snapshot, win+shift+s, snapshot; or tray:<exe> to
//!   click that program's notification-area icon instead (for a tool that ignores synthetic keys);
//!   or physical:<key> to wait for a person to press that key on the real keyboard each run
//!
//! Each run waits for the primary display to go quiet, presses the shortcut with SendInput, and
//! waits for the tool's capture screen: a visible top-level window covering at least half of the
//! primary display that was not visible before the press. Many tools show a frozen copy of the
//! screen, which can look identical to the desktop, so the window, not a pixel change, says the
//! capture screen is up. The time ends at the present time of the first frame DWM shows after that
//! window appears (DXGI desktop duplication), so it includes the tool's first paint; both clocks are
//! QueryPerformanceCounter. A frame that changes a quarter of the screen also counts, for a tool
//! whose window was already visible. Escape then closes it. One JSON line per run goes to stdout.
use std::time::Duration;
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::Foundation::WPARAM;
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SetCursorPos, SetForegroundWindow, WM_CLOSE, WM_KEYDOWN, WM_KEYUP};
use windows::core::PWSTR;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx};
use windows::Win32::System::Threading::{PROCESS_VM_OPERATION, PROCESS_VM_READ};
use windows::Win32::UI::Controls::{TB_BUTTONCOUNT, TB_GETBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, SendMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP};
use windows::core::w;
use windows::core::{BOOL, Interface};

fn key(name: &str) -> VIRTUAL_KEY {
    match name {
        "ctrl" => VK_LCONTROL,
        "shift" => VK_LSHIFT,
        "alt" => VK_LMENU,
        "win" => VK_LWIN,
        "snapshot" => VK_SNAPSHOT,
        "escape" => VK_ESCAPE,
        "delete" => VK_DELETE,
        letter if letter.len() == 1 => VIRTUAL_KEY(letter.to_ascii_uppercase().as_bytes()[0] as u16),
        other => panic!("unknown key {other}"),
    }
}

/// Presses the keys in order and releases them in reverse, 80 ms later.
fn press(keys: &[VIRTUAL_KEY]) {
    let event = |vk: VIRTUAL_KEY, up: bool| {
        let mut flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
        if matches!(vk, VK_SNAPSHOT | VK_LWIN | VK_DELETE) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        // The scan code a real keyboard sends too, for tools that read it rather than the virtual key.
        let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16;
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, ..Default::default() } } }
    };
    // Held for a finger's length, not released in the same instant: a tool that polls key state
    // instead of waiting for key messages would never see a zero-length press.
    let down: Vec<INPUT> = keys.iter().map(|&k| event(k, false)).collect();
    let up: Vec<INPUT> = keys.iter().rev().map(|&k| event(k, true)).collect();
    unsafe { SendInput(&down, size_of::<INPUT>() as i32) };
    std::thread::sleep(Duration::from_millis(80));
    unsafe { SendInput(&up, size_of::<INPUT>() as i32) };
}

/// Visible top-level windows that cover at least half of the primary display.
fn large_windows(width: u32, height: u32) -> Vec<isize> {
    struct Search { width: i32, height: i32, min_area: i64, found: Vec<isize> }
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data.0 as *mut Search) };
        let mut r = RECT::default();
        if unsafe { IsWindowVisible(hwnd) }.as_bool() && unsafe { GetWindowRect(hwnd, &mut r) }.is_ok() {
            // Only the part on the primary display, which starts at (0, 0).
            let w = (r.right.min(search.width) - r.left.max(0)).max(0) as i64;
            let h = (r.bottom.min(search.height) - r.top.max(0)).max(0) as i64;
            if w * h >= search.min_area {
                search.found.push(hwnd.0 as isize);
            }
        }
        true.into()
    }
    let mut search = Search { width: width as i32, height: height as i32, min_area: width as i64 * height as i64 / 2, found: Vec::new() };
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&mut search as *mut Search as isize)) };
    search.found
}

/// "process.exe/WindowClass" for a window, so a run's log shows what counted as the capture screen.
fn describe(hwnd: isize) -> String {
    let hwnd = HWND(hwnd as *mut _);
    let mut class = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let mut exe = [0u16; 260];
    let mut len = exe.len() as u32;
    let path = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .ok()
        .and_then(|p| unsafe { QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(exe.as_mut_ptr()), &mut len) }.ok())
        .map(|_| String::from_utf16_lossy(&exe[..len as usize]))
        .unwrap_or_default();
    let name = path.rsplit('\\').next().unwrap_or("").to_string();
    format!("{name}/{}", String::from_utf16_lossy(&class[..n]))
}

/// A notification-area icon: the window that owns it, its id and the message Explorer sends it.
#[derive(Clone, Copy)]
struct TrayIcon { hwnd: HWND, id: u32, message: u32 }

/// Finds the notification-area icon owned by `exe` by reading Explorer's tray toolbars (the
/// promoted area and the overflow), whose buttons each carry the icon's registration data.
fn tray_icon(exe: &str) -> Option<TrayIcon> {
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        let notify = FindWindowExW(Some(tray), None, w!("TrayNotifyWnd"), None).ok()?;
        let pager = FindWindowExW(Some(notify), None, w!("SysPager"), None).ok()?;
        let promoted = FindWindowExW(Some(pager), None, w!("ToolbarWindow32"), None).ok();
        let overflow = FindWindowW(w!("NotifyIconOverflowWindow"), None).ok()
            .and_then(|o| FindWindowExW(Some(o), None, w!("ToolbarWindow32"), None).ok());
        for toolbar in [promoted, overflow].into_iter().flatten() {
            let mut pid = 0;
            GetWindowThreadProcessId(toolbar, Some(&mut pid));
            if std::env::var_os("TRAY_LIST").is_some() { eprintln!("toolbar pid {pid} buttons {}", SendMessageW(toolbar, TB_BUTTONCOUNT, None, None).0); }
            let explorer = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ, false, pid).ok()?;
            // TBBUTTON on 64-bit Explorer is 32 bytes; dwData (offset 16) points to the icon's
            // TRAYDATA: the owner window (8 bytes), its id and its callback message (4 bytes each).
            let remote = VirtualAllocEx(explorer, None, 32, MEM_COMMIT, PAGE_READWRITE);
            let count = SendMessageW(toolbar, TB_BUTTONCOUNT, None, None).0 as usize;
            let mut found = None;
            for i in 0..count {
                SendMessageW(toolbar, TB_GETBUTTON, Some(WPARAM(i)), Some(LPARAM(remote as isize)));
                let mut button = [0u8; 32];
                let mut data = [0u8; 16];
                let read = |at: usize, into: &mut [u8]| ReadProcessMemory(explorer, at as *const _, into.as_mut_ptr() as *mut _, into.len(), None).is_ok();
                if !read(remote as usize, &mut button) { continue }
                let tray_data = u64::from_le_bytes(button[16..24].try_into().unwrap()) as usize;
                if tray_data == 0 || !read(tray_data, &mut data) { continue }
                let hwnd = HWND(u64::from_le_bytes(data[0..8].try_into().unwrap()) as *mut _);
                if std::env::var_os("TRAY_LIST").is_some() {
                    let mut owner = 0;
                    GetWindowThreadProcessId(hwnd, Some(&mut owner));
                    eprintln!("tray {i}: {} pid={owner} hwnd={:x}", describe(hwnd.0 as isize), hwnd.0 as usize);
                }
                if describe(hwnd.0 as isize).split('/').next().is_some_and(|n| n.eq_ignore_ascii_case(exe)) {
                    found = Some(TrayIcon {
                        hwnd,
                        id: u32::from_le_bytes(data[8..12].try_into().unwrap()),
                        message: u32::from_le_bytes(data[12..16].try_into().unwrap()),
                    });
                    break;
                }
            }
            let _ = VirtualFreeEx(explorer, remote, 0, MEM_RELEASE);
            if found.is_some() { return found }
        }
        None
    }
}

/// Sends the icon the left click Explorer would forward (the classic notification format:
/// wParam the icon id, lParam the mouse message).
fn click(icon: TrayIcon) {
    for message in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
        let _ = unsafe { PostMessageW(Some(icon.hwnd), icon.message, WPARAM(icon.id as usize), LPARAM(message as isize)) };
    }
}

/// The QueryPerformanceCounter time of the last physical (not injected) press of PHYSICAL_KEY,
/// recorded by a low-level keyboard hook the moment Windows delivers the key.
static PHYSICAL_PRESS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static PHYSICAL_KEY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, KBDLLHOOKSTRUCT, LLKHF_INJECTED, WM_SYSKEYDOWN};
    if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if event.vkCode == PHYSICAL_KEY.load(std::sync::atomic::Ordering::Relaxed) && (event.flags.0 & LLKHF_INJECTED.0) == 0 {
            PHYSICAL_PRESS.store(now(), std::sync::atomic::Ordering::SeqCst);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Installs the hook on its own thread, which pumps the messages the hook needs.
fn watch_physical(vk: VIRTUAL_KEY) {
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, SetWindowsHookExW, WH_KEYBOARD_LL};
    PHYSICAL_KEY.store(vk.0 as u32, std::sync::atomic::Ordering::Relaxed);
    std::thread::spawn(|| unsafe {
        let _hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0).expect("keyboard hook");
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
    });
}

/// Puts the harness's own console in front and reports whether it got there. A key such as Delete
/// reaches the focused window when the tool under test lets it through; it must land here, never in
/// a document or a file list.
fn focus_own_console() -> bool {
    use windows::Win32::System::Console::GetConsoleWindow;
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe {
        let console = GetConsoleWindow();
        if console.0.is_null() { return false }
        // Windows lets a process take the foreground after it receives input; a tap of Alt counts.
        let alt = |up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_MENU, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
        SendInput(&[alt(false), alt(true)], size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(console);
        std::thread::sleep(Duration::from_millis(50));
        GetForegroundWindow() == console
    }
}

fn now() -> i64 {
    let mut t = 0;
    unsafe { QueryPerformanceCounter(&mut t).unwrap() };
    t
}

/// Waits for the next frame and returns (present time, changed area in pixels); None on timeout.
/// Pointer-only updates have a present time of 0 and count as no change.
fn next_frame(dup: &IDXGIOutputDuplication, timeout_ms: u32) -> Option<(i64, u64)> {
    let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
    let mut resource = None;
    unsafe { dup.AcquireNextFrame(timeout_ms, &mut info, &mut resource) }.ok()?;
    let mut area = 0u64;
    if info.LastPresentTime != 0 && info.TotalMetadataBufferSize > 0 {
        let mut rects = vec![RECT::default(); info.TotalMetadataBufferSize as usize / size_of::<RECT>() + 1];
        let mut used = 0u32;
        let bytes = (rects.len() * size_of::<RECT>()) as u32;
        if unsafe { dup.GetFrameDirtyRects(bytes, rects.as_mut_ptr(), &mut used) }.is_ok() {
            for r in &rects[..used as usize / size_of::<RECT>()] {
                area += ((r.right - r.left).max(0) as u64) * ((r.bottom - r.top).max(0) as u64);
            }
        }
    }
    let _ = unsafe { dup.ReleaseFrame() };
    Some((info.LastPresentTime, area))
}

fn main() -> windows::core::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let tray = if let Some(raw) = args[1].strip_prefix("trayraw:") {
        // trayraw:<hwnd>:<id>:<message>, all hex: an icon found with TRAY_LIST=1.
        let v: Vec<usize> = raw.split(':').map(|x| usize::from_str_radix(x, 16).expect("hex")).collect();
        Some(TrayIcon { hwnd: HWND(v[0] as *mut _), id: v[1] as u32, message: v[2] as u32 })
    } else {
        args[1].strip_prefix("tray:").map(|exe| tray_icon(exe).expect("that program's tray icon"))
    };
    // run:<exe>: launch the program again (a running single-instance tool takes that as "capture").
    let launch = args[1].strip_prefix("run:").map(str::to_string);
    let physical = args[1].strip_prefix("physical:").map(key);
    if let Some(vk) = physical {
        watch_physical(vk);
        eprintln!("press the key now, once per run; the harness presses Escape after each");
    }
    let keys: Vec<VIRTUAL_KEY> = if tray.is_some() || launch.is_some() || physical.is_some() { Vec::new() } else { args[1].split('+').map(key).collect() };
    let runs: usize = args[2].parse().expect("runs");
    let gap = Duration::from_millis(args.get(3).map_or(1500, |g| g.parse().expect("gap-ms")));

    let (dup, width, height) = unsafe {
        // The primary display: the output whose desktop rectangle starts at (0, 0).
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let mut found = None;
        'adapters: for a in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(a) else { break };
            for o in 0.. {
                let Ok(output) = adapter.EnumOutputs(o) else { break };
                let desc = output.GetDesc()?;
                if desc.AttachedToDesktop.as_bool() && desc.DesktopCoordinates.left == 0 && desc.DesktopCoordinates.top == 0 {
                    found = Some((adapter, output));
                    break 'adapters;
                }
            }
        }
        let (adapter, output) = found.expect("a primary display");
        let mut device = None;
        D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(&mut device), None, None)?;
        let dup = output.cast::<IDXGIOutput1>()?.DuplicateOutput(&device.unwrap())?;
        let mode = dup.GetDesc().ModeDesc;
        (dup, mode.Width, mode.Height)
    };
    let mut frequency = 0;
    unsafe { QueryPerformanceFrequency(&mut frequency)? };
    // The pointer rests mid-screen, as a person's would; tools that snap to windows see the desktop.
    unsafe { SetCursorPos(width as i32 / 2, height as i32 / 2)? };
    let threshold = width as u64 * height as u64 / 4;

    for run in 0..runs {
        // Quiet: no large change for 400 ms (small ones, such as a clock or a caret, don't count),
        // so the overlay of the last run is gone; give up waiting after 5 s.
        let start = now();
        let mut calm = now();
        while (now() - calm) * 1000 / frequency < 400 && (now() - start) * 1000 / frequency < 5000 {
            if let Some((present, area)) = next_frame(&dup, 50)
                && present != 0
                && area >= threshold
            {
                calm = now();
            }
        }
        let before = large_windows(width, height);
        if keys.contains(&VK_DELETE) && !focus_own_console() {
            println!("{{\"run\":{run},\"skipped\":\"console not in front\"}}");
            continue;
        }
        let mut pressed = now();
        if physical.is_some() {
            // Wait (up to 2 minutes) for the person's next press; time from when it arrived.
            PHYSICAL_PRESS.store(0, std::sync::atomic::Ordering::SeqCst);
            let waited = now();
            while PHYSICAL_PRESS.load(std::sync::atomic::Ordering::SeqCst) == 0 && (now() - waited) / frequency < 120 {
                std::thread::sleep(Duration::from_millis(1));
            }
            pressed = PHYSICAL_PRESS.load(std::sync::atomic::Ordering::SeqCst);
            if pressed == 0 { break }
        }
        match (&tray, &launch) {
            (Some(icon), _) => click(*icon),
            (_, Some(exe)) => { let _ = std::process::Command::new(exe).spawn(); }
            _ if physical.is_some() => {}
            _ => press(&keys),
        }
        let mut result = None;
        let mut shown: Option<i64> = None;
        let mut window = String::new();
        while (now() - pressed) * 1000 / frequency < 5000 {
            if shown.is_none() && let Some(w) = large_windows(width, height).into_iter().find(|w| !before.contains(w)) {
                shown = Some(now());
                window = describe(w);
            }
            match next_frame(&dup, 1) {
                // Nothing reacts to a key in under 15 ms: an earlier frame is left over from before the press.
                Some((present, area)) if present > pressed + frequency * 15 / 1000 && (area >= threshold || shown.is_some_and(|s| present >= s)) => {
                    result = Some((present - pressed) as f64 * 1000.0 / frequency as f64);
                    break;
                }
                // The window is up but DWM shows no new frame (its pixels match the desktop): the
                // capture screen is on screen as soon as it is shown.
                _ if shown.is_some_and(|s| (now() - s) * 1000 / frequency > 250) => {
                    result = Some((shown.unwrap() - pressed) as f64 * 1000.0 / frequency as f64);
                    break;
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(400));
        press(&[VK_ESCAPE]);
        // Make sure the capture screen is really gone before the next run: an overlay left open
        // keeps redrawing and would answer the next press at once. Escape goes to the focused
        // window, which is not always the overlay, so send it to the overlay itself, then ask it
        // to close.
        let mut closed = "escape";
        for attempt in 0..30 {
            std::thread::sleep(Duration::from_millis(100));
            let left: Vec<isize> = large_windows(width, height).into_iter().filter(|w| !before.contains(w)).collect();
            if left.is_empty() {
                break;
            }
            for w in left {
                let hwnd = HWND(w as *mut _);
                unsafe {
                    if attempt == 5 {
                        closed = "posted-escape";
                        let _ = SetForegroundWindow(hwnd);
                        let _ = PostMessageW(Some(hwnd), WM_KEYDOWN, WPARAM(VK_ESCAPE.0 as usize), LPARAM(0));
                        let _ = PostMessageW(Some(hwnd), WM_KEYUP, WPARAM(VK_ESCAPE.0 as usize), LPARAM(0));
                    } else if attempt == 15 {
                        closed = "wm-close";
                        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    } else if attempt == 29 {
                        closed = "still-open";
                    }
                }
            }
        }
        match result {
            Some(ms) => println!("{{\"run\":{run},\"ms\":{ms:.1},\"window\":\"{window}\",\"closed\":\"{closed}\"}}"),
            None => println!("{{\"run\":{run},\"miss\":true,\"window\":\"{window}\",\"closed\":\"{closed}\"}}"),
        }
        std::thread::sleep(gap);
    }
    Ok(())
}
