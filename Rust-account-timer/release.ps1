#!/usr/bin/env pwsh
# Build optimized single native release .exe and launch it directly (no installer bundling)

$ErrorActionPreference = "Stop"
Write-Host "Account Timer (Rust + Slint) - Release Build" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan

Get-Process -Name "account-timer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
cargo build --release
$stopwatch.Stop()
$seconds = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)

$exePath = Join-Path $PSScriptRoot "target\release\account-timer.exe"
if (-not (Test-Path $exePath)) {
    throw "Release executable not found at $exePath"
}

$exeMB = [math]::Round((Get-Item $exePath).Length / 1MB, 2)
Write-Host ""
Write-Host "Release build complete in ${seconds}s" -ForegroundColor Green
Write-Host "Executable: $exePath ($exeMB MB)" -ForegroundColor Cyan
Write-Host "Launching..." -ForegroundColor Yellow

Start-Process $exePath
