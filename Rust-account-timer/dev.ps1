#!/usr/bin/env pwsh
# Build and launch New Account Timeout (Rust + Slint)

$ErrorActionPreference = "Stop"
Write-Host "New Account Timeout (Rust + Slint) - Dev Build" -ForegroundColor Cyan
Write-Host "==============================================" -ForegroundColor Cyan

Get-Process -Name "account-timer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
cargo build
$stopwatch.Stop()
$seconds = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)

Write-Host "Build complete in ${seconds}s" -ForegroundColor Green
Start-Process "target\debug\account-timer.exe"
