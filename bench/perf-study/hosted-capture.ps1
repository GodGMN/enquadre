# Same-host cross-check only. Published timings require the Ryzen and its 239 Hz display.
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$out="$root/hosted-results"
New-Item -ItemType Directory $out,"$root/baseline","$root/candidate" | Out-Null
$latency="$root/original/bench/latency/target/release/enquadre-bench-latency.exe"
gh run download 46592923560 -n release-windows-x64 --dir baseline
if($LASTEXITCODE){throw 'Could not download the Ryzen-tested control build'}
gh run watch 46605661445 --exit-status --interval 20
if ($LASTEXITCODE) {throw 'Candidate build failed'}
gh run download 46605661445 -n release-windows-x64 --dir candidate
if($LASTEXITCODE){throw 'Candidate download failed'}
foreach ($label in 'baseline','candidate') {
  Expand-Archive (Get-ChildItem "$label/*portable.zip") "$label/app"
  New-Item -ItemType Directory "$label/settings" | Out-Null
  'onboarded on' | Set-Content "$label/settings/settings.txt"
}
& $latency pattern selftest 11 1500 | Tee-Object "$out/selftest.jsonl"
if($LASTEXITCODE){throw 'No calibrated hosted display'}
$valid=@(Get-Content "$out/selftest.jsonl" | ConvertFrom-Json | Where-Object { $null -ne $_.selftest_frozen })
if($valid.Count -ne 11){throw 'Hosted capture self-test missed a frame'}
$i=0
foreach ($label in 'baseline','candidate','candidate','baseline') {
  $i++
  $env:ENQUADRE_SETTINGS_DIR="$root/$label/settings"
  $app=Start-Process "$root/$label/app/Enquadre.exe" -PassThru
  try {
    Start-Sleep 20
    if($app.HasExited){throw "No $label tray"}
    & $latency pattern ctrl+snapshot 11 1500 | Tee-Object "$out/$i-$label.jsonl"
    if($LASTEXITCODE){throw 'Hosted capture trial failed'}
  } finally {
    Get-Process Enquadre -EA SilentlyContinue | Where-Object Path -eq "$root\$label\app\Enquadre.exe" | Stop-Process
    Start-Sleep 3
  }
}
