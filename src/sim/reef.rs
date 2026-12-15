//! Coral kingdom: the desktop as a sunlit lagoon. Bubbles wobble up from a
//! reef along the bottom of the screen; some get caught under windows and slip
//! round the side. Sun rays slant down between the windows, little corals grow
//! along window tops, and there's a coral castle, a giant clam and a treasure
//! chest to poke. The creatures live in `reeffolk.rs`.

use super::core::{Body, BodyId, CircleDetector, World};
use super::kinds::{Chest, Clam, Kind, Palace, Swimmer, WinCoral};
use super::springfolk::add_flyer;
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{Sprites, night as nt, reef as rs, spring as sp};
use crate::util::{Rng, rgb};
use std::f32::consts::{PI, TAU};

/// How far the sea bed sits above the bottom edge.
pub const FLOOR: f32 = 13.0;
/// Bubbles per 3440x1440 screen at density 1.
const BUBBLES: f32 = 80.0;
const BUBBLE_SPEED: f32 = 58.0;
const BUBBLES_MAX: usize = 900;
/// A bubble stuck under a very wide window gives up after this long.
const STUCK_MAX: f64 = 26.0;
/// The sun stands up and to the right: rays lean this far left per px down.
const SLANT: f32 = -0.42;
const RAY_ROW: f32 = 10.0;
const GROW_SECS: f32 = 45.0;
/// How long the whale sings when clicked.
pub const SONG: f64 = 4.0;
const CURSOR_RUSH: f32 = 900.0;
const PALACE_EXT: [f32; 4] = [-42.0, -78.0, 84.0, 78.0];
const CLAM_EXT: [f32; 4] = [-22.0, -30.0, 44.0, 30.0];
const CHEST_EXT: [f32; 4] = [-18.0, -28.0, 36.0, 28.0];
const CORAL_EXT: [f32; 4] = [-10.0, -23.0, 20.0, 23.0];

pub(crate) struct Stuck {
    pub addr: String,
    dx: f32,
    row: f32,
    dir: f32,
    since: f64,
    go_at: f64,
}

pub(crate) struct Bubble {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    speed: f32,
    phase: f32,
    /// Drifts over windows instead of getting caught under them.
    front: bool,
    push: (f32, f32),
    safe_until: f64,
    pub stuck: Option<Stuck>,
}

struct Ray {
    x: f32,
    w: f32,
    len: f32,
    phase: f32,
}

/// Something rooted in the sea bed that bends when the cursor brushes past.
pub(crate) struct Plant {
    pub x: f32,
    kind: usize,
    color: usize,
    seed: u32,
    scale: f32,
    phase: f32,
    bend: f32,
    bend_v: f32,
}

/// A window coral that has been shaken off, sinking.
struct Fallen {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    rot: f32,
    spin: f32,
    kind: usize,
    color: usize,
    stage: usize,
    born: f64,
}

/// Hearts, music notes and gold sparkles that float up and fade.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Bit {
    Heart,
    Note,
    Gold,
}

pub(crate) struct Floaty {
    pub what: Bit,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f64,
    life: f32,
}

pub(crate) struct Ink {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    born: f64,
}

pub(crate) struct Manta {
    pub x: f32,
    pub y: f32,
    pub dir: f32,
    pub phase: f32,
}

pub(crate) struct Fish {
    pub ox: f32,
    pub oy: f32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub phase: f32,
}

pub(crate) struct School {
    pub x: f32,
    pub y: f32,
    pub base_y: f32,
    pub dir: f32,
    pub speed: f32,
    pub phase: f32,
    pub scheme: usize,
    pub scared_until: f64,
    pub fish: Vec<Fish>,
}

pub(crate) struct Clown {
    pub size: f32,
    pub phase: f32,
    /// 0 out and about .. 1 tucked into the anemone.
    pub hide: f32,
}

pub(crate) struct Horse {
    pub x: f32,
    pub phase: f32,
    pub scheme: usize,
    pub facing: f32,
    pub joy: f32,
}

pub struct ReefSim {
    pub(crate) bubbles: Vec<Bubble>,
    emit_acc: f32,
    pops: Vec<(f32, f32, f32, f64)>,
    rays: Vec<Ray>,
    pub(crate) corals: Vec<Plant>,
    grass: Vec<Plant>,
    fallen: Vec<Fallen>,
    pub(crate) bits: Vec<Floaty>,
    pub(crate) inks: Vec<Ink>,
    next_coral: f64,
    pub(crate) manta: Option<Manta>,
    pub(crate) next_manta: f64,
    pub(crate) next_turtle: f64,
    pub(crate) schools: Vec<School>,
    /// Where the clownfish live.
    pub(crate) anemone: Option<f32>,
    pub(crate) clowns: Vec<Clown>,
    pub(crate) shy_until: f64,
    pub(crate) horses: Vec<Horse>,
    spawned: bool,
    /// The latest `now` seen by `step`.
    pub(crate) clock: f64,
    /// Screen y of the sea bed.
    pub(crate) floor_y: f32,
}

/// Distance from a point to the segment a-b.
fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let k = if l2 < 1e-6 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    };
    ((p.0 - a.0 - dx * k).powi(2) + (p.1 - a.1 - dy * k).powi(2)).sqrt()
}

/// A free stretch of sea bed, `half` px either side of the returned x.
fn spot(r: &mut Rng, taken: &mut Vec<(f32, f32)>, width: f32, half: f32) -> Option<f32> {
    let edge = half + 10.0;
    for _ in 0..40 {
        let x = r.range(edge, (width - edge).max(edge + 1.0));
        if taken.iter().all(|t| (t.0 - x).abs() > t.1 + half + 6.0) {
            taken.push((x, half));
            return Some(x);
        }
    }
    None
}

