# Third Windows benchmark: run record

Scope: re-measure enquadre 0.1.2 (official `enquadre-0.1.2-windows-x64-portable.zip`, SHA-256
matches the release's SHA256SUMS.txt) on `windows-10-microck` with the method of
`bench/windows.ps1` (180 s idle, 21 presses), so its row replaces the 0.1.1 row of
`../windows-results.json`. Spending: none. Run by `run.ps1` with run-2's `common.ps1`, through the
scheduled task EnquadreBench in the interactive session (console, session 1).

## State found before the bench (2026-11-29 17:24)

- Running: the owner's enquadre (portable, started 03:48). Lightshot and Snagit were not running.
- D:\enquadre-bench and the EnquadreBench task did not exist.

## Settings changed

- None. enquadre ran with `ENQUADRE_SETTINGS_DIR` pointing at a temporary folder
  (`%TEMP%\enquadre-bench-settings`, as windows.ps1 does), so the owner's enquadre settings were
  not read or written.

## Setup

- D:\enquadre-bench: windows.ps1, common.ps1, run.ps1, the portable in `tools\enquadre`, and
  bench/latency built there with `cargo build --release` (the binary from earlier runs was gone).

## Run

- 17:25:52-17:31:51. Owner's enquadre paused, enquadre 0.1.2 started alone, measured, stopped,
  owner's enquadre started again (17:31:31).
- Result (`../windows-results-3.json`): idle memory 1.2 MB (all 12 samples), first press 82.5 ms,
  median of presses 2-21 69.9 ms (65.2-83.7 ms), 0 misses, disk 7.8 MB.
- The old row in `../windows-results.json`: 1.2 MB, median 59.3 ms. 0.1.2 is about 10 ms slower
  here. That row says version 0.1.0 and download 4295578 bytes, while the benchmarks page shows it
  as 0.1.1 with a 2.5 MB download (the 0.1.1 Setup.exe).

## Cleanup (done)

- Deleted: D:\enquadre-bench, scheduled task EnquadreBench, %TEMP%\enquadre-bench-settings.
- No process from the bench folder was left running.
- Running at the end: the owner's enquadre, as found (Lightshot and Snagit stayed off, as found).
