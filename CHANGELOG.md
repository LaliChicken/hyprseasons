# Changelog

## 0.1.0 — 2026-11-27

First release: a Rust rewrite of a Python prototype.

- Three seasons: **snow** (piles, snowballs, living snowmen, penguin, bunny,
  robins, icicles, fairy lights, aurora, snow angels), **rain** (puddles,
  ripples, sleepy clouds, lightning, umbrella, rubber duck, frogs) and
  **leaves** (leaf piles, raking, gusts, hedgehog, squirrel, acorns, mushrooms).
- wgpu renderer: every sprite is one instanced draw; piles are GPU strips.
  Roughly 3% of one CPU core, versus 10–19% for the Python version.
- Click-through overlay; only snowballs and critters catch the mouse.
- Follows HyDE themes automatically, or runs from a plain config file.
- Optional OpenRGB effects for every season.
- `hyprseasons make-theme` builds the bundled HyDE theme recipes.
