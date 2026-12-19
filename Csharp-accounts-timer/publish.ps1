#!/usr/bin/env pwsh
# Publish lightweight framework-dependent WinUI 3 Release build

$ErrorActionPreference = "Stop"
Write-Host "Publishing AccountTimer (WinUI 3, Release, Framework-Dependent)..." -ForegroundColor Cyan
Write-Host ""

Write-Host "[0/4] Stopping running instances..." -ForegroundColor Yellow
Get-Process -Name "AccountTimer" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()

Write-Host "[1/4] Cleaning Release output..." -ForegroundColor Yellow
dotnet clean -c Release -p:Platform=x64 -v quiet

Write-Host "[2/4] Publishing lightweight build..." -ForegroundColor Yellow
dotnet publish -c Release -p:Platform=x64 -r win-x64 `
    --self-contained false `
    -p:WindowsPackageType=None `
    -p:WindowsAppSDKSelfContained=false `
    -p:TieredCompilation=true `
    -p:TieredPGO=true `
    -p:OptimizationPreference=Speed `
    -p:DebugType=none `
    -p:DebugSymbols=false `
    -v minimal

if ($LASTEXITCODE -ne 0) {
    Write-Host "Publish failed!" -ForegroundColor Red
    exit 1
}

$stopwatch.Stop()
$buildTime = [math]::Round($stopwatch.Elapsed.TotalSeconds, 1)

Write-Host ""
Write-Host "[3/4] Publish complete in ${buildTime}s" -ForegroundColor Green
Write-Host ""

$exePath = "bin\x64\Release\net8.0-windows10.0.26100.0\win-x64\publish\AccountTimer.exe"
if (-not (Test-Path $exePath)) {
    $exePath = "bin\Release\net8.0-windows10.0.26100.0\win-x64\publish\AccountTimer.exe"
}

if (Test-Path $exePath) {
    $publishDir = Split-Path $exePath -Parent
    $totalSizeMB = [math]::Round(((Get-ChildItem $publishDir -Recurse -File | Measure-Object Length -Sum).Sum) / 1MB, 1)
    Write-Host "[4/4] Success!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Executable:  $exePath" -ForegroundColor Cyan
    Write-Host "Folder size: ${totalSizeMB} MB (framework-dependent)" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Run with: .\$exePath" -ForegroundColor Green
}
