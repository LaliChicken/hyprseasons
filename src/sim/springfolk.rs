//! The spring folk: butterflies, a bumblebee, a mama duck with her ducklings,
//! a sleepy kitten and a shiba inu with the zoomies.

use super::core::{
    BIN, Body, BodyId, Support, World, ballistic, move_along, pile_height, surface_of,
};
use super::kinds::*;
use super::spring::{SpringSim, update_flower};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{self, Sprites, spring as sp};
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// Mama records her path every TRAIL_STEP px; ducklings walk along it.
const TRAIL_STEP: f32 = 2.0;
const DUCK_GAP: usize = 13;
const TRAIL_LEN: usize = 120;
const WORD: (f32, f32, f32) = (1.0, 0.97, 0.98);

const fn scaled(e: [f32; 4], k: f32) -> [f32; 4] {
    [e[0] * k, e[1] * k, e[2] * k, e[3] * k]
}
pub(crate) const BFLY_EXT: [f32; 4] = scaled([-14.0, -12.0, 28.0, 24.0], sp::S_BFLY);
pub(crate) const BEE_EXT: [f32; 4] = scaled([-13.0, -11.0, 26.0, 22.0], sp::S_BEE);
pub(crate) const MAMA_EXT: [f32; 4] = scaled([-20.0, -32.5, 40.0, 34.0], sp::S_SDUCK);
pub(crate) const BABY_EXT: [f32; 4] = scaled([-11.0, -18.5, 22.0, 20.0], sp::S_SDUCK);
const KIT_EXT: [f32; 4] = [
    -18.0 * sp::KITTY_S,
    -(sp::KIT_H - 1.5) * sp::KITTY_S,
    36.0 * sp::KITTY_S,
    sp::KIT_H * sp::KITTY_S,
];
const SHIBA_EXT: [f32; 4] = [
    -sp::SHIBA_W / 2.0 * sp::SHIBA_S,
    -(sp::SHIBA_H - 1.5) * sp::SHIBA_S,
    sp::SHIBA_W * sp::SHIBA_S,
    sp::SHIBA_H * sp::SHIBA_S,
];

/// Trail index for the duckling in a given slot.
fn trail_index(slot: usize) -> usize {
    15 + (slot - 1) * DUCK_GAP
}

pub(super) fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

pub(super) fn sign(v: f32) -> f32 {
    if v >= 0.0 { 1.0 } else { -1.0 }
}

/// A body that flies: its mode positions it every frame.
pub(super) fn add_flyer(w: &mut World, x: f32, y: f32, kind: Kind, ext: [f32; 4]) -> BodyId {
    let id = w.add_body(x, y, vec![10.0], kind);
    let i = w.body_index(id).unwrap();
    w.bodies[i].fixed = true;
    w.bodies[i].extent = Some(ext);
    id
}

pub(super) fn add_walker(w: &mut World, x: f32, r: f32, kind: Kind, ext: [f32; 4]) -> BodyId {
    let id = w.add_body(x, w.h, vec![r], kind);
    let i = w.body_index(id).unwrap();
    w.bodies[i].support = Some(Support::Ground);
    w.bodies[i].extent = Some(ext);
    id
}

impl SpringSim {
    pub(super) fn spawn_folk(&mut self, w: &mut World, cfg: &Config, now: f64) {
        for k in 0..cfg.butterflies as usize {
            let (x, y) = (w.rng.range(80.0, w.w - 80.0), w.rng.range(80.0, w.h * 0.7));
            let bf = Butterfly {
                scheme: k % 3,
                state: FlyState::Wander,
                facing: w.rng.sign(),
                vx: 0.0,
                vy: 0.0,
                target: (x, y),
                perch: None,
                until: now + 1.0,
                phase: w.rng.range(0.0, TAU),
                orbit: w.rng.range(0.0, TAU),
                loop_from: (x, y),
            };
            add_flyer(w, x, y, Kind::Butterfly(bf), BFLY_EXT);
        }
        if cfg.bee {
            let (x, y) = (
                w.rng.range(80.0, w.w - 80.0),
                w.rng.range(w.h * 0.5, w.h * 0.85),
            );
            let bee = Bee {
                state: BeeState::Fly,
                facing: w.rng.sign(),
                target: (x, y),
                flower: None,
                until: now + 1.0,
                phase: w.rng.range(0.0, TAU),
            };
            add_flyer(w, x, y, Kind::Bee(bee), BEE_EXT);
        }
        if cfg.ducklings > 0 {
            self.spawn_ducks(w, cfg.ducklings as usize, now);
        }
        if cfg.kitten {
            let x = w.rng.range(120.0, (w.w - 120.0).max(121.0));
            let kit = Kitten {
                facing: w.rng.sign(),
                state: KitState::Sleep,
                last_play: now - 100.0,
                next_pounce: 0.0,
                next_heart: 0.0,
                nap_at: None,
            };
            add_walker(w, x, 12.0, Kind::Kitten(kit), KIT_EXT);
        }
        if cfg.shiba {
            let x = w.rng.range(120.0, (w.w - 120.0).max(121.0));
            let shiba = Shiba {
                facing: w.rng.sign(),
                state: ShibaState::Trot,
                until: now + w.rng.range(4.0, 9.0) as f64,
                next_turn: 0.0,
                next_woof: now + 10.0,
                next_hop: now + w.rng.range(20.0, 40.0) as f64,
                kick_t: 0.0,
                rolling: false,
            };
            add_walker(w, x, 14.0, Kind::Shiba(shiba), SHIBA_EXT);
        }
    }

