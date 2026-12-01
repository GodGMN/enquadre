# Enquadre Windows performance study

## Native package measurements

All sizes are logical bytes. Windows includes the executable, license and generated uninstaller. macOS compares an ad hoc signed candidate with the notarized official ARM64 DMG. Linux uses the amd64 portable tar.xz. Each row represents a cumulative candidate.

| Candidate | Windows Setup | Windows folder | Portable ZIP | macOS DMG | macOS bundle | Linux archive | Linux folder |
|---|---:|---:|---:|---:|---:|---:|---:|
| Release 0.1.8 (e22fb5f1) | 2,216,558 | 6,493,710 | 3,073,499 | 2,380,896 | 6,016,283 | 4,365,324 | 15,146,979 |
| Shared decoder (ab251edd) | 2,140,800 | 5,493,262 | 2,693,419 | 2,206,537 | 4,943,387 | 4,125,764 | 13,517,539 |
| OS UCRT (44464d48) | 2,081,923 | 5,353,998 | 2,619,301 | 2,206,041 | 4,943,387 | 4,123,180 | 13,517,539 |
| Outlined UI labels and GPU resources (6f81d64c) | 1,901,901 | 4,762,126 | 2,347,286 | 2,027,489 | 4,444,699 | 4,015,636 | 12,980,435 |
| Compact font storage (1d070e84) | 1,983,692 | 4,405,774 | 2,338,348 | 2,098,905 | 4,097,947 | 4,097,616 | 12,623,699 |
| Omit unused grid layout (150d17c0) | 1,942,381 | 4,281,358 | 2,279,811 | 2,061,912 | 4,014,715 | 4,052,752 | 12,483,667 |
| Static annotation font parser (c2842508) | 1,927,667 | 4,243,470 | 2,260,941 | 2,048,844 | 3,981,531 | 4,046,360 | 12,454,227 |
| Strip shader reflection (1d855552) | 1,924,722 | 4,229,646 | 2,257,487 | 2,048,836 | 3,981,531 | 4,046,632 | 12,454,227 |
| Lazy path shaders (4766cbda) | 1,925,057 | 4,230,158 | 2,257,570 | 2,048,840 | 3,981,531 | 4,047,544 | 12,454,227 |
| Share UI and annotation font (1a814d60) | 1,925,126 | 4,231,694 | 2,257,725 | 2,048,996 | 3,981,531 | 4,048,148 | 12,455,763 |
| Load UI fonts during GPUI startup (bba6a873) | 1,926,051 | 4,233,742 | 2,258,947 | 2,049,992 | 3,981,579 | 4,047,484 | 12,458,707 |
| Build-time libdeflate and coalesced buffers (b6fbdeee) | 1,893,330 | 4,197,390 | 2,225,837 | 2,017,432 | 3,948,555 | 4,013,912 | 12,422,355 |
| Early Windows presentation experiment (b0c367be) | 1,894,360 | 4,197,390 | 2,225,809 | 2,017,440 | 3,948,555 | 4,015,468 | 12,422,355 |
| Single grid layer, final placement before presentation (a487fc45) | 1,894,014 | 4,197,390 | 2,226,100 | 2,017,652 | 3,948,555 | 4,014,548 | 12,422,739 |
| Smaller initial Windows atlas (5196ca4d) | 1,893,887 | 4,197,390 | 2,226,095 | 2,017,652 | 3,948,555 | 4,014,952 | 12,422,739 |
| Hidden native editor experiment (c0a42ef7) | 1,894,150 | 4,199,438 | 2,229,094 | 2,017,180 | 3,948,555 | 4,014,048 | 12,422,355 |
| DirectWrite system fonts on demand (2ea99a13) | 1,895,005 | 4,199,438 | 2,227,363 | 2,017,288 | 3,948,555 | 4,014,368 | 12,422,355 |
| First drawable swap-chain size (b489c8c3) | 1,894,609 | 4,197,390 | 2,226,235 | 2,017,284 | 3,948,555 | 4,012,696 | 12,422,355 |

## Desktop measurements

Only complete Ryzen run receipts belong in this table. The original editor protocol used an 80 ms keyboard hold for Enquadre. The revised panel starts all eight tools on left-button release. Its editor medians require eleven successful runs with ten warm samples, using the published lower-median calculation. The editor endpoint is the first desktop composition after a new visible editor window of at least 500 × 350 is detected, with the original 250 ms fallback to window detection. It does not identify the first screenshot pixel in that window. Editor memory is private working set summed over tool processes three seconds after opening or closing. Capture uses the original run-4 protocol, 21 presses after 180 s idle, with self-test and floor calibration.

