# Run in a VS 2022 x64 developer shell after cargo build --release --locked --bin hall-pass.
$ErrorActionPreference = 'Stop'
& python -B -X utf8 (Join-Path $PSScriptRoot 'package-windows.py')
if ($LASTEXITCODE -ne 0) { throw "Windows packaging failed ($LASTEXITCODE)" }
