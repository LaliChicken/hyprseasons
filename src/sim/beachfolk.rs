//! The beach folk: crabs scuttling sideways, a shy hermit crab, a seagull on
//! the window tops, turtle hatchlings racing for the sea, a sea otter floating
//! on its back and a fluffy seal pup.

use super::beach::{BALL_R, BeachSim, CASTLE_Y, Nest, WATER};
use super::core::{Body, BodyId, Support, World, ballistic, move_along};
use super::kinds::*;
use super::nightfolk::{perch_spot, update_owl};
use super::springfolk::{add_flyer, add_walker, sign};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{self, Sprites, beach as bs};
use std::f32::consts::TAU;

const WORD: (f32, f32, f32) = (1.0, 0.98, 0.94);
const fn scaled(e: [f32; 4]) -> [f32; 4] {
    let k = bs::S_BEACH;
    [e[0] * k, e[1] * k, e[2] * k, e[3] * k]
}
pub(crate) const CRAB_EXT: [f32; 4] = scaled([-19.0, -27.0, 38.0, 27.0]);
pub(crate) const HERMIT_EXT: [f32; 4] = scaled([-16.0, -25.0, 32.0, 25.0]);
pub(crate) const GULL_EXT: [f32; 4] =
    scaled([-bs::GULL_W / 2.0, -bs::GULL_H, bs::GULL_W, bs::GULL_H]);
pub(crate) const HATCH_EXT: [f32; 4] = scaled([-12.0, -15.0, 24.0, 15.0]);
pub(crate) const OTTER_EXT: [f32; 4] = scaled([-28.0, -22.0, 56.0, 26.0]);
pub(crate) const SEAL_EXT: [f32; 4] = scaled([-27.0, -31.0, 54.0, 31.0]);
/// Where the otter's waterline sits inside its sprite (from the bottom).
const OTTER_WL: f32 = 9.0 * bs::S_BEACH;
/// The sea surface the otter floats on.
fn sea_y(w: &World) -> f32 {
    w.h - WATER + 6.0
}

