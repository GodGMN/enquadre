# Short shake-down of the harness on the second batch (few presses, short idle) before the real
# overnight run; its numbers are not results.
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\trial.log" -Force | Out-Null
$L = "$Bench\latency\target\release\enquadre-bench-latency.exe"
$new = 'XerahS', 'Snipaste', 'PixPin', 'ksnip', 'Snow Shot', 'PicPick', 'Snagit'
$owner = Pause-Owner
Backup-SnagitData
try {
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out "$Bench\trial-latency.json" -Idle 10 -Runs 4 -Only $new
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out "$Bench\trial-editor.json" -Idle 10 -Runs 3 -Editor -Only $new
} finally {
  Stop-BenchTools
  Restore-SnagitData
  Restore-Owner $owner
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
