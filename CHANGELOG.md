# Changelog

## Unreleased

- An eighth season, a sunny **countryside** (`mode = "country"`), and its HyDE
  theme **Haystack Hill** (warm cream and clover green on Catppuccin Latte).
  Dandelion fluff floats over a meadow with wildflowers and picket fence, and
  gusts of hay settle on window tops. There's a calf, lambs, a hen and chicks,
  a piglet, a field mouse, ladybugs, dragonflies and swallows, plus a barn, a
  windmill, sunflowers, hay bales, a picnic, a washing line and hot air
  balloons. A red tractor clears the hay. OpenRGB gets a rippling wheat field,
  and Spotify gets its own look.
- Theme recipes can swap colours in the base theme's terminal, bar and
  launcher files with an optional `recolor` list.

- Cuter, more detailed critters in every season. They're drawn about 25%
  bigger and painted at twice the resolution then smoothed down, so edges
  are soft instead of stair-stepped. They have soft shading, fur tufts,
  feather rows, proper paws and toes, two-tone ears, whiskers and brighter
  eyes. Hit boxes, perches and petting areas grow to match.
- The bulldozer is now a red snowplow with an enclosed cab (no driver),
  a roof beacon, chrome trim and a striped blade. In the snow season it also
  wears roof snow, twinkling fairy lights and a holly wreath.

- A seventh season, a sunlit **coral reef** (`mode = "reef"`), and its HyDE
  theme **Coral Kingdom** (bright aqua on Frosted Glass). Bubbles rise from a
  reef along the bottom, gather under windows and slip round the sides; pop
  them, or draw a circle to blow a bubble ring. Sun rays slant down between
  the windows and little corals grow on window tops. There's a singing whale,
  schools of fish, jellyfish, a clownfish family, an octopus that changes
  colour, seahorses, a sea turtle, a manta ray, a coral castle, a giant clam
  and a treasure chest. OpenRGB gets rippling reef light, and Spotify gets
  its own reef look. All of it is in the settings menu too.

- A sixth season, a sunny **beach** (`mode = "beach"`), and its HyDE theme
  **Seaglass Shore** (bright sea glass on Catppuccin Latte, with frosted
  windows). A strip of sand runs along the bottom with the sea washing up it,
  and a big wave every few minutes. Sea spray glints on the breeze and gusts
  of sand drift onto window tops. There are sandcastles to decorate, a beach
  ball to fling, a sailboat and kites, crabs, a hermit crab, a seagull,
  turtle hatchlings, a sea otter and a seal pup. OpenRGB gets a rolling sea
  swell, and Spotify gets its own beach look. All of it is in the settings
  menu too.

- Fancier Spotify: each season theme now brings its own falling particles
  (snow, rain, leaves, petals, fireflies), a garland under the top bar, a
  strip of ground on the player bar with a critter strolling along it, and a
  sky in the top bar, plus a shimmering progress bar with the season's icon,
  a pulsing play button and glowing cards. Spotify's newer layout is
  supported. Run `hyprseasons spicetify` again to install it.

- A settings menu: `hyprseasons menu` (Super+Alt+H) opens a rofi menu to
  tune the running season live: how much falls, fall speed, pile-up rate and
  depth, wind, whether falling bits pass behind windows, and every critter.
  Changes apply without a restart and are kept per season in
  `~/.config/hyprseasons/tweaks.toml`. `hyprseasons set KEY VALUE`, `reset
  [KEY]` and `get` do the same from a shell.
- New keys: `fall_speed`, and `pass_behind_windows` (falling bits disappear
  behind windows while piles and critters stay in front).

- Spotify follows the seasons: `hyprseasons spicetify` installs a
  "Hyprseasons" Spicetify theme that HyDE recolours on each theme switch.
  Each recipe has a `[spicetify]` palette, and season themes get a little
  garland and glowier buttons. Other themes keep their wallbash colours.
- Cartoonier art everywhere: critters and props get bold line art (an inked
  rim inside each silhouette), flat cel shading with a shine, bigger sparkly
  eyes and stronger blush. The fox, raccoon, kitten, shiba, hedgehog,
  squirrel, bunny, robin, ducks, crickets and moths were redrawn with chibi
  proportions: big round heads, chubby bodies and stubby legs.
- `sprite-sheet` honours `HYPRSEASONS_SHEET_SCALE` (paint sprites bigger)
  and `HYPRSEASONS_SHEET_ROWS` (only some rows) for close-up previews.
- New season: **summer night** (`mode = "night"`, theme recipe **Moonlit
  Meadow**). Fireflies blink and drift (with the odd synchronised wave), gather
  round a resting cursor, and can be caught in a jar with a drawn circle.
  Shooting stars grant wishes, moonflowers and glowing mushrooms puff spores,
  and an owl, a fox cub, bats, a raccoon, luna moths and crickets live in a
  strip of grass along the bottom. Nothing piles up. OpenRGB gets blinking
  fireflies on a dim indigo base and a streak for each shooting star.
- Theme recipes: `set` keys written as a block path (`decoration:blur:size`)
  are added to the base theme when missing. Moonlit Meadow uses it for its
  frosted-glass windows.
- New season: **spring** (`mode = "spring"`, theme recipe **Sakura Picnic**).
  Sakura petals pile up softly; draw a circle to make a petal heart. A garden
  grows and blooms on window tops, paper lanterns sway, sun-showers pass now
  and then, and there are butterflies, a bumblebee, a duck family, a kitten and
  a shiba inu to play with. OpenRGB gets petals, lantern glow and shower glints.
- Removed the snow **aurora** (on screen and on OpenRGB): it was too
  distracting. The `aurora`, `aurora_interval` and `[rgb] aurora_colors` keys
  are now ignored.
- OpenRGB: `[rgb] extra_servers` drives other servers that speak the OpenRGB
  protocol too, such as OpenLinkHub's for Corsair iCUE LINK hubs (port 6743).
- **Behind windows**: `placement = "behind"` or `hyprseasons behind` draws the
  weather on the wallpaper only, under your windows (no lightning in rain).
- **Bulldozers**: `hyprseasons bulldoze` sends little dozers along the window
  tops and a big one along the bottom to push every pile away.
- Fix: flinging or closing a window dropped snow in every season; leaves and
  petals now tumble off as leaves and petals.
- Walking critters pushed past a screen or window edge can always step back in
  (a hedgehog could get stuck after rolling into the corner).
- Every sprite redrawn in a softer, rounder, cuter style (shaded shapes, glossy
  eyes, blush) — `hyprseasons sprite-sheet out.png` renders them all.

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