impl BeachSim {
    pub(super) fn spawn_folk(&mut self, w: &mut World, cfg: &Config, now: f64) {
        for k in 0..cfg.crabs as usize {
            let x = w.rng.range(80.0, (w.w - 80.0).max(81.0));
            let c = Crab {
                scheme: k % bs::CRAB_SCHEMES,
                state: CrabState::Rest,
                facing: w.rng.sign(),
                until: now + w.rng.range(1.0, 4.0) as f64,
                phase: w.rng.range(0.0, TAU),
                wave: false,
                castle: None,
            };
            add_walker(w, x, 10.0, Kind::Crab(c), CRAB_EXT);
        }
        if cfg.hermit_crab {
            let x = w.rng.range(120.0, (w.w - 120.0).max(121.0));
            let h = Hermit {
                state: HermitState::Walk,
                facing: w.rng.sign(),
                until: now + 8.0,
                rot: 0.0,
            };
            add_walker(w, x, 9.0, Kind::Hermit(h), HERMIT_EXT);
        }
        if cfg.seagull {
            let gull = Owl {
                state: OwlState::Perch,
                look: 0,
                next_blink: now + 2.0,
                blink_until: 0.0,
                hoo_until: 0.0,
                next_hoo: now + w.rng.range(25.0, 60.0) as f64,
                ruffle: 0.0,
                next_move: now + w.rng.range(60.0, 120.0) as f64,
                dest: None,
                dest_x: 0.0,
                from: (0.0, 0.0),
                fly_t: 0.0,
                fly_len: 1.0,
                last: None,
                hidden_since: None,
            };
            let x = w.rng.range(100.0, (w.w - 100.0).max(101.0));
            let id = add_walker(w, x, 14.0, Kind::Gull(gull), GULL_EXT);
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
        if cfg.otter {
            let x = w.rng.range(200.0, (w.w - 200.0).max(201.0));
            let o = Otter {
                home: x,
                phase: w.rng.range(0.0, TAU),
                facing: 1.0,
                spin_at: -1e9,
            };
            add_flyer(w, x, sea_y(w), Kind::Otter(o), OTTER_EXT);
        }
        if cfg.seal {
            let x = w.rng.range(200.0, (w.w - 200.0).max(201.0));
            let s = Seal {
                state: SealState::Rest,
                facing: w.rng.sign(),
                until: now + 3.0,
                awake_since: now,
                hop: 0.0,
            };
            add_walker(w, x, 14.0, Kind::Seal(s), SEAL_EXT);
        }
    }

    /// The nest hatches: a few little turtles pop out of the sand.
    pub(super) fn hatch(&mut self, w: &mut World, x: f32, n: usize, now: f64) {
        for k in 0..n {
            let t = Hatchling {
                state: HatchState::Waddle,
                facing: w.rng.sign(),
                speed: w.rng.range(14.0, 22.0),
                phase: w.rng.range(0.0, TAU),
                until: now + k as f64 * 0.6,
                born: now + k as f64 * 0.6,
                swim_at: 0.0,
            };
            let hx = x + w.rng.range(-8.0, 8.0);
            let id = add_flyer(w, hx, w.h - CASTLE_Y + 1.0, Kind::Hatchling(t), HATCH_EXT);
            if let Some(i) = w.body_index(id) {
                w.bodies[i].hidden = k > 0;
            }
        }
        log::info!("turtle hatchlings: {n}");
    }

    pub(super) fn folk(&mut self, w: &mut World, cfg: &Config, now: f64, dt: f32) {
        // a nest now and then
        let hatchlings = w
            .bodies
            .iter()
            .any(|b| matches!(b.kind, Kind::Hatchling(_)));
        if cfg.turtles && self.nest.is_none() && !hatchlings && now >= self.next_nest {
            self.next_nest = now + w.rng.range(150.0, 300.0) as f64;
            let x = w.rng.range(150.0, (w.w - 150.0).max(151.0));
            self.nest = Some(Nest {
                x,
                hatch_at: now + 9.0,
                n: cfg.hatchlings.min(8) as usize,
            });
        }
        let water: Vec<f32> = w.bodies.iter().map(|b| self.water_line(w, b.x)).collect();
        let castles: Vec<(BodyId, f32, f32)> = w
            .bodies
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::Castle(c) if !b.hidden && c.crumble.is_none() => Some((b.id, b.x, c.stage)),
                _ => None,
            })
            .collect();
        let big = self.big_wave_on(now);
        let mut pokes = vec![];
        let mut splashes = vec![];
        let mut seals = vec![];
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            let wl = water[i];
            match &mut kind {
                Kind::Crab(c) => {
                    if let Some(id) = update_crab(&mut b, c, w, wl, &castles, now, dt) {
                        pokes.push(id);
                    }
                }
                Kind::Hermit(h) => update_hermit(&mut b, h, w, wl, big, now, dt),
                Kind::Gull(o) => update_owl(&mut b, o, w, now, dt, 0.25),
                Kind::Hatchling(t) => {
                    if update_hatchling(&mut b, t, w, now, dt) {
                        splashes.push((b.x, b.y));
                    }
                }
                Kind::Otter(o) => update_otter(&mut b, o, w, now),
                Kind::Seal(s) => {
                    update_seal(&mut b, s, w, now, dt);
                    if s.state == SealState::Flop && b.support.is_some() {
                        seals.push((b.x, b.y, s.facing));
                    }
                }
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
        for id in pokes {
            self.crumble(w, id, now);
        }
        for (x, y) in splashes {
            self.splash(w, x, y, 5, now);
        }
        // a seal flopping into the beach ball noses it along
        for (sx, sy, facing) in seals {
            for b in w.bodies.iter_mut() {
                if matches!(b.kind, Kind::BeachBall(_))
                    && b.support.is_some()
                    && !b.dragging
                    && (b.y - sy).abs() < 4.0
                    && (b.x - (sx + facing * 26.0)).abs() < BALL_R + 4.0
                {
                    b.vx = facing * 160.0;
                    b.vy = -280.0;
                    b.support = None;
                    b.fixed = true;
                    if let Kind::BeachBall(bb) = &mut b.kind {
                        bb.spin = b.vx / BALL_R;
                    }
                }
            }
        }
    }

