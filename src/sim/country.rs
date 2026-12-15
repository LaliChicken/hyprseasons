//! Summer countryside: a strip of meadow with wildflowers, dandelion fluff on
//! the breeze, and hay that blows in with the gusts and settles on window
//! tops. Round it stand a red barn, a windmill, sunflowers, hay bales, a
//! picnic and a washing line, with balloons and fat clouds going by behind the
//! windows. The folk who live here are in `countryfolk.rs`.

use super::beach::step_ball;
use super::core::{BodyId, CIRCLE_WINDOW, CircleDetector, Win, World};
use super::kinds::{Barn, BeachBall, Dandelion, Kind, Picnic};
use super::springfolk::add_flyer;
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sprites::{Sprites, country as cs, night as nt};
use crate::util::{Rng, rgb};
use std::f32::consts::TAU;

/// How far the ground sits above the bottom edge: critters stand in the grass.
pub const FLOOR: f32 = 13.0;
/// Seeds in the air per 3440x1440 screen at density 1.
const SEEDS: f32 = 44.0;
const SEEDS_MAX: usize = 600;
const STRAWS_MAX: usize = 700;
/// Screens narrower than this get fewer buildings and one group of animals.
pub const NARROW: f32 = 1500.0;
const K: f32 = cs::S_FARMYARD;
pub(crate) const BARN_EXT: [f32; 4] = [-62.0 * K, -124.0 * K, 124.0 * K, 124.0 * K];
pub(crate) const PICNIC_EXT: [f32; 4] = [
    -cs::PICNIC_W / 2.0 * K,
    -48.0 * K,
    cs::PICNIC_W * K,
    48.0 * K,
];
pub(crate) const DANDY_EXT: [f32; 4] = [-13.0, -49.0, 26.0, 49.0];
/// The barn doors stay open this long.
const BARN_OPEN: f64 = 5.5;
const WHIRL_LEN: f64 = 3.0;

#[derive(Clone)]
pub(crate) struct Seed {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    par: f32,
    phase: f32,
    size: f32,
}

pub(crate) struct Straw {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    rot: f32,
    spin: f32,
    v: usize,
    seed: f32,
    lander: bool,
    /// Thrown off a pile: falls instead of sailing along.
    loose: bool,
}

struct Gust {
    y: f32,
    half: f32,
    until: f64,
}

struct Bloom {
    x: f32,
    kind: usize,
    phase: f32,
    size: f32,
}

pub(crate) struct Sunflower {
    pub x: f32,
    pub look: f32,
    size: f32,
    phase: f32,
}

pub(crate) struct Cloud {
    pub x: f32,
    pub y: f32,
    v: usize,
    speed: f32,
}

pub(crate) struct Balloon {
    pub x: f32,
    pub y: f32,
    scheme: usize,
    vx: f32,
    phase: f32,
}

/// Mud, melon juice, crumbs: little drops that fall and vanish.
struct Fleck {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f64,
    life: f32,
    what: usize,
}
const FLECKS: [(f32, f32, f32); 2] = [(0.5, 0.35, 0.24), (1.0, 0.36, 0.4)];

pub struct CountrySim {
    pub(crate) seeds: Vec<Seed>,
    pub(crate) straws: Vec<Straw>,
    gust: Option<Gust>,
    pub(crate) next_gust: f64,
    /// 0..1, how hard it's blowing: turns the mill and tugs at the washing.
    pub(crate) puff: f32,
    blooms: Vec<Bloom>,
    pub(crate) sunflowers: Vec<Sunflower>,
    fences: Vec<(f32, usize)>,
    pub(crate) mill: Option<f32>,
    pub(crate) sails: f32,
    pub(crate) puddle: Option<f32>,
    clouds: Vec<Cloud>,
    pub(crate) balloons: Vec<Balloon>,
    next_balloon: f64,
    /// The window the washing hangs from.
    pub(crate) line_on: Option<String>,
    /// Where the washing line's own posts stand, for when no window has room.
    pub(crate) posts: Option<f32>,
    whirl: Option<(f32, f32, f64)>,
    flecks: Vec<Fleck>,
    pub(crate) hearts: Vec<(f32, f32, f64)>,
    pub(crate) farm: super::countryfolk::Farm,
    spawned: bool,
}

/// A free stretch of meadow, `half` px either side of the returned x.
fn spot(r: &mut Rng, taken: &mut Vec<(f32, f32)>, width: f32, half: f32) -> Option<f32> {
    let edge = half + 14.0;
    for _ in 0..60 {
        let x = r.range(edge, (width - edge).max(edge + 1.0));
        if taken.iter().all(|t| (t.0 - x).abs() > t.1 + half + 8.0) {
            taken.push((x, half));
            return Some(x);
        }
    }
    None
}

