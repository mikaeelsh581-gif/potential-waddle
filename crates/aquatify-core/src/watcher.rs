use crate::paths::AquatifyPaths;
use anyhow::{Context, Result};
use std::process::Command;
use sysinfo::System;

pub fn is_spotify_running() -> bool {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes().values().any(|proc_info| {
        let name = proc_info.name().to_string_lossy().to_lowercase();
        name == "spotify.exe" || name == "spotify"
    })
}

pub fn kill_spotify() {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for proc_info in sys.processes().values() {
        let name = proc_info.name().to_string_lossy().to_lowercase();
        if name == "spotify.exe" || name == "spotify" {
            let _ = proc_info.kill();
        }
    }
}

pub fn launch_spotify(paths: &AquatifyPaths, flags: &[String]) -> Result<()> {
    let exe = paths
        .spotify_exe()
        .context("Spotify executable not found")?;
    let mut cmd = Command::new(exe);
    cmd.args(flags);
    cmd.spawn()?;
    Ok(())
}

pub fn restart_spotify(paths: &AquatifyPaths, flags: &[String]) -> Result<()> {
    kill_spotify();
    std::thread::sleep(std::time::Duration::from_millis(600));
    launch_spotify(paths, flags)
}

#[cfg(target_os = "windows")]
pub fn set_windows_autostart(enable: bool, exe_path: &str) -> Result<()> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkcu.open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        KEY_WRITE,
    )?;

    if enable {
        let cmd_val = format!("\"{}\" --minimized", exe_path);
        run_key.set_value("AquatifyWatcher", &cmd_val)?;
    } else {
        let _ = run_key.delete_value("AquatifyWatcher");
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_windows_autostart(_enable: bool, _exe_path: &str) -> Result<()> {
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn is_windows_autostart_enabled() -> bool {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(run_key) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
        let val: Result<String, _> = run_key.get_value("AquatifyWatcher");
        return val.is_ok();
    }
    false
}

#[cfg(not(target_os = "windows"))]
pub fn is_windows_autostart_enabled() -> bool {
    false
}