    pub(super) fn folk_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let grounded = w.bodies[i].support.is_some();
        let mut hop = None;
        match &mut w.bodies[i].kind {
            Kind::Crab(c) => {
                c.state = CrabState::Snap;
                c.until = now + 1.0;
                if grounded {
                    hop = Some((x, 24.0));
                }
            }
            Kind::Hermit(h) => {
                if matches!(
                    h.state,
                    HermitState::Walk | HermitState::Rest | HermitState::Peek
                ) {
                    h.state = HermitState::Roll;
                    h.until = now + 1.4;
                }
            }
            Kind::Gull(o) => {
                o.hoo_until = now + 1.2;
                o.ruffle = 1.0;
            }
            Kind::Hatchling(t) => {
                if t.state != HatchState::Swim {
                    t.state = HatchState::Pause;
                    t.until = now + 1.5;
                    w.sparkle(x, y - 10.0, 4.0, 6);
                }
            }
            Kind::Otter(o) => o.spin_at = now,
            Kind::Seal(s) => {
                s.state = SealState::Clap;
                s.until = now + 1.8;
                s.awake_since = now;
            }
            _ => {}
        }
        if let Some((tx, h)) = hop {
            ballistic(&mut w.bodies[i], tx, y, h);
        }
    }

    pub(super) fn draw_folk(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let mut words: Vec<(&'static str, f32, f32, f32)> = vec![];
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            match &b.kind {
                Kind::Crab(c) => {
                    let flip = (t * 9.0 + c.phase) as i64 % 2 == 0;
                    let pose = match c.state {
                        _ if b.support.is_none() => "up",
                        CrabState::Snap => "snap",
                        CrabState::Flee => {
                            if flip {
                                "up"
                            } else {
                                "walk2"
                            }
                        }
                        CrabState::Poke => {
                            if (t * 5.0) as i64 % 2 == 0 {
                                "poke"
                            } else {
                                "rest"
                            }
                        }
                        _ if c.wave => {
                            if (t * 3.0 + c.phase) as i64 % 2 == 0 {
                                "wave1"
                            } else {
                                "wave2"
                            }
                        }
                        CrabState::Scuttle if flip => "walk1",
                        CrabState::Scuttle => "walk2",
                        _ => "rest",
                    };
                    let sc = c.scheme;
                    let reg = sp_.get(&format!("crab:{pose}:{sc}"), || bs::crab(pose, sc));
                    let bob = if c.state == CrabState::Scuttle && flip {
                        -0.8
                    } else {
                        0.0
                    };
                    f.front.push(Inst::natural(
                        &reg,
                        b.x - reg.w / 2.0,
                        b.y - reg.h + 1.5 + bob,
                    ));
                    if c.state == CrabState::Snap {
                        words.push(("snip!", b.x, b.y - 42.0, 1.0));
                    }
                }
                Kind::Hermit(h) => {
                    let pose = match h.state {
                        HermitState::Hide | HermitState::Roll => "hide",
                        HermitState::Peek => "peek",
                        HermitState::Walk if (t * 4.0) as i64 % 2 == 0 => "walk1",
                        HermitState::Walk => "walk2",
                        HermitState::Rest => "rest",
                    };
                    let fc = h.facing;
                    let reg = sp_.get(&format!("hermit:{pose}:{fc}"), || bs::hermit(pose, fc));
                    // spins round the middle of its shell when rolling
                    let (ox, oy) = (13.0 * bs::S_BEACH, 11.0 * bs::S_BEACH);
                    let px = if fc > 0.0 { ox } else { reg.w - ox };
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x - reg.w / 2.0 + px,
                        b.y + 1.5 - oy,
                        -px,
                        -(reg.h - oy),
                        reg.w,
                        reg.h,
                        h.rot,
                    ));
                    if h.state == HermitState::Roll {
                        words.push(("wheee!", b.x, b.y - 40.0, 1.0));
                    }
                }
                Kind::Gull(o) => {
                    let pose = if o.state == OwlState::Fly {
                        if (t * 6.0) as i64 % 2 == 0 {
                            "fly1"
                        } else {
                            "fly2"
                        }
                    } else if now < o.hoo_until {
                        "squawk"
                    } else if now < o.blink_until {
                        "blink"
                    } else {
                        "perch"
                    };
                    let look = o.look;
                    let reg = sp_.get(&format!("gull:{pose}:{look}"), || bs::gull(pose, look));
                    let s = 1.0 + o.ruffle * 0.08 * (t * 28.0).sin();
                    let bob = if o.state == OwlState::Fly {
                        (t * 12.0).sin() * 1.5
                    } else if (t * 0.7) as i64 % 5 == 0 {
                        // a little head bob now and then
                        ((t * 8.0).sin() * 1.2).max(0.0)
                    } else {
                        0.0
                    };
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y + bob,
                        -reg.w * s / 2.0,
                        -reg.h * s,
                        reg.w * s,
                        reg.h * s,
                        0.0,
                    ));
                    if now < o.hoo_until {
                        words.push((
                            "squawk!",
                            b.x + 24.0,
                            b.y - bs::GULL_H * bs::S_BEACH - 12.0,
                            1.0,
                        ));
                    }
                }
                Kind::Hatchling(h) => {
                    let swim = h.state == HatchState::Swim;
                    let fast = if swim { 5.0 } else { 7.0 };
                    let k = if (t * fast + h.phase) as i64 % 2 == 0 {
                        1
                    } else {
                        2
                    };
                    let moving = h.state != HatchState::Pause;
                    let k = if moving { k } else { 1 };
                    let pose = if swim {
                        ["swim1", "swim2"][k - 1]
                    } else {
                        ["walk1", "walk2"][k - 1]
                    };
                    let fc = h.facing;
                    let reg = sp_.get(&format!("hatch:{pose}:{fc}"), || bs::hatchling(pose, fc));
                    let a = if swim {
                        (1.0 - (now - h.swim_at) as f32 / 3.0).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let wob = if moving && !swim {
                        (t * 14.0 + h.phase).sin() * 0.08
                    } else {
                        0.0
                    };
                    f.front.push(
                        Inst::pivot(
                            &reg,
                            b.x,
                            b.y + 1.5,
                            -reg.w / 2.0,
                            -reg.h,
                            reg.w,
                            reg.h,
                            wob,
                        )
                        .alpha(a),
                    );
                }
                Kind::Otter(o) => {
                    let age = (now - o.spin_at) as f32;
                    let tapping = ((t * 0.16 + o.phase).fract()) < 0.22;
                    let pose = if age < 0.9 {
                        if (age * 6.0) as i64 % 2 == 0 {
                            "spin"
                        } else {
                            "float"
                        }
                    } else if age < 2.8 {
                        "paws"
                    } else if tapping && (t * 5.0) as i64 % 2 == 0 {
                        "tap"
                    } else {
                        "float"
                    };
                    let reg = sp_.get(&format!("otter:{pose}"), || bs::otter(pose));
                    let mut inst = Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + OTTER_WL);
                    if o.facing < 0.0 {
                        inst = inst.flipped();
                    }
                    f.front.push(inst);
                    if (0.9..2.8).contains(&age) {
                        words.push(("hi!", b.x + o.facing * 14.0, b.y - 44.0, 1.0));
                    }
                }
                Kind::Seal(s) => {
                    let pose = match s.state {
                        _ if b.support.is_none() => "hop1",
                        SealState::Nap => "nap",
                        SealState::Roll => "roll",
                        SealState::Clap if (t * 8.0) as i64 % 2 == 0 => "clap1",
                        SealState::Clap => "clap2",
                        SealState::Flop if s.hop.fract() < 0.5 => "hop1",
                        SealState::Flop => "hop2",
                        SealState::Rest => "rest",
                    };
                    let fc = s.facing;
                    let reg = sp_.get(&format!("seal:{pose}:{fc}"), || bs::seal(pose, fc));
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + 1.5));
                    match s.state {
                        SealState::Clap => words.push(("arf!", b.x + fc * 22.0, b.y - 50.0, 1.0)),
                        SealState::Nap => {
                            for (i, size) in [9.0f32, 11.0, 13.0].iter().enumerate() {
                                let ph = ((now * 0.5 + i as f64 / 3.0) % 1.0) as f32;
                                words.push((
                                    ["z", "z", "Z"][i],
                                    b.x + fc * 18.0 + ph * 16.0 + i as f32 * 4.0,
                                    b.y - 34.0 - ph * 30.0,
                                    (1.0 - ph) * size / 13.0,
                                ));
                            }
                        }
                        _ => {}
                    }
                }
                Kind::BeachBall(bb) => {
                    let reg = sp_.get("beach-ball", bs::beach_ball);
                    let d = BALL_R * 2.0 + 2.0;
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y - BALL_R,
                        -d / 2.0,
                        -d / 2.0,
                        d,
                        d,
                        bb.rot,
                    ));
                }
                _ => {}
            }
        }
        for (txt, x, y, a) in words {
            let reg = sp_.get(&format!("bword:{txt}"), || {
                sprites::text::word(txt, 12.0, WORD)
            });
            f.front
                .push(Inst::natural(&reg, x - reg.w / 2.0, y).alpha(a));
        }
    }
}

