"""Add QPC milestones only to the disposable profiling checkout."""
from pathlib import Path
from profile import instrument

mark = r'''
fn profile_mark(stage: &str) {
    use std::{fs::File, io::Write, sync::{Mutex, OnceLock}};
    unsafe extern "system" { fn QueryPerformanceCounter(value: *mut i64) -> i32; }
    let mut tick = 0;
    unsafe { QueryPerformanceCounter(&mut tick); }
    static LOG: OnceLock<Mutex<File>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let dir = std::path::PathBuf::from(std::env::var_os("ENQUADRE_PROFILE_DIR").unwrap());
        Mutex::new(File::create(dir.join(format!("{}.log",std::process::id()))).unwrap())
    });
    writeln!(log.lock().unwrap(), "{tick} {stage}").unwrap();
}
'''
instrument('src/main.rs',[('#[cfg(windows)]\nfn main() {',mark+'\n#[cfg(windows)]\nfn main() {\n    profile_mark("main");')])
instrument('src/win/overlay.rs',[
    ('pub(super) fn selection_action(hwnd: HWND, action: Action) {','pub(super) fn selection_action(hwnd: HWND, action: Action) {\n    crate::profile_mark("selection");'),
    ('if send_to_editor(image, crate::protocol::CAPTURE, anchor, previous) {','crate::profile_mark("cropped");\n        if send_to_editor(image, crate::protocol::CAPTURE, anchor, previous) {\n            crate::profile_mark("sent");'),
    ('close(hwnd, false);\n        } else {','close(hwnd, false);\n            crate::profile_mark("overlay_closed");\n        } else {')])
instrument('src/win/editor.rs',[
    ('APP.with(|app| app.borrow_mut().editor_previous = Some(previous as HWND));','crate::profile_mark("handoff");\n            APP.with(|app| app.borrow_mut().editor_previous = Some(previous as HWND));'),
    ('native = editor_hwnd(window);','crate::profile_mark("window_created");\n        native = editor_hwnd(window);'),
    ('Ok(Ok((native, bounds))) => show_editor(native, bounds),','Ok(Ok((native, bounds))) => { show_editor(native, bounds); crate::profile_mark("window_shown"); },')])
instrument('src/editor_ui.rs',[
    ('let fonts = std::thread::spawn(crate::fonts::editor_faces);','crate::profile_mark("gui_start");\n    let fonts = std::thread::spawn(crate::fonts::editor_faces);'),
    ('gpui::Application::new().with_assets(Assets).run(move |cx| {','gpui::Application::new().with_assets(Assets).run(move |cx| {\n        crate::profile_mark("gui_created");'),
    ('.expect("bundled fonts are valid");', '.expect("bundled fonts are valid");\n        crate::profile_mark("gui_ready");'),
    ('let frame = self.image_frame();','let frame = self.image_frame();\n        crate::profile_mark("image_ready");'),
    ('eprintln!("Could not paint the editor image: {error}");\n                }','eprintln!("Could not paint the editor image: {error}");\n                }\n                crate::profile_mark("paint_submitted");')])
instrument('src/win/editor.rs',[
    ('// A hidden window or one on a different monitor', '''crate::profile_mark("place_start");
        let mut frame = RECT::default();
        DwmGetWindowAttribute(native, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&mut frame as *mut RECT).cast(), size_of::<RECT>() as u32);
        crate::profile_mark(&format!("frame-{}-{}-{}-{}_wanted-{}-{}-{}-{}_visible-{}",frame.left,frame.top,frame.right,frame.bottom,bounds.left,bounds.top,bounds.right,bounds.bottom,IsWindowVisible(native)));
        // A hidden window or one on a different monitor'''),
    ('let mut target = bounds;','crate::profile_mark("moved");\n        let mut target = bounds;'),
    ('SetWindowPos(native, null_mut(), target.left, target.top,','crate::profile_mark("frame_measured");\n        SetWindowPos(native, null_mut(), target.left, target.top,'),
    ('let dark = 1i32;', 'crate::profile_mark("sized");\n        let dark = 1i32;'),
    ('        activate(native);','        crate::profile_mark("dark_mode_set");\n        activate(native);')])
