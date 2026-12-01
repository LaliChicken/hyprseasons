//! hyprseasons — cozy weather for your Hyprland desktop.
//!
//! Snow that piles on windows (snowballs, snowmen, a penguin…), a cute
//! thunderstorm with puddles and frogs, or autumn leaves with a hedgehog — on a
//! click-through overlay, optionally mirrored on your OpenRGB lights.

mod config;
mod control;
mod gate;
mod hypr;
mod render;
mod rgb;
mod sim;
mod spicetify;
mod sprites;
mod theme;
mod util;
mod wl;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

/// Seconds since the program started (shared by the screen and the RGB thread).
pub fn wall_clock() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

const HELP: &str = "\
hyprseasons — cozy weather for Hyprland (snow, rain & thunder, autumn leaves, spring blossoms, summer-night fireflies)

USAGE:
    hyprseasons [OPTIONS]            run the daemon
    hyprseasons <COMMAND>            control a running daemon

COMMANDS:
    toggle      turn the weather off / back on
    on | off    …explicitly
    clear       clear all piles, puddles and snowmen
    reload      re-read the config
    status      what's running right now
    quit        stop the daemon
    behind [on|off]
                draw the weather behind windows (on the wallpaper only), or in front again
    bulldoze    send bulldozers to clear the piles on window tops and the ground
    make-theme <RECIPE_DIR> [--force]
                build a HyDE theme from a recipe in themes/ (needs HyDE)
    spicetify [RECIPE_DIR...]
                theme Spotify too: install the Hyprseasons Spicetify theme and
                write each installed season theme's colours (needs HyDE and
                spicetify-cli), e.g. `hyprseasons spicetify themes/*`

OPTIONS:
    -c, --config <FILE>   always use this config (ignores HyDE themes)
    -m, --mode <MODE>     force snow | rain | leaves | spring | night
    -d, --debug           log every click on the overlay
    -h, --help            this help
    -V, --version         version

Without --config it follows the active HyDE theme (a `hyprseasons.toml` in the
theme folder) or ~/.config/hyprseasons/config.toml.";

fn main() {
    START.get_or_init(Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config: Option<PathBuf> = None;
    let mut mode = None;
    let mut debug = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return;
            }
            "-V" | "--version" => {
                println!("hyprseasons {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "-d" | "--debug" => debug = true,
            "sprite-sheet" => {
                let out = args
                    .get(i + 1)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| "sprites.png".into());
                if let Err(e) = sprites::sheet::render(&out) {
                    eprintln!("{e:#}");
                    std::process::exit(1);
                }
                println!("wrote {}", out.display());
                return;
            }
            "make-theme" => {
                let Some(dir) = args.get(i + 1) else {
                    eprintln!("usage: hyprseasons make-theme <recipe-dir> [--force]");
                    std::process::exit(2);
                };
                let force = args.iter().any(|a| a == "--force");
                let themes = std::env::var_os("XDG_CONFIG_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
                    })
                    .join("hyde/themes");
                match theme::make(std::path::Path::new(dir), &themes, force) {
                    Ok(_) => return,
                    Err(e) => {
                        eprintln!("{e:#}");
                        std::process::exit(1);
                    }
                }
            }
            "spicetify" => {
                let recipes: Vec<PathBuf> = args[i + 1..]
                    .iter()
                    .filter(|a| !a.starts_with('-'))
                    .map(PathBuf::from)
                    .collect();
                let gate = gate::Gate::new(None, None);
                let hyde = gate
                    .hyde_themes
                    .parent()
                    .map(PathBuf::from)
                    .unwrap_or_default();
                match spicetify::setup(&recipes, &hyde, gate.hyde_theme()) {
                    Ok(()) => return,
                    Err(e) => {
                        eprintln!("{e:#}");
                        std::process::exit(1);
                    }
                }
            }
            "-c" | "--config" => {
                i += 1;
                config = args.get(i).map(PathBuf::from);
            }
            "-m" | "--mode" => {
                i += 1;
                mode = args.get(i).and_then(|m| config::ModeKind::parse(m));
                if mode.is_none() {
                    eprintln!("unknown mode (use snow, rain, leaves, spring or night)");
                    std::process::exit(2);
                }
            }
            cmd if control::Cmd::parse(cmd).is_some() => {
                // `behind` takes an optional on|off
                let mut line = cmd.to_string();
                if cmd == "behind"
                    && let Some(a) = args
                        .get(i + 1)
                        .filter(|a| matches!(a.as_str(), "on" | "off"))
                {
                    line = format!("behind {a}");
                }
                match control::send(&line) {
                    Ok(reply) => println!("{reply}"),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            other => {
                eprintln!("unknown argument '{other}' (try --help)");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    // HYPRSNOW_CONFIG is still honoured for old setups
    if config.is_none() {
        config = std::env::var_os("HYPRSEASONS_CONFIG")
            .or_else(|| std::env::var_os("HYPRSNOW_CONFIG"))
            .map(PathBuf::from);
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .format_target(false)
        .init();

    // one daemon at a time
    let lock_path = control::runtime_dir().join("hyprseasons.lock");
    let lock = match std::fs::File::create(&lock_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("can't create {}: {e}", lock_path.display());
            std::process::exit(1);
        }
    };
    if lock.try_lock().is_err() {
        eprintln!("hyprseasons is already running");
        std::process::exit(1);
    }

    let gate = gate::Gate::new(config, mode);
    if let Err(e) = wl::run(gate, debug) {
        log::error!("{e:#}");
        std::process::exit(1);
    }
    drop(lock);
}
