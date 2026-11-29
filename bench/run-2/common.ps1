# Shared by the second-batch run scripts (dot-source it). Pauses the owner's own screenshot tools
# (enquadre, Lightshot, Snagit) so each tool under test runs alone, and starts again exactly the
# ones that were running. Snagit is the owner's licensed install: it is stopped and started as is,
# never reconfigured here.
$Bench = 'D:\enquadre-bench'
$OwnerEnquadre = 'C:\Users\Microck\.t3\projects\https-github-com-microck-recortao\target\portable\Enquadre.exe'
$OwnerLightshot = 'C:\Program Files (x86)\Skillbrains\lightshot\Lightshot.exe'
$OwnerSnagit = 'C:\Program Files (x86)\TechSmith\Snagit 13\Snagit32.exe'

function Pause-Owner {
  $state = [pscustomobject]@{
    Enquadre = [bool](Get-Process Enquadre -EA 0 | Where-Object Path -eq $OwnerEnquadre)
    Lightshot = [bool](Get-Process Lightshot -EA 0)
    Snagit = [bool](Get-Process Snagit32 -EA 0)
  }
  "owner apps running: $($state | ConvertTo-Json -Compress)"
  Get-Process Enquadre -EA 0 | Where-Object Path -eq $OwnerEnquadre | Stop-Process -Force
  Get-Process Lightshot -EA 0 | Stop-Process -Force
  Get-Process Snagit32, SnagitEditor, SnagPriv -EA 0 | Stop-Process -Force -EA 0
  Start-Sleep 3
  $state
}

function Restore-Owner($state) {
  # The order they started in before the bench: Lightshot (at sign-in), enquadre, then Snagit last.
  # Started together, Snagit can take Print Screen before Lightshot and Lightshot then warns that it
  # could not register its hotkeys, so each gets a few seconds to start.
  if ($state.Lightshot -and -not (Get-Process Lightshot -EA 0)) { Start-Process $OwnerLightshot; Start-Sleep 8 }
  if ($state.Enquadre -and -not (Get-Process Enquadre -EA 0 | Where-Object Path -eq $OwnerEnquadre)) { Start-Process $OwnerEnquadre; Start-Sleep 5 }
  if ($state.Snagit -and -not (Get-Process Snagit32 -EA 0)) { Start-Process $OwnerSnagit }
  Start-Sleep 15
  "owner apps after restore: " + ((Get-Process Enquadre, Lightshot, Snagit32, SnagitEditor, SnagPriv -EA 0 | ForEach-Object Name) -join ',')
}

# Stops every process started from the bench's tools folder (a tool can spawn helpers with other
# names, such as PixPinAuxiliary or snow-shot's OCR process).
function Stop-BenchTools {
  Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$Bench\tools\*" } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -EA 0 }
}

# Snagit saves every capture to its library and remembers recent files and window positions. Its
# data folders and registry key are copied once, before the first Snagit run, and put back exactly
# (with Snagit stopped) after the last one, so the owner's install ends as it was found.
$SnagitBackup = "$Bench\snagit-backup"
$SnagitDirs = @("$env:LOCALAPPDATA\TechSmith", "$env:APPDATA\TechSmith")
function Backup-SnagitData {
  if (Test-Path "$SnagitBackup\done") { return }
  New-Item -ItemType Directory -Force $SnagitBackup | Out-Null
  $i = 0
  foreach ($d in $SnagitDirs) { robocopy $d "$SnagitBackup\$i" /E /COPY:DAT /DCOPY:T /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null; $i++ }
  reg export HKCU\Software\TechSmith "$SnagitBackup\techsmith.reg" /y | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'reg export failed' }
  'ok' | Set-Content "$SnagitBackup\done"
  "snagit data backed up"
}
function Restore-SnagitData {
  if (-not (Test-Path "$SnagitBackup\done")) { return }
  Get-Process Snagit32, SnagitEditor, SnagPriv -EA 0 | Stop-Process -Force -EA 0
  Start-Sleep 2
  $i = 0
  # /MIR makes each folder an exact copy of its backup (removes the captures added by the runs).
  foreach ($d in $SnagitDirs) { robocopy "$SnagitBackup\$i" $d /MIR /COPY:DAT /DCOPY:T /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
    # Robocopy exit codes 8 and up mean some files were not copied; FAILED keeps the backup.
    if ($LASTEXITCODE -ge 8) { "robocopy $d FAILED with exit $LASTEXITCODE" } else { "robocopy $d exit $LASTEXITCODE" }
    $i++
  }
  reg delete HKCU\Software\TechSmith /f | Out-Null
  reg import "$SnagitBackup\techsmith.reg" 2>&1 | Out-Null
  if ($LASTEXITCODE -ne 0) { "REG IMPORT FAILED: restore $SnagitBackup\techsmith.reg by hand" } else { "snagit data restored" }
}
