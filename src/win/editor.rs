//! The editor host: starting editor processes, handing them images, and placing their window.

use super::*;

pub(super) enum EditorCommand {
    Output {
        owner: HWND,
        image: RgbaImage,
        /// `None` copies; otherwise saves in that format.
        format: Option<Format>,
    },
}

pub(super) fn queue_editor(command: EditorCommand) -> bool {
    APP.with(|app| {
        app.borrow()
            .editor_commands
            .as_ref()
            .is_some_and(|sender| sender.try_send(command).is_ok())
    })
}

/// Starts an editor process that waits for an image on stdin, and lets it take the foreground
/// when its window opens (the tray owns the foreground while the capture screen is up).
pub(super) fn spawn_editor(arg: &std::ffi::OsStr) -> Option<std::process::Child> {
    let exe = std::env::current_exe().ok()?;
    let child = std::process::Command::new(exe)
        .arg(arg)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(child.id());
    }
    Some(child)
}

/// Starts the editor in the background as a capture begins, so GPUI has initialized by the
/// time Edit is clicked. When the capture ends any other way, `close` drops it: its stdin
/// closes without an image and it exits.
pub(super) fn prestart_editor() {
    if APP.with(|app| app.borrow().editor.is_none()) {
        let child = spawn_editor("--editor".as_ref());
        APP.with(|app| app.borrow_mut().editor = child);
    }
}

/// Hands `image` to the prestarted editor, or a new one.
pub(super) fn send_to_editor(image: RgbaImage, name: &str, anchor: POINT, previous: HWND) -> bool {
    let child = APP
        .with(|app| app.borrow_mut().editor.take())
        .or_else(|| spawn_editor("--editor".as_ref()));
    let Some(mut child) = child else {
        return false;
    };
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(child.id());
    }
    let handoff = Handoff {
        image,
        name: name.to_owned(),
        anchor: (anchor.x, anchor.y),
        previous: previous as isize,
    };
    // Dropping stdin after the write closes the pipe; the child keeps running on its own.
    child
        .stdin
        .take()
        .is_some_and(|mut stdin| handoff.write(&mut stdin).is_ok())
}

pub(super) fn restore_editor_focus() -> HWND {
    let previous = APP
        .with(|app| app.borrow_mut().editor_previous.take())
        .unwrap_or(null_mut());
    unsafe {
        if IsWindow(previous) != 0 {
            SetForegroundWindow(previous);
        }
    }
    previous
}

pub(super) fn editor_hwnd(window: &gpui::Window) -> HWND {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get() as HWND,
        _ => null_mut(),
    }
}

/// Start the native window and renderer while the capture is being selected.
fn prepare_editor(cx: &mut gpui::App) -> Result<(gpui::AnyWindowHandle, HWND), String> {
    use gpui::{AppContext, Bounds, px, size};
    let (width, height) = editor_ui::preferred_size((0, 0), 1.);
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let mut options = editor_ui::window_options(bounds);
    options.show = false;
    options.focus = false;
    let mut native = null_mut();
    let handle = cx.open_window(options, |window, cx| {
        native = editor_hwnd(window);
        cx.new(|_| gpui::Empty)
    }).map_err(|error| error.to_string())?;
    Ok((handle.into(), native))
}

fn editor_bounds(dimensions: (u32, u32), anchor: POINT) -> RECT {
    let scale = unsafe {
        let mut x = 96;
        let mut y = 96;
        GetDpiForMonitor(
            MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST),
            MDT_EFFECTIVE_DPI,
            &mut x,
            &mut y,
        );
        x as f32 / 96.
    };
    let (width, height) = editor_ui::preferred_size(dimensions, scale);
    centered(anchor, (width * scale) as i32, (height * scale) as i32)
}

fn populate_editor(image: RgbaImage, name: String, window: &mut gpui::Window, cx: &mut gpui::App) {
    let on_output: editor_ui::OutputHandler = std::rc::Rc::new(|image, format, window, _| {
        let owner = editor_hwnd(window);
        let queued = queue_editor(EditorCommand::Output { owner, image, format });
        if !queued {
            alert(owner, "Could not export the image.");
        }
        queued
    });
    let owner = editor_hwnd(window);
    let hooks = editor_ui::Hooks {
        output: on_output,
        paste: std::rc::Rc::new(|_| pixels::paste(null_mut())),
        copy_text: std::rc::Rc::new(move |text, _| pixels::copy_text(owner, &text)),
        store_prefs: std::rc::Rc::new(|line| {
            let _ = settings::update(|saved| saved.editor = Some(line));
        }),
        prefs: settings::load().editor,
    };
    window.replace_root(cx, |window, cx| editor_ui::EditorView::new(image, name.into(), hooks, window, cx));
}

