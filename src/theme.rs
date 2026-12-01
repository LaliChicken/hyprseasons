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
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
