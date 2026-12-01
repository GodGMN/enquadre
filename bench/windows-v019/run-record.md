# Windows benchmark for enquadre 0.1.9

Windows 10 Pro 22H2, Ryzen 5 5600X, GTX 1660 Super, 1920 × 1080 at 239 Hz. On 1 December 2026 the PC ran build `b489c8c3`, which has the same Windows product source as release `6baea690`. Its binaries still report 0.1.8. The package sizes below come from the released 0.1.9 x64 assets.

| Measurement | Result | Source |
| --- | ---: | --- |
| First capture after 180 s idle | 93.4 ms | [Capture trials](pc-firstsize/firstsize-pattern.json) |
| Warm capture, presses 2 to 21 | 64.8 ms | [Same trials](pc-firstsize/firstsize-pattern.json) |
| Idle private working set | 1.2 MiB | [12 idle samples](pc-firstsize/firstsize-pattern.json) |
| Editor opens from mouse release | 29.8 ms | [Editor trials](pc-fair/firstsize-enquadre-editor.json) |
| Private working set while editing / after close | 28.3 / 2.0 MiB | [Same trials](pc-fair/firstsize-enquadre-editor.json) |
| Installer download / installed folder | 1,895,020 / 4,197,902 B | [Release file sizes and hashes](release-sizes.json) |

All 21 captures completed. The run-4 calibration measured 7.5 ms in the self-test and 10.2 ms for the warm hotkey floor. Competitor capture times and idle memory come from the same Ryzen PC and run-4 harness at `00ad441d` (binary SHA-256 `bd9419674ce75e83d03b1aee2e19fef90d60694171fe4753473f5a53a894eccb`). [Self-test](pc-firstsize/selftest.jsonl) · [Floor](pc-firstsize/floor.jsonl) · [Competitor capture record](../run-4/run-record.md)

Every timed editor used the left-button-release harness in `b489c8c3` on this PC. It stops at the first composition after detecting the editor window, with a 250 ms fallback to window detection. Opening times use the lower middle of ten warm samples. Enquadre and ksnip both opened 11 times. Their middle pairs were 29.8 and 31.8 ms for enquadre, 30.7 and 30.8 ms for ksnip. The paired averages were 30.80 and 30.75 ms, a tie for publication. XerahS opened 9 of 11 times. Its time is unranked and its memory figures use those nine observations. [Competitor editor trials](pc-fair/) · [Study report as recorded](results.md) · [Cleanup receipt](cleanup.json)

Lightshot, Flameshot, Snow Shot, Snipaste and PixPin edit in the capture overlay. Their memory measurements come from the earlier Windows editor harness on this PC. [Lightshot overlay](../windows-editor-overlay.json) · [Flameshot overlay](../windows-editor-flameshot.json) · [Other overlays](../windows-editor-2.json)

The release installer and portable ZIP matched the release manifest. Both contain the same 4,139,008-byte executable and 1,085-byte license. The installer also writes a 57,809-byte uninstaller. Its reconstructed NSIS payload passed the embedded CRC and archive checks. The measured candidate folder was 4,197,390 B. The released folder is 512 B larger. Lightshot's installer is 2,786,328 B and its folder contains 4,249,170 B. Windows folder and memory values use MiB (1,048,576 bytes). Downloads use MB (1,000,000 bytes). [Candidate install receipt](ci-firstsize-installed/installed-bytes/installed.json) · [Lightshot file lengths](pc-fair/lightshot-bytes.json) · [Release manifest](https://github.com/Microck/enquadre/releases/download/v0.1.9/SHA256SUMS.txt)
