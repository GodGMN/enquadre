# 30 November 2026 benchmark preparation

The requested window starts at 19:30 Europe/Madrid (18:30 UTC). Scope includes native macOS and Mint X11 harnesses, release sizes and one-shot benchmark jobs. GPT-6.2 Astra, xhigh. Spending not authorized. Use pattern pixels only. The laptop SSH connection timed out. The Mac reports Europe/Madrid. See the scripts and size manifests for measurement details.

## Mac

On macbook-lan, launchd registered `dev.micr.enquadre.bench-mac-2-20261130` in `gui/501` for 19:30 local time (18:30 UTC). The Mac reported Europe/Madrid. Launchd reported zero invocations before the start. The staged sources match this checkout. The rebuilt Developer ID signed harness returned both Accessibility and Screen Recording as granted via its non-interactive check. The Mac must have a logged-in, unlocked Aqua session and a single display the pattern can cover. Launchd can deliver the calendar event after wake. The runner checks the local date.

The runner checks the foreground cover before the capture shortcut. The pattern stream includes the harness and the benchmark tool. The built-in tool can start a fresh process after the shortcut. Such a process is outside the original stream filter and its frozen-frame time is unavailable. For a separate editor, a sample with `how: window` used the Windows method's visible-window fallback. An overlay has no separate editor time. After a failure the raw JSONL and log identify the last completed phase. DONE requires complete rows for every configured tool. FAILED can accompany usable rows for other tools.

Flameshot 15.0.0, ksnip 1.10.1 and Skitch 2.9 were installed from official archives under `~/bench-mac-2/apps`. The Mac had no Screen Recording grant for them at the preflight. Gatekeeper also rejected the supplied Flameshot app during assessment. The runner skips a missing grant. The existing Shottr, CleanShot X and enquadre grants were present. ksnip for Mac disables global hotkeys in its own MacConfig, so its trigger is the native region command. Lightshot and Monosnap are listed by the Mac App Store. The store client required sudo, so those two apps were not installed.

The runner restores the running state of screenshot apps it stops and the built-in shortcut and destination it changes. It aborts before stopping an app with a visible document. Its own LaunchAgent is removed on completion. No product release or paid installation is part of the run.

From the checkout, check progress and collect results with:

```sh
ssh macbook-lan 'ls ~/bench-mac-2/results; tail -20 ~/bench-mac-2/results/progress.log'
scp -r macbook-lan:bench-mac-2/results bench/run-mac-2/
python3 bench/run-mac-2/report.py mac bench/run-mac-2/results
```

## Linux

The laptop timed out over SSH from the controller and Mac. The controller service `enquadre-bench-linux-2-stage-20261130.service` retries until 19:30 Europe/Madrid. Its log and SCHEDULED or FAILED marker are under `/home/ubuntu/.cache/enquadre-bench/linux-2-20261130/`. SCHEDULED means the controller verified registration on the laptop. It does not mean measurements finished. The proposed laptop timer is `enquadre-bench-linux-2-20261130.timer`. Its service writes `progress.log` and DONE or FAILED in `~/bench-linux/round-2-20261130/run-linux-2/results/`.

Linux editor timing uses XRes to establish window ownership and X Present completion events where available. A window observation with no presentation event within 250 ms is labeled `window`. Each separate-editor run requests a 30%-to-60% drag, identifies a new editor, samples private memory and requests closure. Shutter first needs Enter to accept the region, then Ctrl+E in its preview. The collector checks for the Shutter DrawingTool title. GNOME Screenshot has no annotation editor. Spectacle and Flameshot use the overlay method. A virtual X server exercised the editor flows without reading personal desktop pixels. Virtual-display times and memory are excluded from the benchmark.

To collect after the laptop job runs:

```sh
scp -r panasonic:bench-linux/round-2-20261130/run-linux-2/results bench/run-linux-2/
python3 bench/run-mac-2/report.py linux bench/run-linux-2/results
```

The report computes capture medians from raw presses 2 to 21. Some Linux medians recalculated from the prior JSONL differ from the published rounded values. It labels versions from the package archive until it receives the laptop's dpkg inventory and omits a size when the installed package version differs. Installed payload sizes exclude shared system dependencies. The Mac and Linux manifests use bytes.

Verified before scheduling: the local Xvfb run opened and closed the real enquadre editor twice. On a separate disposable Xvfb display in Ubuntu Noble, ksnip opened and closed its editor twice, Shutter confirmed a region and opened and closed its DrawingTool twice, and Flameshot and Spectacle each selected and dismissed their overlay. The VM used Flameshot 15.0.0, so this is workflow verification only. The Mac check exercised permissions and process/window queries without pressing a capture shortcut. Its native capture and editor flows await the scheduled run.

The Mint Zena upstream index overrides Ubuntu's GNOME Screenshot package with 41.0+mint2+wilma. The measured archive is 157,052 bytes and its regular files sum to 833,301 bytes. The release archives report Flameshot 12.1.0-2build2. The laptop inventory remains outstanding.

## Runs on 30 November evening

- 19:10, launchd start: the runner could not read the TCC database (launchd's python3 has no Full Disk Access). schedule.py now reads the Screen Recording grants over SSH and passes them in `screen-recording-grants`; it starts the run at once and takes a tool subset.
- 19:18 and 19:37: the harness failed its coverage check. Fixes in bench/mac-latency/main.swift: Window Server overlays (menu bar, privacy dot) no longer count as covering windows, and the pattern window has no open animation (macOS zooms new windows in from about 98%).
- Capture runs record the whole display again, as on 29 November; the app-only stream filter never showed Shottr's or CleanShot's capture screens. A 3-press Shottr check then read 117, 78 and 62 ms.
- 21:59 (results-2158): Shottr 48.1 ms median, first press 127.7 ms, 58.1 MB idle. enquadre 0.1.6 (13.5 MB idle) and CleanShot X (54.0 MB idle) missed 20 of 20 presses although their capture screens opened and closed; CleanShot measured 53.5 ms on 29 November, so the harness is suspect too. The built-in tool left its overlay open (`killall screencaptureui` clears it).
- Follow-up: a GPT-6.2 Astra agent (xhigh) is fixing this in /home/ubuntu/src/enquadre-fix-016 together with the Linux bugs below. No commit, push or release is authorized.

## Linux VM on 30 November

The Linux runs use the Lima VM `linux-bench` on the Mac (Mint Cinnamon, X11, aarch64), not the laptop. vm-round.sh runs all tools' capture timing with enquadre 0.1.6, then the editor suite.

- 19:54: invalid. Cinnamon locked the screen after 15 idle minutes (vm-016-pattern-locked-screen). vm-round.sh now sets idle-delay 0 and lock-enabled false for the run and restores them.
- 20:39 (vm-016-pattern): ksnip 100.1 ms (first 208.9), Flameshot 170.7 (245.7), Spectacle 610.8 (749.0), Shutter 735.7 (847.5); floor 51.5 ms. Idle memory: enquadre 9.2 MB, Flameshot 26.7, ksnip 37.7, Shutter 93.6. enquadre 0.1.6: the first 7 presses after idle left the capture screen open; the rest read 58 to 123 ms.
- 21:09 editor suite: enquadre editor memory grew 96 to 185 MB over 11 opens (13 to 111 MB after closing), then enquadre panicked in gpui's X11 client ("RefCell already borrowed"); the other tools then failed with "pattern is covered", and the suite hung on Spectacle until stopped at 21:57.
