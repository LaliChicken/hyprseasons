//! `hyprseasons spicetify [RECIPE_DIR...]`: give Spotify (via Spicetify) the
//! season themes' colours.
//!
//! HyDE already recolours Spotify on every theme switch: a wallbash template
//! writes the `[Wallbash]` scheme of its "Sleek" Spicetify theme. We add a
//! "Hyprseasons" Spicetify theme (Sleek's CSS plus a few seasonal touches)
//! and hook it into the same machinery:
//!
//! * `wallbash/theme/spicetify.dcol` renders the usual wallbash colours into
//!   it for every other HyDE theme, so those look exactly as before;
//! * a season theme ships `spicetify.theme` (written from its recipe's
//!   `[spicetify]` palette), which HyDE renders instead while it's active.
//!
//! The scheme stays named "Wallbash", so HyDE's own Spotify script never
//! resets it back to Sleek.

use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const THEME: &str = "Hyprseasons";
const CSS: &str = include_str!("../contrib/spicetify/hyprseasons.css");
const SCRIPT_NAME: &str = "hyprseasons-spicetify.sh";
/// Order and meaning follow HyDE's Sleek template.
pub const KEYS: [&str; 21] = [
    "text",
    "subtext",
    "nav-active-text",
    "main",
    "sidebar",
    "player",
    "card",
    "shadow",
    "main-secondary",
    "button",
    "button-secondary",
    "button-active",
    "button-disabled",
    "nav-active",
    "play-button",
    "tab-active",
    "notification",
    "notification-error",
    "playback-bar",
    "misc",
    "season",
];

/// First line of both the template and each theme's `spicetify.theme`:
/// where HyDE writes it, and what to run afterwards.
fn header() -> String {
    format!(
        "${{XDG_CONFIG_HOME:-$HOME/.config}}/spicetify/Themes/{THEME}/color.ini|${{WALLBASH_SCRIPTS}}/{SCRIPT_NAME}"
    )
}

/// The generic template: HyDE's own Sleek colour mapping, no season.
fn dcol() -> String {
    let wb = [
        ("text", "<wallbash_4xa9>"),
        ("subtext", "<wallbash_4xa8>"),
        ("nav-active-text", "<wallbash_4xa7>"),
        ("main", "<wallbash_pry1>"),
        ("sidebar", "<wallbash_pry1>"),
        ("player", "<wallbash_pry1>"),
        ("card", "<wallbash_pry1>"),
        ("shadow", "<wallbash_1xa1>"),
        ("main-secondary", "<wallbash_2xa2>"),
        ("button", "<wallbash_3xa8>"),
        ("button-secondary", "<wallbash_3xa7>"),
        ("button-active", "<wallbash_3xa6>"),
        ("button-disabled", "<wallbash_pry2>"),
        ("nav-active", "<wallbash_3xa2>"),
        ("play-button", "<wallbash_3xa3>"),
        ("tab-active", "<wallbash_pry2>"),
        ("notification", "<wallbash_pry1>"),
        ("notification-error", "<wallbash_pry1>"),
        ("playback-bar", "<wallbash_pry1>"),
        ("misc", "<wallbash_pry2>"),
        ("season", "000000"),
    ];
    let mut s = format!("{}\n[Wallbash]\n", header());
    for (k, v) in wb {
        s.push_str(&format!("{k:<18} = {v}\n"));
    }
    s
}

/// A season theme's `spicetify.theme` from its recipe palette.
pub fn theme_file(palette: &BTreeMap<String, String>) -> Result<String> {
    let mut s = format!("{}\n[Wallbash]\n", header());
    for k in KEYS {
        let v = palette
            .get(k)
            .with_context(|| format!("[spicetify] palette is missing `{k}`"))?;
        let hex = v.trim_start_matches('#');
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            bail!("[spicetify] `{k}` should be a hex colour like \"#88c0d0\", not {v:?}");
        }
        s.push_str(&format!("{k:<18} = {}\n", hex.to_ascii_lowercase()));
    }
    if let Some(extra) = palette.keys().find(|k| !KEYS.contains(&k.as_str())) {
        bail!("[spicetify] has an unknown key `{extra}`");
    }
    Ok(s)
}

