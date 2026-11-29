# Repeats the editor runs of the tools whose first editor pass the harness got wrong (see
# run-record.md): XerahS and PicPick.
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\rerun-editor.log" -Force | Out-Null
"start $(Get-Date)"
$owner = Pause-Owner
try {
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency "$Bench\latency\target\release\enquadre-bench-latency.exe" -Out "$Bench\editor-2b.json" -Runs 11 -Editor -Only 'XerahS', 'PicPick'
} finally {
  Stop-BenchTools
  Restore-Owner $owner
  "end $(Get-Date)"
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
