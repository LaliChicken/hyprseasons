//! `hyprseasons menu` (Super+Alt+H): a rofi menu for tuning the current
//! season live. Every change goes to the daemon as `set KEY VALUE`, which
//! saves it in `~/.config/hyprseasons/tweaks.toml` under the season's name and
//! applies it without a restart.

use crate::config::ModeKind;
use crate::control;
use anyhow::{Context, Result, anyhow};
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Clone, Copy)]
enum Ty {
    Toggle,
    /// Whole numbers (critter counts).
    Count(&'static [f64]),
    /// Multipliers, shown as "1.5×".
    Times(&'static [f64]),
    /// Pixels, shown as "24 px".
    Px(&'static [f64]),
    /// Plain numbers.
    Num(&'static [f64]),
}

#[derive(Clone, Copy)]
struct Setting {
    key: &'static str,
    label: &'static str,
    ty: Ty,
}

const fn s(key: &'static str, label: &'static str, ty: Ty) -> Setting {
    Setting { key, label, ty }
}

const AMOUNT: &[f64] = &[0.1, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0];
const SPEED: &[f64] = &[0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];
const ACCUM: &[f64] = &[0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
const PILE: &[f64] = &[0.0, 6.0, 12.0, 18.0, 24.0, 32.0, 48.0, 64.0];
const WIND: &[f64] = &[0.0, 6.0, 12.0, 25.0, 40.0, 60.0, 90.0];
const FEW: &[f64] = &[0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0];
const SPLASH: &[f64] = &[0.0, 0.5, 1.0, 1.5, 2.0];
const FLASH: &[f64] = &[0.0, 0.15, 0.3, 0.5, 0.8];

/// What falls in each season: (icon, menu label).
fn falling(m: ModeKind) -> (&'static str, &'static str) {
    match m {
        ModeKind::Snow => ("❄", "Snowfall"),
        ModeKind::Rain => ("☂", "Rainfall"),
        ModeKind::Leaves => ("🍂", "Falling leaves"),
        ModeKind::Spring => ("🌸", "Falling petals"),
        ModeKind::Night => ("✦", "Fireflies"),
        ModeKind::Beach => ("🌊", "Sea spray & sand"),
        ModeKind::Reef => ("🫧", "Bubbles"),
        ModeKind::Country => ("🌾", "Dandelion fluff & hay"),
    }
}

/// The season's critters and touches, as they appear in the menu.
fn elements(m: ModeKind) -> Vec<Setting> {
    use Ty::*;
    match m {
        ModeKind::Snow => vec![
            s("penguin", "🐧 Penguin", Toggle),
            s("bunny", "🐰 Bunny", Toggle),
            s("robins", "🐦 Robins", Toggle),
            s("snowmen", "⛄ Snowmen (roll the cursor on snow)", Toggle),
            s("living_snowmen", "☺ Snowmen come alive", Toggle),
            s("throw_snowballs", "❄ Snowball fights", Toggle),
            s("snow_angels", "👼 Snow angels", Toggle),
            s("footprints", "🐾 Footprints", Toggle),
            s("icicles", "🧊 Icicles", Toggle),
            s("fairy_lights", "💡 Fairy lights", Toggle),
        ],
        ModeKind::Rain => vec![
            s("frogs", "🐸 Frogs", Count(FEW)),
            s("duck", "🦆 Duck", Toggle),
            s("umbrella", "☂ Umbrella cursor", Toggle),
            s("clouds", "☁ Clouds", Count(FEW)),
            s("splash", "💧 Splashes", Times(SPLASH)),
            s("lightning_flash", "⚡ Lightning flash", Num(FLASH)),
        ],
        ModeKind::Leaves => vec![
            s("hedgehog", "🦔 Hedgehog", Toggle),
            s("squirrel", "🐿 Squirrel", Toggle),
            s("acorns", "🌰 Acorns", Toggle),
            s("mushrooms", "🍄 Mushrooms", Toggle),
            s("rake_piles", "🧹 Rake leaf piles", Toggle),
        ],
        ModeKind::Spring => vec![
            s("kitten", "🐱 Kitten", Toggle),
            s("shiba", "🐕 Shiba", Toggle),
            s("ducklings", "🐥 Ducklings", Count(FEW)),
            s("butterflies", "🦋 Butterflies", Count(FEW)),
            s("bee", "🐝 Bee", Toggle),
            s("garden", "🌷 Garden", Toggle),
            s("lanterns", "🏮 Lanterns", Toggle),
            s("showers", "🌦 Sun showers", Toggle),
            s("petal_hearts", "💗 Petal hearts", Toggle),
        ],
        ModeKind::Night => vec![
            s("owl", "🦉 Owl", Toggle),
            s("fox", "🦊 Fox cub", Toggle),
            s("raccoon", "🦝 Raccoon", Toggle),
            s("bats", "🦇 Bats", Count(FEW)),
            s("moths", "🦋 Moths", Count(FEW)),
            s("crickets", "🦗 Crickets", Toggle),
            s("night_flowers", "🌼 Moonflowers", Toggle),
            s("firefly_jar", "🫙 Firefly jars", Toggle),
            s("shooting_stars", "🌠 Shooting stars", Toggle),
        ],
        ModeKind::Beach => vec![
            s("crabs", "🦀 Crabs", Count(FEW)),
            s("hermit_crab", "🐚 Hermit crab", Toggle),
            s("seagull", "🐦 Seagull", Toggle),
            s("turtles", "🐢 Turtle hatchlings", Toggle),
            s("otter", "🦦 Sea otter", Toggle),
            s("seal", "🦭 Seal pup", Toggle),
            s("beach_ball", "🏐 Beach ball", Toggle),
            s("sandcastles", "🏰 Sandcastles", Toggle),
            s("sailboat", "⛵ Sailboat", Toggle),
            s("kites", "🪁 Kites", Toggle),
        ],
        ModeKind::Reef => vec![
            s("whale", "🐋 Whale", Toggle),
            s("jellyfish", "🪼 Jellyfish", Count(FEW)),
            s("fish_schools", "🐟 Schools of fish", Count(FEW)),
            s("clownfish", "🐠 Clownfish & anemone", Toggle),
            s("octopus", "🐙 Octopus", Toggle),
            s("seahorses", "🐴 Seahorses", Count(FEW)),
            s("sea_turtle", "🐢 Sea turtle", Toggle),
            s("manta", "🌀 Manta ray", Toggle),
            s("window_coral", "🪸 Coral on windows", Toggle),
            s("coral_castle", "🏰 Coral castle", Toggle),
            s("clam", "🦪 Giant clam", Toggle),
            s("treasure", "💰 Treasure chest", Toggle),
            s("sun_rays", "☀ Sun rays", Toggle),
        ],
        ModeKind::Country => vec![
            s("calf", "🐮 Calf", Toggle),
            s("lambs", "🐑 Lambs", Count(FEW)),
            s("hen", "🐔 Hen", Toggle),
            s("chicks", "🐥 Chicks", Count(FEW)),
            s("piglet", "🐷 Piglet", Toggle),
            s("mouse", "🐭 Field mouse", Toggle),
            s("ladybugs", "🐞 Ladybugs", Count(FEW)),
            s("dragonflies", "💠 Dragonflies", Count(FEW)),
            s("swallows", "🐦 Swallows", Count(FEW)),
            s("dandelions", "🌼 Dandelions", Toggle),
            s("sunflowers", "🌻 Sunflowers", Toggle),
            s("windmill", "🌬 Windmill", Toggle),
            s("barn", "🏠 Red barn", Toggle),
            s("hay_bales", "🟡 Hay bales", Toggle),
            s("balloons", "🎈 Hot air balloons", Toggle),
            s("summer_clouds", "☁ Summer clouds", Toggle),
            s("picnic", "🍉 Picnic", Toggle),
            s("washing_line", "👕 Washing line", Toggle),
        ],
    }
}

/// Where the weather sits relative to windows.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Layer {
    /// Everything drawn over windows.
    Over,
    /// Falling bits pass behind windows; piles and critters stay on top.
    Through,
    /// The whole overlay sits under windows, on the wallpaper.
    Wallpaper,
}

impl Layer {
    const ALL: [Layer; 3] = [Layer::Over, Layer::Through, Layer::Wallpaper];

    fn of(cfg: &Value) -> Layer {
        if cfg["placement"]
            .as_str()
            .is_some_and(|p| p.eq_ignore_ascii_case("behind"))
        {
            Layer::Wallpaper
        } else if cfg["pass_behind_windows"].as_bool() == Some(true) {
            Layer::Through
        } else {
            Layer::Over
        }
    }

    fn short(self) -> &'static str {
        match self {
            Layer::Over => "over",
            Layer::Through => "behind",
            Layer::Wallpaper => "wallpaper",
        }
    }

    fn long(self) -> &'static str {
        match self {
            Layer::Over => "Over windows: everything in front",
            Layer::Through => "Behind windows: falls behind them, piles & critters stay on top",
            Layer::Wallpaper => "Wallpaper only: the whole scene under windows",
        }
    }

    fn settings(self) -> [(&'static str, &'static str); 2] {
        match self {
            Layer::Over => [("placement", "\"front\""), ("pass_behind_windows", "false")],
            Layer::Through => [("placement", "\"front\""), ("pass_behind_windows", "true")],
            Layer::Wallpaper => [
                ("placement", "\"behind\""),
                ("pass_behind_windows", "false"),
            ],
        }
    }
}

enum Row {
    Header(&'static str),
    Power,
    Set(Setting),
    Layer,
    Clear,
    Reset,
}

fn rows(m: ModeKind, tweaked: bool) -> Vec<Row> {
    use Ty::*;
    let piles = !matches!(m, ModeKind::Night | ModeKind::Reef);
    let amount_label: &'static str = match m {
        ModeKind::Snow => "❄ Snowfall",
        ModeKind::Rain => "☂ Rainfall",
        ModeKind::Leaves => "🍂 Falling leaves",
        ModeKind::Spring => "🌸 Falling petals",
        ModeKind::Night => "✦ Fireflies",
        ModeKind::Beach => "🌊 Sea spray & sand",
        ModeKind::Reef => "🫧 Bubbles",
        ModeKind::Country => "🌾 Dandelion fluff & hay",
    };
    let mut v = vec![
        Row::Power,
        Row::Set(s("density", amount_label, Times(AMOUNT))),
    ];
    // only the window tops collect anything in these two
    let windows_only = matches!(m, ModeKind::Beach | ModeKind::Country);
    if windows_only {
        v.push(Row::Set(s("fall_speed", "⇢ Breeze speed", Times(SPEED))));
    } else if m == ModeKind::Reef {
        v.push(Row::Set(s("fall_speed", "⇡ Bubble speed", Times(SPEED))));
    } else if piles {
        v.push(Row::Set(s("fall_speed", "⇣ Fall speed", Times(SPEED))));
    }
    v.push(Row::Layer);
    if piles {
        v.push(Row::Header(match m {
            ModeKind::Beach => "sand on windows",
            ModeKind::Country => "hay on windows",
            _ => "on windows & the ground",
        }));
        v.push(Row::Set(s(
            "accumulation_rate",
            "⛰ Pile-up rate",
            Times(ACCUM),
        )));
        v.push(Row::Set(s(
            "max_pile_window",
            "▔ Deepest on windows",
            Px(PILE),
        )));
        if !windows_only {
            v.push(Row::Set(s(
                "max_pile_ground",
                "▁ Deepest on the ground",
                Px(PILE),
            )));
        }
    }
    v.push(Row::Set(s("wind", "🍃 Wind", Num(WIND))));
    v.push(Row::Header("what appears"));
    v.extend(elements(m).into_iter().map(Row::Set));
    v.push(Row::Header(""));
    if piles {
        v.push(Row::Clear);
    }
    if tweaked {
        v.push(Row::Reset);
    }
    v
}

fn num(x: f64) -> String {
    let s = format!("{x:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn show(ty: Ty, v: &Value) -> String {
    match ty {
        Ty::Toggle => if v.as_bool() == Some(true) {
            "on"
        } else {
            "off"
        }
        .into(),
        Ty::Count(_) => num(v.as_f64().unwrap_or(0.0).round()),
        Ty::Times(_) => format!("{}×", num(v.as_f64().unwrap_or(0.0))),
        Ty::Px(_) => format!("{} px", num(v.as_f64().unwrap_or(0.0))),
        Ty::Num(_) => num(v.as_f64().unwrap_or(0.0)),
    }
}

const VALW: usize = 9;

fn line(value: &str, label: &str, tweaked: bool) -> String {
    format!(
        "{value:>VALW$}   {label}{}",
        if tweaked { "  ✎" } else { "" }
    )
}

fn render(r: &Row, cfg: &Value, on: bool, tweaked: &[String], m: ModeKind) -> String {
    let tw = |k: &str| tweaked.iter().any(|t| t == k);
    match r {
        Row::Header("") => String::new(),
        Row::Header(h) => format!("{:>VALW$}   ── {h} ──", ""),
        Row::Power => line(if on { "on" } else { "off" }, "🌦 Weather", false),
        Row::Set(st) => line(&show(st.ty, &cfg[st.key]), st.label, tw(st.key)),
        Row::Layer => line(
            Layer::of(cfg).short(),
            &format!("🪟 {} vs windows", falling(m).1),
            tw("placement") || tw("pass_behind_windows"),
        ),
        Row::Clear => line("", "🧹 Clear the piles now", false),
        Row::Reset => line("", "↺ Undo all my changes for this season", false),
    }
}

/// rofi, dressed like HyDE's own menus when HyDE is about.
struct Rofi {
    bin: String,
    theme: Vec<String>,
}

impl Rofi {
    fn new() -> Rofi {
        let bin = std::env::var("HYPRSEASONS_ROFI").unwrap_or_else(|_| "rofi".into());
        let mut theme = vec![];
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        let hyde_theme = home
            .as_ref()
            .map(|h| h.join(".local/share/rofi/themes/clipboard.rasi"))
            .is_some_and(|p| p.exists());
        if hyde_theme {
            theme.extend(["-theme".into(), "clipboard".into()]);
        }
        let opt = |k: &str| -> Option<i64> {
            let out = Command::new("hyprctl")
                .args(["-j", "getoption", k])
                .stderr(Stdio::null())
                .output()
                .ok()?;
            serde_json::from_slice::<Value>(&out.stdout).ok()?["int"].as_i64()
        };
        let round = opt("decoration:rounding").unwrap_or(8);
        let border = opt("general:border_size").unwrap_or(2);
        let elem = if round == 0 { 5 } else { round };
        theme.push("-theme-str".into());
        theme.push(format!(
            "window {{ width: 34em; height: 44em; border: {border}px; border-radius: {}px; }} \
             listview {{ lines: 16; }} element {{ border-radius: {elem}px; }} \
             wallbox {{ border-radius: {elem}px; }} \
             * {{ font: \"JetBrainsMono Nerd Font 11\"; }}",
            round * 3 / 2
        ));
        Rofi { bin, theme }
    }

    /// Show `lines`; the chosen index, or None on Escape.
    fn pick(&self, title: &str, lines: &[String], selected: usize) -> Result<Option<usize>> {
        let out = self.run(
            title,
            &lines.join("\n"),
            &[
                "-format",
                "i",
                "-no-custom",
                "-selected-row",
                &selected.to_string(),
            ],
        )?;
        Ok(out.and_then(|s| s.trim().parse().ok()))
    }

    /// Ask for a typed value.
    fn ask(&self, title: &str) -> Result<Option<String>> {
        Ok(self
            .run(title, "", &["-format", "s"])?
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()))
    }

    fn run(&self, title: &str, input: &str, extra: &[&str]) -> Result<Option<String>> {
        let placeholder = title.replace('"', "'");
        let mut child = Command::new(&self.bin)
            .args(["-dmenu", "-i", "-p", "hyprseasons"])
            .args(&self.theme)
            .args([
                "-theme-str",
                &format!("entry {{ placeholder: \"{placeholder}\"; }}"),
            ])
            .args(extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| format!("running {} (is rofi installed?)", self.bin))?;
        child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("no stdin for rofi"))?
            .write_all(input.as_bytes())?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Ok(None); // Escape
        }
        Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()))
    }

    fn error(&self, msg: &str) {
        let _ = Command::new(&self.bin).args(["-e", msg]).status();
    }
}

