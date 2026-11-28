# Benchmarks screenshot tools on Windows: idle memory and shortcut-to-capture-screen latency.
# Runs in the interactive desktop session (the latency tool needs the real display and input).
#
#   powershell -File bench\windows.ps1 -Tools <dir> -Latency <enquadre-bench-latency.exe> -Out <results.json>
#
# Each tool starts alone, with its default settings and default shortcut, from a portable copy in
# <dir> (Lightshot from where it is installed). After 200 s (20 s to start, 180 s idle), its
# memory is sampled every 5 s for 60 s (Task Manager's "Memory" column: the private working set,
# summed over its processes). Then the latency tool presses its shortcut 21 times. The tool is
# stopped before the next one starts, so no two tools hold the same shortcut.
#
# With -Editor, it measures each tool's editor instead (the tools with a separate editor): the time
# from asking for it after a capture to the editor on screen, and the memory with it open (see the
# latency tool's `editor` mode). ShareX and Greenshot only open their editor after a capture when
# set to, so their portable copies are set to open it and nothing else; enquadre opens it from the
# Edit button on its capture screen. Flameshot and Lightshot draw on the capture screen itself, so
# for them only the memory with a region selected is read.
param([string]$Tools, [string]$Latency, [string]$Out, [int]$Idle = 180, [int]$Runs = 21, [string[]]$Only, [string]$LightshotKeys = 'snapshot', [switch]$Editor)
$ErrorActionPreference = 'Stop'

$settings = Join-Path $env:TEMP 'enquadre-bench-settings'
New-Item -ItemType Directory -Force $settings | Out-Null
Set-Content (Join-Path $settings 'settings.txt') 'onboarded on'

# Lightshot as installed: the launcher its startup entry runs (it starts the versioned exe).
# Its shortcut is Print Screen on a fresh install; -LightshotKeys names another binding (a tool's
# shortcut does not change its timing).
$suite = @(
  @{ Name = 'enquadre';  Exe = "$Tools\enquadre\Enquadre.exe"; Procs = @('Enquadre'); Keys = 'ctrl+snapshot'; Env = @{ ENQUADRE_SETTINGS_DIR = $settings }; Then = 'tab,tab,tab,space' },
  # On Windows on Arm: the native Arm64 build (the row above runs the x64 release under emulation).
  @{ Name = 'enquadre Arm64'; Exe = "$Tools\enquadre-arm64\Enquadre.exe"; Procs = @('Enquadre'); Keys = 'ctrl+snapshot'; Env = @{ ENQUADRE_SETTINGS_DIR = $settings }; Then = 'tab,tab,tab,space' },
  @{ Name = 'ShareX';    Exe = "$Tools\ShareX\ShareX.exe"; Args = '-silent'; Procs = @('ShareX'); Keys = 'ctrl+snapshot'; Then = 'release' },
  # ShareX 21, the last release before 22 moved its interface to Avalonia; many people still run it.
  @{ Name = 'ShareX 21'; Exe = "$Tools\ShareX21\ShareX.exe"; Args = '-silent'; Procs = @('ShareX'); Keys = 'ctrl+snapshot'; Then = 'release' },
  @{ Name = 'Greenshot'; Exe = "$Tools\Greenshot\Greenshot.exe"; Procs = @('Greenshot'); Keys = 'snapshot'; Then = 'release' },
  @{ Name = 'Flameshot'; Exe = (Get-ChildItem "$Tools\flameshot" -Recurse -Filter flameshot.exe | Select-Object -First 1).FullName; Procs = @('flameshot'); Keys = 'snapshot'; Then = 'overlay' },
  @{ Name = 'Lightshot'; Exe = 'C:\Program Files (x86)\Skillbrains\lightshot\Lightshot.exe'; Procs = @('Lightshot'); Keys = $LightshotKeys; Then = 'overlay' }
)

