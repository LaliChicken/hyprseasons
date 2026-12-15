//! `hyprseasons make-theme <recipe-dir>`: build a HyDE theme from one of the
//! recipes in `themes/` using the base themes and wallpapers already installed.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Recipe {
    name: String,
    base: String,
    #[serde(default)]
    set: Vec<(String, String)>,
    /// `[file, from, to]`: a colour to swap in one of the base theme's files.
    #[serde(default)]
    recolor: Vec<(String, String, String)>,
    #[serde(default)]
    wallpapers: Vec<String>,
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let (from, to) = (e.path(), dst.join(e.file_name()));
        let ft = e.file_type()?;
        if ft.is_dir() {
            if e.file_name() != "wallpapers" {
                copy_dir(&from, &to)?;
            }
        } else if ft.is_file() {
            std::fs::copy(&from, &to)?;
        }
        // symlinks (wall.set etc.) are recreated below
    }
    Ok(())
}

/// Replace `key = value` lines (keeping indentation and any trailing comment).
/// A key written as a block path, e.g. `decoration:blur:size`, only matches
/// inside that block, and is added to it (creating the blocks) when missing.
fn set_keys(text: &str, set: &[(String, String)]) -> (String, usize) {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut n = 0;
    for (k, v) in set {
        let path: Vec<&str> = k.split(':').map(str::trim).collect();
        let (blocks, leaf) = path.split_at(path.len() - 1);
        let leaf = leaf[0];
        let mut stack: Vec<String> = vec![];
        let mut hit = false;
        for line in lines.iter_mut() {
            let t = line.trim();
            if let Some(name) = t.strip_suffix('{') {
                stack.push(name.trim().to_string());
                continue;
            }
            if t.starts_with('}') {
                stack.pop();
                continue;
            }
            if !blocks.is_empty() && stack != blocks {
                continue;
            }
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix(leaf)
                && rest.trim_start().starts_with('=')
            {
                let indent = line[..line.len() - trimmed.len()].to_string();
                *line = format!("{indent}{leaf} = {v}");
                hit = true;
                n += 1;
            }
        }
        if !hit && !blocks.is_empty() {
            insert_key(&mut lines, blocks, leaf, v);
            n += 1;
        }
    }
    (lines.join("\n") + "\n", n)
}

/// Add `leaf = value` inside the block path, opening whichever blocks are missing.
fn insert_key(lines: &mut Vec<String>, blocks: &[&str], leaf: &str, value: &str) {
    // the deepest block on the path that already exists: (lines index, depth)
    let mut found: Option<(usize, usize)> = None;
    let mut stack: Vec<String> = vec![];
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if let Some(name) = t.strip_suffix('{') {
            stack.push(name.trim().to_string());
            let d = stack.len();
            if d <= blocks.len() && stack == blocks[..d] && found.is_none_or(|(_, fd)| d > fd) {
                found = Some((i, d));
            }
        } else if t.starts_with('}') {
            stack.pop();
        }
    }
    let (at, depth) = match found {
        // just before that block's closing brace, after its other settings
        Some((i, d)) => {
            let mut level = 0usize;
            let mut close = lines.len();
            for (k, line) in lines.iter().enumerate().skip(i) {
                let t = line.trim();
                if t.ends_with('{') {
                    level += 1;
                } else if t.starts_with('}') {
                    level -= 1;
                    if level == 0 {
                        close = k;
                        break;
                    }
                }
            }
            (close, d)
        }
        None => {
            lines.push(String::new());
            (lines.len(), 0)
        }
    };
    let pad = |d: usize| "    ".repeat(d);
    let mut add = vec![];
    for (k, name) in blocks.iter().enumerate().skip(depth) {
        add.push(format!("{}{name} {{", pad(k)));
    }
    add.push(format!("{}{leaf} = {value}", pad(blocks.len())));
    for k in (depth..blocks.len()).rev() {
        add.push(format!("{}}}", pad(k)));
    }
    lines.splice(at..at, add);
}