// ───────────── crabs ─────────────

/// Returns a sandcastle it has finished poking down.
fn update_crab(
    b: &mut Body,
    c: &mut Crab,
    w: &mut World,
    water: f32,
    castles: &[(BodyId, f32, f32)],
    now: f64,
    dt: f32,
) -> Option<BodyId> {
    if b.dragging {
        c.state = CrabState::Rest;
        c.until = now + 1.0;
        return None;
    }
    b.support.as_ref()?;
    if c.state == CrabState::Snap && now > c.until {
        c.state = CrabState::Rest;
        c.until = now + 1.5;
    }
    let busy = matches!(c.state, CrabState::Flee | CrabState::Snap | CrabState::Poke);
    c.wave = !busy
        && w.cursor_now
            .is_some_and(|p| (p.0 - b.x).abs() < 140.0 && p.1 > b.y - 170.0 && p.1 < b.y + 20.0);
    // the foam reaches its toes: run!
    let on_sand = matches!(b.support, Some(Support::Ground));
    if on_sand && water < b.y + 0.5 && !matches!(c.state, CrabState::Flee | CrabState::Snap) {
        c.state = CrabState::Flee;
        c.until = now + 1.1;
        c.castle = None;
        if w.rng.chance(0.5) {
            c.facing = -c.facing;
        }
    }
    match c.state {
        CrabState::Flee => {
            if !move_along(w, b, c.facing * 150.0 * dt, 24.0, 0.3) {
                c.facing = -c.facing;
            }
            if now > c.until {
                c.state = CrabState::Rest;
                c.until = now + w.rng.range(1.0, 3.0) as f64;
            }
        }
        CrabState::Scuttle => {
            if !move_along(w, b, c.facing * 40.0 * dt, 24.0, 0.15) {
                c.facing = -c.facing;
            }
            if on_sand
                && let Some(&(id, _, _)) = castles
                    .iter()
                    .find(|k| (k.1 - b.x).abs() < 26.0 && k.2 >= 2.0)
                && w.rng.chance(dt * 0.12)
            {
                c.state = CrabState::Poke;
                c.until = now + 1.6;
                c.castle = Some(id);
                return None;
            }
            if now > c.until {
                c.state = CrabState::Rest;
                c.until = now + w.rng.range(1.5, 4.5) as f64;
            }
        }
        CrabState::Rest => {
            if now > c.until {
                c.state = CrabState::Scuttle;
                c.until = now + w.rng.range(3.0, 9.0) as f64;
                if w.rng.chance(0.45) {
                    c.facing = -c.facing;
                }
            }
        }
        CrabState::Poke => {
            if now > c.until {
                c.state = CrabState::Scuttle;
                c.until = now + w.rng.range(2.0, 4.0) as f64;
                return c.castle.take();
            }
        }
        CrabState::Snap => {}
    }
    None
}