gpu='vendor/gpui/src/platform/windows/directx_renderer.rs'
gpu_mark=mark.replace('format!("{}.log",std::process::id())','format!("gpu-{}.log",std::process::id())')
instrument(gpu,[
    ('pub(crate) const DISABLE_DIRECT_COMPOSITION:',gpu_mark+'\npub(crate) const DISABLE_DIRECT_COMPOSITION:'),
    ('let atlas = Arc::new(DirectXAtlas::new(', 'profile_mark("renderer_start");\n        let atlas = Arc::new(DirectXAtlas::new('),
    ('self.resources = DirectXResources::new(', 'profile_mark("first_swap_chain");\n            self.resources = DirectXResources::new('),
    ('self.resources.render_target_view = render_target_view;', 'profile_mark("resized_swap_chain");\n        self.resources.render_target_view = render_target_view;'),
    ('let pipelines = DirectXRenderPipelines::new(&devices.device, &directx_devices.draw_programs)\n','profile_mark("globals_ready");\n        let pipelines = DirectXRenderPipelines::new(&devices.device, &directx_devices.draw_programs)\n'),
    ('        Ok(DirectXRenderer {','        profile_mark("composition_ready");\n        Ok(DirectXRenderer {'),
    ('self.resources.width = width;', 'profile_mark(&format!("resized-{}x{}-to-{}x{}",self.resources.width,self.resources.height,width,height));\n        self.resources.width = width;'),
    ('fn present(&mut self) -> Result<()> {', 'fn present(&mut self) -> Result<()> {\n        profile_mark("first_or_later_present_enter");'),
    ('result.ok().context("Presenting swap chain failed")','profile_mark("present_exit");\n        result.ok().context("Presenting swap chain failed")')])
native='vendor/gpui/src/platform/windows/window.rs'
window_mark=mark.replace('format!("{}.log",std::process::id())','format!("window-{}.log",std::process::id())')
instrument(native,[
    ('pub struct WindowsWindowState {', window_mark+'\npub struct WindowsWindowState {'),
    ('let initial_bounds = display.window_bounds(params.bounds);','profile_mark("native_create_start");\n        let initial_bounds = display.window_bounds(params.bounds);'),
    ('register_drag_drop(&this)?;', 'profile_mark("native_created");\n        register_drag_drop(&this)?;\n        profile_mark("drop_registered");'),
    ('configure_dwm_dark_mode(hwnd, appearance);','configure_dwm_dark_mode(hwnd, appearance);\n        profile_mark("native_theme_applied");'),
    ('if params.show {','profile_mark("placement_ready");\n        if params.show {'),
    ('Ok(Self(this))','profile_mark("native_placement_applied");\n        Ok(Self(this))'),
    ('let hwnd = self.0.hwnd;\n\n        match background_appearance','profile_mark("background_start");\n        let hwnd = self.0.hwnd;\n\n        match background_appearance'),
])
font='vendor/gpui/src/platform/windows/direct_write.rs'
font_mark=mark.replace('format!("{}.log",std::process::id())','format!("font-{}.log",std::process::id())')
instrument(font,[
    ('struct DirectWriteComponent {',font_mark+'\nstruct DirectWriteComponent {'),
    ('let font_id = lock.select_font(font);', 'profile_mark(&format!("font-start-{}-{}",font.family,font.weight.0));\n            let font_id = lock.select_font(font);\n            profile_mark(&format!("font-ready-{}-{}",font.family,font.weight.0));'),
])
harness = Path('bench/latency/src/main.rs')
field = r'\"answered\":{answered}'
instrument(harness, [(field, field+r',\"asked_qpc\":{asked},\"window_qpc\":{observed},\"qpc_frequency\":{frequency}'), ('let Some((_, window)) = shown else {','let Some((observed, window)) = shown else {')])