/// Swap `#rrggbb` colours, whatever their case, in one go (so a new colour is
/// never swapped again). An alpha after the colour is kept.
fn swap_colors(text: &str, swaps: &[(&str, &str)]) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut n) = (text, 0);
    while let Some(i) = rest.find('#') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let hit = rest
            .get(..7)
            .and_then(|c| swaps.iter().find(|(from, _)| from.eq_ignore_ascii_case(c)));
        match hit {
            Some((_, to)) => {
                out.push_str(to);
                rest = &rest[7..];
                n += 1;
            }
            None => {
                out.push('#');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    (out, n)
}

/// Apply a recipe's `recolor` list to the files in a built theme.
fn recolor(out: &Path, list: &[(String, String, String)]) -> Result<usize> {
    let hex = |c: &str| {
        c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())
    };
    let mut files: Vec<&str> = vec![];
    for (file, from, to) in list {
        if !hex(from) || !hex(to) {
            bail!("recolor: {from} -> {to}: colours must look like #rrggbb");
        }
        if file.contains('/') {
            bail!("recolor: {file}: just the name of a file in the theme");
        }
        if !files.contains(&file.as_str()) {
            files.push(file);
        }
    }
    let mut n = 0;
    for file in files {
        let path = out.join(file);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("recolor: the base theme has no {file}"))?;
        let swaps: Vec<(&str, &str)> = list
            .iter()
            .filter(|l| l.0 == file)
            .map(|l| (l.1.as_str(), l.2.as_str()))
            .collect();
        let (text, k) = swap_colors(&text, &swaps);
        std::fs::write(&path, text)?;
        n += k;
    }
    Ok(n)
}