// ───────────── hermit crab ─────────────

fn update_hermit(
    b: &mut Body,
    h: &mut Hermit,
    w: &mut World,
    water: f32,
    big: bool,
    now: f64,
    dt: f32,
) {
    if b.dragging {
        h.state = HermitState::Hide;
        h.until = now + 1.5;
        h.rot = 0.0;
        return;
    }
    if b.support.is_none() {
        return;
    }
    // tumbled by a big wave
    if big && water < b.y - 1.0 && h.state != HermitState::Roll {
        h.state = HermitState::Roll;
        h.until = now + 1.6;
        h.facing = w.rng.sign();
    }
    if h.state == HermitState::Roll {
        h.rot += h.facing * 7.0 * dt;
        if !move_along(w, b, h.facing * 48.0 * dt, 24.0, 0.0) {
            h.facing = -h.facing;
        }
        if now > h.until {
            h.state = HermitState::Hide;
            h.until = now + 1.5;
            h.rot = 0.0;
        }
        return;
    }
    let near = w
        .cursor_now
        .is_some_and(|p| (p.0 - b.x).abs() < 90.0 && p.1 > b.y - 110.0 && p.1 < b.y + 30.0);
    if near {
        if h.state != HermitState::Hide {
            h.state = HermitState::Hide;
        }
        h.until = now + 2.0;
        return;
    }
    match h.state {
        HermitState::Hide => {
            if now > h.until {
                h.state = HermitState::Peek;
                h.until = now + 1.5;
            }
        }
        HermitState::Peek => {
            if now > h.until {
                h.state = HermitState::Walk;
                h.until = now + w.rng.range(6.0, 14.0) as f64;
            }
        }
        HermitState::Walk => {
            if !move_along(w, b, h.facing * 13.0 * dt, 24.0, 0.0) {
                h.facing = -h.facing;
            }
            if now > h.until {
                h.state = HermitState::Rest;
                h.until = now + w.rng.range(3.0, 8.0) as f64;
            }
        }
        HermitState::Rest => {
            if now > h.until {
                h.state = HermitState::Walk;
                h.until = now + w.rng.range(6.0, 14.0) as f64;
                if w.rng.chance(0.4) {
                    h.facing = -h.facing;
                }
            }
        }
        HermitState::Roll => {}
    }
}

