# Linux X11 capture timing audit

Ubuntu 24.04 arm64 on the six-vCPU Lima VM linux-bench, Cinnamon X11, 2624 × 1644, Apple M5 host. Tool versions from dpkg: ksnip 1.10.1-1build2, Flameshot 15.0.0-1, KDE Spectacle 23.08.5-0ubuntu3, Shutter 0.99.2-4. Enquadre is the official v0.1.8 arm64 tarball. Its SHA-256 matched the release manifest before extraction. No paid resources. VM evidence directory: ~/bench-linux/latency-audit-1201.

## What changed between the historical runs

The file at Git revision 0e83cef3 is byte-identical to main (e22fb5f1). The VM had a newer executable beside that old source. The raw rows identify the two formats. Rebuilding the old source reproduced linux-latency-20261129 (SHA-256 3b95084ad3f6b29add773520e412d912b092468aa65eb05ccd5b5627436a4fd3). Rebuilding the VM's fix-016/stack-final.c with its contemporary editor header and editor command dispatch reproduced the later executable byte for byte (094f18c9f12b313fab3e3a20d32e0f17205c9a343dc21b3b169d90018ca41914). The reconstructed complete source is in the VM evidence directory at provenance/linux-latency.c.

Both versions start the command timer just before the first fork. The grandchild execs /bin/sh -c and the timer waits only for the intermediate child. CLI process startup, session connection, IPC to any resident, rendering and compositing are timed. For a chord, the harness sends the modifiers, synchronizes X, then timestamps just before sending the final key-down. Neither version intentionally sleeps one second inside either timing path.

Both identify `appear` as the first sample after 15 ms at which the still region's mean green channel differs from the pre-trigger mean by more than 3. An undimmed overlay can leave it null. The 15 ms cutoff censors a fast appearance.

- The original `frozen` scans backwards for the last consecutive change of more than 1 in mean moving-probe brightness after 15 ms. That change must be at least 300 ms before the requested end. It ignores the baseline-to-first-read transition and does not check the actual span of the final samples. The original Enquadre file has six missing warm freezes. Its median over 14 observed warm presses was 66.05 ms. It cannot provide a 20-press warm median.
- The later binary checks that the pattern is live before triggering, includes the baseline-to-first-read change and drops the 15 ms floor for freeze detection. It timestamps `covered` when X hit-testing finds the same different root child at both probe centers. It uses the later of coverage and the last moving-pixel change, then requires at least 300 ms of observed stability. Coverage may precede visible pixels by a compositor frame or more. A command-run floor covered the probes at a median 5.5 ms but settled visibly at 66.75 ms.
- The later working-copy source in the repository before this audit already had a snap-target window and had removed coverage as a timestamp. That source did not build the historical vm-017-pattern executable.

## The one-second discrepancy

The VM rebooted before the 01:26 series. Its saved env.sh still set SESSION_MANAGER to an ICE socket ending in 11769. The active Cinnamon socket ended in 1265. The stale socket generated Qt session-management errors for each launch. In the controlled test, substituting the current manager address made the errors disappear. The same newer executable had already produced both fast and slow ksnip rows across the historical 00:21 and 01:26 runs. The newer scoring algorithm alone cannot explain the difference.

The table reports the median of three independent settled-pixel observations per condition, in milliseconds. These short diagnostic series include their first press. The final 21-press measurements use a separate idle protocol.

| Tool | Current session | Stale session |
| --- | ---: | ---: |
| Enquadre | 77.8 | 77.3 |
| ksnip | 153.7 | 1142.4 |
| Flameshot | 215.6 | 1196.3 |
| Spectacle | 737.7 | 1758.9 |
| Shutter | 837.1 | 853.8 |

Shutter's historical 1226.1 ms median used only 19 of 20 warm presses. The session-address test did not reproduce that slowdown for Shutter. A stale-session Shutter trial also gave a brightness-only freeze at 785.6 ms while the final encoded frame first appeared at 853.8 ms. A brightness value can repeat across different frames.

## Independent observation

The verification build draws a second strip of 14 grayscale bars. Two bars give the black and white reference under any overlay tint, and twelve encode the low bits of the monotonic clock in 8 ms ticks. A second X client calls XGetImage on a single 112-pixel scanline every approximately 2 ms and records each read's start, completion and 14 raw green values. It starts before the key or process launch and stops before Escape. The only shared timing input is the monotonic trigger timestamp. Its decoder never reads the harness's judgment. The raw records are compressed CSVs under witness/. Run `python3 witness/read-strips.py` to reproduce witness/summary.csv. The precise transition lies between the last different read's start and the first settled read's completion.

