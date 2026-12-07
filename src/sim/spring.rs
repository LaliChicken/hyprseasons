//! Spring: sakura petals drift down into soft pink piles, a little garden grows
//! along the window tops, paper lanterns sway, sun-showers pass now and then, and
//! a crowd of spring folk (see `springfolk.rs`) potters about.

use super::core::{BIN, Body, BodyId, CIRCLE_WINDOW, CircleDetector, Win, World};
use super::kinds::{Flower, Kind};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sprites::{Sprites, rain as spr, snow as sps, spring as sp};
use crate::util::rgb;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::{PI, TAU};

const PETAL_REPOSE: f32 = 1.6;
const PETAL_LAND: f32 = 0.5;
const BITS_MAX: usize = 500;
/// Seconds (at time_scale 1) for a flower to go sprout -> bud and bud -> bloom.
pub const GROW_SECS: f32 = 80.0;
pub const SHOWER_LEN: f32 = 25.0;

/// A petal kicked up, blown, or flung out of a heart.
#[derive(Clone, Copy)]
pub(crate) struct Bit {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub rot: f32,
    pub spin: f32,
    pub shape: u8,
    pub color: u8,
    pub phase: f32,
}

/// A floating heart: the big petal heart from a drawn circle, or a little purr heart.
pub(crate) struct Heart {
    pub x: f32,
    pub y: f32,
    pub born: f64,
    pub size: f32,
    pub big: bool,
}

struct Drop {
    x: f32,
    y: f32,
    vy: f32,
    depth: u8,
    /// Splashes on the first window top it meets; the rest fall in front to the bottom.
    lander: bool,
}

pub struct SpringSim {
    pub(crate) x: Vec<f32>,
    pub(crate) y: Vec<f32>,
    size: Vec<f32>,
    speed: Vec<f32>,
    shape: Vec<u8>,
    color: Vec<u8>,
    rot: Vec<f32>,
    spin: Vec<f32>,
    phase: Vec<f32>,
    sway: Vec<f32>,
    flip: Vec<f32>,
    whole: Vec<bool>,
    pub(crate) bits: Vec<Bit>,
    pub(crate) hearts: Vec<Heart>,
    ncol: usize,
    pub shower_from: f64,
    pub shower_len: f32,
    drops: Vec<Drop>,
    splashes: Vec<(f32, f32, f64)>,
    next_flower: f64,
    spawned: bool,
    swing: HashMap<(String, usize), f32>,
    /// Duck families: mama id -> (where each duckling should be, quacking?).
    pub(crate) family: HashMap<BodyId, (Vec<f32>, bool)>,
}

impl SpringSim {
    pub fn new(w: &mut World, cfg: &Config) -> SpringSim {
        w.ground.repose = PETAL_REPOSE;
        let n = ((w.w * w.h / 26000.0 * cfg.density) as usize).max(8);
        let ncol = cfg.petal_colors.len().max(1);
        let r = &mut w.rng;
        SpringSim {
            x: (0..n).map(|_| r.range(0.0, w.w)).collect(),
            y: (0..n).map(|_| r.range(-40.0, w.h)).collect(),
            size: (0..n).map(|_| r.range(9.0, 15.0)).collect(),
            speed: (0..n).map(|_| r.range(28.0, 52.0)).collect(),
            shape: (0..n).map(|_| r.below(sp::PETALS) as u8).collect(),
            color: (0..n).map(|_| r.below(ncol) as u8).collect(),
            rot: (0..n).map(|_| r.range(0.0, TAU)).collect(),
            spin: (0..n).map(|_| r.range(-2.2, 2.2)).collect(),
            phase: (0..n).map(|_| r.range(0.0, TAU)).collect(),
            sway: (0..n).map(|_| r.range(18.0, 48.0)).collect(),
            flip: (0..n).map(|_| r.range(1.0, 3.0)).collect(),
            whole: (0..n).map(|_| r.chance(1.0 / 18.0)).collect(),
            bits: vec![],
            hearts: vec![],
            ncol,
            shower_from: -1e9,
            shower_len: SHOWER_LEN,
            drops: vec![],
            splashes: vec![],
            next_flower: 0.0,
            spawned: false,
            swing: HashMap::new(),
            family: HashMap::new(),
        }
    }

    fn respawn(&mut self, w: &mut World, i: usize) {
        self.x[i] = w.rng.range(-60.0, w.w + 60.0);
        self.y[i] = w.rng.range(-40.0, -10.0);
        self.color[i] = w.rng.below(self.ncol) as u8;
        self.shape[i] = w.rng.below(sp::PETALS) as u8;
        self.whole[i] = w.rng.chance(1.0 / 18.0);
    }

