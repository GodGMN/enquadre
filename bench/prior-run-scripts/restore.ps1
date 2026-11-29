$e = 'C:\Users\Microck\.t3\projects\https-github-com-microck-recortao\target\portable\Enquadre.exe'
$l = 'C:\Program Files (x86)\Skillbrains\lightshot\Lightshot.exe'
Get-Process Enquadre -EA 0 | Where-Object Path -ne $e | Stop-Process -Force
if (-not (Get-Process Enquadre -EA 0 | Where-Object Path -eq $e)) { Start-Process $e }
if (-not (Get-Process Lightshot -EA 0)) { Start-Process $l }
