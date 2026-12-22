param(
    [switch]$DryRun,
    [switch]$ExportLocalFirst,
    [switch]$SkipVerify,
    [switch]$RunTests,
    [switch]$Build,
    [switch]$Strip,
    [switch]$AutoCommitAndPush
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

if ($ExportLocalFirst) {
    Write-Host "[IS7MC Sync] Exporting current local IS7MC edits inside engines/horizon..."
    git -C $horizonDir diff HEAD --binary --output="$patchPath"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $patchBytes = (Get-Item $patchPath).Length
    Write-Host "[IS7MC Sync] Exported $patchBytes bytes to $patchPath"
}

Write-Host "[IS7MC Sync] Updating local branch 'is7mc-fork' onto $latestSha..."
if ($ExportLocalFirst) {
    git -C $horizonDir checkout -- .
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
git -C $horizonDir checkout -B is7mc-fork $latestSha
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[IS7MC Sync] Applying IS7MC patch with --3way..."
git -C $horizonDir apply --3way $patchPath
if ($LASTEXITCODE -ne 0) {
    Write-Error "[IS7MC Sync] Patch conflict detected while merging upstream $latestSha. Resolve conflicts inside engines/horizon, then re-export the patch."
    exit 1
}

Write-Host "[IS7MC Sync] Refreshing UTF-8 patch file..."
git -C $horizonDir diff $latestSha --binary --output="$patchPath"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$horizonPin.upstream_base_from = $currentBase
$horizonPin.commit_sha = $latestSha
$horizonPin.commit_date = $latestDate
$pins | ConvertTo-Json -Depth 12 | Set-Content -Path $pinsPath -Encoding UTF8

Write-Host "[IS7MC Sync] Updated upstream-pins.json to $latestSha."

$horizonTargetDir = if (Test-Path "D:\") {
    "D:\ldc-target\horizon"
} else {
    Join-Path $repoRoot ".build-cache\horizon-target"
}

if (-not $SkipVerify) {
    . (Join-Path $PSScriptRoot "env-d-drive.ps1")
    $env:CARGO_TARGET_DIR = $horizonTargetDir
    Write-Host "[IS7MC Sync] Type-checking horizon-client (--lib --tests) & horizon-game (target: $horizonTargetDir)..."
    Push-Location $horizonDir
    try {
        cargo +1.100.0-x86_64-pc-windows-gnu check --locked --lib --tests -p horizon-client
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        cargo +1.100.0-x86_64-pc-windows-gnu check --locked -p horizon-game
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        if ($RunTests) {
            Write-Host "[IS7MC Sync] Running server_packs unit tests (-RunTests)..."
            cargo +1.100.0-x86_64-pc-windows-gnu test --locked --lib -p horizon-client server_packs
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        }
    } finally {
        Pop-Location
    }
}

if ($Build) {
    . (Join-Path $PSScriptRoot "env-d-drive.ps1")
    $env:CARGO_TARGET_DIR = $horizonTargetDir
    Push-Location $horizonDir
    try {
        cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-game
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
    $srcExe = Join-Path $horizonTargetDir "fast\horizon-client.exe"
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

if ($AutoCommitAndPush) {
    $shortSha = (git -C $horizonDir rev-parse --short $latestSha).Trim()
    Write-Host "[IS7MC Sync] Staging & pushing patch + upstream-pins.json to origin main..."
    git -C $repoRoot add "patches/horizon/is7mc-branding-and-pack-security.patch" "upstream-pins.json"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    git -C $repoRoot commit -m "chore(native): sync Horizon upstream to $shortSha"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    git -C $repoRoot push origin main
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "[IS7MC Sync] Pushed Horizon sync commit ($shortSha) to origin/main."
}