    pub(crate) fn kick(&mut self, w: &mut World, x: f32, y: f32, n: usize, vx: f32, vy: f32) {
        for _ in 0..n {
            self.bits.push(Bit {
                x,
                y,
                vx: vx + w.rng.normal(0.0, 30.0),
                vy: vy + w.rng.normal(0.0, 25.0),
                size: w.rng.range(9.0, 14.0),
                rot: w.rng.range(0.0, TAU),
                spin: w.rng.range(-6.0, 6.0),
                shape: w.rng.below(sp::PETALS) as u8,
                color: w.rng.below(self.ncol) as u8,
                phase: w.rng.range(0.0, TAU),
            });
        }
        if self.bits.len() > BITS_MAX {
            let extra = self.bits.len() - BITS_MAX;
            self.bits.drain(..extra);
        }
    }

    /// A window's pile was shaken off: real petals tumble down (and land again).
    pub fn shaken(&mut self, w: &mut World, spots: &[(f32, f32, f32)]) {
        // keep a big pile from flooding the air: at most ~240 pieces per shake
        let total: f32 = spots.iter().map(|s| s.2).sum();
        let per = (total / 240.0).max(4.0);
        for &(x, y, take) in spots {
            let n = (take / per + w.rng.f()) as usize;
            for _ in 0..n.min(3) {
                let (dx, dy) = (w.rng.range(-BIN, BIN), w.rng.range(0.0, 6.0));
                let (vx, vy) = (w.rng.normal(0.0, 40.0), w.rng.range(-60.0, 10.0));
                self.kick(w, x + dx, y - dy, 1, vx, vy);
            }
        }
    }