const SCRIPT: &str = r#"#!/usr/bin/env bash
# hyprseasons: push the freshly rendered Hyprseasons colours into Spotify.
# Run by HyDE's wallbash after it writes Themes/Hyprseasons/color.ini.
command -v spicetify >/dev/null || exit 0
conf="$(spicetify -c 2>/dev/null)" || exit 0
current="$(awk -F'= *' '/^current_theme/ {print $2}' "$conf")"
[ "$current" = "Hyprseasons" ] || exit 0
# While Spotify is open, HyDE's own Spotify hook (wallbash/scripts/spotify.sh)
# restarts `spicetify watch -s`, which reloads it with these colours.
if ! pgrep -x spotify >/dev/null; then
    spicetify -q refresh -s
fi
"#;

fn which(cmd: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
}

fn run(args: &[&str]) -> Result<String> {
    let out = std::process::Command::new("spicetify")
        .args(args)
        .output()
        .context("running spicetify (is spicetify-cli installed?)")?;
    if !out.status.success() {
        bail!(
            "spicetify {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[derive(serde::Deserialize)]
struct RecipePalette {
    name: String,
    #[serde(default)]
    spicetify: Option<BTreeMap<String, String>>,
}

/// The shipped recipes, built in so `hyprseasons spicetify` works from anywhere.
const SHIPPED: [&str; 8] = [
    include_str!("../themes/winter-frost/recipe.toml"),
    include_str!("../themes/pitter-patter/recipe.toml"),
    include_str!("../themes/hedgehog-hollow/recipe.toml"),
    include_str!("../themes/sakura-picnic/recipe.toml"),
    include_str!("../themes/moonlit-meadow/recipe.toml"),
    include_str!("../themes/seaglass-shore/recipe.toml"),
    include_str!("../themes/coral-kingdom/recipe.toml"),
    include_str!("../themes/haystack-hill/recipe.toml"),
];

/// Write a recipe's palette into its installed theme. Returns false when the
/// recipe has no `[spicetify]` table.
pub fn write_theme_palette(recipe_dir: &Path, theme_dir: &Path) -> Result<bool> {
    let text =
        std::fs::read_to_string(recipe_dir.join("recipe.toml")).context("reading recipe.toml")?;
    write_palette_from(&text, theme_dir)
}

fn write_palette_from(recipe: &str, theme_dir: &Path) -> Result<bool> {
    let r: RecipePalette = toml::from_str(recipe).context("parsing recipe.toml")?;
    let Some(p) = r.spicetify else {
        return Ok(false);
    };
    std::fs::write(theme_dir.join("spicetify.theme"), theme_file(&p)?)
        .with_context(|| format!("writing spicetify.theme for {}", r.name))?;
    Ok(true)
}

pub fn setup(recipes: &[PathBuf], hyde_config: &Path, active_theme: Option<String>) -> Result<()> {
    let conf = PathBuf::from(run(&["-c"])?);
    let sp_themes = conf
        .parent()
        .context("spicetify config path")?
        .join("Themes");
    let ours = sp_themes.join(THEME);
    std::fs::create_dir_all(&ours)?;
    // Sleek's look (as HyDE installs it) plus our touches
    let sleek = std::fs::read_to_string(sp_themes.join("Sleek/user.css")).unwrap_or_default();
    if sleek.is_empty() {
        println!("note: no Sleek theme found; Spotify gets only the seasonal touches");
    }
    std::fs::write(ours.join("user.css"), format!("{sleek}\n{CSS}"))?;
    // the wallbash template and its hook
    let wb = hyde_config.join("wallbash");
    std::fs::create_dir_all(wb.join("theme"))?;
    std::fs::create_dir_all(wb.join("scripts"))?;
    std::fs::write(wb.join("theme/spicetify.dcol"), dcol())?;
    let script = wb.join("scripts").join(SCRIPT_NAME);
    std::fs::write(&script, SCRIPT)?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))?;
    // palettes for the season themes that are installed (the built-in
    // recipes unless recipe folders were given)
    let themes = hyde_config.join("themes");
    let mut texts = vec![];
    for dir in recipes {
        texts.push(
            std::fs::read_to_string(dir.join("recipe.toml"))
                .with_context(|| format!("reading {}/recipe.toml", dir.display()))?,
        );
    }
    if texts.is_empty() {
        texts = SHIPPED.iter().map(|t| t.to_string()).collect();
    }
    for text in &texts {
        let r: RecipePalette = toml::from_str(text)?;
        let td = themes.join(&r.name);
        if !td.is_dir() {
            println!("{}: not installed, skipped", r.name);
            continue;
        }
        if write_palette_from(text, &td)? {
            println!("{}: palette written", r.name);
        } else {
            println!("{}: recipe has no [spicetify] palette", r.name);
        }
    }
    // colours for right now: the active theme's palette, or Sleek's current wallbash ones
    let now = active_theme
        .map(|t| themes.join(t).join("spicetify.theme"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| {
            t.split_once('\n')
                .map(|x| x.1.to_string())
                .unwrap_or_default()
        })
        .or_else(|| {
            std::fs::read_to_string(sp_themes.join("Sleek/color.ini"))
                .ok()
                .map(|t| format!("{}\nseason             = 000000\n", t.trim_end()))
        });
    if let Some(c) = now {
        std::fs::write(ours.join("color.ini"), c)?;
    }
    run(&["config", "current_theme", THEME])?;
    run(&["config", "color_scheme", "Wallbash"])?;
    // apply (not just refresh) injects the new theme. It also restarts an open
    // Spotify, which doesn't always come back (spotify-launcher installs), so
    // reopen it ourselves if needed.
    let running = || {
        std::process::Command::new("pgrep")
            .args(["-x", "spotify"])
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let was_running = running();
    run(&["-q", "apply"])?;
    if was_running {
        let back = (0..12).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(500));
            running()
        });
        if !back {
            let launcher = ["spotify-launcher", "spotify"]
                .into_iter()
                .find(|c| which(c));
            if let Some(cmd) = launcher {
                println!("reopening Spotify ({cmd})");
                let _ = std::process::Command::new("setsid")
                    .args(["-f", cmd])
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn();
            }
        }
    }
    println!(
        "Spotify now uses the '{THEME}' Spicetify theme; HyDE recolours it on every theme switch."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> BTreeMap<String, String> {
        KEYS.iter()
            .map(|k| (k.to_string(), "#88C0D0".to_string()))
            .collect()
    }

    #[test]
    fn theme_file_has_header_and_every_key() {
        let t = theme_file(&palette()).unwrap();
        let mut lines = t.lines();
        assert!(
            lines
                .next()
                .unwrap()
                .contains("Themes/Hyprseasons/color.ini|")
        );
        assert_eq!(lines.next(), Some("[Wallbash]"));
        assert_eq!(lines.count(), KEYS.len());
        assert!(t.contains("play-button        = 88c0d0\n"));
    }

    #[test]
    fn theme_file_rejects_bad_palettes() {
        let mut p = palette();
        p.remove("season");
        assert!(theme_file(&p).is_err());
        let mut p = palette();
        p.insert("text".into(), "blue".into());
        assert!(theme_file(&p).is_err());
        let mut p = palette();
        p.insert("sparkle".into(), "#ffffff".into());
        assert!(theme_file(&p).is_err());
    }

    #[test]
    fn generic_template_matches_hyde_mapping() {
        let d = dcol();
        assert!(d.starts_with("${XDG_CONFIG_HOME:-$HOME/.config}/spicetify/Themes/Hyprseasons/"));
        assert!(d.contains("main               = <wallbash_pry1>\n"));
        assert!(d.contains("season             = 000000\n"));
    }

    #[test]
    fn shipped_recipes_have_valid_palettes() {
        for t in SHIPPED {
            let r: RecipePalette = toml::from_str(t).unwrap();
            theme_file(&r.spicetify.unwrap()).unwrap();
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
        let mut n = 0;
        for e in std::fs::read_dir(root).unwrap().flatten() {
            let f = e.path().join("recipe.toml");
            if !f.is_file() {
                continue;
            }
            let r: RecipePalette = toml::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            let p = r
                .spicetify
                .unwrap_or_else(|| panic!("{} has no [spicetify]", r.name));
            theme_file(&p).unwrap_or_else(|e| panic!("{}: {e:#}", r.name));
            n += 1;
        }
        assert_eq!(n, SHIPPED.len());
    }
}
