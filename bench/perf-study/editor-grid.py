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
from PIL import ImageGrab

spec = importlib.util.spec_from_file_location('roundtrip', Path(__file__).with_name('editor-roundtrip.py'))
roundtrip = importlib.util.module_from_spec(spec)
spec.loader.exec_module(roundtrip)
user = ctypes.windll.user32
user.ClientToScreen.argtypes = [HWND, ctypes.POINTER(POINT)]
user.GetClientRect.argtypes = [HWND, ctypes.POINTER(RECT)]

def grid(executable):
    name = b'Synthetic'
    handoff = struct.pack('<iiqI', 450, 320, 0, len(name)) + name
    handoff += struct.pack('<II', 48, 48) + bytes([139, 43, 210, 255]) * (48 * 48)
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
            samples = []
            for width, height in [(860, 620), (901, 661)]:
                assert user.SetWindowPos(window, 0, 20, 20, width, height, 0)
                time.sleep(1)
                ctypes.windll.dwmapi.DwmFlush()
                client, origin = RECT(), POINT()
                assert user.GetClientRect(window, ctypes.byref(client))
                assert user.ClientToScreen(window, ctypes.byref(origin))
                # Both regions are inside the stage, away from the image and toolbar.
                for cx, cy in [(16,100),(client.right-180,client.bottom-170)]:
                    x, y = origin.x + cx, origin.y + cy
                    for dx, dy in [(0,0),(159,0),(159,109),(0,109)]:
                        assert roundtrip.owner(user.WindowFromPoint(POINT(x+dx,y+dy))) == child.pid
                    block = ImageGrab.grab((x,y,x+160,y+110)).convert('RGB')
                    colors = sorted(block.getcolors(),reverse=True)
                    assert 2 <= len(colors) < 16 and colors[0][0] > 17000, colors
                    samples.append(dict(size=[width,height], area=[cx,cy], colors=colors,
                                        sha256=hashlib.sha256(block.tobytes()).hexdigest()))
            return samples
        finally:
            if child.poll() is None: child.terminate()
            child.wait()

if __name__ == '__main__':
    a,b = [grid(p) for p in sys.argv[1:]]
    Path('grid-pixels.json').write_text(json.dumps({'baseline':a,'candidate':b},indent=2))
    assert a==b, 'Stage dot pixels changed'
