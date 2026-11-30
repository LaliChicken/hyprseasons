//! Configuration: every key has a default, each mode tweaks a few of them,
//! and the user's TOML is merged on top. Unknown keys are ignored.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

/// Defaults shared by every mode (also the full list of keys).
const BASE: &str = r##"
mode = "snow"
density = 1.0
wind = 12.0
accumulation_rate = 1.0
max_pile_window = 24.0
max_pile_ground = 20.0
brush_radius = 22.0
fps = 60
monitors = []
time_scale = 1.0
placement = "front"

# snow
flake_color = "#ffffff"
pile_color_top = "#ffffff"
pile_color_bottom = "#d8e6f3"
snowmen = true
living_snowmen = true
throw_snowballs = true
penguin = true
bunny = true
robins = true
icicles = true
fairy_lights = true
snow_angels = true
footprints = true

# rain
drop_color = "#d4defc"
puddle_color_top = "#b4befe"
puddle_color_bottom = "#7f8fe0"
splash = 1.0
clouds = 4
frogs = 2
duck = true
umbrella = true
lightning_interval = [20.0, 60.0]
lightning_flash = 0.3

# leaves
leaf_colors = ["#fe8019", "#fabd2f", "#d65d0e", "#cc241d", "#98971a", "#a87b4f"]
rake_piles = true
hedgehog = true
squirrel = true
acorns = true
mushrooms = true
gust_interval = [40.0, 90.0]
squirrel_interval = [120.0, 240.0]
acorn_interval = [30.0, 60.0]

# spring
petal_colors = ["#ffd1dc", "#ffb7c9", "#fbe4ea", "#ff9eb8", "#fff2f5"]
petal_hearts = true
garden = true
lanterns = true
showers = true
shower_interval = [300.0, 600.0]
butterflies = 3
bee = true
ducklings = 3
kitten = true
shiba = true

# night (summer night)
firefly_color = "#e6ff8a"
grass_colors = ["#2f5a55", "#3a6e62", "#4a8470", "#5c9a78"]
firefly_jar = true
shooting_stars = true
shooting_star_interval = [45.0, 120.0]
owl = true
fox = true
bats = 2
raccoon = true
moths = 2
crickets = true
night_flowers = true

[rgb]
enabled = false
fps = 20
exclude = []
reverse = []
start_server = true
port = 6742
extra_servers = []
color = "#78c8ff"
snow_color = "#ffffff"
fairy = true
drop_color = "#d9f1ff"
flash_color = "#efe6ff"
leaf_colors = ["#cc241d", "#fabd2f", "#98971a", "#d65d0e", "#fe8019"]
gust_color = "#fabd2f"
petal_colors = ["#ffb7c9", "#ff8fb1", "#fff0f5", "#ffc8dd"]
shower_color = "#a8d8ff"
firefly_color = "#d8ff5a"
star_color = "#f4f0ff"
"##;

const RAIN: &str = r##"
wind = 40.0
max_pile_window = 6.0
max_pile_ground = 14.0
brush_radius = 26.0
[rgb]
color = "#8c9cff"
"##;

const LEAVES: &str = r##"
wind = 18.0
max_pile_window = 22.0
max_pile_ground = 34.0
brush_radius = 24.0
[rgb]
color = "#ff8a1f"
"##;

const SPRING: &str = r##"
wind = 14.0
max_pile_window = 16.0
max_pile_ground = 24.0
brush_radius = 24.0
[rgb]
color = "#ff9ec4"
"##;

const NIGHT: &str = r##"
wind = 6.0
max_pile_window = 0.0
max_pile_ground = 0.0
brush_radius = 26.0
[rgb]
color = "#1b1838"
"##;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeKind {
    Snow,
    Rain,
    Leaves,
    Spring,
    Night,
}