    /// Petals burst outward in a ring (a heart popping).
    fn confetti(&mut self, w: &mut World, x: f32, y: f32, n: usize) {
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU + w.rng.range(-0.2, 0.2);
            let v = w.rng.range(90.0, 200.0);
            self.kick(w, x, y, 1, a.cos() * v, a.sin() * v - 60.0);
        }
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            self.next_flower = now + 2.0;
            self.spawn_folk(w, cfg, now);
        }
        for p in w.piles.values_mut() {
            p.repose = PETAL_REPOSE;
        }
        let acc = cfg.accumulation_rate * cfg.time_scale;
        let nowf = now as f32;
        for i in 0..self.x.len() {
            let oy = self.y[i];
            self.x[i] += (wind * 0.6 + (nowf * 1.3 + self.phase[i]).sin() * self.sway[i]) * dt;
            self.y[i] += self.speed[i]
                * (1.0 + 0.35 * (nowf * 2.1 + self.phase[i]).sin())
                * cfg.fall_speed.max(0.05)
                * dt;
            self.rot[i] += self.spin[i] * dt;
            if self.x[i] < -80.0 {
                self.x[i] += w.w + 160.0;
            } else if self.x[i] > w.w + 80.0 {
                self.x[i] -= w.w + 160.0;
            }
            let (x, y) = (self.x[i], self.y[i]);
            let amount = self.size[i] * if self.whole[i] { 0.5 } else { 0.22 } * acc;
            let mut landed = false;
            for win in w.wins.iter().rev() {
                let inside = x >= win.left && x < win.right;
                if inside && oy < win.base && y >= win.base {
                    if w.rng.chance(PETAL_LAND) {
                        if let Some(p) = w.piles.get_mut(&win.addr) {
                            p.deposit(x - win.left, amount);
                        }
                        landed = true;
                    }
                    break;
                }
                if inside && y >= win.base && y < win.bottom {
                    break;
                }
            }
            if landed {
                self.respawn(w, i);
            } else if y >= w.h - 2.0 {
                w.ground.deposit(x, amount * 1.6);
                self.respawn(w, i);
            }
        }
        self.step_bits(w, dt, now, wind);
        let wins = w.wins.clone();
        for win in &wins {
            let Some(p) = w.piles.get_mut(&win.addr) else {
                continue;
            };
            let [l, r] = p.settle();
            let mut spills = vec![];
            for (side, v) in [(0usize, l), (1, r)] {
                p.spill[side] += v;
                if p.spill[side] > 4.0 {
                    p.spill[side] = 0.0;
                    spills.push(side);
                }
            }
            for side in spills {
                let (x, vx) = if side == 0 {
                    (win.left - 3.0, -35.0)
                } else {
                    (win.right + 3.0, 35.0)
                };
                self.kick(w, x, win.base - 3.0, 1, vx, -25.0);
            }
        }
        w.ground.settle();
        self.garden(w, cfg, now);
        self.lantern_hover(w, cfg, dt);
        self.step_shower(w, dt, now, wind);
        self.step_hearts(w, now, dt);
        self.folk(w, cfg, now, dt);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
    }

    fn step_bits(&mut self, w: &mut World, dt: f32, now: f64, wnd: f32) {
        let nowf = now as f32;
        let mut keep = Vec::with_capacity(self.bits.len());
        let bits = std::mem::take(&mut self.bits);
        'outer: for mut p in bits {
            let oy = p.y;
            p.vy = (p.vy + 300.0 * dt).min(60.0 + 30.0 * (nowf * 3.0 + p.phase).sin());
            p.vx += (wnd * 0.5 - p.vx) * 1.4 * dt;
            p.x += (p.vx + (nowf * 3.1 + p.phase).sin() * 22.0) * dt;
            p.y += p.vy * dt;
            p.rot += p.spin * dt;
            for win in w.wins.iter().rev() {
                let inside = p.x >= win.left && p.x < win.right;
                if inside && oy < win.base && p.y >= win.base && p.vy > 0.0 {
                    if w.rng.chance(0.6) {
                        if let Some(pile) = w.piles.get_mut(&win.addr) {
                            pile.deposit(p.x - win.left, p.size * 0.3);
                        }
                        continue 'outer;
                    }
                    break;
                }
                if inside && p.y >= win.base && p.y < win.bottom {
                    break;
                }
            }
            if p.y >= w.h - 2.0 {
                w.ground.deposit(p.x, p.size * 0.3);
                continue;
            }
            if p.x > -60.0 && p.x < w.w + 60.0 {
                keep.push(p);
            }
        }
        self.bits = keep;
    }

    /// Cursor brush: petals swirl up instead of puffs.
    pub fn wipe(&mut self, w: &mut World, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let hits = w.wipe_collect(a, b, r);
        let vx = ((b.0 - a.0) / dt.max(1e-3)).clamp(-1500.0, 1500.0) * 0.4;
        let mut total = 0.0;
        for (x, base, amt) in hits {
            total += amt;
            if amt <= 0.3 {
                continue;
            }
            let count = ((amt / 8.0 + w.rng.f()) as usize).min(3);
            for _ in 0..count {
                let vy = -w.rng.range(90.0, 240.0);
                self.kick(w, x, base - amt * 0.5, 1, vx, vy);
            }
        }
        total
    }

    /// A circle was drawn through petals: they gather into a heart that floats up.
    pub fn petal_heart(&mut self, w: &mut World, cx: f32, cy: f32, amount: f32, now: f64) -> bool {
        if amount < 25.0 {
            return false;
        }
        self.bits
            .retain(|p| ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt() >= 160.0);
        let size = (40.0 + amount * 0.1).min(76.0);
        self.hearts.push(Heart {
            x: cx,
            y: cy,
            born: now,
            size,
            big: true,
        });
        w.sparkle(cx, cy, size * 0.4, 8);
        log::info!("petal heart at {} {:.0}", w.name, cx);
        true
    }

    pub(crate) fn purr_heart(&mut self, x: f32, y: f32, now: f64) {
        self.hearts.push(Heart {
            x,
            y,
            born: now,
            size: 11.0,
            big: false,
        });
    }

    fn step_hearts(&mut self, w: &mut World, now: f64, dt: f32) {
        let mut pops = vec![];
        self.hearts.retain_mut(|h| {
            let age = (now - h.born) as f32;
            if h.big {
                h.y -= 55.0 * dt;
                h.x += (age * 2.5).sin() * 22.0 * dt;
                if age > 2.6 {
                    pops.push((h.x, h.y, h.size));
                    return false;
                }
            } else {
                h.y -= 32.0 * dt;
                h.x += (age * 4.0).sin() * 14.0 * dt;
                if age > 1.6 {
                    return false;
                }
            }
            true
        });
        for (x, y, s) in pops {
            w.sparkle(x, y, s * 0.3, 14);
            self.confetti(w, x, y, 16);
            w.events.push(Event::Sparkle);
        }
    }

    // ── garden ──

    fn garden(&mut self, w: &mut World, cfg: &Config, now: f64) {
        if cfg.garden && now > self.next_flower {
            self.next_flower = now + (w.rng.range(15.0, 35.0) / cfg.time_scale.max(1.0)) as f64;
            self.plant(w);
        }
    }

    /// Sow a sprout on a window top or the ground, if there's room.
    pub fn plant(&mut self, w: &mut World) -> Option<BodyId> {
        let flowers: Vec<(Option<String>, f32)> = w
            .bodies
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::Flower(f) => Some((f.addr.clone(), f.dx)),
                _ => None,
            })
            .collect();
        let (addr, width) = if !w.wins.is_empty() && w.rng.chance(0.6) {
            let win = &w.wins[w.rng.below(w.wins.len())];
            (Some(win.addr.clone()), win.width)
        } else {
            (None, w.w)
        };
        if width < 120.0 {
            return None;
        }
        let here = flowers.iter().filter(|f| f.0 == addr).count();
        if here >= ((width / 220.0) as usize).clamp(1, 12) {
            return None;
        }
        for _ in 0..8 {
            let dx = w.rng.range(24.0, width - 24.0);
            if flowers
                .iter()
                .any(|f| f.0 == addr && (f.1 - dx).abs() < 30.0)
            {
                continue;
            }
            let fl = Flower {
                addr: addr.clone(),
                dx,
                kind: w.rng.below(5),
                growth: 0.0,
                phase: w.rng.range(0.0, TAU),
                wiggle: 0.0,
            };
            let id = w.new_id();
            let mut b = Body::new(id, 0.0, 0.0, vec![6.0], Kind::Flower(fl));
            b.fixed = true;
            b.hidden = true;
            b.extent = Some([-11.0, -sp::FLOWER_H + 1.0, sp::FLOWER_W, sp::FLOWER_H]);
            w.bodies.insert(0, b);
            return Some(id);
        }
        None
    }

    // ── lanterns ──

    fn lantern_hover(&mut self, w: &World, cfg: &Config, dt: f32) {
        if !cfg.lanterns {
            return;
        }
        self.swing.retain(|_, v| {
            *v *= 1.0 - 0.7 * dt;
            *v > 0.02
        });
        let Some(c) = w.cursor_now.filter(|_| w.cursor_moving) else {
            return;
        };
        for win in &w.wins {
            for (k, &(x, y)) in lantern_string(win).1.iter().enumerate() {
                if (c.0 - x).abs() < 12.0 && c.1 > y && c.1 < y + 26.0 {
                    self.swing.insert((win.addr.clone(), k), 1.0);
                }
            }
        }
    }

    // ── showers ──

    pub fn start_shower(&mut self, now: f64, len: f32) {
        self.shower_from = now;
        self.shower_len = len;
    }

    /// A shower has passed: the flowers perk up.
    pub fn after_shower(&mut self, w: &mut World) {
        for b in &mut w.bodies {
            if let Kind::Flower(f) = &mut b.kind {
                f.wiggle = 1.0; // flowers perk up
            }
        }
    }

    pub fn showering(&self, now: f64) -> bool {
        let age = (now - self.shower_from) as f32;
        (0.0..self.shower_len).contains(&age)
    }

    fn step_shower(&mut self, w: &mut World, dt: f32, now: f64, wind: f32) {
        if self.showering(now) {
            let age = (now - self.shower_from) as f32;
            let env = (age / self.shower_len * PI).sin();
            let n = (w.w * 0.12 * env * dt + w.rng.f()) as usize;
            for _ in 0..n {
                self.drops.push(Drop {
                    x: w.rng.range(-20.0, w.w + 20.0),
                    y: w.rng.range(-30.0, -5.0),
                    vy: w.rng.range(520.0, 720.0),
                    depth: w.rng.below(2) as u8,
                    lander: w.rng.chance(0.3),
                });
            }
        }
        let mut keep = Vec::with_capacity(self.drops.len());
        for mut d in std::mem::take(&mut self.drops) {
            let oy = d.y;
            d.y += d.vy * dt;
            d.x += wind * 0.4 * dt;
            let mut hit = None;
            for win in w.wins.iter().rev().filter(|_| d.lander) {
                let inside = d.x >= win.left && d.x < win.right;
                if inside && oy < win.base && d.y >= win.base {
                    let h = w
                        .piles
                        .get(&win.addr)
                        .map_or(0.0, |p| p.height_under(d.x - win.left, 2.0));
                    hit = Some(win.base - h);
                    break;
                }
                if inside && d.y >= win.base && d.y < win.bottom {
                    break; // behind a higher window: keep falling in front of it
                }
            }
            if hit.is_none() && d.y >= w.h - 2.0 {
                hit = Some(w.h - w.ground.height_under(d.x, 2.0));
            }
            match hit {
                Some(y) => {
                    if w.rng.chance(0.45) {
                        self.splashes.push((d.x, y, now));
                    }
                }
                None => keep.push(d),
            }
        }
        self.drops = keep;
        if self.splashes.len() > 90 {
            let extra = self.splashes.len() - 90;
            self.splashes.drain(..extra);
        }
        self.splashes.retain(|s| now - s.2 < 0.5);
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y - 26.0);
        if let Kind::Flower(f) = &mut w.bodies[i].kind {
            let bloomed = f.stage() < 2;
            if bloomed {
                f.growth = 2.0;
            } else {
                f.wiggle = 1.0;
            }
            if bloomed {
                w.sparkle(x, y, 8.0, 10);
                w.events.push(Event::Sparkle);
            } else {
                w.sparkle(x, y, 6.0, 5);
            }
            return;
        }
        self.folk_click(w, id, now);
    }

    // ── drawing ──

    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let colors: Vec<(f32, f32, f32)> = cfg
            .petal_colors
            .iter()
            .map(|c| {
                let v = rgb(c);
                (v[0], v[1], v[2])
            })
            .collect();
        let nowf = now as f32;
        let cols2 = colors.clone();
        f.litter = Some(sp_.get("petal-litter", || sp::petal_litter(&cols2)));
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Petals, [0.0; 4], [0.0; 4]);
            }
        }
        f.pile(&w.ground, 0.0, w.h, PileStyle::Petals, [0.0; 4], [0.0; 4]);
        // garden
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            if let Kind::Flower(fl) = &b.kind {
                let (kind, stage) = (fl.kind, fl.stage());
                let reg = sp_.get(&format!("flower:{kind}:{stage}"), || {
                    sp::flower(kind, stage)
                });
                let sway = (nowf * 1.3 + fl.phase).sin() * 0.05
                    + fl.wiggle * (nowf * 14.0).sin() * 0.25
                    + cfg.wind * 0.002;
                let s = if stage == 0 { 0.8 } else { 1.0 } + fl.wiggle * 0.08;
                f.front.push(Inst::pivot(
                    &reg,
                    b.x,
                    b.y,
                    -reg.w * s / 2.0,
                    -(reg.h - 1.0) * s,
                    reg.w * s,
                    reg.h * s,
                    sway,
                ));
            }
        }
        if cfg.lanterns {
            self.lanterns(w, sp_, f, now);
        }
        self.draw_folk(w, sp_, f, now);
        let petal = |sp_: &mut Sprites, shape: u8, c: u8, whole: bool| {
            let col = colors[c as usize % colors.len()];
            if whole {
                sp_.get(&format!("blossom:{c}"), || sp::blossom(col))
            } else {
                sp_.get(&format!("petal:{shape}:{c}"), || {
                    sp::petal(shape as usize, col)
                })
            }
        };
        let mask = cfg.mask_windows();
        for i in 0..self.x.len() {
            if self.y[i] < -30.0 || (mask && w.covered(self.x[i], self.y[i])) {
                continue;
            }
            let s = self.size[i] * if self.whole[i] { 1.6 } else { 1.0 };
            let sx = s * (0.3 + 0.7 * (nowf * self.flip[i] + self.phase[i]).cos().abs());
            let reg = petal(sp_, self.shape[i], self.color[i], self.whole[i]);
            f.front.push(Inst::pivot(
                &reg,
                self.x[i],
                self.y[i],
                -sx / 2.0,
                -s / 2.0,
                sx,
                s,
                self.rot[i],
            ));
        }
        for p in &self.bits {
            let sx = p.size * (0.35 + 0.65 * (nowf * 2.4 + p.phase).cos().abs());
            let reg = petal(sp_, p.shape, p.color, false);
            f.front.push(Inst::pivot(
                &reg,
                p.x,
                p.y,
                -sx / 2.0,
                -p.size / 2.0,
                sx,
                p.size,
                p.rot,
            ));
        }
        // sun-shower
        if !self.drops.is_empty() || !self.splashes.is_empty() {
            let streaks: Vec<_> = (0..2)
                .map(|d| {
                    let (len, wid, a) = [(12.0, 1.0, 0.4), (17.0, 1.3, 0.6)][d];
                    sp_.get(&format!("spring-streak:{d}"), || {
                        spr::streak(len, wid, [0.86, 0.92, 1.0], a)
                    })
                })
                .collect();
            let angle = -(cfg.wind * 0.4).atan2(620.0);
            for d in &self.drops {
                let r = &streaks[d.depth as usize];
                f.front.push(Inst::pivot(
                    r,
                    d.x,
                    d.y,
                    -r.w / 2.0,
                    -r.h + 3.0,
                    r.w,
                    r.h,
                    angle,
                ));
            }
            let ring = sp_.get("ripple", || spr::ripple([0.88, 0.91, 1.0]));
            for &(x, y, born) in &self.splashes {
                let a = ((now - born) / 0.5) as f32;
                let s = 0.25 + 0.3 * a;
                f.front
                    .push(Inst::centered(&ring, x, y, ring.w * s, ring.h * s).alpha(1.0 - a));
            }
        }
        let deb = sp_.get("petal-sparkle", || sps::flake([1.0, 0.92, 0.96], 0.95));
        for p in &w.debris {
            f.front.push(Inst::at(
                &deb,
                p.x - p.size,
                p.y - p.size,
                p.size * 2.0,
                p.size * 2.0,
            ));
        }
        for h in &self.hearts {
            let age = (now - h.born) as f32;
            if h.big {
                let cols3 = colors.clone();
                let reg = sp_.get("petal-heart", || sp::petal_heart(&cols3));
                let grow = (age / 0.35).min(1.0);
                let beat = 1.0 + 0.06 * (age * 9.0).sin();
                let s = h.size * grow * beat;
                let pop = if age > 2.3 {
                    1.0 - (age - 2.3) / 0.3
                } else {
                    1.0
                };
                f.front
                    .push(Inst::centered(&reg, h.x, h.y, s, s * reg.h / reg.w).alpha(pop));
            } else {
                let reg = sp_.get("heart", || sp::heart((1.0, 0.55, 0.7)));
                f.front.push(
                    Inst::centered(&reg, h.x, h.y, h.size, h.size * 0.94)
                        .alpha((1.6 - age).min(1.0)),
                );
            }
        }
    }

    fn lanterns(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let white = sp_.white;
        let nowf = now as f32;
        let mut idx = 0usize;
        for win in &w.wins {
            let (line, spots) = lantern_string(win);
            for seg in line.windows(2) {
                f.line(&white, seg[0], seg[1], 1.2, [0.42, 0.3, 0.32, 0.85]);
            }
            for (k, &(x, y)) in spots.iter().enumerate() {
                let c = idx % sp::LANTERNS.len();
                let lvl = ((lantern_level(idx, now) * 4.0) as usize).min(3);
                let reg = sp_.get(&format!("lantern:{c}:{lvl}"), || {
                    sp::lantern(sp::LANTERNS[c], (lvl + 1) as f32 / 4.0)
                });
                let swing = self
                    .swing
                    .get(&(win.addr.clone(), k))
                    .copied()
                    .unwrap_or(0.0);
                let angle =
                    (nowf * 1.3 + idx as f32 * 0.8).sin() * 0.06 + swing * (nowf * 5.5).sin() * 0.4;
                let s = 0.8;
                f.front.push(Inst::pivot(
                    &reg,
                    x,
                    y,
                    -reg.w * s / 2.0,
                    0.0,
                    reg.w * s,
                    reg.h * s,
                    angle,
                ));
                idx += 1;
            }
        }
    }
}

