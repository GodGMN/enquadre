# Third run: enquadre 0.1.2 (the release's x64 portable) alone, with the method of windows.ps1
# (180 s idle, 21 presses). Run in the interactive session through the EnquadreBench scheduled
# task, from D:\enquadre-bench with run-2's common.ps1 next to it. Only the owner's apps that
# were running are started again.
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\run-3.log" -Force | Out-Null
$L = "$Bench\latency\target\release\enquadre-bench-latency.exe"
"start $(Get-Date)"
$owner = Pause-Owner
try {
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out "$Bench\results-3.json" -Only 'enquadre'
} finally {
  Stop-BenchTools
  Restore-Owner $owner
  "end $(Get-Date)"
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