pub fn make(recipe_dir: &Path, themes: &Path, force: bool) -> Result<PathBuf> {
    let recipe: Recipe = toml::from_str(
        &std::fs::read_to_string(recipe_dir.join("recipe.toml")).context("reading recipe.toml")?,
    )
    .context("parsing recipe.toml")?;
    let base = themes.join(&recipe.base);
    if !base.is_dir() {
        bail!(
            "base theme '{}' isn't installed in {} (install it with HyDE's theme manager first)",
            recipe.base,
            themes.display()
        );
    }
    let out = themes.join(&recipe.name);
    if out.exists() && !force {
        bail!(
            "{} already exists (use --force to rebuild it)",
            out.display()
        );
    }
    copy_dir(&base, &out)?;
    let hypr = out.join("hypr.theme");
    let text = std::fs::read_to_string(&hypr).context("base theme has no hypr.theme")?;
    let (text, n) = set_keys(&text, &recipe.set);
    std::fs::write(&hypr, text)?;
    println!(
        "{}: {} from '{}', {n} setting(s) changed",
        recipe.name,
        out.display(),
        recipe.base
    );
    if !recipe.recolor.is_empty() {
        let n = recolor(&out, &recipe.recolor)?;
        println!("  {n} colour(s) swapped in its terminal, bar and launcher");
    }
    std::fs::copy(
        recipe_dir.join("hyprseasons.toml"),
        out.join("hyprseasons.toml"),
    )?;
    if crate::spicetify::write_theme_palette(recipe_dir, &out)? {
        println!("  Spotify palette written (run `hyprseasons spicetify` once to enable it)");
    }
    // gather the wallpapers this machine has
    let walls = out.join("wallpapers");
    std::fs::create_dir_all(&walls)?;
    let mut first = None;
    for w in &recipe.wallpapers {
        let src = match w.split_once('/') {
            Some((theme, file)) => themes.join(theme).join("wallpapers").join(file),
            None => recipe_dir.join(w),
        };
        if src.is_file() {
            let dst = walls.join(src.file_name().unwrap());
            std::fs::copy(&src, &dst)?;
            first.get_or_insert(dst);
        }
    }
    if first.is_none() {
        // fall back to the base theme's own wallpapers
        if let Ok(rd) = std::fs::read_dir(base.join("wallpapers")) {
            for e in rd.flatten() {
                let dst = walls.join(e.file_name());
                std::fs::copy(e.path(), &dst)?;
                first.get_or_insert(dst);
            }
        }
    }
    if let Some(f) = &first {
        for link in ["wall.set", "wall.swww.png", "wall.hyprlock.png"] {
            let l = out.join(link);
            let _ = std::fs::remove_file(&l);
            std::os::unix::fs::symlink(f, &l)?;
        }
    }
    let count = std::fs::read_dir(&walls).map(|r| r.count()).unwrap_or(0);
    println!(
        "  {count} wallpaper(s); add your own to {}",
        walls.display()
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_keys_keeping_indent() {
        let (t, n) = set_keys(
            "general {\n    col.active_border = rgba(1) # old\n    gaps_in = 5\n}\n  render_power = 5\n",
            &[
                ("col.active_border".into(), "rgba(2) 45deg".into()),
                ("render_power".into(), "4".into()),
            ],
        );
        assert_eq!(n, 2);
        assert!(t.contains("    col.active_border = rgba(2) 45deg\n"));
        assert!(t.contains("  render_power = 4\n"));
        assert!(t.contains("gaps_in = 5"));
    }

    #[test]
    fn block_paths_replace_or_insert() {
        let base = "general {\n    gaps_in = 3\n}\n\ndecoration {\n    rounding = 10\n\n    blur {\n        enabled = yes\n        size = 6\n    }\n}\n";
        let (t, n) = set_keys(
            base,
            &[
                ("decoration:blur:size".into(), "8".into()),
                ("decoration:active_opacity".into(), "0.84".into()),
                ("decoration:blur:noise".into(), "0.02".into()),
                ("animations:enabled".into(), "yes".into()),
                ("misc:sub:thing".into(), "1".into()),
            ],
        );
        assert_eq!(n, 5);
        assert!(t.contains("        size = 8\n"), "{t}");
        assert!(
            t.contains(
                "        size = 8\n        noise = 0.02\n    }\n    active_opacity = 0.84\n}"
            ),
            "{t}"
        );
        assert!(t.contains("animations {\n    enabled = yes\n}"), "{t}");
        assert!(
            t.contains("misc {\n    sub {\n        thing = 1\n    }\n}"),
            "{t}"
        );
        // `size` elsewhere is left alone, and it's idempotent
        let (t2, _) = set_keys(&t, &[("decoration:blur:size".into(), "8".into())]);
        assert_eq!(t, t2);
        assert!(t.contains("gaps_in = 3"));
    }

    #[test]
    fn recolor_swaps_only_the_listed_colours_once() {
        let text = "a #EFF1F5\nb #eff1f5ff;\nc #4C4F69\nd #123456\n# a comment #\n";
        let (t, n) = swap_colors(text, &[("#eff1f5", "#4c4f69"), ("#4c4f69", "#ffffff")]);
        assert_eq!(n, 3);
        // swapped in one go: the new #4c4f69 isn't swapped again
        assert_eq!(
            t,
            "a #4c4f69\nb #4c4f69ff;\nc #ffffff\nd #123456\n# a comment #\n"
        );
        assert_eq!(swap_colors(text, &[]), (text.to_string(), 0));
    }

    /// Every text colour in Haystack Hill can be read on its background.
    #[test]
    fn haystack_hill_text_is_readable() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes/haystack-hill");
        let text = std::fs::read_to_string(dir.join("recipe.toml")).unwrap();
        let recipe: Recipe = toml::from_str(&text).unwrap();
        let spot: toml::Table = toml::from_str(&text).unwrap();
        let lum = |c: &str| {
            let v = crate::util::rgb(c);
            let f = |x: f32| {
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(v[0]) + 0.7152 * f(v[1]) + 0.0722 * f(v[2])
        };
        let check = |what: &str, fg: &str, bg: &str| {
            let (a, b) = (lum(fg).max(lum(bg)), lum(fg).min(lum(bg)));
            let k = (a + 0.05) / (b + 0.05);
            assert!(k >= 4.5, "{what}: {fg} on {bg} is {k:.2}:1");
        };
        let to = |file: &str, from: &str| -> String {
            recipe
                .recolor
                .iter()
                .find(|l| l.0 == file && l.1 == from)
                .unwrap_or_else(|| panic!("{file} {from}"))
                .2
                .clone()
        };
        let k = |from: &str| to("kitty.theme", from);
        let cream = k("#eff1f5");
        for from in [
            "#4c4f69", "#6c6f85", "#acb0be", "#7287fd", "#1e66f5", "#d20f39", "#40a02b", "#df8e1d",
            "#ea76cb", "#179299",
        ] {
            check("terminal", &k(from), &cream);
        }
        for from in ["#dc8a78", "#8839ef", "#1e66f5", "#209fb5"] {
            check("terminal, on an accent", &cream, &k(from));
        }
        check("other tabs", &k("#4c4f69"), &k("#9ca0b0"));
        let b = |from: &str| to("waybar.theme", from);
        check("bar", &b("#4c4f69"), &b("#9ca0b0"));
        check("bar, active", &b("#dce0e8"), &b("#5c5f77"));
        check("bar, hover", &b("#dce0e8"), &b("#dc8a78"));
        let r = |from: &str| to("rofi.theme", from);
        check("launcher", &r("#4c4f69"), &r("#dce0e8"));
        check("launcher, chosen", &r("#eff1f5"), &r("#dd7878"));
        let s = |key: &str| spot["spicetify"][key].as_str().unwrap().to_string();
        for bg in ["main", "sidebar", "player", "card"] {
            check("spotify", &s("text"), &s(bg));
            check("spotify, small print", &s("subtext"), &s(bg));
        }
        check("spotify, nav", &s("nav-active-text"), &s("nav-active"));
    }

    #[test]
    fn builds_a_theme() {
        let tmp = std::env::temp_dir().join(format!("hyprseasons-theme-{}", std::process::id()));
        let themes = tmp.join("themes");
        let base = themes.join("Base");
        std::fs::create_dir_all(base.join("wallpapers")).unwrap();
        std::fs::create_dir_all(themes.join("Other").join("wallpapers")).unwrap();
        std::fs::write(
            base.join("hypr.theme"),
            "decoration {\n    render_power = 5\n}\n",
        )
        .unwrap();
        std::fs::write(base.join("kitty.theme"), "background #EFF1F5\n").unwrap();
        std::fs::write(themes.join("Other/wallpapers/snow.png"), b"png").unwrap();
        let recipe = tmp.join("recipe");
        std::fs::create_dir_all(&recipe).unwrap();
        std::fs::write(
            recipe.join("recipe.toml"),
            "name = \"New\"\nbase = \"Base\"\nset = [[\"render_power\", \"4\"]]\nwallpapers = [\"Other/snow.png\", \"Missing/x.png\"]\n",
        )
        .unwrap();
        std::fs::write(recipe.join("hyprseasons.toml"), "mode = \"snow\"\n").unwrap();
        let out = make(&recipe, &themes, false).unwrap();
        assert!(
            std::fs::read_to_string(out.join("hypr.theme"))
                .unwrap()
                .contains("render_power = 4")
        );
        assert!(out.join("wallpapers/snow.png").exists());
        assert!(out.join("wall.set").exists());
        assert!(make(&recipe, &themes, false).is_err());
        // without a `recolor` list the base's other files come over untouched
        let kitty = || std::fs::read_to_string(out.join("kitty.theme")).unwrap();
        assert_eq!(kitty(), "background #EFF1F5\n");
        let text = std::fs::read_to_string(recipe.join("recipe.toml")).unwrap();
        std::fs::write(
            recipe.join("recipe.toml"),
            format!("{text}recolor = [[\"kitty.theme\", \"#eff1f5\", \"#fff9e8\"]]\n"),
        )
        .unwrap();
        make(&recipe, &themes, true).unwrap();
        assert_eq!(kitty(), "background #fff9e8\n");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
