"""Build and compare GPUI resource allocation policies on one disposable Windows runner."""
import ctypes
from ctypes import wintypes
import json
from pathlib import Path
import os
import shutil
import struct
import subprocess
import tempfile
import time

root = Path.cwd()
out = root / 'gpu-study'
out.mkdir(exist_ok=True)
profiles = ['base', 'atlas', 'lazy']

def build():
    subprocess.run(['cargo', 'fetch', '--locked'], check=True)
    registry = next((Path.home() / '.cargo/registry/src').glob('*/gpui-0.2.2'))
    gpui = Path(os.environ['RUNNER_TEMP']) / 'gpui-study'
    shutil.copytree(registry, gpui)
    config = f'patch.crates-io.gpui.path="{gpui.as_posix()}"'
    atlas = gpui / 'src/platform/windows/directx_atlas.rs'
    original_atlas = atlas.read_text()
    assert original_atlas.count('DevicePixels(1024)') == 2
    for profile in profiles:
        if profile == 'atlas':
            atlas.write_text(original_atlas.replace('DevicePixels(1024)', 'DevicePixels(512)'))
        elif profile == 'lazy':
            atlas.write_text(original_atlas)
            patch = (root / 'bench/gpui-study/lazy-path-targets.patch').read_text(encoding='utf-8').encode()
            subprocess.run(['git', 'apply', '--no-index', '-'], cwd=gpui, input=patch, check=True)
        subprocess.run(['cargo', 'build', '--offline', '--profile', 'dist', '--target', 'x86_64-pc-windows-msvc', '--config', config], check=True)
        shutil.copyfile(root/'target/x86_64-pc-windows-msvc/dist/Enquadre.exe', out / f'{profile}.exe')

def visible_editor(pid):
    windows = []
    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _):
        found = wintypes.DWORD()
        user = ctypes.windll.user32
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(found))
        if found.value == pid and user.IsWindowVisible(hwnd):
            name = ctypes.create_unicode_buffer(128)
            user.GetClassNameW(hwnd, name, len(name))
            if name.value == 'Zed::Window': windows.append(hwnd)
        return True
    ctypes.windll.user32.EnumWindows(visit, 0)
    return windows

def private_resident(proc):
    pages = (ctypes.c_size_t * 262145)()
    if not ctypes.windll.psapi.QueryWorkingSet(wintypes.HANDLE(int(proc._handle)), ctypes.byref(pages), ctypes.sizeof(pages)):
        raise ctypes.WinError()
    assert pages[0] < len(pages)
    return 4096 * sum(not entry & 0x100 for entry in pages[1:pages[0]+1])

def measure(profile, w, h):
    with tempfile.TemporaryDirectory() as td:
        env = {**os.environ, 'ENQUADRE_SETTINGS_DIR': td}
        p = subprocess.Popen([out/f'{profile}.exe', '--editor'], stdin=subprocess.PIPE, env=env)
        try:
            time.sleep(.8)
            name = b'Capture'
            msg = struct.pack('<iiqI', 500, 400, 0, len(name)) + name + struct.pack('<II', w, h) + bytes([107,34,237,255])*(w*h)
            start = time.perf_counter()
            p.stdin.write(msg); p.stdin.close()
            while not visible_editor(p.pid):
                if p.poll() is not None or time.perf_counter() - start > 10: raise RuntimeError(f'{profile} window unavailable')
                time.sleep(.001)
            elapsed = (time.perf_counter() - start)*1000
            time.sleep(3)
            return dict(profile=profile, width=w, height=h, open_ms=elapsed, editor_private_bytes=private_resident(p))
        finally:
            if p.poll() is None: p.terminate()
            p.wait()

if __name__ == '__main__':
    build()
    samples = []
    for w,h in [(576,324), (1600,900)]:
        for trial in range(6):
            for i in range(len(profiles)):
                sample = measure(profiles[(trial+i)%len(profiles)], w, h)
                samples.append(sample); print(sample, flush=True)
                (out / 'samples.json').write_text(json.dumps(samples, indent=2))
