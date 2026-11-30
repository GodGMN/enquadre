# Fourth run: every Windows tool of the published results, timed with the latency tool's `pattern`
# mode (the content-checked timing of the macOS and Linux harnesses), unattended. Runs in the
# interactive session through the EnquadreBench scheduled task, from D:\enquadre-bench with
# windows.ps1, run-2's common.ps1, the tools from setup.ps1 and bench/latency built there.
#
# In order: wait until the PC has had no input for 5 minutes; pause the owner's apps; the self-test
# and the floor; a 3-press probe of enquadre, ShareX and Flameshot. If any of those shows the
# method failing, the reason goes to FAILED.txt and the full run is skipped. Otherwise every tool
# is run with windows.ps1's protocol (alone, defaults, 180 s idle, memory, 21 presses). Then the
# owner's apps are restored as found, Snagit's data is put back, and everything is removed but
# D:\enquadre-bench\results, which ends with progress.log, run-4.log (the full transcript), the
# data files and DONE.txt or FAILED.txt. The task deletes itself last.
. "$PSScriptRoot\common.ps1"
$Results = "$Bench\results"
New-Item -ItemType Directory -Force $Results | Out-Null
Start-Transcript "$Results\run-4.log" -Force | Out-Null
$L = "$Bench\latency\target\release\enquadre-bench-latency.exe"
$Tools = 'enquadre', 'Flameshot', 'ShareX', 'ShareX 21', 'Lightshot', 'Greenshot', 'XerahS', 'Snipaste', 'PixPin', 'ksnip', 'Snow Shot', 'PicPick', 'Snagit'
# Only tools known to show a frozen copy above the pattern are probes. Flameshot is not one: on
# Windows its capture screen dims the live screen (the square keeps moving under it at half
# brightness, traced on 2026-11-30). Greenshot's probe left the pattern on top on 2026-11-30, to be
# traced separately. Either is a per-tool result of the full run, not a failure of the method.
$ProbeTools = 'enquadre', 'ShareX'
function Log($message) {
  $line = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $message"
  Add-Content "$Results\progress.log" $line
  $line
}
# The JSON lines a latency-tool command printed, saved to $file and parsed.
function Run-Latency($file, [string[]]$arguments) {
  $lines = @(& $L @arguments)
  $lines | Set-Content "$Results\$file"
  @($lines | Where-Object { $_ -like '{*' } | ForEach-Object { $_ | ConvertFrom-Json })
}
function Median($values) { $s = @($values | Sort-Object); if ($s.Count) { $s[[int][math]::Floor(($s.Count - 1) / 2)] } }

Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Idle {
  [StructLayout(LayoutKind.Sequential)] struct LASTINPUTINFO { public uint cbSize; public uint dwTime; }
  [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LASTINPUTINFO i);
  public static uint Seconds() { var i = new LASTINPUTINFO(); i.cbSize = 8; GetLastInputInfo(ref i); return ((uint)Environment.TickCount - i.dwTime) / 1000; }
}
'@

# What the tools under test may create in the profile; only what is new at the end is removed.
$LeftoverPattern = 'xerahs|snipaste|pixpin|ksnip|snow.?shot|picpick|flameshot|greenshot|sharex'
$RunKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Leftovers {
  @(Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA, "$env:USERPROFILE\Documents", "$env:USERPROFILE\Pictures", $env:USERPROFILE -Directory -EA 0 | Where-Object Name -match $LeftoverPattern | ForEach-Object FullName) +
  @(Get-ChildItem HKCU:\Software -EA 0 | Where-Object PSChildName -match $LeftoverPattern | ForEach-Object PSPath) +
  @((Get-Item $RunKey).GetValueNames() | Where-Object { $_ -match $LeftoverPattern } | ForEach-Object { "run:$_" })
}

