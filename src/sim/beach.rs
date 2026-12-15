//! Coastal summer: a strip of sand along the bottom with the sea washing up
//! it, sea-spray glints drifting on the breeze, gusts of sand that slowly
//! drift onto window tops, sandcastles, a beach ball to fling about, a
//! sailboat on the horizon and kites overhead. Now and then a big wave rolls
//! further up the sand. The beach folk live in `beachfolk.rs`.

use super::core::{Body, BodyId, World, move_along};
use super::kinds::{BeachBall, Castle, Kind, Kite};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sprites::{Sprites, beach as bs, night as nt};
use crate::util::rgb;
use std::f32::consts::{PI, TAU};

/// How far the ground sits above the bottom edge: critters stand on the sand.
pub const FLOOR: f32 = 16.0;
/// The sea along the very bottom of the screen.
pub const WATER: f32 = 12.0;
/// Sandcastles stand a little further up the beach than the walkers.
pub const CASTLE_Y: f32 = 23.0;
/// Spray glints per 3440x1440 screen at density 1.
const GLINTS: f32 = 46.0;
const SWASH_STEP: f32 = 210.0;
const SWASH_W: f32 = 300.0;
pub const BALL_R: f32 = 15.0;
const BALL_G: f32 = 720.0;
const BIG_LEN: f32 = 4.5;
const CASTLE_EXT: [f32; 4] = [-26.0, -50.0, 52.0, 50.0];
pub const KITE_EXT: [f32; 4] = [-16.0, -20.0, 32.0, 40.0];
const GRAINS_MAX: usize = 1600;

struct Glint {
    x: f32,
    y: f32,
    par: f32,
    phase: f32,
    size: f32,
}

pub(crate) struct Grain {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    seed: f32,
    lander: bool,
}

struct Gust {
    y: f32,
    half: f32,
    until: f64,
}

pub(crate) struct Swash {
    pub x: f32,
    w: f32,
    phase: f32,
    period: f32,
    pub amp: f32,
    /// How far up the sand is still wet.
    wet: f32,
    reach: f32,
    advancing: bool,
}

struct Boat {
    x: f32,
    dir: f32,
    speed: f32,
    phase: f32,
}

pub(crate) struct Nest {
    pub x: f32,
    pub hatch_at: f64,
    pub n: usize,
}

struct Drop {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f64,
    life: f32,
}

pub struct BeachSim {
    glints: Vec<Glint>,
    sea_glints: Vec<(f32, f32, f32)>,
    pub(crate) grains: Vec<Grain>,
    gust: Option<Gust>,
    next_gust: f64,
    pub(crate) swashes: Vec<Swash>,
    /// When the last big wave started, and which way it rolls.
    pub big_at: f64,
    big_dir: f32,
    boat: Option<Boat>,
    next_boat: f64,
    pub(crate) nest: Option<Nest>,
    pub(crate) next_nest: f64,
    drops: Vec<Drop>,
    spawned: bool,
    /// The latest `now` seen by `step`.
    clock: f64,
}

/// 0..1 of a wave's reach through its cycle: a quick run up, a slow slide back.
fn swash_shape(u: f32) -> f32 {
    if u < 0.3 {
        (u / 0.3 * PI / 2.0).sin()
    } else {
        ((u - 0.3) / 0.7 * PI / 2.0).cos()
    }
}

impl BeachSim {
    pub fn new(w: &mut World, cfg: &Config) -> BeachSim {
        w.floor = FLOOR;
        let n = ((w.w * w.h / (3440.0 * 1440.0) * GLINTS * cfg.density).round() as usize).max(4);
        let r = &mut w.rng;
        let glints = (0..n)
            .map(|_| Glint {
                x: r.range(0.0, w.w),
                y: r.range(20.0, w.h - 50.0),
                par: r.range(0.4, 1.2),
                phase: r.range(0.0, TAU),
                size: r.range(5.0, 10.0),
            })
            .collect();
        let sea_glints = (0..(w.w / 55.0) as usize)
            .map(|_| {
                (
                    r.range(0.0, w.w),
                    w.h - r.range(1.5, WATER - 2.0),
                    r.range(0.0, TAU),
                )
            })
            .collect();
        let mut swashes = vec![];
        let mut x = -SWASH_W * 0.4;
        while x < w.w {
            swashes.push(Swash {
                x,
                w: SWASH_W * r.range(0.9, 1.1),
                phase: r.range(0.0, 1.0),
                period: r.range(6.0, 9.5),
                amp: r.range(5.0, 11.0),
                wet: 0.0,
                reach: 0.0,
                advancing: false,
            });
            x += SWASH_STEP * r.range(0.85, 1.15);
        }
        BeachSim {
            glints,
            sea_glints,
            grains: vec![],
            gust: None,
            next_gust: 0.0,
            swashes,
            big_at: -1e9,
            big_dir: 1.0,
            boat: None,
            next_boat: 0.0,
            nest: None,
            next_nest: 0.0,
            drops: vec![],
            spawned: false,
            clock: 0.0,
        }
    }

