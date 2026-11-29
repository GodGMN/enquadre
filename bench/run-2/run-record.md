# Second-batch Windows benchmark: run record

Scope: measure XerahS 0.35.0, Snipaste 2.11.3, PixPin 3.6.6.0, Snagit 13.1.2 (installed, owner's
license), ksnip 1.10.1, Snow Shot 1.6.8 and PicPick 7.7.0 on `windows-10-microck` with the method of
`bench/windows.ps1`. Spending: none (all free downloads). Owner's apps (enquadre, Lightshot, Snagit)
are paused and restarted around every run by `common.ps1`.

## State found before the bench (2026-11-29 01:13)

- Running: enquadre (portable), Lightshot 5.5.0.7 (started at sign-in), Snagit32 + SnagPriv +
  SnagitEditor /X (started 01:06).
- Lightshot hotkeys (HKCU\Software\SkillBrains\Lightshot): main = Delete, save full screen =
  Shift+F12.
- Snagit data backed up to `D:\enquadre-bench\snagit-backup` (LocalAppData\TechSmith,
  AppData\TechSmith, HKCU\Software\TechSmith) and restored after every run that starts Snagit.

## Settings changed (all in the portable copies, deleted at the end)

- XerahS: `SilentRun` true (start in tray; closing its main window otherwise quits it). Editor runs:
  region workflow `AfterCaptureJob` = AnnotateImage.
- PicPick: editor runs: `CaptureShowNotification=0` (opens the editor instead of the "capture
  taken" popup).
- Snagit: nothing changed.

## Findings during setup

- Default region shortcuts: XerahS Ctrl+Shift+X, Snipaste F1, PixPin Ctrl+1, ksnip Alt+Shift+R,
  Snow Shot F1, PicPick Shift+PrintScreen, Snagit PrintScreen.
- Snipaste and PixPin ask "abort snipping?" on Escape; the latency tool answers with Enter.
- XerahS's first whole-screen redraw (~110 ms) is not its overlay; the overlay window comes at
  ~350-900 ms. Frame changes now count only with the tool's window in front.
- Lightshot's Shift+F12 is held by another program once Lightshot is restarted (it stays taken
  with Lightshot and all of Snagit stopped); Lightshot's main hotkey (Delete) registers fine.

## Runs

- `run-final.ps1` 02:47-03:42: latency for all 7 (results in `../windows-results-2.json`), editor
  runs for all 7. XerahS and PicPick editor runs were wrong in that pass (an overlay on another
  monitor taken for XerahS's editor; PicPick's per-tab save questions outran the harness) and
  were repeated by `rerun-editor.ps1` 03:43-03:49 after harness fixes; `../windows-editor-2.json`
  uses the rerun for those two.
- `restore-snagit.ps1` 03:5x: final restore of Snagit's data and registry, then one start.

## Cleanup (done)

- Deleted: D:\enquadre-bench, scheduled task EnquadreBench, HKCU\Software\ksnip,
  %APPDATA%\PicPick, %LOCALAPPDATA%\PixPin, %LOCALAPPDATA%\SnowShot, %TEMP%\enquadre-bench-settings.
- No tool startup entries, scheduled tasks, shell keys or profile files were left (leftovers.ps1).
- Running at the end: enquadre, Lightshot, Snagit32 + SnagitEditor + SnagPriv, as found.
- Snagit registry differs from the backup only by what one Snagit start writes (LaunchCount and
  similar counters, editor tool bar layout).