$owner = $null
$failure = $null
$completed = $false
Log "start; job on $env:COMPUTERNAME as $env:USERNAME"
try {
  # The owner said the PC is free from 01:30; still, nothing starts while someone is using it.
  $waited = Get-Date
  while ([Idle]::Seconds() -lt 300) {
    if (((Get-Date) - $waited).TotalHours -ge 3) { throw "the PC was never idle for 5 minutes between $waited and $(Get-Date)" }
    Start-Sleep 30
  }
  Log "idle for $([Idle]::Seconds()) s"
  $leftoversBefore = Leftovers
  Log "profile entries matching the tools before the run: $($leftoversBefore -join '; ')"
  # Another screenshot tool holding a shortcut would answer the presses; common.ps1 only pauses
  # enquadre, Lightshot and Snagit, so any other one stops the job rather than being touched.
  $others = @(Get-Process -EA 0 | Where-Object { $_.Name -match 'sharex|greenshot|flameshot|snipaste|pixpin|ksnip|snow_shot|picpick|xerahs' -and $_.Path -notlike "$Bench\*" })
  if ($others) { throw "another screenshot tool is running: $(($others | ForEach-Object { "$($_.Name) ($($_.Path))" }) -join ', ')" }
  $owner = Pause-Owner | Select-Object -Last 1
  Log "owner apps found running: enquadre=$($owner.Enquadre) Lightshot=$($owner.Lightshot) Snagit=$($owner.Snagit); paused"
  Backup-SnagitData | Out-Null
  Log 'snagit data backed up'

  # Calibrations. Self-test: the harness stops its own square (the floor of the method itself).
  $self = Run-Latency 'selftest.jsonl' @('pattern', 'selftest', '21', '500')
  $selfTimes = @($self | Where-Object { $null -ne $_.selftest_frozen } | ForEach-Object { [double]$_.selftest_frozen })
  Log "self-test: $($selfTimes.Count)/21 seen, median $(Median $selfTimes) ms, range $(($selfTimes | Measure-Object -Minimum -Maximum | ForEach-Object { "$($_.Minimum)-$($_.Maximum)" })) ms"
  if ($selfTimes.Count -lt 19) { throw "self-test failed: the harness saw its own change in only $($selfTimes.Count) of 21 runs ($(($self | Where-Object error | ForEach-Object error) -join '; '))" }
  # Floor: a black topmost window mapped the instant its hotkey (Ctrl+Shift+F11) arrives.
  $floor = Start-Process $L -ArgumentList 'floor' -WindowStyle Hidden -PassThru
  Start-Sleep 2
  try { $floorRuns = Run-Latency 'floor.jsonl' @('pattern', 'ctrl+shift+f11', '21', '1500') } finally { Stop-Process -Id $floor.Id -Force -EA 0 }
  $floorTimes = @($floorRuns | Select-Object -Skip 1 | Where-Object { $null -ne $_.frozen } | ForEach-Object { [double]$_.frozen })
  Log "floor: $($floorTimes.Count)/20 frozen (runs 2-21), median $(Median $floorTimes) ms, range $(($floorTimes | Measure-Object -Minimum -Maximum | ForEach-Object { "$($_.Minimum)-$($_.Maximum)" })) ms"
  if ($floorTimes.Count -lt 18) { throw "floor failed: the black window read as frozen in only $($floorTimes.Count) of runs 2-21 (tops: $(($floorRuns | ForEach-Object top | Sort-Object -Unique) -join ', '))" }

  # Probe: 3 presses of enquadre and two others, short idle; the method must see each tool's
  # frozen screenshot, which also shows its capture screen stacks above the pattern.
  foreach ($name in $ProbeTools) {
    $file = "$Results\probe-$($name -replace ' ', '-').json"
    & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out $file -Idle 10 -Runs 3 -Pattern -Only $name | Out-Host
    $row = (Get-Content $file -Raw | ConvertFrom-Json).results[0]
    Log "probe ${name}: frozen $(($row.runs | ForEach-Object { if ($null -ne $_.frozen) { $_.frozen } else { 'null' } }) -join ', ') ms; top $(($row.runs | ForEach-Object top | Sort-Object -Unique) -join ', ')"
    if ($row.misses -gt 1) { throw "probe failed for ${name}: no frozen screenshot seen in $($row.misses) of 3 presses (window over the probe: $(($row.runs | ForEach-Object top | Sort-Object -Unique) -join ', '); closed: $(($row.runs | ForEach-Object closed) -join ', '))" }
  }
  Log 'calibrations and probe passed; full run'

  # The full run, one windows.ps1 call per tool so one tool's error does not lose the others.
  foreach ($name in $Tools) {
    $file = "$Results\pattern-$($name -replace ' ', '-').json"
    try {
      & "$Bench\windows.ps1" -Tools "$Bench\tools" -Latency $L -Out $file -Pattern -LightshotKeys delete -Only $name | Out-Host
      $row = (Get-Content $file -Raw | ConvertFrom-Json).results[0]
      Log "${name} $($row.version): frozen median $($row.frozen_median_ms) ms ($($row.frozen_min_ms)-$($row.frozen_max_ms)), first $($row.first_frozen_ms), misses $($row.misses), idle $($row.idle_private_mb) MB"
    } catch {
      Log "${name}: ERROR $_"
      Stop-BenchTools
    }
  }
  # One results file: the machine once, a row per tool (without the per-press lines, which stay in
  # the per-tool files).
  $parts = @(foreach ($name in $Tools) { $f = "$Results\pattern-$($name -replace ' ', '-').json"; if (Test-Path $f) { Get-Content $f -Raw | ConvertFrom-Json } })
  $machine = $parts[0].machine
  $machine | Add-Member display '1920x1080 at 239 Hz (primary, the one covered and read), two more monitors attached' -Force
  [pscustomobject]@{ machine = $machine; method = 'pattern'; results = @($parts | ForEach-Object { $_.results | Select-Object * -ExcludeProperty runs }) } | ConvertTo-Json -Depth 6 | Set-Content "$Results\windows-results-pattern.json"
  $completed = $parts.Count -eq $Tools.Count
  if (-not $completed) { $failure = "only $($parts.Count) of $($Tools.Count) tools produced results (see progress.log)" }
} catch {
  $failure = "$_"
  Log "STOPPED: $failure"
} finally {
  # Cleanup, each step on its own so one failure does not skip the rest.
  try { Get-Process enquadre-bench-latency -EA 0 | Stop-Process -Force -EA 0; Stop-BenchTools; Log 'bench processes stopped' } catch { Log "stopping bench processes: $_" }
  $snagitRestored = $true
  try {
    $out = @(Restore-SnagitData)
    if ($out) { Log "snagit: $($out -join '; ')" }
    $snagitRestored = -not ($out -match 'FAILED')
  } catch { $snagitRestored = $false; Log "snagit restore: $_" }
  try { if ($owner) { Log (Restore-Owner $owner | Select-Object -Last 1) } } catch { Log "restoring owner apps: $_" }
  try {
    if ($null -ne $leftoversBefore) {
      foreach ($entry in (Leftovers | Where-Object { $leftoversBefore -notcontains $_ })) {
        if ($entry -like 'run:*') { Remove-ItemProperty $RunKey -Name $entry.Substring(4) -EA 0 } else { Remove-Item $entry -Recurse -Force -EA 0 }
        Log "removed leftover $entry"
      }
    }
    Remove-Item "$env:TEMP\enquadre-bench-settings" -Recurse -Force -EA 0
  } catch { Log "removing leftovers: $_" }
  $marker = if ($completed -and -not $failure) { 'DONE' } else { 'FAILED' }
  Log "$marker$(if ($failure) { ": $failure" })"
  Stop-Transcript | Out-Null
  # Everything but the results goes; Snagit's backup stays if putting it back failed.
  Get-ChildItem $Bench | Where-Object { $_.Name -ne 'results' -and ($snagitRestored -or $_.Name -ne 'snagit-backup') } | Remove-Item -Recurse -Force -EA 0
  "$marker $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')$(if ($failure) { "`r`n$failure" })$(if (-not $snagitRestored) { "`r`nSnagit data NOT restored: backup kept in $SnagitBackup" })" | Set-Content "$Results\$marker.txt"
  Unregister-ScheduledTask -TaskName EnquadreBench -Confirm:$false -EA 0
}