impl ModeKind {
    pub fn parse(s: &str) -> Option<ModeKind> {
        match s.trim().to_ascii_lowercase().as_str() {
            "snow" | "winter" => Some(ModeKind::Snow),
            "rain" | "storm" | "thunder" => Some(ModeKind::Rain),
            "leaves" | "autumn" | "fall" => Some(ModeKind::Leaves),
            "spring" | "sakura" | "blossom" => Some(ModeKind::Spring),
            "night" | "summer-night" | "summer_night" | "fireflies" | "firefly" => {
                Some(ModeKind::Night)
            }
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ModeKind::Snow => "snow",
            ModeKind::Rain => "rain",
            ModeKind::Leaves => "leaves",
            ModeKind::Spring => "spring",
            ModeKind::Night => "night",
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct RgbConfig {
    pub enabled: bool,
    pub fps: u32,
    pub exclude: Vec<String>,
    pub reverse: Vec<String>,
    pub start_server: bool,
    pub port: u16,
    pub extra_servers: Vec<u16>,
    pub color: String,
    pub snow_color: String,
    pub fairy: bool,
    pub drop_color: String,
    pub flash_color: String,
    pub leaf_colors: Vec<String>,
    pub gust_color: String,
    pub petal_colors: Vec<String>,
    pub shower_color: String,
    pub firefly_color: String,
    pub star_color: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    pub mode: String,
    pub density: f32,
    pub wind: f32,
    pub accumulation_rate: f32,
    pub max_pile_window: f32,
    pub max_pile_ground: f32,
    pub brush_radius: f32,
    pub fps: u32,
    pub monitors: Vec<String>,
    pub time_scale: f32,
    /// "front" (over windows) or "behind" (only on the wallpaper).
    pub placement: String,
    // snow
    pub flake_color: String,
    pub pile_color_top: String,
    pub pile_color_bottom: String,
    pub snowmen: bool,
    pub living_snowmen: bool,
    pub throw_snowballs: bool,
    pub penguin: bool,
    pub bunny: bool,
    pub robins: bool,
    pub icicles: bool,
    pub fairy_lights: bool,
    pub snow_angels: bool,
    pub footprints: bool,
    // rain
    pub drop_color: String,
    pub puddle_color_top: String,
    pub puddle_color_bottom: String,
    pub splash: f32,
    pub clouds: u32,
    pub frogs: u32,
    pub duck: bool,
    pub umbrella: bool,
    pub lightning_interval: [f32; 2],
    pub lightning_flash: f32,
    // leaves
    pub leaf_colors: Vec<String>,
    pub rake_piles: bool,
    pub hedgehog: bool,
    pub squirrel: bool,
    pub acorns: bool,
    pub mushrooms: bool,
    pub gust_interval: [f32; 2],
    pub squirrel_interval: [f32; 2],
    pub acorn_interval: [f32; 2],
    // spring
    pub petal_colors: Vec<String>,
    pub petal_hearts: bool,
    pub garden: bool,
    pub lanterns: bool,
    pub showers: bool,
    pub shower_interval: [f32; 2],
    pub butterflies: u32,
    pub bee: bool,
    pub ducklings: u32,
    pub kitten: bool,
    pub shiba: bool,
    // night
    pub firefly_color: String,
    pub grass_colors: Vec<String>,
    pub firefly_jar: bool,
    pub shooting_stars: bool,
    pub shooting_star_interval: [f32; 2],
    pub owl: bool,
    pub fox: bool,
    pub bats: u32,
    pub raccoon: bool,
    pub moths: u32,
    pub crickets: bool,
    pub night_flowers: bool,
    pub rgb: RgbConfig,
}

fn merge(base: &mut toml::Table, over: &toml::Table) {
    for (k, v) in over {
        match (base.get_mut(k), v) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            _ => {
                base.insert(k.clone(), v.clone());
            }
        }
    }
}

impl Config {
    /// Weather drawn behind windows, on the wallpaper only.
    pub fn behind(&self) -> bool {
        self.placement.trim().eq_ignore_ascii_case("behind")
    }

    pub fn mode_kind(&self) -> ModeKind {
        ModeKind::parse(&self.mode).unwrap_or(ModeKind::Snow)
    }

    /// Build a config from user TOML text (may be empty).
    pub fn from_str(user: &str) -> Result<Config> {
        let user: toml::Table = toml::from_str(user).context("parsing config")?;
        let mut t: toml::Table = toml::from_str(BASE).expect("built-in defaults");
        let mode = user
            .get("mode")
            .and_then(|v| v.as_str())
            .and_then(ModeKind::parse)
            .unwrap_or(ModeKind::Snow);
        let extra = match mode {
            ModeKind::Snow => "",
            ModeKind::Rain => RAIN,
            ModeKind::Leaves => LEAVES,
            ModeKind::Spring => SPRING,
            ModeKind::Night => NIGHT,
        };
        merge(
            &mut t,
            &toml::from_str(extra).expect("built-in mode defaults"),
        );
        merge(&mut t, &user);
        // ints written as floats and vice versa are both fine
        let fixed = normalise(toml::Value::Table(t));
        let cfg: Config = fixed.try_into().context("config values")?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Config> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Config::from_str(&text).with_context(|| format!("in {}", path.display()))
    }

    #[cfg(test)]
    pub fn defaults(mode: ModeKind) -> Config {
        Config::from_str(&format!("mode = \"{}\"", mode.name())).expect("defaults")
    }
}

/// Make the user-friendly: accept `fps = 60.0` or `wind = 12` interchangeably.
fn normalise(v: toml::Value) -> toml::Value {
    const INTS: &[&str] = &[
        "fps",
        "clouds",
        "frogs",
        "port",
        "butterflies",
        "ducklings",
        "bats",
        "moths",
        "extra_servers",
    ];
    fn walk(key: &str, v: toml::Value) -> toml::Value {
        match v {
            toml::Value::Table(t) => toml::Value::Table(
                t.into_iter()
                    .map(|(k, v)| (k.clone(), walk(&k, v)))
                    .collect(),
            ),
            toml::Value::Array(a) => {
                toml::Value::Array(a.into_iter().map(|v| walk(key, v)).collect())
            }
            toml::Value::Integer(i) if !INTS.contains(&key) => toml::Value::Float(i as f64),
            toml::Value::Float(f) if INTS.contains(&key) => toml::Value::Integer(f.round() as i64),
            other => other,
        }
    }
    walk("", v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_per_mode() {
        let s = Config::defaults(ModeKind::Snow);
        assert_eq!(s.wind, 12.0);
        let r = Config::defaults(ModeKind::Rain);
        assert_eq!(r.max_pile_window, 6.0);
        assert_eq!(r.rgb.color, "#8c9cff");
        let l = Config::defaults(ModeKind::Leaves);
        assert_eq!(l.max_pile_ground, 34.0);
        let p = Config::defaults(ModeKind::Spring);
        assert_eq!(p.max_pile_window, 16.0);
        assert_eq!(p.ducklings, 3);
        assert_eq!(p.rgb.color, "#ff9ec4");
        assert_eq!(ModeKind::parse("Sakura"), Some(ModeKind::Spring));
        assert!(!p.behind());
        let n = Config::defaults(ModeKind::Night);
        assert_eq!(n.max_pile_ground, 0.0);
        assert_eq!(n.bats, 2);
        assert_eq!(n.rgb.color, "#1b1838");
        assert_eq!(ModeKind::parse("fireflies"), Some(ModeKind::Night));
        assert!(Config::from_str("placement = \"Behind\"").unwrap().behind());
    }

    #[test]
    fn user_overrides_and_loose_numbers() {
        let c = Config::from_str(
            "mode = \"rain\"\nwind = 5\nfps = 30.0\n[rgb]\nenabled = true\nexclude = [\"Corsair\"]",
        )
        .unwrap();
        assert_eq!(c.mode_kind(), ModeKind::Rain);
        assert_eq!(c.wind, 5.0);
        assert_eq!(c.fps, 30);
        assert!(c.rgb.enabled);
        assert_eq!(c.rgb.color, "#8c9cff");
        assert_eq!(c.rgb.exclude, vec!["Corsair".to_string()]);
        assert!(c.rgb.extra_servers.is_empty());
        let c = Config::from_str("[rgb]\nextra_servers = [6743]").unwrap();
        assert_eq!(c.rgb.extra_servers, vec![6743]);
    }

    #[test]
    fn shipped_configs_parse() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = vec![root.join("examples/config.toml")];
        for e in std::fs::read_dir(root.join("themes")).unwrap() {
            files.push(e.unwrap().path().join("hyprseasons.toml"));
        }
        assert!(files.len() >= 5);
        for f in files {
            let c = Config::load(&f).unwrap_or_else(|e| panic!("{}: {e:#}", f.display()));
            assert!(ModeKind::parse(&c.mode).is_some(), "{}", f.display());
        }
        let sp = Config::load(&root.join("themes/sakura-picnic/hyprseasons.toml")).unwrap();
        assert_eq!(sp.mode_kind(), ModeKind::Spring);
        let mm = Config::load(&root.join("themes/moonlit-meadow/hyprseasons.toml")).unwrap();
        assert_eq!(mm.mode_kind(), ModeKind::Night);
    }

    #[test]
    fn unknown_keys_ignored() {
        assert!(Config::from_str("bogus = 1\n[rgb]\nnope = true").is_ok());
    }
}
