//! The capture shortcut: registering it, naming it, and the dialog that changes it.

use super::*;

/// Ctrl+Print Screen, ShareX's region-capture key. Bare Print Screen is the classic choice
/// (Greenshot, Lightshot), but since Windows 11 23H2 it opens the Snipping Tool by default and a
/// registered hotkey on it silently never fires; Ctrl+Print Screen always reaches us.
pub(crate) const DEFAULT_KEY: (u32, u32) = (MOD_CONTROL, VK_SNAPSHOT as u32);
pub(super) const MAIN_HOTKEY: i32 = 1;
/// Hotkey ids of the quick shortcuts.
pub(super) const COPY_HOTKEY: i32 = 10;
pub(super) const SAVE_HOTKEY: i32 = 11;

/// The capture a hotkey id starts.
pub(super) fn trigger_of(id: i32) -> settings::Trigger {
    match id {
        COPY_HOTKEY => settings::Trigger::Copy,
        SAVE_HOTKEY => settings::Trigger::Save,
        _ => settings::Trigger::Main,
    }
}

/// Registers the quick shortcuts the settings give a key of their own, replacing earlier
/// registrations. Returns why one couldn't be registered, if one couldn't.
fn register_quick(main: (u32, u32)) -> Option<String> {
    let tray = APP.with(|app| app.borrow().tray);
    let mut saved = settings::load();
    saved.shortcut = Some(main);
    let mut problem = None;
    for (id, trigger, quick, name) in [
        (COPY_HOTKEY, settings::Trigger::Copy, saved.quick_copy, "quick-copy"),
        (SAVE_HOTKEY, settings::Trigger::Save, saved.quick_save, "quick-save"),
    ] {
        unsafe { UnregisterHotKey(tray, id) };
        if quick != settings::Quick::Own {
            continue;
        }
        let Some(keys) = crate::settings_ui::quick_accelerator(&saved, trigger) else { continue };
        let label = crate::settings_ui::hotkey_label(&keys);
        let registered = crate::settings_ui::to_virtual_key(&keys)
            .is_some_and(|(mods, key)| unsafe { RegisterHotKey(tray, id, mods | MOD_NOREPEAT, key) } != 0);
        if !registered {
            problem = Some(format!("The {name} shortcut {label} is taken by Windows or another app."));
        }
    }
    problem
}

/// Releases every shortcut on the first shortcut-editing window, so existing keys can be chosen.
pub(super) fn begin_shortcut_edit() {
    let Some(tray) = APP.with(|app| {
        let mut app = app.borrow_mut();
        app.shortcut_windows += 1;
        (app.shortcut_windows == 1).then(|| {
            app.shortcut = None;
            app.tray
        })
    }) else {
        return;
    };
    unsafe {
        UnregisterHotKey(tray, MAIN_HOTKEY);
        UnregisterHotKey(tray, COPY_HOTKEY);
        UnregisterHotKey(tray, SAVE_HOTKEY);
    }
}

/// Takes the shortcuts back after the last shortcut-editing window closes, using the saved keys.
pub(super) fn end_shortcut_edit() {
    let last = APP.with(|app| {
        let mut app = app.borrow_mut();
        if app.shortcut_windows == 0 {
            return false;
        }
        app.shortcut_windows -= 1;
        app.shortcut_windows == 0
    });
    if !last {
        return;
    }
    let key = settings::load().shortcut.unwrap_or(DEFAULT_KEY);
    // `register` also registers the quick shortcuts, which derive from the main one.
    if !register(key) {
        notify(&format!("The capture shortcut {} is taken. Choose another from the tray menu.", shortcut_name(key)));
    }
}

pub(super) fn register(key: (u32, u32)) -> bool {
    let tray = APP.with(|app| app.borrow().tray);
    if unsafe { RegisterHotKey(tray, MAIN_HOTKEY, key.0 | MOD_NOREPEAT, key.1) } == 0 {
        return false;
    }
    APP.with(|app| app.borrow_mut().shortcut = Some(key));
    // Derive quick shortcuts from the key that was just registered.
    if let Some(problem) = register_quick(key) {
        notify(&problem);
    }
    true
}

/// The keys of a shortcut as shown on key caps: modifiers in Windows' usual order, then the key.
pub(super) fn shortcut_parts((mods, key): (u32, u32)) -> Vec<String> {
    let mut parts: Vec<String> = [
        (MOD_CONTROL, "Ctrl"),
        (MOD_ALT, "Alt"),
        (MOD_SHIFT, "Shift"),
        (MOD_WIN, "Win"),
    ]
    .into_iter()
    .filter(|(flag, _)| mods & flag != 0)
    .map(|(_, name)| name.to_owned())
    .collect();
    let scan = unsafe { MapVirtualKeyW(key, MAPVK_VK_TO_VSC_EX) };
    let mut name = [0u16; 40];
    let length = unsafe {
        GetKeyNameTextW(
            ((scan & 0xff) << 16 | u32::from(scan > 255) << 24) as i32,
            name.as_mut_ptr(),
            40,
        )
    };
    parts.push(if length > 0 {
        String::from_utf16_lossy(&name[..length as usize])
    } else if key == VK_SNAPSHOT as u32 {
        // GetKeyNameText has no name for Print Screen on some layouts.
        "Print Screen".to_owned()
    } else {
        format!("Key {key}")
    });
    parts
}

