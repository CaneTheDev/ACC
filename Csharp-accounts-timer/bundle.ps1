#!/usr/bin/env pwsh
# Build, publish, and bundle AccountTimer into a versioned installer/updater

$ErrorActionPreference = "Stop"

$versionFile = Join-Path $PSScriptRoot "VERSION"
if (-not (Test-Path $versionFile)) {
    throw "VERSION file not found at $versionFile"
}
$version = (Get-Content $versionFile -Raw).Trim()
if ([string]::IsNullOrWhiteSpace($version)) {
    throw "VERSION file is empty."
}

Write-Host "Bundling AccountTimer v$version..." -ForegroundColor Cyan
Write-Host "==================================" -ForegroundColor Cyan
Write-Host ""

# 1. Run optimized self-contained + ReadyToRun Release publish
& (Join-Path $PSScriptRoot "publish.ps1")
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$publishDir = Join-Path $PSScriptRoot "bin\x64\Release\net8.0-windows10.0.26100.0\win-x64\publish"
if (-not (Test-Path $publishDir)) {
    $publishDir = Join-Path $PSScriptRoot "bin\Release\net8.0-windows10.0.26100.0\win-x64\publish"
}
if (-not (Test-Path (Join-Path $publishDir "AccountTimer.exe"))) {
    throw "Published AccountTimer.exe not found in $publishDir"
}

$distDir = Join-Path $PSScriptRoot "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

# 2. Build standalone installer/updater with Inno Setup if available
$isccCandidates = @(
    (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    "$env:USERPROFILE\scoop\apps\inno-setup\current\ISCC.exe",
    "$env:USERPROFILE\scoop\apps\innosetup\current\ISCC.exe",
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$iscc = $isccCandidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1

if ($iscc) {
    $issFile = Join-Path $PSScriptRoot "installer\AccountTimer.iss"
    Write-Host ""
    Write-Host "Building standalone installer/updater with Inno Setup..." -ForegroundColor Yellow
    & $iscc "/DAppVersion=$version" "/DPublishDir=$publishDir" $issFile
    if ($LASTEXITCODE -ne 0) {
        throw "Inno Setup compilation failed!"
    }
    $setupExe = Join-Path $distDir "AccountTimer-Setup-$version.exe"
    $setupMB = [math]::Round((Get-Item $setupExe).Length / 1MB, 1)
    Write-Host ""
    Write-Host "Installer/Updater ready!" -ForegroundColor Green
    Write-Host "  $setupExe ($setupMB MB)" -ForegroundColor Cyan
} else {
    Write-Host ""
    Write-Host "Inno Setup not found. Packaging portable zip bundle instead..." -ForegroundColor Yellow
    $zipPath = Join-Path $distDir "AccountTimer-$version-win-x64.zip"
    if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
    Compress-Archive -Path (Join-Path $publishDir "*") -DestinationPath $zipPath -CompressionLevel Optimal
    $zipMB = [math]::Round((Get-Item $zipPath).Length / 1MB, 1)
    Write-Host "Portable bundle ready!" -ForegroundColor Green
    Write-Host "  $zipPath ($zipMB MB)" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Tip: Install Inno Setup once for a true Install/Update .exe wizard:" -ForegroundColor Yellow
    Write-Host "  scoop install innosetup" -ForegroundColor Cyan
}