    /// Screen y of the sea's edge at x right now.
    pub fn water_line(&self, w: &World, x: f32) -> f32 {
        let reach = self
            .swashes
            .iter()
            .filter(|s| x >= s.x && x < s.x + s.w)
            .map(|s| s.reach)
            .fold(0.0, f32::max);
        w.h - WATER - reach
    }

    /// Extra reach of the big wave at x (it rolls in from one side).
    fn big_extra(&self, x: f32, width: f32, now: f64) -> f32 {
        let age = (now - self.big_at) as f32;
        if !(0.0..BIG_LEN + 2.0).contains(&age) {
            return 0.0;
        }
        let xn = (x / width.max(1.0)).clamp(0.0, 1.0);
        let lag = if self.big_dir > 0.0 { xn } else { 1.0 - xn } * 1.6;
        let la = age - lag;
        if (0.0..BIG_LEN).contains(&la) {
            30.0 * (la / BIG_LEN * PI).sin()
        } else {
            0.0
        }
    }

    /// Is a big wave rolling in right now?
    pub fn big_wave_on(&self, now: f64) -> bool {
        ((now - self.big_at) as f32) < BIG_LEN + 1.6
    }

    pub fn big_wave(&mut self, w: &mut World, now: f64) {
        self.big_at = now;
        self.big_dir = w.rng.sign();
        w.events.push(Event::BigWave);
        log::info!("big wave");
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        w.floor = FLOOR;
        self.clock = now;
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            if cfg.sandcastles {
                self.build_castles(w, now);
            }
            if cfg.beach_ball {
                add_ball(w);
            }
            self.spawn_folk(w, cfg, now);
            self.next_boat = now + w.rng.range(15.0, 60.0) as f64;
            self.next_nest = now + w.rng.range(30.0, 80.0) as f64;
            self.next_gust = now + w.rng.range(1.0, 4.0) as f64;
        }
        self.step_glints(w, cfg, dt, wind, t);
        self.step_sand(w, cfg, dt, wind, now);
        self.step_sea(w, dt, now);
        self.step_castles(w, cfg, dt, now);
        self.step_boat(w, cfg, dt, now);
        step_kites(w, dt, now);
        step_ball(w, dt);
        self.folk(w, cfg, now, dt);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
        for p in w.piles.values_mut() {
            p.settle();
        }
    }

    fn step_glints(&mut self, w: &mut World, cfg: &Config, dt: f32, wind: f32, t: f32) {
        let k = cfg.fall_speed.max(0.05);
        for g in &mut self.glints {
            g.x += (wind * 1.6 * g.par + (t * 0.7 + g.phase).sin() * 6.0) * k * dt;
            g.y += (t * 0.9 + g.phase * 1.3).cos() * 7.0 * k * dt;
            if g.x < -20.0 {
                g.x += w.w + 40.0;
            } else if g.x > w.w + 20.0 {
                g.x -= w.w + 40.0;
            }
            g.y = g.y.clamp(10.0, w.h - 45.0);
        }
    }

    fn step_sand(&mut self, w: &mut World, cfg: &Config, dt: f32, wind: f32, now: f64) {
        let fall = cfg.fall_speed.max(0.05);
        let dir = if wind.abs() > 1.0 { wind.signum() } else { 1.0 };
        let density = cfg.density.max(0.0);
        if now >= self.next_gust {
            self.next_gust = now + w.rng.range(7.0, 16.0) as f64 / density.clamp(0.3, 3.0) as f64;
            let half = w.rng.range(60.0, 150.0);
            self.gust = Some(Gust {
                y: w.rng.range(0.1, 0.75) * w.h,
                half,
                until: now + w.rng.range(2.5, 4.5) as f64,
            });
            if half > 125.0 {
                w.events.push(Event::Gust);
            }
        }
        if self.gust.as_ref().is_some_and(|g| now > g.until) {
            self.gust = None;
        }
        let edge = if dir > 0.0 { -10.0 } else { w.w + 10.0 };
        let speed = (0.6 + wind.abs() / 40.0).min(2.5) * fall;
        let spawn = |w: &mut World, y: f32, grains: &mut Vec<Grain>| {
            grains.push(Grain {
                x: edge,
                y,
                vx: dir * w.rng.range(220.0, 380.0) * speed,
                vy: w.rng.range(-15.0, 25.0),
                seed: w.rng.range(0.0, TAU),
                lander: w.rng.chance(0.5),
            });
        };
        // a light trickle all the time, and a stream in a gust
        if w.rng.chance(dt * 5.0 * density) {
            let y = w.rng.range(0.1, 0.85) * w.h;
            spawn(w, y, &mut self.grains);
        }
        if let Some(g) = &self.gust {
            let want = 140.0 * density * dt + w.rng.f();
            for _ in 0..want as usize {
                let y = g.y + w.rng.normal(0.0, g.half * 0.5);
                spawn(w, y, &mut self.grains);
            }
        }
        if self.grains.len() > GRAINS_MAX {
            let extra = self.grains.len() - GRAINS_MAX;
            self.grains.drain(..extra);
        }
        let amt = 6.0 * cfg.accumulation_rate * cfg.time_scale;
        let tf = now as f32;
        let beach = w.h - bs::SAND_H + 6.0;
        let width = w.w;
        let wins = &w.wins;
        let piles = &mut w.piles;
        self.grains.retain_mut(|g| {
            let oy = g.y;
            g.vy = (g.vy + 12.0 * dt).min(60.0);
            g.x += g.vx * dt;
            g.y += (g.vy + (tf * 3.0 + g.seed).sin() * 22.0) * dt;
            if g.lander && amt > 0.0 {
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
            g.y < beach && g.x > -40.0 && g.x < width + 40.0
        });
    }

    fn step_sea(&mut self, w: &mut World, dt: f32, now: f64) {
        let width = w.w;
        let big = self.big_wave_on(now);
        let mut extras = vec![];
        for s in &self.swashes {
            extras.push(self.big_extra(s.x + s.w / 2.0, width, now));
        }
        for (s, extra) in self.swashes.iter_mut().zip(extras) {
            let u = ((now as f32 / s.period) + s.phase).fract();
            let r = s.amp * swash_shape(u) + extra;
            s.advancing = r > s.reach + 0.01;
            s.reach = r;
            s.wet = (s.wet - dt * 1.2).max(r);
        }
        // a big wave throws spray where it breaks
        if big {
            let n = (40.0 * dt + w.rng.f()) as usize;
            for _ in 0..n {
                let x = w.rng.range(0.0, w.w);
                let age = (now - self.big_at) as f32;
                if self.big_extra(x, width, now) < 6.0 || age > BIG_LEN + 1.0 {
                    continue;
                }
                let y = self.water_line(w, x);
                self.drops.push(Drop {
                    x,
                    y,
                    vx: w.rng.normal(0.0, 40.0),
                    vy: w.rng.range(-170.0, -60.0),
                    born: now,
                    life: w.rng.range(0.5, 0.9),
                });
            }
        }
        self.drops.retain(|d| ((now - d.born) as f32) < d.life);
        for d in &mut self.drops {
            d.vy += 500.0 * dt;
            d.x += d.vx * dt;
            d.y += d.vy * dt;
        }
        // hatchlings: a nest wiggles, then they pop out
        if let Some(n) = &self.nest
            && now >= n.hatch_at
        {
            let (x, k) = (n.x, n.n);
            self.nest = None;
            self.hatch(w, x, k, now);
        }
    }

    pub(crate) fn splash(&mut self, w: &mut World, x: f32, y: f32, n: usize, now: f64) {
        for _ in 0..n {
            self.drops.push(Drop {
                x: x + w.rng.range(-4.0, 4.0),
                y,
                vx: w.rng.normal(0.0, 45.0),
                vy: w.rng.range(-150.0, -60.0),
                born: now,
                life: w.rng.range(0.4, 0.8),
            });
        }
    }

    // ── sandcastles ──

    fn castle_spot(&self, w: &mut World, others: &[f32]) -> f32 {
        let mut best = w.rng.range(120.0, (w.w - 120.0).max(121.0));
        for _ in 0..12 {
            let x = w.rng.range(120.0, (w.w - 120.0).max(121.0));
            if others.iter().all(|o| (o - x).abs() > 320.0) {
                best = x;
                break;
            }
        }
        best
    }

    fn build_castles(&mut self, w: &mut World, now: f64) {
        let n = ((w.w / 1700.0).round() as usize).clamp(1, 2);
        let mut xs: Vec<f32> = vec![];
        for _ in 0..n {
            let x = self.castle_spot(w, &xs);
            xs.push(x);
            let c = Castle {
                stage: w.rng.range(0.0, 3.0),
                deco: w.rng.below(bs::CASTLE_DECOS),
                crumble: None,
                regrow_at: now,
                seed: w.rng.below(1000) as u64,
            };
            let id = w.add_body(x, w.h - CASTLE_Y, vec![14.0], Kind::Castle(c));
            if let Some(i) = w.body_index(id) {
                w.bodies[i].fixed = true;
                w.bodies[i].extent = Some(CASTLE_EXT);
            }
        }
    }

    /// Knock a sandcastle down: it slumps into a heap of sand.
    pub(crate) fn crumble(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let Kind::Castle(c) = &mut w.bodies[i].kind else {
            return;
        };
        if c.crumble.is_some() || now < c.regrow_at {
            return;
        }
        let tall = 12.0 + c.stage * 10.0;
        c.crumble = Some(now);
        for _ in 0..(8.0 + c.stage * 6.0) as usize {
            let (dx, dy) = (w.rng.range(-22.0, 22.0), w.rng.range(0.0, tall));
            let (vx, vy) = (w.rng.normal(0.0, 50.0), w.rng.range(-60.0, 10.0));
            let size = w.rng.range(2.0, 3.4);
            let life = w.rng.range(0.5, 1.0);
            w.add_debris(x + dx, y - dy, vx, vy, size, life);
        }
    }

    fn step_castles(&mut self, w: &mut World, cfg: &Config, dt: f32, now: f64) {
        let ground = w.h - CASTLE_Y;
        let xs: Vec<f32> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Castle(_)))
            .map(|b| b.x)
            .collect();
        let mut flood = vec![];
        let mut moves = vec![];
        for b in w.bodies.iter_mut() {
            let id = b.id;
            let Kind::Castle(c) = &mut b.kind else {
                continue;
            };
            if !b.dragging {
                b.y = ground;
                b.x = b.x.clamp(40.0, (w.w - 40.0).max(41.0));
            }
            if let Some(t0) = c.crumble {
                if now - t0 > 1.3 {
                    c.crumble = None;
                    c.stage = 0.0;
                    c.deco = (c.deco + 1) % bs::CASTLE_DECOS;
                    c.regrow_at = now + 6.0 + (id % 7) as f64 * 3.0;
                    b.hidden = true;
                    moves.push(id);
                }
                continue;
            }
            b.hidden = now < c.regrow_at;
            if b.hidden {
                continue;
            }
            c.stage = (c.stage + dt * cfg.time_scale / 55.0).min(3.0);
            flood.push((id, b.x, b.y));
        }
        for id in moves {
            let others: Vec<f32> = xs.clone();
            let x = self.castle_spot(w, &others);
            if let Some(i) = w.body_index(id) {
                w.bodies[i].x = x;
            }
        }
        for (id, x, y) in flood {
            if self.water_line(w, x) < y - 3.0 {
                self.crumble(w, id, now);
            }
        }
    }

    // ── sailboat ──

    fn step_boat(&mut self, w: &mut World, cfg: &Config, dt: f32, now: f64) {
        if let Some(b) = &mut self.boat {
            b.x += b.dir * b.speed * dt;
            if b.x < -80.0 || b.x > w.w + 80.0 {
                self.boat = None;
                self.next_boat = now + w.rng.range(120.0, 300.0) as f64;
            }
        } else if cfg.sailboat && now >= self.next_boat {
            let dir = w.rng.sign();
            self.boat = Some(Boat {
                x: if dir > 0.0 { -60.0 } else { w.w + 60.0 },
                dir,
                speed: w.rng.range(24.0, 38.0),
                phase: w.rng.range(0.0, TAU),
            });
        }
    }

    // ── kites ──

    /// Send a kite across the top of the screen.
    pub fn launch_kite(&mut self, w: &mut World, wind: f32) {
        let dir = if wind.abs() > 1.0 {
            wind.signum()
        } else {
            w.rng.sign()
        };
        let k = Kite {
            scheme: w.rng.below(bs::KITE_SCHEMES),
            vx: dir * w.rng.range(55.0, 90.0),
            base_y: w.rng.range(0.07, 0.22) * w.h,
            phase: w.rng.range(0.0, TAU),
            loop_at: -1e9,
            loop_from: (0.0, 0.0),
        };
        let x = if dir > 0.0 { -40.0 } else { w.w + 40.0 };
        let y = k.base_y;
        let id = w.add_body(x, y, vec![12.0], Kind::Kite(k));
        if let Some(i) = w.body_index(id) {
            w.bodies[i].fixed = true;
            w.bodies[i].extent = Some(KITE_EXT);
        }
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let (vy, vx) = (-w.rng.range(520.0, 700.0), w.rng.range(-220.0, 220.0));
        let b = &mut w.bodies[i];
        match &mut b.kind {
            Kind::BeachBall(bb) => {
                bb.spin = vx / BALL_R;
                b.vx = vx;
                b.vy = vy;
                b.support = None;
                b.fixed = true;
            }
            Kind::Castle(c) => {
                if c.crumble.is_none() {
                    c.deco = (c.deco + 1) % bs::CASTLE_DECOS;
                    w.sparkle(x, y - 30.0, 6.0, 8);
                }
            }
            Kind::Kite(k) => {
                if now - k.loop_at > 1.4 {
                    k.loop_at = now;
                    k.loop_from = (x, y);
                }
            }
            _ => self.folk_click(w, id, now),
        }
    }

    // ── drawing ──

    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let nowf = now as f32;
        let three = |c: &str| {
            let v = rgb(c);
            (v[0], v[1], v[2])
        };
        let sand = three(&cfg.sand_color);
        let waters: Vec<(f32, f32, f32)> = cfg.water_colors.iter().map(|c| three(c)).collect();
        let deep = waters.last().copied().unwrap_or((0.12, 0.55, 0.68));
        // sand drifting on window tops
        f.litter = Some(sp_.get(&format!("sand-litter:{}", cfg.sand_color), || {
            bs::sand_litter(sand)
        }));
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Sand, [0.0; 4], [0.0; 4]);
            }
        }
        // kites, up in the sky
        for b in &w.bodies {
            if let Kind::Kite(k) = &b.kind {
                draw_kite(f, sp_, b, k, nowf);
            }
        }
        // the beach
        let tile = sp_.get(&format!("sand:{}", cfg.sand_color), || bs::sand_tile(sand));
        let mut x = 0.0;
        while x < w.w {
            f.back.push(Inst::natural(&tile, x, w.h - bs::SAND_H));
            x += bs::SAND_W - 1.0;
        }
        let wet = sp_.get("wet-band", bs::wet_band);
        let wet_c = [sand.0 * 0.72, sand.1 * 0.62, sand.2 * 0.5, 1.0];
        for s in &self.swashes {
            if s.wet < 0.5 {
                continue;
            }
            let top = w.h - WATER - s.wet - 4.0;
            f.back.push(
                Inst::at(&wet, s.x + 10.0, top, s.w - 20.0, w.h - top)
                    .tint(wet_c)
                    .alpha(0.4),
            );
        }
        if let Some(n) = &self.nest {
            let reg = sp_.get("nest", bs::nest);
            let wob = if n.hatch_at - now < 5.0 {
                (nowf * 18.0).sin() * 0.12
            } else {
                0.0
            };
            f.back.push(Inst::pivot(
                &reg,
                n.x,
                w.h - CASTLE_Y + 2.0,
                -reg.w / 2.0,
                -reg.h,
                reg.w,
                reg.h,
                wob,
            ));
        }
        for b in &w.bodies {
            let Kind::Castle(c) = &b.kind else { continue };
            if b.hidden {
                continue;
            }
            let stage = (c.stage as usize).min(3);
            let (deco, seed) = (c.deco, c.seed);
            let reg = sp_.get(&format!("castle:{stage}:{deco}:{seed}"), || {
                bs::castle(stage, deco, seed)
            });
            let (sy, a) = match c.crumble {
                Some(t0) => {
                    let k = ((now - t0) as f32 / 1.3).min(1.0);
                    (1.0 - k * 0.85, 1.0 - k * k)
                }
                None => (1.0, 1.0),
            };
            let sx = 1.0 + (1.0 - sy) * 0.4;
            f.back.push(
                Inst::pivot(
                    &reg,
                    b.x,
                    b.y + 2.0,
                    -reg.w * sx / 2.0,
                    -reg.h * sy,
                    reg.w * sx,
                    reg.h * sy,
                    0.0,
                )
                .alpha(a),
            );
        }
        // out on the water: the sailboat
        if let Some(bt) = &self.boat {
            let reg = sp_.get("boat", bs::boat);
            let bob = (nowf * 1.6 + bt.phase).sin();
            let mut inst = Inst::pivot(
                &reg,
                bt.x,
                w.h - 3.0 + bob * 1.2,
                -reg.w / 2.0,
                -reg.h,
                reg.w,
                reg.h,
                bob * 0.05,
            );
            if bt.dir < 0.0 {
                inst = inst.flipped();
            }
            f.front.push(inst);
        }
        self.draw_folk(w, sp_, f, now);
        // the sea, washing up over everyone's toes
        let white = sp_.white;
        f.front.push(
            Inst::at(&white, 0.0, w.h - WATER + 4.0, w.w, WATER)
                .tint([deep.0, deep.1, deep.2, 1.0])
                .alpha(0.85),
        );
        let cols_key = cfg.water_colors.join(",");
        let swash = sp_.get(&format!("swash:{cols_key}"), || bs::swash(&waters));
        let foam = sp_.get("foam", bs::foam);
        for s in &self.swashes {
            let top = w.h - WATER - s.reach;
            f.front
                .push(Inst::at(&swash, s.x, top - 3.0, s.w, w.h - top + 3.0));
            let a = if s.advancing { 1.0 } else { 0.7 };
            f.front
                .push(Inst::at(&foam, s.x + 8.0, top - 5.0, s.w - 16.0, bs::FOAM_H).alpha(a));
        }
        let tw = sp_.get("beach-twinkle", || nt::twinkle((1.0, 1.0, 0.95)));
        for &(x, y, ph) in &self.sea_glints {
            if y < self.water_line(w, x) + 2.0 {
                continue;
            }
            let l = ((nowf * 2.3 + ph).sin() * 0.5 + 0.5).powi(6);
            if l > 0.05 {
                let s = 4.0 + 6.0 * l;
                f.front.push(Inst::centered(&tw, x, y, s, s).alpha(l));
            }
        }
        // the breeze: sand grains and spray glints
        let mask = cfg.mask_windows();
        let grain = sp_.get(&format!("grain:{}", cfg.sand_color), || bs::grain(sand));
        for g in &self.grains {
            if mask && w.covered(g.x, g.y) {
                continue;
            }
            f.front
                .push(Inst::centered(&grain, g.x, g.y, 3.6, 3.6).alpha(0.9));
        }
        let spray = three(&cfg.spray_color);
        let glow = sp_.get(&format!("spray:{}", cfg.spray_color), || {
            nt::glow(spray, 16)
        });
        for g in &self.glints {
            if mask && w.covered(g.x, g.y) {
                continue;
            }
            let l = ((nowf * 1.7 + g.phase).sin() * 0.5 + 0.5).powi(3);
            f.front
                .push(Inst::centered(&glow, g.x, g.y, g.size, g.size).alpha(0.25 + 0.35 * l));
            if l > 0.3 {
                let s = g.size * (0.8 + l);
                f.front.push(Inst::centered(&tw, g.x, g.y, s, s).alpha(l));
            }
        }
        let drop = sp_.get(&format!("drop:{}", cfg.spray_color), || bs::droplet(spray));
        for d in &self.drops {
            let age = (now - d.born) as f32 / d.life;
            f.front
                .push(Inst::centered(&drop, d.x, d.y, 5.0, 5.0).alpha(1.0 - age));
        }
        for p in &w.debris {
            let s = p.size * 1.3;
            let a = if p.life >= 0.0 {
                (p.life * 2.0).min(1.0)
            } else {
                1.0
            };
            f.front
                .push(Inst::centered(&grain, p.x, p.y, s, s).alpha(a));
        }
    }
}

