use anyhow::Result;
use aquatify_core::{
    config::{list_extensions, list_themes, AquatifyConfig},
    patcher::{apply_patches, backup_spotify, get_status, restore_spotify, SpotifyState},
    watcher::{is_spotify_running, launch_spotify, restart_spotify},
    AquatifyPaths,
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "aquatify", version, about = "Rust-powered Spotify customizer & auto-launch companion")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show Spotify & Aquatify status
    Status,
    /// Backup and extract Spotify Apps/*.spa
    Backup,
    /// Apply active theme and extensions to Spotify
    Apply {
        #[arg(long)]
        no_restart: bool,
    },
    /// Restore Spotify to original vanilla state
    Restore {
        #[arg(long)]
        no_restart: bool,
    },
    /// List installed themes and extensions
    List,
    /// Launch Spotify
    Launch,
    /// Watch for Spotify.exe launch and auto-reapply if updated
    Watch,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = AquatifyPaths::resolve(None)?;
    let cfg = AquatifyConfig::load_or_create(&paths)?;

    match cli.command {
        Commands::Status => {
            let st = get_status(&paths, &cfg);
            println!("Aquatify v{}", env!("CARGO_PKG_VERSION"));
            println!("Spotify Found:   {}", st.spotify_found);
            println!("Spotify Path:    {}", st.spotify_path);
            println!("Patch State:     {:?}", st.state);
            println!("Backup Exists:   {}", st.backup_exists);
            println!("Active Theme:    {} ({})", st.active_theme, st.active_scheme);
            println!("Spotify Running: {}", is_spotify_running());
        }
        Commands::Backup => {
            let files = backup_spotify(&paths)?;
            println!("Backed up {} archive(s): {}", files.len(), files.join(", "));
        }
        Commands::Apply { no_restart } => {
            apply_patches(&paths, &cfg)?;
            println!("Applied theme '{}' ({}) with {} extension(s).", cfg.current_theme, cfg.color_scheme, cfg.extensions.len());
            if !no_restart {
                let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
            }
        }
        Commands::Restore { no_restart } => {
            restore_spotify(&paths)?;
            println!("Restored Spotify to vanilla state.");
            if !no_restart {
                let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
            }
        }
        Commands::List => {
            println!("Themes:");
            for t in list_themes(&paths.themes_dir) {
                println!("  - {} (schemes: {})", t.name, t.schemes.join(", "));
            }
            println!("Extensions:");
            for e in list_extensions(&paths.extensions_dir, &cfg.extensions) {
                let mark = if e.enabled { "enabled" } else { "disabled" };
                println!("  - {} [{}]", e.filename, mark);
            }
        }
        Commands::Launch => {
            launch_spotify(&paths, &cfg.spotify_launch_flags)?;
            println!("Launched Spotify.");
        }
        Commands::Watch => {
            println!("Watching for Spotify.exe...");
            let mut was_running = is_spotify_running();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let running = is_spotify_running();
                if running && !was_running {
                    let st = get_status(&paths, &cfg);
                    if cfg.auto_reapply_on_update && st.state == SpotifyState::Vanilla {
                        println!("Spotify update detected; re-applying Aquatify patches...");
                        let _ = backup_spotify(&paths);
                        let _ = apply_patches(&paths, &cfg);
                        let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
                    }
                }
                was_running = running;
            }
        }
    }
    Ok(())
}