fn send(cmd: &str) -> Result<String> {
    let r = control::send(cmd)?;
    match r.strip_prefix("error: ") {
        Some(e) => Err(anyhow!("{e}")),
        None => Ok(r),
    }
}

fn theme_name(label: &str) -> String {
    label
        .strip_prefix("HyDE theme '")
        .and_then(|l| l.strip_suffix('\''))
        .unwrap_or(label)
        .to_string()
}

/// A submenu of preset values (plus "type a value…"); the chosen value as TOML.
fn choose_value(rofi: &Rofi, st: &Setting, cur: &Value) -> Result<Option<String>> {
    let (presets, unit): (&[f64], fn(f64) -> String) = match st.ty {
        Ty::Toggle => {
            return Ok(Some((cur.as_bool() != Some(true)).to_string()));
        }
        Ty::Count(p) => (p, |x| num(x)),
        Ty::Times(p) => (p, |x| format!("{}×", num(x))),
        Ty::Px(p) => (p, |x| format!("{} px", num(x))),
        Ty::Num(p) => (p, num),
    };
    let now = cur.as_f64().unwrap_or(0.0);
    let mut lines: Vec<String> = presets
        .iter()
        .map(|&p| {
            let mark = if (p - now).abs() < 1e-6 {
                "   ← now"
            } else {
                ""
            };
            format!("{:>VALW$}{mark}", unit(p))
        })
        .collect();
    lines.push(format!("{:>VALW$}", "type…"));
    let sel = presets
        .iter()
        .position(|&p| (p - now).abs() < 1e-6)
        .unwrap_or(0);
    let title = format!("{}: now {}", st.label, show(st.ty, cur));
    let Some(i) = rofi.pick(&title, &lines, sel)? else {
        return Ok(None);
    };
    if let Some(&p) = presets.get(i) {
        return Ok(Some(match st.ty {
            Ty::Count(_) => format!("{}", p.round() as i64),
            _ => num(p),
        }));
    }
    let Some(typed) = rofi.ask(&format!("{}: type a number", st.label))? else {
        return Ok(None);
    };
    let typed = typed.trim_end_matches(['×', 'x', 'p', ' ']).trim();
    match typed.parse::<f64>() {
        Ok(v) if v >= 0.0 && v.is_finite() => Ok(Some(match st.ty {
            Ty::Count(_) => format!("{}", v.round().min(50.0) as i64),
            _ => num(v),
        })),
        _ => Err(anyhow!("'{typed}' isn't a number")),
    }
}