/// Glow of lantern i at time t (shared with the OpenRGB lantern effect).
pub fn lantern_level(i: usize, t: f64) -> f32 {
    let (i, t) = (i as f32, t as f32);
    0.55 + 0.45 * (0.5 + 0.5 * (t * 1.2 + i * 0.9).sin())
}

/// The sagging string along a window top and where its lanterns hang.
/// A polyline or a list of points on screen.
pub(crate) type Pts = Vec<(f32, f32)>;

pub(crate) fn lantern_string(win: &Win) -> (Pts, Pts) {
    if win.width < 260.0 {
        return (vec![], vec![]);
    }
    let hooks = ((win.width / 240.0) as usize + 1).max(2);
    let sag = 16.0;
    let (mut line, mut spots) = (vec![], vec![]);
    for i in 0..hooks - 1 {
        let x0 = win.left + 10.0 + (win.width - 20.0) * i as f32 / (hooks - 1) as f32;
        let x1 = win.left + 10.0 + (win.width - 20.0) * (i + 1) as f32 / (hooks - 1) as f32;
        let y = |t: f32| win.base + 1.0 + sag * 4.0 * t * (1.0 - t);
        for j in 0..=12 {
            let t = j as f32 / 12.0;
            line.push((x0 + (x1 - x0) * t, y(t)));
        }
        let k = (((x1 - x0) / 95.0) as usize).max(1);
        for m in 0..k {
            let t = (m as f32 + 0.5) / k as f32;
            spots.push((x0 + (x1 - x0) * t, y(t)));
        }
    }
    (line, spots)
}

