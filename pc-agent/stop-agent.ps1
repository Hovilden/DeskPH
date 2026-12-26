$processes = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -eq 'node.exe' -and $_.CommandLine -match 'dist[\\/]index\.js'
}
if (-not $processes) {
    Write-Host "El agente no está ejecutándose."
    exit 0
}
foreach ($process in $processes) {
    Stop-Process -Id $process.ProcessId -Force
    Write-Host "Agente detenido (PID $($process.ProcessId))."
}
