pub mod config;
pub mod patcher;
pub mod paths;
pub mod watcher;

pub use config::{AquatifyConfig, ThemeInfo, ExtensionInfo};
pub use patcher::{PatchStatus, SpotifyState};
pub use paths::AquatifyPaths;
pub use watcher::{is_spotify_running, launch_spotify, restart_spotify, set_windows_autostart, is_windows_autostart_enabled};
