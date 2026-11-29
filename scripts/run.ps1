$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

Write-Host 'Building radwio (release)...'
cargo build --release -p radwio-app --bin radwio
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host 'Launching radwio...'
& .\target\release\radwio.exe
exit $LASTEXITCODE