fn add_ball(w: &mut World) {
    let x = w.rng.range(200.0, (w.w - 200.0).max(201.0));
    let id = w.add_body(
        x,
        w.h * 0.4,
        vec![BALL_R],
        Kind::BeachBall(BeachBall {
            rot: 0.0,
            spin: 0.0,
        }),
    );
    if let Some(i) = w.body_index(id) {
        w.bodies[i].fixed = true;
    }
}

/// The rolling state of a beach ball or a hay bale.
fn roller(k: &mut Kind) -> Option<&mut BeachBall> {
    match k {
        Kind::BeachBall(b) | Kind::Bale(b) => Some(b),
        _ => None,
    }
}

/// The beach ball (and the countryside's hay bales, which are heavier): rolls
/// along whatever it sits on, and bounces when thrown.
pub(super) fn step_ball(w: &mut World, dt: f32) {
    for i in 0..w.bodies.len() {
        if !matches!(w.bodies[i].kind, Kind::BeachBall(_) | Kind::Bale(_)) || w.bodies[i].dragging {
            continue;
        }
        let r = w.bodies[i].r();
        let bounce = if matches!(w.bodies[i].kind, Kind::Bale(_)) {
            0.3
        } else {
            0.62
        };
        if w.bodies[i].support.is_some() && !w.bodies[i].fixed {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            if b.vx.abs() > 3.0 {
                let step = b.vx * dt;
                if !move_along(w, &mut b, step, r, 1.0) && b.support.is_some() {
                    b.vx = -b.vx * 0.6;
                }
                b.vx *= 1.0 - 1.1 * dt;
                if let Some(bb) = roller(&mut b.kind) {
                    bb.rot += step / r;
                }
            } else {
                b.vx = 0.0;
            }
            if b.support.is_none() {
                b.fixed = true; // rolled off an edge
            }
            w.bodies[i] = b;
            continue;
        }
        let (px, py, ny) = {
            let b = &mut w.bodies[i];
            b.fixed = true;
            b.support = None;
            let (px, py) = (b.x, b.y);
            b.vy = (b.vy + BALL_G * dt).min(1400.0);
            b.vx *= 1.0 - 0.15 * dt;
            b.x += b.vx * dt;
            if b.x < r || b.x > w.w - r {
                b.x = b.x.clamp(r, (w.w - r).max(r));
                b.vx = -b.vx * 0.8;
            }
            if let Some(bb) = roller(&mut b.kind) {
                bb.rot += bb.spin * dt;
            }
            (px, py, b.y + b.vy * dt)
        };
        // bounce off the sides of windows it flies into
        let (x, cy) = (w.bodies[i].x, w.bodies[i].y - r);
        let mut side = None;
        for win in &w.wins {
            if cy > win.base + 4.0 && cy < win.bottom {
                if px + r <= win.left && x + r > win.left {
                    side = Some(win.left - r);
                } else if px - r >= win.right && x - r < win.right {
                    side = Some(win.right + r);
                }
            }
        }
        if let Some(sx) = side {
            let b = &mut w.bodies[i];
            b.x = sx;
            b.vx = -b.vx * 0.7;
        }
        let hit = if w.bodies[i].vy > 0.0 {
            w.surfaces(i)
                .into_iter()
                .filter(|(sy, _)| py - 1.0 <= *sy && *sy <= ny)
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
        } else {
            None
        };
        let h = w.h;
        let b = &mut w.bodies[i];
        match hit {
            Some((sy, sup)) => {
                b.y = sy;
                if b.vy > 110.0 {
                    b.vy = -b.vy * bounce;
                    b.vx *= 0.85;
                    if let Some(bb) = roller(&mut b.kind) {
                        bb.spin = b.vx / r;
                    }
                } else {
                    b.vy = 0.0;
                    b.support = Some(sup);
                    b.fixed = false;
                }
            }
            None => b.y = ny,
        }
        if b.y - 2.0 * r < 0.0 {
            b.y = 2.0 * r;
            b.vy = b.vy.abs() * 0.4;
        }
        if b.y > h + 40.0 {
            b.y = h - FLOOR;
            b.vy = 0.0;
        }
    }
}

