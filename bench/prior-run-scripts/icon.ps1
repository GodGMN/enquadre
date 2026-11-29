Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Ico { [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern uint PrivateExtractIcons(string f, int i, int cx, int cy, IntPtr[] h, uint[] id, uint n, uint fl); }
'@
$h = New-Object IntPtr[] 1; $id = New-Object uint[] 1
[Ico]::PrivateExtractIcons('C:\Program Files (x86)\Skillbrains\lightshot\5.5.0.7\Lightshot.exe', 0, 256, 256, $h, $id, 1, 0) | Out-Null
$bmp = [System.Drawing.Icon]::FromHandle($h[0]).ToBitmap()
"$($bmp.Width)x$($bmp.Height)"
$bmp.Save('D:\enquadre-bench\lightshot.png', [System.Drawing.Imaging.ImageFormat]::Png)
