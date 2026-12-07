//! Leaves: cozy autumn. Leaves flutter down into piles, a hedgehog trundles
//! through them, you rake with the cursor, gusts swirl everything, acorns drop,
//! mushrooms sprout and a squirrel visits.

use super::core::{
    BIN, Body, BodyId, CIRCLE_WINDOW, Support, World, ballistic, move_along, pile_height,
    surface_of,
};
use super::kinds::{Acorn, Hedgehog, HogState, HogTarget, Kind, SqState, Squirrel};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sim::core::CircleDetector;
use crate::sprites::{self, Sprites, leaves as sp, snow as sps};
use crate::util::rgb;
use std::collections::VecDeque;
use std::f32::consts::PI;

const LEAF_REPOSE: f32 = 1.8;
const LEAF_LAND: f32 = 0.5;
const BITS_MAX: usize = 450;

/// A kicked-up / blown leaf in the air.
#[derive(Clone, Copy)]
pub struct Bit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    rot: f32,
    spin: f32,
    shape: u8,
    color: u8,
    phase: f32,
}

pub struct Mushroom {
    x: f32,
    kind: usize,
    born: f64,
}

pub struct LeavesSim {
    x: Vec<f32>,
    y: Vec<f32>,
    size: Vec<f32>,
    speed: Vec<f32>,
    shape: Vec<u8>,
    color: Vec<u8>,
    rot: Vec<f32>,
    spin: Vec<f32>,
    phase: Vec<f32>,
    sway: Vec<f32>,
    flip: Vec<f32>,
    bits: Vec<Bit>,
    ncol: usize,
    pub gust_from: f64,
    pub gust_dir: f32,
    pub gust_env: f32,
    mushrooms: Vec<Mushroom>,
    next_mush: f64,
    spawned: bool,
    wisps: Vec<(f32, f32, f64)>,
}

impl LeavesSim {
    pub fn new(w: &mut World, cfg: &Config) -> LeavesSim {
        w.ground.repose = LEAF_REPOSE;
        let n = ((w.w * w.h / 31000.0 * cfg.density) as usize).max(8);
        let ncol = cfg.leaf_colors.len().max(1);
        let r = &mut w.rng;
        LeavesSim {
            x: (0..n).map(|_| r.range(0.0, w.w)).collect(),
            y: (0..n).map(|_| r.range(-40.0, w.h)).collect(),
            size: (0..n).map(|_| r.range(14.0, 26.0)).collect(),
            speed: (0..n).map(|_| r.range(35.0, 70.0)).collect(),
            shape: (0..n).map(|_| r.below(sp::SHAPES) as u8).collect(),
            color: (0..n).map(|_| r.below(ncol) as u8).collect(),
            rot: (0..n).map(|_| r.range(0.0, 2.0 * PI)).collect(),
            spin: (0..n).map(|_| r.range(-2.5, 2.5)).collect(),
            phase: (0..n)
                .map(|_| r.range(0.0, std::f32::consts::TAU))
                .collect(),
            sway: (0..n).map(|_| r.range(15.0, 45.0)).collect(),
            flip: (0..n).map(|_| r.range(0.8, 2.6)).collect(),
            bits: vec![],
            ncol,
            gust_from: -10.0,
            gust_dir: 1.0,
            gust_env: 0.0,
            mushrooms: vec![],
            next_mush: 0.0,
            spawned: false,
            wisps: vec![],
        }
    }

    fn respawn(&mut self, w: &mut World, i: usize) {
        self.x[i] = w.rng.range(-60.0, w.w + 60.0);
        self.y[i] = w.rng.range(-40.0, -10.0);
        self.color[i] = w.rng.below(self.ncol) as u8;
        self.shape[i] = w.rng.below(sp::SHAPES) as u8;
    }

    pub fn kick(&mut self, w: &mut World, x: f32, y: f32, n: usize, vx: f32, vy: f32) {
        for _ in 0..n {
            self.bits.push(Bit {
                x,
                y,
                vx: vx + w.rng.normal(0.0, 30.0),
                vy: vy + w.rng.normal(0.0, 25.0),
                size: w.rng.range(11.0, 19.0),
                rot: w.rng.range(0.0, std::f32::consts::TAU),
                spin: w.rng.range(-6.0, 6.0),
                shape: w.rng.below(sp::SHAPES) as u8,
                color: w.rng.below(self.ncol) as u8,
                phase: w.rng.range(0.0, std::f32::consts::TAU),
            });
        }
        if self.bits.len() > BITS_MAX {
            let extra = self.bits.len() - BITS_MAX;
            self.bits.drain(..extra);
        }
    }

    /// A window's pile was shaken off: real leaves tumble down (and land again).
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

