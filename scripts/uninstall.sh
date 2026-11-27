#!/usr/bin/env bash
# Remove hyprseasons (the binary; themes you built are left alone).
set -euo pipefail
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
"$BIN_DIR/hyprseasons" quit 2>/dev/null || true
rm -f "$BIN_DIR/hyprseasons"
rm -f "${XDG_RUNTIME_DIR:-/tmp}/hyprseasons.sock" "${XDG_RUNTIME_DIR:-/tmp}/hyprseasons.lock"
echo "removed $BIN_DIR/hyprseasons"
echo "Themes built with make-theme stay in ~/.config/hyde/themes (delete them there if you like),"
echo "and remember to drop the exec-once / bind lines from your Hyprland config."