pub(super) fn update_flower(b: &mut Body, f: &mut Flower, w: &mut World, dt: f32, time_scale: f32) {
    let (base, x, h) = match &f.addr {
        Some(a) => match w.win(a) {
            Some(win) => {
                if f.dx > win.width - 6.0 {
                    b.gone = true;
                    return;
                }
                let h = w.piles.get(a).map_or(0.0, |p| p.height_under(f.dx, 4.0));
                (win.base, win.left + f.dx, h)
            }
            None => {
                if w.alive.contains(a) {
                    b.hidden = true;
                } else {
                    b.gone = true;
                }
                return;
            }
        },
        None => (w.h, f.dx, w.ground.height_under(f.dx, 4.0)),
    };
    b.hidden = false;
    if f.stage() == 0 && h > 9.0 {
        // buried: pop!
        for _ in 0..4 {
            let (vx, vy) = (w.rng.range(-60.0, 60.0), w.rng.range(-120.0, -50.0));
            w.add_debris(x, base - h, vx, vy, 2.0, 0.5);
        }
        b.gone = true;
        return;
    }
    b.x = x;
    b.y = base - h * 0.45;
    f.growth = (f.growth + dt * time_scale / GROW_SECS).min(2.0);
    f.wiggle *= 1.0 - 2.5 * dt;
}