impl CountrySim {
    pub fn new(w: &mut World, cfg: &Config) -> CountrySim {
        w.floor = FLOOR;
        let (width, height) = (w.w, w.h);
        let base = height - FLOOR + 3.0;
        let narrow = width < NARROW;
        let mut taken: Vec<(f32, f32)> = vec![];
        let mut s = CountrySim {
            seeds: vec![],
            straws: vec![],
            gust: None,
            next_gust: 0.0,
            puff: 0.0,
            blooms: vec![],
            sunflowers: vec![],
            fences: vec![],
            mill: None,
            sails: w.rng.range(0.0, TAU),
            puddle: None,
            clouds: vec![],
            balloons: vec![],
            next_balloon: 0.0,
            line_on: None,
            posts: None,
            whirl: None,
            flecks: vec![],
            hearts: vec![],
            farm: Default::default(),
            spawned: false,
        };
        // the big things first, so they get the room: two of them at most on
        // a narrow screen
        let mut room = if narrow { 2 } else { 3 };
        if cfg.barn
            && let Some(x) = spot(&mut w.rng, &mut taken, width, 64.0)
        {
            room -= 1;
            let b = Barn {
                home: x,
                open_at: -1e9,
                who: w.rng.below(cs::PEEKERS),
            };
            add_flyer(w, x, base, Kind::Barn(b), BARN_EXT);
        }
        if cfg.picnic
            && let Some(x) = spot(&mut w.rng, &mut taken, width, 52.0)
        {
            room -= 1;
            let p = Picnic {
                home: x,
                bites: 0,
                bite_at: -1e9,
            };
            add_flyer(w, x, height - 5.0, Kind::Picnic(p), PICNIC_EXT);
        }
        if cfg.windmill && room > 0 {
            s.mill = spot(&mut w.rng, &mut taken, width, 56.0);
        }
        if cfg.washing_line && !narrow {
            s.posts = spot(&mut w.rng, &mut taken, width, LINE_SPAN / 2.0 + 6.0);
        }
        if cfg.piglet {
            s.puddle = spot(&mut w.rng, &mut taken, width, 50.0);
        }
        if cfg.sunflowers {
            // little stands of three
            for _ in 0..if narrow { 1 } else { 3 } {
                let Some(x) = spot(&mut w.rng, &mut taken, width, 42.0) else {
                    break;
                };
                for k in -1..=1 {
                    s.sunflowers.push(Sunflower {
                        x: x + k as f32 * 23.0 + w.rng.range(-3.0, 3.0),
                        look: 0.0,
                        size: w.rng.range(0.82, 1.05) * if k == 0 { 1.08 } else { 0.92 },
                        phase: w.rng.range(0.0, TAU),
                    });
                }
            }
        }
        if cfg.dandelions {
            let n = ((width / 420.0) as usize).max(2);
            for _ in 0..n {
                let Some(x) = spot(&mut w.rng, &mut taken, width, 14.0) else {
                    break;
                };
                let d = Dandelion {
                    home: x,
                    stage: 1,
                    since: 0.0,
                    phase: w.rng.range(0.0, TAU),
                };
                add_flyer(w, x, base, Kind::Dandelion(d), DANDY_EXT);
            }
        }
        // short runs of picket fence, with gaps between them
        let mut x = w.rng.range(-60.0, 160.0);
        while x < width {
            let n = 1 + w.rng.below(3);
            s.fences.push((x, n));
            x += n as f32 * cs::FENCE_W * 0.8 + w.rng.range(260.0, 620.0);
        }
        for _ in 0..(width / 46.0) as usize {
            s.blooms.push(Bloom {
                x: w.rng.range(6.0, width - 6.0),
                kind: w.rng.below(cs::WILD),
                phase: w.rng.range(0.0, TAU),
                size: w.rng.range(0.62, 0.95),
            });
        }
        if cfg.summer_clouds {
            let n = if narrow { 2 } else { 4 };
            for k in 0..n {
                s.clouds.push(Cloud {
                    x: (k as f32 + w.rng.range(0.1, 0.9)) / n as f32 * width,
                    y: w.rng.range(0.04, 0.3) * height,
                    v: w.rng.below(cs::CLOUDS),
                    speed: w.rng.range(5.0, 12.0),
                });
            }
        }
        for _ in 0..s.want_seeds(w, cfg) {
            let sd = new_seed(&mut w.rng, width, height, None);
            s.seeds.push(sd);
        }
        s
    }

