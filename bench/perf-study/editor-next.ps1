param([ValidateSet('forward','reverse','transitions')][string]$Order)
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$out=New-Item -ItemType Directory hosted-results
$builds=[ordered]@{baseline=46592923560;prepared=46605661445;selection=46745608290}
if ($Order -eq 'transitions') {$builds.Remove('baseline')}
foreach ($label in $builds.Keys) {
  $run=$builds[$label]
  gh run watch $run --exit-status --interval 20
  if ($LASTEXITCODE) {throw "Build $run failed"}
  gh run download $run -n release-windows-x64 --dir $label
  if ($LASTEXITCODE) {throw "Run $run has no release artifact"}
  New-Item -ItemType Directory "$label/tools/flameshot" -Force | Out-Null
  Expand-Archive (Get-ChildItem "$label/*portable.zip") "$label/tools/enquadre"
  "$label $run $((Get-FileHash "$label/tools/enquadre/Enquadre.exe").Hash)" | Add-Content "$out/binaries.txt"
}
gh run download 46572825152 -n editor-floor --dir harness
$latency=Get-Item harness/enquadre-bench-latency.exe
if ((Get-FileHash $latency).Hash -ne '0019b0156bc0f81de5263f6ae94c2dcc82c30bcce8884bb69d15362e7e72040d') {throw 'Unexpected release-clock harness'}
New-Item -ItemType Directory 'ksnip/tools/flameshot' -Force | Out-Null
gh release download v1.10.1 -R ksnip/ksnip -p ksnip-1.10.1-windows.zip --dir ksnip
if ($LASTEXITCODE) {throw 'ksnip release download failed'}
$archive=Get-Item ksnip/ksnip-1.10.1-windows.zip
$hash=(Get-FileHash $archive).Hash
if ($hash -notmatch '^BAEF1DFB98B0D50A49DC636672FD5F3E3C90D5908CC1C85028F04914738F0977$') {throw 'ksnip release differs from the Ryzen installation'}
"ksnip 1.10.1 $hash" | Add-Content "$out/binaries.txt"
Expand-Archive $archive ksnip/tools/ksnip
Add-Type -AssemblyName System.Windows.Forms
if ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Size -ne [Drawing.Size]::new(1920,1080)) {
  Set-DisplayResolution -Width 1920 -Height 1080 -Force | Out-Null
  Start-Sleep 2
}
if ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Size -ne [Drawing.Size]::new(1920,1080)) {throw 'Unexpected display geometry'}
@'
Add-Type -AssemblyName System.Windows.Forms
$f=New-Object Windows.Forms.Form
$f.FormBorderStyle='None'
$f.WindowState='Maximized'
$f.BackColor=[Drawing.Color]::FromArgb(41,104,151)
[Windows.Forms.Application]::Run($f)
'@ | Set-Content backdrop.ps1
$cover=Start-Process powershell.exe -ArgumentList "-NoProfile -STA -File `"$root/backdrop.ps1`"" -PassThru
try {
  if ($Order -eq 'transitions') {
    python bench/perf-study/first-image.py prepared without-transition
    if ($LASTEXITCODE) {throw 'Transition pixel test failed'}
    return
  }
  $labels=@($builds.Keys)
  if($Order -eq 'reverse') { [array]::Reverse($labels) }
  python bench/perf-study/first-image.py @labels
  if($LASTEXITCODE) {throw 'Real screenshot-pixel check failed'}
  $orderLabels= @($builds.Keys) + 'ksnip'
  if ($Order -eq 'reverse') {[array]::Reverse($orderLabels)}
  foreach ($label in $orderLabels) {
    $tool=if ($label -eq 'ksnip') {'ksnip'} else {'enquadre'}
    & ./bench/windows.ps1 -Tools "$root/$label/tools" -Latency $latency.FullName -Out "$out/$label.json" -Only $tool -Editor -Runs 11
    $row=(Get-Content "$out/$label.json" -Raw | ConvertFrom-Json).results[0]
    $opens=@($row.runs | Where-Object {$_.ms -gt 0 -and $_.closed})
    if ($row.editor_clock -ne 'left-button-up' -or $row.misses -or $opens.Count -ne 11) {throw "Incomplete $label release-clock trial"}
  }
} finally {if (!$cover.HasExited){$cover.Kill()}}
