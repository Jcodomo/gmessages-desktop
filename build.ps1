# Builds the optimized app and puts everything it needs in .\dist
Set-Location $PSScriptRoot
# MinGW's linker fails on very long paths, so build output goes to a short folder.
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\gmt" }
# cargo writes progress to stderr; don't let PowerShell treat that as failure.
cmd /c "cargo build --release 2>&1"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$ErrorActionPreference = 'Stop'

$target = $env:CARGO_TARGET_DIR
$loader = Get-ChildItem "$target\release\build" -Recurse -Filter WebView2Loader.dll |
    Where-Object { $_.Directory.Name -eq 'x64' } | Select-Object -First 1
if (-not $loader) { throw 'WebView2Loader.dll not found in build output' }

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item "$target\release\gmessages-desktop.exe" dist\GMessages.exe -Force
Copy-Item $loader.FullName dist\WebView2Loader.dll -Force
Write-Host "Built: $(Resolve-Path dist\GMessages.exe)"