fn step_kites(w: &mut World, dt: f32, now: f64) {
    let width = w.w;
    for b in w.bodies.iter_mut() {
        let Kind::Kite(k) = &mut b.kind else { continue };
        if b.dragging {
            k.base_y = b.y;
            k.loop_at = -1e9;
            continue;
        }
        let age = (now - k.loop_at) as f32;
        if age < 1.4 {
            let a = age / 1.4 * TAU;
            b.x = k.loop_from.0 + a.sin() * 45.0 * k.vx.signum() + k.vx * age * 0.5;
            b.y = k.loop_from.1 - (1.0 - a.cos()) * 40.0;
            continue;
        }
        if age < 1.6 {
            k.base_y = b.y - (now as f32 * 0.8 + k.phase).sin() * 18.0;
        }
        b.x += k.vx * dt;
        b.y = k.base_y + (now as f32 * 0.8 + k.phase).sin() * 18.0;
        if (k.vx > 0.0 && b.x > width + 60.0) || (k.vx < 0.0 && b.x < -60.0) {
            b.gone = true;
        }
    }
}

fn draw_kite(f: &mut Frame, sp_: &mut Sprites, b: &Body, k: &Kite, t: f32) {
    if b.hidden {
        return;
    }
    let scheme = k.scheme;
    let reg = sp_.get(&format!("kite:{scheme}"), || bs::kite(scheme));
    let bow = sp_.get(&format!("bow:{scheme}"), || bs::bow(scheme));
    let dir = k.vx.signum();
    let white = sp_.white;
    // string, trailing down and back, fading out
    let (mut px, mut py) = (b.x, b.y + 16.0);
    for i in 1..=8 {
        let fi = i as f32;
        let (nx, ny) = (
            b.x - dir * fi * 14.0 + (t * 1.3 + fi * 0.5).sin() * 2.0,
            b.y + 16.0 + fi * 22.0,
        );
        f.line(
            &white,
            (px, py),
            (nx, ny),
            1.0,
            [0.35, 0.3, 0.3, 0.55 * (1.0 - fi / 9.0)],
        );
        (px, py) = (nx, ny);
    }
    // tail with bows, swirling
    let (mut px, mut py) = (b.x, b.y + 18.0);
    for i in 1..=5 {
        let fi = i as f32;
        let nx = b.x - dir * fi * 6.0 + (t * 3.2 - fi * 0.9).sin() * 6.0;
        let ny = b.y + 18.0 + fi * 9.0;
        f.line(&white, (px, py), (nx, ny), 1.0, [0.4, 0.35, 0.35, 0.8]);
        if i % 2 == 0 || i == 5 {
            f.front.push(Inst::centered(&bow, nx, ny, bow.w, bow.h));
        }
        (px, py) = (nx, ny);
    }
    let tilt = (t * 0.8 + k.phase).cos() * 0.12 + dir * 0.15;
    f.front.push(Inst::pivot(
        &reg,
        b.x,
        b.y,
        -reg.w / 2.0,
        -reg.h / 2.0,
        reg.w,
        reg.h,
        tilt,
    ));
}

