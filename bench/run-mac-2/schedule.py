"""Run on macbook-lan over SSH, next to run.py and the signed harness. Starts the run at once.

Arguments name a subset of run.py's tools to rerun; their results join the existing ones.
"""
import os
from pathlib import Path
import plistlib
import sqlite3
import subprocess
import sys

base = Path(__file__).resolve().parent
label = "dev.micr.enquadre.bench-mac-2-20261130"
out = base / "results"
out.mkdir(exist_ok=True)
if not sys.argv[1:] and any(out.iterdir()):
    raise SystemExit("results directory already contains evidence")
# sshd holds Full Disk Access; the launchd job does not, so the grants are read here.
with sqlite3.connect("file:/Library/Application Support/com.apple.TCC/TCC.db?mode=ro", uri=True) as db:
    grants = [client for (client,) in db.execute(
        "SELECT client FROM access WHERE service='kTCCServiceScreenCapture' AND auth_value=2")]
(base / "screen-recording-grants").write_text("\n".join(grants) + "\n")
plist = Path.home() / "Library/LaunchAgents" / f"{label}.plist"
with plist.open("xb") as f:
    plistlib.dump(dict(Label=label, ProgramArguments=["/usr/bin/caffeinate", "-di", "/usr/bin/python3", "-u", str(base/"run.py"), *sys.argv[1:]],
                       RunAtLoad=True,
                       StandardOutPath=str(out/"progress.log"), StandardErrorPath=str(out/"progress.log"),
                       LimitLoadToSessionType="Aqua"), f)
try:
    subprocess.run(["launchctl", "bootstrap", f"gui/{os.getuid()}", plist], check=True)
except BaseException:
    plist.unlink()
    raise
