# Downloads the portable builds of the second batch of tools into D:\enquadre-bench\tools.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$t = 'D:\enquadre-bench\tools'
$dl = 'D:\enquadre-bench\dl'
New-Item -ItemType Directory -Force $t, $dl | Out-Null
$zips = [ordered]@{
  'XerahS'   = 'https://github.com/ShareX/XerahS/releases/download/v0.35.0/XerahS-0.35.0-win-x64-portable.zip'
  'Snipaste' = 'https://download.snipaste.com/archives/Snipaste-2.11.3-x64.zip'
  'PixPin'   = 'https://down.pixpin.cn/PixPin_win_3.6.6.0.zip'
  'ksnip'    = 'https://github.com/ksnip/ksnip/releases/download/v1.10.1/ksnip-1.10.1-windows.zip'
  'SnowShot' = 'https://github.com/mg-chao/snow-shot/releases/download/v1.6.8_snow-shot/snow-shot-1.6.8-windows-x64-portable.zip'
  'PicPick'  = 'https://download.picpick.net/7.7.0/picpick_portable.zip'
}
foreach ($k in $zips.Keys) {
  $z = "$dl\$k.zip"
  if (-not (Test-Path $z)) { Invoke-WebRequest $zips[$k] -OutFile $z -UseBasicParsing }
  "$k $((Get-Item $z).Length)"
  Expand-Archive $z -DestinationPath "$t\$k" -Force
}
Get-ChildItem $t -Recurse -Include *.exe | Select-Object FullName, Length | Format-Table -AutoSize | Out-String -Width 250