    fn wind_at(&mut self, now: f64, base: f32) -> (f32, f32) {
        let age = now - self.gust_from;
        let env = if (0.0..3.2).contains(&age) {
            ((age / 3.2) as f32 * PI).sin()
        } else {
            0.0
        };
        self.gust_env = env;
        (base + self.gust_dir * 230.0 * env, env)
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawned = true;
            self.next_mush = now + 5.0;
            if cfg.hedgehog {
                let x = w.rng.range(100.0, (w.w - 100.0).max(101.0));
                let hog = Hedgehog {
                    facing: w.rng.sign(),
                    state: HogState::Walk,
                    until: now + w.rng.range(5.0, 10.0) as f64,
                    next_nap: now + w.rng.range(40.0, 90.0) as f64,
                    target: HogTarget::None,
                    roll_v: 0.0,
                    angle: 0.0,
                    achoo_until: 0.0,
                    kick_t: 0.0,
                };
                let id = w.add_body(x, w.h, vec![14.0 * sp::HOG_S], Kind::Hedgehog(hog));
                let i = w.body_index(id).unwrap();
                w.bodies[i].support = Some(Support::Ground);
                w.bodies[i].extent = Some([
                    -24.0 * sp::HOG_S,
                    -31.0 * sp::HOG_S,
                    48.0 * sp::HOG_S,
                    34.0 * sp::HOG_S,
                ]);
            }
        }
        for p in w.piles.values_mut() {
            p.repose = LEAF_REPOSE;
        }
        let (wnd, gust) = self.wind_at(now, wind);
        let acc = cfg.accumulation_rate * cfg.time_scale;
        let nowf = now as f32;
        for i in 0..self.x.len() {
            let oy = self.y[i];
            let swirl = (self.y[i] * 0.012 + nowf * 2.2 + self.phase[i]).sin() * 90.0 * gust;
            self.x[i] += (wnd * 0.7 + (nowf * 1.1 + self.phase[i]).sin() * self.sway[i]) * dt;
            self.y[i] += (self.speed[i] * (1.0 + 0.25 * (nowf * 2.3 + self.phase[i]).sin())
                + swirl)
                * cfg.fall_speed.max(0.05)
                * dt;
            self.rot[i] += self.spin[i] * (1.0 + 2.0 * gust) * dt;
            if self.x[i] < -80.0 {
                self.x[i] += w.w + 160.0;
            } else if self.x[i] > w.w + 80.0 {
                self.x[i] -= w.w + 160.0;
            }
            let (x, y) = (self.x[i], self.y[i]);
            let mut landed = false;
            for win in w.wins.iter().rev() {
                let inside = x >= win.left && x < win.right;
                if inside && oy < win.base && y >= win.base {
                    if w.rng.chance(LEAF_LAND) {
                        if let Some(p) = w.piles.get_mut(&win.addr) {
                            p.deposit(x - win.left, self.size[i] * 0.28 * acc);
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
                w.ground.deposit(x, self.size[i] * 0.45 * acc);
                self.respawn(w, i);
            }
        }
        if gust > 0.3 {
            self.lift(w, gust, dt);
        }
        self.step_bits(w, dt, now, wnd);
        let wins = w.wins.clone();
        for win in &wins {
            let Some(p) = w.piles.get_mut(&win.addr) else {
                continue;
            };
            let [l, r] = p.settle();
            let mut spills = vec![];
            for (side, v) in [(0usize, l), (1, r)] {
                p.spill[side] += v;
                if p.spill[side] > 5.0 {
                    p.spill[side] = 0.0;
                    spills.push(side);
                }
            }
            for side in spills {
                let x = if side == 0 {
                    win.left - 3.0
                } else {
                    win.right + 3.0
                };
                self.kick(
                    w,
                    x,
                    win.base - 3.0,
                    1,
                    if side == 0 { -40.0 } else { 40.0 },
                    -30.0,
                );
            }
        }
        w.ground.settle();
        self.mushrooms(w, cfg, now);
        self.critters(w, now, dt);
        w.bodies.retain(|b| !b.gone);
        w.step_debris(dt);
        w.step_bodies(dt);
        self.wisps.retain(|x| now - x.2 < 2.4);
    }

    fn step_bits(&mut self, w: &mut World, dt: f32, now: f64, wnd: f32) {
        let nowf = now as f32;
        let mut keep = Vec::with_capacity(self.bits.len());
        let bits = std::mem::take(&mut self.bits);
        'outer: for mut p in bits {
            let oy = p.y;
            p.vy = (p.vy + 320.0 * dt).min(85.0 + 40.0 * (nowf * 3.0 + p.phase).sin());
            p.vx += (wnd * 0.5 - p.vx) * 1.6 * dt;
            p.x += (p.vx + (nowf * 3.3 + p.phase).sin() * 25.0) * dt;
            p.y += p.vy * dt;
            p.rot += p.spin * dt;
            for win in w.wins.iter().rev() {
                let inside = p.x >= win.left && p.x < win.right;
                if inside && oy < win.base && p.y >= win.base && p.vy > 0.0 {
                    if w.rng.chance(0.6) {
                        if let Some(pile) = w.piles.get_mut(&win.addr) {
                            pile.deposit(p.x - win.left, p.size * 0.35);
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
                w.ground.deposit(p.x, p.size * 0.35);
                continue;
            }
            if p.x > -60.0 && p.x < w.w + 60.0 {
                keep.push(p);
            }
        }
        self.bits = keep;
    }

    fn lift(&mut self, w: &mut World, gust: f32, dt: f32) {
        for (addr, left, base) in w.pile_targets() {
            let pile = match &addr {
                None => &mut w.ground,
                Some(a) => match w.piles.get_mut(a) {
                    Some(p) => p,
                    None => continue,
                },
            };
            if pile.max() < 3.0 || w.rng.f() > gust * dt * 14.0 {
                continue;
            }
            let i = w.rng.below(pile.h.len());
            if pile.h[i] < 2.0 {
                continue;
            }
            let (a, b) = (i.saturating_sub(2), (i + 3).min(pile.h.len()));
            pile.h[a..b]
                .iter_mut()
                .for_each(|v| *v = (*v - 1.2).max(0.0));
            let top = base - pile.h[i];
            let vy = -w.rng.range(120.0, 260.0);
            self.kick(w, left + i as f32 * BIN, top, 2, self.gust_dir * 180.0, vy);
        }
    }

    pub fn gust(&mut self, w: &mut World, now: f64, dir: f32) {
        self.gust_from = now;
        self.gust_dir = dir;
        for i in 0..4 {
            let x = w.w * if dir > 0.0 { 0.1 } else { 0.9 } + w.rng.range(-200.0, 200.0);
            let y = w.rng.range(0.15, 0.85) * w.h;
            self.wisps.push((x, y, now + i as f64 * 0.25));
        }
        for b in &mut w.bodies {
            if let Kind::Hedgehog(h) = &mut b.kind {
                hog_wake(h, now, &mut w.rng);
            }
        }
    }

    /// Cursor brush: kicks real leaves up instead of puffs.
    pub fn wipe(&mut self, w: &mut World, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let hits = w.wipe_collect(a, b, r);
        let vx = ((b.0 - a.0) / dt.max(1e-3)).clamp(-1500.0, 1500.0) * 0.45;
        let mut total = 0.0;
        for (x, base, amt) in hits {
            total += amt;
            if amt <= 0.3 {
                continue;
            }
            let count = ((amt / 10.0 + w.rng.f()) as usize).min(2);
            for _ in 0..count {
                let vy = -w.rng.range(80.0, 220.0);
                self.kick(w, x, base - amt * 0.5, 1, vx, vy);
            }
        }
        total
    }

    /// A circle was drawn: heap the swept leaves into a tall pile below it.
    pub fn rake(&mut self, w: &mut World, cx: f32, cy: f32, amount: f32) {
        if amount < 40.0 {
            return;
        }
        let mut best: Option<(Option<String>, f32, f32)> = None;
        for win in &w.wins {
            if cx >= win.left
                && cx < win.right
                && win.base >= cy - 50.0
                && best.as_ref().is_none_or(|b| win.base < b.2)
            {
                best = Some((Some(win.addr.clone()), win.left, win.base));
            }
        }
        let (addr, left, base) = best.unwrap_or((None, 0.0, w.h));
        let pile = match &addr {
            None => &mut w.ground,
            Some(a) => match w.piles.get_mut(a) {
                Some(p) => p,
                None => return,
            },
        };
        let i0 = (cx - left) / BIN;
        let bump: Vec<f32> = (0..pile.h.len())
            .map(|i| (-((i as f32 - i0).powi(2)) / (2.0 * 49.0)).exp())
            .collect();
        let sum: f32 = bump.iter().sum::<f32>().max(1e-6);
        let cap = pile.cap * 1.7;
        for (v, b) in pile.h.iter_mut().zip(bump) {
            *v = (*v + b * amount * 0.9 / sum).min(cap);
        }
        self.bits
            .retain(|p| ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt() >= 140.0);
        self.kick(w, cx, base - 10.0, 5, 0.0, -150.0);
        log::info!("raked a leaf pile at {} {:.0}", w.name, cx);
    }

    fn mushrooms(&mut self, w: &mut World, cfg: &Config, now: f64) {
        if !cfg.mushrooms {
            return;
        }
        let mut keep = vec![];
        for m in std::mem::take(&mut self.mushrooms) {
            let grown = (((now - m.born) / 20.0) as f32).min(1.0);
            if w.ground.height_under(m.x, 4.0) > 14.0 * grown + 6.0 {
                for _ in 0..4 {
                    let (vx, vy) = (w.rng.range(-60.0, 60.0), w.rng.range(-120.0, -50.0));
                    w.add_debris(m.x, w.h - 8.0, vx, vy, 2.0, 0.5); // pop!
                }
                continue;
            }
            keep.push(m);
        }
        self.mushrooms = keep;
        if now > self.next_mush {
            self.next_mush = now + w.rng.range(25.0, 60.0) as f64;
            if self.mushrooms.len() < 5 {
                let x = w.rng.range(40.0, w.w - 40.0);
                if w.ground.height_under(x, 4.0) < 8.0 {
                    let kind = w.rng.below(2);
                    self.mushrooms.push(Mushroom { x, kind, born: now });
                }
            }
        }
    }

    pub fn spawn_squirrel(&mut self, w: &mut World, now: f64) {
        if w.bodies.iter().any(|b| matches!(b.kind, Kind::Squirrel(_))) {
            return;
        }
        let d = w.rng.sign();
        let sq = Squirrel {
            facing: d,
            state: SqState::Run,
            carrying: false,
            until: 0.0,
            next_hop: now + w.rng.range(1.0, 3.0) as f64,
        };
        let x = if d > 0.0 { -30.0 } else { w.w + 30.0 };
        let id = w.add_body(x, w.h, vec![12.0 * sp::SQ_S], Kind::Squirrel(sq));
        let i = w.body_index(id).unwrap();
        w.bodies[i].support = Some(Support::Ground);
        w.bodies[i].extent = Some([
            -22.0 * sp::SQ_S,
            -34.0 * sp::SQ_S,
            44.0 * sp::SQ_S,
            36.0 * sp::SQ_S,
        ]);
        log::info!("a squirrel visits {}", w.name);
    }

    pub fn drop_acorn(&mut self, w: &mut World) {
        if w.bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Acorn(_)))
            .count()
            >= 5
        {
            return;
        }
        let x = w.rng.range(60.0, w.w - 60.0);
        let id = w.add_body(x, -10.0, vec![6.0], Kind::Acorn(Acorn::default()));
        let i = w.body_index(id).unwrap();
        w.bodies[i].vx = w.rng.range(-30.0, 30.0);
        w.bodies[i].extent = Some([-7.0, -15.0, 14.0, 16.0]);
    }

    fn critters(&mut self, w: &mut World, now: f64, dt: f32) {
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Hedgehog(h) => self.update_hog(&mut b, h, w, now, dt),
                Kind::Squirrel(s) => update_squirrel(&mut b, s, w, now, dt),
                Kind::Acorn(a) if !b.dragging => {
                    if b.support.is_some() && !a.bounced {
                        a.bounced = true;
                        a.roll = w.rng.range(-60.0, 60.0);
                        b.support = None;
                        b.vy = -140.0;
                        b.vx = a.roll;
                    } else if b.support.is_some() && a.roll.abs() > 2.0 {
                        move_along(w, &mut b, a.roll * dt, 8.0, 0.0);
                        a.roll *= 1.0 - 3.0 * dt;
                    }
                }
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
    }

    fn update_hog(&mut self, b: &mut Body, h: &mut Hedgehog, w: &mut World, now: f64, dt: f32) {
        if b.dragging {
            hog_wake(h, now, &mut w.rng);
            return;
        }
        if b.support.is_none() {
            return;
        }
        let surf = surface_of(w, b);
        let depth = surf
            .as_ref()
            .map_or(0.0, |s| pile_height(w, &s.0, s.1, 6.0));
        match h.state {
            HogState::Ball => {
                if !move_along(w, b, h.roll_v * dt, 14.0, 0.0) {
                    h.roll_v = -h.roll_v * 0.6;
                }
                h.angle += h.roll_v * dt / 13.0;
                h.roll_v *= 1.0 - 0.9 * dt;
                if depth > 3.0 {
                    self.hog_kick(w, b, h, 2.5, dt);
                }
                if now > h.until {
                    h.state = HogState::Walk;
                    h.angle = 0.0;
                    h.achoo_until = now + 0.9;
                    for _ in 0..6 {
                        let (vx, vy, s, life) = (
                            w.rng.range(20.0, 80.0) * h.facing,
                            w.rng.range(-60.0, 10.0),
                            w.rng.range(1.5, 2.5),
                            w.rng.range(0.3, 0.6),
                        );
                        w.add_debris(b.x + h.facing * 22.0, b.y - 10.0, vx, vy, s, life);
                    }
                    h.until = now + w.rng.range(4.0, 9.0) as f64;
                }
                return;
            }
            HogState::Nap => {
                if now > h.until {
                    hog_wake(h, now, &mut w.rng);
                }
                return;
            }
            _ => {}
        }
        // follow a resting cursor
        let cur = w.cursor_rest;
        if let Some(c) =
            cur.filter(|c| (c.0 - b.x).abs() < 260.0 && c.1 - b.y > -200.0 && c.1 - b.y < 40.0)
        {
            if h.state != HogState::Follow {
                h.state = HogState::Follow;
                h.until = now + 8.0;
            }
            if (c.0 - b.x).abs() > 18.0 {
                h.target = HogTarget::Cursor(c.0);
            } else {
                h.target = HogTarget::None;
                h.facing = if c.0 >= b.x { 1.0 } else { -1.0 };
            }
        } else if h.state == HogState::Follow {
            h.state = HogState::Walk;
            h.target = HogTarget::None;
            h.until = now + w.rng.range(3.0, 6.0) as f64;
        }
        if h.state == HogState::Follow {
            if let HogTarget::Cursor(tx) = h.target {
                h.facing = if tx > b.x { 1.0 } else { -1.0 };
                move_along(w, b, h.facing * 55.0 * dt, 18.0, 0.0);
            }
            if now > h.until {
                h.state = HogState::Walk;
                h.target = HogTarget::None;
            }
            return;
        }
        if h.state == HogState::Sniff {
            if now > h.until {
                h.state = HogState::Walk;
                h.until = now + w.rng.range(5.0, 12.0) as f64;
            }
            return;
        }
        // walking, maybe heading for a nap pile within ~600 px
        if h.target == HogTarget::None
            && now > h.next_nap
            && let Some((which, lx, _)) = &surf
        {
            let pile = match which {
                None => Some(&w.ground),
                Some(a) => w.piles.get(a),
            };
            if let Some(p) = pile {
                let i = (lx / BIN) as usize;
                let (lo, hi) = (i.saturating_sub(200), (i + 200).min(p.h.len()));
                if hi > lo {
                    let (bi, bv) =
                        p.h[lo..hi]
                            .iter()
                            .enumerate()
                            .fold(
                                (0, 0.0f32),
                                |acc, (k, v)| if *v > acc.1 { (k, *v) } else { acc },
                            );
                    if bv > 12.0 {
                        h.target = HogTarget::Nap((lo + bi) as f32 * BIN + BIN / 2.0);
                    }
                }
            }
        }
        if let HogTarget::Nap(tx) = h.target {
            let here = surf.as_ref().map_or(b.x, |s| s.1);
            if (tx - here).abs() < 6.0 {
                h.state = HogState::Nap;
                h.target = HogTarget::None;
                h.until = now + w.rng.range(20.0, 40.0) as f64;
                return;
            }
            h.facing = if tx > here { 1.0 } else { -1.0 };
        }
        let speed = 38.0 * (1.0 - (depth / 45.0).min(0.55));
        if !move_along(w, b, h.facing * speed * dt, 18.0, 0.3) {
            h.facing = -h.facing;
            if matches!(h.target, HogTarget::Nap(_)) {
                h.target = HogTarget::None;
            }
        }
        if depth > 4.0 {
            self.hog_kick(w, b, h, 1.0, dt);
        }
        if now > h.until && !matches!(h.target, HogTarget::Nap(_)) {
            let r = w.rng.f();
            if r < 0.4 {
                h.state = HogState::Sniff;
                h.until = now + w.rng.range(1.5, 3.0) as f64;
            } else {
                if r < 0.7 {
                    h.facing = -h.facing;
                }
                h.until = now + w.rng.range(5.0, 12.0) as f64;
            }
        }
    }

    /// Wading through a pile throws leaves up behind it.
    fn hog_kick(&mut self, w: &mut World, b: &Body, h: &mut Hedgehog, strength: f32, dt: f32) {
        h.kick_t += dt * 9.0 * strength;
        while h.kick_t > 1.0 {
            h.kick_t -= 1.0;
            let Some((which, lx, _)) = surface_of(w, b) else {
                return;
            };
            let pile = match &which {
                None => &mut w.ground,
                Some(a) => match w.piles.get_mut(a) {
                    Some(p) => p,
                    None => return,
                },
            };
            let i = ((lx / BIN) as usize).min(pile.h.len() - 1);
            let (a, e) = (i.saturating_sub(2), (i + 3).min(pile.h.len()));
            let mean = pile.h[a..e].iter().sum::<f32>() / (e - a) as f32;
            let take = mean.min(1.6 * strength);
            pile.h[a..e]
                .iter_mut()
                .for_each(|v| *v = (*v - take * 0.6).max(0.0));
            let vx = -h.facing * w.rng.range(40.0, 130.0) * strength;
            let vy = -w.rng.range(90.0, 200.0) * strength.min(1.6);
            self.kick(w, b.x - h.facing * 10.0, b.y - 4.0, 1, vx, vy);
        }
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        match &mut w.bodies[i].kind {
            Kind::Hedgehog(h) => {
                h.state = HogState::Ball;
                h.roll_v = 170.0 * h.facing;
                h.until = now + 2.4;
            }
            Kind::Squirrel(s) => {
                s.state = SqState::Freeze;
                s.until = now + 0.8;
            }
            _ => {}
        }
    }

    // ── drawing ──
    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let colors: Vec<(f32, f32, f32)> = cfg
            .leaf_colors
            .iter()
            .map(|c| {
                let v = rgb(c);
                (v[0], v[1], v[2])
            })
            .collect();
        let cols2 = colors.clone();
        f.litter = Some(sp_.get("litter", || sp::litter(&cols2)));
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Leaves, [0.0; 4], [0.0; 4]);
            }
        }
        f.pile(&w.ground, 0.0, w.h, PileStyle::Leaves, [0.0; 4], [0.0; 4]);
        for m in &self.mushrooms {
            let kind = m.kind;
            let reg = sp_.get(&format!("mushroom:{kind}"), || sp::mushroom(kind));
            let s = 0.4 + 0.6 * (((now - m.born) / 20.0) as f32).min(1.0);
            f.front.push(Inst::at(
                &reg,
                m.x - reg.w * s / 2.0,
                w.h - reg.h * s + 2.0,
                reg.w * s,
                reg.h * s,
            ));
        }
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            match &b.kind {
                Kind::Hedgehog(h) => {
                    let pose = hog_pose(b, h, now);
                    let facing = h.facing;
                    let reg = sp_.get(&format!("hog:{pose}:{facing}"), || {
                        sp::hedgehog(pose, facing)
                    });
                    let surf = surface_of(w, b);
                    let depth = surf
                        .as_ref()
                        .map_or(0.0, |s| pile_height(w, &s.0, s.1, 6.0));
                    let sink = if pose == "burrow" {
                        -(depth * 0.55).min(14.0)
                    } else {
                        (depth * 0.3).min(7.0)
                    };
                    let [ex, ey, ew, eh] = b.extent.unwrap();
                    if pose == "burrow" {
                        for (i, size) in [10.0f32, 13.0, 16.0].iter().enumerate() {
                            let size = *size;
                            let reg = sp_.get(&format!("word:z:{size}"), || {
                                sprites::text::word("z", size, (0.98, 0.95, 0.85))
                            });
                            let ph = ((now * 0.5 + i as f64 / 3.0) % 1.0) as f32;
                            f.front.push(
                                Inst::natural(
                                    &reg,
                                    b.x + h.facing * 12.0 + ph * 18.0 + i as f32 * 4.0,
                                    b.y - 34.0 - ph * 34.0 - i as f32 * 4.0 + sink,
                                )
                                .alpha(1.0 - ph),
                            );
                        }
                    }
                    let lean = if pose != "ball" && pose != "burrow" {
                        -self.gust_dir * self.gust_env * 10.0
                    } else {
                        0.0
                    };
                    let angle = if pose == "ball" {
                        h.angle
                    } else {
                        lean * PI / 180.0
                    };
                    let piv = 13.0 * sp::HOG_S;
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y - piv + sink,
                        ex,
                        ey + piv + 2.0,
                        ew,
                        eh,
                        angle,
                    ));
                    if now < h.achoo_until {
                        let reg = sp_.get("word:achoo", || {
                            sprites::text::word("achoo!", 12.0, (0.98, 0.95, 0.85))
                        });
                        f.front.push(Inst::natural(
                            &reg,
                            b.x + h.facing * 34.0 - reg.w / 2.0,
                            b.y - 60.0,
                        ));
                    }
                }
                Kind::Squirrel(s) => {
                    let pose = if s.state == SqState::Freeze {
                        "alert"
                    } else if (now * 10.0) as i64 % 2 == 0 {
                        "run1"
                    } else {
                        "run2"
                    };
                    let (carry, facing) = (s.carrying, s.facing);
                    let reg = sp_.get(&format!("sq:{pose}:{carry}:{facing}"), || {
                        sp::squirrel(pose, carry, facing)
                    });
                    let [ex, ey, _, _] = b.extent.unwrap();
                    f.front.push(Inst::natural(&reg, b.x + ex, b.y + ey + 2.0));
                }
                Kind::Acorn(_) => {
                    let reg = sp_.get("acorn", sp::acorn);
                    f.front.push(Inst::natural(&reg, b.x - 7.0, b.y - 13.0));
                }
                _ => {}
            }
        }
        let leaf = |sp_: &mut Sprites, shape: u8, c: u8| {
            let col = colors[c as usize % colors.len()];
            sp_.get(&format!("leaf:{shape}:{c}"), || {
                sp::leaf(shape as usize, col)
            })
        };
        let nowf = now as f32;
        let mask = cfg.mask_windows();
        for i in 0..self.x.len() {
            if self.y[i] < -30.0 || (mask && w.covered(self.x[i], self.y[i])) {
                continue;
            }
            let s = self.size[i];
            let sx = s * (0.35 + 0.65 * (nowf * self.flip[i] + self.phase[i]).cos().abs());
            let reg = leaf(sp_, self.shape[i], self.color[i]);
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
            let sx = p.size * (0.4 + 0.6 * (nowf * 2.2 + p.phase).cos().abs());
            let reg = leaf(sp_, p.shape, p.color);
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
        let deb = sp_.get("dust", || sps::flake(rgb("#fbf1c7"), 0.95));
        for p in &w.debris {
            f.front.push(Inst::at(
                &deb,
                p.x - p.size,
                p.y - p.size,
                p.size * 2.0,
                p.size * 2.0,
            ));
        }
        let wisp = sp_.get("wisp", sp::wisp);
        for &(x, y, born) in &self.wisps {
            let a = ((now - born) / 2.4) as f32;
            if (0.0..1.0).contains(&a) {
                let px = x + self.gust_dir * a * 900.0;
                let mut inst = Inst::natural(&wisp, px - wisp.w / 2.0, y + (a * 6.0).sin() * 12.0)
                    .alpha((a * PI).sin());
                if self.gust_dir < 0.0 {
                    inst = inst.flipped();
                }
                f.front.push(inst);
            }
        }
    }
}

