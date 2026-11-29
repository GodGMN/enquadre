# Shake-down of the editor runs only (few runs, short idle); not results.
param([string[]]$Only = @('XerahS', 'ksnip', 'PicPick', 'Snagit'))
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\trial.log" -Force | Out-Null
$owner = Pause-Owner
Backup-SnagitData
try {
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency "$Bench\latency\target\release\enquadre-bench-latency.exe" -Out "$Bench\trial-editor.json" -Idle 10 -Runs 3 -Editor -Only $Only
} finally {
  Stop-BenchTools
  Restore-SnagitData
  Restore-Owner $owner
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