fn place_editor(native: HWND, bounds: RECT) {
    use windows_sys::Win32::Graphics::Dwm::*;
    unsafe {
        // Settle the monitor DPI and measure its frame before rendering the image.
        SetWindowPos(native, null_mut(), bounds.left, bounds.top,
            bounds.right - bounds.left, bounds.bottom - bounds.top, SWP_NOZORDER | SWP_NOACTIVATE);
        let mut target = bounds;
        let mut outer = RECT::default();
        let mut visible = RECT::default();
        if GetWindowRect(native, &mut outer) != 0
            && DwmGetWindowAttribute(
                native,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                (&mut visible as *mut RECT).cast(),
                size_of::<RECT>() as u32,
            ) == 0
            && visible.right > visible.left && visible.bottom > visible.top
        {
            target.left -= visible.left - outer.left;
            target.top -= visible.top - outer.top;
            target.right += outer.right - visible.right;
            target.bottom += outer.bottom - visible.bottom;
        }
        SetWindowPos(native, null_mut(), target.left, target.top,
            target.right - target.left, target.bottom - target.top, SWP_NOZORDER | SWP_NOACTIVATE);
        let dark = 1i32;
        DwmSetWindowAttribute(
            native,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark as *const i32).cast(),
            size_of_val(&dark) as u32,
        );
    }
}

/// An editor process: opens one editor window for the image `handoff` delivers and exits when
/// it closes, or right away if no image comes.
pub(super) fn run_editor(handoff: async_channel::Receiver<Handoff>) {
    editor_ui::run(|cx| {
        // Resolve the editor's text styles while the capture is open. DirectWrite
        // otherwise creates four font faces while painting the first editor frame.
        for (family, weight) in [
            (editor_ui::UI_FONT, gpui::FontWeight::NORMAL),
            (editor_ui::UI_FONT, gpui::FontWeight::MEDIUM),
            (editor_ui::UI_FONT, gpui::FontWeight::SEMIBOLD),
            (editor_ui::MONO_FONT, gpui::FontWeight::NORMAL),
        ] {
            cx.text_system().resolve_font(&gpui::Font { weight, ..gpui::font(family) });
        }
        let prepared = prepare_editor(cx);
        let (sender, receiver) = async_channel::unbounded();
        APP.with(|app| app.borrow_mut().editor_commands = Some(sender));
        cx.on_window_closed(|cx| {
            restore_editor_focus();
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            let Ok(Handoff {
                image,
                name,
                anchor,
                previous,
            }) = handoff.recv().await
            else {
                let _ = cx.update(|cx| cx.quit());
                return;
            };
            APP.with(|app| app.borrow_mut().editor_previous = Some(previous as HWND));
            let anchor = POINT {
                x: anchor.0,
                y: anchor.1,
            };
            let opened = prepared.and_then(|(window, native)| {
                place_editor(native, editor_bounds(image.dimensions(), anchor));
                window.update(cx, |_, window, cx| populate_editor(image, name, window, cx))
                    .map_err(|error| error.to_string())?;
                unsafe {
                    // WM_SHOWWINDOW requests the freshly installed document from GPUI.
                    ShowWindow(native, SW_SHOW);
                    activate(native);
                }
                Ok(())
            });
            if let Err(error) = opened {
                let previous = restore_editor_focus();
                alert(previous, &format!("Could not open the editor. {error}"));
                let _ = cx.update(|cx| cx.quit());
            }
        })
        .detach();
        // Copy and Save run their Win32 dialogs and clipboard calls outside GPUI's event
        // dispatch, from this queue.
        cx.spawn(async move |_| {
            while let Ok(EditorCommand::Output { owner, image, format }) = receiver.recv().await {
                if unsafe { IsWindow(owner) } != 0 {
                    let done = match format {
                        Some(format) => save(owner, &image, format).map(Some),
                        None => copy(owner, &image).then_some(None),
                    };
                    if let Some(saved) = done {
                        after_capture(image, saved);
                    }
                }
            }
        })
        .detach();
    });
    for worker in std::mem::take(&mut *AFTER.lock().unwrap()) {
        let _ = worker.join();
    }
}