pub(super) fn shortcut_name(shortcut: (u32, u32)) -> String {
    shortcut_parts(shortcut).join("+")
}

pub(super) fn choose_shortcut(previous: HWND) {
    if !idle() {
        return;
    }
    APP.with(|app| {
        let mut app = app.borrow_mut();
        app.shortcut_initial = app.shortcut
            .unwrap_or_else(|| settings::load().shortcut.unwrap_or(DEFAULT_KEY));
        app.draft = None;
        app.problem = None;
        app.hot = None;
    });
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p);
    }
    let hwnd = unsafe {
        window(
            SHORTCUT,
            w!("Capture shortcut"),
            WS_POPUP,
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            centered(
                p,
                dip_at(p, chrome::DIALOG.0 as i32),
                dip_at(p, chrome::DIALOG.1 as i32),
            ),
        )
    };
    if hwnd.is_null() {
        return;
    }
    begin_shortcut_edit();
    unsafe {
        // Rounded corners on Windows 11; ignored on Windows 10.
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&round as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
    }
    show(hwnd, previous);
}

pub(super) fn close_shortcut(hwnd: HWND) {
    close(hwnd, true);
    end_shortcut_edit();
}

/// Why `combo` can't be the capture shortcut, if it can't.
fn shortcut_problem(hwnd: HWND, (mods, key): (u32, u32)) -> Option<String> {
    let typing = (0x30..=0x5a).contains(&key)
        || [VK_TAB, VK_RETURN, VK_SPACE, VK_BACK].contains(&(key as u16));
    if mods == 0 && typing {
        return Some("Add Ctrl, Alt, Shift or Win: that key is needed for typing.".to_owned());
    }
    // Try it under a spare id: registration is the only way to know whether Windows or another
    // app already owns the combination.
    unsafe {
        if RegisterHotKey(hwnd, 99, mods | MOD_NOREPEAT, key) == 0 {
            return Some(format!(
                "{} is taken by Windows or another app.",
                shortcut_name((mods, key))
            ));
        }
        UnregisterHotKey(hwnd, 99);
    }
    None
}

pub(super) fn set_draft(hwnd: HWND, combo: (u32, u32)) {
    let problem = shortcut_problem(hwnd, combo);
    APP.with(|app| {
        let mut app = app.borrow_mut();
        app.draft = Some(combo);
        app.problem = problem;
    });
    repaint(hwnd);
}

/// A key pressed in the shortcut dialog: Enter saves, Tab and Space work the buttons, and any
/// other combination becomes the draft shortcut.
pub(super) fn shortcut_key(hwnd: HWND, key: u32) {
    if [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].contains(&(key as u16)) {
        return;
    }
    let modifiers = [
        (VK_SHIFT, MOD_SHIFT),
        (VK_CONTROL, MOD_CONTROL),
        (VK_MENU, MOD_ALT),
        (VK_LWIN, MOD_WIN),
        (VK_RWIN, MOD_WIN),
    ]
    .into_iter()
    .fold(0, |mods, (vk, flag)| mods | if held(vk) { flag } else { 0 });
    if modifiers == 0 {
        let focus = APP.with(|app| app.borrow().focus);
        match key as u16 {
            VK_RETURN => return dialog_action(hwnd, focus.unwrap_or(2)),
            VK_TAB => return cycle_focus(hwnd, 3),
            VK_SPACE if focus.is_some() => return dialog_action(hwnd, focus.unwrap_or(2)),
            _ => {}
        }
    }
    set_draft(hwnd, (modifiers, key));
}

/// Reset (0), Cancel (1) or Save (2).
pub(super) fn dialog_action(hwnd: HWND, id: usize) {
    match id {
        0 => set_draft(hwnd, DEFAULT_KEY),
        1 => close_shortcut(hwnd),
        _ => {
            let (draft, problem) = APP.with(|app| {
                let app = app.borrow();
                (app.draft, app.problem.clone())
            });
            let Some(draft) = draft.filter(|_| problem.is_none()) else {
                return;
            };
            if let Some(problem) = shortcut_problem(hwnd, draft) {
                APP.with(|app| app.borrow_mut().problem = Some(problem));
                repaint(hwnd);
                return;
            }
            if let Err(error) = settings::update(|saved| saved.shortcut = Some(draft)) {
                alert(
                    hwnd,
                    &format!("Could not save the shortcut. {error}"),
                );
                return;
            }
            close_shortcut(hwnd);
        }
    }
}

/// Mouse over the shortcut dialog's buttons.
pub(super) fn dialog_pointer(hwnd: HWND, phase: u32, p: Point) {
    let scale = dpi_scale(hwnd);
    let hit = chrome::dialog_buttons().iter().position(|&(x, y, w, h)| {
        contains(
            rect(
                (x * scale) as i32,
                (y * scale) as i32,
                (w * scale) as i32,
                (h * scale) as i32,
            ),
            p,
        )
    });
    let clicked = APP.with(|app| {
        let mut app = app.borrow_mut();
        app.hot = hit;
        match phase {
            WM_LBUTTONDOWN => {
                app.pressed = hit;
                None
            }
            WM_LBUTTONUP => app.pressed.take().filter(|&id| Some(id) == hit),
            _ => None,
        }
    });
    repaint(hwnd);
    if let Some(id) = clicked {
        dialog_action(hwnd, id);
    }
}