fn hog_wake(h: &mut Hedgehog, now: f64, rng: &mut crate::util::Rng) {
    if h.state == HogState::Nap {
        h.state = HogState::Walk;
        h.until = now + rng.range(4.0, 8.0) as f64;
        h.next_nap = now + rng.range(60.0, 120.0) as f64;
    }
}

fn hog_pose(b: &Body, h: &Hedgehog, now: f64) -> &'static str {
    match h.state {
        HogState::Ball => "ball",
        HogState::Nap => "burrow",
        _ if now < h.achoo_until => "achoo",
        HogState::Sniff => {
            if (now * 6.0) as i64 % 2 == 1 {
                "sniff"
            } else {
                "walk1"
            }
        }
        HogState::Follow if h.target == HogTarget::None => "lookup",
        _ if b.support.is_none() => "walk1",
        _ => {
            if (now * 5.5) as i64 % 2 == 1 {
                "walk1"
            } else {
                "walk2"
            }
        }
    }
}

fn update_squirrel(b: &mut Body, s: &mut Squirrel, w: &mut World, now: f64, dt: f32) {
    if b.dragging || b.support.is_none() {
        if b.x < -60.0 || b.x > w.w + 60.0 {
            b.gone = true;
        }
        return;
    }
    if s.state == SqState::Freeze {
        if now > s.until {
            s.state = SqState::Dash;
            s.facing = if b.x < w.w / 2.0 { -1.0 } else { 1.0 };
        }
        return;
    }
    let speed = if s.state == SqState::Dash || s.carrying {
        420.0
    } else {
        210.0
    };
    if !s.carrying && s.state != SqState::Dash {
        let acorn = w
            .bodies
            .iter()
            .filter(|a| {
                matches!(a.kind, Kind::Acorn(_))
                    && a.support.is_some()
                    && !a.dragging
                    && !a.hidden
                    && !a.gone
            })
            .min_by(|a, c| {
                ((a.x - b.x).abs() + (a.y - b.y).abs())
                    .partial_cmp(&((c.x - b.x).abs() + (c.y - b.y).abs()))
                    .unwrap()
            })
            .map(|a| (a.id, a.x, a.y, a.support.clone()));
        if let Some((aid, ax, ay, asup)) = acorn {
            if (ax - b.x).abs() < 14.0 && (ay - b.y).abs() < 30.0 {
                // taken: removed after the update loop (we're iterating the body list)
                if let Some(a) = w.bodies.iter_mut().find(|x| x.id == aid) {
                    a.gone = true;
                }
                s.carrying = true;
                s.facing = if b.x < w.w / 2.0 { -1.0 } else { 1.0 };
                return;
            }
            let same = asup == b.support
                || (matches!(asup, Some(Support::Ground))
                    && matches!(b.support, Some(Support::Ground)));
            if same {
                s.facing = if ax > b.x { 1.0 } else { -1.0 };
            } else if now > s.next_hop {
                s.next_hop = now + 1.5;
                s.facing = if ax > b.x { 1.0 } else { -1.0 };
                ballistic(b, ax, ay, 30.0);
                return;
            }
        }
    } else if now > s.next_hop
        && matches!(b.support, Some(Support::Ground))
        && !w.wins.is_empty()
        && w.rng.chance(0.5)
    {
        s.next_hop = now + w.rng.range(2.5, 5.0) as f64;
        let ahead = w
            .wins
            .iter()
            .find(|x| {
                let c = (x.left + x.right) / 2.0;
                let d = (c - b.x) * s.facing;
                d > 0.0 && d < 500.0 && x.base > 60.0
            })
            .cloned();
        if let Some(win) = ahead {
            let tx = (b.x + s.facing * 160.0).clamp(win.left + 20.0, win.right - 20.0);
            ballistic(b, tx, win.base, 40.0);
            return;
        }
    }
    let step = s.facing * speed * dt;
    if matches!(b.support, Some(Support::Ground)) {
        b.x += step;
        if b.x < -60.0 || b.x > w.w + 60.0 {
            b.gone = true;
        }
    } else if !move_along(w, b, step, 8.0, 0.0) {
        b.support = None;
        b.vx = s.facing * 160.0;
        b.vy = -150.0;
    }
}