function Version($path) { if ($path) { (Get-Item $path).VersionInfo.ProductVersion } }
function PrivateMB($names) {
  if (-not $names) { return $null }
  $ids = @(Get-Process -Name $names -ErrorAction SilentlyContinue | ForEach-Object Id)
  if (-not $ids) { return 0 }
  $sum = (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $ids -contains $_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum
  [math]::Round($sum / 1MB, 1)
}
# Sets a portable ShareX or Greenshot to open its editor after a capture and do nothing else.
function OpenEditorAfterCapture($t) {
  $dir = Split-Path $t.Exe
  if ($t.Procs -contains 'ShareX') {
    $config = Join-Path $dir 'ShareX\ApplicationConfig.json'
    New-Item -ItemType Directory -Force (Split-Path $config) | Out-Null
    if (Test-Path $config) {
      (Get-Content $config -Raw) -replace '"AfterCaptureJob": "[^"]*"', '"AfterCaptureJob": "AnnotateImage"' | Set-Content $config
    } else {
      '{ "DefaultTaskSettings": { "AfterCaptureJob": "AnnotateImage" } }' | Set-Content $config
    }
  } elseif ($t.Procs -contains 'Greenshot') {
    # The first line keeps Greenshot storing its settings next to it (a portable copy's marker).
    @(';dummy config, used to make greenshot store the configuration in this directory',
      '[Core]', 'Language=en-US', 'IsFirstLaunch=False', 'Destinations=Editor',
      '[Editor]', 'SuppressSaveDialogAtClose=True') | Set-Content (Join-Path $dir 'greenshot.ini')
  }
}
# The size of a tool's folder on disk, in MB (enquadre is one file; the others are folders).
function DiskMB($t) {
  if (-not $t.Exe) { return $null }
  $dir = if ($t.Name -like 'enquadre*') { $t.Exe } elseif ($t.Name -eq 'Flameshot') { Split-Path (Split-Path $t.Exe) } else { Split-Path $t.Exe }
  [math]::Round((Get-ChildItem $dir -Recurse -File | Measure-Object Length -Sum).Sum / 1MB, 1)
}
function Median($values) { $s = @($values | Sort-Object); if ($s.Count) { $s[[int][math]::Floor(($s.Count - 1) / 2)] } }

$results = @()
if ($Only) { $suite = @($suite | Where-Object { $Only -contains $_.Name }) }
if ($Editor) { $suite = @($suite | Where-Object Then); if (-not $PSBoundParameters.ContainsKey('Idle')) { $Idle = 10 } }
foreach ($t in $suite) {
  if ($t.Exe -and -not (Test-Path $t.Exe)) { Write-Host "skip $($t.Name): not found"; continue }
  Write-Host "== $($t.Name)"
  if ($Editor) { OpenEditorAfterCapture $t }
  if ($t.Exe) {
    $info = New-Object System.Diagnostics.ProcessStartInfo $t.Exe
    if ($t.Args) { $info.Arguments = $t.Args }
    $info.UseShellExecute = $false
    if ($t.Env) { foreach ($k in $t.Env.Keys) { $info.EnvironmentVariables[$k] = $t.Env[$k] } }
    [System.Diagnostics.Process]::Start($info) | Out-Null
    # A first run can open a welcome window (ShareX does, even with -silent); close it like a new
    # user would, so the tool sits in the tray as it normally does.
    Start-Sleep -Seconds 20
    Get-Process -Name $t.Procs -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    Start-Sleep -Seconds $Idle
  }
  if ($Editor) {
    $names = ($t.Procs | ForEach-Object { "$_.exe" }) -join ','
    $lines = @(& $Latency editor $t.Keys $Runs $names $t.Then | ForEach-Object { $_ | ConvertFrom-Json })
    $opens = @($lines | Where-Object { $null -ne $_.editor_mb })
    $results += [pscustomobject]@{
      tool = $t.Name; version = (Version $t.Exe); disk_mb = (DiskMB $t)
      idle_mb = ($lines | Where-Object { $null -ne $_.idle_mb } | Select-Object -First 1).idle_mb
      first_ms = ($opens | Select-Object -First 1).ms
      median_ms = (Median ($opens | Select-Object -Skip 1 | Where-Object ms | ForEach-Object { [double]$_.ms }))
      editor_mb = (Median ($opens | ForEach-Object { [double]$_.editor_mb }))
      after_close_mb = (Median ($opens | ForEach-Object { [double]$_.after_mb }))
      misses = @($lines | Where-Object { $_.miss }).Count
      runs = $lines
    }
    Write-Host ($results[-1] | ConvertTo-Json -Compress -Depth 4)
    Get-Process -Name $t.Procs -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep -Seconds 3
    continue
  }
  $memory = @()
  if ($t.Procs) { for ($i = 0; $i -lt 12; $i++) { $memory += PrivateMB $t.Procs; Start-Sleep -Seconds 5 } }
  $presses = @(& $Latency $t.Keys $Runs 1500 | ForEach-Object { $_ | ConvertFrom-Json })
  $times = @($presses | Where-Object { $_.ms } | ForEach-Object { [double]$_.ms })
  $results += [pscustomobject]@{
    tool = $t.Name; version = (Version $t.Exe); keys = $t.Keys; disk_mb = (DiskMB $t)
    idle_private_mb = (Median $memory); memory_samples = $memory
    first_ms = ($presses | Select-Object -First 1).ms
    median_ms = (Median ($times | Select-Object -Skip 1))
    misses = @($presses | Where-Object { $_.miss }).Count
    runs_ms = $times
    windows = @($presses | ForEach-Object window | Where-Object { $_ } | Sort-Object -Unique)
    closed = @($presses | ForEach-Object closed | Group-Object | ForEach-Object { "$($_.Name)=$($_.Count)" })
  }
  Write-Host ($results[-1] | ConvertTo-Json -Compress)
  if ($t.Procs) { Get-Process -Name $t.Procs -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep -Seconds 3 }
}
$machine = [pscustomobject]@{
  os = (Get-CimInstance Win32_OperatingSystem).Caption + ' ' + [Environment]::OSVersion.Version
  cpu = (Get-CimInstance Win32_Processor).Name.Trim()
  gpu = (Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Virtual|Parsec' } | Select-Object -First 1).Name
  date = (Get-Date -Format 'yyyy-MM-dd')
}
[pscustomobject]@{ machine = $machine; results = $results } | ConvertTo-Json -Depth 6 | Set-Content $Out
Write-Host "done: $Out"