    fn want_seeds(&self, w: &World, cfg: &Config) -> usize {
        ((w.w * w.h / (3440.0 * 1440.0) * SEEDS * cfg.density).round() as usize).min(SEEDS_MAX)
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        w.floor = FLOOR;
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            self.next_gust = now + w.rng.range(1.0, 4.0) as f64;
            let iv = cfg.balloon_interval;
            self.next_balloon = now + w.rng.range(0.05, 0.4) as f64 * iv[0].max(1.0) as f64;
            if cfg.hay_bales {
                for _ in 0..if w.w < NARROW { 1 } else { 2 } {
                    add_bale(w);
                }
            }
            self.spawn_folk(w, cfg, now);
        }
        self.step_hay(w, cfg, dt, wind, now);
        self.step_seeds(w, cfg, dt, wind, t, now);
        self.step_sky(w, cfg, dt, wind, now);
        self.step_yard(w, dt, now);
        step_ball(w, dt);
        self.folk(w, cfg, now, dt);
        self.flecks.retain_mut(|f| {
            f.vy += 520.0 * dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            ((now - f.born) as f32) < f.life
        });
        self.hearts.retain(|h| now - h.2 < 1.6);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
        for p in w.piles.values_mut() {
            p.settle();
        }
    }

    // ── hay ──

    fn step_hay(&mut self, w: &mut World, cfg: &Config, dt: f32, wind: f32, now: f64) {
        let fall = cfg.fall_speed.max(0.05);
        let dir = if wind.abs() > 1.0 { wind.signum() } else { 1.0 };
        let density = cfg.density.max(0.0);
        if now >= self.next_gust {
            self.next_gust = now + w.rng.range(8.0, 18.0) as f64 / density.clamp(0.3, 3.0) as f64;
            let half = w.rng.range(70.0, 170.0);
            self.gust = Some(Gust {
                y: w.rng.range(0.08, 0.7) * w.h,
                half,
                until: now + w.rng.range(2.5, 4.5) as f64,
            });
            if half > 120.0 {
                w.events.push(Event::Gust);
                self.ruffle_dandelions(w, now);
            }
        }
        if self.gust.as_ref().is_some_and(|g| now > g.until) {
            self.gust = None;
        }
        let want = if self.gust.is_some() { 1.0 } else { 0.0 };
        self.puff += (want - self.puff) * (dt * 1.1).min(1.0);
        let speed = (0.6 + wind.abs() / 40.0).min(2.5) * fall;
        let width = w.w;
        let spawn = |r: &mut Rng, y: f32, out: &mut Vec<Straw>| {
            out.push(Straw {
                x: if dir > 0.0 { -20.0 } else { width + 20.0 },
                y,
                vx: dir * r.range(190.0, 330.0) * speed,
                vy: r.range(-10.0, 25.0),
                rot: r.range(0.0, TAU),
                spin: r.range(-4.0, 4.0),
                v: r.below(3),
                seed: r.range(0.0, TAU),
                lander: r.chance(0.6),
                loose: false,
            });
        };
        if w.rng.chance(dt * 0.7 * density) {
            let y = w.rng.range(0.08, 0.8) * w.h;
            spawn(&mut w.rng, y, &mut self.straws);
        }
        if let Some(g) = &self.gust {
            for _ in 0..(34.0 * density * dt + w.rng.f()) as usize {
                let y = g.y + w.rng.normal(0.0, g.half * 0.5);
                spawn(&mut w.rng, y, &mut self.straws);
            }
        }
        if self.straws.len() > STRAWS_MAX {
            let extra = self.straws.len() - STRAWS_MAX;
            self.straws.drain(..extra);
        }
        let amt = 17.0 * cfg.accumulation_rate * cfg.time_scale;
        let tf = now as f32;
        let ground = w.h - FLOOR + 2.0;
        let (wins, piles) = (&w.wins, &mut w.piles);
        self.straws.retain_mut(|g| {
            let oy = g.y;
            if g.loose {
                g.vy = (g.vy + 420.0 * dt).min(190.0);
                g.vx *= 1.0 - 1.6 * dt;
                g.x += (g.vx + (tf * 5.0 + g.seed).sin() * 26.0) * dt;
                g.y += g.vy * dt;
            } else {
                g.vy = (g.vy + 12.0 * dt).min(70.0);
                g.x += g.vx * dt;
                g.y += (g.vy + (tf * 2.6 + g.seed).sin() * 34.0) * dt;
            }
            g.rot += g.spin * dt;
            if g.lander {
                for win in wins.iter().rev() {
                    let inside = g.x >= win.left && g.x < win.right;
                    if inside && oy < win.base && g.y >= win.base {
                        if let Some(p) = piles.get_mut(&win.addr) {
                            p.deposit(g.x - win.left, amt);
                        }
                        return false;
                    }
                    if inside && g.y >= win.base && g.y < win.bottom {
                        break; // behind a higher window
                    }
                }
            }
            g.y < ground && g.x > -60.0 && g.x < width + 60.0
        });
    }

    /// Loose straws flying off a pile at (x, y).
    fn toss(&mut self, r: &mut Rng, x: f32, y: f32, vx: f32, vy: f32) {
        self.straws.push(Straw {
            x,
            y,
            vx,
            vy,
            rot: r.range(0.0, TAU),
            spin: r.range(-9.0, 9.0),
            v: r.below(3),
            seed: r.range(0.0, TAU),
            lander: r.chance(0.5),
            loose: true,
        });
    }

    /// Cursor brush: sweep hay off the windows, waft the fluff.
    pub fn wipe(&mut self, w: &mut World, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let d = dt.max(1e-3);
        let vx = ((b.0 - a.0) / d).clamp(-1500.0, 1500.0);
        let vy = ((b.1 - a.1) / d).clamp(-1500.0, 1500.0);
        for s in &mut self.seeds {
            let (dx, dy) = (s.x - b.0, s.y - b.1);
            let q = (dx * dx + dy * dy).sqrt();
            if q < 70.0 {
                let k = (1.0 - q / 70.0) * 0.16;
                s.vx += vx * k;
                s.vy += vy * k;
            }
        }
        let mut total = 0.0;
        for (x, base, amt) in w.wipe_collect(a, b, r) {
            total += amt;
            if amt > 0.05 && w.rng.chance((amt / 12.0).min(0.6)) {
                let y = base - w.rng.f() * amt.max(2.0);
                let (jx, jy) = (w.rng.normal(0.0, 60.0), w.rng.range(60.0, 190.0));
                self.toss(&mut w.rng, x, y, vx * 0.35 + jx, vy * 0.3 - jy);
            }
        }
        total
    }

    /// Hay thrown off a flung or closed window (or tipped over by the tractor).
    pub fn shaken(&mut self, w: &mut World, spots: &[(f32, f32, f32)]) {
        let total: f32 = spots.iter().map(|s| s.2).sum();
        let per = (total / 200.0).max(5.0);
        for &(x, y, take) in spots {
            for _ in 0..((take / per + w.rng.f()) as usize).min(3) {
                let (dy, vx, vy) = (
                    w.rng.range(0.0, 8.0),
                    w.rng.normal(0.0, 80.0),
                    w.rng.range(-190.0, -30.0),
                );
                self.toss(&mut w.rng, x, y - dy, vx, vy);
            }
        }
    }

    // ── dandelion fluff ──

    fn step_seeds(&mut self, w: &mut World, cfg: &Config, dt: f32, wind: f32, t: f32, now: f64) {
        let want = self.want_seeds(w, cfg);
        let (width, height) = (w.w, w.h);
        let k = cfg.fall_speed.max(0.05);
        if self.whirl.is_some_and(|x| now > x.2) {
            self.whirl = None;
        }
        let gale = 1.0 + self.puff * 1.6;
        let dir = if wind.abs() > 1.0 { wind.signum() } else { 1.0 };
        for s in &mut self.seeds {
            let mut target = (
                (wind * 1.5 * s.par + (t * 0.6 + s.phase).sin() * 9.0) * gale,
                (7.0 + (t * 0.9 + s.phase * 1.7).sin() * 12.0) * s.par,
            );
            if let Some((cx, cy, until)) = self.whirl {
                // round and round, gently drawn in, then up and away
                let (dx, dy) = (s.x - cx, s.y - cy);
                let q = (dx * dx + dy * dy).sqrt().max(1.0);
                if q < 300.0 {
                    let left = (until - now) as f32;
                    let v = 250.0 * (left / 0.6).min(1.0);
                    let pull = (q - 62.0) * 1.8;
                    target = (
                        -dy / q * v - dx / q * pull,
                        dx / q * v - dy / q * pull - 10.0,
                    );
                }
            }
            let ease = (dt * if self.whirl.is_some() { 5.0 } else { 1.5 }).min(1.0);
            s.vx += (target.0 - s.vx) * ease;
            s.vy += (target.1 - s.vy) * ease;
            s.x += s.vx * k * dt;
            s.y += s.vy * k * dt;
        }
        self.seeds.retain(|s| {
            s.x > -40.0 && s.x < width + 40.0 && s.y > -60.0 && s.y < height - FLOOR - 4.0
        });
        while self.seeds.len() < want {
            // one drifts in from the windward side, or down from the top
            let sd = new_seed(&mut w.rng, width, height, Some(dir));
            self.seeds.push(sd);
        }
    }

    /// A burst of seeds from a dandelion's head.
    fn puff_at(&mut self, w: &mut World, x: f32, y: f32, n: usize, push: f32) {
        for _ in 0..n {
            if self.seeds.len() >= SEEDS_MAX {
                break;
            }
            let a = w.rng.range(0.0, TAU);
            let v = w.rng.range(25.0, 130.0);
            let mut s = new_seed(&mut w.rng, w.w, w.h, None);
            (s.x, s.y) = (x + a.cos() * 7.0, y + a.sin() * 7.0);
            (s.vx, s.vy) = (a.cos() * v + push, a.sin() * v - 70.0);
            self.seeds.push(s);
        }
    }

    /// A strong gust takes half the fluff off a few dandelions.
    fn ruffle_dandelions(&mut self, w: &mut World, now: f64) {
        let mut puffs = vec![];
        for i in 0..w.bodies.len() {
            let (x, y) = (w.bodies[i].x, w.bodies[i].y);
            let lucky = w.rng.chance(0.4);
            if let Kind::Dandelion(d) = &mut w.bodies[i].kind
                && d.stage == 1
                && lucky
                && now - d.since > 8.0
            {
                d.stage = 2;
                d.since = now;
                puffs.push((x, y - 35.0));
            }
        }
        for (x, y) in puffs {
            self.puff_at(w, x, y, 5, 60.0);
        }
    }

    /// A circle drawn round the fluff sets it whirling.
    pub fn whirl(&mut self, w: &mut World, x: f32, y: f32, now: f64) {
        self.whirl = Some((x, y, now + WHIRL_LEN));
        let near = self
            .seeds
            .iter()
            .filter(|s| (s.x - x).hypot(s.y - y) < 260.0)
            .count();
        if near < 14 {
            self.puff_at(w, x, y, 14 - near, 0.0);
        }
        w.events.push(Event::Sparkle);
    }

    // ── sky ──

    /// Send a hot air balloon up and across.
    pub fn launch_balloon(&mut self, w: &mut World, wind: f32) {
        let dir = if wind.abs() > 1.0 {
            wind.signum()
        } else {
            w.rng.sign()
        };
        self.balloons.push(Balloon {
            x: if dir > 0.0 { -60.0 } else { w.w + 60.0 },
            y: w.rng.range(0.14, 0.46) * w.h,
            scheme: w.rng.below(cs::BALLOONS),
            vx: dir * w.rng.range(16.0, 30.0),
            phase: w.rng.range(0.0, TAU),
        });
    }

    fn step_sky(&mut self, w: &mut World, cfg: &Config, dt: f32, wind: f32, now: f64) {
        let dir = if wind.abs() > 1.0 { wind.signum() } else { 1.0 };
        for c in &mut self.clouds {
            c.x += dir * c.speed * dt;
            if c.x > w.w + 130.0 {
                c.x = -130.0;
            } else if c.x < -130.0 {
                c.x = w.w + 130.0;
            }
        }
        let width = w.w;
        for b in &mut self.balloons {
            b.x += b.vx * dt;
            b.y -= 1.1 * dt;
        }
        self.balloons.retain(|b| b.x > -90.0 && b.x < width + 90.0);
        if cfg.balloons && now >= self.next_balloon {
            let iv = cfg.balloon_interval;
            self.next_balloon = now + w.rng.range(iv[0], iv[1].max(iv[0])) as f64;
            if self.balloons.len() < if width < NARROW { 1 } else { 3 } {
                self.launch_balloon(w, wind);
            }
        }
    }

    // ── the farmyard ──

    fn step_yard(&mut self, w: &mut World, dt: f32, now: f64) {
        self.sails = (self.sails + (0.45 + self.puff * 2.6) * dt) % TAU;
        // sunflowers follow the cursor like the sun
        for s in &mut self.sunflowers {
            let want = w
                .cursor_now
                .map_or(0.0, |c| ((c.0 - s.x) / 260.0).clamp(-2.0, 2.0));
            s.look += (want - s.look) * (dt * 2.4).min(1.0);
        }
        let base = w.h - FLOOR + 3.0;
        for b in &mut w.bodies {
            match &mut b.kind {
                Kind::Barn(k) => (b.x, b.y) = (k.home, base),
                Kind::Picnic(k) => {
                    (b.x, b.y) = (k.home, w.h - 5.0);
                    if k.bites > 0
                        && now - k.bite_at > if k.bites == cs::BITES { 20.0 } else { 75.0 }
                    {
                        k.bites = 0; // a fresh slice
                        k.bite_at = now;
                    }
                }
                Kind::Dandelion(d) => {
                    (b.x, b.y) = (d.home, base);
                    let grown = match d.stage {
                        1 => f64::MAX,
                        2 => 60.0,
                        3 => 14.0,
                        _ => 25.0,
                    };
                    if now - d.since > grown {
                        d.stage = [1, 1, 0, 0][d.stage];
                        d.since = now;
                    }
                }
                _ => {}
            }
        }
        // the washing hangs under one wide window, and moves if that goes or
        // grows down to the meadow
        let height = w.h;
        let fits = |x: &Win| x.width >= LINE_MIN && x.bottom + 110.0 < height;
        let there = self
            .line_on
            .as_ref()
            .is_some_and(|a| w.win(a).is_some_and(fits));
        if !there {
            self.line_on = w
                .wins
                .iter()
                .filter(|x| fits(x))
                .max_by(|a, b| a.width.total_cmp(&b.width))
                .map(|x| x.addr.clone());
        }
    }

    pub(crate) fn splat(&mut self, w: &mut World, x: f32, y: f32, n: usize, what: usize, now: f64) {
        for _ in 0..n {
            self.flecks.push(Fleck {
                x: x + w.rng.range(-5.0, 5.0),
                y,
                vx: w.rng.normal(0.0, 55.0),
                vy: w.rng.range(-170.0, -50.0),
                born: now,
                life: w.rng.range(0.4, 0.8),
                what,
            });
        }
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let (vx, vy) = (w.rng.range(-240.0, 240.0), -w.rng.range(330.0, 470.0));
        let b = &mut w.bodies[i];
        match &mut b.kind {
            Kind::Bale(bb) => {
                bb.spin = vx / cs::BALE_R;
                b.vx = vx;
                b.vy = vy;
                b.support = None;
                b.fixed = true;
                for _ in 0..7 {
                    let (dx, vx, vy) = (
                        w.rng.range(-12.0, 12.0),
                        w.rng.normal(0.0, 90.0),
                        w.rng.range(-170.0, -40.0),
                    );
                    self.toss(&mut w.rng, x + dx, y - cs::BALE_R, vx, vy);
                }
            }
            Kind::Barn(k) => {
                let age = now - k.open_at;
                if age > BARN_OPEN {
                    k.open_at = now;
                    k.who = (k.who + 1) % cs::PEEKERS;
                } else if age > 0.6 {
                    k.open_at = now - BARN_OPEN + 0.3; // swing them shut again
                }
            }
            Kind::Picnic(k) => {
                if k.bites < cs::BITES {
                    k.bites += 1;
                    k.bite_at = now;
                    self.splat(w, x + 33.0 * K, y - 26.0 * K, 9, 1, now);
                }
            }
            Kind::Dandelion(d) => {
                let n = [0, 22, 11, 0][d.stage];
                if n > 0 {
                    d.stage = 3;
                    d.since = now;
                    self.puff_at(w, x, y - 35.0, n, 0.0);
                }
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
        let green = three(&cfg.meadow_color);
        let white = sp_.white;
        // the sky, behind the windows
        let wins: &[Win] = if cfg.behind() { &[] } else { &w.wins };
        for c in &self.clouds {
            let reg = sp_.get(&format!("cs-cloud:{}", c.v), || cs::cloud(c.v));
            f.behind(
                wins,
                Inst::natural(&reg, c.x - reg.w / 2.0, c.y).alpha(0.94),
            );
        }
        for b in &self.balloons {
            let reg = sp_.get(&format!("balloon:{}", b.scheme), || cs::balloon(b.scheme));
            let bob = (t * 0.6 + b.phase).sin() * 7.0;
            f.behind(wins, Inst::natural(&reg, b.x - reg.w / 2.0, b.y + bob));
        }
        // hay on the window tops
        f.litter = Some(sp_.get("hay-litter", cs::hay_litter));
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Hay, [0.0; 4], [0.0; 4]);
            }
        }
        self.draw_yard(w, sp_, f, now);
        if cfg.washing_line {
            self.draw_washing(w, sp_, f, now);
        }
        // the meadow itself
        let tile = sp_.get(&format!("meadow:{}", cfg.meadow_color), || {
            cs::meadow(green)
        });
        let mut x = 0.0;
        while x < w.w {
            f.front.push(Inst::natural(&tile, x, w.h - cs::MEADOW_H));
            x += cs::MEADOW_W;
        }
        if let Some(x) = self.puddle {
            let reg = sp_.get("puddle", cs::puddle);
            f.front.push(Inst::natural(
                &reg,
                x - reg.w / 2.0,
                w.h - FLOOR - reg.h * 0.45,
            ));
        }
        for b in &self.blooms {
            let reg = sp_.get(&format!("wild:{}", b.kind), || cs::wildflower(b.kind));
            let sway = (t * 1.1 + b.phase).sin() * 0.06 + self.puff * 0.16;
            let (rw, rh) = (reg.w * b.size, reg.h * b.size);
            f.front.push(Inst::pivot(
                &reg,
                b.x,
                w.h - 6.0,
                -rw / 2.0,
                -rh,
                rw,
                rh,
                sway,
            ));
        }
        // the picnic is spread out on top of the grass
        for b in &w.bodies {
            if let Kind::Picnic(k) = &b.kind {
                let n = k.bites;
                let reg = sp_.get(&format!("picnic:{n}"), || cs::picnic(n));
                f.front
                    .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h));
                if n > 0 && now - k.bite_at < 0.9 {
                    self.word(sp_, f, "munch!", b.x + 33.0 * K, b.y - reg.h - 12.0);
                }
            }
        }
        self.draw_folk(w, sp_, f, now);
        // a few blades in front of everybody's feet
        for k in 0..(w.w / 60.0) as usize + 1 {
            let v = k % 5;
            let reg = sp_.get(&format!("cs-tuft:{v}:{}", cfg.meadow_color), || {
                nt::tuft(v, green)
            });
            let x = k as f32 * 60.0 + (k as f32 * 37.0) % 41.0;
            let sway = (t * 1.3 + k as f32).sin() * 0.05 + self.puff * 0.2;
            let (rw, rh) = (reg.w * 0.72, reg.h * 0.72);
            f.front.push(Inst::pivot(
                &reg,
                x,
                w.h + 2.0,
                -rw / 2.0,
                -rh,
                rw,
                rh,
                sway,
            ));
        }
        // on the breeze
        let mask = cfg.mask_windows();
        for s in &self.straws {
            if mask && w.covered(s.x, s.y) {
                continue;
            }
            let reg = sp_.get(&format!("straw:{}", s.v), || cs::straw(s.v));
            f.front.push(Inst::pivot(
                &reg,
                s.x,
                s.y,
                -reg.w / 2.0,
                -reg.h / 2.0,
                reg.w,
                reg.h,
                s.rot,
            ));
        }
        let seed = three(&cfg.seed_color);
        let reg = sp_.get(&format!("seed:{}", cfg.seed_color), || cs::seed(seed));
        for s in &self.seeds {
            if mask && w.covered(s.x, s.y) {
                continue;
            }
            let tilt = (s.vx / 160.0).clamp(-0.9, 0.9) + (t * 1.2 + s.phase).sin() * 0.14;
            let (rw, rh) = (reg.w * s.size, reg.h * s.size);
            f.front
                .push(Inst::pivot(&reg, s.x, s.y, -rw / 2.0, -rh / 2.0, rw, rh, tilt).alpha(0.94));
        }
        for p in &self.flecks {
            let reg = sp_.get(&format!("fleck:{}", p.what), || cs::fleck(FLECKS[p.what]));
            let a = 1.0 - (now - p.born) as f32 / p.life;
            f.front
                .push(Inst::centered(&reg, p.x, p.y, 5.0, 5.0).alpha(a * 2.0));
        }
        for p in &w.debris {
            let a = if p.life >= 0.0 {
                (p.life * 2.0).min(1.0)
            } else {
                1.0
            };
            f.front.push(
                Inst::at(
                    &white,
                    p.x - p.size / 2.0,
                    p.y - p.size / 2.0,
                    p.size,
                    p.size * 0.6,
                )
                .tint([0.98, 0.84, 0.48, 1.0])
                .alpha(a),
            );
        }
    }

    /// Fence, windmill, barn, sunflowers and dandelions.
    fn draw_yard(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let base = w.h - FLOOR + 3.0;
        let fence = sp_.get("fence", cs::fence);
        let (fw, fh) = (fence.w * 0.8, fence.h * 0.8);
        for &(x, n) in &self.fences {
            for k in 0..n {
                f.front
                    .push(Inst::at(&fence, x + k as f32 * fw, base - fh + 1.0, fw, fh));
            }
        }
        if let Some(x) = self.mill {
            let reg = sp_.get("mill", cs::mill);
            let (l, top) = (x - reg.w / 2.0, base - reg.h + 2.0);
            f.front.push(Inst::natural(&reg, l, top));
            let sails = sp_.get("sails", cs::sails);
            f.front.push(Inst::pivot(
                &sails,
                l + cs::HUB.0 * K,
                top + cs::HUB.1 * K,
                -sails.w / 2.0,
                -sails.h / 2.0,
                sails.w,
                sails.h,
                self.sails,
            ));
        }
        for b in &w.bodies {
            if let Kind::Barn(k) = &b.kind {
                let age = now - k.open_at;
                let open = if !(0.0..=BARN_OPEN).contains(&age) {
                    0
                } else if !(0.2..=BARN_OPEN - 0.2).contains(&age) {
                    1
                } else {
                    2
                };
                let who = if open == 2 { k.who } else { 0 };
                let reg = sp_.get(&format!("barn:{open}:{who}"), || cs::barn(open, who));
                f.front
                    .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + 2.0));
                if open == 2 && age < 2.2 {
                    let txt = ["moo!", "oink!", "baa!"][who];
                    self.word(sp_, f, txt, b.x, b.y - reg.h - 10.0);
                }
            }
        }
        for s in &self.sunflowers {
            let look = s.look.round() as i32;
            let reg = sp_.get(&format!("sunflower:{look}"), || cs::sunflower(look));
            let sway = (t * 0.8 + s.phase).sin() * 0.035 + self.puff * 0.09;
            let (rw, rh) = (reg.w * s.size, reg.h * s.size);
            f.front.push(Inst::pivot(
                &reg,
                s.x,
                base + 2.0,
                -rw / 2.0,
                -rh,
                rw,
                rh,
                sway,
            ));
        }
        for b in &w.bodies {
            if let Kind::Dandelion(d) = &b.kind {
                let st = d.stage;
                let reg = sp_.get(&format!("dandelion:{st}"), || cs::dandelion(st));
                let grow = if st == 0 {
                    ((now - d.since) as f32 / 3.0).clamp(0.3, 1.0)
                } else {
                    1.0
                };
                let sway = (t * 1.0 + d.phase).sin() * 0.05 + self.puff * 0.14;
                f.front.push(Inst::pivot(
                    &reg,
                    b.x,
                    b.y + 2.0,
                    -reg.w / 2.0,
                    -reg.h * grow,
                    reg.w,
                    reg.h * grow,
                    sway,
                ));
            }
        }
    }

    fn draw_washing(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        // under a window, or on two posts of its own in the meadow
        let win = self.line_on.as_ref().and_then(|a| w.win(a));
        let (x0, y0) = match (win, self.posts) {
            (Some(win), _) => ((win.left + win.right - LINE_SPAN) / 2.0, win.bottom + 1.0),
            (None, Some(x)) => (x - LINE_SPAN / 2.0, w.h - FLOOR - 62.0),
            _ => return,
        };
        let t = now as f32;
        let (line, pegs) = washing_line(x0, y0);
        let white = sp_.white;
        if win.is_none() {
            let foot = w.h - FLOOR + 4.0;
            for x in [x0, x0 + LINE_SPAN] {
                // a post with a little crossbar, dark edge first
                f.line(
                    &white,
                    (x, y0 - 7.0),
                    (x, foot),
                    6.4,
                    [0.34, 0.22, 0.13, 1.0],
                );
                f.line(
                    &white,
                    (x - 9.4, y0),
                    (x + 9.4, y0),
                    5.4,
                    [0.34, 0.22, 0.13, 1.0],
                );
                f.line(
                    &white,
                    (x, y0 - 6.0),
                    (x, foot),
                    4.0,
                    [0.66, 0.47, 0.29, 1.0],
                );
                f.line(
                    &white,
                    (x - 8.2, y0),
                    (x + 8.2, y0),
                    3.0,
                    [0.74, 0.55, 0.35, 1.0],
                );
            }
        }
        for seg in line.windows(2) {
            f.line(&white, seg[0], seg[1], 1.4, [0.55, 0.42, 0.3, 0.95]);
        }
        for (k, &(x, y)) in pegs.iter().enumerate() {
            let reg = sp_.get(&format!("washing:{k}"), || cs::laundry(k));
            let sway = (t * 1.6 + k as f32 * 0.9).sin() * 0.07
                + self.puff * (0.32 + 0.14 * (t * 7.0 + k as f32).sin());
            let s = 0.8;
            f.front.push(Inst::pivot(
                &reg,
                x,
                y - 2.0,
                -reg.w * s / 2.0,
                0.0,
                reg.w * s,
                reg.h * s,
                -sway,
            ));
        }
    }

    pub(crate) fn word(&self, sp_: &mut Sprites, f: &mut Frame, txt: &str, x: f32, y: f32) {
        let reg = sp_.get(&format!("cword:{txt}"), || {
            crate::sprites::text::word(txt, 12.0, (1.0, 0.98, 0.92))
        });
        f.front.push(Inst::natural(&reg, x - reg.w / 2.0, y));
    }
}

