use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AquatifyPaths {
    pub config_dir: PathBuf,
    pub config_file: PathBuf,
    pub state_dir: PathBuf,
    pub backup_dir: PathBuf,
    pub extracted_dir: PathBuf,
    pub themes_dir: PathBuf,
    pub extensions_dir: PathBuf,
    pub spotify_dir: Option<PathBuf>,
    pub prefs_file: Option<PathBuf>,
}

impl AquatifyPaths {
    pub fn resolve(custom_spotify_path: Option<&str>) -> Result<Self> {
        let appdata = dirs::config_dir()
            .context("Unable to resolve APPDATA / config directory")?;
        let local_data = dirs::data_local_dir()
            .unwrap_or_else(|| appdata.clone());

        let config_dir = appdata.join("aquatify");
        let state_dir = local_data.join("aquatify");
        let backup_dir = state_dir.join("Backup");
        let extracted_dir = state_dir.join("Extracted");
        let themes_dir = config_dir.join("Themes");
        let extensions_dir = config_dir.join("Extensions");
        let config_file = config_dir.join("config.toml");

        for dir in [&config_dir, &state_dir, &backup_dir, &extracted_dir, &themes_dir, &extensions_dir] {
            std::fs::create_dir_all(dir)?;
        }

        let spotify_dir = custom_spotify_path
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.join("Apps").exists())
            .or_else(|| detect_spotify_dir(&appdata, &local_data));

        let prefs_file = detect_prefs_file(&appdata, &local_data);

        Ok(Self {
            config_dir,
            config_file,
            state_dir,
            backup_dir,
            extracted_dir,
            themes_dir,
            extensions_dir,
            spotify_dir,
            prefs_file,
        })
    }

    pub fn spotify_apps_dir(&self) -> Option<PathBuf> {
        self.spotify_dir.as_ref().map(|d| d.join("Apps"))
    }

    pub fn spotify_exe(&self) -> Option<PathBuf> {
        self.spotify_dir.as_ref().map(|d| {
            #[cfg(target_os = "windows")]
            { d.join("Spotify.exe") }
            #[cfg(not(target_os = "windows"))]
            { d.join("spotify") }
        }).filter(|p| p.exists())
    }
}

fn detect_spotify_dir(appdata: &Path, local_data: &Path) -> Option<PathBuf> {
    let candidates = [
        appdata.join("Spotify"),
        local_data.join("Spotify"),
        PathBuf::from(r"C:\Program Files\Spotify"),
        PathBuf::from(r"C:\Program Files (x86)\Spotify"),
    ];
    candidates.into_iter().find(|p| p.join("Apps").exists())
}

fn detect_prefs_file(appdata: &Path, local_data: &Path) -> Option<PathBuf> {
    let direct = appdata.join("Spotify").join("prefs");
    if direct.exists() {
        return Some(direct);
    }
    let local = local_data.join("Spotify").join("prefs");
    if local.exists() {
        return Some(local);
    }
    None
}
