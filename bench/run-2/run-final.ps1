# The overnight run of the second batch: idle memory and shortcut latency (21 presses after 3 min
# idle), then the editor runs (11 each). The portable configs go back to how the tools left them on
# first start (pristine copies) before the latency runs, so only XerahS's start-in-tray differs from
# defaults there; the editor runs then make the changes windows.ps1 describes.
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\run-final.log" -Force | Out-Null
$L = "$Bench\latency\target\release\enquadre-bench-latency.exe"
$new = 'XerahS', 'Snipaste', 'PixPin', 'ksnip', 'Snow Shot', 'PicPick', 'Snagit'
"start $(Get-Date)"
$owner = Pause-Owner
Backup-SnagitData
try {
  Copy-Item "$Bench\pristine\picpick.ini" "$Bench\tools\PicPick\picpick.ini" -Force
  Copy-Item "$Bench\pristine\WorkflowsConfig-*.json" "$Bench\tools\XerahS\XerahS\Settings\" -Force
  Copy-Item "$Bench\pristine\ApplicationConfig.json" "$Bench\tools\XerahS\XerahS\Settings\" -Force
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out "$Bench\results-2.json" -Only $new
  & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out "$Bench\editor-2.json" -Runs 11 -Editor -Only $new
} finally {
  Stop-BenchTools
  Restore-SnagitData
  Restore-Owner $owner
  "end $(Get-Date)"
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
