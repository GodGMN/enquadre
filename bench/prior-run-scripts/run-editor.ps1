# Waits until the PC has been idle for 10 minutes, pauses the owner's enquadre and Lightshot,
# runs the editor benchmark, then starts both again.
$log = 'D:\enquadre-bench\run-editor.log'
Start-Transcript $log -Force | Out-Null
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Idle {
  [StructLayout(LayoutKind.Sequential)] struct LASTINPUTINFO { public uint cbSize; public uint dwTime; }
  [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LASTINPUTINFO i);
  public static uint Seconds() { var i = new LASTINPUTINFO(); i.cbSize = 8; GetLastInputInfo(ref i); return ((uint)Environment.TickCount - i.dwTime) / 1000; }
}
'@
while ([Idle]::Seconds() -lt 0) { Start-Sleep 30 }
"idle since $([Idle]::Seconds()) s, starting $(Get-Date)"
$enquadre = 'C:\Users\Microck\.t3\projects\https-github-com-microck-recortao\target\portable\Enquadre.exe'
$lightshot = 'C:\Program Files (x86)\Skillbrains\lightshot\Lightshot.exe'
$hadEnquadre = Get-Process Enquadre -EA 0 | Where-Object Path -eq $enquadre
$hadLightshot = Get-Process Lightshot -EA 0
$hadEnquadre | Stop-Process -Force
$hadLightshot | Stop-Process -Force
Start-Sleep 3
try {
  & 'D:\enquadre-bench\windows.ps1' -Tools 'D:\enquadre-bench\tools' -Latency 'D:\enquadre-bench\latency\target\release\enquadre-bench-latency.exe' -Out 'D:\enquadre-bench\editor-results.json' -Runs 11 -Editor -Only 'enquadre','ShareX','ShareX 21','Greenshot'
} finally {
  if ($hadEnquadre) { Start-Process $enquadre }
  if ($hadLightshot) { Start-Process $lightshot }
  'DONE' | Set-Content 'D:\enquadre-bench\done.txt'
  Stop-Transcript | Out-Null
}