    /// Mama duck and `n` ducklings in a line behind her. Returns mama's id.
    pub fn spawn_ducks(&mut self, w: &mut World, n: usize, now: f64) -> BodyId {
        let facing = w.rng.sign();
        let x = w.rng.range(250.0, (w.w - 250.0).max(251.0));
        let duck = |mama: bool, slot: usize, family: BodyId| Duckling {
            mama,
            slot,
            family,
            facing,
            stop_until: 0.0,
            next_stop: now + 8.0,
            quack_until: 0.0,
            hurry: false,
            trail: VecDeque::new(),
        };
        let id = add_walker(w, x, 12.0, Kind::Duckling(duck(true, 0, 0)), MAMA_EXT);
        let i = w.body_index(id).unwrap();
        if let Kind::Duckling(d) = &mut w.bodies[i].kind {
            d.family = id;
            d.trail = (0..TRAIL_LEN)
                .map(|k| x - facing * k as f32 * TRAIL_STEP)
                .collect();
        }
        for slot in 1..=n {
            let dx = x - facing * trail_index(slot) as f32 * TRAIL_STEP;
            add_walker(w, dx, 7.0, Kind::Duckling(duck(false, slot, id)), BABY_EXT);
        }
        id
    }

    pub(super) fn folk(&mut self, w: &mut World, cfg: &Config, now: f64, dt: f32) {
        let blooms: Vec<(BodyId, f32, f32)> = w
            .bodies
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::Flower(f) if f.stage() == 2 && !b.hidden => Some((b.id, b.x, b.y - 28.0)),
                _ => None,
            })
            .collect();
        let flyers: Vec<(f32, f32)> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Butterfly(_)))
            .map(|b| (b.x, b.y))
            .collect();
        self.family.clear();
        for b in &w.bodies {
            if let Kind::Duckling(d) = &b.kind
                && d.mama
            {
                let targets = (1..=8)
                    .map(|k| {
                        let i = trail_index(k);
                        d.trail
                            .get(i)
                            .copied()
                            .unwrap_or(b.x - d.facing * i as f32 * TRAIL_STEP)
                    })
                    .collect();
                self.family.insert(b.id, (targets, now < d.quack_until));
            }
        }
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Flower(f) => update_flower(&mut b, f, w, dt, cfg.time_scale),
                Kind::Butterfly(bf) => update_butterfly(&mut b, bf, w, &blooms, now, dt),
                Kind::Bee(bee) => update_bee(&mut b, bee, w, &blooms, now, dt),
                Kind::Duckling(d) => self.update_duck(&mut b, d, w, now, dt),
                Kind::Kitten(k) => self.update_kitten(&mut b, k, w, now, dt),
                Kind::Shiba(s) => self.update_shiba(&mut b, s, w, &flyers, now, dt),
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
    }

    fn update_duck(&mut self, b: &mut Body, d: &mut Duckling, w: &mut World, now: f64, dt: f32) {
        if b.dragging || b.support.is_none() {
            return;
        }
        let on_win = matches!(b.support, Some(Support::Win(..)));
        if d.mama {
            if on_win {
                // waddle to the edge and hop down
                if !move_along(w, b, d.facing * 45.0 * dt, 6.0, 1.0) && b.support.is_some() {
                    d.facing = -d.facing;
                }
                return;
            }
            if now < d.stop_until {
                return;
            }
            if now > d.next_stop {
                d.stop_until = now + 2.2;
                d.quack_until = now + 1.0;
                d.next_stop = now + w.rng.range(8.0, 16.0) as f64;
                return;
            }
            if !move_along(w, b, d.facing * 40.0 * dt, 30.0, 0.0) {
                d.facing = -d.facing;
            }
            if d.trail
                .front()
                .is_none_or(|&x| (x - b.x).abs() >= TRAIL_STEP)
            {
                d.trail.push_front(b.x);
                d.trail.truncate(TRAIL_LEN);
            }
            return;
        }
        let Some((targets, _)) = self.family.get(&d.family) else {
            return; // mama has gone: sit tight
        };
        let tx = targets[(d.slot.max(1) - 1).min(targets.len() - 1)];
        let dx = tx - b.x;
        if on_win {
            d.facing = sign(dx);
            d.hurry = true;
            move_along(w, b, d.facing * 90.0 * dt, 4.0, 1.0);
            return;
        }
        if dx.abs() > 1.5 {
            d.hurry = dx.abs() > 50.0;
            let speed = if d.hurry {
                140.0
            } else {
                (dx.abs() * 3.0).clamp(20.0, 70.0)
            };
            d.facing = sign(dx);
            move_along(w, b, (speed * dt).min(dx.abs()) * d.facing, 4.0, 0.0);
        } else {
            d.hurry = false;
        }
    }

    fn update_kitten(&mut self, b: &mut Body, k: &mut Kitten, w: &mut World, now: f64, dt: f32) {
        if b.dragging {
            k.state = KitState::Sit;
            k.last_play = now;
            return;
        }
        if b.support.is_none() {
            return;
        }
        if k.state == KitState::Pounce {
            k.state = KitState::Sit; // landed
        }
        let near = w
            .cursor_now
            .filter(|c| w.cursor_moving && (c.0 - b.x).abs() < 200.0 && (c.1 - b.y).abs() < 170.0);
        let on_me = w
            .cursor_rest
            .filter(|c| (c.0 - b.x).abs() < 28.0 && c.1 > b.y - 42.0 && c.1 < b.y + 8.0);
        match k.state {
            KitState::Sleep => {
                if on_me.is_some() {
                    k.state = KitState::Purr;
                } else if near.is_some() {
                    k.state = KitState::Sit;
                    k.last_play = now;
                    k.next_pounce = now + 0.8;
                }
                return;
            }
            KitState::Purr => {
                if on_me.is_none() {
                    k.state = KitState::Sit;
                    k.last_play = now;
                    return;
                }
                if now > k.next_heart {
                    let x = b.x + k.facing * 6.0 + w.rng.range(-6.0, 6.0);
                    self.purr_heart(x, b.y - 36.0, now);
                    k.next_heart = now + 0.5;
                }
                k.last_play = now;
                return;
            }
            _ => {}
        }
        if on_me.is_some() {
            k.state = KitState::Purr;
            k.next_heart = now;
            return;
        }
        // something to pounce at: the cursor, or a petal drifting past
        let prey = near.map(|c| c.0).or_else(|| {
            (0..self.x.len())
                .find(|&i| {
                    (self.x[i] - b.x).abs() < 110.0
                        && self.y[i] > b.y - 110.0
                        && self.y[i] < b.y - 8.0
                })
                .map(|i| self.x[i])
        });
        if near.is_some() {
            k.last_play = now;
        }
        if let Some(px) = prey {
            k.facing = sign(px - b.x);
            k.nap_at = None;
            if now > k.next_pounce {
                let tx = (b.x + (px - b.x).clamp(-120.0, 120.0)).clamp(20.0, w.w - 20.0);
                ballistic(b, tx, b.y, 28.0);
                k.state = KitState::Pounce;
                k.next_pounce = now + w.rng.range(1.4, 3.0) as f64;
                return;
            }
        }
        if now - k.last_play > 14.0 {
            // find the snuggest petal pile nearby and curl up in it
            let Some((which, lx, _)) = surface_of(w, b) else {
                return;
            };
            let tx = *k
                .nap_at
                .get_or_insert_with(|| snuggest(w, &which, lx).unwrap_or(lx));
            if (tx - lx).abs() < 6.0 {
                k.state = KitState::Sleep;
                k.nap_at = None;
                return;
            }
            k.state = KitState::Walk;
            k.facing = sign(tx - lx);
            if !move_along(w, b, k.facing * 45.0 * dt, 16.0, 0.0) {
                k.state = KitState::Sleep;
                k.nap_at = None;
            }
            return;
        }
        k.state = KitState::Sit;
    }

    #[allow(clippy::too_many_arguments)]
    fn update_shiba(
        &mut self,
        b: &mut Body,
        s: &mut Shiba,
        w: &mut World,
        flyers: &[(f32, f32)],
        now: f64,
        dt: f32,
    ) {
        if b.dragging {
            s.state = ShibaState::Sit;
            s.until = now + 2.0;
            return;
        }
        if b.support.is_none() {
            return;
        }
        let surf = surface_of(w, b);
        let depth = surf
            .as_ref()
            .map_or(0.0, |x| pile_height(w, &x.0, x.1, 6.0));
        match s.state {
            ShibaState::Zoom => {
                if now > s.next_turn {
                    s.facing = -s.facing;
                    s.next_turn = now + w.rng.range(0.6, 1.2) as f64;
                }
                if !move_along(w, b, s.facing * 330.0 * dt, 24.0, 0.0) {
                    s.facing = -s.facing;
                }
                if depth > 2.0 {
                    let mut acc = s.kick_t;
                    self.pile_kick(w, b, s.facing, 2.0, &mut acc, dt);
                    s.kick_t = acc;
                }
                if now > s.until {
                    s.state = ShibaState::Flop;
                    s.rolling = false;
                    s.until = now + 4.0;
                }
                return;
            }
            ShibaState::Flop => {
                if s.rolling && depth > 2.0 {
                    let mut acc = s.kick_t;
                    self.pile_kick(w, b, s.facing, 0.6, &mut acc, dt);
                    s.kick_t = acc;
                }
                if now > s.until {
                    s.state = ShibaState::Trot;
                    s.rolling = false;
                    s.until = now + w.rng.range(4.0, 9.0) as f64;
                }
                return;
            }
            ShibaState::Woof => {
                if now > s.until {
                    s.state = ShibaState::Trot;
                    s.until = now + w.rng.range(4.0, 9.0) as f64;
                }
                return;
            }
            ShibaState::Sit => {
                if let Some(c) = w.cursor_rest.filter(|c| (c.0 - b.x).abs() < 160.0) {
                    s.facing = sign(c.0 - b.x);
                    s.until = now + 1.5;
                }
                if now > s.until {
                    s.state = ShibaState::Trot;
                    s.until = now + w.rng.range(4.0, 9.0) as f64;
                }
                return;
            }
            ShibaState::Trot => {}
        }
        if let Some(c) = w
            .cursor_rest
            .filter(|c| (c.0 - b.x).abs() < 300.0 && c.1 - b.y > -220.0 && c.1 - b.y < 40.0)
        {
            s.facing = sign(c.0 - b.x);
            if (c.0 - b.x).abs() < 50.0 {
                s.state = ShibaState::Sit;
                s.until = now + 1.5;
                return;
            }
        } else {
            if now > s.next_woof
                && let Some(f) = flyers
                    .iter()
                    .find(|f| (f.0 - b.x).abs() < 170.0 && f.1 > b.y - 260.0 && f.1 < b.y)
            {
                s.state = ShibaState::Woof;
                s.until = now + 1.3;
                s.next_woof = now + w.rng.range(15.0, 30.0) as f64;
                s.facing = sign(f.0 - b.x);
                return;
            }
            if depth > 10.0 && w.rng.chance(dt * 0.08) {
                s.state = ShibaState::Flop;
                s.rolling = true;
                s.until = now + 3.0;
                return;
            }
            if now > s.until {
                let r = w.rng.f();
                if r < 0.3 {
                    s.state = ShibaState::Sit;
                    s.until = now + w.rng.range(2.0, 4.0) as f64;
                    return;
                }
                if r < 0.6 {
                    s.facing = -s.facing;
                }
                s.until = now + w.rng.range(5.0, 11.0) as f64;
            }
            // now and then, a big hop up onto a window ahead
            if now > s.next_hop && matches!(b.support, Some(Support::Ground)) {
                s.next_hop = now + w.rng.range(20.0, 40.0) as f64;
                let ahead = w
                    .wins
                    .iter()
                    .find(|x| {
                        let d = ((x.left + x.right) / 2.0 - b.x) * s.facing;
                        d > 0.0 && d < 450.0 && x.base > 100.0 && x.width > 120.0
                    })
                    .cloned();
                if let Some(win) = ahead {
                    let tx = (b.x + s.facing * 150.0).clamp(win.left + 30.0, win.right - 30.0);
                    ballistic(b, tx, win.base, 40.0);
                    return;
                }
            }
        }
        let speed = 70.0 * (1.0 - (depth / 50.0).min(0.4));
        if !move_along(w, b, s.facing * speed * dt, 24.0, 0.3) && b.support.is_some() {
            s.facing = -s.facing;
        }
        if depth > 6.0 {
            let mut acc = s.kick_t;
            self.pile_kick(w, b, s.facing, 0.6, &mut acc, dt);
            s.kick_t = acc;
        }
    }

    /// Running through a pile throws petals up behind.
    fn pile_kick(
        &mut self,
        w: &mut World,
        b: &Body,
        facing: f32,
        strength: f32,
        acc: &mut f32,
        dt: f32,
    ) {
        *acc += dt * 9.0 * strength;
        while *acc > 1.0 {
            *acc -= 1.0;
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
            let take = mean.min(1.4 * strength);
            pile.h[a..e]
                .iter_mut()
                .for_each(|v| *v = (*v - take * 0.6).max(0.0));
            let vx = -facing * w.rng.range(40.0, 130.0) * strength;
            let vy = -w.rng.range(90.0, 200.0) * strength.min(1.6);
            self.kick(w, b.x - facing * 12.0, b.y - 4.0, 1, vx, vy);
        }
    }

    pub(super) fn folk_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let grounded = w.bodies[i].support.is_some();
        let mut pounce = None;
        match &mut w.bodies[i].kind {
            Kind::Butterfly(bf) => {
                bf.state = FlyState::Loop;
                bf.until = now + 1.3;
                bf.loop_from = (x, y);
                bf.perch = None;
            }
            Kind::Bee(bee) => {
                bee.state = BeeState::Dizzy;
                bee.until = now + 2.2;
            }
            Kind::Duckling(d) => {
                d.quack_until = now + 1.0;
                if d.mama {
                    d.stop_until = d.stop_until.max(now + 1.2);
                }
            }
            Kind::Kitten(k) => {
                k.last_play = now;
                k.nap_at = None;
                if grounded {
                    k.state = KitState::Pounce;
                    k.next_pounce = now + 1.5;
                    pounce = Some(k.facing);
                }
            }
            Kind::Shiba(s) => {
                s.state = ShibaState::Zoom;
                s.until = now + 4.5;
                s.next_turn = now + 0.9;
            }
            _ => {}
        }
        if let Some(f) = pounce {
            let tx = (x + f * 90.0).clamp(20.0, w.w - 20.0);
            ballistic(&mut w.bodies[i], tx, y, 34.0);
        }
    }

    pub(super) fn draw_folk(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let mut words: Vec<(&'static str, f32, f32, f32)> = vec![];
        let sink_of = |b: &Body, k: f32, cap: f32| {
            surface_of(w, b).map_or(0.0, |s| (pile_height(w, &s.0, s.1, 6.0) * k).min(cap))
        };
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            match &b.kind {
                Kind::Butterfly(bf) => {
                    let wing = if bf.state == FlyState::Perch {
                        if (t * 1.1 + bf.phase).sin() > 0.5 {
                            2
                        } else {
                            0
                        }
                    } else {
                        [0, 1, 2, 1][((t * 14.0 + bf.phase) as usize) % 4]
                    };
                    let (sc, fc) = (bf.scheme, bf.facing);
                    let reg = sp_.get(&format!("bfly:{sc}:{wing}:{fc}"), || {
                        sp::butterfly(sc, wing, fc)
                    });
                    let tilt = if bf.state == FlyState::Perch {
                        0.0
                    } else {
                        (bf.vy / 400.0).clamp(-0.3, 0.3) * bf.facing
                    };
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
                Kind::Bee(bee) => {
                    let wing = ((t * 30.0) as usize) % 2;
                    let dizzy = bee.state == BeeState::Dizzy;
                    let fc = bee.facing;
                    let reg = sp_.get(&format!("bee:{wing}:{dizzy}:{fc}"), || {
                        sp::bee(wing, dizzy, fc)
                    });
                    let wob = if dizzy {
                        (t * 9.0).sin() * 0.3
                    } else {
                        (t * 4.0 + bee.phase).sin() * 0.08
                    };
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y,
                        -reg.w / 2.0,
                        -reg.h / 2.0,
                        reg.w,
                        reg.h,
                        wob,
                    ));
                    if dizzy {
                        let star = sp_.get("dizzy-star", sp::dizzy_star);
                        for k in 0..3 {
                            let a = t * 5.0 + k as f32 * TAU / 3.0;
                            f.front.push(Inst::centered(
                                &star,
                                b.x + a.cos() * 12.0,
                                b.y - 13.0 + a.sin() * 4.0,
                                8.0,
                                8.0,
                            ));
                        }
                    }
                }
                Kind::Duckling(d) => {
                    let quack = now < d.quack_until
                        || (!d.mama && self.family.get(&d.family).is_some_and(|f| f.1));
                    let walking = if d.mama {
                        now >= d.stop_until
                    } else {
                        d.hurry || b.support.is_none()
                    };
                    let rate = if d.hurry { 10.0 } else { 5.0 };
                    let pose = if quack {
                        "quack"
                    } else if walking && (t * rate) as i64 % 2 == 0 {
                        "walk2"
                    } else {
                        "walk1"
                    };
                    let (mama, fc) = (d.mama, d.facing);
                    let reg = sp_.get(&format!("sduck:{mama}:{pose}:{fc}"), || {
                        sp::duck(mama, pose, fc)
                    });
                    let [ex, ey, _, _] = if mama { MAMA_EXT } else { BABY_EXT };
                    let sink = sink_of(b, 0.35, 8.0);
                    let waddle = if walking {
                        (t * rate * 1.6).sin() * 0.07
                    } else {
                        0.0
                    };
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y + sink,
                        ex,
                        ey,
                        reg.w,
                        reg.h,
                        waddle,
                    ));
                    if mama && now < d.quack_until {
                        words.push(("quack!", b.x + fc * 22.0, b.y - 50.0, 1.0));
                    }
                }
                Kind::Kitten(k) => {
                    let pose = match k.state {
                        KitState::Sleep => "sleep",
                        KitState::Purr => "purr",
                        KitState::Pounce => "pounce",
                        _ if b.support.is_none() => "pounce",
                        KitState::Walk if (t * 6.0) as i64 % 2 == 0 => "pounce",
                        _ => "sit",
                    };
                    let fc = k.facing;
                    let reg = sp_.get(&format!("kit:{pose}:{fc}"), || sp::kitten(pose, fc));
                    let sink = if k.state == KitState::Sleep {
                        sink_of(b, 0.5, 12.0)
                    } else {
                        sink_of(b, 0.25, 6.0)
                    };
                    let [ex, ey, _, _] = KIT_EXT;
                    f.front.push(Inst::natural(&reg, b.x + ex, b.y + ey + sink));
                    if k.state == KitState::Sleep {
                        for (i, size) in [9.0f32, 11.0, 13.0].iter().enumerate() {
                            let ph = ((now * 0.5 + i as f64 / 3.0) % 1.0) as f32;
                            words.push((
                                ["z", "z", "Z"][i],
                                b.x + fc * 14.0 + ph * 16.0 + i as f32 * 4.0,
                                b.y - 34.0 - ph * 30.0 + sink,
                                (1.0 - ph) * size / 13.0,
                            ));
                        }
                    }
                    if k.state == KitState::Purr && (t * 0.8) % 1.0 < 0.6 {
                        words.push(("purr", b.x - fc * 22.0, b.y - 46.0, 1.0));
                    }
                }
                Kind::Shiba(s) => {
                    let wag = if (t * 7.0) as i64 % 2 == 0 {
                        "sit1"
                    } else {
                        "sit2"
                    };
                    let pose = match s.state {
                        _ if b.support.is_none() => "zoom",
                        ShibaState::Zoom => "zoom",
                        ShibaState::Flop => "flop",
                        ShibaState::Sit | ShibaState::Woof => wag,
                        ShibaState::Trot if (t * 7.0) as i64 % 2 == 0 => "walk1",
                        ShibaState::Trot => "walk2",
                    };
                    let fc = s.facing;
                    let reg = sp_.get(&format!("shiba:{pose}:{fc}"), || sp::shiba(pose, fc));
                    let rot = match s.state {
                        ShibaState::Flop if s.rolling => (t * 6.0).sin() * 0.22,
                        ShibaState::Zoom => (t * 22.0).sin() * 0.05,
                        _ => 0.0,
                    };
                    let [ex, ey, _, _] = SHIBA_EXT;
                    let sink = sink_of(b, 0.3, 8.0);
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y + sink,
                        ex,
                        ey,
                        reg.w,
                        reg.h,
                        rot,
                    ));
                    if s.state == ShibaState::Woof {
                        words.push(("woof!", b.x + fc * 30.0, b.y - 62.0, 1.0));
                    }
                }
                _ => {}
            }
        }
        for (txt, x, y, a) in words {
            let reg = sp_.get(&format!("sword:{txt}"), || {
                sprites::text::word(txt, 12.0, WORD)
            });
            f.front
                .push(Inst::natural(&reg, x - reg.w / 2.0, y).alpha(a));
        }
    }
}

