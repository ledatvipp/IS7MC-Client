# IS7MC Client (LD Client) — Portable D:\ Environment Script
# Source this script in PowerShell before running cargo, pnpm, or tests:
#   . "D:\LD Client\scripts\env-d-drive.ps1"

$Root = "D:\LD Client"
$Cache = Join-Path $Root ".build-cache"
$Tools = Join-Path $Cache "tools"
$MingwBin = "D:\mingw64\bin"

New-Item -ItemType Directory -Force -Path `
  "$Cache\target", `
  "$Cache\horizon-target", `
  "$Cache\cargo-home", `
  "$Cache\tmp", `
  "$Cache\npm-cache", `
  "$Cache\pnpm-store", `
  "$Cache\app-data", `
  "$Tools" | Out-Null

$env:CARGO_TARGET_DIR = "D:\ldc-target"
$env:CARGO_HOME = "$Cache\cargo-home"
$env:TEMP = "$Cache\tmp"
$env:TMP = "$Cache\tmp"
$env:npm_config_cache = "$Cache\npm-cache"
$env:PNPM_STORE_DIR = "$Cache\pnpm-store"
$env:LD_CLIENT_DATA_DIR = "$Cache\app-data"

$pathParts = @()
# Portable WinLibs GCC (msvcrt) provides gcc, libgcc, libgcc_eh, crt2.o, dlltool, windres.
if (Test-Path $MingwBin) { $pathParts += $MingwBin }
if (Test-Path "$env:USERPROFILE\.cargo\bin") { $pathParts += "$env:USERPROFILE\.cargo\bin" }
$env:PATH = ($pathParts -join ";") + ";" + $env:PATH

Write-Host "[IS7MC env] All caches/targets routed to D:\LD Client\.build-cache"
Write-Host "  CARGO_TARGET_DIR = $env:CARGO_TARGET_DIR"
Write-Host "  CARGO_HOME       = $env:CARGO_HOME"
Write-Host "  PNPM_STORE_DIR   = $env:PNPM_STORE_DIR"
Write-Host "  LD_CLIENT_DATA   = $env:LD_CLIENT_DATA_DIR"
