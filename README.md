# Aquatify Studio (Rust)

A Rust-powered recreation of Spicetify with a custom Light Aqua Obsidian UI/UX, Windows installer, and automatic Spotify launch watcher.

## Workspace Structure
- `crates/aquatify-core` — Pure Rust Spotify path detector, `.spa` backup/extract engine, `color.ini` / `user.css` / `extensions` patcher, Sentry/logging preprocessor, and `Spotify.exe` process watcher.
- `crates/aquatify-cli` — Drop-in Rust CLI (`aquatify status`, `backup`, `apply`, `restore`, `launch`, `watch`).
- `crates/aquatify-app` — Tauri v2 desktop studio + Windows system tray that automatically opens and re-applies patches when `Spotify.exe` launches.
- `installer/` — `install.ps1` (one-click Windows build & install) and `aquatify-setup.iss` (Inno Setup script).
- `.github/workflows/build-windows.yml` — GitHub Actions CI workflow to compile NSIS `.exe` and `.msi` installers on `windows-latest`.

## Quick Install on Windows
1. Install Rust from https://rustup.rs (MSVC toolchain).
2. Run PowerShell in this folder:
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\installer\install.ps1
   ```
3. Or build the Tauri NSIS/MSI installer directly:
   ```powershell
   cargo install tauri-cli --version "^2"
   cd crates/aquatify-app && cargo tauri build
   ```
