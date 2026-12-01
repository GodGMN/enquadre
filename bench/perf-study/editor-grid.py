"""Compare the editor's dot grid on a synthetic, hosted Windows display."""
import ctypes
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time
from ctypes.wintypes import HWND, POINT, RECT
from PIL import ImageChops, ImageGrab

ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))

spec = importlib.util.spec_from_file_location('roundtrip', Path(__file__).with_name('editor-roundtrip.py'))
roundtrip = importlib.util.module_from_spec(spec)
spec.loader.exec_module(roundtrip)
user = ctypes.windll.user32
user.ClientToScreen.argtypes = [HWND, ctypes.POINTER(POINT)]
user.GetClientRect.argtypes = [HWND, ctypes.POINTER(RECT)]

def grid(executable, anchor=(450,320), image_size=(48,48), check_grid=True):
    name = b'Synthetic'
    handoff = struct.pack('<iiqI', *anchor, 0, len(name)) + name
    handoff += struct.pack('<II', *image_size) + bytes([139, 43, 210, 255]) * (image_size[0] * image_size[1])
    with tempfile.TemporaryDirectory() as settings:
        child = subprocess.Popen([executable, '--editor'], stdin=subprocess.PIPE,
                                 env={**os.environ, 'ENQUADRE_SETTINGS_DIR':settings})
        try:
            child.stdin.write(handoff)
            child.stdin.close()
            until = time.monotonic() + 15
            while not (window := roundtrip.find_editor(child.pid)):
                if child.poll() is not None or time.monotonic() >= until:
                    raise RuntimeError('No editor on synthetic display')
                time.sleep(.025)
            time.sleep(.5)
            frame = RECT()
            assert ctypes.windll.dwmapi.DwmGetWindowAttribute(
                HWND(window), 9, ctypes.byref(frame), ctypes.sizeof(frame)) == 0
            samples = [dict(initial_frame=[frame.left, frame.top, frame.right, frame.bottom],
                            dpi=user.GetDpiForWindow(HWND(window)))]
            if not check_grid:
                return samples
            for width, height in [(860, 620), (901, 661)]:
                assert user.SetWindowPos(window, HWND(-1), 20, 20, width, height, 0)
                user.SetForegroundWindow(HWND(window))
                time.sleep(1)
                ctypes.windll.dwmapi.DwmFlush()
                client, origin = RECT(), POINT()
                assert user.GetClientRect(window, ctypes.byref(client))
                assert user.ClientToScreen(window, ctypes.byref(origin))
                # Both regions are inside the stage, away from the image and toolbar.
                for cx, cy in [(24,client.bottom//2-45),(client.right-184,client.bottom//2-45)]:
                    x, y = origin.x + cx, origin.y + cy
                    for dx, dy in [(0,0),(159,0),(159,109),(0,109)]:
                        assert roundtrip.owner(user.WindowFromPoint(POINT(x+dx,y+dy))) == child.pid
                    block = ImageGrab.grab((x,y,x+160,y+110)).convert('RGB')
                    colors = sorted(block.getcolors(160*110),reverse=True)
                    assert len(colors)>1 and colors[0][1]==(23,23,25), (str(executable), samples[0], [cx, cy], colors[:8])
                    step = round(24 * user.GetDpiForWindow(HWND(window)) / 96)
                    for dx, dy in [(step,0),(0,step)]:
                        first = block.crop((0,0,160-dx,110-dy))
                        repeat = block.crop((dx,dy,160,110))
                        assert not ImageChops.difference(first,repeat).getbbox(), 'Expected periodic stage dots'
                    samples.append(dict(size=[width,height], area=[cx,cy], colors=colors,
                                        sha256=hashlib.sha256(block.tobytes()).hexdigest()))
            return samples
        finally:
            if child.poll() is None: child.terminate()
            child.wait()

if __name__ == '__main__':
    a,b = [grid(p) for p in sys.argv[1:]]
    w,h = user.GetSystemMetrics(0),user.GetSystemMetrics(1)
    for anchor,dimensions in [((0,0),(576,324)), ((w-1,h-1),(1600,900))]:
        for sample,executable in zip((a,b),sys.argv[1:]):
            sample.append(grid(executable,anchor,dimensions,False)[0])
    Path('grid-pixels.json').write_text(json.dumps({'baseline':a,'candidate':b},indent=2))
    assert a==b, 'Stage dot pixels changed'
