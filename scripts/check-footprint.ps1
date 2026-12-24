$ErrorActionPreference = "Stop"

$exe = ".\target\release\sls.exe"
if (-not (Test-Path $exe)) {
    throw "Release binary not found at $exe. Run scripts\build-release.ps1 first."
}

$proc = Start-Process -FilePath $exe -ArgumentList "--background" -PassThru
Start-Sleep -Seconds 3

try {
    $live = Get-Process -Id $proc.Id -ErrorAction Stop
    $ramMB = [math]::Round($live.WorkingSet64 / 1MB, 2)
    $privMB = [math]::Round($live.PrivateMemorySize64 / 1MB, 2)
    $sizeMB = [math]::Round((Get-Item $exe).Length / 1MB, 2)

    Write-Host "Smart Lang Switcher (sls.exe) Footprint"
    Write-Host "  File Size   : $sizeMB MB"
    Write-Host "  Working Set : $ramMB MB"
    Write-Host "  Private Mem : $privMB MB"
    Write-Host "  CPU Time    : $($live.CPU) s"
}
finally {
    & $exe --quit | Out-Null
    Start-Sleep -Milliseconds 300
    if (-not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}
