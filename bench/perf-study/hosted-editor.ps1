# Diagnostic only. Absolute timing and process memory depend on the machine.
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$out=New-Item -ItemType Directory hosted-results
New-Item -ItemType Directory stock,candidate,composition,harness | Out-Null
Add-Type -AssemblyName System.Windows.Forms
$original=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
try {
  if ($original.Width -ne 1920 -or $original.Height -ne 1080) {
    Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null
    Start-Sleep 2
  }
  $mode=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  "Primary $($mode.Width)x$($mode.Height)" | Set-Content "$out/display.txt"
  if ($mode.Width -ne 1920 -or $mode.Height -ne 1080) {throw 'The hosted display could not provide the benchmark geometry'}
  gh run download 46572825152 -n editor-floor --dir harness
  $latency=Get-Item harness/enquadre-bench-latency.exe
  if ((Get-FileHash $latency).Hash -ne '0019b0156bc0f81de5263f6ae94c2dcc82c30bcce8884bb69d15362e7e72040d') {throw 'Fair editor harness digest mismatch'}
  gh release download v0.1.8 -p '*windows-x64-portable.zip' -p SHA256SUMS.txt --dir stock
  if ($LASTEXITCODE) {throw 'Official release download failed'}
  $zip=Get-ChildItem stock/*portable.zip
  if ((Get-Content stock/SHA256SUMS.txt | Select-String $zip.Name).Line.Split(' ')[0] -ne (Get-FileHash $zip).Hash){throw 'Stock checksum mismatch'}
  gh run watch 46582578313 --exit-status --interval 20
  if ($LASTEXITCODE) {throw "Verified candidate build failed"}
  gh run download 46582578313 -n release-windows-x64 --dir candidate
  if ($LASTEXITCODE) {throw 'Candidate download failed'}
  gh run watch 46592152034 --exit-status --interval 20
  if ($LASTEXITCODE) {throw 'Composition device build failed'}
  gh run download 46592152034 -n release-windows-x64 --dir composition
  if ($LASTEXITCODE) {throw 'Composition device download failed'}
  @'
Add-Type -AssemblyName System.Windows.Forms
$f=New-Object Windows.Forms.Form
$f.FormBorderStyle='None'
$f.WindowState='Maximized'
$f.BackColor=[Drawing.Color]::FromArgb(41,104,151)
[Windows.Forms.Application]::Run($f)
'@ | Set-Content "$root/backdrop.ps1"
  $cover=Start-Process powershell.exe -ArgumentList "-NoProfile -STA -File `"$root/backdrop.ps1`"" -PassThru
  foreach ($label in 'stock','candidate','composition') {
    $tools="$root/$label/tools"
    New-Item -ItemType Directory "$tools/enquadre","$tools/flameshot" | Out-Null
    Expand-Archive (Get-ChildItem "$label/*portable.zip") "$tools/enquadre"
    & ./bench/windows.ps1 -Tools $tools -Latency $latency.FullName -Out "$out/$label.json" -Only enquadre -Editor -Runs 11
    $row=(Get-Content "$out/$label.json" -Raw | ConvertFrom-Json).results[0]
    $opens=@($row.runs | Where-Object {$_.ms -gt 0 -and $_.closed})
    if ($row.editor_clock -ne 'left-button-up' -or $row.misses -or $opens.Count -ne 11) {throw "Incomplete $label desktop measurement"}
  }
} finally {
  if ($cover -and !$cover.HasExited) {Stop-Process -Id $cover.Id}
  if ($original.Width -ne 1920 -or $original.Height -ne 1080) {Set-DisplayResolution -Width $original.Width -Height $original.Height -Force | Out-Null}
}
