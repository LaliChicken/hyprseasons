//! Decides which weather (if any) should be running right now.
//!
//! * `--config FILE`: always run that file.
//! * HyDE: if the active theme folder has a `hyprseasons.toml` (or the older
//!   `hyprsnow.toml`), run it. Theme switches are picked up live.
//! * Otherwise `~/.config/hyprseasons/config.toml`, unless its mode is "off".

use crate::config::{Config, ModeKind};
use std::path::PathBuf;

pub struct Gate {
    pub override_cfg: Option<PathBuf>,
    pub mode_override: Option<ModeKind>,
    pub hyde_state: PathBuf,
    pub hyde_themes: PathBuf,
    pub standalone: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub path: PathBuf,
    pub label: String,
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(fallback))
}

impl Gate {
    pub fn new(override_cfg: Option<PathBuf>, mode_override: Option<ModeKind>) -> Gate {
        Gate {
            override_cfg,
            mode_override,
            hyde_state: xdg("XDG_STATE_HOME", ".local/state").join("hyde"),
            hyde_themes: xdg("XDG_CONFIG_HOME", ".config")
                .join("hyde")
                .join("themes"),
            standalone: xdg("XDG_CONFIG_HOME", ".config")
                .join("hyprseasons")
                .join("config.toml"),
        }
    }

    /// Directories worth watching for changes.
    pub fn watch_dirs(&self) -> Vec<PathBuf> {
        let mut v = vec![];
        if self.hyde_state.is_dir() {
            v.push(self.hyde_state.clone());
        }
        if let Some(p) = self.standalone.parent()
            && p.is_dir()
        {
            v.push(p.to_path_buf());
        }
        v
    }

    pub fn hyde_theme(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.hyde_state.join("staterc")).ok()?;
        text.lines()
            .find_map(|l| l.strip_prefix("HYDE_THEME="))
            .map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
    }

    pub fn choose(&self) -> Option<Choice> {
        if let Some(p) = &self.override_cfg {
            return Some(Choice {
                path: p.clone(),
                label: format!("{}", p.display()),
            });
        }
        if let Some(theme) = self.hyde_theme() {
            let dir = self.hyde_themes.join(&theme);
            for name in ["hyprseasons.toml", "hyprsnow.toml"] {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(Choice {
                        path: p,
                        label: format!("HyDE theme '{theme}'"),
                    });
                }
            }
        }
        if self.standalone.is_file() {
            let off = std::fs::read_to_string(&self.standalone)
                .ok()
                .and_then(|t| toml::from_str::<toml::Table>(&t).ok())
                .and_then(|t| {
                    t.get("mode")
                        .and_then(|m| m.as_str())
                        .map(|m| m.eq_ignore_ascii_case("off"))
                })
                .unwrap_or(false);
            if !off {
                return Some(Choice {
                    path: self.standalone.clone(),
                    label: "config.toml".into(),
                });
            }
        }
        None
    }

    pub fn load(&self, c: &Choice) -> anyhow::Result<Config> {
        let mut cfg = Config::load(&c.path)?;
        if let Some(m) = self.mode_override {
            cfg = Config::from_str(&format!(
                "{}\nmode = \"{}\"",
                std::fs::read_to_string(&c.path)
                    .unwrap_or_default()
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("mode"))
                    .collect::<Vec<_>>()
                    .join("\n"),
                match m {
                    ModeKind::Snow => "snow",
                    ModeKind::Rain => "rain",
                    ModeKind::Leaves => "leaves",
                }
            ))?;
        }
        Ok(cfg)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_hyde_theme_then_standalone() {
        let tmp = std::env::temp_dir().join(format!("hyprseasons-gate-{}", std::process::id()));
        let state = tmp.join("state");
        let themes = tmp.join("themes");
        std::fs::create_dir_all(&state).unwrap();
        std::fs::create_dir_all(themes.join("Winter Frost")).unwrap();
        std::fs::write(
            themes.join("Winter Frost").join("hyprsnow.toml"),
            "mode = \"snow\"",
        )
        .unwrap();
        let g = Gate {
            override_cfg: None,
            mode_override: None,
            hyde_state: state.clone(),
            hyde_themes: themes.clone(),
            standalone: tmp.join("cfg").join("config.toml"),
        };
        std::fs::write(state.join("staterc"), "HYDE_THEME=\"Winter Frost\"\n").unwrap();
        assert!(g.choose().unwrap().label.contains("Winter Frost"));
        std::fs::write(state.join("staterc"), "HYDE_THEME=\"Other\"\n").unwrap();
        assert!(g.choose().is_none());
        std::fs::create_dir_all(tmp.join("cfg")).unwrap();
        std::fs::write(tmp.join("cfg").join("config.toml"), "mode = \"rain\"").unwrap();
        assert_eq!(g.choose().unwrap().label, "config.toml");
        std::fs::write(tmp.join("cfg").join("config.toml"), "mode = \"off\"").unwrap();
        assert!(g.choose().is_none());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
