$ErrorActionPreference = "Stop"

Write-Host "== Aquatify Rust Installer ==" -ForegroundColor Cyan

$RootDir = Split-Path -Parent $PSScriptRoot
$InstallDir = Join-Path $env:LOCALAPPDATA "Aquatify"
$ConfigDir = Join-Path $env:APPDATA "aquatify"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust (cargo) is not installed. Install from https://rustup.rs and re-run."
}

Push-Location $RootDir
try {
    Write-Host "Building aquatify-cli and aquatify-app (release)..." -ForegroundColor Cyan
    cargo build --release --workspace
}
finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $ConfigDir "Themes") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $ConfigDir "Extensions") | Out-Null

Copy-Item (Join-Path $RootDir "target\release\aquatify.exe") $InstallDir -Force
Copy-Item (Join-Path $RootDir "target\release\aquatify-app.exe") $InstallDir -Force

# Copy bundled themes & extensions without overwriting user edits
Copy-Item (Join-Path $RootDir "bundled\Themes\*") (Join-Path $ConfigDir "Themes") -Recurse -Force
Copy-Item (Join-Path $RootDir "bundled\Extensions\*") (Join-Path $ConfigDir "Extensions") -Force

# Add InstallDir to User PATH
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    Write-Host "Added $InstallDir to User PATH." -ForegroundColor Green
}

# Register Windows Startup Watcher (--minimized) so Aquatify opens when Spotify opens
$RunKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$ExePath = Join-Path $InstallDir "aquatify-app.exe"
Set-ItemProperty -Path $RunKey -Name "AquatifyWatcher" -Value "`"$ExePath`" --minimized"
Write-Host "Registered AquatifyWatcher in Windows Startup." -ForegroundColor Green

# Create Desktop Shortcut
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut((Join-Path ([Environment]::GetFolderPath("Desktop")) "Aquatify Studio.lnk"))
$Shortcut.TargetPath = $ExePath
$Shortcut.WorkingDirectory = $InstallDir
$Shortcut.Save()

Write-Host "Aquatify installed! Launching Aquatify Studio..." -ForegroundColor Cyan
Start-Process $ExePath
