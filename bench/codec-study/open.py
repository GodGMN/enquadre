"""Exercise the released Windows executable's positional file-open entry point."""
import ctypes
from ctypes import wintypes
import json, os, subprocess, sys, tempfile, time
from pathlib import Path

user = ctypes.windll.user32
user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
user.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
user.IsWindowVisible.argtypes = [wintypes.HWND]

def windows(pid):
    classes = []
    @ctypes.WINFUNCTYPE(wintypes.BOOL,wintypes.HWND,wintypes.LPARAM)
    def visit(hwnd, _):
        owner = wintypes.DWORD(); user.GetWindowThreadProcessId(hwnd,ctypes.byref(owner))
        if owner.value == pid and user.IsWindowVisible(hwnd):
            name=ctypes.create_unicode_buffer(256); user.GetClassNameW(hwnd,name,len(name)); classes.append(name.value)
        return True
    user.EnumWindows(visit,0); return classes

exe=Path(sys.argv[1]).resolve(); outcome={}
with tempfile.TemporaryDirectory() as work:
    for file in sorted(Path('bench/codec-study').glob('fixture.*')):
        proc=subprocess.Popen([exe,file.resolve()],env={**os.environ,'ENQUADRE_SETTINGS_DIR':work})
        try:
            end=time.monotonic()+12; classes=[]
            while time.monotonic() < end and proc.poll() is None:
                classes=windows(proc.pid)
                if 'Zed::Window' in classes or '#32770' in classes:break
                time.sleep(.025)
            outcome[file.suffix]=classes
            print(file.suffix,classes,flush=True)
        finally:
            if proc.poll() is None:proc.terminate()
            proc.wait()
Path('codec-results.json').write_text(json.dumps(outcome,indent=2))
assert all('Zed::Window' in v for v in outcome.values()) and len(outcome)==6
