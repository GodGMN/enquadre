# Frame trace of a few presses (FRAME_TRACE) for the tools whose capture screen the trial timed
# on a frame change rather than a new window.
param([string[]]$Only = @('XerahS', 'PixPin'))
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\probe.log" -Force | Out-Null
$L = "$Bench\latency\target\release\enquadre-bench-latency.exe"
$suite = @{
  XerahS = @{ Exe = "$Bench\tools\XerahS\XerahS.exe"; Keys = 'ctrl+shift+x'; Procs = 'XerahS.exe' }
  PixPin = @{ Exe = "$Bench\tools\PixPin\PixPin\PixPin.exe"; Keys = 'ctrl+1'; Procs = 'PixPin.exe' }
}
$env:FRAME_TRACE = '1'
$owner = Pause-Owner
try {
  foreach ($n in $Only) {
    "== $n"; Start-Process $suite[$n].Exe; Start-Sleep 15
    & $L $suite[$n].Keys 3 1500 $suite[$n].Procs 2>&1 | ForEach-Object { "$_" }
    Stop-BenchTools; Start-Sleep 2
  }
} finally {
  Stop-BenchTools
  Restore-Owner $owner
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
