//! Summer night: fireflies drift and blink over a strip of grass, moonflowers
//! and glowing mushrooms puff spores when you brush past, shooting stars streak
//! by now and then, and fireflies can be caught in a jar. Nothing piles up.
//! The night folk live in `nightfolk.rs`.

use super::core::{BodyId, CircleDetector, World};
use super::kinds::{Jar, Kind, Star};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{Sprites, night as nt};
use crate::util::rgb;
use std::f32::consts::{PI, TAU};

/// How far the ground sits above the bottom edge: critters stand in the grass.
pub const FLOOR: f32 = 9.0;
/// Fireflies per 3440x1440 screen at density 1.
const FIREFLIES: f32 = 70.0;
const SYNC_LEN: f32 = 7.0;
const JARS_MAX: usize = 2;
const JAR_REACH: f32 = 170.0;
pub const JAR_EXT: [f32; 4] = [-13.0, -32.0, 26.0, 32.0];
const STAR_EXT: [f32; 4] = [-22.0, -14.0, 44.0, 28.0];

#[derive(Clone, Debug)]
pub(crate) struct Firefly {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    heading: f32,
    speed: f32,
    /// Blink rhythm: offset and period, seconds.
    off: f32,
    period: f32,
    phase: f32,
    orbit: f32,
    ring: f32,
    /// Heading for (or inside) this jar.
    pub jar: Option<BodyId>,
    pub caught: bool,
    /// Spot inside the jar, relative to its centre.
    jx: f32,
    jy: f32,
}

struct Tuft {
    x: f32,
    variant: u8,
    color: u8,
    front: bool,
    scale: f32,
    phase: f32,
    bend: f32,
    bend_v: f32,
}

pub(crate) struct Bloom {
    pub x: f32,
    pub mush: bool,
    pub variant: u8,
    pub growth: f32,
    phase: f32,
    puff_ready: f64,
}

struct Spore {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f64,
    life: f32,
    color: (f32, f32, f32),
}

pub(crate) struct Note {
    pub x: f32,
    pub y: f32,
    pub born: f64,
    pub phase: f32,
}

pub struct NightSim {
    pub(crate) ff: Vec<Firefly>,
    tufts: Vec<Tuft>,
    pub(crate) blooms: Vec<Bloom>,
    spores: Vec<Spore>,
    pub(crate) notes: Vec<Note>,
    wishes: Vec<(f32, f32, f64)>,
    /// When the last synchronised blink wave started.
    pub sync_at: f64,
    last_cur: Option<(f32, f32)>,
    spawned: bool,
    /// The latest `now` seen by `step` (for the brush, which isn't given one).
    clock: f64,
}

impl NightSim {
    pub fn new(w: &mut World, cfg: &Config) -> NightSim {
        w.floor = FLOOR;
        let n = ((w.w * w.h / (3440.0 * 1440.0) * FIREFLIES * cfg.density).round() as usize).max(6);
        let ncol = cfg.grass_colors.len().max(1);
        let r = &mut w.rng;
        let ff = (0..n)
            .map(|_| Firefly {
                x: r.range(0.0, w.w),
                y: r.range(w.h * 0.3, w.h - FLOOR - 8.0),
                vx: 0.0,
                vy: 0.0,
                heading: r.range(0.0, TAU),
                speed: r.range(14.0, 30.0),
                off: r.range(0.0, 10.0),
                period: r.range(2.2, 4.8),
                phase: r.range(0.0, TAU),
                orbit: r.range(0.0, TAU),
                ring: r.range(40.0, 110.0),
                jar: None,
                caught: false,
                jx: 0.0,
                jy: 0.0,
            })
            .collect();
        let mut tufts = vec![];
        for front in [false, true] {
            let mut x = r.range(-8.0, 0.0);
            while x < w.w + 10.0 {
                tufts.push(Tuft {
                    x,
                    variant: r.below(nt::TUFTS) as u8,
                    color: r.below(ncol) as u8,
                    front,
                    scale: if front {
                        r.range(0.5, 0.72)
                    } else {
                        r.range(0.85, 1.2)
                    },
                    phase: r.range(0.0, TAU),
                    bend: 0.0,
                    bend_v: 0.0,
                });
                x += if front {
                    r.range(9.0, 15.0)
                } else {
                    r.range(6.0, 10.0)
                };
            }
        }
        NightSim {
            ff,
            tufts,
            blooms: vec![],
            spores: vec![],
            notes: vec![],
            wishes: vec![],
            sync_at: -1e9,
            last_cur: None,
            spawned: false,
            clock: 0.0,
        }
    }

