#!/usr/bin/env pwsh
# Build optimized single native .exe and bundle with Inno Setup

$ErrorActionPreference = "Stop"
$version = (Get-Content (Join-Path $PSScriptRoot "VERSION") -Raw).Trim()

Write-Host "Building Account Timer (Rust + Slint) v$version..." -ForegroundColor Cyan
Write-Host "=================================================" -ForegroundColor Cyan

Get-Process -Name "account-timer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
cargo build --release
$stopwatch.Stop()
$seconds = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)

$exePath = Join-Path $PSScriptRoot "target\release\account-timer.exe"
$exeMB = [math]::Round((Get-Item $exePath).Length / 1MB, 2)
Write-Host ""
Write-Host "Release build complete in ${seconds}s" -ForegroundColor Green
Write-Host "Single native exe: $exePath ($exeMB MB)" -ForegroundColor Cyan

$isccCandidates = @(
    (Get-Command ISCC -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    "$env:USERPROFILE\scoop\apps\inno-setup\current\ISCC.exe",
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe"
)
$iscc = $isccCandidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1

if ($iscc) {
    $issFile = Join-Path $PSScriptRoot "installer\AccountTimer.iss"
    Write-Host ""
    Write-Host "Bundling standalone installer/updater with Inno Setup..." -ForegroundColor Yellow
    & $iscc "/DAppVersion=$version" $issFile
    $setupExe = Join-Path $PSScriptRoot "dist\AccountTimer-Rust-Setup-$version.exe"
    $setupMB = [math]::Round((Get-Item $setupExe).Length / 1MB, 2)
    Write-Host ""
    Write-Host "Installer/Updater ready!" -ForegroundColor Green
    Write-Host "  $setupExe ($setupMB MB)" -ForegroundColor Cyan
} else {
    Write-Host "Inno Setup not found. Standalone exe is ready at $exePath" -ForegroundColor Yellow
}
