# Same-host cross-check only. Published timings require the Ryzen and its 239 Hz display.
param([ValidateSet('forward','reverse')][string]$Order)
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$out="$root/hosted-results"
New-Item -ItemType Directory $out,"$root/baseline","$root/candidate" | Out-Null
$latency="$root/original/bench/latency/target/release/enquadre-bench-latency.exe"
gh run download 46605661445 -n release-windows-x64 --dir baseline
if($LASTEXITCODE){throw 'Could not download the original prepared-editor control build'}
gh run watch 46745608290 --exit-status --interval 20
if ($LASTEXITCODE) {throw 'Candidate build failed'}
gh run download 46745608290 -n release-windows-x64 --dir candidate
if($LASTEXITCODE){throw 'Candidate download failed'}
foreach ($label in 'baseline','candidate') {
  Expand-Archive (Get-ChildItem "$label/*portable.zip") "$label/app"
  New-Item -ItemType Directory "$label/settings" | Out-Null
  'onboarded on' | Set-Content "$label/settings/settings.txt"
}
Add-Type -AssemblyName System.Windows.Forms
if ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Size -ne [Drawing.Size]::new(1920,1080)) {
  Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null
  Start-Sleep 2
}
if ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Size -ne [Drawing.Size]::new(1920,1080)) {throw 'Unexpected display geometry'}
& $latency pattern selftest 21 1500 | Tee-Object "$out/selftest.jsonl"
if($LASTEXITCODE){throw 'No calibrated hosted display'}
$valid=@(Get-Content "$out/selftest.jsonl" | ConvertFrom-Json | Where-Object { $null -ne $_.selftest_frozen })
if($valid.Count -ne 21){throw 'Hosted capture self-test missed a frame'}
$floor=Start-Process $latency -ArgumentList 'floor' -WindowStyle Hidden -PassThru
try {
  Start-Sleep 2
  & $latency pattern ctrl+shift+f11 21 1500 | Tee-Object "$out/floor.jsonl"
  if($LASTEXITCODE){throw 'Floor trial failed'}
} finally {if (!$floor.HasExited) {$floor.Kill()}}
$floorWarm=@(Get-Content "$out/floor.jsonl" | ConvertFrom-Json | Where-Object { $_.run -gt 0 -and $null -ne $_.frozen })
if($floorWarm.Count -lt 18){throw 'Capture floor missed too many frames'}
$labels=@('baseline','candidate')
if ($Order -eq 'reverse') {[array]::Reverse($labels)}
$i=0
foreach ($label in $labels) {
  $i++
  $env:ENQUADRE_SETTINGS_DIR="$root/$label/settings"
  $app=Start-Process "$root/$label/app/Enquadre.exe" -PassThru
  try {
    Start-Sleep 180
    if($app.HasExited){throw "No $label tray"}
    & $latency pattern ctrl+snapshot 21 1500 | Tee-Object "$out/$i-$label.jsonl"
    if($LASTEXITCODE){throw 'Hosted capture trial failed'}
  } finally {
    Get-Process Enquadre -EA SilentlyContinue | Where-Object Path -eq "$root\$label\app\Enquadre.exe" | Stop-Process
    Start-Sleep 3
  }
}