For the three current-session Spectacle presses, the final source ticks were 238–256 ms after launch. Those frames became continuously visible at 619–657 ms. Dimming settled at 693–749 ms. For Flameshot the final source ticks were 6–20 ms and the captured image and final tint became visible together at 206–226 ms. Shutter left the still patch unchanged in all three trials. Negative source times mean the final display contains a frame the fixture drew before the trigger. They do not measure a negative capture latency. Neither external observer can date a tool's internal readback call exactly.

## Canonical measurements

The runner uses the user systemd manager's graphical environment, isolates the resident and command processes in a transient unit, and measures 12 private-memory samples at five-second intervals after 180 seconds idle. Spectacle is launched on demand. The other four tools have a resident process. Ksnip also receives a fresh CLI invocation on each press. Private memory is Private_Clean + Private_Dirty divided by 1024, in MiB.

The fixture adds a millisecond timestamp to every animation frame, copies each completed frame in one X request, and samples a 35-pixel strip and a small still patch. It records the draw time relative to trigger (`source_frame_ms`), first observed sample of the uninterrupted final frame (`frame_visible_ms`, null if it continued from the baseline), and last change of the decoded frame, moving brightness, or still patch followed by 300 ms of observed stability (`frozen`). A uniform black calibration cover has no source timestamp. The compositor, VM and display pipeline all contribute to this externally observed result. No floor subtraction.

Two isolated Xvfb controls exercise the compiled VM binary. With F12 bound to nothing, it returned null times and `not-observed` (no-tool.jsonl). The equal-brightness control sampled two different encoded frames, kept the still patch and moving luminance identical between them, then swapped the timestamp after a 450 ms hold. It reported the final change at 558.2 ms and the captured source frame at 99.6 ms (frame-control.jsonl). The control source is in witness/frame-control.c.

## 21-press results

All five tools returned a readable final source timestamp and closed with one Escape on all 21 trials. The table gives the first trigger after idle, the median of triggers 2–21, and the median of all 12 idle memory samples. Source time dates fixture drawing and can precede the trigger.

| Tool | First settled (ms) | Warm settled (ms) | Warm source frame (ms) | Idle private memory (MiB) |
| --- | ---: | ---: | ---: | ---: |
| enquadre | 78.5 | 68.30 | -16.75 | 7.70 |
| ksnip | 167.7 | 137.40 | 1.40 | 35.80 |
| flameshot | 183.4 | 202.45 | 19.40 | 25.90 |
| spectacle | 642.2 | 639.70 | 249.30 | 0.00 |
| shutter | 794.6 | 745.40 | 635.40 | 91.40 |

- Key floor, first 76.3 ms, subsequent median 63.60 ms over 20 repetitions.
- Command floor, first 51.6 ms, subsequent median 55.40 ms over 20 repetitions.
- Self-test, first 13.8 ms, subsequent median 17.55 ms over 10 repetitions.

## Paired check of the final harness

In a separate series each tool received three triggers under the current session. The finished harness and the independent XGetImage reader observed each press together. For these runs both strips were inside the moving fixture. The entries below are the independent reader's settled times in press order. All 15 corresponding harness readings were within 1.0 ms.

| Tool | First (ms) | Second (ms) | Third (ms) |
| --- | ---: | ---: | ---: |
| Enquadre | 89.3 | 81.1 | 72.5 |
| ksnip | 150.7 | 131.2 | 109.1 |
| Flameshot | 198.7 | 190.3 | 179.2 |
| Spectacle | 634.8 | 636.4 | 648.0 |
| Shutter | 760.5 | 743.5 | 746.5 |

The width and position of the probe matter during a transition. Spectacle's wide independent strip showed the final source frame 49–53 ms before the one-pixel bars of the canonical strip became continuously decodable. Both strips settled together. During the three paired Flameshot presses the final image and stable tint arrived together. The main table therefore reports settled display latency. The first-decodable field is specific to its probe. Source frame age and the first visible UI change are separate measurements.

The paired build adds witness/paired.patch to the canonical C file and includes witness/witness.h. In the preliminary session-address tests the strip began at 38% of the screen width for Enquadre and Spectacle, and 24% for the other tools. The paired build samples at 24% for every tool. witness/summary.csv includes the start of the last different read and the completion of the first stable read. The JSONL inside each witness directory is the simultaneous harness output.

The top-level VM runner, executable and source match the tested versions. The former install is preserved at ~/bench-linux/latency-audit-1201/prior-install. After the final checks Cinnamon reported idle-delay 900 and lock-enabled true, and no benchmark capture tool or calibration process remained.