pub fn run() -> Result<()> {
    // pressing the key again closes the menu, like HyDE's own menus
    let pidfile = control::runtime_dir().join("hyprseasons-menu.pid");
    if let Some(pid) = std::fs::read_to_string(&pidfile)
        .ok()
        .and_then(|p| p.trim().parse::<u32>().ok())
        .filter(|&p| p != std::process::id())
        .filter(|p| {
            std::fs::read(format!("/proc/{p}/cmdline"))
                .is_ok_and(|c| String::from_utf8_lossy(&c).contains("hyprseasons\0menu"))
        })
    {
        let _ = Command::new("kill").arg(pid.to_string()).status();
        let _ = Command::new("pkill")
            .args(["-u", &whoami(), "-x", "rofi"])
            .status();
        let _ = std::fs::remove_file(&pidfile);
        return Ok(());
    }
    // close any other rofi menu that's open
    let _ = Command::new("pkill")
        .args(["-u", &whoami(), "-x", "rofi"])
        .status();
    let _ = std::fs::write(&pidfile, std::process::id().to_string());
    let res = menu_loop();
    let _ = std::fs::remove_file(&pidfile);
    res
}

fn menu_loop() -> Result<()> {
    let rofi = Rofi::new();
    let mut sel = 1;
    loop {
        let state: Value = match control::send("get") {
            Ok(s) => serde_json::from_str(&s).context("reading the daemon's settings")?,
            Err(e) => {
                rofi.error(&format!("{e}. Start it with: hyprseasons &"));
                return Err(e);
            }
        };
        if state["idle"].as_bool() == Some(true) {
            rofi.error(
                "No weather for this theme.\nPick a season theme (Winter Frost, Pitter Patter, \
                 Hedgehog Hollow, Sakura Picnic, Moonlit Meadow) to tune it.",
            );
            return Ok(());
        }
        let cfg = &state["cfg"];
        let m = cfg["mode"]
            .as_str()
            .and_then(ModeKind::parse)
            .unwrap_or(ModeKind::Snow);
        let on = state["on"].as_bool() == Some(true);
        let tweaked: Vec<String> = state["tweaked"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let rows = rows(m, !tweaked.is_empty());
        let lines: Vec<String> = rows
            .iter()
            .map(|r| render(r, cfg, on, &tweaked, m))
            .collect();
        let title = format!(
            "{} {} · type to filter, Esc to close",
            falling(m).0,
            theme_name(state["label"].as_str().unwrap_or(""))
        );
        let Some(i) = rofi.pick(&title, &lines, sel.min(lines.len() - 1))? else {
            return Ok(());
        };
        sel = i;
        let res: Result<()> = match rows.get(i) {
            None | Some(Row::Header(_)) => Ok(()),
            Some(Row::Power) => send(if on { "off" } else { "on" }).map(drop),
            Some(Row::Clear) => send("clear").map(drop),
            Some(Row::Reset) => send("reset").map(drop),
            Some(Row::Layer) => {
                let now = Layer::of(cfg);
                let lines: Vec<String> = Layer::ALL
                    .iter()
                    .map(|l| {
                        format!(
                            "{:>VALW$}   {}{}",
                            l.short(),
                            l.long(),
                            if *l == now { "   ← now" } else { "" }
                        )
                    })
                    .collect();
                let cur = Layer::ALL.iter().position(|l| *l == now).unwrap_or(0);
                match rofi.pick(&format!("🪟 {} vs windows", falling(m).1), &lines, cur)? {
                    Some(j) if j < Layer::ALL.len() && Layer::ALL[j] != now => Layer::ALL[j]
                        .settings()
                        .iter()
                        .try_for_each(|(k, v)| send(&format!("set {k} {v}")).map(drop)),
                    _ => Ok(()),
                }
            }
            Some(Row::Set(st)) => match choose_value(&rofi, st, &cfg[st.key]) {
                Ok(Some(v)) => send(&format!("set {} {v}", st.key)).map(drop),
                Ok(None) => Ok(()),
                Err(e) => Err(e),
            },
        };
        if let Err(e) = res {
            rofi.error(&format!("{e:#}"));
        }
    }
}

fn whoami() -> String {
    std::env::var("USER").unwrap_or_else(|_| "root".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_key_is_a_real_setting_of_the_right_type() {
        for m in ModeKind::ALL {
            let cfg = serde_json::to_value(crate::config::Config::defaults(m)).unwrap();
            for r in rows(m, true) {
                if let Row::Set(st) = r {
                    assert!(crate::config::tweakable(st.key), "{}", st.key);
                    let v = &cfg[st.key];
                    match st.ty {
                        Ty::Toggle => assert!(v.is_boolean(), "{}", st.key),
                        _ => assert!(v.is_number(), "{}", st.key),
                    }
                }
            }
            for l in Layer::ALL {
                for (k, _) in l.settings() {
                    assert!(crate::config::tweakable(k));
                }
            }
        }
    }

    #[test]
    fn layers_read_back() {
        let v = |p: &str, b: bool| serde_json::json!({"placement": p, "pass_behind_windows": b});
        assert_eq!(Layer::of(&v("front", false)), Layer::Over);
        assert_eq!(Layer::of(&v("front", true)), Layer::Through);
        assert_eq!(Layer::of(&v("Behind", true)), Layer::Wallpaper);
    }

    #[test]
    fn values_look_tidy() {
        assert_eq!(show(Ty::Times(AMOUNT), &serde_json::json!(1.0)), "1×");
        assert_eq!(show(Ty::Times(AMOUNT), &serde_json::json!(0.25)), "0.25×");
        assert_eq!(show(Ty::Px(PILE), &serde_json::json!(24.0)), "24 px");
        assert_eq!(show(Ty::Count(FEW), &serde_json::json!(3)), "3");
        assert_eq!(show(Ty::Toggle, &serde_json::json!(false)), "off");
        assert_eq!(theme_name("HyDE theme 'Winter Frost'"), "Winter Frost");
    }
}
