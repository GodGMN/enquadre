"""Check cancellation and focus before a capture sends its image to the hidden editor."""
import ctypes
from ctypes import wintypes as w
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

user = ctypes.windll.user32
user.GetForegroundWindow.restype = w.HWND
user.GetWindowThreadProcessId.argtypes = [w.HWND, ctypes.POINTER(w.DWORD)]
user.GetClassNameW.argtypes = [w.HWND,w.LPWSTR,ctypes.c_int]
user.IsWindowVisible.argtypes = [w.HWND]

def native_windows(pid):
    windows = []
    @ctypes.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
    def visit(hwnd,_):
        p=w.DWORD(); user.GetWindowThreadProcessId(hwnd,ctypes.byref(p))
        if p.value==pid:
            name=ctypes.create_unicode_buffer(80);user.GetClassNameW(hwnd,name,80)
            if name.value=='Zed::Window': windows.append(bool(user.IsWindowVisible(hwnd)))
        return True
    user.EnumWindows(visit,0)
    return windows

with tempfile.TemporaryDirectory() as settings:
    previous = user.GetForegroundWindow()
    child = subprocess.Popen([sys.argv[1],'--editor'],stdin=subprocess.PIPE,
                             env={**os.environ,'ENQUADRE_SETTINGS_DIR':settings})
    until = time.monotonic()+10
    saw_hidden = False
    try:
        while time.monotonic()<until:
            assert child.poll() is None
            visible=native_windows(child.pid)
            assert not any(visible), 'An editor was visible before the handoff'
            assert user.GetForegroundWindow()==previous, 'Preparing the editor changed focus'
            if visible:
                if saw_hidden:break
                saw_hidden=True
                time.sleep(.5)
            time.sleep(.02)
        assert saw_hidden, 'The native editor was never prepared'
        child.stdin.close()
        assert child.wait(10)==0, 'Cancelling capture should end the editor'
        assert user.GetForegroundWindow()==previous, 'Cancel changed focus'
        Path('hidden-editor.json').write_text(json.dumps(dict(prepared=True,visible=False,cancel_exit=0,focus_preserved=True)))
    finally:
        if child.poll() is None:child.kill()
        child.wait()