// ───────────── controller ─────────────

pub struct SpringCtl {
    rng: crate::util::Rng,
    circle: CircleDetector,
    gathered: VecDeque<(f64, usize, f32)>,
    last_move: f64,
    started: bool,
    next_shower: f64,
    shower_end: Option<f64>,
}

impl SpringCtl {
    pub fn new(_cfg: &Config) -> SpringCtl {
        SpringCtl {
            rng: crate::util::Rng::from_time(),
            circle: CircleDetector::default(),
            gathered: VecDeque::new(),
            last_move: 0.0,
            started: false,
            next_shower: 0.0,
            shower_end: None,
        }
    }

    pub fn on_wiped(&mut self, now: f64, mon: usize, amount: f32) {
        self.gathered.push_back((now, mon, amount));
    }

    /// Start a sun-shower on every visible monitor now.
    pub fn shower(&mut self, mons: &mut [Monitor], now: f64) {
        let mut first = true;
        for m in mons.iter_mut().filter(|m| !m.world.hidden) {
            if let ModeSim::Spring(s) = &mut m.sim {
                s.start_shower(now, SHOWER_LEN);
            }
            if first {
                m.world.events.push(Event::Shower(SHOWER_LEN));
                first = false;
            }
        }
        self.shower_end = Some(now + SHOWER_LEN as f64);
        log::info!("sun-shower");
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
        if !self.started {
            self.started = true;
            self.last_move = now;
            self.next_shower = now
                + self
                    .rng
                    .range(cfg.shower_interval[0], cfg.shower_interval[1]) as f64
                    * 0.5;
        }
        if moving {
            self.last_move = now;
        }
        let resting = cur.is_some() && now - self.last_move > 1.5 && !dragging;
        for m in mons.iter_mut() {
            m.world.cursor_rest = if resting { m.world.cursor_now } else { None };
        }
        while self
            .gathered
            .front()
            .is_some_and(|g| now - g.0 > CIRCLE_WINDOW + 0.5)
        {
            self.gathered.pop_front();
        }
        if let (Some(c), true) = (cur, cfg.petal_hearts) {
            if dragging {
                self.circle.reset();
            } else if let Some((gx, gy, t0)) = self.circle.feed(now, c.0, c.1) {
                for (mi, m) in mons.iter_mut().enumerate() {
                    let (lx, ly) = (gx - m.gx, gy - m.gy);
                    if lx < 0.0 || ly < 0.0 || lx >= m.world.w || ly >= m.world.h {
                        continue;
                    }
                    let amount: f32 = self
                        .gathered
                        .iter()
                        .filter(|g| g.1 == mi && g.0 >= t0 - 0.2)
                        .map(|g| g.2)
                        .sum();
                    self.gathered.retain(|g| g.1 != mi);
                    if let ModeSim::Spring(s) = &mut m.sim {
                        s.petal_heart(&mut m.world, lx, ly, amount, now);
                    }
                    break;
                }
            }
        }
        if mons.iter().all(|m| m.world.hidden) {
            return;
        }
        if cfg.showers && now >= self.next_shower {
            self.next_shower = now
                + SHOWER_LEN as f64
                + self
                    .rng
                    .range(cfg.shower_interval[0], cfg.shower_interval[1]) as f64;
            self.shower(mons, now);
        }
        if let Some(end) = self.shower_end
            && now >= end
        {
            self.shower_end = None;
            for m in mons.iter_mut() {
                if let ModeSim::Spring(s) = &mut m.sim {
                    s.after_shower(&mut m.world);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    pub(crate) fn setup() -> (World, SpringSim, Config) {
        let cfg = Config::defaults(ModeKind::Spring);
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
        w.wins.push(Win {
            addr: "w".into(),
            left: 100.0,
            base: 300.0,
            width: 1700.0,
            right: 1800.0,
            bottom: 1400.0,
        });
        w.piles
            .insert("w".into(), Pile::new(1700.0, cfg.max_pile_window));
        w.alive.insert("w".into());
        let s = SpringSim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    pub(crate) fn run(w: &mut World, s: &mut SpringSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 14.0, *t);
        }
    }

    #[test]
    fn petals_pile_up_and_stay_bounded() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.time_scale = 8.0;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 60.0);
        assert!(w.piles["w"].max() <= cfg.max_pile_window + 0.01);
        assert!(w.piles["w"].max() > 3.0);
        assert!(w.ground.max() > 5.0);
        assert!(w.ground.max() <= cfg.max_pile_ground + 0.01);
    }

    #[test]
    fn circle_makes_a_heart_that_pops_into_petals() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(
            !s.petal_heart(&mut w, 900.0, 250.0, 5.0, t),
            "too few petals"
        );
        assert!(s.petal_heart(&mut w, 900.0, 250.0, 120.0, t));
        assert_eq!(s.hearts.iter().filter(|h| h.big).count(), 1);
        s.bits.clear();
        w.events.clear();
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert!(s.hearts.iter().all(|h| !h.big), "heart should have popped");
        assert!(w.events.contains(&Event::Sparkle));
    }

