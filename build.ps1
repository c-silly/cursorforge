# CursorForge build script for Windows (PowerShell).
# Builds the release binary, then cleans up after itself by
# removing the cargo target directory.
$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  if (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe") {
    $env:PATH += ";$env:USERPROFILE\.cargo\bin"
  } else {
    Write-Error "cargo not found. Install Rust via https://rustup.rs"
    exit 1
  }
}

Set-Location -Path (Split-Path -Parent $MyInvocation.MyCommand.Path)

cargo build --release

Remove-Item -Recurse -Force -Path "target" -ErrorAction SilentlyContinue

Write-Host "Done: release build finished; target/ removed."
