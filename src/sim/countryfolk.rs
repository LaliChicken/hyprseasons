//! The countryside folk. On the ground: a spotted calf, a line of lambs, a hen
//! with her chicks and a piglet, who take turns so the meadow never gets
//! crowded. Up and about: a field mouse on the window tops, ladybugs climbing
//! the window edges, dragonflies and swallows.

use super::core::{Body, BodyId, Support, Win, World, ballistic, move_along};
use super::country::{CountrySim, NARROW};
use super::kinds::*;
use super::nightfolk::{perch_spot, update_owl};
use super::springfolk::{add_flyer, add_walker, dist, sign, update_butterfly};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{Sprites, countryfolk as cf, spring as sp};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

const fn scaled(e: [f32; 4]) -> [f32; 4] {
    let k = cf::S_FARM;
    [e[0] * k, e[1] * k, e[2] * k, e[3] * k]
}
pub(crate) const CALF_EXT: [f32; 4] = scaled([
    -cf::CALF_W / 2.0,
    -(cf::CALF_H - 4.0),
    cf::CALF_W,
    cf::CALF_H - 4.0,
]);
pub(crate) const LAMB_EXT: [f32; 4] = scaled([
    -cf::LAMB_W / 2.0,
    -(cf::LAMB_H - 1.0),
    cf::LAMB_W,
    cf::LAMB_H - 1.0,
]);
pub(crate) const HEN_EXT: [f32; 4] = scaled([-19.0, -38.0, 39.0, 38.0]);
pub(crate) const CHICK_EXT: [f32; 4] =
    scaled([-cf::CHICK_W / 2.0, -cf::CHICK_H, cf::CHICK_W, cf::CHICK_H]);
pub(crate) const PIG_EXT: [f32; 4] = scaled([-cf::PIG_W / 2.0, -34.0, cf::PIG_W, 34.0]);
pub(crate) const MOUSE_EXT: [f32; 4] = scaled([-18.0, -30.0, 36.0, 30.0]);
pub(crate) const LADY_EXT: [f32; 4] = scaled([-10.0, -10.0, 20.0, 20.0]);
pub(crate) const FLY_EXT: [f32; 4] =
    scaled([-cf::FLY_W / 2.0, -cf::FLY_H / 2.0, cf::FLY_W, cf::FLY_H]);
pub(crate) const SWALLOW_EXT: [f32; 4] = scaled([-21.0, -36.0, 43.0, 36.0]);

/// The leader records its path every TRAIL_STEP px; the rest walk along it.
const TRAIL_STEP: f32 = 2.0;
const TRAIL_LEN: usize = 260;
/// How far off the side a visitor walks before it's gone.
const OFF: f32 = 70.0;

/// The animals that share the meadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Who {
    Calf,
    Lambs,
    Hens,
    Piglet,
}

