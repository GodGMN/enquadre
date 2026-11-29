# Downloads the portable tools for the yoga run into D:\enquadre-bench\tools.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$t = 'D:\enquadre-bench\tools'
$dl = 'D:\enquadre-bench\dl'
New-Item -ItemType Directory -Force $t, $dl | Out-Null
$zips = @{
  'enquadre'  = 'https://github.com/Microck/enquadre/releases/download/v0.1.0/enquadre-0.1.0-windows-x64-portable.zip'
  'ShareX'    = 'https://github.com/ShareX/ShareX/releases/download/v22.5.0/ShareX-22.5.0-portable-x64.zip'
  'ShareX21'  = 'https://github.com/ShareX/ShareX/releases/download/v21.0.0/ShareX-21.0.0-portable-x64.zip'
  'Greenshot' = 'https://github.com/greenshot/greenshot/releases/download/v1.3.328/Greenshot-PORTABLE-1.3.328-RELEASE.zip'
  'flameshot' = 'https://github.com/flameshot-org/flameshot/releases/download/v15.0.0/flameshot-15.0.0-win64.zip'
}
foreach ($k in $zips.Keys) {
  $z = "$dl\$k.zip"
  Invoke-WebRequest $zips[$k] -OutFile $z -UseBasicParsing
  Expand-Archive $z -DestinationPath "$t\$k" -Force
}
Get-ChildItem $t -Recurse -Include *.exe | Select-Object FullName, Length | Format-Table -AutoSize | Out-String -Width 200
