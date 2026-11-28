# Benchmarks screenshot tools on Windows: idle memory and shortcut-to-capture-screen latency.
# Runs in the interactive desktop session (the latency tool needs the real display and input).
#
#   powershell -File bench\windows.ps1 -Tools <dir> -Latency <enquadre-bench-latency.exe> -Out <results.json>
#
# Each tool starts alone, with its default settings and default shortcut, from a portable copy in
# <dir> (Lightshot and Snip & Sketch from where Windows installs them). After 200 s (20 s to start, 180 s idle), its
# memory is sampled every 5 s for 60 s (Task Manager's "Memory" column: the private working set,
# summed over its processes). Then the latency tool presses its shortcut 21 times. The tool is
# stopped before the next one starts, so no two tools hold the same shortcut.
param([string]$Tools, [string]$Latency, [string]$Out, [int]$Idle = 180, [int]$Runs = 21, [string[]]$Only)
$ErrorActionPreference = 'Stop'

$settings = Join-Path $env:TEMP 'enquadre-bench-settings'
New-Item -ItemType Directory -Force $settings | Out-Null
Set-Content (Join-Path $settings 'settings.txt') 'onboarded on'

# Lightshot as installed: the launcher its startup entry runs (it starts the versioned exe).
# Its shortcut is the owner's own binding (Delete); a tool's shortcut does not change its timing.
$suite = @(
  @{ Name = 'enquadre';  Exe = "$Tools\enquadre\Enquadre.exe"; Procs = @('Enquadre'); Keys = 'ctrl+snapshot'; Env = @{ ENQUADRE_SETTINGS_DIR = $settings } },
  @{ Name = 'ShareX';    Exe = "$Tools\ShareX\ShareX.exe"; Args = '-silent'; Procs = @('ShareX'); Keys = 'ctrl+snapshot' },
  @{ Name = 'Greenshot'; Exe = "$Tools\Greenshot\Greenshot.exe"; Procs = @('Greenshot'); Keys = 'snapshot' },
  @{ Name = 'Flameshot'; Exe = (Get-ChildItem "$Tools\flameshot" -Recurse -Filter flameshot.exe | Select-Object -First 1).FullName; Procs = @('flameshot'); Keys = 'snapshot' },
  @{ Name = 'Lightshot'; Exe = 'C:\Program Files (x86)\Skillbrains\lightshot\Lightshot.exe'; Procs = @('Lightshot'); Keys = 'delete' },
  @{ Name = 'Snip & Sketch'; Exe = $null; Procs = @(); Keys = 'win+shift+s' }
)

function Version($path) { if ($path) { (Get-Item $path).VersionInfo.ProductVersion } }
function PrivateMB($names) {
  if (-not $names) { return $null }
  $ids = @(Get-Process -Name $names -ErrorAction SilentlyContinue | ForEach-Object Id)
  if (-not $ids) { return 0 }
  $sum = (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $ids -contains $_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum
  [math]::Round($sum / 1MB, 1)
}
function Median($values) { $s = @($values | Sort-Object); if ($s.Count) { $s[[int][math]::Floor(($s.Count - 1) / 2)] } }

$results = @()
if ($Only) { $suite = @($suite | Where-Object { $Only -contains $_.Name }) }
foreach ($t in $suite) {
  if ($t.Exe -and -not (Test-Path $t.Exe)) { Write-Host "skip $($t.Name): not found"; continue }
  Write-Host "== $($t.Name)"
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
  $memory = @()
  if ($t.Procs) { for ($i = 0; $i -lt 12; $i++) { $memory += PrivateMB $t.Procs; Start-Sleep -Seconds 5 } }
  $presses = @(& $Latency $t.Keys $Runs 1500 | ForEach-Object { $_ | ConvertFrom-Json })
  $times = @($presses | Where-Object { $_.ms } | ForEach-Object { [double]$_.ms })
  $results += [pscustomobject]@{
    tool = $t.Name; version = (Version $t.Exe); keys = $t.Keys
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
[pscustomobject]@{ machine = $machine; results = $results } | ConvertTo-Json -Depth 5 | Set-Content $Out
Write-Host "done: $Out"
