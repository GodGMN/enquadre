"""Instrument only the disposable checkout used by the hosted profiling job."""
from pathlib import Path
import ctypes
import json
import os
import struct
import subprocess
import sys
import time
from tempfile import TemporaryDirectory

def instrument(path, substitutions):
    p=Path(path)
    text=p.read_text(encoding="utf-8")
    for before, after in substitutions:
        assert text.count(before)==1, (path, before, text.count(before))
        text=text.replace(before,after)
    p.write_text(text,encoding="utf-8")

def build():
    mark=r'''
#[cfg(windows)]
pub fn profile_mark(name: &str) {
    use std::{fs::File, io::Write, sync::{Mutex, OnceLock}};
    unsafe extern "system" { fn QueryPerformanceCounter(value: *mut i64) -> i32; }
    let mut tick = 0;
    unsafe { QueryPerformanceCounter(&mut tick); }
    static LOG: OnceLock<Mutex<File>> = OnceLock::new();
    let log = LOG.get_or_init(|| Mutex::new(File::create(std::env::var_os("ENQUADRE_PROFILE_LOG").unwrap()).unwrap()));
    writeln!(log.lock().unwrap(), "{tick} {name}").unwrap();
}
'''
    instrument('src/main.rs',[('#[cfg(windows)]\nfn main() {',mark+'\n#[cfg(windows)]\nfn main() {\n    profile_mark("main");')])
    instrument('src/win/editor.rs',[
      ('editor_ui::application().run(|cx| {','crate::profile_mark("gpui_start");\n    let app = editor_ui::application();\n    crate::profile_mark("gpui_created");\n    app.run(|cx| {\n        crate::profile_mark("app_ready");'),
      ('editor_ui::init(cx);','editor_ui::init(cx);\n        crate::profile_mark("fonts_ready");'),
      ('APP.with(|app| app.borrow_mut().editor_previous = Some(previous as HWND));','crate::profile_mark("handoff_ready");\n            APP.with(|app| app.borrow_mut().editor_previous = Some(previous as HWND));'),
      ('native = editor_hwnd(window);','crate::profile_mark("window_created");\n        native = editor_hwnd(window);'),
      ('Ok((native, bounds))) => show_editor(native, bounds),','Ok((native, bounds))) => { show_editor(native, bounds); crate::profile_mark("window_shown"); },')])
    instrument('src/editor_ui.rs',[
      ('let frame = self.image_frame();','let frame = self.image_frame();\n        crate::profile_mark("image_ready");'),
      ('if let Err(error) = window.paint_image(bounds, Default::default(), frame, 0, false) {','crate::profile_mark("paint_start");\n                if let Err(error) = window.paint_image(bounds, Default::default(), frame, 0, false) {'),
      ('eprintln!("Could not paint the editor image: {error}");\n                }','eprintln!("Could not paint the editor image: {error}");\n                }\n                crate::profile_mark("paint_submitted");')])
    subprocess.run(['cargo','rustc','--profile','dist','--locked','--target','x86_64-pc-windows-msvc','--','-C','link-arg=/MAP:editor.map'],check=True)

def clock():
    t=ctypes.c_longlong(); ctypes.windll.kernel32.QueryPerformanceCounter(ctypes.byref(t));return t.value

def run():
    freq=ctypes.c_longlong();ctypes.windll.kernel32.QueryPerformanceFrequency(ctypes.byref(freq))
    exe=Path('target/x86_64-pc-windows-msvc/dist/Enquadre.exe').resolve()
    out=Path('profile-results');out.mkdir(exist_ok=True)
    (out/'frequency.txt').write_text(str(freq.value))
    name=b'Capture'; shape=struct.pack('<iiqI',500,400,0,len(name))+name+struct.pack('<II',576,324)+bytes([107,34,237,255])*(576*324)
    with TemporaryDirectory() as td:
        env={**os.environ,'ENQUADRE_SETTINGS_DIR':td}
        for i in range(6):
            log=(out/f'trial-{i}.log').resolve()
            env['ENQUADRE_PROFILE_LOG']=str(log)
            start=clock()
            with (out/f'error-{i}.log').open('wb') as err:
                p=subprocess.Popen([exe,'--editor'],env=env,stdin=subprocess.PIPE,stdout=err,stderr=err)
                try:
                    deadline=time.time()+12
                    def trace():return log.read_text() if log.exists() else ''
                    while 'fonts_ready' not in trace() and p.poll() is None and time.time()<deadline: time.sleep(.005)
                    if 'fonts_ready' in trace():
                        time.sleep(.3)
                        asked=clock()
                        p.stdin.write(shape);p.stdin.close()
                        while 'paint_submitted' not in trace() and p.poll() is None and time.time()<deadline:time.sleep(.005)
                    else: asked=None
                    (out/f'host-{i}.json').write_text(json.dumps({'spawn':start,'send_image':asked,'exit':p.poll()}))
                    print(i,trace(),flush=True)
                finally:
                    if p.poll() is None:p.kill()
                    p.wait()
            if 'paint_submitted' not in trace():break

if __name__=='__main__': {'build':build,'run':run}[sys.argv[1]]()
