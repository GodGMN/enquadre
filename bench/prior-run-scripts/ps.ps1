Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'overlay|bench-latency|flameshot|Lightshot' } | ForEach-Object { "$($_.ProcessId) $($_.Name) $($_.CommandLine)" }