/// Only windows this wide get the washing.
const LINE_MIN: f32 = 420.0;

const LINE_SPAN: f32 = 250.0;

/// The washing line and its pegs, strung from its left end.
fn washing_line(x0: f32, y0: f32) -> (super::spring::Pts, super::spring::Pts) {
    let at = |u: f32| (x0 + LINE_SPAN * u, y0 + 12.0 * 4.0 * u * (1.0 - u));
    let line = (0..=16).map(|i| at(i as f32 / 16.0)).collect();
    let n = cs::LAUNDRY;
    let pegs = (0..n).map(|k| at((k as f32 + 0.5) / n as f32)).collect();
    (line, pegs)
}

/// A seed anywhere, or (given the wind's direction) just blowing in.
fn new_seed(r: &mut Rng, width: f32, height: f32, entering: Option<f32>) -> Seed {
    let (mut x, mut y) = (r.range(0.0, width), r.range(10.0, height - 60.0));
    if let Some(dir) = entering {
        if r.chance(0.55) {
            x = if dir > 0.0 { -30.0 } else { width + 30.0 };
            y = r.range(0.0, height * 0.8);
        } else {
            y = -30.0;
        }
    }
    Seed {
        x,
        y,
        vx: 0.0,
        vy: 0.0,
        par: r.range(0.5, 1.25),
        phase: r.range(0.0, TAU),
        size: r.range(0.6, 1.0),
    }
}

