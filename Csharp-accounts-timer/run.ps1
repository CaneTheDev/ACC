#!/usr/bin/env pwsh
# Quick run script - skips build

Write-Host "Launching AccountTimer (WinUI 3)..." -ForegroundColor Cyan

Get-Process -Name "AccountTimer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

$exePath = "bin\x64\Debug\net8.0-windows10.0.26100.0\win-x64\AccountTimer.exe"
if (-not (Test-Path $exePath)) {
    $exePath = "bin\Debug\net8.0-windows10.0.26100.0\win-x64\AccountTimer.exe"
}

Start-Process $exePath