/// The deepest pile spot within ~400 px of local x on this surface.
fn snuggest(w: &World, which: &Option<String>, lx: f32) -> Option<f32> {
    let p = match which {
        None => &w.ground,
        Some(a) => w.piles.get(a)?,
    };
    let i = (lx / BIN) as usize;
    let (lo, hi) = (i.saturating_sub(130), (i + 130).min(p.h.len()));
    let (bi, bv) =
        p.h[lo..hi].iter().enumerate().fold(
            (0, 0.0f32),
            |acc, (k, v)| if *v > acc.1 { (k, *v) } else { acc },
        );
    (bv > 6.0).then_some((lo + bi) as f32 * BIN + BIN / 2.0)
}

fn pick_flight(
    bf: &mut Butterfly,
    b: &Body,
    w: &mut World,
    blooms: &[(BodyId, f32, f32)],
    now: f64,
) {
    bf.perch = None;
    let r = w.rng.f();
    let target = if r < 0.3 && !blooms.is_empty() {
        let f = blooms[w.rng.below(blooms.len())];
        bf.perch = Some(PerchOn::Flower(f.0));
        (f.1, f.2)
    } else if r < 0.5
        && let Some(win) = w
            .wins
            .get(w.rng.below(w.wins.len().max(1)))
            .filter(|x| x.width > 80.0 && x.base > 40.0)
            .cloned()
    {
        let dx = w.rng.range(30.0, win.width - 30.0);
        bf.perch = Some(PerchOn::Win(win.addr.clone(), dx));
        (win.left + dx, win.base - 9.0)
    } else {
        (w.rng.range(60.0, w.w - 60.0), w.rng.range(60.0, w.h * 0.85))
    };
    bf.target = target;
    bf.until = now + (dist(target, (b.x, b.y)) / 60.0) as f64 + 3.0;
}