    #[test]
    fn flowers_grow_and_bloom_on_click() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        let id = (0..50).find_map(|_| s.plant(&mut w)).expect("planted");
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let stage = |w: &World| match &w.bodies[w.body_index(id).unwrap()].kind {
            Kind::Flower(f) => f.stage(),
            _ => unreachable!(),
        };
        assert_eq!(stage(&w), 0);
        // grows to a bud on its own
        let i = w.body_index(id).unwrap();
        if let Kind::Flower(f) = &mut w.bodies[i].kind {
            f.growth = 0.99;
        }
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert_eq!(stage(&w), 1);
        s.on_click(&mut w, id, t);
        assert_eq!(stage(&w), 2);
        assert!(!w.bodies[w.body_index(id).unwrap()].hidden);
    }

    #[test]
    fn shower_falls_and_passes() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        s.start_shower(t, 3.0);
        run(&mut w, &mut s, &cfg, &mut t, 1.5);
        assert!(s.showering(t));
        // most drops fall in front of the window rather than all splashing on its top
        let in_front = s
            .drops
            .iter()
            .filter(|d| d.x > 100.0 && d.x < 1800.0 && d.y > 400.0)
            .count();
        assert!(in_front > 20, "drops in front of the window: {in_front}");
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert!(!s.showering(t));
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert!(s.drops.is_empty(), "every drop should have landed");
    }

    #[test]
    fn lanterns_hang_along_wide_windows() {
        let (w, _, _) = setup();
        let (line, spots) = lantern_string(&w.wins[0]);
        assert!(line.len() > 10);
        assert!(spots.len() >= 10);
        assert!(
            spots
                .iter()
                .all(|&(x, y)| x > 100.0 && x < 1800.0 && (300.0..320.0).contains(&y))
        );
        let tiny = Win {
            addr: "t".into(),
            left: 0.0,
            base: 0.0,
            width: 200.0,
            right: 200.0,
            bottom: 100.0,
        };
        assert!(lantern_string(&tiny).1.is_empty());
    }
    #[test]
    fn shaken_piles_throw_petals_not_snow() {
        let (mut w, mut s, _) = setup();
        w.piles
            .get_mut("w")
            .unwrap()
            .h
            .iter_mut()
            .for_each(|v| *v = 12.0);
        s.bits.clear();
        w.debris.clear();
        let mut p = w.piles.remove("w").unwrap();
        let spots = w.shake_pile(&mut p, 100.0, 300.0, 0.45);
        let mut sim = ModeSim::Spring(s);
        sim.shaken(&mut w, &spots);
        let ModeSim::Spring(s) = sim else {
            unreachable!()
        };
        assert!(p.max() < 7.0, "the pile was knocked down");
        assert!(s.bits.len() > 50, "real petals fly: {}", s.bits.len());
        assert!(w.debris.is_empty(), "no snow-like clumps");
    }
}
