"""Interleave real packaged editors on one synthetic Windows desktop."""
import ctypes
import importlib.util
import json
from pathlib import Path
import struct
import os
import subprocess
import sys
import tempfile
import time

spec = importlib.util.spec_from_file_location('study', Path(__file__).parents[1] / 'gpui-study/study.py')
study = importlib.util.module_from_spec(spec)
spec.loader.exec_module(study)

def sample(label, dimensions, prestarted):
    width, height = dimensions
    image = bytes([139, 43, 210, 255]) * (width * height)
    name = b'Synthetic'
    handoff = struct.pack('<iiqI', 500, 400, 0, len(name)) + name + struct.pack('<II', width, height) + image
    with tempfile.TemporaryDirectory() as settings:
        start = time.perf_counter()
        proc = subprocess.Popen([Path(label)/'app/Enquadre.exe', '--editor'], stdin=subprocess.PIPE,
                                env={**os.environ, 'ENQUADRE_SETTINGS_DIR': settings})
        try:
            if prestarted:
                time.sleep(.8)
                start = time.perf_counter()
            proc.stdin.write(handoff)
            proc.stdin.close()
            while not study.visible_editor(proc.pid):
                if proc.poll() is not None or time.perf_counter() - start > 10:
                    raise RuntimeError(f'{label} did not open an editor')
                time.sleep(.001)
            hr = ctypes.windll.dwmapi.DwmFlush()
            if hr: raise OSError(hr)
            elapsed = (time.perf_counter() - start) * 1000
            time.sleep(3)
            return dict(label=label, dimensions=dimensions, prestarted=prestarted,
                        open_ms=elapsed, editor_private_bytes=study.private_resident(proc))
        finally:
            if proc.poll() is None: proc.terminate()
            proc.wait()

labels = sys.argv[1:]
rows = []
for dimensions, prestarted in [((576,324), True), ((576,324), False), ((1600,900), True)]:
    for trial in range(8):
        for label in labels[trial % len(labels):] + labels[:trial % len(labels)]:
            row = sample(label, dimensions, prestarted)
            rows.append(dict(trial=trial, **row))
            Path('candidate-windows.json').write_text(json.dumps(rows, indent=2))
