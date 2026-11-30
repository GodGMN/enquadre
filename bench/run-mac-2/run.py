"""One native run in the logged-in Aqua session, started by schedule.py."""
import contextlib
import datetime
import json
import os
from pathlib import Path
import plistlib
import signal
import statistics
import subprocess
import sys
import time

base = Path(__file__).resolve().parent
out = base / "results"
harness = base / "mac-latency/MacBench.app"
apps = Path("/Applications")
label = "dev.micr.enquadre.bench-mac-2-20261130"
tools = [
    ("enquadre", apps / "Enquadre.app", "cmd+shift+1", "shift+tab,return"),
    ("shottr", apps / "Shottr.app", "cmd+shift+2", "release"),
    ("cleanshot", apps / "CleanShot X.app", "alt+shift+4", "thumbnail"),
    ("flameshot", base / "apps/Flameshot.app", "cmd+shift+x", "overlay"),
    ("ksnip", base / "apps/ksnip.app", "run", "release"),
    ("skitch", base / "apps/Skitch.app", "cmd+shift+5", "release"),
    ("lightshot", apps / "Lightshot Screenshot.app", "cmd+shift+9", "overlay"),
    ("monosnap", apps / "Monosnap.app", "cmd+alt+5", "release"),
]
# The launcher passes tool names to rerun a subset; none means every tool.
selected = [t for t in tools if not sys.argv[1:] or t[0] in sys.argv[1:]]
# launchd's python3 has no Full Disk Access, so it cannot read the system TCC database.
# schedule.py, run over SSH, reads it and writes the bundle IDs that hold Screen Recording.
grants = set((base / "screen-recording-grants").read_text().split())


def log(message):
    print(datetime.datetime.now().astimezone().isoformat(timespec="seconds"), message, flush=True)


def run(*args, **kwargs):
    return subprocess.run(args, check=True, timeout=kwargs.pop("timeout", 20), **kwargs)


def pids(bundle):
    lines = subprocess.check_output(["ps", "-axo", "pid=,comm="], text=True).splitlines()
    return [int(pid) for line in lines if line.strip() for pid, exe in [line.split(None, 1)]
            if exe.startswith(str(bundle) + "/")]


def stop(bundle):
    for pid in pids(bundle):
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    deadline = time.monotonic() + 8
    while pids(bundle):
        if time.monotonic() >= deadline:
            raise RuntimeError(f"could not close {bundle.name}")
        time.sleep(0.15)


def measure(name, mode, count, *args):
    path = out / f"{name}-{mode}.jsonl"
    try:
        # open -W exits 1 when the harness quits before open starts watching it ("Unable to block
        # on applications"), so its status says nothing; the rows below are the result.
        subprocess.run(["open", "-n", "-W", harness, "--args", mode, *args, "--out", path], timeout=600)
    finally:
        # open -W does not propagate the app's exit code, and a timeout kills only open.
        stop(harness)
    rows = [json.loads(line) for line in path.read_text().splitlines()]
    if len(rows) != count or any("error" in row for row in rows):
        raise RuntimeError(f"{path.name}: {rows[-1:]}, expected {count} rows")
    return rows


def tool_run(name, app, keys, action):
    if not app.exists():
        raise RuntimeError("app is not installed")
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    args = ["--app", str(app), "--keys", keys]
    if keys == "run":
        args += ["--run", str(app / "Contents/MacOS" / info["CFBundleExecutable"])]
    with contextlib.ExitStack() as cleanup:
        if info["CFBundleIdentifier"] not in grants:
            raise RuntimeError("missing Screen Recording permission")
        cleanup.callback(stop, app)
        # Launch in the background. Launching hidden suppresses capture panels for some tools.
        run("open", "-g", app)
        log(f"{name}: idle 180 seconds")
        time.sleep(180)
        mem = measure(name, "mem", 12, "--app", app)
        if any(row["processes"] == 0 for row in mem):
            raise RuntimeError("tool did not stay resident")
        log(f"{name}: 21 capture presses")
        pattern_error = None
        try:
            rows = measure(name, "pattern", 21, *args, "--runs", "21")
            if any(row["frozen"] is None or row["closed"] == "still-open" for row in rows):
                raise RuntimeError("incomplete frozen-frame evidence")
            log(f'{name}: first {rows[0]["frozen"]} ms, warm median {statistics.median(r["frozen"] for r in rows[1:])} ms')
        except (RuntimeError, OSError, subprocess.SubprocessError, ValueError) as exc:
            pattern_error = exc
            log(f"{name} pattern: {exc}")
            if measure(name, "occupied", 1, "--app", app)[0]["visible"]:
                raise RuntimeError("capture window still up after pattern run") from exc
        log(f"{name}: 11 editor runs")
        measure(name, "editor", 11, *args, "--runs", "11", "--action", action)
        if pattern_error:
            raise pattern_error


def main():
    check = measure("harness", "check", 1)[0]
    if not all(check.get(key) for key in ("accessibility", "screen_recording")):
        raise RuntimeError(f"harness permission preflight: {check}")
    failed = []
    with contextlib.ExitStack() as restore:
        pointer = measure("harness", "pointer", 1)[0]
        restore.callback(measure, "harness", "restore-pointer", 1, "--x", str(pointer["x"]), "--y", str(pointer["y"]))
        for name, app, _, _ in tools:
            if not pids(app):
                continue
            state = measure(name, "occupied", 1, "--app", app)[0]
            if state["visible"]:
                raise RuntimeError(f"{app.name} has a visible window; preserving it")
            restore.callback(run, "open", "-gj" if state["hidden"] else "-g", app)
            stop(app)
        for row in selected:
            try:
                tool_run(*row)
            except (RuntimeError, OSError, ValueError, subprocess.SubprocessError) as exc:
                failed.append(row[0])
                log(f"{row[0]}: {exc}")
                if pids(row[1]):
                    raise RuntimeError("tool still running after cleanup") from exc
    if failed:
        raise RuntimeError("incomplete tools: " + ", ".join(failed))


if __name__ == "__main__":
    out.mkdir(exist_ok=True)
    def interrupted(signum, frame):
        raise InterruptedError(f"signal {signum}")
    signal.signal(signal.SIGTERM, interrupted)
    try:
        main()
    except BaseException as error:
        log(str(error))
        (out / "FAILED").write_text(str(error) + "\n")
    else:
        (out / "DONE").write_text(datetime.datetime.now().astimezone().isoformat() + "\n")
    finally:
        (Path.home() / "Library/LaunchAgents" / f"{label}.plist").unlink(missing_ok=True)
        subprocess.run(["launchctl", "bootout", f"gui/{os.getuid()}/{label}"])