| Windows column | Released 0.1.8 | b6fbdeee | b489c8c3 | Best measured competitor |
|---|---:|---:|---:|---|
| Shortcut to frozen capture | 86.5 ms | 64.7 ms | 64.8 ms | ksnip 120.6 ms |
| First capture | 117.6 ms | 89.6 ms | 93.4 ms | Flameshot 162.8 ms |
| Idle private working set | 1.2 MiB | 1.1 MiB | 1.2 MiB | Snow Shot 5.4 MiB |
| Editor opens, release clock | 52.5 ms | 36.5 ms | 29.8 ms | ksnip 30.7 ms (XerahS 9/11) |
| Editing private working set | 36.9 MiB | 30.0 MiB | 28.3 MiB | Lightshot 31.5 MiB |
| After editor close | 3.2 MiB | 1.9 MiB | 2.0 MiB | Lightshot 6.8 MiB |
| Download, Windows Setup | 2,216,558 B | 1,893,330 B | 1,894,609 B | Lightshot 2,786,328 B |
| Installed folder | 6,493,710 B | 4,197,390 B | 4,197,390 B | Lightshot 4,249,170 B |

### Capture calibrations

| Build | Self-test, all 21 | Hotkey floor, presses 2 to 21 |
|---|---:|---:|
| Released 0.1.8 | 6.3 ms (21/21) | 9.3 ms (20/20) |
| b6fbdeee | 7.1 ms (21/21) | 9.4 ms (20/20) |
| b489c8c3 | 7.5 ms (21/21) | 10.2 ms (20/20) |

Stock 0.1.8 on the original keyboard clock measured 102.6 ms. Only the button-release panel determines the new editor ranking.

The two middle warm samples were 29.8 and 31.8 ms for b489c8c3 and 30.7 and 30.8 ms for ksnip. The published lower median puts Enquadre ahead by 0.9 ms. Averaging the middle pair gives 30.80 and 30.75 ms respectively. The observed warm ranges overlapped (28.5 to 38.6 and 26.9 to 54.2 ms).

### New editor panel

| Tool | Warm lower median | Editing memory | After close |
|---|---:|---:|---:|
| enquadre | 52.5 ms | 36.9 MiB | 3.2 MiB |
| ksnip | 30.7 ms | 110.0 MiB | 110.0 MiB |
| PicPick | 60.3 ms | 77.2 MiB | 77.4 MiB |
| ShareX 21 | 98.7 ms | 171.9 MiB | 171.4 MiB |
| ShareX | 132.2 ms | 184.9 MiB | 168.5 MiB |
| Greenshot | 1617.3 ms | 49.5 MiB | 48.7 MiB |
| XerahS | 454.1 ms on 9/10 warm attempts, 2 total misses | 434.8 MiB | 432.5 MiB |
| Snagit | 476.8 ms | 412.1 MiB | 411.7 MiB |

Released 0.1.8 had 20 warm presses with both timestamps. The paired lower median from appearance to freeze was 17.3 ms.

b6fbdeee produced no separately detected appearance before freeze in any of the 21 trials.

b489c8c3 produced no separately detected appearance before freeze in any of the 21 trials.

XerahS missed attempts 1 and 2. Its driver reports 445.8 ms because the driver drops the first successful opening. The table uses the observed times among the ten scheduled warm attempts. With nine warm times recorded, any time assigned to the one missing warm attempt would put its ten-sample lower median between 445.8 and 454.1 ms.

The official Windows Setup is 2,216,558 bytes versus Lightshot’s 2,786,328 bytes. Lightshot’s installed folder contains 4,249,170 bytes.

## Isolated checks

- The official Windows release opened EXR, TIFF, JPEG, WebP, BMP and PNG. GPUI enables the default format set. A role-split link map found no EXR, TIFF, JPEG or WebP decoder roots in the tray. Splitting the binaries increased their combined size. The candidate retains the working decoders.
- The static annotation font produced the same 3,876,233 bytes across all 2,937 bundled glyphs at five sizes, including advance, kerning, bounds and raster coverage. All 16 Direct3D shader instruction streams matched byte for byte after reflection removal.
- One hosted calibration opened the same empty native window on each input. Warm lower medians were 19.9 ms for region release, 23.1 ms for button release, and 104.7 ms for the historical keyboard action. These values measure the control fixture on the hosted runner.
- The product-only source patches are under diffs. The independent measurement change is diffs/editor-release-clock.patch. All build commits are on perf/windows.

## Product changes in b489c8c3

