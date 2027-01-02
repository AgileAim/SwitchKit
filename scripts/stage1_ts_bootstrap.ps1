$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $RepoRoot

Write-Host "[1/6] Creating Git backup branch/tag and switching to feat/frontend-ts..."
if (-not (git branch --list "backup/pre-ts-migration")) {
    git branch backup/pre-ts-migration
}
if (-not (git tag -l "pre-ts-20270102")) {
    git tag pre-ts-20270102
}
if (-not (git branch --list "feat/frontend-ts")) {
    git checkout -b feat/frontend-ts
} else {
    git checkout feat/frontend-ts
}

Write-Host "[2/6] Archiving pre-migration app.js and switchkit.exe..."
$ArchiveDir = Join-Path $RepoRoot "_archive\20270102-pre-ts"
New-Item -ItemType Directory -Force -Path $ArchiveDir | Out-Null
Copy-Item -LiteralPath (Join-Path $RepoRoot "frontend\app.js") -Destination (Join-Path $ArchiveDir "app.js") -Force
$PortableExe = Join-Path $RepoRoot "dist\portable\switchkit.exe"
if (Test-Path -LiteralPath $PortableExe) {
    Copy-Item -LiteralPath $PortableExe -Destination (Join-Path $ArchiveDir "switchkit.exe") -Force
}

Write-Host "[3/6] Copying frontend/app.js -> frontend-src/main.ts (byte-for-byte)..."
$MainTs = Join-Path $RepoRoot "frontend-src\main.ts"
if (-not (Test-Path -LiteralPath $MainTs)) {
    Copy-Item -LiteralPath (Join-Path $RepoRoot "frontend\app.js") -Destination $MainTs -Force
} else {
    Write-Host "  frontend-src/main.ts already exists, skipping overwrite."
}

Write-Host "[4/6] Installing TypeScript + esbuild in frontend-src..."
npm --prefix frontend-src install

Write-Host "[5/6] Running TypeScript check + esbuild bundle + node --check..."
npm --prefix frontend-src run verify

Write-Host "[6/6] Running Rust tests & zero-secret gate..."
cargo test --locked
python scripts/check_leaks.py

Write-Host "DONE: Stage 1 TypeScript bootstrap & verification passed."
