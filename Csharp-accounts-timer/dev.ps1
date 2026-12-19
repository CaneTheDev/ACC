#!/usr/bin/env pwsh
# Development script for AccountTimer WinUI 3 app

param([switch]$Clean)

$ErrorActionPreference = "Stop"
Write-Host "AccountTimer (WinUI 3) - Development Build" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()

Write-Host "[0/3] Stopping running instances..." -ForegroundColor Yellow
Get-Process -Name "AccountTimer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

$logDir = Join-Path $PSScriptRoot "logs"
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$buildLog = Join-Path $logDir "build.log"
$runtimeLog = Join-Path $logDir "error.log"
if (Test-Path $runtimeLog) { Remove-Item $runtimeLog -Force }

if ($Clean) {
    Write-Host "[0/3] Cleaning..." -ForegroundColor Yellow
    & dotnet clean -v minimal *>&1 | Tee-Object -FilePath $buildLog
}

Write-Host "[1/3] Restoring packages..." -ForegroundColor Yellow
& dotnet restore -r win-x64 -v minimal *>&1 | Tee-Object -FilePath $buildLog

Write-Host "[2/3] Building (x64, Debug)..." -ForegroundColor Yellow
& dotnet build -c Debug -p:Platform=x64 -r win-x64 --no-restore -v minimal *>&1 | Tee-Object -FilePath $buildLog -Append

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed! See $buildLog" -ForegroundColor Red
    exit 1
}

$stopwatch.Stop()
$buildTime = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)
Write-Host "Build complete in ${buildTime}s" -ForegroundColor Green
Write-Host ""

Write-Host "[3/3] Launching application..." -ForegroundColor Yellow
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

$exePath = "bin\x64\Debug\net8.0-windows10.0.26100.0\win-x64\AccountTimer.exe"
if (-not (Test-Path $exePath)) {
    $exePath = "bin\Debug\net8.0-windows10.0.26100.0\win-x64\AccountTimer.exe"
}

$proc = Start-Process $exePath -WorkingDirectory $PSScriptRoot -PassThru
Write-Host "Started PID $($proc.Id). Monitoring logs..." -ForegroundColor DarkGray
$lastLen = 0
for ($i = 0; $i -lt 10; $i++) {
    Start-Sleep -Milliseconds 500
    if (Test-Path $runtimeLog) {
        $content = Get-Content $runtimeLog -Raw -ErrorAction SilentlyContinue
        if ($content -and $content.Length -gt $lastLen) {
            Write-Host $content.Substring($lastLen) -NoNewline
            $lastLen = $content.Length
        }
    }
    if ($proc.HasExited) {
        Write-Host ""
        Write-Host "Application exited with code: $($proc.ExitCode)" -ForegroundColor Red
        exit $proc.ExitCode
    }
}
Write-Host "App is running (PID $($proc.Id)). Runtime log: $runtimeLog" -ForegroundColor Green