impl ReefSim {
    pub fn new(w: &mut World, cfg: &Config) -> ReefSim {
        w.floor = FLOOR;
        let floor_y = w.h - FLOOR + 3.0;
        let mut taken = vec![];
        let width = w.w;
        // the kingdom's landmarks first, then corals in between
        if cfg.coral_castle
            && let Some(x) = spot(&mut w.rng, &mut taken, width, 48.0)
        {
            let p = Palace {
                home: x,
                lit_at: -1e9,
            };
            add_flyer(w, x, floor_y, Kind::Palace(p), PALACE_EXT);
        }
        let anemone = if cfg.clownfish {
            spot(&mut w.rng, &mut taken, width, 46.0)
        } else {
            None
        };
        if cfg.clam
            && let Some(x) = spot(&mut w.rng, &mut taken, width, 24.0)
        {
            let c = Clam {
                home: x,
                open: 0.0,
                open_until: 0.0,
                next_peek: 0.0,
            };
            add_flyer(w, x, floor_y, Kind::Clam(c), CLAM_EXT);
        }
        if cfg.treasure
            && let Some(x) = spot(&mut w.rng, &mut taken, width, 22.0)
        {
            let c = Chest {
                home: x,
                open_until: 0.0,
                next_burp: 0.0,
            };
            add_flyer(w, x, floor_y, Kind::Chest(c), CHEST_EXT);
        }
        let r = &mut w.rng;
        let colors = cfg.coral_colors.len().max(1);
        let plant = |r: &mut Rng, x: f32, kinds: usize| Plant {
            x,
            kind: r.below(kinds),
            color: r.below(colors),
            seed: r.below(6) as u32,
            scale: r.range(0.72, 1.12),
            phase: r.range(0.0, TAU),
            bend: 0.0,
            bend_v: 0.0,
        };
        let corals: Vec<Plant> = (0..(width / 125.0) as usize)
            .filter_map(|_| spot(r, &mut taken, width, 17.0))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|x| plant(r, x, rs::CORAL_KINDS))
            .collect();
        let grass = (0..(width / 62.0) as usize)
            .map(|_| {
                let x = r.range(4.0, width - 4.0);
                plant(r, x, 3)
            })
            .collect();
        let rays = if cfg.sun_rays {
            let n = ((width / 400.0).round() as usize).max(2);
            (0..n)
                .map(|k| Ray {
                    // evenly spread, reaching past the right edge as they slant in
                    x: (k as f32 + r.range(0.1, 0.9)) / n as f32 * (width + w.h * 0.3),
                    w: r.range(70.0, 190.0),
                    len: w.h * r.range(0.55, 0.9),
                    phase: r.range(0.0, TAU),
                })
                .collect()
        } else {
            vec![]
        };
        let horses = (0..cfg.seahorses as usize)
            .filter_map(|k| {
                let c = corals.get((k * 5 + 1) % corals.len().max(1))?;
                let side = r.sign();
                Some(Horse {
                    x: c.x + side * 13.0,
                    phase: r.range(0.0, TAU),
                    scheme: k % rs::HORSE_SCHEMES,
                    facing: side,
                    joy: 0.0,
                })
            })
            .collect();
        let clowns = if anemone.is_some() {
            [1.0f32, 0.72, 0.6]
                .iter()
                .map(|&size| Clown {
                    size,
                    phase: r.range(0.0, TAU),
                    hide: 0.0,
                })
                .collect()
        } else {
            vec![]
        };
        let mut s = ReefSim {
            bubbles: vec![],
            emit_acc: 0.0,
            pops: vec![],
            rays,
            corals,
            grass,
            fallen: vec![],
            bits: vec![],
            inks: vec![],
            next_coral: 0.0,
            manta: None,
            next_manta: 0.0,
            next_turtle: 0.0,
            schools: vec![],
            anemone,
            clowns,
            shy_until: 0.0,
            horses,
            spawned: false,
            clock: 0.0,
            floor_y: w.h - FLOOR,
        };
        // start with the water already full of bubbles
        for _ in 0..s.target(w, cfg) as usize {
            let (x, y) = (w.rng.range(0.0, w.w), w.rng.range(0.0, w.h - 30.0));
            s.blow(w, x, y, (0.0, 0.0));
        }
        s
    }

    fn target(&self, w: &World, cfg: &Config) -> f32 {
        w.w * w.h / (3440.0 * 1440.0) * BUBBLES * cfg.density.max(0.0)
    }

    /// A new bubble at (x, y), with a shove.
    pub(crate) fn blow(&mut self, w: &mut World, x: f32, y: f32, push: (f32, f32)) {
        if self.bubbles.len() >= BUBBLES_MAX {
            return;
        }
        let r = &mut w.rng;
        let big = r.chance(0.16);
        self.bubbles.push(Bubble {
            x,
            y,
            r: if big {
                r.range(7.0, 11.5)
            } else {
                r.range(2.2, 6.0)
            },
            speed: r.range(0.7, 1.35),
            phase: r.range(0.0, TAU),
            front: r.chance(0.45),
            push,
            safe_until: 0.0,
            stuck: None,
        });
    }

    /// A little burst of bubbles.
    pub(crate) fn burst(&mut self, w: &mut World, x: f32, y: f32, n: usize) {
        for _ in 0..n {
            let push = (w.rng.range(-70.0, 70.0), w.rng.range(-90.0, -10.0));
            let (jx, jy) = (w.rng.range(-8.0, 8.0), w.rng.range(-5.0, 5.0));
            self.blow(w, x + jx, y + jy, push);
        }
    }

    /// A circle was drawn at (cx, cy): blow a big bubble ring.
    pub fn ring(&mut self, w: &mut World, cx: f32, cy: f32, now: f64) {
        const N: usize = 28;
        for k in 0..N {
            let (s, c) = (k as f32 / N as f32 * TAU).sin_cos();
            let from = self.bubbles.len();
            self.blow(w, cx + c * 24.0, cy + s * 24.0, (c * 190.0, s * 190.0));
            if let Some(b) = self.bubbles.get_mut(from) {
                b.r = if k % 2 == 0 { 7.5 } else { 4.5 };
                b.speed = 0.8;
                b.front = true;
                b.safe_until = now + 1.2;
            }
        }
        w.events.push(Event::Sparkle);
    }

    pub(crate) fn float(&mut self, w: &mut World, what: Bit, x: f32, y: f32) {
        let r = &mut w.rng;
        let (vx, vy, life) = match what {
            Bit::Gold => (
                r.range(-45.0, 45.0),
                r.range(-95.0, -35.0),
                r.range(0.8, 1.5),
            ),
            _ => (
                r.range(-16.0, 16.0),
                r.range(-42.0, -26.0),
                r.range(1.6, 2.4),
            ),
        };
        self.bits.push(Floaty {
            what,
            x,
            y,
            vx,
            vy,
            born: self.clock,
            life,
        });
        if self.bits.len() > 200 {
            self.bits.drain(..50);
        }
    }

    pub(crate) fn squirt(&mut self, w: &mut World, x: f32, y: f32) {
        for _ in 0..9 {
            self.inks.push(Ink {
                x: x + w.rng.range(-8.0, 8.0),
                y: y + w.rng.range(-5.0, 5.0),
                vx: w.rng.range(-70.0, 70.0),
                vy: w.rng.range(-55.0, 20.0),
                size: w.rng.range(18.0, 32.0),
                born: self.clock,
            });
        }
    }

    /// The whale sets off across the screen.
    pub fn launch_whale(&mut self, w: &mut World, now: f64) {
        if w.bodies.iter().any(|b| matches!(b.kind, Kind::Whale(_))) {
            return;
        }
        let y = w.rng.range(0.16, 0.36) * w.h;
        let s = Swimmer {
            dir: w.rng.sign(),
            speed: 46.0,
            base_y: y,
            phase: w.rng.range(0.0, TAU),
            joy_until: 0.0,
            petted: false,
            next_puff: now + 4.0,
        };
        self.launch(w, Kind::Whale(s));
        log::info!("whale");
    }

    pub(crate) fn launch(&mut self, w: &mut World, kind: Kind) {
        let (s, half, ext) = match &kind {
            Kind::Whale(s) => (
                s,
                rs::WHALE_W * rs::S_REEF / 2.0,
                super::reeffolk::WHALE_EXT,
            ),
            Kind::Turtle(s) => (
                s,
                rs::TURTLE_W * rs::S_REEF / 2.0,
                super::reeffolk::TURTLE_EXT,
            ),
            _ => return,
        };
        let x = if s.dir > 0.0 { -half } else { w.w + half };
        let y = s.base_y;
        add_flyer(w, x, y, kind, ext);
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, _wind: f32, now: f64) {
        w.floor = FLOOR;
        self.clock = now;
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            self.spawn_folk(w, cfg, now);
            if cfg.window_coral {
                for _ in 0..w.wins.len() * 2 {
                    if let Some(id) = self.plant(w)
                        && let Some(i) = w.body_index(id)
                    {
                        let g = w.rng.range(0.0, 1.6);
                        if let Kind::WinCoral(c) = &mut w.bodies[i].kind {
                            c.growth = g;
                        }
                    }
                }
            }
            self.next_coral = now + w.rng.range(6.0, 14.0) as f64;
        }
        self.step_bubbles(w, cfg, dt, t, now);
        self.step_plants(dt);
        self.step_window_corals(w, cfg, dt, now);
        self.step_props(w, dt, now);
        self.folk(w, cfg, now, dt);
        for f in &mut self.bits {
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            f.vx *= 1.0 - 1.4 * dt;
        }
        self.bits.retain(|f| ((now - f.born) as f32) < f.life);
        for k in &mut self.inks {
            k.x += k.vx * dt;
            k.y += k.vy * dt;
            k.vx *= 1.0 - 2.2 * dt;
            k.vy *= 1.0 - 2.2 * dt;
        }
        self.inks.retain(|k| now - k.born < 2.4);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
    }

    // ── bubbles ──

    fn step_bubbles(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, now: f64) {
        let k = cfg.fall_speed.max(0.05);
        self.emit_acc += self.target(w, cfg) * BUBBLE_SPEED * k / w.h * dt;
        while self.emit_acc >= 1.0 {
            self.emit_acc -= 1.0;
            let (x, y) = (w.rng.range(0.0, w.w), w.h - FLOOR - 2.0);
            self.blow(w, x, y, (0.0, 0.0));
        }
        let pops = &mut self.pops;
        self.bubbles.retain_mut(|b| {
            if let Some(st) = &mut b.stuck {
                let Some(win) = w.win(&st.addr) else {
                    b.stuck = None; // its window went away
                    return true;
                };
                if now > st.go_at {
                    st.dx += st.dir * 36.0 * k.sqrt() * dt;
                }
                b.x = win.left + st.dx + (t * 2.1 + b.phase).sin() * 1.2;
                b.y = win.bottom + b.r + st.row + (t * 1.7 + b.phase).sin().abs() * 1.5;
                if st.dx < -b.r || st.dx > win.width + b.r {
                    // round the corner and away
                    b.stuck = None;
                    b.front = true;
                } else if now - st.since > STUCK_MAX || b.y > w.h - FLOOR {
                    pops.push((b.x, b.y, b.r, now));
                    return false;
                }
                return true;
            }
            let top = b.y - b.r;
            b.y -= BUBBLE_SPEED * b.speed * k * dt;
            b.x += (t * 1.9 * b.speed + b.phase).sin() * 13.0 * dt + b.push.0 * dt;
            b.y += b.push.1 * dt;
            let drag = (1.0 - 1.7 * dt).max(0.0);
            b.push = (b.push.0 * drag, b.push.1 * drag);
            if !b.front {
                // the topmost window whose bottom edge it just bumped into
                let hit = w.wins.iter().rev().find(|win| {
                    win.bottom < w.h - FLOOR - 14.0
                        && b.x > win.left + 2.0
                        && b.x < win.right - 2.0
                        && top >= win.bottom
                        && b.y - b.r < win.bottom
                });
                if let Some(win) = hit {
                    let dx = b.x - win.left;
                    b.stuck = Some(Stuck {
                        addr: win.addr.clone(),
                        dx,
                        row: w.rng.range(0.0, 4.0),
                        dir: if dx < win.width / 2.0 { -1.0 } else { 1.0 },
                        since: now,
                        go_at: now + w.rng.range(1.5, 6.0) as f64,
                    });
                }
            }
            b.y > -b.r && b.x > -40.0 && b.x < w.w + 40.0
        });
        self.pops.retain(|p| now - p.3 < 0.28);
    }

    /// Cursor brush: pop bubbles, bend the reef, startle the fish.
    pub fn wipe(&mut self, w: &mut World, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let now = self.clock;
        let pops = &mut self.pops;
        self.bubbles.retain(|u| {
            let touched = now >= u.safe_until && seg_dist((u.x, u.y), a, b) < u.r + 6.0;
            if touched {
                pops.push((u.x, u.y, u.r, now));
            }
            !touched
        });
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let moved = (dx * dx + dy * dy).sqrt();
        if moved < 0.5 {
            return 0.0;
        }
        let speed = moved / dt.max(1e-3);
        let vx = (dx / dt.max(1e-3)).clamp(-1500.0, 1500.0);
        let low = a.1.max(b.1);
        let (x0, x1) = (a.0.min(b.0) - r, a.0.max(b.0) + r);
        if low > w.h - 64.0 {
            for p in self.corals.iter_mut().chain(&mut self.grass) {
                if p.x >= x0 && p.x <= x1 {
                    p.bend_v += vx.signum() * (vx.abs() / 600.0).min(1.0) * 3.4;
                }
            }
        }
        for body in &mut w.bodies {
            if let Kind::WinCoral(c) = &mut body.kind
                && !body.hidden
                && seg_dist((body.x, body.y - 10.0), a, b) < r
            {
                c.wiggle = 1.0;
            }
        }
        if speed > CURSOR_RUSH {
            self.startle(b, now);
        }
        0.0
    }

    // ── the reef ──

    fn step_plants(&mut self, dt: f32) {
        for p in self.corals.iter_mut().chain(&mut self.grass) {
            p.bend_v += (-p.bend * 42.0 - p.bend_v * 5.0) * dt;
            p.bend = (p.bend + p.bend_v * dt).clamp(-0.6, 0.6);
        }
    }

    /// Start a coral on a window top, if there's room.
    pub fn plant(&mut self, w: &mut World) -> Option<BodyId> {
        let here: Vec<(String, f32)> = w
            .bodies
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::WinCoral(c) => Some((c.addr.clone(), c.dx)),
                _ => None,
            })
            .collect();
        if w.wins.is_empty() {
            return None;
        }
        let win = w.wins[w.rng.below(w.wins.len())].clone();
        let count = here.iter().filter(|c| c.0 == win.addr).count();
        if win.width < 120.0 || count >= ((win.width / 190.0) as usize).clamp(1, 12) {
            return None;
        }
        for _ in 0..8 {
            let dx = w.rng.range(20.0, win.width - 20.0);
            if here
                .iter()
                .any(|c| c.0 == win.addr && (c.1 - dx).abs() < 30.0)
            {
                continue;
            }
            let c = WinCoral {
                addr: win.addr.clone(),
                dx,
                kind: w.rng.below(rs::MINI_KINDS),
                color: w.rng.below(16),
                growth: 0.0,
                phase: w.rng.range(0.0, TAU),
                wiggle: 0.0,
                shake: 0.0,
                last: None,
            };
            let id = w.new_id();
            let mut b = Body::new(id, win.left + dx, win.base, vec![6.0], Kind::WinCoral(c));
            b.fixed = true;
            b.extent = Some(CORAL_EXT);
            w.bodies.insert(0, b); // behind everyone else
            return Some(id);
        }
        None
    }

    fn step_window_corals(&mut self, w: &mut World, cfg: &Config, dt: f32, now: f64) {
        if cfg.window_coral && self.spawned && now >= self.next_coral {
            self.next_coral = now + (w.rng.range(10.0, 25.0) / cfg.time_scale.max(1.0)) as f64;
            self.plant(w);
        }
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            if let Kind::WinCoral(c) = &mut b.kind {
                let mut falls = false;
                if let Some(win) = w.win(&c.addr) {
                    b.hidden = false;
                    let at = (win.left, win.base, win.width);
                    if let Some(l) = c.last
                        && (l.2 - at.2).abs() < 1.0
                    {
                        // one jump (a retile) counts a little; shaking adds up
                        let d = ((l.0 - at.0).powi(2) + (l.1 - at.1).powi(2)).sqrt();
                        c.shake += d.min(60.0);
                        c.wiggle = c.wiggle.max((d / 30.0).min(1.0));
                    }
                    c.last = Some(at);
                    falls = c.shake > 170.0 || c.dx > win.width - 6.0;
                    if !b.dragging {
                        b.x = win.left + c.dx;
                        b.y = win.base + 1.0;
                    }
                } else if w.alive.contains(&c.addr) {
                    b.hidden = true; // on another workspace
                    c.last = None;
                } else {
                    falls = !b.hidden;
                    b.gone = true;
                }
                c.shake *= (1.0 - 1.8 * dt).max(0.0);
                c.wiggle *= (1.0 - 2.2 * dt).max(0.0);
                c.growth = (c.growth + dt * cfg.time_scale / GROW_SECS).min(2.0);
                if falls {
                    b.gone = true;
                    self.fallen.push(Fallen {
                        x: b.x,
                        y: b.y,
                        vx: w.rng.range(-50.0, 50.0),
                        vy: w.rng.range(-50.0, -10.0),
                        rot: 0.0,
                        spin: w.rng.range(-2.4, 2.4),
                        kind: c.kind,
                        color: c.color,
                        stage: c.stage(),
                        born: now,
                    });
                }
            }
            w.bodies[i] = b;
        }
        let floor = w.h - FLOOR + 2.0;
        for f in &mut self.fallen {
            f.vy = (f.vy + 130.0 * dt).min(115.0);
            f.vx *= 1.0 - 0.8 * dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            if f.y >= floor {
                f.y = floor;
                f.vx = 0.0;
            } else {
                f.rot += f.spin * dt;
            }
        }
        self.fallen.retain(|f| now - f.born < 4.0);
    }

    fn step_props(&mut self, w: &mut World, dt: f32, now: f64) {
        let y = w.h - FLOOR + 3.0;
        let mut burps = vec![];
        for b in &mut w.bodies {
            match &mut b.kind {
                Kind::Palace(p) => (b.x, b.y) = (p.home, y),
                Kind::Clam(c) => {
                    (b.x, b.y) = (c.home, y);
                    if c.next_peek == 0.0 || now > c.next_peek + 1.6 {
                        c.next_peek = now + w.rng.range(12.0, 35.0) as f64;
                    }
                    let goal = if now < c.open_until {
                        1.0
                    } else if now > c.next_peek {
                        0.5
                    } else {
                        0.0
                    };
                    c.open += (goal - c.open).clamp(-3.2 * dt, 3.2 * dt);
                }
                Kind::Chest(c) => {
                    (b.x, b.y) = (c.home, y);
                    if c.next_burp == 0.0 {
                        c.next_burp = now + w.rng.range(8.0, 25.0) as f64;
                    }
                    if now >= c.next_burp {
                        c.next_burp = now + w.rng.range(25.0, 55.0) as f64;
                        c.open_until = now + 1.8;
                        burps.push(c.home);
                    }
                }
                _ => {}
            }
        }
        for x in burps {
            self.burst(w, x, y - 22.0, 9);
            for _ in 0..8 {
                let jx = w.rng.range(-9.0, 9.0);
                self.float(w, Bit::Gold, x + jx, y - 20.0);
            }
        }
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        match &mut w.bodies[i].kind {
            Kind::Palace(p) => {
                p.lit_at = now;
                w.events.push(Event::Sparkle);
                self.burst(w, x, y - 60.0, 6);
            }
            Kind::Clam(c) => {
                if now < c.open_until {
                    c.open_until = now;
                } else {
                    c.open_until = now + 7.0;
                    for _ in 0..7 {
                        let jx = w.rng.range(-8.0, 8.0);
                        self.float(w, Bit::Gold, x + jx, y - 16.0);
                    }
                    w.events.push(Event::Sparkle);
                }
            }
            Kind::Chest(c) => c.next_burp = now - 0.001,
            Kind::WinCoral(c) => {
                c.wiggle = 1.0;
                c.growth = 2.0;
                self.burst(w, x, y - 20.0, 3);
            }
            _ => self.folk_click(w, id, now),
        }
    }

    // ── drawing ──

    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let three = |c: &str| {
            let v = rgb(c);
            (v[0], v[1], v[2])
        };
        let hues: Vec<(f32, f32, f32)> = cfg.coral_colors.iter().map(|c| three(c)).collect();
        let hue = |k: usize| hues.get(k % hues.len().max(1)).copied();
        let hue = |k: usize| hue(k).unwrap_or((1.0, 0.5, 0.55));
        // scenery behind the windows; on the wallpaper layer nothing needs cutting
        let wins: &[super::core::Win] = if cfg.behind() { &[] } else { &w.wins };
        if !self.rays.is_empty() {
            let reg = sp_.get("ray", rs::ray);
            for ray in &self.rays {
                let a = 0.13 + 0.09 * (t * 0.33 + ray.phase).sin();
                let x0 = ray.x + (t * 0.11 + ray.phase * 2.0).sin() * 38.0;
                let rows = (ray.len / RAY_ROW).ceil();
                for k in 0..rows as usize {
                    let (u0, u1) = (k as f32 / rows, (k + 1) as f32 / rows);
                    let y = k as f32 * RAY_ROW;
                    let wd = ray.w * (1.0 + 0.5 * u0);
                    let mut inst = Inst::at(&reg, x0 + SLANT * y - wd / 2.0, y, wd, RAY_ROW);
                    let (v0, v1) = (reg.uv[1], reg.uv[3]);
                    inst.uv[1] = v0 + (v1 - v0) * u0;
                    inst.uv[3] = v0 + (v1 - v0) * u1;
                    f.behind(wins, inst.alpha(a));
                }
            }
        }
        if let Some(m) = &self.manta {
            let beat = ((t * 1.7 + m.phase).sin() * 1.49 + 1.5) as usize;
            let reg = sp_.get(&format!("manta:{beat}"), || rs::manta(beat));
            let mut inst = Inst::centered(&reg, m.x, m.y, reg.w * 1.15, reg.h * 1.15);
            if m.dir < 0.0 {
                inst = inst.flipped();
            }
            f.behind(wins, inst.alpha(0.92));
        }
        // the reef
        let root = w.h - FLOOR + 2.0;
        for p in &self.grass {
            let v = p.kind;
            let reg = sp_.get(&format!("seagrass:{v}"), || rs::grass(v));
            let sway = (t * 0.9 + p.phase).sin() * 0.11 + p.bend;
            let (gw, gh) = (reg.w * p.scale, reg.h * p.scale);
            f.back
                .push(Inst::pivot(&reg, p.x, root, -gw / 2.0, -gh, gw, gh, sway));
        }
        for p in &self.corals {
            let (kind, c, seed) = (p.kind, hue(p.color), p.seed);
            let reg = sp_.get(
                &format!("coral:{kind}:{}:{seed}", p.color % hues.len().max(1)),
                || rs::coral(kind, c, seed),
            );
            // brain corals and sponges are stiffer than fans and branches
            let soft = if kind < 2 { 1.0 } else { 0.35 };
            let rot = ((t * 0.7 + p.phase).sin() * 0.03 + p.bend * 0.7) * soft;
            let (cw, ch) = (reg.w * p.scale, reg.h * p.scale);
            f.back
                .push(Inst::pivot(&reg, p.x, root, -cw / 2.0, -ch, cw, ch, rot));
        }
        let bed = sp_.get("reef-bed", rs::bed);
        let mut x = 0.0;
        while x < w.w {
            f.back.push(Inst::natural(&bed, x, w.h - rs::BED_H));
            x += rs::BED_W - 1.0;
        }
        // little corals on the window tops
        let mini = |sp_: &mut Sprites, kind: usize, color: usize, stage: usize| {
            let c = color % hues.len().max(1);
            sp_.get(&format!("mini:{kind}:{c}:{stage}"), || {
                rs::mini(kind, stage, hue(c))
            })
        };
        for b in w.bodies.iter().filter(|b| !b.hidden) {
            if let Kind::WinCoral(c) = &b.kind {
                let reg = mini(sp_, c.kind, c.color, c.stage());
                let stiff = if c.kind == 3 { 0.4 } else { 1.0 };
                let rot =
                    ((t * 1.1 + c.phase).sin() * 0.05 + c.wiggle * (t * 13.0).sin() * 0.28) * stiff;
                let s = 1.0 + c.wiggle * 0.07;
                f.front.push(Inst::pivot(
                    &reg,
                    b.x,
                    b.y,
                    -reg.w * s / 2.0,
                    -reg.h * s,
                    reg.w * s,
                    reg.h * s,
                    rot,
                ));
            }
        }
        for c in &self.fallen {
            let reg = mini(sp_, c.kind, c.color, c.stage);
            let age = (now - c.born) as f32;
            f.front.push(
                Inst::pivot(
                    &reg,
                    c.x,
                    c.y - reg.h / 2.0,
                    -reg.w / 2.0,
                    -reg.h / 2.0,
                    reg.w,
                    reg.h,
                    c.rot,
                )
                .alpha((4.0 - age).min(1.0)),
            );
        }
        self.draw_props(w, sp_, f, now);
        self.draw_folk(w, sp_, f, now);
        // ink, then everything light and floaty
        let ink = sp_.get("ink-puff", rs::ink_puff);
        for k in &self.inks {
            let age = (now - k.born) as f32 / 2.4;
            let s = k.size * (1.0 + age * 1.4);
            f.front.push(
                Inst::centered(&ink, k.x, k.y, s, s)
                    .tint([0.33, 0.2, 0.56, 1.0])
                    .alpha(0.8 * (1.0 - age).powi(2)),
            );
        }
        let bc = three(&cfg.bubble_color);
        let bubble = sp_.get(&format!("bubble:{}", cfg.bubble_color), || rs::bubble(bc));
        let mask = cfg.mask_windows();
        for b in &self.bubbles {
            if mask && w.covered(b.x, b.y) {
                continue;
            }
            // they wobble like jelly on the way up
            let k = 1.0 + 0.07 * (t * 5.0 + b.phase).sin();
            let d = b.r * 2.0 * 32.0 / 27.0;
            f.front
                .push(Inst::centered(&bubble, b.x, b.y, d * k, d / k).alpha(0.92));
        }
        let pop = sp_.get(&format!("pop:{}", cfg.bubble_color), || rs::pop(bc));
        for &(x, y, r, born) in &self.pops {
            let k = ((now - born) as f32 / 0.28).clamp(0.0, 1.0);
            let d = (r * 2.0 + 8.0) * (0.7 + 0.8 * k);
            f.front
                .push(Inst::centered(&pop, x, y, d, d).alpha(1.0 - k));
        }
        for p in &w.debris {
            let a = if p.life >= 0.0 {
                (p.life * 2.0).min(1.0)
            } else {
                1.0
            };
            f.front
                .push(Inst::centered(&bubble, p.x, p.y, p.size * 2.4, p.size * 2.4).alpha(a));
        }
        for b in &self.bits {
            let age = ((now - b.born) as f32 / b.life).clamp(0.0, 1.0);
            let a = 1.0 - age * age;
            match b.what {
                Bit::Heart => {
                    let reg = sp_.get("reef-heart", || sp::heart((1.0, 0.45, 0.58)));
                    f.front
                        .push(Inst::centered(&reg, b.x, b.y, 13.0, 12.0).alpha(a));
                }
                Bit::Note => {
                    let reg = sp_.get("reef-note", || nt::note((1.0, 0.98, 0.86)));
                    f.front.push(
                        Inst::pivot(
                            &reg,
                            b.x,
                            b.y,
                            -9.0,
                            -12.0,
                            18.0,
                            24.0,
                            (t * 4.0 + b.x).sin() * 0.2,
                        )
                        .alpha(a),
                    );
                }
                Bit::Gold => {
                    let reg = sp_.get("reef-gold", || nt::twinkle((1.0, 0.86, 0.38)));
                    let s = 13.0 * (age * PI).sin().max(0.15);
                    f.front.push(Inst::centered(&reg, b.x, b.y, s, s).alpha(a));
                }
            }
        }
    }

    fn draw_props(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        for b in w.bodies.iter().filter(|b| !b.hidden) {
            match &b.kind {
                Kind::Palace(p) => {
                    let wave = (t * 2.2) as usize % 2;
                    let reg = sp_.get(&format!("palace:{wave}"), || rs::palace(wave));
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h));
                    let lamp = sp_.get("palace-lamp", rs::lamp);
                    for (k, (dx, dy)) in rs::PALACE_WINDOWS.iter().enumerate() {
                        // a soft glimmer, or lit up one after another when clicked
                        let idle = 0.35 + 0.2 * (t * 0.8 + k as f32 * 1.9).sin();
                        let age = (now - p.lit_at) as f32 - k as f32 * 0.28;
                        let lit = if (0.0..7.0).contains(&age) {
                            (age * 5.0).min(1.0) * ((7.0 - age) * 0.8).min(1.0)
                        } else {
                            0.0
                        };
                        let s = 20.0 + 14.0 * lit;
                        f.front.push(
                            Inst::centered(&lamp, b.x + dx, b.y - 1.0 + dy, s, s)
                                .alpha(idle.max(lit)),
                        );
                    }
                }
                Kind::Clam(c) => {
                    let o = if c.open > 0.75 {
                        2
                    } else if c.open > 0.25 {
                        1
                    } else {
                        0
                    };
                    let reg = sp_.get(&format!("clam:{o}"), || rs::clam(o));
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h));
                    if o == 2 {
                        let tw = sp_.get("reef-gold", || nt::twinkle((1.0, 0.86, 0.38)));
                        let s = 6.0 + 6.0 * (t * 3.0).sin().abs();
                        f.front
                            .push(Inst::centered(&tw, b.x + 3.0, b.y - 18.0, s, s).alpha(0.9));
                    }
                }
                Kind::Chest(c) => {
                    let open = now < c.open_until;
                    let reg = sp_.get(&format!("chest:{open}"), || rs::chest(open));
                    let hop = if open {
                        ((c.open_until - now) as f32 * 9.0).sin().abs() * 1.5
                    } else {
                        0.0
                    };
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h - hop));
                }
                _ => {}
            }
        }
    }
}

