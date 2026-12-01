#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aquatify_core::{
    config::{list_extensions, list_themes, AquatifyConfig, ExtensionInfo, ThemeInfo},
    patcher::{apply_patches, backup_spotify, get_status, restore_spotify, PatchStatus, SpotifyState},
    watcher::{
        is_spotify_running, is_windows_autostart_enabled, launch_spotify, restart_spotify,
        set_windows_autostart,
    },
    AquatifyPaths,
};
use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, WindowEvent,
};

#[derive(Serialize)]
struct DashboardPayload {
    status: PatchStatus,
    config: AquatifyConfig,
    themes: Vec<ThemeInfo>,
    extensions: Vec<ExtensionInfo>,
    spotify_running: bool,
    autostart_enabled: bool,
}

#[tauri::command]
fn get_dashboard() -> Result<DashboardPayload, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    let status = get_status(&paths, &cfg);
    let themes = list_themes(&paths.themes_dir);
    let extensions = list_extensions(&paths.extensions_dir, &cfg.extensions);
    Ok(DashboardPayload {
        status,
        config: cfg,
        themes,
        extensions,
        spotify_running: is_spotify_running(),
        autostart_enabled: is_windows_autostart_enabled(),
    })
}

#[tauri::command]
fn cmd_backup() -> Result<Vec<String>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    backup_spotify(&paths).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_apply(theme: Option<String>, scheme: Option<String>, restart: bool) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    if let Some(t) = theme {
        cfg.current_theme = t;
    }
    if let Some(s) = scheme {
        cfg.color_scheme = s;
    }
    cfg.save(&paths).map_err(|e| e.to_string())?;
    apply_patches(&paths, &cfg).map_err(|e| e.to_string())?;
    if restart {
        let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
    }
    Ok(format!("Applied {} ({})", cfg.current_theme, cfg.color_scheme))
}

#[tauri::command]
fn cmd_restore(restart: bool) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    restore_spotify(&paths).map_err(|e| e.to_string())?;
    if restart {
        let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
    }
    Ok("Restored Spotify to vanilla state".to_string())
}

#[tauri::command]
fn cmd_toggle_extension(filename: String, enabled: bool) -> Result<Vec<String>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.extensions.retain(|e| e != &filename);
    if enabled {
        cfg.extensions.push(filename);
    }
    cfg.save(&paths).map_err(|e| e.to_string())?;
    Ok(cfg.extensions)
}

#[tauri::command]
fn cmd_save_hook_settings(
    auto_open_on_spotify: bool,
    auto_reapply_on_update: bool,
    start_with_windows: bool,
    disable_sentry: bool,
    disable_ui_logging: bool,
) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.auto_open_on_spotify = auto_open_on_spotify;
    cfg.auto_reapply_on_update = auto_reapply_on_update;
    cfg.start_with_windows = start_with_windows;
    cfg.disable_sentry = disable_sentry;
    cfg.disable_ui_logging = disable_ui_logging;
    cfg.save(&paths).map_err(|e| e.to_string())?;

    if let Ok(exe) = std::env::current_exe() {
        let exe_str = exe.to_string_lossy().to_string();
        let _ = set_windows_autostart(start_with_windows, &exe_str);
    }
    Ok("Hook settings saved".to_string())
}

#[tauri::command]
fn cmd_launch_spotify() -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    launch_spotify(&paths, &cfg.spotify_launch_flags).map_err(|e| e.to_string())?;
    Ok("Spotify launched".to_string())
}

fn main() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_dashboard,
            cmd_backup,
            cmd_apply,
            cmd_restore,
            cmd_toggle_extension,
            cmd_save_hook_settings,
            cmd_launch_spotify
        ])
        .setup(move |app| {
            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            let show_item = MenuItem::with_id(app, "show", "Open Aquatify Studio", true, None::<&str>)?;
            let apply_item = MenuItem::with_id(app, "apply", "Apply Active Theme", true, None::<&str>)?;
            let launch_item = MenuItem::with_id(app, "launch", "Launch Spotify", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Watcher", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &apply_item, &launch_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Aquatify - Spotify Watcher")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                    "apply" => {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                let _ = apply_patches(&paths, &cfg);
                                let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
                            }
                        }
                    }
                    "launch" => {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                let _ = launch_spotify(&paths, &cfg.spotify_launch_flags);
                            }
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Background watcher: auto-open Aquatify & auto-reapply when Spotify.exe opens
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut was_running = is_spotify_running();
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let running = is_spotify_running();
                    if running && !was_running {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                if cfg.auto_reapply_on_update {
                                    let st = get_status(&paths, &cfg);
                                    if st.state == SpotifyState::Vanilla {
                                        let _ = backup_spotify(&paths);
                                        let _ = apply_patches(&paths, &cfg);
                                        let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
                                    }
                                }
                                if cfg.auto_open_on_spotify {
                                    if let Some(win) = handle.get_webview_window("main") {
                                        let _ = win.show();
                                        let _ = win.unminimize();
                                        let _ = win.set_focus();
                                        let _ = handle.emit("spotify-launched", true);
                                    }
                                }
                            }
                        }
                    }
                    was_running = running;
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep watcher alive in system tray when user closes window
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Aquatify Studio");
}
