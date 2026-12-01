$ErrorActionPreference='Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ProbeObserver {
    [StructLayout(LayoutKind.Sequential)] struct Info { public uint Size, Tick; }
    [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref Info info);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    public static uint LastInput() {
        var info = new Info {Size=8};
        if(!GetLastInputInfo(ref info)) throw new InvalidOperationException();
        return info.Tick;
    }
}
'@
$folder = (Get-Location).Path
# A successful idle gate on this disposable machine has no benchmark to launch.
Set-Content night-trial.ps1 'exit 0'
Set-Content input-pause.txt '30-minute idle gate'
$name='EnquadreProbeVerification'
$principal=New-ScheduledTaskPrincipal -UserId ([Security.Principal.WindowsIdentity]::GetCurrent().Name) -LogonType Interactive -RunLevel Limited
$action=New-ScheduledTaskAction -Execute "$folder\idle-probe.exe" -Argument 'night-trial.ps1 hosted' -WorkingDirectory $folder
$rows=@()
foreach ($trial in 1..3) {
  $before=[ProbeObserver]::LastInput()
  $foreground=[ProbeObserver]::GetForegroundWindow()
  Register-ScheduledTask -TaskName $name -Action $action -Principal $principal -Trigger (New-ScheduledTaskTrigger -Once -At ((Get-Date).AddMinutes(-2))) | Out-Null
  try {
    Start-ScheduledTask $name
    for($i=0; $i -lt 100; $i++) {
      Start-Sleep -Milliseconds 100
      if ((Test-Path idle-hosted.json) -and (Get-ScheduledTask $name).State -ne 'Running') {break}
    }
    $exit=(Get-ScheduledTaskInfo $name).LastTaskResult
    if ($exit -notin 0,20) {throw "Windowless task returned $exit"}
    $observed=Get-Content idle-hosted.json -Raw | ConvertFrom-Json
    Remove-Item -LiteralPath idle-hosted.json
  } finally {Unregister-ScheduledTask $name -Confirm:$false}
  Start-Sleep -Milliseconds 400
  $rows+=@{before=$before;after=[ProbeObserver]::LastInput();foreground_unchanged=($foreground -eq [ProbeObserver]::GetForegroundWindow());probe=$observed;exit_code=$exit}
  ConvertTo-Json -InputObject $rows -Depth 4 | Set-Content idle-probe-run.json
}
if (@($rows | Where-Object {$_.before -ne $_.after -or $_.probe.input_during_probe -or !$_.foreground_unchanged}).Count) {throw 'Input or foreground changed across a scheduled probe'}
