# Lists what the second batch may have left outside D:\enquadre-bench: registry keys, profile
# folders, startup entries and scheduled tasks of the tools, and files written in the profile
# since the bench started (2026-11-29 01:13). Read-only.
$since = Get-Date '2026-11-29 01:13'
$pattern = 'xerahs|snipaste|pixpin|ksnip|snow.?shot|picpick|ngwin'
"registry:"; Get-ChildItem HKCU:\Software -EA 0 | Where-Object { $_.PSChildName -match $pattern } | ForEach-Object { "  $($_.Name)" }
"profile folders:"; Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA, $env:USERPROFILE -Directory -EA 0 | Where-Object { $_.Name -match $pattern } | ForEach-Object { "  $($_.FullName)" }
"run keys:"; foreach ($k in 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run') { (Get-Item $k -EA 0).GetValueNames() | Where-Object { $_ -match $pattern } | ForEach-Object { "  $k : $_" } }
"startup folder:"; Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup" | Where-Object { $_.Name -match $pattern } | ForEach-Object { "  $($_.FullName)" }
"scheduled tasks:"; Get-ScheduledTask -EA 0 | Where-Object { $_.TaskName -match "$pattern|EnquadreBench" } | ForEach-Object { "  $($_.TaskPath)$($_.TaskName)" }
"context-menu / shell keys:"; Get-ChildItem 'HKCU:\Software\Classes\*\shell', 'HKCU:\Software\Classes\Directory\Background\shell', 'HKCU:\Software\Classes\CLSID' -EA 0 | Where-Object { ($_ | Get-ItemProperty -EA 0 | Out-String) -match $pattern -or $_.PSChildName -match $pattern } | ForEach-Object { "  $($_.Name)" }
"files written in the profile since the start:"
foreach ($d in "$env:USERPROFILE\Pictures", "$env:USERPROFILE\Documents", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Videos", "D:\Screenshots") {
  Get-ChildItem $d -Recurse -Depth 3 -File -EA 0 | Where-Object { $_.LastWriteTime -gt $since } | ForEach-Object { "  $($_.FullName) $($_.LastWriteTime)" }
}
"processes:"; Get-CimInstance Win32_Process | Where-Object { $_.Name -match $pattern -or $_.CommandLine -match 'enquadre-bench' } | ForEach-Object { "  $($_.ProcessId) $($_.Name) $($_.CommandLine)" }
