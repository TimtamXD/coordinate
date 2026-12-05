# why: one command install on Windows, from a prebuilt release when there is one, otherwise from source
$ErrorActionPreference = "Stop"
$Repository = "timmytamz/coordinate"
$InstallFolder = if ($env:COORDINATE_INSTALL_FOLDER) { $env:COORDINATE_INSTALL_FOLDER } else { Join-Path $env:LOCALAPPDATA "Coordinate" }
$SourceFolder = Join-Path $env:USERPROFILE ".coordinate\source"
New-Item -ItemType Directory -Force -Path $InstallFolder | Out-Null
$Target = Join-Path $InstallFolder "coordinate.exe"

try {
    Write-Host "Downloading Coordinate..."
    Invoke-WebRequest -UseBasicParsing "https://github.com/$Repository/releases/latest/download/coordinate-windows-x64.exe" -OutFile $Target
} catch {
    Write-Host "No ready-made download yet, so building Coordinate from source (a few minutes, once)."
    foreach ($Tool in "git", "npm", "cargo") {
        if (-not (Get-Command $Tool -ErrorAction SilentlyContinue)) { throw "Please install $Tool first (Rust from https://rustup.rs, Node.js from https://nodejs.org), then run this again." }
    }
    if (Test-Path (Join-Path $SourceFolder ".git")) { git -C $SourceFolder pull --ff-only --quiet } else { git clone --quiet --depth 1 "https://github.com/$Repository.git" $SourceFolder }
    Push-Location (Join-Path $SourceFolder "web"); npm ci --silent; npm run build --silent; Pop-Location
    Push-Location (Join-Path $SourceFolder "server"); cargo build --release --quiet; Pop-Location
    Copy-Item (Join-Path $SourceFolder "server\target\release\coordinate.exe") $Target -Force
}

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallFolder*") { [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallFolder", "User") }
Write-Host ""
Write-Host "Coordinate is installed. Open a new terminal and start it any time with:"
Write-Host "  coordinate"