// ───────────── turtle hatchlings ─────────────

/// Returns true the moment it reaches the water.
fn update_hatchling(b: &mut Body, t: &mut Hatchling, w: &mut World, now: f64, dt: f32) -> bool {
    let sea = w.h - 5.0;
    let top = w.h - CASTLE_Y + 1.0;
    if now < t.born {
        b.hidden = true;
        return false;
    }
    b.hidden = false;
    if b.dragging {
        t.state = HatchState::Pause;
        t.until = now + 0.8;
        return false;
    }
    if b.y < top - 1.0 && t.state != HatchState::Swim {
        // dropped from up high: patter back down to the sand
        b.y = (b.y + 420.0 * dt).min(top);
        return false;
    }
    match t.state {
        HatchState::Swim => {
            b.x += t.facing * t.speed * 1.6 * dt;
            b.y = sea + (now as f32 * 3.0 + t.phase).sin() * 0.8;
            if now - t.swim_at > 3.0 {
                b.gone = true;
            }
            false
        }
        HatchState::Pause => {
            let near = w
                .cursor_now
                .is_some_and(|p| (p.0 - b.x).abs() < 40.0 && (p.1 - b.y).abs() < 45.0);
            if near {
                t.until = t.until.max(now + 0.5);
            }
            if now > t.until {
                t.state = HatchState::Waddle;
            }
            false
        }
        HatchState::Waddle => {
            let near = w
                .cursor_now
                .is_some_and(|p| (p.0 - b.x).abs() < 40.0 && (p.1 - b.y).abs() < 45.0);
            if near {
                t.state = HatchState::Pause;
                t.until = now + 0.5;
                return false;
            }
            b.x = (b.x + t.facing * t.speed * 0.7 * dt).clamp(20.0, (w.w - 20.0).max(21.0));
            b.y += t.speed * 0.4 * dt;
            if b.y >= sea {
                b.y = sea;
                t.state = HatchState::Swim;
                t.swim_at = now;
                return true;
            }
            false
        }
    }
}

