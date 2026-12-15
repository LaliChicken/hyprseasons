# hyprseasons ❄️🌧️🍂🌸🌙🌊🪸

Cozy, interactive weather for your [Hyprland](https://hyprland.org) desktop.

Snow piles up on top of your windows and you can wipe it off with the cursor,
roll it into snowballs and build snowmen. Or switch to a cute thunderstorm with
puddles, frogs and a rubber duck, to an autumn day with a hedgehog trundling
through leaf piles, to a spring picnic under falling cherry blossoms, to a
summer night of fireflies, owls and shooting stars, to a sunny beach with
crabs, a seal pup and sandcastles, to a sunlit coral reef with a singing
whale and bubbles to pop, or to a summer meadow with lambs, a red barn and
dandelion fluff on the breeze. It can mirror the weather on your PC lights
through [OpenRGB](https://openrgb.org) too.

<!-- Record a short clip of each season and drop them here:
![snow](docs/snow.gif) ![rain](docs/rain.gif) ![leaves](docs/leaves.gif) ![spring](docs/spring.gif) ![night](docs/night.gif) ![beach](docs/beach.gif) ![reef](docs/reef.gif) ![country](docs/country.gif) -->

It runs as a small Rust daemon that draws on a click-through overlay with the
GPU, using about 3% of one CPU core.

## Seasons

### ❄️ Snow (`mode = "snow"`)
- Snowflakes fall in front of everything and settle on the top edges of your
  windows and along the bottom of the screen.
- Drag a window fast and its snow shakes off. Close a window and its snow
  tumbles down.
- **Wipe** snow off by moving the cursor through it.
- **Draw a circle** over snow to roll a snowball, and circle again to make it
  bigger. **Drag** snowballs around: dragging one through snow picks up more.
  **Flick** one to throw it: it splats on windows, knocks other snowballs over,
  and makes snowmen go "oof!".
- **Stack three snowballs** to build a snowman. Snowmen blink, wave at your
  cursor, and change outfit (top hat, beanie, earmuffs or bow) when you click
  them. Right-click a snowball or snowman to make it burst.
- A **penguin** waddles around and belly-slides when you click it. A **snow
  bunny** hops between piles and freezes if your cursor rests nearby. **Robins**
  land on snowmen's hats and icicles, and **icicles** grow under windows: hover
  to jingle them, click to snap one off.
- There are **fairy lights** along the window tops, and **snow angels**: hold
  the cursor still on a pile to press one in.

### 🌧️ Rain (`mode = "rain"`)
- Raindrops splash on window tops and collect into **puddles** with ripples.
- **Sleepy storm clouds** drift under your bar. **Lightning** strikes now and
  then with a soft flash, and the clouds look surprised.
- An **umbrella** follows your cursor, and sweeping it through a puddle splashes
  the water away.
- A **rubber duck** bobs in the puddle and two **frogs** hop between windows.
  Click either one.

### 🍂 Leaves (`mode = "leaves"`)
- Leaves flutter down into leaf-litter piles. Sweep the cursor through them to
  **rake**, and draw a circle to heap them into a big pile.
- A **hedgehog** trundles through the piles. Click it and it curls into a
  rolling ball (then sneezes). Rest your cursor near it and it comes to sniff.
  It naps in big piles.
- **Gusts** swirl everything, **acorns** drop, **mushrooms** sprout, and a
  **squirrel** drops by to steal acorns.

### 🌸 Spring (`mode = "spring"`)
- Sakura petals (and the odd whole blossom) flutter down into soft pink piles.
  Sweep the cursor through them to swirl them up, and draw a circle to gather
  them into a **petal heart** that floats up and pops.
- A little **garden** sprouts along window tops and the bottom of the screen:
  tulips, daisies and bluebells go from sprout to bud to bloom. Click a bud to
  make it bloom.
- **Paper lanterns** hang along window tops. Brush past one to set it swinging.
- Now and then a gentle **sun-shower** passes, and the flowers perk up after.
- **Butterflies** perch on flowers and windows, circle a resting cursor, and
  loop-the-loop when clicked. A fuzzy **bumblebee** visits the blooms and gets
  dizzy when clicked.
- A **mama duck** parades along the bottom with her **ducklings**. Pick a
  duckling up and drop it elsewhere and it hurries back into line.
- A **kitten** naps in the petals, pounces at a wiggling cursor or a passing
  petal, and purrs (with hearts) if you rest the cursor on it.
- A **shiba inu** trots about and sits for a resting cursor, tail wagging.
  Click it for the **zoomies**, then it flops down happily.

### 🌙 Summer night (`mode = "night"`)
Nothing piles up on this one: a thin strip of grass runs along the bottom of
the screen and the night folk live in it.
- **Fireflies** drift and blink, each on its own rhythm, and now and then a wave
  of them flashes together. They gather round a resting cursor and scatter from
  a quick one. Draw a circle through some to catch them in a **mason jar**;
  click the jar to let them go.
- **Shooting stars** streak across the top of the screen. Click one to make a
  wish.
- **Moonflowers** open and glowing **mushrooms** shine in the grass. Brush past
  them for a puff of glowing spores, and watch the grass rustle.
- An **owl** sits on a window top, blinks, and turns its head to follow your
  cursor. Click it for a "hoo!". If its window closes or gets flung, it flies
  off to another one.
- A **fox cub** pads through the grass, pounces at low fireflies and curls up to
  nap. Rest the cursor on it to pet it and it wags.
- Little **bats** flutter about and hang upside down under windows. Click one
  and it wraps itself up in its wings.
- A **raccoon** peeks out of the grass and sneaks along with a tiny lantern. It
  freezes if your cursor comes near, then scurries off.
- **Luna moths** circle a resting cursor like it's a lamp, and **crickets**
  chirp little notes that hush when you hover over them.

### 🌊 Beach (`mode = "beach"`)
A sunny day by the sea: a strip of sand runs along the bottom of the screen
with the sea washing up it, foam and all.
- **Sea spray** glints twinkle on the breeze, and now and then a **gust of
  sand** blows across. Sand slowly drifts onto window tops; wipe it off with
  the cursor, or shake the window and it pours off.
- Every couple of minutes a **big wave** rolls further up the sand, knocking
  over sandcastles and sending everyone scurrying.
- **Sandcastles** build up over a few minutes, from a mound to towers with a
  flag. Click one to decorate it with shells, a starfish or seaweed.
- A striped **beach ball**: grab it and fling it. It bounces off window tops,
  window sides and the sand. Click it to kick it up.
- A little **sailboat** glides along the sea, and **kites** flutter across the
  top of the screen. Click a kite to make it loop.
- **Crabs** scuttle sideways, run from the foam and wave their claws at the
  cursor. Click one and it snaps ("snip!"). They sometimes poke a sandcastle
  down.
- A shy **hermit crab** hides in its shell when the cursor comes near. Click it
  and it rolls away.
- A **seagull** sits on a window top, watches your cursor and rides along when
  you drag its window. Click it for a "squawk!".
- Now and then a nest in the sand wiggles and **turtle hatchlings** pop out and
  race for the sea. Hover over one and it waits for you.
- A **sea otter** floats on its back cracking a shell on its tummy, and a
  fluffy **seal pup** flops about the sand. Rest the cursor on the pup for a
  tummy rub; click it and it claps.

### 🪸 Coral reef (`mode = "reef"`)
Your desktop, at the bottom of a sunlit lagoon: pale sand, swaying corals and
sea grass along the bottom, and slanting **sun rays** that only ever show
between windows. Nothing piles up.
- **Bubbles** wobble up from the reef. Some get caught under a window, gather
  along its edge, then slip round the side. Touch one to pop it, or draw a
  circle with the cursor to blow a big bubble ring.
- Little **corals and sea stars** grow along window tops. Brush them and they
  sway; shake the window and they drop off and drift down, then grow back.
- A **whale** glides past every few minutes. Click it and it sings.
- **Schools of fish** turn together and scatter from a fast cursor.
- **Jellyfish** pulse up and drift back down, and glow when your cursor is
  near. Click one: "boing!".
- A **clownfish** family lives in an anemone. They dart inside when the cursor
  rushes past, then peek back out.
- An **octopus** sits on a window top, rides along when you drag it and swims
  off to another window now and then. Click it and it changes colour with a
  puff of ink.
- **Seahorses** hold on to the corals, and bob and blush when you hover.
- A **sea turtle** paddles through now and then. Rest the cursor on it to pet
  it. A **manta ray** glides past behind your windows.
- On the sea bed: a **coral castle** whose windows light up one by one when
  you click it, a **giant clam** with a pearl, and a **treasure chest** that
  burps bubbles and gold.

### 🌻 Summer countryside (`mode = "country"`)
A bright day on the farm: a low strip of meadow along the bottom, with
wildflowers, sunflowers and runs of white picket fence.
- **Dandelion fluff** floats by. Click a dandelion to puff it, or draw a
  circle with the cursor to set the fluff whirling.
- Gusts blow in wisps of **hay** that settle on window tops. Wipe it off with
  the cursor, or shake the window and it flies everywhere.
- A **spotted calf** grazes and swishes its tail, and moos if you click it.
  Three **lambs** in bows hop along in a line; rest the cursor on one to pet it.
- A **hen** pecks about with her **chicks**. Click her and they scatter, then
  run back. A **piglet** trots off to roll in its mud puddle.
- The animals take turns on the meadow, so it never gets crowded: two groups
  at a time on a wide screen, one on a narrow one.
- A **field mouse** scurries along window tops nibbling wheat, and ducks out of
  sight if the cursor rushes at it. **Ladybugs** climb the window edges,
  **dragonflies** come to look at a resting cursor, and **swallows** swoop from
  window to window.
- **Sunflowers** turn to face the cursor, the **windmill** spins up in a gust,
  and if you click the **barn** somebody peeks out.
- Roll or fling the **hay bales**, take bites out of the **picnic** watermelon,
  and watch the **washing line** sway, under a window if there's room.
- **Hot air balloons** and fat clouds drift by behind your windows.
- The bulldozer is a little red **tractor**.

Everything you can click or drag catches the mouse. Every other click goes
straight through to your windows. Fullscreen windows (games, videos) hide the
weather on that monitor.

## Install

You need Hyprland, a Vulkan- or GL-capable GPU, and Rust to build it.

```sh
git clone https://github.com/LaliChicken/hyprseasons
cd hyprseasons
./scripts/install.sh            # builds and installs ~/.local/bin/hyprseasons
./scripts/install.sh --themes   # …and builds the HyDE themes (see below)
```

Then start it at login and add a toggle key.

**hyprland.conf**

```ini
exec-once = hyprseasons
layerrule = noanim, hyprseasons
bind = SUPER ALT, S, exec, hyprseasons toggle
```

**hyprland.lua** (Lua config, for example HyDE)

```lua
hl.on("hyprland.start", function() hl.exec_cmd("hyprseasons") end)
hl.layer_rule({ name = "hyprseasons", match = { namespace = "hyprseasons" }, no_anim = true })
hl.bind("SUPER + ALT + S", hl.dsp.exec_cmd("hyprseasons toggle"), { description = "toggle weather" })
```

A systemd user unit is in `contrib/hyprseasons.service`, and an Arch
`contrib/PKGBUILD` is included too.

## Choosing the weather

hyprseasons picks its config in this order:

1. `--config FILE` (or `HYPRSEASONS_CONFIG=FILE`).
2. **HyDE**: if the active theme folder contains a `hyprseasons.toml`, that
   weather runs. Switching theme switches the weather, and themes without one
   are left alone.
3. `~/.config/hyprseasons/config.toml`. Start from
   [`examples/config.toml`](examples/config.toml) and set `mode` to `snow`,
   `rain`, `leaves`, `spring`, `night`, `beach`, `reef`, `country` or `off`.

### HyDE themes

`themes/` has eight ready-made theme **recipes**. Each one builds a full HyDE
theme from a base theme you already have, and gathers wallpapers from your
other installed themes:

| Theme | Base theme | Weather |
|---|---|---|
| **Winter Frost** | Eternal Arctic | snow |
| **Pitter Patter** | Catppuccin Mocha | rain |
| **Hedgehog Hollow** | Gruvbox Retro | leaves |
| **Sakura Picnic** | Material Sakura | spring |
| **Moonlit Meadow** | Rosé Pine | night (with frosted-glass windows) |
| **Seaglass Shore** | Catppuccin Latte | beach (bright, with frosted-glass windows) |
| **Coral Kingdom** | Frosted Glass | reef (bright aqua, with frosted-glass windows) |
| **Haystack Hill** | Catppuccin Latte | country (warm cream and clover green) |

```sh
hyprseasons make-theme themes/winter-frost     # or: ./scripts/install.sh --themes
```

Then pick it in HyDE's theme selector. No wallpapers ship with the project, so
add your own to the theme's `wallpapers/` folder. The recipes only pick
wallpapers of at least 3440x1440, so they stay crisp on ultrawide and 4K
screens. A recipe's `set` list changes `hypr.theme` settings; a key written
with its block, like `decoration:active_opacity`, is added if the base theme
doesn't have it. Its optional `recolor` list swaps colours in the base theme's
other files, as `["kitty.theme", "#eff1f5", "#fff9e8"]`: Haystack Hill uses it
for its cream terminal, bar and launcher. To give any other theme weather, drop a `hyprseasons.toml`
into its folder.

#### Spotify (Spicetify)

Each recipe also has a `[spicetify]` palette, so Spotify matches the season:
frosty Nord blues, rainy periwinkle, pumpkin and mustard, sakura pink,
moonlit iris and firefly gold, sea glass and coral, lagoon blue, or cream and clover. Each season also
dresses Spotify up:

| Season | Falling | Garland under the top bar | Player bar | Top bar |
|---|---|---|---|---|
| Winter Frost | snowflakes and crystals | icicles under a snow cap, dripping | a snowdrift and a waddling penguin | aurora and stars |
| Pitter Patter | rain | smiling clouds and raindrops | a rippling puddle and a hopping frog | a rainy haze |
| Hedgehog Hollow | tumbling leaves | leaf bunting that swings | a leaf pile and a hedgehog | an autumn glow |
| Sakura Picnic | sakura petals and blossoms | a blossom garland | grass, petals and a duckling | a pink haze |
| Moonlit Meadow | blinking fireflies, drifting up | twinkling fairy lights | glowing mushrooms in the grass and a fox | twinkling stars |
| Seaglass Shore | sea-spray glints and sand on the breeze | pennant bunting with a shell | sand and lapping waves, and a crab | a sunny sky with clouds and gulls |
| Coral Kingdom | bubbles, floating up | kelp with corals, shells, pearls and stars | a little reef and an octopus | slanting sun rays |
| Haystack Hill | dandelion fluff and wisps of hay | gingham bunting with sunflowers | grass, wildflowers, a picket fence and a hopping lamb | sun, clouds and hot air balloons |

The progress bar shimmers, and its handle is the season's icon. The play
button glows and pulses while music plays, the cover art floats, cards lift
and glow when you point at them, and titles get the season's colours. It's
all inline SVG and CSS, so it works offline; motion stops if your system asks
for reduced motion. The art comes from
[`contrib/spicetify/gen_css.py`](contrib/spicetify/gen_css.py).

With HyDE's Spotify support set up (spicetify-cli and its "Sleek" theme), run
once (and again after updating hyprseasons):

```sh
hyprseasons spicetify
```

This adds a "Hyprseasons" Spicetify theme (Sleek's CSS plus
[`contrib/spicetify/hyprseasons.css`](contrib/spicetify/hyprseasons.css)) and
a wallbash template, then writes each installed season theme's palette.
After that, HyDE recolours Spotify on every theme switch as usual. Your other
themes keep their normal wallbash colours. `make-theme` writes the palette
too. To go back, run `spicetify config current_theme Sleek` and `spicetify
apply`.

## Controls

| Command | What it does |
|---|---|
| `hyprseasons toggle` | weather off / on |
| `hyprseasons on`, `off` | explicitly |
| `hyprseasons clear` | clear piles, puddles and snowmen |
| `hyprseasons reload` | re-read the config |
| `hyprseasons status` | what's running |
| `hyprseasons quit` | stop the daemon |
| `hyprseasons behind [on\|off]` | draw the weather behind your windows (on the wallpaper only), or in front again |
| `hyprseasons menu` | a menu to tune the current season live (see below) |
| `hyprseasons set <KEY> <VALUE>` | change one setting of the current season live, e.g. `set density 2` |
| `hyprseasons reset [KEY]` | undo the menu's changes for the current season (or one setting) |
| `hyprseasons get` | the current season's live settings, as JSON |
| `hyprseasons bulldoze` | send red snowplows to clear every pile: little ones along the window tops, then a big one along the bottom (dressed up for winter in the snow season, and a little red tractor in the countryside; nothing to clear at night or on the reef) |

Bind them in Hyprland, for example (Lua config):

```lua
hl.bind("SUPER + ALT + H", hl.dsp.exec_cmd("hyprseasons menu"))
hl.bind("SUPER + ALT + B", hl.dsp.exec_cmd("hyprseasons bulldoze"))
```

### The settings menu

`hyprseasons menu` opens a rofi menu (dressed like HyDE's own menus when HyDE
is installed) for the season that's running:

- **Weather** on or off.
- **How much falls** (snowfall, rainfall, leaves, petals, or fireflies at
  night) and **fall speed**.
- **… vs windows**: *over* (everything in front), *behind* (falling bits pass
  behind windows while piles and critters stay on top), or *wallpaper* (the
  whole scene under your windows).
- **Pile-up rate** and the deepest a pile gets on windows and on the ground.
- **Wind**.
- **What appears**: every critter and touch of the season, on or off, or how
  many.
- Clear the piles, or undo all your changes for the season.

Changes apply straight away without clearing the piles; the critters start
afresh. They're saved per season in `~/.config/hyprseasons/tweaks.toml`, on top
of the theme's own config, so `make-theme --force` never loses them. Pressing
the key again closes the menu.

`placement = "behind"` in a config starts in that mode. Behind windows, falling
weather only shows on the wallpaper and in the gaps, piles still sit on window
tops, and the rain has no lightning.

The old signals still work: `SIGUSR1` toggles, `SIGUSR2` clears and `SIGHUP`
reloads. Snowballs and snowmen survive toggles and theme switches until you log
out.

## OpenRGB

Set `[rgb] enabled = true` in a config. hyprseasons starts `openrgb --server` if
it isn't running, saves your current lighting as the `hyprseasons-restore`
profile, and puts it back when the weather stops.

- **Snow**: flakes falling down your keyboard and LED strips, with fairy-light
  twinkles.
- **Rain**: raindrops and ripples, with a strobe on lightning.
- **Leaves**: drifting multicoloured leaves, with a rustle on gusts.
- **Spring**: drifting pink petals, lantern-glow on single LEDs and glinting
  droplets during a shower.
- **Night**: fireflies blinking on a dim indigo glow, with shooting stars
  streaking along every strip.
- **Beach**: a sea swell rolling round your lights with foam on its crests and
  golden sun glints; a big wave sweeps a crest of foam down every strip.
- **Reef**: rippling aqua light with patches of coral pink and lavender, and
  bubbles rising along the strips; when the whale sings, two slow pale swells
  roll through every light.
- **Countryside**: a wheat field rippling from green to gold, with white
  dandelion fluff twinkling over it; gusts sweep down every strip.

Use `exclude = ["Corsair"]` for devices another program controls, and
`reverse = [...]` for strips that run the wrong way.

### Corsair iCUE LINK and other OpenLinkHub devices

[OpenLinkHub](https://github.com/jurkovic-nikola/OpenLinkHub) owns the iCUE LINK
hub (fans, pump, temperatures), so OpenRGB shouldn't touch it. OpenLinkHub can
take colours over the same protocol instead, and hyprseasons can send them:

1. In `/var/lib/openlinkhub/config.json` set `"enableOpenRGBTargetServer": true`
   (port `openRGBPort`, 6743 by default), then
   `sudo systemctl restart openlinkhub`.
2. In OpenLinkHub's web UI (http://127.0.0.1:27003), toggle **OpenRGB
   Integration** for the hub.
3. In your config: `[rgb] exclude = ["Corsair"]` (so OpenRGB leaves it alone)
   and `extra_servers = [6743]`.

Each fan, the pump and the CPU block get the season's effect, while
OpenLinkHub keeps running the fan curves.

## Configuration

Every key is optional. See [`examples/config.toml`](examples/config.toml) and
the configs in `themes/*/hyprseasons.toml` for the full list with comments.
These are the ones you're most likely to tweak:

| Key | Default | Meaning |
|---|---|---|
| `mode` | `snow` | `snow`, `rain`, `leaves`, `spring`, `night`, `beach`, `reef`, `country` or `off` |
| `density` | `1.0` | how much is falling |
| `wind` | per mode | sideways drift (px/s) |
| `accumulation_rate` | `1.0` | pile and puddle growth speed |
| `max_pile_window` / `max_pile_ground` | per mode | pile heights (px) |
| `fps` | `60` | frame rate cap |
| `monitors` | `[]` | limit to these outputs |
| `placement` | `front` | `behind` keeps the weather under your windows |
| `fall_speed` | `1.0` | how fast things fall |
| `pass_behind_windows` | `false` | falling bits disappear behind windows; piles and critters stay on top |
| feature toggles | `true` | `penguin`, `frogs`, `hedgehog`, `shiba`, `owl`, `seal`, `whale`, `calf`, `barn`, `fairy_lights`, `lanterns`, … |

## Troubleshooting

- **Nothing shows up**: run `hyprseasons status`. If it says *idle*, the active
  HyDE theme has no `hyprseasons.toml` and you have no
  `~/.config/hyprseasons/config.toml`.
- **A solid overlay hides my windows**: your GPU driver doesn't offer
  transparent surfaces through Vulkan. Try `WGPU_BACKEND=gl hyprseasons`.
- **Run with logs**: `RUST_LOG=debug hyprseasons --debug` logs every click
  that reaches the overlay.

## How it works

A layer-shell overlay sits on every output, with an input region that covers
only the things you can grab. Window geometry and the cursor come from
Hyprland's IPC socket. The simulation (heightmap piles, particles, and bodies
that ride on window tops and fall when a window closes) runs at 60 Hz. Sprites
are painted once with tiny-skia into an atlas, then drawn with wgpu as
instanced quads. Piles are drawn as triangle strips straight from their
heightmaps.

```
src/
  sim/      core physics + snow, snowfolk, rain, leaves, spring, springfolk,
            night, nightfolk, beach, beachfolk, reef, reeffolk, country,
            countryfolk, dozer
  sprites/  every critter and prop, painted with tiny-skia
  render/   wgpu pipelines (sprites, piles) and the frame format
  wl.rs     Wayland: layer surfaces, pointer, frame loop
  rgb.rs    OpenRGB SDK client and effects
  gate.rs   which weather to run (HyDE theme / config)
```

## License

MIT. The bundled Noto Sans Bold font is under the SIL Open Font License
(`assets/fonts/OFL.txt`).
