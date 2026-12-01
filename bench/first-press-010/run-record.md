# First press and macOS notifications in 0.1.10

Product commit `ecbeac6a5d34`. The tests ran on 1 December 2026 using the Developer ID signed arm64 app on the Apple M5 Mac running macOS 26.3 (`macbook-lan`) and the Linux arm64 tarball in the six-vCPU `linux-bench` Lima VM. The VM ran Cinnamon on X11 at 2624 × 1644. The Mac harness and VM ran serially. [Build and test run](https://github.com/Microck/enquadre/actions/runs/46742031240) · [Clippy on macOS, Linux and Windows](https://github.com/Microck/enquadre/actions/runs/46744627948)

## Capture timings

| Platform | Version | First after idle, ms | Warm median, ms | Idle median, MiB |
| --- | --- | ---: | ---: | ---: |
| macOS arm64 | 0.1.8 | 64.0, 65.6 | 43.55, 44.55 | 14.3, 12.7 |
| macOS arm64 | 0.1.9 | 63.9, 64.3 | 43.25, 44.25 | 14.5, 12.4 |
| macOS arm64 | 0.1.10 | 68.6, 63.5 | 43.20, 44.40 | 13.9, 13.9 |
| Linux arm64 | 0.1.8 | 122.9, 66.0 | 73.30, 67.70 | 7.8, 7.8 |
| Linux arm64 | 0.1.9 | 71.0, 64.2 | 65.50, 67.20 | 7.0, 7.0 |
| Linux arm64 | 0.1.10 | 64.0, 78.9 | 65.10, 68.50 | 6.9, 6.9 |

Within a row, values are listed in launch order. For each of the two latency platforms, the four final runs alternated published 0.1.9 and packaged 0.1.10. All 84 captures on each platform froze the synthetic pattern and closed on Escape. Each launch followed the released benchmark schedule of 180 seconds idle, 12 idle memory samples, then 21 shortcut presses. Warm medians use presses 2 through 21. Memory uses physical footprint on macOS and private clean plus private dirty memory on Linux. Tracing was disabled for the final release and candidate runs.

MacBench SHA-256 was `5117ee446f1fdb6dac47c2be97c852b469926a85eb46825ec5bbafae3c872ec7` and the Linux harness SHA-256 was `24c9d70ea88afb221c2f2a40bc634028c847adf16b6dcfd69cc4e81bb644769b`. The candidate Mach-O from the signed Mac bundle was `d293078c504c3524209be6850e51d1b80cc1e4138c664e8e11f316d99c89446e`. The tested Linux executable was `8358cb0565ce74c3f000a050d53997f05f4362240f42c58d744952fc7d666b84`. [Per-press and per-sample values](samples.tsv)

The two 0.1.10 Mac first presses had a midpoint of 66.05 ms, versus 64.80 ms for the untraced 0.1.8 reference and 64.10 ms for the alternating 0.1.9 runs. Neither candidate run reached the historical 40.6 ms. The Linux candidate midpoint was 71.45 ms. One run beat the historical 78.5 ms, and the other exceeded it by 0.4 ms. These pairs do not establish a version-specific slowdown.

## Packaged Linux optimization trial

The final decision used real 0.1.10 packages built with the proposed application-only `s` override. The test alternated 0.1.9 and 0.1.10 on the same VM and completed all 84 captures. [Linux build and packaging](https://github.com/Microck/enquadre/actions/runs/46759758311)

| Package | First after idle, ms | Warm median, ms | Idle median, MiB |
| --- | ---: | ---: | ---: |
| 0.1.9 release | 76.1, 64.8 | 57.45, 57.55 | 7.0, 7.0 |
| 0.1.10 with `s` | 56.2, 274.2 | 60.35, 87.80 | 7.1, 7.1 |

The 274.2 ms result had a valid source timestamp and closed with one Escape. The second press took 236.1 ms. The published 0.1.8 control also had a slow run, including a 520.3 ms warm press. These observations show that timings varied in this VM, but they do not identify the cause of the variation.

The package with `s` added 393,344 installed bytes on arm64 and 264,448 bytes on amd64 compared with the same-version `z` package. The faster first run failed to repeat in the second pair, so the final Linux package keeps `z`. The tested arm64 `s` executable SHA-256 was `bcc81c8b7aa0d58da786cfa81c886222febfb41537a00c0be0a7efcfb7368c78`.

## Compiler and capture API experiments

The same Linux 0.1.8 executable measured 122.9 and 66.0 ms in the new runs, a 56.9 ms spread. The historical report compared a 40.6 ms Mac first press on 0.1.8 to 72.1 and 81.8 ms on 0.1.9. On Linux the corresponding values were 78.5 and 98.2 ms. [0.1.8 Mac samples](../run-mac-2/results-v018/enquadre-pattern.jsonl) · [0.1.9 Mac samples](../run-mac-2/results-v019/enquadre-pattern.jsonl) · [Earlier Linux run](../run-linux-2/vm-019-release/run-record.md)

The compiler controls built both optimization levels with Rust 1.100.1 from the same checkout. Each build explicitly passed the package-level `profile.dist.package.enquadre.opt-level` to Cargo and left dependencies at `z`. The Mac first press with the application rebuilt at `s` measured 66.8 and 58.1 ms. The alternating published `z` runs measured 62.6 and 53.2 ms. The signed compiler-only `s` bundle added 211,488 bytes over its `z` counterpart. A third run of that same published app took 38.5 ms, below the historical 0.1.8 sample of 40.6 ms. Separate diagnostic runs with tracing enabled measured 64.1 and 73.3 ms on the published 0.1.8 binary. The 0.1.8 references in the table used the same tracing-off settings as the candidate. [Compiler-only builds](https://github.com/Microck/enquadre/actions/runs/46726174286)

On Linux, two published 0.1.9 runs took 71.7 and 63.7 ms. The application-only `s` rebuild took 62.6 and 61.9 ms and the matching `z` rebuild took 65.5 ms. The `s` executable cost 327,808 more bytes on arm64. Both released runs and both optimization levels beat the historical 78.5 ms reference in this comparison. Across the five matched-toolchain Linux controls, all three `s` results (61.9 to 62.6 ms) were faster than the two `z` results (65.5 and 72.6 ms). They do not establish that the choice of optimization level accounts for the entire historical 98.2 ms observation.

The macOS ScreenCaptureKit single-shot diagnostic took 66.5 and 67.4 ms after idle. It also elicited a system acknowledgement on the first actual capture from a new path. The candidate uses the existing display capture API and the original release optimization settings. [Capture API builds](https://github.com/Microck/enquadre/actions/runs/46736668853)

Between 0.1.8 and 0.1.9 `src/mac_overlay.rs` was identical, while shared capture labels moved to build-time font outlines. The three changes to `src/unix.rs` concerned image conversion for the editor. The X11 overlay began displaying its dimmed snapshot directly, saving one full-screen pixmap copy before the selector draws.

The later matching-build controls measured 50.2 ms with `z` and 58.2 ms with `s` on macOS, and 72.6 ms with `z` and 62.5 ms with `s` on Linux. Each control had the same build inputs apart from the application optimization level.

The traced macOS first presses took 28.30 to 39.42 ms from shortcut receipt to the captured image. Between 7.93 and 29.49 ms of the end-to-end measurement fell outside shortcut receipt to the app's window-shown milestone. That remainder includes input delivery and the harness observing the displayed frame. A single first-press sample cannot distinguish them. Editor font decompression does not run in the native first-frame capture path.

## First launch

A fresh installation of the signed final bundle opened onboarding. A second installation used a new test bundle identifier and a deliberately invalid shortcut. Onboarding opened in both cases. During each 15-second observation no system consent dialog process appeared. The ordinary launch wrote no app diagnostics. The second launch logged the expected shortcut warning, and `usernoted` recorded delivery of the native notification. Both used isolated settings and login-item directories.

The old startup code could call AppleScript when shortcut registration failed or an update was available. An ordinary release launch did not call it in this test. The candidate posts those messages through `UNUserNotificationCenter` with provisional authorization. It also no longer asks Core Graphics for an image of its own blank panel while warming the overlay.

On a successful launch, `appleeventsd` asked TCC for the welcome process's designated identity. The missing AppleEvents entitlement diagnostic occurred inside that query, which returned success. The separate screen capture acknowledgement appeared at the first actual screenshot. On the final candidate `replayd` recorded the screenshot at 21:55:43.208 local time and `SCAlert showAlertWithTitle` at 21:55:43.222. Newly signed copies of the compiler control, the two capture API candidates and the final candidate reproduced this acknowledgement on their first capture. Interrupted attempts were excluded, including one later compiler-control run in which the observer stream stopped delivering frames. The candidate preserves the system's Screen Recording permission flow. [Scoped launch and capture observations](consent.txt)

The standalone save check produced two 800 × 600 PNG files from the same synthetic rectangle. The background matched the control in both files. Enabling Include Cursor changed 476 pointer pixels and disabling it changed zero. The notification daemon delivered both save notifications after the CLI captures.

## Package sizes

| Platform | 0.1.9 download, B | 0.1.10 download, B | 0.1.9 installed, B | 0.1.10 installed, B |
| --- | ---: | ---: | ---: | ---: |
| macOS arm64 | 2,033,846 | 2,021,774 | 3,949,163 | 3,926,685 |
| macOS x64 | 2,203,862 | 2,204,428 | 4,625,851 | 4,629,501 |
| Linux arm64 | 3,732,420 | 3,731,968 | 10,242,492 | 10,242,542 |
| Linux amd64 | 4,014,200 | 4,014,792 | 12,422,532 | 12,422,582 |
| Windows x64 | 1,895,020 | 1,894,499 | 4,197,902 | 4,197,902 |
| Windows arm64 | 1,724,744 | 1,724,386 | 3,795,435 | 3,795,435 |

macOS sizes use the DMG length and the sum of regular files in its mounted app. The candidate images use the release DMG settings, have timestamped Developer ID signatures, passed `hdiutil verify`, and match the signed staged app file for file. The published DMGs are notarized and stapled. The candidate DMGs were signed for this test without notarization or stapling. The final signed DMG SHA-256 digests are `156394350de360f6491b519a80e0313f4a72372ee68343b3b0418624feb4bf7b` (arm64) and `5cadac04e6c90560672d7ac7c959004c0058f9372211c424939e6db8cc8d4f1b` (x64). After each signing batch, the original keychain search list matched byte for byte and the temporary keychain and transferred signing files were gone.

Linux sizes use the release tar.xz and its five regular files. Both Windows runners silently installed the official and candidate installers, then compared the executable, license and uninstaller. [Final CI artifacts and install measurements](https://github.com/Microck/enquadre/actions/runs/46742031240)

After the runs, Cinnamon had its original 900-second idle delay and enabled lock. The VM shut down, CleanShot X was running, and the capture harness and app had exited.