pub(super) fn update_butterfly(
    b: &mut Body,
    bf: &mut Butterfly,
    w: &mut World,
    blooms: &[(BodyId, f32, f32)],
    now: f64,
    dt: f32,
) {
    if b.dragging {
        bf.state = FlyState::Wander;
        bf.perch = None;
        bf.vx = 0.0;
        bf.vy = 0.0;
        bf.target = (b.x, b.y);
        bf.until = now + 1.0;
        return;
    }
    let t = now as f32;
    // a resting cursor is irresistible
    let calm = matches!(
        bf.state,
        FlyState::Wander | FlyState::Perch | FlyState::Circle
    );
    match w.cursor_rest {
        Some(c) if calm && dist(c, (b.x, b.y)) < 520.0 => {
            bf.state = FlyState::Circle;
            bf.perch = None;
            bf.orbit += 1.8 * dt;
            bf.target = (c.0 + bf.orbit.cos() * 48.0, c.1 + bf.orbit.sin() * 30.0);
        }
        _ if bf.state == FlyState::Circle => {
            bf.state = FlyState::Wander;
            bf.until = now;
        }
        _ => {}
    }
    match bf.state {
        FlyState::Perch => {
            let spot = match &bf.perch {
                Some(PerchOn::Flower(id)) => blooms.iter().find(|f| f.0 == *id).map(|f| (f.1, f.2)),
                Some(PerchOn::Win(a, dx)) => w.win(a).map(|win| {
                    let y = w
                        .surface_y(&Support::Win(a.clone(), *dx), *dx)
                        .unwrap_or(win.base);
                    (win.left + dx, y - 9.0)
                }),
                None => None,
            };
            let startled = w
                .cursor_now
                .is_some_and(|c| w.cursor_moving && dist(c, (b.x, b.y)) < 45.0);
            match spot {
                Some((x, y)) if now < bf.until && !startled => {
                    b.x = x;
                    b.y = y;
                    return;
                }
                _ => {
                    bf.state = FlyState::Wander;
                    bf.vy = -90.0;
                    pick_flight(bf, b, w, blooms, now);
                }
            }
        }
        FlyState::Loop => {
            if now < bf.until {
                let age = 1.3 - (bf.until - now) as f32;
                let a = age / 1.3 * TAU;
                let r = 32.0;
                b.x = bf.loop_from.0 + bf.facing * (r * a.sin() + age * 40.0);
                b.y = bf.loop_from.1 - r * (1.0 - a.cos());
                return;
            }
            bf.state = FlyState::Flee;
            bf.until = now + 2.5;
            bf.perch = None;
            bf.target = (
                (b.x + bf.facing * 600.0).clamp(40.0, w.w - 40.0),
                w.rng.range(60.0, w.h * 0.5),
            );
            bf.vx = bf.facing * 120.0;
            bf.vy = -60.0;
        }
        FlyState::Flee if now > bf.until => {
            bf.state = FlyState::Wander;
            pick_flight(bf, b, w, blooms, now);
        }
        FlyState::Wander => {
            let d = dist(bf.target, (b.x, b.y));
            if d < 14.0 && bf.perch.is_some() {
                bf.state = FlyState::Perch;
                bf.until = now + w.rng.range(3.0, 7.0) as f64;
                return;
            }
            if d < 14.0 || now > bf.until {
                pick_flight(bf, b, w, blooms, now);
            }
        }
        _ => {}
    }
    let speed = match bf.state {
        FlyState::Flee => 200.0,
        FlyState::Circle => 120.0,
        _ => 80.0,
    };
    let (dx, dy) = (bf.target.0 - b.x, bf.target.1 - b.y);
    let d = (dx * dx + dy * dy).sqrt().max(1.0);
    let k = (d / 40.0).min(1.0); // ease in near the target
    bf.vx += (dx / d * speed * k - bf.vx) * 2.2 * dt;
    bf.vy += (dy / d * speed * k - bf.vy) * 2.2 * dt;
    b.x = (b.x + bf.vx * dt).clamp(-40.0, w.w + 40.0);
    b.y = (b.y + (bf.vy + (t * 8.0 + bf.phase).sin() * 40.0) * dt).clamp(20.0, w.h - 10.0);
    if bf.vx.abs() > 8.0 {
        bf.facing = sign(bf.vx);
    }
}

