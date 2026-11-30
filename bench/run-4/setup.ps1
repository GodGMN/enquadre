# Fourth run: downloads every Windows tool of the published results (bench/windows-results.json,
# windows-results-2.json, ShareX 21, enquadre) into D:\enquadre-bench\tools, in
# the folder layout windows.ps1 expects. Lightshot and Snagit are the owner's installs and are not
# downloaded. The enquadre portable is checked against the release's SHA256SUMS.txt. Touches no
# window; safe to run while the owner uses the PC.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$t = 'D:\enquadre-bench\tools'
$dl = 'D:\enquadre-bench\dl'
New-Item -ItemType Directory -Force $t, $dl | Out-Null
$zips = [ordered]@{
  'enquadre'  = 'https://github.com/Microck/enquadre/releases/download/v0.1.6/enquadre-0.1.6-windows-x64-portable.zip'
  'ShareX'    = 'https://github.com/ShareX/ShareX/releases/download/v22.5.0/ShareX-22.5.0-portable-x64.zip'
  'ShareX21'  = 'https://github.com/ShareX/ShareX/releases/download/v21.0.0/ShareX-21.0.0-portable-x64.zip'
  'Greenshot' = 'https://github.com/greenshot/greenshot/releases/download/v1.3.328/Greenshot-PORTABLE-1.3.328-RELEASE.zip'
  'flameshot' = 'https://github.com/flameshot-org/flameshot/releases/download/v15.0.0/flameshot-15.0.0-win64.zip'
  'XerahS'    = 'https://github.com/ShareX/XerahS/releases/download/v0.35.0/XerahS-0.35.0-win-x64-portable.zip'
  'Snipaste'  = 'https://download.snipaste.com/archives/Snipaste-2.11.3-x64.zip'
  'PixPin'    = 'https://down.pixpin.cn/PixPin_win_3.6.6.0.zip'
  'ksnip'     = 'https://github.com/ksnip/ksnip/releases/download/v1.10.1/ksnip-1.10.1-windows.zip'
  'SnowShot'  = 'https://github.com/mg-chao/snow-shot/releases/download/v1.6.8_snow-shot/snow-shot-1.6.8-windows-x64-portable.zip'
  'PicPick'   = 'https://download.picpick.net/7.7.0/picpick_portable.zip'
}
foreach ($k in $zips.Keys) {
  $z = "$dl\$k.zip"
  if (-not (Test-Path $z)) { Invoke-WebRequest $zips[$k] -OutFile $z -UseBasicParsing }
  "$k $((Get-Item $z).Length) $((Get-FileHash $z -Algorithm SHA256).Hash)"
  Expand-Archive $z -DestinationPath "$t\$k" -Force
}
Invoke-WebRequest 'https://github.com/Microck/enquadre/releases/download/v0.1.6/SHA256SUMS.txt' -OutFile "$dl\SHA256SUMS.txt" -UseBasicParsing
$want = ((Get-Content "$dl\SHA256SUMS.txt" | Where-Object { $_ -match 'windows-x64-portable\.zip' }) -split '\s+')[0]
$have = (Get-FileHash "$dl\enquadre.zip" -Algorithm SHA256).Hash
if ($want.ToUpper() -ne $have) { throw "enquadre portable SHA-256 $have does not match SHA256SUMS.txt ($want)" }
"enquadre SHA-256 matches SHA256SUMS.txt"
Get-ChildItem $t -Recurse -Include *.exe | Select-Object FullName, Length | Format-Table -AutoSize | Out-String -Width 250
