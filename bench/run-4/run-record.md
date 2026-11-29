# Fourth Windows benchmark (pattern timing): run record

Scope: re-time every Windows tool of the published results (`../windows-results.json`,
`../windows-results-2.json` and enquadre 0.1.2 of `../windows-results-3.json`) on
`windows-10-microck` with the latency tool's new `pattern` mode, so Windows measures the moment the
macOS and Linux harnesses measure: when the tool's frozen screenshot is visible. Protocol of
`../windows.ps1` (each tool alone, defaults and default shortcut, 180 s idle, 12 memory samples, 21
presses), median `frozen` over presses 2-21. Spending: none. The owner was using the PC, so the run
was prepared during the day without touching the desktop and scheduled unattended for 01:30.

## Method (bench/latency `pattern`, `floor`)

- The latency tool covers the primary display (1920x1080, 239 Hz) with its own topmost window, one
  pixel row short of full screen: a still gray area and a square that takes a new gray level on
  every frame DWM composes (drawn, then `DwmFlush`). Only the primary display is covered and read;
  the two other monitors keep the owner's desktop and are never read.
- Each press: desktop duplication frames are read on a thread of their own; only the two probe
  boxes (the macOS and Linux places) are copied out of each frame on the GPU and mapped. `appear` is
  the first frame where the still area changed; `frozen` the first frame from which the square
  stopped changing for good (within 2.5 s, not in the last 300 ms). `top` names the window over the
  still area before Escape (`pattern` means a capture screen stacked below the pattern).
- Self-test: the tool stops and blackens its own square. Floor: `floor` maps a black topmost window
  the instant its Ctrl+Shift+F11 hotkey arrives; Escape hides it.
- Lightshot keeps the owner's Delete binding; Delete is pressed only while the pattern window has
  the focus.

## State found (2026-11-29 20:52)

- Running: the owner's enquadre portable (started 17:31:31). Lightshot (installed 5.5.0.7, main
  hotkey Delete) and Snagit not running; no other screenshot tool running. The owner's Startup
  folder has a ShareX shortcut (C:\Program Files\ShareX), not running.
- D:\enquadre-bench and the EnquadreBench task did not exist. Display and sleep timeouts never,
  no screen saver. Time zone Romance Standard Time.
- Profile entries matching the tools already present (kept): %LOCALAPPDATA%\Greenshot,
  Documents\ShareX.

## Setup (2026-11-29 20:5x-21:10, no desktop use)

- bench/latency built on the PC (`cargo build --release`, Rust 1.92); its 4 unit tests of the
  pattern rule pass (`cargo test`). Run from the SSH session (no desktop), the tool fails loudly
  (no primary display) instead of producing numbers.
- `setup.ps1` downloaded the tools into D:\enquadre-bench\tools. SHA-256 of the archives:
  enquadre 0.1.2 portable B4A1354F...2BF9CE (matches the release's SHA256SUMS.txt), ShareX 22.5.0
  52C398B3...BF0DF4E, Greenshot 1.3.328 DE221AC7...B935D02, Flameshot 15.0.0 C07506AA...F9958A95,
  XerahS 0.35.0 F08D651B...5FE45920, Snipaste 2.11.3 CBF572E1...EDF94189, PixPin 3.6.6.0
  CC49FBDD...85ECC8E, ksnip 1.10.1 BAEF1DFB...738F0977, Snow Shot 1.6.8 D7DF0881...7F7979E7,
  PicPick 7.7.0 DC66EA70...C796043.
- `run.ps1`, run-2's `common.ps1` and `windows.ps1` copied to D:\enquadre-bench.
- Scheduled task EnquadreBench (interactive, as the owner, limited): once at 2026-11-30 01:30.

## Settings changed

- None of the owner's. Portable copies as run-2 (XerahS `SilentRun` true); enquadre with
  `ENQUADRE_SETTINGS_DIR` in %TEMP%. Snagit's data and registry backed up and restored as in run-2.

## Run

Pending (scheduled 01:30).