fn add_bale(w: &mut World) {
    // not on top of the picnic or in front of the barn doors
    let mut x = 0.0;
    for _ in 0..20 {
        x = w.rng.range(160.0, (w.w - 160.0).max(161.0));
        let clear = |b: &super::core::Body| match b.kind {
            Kind::Picnic(_) | Kind::Barn(_) | Kind::Bale(_) => (b.x - x).abs() > 110.0,
            _ => true,
        };
        if w.bodies.iter().all(clear) {
            break;
        }
    }
    let b = BeachBall {
        rot: 0.0,
        spin: 0.0,
    };
    let id = w.add_body(x, w.h * 0.6, vec![cs::BALE_R], Kind::Bale(b));
    if let Some(i) = w.body_index(id) {
        w.bodies[i].fixed = true;
    }
}

// ───────────── controller ─────────────

pub struct CountryCtl {
    last_move: f64,
    circle: CircleDetector,
    last_whirl: f64,
}

impl CountryCtl {
    pub fn new(_cfg: &Config) -> CountryCtl {
        CountryCtl {
            last_move: 0.0,
            circle: CircleDetector::default(),
            last_whirl: -1e9,
        }
    }

    pub fn on_cursor(
        &mut self,
        mons: &mut [Monitor],
        _cfg: &Config,
        now: f64,
        cur: Option<(f32, f32)>,
        dragging: bool,
        moving: bool,
    ) {
        if moving || self.last_move == 0.0 {
            self.last_move = now;
        }
        let resting = cur.is_some() && now - self.last_move > 1.5 && !dragging;
        for m in mons.iter_mut() {
            m.world.cursor_rest = if resting { m.world.cursor_now } else { None };
        }
        let Some(c) = cur else { return };
        if dragging {
            self.circle.reset();
            return;
        }
        if let Some((gx, gy, _)) = self.circle.feed(now, c.0, c.1)
            && now - self.last_whirl > CIRCLE_WINDOW
        {
            self.last_whirl = now;
            for m in mons.iter_mut().filter(|m| !m.world.hidden) {
                let (lx, ly) = (gx - m.gx, gy - m.gy);
                if lx < 0.0 || ly < 0.0 || lx >= m.world.w || ly >= m.world.h {
                    continue;
                }
                if let ModeSim::Country(s) = &mut m.sim {
                    s.whirl(&mut m.world, lx, ly, now);
                }
                break;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::config::ModeKind;

    /// A quiet meadow: one window, and nobody about.
    pub(crate) fn setup() -> (World, CountrySim, Config) {
        let mut cfg = Config::defaults(ModeKind::Country);
        cfg.calf = false;
        cfg.lambs = 0;
        cfg.hen = false;
        cfg.chicks = 0;
        cfg.piglet = false;
        cfg.mouse = false;
        cfg.ladybugs = 0;
        cfg.dragonflies = 0;
        cfg.swallows = 0;
        cfg.hay_bales = false;
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
        add_win(&mut w, "w", 100.0, 300.0, 1700.0, 800.0);
        let s = CountrySim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    pub(crate) fn add_win(w: &mut World, a: &str, left: f32, base: f32, width: f32, h: f32) {
        w.wins.push(Win {
            addr: a.into(),
            left,
            base,
            width,
            right: left + width,
            bottom: base + h,
        });
        w.piles
            .insert(a.into(), super::super::core::Pile::new(width, 14.0));
        w.alive.insert(a.into());
    }

    pub(crate) fn run(w: &mut World, s: &mut CountrySim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, cfg.wind, *t);
        }
    }

    fn id_of(w: &World, f: impl Fn(&Kind) -> bool) -> BodyId {
        w.bodies.iter().find(|b| f(&b.kind)).expect("a body").id
    }

    #[test]
    fn hay_lands_on_windows_wipes_off_and_shakes_out() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.density = 3.0;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 90.0);
        assert!(w.piles["w"].max() > 0.5, "{}", w.piles["w"].max());
        assert_eq!(w.ground.max(), 0.0, "the meadow stays a meadow");
        let before: f32 = w.piles["w"].h.iter().sum();
        let r = cfg.brush_radius;
        for k in 0..170 {
            let x = 100.0 + k as f32 * 10.0;
            s.wipe(&mut w, (x, 296.0), (x + 10.0, 296.0), 1.0 / 60.0, r);
        }
        let after: f32 = w.piles["w"].h.iter().sum();
        assert!(after < before * 0.3, "wiped: {before} -> {after}");
        s.straws.clear();
        s.shaken(&mut w, &[(400.0, 300.0, 40.0), (500.0, 300.0, 40.0)]);
        assert!(!s.straws.is_empty(), "shaking a window throws hay");
    }

