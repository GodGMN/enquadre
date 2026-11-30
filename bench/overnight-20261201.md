# Overnight 30 Nov to 1 Dec 2026: be #1 on every metric

Owner instruction (30 Nov, 23:59): after all tests, enquadre must be #1 on every metric on Windows, macOS and Linux. For any metric where it is not, task GPT-6.2 Astra subagents (codex, reasoningEffort xhigh) to improve it and re-test, until it is #1. The owner is asleep; this loop runs unattended.

Authorized: commits, pushes and any releases of enquadre as needed (owner, 1 Dec 00:10). On a blocker, research it (primary sources, other projects' solutions) before calling it a blocker; the owner expects #1 to be reachable. Not authorized: paid services, Codespaces, using the Windows PC outside the idle rules below, touching the user's screen beyond harness probes.

## Metrics per platform (page columns)

- Windows (run-4 harness, Ryzen 5600X PC): capture screen ms, first press ms, idle memory, editor open ms, memory while editing, memory after editor closes, download size, disk size.
- macOS (bench/mac-latency on macbook-lan): capture screen ms, first press ms, idle memory, download size, disk size. Competitors: Shottr, CleanShot X. Built-in tool dropped (owner).
- Linux (bench/linux-latency in Lima VM linux-bench): capture ms, first press ms, idle memory, editor open ms, editor memory, download and disk size. Competitors: ksnip, Flameshot, Spectacle, Shutter. GNOME Screenshot is dropped from the benchmark and the page (owner, 1 Dec: it comes preinstalled).

Re-measure competitors only when the harness, machine or their version changes (AGENTS.md).

## Standing rules

- Windows PC: overnight only, 5 minutes with no input before every desktop run; stop and restore if input appears; off the PC by 09:00 with the owner's apps restored. One agent on the PC at a time: the Windows optimization agent (thread in scheduled task e80ce9d1) owns it.
- Mac and VM: one benchmark at a time on the Mac (VM runs load the Mac). Restore Cinnamon idle-delay 900 / lock true, CleanShot running, keychain list intact.
- Each optimizer agent works in its own jj workspace from main, owns named files, verifies with the harness, and reports; I review, merge, release and re-measure.

## State

- 0.1.7 released 1 Dec 00:00 (18b1dbe8): macOS hidden-panel fix, Linux X11 memory and close-panic fixes.
- macOS 23:31 round (results-2331, fixed build, new harness): enquadre 36.1 ms / first 78.0 / 14.1 MB; Shottr 53.3 / 113.1 / 60.4; CleanShot 58.3 / 129.2 / 54.0.
- 00:30: the Mac disk filled (102 MB free) and the VM's ext4 hit I/O errors. Freed 5.8 GB (finished enquadre build targets), repaired the VM disk with e2fsck from a throwaway helper VM on an APFS clone, swapped it in; VM boots clean. Mac free ~3 GB: no builds on the Mac (size agent builds on the Linux host).
- 00:56: Linux round restarted on the new harness with the official 0.1.7 linux-arm64 binary (vm-round.log). The 23:51 round's capture pass finished at 00:21 (~/bench-linux/results-016-pattern-0021) before the disk filled; its editor suite did not.
- Queued after Linux: Mac enquadre-only run of the official 0.1.7 app (~/bench-mac-2/v017, run.py staged with that path).
- Size agent: Mac signed build 2,358,119 B download / 5,998,923 B installed, beats Shottr (2,587,276 / 7,266,713). Linux under the fair Mint method: enquadre tar.xz 4,035,684 / 12,868,442 vs Flameshot 648,490 / 3,017,766 and ksnip 1,327,278 / 5,806,993 (Mint ships Qt 5): not #1 yet; needs research into a smaller Linux build.
- Pending: enquadre-only re-measure from the official 0.1.7 downloads (~/bench-mac-2/v017, ~/bench-linux/v017); page/docs/README/docs/COPY.md update with Mac prices (enquadre Free, Shottr $12, CleanShot X $35).
- Windows: overnight agent resumes 01:30 (measure 0.1.7 first, then editor ms, edit memory, disk size).
- Known not-#1 before tonight: Windows editor open (116 vs ksnip 81), Windows edit memory (38 vs Lightshot 31.5), Windows disk (8.2 vs Lightshot 4.1), macOS and Linux download/disk size.
- Agents: size agent "Make enquadre smallest on macOS and Linux" (workspace /home/ubuntu/src/enquadre-size), started 1 Dec 00:05; check-in schedule scheduled-task:5ca4f625-04d5-401f-bc95-b65bcb8d3da0 every 30 min.
- 01:10: size agent crashed (this host out of memory: 5 GB RAM); restarted in the same thread with heavy builds moved to GitHub Actions on a branch. Linux size method changed (owner, 01:10): count each tool's package plus dependencies not in a base Ubuntu 24.04 GNOME desktop without Qt; the stock-Mint closure was unfair because Mint preinstalls Qt 5.
- Linux editor suite failed at 00:26 with "pattern is covered" for the competitors (before the disk filled); editor.h now names the covering window so the next run shows the cause.
- 01:30: size agent done; released 0.1.8 (e22fb5f1, tag v0.1.8): ranks #1 on Mac download 2,358,119 (Shottr 2,587,276), Mac installed 5,998,923 (7,266,713), Ubuntu download 4,365,108 (Shutter 15,074,568), Ubuntu installed 15,146,930 (Flameshot 64,901,727); record bench/size-record.md on main. Capture latency of 0.1.8 still to verify (panic=abort, PNG-only encoders, editor paint).
- Next: when the Linux round (0.1.7) ends and the v0.1.8 release is published, run enquadre-only on 0.1.8: Mac (run.py with base/"v018/Enquadre.app") and Linux (run-tool.sh enquadre pattern + run.sh editor suite with the v018 binary). Windows agent brief updated to measure 0.1.8 first (fires 01:50).
- 01:45: Linux capture pass (0.1.7, new harness, results-016-pattern-0126 → bench/run-linux-2/vm-017-pattern): enquadre 62.0 ms (first 370.9 right after the VM reboot), but every competitor read ~10x slower than with the old harness (ksnip 1097 vs 100, Flameshot 1159 vs 171): not publishable until validated. Agent "Validate the Linux capture harness" started (ground truth by independent recording, then a fixed canonical harness and a full re-run on 0.1.8). Editor suite: "pattern is covered" was a 24x24 Cinnamon tray icon (override-redirect); editor.h now ignores override-redirect windows of 64x64 or less.
- 01:55: 0.1.8 published (all jobs green). Notarized Mac DMG 2,380,896 B (still below Shottr 2,587,276); Linux tar.xz amd64 4,365,324 / arm64 4,035,004. The Mac 0.1.8 enquadre run aborted: CleanShot's Quick Access sidebar (308x949, level above the pattern, holding the benchmark's own captures) counts as a visible window, and CleanShot restores it on relaunch. Plan: after the harness agent frees the Mac, quit CleanShot, run enquadre-only with ~/bench-mac-2/v018 (run.py staged), then reopen CleanShot with `open -g`. The Linux harness agent holds the Mac slot now.
- 02:05: cause of the ~1 s Linux competitor times found: after the VM reboot, ~/bench-linux/env.sh kept the previous login's SESSION_MANAGER, so Qt tools waited on a dead ICE socket. Live session: ksnip ~154, Flameshot ~216, Spectacle ~738 ms (3 presses each). Not a harness bug; vm-017-pattern is invalid for competitors. Harness agent is running the canonical round on 0.1.8 and holds the Mac slot. Windows agent resumed at 01:50 (measure 0.1.8 first).
- 02:10: Windows 0.1.8 sizes (official assets, SHA verified): Setup 2,216,558 B (beats Lightshot's 2.79 MB installer), portable zip 3,073,499 B, installed 6,493,710 B (still behind Lightshot's 4.1 MB disk). The 01:53 idle probe saw only 68 s without input, so the agent backed off; next gated attempt 02:22 after 30 min idle; agent cleanup checkpoint 08:40.