    fn plant_blooms(&mut self, w: &mut World) {
        let n = (w.w / 230.0) as usize;
        let mut xs: Vec<f32> = vec![];
        for _ in 0..n * 6 {
            if xs.len() >= n {
                break;
            }
            let x = w.rng.range(30.0, w.w - 30.0);
            if xs.iter().all(|o| (o - x).abs() > 70.0) {
                xs.push(x);
            }
        }
        for x in xs {
            let mush = w.rng.chance(0.4);
            self.blooms.push(Bloom {
                x,
                mush,
                variant: w.rng.below(3) as u8,
                growth: w.rng.range(0.0, 2.2),
                phase: w.rng.range(0.0, TAU),
                puff_ready: 0.0,
            });
        }
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        w.floor = FLOOR;
        self.clock = now;
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            if cfg.night_flowers {
                self.plant_blooms(w);
            }
            self.spawn_folk(w, cfg, now);
        }
        self.step_fireflies(w, dt, now);
        self.step_grass(w, dt, now, wind);
        for b in &mut self.blooms {
            if !b.mush {
                b.growth = (b.growth + dt * cfg.time_scale / 45.0).min(2.2);
            }
        }
        self.spores.retain(|s| ((now - s.born) as f32) < s.life);
        let nowf = now as f32;
        for s in &mut self.spores {
            s.vy = (s.vy - 4.0 * dt).max(-45.0);
            s.x += (s.vx + (nowf * 1.7 + s.life * 3.0).sin() * 10.0) * dt;
            s.y += s.vy * dt;
            s.vx *= 1.0 - 0.8 * dt;
        }
        self.notes.retain(|n| now - n.born < 1.6);
        for n in &mut self.notes {
            n.y -= 24.0 * dt;
            n.x += (nowf * 4.0 + n.phase).sin() * 14.0 * dt;
        }
        self.wishes.retain(|wsh| now - wsh.2 < 1.4);
        self.step_sky(w, dt, now);
        self.folk(w, cfg, now, dt);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
    }

    fn step_fireflies(&mut self, w: &mut World, dt: f32, now: f64) {
        let nowf = now as f32;
        let speed = match (w.cursor_now, self.last_cur) {
            (Some(a), Some(b)) => ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() / dt.max(1e-3),
            _ => 0.0,
        };
        self.last_cur = w.cursor_now;
        let jars: Vec<(BodyId, f32, f32, bool)> = w
            .bodies
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::Jar(j) => Some((b.id, b.x, b.y - JAR_EXT[3] * 0.45, j.opened.is_none())),
                _ => None,
            })
            .collect();
        let (top, bottom) = (w.h * 0.28, w.h - FLOOR - 6.0);
        for (i, f) in self.ff.iter_mut().enumerate() {
            if let Some(id) = f.jar {
                match jars.iter().find(|j| j.0 == id && j.3) {
                    Some(&(_, jx, jy, _)) => {
                        if f.caught {
                            f.x = jx + f.jx + (nowf * 1.3 + f.phase).sin() * 2.0;
                            f.y = jy + f.jy + (nowf * 1.7 + f.phase).cos() * 2.0;
                            continue;
                        }
                        let (dx, dy) = (jx - f.x, jy - f.y);
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < 9.0 {
                            f.caught = true;
                            f.jx = w.rng.range(-6.0, 6.0);
                            f.jy = w.rng.range(-7.0, 7.0);
                            continue;
                        }
                        let v = 420.0f32.min(d * 6.0);
                        f.vx = dx / d * v;
                        f.vy = dy / d * v;
                        f.x += f.vx * dt;
                        f.y += f.vy * dt;
                        continue;
                    }
                    None => {
                        // jar gone or opened: fly free
                        f.jar = None;
                        f.caught = false;
                    }
                }
            }
            f.heading += ((nowf * 0.8 + f.phase).sin() * 1.3 + w.rng.normal(0.0, 0.8)) * dt;
            let (mut dvx, mut dvy) = (f.heading.cos() * f.speed, f.heading.sin() * f.speed * 0.7);
            if f.y < top {
                dvy += (top - f.y).min(120.0) * 0.4;
            }
            if f.y > bottom {
                dvy -= 30.0;
            }
            if f.x < 20.0 {
                dvx += 25.0;
            } else if f.x > w.w - 20.0 {
                dvx -= 25.0;
            }
            let mut k = 1.2;
            if let Some(c) = w.cursor_rest {
                let d = ((c.0 - f.x).powi(2) + (c.1 - f.y).powi(2)).sqrt();
                if d < 380.0 {
                    let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                    f.orbit += dir * 0.9 * dt;
                    let tx = c.0 + f.orbit.cos() * f.ring;
                    let ty = c.1 + f.orbit.sin() * f.ring * 0.7;
                    dvx = ((tx - f.x) * 1.4).clamp(-90.0, 90.0);
                    dvy = ((ty - f.y) * 1.4).clamp(-90.0, 90.0);
                    k = 2.0;
                }
            }
            if let Some(c) = w.cursor_now
                && w.cursor_moving
                && speed > 500.0
            {
                let (dx, dy) = (f.x - c.0, f.y - c.1);
                let d = (dx * dx + dy * dy).sqrt();
                if d < 110.0 && d > 0.1 {
                    f.vx += dx / d * 260.0;
                    f.vy += dy / d * 260.0;
                    f.heading = dy.atan2(dx);
                }
            }
            f.vx += (dvx - f.vx) * k * dt;
            f.vy += (dvy - f.vy) * k * dt;
            f.x = (f.x + f.vx * dt).clamp(-30.0, w.w + 30.0);
            f.y = (f.y + f.vy * dt).clamp(10.0, w.h - FLOOR);
        }
    }

    fn step_grass(&mut self, w: &mut World, dt: f32, _now: f64, _wind: f32) {
        let walkers: Vec<f32> = w
            .bodies
            .iter()
            .filter(|b| {
                !b.hidden
                    && matches!(b.support, Some(super::core::Support::Ground))
                    && !matches!(b.kind, Kind::Jar(_))
            })
            .map(|b| b.x)
            .collect();
        let ground = w.h - FLOOR;
        let cur = w.cursor_now.filter(|c| c.1 > ground - 45.0);
        for t in &mut self.tufts {
            let mut lean = None;
            for &x in &walkers {
                let d = t.x - x;
                if d.abs() < 16.0 {
                    lean = Some(d.signum() * 0.5);
                }
            }
            if let Some(c) = cur {
                let d = t.x - c.0;
                if d.abs() < 34.0 {
                    lean = Some(d.signum() * 0.7 * (1.0 - d.abs() / 34.0));
                }
            }
            if let Some(l) = lean {
                t.bend += (l - t.bend) * (8.0 * dt).min(1.0);
            }
            t.bend_v += (-34.0 * t.bend - 5.0 * t.bend_v) * dt;
            t.bend = (t.bend + t.bend_v * dt).clamp(-0.9, 0.9);
        }
    }

    /// Cursor brush: rustle the grass, scatter fireflies, puff spores from flowers.
    pub fn wipe(&mut self, w: &mut World, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let vx = ((b.0 - a.0) / dt.max(1e-3)).clamp(-1500.0, 1500.0);
        let ground = w.h - FLOOR;
        let low = a.1.max(b.1);
        let (x0, x1) = (a.0.min(b.0) - r, a.0.max(b.0) + r);
        if low > ground - 40.0 {
            for t in &mut self.tufts {
                if t.x >= x0 && t.x <= x1 {
                    t.bend_v += vx.signum() * (vx.abs() / 600.0).min(1.0) * 4.0;
                }
            }
        }
        if low > ground - 60.0 {
            let now = self.clock;
            let mut puffs = vec![];
            for bl in &mut self.blooms {
                if bl.x >= x0 && bl.x <= x1 && now > bl.puff_ready {
                    bl.puff_ready = now + 0.8;
                    let (top, color) = if bl.mush {
                        (14.0, nt::MUSH_COLORS[bl.variant as usize % 3])
                    } else {
                        bl.growth = (bl.growth - 0.5).max(1.0);
                        (26.0, (0.88, 0.92, 1.0))
                    };
                    puffs.push((bl.x, ground - top, color));
                }
            }
            for (x, y, c) in puffs {
                self.puff(w, x, y, c, vx * 0.05);
            }
        }
        0.0
    }

    fn puff(&mut self, w: &mut World, x: f32, y: f32, color: (f32, f32, f32), vx: f32) {
        let now = self.clock;
        for _ in 0..7 {
            self.spores.push(Spore {
                x: x + w.rng.range(-5.0, 5.0),
                y: y + w.rng.range(-3.0, 3.0),
                vx: vx + w.rng.normal(0.0, 18.0),
                vy: w.rng.range(-42.0, -14.0),
                born: now,
                life: w.rng.range(2.2, 3.8),
                color,
            });
        }
        if self.spores.len() > 300 {
            let extra = self.spores.len() - 300;
            self.spores.drain(..extra);
        }
    }

    // ── firefly jar ──

    /// A circle was drawn at (cx, cy): fireflies inside it fly into a new jar.
    pub fn catch(&mut self, w: &mut World, cx: f32, cy: f32, _now: f64) -> bool {
        let jars = w
            .bodies
            .iter()
            .filter(|b| matches!(&b.kind, Kind::Jar(j) if j.opened.is_none()))
            .count();
        if jars >= JARS_MAX {
            return false;
        }
        let near: Vec<usize> = (0..self.ff.len())
            .filter(|&i| {
                let f = &self.ff[i];
                f.jar.is_none() && ((f.x - cx).powi(2) + (f.y - cy).powi(2)).sqrt() < JAR_REACH
            })
            .collect();
        if near.is_empty() {
            return false;
        }
        let x = cx.clamp(20.0, w.w - 20.0);
        let y = (cy + 16.0).min(w.h - FLOOR);
        let id = w.add_body(
            x,
            y,
            vec![11.0],
            Kind::Jar(Jar {
                count: 0,
                opened: None,
            }),
        );
        if let Some(i) = w.body_index(id) {
            w.bodies[i].extent = Some(JAR_EXT);
        }
        for i in near {
            self.ff[i].jar = Some(id);
        }
        log::info!("firefly jar");
        true
    }

    /// Pop the lid: the fireflies stream back out.
    pub(crate) fn open_jar(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        if let Kind::Jar(j) = &mut w.bodies[i].kind {
            if j.opened.is_some() {
                return;
            }
            j.opened = Some(now);
        }
        for f in self.ff.iter_mut().filter(|f| f.jar == Some(id)) {
            f.jar = None;
            f.caught = false;
            f.x = x + w.rng.range(-5.0, 5.0);
            f.y = y - JAR_EXT[3] + 4.0;
            f.vx = w.rng.normal(0.0, 70.0);
            f.vy = w.rng.range(-170.0, -70.0);
            f.heading = f.vy.atan2(f.vx);
        }
        w.sparkle(x, y - JAR_EXT[3], 6.0, 10);
    }

    // ── shooting stars ──

    /// Send a shooting star across the top of the screen.
    pub fn shoot(&mut self, w: &mut World, now: f64) {
        let dir = w.rng.sign();
        let x = if dir > 0.0 {
            w.rng.range(0.05, 0.6)
        } else {
            w.rng.range(0.4, 0.95)
        } * w.w;
        let y = w.rng.range(0.04, 0.2) * w.h;
        let a = w.rng.range(0.22, 0.42);
        let v = w.rng.range(780.0, 1000.0);
        let life = w.rng.range(1.0, 1.4);
        let id = w.add_body(
            x,
            y,
            vec![10.0],
            Kind::Star(Star {
                vx: a.cos() * v * dir,
                vy: a.sin() * v,
                born: now,
                life,
            }),
        );
        if let Some(i) = w.body_index(id) {
            w.bodies[i].fixed = true;
            w.bodies[i].extent = Some(STAR_EXT);
        }
    }

    fn step_sky(&mut self, w: &mut World, dt: f32, now: f64) {
        for b in &mut w.bodies {
            match &b.kind {
                Kind::Star(s) => {
                    if b.dragging {
                        continue;
                    }
                    b.x += s.vx * dt;
                    b.y += s.vy * dt;
                    if (now - s.born) as f32 > s.life {
                        b.gone = true;
                    }
                }
                Kind::Jar(j) if j.opened.is_some_and(|o| now - o > 1.6) => b.gone = true,
                _ => {}
            }
        }
        // how many fireflies each jar holds
        let ff = &self.ff;
        for b in &mut w.bodies {
            let id = b.id;
            if let Kind::Jar(j) = &mut b.kind
                && j.opened.is_none()
            {
                j.count = ff.iter().filter(|f| f.caught && f.jar == Some(id)).count();
            }
        }
    }

    /// Make a wish on a shooting star.
    pub(crate) fn wish(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        w.bodies[i].gone = true;
        w.sparkle(x, y, 4.0, 14);
        self.wishes.push((x, y, now));
        w.events.push(Event::Sparkle);
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        match &w.bodies[i].kind {
            Kind::Jar(_) => self.open_jar(w, id, now),
            Kind::Star(_) => self.wish(w, id, now),
            _ => self.folk_click(w, id, now),
        }
    }

    // ── drawing ──

    /// 0..1 brightness of a firefly's light right now.
    pub(crate) fn light(&self, f: &Firefly, xf: f32, now: f64) -> f32 {
        if f.caught {
            return 0.55 + 0.45 * ((now as f32) * 2.0 + f.phase).sin().abs();
        }
        let age = (now - self.sync_at) as f32;
        if (0.0..SYNC_LEN).contains(&age) {
            // a wave of synchronised blinks rolls across the screen
            let local = age - xf * 1.2;
            if local >= 0.0 {
                let u = local % 1.5;
                return if u < 0.45 { (u / 0.45 * PI).sin() } else { 0.0 };
            }
        }
        let u = ((now as f32) + f.off) % f.period;
        if u < 0.55 { (u / 0.55 * PI).sin() } else { 0.0 }
    }

    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let nowf = now as f32;
        let fc = rgb(&cfg.firefly_color);
        let fc = (fc[0], fc[1], fc[2]);
        let greens: Vec<(f32, f32, f32)> = cfg
            .grass_colors
            .iter()
            .map(|c| {
                let v = rgb(c);
                (v[0], v[1], v[2])
            })
            .collect();
        let greens = if greens.is_empty() {
            vec![(0.2, 0.4, 0.35)]
        } else {
            greens
        };
        // shooting stars
        let star = sp_.get("shooting-star", || nt::shooting_star((0.95, 0.94, 1.0)));
        for b in &w.bodies {
            if let Kind::Star(s) = &b.kind {
                let age = (now - s.born) as f32 / s.life;
                let a = (age * 6.0).min(1.0) * (1.0 - age).clamp(0.0, 1.0).sqrt();
                let rot = s.vy.atan2(s.vx);
                f.back.push(
                    Inst::pivot(
                        &star,
                        b.x,
                        b.y,
                        -star.w + 7.0,
                        -star.h / 2.0,
                        star.w,
                        star.h,
                        rot,
                    )
                    .alpha(a),
                );
            }
        }
        // grass, back row
        let ground = w.h;
        let tuft = |sp_: &mut Sprites, t: &Tuft| {
            let c = greens[t.color as usize % greens.len()];
            let (v, ci) = (t.variant, t.color);
            sp_.get(&format!("tuft:{v}:{ci}"), || nt::tuft(v as usize, c))
        };
        let sway = |t: &Tuft| {
            (nowf * 1.1 + t.phase + t.x * 0.004).sin() * 0.07 + cfg.wind * 0.004 + t.bend
        };
        for t in self.tufts.iter().filter(|t| !t.front) {
            let reg = tuft(sp_, t);
            let s = t.scale;
            f.back.push(Inst::pivot(
                &reg,
                t.x,
                ground + 1.0,
                -reg.w * s / 2.0,
                -reg.h * s,
                reg.w * s,
                reg.h * s,
                sway(t),
            ));
        }
        // flowers & mushrooms
        for bl in &self.blooms {
            if bl.mush {
                let v = bl.variant as usize;
                let reg = sp_.get(&format!("mush:{v}"), || nt::mushrooms(v));
                let pulse = 0.82 + 0.18 * (nowf * 1.1 + bl.phase).sin();
                f.front.push(
                    Inst::natural(&reg, bl.x - reg.w / 2.0, ground - FLOOR * 0.5 - reg.h + 2.0)
                        .alpha(pulse),
                );
            } else {
                let stage = (bl.growth as usize).min(2);
                let reg = sp_.get(&format!("moonflower:{stage}"), || nt::moonflower(stage));
                let rot = (nowf * 0.9 + bl.phase).sin() * 0.05 + cfg.wind * 0.002;
                f.front.push(Inst::pivot(
                    &reg,
                    bl.x,
                    ground - FLOOR * 0.4,
                    -reg.w / 2.0,
                    -reg.h,
                    reg.w,
                    reg.h,
                    rot,
                ));
            }
        }
        // jars: the light inside, then the glass
        let small = sp_.get(&format!("ff-glow:{:?}", fc), || nt::glow(fc, 36));
        for b in &w.bodies {
            if let Kind::Jar(j) = &b.kind {
                if b.hidden {
                    continue;
                }
                let fade = j
                    .opened
                    .map_or(1.0, |o| (1.0 - (now - o) as f32 / 1.6).max(0.0));
                let cy = b.y - JAR_EXT[3] * 0.45;
                if j.opened.is_none() && j.count > 0 {
                    let warm = (j.count as f32 / 8.0).min(1.0);
                    let s = 46.0 + 24.0 * warm;
                    f.front
                        .push(Inst::centered(&small, b.x, cy, s, s).alpha(0.25 + 0.3 * warm));
                }
                let reg = if j.opened.is_some() {
                    sp_.get("jar:open", || nt::jar(false))
                } else {
                    sp_.get("jar", || nt::jar(true))
                };
                let wob = j
                    .opened
                    .map_or(0.0, |o| ((now - o) as f32 * 30.0).sin() * 0.05);
                f.front.push(
                    Inst::pivot(&reg, b.x, b.y, -reg.w / 2.0, -reg.h, reg.w, reg.h, wob)
                        .alpha(fade),
                );
            }
        }
        self.draw_folk(w, sp_, f, now);
        // grass, front row (hides the critters' feet)
        for t in self.tufts.iter().filter(|t| t.front) {
            let reg = tuft(sp_, t);
            let s = t.scale;
            f.front.push(Inst::pivot(
                &reg,
                t.x,
                ground + 2.0,
                -reg.w * s / 2.0,
                -reg.h * s,
                reg.w * s,
                reg.h * s,
                sway(t),
            ));
        }
        // fireflies
        let body = sp_.get("firefly", nt::firefly_body);
        let mask = cfg.mask_windows();
        for fl in &self.ff {
            if mask && !fl.caught && w.covered(fl.x, fl.y) {
                continue;
            }
            let l = self.light(fl, fl.x / w.w.max(1.0), now);
            if fl.caught {
                f.front
                    .push(Inst::centered(&small, fl.x, fl.y, 14.0, 14.0).alpha(0.5 + 0.5 * l));
                continue;
            }
            if l < 0.25 {
                f.front
                    .push(Inst::centered(&body, fl.x, fl.y, body.w * 0.8, body.h * 0.8).alpha(0.8));
            }
            let s = 16.0 + 34.0 * l;
            f.front
                .push(Inst::centered(&small, fl.x, fl.y, s, s).alpha(0.16 + 0.84 * l));
        }
        // spores, notes, sparkles, wishes
        for s in &self.spores {
            let age = (now - s.born) as f32 / s.life;
            let c = s.color;
            let reg = sp_.get(&format!("spore:{:?}", c), || nt::glow(c, 16));
            let a = (age * 5.0).min(1.0) * (1.0 - age);
            f.front
                .push(Inst::centered(&reg, s.x, s.y, 9.0, 9.0).alpha(a));
        }
        let note = sp_.get("night-note", || nt::note((0.95, 0.92, 1.0)));
        for n in &self.notes {
            let age = ((now - n.born) / 1.6) as f32;
            f.front.push(
                Inst::centered(&note, n.x, n.y, note.w * 0.9, note.h * 0.9)
                    .alpha((1.0 - age) * (age * 6.0).min(1.0)),
            );
        }
        let tw = sp_.get("night-twinkle", || nt::twinkle((1.0, 0.95, 0.75)));
        for p in &w.debris {
            let s = p.size * 3.0;
            f.front
                .push(Inst::centered(&tw, p.x, p.y, s, s).alpha((p.life * 2.0).min(1.0)));
        }
        let wish = sp_.get("nword:wish!", || {
            crate::sprites::text::word("wish!", 13.0, (1.0, 0.96, 0.8))
        });
        for &(x, y, born) in &self.wishes {
            let age = ((now - born) / 1.4) as f32;
            f.front.push(
                Inst::natural(&wish, x - wish.w / 2.0, y - 20.0 - age * 20.0)
                    .alpha(1.0 - age * age),
            );
        }
    }
}

