# One-off look at each new tool before the timed runs: what it shows on start, whether its default
# shortcut opens a capture screen, and what appears after a region is dragged (an editor window or
# drawing tools on the capture screen). Screenshots go to D:\enquadre-bench\shots for a person (or
# agent) to read; nothing here is a measurement.
param([string[]]$Only)
. "$PSScriptRoot\common.ps1"
Start-Transcript "$Bench\discover.log" -Force | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class D {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] struct KI { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] struct MI { public int dx, dy; public uint data, flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public MI mi; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] i, int size);
  [DllImport("user32.dll")] static extern uint MapVirtualKey(uint c, uint t);
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public static void Key(ushort[] vks) {
    var down = new List<INPUT>(); var up = new List<INPUT>();
    foreach (var vk in vks) { uint ext = (vk == 0x2C || vk == 0x5B || vk == 0x2E) ? 1u : 0u;
      var i = new INPUT { type = 1 }; i.ki.vk = vk; i.ki.scan = (ushort)MapVirtualKey(vk, 0); i.ki.flags = ext; down.Add(i); }
    for (int k = vks.Length - 1; k >= 0; k--) { var i = down[k]; i.ki.flags |= 2; up.Add(i); }
    SendInput((uint)down.Count, down.ToArray(), Marshal.SizeOf(typeof(INPUT)));
    System.Threading.Thread.Sleep(80);
    SendInput((uint)up.Count, up.ToArray(), Marshal.SizeOf(typeof(INPUT)));
  }
  static void Mouse(int x, int y, uint extra) { var i = new INPUT { type = 0 }; i.mi.dx = x * 65535 / 1919; i.mi.dy = y * 65535 / 1079; i.mi.flags = 0x8001u | extra; SendInput(1, new[] { i }, Marshal.SizeOf(typeof(INPUT))); }
  public static void Drag(int x0, int y0, int x1, int y1) {
    Mouse(x0, y0, 0); System.Threading.Thread.Sleep(50); Mouse(x0, y0, 2);
    for (int s = 1; s <= 10; s++) { System.Threading.Thread.Sleep(15); Mouse(x0 + (x1 - x0) * s / 10, y0 + (y1 - y0) * s / 10, 0); }
    System.Threading.Thread.Sleep(30); Mouse(x1, y1, 4);
  }
  public static List<string> Windows(HashSet<uint> pids) {
    var found = new List<string>();
    EnumWindows((h, l) => { uint pid; GetWindowThreadProcessId(h, out pid);
      if (IsWindowVisible(h) && (pids == null || pids.Contains(pid))) { RECT r; GetWindowRect(h, out r);
        if (r.R - r.L >= 100 && r.B - r.T >= 50) { var c = new StringBuilder(256); GetClassName(h, c, 256); var t = new StringBuilder(256); GetWindowText(h, t, 256);
          found.Add(String.Format("{0:x} pid={1} class={2} title='{3}' {4},{5} {6}x{7}", (long)h, pid, c, t, r.L, r.T, r.R - r.L, r.B - r.T)); } }
      return true; }, IntPtr.Zero);
    return found;
  }
}
'@
$shots = "$Bench\shots"; New-Item -ItemType Directory -Force $shots | Out-Null
function Shot($name) {
  $b = New-Object Drawing.Bitmap 1920, 1080; $g = [Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(0, 0, 0, 0, $b.Size)
  $s = New-Object Drawing.Bitmap 960, 540; $h = [Drawing.Graphics]::FromImage($s); $h.DrawImage($b, 0, 0, 960, 540)
  $s.Save("$shots\$name.png", [Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $h.Dispose(); $b.Dispose(); $s.Dispose()
}
function ToolPids($dir) {
  $set = New-Object 'Collections.Generic.HashSet[uint32]'
  Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$dir*" } | ForEach-Object { $set.Add([uint32]$_.ProcessId) | Out-Null }
  ,$set
}
function Report($label, $dir) {
  "  [$label] procs: " + ((Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$dir*" } | ForEach-Object { "$($_.Name)#$($_.ProcessId)" }) -join ' ')
  [D]::Windows((ToolPids $dir)) | ForEach-Object { "    $_" }
}
$vk = @{ ctrl = 0xA2; shift = 0xA0; alt = 0xA4; win = 0x5B; snapshot = 0x2C; f1 = 0x70; r = 0x52; escape = 0x1B; '1' = 0x31 }
$T = "$Bench\tools"
$suite = @(
  # Closing XerahS's main window quits it (unless "Start minimized to tray" is on): close only its welcome wizard.
  @{ Name = 'XerahS'; Exe = "$T\XerahS\XerahS.exe"; Keys = 'ctrl+snapshot'; CloseTitles = 'Welcome'; KeepMain = $true },
  @{ Name = 'Snipaste'; Exe = "$T\Snipaste\Snipaste.exe"; Keys = 'f1' },
  @{ Name = 'PixPin'; Exe = "$T\PixPin\PixPin\PixPin.exe"; Keys = 'ctrl+1'; CloseTitles = 'Bienvenido|Welcome' },
  @{ Name = 'ksnip'; Exe = "$T\ksnip\ksnip.exe"; Keys = 'alt+shift+r' },
  @{ Name = 'SnowShot'; Exe = "$T\SnowShot\bin\snow_shot.exe"; Keys = 'f1' },
  @{ Name = 'PicPick'; Exe = "$T\PicPick\picpick.exe"; Keys = 'shift+snapshot' },
  @{ Name = 'Snagit'; Exe = $OwnerSnagit; Keys = 'snapshot' }
)
if ($Only) { $suite = @($suite | Where-Object { $Only -contains $_.Name }) }
$owner = Pause-Owner
if ($suite | Where-Object Name -eq 'Snagit') { Backup-SnagitData }
$since = Get-Date
try {
  foreach ($t in $suite) {
    "== $($t.Name) $(Get-Date -Format T)"
    $dir = Split-Path $t.Exe
    if ($t.Name -eq 'SnowShot') { $dir = "$T\SnowShot" }
    $keys = [uint16[]]@($t.Keys.Split('+') | ForEach-Object { $vk[$_] })
    Start-Process $t.Exe -WorkingDirectory (Split-Path $t.Exe)
    for ($i = 0; $i -lt 15; $i++) { Start-Sleep 1; "  t+$($i+1)s procs: " + ((Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$dir*" } | ForEach-Object Name) -join ',') }
    Shot "$($t.Name)-1-start"; Report 'start' $dir
    $pids = @((ToolPids $dir) | ForEach-Object { [int]$_ })
    if ($t.CloseTitles) {
      [D]::Windows((ToolPids $dir)) | Where-Object { $_ -match "title='[^']*($($t.CloseTitles))" } | ForEach-Object { [D]::PostMessage([IntPtr][Convert]::ToInt64($_.Split(' ')[0], 16), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null }
    }
    if ($pids -and -not $t.KeepMain) { Get-Process -Id $pids -EA 0 | Where-Object MainWindowHandle -ne 0 | ForEach-Object { $_.CloseMainWindow() | Out-Null } }
    Start-Sleep 5; Shot "$($t.Name)-2-closed"; Report 'closed' $dir
    Start-Sleep 10
    [D]::Key($keys); Start-Sleep -Milliseconds 1500; Shot "$($t.Name)-3-capture"; Report 'capture' $dir
    [D]::Drag(576, 324, 1152, 648); Start-Sleep 3; Shot "$($t.Name)-4-dragged"; Report 'dragged' $dir
    [D]::Key([uint16[]]@(0x1B)); Start-Sleep 2; Shot "$($t.Name)-5-escape"; Report 'escape' $dir
    "  new files in the tool folder:"; Get-ChildItem $dir -Recurse -File -EA 0 | Where-Object LastWriteTime -gt $since | ForEach-Object { "    $($_.FullName) $($_.Length)" }
    if ($t.Name -eq 'Snagit') { Get-Process Snagit32, SnagitEditor, SnagPriv -EA 0 | Stop-Process -Force -EA 0 } else { Stop-BenchTools }
    Start-Sleep 3
  }
} finally {
  Stop-BenchTools
  Get-Process Snagit32, SnagitEditor, SnagPriv -EA 0 | Stop-Process -Force -EA 0
  "files written since start in the profile:"
  foreach ($d in "$env:USERPROFILE\Pictures", "$env:USERPROFILE\Documents", "$env:USERPROFILE\Desktop", "$env:USERPROFILE\Videos", $env:APPDATA, $env:LOCALAPPDATA) {
    Get-ChildItem $d -Recurse -Depth 3 -File -EA 0 | Where-Object { $_.LastWriteTime -gt $since -and $_.FullName -notmatch '\\(Temp|Google|Mozilla|Microsoft|Packages|Spotify|Discord|equibop|Comet|Perplexity|Code|npm-cache|D3DSCache|NVIDIA)' } | ForEach-Object { "  $($_.FullName) $($_.Length)" }
  }
  "registry keys under HKCU\Software created or touched:"
  Get-ChildItem HKCU:\Software -EA 0 | ForEach-Object Name | Where-Object { $_ -match 'xerahs|snipaste|pixpin|ksnip|snow|picpick|ngwin|viewsoft' }
  if ($suite | Where-Object Name -eq 'Snagit') { Restore-SnagitData }
  Restore-Owner $owner
  'DONE' | Set-Content "$Bench\done.txt"
  Stop-Transcript | Out-Null
}