- Capture keeps the flushed GDI bitmap and draws the complete overlay before revealing it. This removes a full image copy and the separately visible blank window reported in issue #14.
- The smaller distribution shares decoder code and font data, compresses identical font outlines at build time and uses the system UCRT on Windows. The layout build omits unused CSS Grid support. GPUI strips shader reflection and allocates its path-rendering resources when needed. The installed byte count includes the uninstaller.
- The editor converts cropped pixels by row, decodes fonts into a buffer sized from the original asset, and groups the existing background dots into one GPUI layer. The visual check compared exact pixels at two sizes. Smaller initial atlas pages reduce editing memory.
- The prestarted editor prepares immutable drawing programs as it creates its graphics device. Window setup reuses that device and the existing display handle. It looks up installed fonts on demand and allocates the first swap-chain buffers at their drawable size. Copy, Save and Cancel can exit before the prepared shaders are used.
- In a separate instrumented hosted b489c8c3 run, the warm lower medians were 24.56 ms to construct the window, 35.12 ms to submit the scene and 95.37 ms to return from the first Direct3D present. The harness endpoint on that hosted run was 61.1 ms. The Ryzen values above use the published visibility endpoint. Each platform uses its own clock and hardware.
- Applying `diffs/b489c8c3.patch` to either base and comparing the resulting product files with the built revision succeeded. `diffs/b6fbdeee-to-b489c8c3.patch` contains only the later editor changes.

## Full editor workflow on hosted Windows

A separate Windows Server 2025 runner used an Intel Xeon Platinum 8573C, Microsoft Hyper-V Video and a 1920 × 1080 display. Both builds completed all eleven selection, Edit, and close cycles. The clock starts on left-button release. Memory includes the tray and editor. These values describe that machine.

| Build | Warm editor open | First editor open | Idle in editor mode | While editing | After close |
|---|---:|---:|---:|---:|---:|
| Release 0.1.8 | 109.4 ms | 100.4 ms | 2.5 MiB | 22.3 MiB | 4.2 MiB |
| bba6a873 | 99.7 ms | 111.5 ms | 1.3 MiB | 19.1 MiB | 1.7 MiB |

## Measurement sources

- Ryzen capture, first press, and idle competitors come from `bench/windows-results-pattern.json` and `bench/run-4/run-record.md` at `00ad441d`. The original run-4 binary SHA-256 is `bd9419674ce75e83d03b1aee2e19fef90d60694171fe4753473f5a53a894eccb`. The original Windows driver is `86ac728d065e6df54f8820d3f1735320d57adac46b842b3455adaa3261e1b266`.
- The stock capture and historical-clock stock editor use the release ZIP verified against the official `SHA256SUMS.txt`. The Enquadre executable SHA-256 is `6891eb9999d7670372075c3854b5bbe07ec00524c449f05b7ba50cd90b596dc5`.
- New editor timings use the same release-clock harness and driver on every timed row. Original overlay memory values for Lightshot and Flameshot come from `bench/windows-editor-overlay.json` and `bench/windows-editor-flameshot.json`. They have no separate editor-open timing.
- Windows folder counts sum logical file lengths, including the license and NSIS uninstaller. Windows Actions 46593098735 verified the stock and selected candidate installations. `lightshot-bytes.json` contains the owner PC’s 62 installed file lengths. The installer and DMG columns use package file bytes. Linux uses the amd64 compressed archive and its extracted installed contents.
- Hosted Windows full editor receipts are in `ci-full-editor/hosted-editor`, Actions 46578508936. The selected candidate used Windows build 46592923560 and cross-platform packages and native checks 46592923656. The cumulative product patch applies to both the stock tag and the benchmark main commit. The editor harness patch applies to `00ad441d`. See `b489c8c3-patch-verification.json` for the final product.

The head of the build-only `perf/windows` branch, `7d2ed774`, has the same product tree as `b489c8c3`. The six differing paths are benchmark code and workflows. Both Windows jobs passed in run 46598462718. The native macOS and Linux packages and tests passed in run 46598462715. The measured executable remains the one from `b489c8c3`.

## Windows handoff

Cleanup finished at 2026-12-01T07:42:19.5996989Z. All 15 recorded guarded sessions matched their owner-process snapshots and returned to the Default desktop. The final process list was Enquadre (session 1). Task count 0, scratch process count 0. Only `D:\enquadre-bench\results` remained.

The Snagit profile folders and registry were restored from their pre-run snapshot.

The restored portable initially held the empty scratch folder open as its working directory. With 625 seconds of verified idle, one tray process, and no visible owner window, cleanup restarted the same executable with its existing arguments from its executable directory. The pre-run snapshot recorded the executable path and process state. Its original working directory was not recorded.