fn pick_bee(bee: &mut Bee, b: &Body, w: &mut World, blooms: &[(BodyId, f32, f32)], now: f64) {
    let choices: Vec<_> = blooms.iter().filter(|f| Some(f.0) != bee.flower).collect();
    if !choices.is_empty() && w.rng.chance(0.75) {
        let f = choices[w.rng.below(choices.len())];
        bee.flower = Some(f.0);
        bee.target = (f.1, f.2);
    } else {
        bee.flower = None;
        bee.target = (
            w.rng.range(60.0, w.w - 60.0),
            w.rng.range(w.h * 0.45, w.h * 0.9),
        );
    }
    bee.until = now + (dist(bee.target, (b.x, b.y)) / 70.0) as f64 + 3.0;
}

fn update_bee(
    b: &mut Body,
    bee: &mut Bee,
    w: &mut World,
    blooms: &[(BodyId, f32, f32)],
    now: f64,
    dt: f32,
) {
    if b.dragging {
        bee.state = BeeState::Fly;
        bee.flower = None;
        bee.target = (b.x, b.y);
        bee.until = now + 0.5;
        return;
    }
    let t = now as f32;
    match bee.state {
        BeeState::Dizzy => {
            if now > bee.until {
                bee.state = BeeState::Fly;
                pick_bee(bee, b, w, blooms, now);
            }
            b.y += (t * 3.0).sin() * 6.0 * dt;
            return;
        }
        BeeState::Hover => match bee.flower.and_then(|id| blooms.iter().find(|f| f.0 == id)) {
            Some(f) if now < bee.until => {
                b.x = f.1 - bee.facing * 10.0;
                b.y = f.2 - 4.0 + (t * 5.0 + bee.phase).sin() * 3.0;
                return;
            }
            _ => {
                bee.state = BeeState::Fly;
                pick_bee(bee, b, w, blooms, now);
            }
        },
        BeeState::Fly => {}
    }
    if bee
        .flower
        .is_some_and(|id| !blooms.iter().any(|f| f.0 == id))
    {
        pick_bee(bee, b, w, blooms, now); // that flower got buried
    }
    let (dx, dy) = (bee.target.0 - b.x, bee.target.1 - b.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 10.0 {
        if bee.flower.is_some() {
            bee.state = BeeState::Hover;
            bee.until = now + w.rng.range(2.0, 4.0) as f64;
        } else {
            pick_bee(bee, b, w, blooms, now);
        }
        return;
    }
    if now > bee.until {
        pick_bee(bee, b, w, blooms, now);
    }
    let d = d.max(1.0);
    let step = (95.0 * dt).min(d);
    b.x += dx / d * step + (t * 2.3 + bee.phase).sin() * 30.0 * dt;
    b.y += dy / d * step + (t * 7.0 + bee.phase).sin() * 60.0 * dt;
    if dx.abs() > 4.0 {
        bee.facing = sign(dx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    fn setup() -> (World, SpringSim, Config) {
        let mut cfg = Config::defaults(ModeKind::Spring);
        // test each critter on its own
        cfg.butterflies = 0;
        cfg.bee = false;
        cfg.ducklings = 0;
        cfg.kitten = false;
        cfg.shiba = false;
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

    fn run(w: &mut World, s: &mut SpringSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 14.0, *t);
        }
    }

    fn find(w: &World, f: impl Fn(&Kind) -> bool) -> BodyId {
        w.bodies.iter().find(|b| f(&b.kind)).unwrap().id
    }

    fn body(w: &World, id: BodyId) -> &Body {
        &w.bodies[w.body_index(id).unwrap()]
    }

    #[test]
    fn butterflies_circle_a_resting_cursor_and_loop_when_clicked() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.butterflies = 1;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Butterfly(_)));
        let b = body(&w, id);
        let c = (b.x + 150.0, b.y + 60.0);
        w.cursor_rest = Some(c);
        run(&mut w, &mut s, &cfg, &mut t, 8.0);
        let b = body(&w, id);
        assert!(
            dist((b.x, b.y), c) < 80.0,
            "butterfly should circle the cursor"
        );
        let state = |w: &World| match &body(w, id).kind {
            Kind::Butterfly(bf) => bf.state,
            _ => unreachable!(),
        };
        assert_eq!(state(&w), FlyState::Circle);
        w.cursor_rest = None;
        s.on_click(&mut w, id, t);
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert_eq!(state(&w), FlyState::Loop);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert_eq!(state(&w), FlyState::Flee);
        // perches on a bloom eventually
        let fid = (0..50).find_map(|_| s.plant(&mut w)).unwrap();
        let fi = w.body_index(fid).unwrap();
        if let Kind::Flower(f) = &mut w.bodies[fi].kind {
            f.growth = 2.0;
        }
        // heading for that bloom, it lands on it (which bloom it picks is up to chance)
        run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0); // the new flower takes its place
        let head = (body(&w, fid).x, body(&w, fid).y - 28.0);
        let bi = w.body_index(id).unwrap();
        if let Kind::Butterfly(bf) = &mut w.bodies[bi].kind {
            bf.state = FlyState::Wander;
            bf.perch = Some(PerchOn::Flower(fid));
            bf.target = head;
            bf.until = t + 999.0;
        }
        let mut perched = false;
        for _ in 0..(60 * 60) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            if state(&w) == FlyState::Perch {
                perched = true;
                break;
            }
        }
        assert!(perched, "butterfly never perched");
        // settled onto the bloom as it is now (petals piling up lift the flower a little)
        run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
        let (b, f) = (body(&w, id), body(&w, fid));
        assert!(
            dist((b.x, b.y), (f.x, f.y - 28.0)) < 2.0,
            "perched on the bloom"
        );
    }

    #[test]
    fn bee_gets_dizzy_and_recovers() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.bee = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Bee(_)));
        s.on_click(&mut w, id, t);
        let state = |w: &World| match &body(w, id).kind {
            Kind::Bee(b) => b.state,
            _ => unreachable!(),
        };
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert_eq!(state(&w), BeeState::Dizzy);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert_ne!(state(&w), BeeState::Dizzy);
    }

    #[test]
    fn ducklings_keep_their_line_and_catch_up() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.ducklings = 3;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 20.0);
        // how far each duckling is from its own spot along mama's path (slot order)
        let off_line = |w: &World, s: &SpringSim| -> Vec<f32> {
            let mut v: Vec<(usize, f32)> = w
                .bodies
                .iter()
                .filter_map(|b| match &b.kind {
                    Kind::Duckling(d) if !d.mama => {
                        let spots = &s.family[&d.family].0;
                        Some((d.slot, (b.x - spots[d.slot - 1]).abs()))
                    }
                    _ => None,
                })
                .collect();
            v.sort_by_key(|d| d.0);
            v.into_iter().map(|d| d.1).collect()
        };
        let off = off_line(&w, &s);
        assert_eq!(off.len(), 3);
        assert!(off.iter().all(|&d| d < 25.0), "ducklings in line: {off:?}");
        let mama = w
            .bodies
            .iter()
            .find(|b| matches!(&b.kind, Kind::Duckling(d) if d.mama))
            .unwrap();
        // pick up the last duckling and drop it far away: it hurries back
        let id = w
            .bodies
            .iter()
            .find(|b| matches!(&b.kind, Kind::Duckling(d) if d.slot == 3))
            .unwrap()
            .id;
        let i = w.body_index(id).unwrap();
        w.bodies[i].x = if mama.x > 1700.0 { 200.0 } else { 3200.0 };
        assert!(off_line(&w, &s)[2] > 500.0);
        run(&mut w, &mut s, &cfg, &mut t, 30.0);
        let off = off_line(&w, &s);
        assert!(off[2] < 25.0, "duckling should be back in line: {off:?}");
    }

    #[test]
    fn kitten_naps_wakes_purrs_and_pounces() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.kitten = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Kitten(_)));
        let state = |w: &World| match &body(w, id).kind {
            Kind::Kitten(k) => k.state,
            _ => unreachable!(),
        };
        assert_eq!(state(&w), KitState::Sleep);
        let b = body(&w, id);
        let (x, y) = (b.x, b.y);
        // pet it: purrs, with hearts
        w.cursor_rest = Some((x, y - 15.0));
        run(&mut w, &mut s, &cfg, &mut t, 1.5);
        assert_eq!(state(&w), KitState::Purr);
        assert!(s.hearts.iter().any(|h| !h.big));
        // wiggle the cursor nearby: it wakes and pounces
        w.cursor_rest = None;
        w.cursor_moving = true;
        let mut pounced = false;
        for k in 0..240 {
            w.cursor_now = Some((x + 80.0 + (k % 20) as f32 * 3.0, y - 30.0));
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            pounced |= state(&w) == KitState::Pounce;
        }
        assert!(pounced, "kitten should pounce at a wiggling cursor");
        // left alone, it naps again
        w.cursor_now = None;
        w.cursor_moving = false;
        run(&mut w, &mut s, &cfg, &mut t, 25.0);
        assert_eq!(state(&w), KitState::Sleep);
    }

    #[test]
    fn shiba_zoomies_then_flops_and_sits_for_the_cursor() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.shiba = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Shiba(_)));
        let state = |w: &World| match &body(w, id).kind {
            Kind::Shiba(s) => s.state,
            _ => unreachable!(),
        };
        w.ground.h.iter_mut().for_each(|v| *v = 10.0);
        let x0 = body(&w, id).x;
        s.bits.clear();
        s.on_click(&mut w, id, t);
        let mut span = (x0, x0);
        let mut kicked = 0;
        for _ in 0..(60 * 4) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            let x = body(&w, id).x;
            span = (span.0.min(x), span.1.max(x));
            kicked = kicked.max(s.bits.len());
        }
        assert_eq!(state(&w), ShibaState::Zoom);
        assert!(span.1 - span.0 > 150.0, "zoomies should cover ground");
        assert!(kicked > 0, "zoomies should kick petals up");
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert_eq!(state(&w), ShibaState::Flop);
        // it gets back up (and may later roll in the deep pile again, which is fine)
        let mut got_up = false;
        for _ in 0..(60 * 5) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            got_up |= state(&w) != ShibaState::Flop;
        }
        assert!(got_up, "shiba should get up after flopping");
        let i = w.body_index(id).unwrap();
        if let Kind::Shiba(sh) = &mut w.bodies[i].kind {
            sh.state = ShibaState::Trot;
            sh.until = t + 999.0;
            sh.next_hop = t + 999.0;
        }
        let x = body(&w, id).x;
        w.cursor_rest = Some(((x + 120.0).min(3300.0), 1400.0));
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        assert_eq!(state(&w), ShibaState::Sit);
    }
}