// ───────────── sea otter ─────────────

fn update_otter(b: &mut Body, o: &mut Otter, w: &mut World, now: f64) {
    if b.dragging {
        o.home = b.x;
        o.phase = -(now as f32 * 0.05);
        return;
    }
    let t = now as f32;
    let nx = o.home + (t * 0.05 + o.phase).sin() * 140.0;
    let nx = nx.clamp(30.0, (w.w - 30.0).max(31.0));
    if (nx - b.x).abs() > 0.01 {
        o.facing = sign(nx - b.x);
    }
    b.x = nx;
    b.y = sea_y(w) + (t * 1.6 + o.phase).sin() * 1.5;
}

// ───────────── seal pup ─────────────

fn update_seal(b: &mut Body, s: &mut Seal, w: &mut World, now: f64, dt: f32) {
    if b.dragging {
        s.state = SealState::Rest;
        s.until = now + 2.0;
        s.awake_since = now;
        return;
    }
    if b.support.is_none() {
        return;
    }
    let pet = w
        .cursor_rest
        .is_some_and(|c| (c.0 - b.x).abs() < 32.0 && c.1 > b.y - 38.0 && c.1 < b.y + 8.0);
    match s.state {
        SealState::Nap | SealState::Rest | SealState::Flop if pet => {
            s.state = SealState::Roll;
            s.awake_since = now;
            return;
        }
        SealState::Nap => return,
        SealState::Roll => {
            if !pet {
                s.state = SealState::Rest;
                s.until = now + 2.0;
                s.awake_since = now;
            }
            return;
        }
        SealState::Clap => {
            if now > s.until {
                s.state = SealState::Rest;
                s.until = now + 2.0;
            }
            return;
        }
        _ => {}
    }
    if now - s.awake_since > 80.0 && w.rng.chance(dt * 0.04) {
        s.state = SealState::Nap;
        return;
    }
    match s.state {
        SealState::Flop => {
            s.hop += dt * 2.2;
            if s.hop.fract() < 0.5 && !move_along(w, b, s.facing * 55.0 * dt, 30.0, 0.0) {
                s.facing = -s.facing;
            }
            if now > s.until {
                s.state = SealState::Rest;
                s.until = now + w.rng.range(3.0, 7.0) as f64;
            }
        }
        _ => {
            if now > s.until {
                s.state = SealState::Flop;
                s.hop = 0.0;
                s.until = now + w.rng.range(3.0, 8.0) as f64;
                if w.rng.chance(0.4) {
                    s.facing = -s.facing;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::beach::FLOOR;
    use super::super::beach::tests::{run, setup};
    use super::*;

    fn find(w: &World, f: impl Fn(&Kind) -> bool) -> BodyId {
        w.bodies.iter().find(|b| f(&b.kind)).unwrap().id
    }

    fn body(w: &World, id: BodyId) -> &Body {
        &w.bodies[w.body_index(id).unwrap()]
    }

    #[test]
    fn walkers_stand_on_the_sand() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.crabs = 1;
        cfg.seal = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.5);
        for id in [
            find(&w, |k| matches!(k, Kind::Crab(_))),
            find(&w, |k| matches!(k, Kind::Seal(_))),
        ] {
            assert!((body(&w, id).y - (w.h - FLOOR)).abs() < 0.5);
        }
    }

    #[test]
    fn crab_runs_from_the_foam_and_snaps_when_clicked() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.crabs = 1;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Crab(_)));
        let state = |w: &World| match &body(w, id).kind {
            Kind::Crab(c) => c.state,
            _ => unreachable!(),
        };
        // walk sideways for a bit
        let i = w.body_index(id).unwrap();
        w.bodies[i].x = 1700.0;
        if let Kind::Crab(c) = &mut w.bodies[i].kind {
            c.state = CrabState::Scuttle;
            c.until = t + 30.0;
        }
        for sw in s.swashes.iter_mut() {
            sw.amp = 0.0;
        }
        let x0 = body(&w, id).x;
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert!((body(&w, id).x - x0).abs() > 10.0, "scuttles");
        assert!(
            (body(&w, id).y - (w.h - FLOOR)).abs() < 0.5,
            "sideways only"
        );
        // a big wave washes over its toes
        s.big_wave(&mut w, t);
        let mut fled = false;
        for _ in 0..(60 * 4) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            fled |= state(&w) == CrabState::Flee;
        }
        assert!(fled);
        run(&mut w, &mut s, &cfg, &mut t, 6.0);
        s.on_click(&mut w, id, t);
        assert_eq!(state(&w), CrabState::Snap);
        assert!(body(&w, id).support.is_none(), "hops");
    }

    #[test]
    fn hermit_crab_hides_when_the_cursor_comes_near() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.hermit_crab = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Hermit(_)));
        let state = |w: &World| match &body(w, id).kind {
            Kind::Hermit(h) => h.state,
            _ => unreachable!(),
        };
        let b = body(&w, id);
        w.cursor_now = Some((b.x + 40.0, b.y - 30.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert_eq!(state(&w), HermitState::Hide);
        w.cursor_now = None;
        run(&mut w, &mut s, &cfg, &mut t, 2.5);
        assert_eq!(state(&w), HermitState::Peek);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert_eq!(state(&w), HermitState::Walk);
        s.on_click(&mut w, id, t);
        assert_eq!(state(&w), HermitState::Roll);
    }

    #[test]
    fn seagull_perches_rides_its_window_and_moves_when_it_closes() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.seagull = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Gull(_)));
        assert!(matches!(body(&w, id).support, Some(Support::Win(..))));
        assert!((body(&w, id).y - 300.0).abs() < 0.5);
        // the window is dragged a little: the gull rides along
        let x0 = body(&w, id).x;
        w.wins[0].left += 30.0;
        w.wins[0].right += 30.0;
        w.wins[0].base += 20.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!((body(&w, id).x - (x0 + 30.0)).abs() < 0.5);
        assert!((body(&w, id).y - 320.0).abs() < 0.5);
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Gull(o) if o.hoo_until > t));
        w.wins.clear();
        w.alive.clear();
        w.piles.clear();
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        let b = body(&w, id);
        assert_eq!(b.support, Some(Support::Ground));
        assert!((b.y - (w.h - FLOOR)).abs() < 0.5);
    }

    #[test]
    fn hatchlings_reach_the_water_and_swim_away() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.turtles = true;
        cfg.hatchlings = 3;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        s.next_nest = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(s.nest.is_some());
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        assert!(s.nest.is_none());
        let n = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Hatchling(_)))
            .count();
        assert_eq!(n, 3);
        // hovering over one makes it stop
        let id = find(&w, |k| matches!(k, Kind::Hatchling(_)));
        let b = body(&w, id);
        w.cursor_now = Some((b.x, b.y - 8.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.2);
        assert!(matches!(&body(&w, id).kind, Kind::Hatchling(h) if h.state == HatchState::Pause));
        w.cursor_now = None;
        run(&mut w, &mut s, &cfg, &mut t, 30.0);
        assert!(
            !w.bodies
                .iter()
                .any(|b| matches!(b.kind, Kind::Hatchling(_))),
            "all off to sea"
        );
    }

    #[test]
    fn otter_floats_in_the_sea_and_seal_claps() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.otter = true;
        cfg.seal = true;
        let mut t = 0.0;
        for _ in 0..20 {
            run(&mut w, &mut s, &cfg, &mut t, 3.0);
            let id = find(&w, |k| matches!(k, Kind::Otter(_)));
            assert!(body(&w, id).y > w.h - WATER, "in the water");
        }
        let id = find(&w, |k| matches!(k, Kind::Seal(_)));
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Seal(s) if s.state == SealState::Clap));
        run(&mut w, &mut s, &cfg, &mut t, 2.5);
        let b = body(&w, id);
        w.cursor_rest = Some((b.x, b.y - 12.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(matches!(&body(&w, id).kind, Kind::Seal(s) if s.state == SealState::Roll));
    }
}
