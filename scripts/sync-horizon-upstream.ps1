param(
    [switch]$DryRun,
    [switch]$Build,
    [switch]$Strip
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$horizonDir = Join-Path $repoRoot "engines\horizon"
$patchPath = Join-Path $repoRoot "patches\horizon\is7mc-branding-and-pack-security.patch"
$pinsPath = Join-Path $repoRoot "upstream-pins.json"
$stagedDir = Join-Path $repoRoot ".build-cache\app-data\engines\horizon-c2fa48c5"

if (-not (Test-Path $horizonDir)) {
    throw "Horizon submodule directory not found: $horizonDir"
}
if (-not (Test-Path $patchPath)) {
    throw "IS7MC patch file not found: $patchPath"
}

$pins = Get-Content $pinsPath -Raw | ConvertFrom-Json
$horizonPin = $pins.pinned | Where-Object { $_.id -eq "horizon-upstream" } | Select-Object -First 1
if (-not $horizonPin) {
    throw "horizon-upstream entry missing in upstream-pins.json"
}
$currentBase = $horizonPin.commit_sha

Write-Host "[IS7MC Sync] Fetching origin/main in engines/horizon..."
git -C $horizonDir fetch origin main
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$latestSha = (git -C $horizonDir rev-parse origin/main).Trim()
$latestDate = (git -C $horizonDir show -s --format=%cI $latestSha).Trim()

Write-Host "[IS7MC Sync] Pinned base : $currentBase"
Write-Host "[IS7MC Sync] Upstream HEAD: $latestSha ($latestDate)"

if ($currentBase -eq $latestSha) {
    Write-Host "[IS7MC Sync] Already up to date with upstream horizon-rust/horizon."
    exit 0
}

$aheadCount = (git -C $horizonDir rev-list --count "$currentBase..$latestSha").Trim()
Write-Host "[IS7MC Sync] New upstream commits available: $aheadCount"
git -C $horizonDir log --oneline "$currentBase..$latestSha" | Select-Object -First 20

if ($DryRun) {
    Write-Host "[IS7MC Sync] DryRun mode: no branch, patch, or pin files were modified."
    exit 0
}

Write-Host "[IS7MC Sync] Updating local branch 'is7mc-fork' onto $latestSha..."
git -C $horizonDir checkout -B is7mc-fork $latestSha
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[IS7MC Sync] Applying IS7MC patch with --3way..."
git -C $horizonDir apply --3way $patchPath
if ($LASTEXITCODE -ne 0) {
    Write-Error "[IS7MC Sync] Patch conflict detected while merging upstream $latestSha. Resolve conflicts inside engines/horizon, then re-export the patch."
    exit 1
}

Write-Host "[IS7MC Sync] Refreshing UTF-8 patch file..."
git -C $horizonDir diff $latestSha --output="$patchPath"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$horizonPin.upstream_base_from = $currentBase
$horizonPin.commit_sha = $latestSha
$horizonPin.commit_date = $latestDate
$pins | ConvertTo-Json -Depth 12 | Set-Content -Path $pinsPath -Encoding UTF8

Write-Host "[IS7MC Sync] Updated upstream-pins.json to $latestSha."

if ($Build) {
    . (Join-Path $PSScriptRoot "env-d-drive.ps1")
    $env:CARGO_TARGET_DIR = Join-Path $repoRoot ".build-cache\horizon-target"
    Push-Location $horizonDir
    try {
        cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-game
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
    $srcExe = Join-Path $repoRoot ".build-cache\horizon-target\fast\horizon-client.exe"
    New-Item -ItemType Directory -Path $stagedDir -Force | Out-Null
    $dstExe = Join-Path $stagedDir "horizon-client.exe"
    Copy-Item $srcExe $dstExe -Force
    if ($Strip) {
        & "D:\mingw64\bin\strip.exe" --strip-unneeded $dstExe
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    & $dstExe --launch-api | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "horizon-client.exe --launch-api failed with exit code $LASTEXITCODE"
    }
    $hash = (Get-FileHash $dstExe -Algorithm SHA256).Hash
    Write-Host "[IS7MC Sync] Rebuilt & verified $dstExe (SHA-256: $hash)"
}