impl Who {
    fn owns(self, k: &Kind) -> bool {
        matches!(
            (self, k),
            (Who::Calf, Kind::Calf(_))
                | (Who::Lambs, Kind::Lamb(_))
                | (Who::Hens, Kind::Hen(_) | Kind::Chick(_))
                | (Who::Piglet, Kind::Piglet(_))
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stay {
    /// Off the screen, since then.
    Away(f64),
    /// Out on the meadow until then.
    Out(f64),
    /// Walking off to the left (-1) or right (1).
    Leaving(f32),
}

pub(crate) struct Herd {
    pub who: Who,
    pub stay: Stay,
}

/// Who's out, and where the leaders have walked.
#[derive(Default)]
pub(crate) struct Farm {
    pub herds: Vec<Herd>,
    /// Per leader: where its followers should be, and which way it's facing.
    family: HashMap<BodyId, (Vec<f32>, f32)>,
}

/// At most this many groups on the meadow at once.
pub(crate) fn crowd(w: &World) -> usize {
    if w.w < NARROW { 1 } else { 2 }
}

fn gap(hens: bool) -> f32 {
    if hens { 24.0 } else { 46.0 }
}

/// Distance behind the leader for the follower in a slot.
fn behind(hens: bool, slot: usize) -> f32 {
    (if hens { 34.0 } else { 48.0 }) + (slot.max(1) - 1) as f32 * gap(hens)
}

/// A cursor resting on this critter.
fn petted(w: &World, b: &Body) -> bool {
    w.cursor_rest.is_some_and(|c| b.hit(c.0, c.1))
}

/// Walking distance `want`, clear of the sides; leaving animals keep going.
fn stroll(w: &mut World, b: &mut Body, step: f32, leaving: bool) -> bool {
    let margin = if leaving { -OFF - 20.0 } else { 60.0 };
    move_along(w, b, step, margin, 0.0)
}

/// On a window top: trot to the edge and hop down. True while it's up there.
fn hop_down(w: &mut World, b: &mut Body, facing: &mut f32, speed: f32, dt: f32) -> bool {
    if !matches!(b.support, Some(Support::Win(..))) {
        return false;
    }
    if !move_along(w, b, *facing * speed * dt, 6.0, 1.0) && b.support.is_some() {
        *facing = -*facing;
    }
    true
}

impl CountrySim {
    pub(super) fn spawn_folk(&mut self, w: &mut World, cfg: &Config, now: f64) {
        let mut who = vec![];
        if cfg.calf {
            who.push(Who::Calf);
        }
        if cfg.lambs > 0 {
            who.push(Who::Lambs);
        }
        if cfg.hen || cfg.chicks > 0 {
            who.push(Who::Hens);
        }
        if cfg.piglet {
            who.push(Who::Piglet);
        }
        // whoever's first today
        for i in (1..who.len()).rev() {
            let j = w.rng.below(i + 1);
            who.swap(i, j);
        }
        self.farm.herds = who
            .into_iter()
            .enumerate()
            .map(|(i, who)| Herd {
                who,
                stay: Stay::Away(now - 100.0 + i as f64),
            })
            .collect();
        for _ in 0..crowd(w) {
            self.bring_next(w, cfg, now, false);
        }
        if cfg.mouse {
            let m = Mouse {
                state: MouseState::Sit,
                facing: w.rng.sign(),
                until: now + 2.0,
                next_move: now + w.rng.range(20.0, 45.0) as f64,
                squeak_until: 0.0,
                duck: 0.0,
            };
            let x = w.rng.range(100.0, (w.w - 100.0).max(101.0));
            let id = add_walker(w, x, 9.0, Kind::Mouse(m), MOUSE_EXT);
            put_on_window(w, id);
        }
        for k in 0..cfg.swallows as usize {
            let wait = 25.0 + 20.0 * k as f64;
            let s = Owl::perched(
                now,
                w.rng.range(20.0, 60.0) as f64,
                wait + w.rng.range(0.0, 15.0) as f64,
            );
            let x = w.rng.range(100.0, (w.w - 100.0).max(101.0));
            let id = add_walker(w, x, 10.0, Kind::Swallow(s), SWALLOW_EXT);
            put_on_window(w, id);
        }
        for _ in 0..cfg.ladybugs {
            let l = Ladybug {
                addr: None,
                along: 0.0,
                dir: w.rng.sign(),
                until: now + w.rng.range(4.0, 12.0) as f64,
                resting: true,
                fly: None,
                rot: 0.0,
                phase: w.rng.range(0.0, TAU),
            };
            let (x, y) = (w.rng.range(60.0, w.w - 60.0), w.h - w.floor - 30.0);
            let id = add_flyer(w, x, y, Kind::Ladybug(l), LADY_EXT);
            if let Some(i) = w.body_index(id) {
                let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
                if let Kind::Ladybug(l) = &mut b.kind {
                    lady_fly((x, y), l, w, now - 100.0);
                }
                w.bodies[i] = b;
            }
        }
        for k in 0..cfg.dragonflies as usize {
            let (x, y) = (
                w.rng.range(80.0, w.w - 80.0),
                w.rng.range(w.h * 0.3, w.h * 0.85),
            );
            let d = Butterfly {
                scheme: k % cf::FLY_SCHEMES,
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
            add_flyer(w, x, y, Kind::Dragonfly(d), FLY_EXT);
        }
    }

    // ── taking turns ──

    /// Whoever has been away longest comes out, strolling in from a side.
    fn bring_next(&mut self, w: &mut World, cfg: &Config, now: f64, from_side: bool) {
        let next = self
            .farm
            .herds
            .iter()
            .enumerate()
            .filter_map(|(i, h)| match h.stay {
                Stay::Away(t) => Some((i, t)),
                _ => None,
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = next else { return };
        let who = self.farm.herds[i].who;
        self.farm.herds[i].stay = Stay::Out(now + w.rng.range(70.0, 140.0) as f64);
        let (x, facing) = if from_side {
            let d = w.rng.sign();
            (if d > 0.0 { -45.0 } else { w.w + 45.0 }, d)
        } else {
            // clear of anybody who's already out
            let mut x = 0.0;
            for _ in 0..12 {
                x = w.rng.range(240.0, (w.w - 240.0).max(241.0));
                if w.bodies
                    .iter()
                    .filter(|b| b.support.is_some())
                    .all(|b| (b.x - x).abs() > 260.0)
                {
                    break;
                }
            }
            (x, w.rng.sign())
        };
        self.bring(w, cfg, who, x, facing, now);
    }

    /// Put a group on the meadow with its leader at x.
    pub(crate) fn bring(
        &mut self,
        w: &mut World,
        cfg: &Config,
        who: Who,
        x: f32,
        facing: f32,
        now: f64,
    ) {
        log::info!("{who:?} out on {}", w.name);
        match who {
            Who::Calf => {
                let c = Calf {
                    state: CalfState::Walk,
                    facing,
                    until: now + w.rng.range(5.0, 9.0) as f64,
                    moo_until: 0.0,
                    next_heart: 0.0,
                };
                add_walker(w, x, 18.0, Kind::Calf(c), CALF_EXT);
            }
            Who::Piglet => {
                let p = Piglet {
                    state: PigState::Trot,
                    facing,
                    until: now + w.rng.range(3.0, 6.0) as f64,
                    next_mud: now + w.rng.range(10.0, 25.0) as f64,
                    muddy_until: 0.0,
                    oink_until: 0.0,
                    petted: false,
                    next_heart: 0.0,
                };
                add_walker(w, x, 14.0, Kind::Piglet(p), PIG_EXT);
            }
            Who::Lambs | Who::Hens => {
                let hens = who == Who::Hens;
                let n = if hens { cfg.chicks } else { cfg.lambs } as usize;
                let n = n.min(12);
                // a hen leads chicks; without one, the first of them leads
                let (lead_hen, count) = if hens {
                    (cfg.hen, n + cfg.hen as usize)
                } else {
                    (false, n)
                };
                let mut family = 0;
                for slot in 0..count {
                    let bx = x - facing * if slot == 0 { 0.0 } else { behind(hens, slot) };
                    let fl = Flock {
                        slot,
                        family,
                        facing,
                        trail: (0..TRAIL_LEN)
                            .map(|k| x - facing * k as f32 * TRAIL_STEP)
                            .collect(),
                        moving: false,
                        stop_until: 0.0,
                        next_stop: now + w.rng.range(5.0, 9.0) as f64,
                        call_until: 0.0,
                        scatter_until: 0.0,
                        petted: false,
                        next_heart: 0.0,
                        phase: w.rng.range(0.0, TAU),
                    };
                    let (kind, ext, r) = match (hens, slot) {
                        (true, 0) if lead_hen => (Kind::Hen(fl), HEN_EXT, 12.0),
                        (true, _) => (Kind::Chick(fl), CHICK_EXT, 6.0),
                        _ => (Kind::Lamb(fl), LAMB_EXT, 11.0),
                    };
                    let id = add_walker(w, bx, r, kind, ext);
                    if slot == 0 {
                        family = id;
                        if let Some(i) = w.body_index(id)
                            && let Kind::Hen(f) | Kind::Chick(f) | Kind::Lamb(f) =
                                &mut w.bodies[i].kind
                        {
                            f.family = id;
                        }
                    }
                }
            }
        }
    }

    fn take_turns(&mut self, w: &mut World, cfg: &Config, now: f64) {
        let mut waiting = 0;
        let mut busy = 0;
        let mut leaving = false;
        for h in &mut self.farm.herds {
            match h.stay {
                Stay::Away(_) => waiting += 1,
                Stay::Out(_) => busy += 1,
                Stay::Leaving(_) => {
                    // gone once the last of them is off the screen
                    if w.bodies.iter().any(|b| h.who.owns(&b.kind) && !b.gone) {
                        busy += 1;
                        leaving = true;
                    } else {
                        h.stay = Stay::Away(now);
                    }
                }
            }
        }
        if busy < crowd(w) && waiting > 0 {
            self.bring_next(w, cfg, now, true);
        } else if waiting > 0 && !leaving {
            for h in &mut self.farm.herds {
                let Stay::Out(until) = h.stay else { continue };
                if now < until {
                    continue;
                }
                // head for the nearer side
                let x = w
                    .bodies
                    .iter()
                    .find(|b| h.who.owns(&b.kind))
                    .map_or(0.0, |b| b.x);
                h.stay = Stay::Leaving(if x < w.w / 2.0 { -1.0 } else { 1.0 });
                break;
            }
        }
    }

    fn exit(&self, who: Who) -> Option<f32> {
        self.farm.herds.iter().find_map(|h| match h.stay {
            Stay::Leaving(d) if h.who == who => Some(d),
            _ => None,
        })
    }

    pub(super) fn folk(&mut self, w: &mut World, cfg: &Config, now: f64, dt: f32) {
        if !self.farm.herds.is_empty() {
            self.take_turns(w, cfg, now);
        }
        // dragonflies like to rest on a dandelion
        let blooms: Vec<(BodyId, f32, f32)> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Dandelion(_)))
            .map(|b| (b.id, b.x, b.y - 50.0))
            .collect();
        self.farm.family.clear();
        for b in &w.bodies {
            if let Kind::Lamb(f) | Kind::Hen(f) | Kind::Chick(f) = &b.kind
                && f.slot == 0
            {
                let hens = !matches!(b.kind, Kind::Lamb(_));
                let spots = (1..=12)
                    .map(|k| {
                        let i = (behind(hens, k) / TRAIL_STEP) as usize;
                        f.trail
                            .get(i)
                            .copied()
                            .unwrap_or(b.x - f.facing * i as f32 * TRAIL_STEP)
                    })
                    .collect();
                self.farm.family.insert(b.id, (spots, f.facing));
            }
        }
        let exits = [Who::Calf, Who::Lambs, Who::Hens, Who::Piglet].map(|x| self.exit(x));
        let mut splats = vec![];
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            let mut exit = None;
            match &mut kind {
                Kind::Calf(c) => {
                    exit = exits[0];
                    self.update_calf(&mut b, c, w, exit, now, dt);
                }
                Kind::Lamb(f) => {
                    exit = exits[1];
                    self.update_flock(&mut b, f, w, false, exit, now, dt);
                }
                Kind::Hen(f) | Kind::Chick(f) => {
                    exit = exits[2];
                    self.update_flock(&mut b, f, w, true, exit, now, dt);
                }
                Kind::Piglet(p) => {
                    exit = exits[3];
                    if self.update_piglet(&mut b, p, w, exit, now, dt) {
                        splats.push((b.x, b.y));
                    }
                }
                Kind::Mouse(m) => update_mouse(&mut b, m, w, now, dt),
                Kind::Ladybug(l) => update_ladybug(&mut b, l, w, now, dt),
                Kind::Dragonfly(d) => update_butterfly(&mut b, d, w, &blooms, now, dt),
                Kind::Swallow(o) => {
                    update_owl(&mut b, o, w, now, dt, 0.08);
                    // livelier than an owl
                    let soon = now + 45.0;
                    if o.state == OwlState::Perch && o.next_move > soon {
                        o.next_move = now + w.rng.range(20.0, 45.0) as f64;
                    }
                }
                _ => {}
            }
            if exit.is_some() && !b.dragging && (b.x < -OFF || b.x > w.w + OFF) {
                b.gone = true;
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
        for (x, y) in splats {
            self.splat(w, x, y - 4.0, 3, 0, now);
        }
    }

    fn heart(&mut self, w: &mut World, b: &Body, top: f32, next: &mut f64, now: f64) {
        if now >= *next {
            *next = now + 0.55;
            let x = b.x + w.rng.range(-10.0, 10.0);
            self.hearts.push((x, b.y + top, now));
        }
    }

    fn update_calf(
        &mut self,
        b: &mut Body,
        c: &mut Calf,
        w: &mut World,
        exit: Option<f32>,
        now: f64,
        dt: f32,
    ) {
        if b.dragging || b.support.is_none() {
            return;
        }
        if petted(w, b) {
            c.state = CalfState::Stand;
            c.until = now + 1.5;
            self.heart(w, b, CALF_EXT[1], &mut c.next_heart, now);
            return;
        }
        if hop_down(w, b, &mut c.facing, 50.0, dt) || now < c.moo_until {
            return;
        }
        if let Some(d) = exit {
            (c.state, c.facing) = (CalfState::Walk, d);
            stroll(w, b, d * 44.0 * dt, true);
            return;
        }
        if c.state == CalfState::Walk && !stroll(w, b, c.facing * 26.0 * dt, false) {
            c.facing = -c.facing;
        }
        if now > c.until {
            // mostly eating
            (c.state, c.until) = match c.state {
                CalfState::Walk => (CalfState::Graze, now + w.rng.range(6.0, 12.0) as f64),
                CalfState::Graze => (CalfState::Stand, now + w.rng.range(2.0, 4.0) as f64),
                CalfState::Stand => (CalfState::Walk, now + w.rng.range(5.0, 11.0) as f64),
            };
            if c.state == CalfState::Walk && w.rng.chance(0.35) {
                c.facing = -c.facing;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_flock(
        &mut self,
        b: &mut Body,
        f: &mut Flock,
        w: &mut World,
        hens: bool,
        exit: Option<f32>,
        now: f64,
        dt: f32,
    ) {
        f.moving = false;
        if b.dragging || b.support.is_none() {
            f.petted = false;
            return;
        }
        f.petted = petted(w, b) && exit.is_none();
        if f.petted {
            f.scatter_until = 0.0;
            f.stop_until = f.stop_until.max(now + 0.8);
            let top = if hens { HEN_EXT[1] } else { LAMB_EXT[1] };
            self.heart(w, b, top, &mut f.next_heart, now);
            return;
        }
        if hop_down(w, b, &mut f.facing, 70.0, dt) {
            f.moving = true;
            return;
        }
        if now < f.scatter_until {
            f.moving = true;
            if !stroll(w, b, f.facing * 150.0 * dt, exit.is_some()) {
                f.facing = -f.facing;
            }
            return;
        }
        let lead = f.slot == 0;
        let speed = if hens { 30.0 } else { 34.0 };
        if lead {
            if let Some(d) = exit {
                f.facing = d;
            } else if now < f.stop_until {
                return;
            } else if now > f.next_stop {
                f.stop_until = now + w.rng.range(3.0, 6.0) as f64;
                f.next_stop = f.stop_until + w.rng.range(5.0, 11.0) as f64;
                if w.rng.chance(0.3) {
                    f.facing = -f.facing;
                }
                return;
            }
            f.moving = true;
            let hurry = if exit.is_some() { 1.5 } else { 1.0 };
            if !stroll(w, b, f.facing * speed * hurry * dt, exit.is_some()) {
                f.facing = -f.facing;
            }
            if f.trail
                .front()
                .is_none_or(|&x| (x - b.x).abs() >= TRAIL_STEP)
            {
                f.trail.push_front(b.x);
                f.trail.truncate(TRAIL_LEN);
            }
            return;
        }
        let (tx, look) = match self.farm.family.get(&f.family) {
            Some((spots, look)) => (spots[(f.slot - 1).min(spots.len() - 1)], *look),
            // the leader has left already: run after it
            None => match exit {
                Some(d) => (b.x + d * 100.0, d),
                None => return,
            },
        };
        let dx = tx - b.x;
        if dx.abs() > 2.5 {
            f.moving = true;
            f.facing = sign(dx);
            let v = if dx.abs() > 70.0 {
                120.0
            } else {
                (dx.abs() * 2.6).clamp(speed * 0.8, 80.0)
            };
            // the line may still be strolling in from off the side
            let step = (v * dt).min(dx.abs()) * f.facing;
            move_along(w, b, step, -OFF - 20.0, 0.0);
        } else {
            f.facing = look;
        }
    }

    /// Returns true when it throws up a splash of mud.
    fn update_piglet(
        &mut self,
        b: &mut Body,
        p: &mut Piglet,
        w: &mut World,
        exit: Option<f32>,
        now: f64,
        dt: f32,
    ) -> bool {
        p.petted = false;
        if b.dragging || b.support.is_none() {
            p.state = PigState::Stand;
            p.until = now + 1.0;
            return false;
        }
        if p.state != PigState::Roll && exit.is_none() && petted(w, b) {
            p.petted = true;
            p.state = PigState::Stand;
            p.until = now + 1.2;
            self.heart(w, b, PIG_EXT[1], &mut p.next_heart, now);
            return false;
        }
        if hop_down(w, b, &mut p.facing, 70.0, dt) {
            p.state = PigState::Trot;
            return false;
        }
        if let Some(d) = exit {
            (p.state, p.facing) = (PigState::Trot, d);
            stroll(w, b, d * 64.0 * dt, true);
            return false;
        }
        match p.state {
            PigState::Trot => {
                if !stroll(w, b, p.facing * 42.0 * dt, false) {
                    p.facing = -p.facing;
                }
                if now > p.next_mud && self.puddle.is_some() {
                    p.state = PigState::ToMud;
                } else if now > p.until {
                    p.state = PigState::Stand;
                    p.until = now + w.rng.range(2.0, 4.5) as f64;
                }
            }
            PigState::Stand if now > p.until => {
                p.state = PigState::Trot;
                p.until = now + w.rng.range(4.0, 9.0) as f64;
                if w.rng.chance(0.4) {
                    p.facing = -p.facing;
                }
            }
            PigState::Stand => {}
            PigState::ToMud => {
                let Some(px) = self.puddle else {
                    p.state = PigState::Trot;
                    return false;
                };
                let dx = px - b.x;
                if dx.abs() < 4.0 {
                    p.state = PigState::Roll;
                    p.until = now + 5.0;
                    return true;
                }
                p.facing = sign(dx);
                move_along(w, b, (78.0 * dt).min(dx.abs()) * p.facing, 4.0, 0.0);
            }
            PigState::Roll => {
                if now > p.until {
                    p.state = PigState::Stand;
                    p.until = now + 1.6;
                    p.muddy_until = now + 25.0;
                    p.next_mud = now + w.rng.range(45.0, 90.0) as f64;
                    b.vy = 0.0;
                    return true;
                }
                return w.rng.chance(dt * 3.5);
            }
        }
        false
    }

    pub(super) fn folk_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let grounded = w.bodies[i].support.is_some();
        let mut hop = None;
        let mut scatter = None;
        let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
        match &mut b.kind {
            Kind::Calf(c) => c.moo_until = now + 1.4,
            Kind::Lamb(f) => {
                f.call_until = now + 1.2;
                hop = Some(46.0);
            }
            Kind::Hen(f) => {
                f.call_until = now + 1.4;
                f.stop_until = now + 1.6;
                scatter = Some(f.family);
            }
            Kind::Chick(f) => {
                f.call_until = now + 1.0;
                hop = Some(24.0);
            }
            Kind::Piglet(p) => {
                p.oink_until = now + 1.2;
                if p.state != PigState::Roll {
                    hop = Some(26.0);
                }
            }
            Kind::Mouse(m) => {
                m.squeak_until = now + 1.1;
                if m.state == MouseState::Hide {
                    m.until = now;
                } else {
                    hop = Some(26.0);
                }
            }
            Kind::Ladybug(l) => lady_fly((x, y), l, w, now),
            Kind::Dragonfly(d) => {
                if d.state != FlyState::Loop {
                    d.state = FlyState::Loop;
                    d.perch = None;
                    d.until = now + 1.3;
                    d.loop_from = (x, y);
                }
            }
            Kind::Swallow(o) => {
                o.hoo_until = now + 1.2;
                o.ruffle = 1.0;
                // and off it goes
                o.next_move = o.next_move.min(now + 1.3);
            }
            _ => {}
        }
        if let (Some(h), true) = (hop, grounded) {
            ballistic(&mut b, x, y, h);
        }
        w.bodies[i] = b;
        if let Some(fam) = scatter {
            for b in &mut w.bodies {
                let d = b.x - x;
                if let Kind::Chick(f) = &mut b.kind
                    && f.family == fam
                {
                    f.call_until = now + 1.0;
                    f.scatter_until = now + 1.1 + (f.slot % 3) as f64 * 0.25;
                    // every which way
                    f.facing = if f.slot % 2 == 0 { sign(d) } else { -sign(d) };
                }
            }
        }
    }

    // ── drawing ──

    pub(super) fn draw_folk(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let beat = |hz: f32, ph: f32| (t * hz + ph).rem_euclid(2.0) < 1.0;
        let mut words: Vec<(&'static str, f32, f32)> = vec![];
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            // feet on the ground, plus a little lift
            let stand = |f: &mut Frame, reg: &crate::sprites::Region, lift: f32| {
                f.front.push(Inst::natural(
                    reg,
                    b.x - reg.w / 2.0,
                    b.y - reg.h + 1.5 - lift,
                ));
            };
            let air = b.support.is_none();
            match &b.kind {
                Kind::Calf(c) => {
                    let pose = if now < c.moo_until {
                        "moo"
                    } else if petted(w, b) {
                        "blink"
                    } else {
                        match c.state {
                            _ if air => "walk1",
                            CalfState::Walk if beat(4.0, 0.0) => "walk1",
                            CalfState::Walk => "walk2",
                            CalfState::Graze if beat(2.4, 0.0) => "graze1",
                            CalfState::Graze => "graze2",
                            CalfState::Stand => match (t * 3.0) as i64 % 9 {
                                0 | 2 => "swish1",
                                1 | 3 => "swish2",
                                7 => "blink",
                                _ => "stand",
                            },
                        }
                    };
                    let fc = c.facing;
                    let reg = sp_.get(&format!("calf:{pose}:{fc}"), || cf::calf(pose, fc));
                    stand(f, &reg, 0.0);
                    if now < c.moo_until {
                        words.push(("moo!", b.x + fc * 30.0, b.y + CALF_EXT[1] - 14.0));
                    }
                }
                Kind::Lamb(l) => {
                    let hop = (t * 5.2 + l.phase).sin();
                    let call = now < l.call_until;
                    let (pose, lift) = if air {
                        ("hop", 0.0)
                    } else if l.petted {
                        ("happy", 0.0)
                    } else if l.moving && hop > 0.0 {
                        ("hop", hop * 6.5)
                    } else if l.moving {
                        ("walk1", 0.0)
                    } else if call {
                        ("baa", 0.0)
                    } else {
                        ("stand", 0.0)
                    };
                    let (bow, fc) = (l.slot % cf::LAMB_BOWS, l.facing);
                    let reg = sp_.get(&format!("lamb:{pose}:{bow}:{fc}"), || {
                        cf::lamb(pose, bow, fc)
                    });
                    stand(f, &reg, lift);
                    if call {
                        words.push(("baa!", b.x + fc * 12.0, b.y + LAMB_EXT[1] - 14.0));
                    }
                }
                Kind::Hen(h) => {
                    let pose = if now < h.call_until {
                        "cluck"
                    } else if h.moving || air {
                        if beat(6.0, 0.0) { "walk1" } else { "walk2" }
                    } else if !h.petted && (t * 2.8).sin() > 0.1 {
                        "peck"
                    } else {
                        "stand"
                    };
                    let fc = h.facing;
                    let reg = sp_.get(&format!("hen:{pose}:{fc}"), || cf::hen(pose, fc));
                    stand(f, &reg, 0.0);
                    if now < h.call_until {
                        words.push(("cluck!", b.x + fc * 14.0, b.y + HEN_EXT[1] - 14.0));
                    }
                }
                Kind::Chick(c) => {
                    let pose = if now < c.call_until {
                        "peep"
                    } else if c.moving || air {
                        if beat(9.0, c.phase) { "walk1" } else { "walk2" }
                    } else if (t * 3.4 + c.phase).sin() > 0.2 {
                        "peck"
                    } else {
                        "walk1"
                    };
                    let fc = c.facing;
                    let reg = sp_.get(&format!("chick:{pose}:{fc}"), || cf::chick(pose, fc));
                    let bob = if c.moving && beat(9.0, c.phase) {
                        1.2
                    } else {
                        0.0
                    };
                    stand(f, &reg, bob);
                }
                Kind::Piglet(p) => {
                    let muddy = now < p.muddy_until;
                    let pose = match p.state {
                        PigState::Roll if beat(5.0, 0.0) => "roll1",
                        PigState::Roll => "roll2",
                        _ if now < p.oink_until => "oink",
                        _ if p.petted => "happy",
                        _ if air => "walk1",
                        PigState::Stand => "stand",
                        _ if beat(6.5, 0.0) => "walk1",
                        _ => "walk2",
                    };
                    let fc = p.facing;
                    let reg = sp_.get(&format!("piglet:{pose}:{muddy}:{fc}"), || {
                        cf::piglet(pose, muddy, fc)
                    });
                    stand(f, &reg, 0.0);
                    if now < p.oink_until {
                        words.push(("oink!", b.x + fc * 18.0, b.y + PIG_EXT[1] - 14.0));
                    }
                }
                Kind::Mouse(m) => {
                    let pose = match m.state {
                        _ if air => "run2",
                        MouseState::Run if beat(13.0, 0.0) => "run1",
                        MouseState::Run => "run2",
                        MouseState::Nibble if beat(7.0, 0.0) => "nibble1",
                        MouseState::Nibble => "nibble2",
                        MouseState::Hide => "alert",
                        MouseState::Sit => "sit",
                    };
                    let fc = m.facing;
                    let reg = sp_.get(&format!("mouse:{pose}:{fc}"), || cf::mouse(pose, fc));
                    // ducking: sink behind the window's top edge
                    let show = 1.0 - m.duck;
                    if show < 0.02 {
                        continue;
                    }
                    let mut inst = Inst::at(
                        &reg,
                        b.x - reg.w / 2.0,
                        b.y + 1.5 - reg.h * show,
                        reg.w,
                        reg.h * show,
                    );
                    inst.uv[3] = reg.uv[1] + (reg.uv[3] - reg.uv[1]) * show;
                    f.front.push(inst);
                    if now < m.squeak_until {
                        words.push(("squeak!", b.x, b.y + MOUSE_EXT[1] * show - 14.0));
                    }
                }
                Kind::Ladybug(l) => {
                    let pose = match (l.fly.is_some(), l.resting) {
                        (true, _) if beat(22.0, l.phase) => "fly1",
                        (true, _) => "fly2",
                        (false, false) if beat(7.0, l.phase) => "walk2",
                        _ => "walk1",
                    };
                    let reg = sp_.get(&format!("lady:{pose}"), || cf::ladybug(pose));
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y,
                        -reg.w / 2.0,
                        -reg.h / 2.0,
                        reg.w,
                        reg.h,
                        l.rot,
                    ));
                }
                Kind::Dragonfly(d) => {
                    let (s, fc) = (d.scheme, d.facing);
                    let resting = d.state == FlyState::Perch;
                    let wing = if resting {
                        1
                    } else {
                        [0, 1, 2, 1][(t * 26.0 + d.phase) as usize % 4]
                    };
                    let reg = sp_.get(&format!("dragonfly:{s}:{wing}:{fc}"), || {
                        cf::dragonfly(s, wing, fc)
                    });
                    let bob = if resting {
                        0.0
                    } else {
                        (t * 3.1 + d.phase).sin() * 2.0
                    };
                    f.front.push(Inst::natural(
                        &reg,
                        b.x - reg.w / 2.0,
                        b.y - reg.h / 2.0 + bob,
                    ));
                }
                Kind::Swallow(o) => {
                    let flying = o.state == OwlState::Fly;
                    let pose = if flying {
                        if beat(7.0, 0.0) { "fly1" } else { "fly2" }
                    } else if now < o.hoo_until {
                        "tweet"
                    } else if now < o.blink_until {
                        "blink"
                    } else {
                        "perch"
                    };
                    let look = if flying || o.look >= 0 { 1 } else { -1 };
                    let reg = sp_.get(&format!("swallow:{pose}:{look}"), || {
                        cf::swallow(pose, look)
                    });
                    let mut inst;
                    if flying {
                        let dir = sign(b.x - o.from.0);
                        // nose up on the way up, down on the way down
                        let s = (o.fly_t / o.fly_len).clamp(0.0, 1.0);
                        let tilt = -(PI * s).cos() * 0.4 * dir;
                        inst = Inst::pivot(
                            &reg,
                            b.x,
                            b.y - reg.h / 2.0,
                            -reg.w / 2.0,
                            -reg.h / 2.0,
                            reg.w,
                            reg.h,
                            tilt,
                        );
                        if dir < 0.0 {
                            inst = inst.flipped();
                        }
                    } else {
                        let s = 1.0 + o.ruffle * 0.08 * (t * 28.0).sin();
                        inst = Inst::pivot(
                            &reg,
                            b.x,
                            b.y + 1.0,
                            -reg.w * s / 2.0,
                            -reg.h * s,
                            reg.w * s,
                            reg.h * s,
                            0.0,
                        );
                    }
                    f.front.push(inst);
                    if now < o.hoo_until {
                        words.push(("tweet!", b.x + 14.0, b.y + SWALLOW_EXT[1] - 14.0));
                    }
                }
                Kind::Bale(bb) => {
                    let reg = sp_.get("bale", crate::sprites::country::bale);
                    let r = b.r();
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y - r + 1.0,
                        -reg.w / 2.0,
                        -reg.h / 2.0,
                        reg.w,
                        reg.h,
                        bb.rot,
                    ));
                }
                _ => {}
            }
        }
        for (txt, x, y) in words {
            self.word(sp_, f, txt, x, y);
        }
        let heart = sp_.get("cs-heart", || sp::heart((1.0, 0.5, 0.62)));
        for &(x, y, born) in &self.hearts {
            let a = (now - born) as f32 / 1.6;
            let s = 11.0 * (0.6 + 0.5 * (a * PI).sin());
            f.front.push(
                Inst::centered(&heart, x + (a * 7.0).sin() * 4.0, y - a * 30.0, s, s)
                    .alpha((1.0 - a) * 2.0),
            );
        }
    }
}

/// Start a perching critter off on a window top, if there is one.
fn put_on_window(w: &mut World, id: BodyId) {
    if let Some(spot) = perch_spot(w, None)
        && let Some(i) = w.body_index(id)
        && let Some(win) = w.win(&spot.0).cloned()
    {
        let b = &mut w.bodies[i];
        b.x = win.left + spot.1;
        b.y = win.base;
        b.support = Some(Support::Win(spot.0, spot.1));
    }
}

// ───────────── field mouse ─────────────

fn update_mouse(b: &mut Body, m: &mut Mouse, w: &mut World, now: f64, dt: f32) {
    let rush = !b.dragging
        && w.cursor_moving
        && w.cursor_now
            .is_some_and(|c| dist(c, (b.x, b.y - 12.0)) < 90.0);
    let hiding = m.state == MouseState::Hide && b.support.is_some();
    let want = if !hiding {
        0.0
    } else if now > m.until - 1.6 {
        0.45 // a peek, to see if it's safe
    } else {
        1.0
    };
    m.duck += (want - m.duck) * (dt * 11.0).min(1.0);
    if b.dragging || b.support.is_none() {
        if m.state == MouseState::Hide {
            m.state = MouseState::Run;
        }
        return;
    }
    let up = matches!(b.support, Some(Support::Win(..)));
    if b.hidden {
        return; // its window is on another workspace
    }
    if rush && up {
        m.state = MouseState::Hide;
        m.until = now + w.rng.range(3.4, 5.0) as f64;
        return;
    }
    // home is a window top: from the meadow, or now and then, jump to one
    if (!up || now > m.next_move) && m.state != MouseState::Hide && now > m.until - 100.0 {
        let here = match &b.support {
            Some(Support::Win(a, _)) => Some(a.clone()),
            _ => None,
        };
        m.next_move = now + w.rng.range(25.0, 60.0) as f64;
        if let Some((a, dx)) = perch_spot(w, here.as_deref())
            && let Some(win) = w.win(&a).cloned()
        {
            let tx = win.left + dx;
            m.facing = sign(tx - b.x);
            m.state = MouseState::Run;
            m.until = now + 2.0;
            ballistic(b, tx, win.base, 46.0);
            return;
        }
    }
    if m.state == MouseState::Run {
        // scurries in little bursts
        let v = if (now * 1.7) % 1.0 < 0.75 { 125.0 } else { 0.0 };
        if !move_along(w, b, m.facing * v * dt, 22.0, 0.0) {
            m.facing = -m.facing;
        }
    }
    if now > m.until {
        (m.state, m.until) = match m.state {
            MouseState::Run => (MouseState::Nibble, now + w.rng.range(4.0, 8.0) as f64),
            MouseState::Nibble | MouseState::Hide => {
                (MouseState::Sit, now + w.rng.range(1.5, 3.0) as f64)
            }
            MouseState::Sit => (MouseState::Run, now + w.rng.range(1.5, 4.0) as f64),
        };
        if m.state == MouseState::Run && w.rng.chance(0.5) {
            m.facing = -m.facing;
        }
    }
}

// ───────────── ladybugs ─────────────

/// The edge a ladybug can walk: up the left side, over the top, down the
/// right. Returns (left side's length, whole length).
fn rim(w: &World, win: &Win) -> (f32, f32) {
    let side = (win.bottom.min(w.h - w.floor - 8.0) - win.base).max(10.0);
    (side, side * 2.0 + win.width)
}

/// Where `along` is on screen, and which way a bug walking `dir` faces.
fn rim_at(w: &World, win: &Win, along: f32, dir: f32) -> (f32, f32, f32) {
    let (side, _) = rim(w, win);
    if along < side {
        (
            win.left,
            win.base + side - along,
            if dir > 0.0 { 0.0 } else { PI },
        )
    } else if along < side + win.width {
        let lx = along - side;
        let h = w
            .piles
            .get(&win.addr)
            .map_or(0.0, |p| p.height_under(lx, 4.0));
        (win.left + lx, win.base - h, dir * PI / 2.0)
    } else {
        (
            win.right,
            win.base + along - side - win.width,
            if dir > 0.0 { PI } else { 0.0 },
        )
    }
}

/// Off to a spot on some window (or down to the flowers if there isn't one).
fn lady_fly(from: (f32, f32), l: &mut Ladybug, w: &mut World, now: f64) {
    let wins: Vec<Win> = w.wins.iter().filter(|x| x.width > 120.0).cloned().collect();
    l.fly = Some((now, from));
    l.resting = false;
    l.until = now + w.rng.range(8.0, 20.0) as f64;
    l.dir = w.rng.sign();
    if wins.is_empty() {
        l.addr = None;
        l.along = w.rng.range(60.0, (w.w - 60.0).max(61.0));
        return;
    }
    let win = &wins[w.rng.below(wins.len())];
    let (side, len) = rim(w, win);
    // the tops of the sides and the top edge, where you'd see it
    l.along = w.rng.range(side * 0.4, len - side * 0.4);
    l.addr = Some(win.addr.clone());
}

fn update_ladybug(b: &mut Body, l: &mut Ladybug, w: &mut World, now: f64, dt: f32) {
    if b.dragging {
        l.fly = None;
        l.addr = None;
        l.until = now;
        l.along = b.x;
        return;
    }
    let win = match &l.addr {
        Some(a) => match w.win(a).cloned() {
            Some(x) => Some(x),
            None if w.alive.contains(a) && l.fly.is_none() => {
                b.hidden = true; // gone to another workspace with its window
                return;
            }
            None => {
                b.hidden = false;
                lady_fly((b.x, b.y), l, w, now);
                return;
            }
        },
        None => None,
    };
    b.hidden = false;
    if let Some(x) = &win {
        l.along = l.along.clamp(0.0, rim(w, x).1);
    }
    let (tx, ty, rot) = match &win {
        Some(x) => rim_at(w, x, l.along, l.dir),
        None => (l.along, w.h - w.floor - 16.0, l.dir * PI / 2.0),
    };
    if let Some((t0, from)) = l.fly {
        let len = (dist(from, (tx, ty)) / 260.0).clamp(0.8, 4.0);
        let s = ((now - t0) as f32 / len).min(1.0);
        if s >= 1.0 {
            l.fly = None;
            (b.x, b.y) = (tx, ty);
            return;
        }
        let e = s * s * (3.0 - 2.0 * s);
        let (ox, oy) = (b.x, b.y);
        b.x = from.0 + (tx - from.0) * e + (s * 9.0 + l.phase).sin() * 14.0 * (PI * s).sin();
        b.y = from.1 + (ty - from.1) * e - (PI * s).sin() * 46.0;
        let (dx, dy) = (b.x - ox, b.y - oy);
        if dx.hypot(dy) > 0.2 {
            l.rot = dy.atan2(dx) + PI / 2.0;
        }
        return;
    }
    if now > l.until {
        if !l.resting && w.rng.chance(0.2) {
            lady_fly((b.x, b.y), l, w, now);
            return;
        }
        l.resting = !l.resting;
        l.until = now + w.rng.range(4.0, if l.resting { 8.0 } else { 18.0 }) as f64;
    }
    if !l.resting {
        l.along += l.dir * 15.0 * dt;
        let end = match &win {
            Some(x) => rim(w, x).1,
            None => w.w - 20.0,
        };
        if l.along <= 0.0 || l.along >= end {
            l.along = l.along.clamp(0.0, end);
            l.dir = -l.dir;
        }
    }
    (b.x, b.y, l.rot) = (tx, ty, rot);
}

#[cfg(test)]
mod tests {
    use super::super::core::Pile;
    use super::super::country::tests::{add_win, run, setup};
    use super::*;
    use crate::config::ModeKind;

    fn find(w: &World, f: impl Fn(&Kind) -> bool) -> BodyId {
        w.bodies.iter().find(|b| f(&b.kind)).expect("a critter").id
    }

    fn body(w: &World, id: BodyId) -> &Body {
        &w.bodies[w.body_index(id).expect("still there")]
    }

    fn groups_out(w: &World) -> usize {
        [Who::Calf, Who::Lambs, Who::Hens, Who::Piglet]
            .iter()
            .filter(|g| w.bodies.iter().any(|b| g.owns(&b.kind)))
            .count()
    }

    /// The herds take turns, and there are never more out than fit.
    #[test]
    fn the_meadow_never_gets_crowded() {
        for (width, height, most) in [(3440.0, 1440.0, 2), (1080.0, 1920.0, 1)] {
            let cfg = Config::defaults(ModeKind::Country);
            let mut w = World::new("M", width, height, &cfg);
            let mut s = CountrySim::new(&mut w, &cfg);
            let (mut t, mut seen) = (0.0, std::collections::HashSet::new());
            run(&mut w, &mut s, &cfg, &mut t, 2.0);
            assert_eq!(groups_out(&w), most, "on {width}");
            while t < 1500.0 && seen.len() < 4 {
                run(&mut w, &mut s, &cfg, &mut t, 1.0);
                assert!(groups_out(&w) <= most, "too many on {width}");
                for g in [Who::Calf, Who::Lambs, Who::Hens, Who::Piglet] {
                    if w.bodies.iter().any(|b| g.owns(&b.kind)) {
                        seen.insert(format!("{g:?}"));
                    }
                }
            }
            assert_eq!(seen.len(), 4, "everyone gets a turn on {width}: {seen:?}");
        }
    }

    #[test]
    fn lambs_follow_in_a_line_and_like_a_pat() {
        let (mut w, mut s, mut cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        cfg.lambs = 3;
        s.bring(&mut w, &cfg, Who::Lambs, 1700.0, 1.0, t);
        run(&mut w, &mut s, &cfg, &mut t, 30.0);
        let mut at = vec![0.0; 3];
        let mut facing = 1.0;
        for b in &w.bodies {
            if let Kind::Lamb(f) = &b.kind {
                at[f.slot] = b.x;
                if f.slot == 0 {
                    facing = f.facing;
                }
            }
        }
        for k in 1..3 {
            let d = (at[k] - at[k - 1]).abs();
            assert!(d < 140.0, "lamb {k} keeps up: {at:?} facing {facing}");
        }
        let id = find(&w, |k| matches!(k, Kind::Lamb(f) if f.slot == 0));
        let (x, y) = (body(&w, id).x, body(&w, id).y);
        w.cursor_rest = Some((x, y - 15.0));
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!((body(&w, id).x - x).abs() < 3.0, "stands still for it");
        assert!(!s.hearts.is_empty(), "hearts");
    }

    #[test]
    fn chicks_scatter_and_come_back() {
        let (mut w, mut s, mut cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        (cfg.hen, cfg.chicks) = (true, 3);
        s.bring(&mut w, &cfg, Who::Hens, 1700.0, 1.0, t);
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        let spread = |w: &World| {
            let hen = find(w, |k| matches!(k, Kind::Hen(_)));
            let hx = body(w, hen).x;
            w.bodies
                .iter()
                .filter(|b| matches!(b.kind, Kind::Chick(_)))
                .map(|b| (b.x - hx).abs())
                .fold(0.0f32, f32::max)
        };
        let before = spread(&w);
        let hen = find(&w, |k| matches!(k, Kind::Hen(_)));
        s.on_click(&mut w, hen, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(spread(&w) > before + 40.0, "{before} -> {}", spread(&w));
        run(&mut w, &mut s, &cfg, &mut t, 9.0);
        assert!(spread(&w) < 125.0, "back with mum: {}", spread(&w));
    }

    #[test]
    fn the_piglet_rolls_in_its_puddle() {
        let (mut w, mut s, cfg) = setup();
        s.puddle = Some(1500.0);
        let mut t = 0.0;
        s.bring(&mut w, &cfg, Who::Piglet, 1700.0, 1.0, t);
        let id = find(&w, |k| matches!(k, Kind::Piglet(_)));
        let mut rolled = false;
        while t < 90.0 && !rolled {
            run(&mut w, &mut s, &cfg, &mut t, 0.5);
            rolled = matches!(&body(&w, id).kind, Kind::Piglet(p) if p.state == PigState::Roll);
        }
        assert!(rolled);
        assert!((body(&w, id).x - 1500.0).abs() < 12.0, "in the puddle");
        run(&mut w, &mut s, &cfg, &mut t, 6.0);
        assert!(
            matches!(&body(&w, id).kind, Kind::Piglet(p) if p.muddy_until > t),
            "comes out muddy"
        );
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Piglet(p) if p.oink_until > t));
    }

    #[test]
    fn the_calf_grazes_and_moos() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        s.bring(&mut w, &cfg, Who::Calf, 1700.0, 1.0, t);
        let id = find(&w, |k| matches!(k, Kind::Calf(_)));
        let mut grazed = false;
        for _ in 0..40 {
            run(&mut w, &mut s, &cfg, &mut t, 0.5);
            grazed |= matches!(&body(&w, id).kind, Kind::Calf(c) if c.state == CalfState::Graze);
        }
        assert!(grazed);
        s.on_click(&mut w, id, t);
        let x = body(&w, id).x;
        run(&mut w, &mut s, &cfg, &mut t, 0.8);
        assert!(matches!(&body(&w, id).kind, Kind::Calf(c) if c.moo_until > t));
        assert_eq!(body(&w, id).x, x, "stops to moo");
    }

    fn on_win(w: &World, id: BodyId) -> Option<String> {
        match &body(w, id).support {
            Some(Support::Win(a, _)) => Some(a.clone()),
            _ => None,
        }
    }

    #[test]
    fn the_mouse_hides_from_a_fast_cursor() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.mouse = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Mouse(_)));
        assert_eq!(on_win(&w, id).as_deref(), Some("w"));
        let at = (body(&w, id).x + 20.0, body(&w, id).y - 10.0);
        (w.cursor_now, w.cursor_moving) = (Some(at), true);
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        let duck = |w: &World| match &body(w, id).kind {
            Kind::Mouse(m) => m.duck,
            _ => unreachable!(),
        };
        assert!(duck(&w) > 0.9, "ducks: {}", duck(&w));
        (w.cursor_now, w.cursor_moving) = (None, false);
        run(&mut w, &mut s, &cfg, &mut t, 7.0);
        assert!(duck(&w) < 0.1, "and comes out again: {}", duck(&w));
    }