// ───────────── controller ─────────────

pub struct ReefCtl {
    rng: Rng,
    circle: CircleDetector,
    last_move: f64,
    started: bool,
    next_whale: f64,
}

impl ReefCtl {
    pub fn new(_cfg: &Config) -> ReefCtl {
        ReefCtl {
            rng: Rng::from_time(),
            circle: CircleDetector::default(),
            last_move: 0.0,
            started: false,
            next_whale: 0.0,
        }
    }

    pub fn on_cursor(
        &mut self,
        mons: &mut [Monitor],
        cfg: &Config,
        now: f64,
        cur: Option<(f32, f32)>,
        dragging: bool,
        moving: bool,
    ) {
        let iv = cfg.whale_interval;
        if !self.started {
            self.started = true;
            self.last_move = now;
            self.next_whale = now + self.rng.range(iv[0], iv[1].max(iv[0])) as f64 * 0.2;
        }
        if moving {
            self.last_move = now;
        }
        let resting = cur.is_some() && now - self.last_move > 1.2 && !dragging;
        for m in mons.iter_mut() {
            m.world.cursor_rest = if resting { m.world.cursor_now } else { None };
        }
        if let Some(c) = cur {
            if dragging {
                self.circle.reset();
            } else if let Some((gx, gy, _)) = self.circle.feed(now, c.0, c.1) {
                for m in mons.iter_mut().filter(|m| !m.world.hidden) {
                    let (lx, ly) = (gx - m.gx, gy - m.gy);
                    if lx < 0.0 || ly < 0.0 || lx >= m.world.w || ly >= m.world.h {
                        continue;
                    }
                    if let ModeSim::Reef(s) = &mut m.sim {
                        s.ring(&mut m.world, lx, ly, now);
                    }
                    break;
                }
            }
        }
        if cfg.whale && now >= self.next_whale {
            let vis: Vec<usize> = (0..mons.len()).filter(|&i| !mons[i].world.hidden).collect();
            if vis.is_empty() {
                return;
            }
            self.next_whale = now + self.rng.range(iv[0], iv[1].max(iv[0])) as f64;
            let m = &mut mons[vis[self.rng.below(vis.len())]];
            if let ModeSim::Reef(s) = &mut m.sim {
                s.launch_whale(&mut m.world, now);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    /// An empty reef (no creatures or landmarks) with one window.
    pub(crate) fn bare() -> Config {
        let mut cfg = Config::defaults(ModeKind::Reef);
        cfg.whale = false;
        cfg.fish_schools = 0;
        cfg.jellyfish = 0;
        cfg.clownfish = false;
        cfg.octopus = false;
        cfg.seahorses = 0;
        cfg.sea_turtle = false;
        cfg.manta = false;
        cfg.window_coral = false;
        cfg.clam = false;
        cfg.treasure = false;
        cfg.coral_castle = false;
        cfg
    }

    pub(crate) fn world(cfg: &Config) -> (World, ReefSim) {
        let mut w = World::new("DP", 3440.0, 1440.0, cfg);
        w.wins.push(Win {
            addr: "w".into(),
            left: 100.0,
            base: 300.0,
            width: 1700.0,
            right: 1800.0,
            bottom: 1100.0,
        });
        w.piles
            .insert("w".into(), Pile::new(1700.0, cfg.max_pile_window));
        w.alive.insert("w".into());
        let s = ReefSim::new(&mut w, cfg);
        (w, s)
    }

    pub(crate) fn run(w: &mut World, s: &mut ReefSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 8.0, *t);
        }
    }

    #[test]
    fn bubbles_rise_gather_under_windows_and_slip_away() {
        let mut cfg = bare();
        cfg.density = 3.0;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        let mut most = 0;
        for _ in 0..40 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0);
            let stuck: Vec<_> = s.bubbles.iter().filter(|b| b.stuck.is_some()).collect();
            most = most.max(stuck.len());
            for b in stuck {
                assert!(b.y >= 1100.0 && b.y < 1130.0, "under the edge: {}", b.y);
            }
        }
        assert!(most > 3, "{most}");
        assert!(s.bubbles.len() < BUBBLES_MAX);
        assert_eq!(w.ground.max(), 0.0, "nothing ever piles up");
        assert_eq!(w.piles["w"].max(), 0.0);
        // one near the edge slips round it and carries on up
        s.bubbles.clear();
        cfg.density = 0.0;
        s.blow(&mut w, 130.0, 1120.0, (0.0, 0.0));
        s.bubbles[0].front = false;
        s.bubbles[0].r = 4.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(s.bubbles[0].stuck.is_some());
        run(&mut w, &mut s, &cfg, &mut t, 9.0);
        assert!(s.bubbles[0].stuck.is_none());
        assert!(s.bubbles[0].y < 1100.0 && s.bubbles[0].x < 125.0);
        // its window closing lets one go, too
        s.bubbles[0].stuck = Some(Stuck {
            addr: "gone".into(),
            dx: 5.0,
            row: 0.0,
            dir: 1.0,
            since: t,
            go_at: t,
        });
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(s.bubbles[0].stuck.is_none());
    }

    #[test]
    fn touching_pops_bubbles_and_a_circle_blows_a_ring() {
        let mut cfg = bare();
        cfg.density = 0.0;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        s.blow(&mut w, 2500.0, 700.0, (0.0, 0.0));
        s.wipe(&mut w, (2400.0, 700.0), (2600.0, 700.0), 1.0 / 60.0, 26.0);
        assert!(s.bubbles.is_empty() && s.pops.len() == 1);
        s.ring(&mut w, 2500.0, 700.0, t);
        assert_eq!(s.bubbles.len(), 28);
        // the cursor that drew it doesn't pop it straight away
        s.wipe(&mut w, (2400.0, 700.0), (2600.0, 700.0), 1.0 / 60.0, 26.0);
        assert_eq!(s.bubbles.len(), 28);
        run(&mut w, &mut s, &cfg, &mut t, 0.6);
        let wide = s.bubbles.iter().map(|b| (b.x - 2500.0).abs());
        assert!(wide.fold(0.0, f32::max) > 60.0, "the ring grows");
    }

    #[test]
    fn rays_and_the_manta_never_cross_a_window() {
        let cfg = bare();
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.2);
        s.corals.clear();
        s.grass.clear();
        s.manta = Some(Manta {
            x: 110.0,
            y: 320.0,
            dir: -1.0,
            phase: 0.0,
        });
        let mut sprites = Sprites::new();
        let mut f = Frame::default();
        s.emit(&w, &cfg, &mut sprites, &mut f, t);
        assert!(f.back.len() > 100);
        let win = &w.wins[0];
        for i in f.back.iter().filter(|i| i.origin[1] < 1300.0) {
            let (l, tp) = (i.origin[0] + i.offset[0], i.origin[1] + i.offset[1]);
            let (r, b) = (l + i.size[0], tp + i.size[1]);
            let over = l < win.right - 0.1
                && r > win.left + 0.1
                && tp < win.bottom - 0.1
                && b > win.base + 0.1;
            assert!(!over, "{l} {tp} {r} {b}");
        }
    }

    #[test]
    fn corals_grow_on_windows_and_fall_when_shaken() {
        let mut cfg = bare();
        cfg.window_coral = true;
        cfg.time_scale = 20.0;
        let (mut w, mut s) = world(&cfg);
        let corals = |w: &World| {
            w.bodies
                .iter()
                .filter_map(|b| match &b.kind {
                    Kind::WinCoral(c) => Some((b.x, b.y, c.stage())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 12.0);
        let grown = corals(&w);
        assert!(!grown.is_empty() && grown.len() <= 8);
        assert!(grown.iter().any(|c| c.2 == 2));
        assert!(grown.iter().all(|c| c.1 == 301.0 && c.0 > 100.0));
        // one big jump (a retile) leaves them on
        w.wins[0].left += 900.0;
        w.wins[0].right += 900.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(corals(&w).len() >= grown.len());
        // shaking it about doesn't
        for k in 0..8 {
            let d = if k % 2 == 0 { 120.0 } else { -120.0 };
            w.wins[0].left += d;
            w.wins[0].right += d;
            run(&mut w, &mut s, &cfg, &mut t, 0.05);
        }
        assert!(s.fallen.len() >= grown.len(), "{}", s.fallen.len());
        // and they grow back
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        assert!(!corals(&w).is_empty() && s.fallen.is_empty());
    }

    #[test]
    fn the_castle_clam_and_chest_answer_clicks() {
        let mut cfg = bare();
        cfg.coral_castle = true;
        cfg.clam = true;
        cfg.treasure = true;
        cfg.density = 0.0;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        let id = |w: &World, f: &dyn Fn(&Kind) -> bool| {
            w.bodies.iter().find(|b| f(&b.kind)).map(|b| b.id).unwrap()
        };
        let clam = id(&w, &|k| matches!(k, Kind::Clam(_)));
        s.on_click(&mut w, clam, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let open = |w: &World| match &w.bodies[w.body_index(clam).unwrap()].kind {
            Kind::Clam(c) => c.open,
            _ => unreachable!(),
        };
        assert!(open(&w) > 0.95);
        s.on_click(&mut w, clam, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(open(&w) < 0.6);
        s.bubbles.clear();
        let chest = id(&w, &|k| matches!(k, Kind::Chest(_)));
        s.on_click(&mut w, chest, t);
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(s.bubbles.len() >= 8);
        assert!(s.bits.iter().any(|b| b.what == Bit::Gold));
        let castle = id(&w, &|k| matches!(k, Kind::Palace(_)));
        s.on_click(&mut w, castle, t);
        assert!(
            matches!(&w.bodies[w.body_index(castle).unwrap()].kind, Kind::Palace(p) if p.lit_at == t)
        );
    }
}
