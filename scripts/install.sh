#!/usr/bin/env bash
# Install hyprseasons for the current user.
#   ./scripts/install.sh            build + install the binary
#   ./scripts/install.sh --themes   …and build the HyDE themes from themes/*
set -euo pipefail
cd "$(dirname "$0")/.."

BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
THEMES=0
for a in "$@"; do
  case "$a" in
    --themes) THEMES=1 ;;
    -h|--help) sed -n '2,4p' "$0"; exit 0 ;;
    *) echo "unknown option: $a" >&2; exit 2 ;;
  esac
done

command -v cargo >/dev/null || { echo "cargo not found — install Rust first (https://rustup.rs)" >&2; exit 1; }

echo ":: building (release)"
cargo build --release --locked
mkdir -p "$BIN_DIR"
install -m755 target/release/hyprseasons "$BIN_DIR/hyprseasons"
echo ":: installed $BIN_DIR/hyprseasons"

HYDE_THEMES="${XDG_CONFIG_HOME:-$HOME/.config}/hyde/themes"
if [[ $THEMES == 1 ]]; then
  if [[ ! -d "$HYDE_THEMES" ]]; then
    echo ":: HyDE not found ($HYDE_THEMES) — skipping themes. Use examples/config.toml instead."
  else
    for r in themes/*/; do
      "$BIN_DIR/hyprseasons" make-theme "$r" || echo "   (skipped $r)"
    done
    if command -v hyq >/dev/null; then
      schema="${XDG_DATA_HOME:-$HOME/.local/share}/hypr/schema/hyprland-lua.json"
      for r in themes/*/; do
        name=$(sed -n 's/^name = "\(.*\)"/\1/p' "$r/recipe.toml")
        f="$HYDE_THEMES/$name/hypr.theme"
        [[ -f $f && -f $schema ]] && hyq --dump "$f" --schema "$schema" --export lua >/dev/null && echo "   ✓ $name parses"
      done
    fi
    if [[ -x "$HOME/.local/lib/hyde/wallpaper.sh" ]]; then
      echo ":: caching wallpaper thumbnails"
      for r in themes/*/; do
        name=$(sed -n 's/^name = "\(.*\)"/\1/p' "$r/recipe.toml")
        "$HOME/.local/lib/hyde/wallpaper.sh" --cache theme "$name" >/dev/null 2>&1 || true
      done
    fi
  fi
fi

cat <<MSG

Done! Start it at login and bind a toggle key:

  Hyprland (hyprland.conf):
      exec-once = hyprseasons
      layerrule = noanim, hyprseasons
      bind = SUPER ALT, S, exec, hyprseasons toggle

  Hyprland Lua config (hyprland.lua, e.g. HyDE):
      hl.on("hyprland.start", function() hl.exec_cmd("hyprseasons") end)
      hl.layer_rule({ name = "hyprseasons", match = { namespace = "hyprseasons" }, no_anim = true })
      hl.bind("SUPER + ALT + S", hl.dsp.exec_cmd("hyprseasons toggle"), { description = "toggle weather" })

Not using HyDE? Copy examples/config.toml to ~/.config/hyprseasons/config.toml.
Run it now with:  hyprseasons &
MSG
