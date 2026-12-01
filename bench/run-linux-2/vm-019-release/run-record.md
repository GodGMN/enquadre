# Linux benchmark for enquadre 0.1.9

Measured 2026-12-01, 18:33 to 18:45 UTC on `linux-bench`, the six-vCPU ARM64 Lima VM on `macbook-lan`. Ubuntu 24.04.5, kernel `6.8.0-151-generic`, Cinnamon on X11 at 2624 × 1644. The runner used the live graphical session's ICE socket. [Environment](environment.txt)

The official Linux ARM64 archive matched the release manifest. Its SHA-256 is `7e5c9c50e2f77af5c4f7b7feb38eed368a1fc7c33018a0ff61a99f6cab1c519d`. The extracted executable and archive were hashed inside the VM. [Release asset](https://github.com/Microck/enquadre/releases/download/v0.1.9/enquadre-0.1.9-linux-arm64.tar.xz) · [SHA256SUMS.txt](https://github.com/Microck/enquadre/releases/download/v0.1.9/SHA256SUMS.txt) · [Hashes](hashes.txt)

| Metric | enquadre 0.1.9 | enquadre 0.1.8 | Best competitor | 0.1.9 rank |
| --- | ---: | ---: | --- | --- |
| Warm capture | 67.6 ms | 68.3 ms | ksnip, 137.4 ms | 1 of 5 |
| First press | 98.2 ms | 78.5 ms | ksnip, 167.7 ms | 1 of 5 |
| Resident idle memory | 6.9 MiB | 7.7 MiB | Flameshot, 25.9 MiB | 1 of 4 |

The capture runner waited 180 seconds, took 12 private-memory samples five seconds apart, then triggered 21 captures. All 21 returned a source timestamp and closed with one Escape. First press is the first settled-frame time (`frozen`). Warm capture is the median of presses 2 through 21. Idle memory is the median of all 12 samples. Spectacle starts on demand and has no resident memory row. [Capture trials](enquadre-pattern.jsonl) · [Idle samples](enquadre-mem.jsonl)

The harness executable SHA-256 was `24c9d70ea88afb221c2f2a40bc634028c847adf16b6dcfd69cc4e81bb644769b`. The executable, C source, editor header and capture runner matched the 0.1.8 audit byte for byte by SHA-256. Only enquadre ran. All competitor figures come from that audit on this VM, with the same kernel, display and installed competitor versions. [Audit results](../vm-018-audit/run-record.md) · [Audit hashes](../vm-018-audit/hashes.txt)

The editor suite used the same executable and the enquadre invocation from `run-linux-2/run.sh` in its own D-Bus session. All 11 editors opened and closed. The first open took 680.0 ms and the median of the next ten was 119.9 ms. Each trial timed the edit command to window detection (`how: window`). Median private memory across all 11 trials was 83.3 MiB while editing and 8.5 MiB after close. The audit has no editor baseline, and earlier competitor editor files contained zero completed trials. [Editor trials](enquadre-editor.jsonl) · [Separate editor-session idle samples](enquadre-editor-idle.jsonl)

The previous low-disk attempt collected zero samples. This run checked Mac disk space before boot, between suites and every 15 seconds against a 2 GiB cutoff. The capture wrapper failed to restore Cinnamon's settings after sampling. I restored and verified the original 900-second idle delay and enabled lock before the editor suite, then verified both again afterward. The raw files matched their VM copies by SHA-256. After Lima timed out waiting for VZ, I requested a graceful poweroff inside the guest. `limactl stop` returned success, Lima listed `linux-bench` as `Stopped`, and the Mac reported 12 GiB free.

The size comparison uses amd64 release packages. The official 4,014,200-byte tar.xz matched SHA-256 `06cdc500bc2ebec56b59c20f46d307f747ee8ea759338e6db4a025d1cca6619c`. Its five regular files total 12,422,532 B (executable 12,412,760, license 1,064, desktop entry 217, icon 7,072 and AppStream metadata 1,419). The earlier CI candidate totaled 12,422,355 B. Competitor sizes include dependencies on stock Ubuntu Desktop 24.04 amd64. [Release archive](https://github.com/Microck/enquadre/releases/download/v0.1.9/enquadre-0.1.9-linux-amd64.tar.xz) · [Competitor size record](../../size-record.md)