    #[test]
    fn clicking_puffs_bites_and_opens() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 100.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        let seeds = s.seeds.len();
        let d = id_of(&w, |k| matches!(k, Kind::Dandelion(_)));
        s.on_click(&mut w, d, t);
        assert!(s.seeds.len() > seeds + 10, "a puff of fluff");
        let bare = s.seeds.len();
        s.on_click(&mut w, d, t);
        assert_eq!(s.seeds.len(), bare, "nothing left to puff");

        let p = id_of(&w, |k| matches!(k, Kind::Picnic(_)));
        let bites = |w: &World| match &w.bodies[w.body_index(p).unwrap()].kind {
            Kind::Picnic(k) => k.bites,
            _ => unreachable!(),
        };
        for n in 1..=cs::BITES + 2 {
            s.on_click(&mut w, p, t);
            assert_eq!(bites(&w), n.min(cs::BITES));
        }
        run(&mut w, &mut s, &cfg, &mut t, 25.0);
        assert_eq!(bites(&w), 0, "a fresh slice");

        let b = id_of(&w, |k| matches!(k, Kind::Barn(_)));
        let barn = |w: &World| match &w.bodies[w.body_index(b).unwrap()].kind {
            Kind::Barn(k) => (k.open_at, k.who),
            _ => unreachable!(),
        };
        let was = barn(&w);
        s.on_click(&mut w, b, t);
        assert_eq!(barn(&w).0, t, "the doors open");
        assert_ne!(barn(&w).1, was.1, "somebody new is home");
    }

    #[test]
    fn a_circle_whirls_the_fluff() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 5.0;
        s.whirl(&mut w, 1700.0, 700.0, t);
        assert!(w.events.contains(&Event::Sparkle));
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        // it goes round: plenty of seeds moving both ways near the middle
        let near: Vec<f32> = s
            .seeds
            .iter()
            .filter(|p| (p.x - 1700.0).hypot(p.y - 700.0) < 260.0)
            .map(|p| p.vx)
            .collect();
        assert!(near.len() >= 8, "{}", near.len());
        assert!(near.iter().any(|v| *v > 20.0) && near.iter().any(|v| *v < -20.0));
    }

    #[test]
    fn the_yard_is_laid_out_without_overlaps() {
        for (width, height) in [(3440.0, 1440.0), (1080.0, 1920.0)] {
            for _ in 0..40 {
                let cfg = Config::defaults(ModeKind::Country);
                let mut w = World::new("M", width, height, &cfg);
                let s = CountrySim::new(&mut w, &cfg);
                let mut at: Vec<(f32, f32)> = w
                    .bodies
                    .iter()
                    .filter_map(|b| match b.kind {
                        Kind::Barn(_) => Some((b.x, 59.0)),
                        Kind::Picnic(_) => Some((b.x, 47.0)),
                        _ => None,
                    })
                    .collect();
                at.extend(s.mill.map(|x| (x, 52.0)));
                let want = if width < NARROW { 2 } else { 3 };
                assert!(at.len() <= want, "{} big things on {width}", at.len());
                for (i, a) in at.iter().enumerate() {
                    for b in &at[..i] {
                        assert!((a.0 - b.0).abs() >= a.1 + b.1, "{a:?} on top of {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn everything_in_the_yard_can_be_switched_off() {
        let (_, _, mut cfg) = setup();
        cfg.barn = false;
        cfg.picnic = false;
        cfg.windmill = false;
        cfg.dandelions = false;
        cfg.sunflowers = false;
        cfg.washing_line = false;
        cfg.balloons = false;
        cfg.summer_clouds = false;
        let mut w = World::new("M", 3440.0, 1440.0, &cfg);
        let mut s = CountrySim::new(&mut w, &cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 120.0);
        assert!(w.bodies.is_empty(), "{:?}", w.bodies.len());
        assert!(s.mill.is_none() && s.posts.is_none() && s.sunflowers.is_empty());
        assert!(s.clouds.is_empty() && s.balloons.is_empty());
    }

    #[test]
    fn balloons_drift_across_and_leave() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.balloons = false;
        s.launch_balloon(&mut w, 14.0);
        let x0 = s.balloons[0].x;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        assert!(s.balloons[0].x > x0 + 100.0);
        run(&mut w, &mut s, &cfg, &mut t, 260.0);
        assert!(s.balloons.is_empty(), "gone off the far side");
    }

    #[test]
    fn the_washing_moves_when_its_window_closes() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert_eq!(s.line_on.as_deref(), Some("w"));
        add_win(&mut w, "v", 1900.0, 500.0, 900.0, 500.0);
        w.wins.retain(|x| x.addr != "w");
        w.alive.remove("w");
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert_eq!(s.line_on.as_deref(), Some("v"));
        // no room under it any more: the washing goes on its posts
        w.wins[0].bottom = 1428.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert_eq!(s.line_on, None);
        assert!(s.posts.is_some());
    }
}