    #[test]
    fn mouse_and_swallows_move_house_when_their_window_closes() {
        let (mut w, mut s, mut cfg) = setup();
        (cfg.mouse, cfg.swallows) = (true, 2);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        add_win(&mut w, "v", 1900.0, 500.0, 900.0, 500.0);
        w.wins.retain(|x| x.addr != "w");
        w.alive.remove("w");
        w.piles.remove("w");
        let who: Vec<BodyId> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Mouse(_) | Kind::Swallow(_)))
            .map(|b| b.id)
            .collect();
        assert_eq!(who.len(), 3);
        // (a swallow may hop down to the meadow for a while first)
        let mut home: std::collections::HashSet<BodyId> = Default::default();
        while t < 400.0 && home.len() < who.len() {
            run(&mut w, &mut s, &cfg, &mut t, 0.5);
            home.extend(
                who.iter()
                    .copied()
                    .filter(|id| on_win(&w, *id).as_deref() == Some("v")),
            );
        }
        assert_eq!(home.len(), who.len(), "all found the other window");
    }

    #[test]
    fn a_clicked_swallow_tweets_and_flies() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.swallows = 1;
        add_win(&mut w, "v", 1900.0, 500.0, 900.0, 500.0);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Swallow(_)));
        s.on_click(&mut w, id, t);
        let mut flew = false;
        for _ in 0..30 {
            run(&mut w, &mut s, &cfg, &mut t, 0.1);
            flew |= matches!(&body(&w, id).kind, Kind::Swallow(o) if o.state == OwlState::Fly);
        }
        assert!(flew);
    }

    #[test]
    fn ladybugs_climb_the_window_edges() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.ladybugs = 2;
        let mut t = 0.0;
        let edge = |w: &World, b: &Body| {
            let win = w.wins.iter().find(|x| x.addr == "w").unwrap();
            let (dl, dr) = ((b.x - win.left).abs(), (b.x - win.right).abs());
            // on a side, or on (the hay on) the top
            (dl < 1.0 || dr < 1.0 || (b.y - win.base).abs() < 18.0)
                && b.x >= win.left - 1.0
                && b.x <= win.right + 1.0
        };
        run(&mut w, &mut s, &cfg, &mut t, 6.0);
        for _ in 0..60 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0);
            for b in &w.bodies {
                if let Kind::Ladybug(l) = &b.kind
                    && l.fly.is_none()
                {
                    assert!(edge(&w, b), "off the edge at {},{}", b.x, b.y);
                }
            }
        }
        let id = find(&w, |k| matches!(k, Kind::Ladybug(_)));
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Ladybug(l) if l.fly.is_some()));
        // and with its window gone, it makes do with the flowers
        w.wins.clear();
        w.alive.clear();
        w.piles = HashMap::<String, Pile>::new();
        run(&mut w, &mut s, &cfg, &mut t, 8.0);
        assert!(body(&w, id).y > w.h - 60.0, "{}", body(&w, id).y);
    }

    #[test]
    fn dragonflies_come_to_a_still_cursor() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.dragonflies = 1;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Dragonfly(_)));
        let (x, y) = (body(&w, id).x.clamp(300.0, 3100.0), body(&w, id).y);
        w.cursor_rest = Some((x + 120.0, y));
        w.cursor_now = w.cursor_rest;
        let mut near = f32::MAX;
        for _ in 0..80 {
            run(&mut w, &mut s, &cfg, &mut t, 0.25);
            near = near.min(dist((body(&w, id).x, body(&w, id).y), (x + 120.0, y)));
        }
        assert!(near < 130.0, "came within {near}");
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Dragonfly(d) if d.state == FlyState::Loop));
    }
}
