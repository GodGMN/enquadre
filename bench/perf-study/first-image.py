"""Time the first composed image pixels after a synthetic handoff on a hosted Windows desktop."""
import ctypes
from ctypes import wintypes
import importlib.util
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time

spec = importlib.util.spec_from_file_location('study', Path(__file__).parents[1] / 'gpui-study/study.py')
study = importlib.util.module_from_spec(spec)
spec.loader.exec_module(study)
user, gdi = ctypes.windll.user32, ctypes.windll.gdi32
user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
user.GetDC.argtypes = [wintypes.HWND]
user.GetDC.restype = wintypes.HDC
user.ReleaseDC.argtypes = [wintypes.HWND, wintypes.HDC]
user.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
gdi.GetPixel.argtypes = [wintypes.HDC, ctypes.c_int, ctypes.c_int]
gdi.GetPixel.restype = wintypes.DWORD


def disable_opening_transition(pid):
    windows = []
    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            name = ctypes.create_unicode_buffer(128)
            user.GetClassNameW(hwnd, name, len(name))
            if name.value == 'Zed::Window':
                windows.append(hwnd)
        return True

    user.EnumWindows(visit, 0)
    assert len(windows) == 1 and not user.IsWindowVisible(windows[0]), 'Expected one hidden editor'
    dwm = ctypes.windll.dwmapi.DwmSetWindowAttribute
    dwm.argtypes = [wintypes.HWND, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD]
    disabled = wintypes.BOOL(1)
    hr = dwm(windows[0], 3, ctypes.byref(disabled), ctypes.sizeof(disabled))  # DWMWA_TRANSITIONS_FORCEDISABLED
    if hr < 0:
        raise OSError(f'DwmSetWindowAttribute failed with HRESULT {hr:#x}')


def sample(label, trial, sequence):
    width, height = 576, 324
    rgb = (90 + (sequence * 53) % 147, 30 + (sequence * 29) % 181, 38 + (sequence * 71) % 173)
    color = sum(value << (i * 8) for i, value in enumerate(rgb))
    name = b'Synthetic'
    handoff = struct.pack('<iiqI', 500, 400, 0, len(name)) + name + struct.pack('<II', width, height) + bytes((*rgb, 255)) * (width * height)
    with tempfile.TemporaryDirectory() as settings:
        binary = 'prepared' if label == 'without-transition' else label
        proc = subprocess.Popen([Path(binary)/'tools/enquadre/Enquadre.exe', '--editor'], stdin=subprocess.PIPE,
                                env={**os.environ, 'ENQUADRE_SETTINGS_DIR': settings})
        dc = user.GetDC(None)
        try:
            time.sleep(.8)
            if label == 'without-transition':
                disable_opening_transition(proc.pid)
            waiting_bytes = study.private_resident(proc)
            start = time.perf_counter()
            proc.stdin.write(handoff)
            proc.stdin.close()
            window = None
            while time.perf_counter() - start < 8 and proc.poll() is None:
                if window is None:
                    visible = study.visible_editor(proc.pid)
                    if visible:
                        window = visible[0]
                        appeared = time.perf_counter()
                if window:
                    rect = wintypes.RECT()
                    if user.GetWindowRect(window, ctypes.byref(rect)):
                        x, y = (rect.left + rect.right)//2, (rect.top + rect.bottom)//2
                        if gdi.GetPixel(dc, x-10, y) == color and gdi.GetPixel(dc, x+10, y) == color:
                            return dict(label=label, trial=trial, waiting_bytes=waiting_bytes, window_ms=(appeared-start)*1000,
                                        content_ms=(time.perf_counter()-start)*1000)
                time.sleep(.001)
            raise RuntimeError(f'{label} did not display the two expected screenshot pixels')
        finally:
            user.ReleaseDC(None, dc)
            if proc.poll() is None:
                proc.terminate()
            proc.wait()


labels = sys.argv[1:]
assert len(labels) >= 2
rows = []
out = Path('hosted-results/first-image.json')
for trial in range(12):
    offset = trial % len(labels)
    for label in labels[offset:] + labels[:offset]:
        row = sample(label, trial, len(rows))
        rows.append(row)
        out.write_text(json.dumps(rows, indent=2))
        print(row, flush=True)
