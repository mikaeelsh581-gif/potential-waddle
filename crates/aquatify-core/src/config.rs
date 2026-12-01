use crate::paths::AquatifyPaths;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AquatifyConfig {
    pub spotify_path: String,
    pub current_theme: String,
    pub color_scheme: String,
    pub inject_css: bool,
    pub inject_theme_js: bool,
    pub replace_colors: bool,
    pub disable_sentry: bool,
    pub disable_ui_logging: bool,
    pub expose_apis: bool,
    pub auto_open_on_spotify: bool,
    pub auto_reapply_on_update: bool,
    pub start_with_windows: bool,
    pub extensions: Vec<String>,
    pub spotify_launch_flags: Vec<String>,
}

impl Default for AquatifyConfig {
    fn default() -> Self {
        Self {
            spotify_path: String::new(),
            current_theme: "AquatifyObsidian".to_string(),
            color_scheme: "Aqua".to_string(),
            inject_css: true,
            inject_theme_js: true,
            replace_colors: true,
            disable_sentry: true,
            disable_ui_logging: true,
            expose_apis: true,
            auto_open_on_spotify: true,
            auto_reapply_on_update: true,
            start_with_windows: true,
            extensions: vec![],
            spotify_launch_flags: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeInfo {
    pub name: String,
    pub has_css: bool,
    pub has_js: bool,
    pub schemes: Vec<String>,
    pub preview_colors: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInfo {
    pub filename: String,
    pub enabled: bool,
    pub size_bytes: u64,
}

impl AquatifyConfig {
    pub fn load_or_create(paths: &AquatifyPaths) -> Result<Self> {
        ensure_default_theme(&paths.themes_dir)?;
        if paths.config_file.exists() {
            let raw = std::fs::read_to_string(&paths.config_file)?;
            let mut cfg: AquatifyConfig = toml::from_str(&raw).unwrap_or_default();
            if cfg.spotify_path.is_empty() {
                if let Some(sp) = &paths.spotify_dir {
                    cfg.spotify_path = sp.to_string_lossy().to_string();
                }
            }
            Ok(cfg)
        } else {
            let mut cfg = Self::default();
            if let Some(sp) = &paths.spotify_dir {
                cfg.spotify_path = sp.to_string_lossy().to_string();
            }
            cfg.save(paths)?;
            Ok(cfg)
        }
    }

    pub fn save(&self, paths: &AquatifyPaths) -> Result<()> {
        let toml_str = toml::to_string_pretty(self)?;
        std::fs::write(&paths.config_file, toml_str)?;
        Ok(())
    }
}

pub fn ensure_default_theme(themes_dir: &Path) -> Result<()> {
    let obsidian_dir = themes_dir.join("AquatifyObsidian");
    if !obsidian_dir.exists() {
        std::fs::create_dir_all(&obsidian_dir)?;
        std::fs::write(obsidian_dir.join("color.ini"), DEFAULT_COLOR_INI)?;
        std::fs::write(obsidian_dir.join("user.css"), DEFAULT_USER_CSS)?;
    }
    Ok(())
}

pub fn list_themes(themes_dir: &Path) -> Vec<ThemeInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(themes_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let has_css = path.join("user.css").exists();
        let has_js = path.join("theme.js").exists();
        let (schemes, preview_colors) = parse_color_ini_metadata(&path.join("color.ini"));
        out.push(ThemeInfo {
            name,
            has_css,
            has_js,
            schemes,
            preview_colors,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn list_extensions(extensions_dir: &Path, enabled_list: &[String]) -> Vec<ExtensionInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(extensions_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("js") {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let enabled = enabled_list.iter().any(|e| e == &filename);
        out.push(ExtensionInfo {
            filename,
            enabled,
            size_bytes,
        });
    }
    out.sort_by(|a, b| a.filename.cmp(&b.filename));
    out
}

pub fn parse_color_ini_scheme(path: &Path, target_scheme: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return map;
    };
    let mut current_section = String::new();
    let mut first_section = String::new();
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

    for raw_line in content.lines() {
        let line = raw_line.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].trim().to_string();
            if first_section.is_empty() {
                first_section = current_section.clone();
            }
            sections.entry(current_section.clone()).or_default();
        } else if let Some((k, v)) = line.split_once('=') {
            if !current_section.is_empty() {
                sections
                    .entry(current_section.clone())
                    .or_default()
                    .insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }

    if let Some(found) = sections.get(target_scheme) {
        map = found.clone();
    } else if let Some(found) = sections.get(&first_section) {
        map = found.clone();
    }
    map
}

fn parse_color_ini_metadata(path: &Path) -> (Vec<String>, BTreeMap<String, String>) {
    let mut schemes = Vec::new();
    let mut first_colors = BTreeMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return (schemes, first_colors);
    };
    for raw_line in content.lines() {
        let line = raw_line.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let section = line[1..line.len() - 1].trim().to_string();
            schemes.push(section);
        } else if schemes.len() == 1 {
            if let Some((k, v)) = line.split_once('=') {
                first_colors.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    (schemes, first_colors)
}

const DEFAULT_COLOR_INI: &str = r#"[Aqua]
text               = F1F5F9
subtext            = 94A3B8
main               = 090C12
main-elevated      = 131924
highlight          = 1C2536
highlight-elevated = 243044
sidebar            = 090C12
player             = 0E131D
card               = 131924
shadow             = 05070B
selected-row       = 5CE1E6
button             = 5CE1E6
button-active      = 7AEBF0
button-disabled    = 334155
tab-active         = 182232
notification       = 131924
notification-error = F87171
misc               = 5CE1E6
"#;

const DEFAULT_USER_CSS: &str = r#"/* Aquatify Obsidian - 60-30-10 Light Aqua Theme */
:root {
  --aquatify-obsidian: #090C12;
  --aquatify-glass: rgba(19, 25, 36, 0.78);
  --aquatify-aqua: #5CE1E6;
}

.Root__nav-bar,
.Root__main-view,
.Root__now-playing-bar {
  transition: background-color 240ms cubic-bezier(0.22, 1, 0.36, 1);
}

.main-playButton-PlayButton,
.Button-sc-qlcn5g-0 {
  border-radius: 9999px !important;
  transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 180ms ease;
}

.main-playButton-PlayButton:hover {
  transform: scale(1.04);
  box-shadow: 0 0 18px rgba(92, 225, 230, 0.32);
}
"#;