// ───────────── controller ─────────────

pub struct BeachCtl {
    rng: crate::util::Rng,
    last_move: f64,
    started: bool,
    next_big: f64,
    next_kite: f64,
}

impl BeachCtl {
    pub fn new(_cfg: &Config) -> BeachCtl {
        BeachCtl {
            rng: crate::util::Rng::from_time(),
            last_move: 0.0,
            started: false,
            next_big: 0.0,
            next_kite: 0.0,
        }
    }

    /// A big wave on every visible monitor, now.
    pub fn big_wave(&mut self, mons: &mut [Monitor], now: f64) {
        let mut told = false;
        for m in mons.iter_mut().filter(|m| !m.world.hidden) {
            if let ModeSim::Beach(s) = &mut m.sim {
                s.big_wave(&mut m.world, now);
                if told {
                    m.world.events.retain(|e| *e != Event::BigWave);
                }
                told = true;
            }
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
        let (bi, ki) = (cfg.big_wave_interval, cfg.kite_interval);
        let pick =
            |rng: &mut crate::util::Rng, iv: [f32; 2]| rng.range(iv[0], iv[1].max(iv[0])) as f64;
        if !self.started {
            self.started = true;
            self.last_move = now;
            self.next_big = now + pick(&mut self.rng, bi) * 0.6;
            self.next_kite = now + pick(&mut self.rng, ki) * 0.3;
        }
        if moving {
            self.last_move = now;
        }
        let resting = cur.is_some() && now - self.last_move > 1.5 && !dragging;
        for m in mons.iter_mut() {
            m.world.cursor_rest = if resting { m.world.cursor_now } else { None };
        }
        if mons.iter().all(|m| m.world.hidden) {
            return;
        }
        if now >= self.next_big {
            self.next_big = now + pick(&mut self.rng, bi);
            self.big_wave(mons, now);
        }
        if now >= self.next_kite {
            self.next_kite = now + pick(&mut self.rng, ki);
            if cfg.kites {
                let vis: Vec<usize> = (0..mons.len()).filter(|&i| !mons[i].world.hidden).collect();
                let m = &mut mons[vis[self.rng.below(vis.len())]];
                if let ModeSim::Beach(s) = &mut m.sim {
                    s.launch_kite(&mut m.world, cfg.wind);
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    pub(crate) fn setup() -> (World, BeachSim, Config) {
        let mut cfg = Config::defaults(ModeKind::Beach);
        cfg.crabs = 0;
        cfg.hermit_crab = false;
        cfg.seagull = false;
        cfg.turtles = false;
        cfg.otter = false;
        cfg.seal = false;
        cfg.beach_ball = false;
        cfg.sandcastles = false;
        cfg.sailboat = false;
        cfg.kites = false;
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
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
        let s = BeachSim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    pub(crate) fn run(w: &mut World, s: &mut BeachSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, cfg.wind, *t);
        }
    }

    #[test]
    fn sand_drifts_onto_windows_but_never_the_ground() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.density = 3.0;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 60.0);
        assert!(w.piles["w"].max() > 0.5, "{}", w.piles["w"].max());
        assert_eq!(w.ground.max(), 0.0);
        // wiping clears it
        let base = 300.0;
        let max = w.piles["w"].max();
        for k in 0..60 {
            let x = 100.0 + k as f32 * 30.0;
            w.wipe((x, base - 4.0), (x + 30.0, base - 4.0), 1.0 / 60.0, 24.0);
        }
        assert!(w.piles["w"].max() < max * 0.5);
        // and a shaken window pours it off
        let mut p = w.piles.remove("w").unwrap();
        p.deposit(500.0, 10.0);
        let spots = w.shake_pile(&mut p, 100.0, 300.0, 1.0);
        assert!(p.max() < 0.01 && !spots.is_empty());
    }

    #[test]
    fn waves_wash_up_and_a_big_one_goes_further() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        let mut lo = f32::MAX;
        for _ in 0..600 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            lo = lo.min(s.water_line(&w, 1700.0));
        }
        assert!(lo < w.h - WATER - 3.0, "waves reach up the sand");
        assert!(lo > w.h - WATER - 12.0, "but not far");
        s.big_wave(&mut w, t);
        assert!(w.events.contains(&Event::BigWave));
        let mut big = f32::MAX;
        for _ in 0..(60 * 7) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            big = big.min(s.water_line(&w, 1700.0));
        }
        assert!(big < w.h - CASTLE_Y - 5.0, "{big}");
    }

    #[test]
    fn big_waves_flatten_sandcastles_and_they_rebuild() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.sandcastles = true;
        cfg.time_scale = 4.0;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let ids: Vec<BodyId> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Castle(_)))
            .map(|b| b.id)
            .collect();
        assert_eq!(ids.len(), 2);
        run(&mut w, &mut s, &cfg, &mut t, 45.0);
        let stage = |w: &World, id| match &w.bodies[w.body_index(id).unwrap()].kind {
            Kind::Castle(c) => (c.stage, c.crumble),
            _ => unreachable!(),
        };
        assert!(stage(&w, ids[0]).0 >= 2.9, "built up");
        assert!((w.bodies[0].y - (w.h - CASTLE_Y)).abs() < 0.1);
        s.big_wave(&mut w, t);
        run(&mut w, &mut s, &cfg, &mut t, 7.0);
        for &id in &ids {
            assert!(stage(&w, id).0 < 1.0, "washed away");
        }
        run(&mut w, &mut s, &cfg, &mut t, 60.0);
        for &id in &ids {
            assert!(!w.bodies[w.body_index(id).unwrap()].hidden);
            assert!(stage(&w, id).0 > 1.0, "rebuilt");
        }
    }

    #[test]
    fn a_flung_beach_ball_bounces_and_settles() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.beach_ball = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 12.0);
        let id = w
            .bodies
            .iter()
            .find(|b| matches!(b.kind, Kind::BeachBall(_)))
            .unwrap()
            .id;
        let i = w.body_index(id).unwrap();
        assert!(w.bodies[i].support.is_some(), "landed");
        // fling it up and sideways from the sand
        let b = &mut w.bodies[i];
        b.x = 2600.0;
        b.y = w.h - FLOOR;
        b.support = None;
        b.vx = -500.0;
        b.vy = -900.0;
        let mut bounces = 0;
        let mut was_up = true;
        for _ in 0..(60 * 12) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            let b = &w.bodies[w.body_index(id).unwrap()];
            if b.vy < -50.0 && !was_up {
                bounces += 1;
            }
            was_up = b.vy < 0.0;
        }
        assert!(bounces >= 2, "{bounces}");
        let b = &w.bodies[w.body_index(id).unwrap()];
        assert!(b.support.is_some(), "comes to rest");
        assert!(b.x > 0.0 && b.x < w.w);
        // a click kicks it up
        s.on_click(&mut w, id, t);
        assert!(w.bodies[w.body_index(id).unwrap()].vy < -400.0);
    }

    #[test]
    fn boats_and_kites_come_and_go() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.sailboat = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        s.next_boat = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(s.boat.is_some());
        s.launch_kite(&mut w, 20.0);
        let id = w.bodies.last().unwrap().id;
        let x0 = w.bodies.last().unwrap().x;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let b = &w.bodies[w.body_index(id).unwrap()];
        assert!(b.x > x0 + 80.0 && b.y < w.h * 0.3);
        s.on_click(&mut w, id, t);
        run(&mut w, &mut s, &cfg, &mut t, 80.0);
        assert!(w.body_index(id).is_none(), "flew off");
        run(&mut w, &mut s, &cfg, &mut t, 150.0);
        assert!(s.boat.is_none() || s.next_boat > t - 150.0);
    }
}
