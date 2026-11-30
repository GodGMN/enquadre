# Fourth Windows benchmark (pattern timing): run record

Scope: re-time every Windows tool of the published results (`../windows-results.json`,
`../windows-results-2.json` and enquadre, now 0.1.5) on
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
  enquadre portable (0.1.2 on 11-29; 0.1.5 for the 11-30 runs, each matching its release's SHA256SUMS.txt), ShareX 22.5.0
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

### 2026-11-30 02:30, failed at the self-test

The scheduled run saw its own change in 0 of 21 self-test runs and stopped before any tool
(`failed-2026-11-30/`). Each run read 1 to 3 frames. Cause: the pattern rule ignored frames in the
first 15 ms after the press, taken from the other platforms' harnesses. Desktop duplication only
delivers a frame when the screen changes, so after the self-test's black square (shown one refresh,
about 7 ms, in) no frame followed, and the only frame was discarded. The floor's black window
(about 12 ms) would have failed the same way, and its `appear` read one frame late. Fix in
`../latency/src/main.rs` (`judge`): every frame counts, since each carries its own present time
after the press; the freeze is compared with the frame before it even when that one predates the
press. A unit test covers the single-early-frame case. Cleanup worked: Snagit restored (robocopy
exit 0), owner apps restored, results kept. The leftover task was removed by hand.

### 2026-11-30 11:42-14:09, owner present and authorizing, the 5-minute idle wait skipped

The PC copy of `run.ps1` had the idle wait removed (`while ($false)`) at the owner's request; the
repository copy keeps it.

1. 12:01-12:10 (`data/attempt-1210/`): self-test 21/21 (7.4 ms), floor 20/20 (13.1 ms), probes
   enquadre and ShareX passed; the Flameshot probe saw no freeze in 3 of 3 presses and stopped the
   run (see Flameshot below).
2. 12:14-12:23 (`data/attempt-1214/`): Flameshot swapped for Greenshot as a probe; Greenshot's
   probe left the pattern on top in 3 of 3 presses and stopped the run. In the full run below
   Greenshot answered all 21 presses, so the probe misses were its short 10 s idle, not the method.
   Probes are now enquadre and ShareX only.
3. 12:24-13:45 (`data/`): DONE. Self-test 21/21, median 7.2 ms (5.4-9.2). Floor 20/20, median
   12.2 ms (10.6-14.9). Probes: enquadre 144.1, 94.9, 165.7 ms; ShareX 308.4, 220.8, 218.1 ms. All
   12 tools ran.
4. 13:46-13:55 (`data/flameshot/`): Flameshot alone with `captureActiveMonitor` written to
   %APPDATA%; still 21 misses, because the portable zip reads its settings next to the exe.
5. 13:59-14:09 (`data/flameshot-2/`): Flameshot alone with `flameshot.ini` next to the exe. DONE,
   21/21. Self-test 7.5 ms, floor 11.3 ms. This row replaces Flameshot's in the results.

### Results

`../windows-results-pattern.json`, median `frozen` over presses 2-21; first press is press 1 after
180 s idle; memory is the median of 12 private working set samples. Old latency is the previous
method's median (first large change or new window, `../windows-results*.json`).

| Tool | Frozen median | Range | First press | Misses | Idle memory | Old latency |
| --- | --- | --- | --- | --- | --- | --- |
| enquadre 0.1.5 | 93.6 ms | 90.7-103.3 | 143.7 ms | 0 | 1.2 MB | 59.3 ms (0.1.0) |
| ksnip 1.10.1 | 120.6 ms | 114.1-147.2 | 372.4 ms | 0 | 10 MB | 85.8 ms |
| Snipaste 2.11.3 | 135.6 ms | 126.7-163.7 | 283.1 ms | 0 | 18.2 MB | 91.1 ms |
| Flameshot 15.0.0 | 136.1 ms | 129.4-172.5 | 162.8 ms | 0 | 6 MB | 105.3 ms |
| Snow Shot 1.6.8 | 143.7 ms | 131.7-152.8 | 207.3 ms | 0 | 5.4 MB | 122.8 ms |
| Lightshot 5.5.0.7 | 180.4 ms | 172-238.3 | 231.3 ms | 0 | 6.4 MB | 140.4 ms |
| PixPin 3.6.6 | 186.5 ms | 179.8-213.3 | 266.9 ms | 0 | 9.9 MB | 133.1 ms |
| ShareX 22.5.0 | 194.1 ms | 173.7-239.9 | 653.9 ms | 0 | 29.6 MB | 112.4 ms |
| Greenshot 1.3.328 | 371.3 ms | 352.7-406.4 | 644.8 ms | 0 | 21.5 MB | 250.2 ms |
| XerahS 0.35.0 | 522.2 ms | 460.1-984.7 | 2054.1 ms | 0 | 7.6 MB | 315.3 ms |
| Snagit 13.1.2 | 760.4 ms | 721-1812.6 | 914.8 ms | 0 | 161.7 MB | 395.9 ms |
| PicPick 7.7.0 | 842 ms | 818.2-942.5 | 922.4 ms | 0 | 42.8 MB | 644 ms |

enquadre's `appear` median is 76.4 ms: its window changes the screen about 17 ms before the frozen
screenshot is in it (issue #14).

### Oddities

- Flameshot 15, with more than one monitor, first shows a monitor picker over the live desktop
  (`ScreenGrabber::selectMonitorAndCrop`) and opens its capture screen only after a click. The
  trace showed the square still moving under it at half brightness. `windows.ps1` turns on its own
  "Capture Active Monitor" setting (`captureActiveMonitor=true` in the portable `flameshot.ini`),
  which opens the capture screen on the monitor under the pointer. This is the one setting changed
  from a tool's defaults, recorded in its results row.
- Snagit's Local\TechSmith restore returned robocopy exit 1 in the main run (files copied), not a
  failure.

### Cleanup (each run)

Bench processes stopped, Snagit's data restored, the owner's enquadre portable restarted as found
(Lightshot and Snagit were not running), profile entries the tools created removed (PicPick, PixPin,
SnowShot, ksnip's registry key, flameshot), D:\enquadre-bench emptied except `results`, the task
removed (by hand after the Flameshot runs, whose self-delete did not take). Final check: only
D:\enquadre-bench\results remains, no EnquadreBench task, the owner's Enquadre.exe running.