// ───────────── controller ─────────────

pub struct LeavesCtl {
    rng: crate::util::Rng,
    next_gust: f64,
    next_squirrel: f64,
    next_acorn: f64,
    circle: CircleDetector,
    gathered: VecDeque<(f64, usize, f32)>,
    last_move: f64,
    started: bool,
}

impl LeavesCtl {
    pub fn new(_cfg: &Config) -> LeavesCtl {
        LeavesCtl {
            rng: crate::util::Rng::from_time(),
            next_gust: 0.0,
            next_squirrel: 0.0,
            next_acorn: 0.0,
            circle: CircleDetector::default(),
            gathered: VecDeque::new(),
            last_move: 0.0,
            started: false,
        }
    }

    pub fn on_wiped(&mut self, now: f64, mon: usize, amount: f32) {
        self.gathered.push_back((now, mon, amount));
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
            self.next_gust =
                now + self.rng.range(cfg.gust_interval[0], cfg.gust_interval[1]) as f64 * 0.5;
            self.next_squirrel = now
                + self
                    .rng
                    .range(cfg.squirrel_interval[0], cfg.squirrel_interval[1])
                    as f64
                    * 0.4;
            self.next_acorn =
                now + self.rng.range(cfg.acorn_interval[0], cfg.acorn_interval[1]) as f64 * 0.3;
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
        if let (Some(c), true) = (cur, cfg.rake_piles) {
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
                    if let ModeSim::Leaves(s) = &mut m.sim {
                        s.rake(&mut m.world, lx, ly, amount);
                    }
                    break;
                }
            }
        }
        let vis: Vec<usize> = (0..mons.len()).filter(|&i| !mons[i].world.hidden).collect();
        if vis.is_empty() {
            return;
        }
        if now >= self.next_gust {
            self.next_gust =
                now + self.rng.range(cfg.gust_interval[0], cfg.gust_interval[1]) as f64;
            let d = self.rng.sign();
            for &i in &vis {
                let m = &mut mons[i];
                if let ModeSim::Leaves(s) = &mut m.sim {
                    s.gust(&mut m.world, now, d);
                }
            }
            mons[vis[0]].world.events.push(Event::Gust);
            log::info!("gust");
        }
        if cfg.squirrel && now >= self.next_squirrel {
            self.next_squirrel = now
                + self
                    .rng
                    .range(cfg.squirrel_interval[0], cfg.squirrel_interval[1])
                    as f64;
            let m = &mut mons[vis[self.rng.below(vis.len())]];
            if let ModeSim::Leaves(s) = &mut m.sim {
                s.spawn_squirrel(&mut m.world, now);
            }
        }
        if cfg.acorns && now >= self.next_acorn {
            self.next_acorn =
                now + self.rng.range(cfg.acorn_interval[0], cfg.acorn_interval[1]) as f64;
            let m = &mut mons[vis[self.rng.below(vis.len())]];
            if let ModeSim::Leaves(s) = &mut m.sim {
                s.drop_acorn(&mut m.world);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    fn setup() -> (World, LeavesSim, Config) {
        let cfg = Config::defaults(ModeKind::Leaves);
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
        let s = LeavesSim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    fn run(w: &mut World, s: &mut LeavesSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 18.0, *t);
        }
    }

    #[test]
    fn piles_grow_and_stay_bounded() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.time_scale = 8.0;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 60.0);
        assert!(w.piles["w"].max() <= cfg.max_pile_window + 0.01);
        assert!(w.ground.max() > 5.0);
    }

    #[test]
    fn squirrel_steals_an_acorn_and_leaves() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        s.drop_acorn(&mut w);
        run(&mut w, &mut s, &cfg, &mut t, 4.0);
        assert!(
            w.bodies
                .iter()
                .any(|b| matches!(b.kind, Kind::Acorn(_)) && b.support.is_some())
        );
        s.spawn_squirrel(&mut w, t);
        let mut carried = false;
        for _ in 0..(60 * 40) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            if w.bodies
                .iter()
                .any(|b| matches!(&b.kind, Kind::Squirrel(q) if q.carrying))
            {
                carried = true;
            }
            if carried && !w.bodies.iter().any(|b| matches!(b.kind, Kind::Squirrel(_))) {
                break;
            }
        }
        assert!(carried, "squirrel never picked up the acorn");
        assert!(!w.bodies.iter().any(|b| matches!(b.kind, Kind::Acorn(_))));
        assert!(
            !w.bodies.iter().any(|b| matches!(b.kind, Kind::Squirrel(_))),
            "squirrel should run off"
        );
    }

    #[test]
    fn hedgehog_curls_follows_and_naps() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = w
            .bodies
            .iter()
            .find(|b| matches!(b.kind, Kind::Hedgehog(_)))
            .unwrap()
            .id;
        s.on_click(&mut w, id, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let hog = |w: &World| match &w.bodies[w.body_index(id).unwrap()].kind {
            Kind::Hedgehog(h) => h.clone(),
            _ => unreachable!(),
        };
        assert_eq!(hog(&w).state, HogState::Ball);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert_ne!(hog(&w).state, HogState::Ball);
        // rest the cursor a little way off, toward the middle of the screen
        let x = w.bodies[w.body_index(id).unwrap()].x;
        let cx = x + if x < w.w / 2.0 { 150.0 } else { -150.0 };
        w.cursor_rest = Some((cx, 1380.0));
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        let b = &w.bodies[w.body_index(id).unwrap()];
        assert!(
            (b.x - cx).abs() < 30.0,
            "hedgehog should come to the cursor ({:.0} vs {cx:.0})",
            b.x
        );
        w.cursor_rest = None;
        // a big pile nearby -> nap
        let i = (b.x / BIN) as usize;
        w.ground.h.iter_mut().for_each(|v| *v = 6.0);
        let spot = if b.x < w.w / 2.0 {
            i + 30..i + 40
        } else {
            i - 40..i - 30
        };
        for v in &mut w.ground.h[spot] {
            *v = 30.0;
        }
        let hi = w.body_index(id).unwrap();
        if let Kind::Hedgehog(h) = &mut w.bodies[hi].kind {
            h.state = HogState::Walk;
            h.next_nap = 0.0;
            h.until = t + 999.0;
        }
        let mut napped = false;
        for _ in 0..(60 * 30) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            if hog(&w).state == HogState::Nap {
                napped = true;
                break;
            }
        }
        assert!(napped);
    }

    #[test]
    fn gusts_lift_leaves_and_circles_rake() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        w.ground.h.iter_mut().for_each(|v| *v = 20.0);
        s.bits.clear();
        s.gust(&mut w, t, 1.0);
        let mut peak = 0;
        for _ in 0..200 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            peak = peak.max(s.bits.len());
        }
        assert!(peak > 0);
        let before: f32 = w.piles["w"].h.iter().sum();
        s.rake(&mut w, 900.0, 280.0, 400.0);
        let after: f32 = w.piles["w"].h.iter().sum();
        assert!(after > before + 300.0);
    }
    #[test]
    fn shaken_piles_throw_leaves_not_snow() {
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
        let mut sim = ModeSim::Leaves(s);
        sim.shaken(&mut w, &spots);
        let ModeSim::Leaves(s) = sim else {
            unreachable!()
        };
        assert!(p.max() < 7.0, "the pile was knocked down");
        assert!(s.bits.len() > 50, "real leaves fly: {}", s.bits.len());
        assert!(w.debris.is_empty(), "no snow-like clumps");
    }
}