// ───────────── controller ─────────────

pub struct NightCtl {
    rng: crate::util::Rng,
    circle: CircleDetector,
    last_move: f64,
    started: bool,
    next_star: f64,
    next_sync: f64,
}

impl NightCtl {
    pub fn new(_cfg: &Config) -> NightCtl {
        NightCtl {
            rng: crate::util::Rng::from_time(),
            circle: CircleDetector::default(),
            last_move: 0.0,
            started: false,
            next_star: 0.0,
            next_sync: 0.0,
        }
    }

    /// A shooting star on one visible monitor, now.
    pub fn shooting_star(&mut self, mons: &mut [Monitor], now: f64) {
        let vis: Vec<usize> = (0..mons.len()).filter(|&i| !mons[i].world.hidden).collect();
        if vis.is_empty() {
            return;
        }
        let m = &mut mons[vis[self.rng.below(vis.len())]];
        if let ModeSim::Night(s) = &mut m.sim {
            s.shoot(&mut m.world, now);
            m.world.events.push(Event::ShootingStar);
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
        let iv = cfg.shooting_star_interval;
        if !self.started {
            self.started = true;
            self.last_move = now;
            self.next_star = now + self.rng.range(iv[0], iv[1].max(iv[0])) as f64 * 0.5;
            self.next_sync = now + self.rng.range(60.0, 150.0) as f64;
        }
        if moving {
            self.last_move = now;
        }
        let resting = cur.is_some() && now - self.last_move > 1.5 && !dragging;
        for m in mons.iter_mut() {
            m.world.cursor_rest = if resting { m.world.cursor_now } else { None };
        }
        if let (Some(c), true) = (cur, cfg.firefly_jar) {
            if dragging {
                self.circle.reset();
            } else if let Some((gx, gy, _)) = self.circle.feed(now, c.0, c.1) {
                for m in mons.iter_mut() {
                    let (lx, ly) = (gx - m.gx, gy - m.gy);
                    if lx < 0.0 || ly < 0.0 || lx >= m.world.w || ly >= m.world.h {
                        continue;
                    }
                    if let ModeSim::Night(s) = &mut m.sim {
                        s.catch(&mut m.world, lx, ly, now);
                    }
                    break;
                }
            }
        }
        if mons.iter().all(|m| m.world.hidden) {
            return;
        }
        if cfg.shooting_stars && now >= self.next_star {
            self.next_star = now + self.rng.range(iv[0], iv[1].max(iv[0])) as f64;
            self.shooting_star(mons, now);
        }
        if now >= self.next_sync {
            self.next_sync = now + self.rng.range(150.0, 320.0) as f64;
            for m in mons.iter_mut() {
                if let ModeSim::Night(s) = &mut m.sim {
                    s.sync_at = now;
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

    pub(crate) fn setup() -> (World, NightSim, Config) {
        let mut cfg = Config::defaults(ModeKind::Night);
        cfg.owl = false;
        cfg.fox = false;
        cfg.bats = 0;
        cfg.raccoon = false;
        cfg.moths = 0;
        cfg.crickets = false;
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
        let s = NightSim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    pub(crate) fn run(w: &mut World, s: &mut NightSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 6.0, *t);
        }
    }

    #[test]
    fn nothing_ever_piles_up() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.owl = true;
        cfg.fox = true;
        cfg.bats = 2;
        cfg.raccoon = true;
        cfg.moths = 2;
        cfg.crickets = true;
        let mut t = 0.0;
        w.cursor_now = Some((900.0, 1420.0));
        w.cursor_moving = true;
        run(&mut w, &mut s, &cfg, &mut t, 20.0);
        s.wipe(&mut w, (600.0, 1420.0), (1400.0, 1425.0), 1.0 / 60.0, 26.0);
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        assert_eq!(w.ground.max(), 0.0);
        assert_eq!(w.piles["w"].max(), 0.0);
        assert!(!s.ff.is_empty());
        assert!(!s.blooms.is_empty());
    }

    #[test]
    fn fireflies_blink_and_gather_round_a_resting_cursor() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        // each one blinks: bright sometimes, dark most of the time
        let f = s.ff[0].clone();
        let lv: Vec<f32> = (0..600)
            .map(|k| s.light(&f, 0.5, t + k as f64 * 0.01))
            .collect();
        assert!(lv.iter().any(|&l| l > 0.9));
        assert!(lv.iter().filter(|&&l| l == 0.0).count() > 300);
        // a sync wave makes them all flash together
        s.sync_at = t;
        let lit =
            s.ff.iter()
                .filter(|f| s.light(f, 0.0, t + 0.22) > 0.9)
                .count();
        assert_eq!(lit, s.ff.len());
        let c = (1700.0, 900.0);
        let near = |s: &NightSim| {
            s.ff.iter()
                .filter(|f| ((f.x - c.0).powi(2) + (f.y - c.1).powi(2)).sqrt() < 160.0)
                .count()
        };
        // a few drifting within sight of the cursor
        for (k, f) in s.ff.iter_mut().take(6).enumerate() {
            let a = k as f32;
            f.x = c.0 + 300.0 * a.cos();
            f.y = c.1 + 250.0 * a.sin();
        }
        let before = near(&s);
        w.cursor_now = Some(c);
        w.cursor_rest = Some(c);
        run(&mut w, &mut s, &cfg, &mut t, 12.0);
        assert!(near(&s) >= before + 5, "{} -> {}", before, near(&s));
    }

    #[test]
    fn a_circle_fills_a_jar_and_a_click_lets_them_go() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        // herd a few fireflies into one spot
        for f in s.ff.iter_mut().take(5) {
            f.x = 2400.0;
            f.y = 700.0;
        }
        assert!(s.catch(&mut w, 2400.0, 700.0, t));
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        let jar = w
            .bodies
            .iter()
            .find(|b| matches!(b.kind, Kind::Jar(_)))
            .unwrap();
        let id = jar.id;
        assert!(jar.support.is_some(), "jar landed");
        assert!((jar.y - (w.h - FLOOR)).abs() < 1.0, "on the grass");
        let count = match &jar.kind {
            Kind::Jar(j) => j.count,
            _ => 0,
        };
        assert!(count >= 5, "{count} caught");
        // a second jar, but never a third
        let herd = |s: &mut NightSim, x: f32, y: f32| {
            for f in s.ff.iter_mut().filter(|f| f.jar.is_none()).take(3) {
                f.x = x;
                f.y = y;
            }
        };
        herd(&mut s, 1200.0, 500.0);
        assert!(s.catch(&mut w, 1200.0, 500.0, t));
        herd(&mut s, 3000.0, 500.0);
        assert!(!s.catch(&mut w, 3000.0, 500.0, t));
        s.on_click(&mut w, id, t);
        assert!(s.ff.iter().all(|f| f.jar != Some(id)));
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert!(w.body_index(id).is_none(), "jar fades away");
    }

    #[test]
    fn shooting_stars_cross_and_grant_wishes() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        s.shoot(&mut w, t);
        let id = w.bodies.last().unwrap().id;
        let x0 = w.bodies.last().unwrap().x;
        run(&mut w, &mut s, &cfg, &mut t, 0.3);
        let b = &w.bodies[w.body_index(id).unwrap()];
        assert!((b.x - x0).abs() > 150.0);
        s.on_click(&mut w, id, t);
        assert_eq!(s.wishes.len(), 1);
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(w.body_index(id).is_none());
        s.shoot(&mut w, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.6);
        assert!(!w.bodies.iter().any(|b| matches!(b.kind, Kind::Star(_))));
    }

    #[test]
    fn brushing_flowers_puffs_spores() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let x = s.blooms[0].x;
        let y = w.h - 20.0;
        s.wipe(&mut w, (x - 30.0, y), (x + 30.0, y), 1.0 / 60.0, 26.0);
        assert!(!s.spores.is_empty());
    }
}
