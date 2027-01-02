$ErrorActionPreference = "Stop"
$RepoRoot = "E:\Gemini\SwitchKit-Rust"
$MainTs = Join-Path $RepoRoot "frontend-src\main.ts"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

Write-Host "[1/4] Pruning duplicated inline i18n dictionary from frontend-src/main.ts (if present)..."
$content = [System.IO.File]::ReadAllText($MainTs, $Utf8NoBom)
$startMarker = "/* ==================== 0."
$endMarker = "function rerenderForLanguage()"
$sIdx = $content.IndexOf($startMarker)
$eIdx = $content.IndexOf($endMarker)
if ($sIdx -ge 0 -and $eIdx -gt $sIdx) {
    $newContent = $content.Substring(0, $sIdx) + $content.Substring($eIdx)
    [System.IO.File]::WriteAllText($MainTs, $newContent, $Utf8NoBom)
    Write-Host "Pruned duplicated dictionary block from main.ts."
} else {
    Write-Host "main.ts already clean (no duplicated dictionary block)."
}

Write-Host "[2/4] Running TypeScript strict check + esbuild bundle + node --check..."
npm --prefix (Join-Path $RepoRoot "frontend-src") run verify
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[3/4] Running Rust test suite (cargo test --locked)..."
Push-Location $RepoRoot
try {
    cargo test --locked
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "[4/4] Running secret leak gate (scripts/check_leaks.py)..."
    python scripts\check_leaks.py
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

Write-Host "Module breakdown in frontend-src:"
Get-ChildItem (Join-Path $RepoRoot "frontend-src") -Filter "*.ts" | Sort-Object Name | ForEach-Object {
    Write-Host ("  {0,-16} {1,8:N1} KB" -f $_.Name, ($_.Length / 1KB))
}
Write-Host "DONE: Stage 2 + Stage 3 + UI layout & button dedup verified."
