#!/usr/bin/env pwsh
# Build Rust + Slint debug binary

$ErrorActionPreference = "Stop"
Write-Host "Building New Account Timeout (Rust + Slint, Debug)..." -ForegroundColor Cyan
$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()

cargo build

$stopwatch.Stop()
$seconds = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)
Write-Host "Build successful in ${seconds}s" -ForegroundColor Green
