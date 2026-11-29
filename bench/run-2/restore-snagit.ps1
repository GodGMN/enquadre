# Final put-back of the owner's Snagit: stops it, restores its data and registry from the backup
# taken before the first Snagit run, and starts it once (a start itself writes Snagit's launch
# counter, so that one value ends one higher than found).
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\restore-snagit.log" -Force | Out-Null
try {
  Restore-SnagitData
  Start-Process $OwnerSnagit; Start-Sleep 20
  "running: $((Get-Process Enquadre, Lightshot, Snagit32, SnagitEditor, SnagPriv -EA 0 | ForEach-Object Name) -join ',')"
} finally {
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
