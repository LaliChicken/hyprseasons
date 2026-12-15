//! The reef folk: a singing whale, schools of fish, smiling jellyfish, a
//! clownfish family in their anemone, an octopus on the window tops,
//! seahorses, a sea turtle and a manta ray gliding by behind the windows.

use super::Event;
use super::core::{Body, BodyId, Support, World};
use super::kinds::*;
use super::nightfolk::{perch_spot, update_owl};
use super::reef::{Bit, FLOOR, Fish, Manta, ReefSim, SONG, School};
use super::springfolk::{add_flyer, add_walker};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{self, Sprites, night as nt, reef as rs};
use std::f32::consts::TAU;

const WORD: (f32, f32, f32) = (1.0, 0.99, 0.95);
// the swimmers' (x, y) is their middle; everyone else's is their feet
const fn scaled(e: [f32; 4]) -> [f32; 4] {
    let k = rs::S_REEF;
    [e[0] * k, e[1] * k, e[2] * k, e[3] * k]
}
pub(crate) const WHALE_EXT: [f32; 4] = scaled([-66.0, -32.0, 142.0, 66.0]);
pub(crate) const TURTLE_EXT: [f32; 4] = scaled([-34.0, -22.0, 68.0, 44.0]);
pub(crate) const JELLY_EXT: [f32; 4] = scaled([-21.0, -58.0, 42.0, 48.0]);
pub(crate) const OCTO_EXT: [f32; 4] =
    scaled([-rs::OCTO_W / 2.0, -rs::OCTO_H, rs::OCTO_W, rs::OCTO_H]);
/// A fast cursor scatters fish this close to it.
const SCATTER: f32 = 190.0;
/// One beat of a jellyfish's bell, in seconds.
const PULSE: f32 = 2.3;

/// 0..1: how hard a jellyfish is squeezing its bell right now.
fn squeeze(t: f32, phase: f32) -> f32 {
    let u = (t / PULSE + phase).fract();
    if u < 0.38 {
        (u / 0.38 * std::f32::consts::PI).sin()
    } else {
        0.0
    }
}

impl ReefSim {
    pub(super) fn spawn_folk(&mut self, w: &mut World, cfg: &Config, now: f64) {
        for k in 0..cfg.fish_schools as usize {
            let y = w.rng.range(0.2, 0.75) * w.h;
            let dir = w.rng.sign();
            let x = w.rng.range(0.15, 0.85) * w.w;
            let n = 6 + w.rng.below(4);
            let fish = (0..n)
                .map(|i| {
                    // a loose ellipse, the leader out in front
                    let a = w.rng.range(0.0, TAU);
                    let r = if i == 0 { 0.0 } else { w.rng.range(0.35, 1.0) };
                    let ox = if i == 0 { 74.0 } else { a.cos() * r * 66.0 };
                    let oy = a.sin() * r * 36.0;
                    Fish {
                        ox,
                        oy,
                        x: x + ox * dir,
                        y: y + oy,
                        vx: 0.0,
                        vy: 0.0,
                        phase: w.rng.range(0.0, TAU),
                    }
                })
                .collect();
            self.schools.push(School {
                x,
                y,
                base_y: y,
                dir,
                speed: w.rng.range(38.0, 60.0),
                phase: w.rng.range(0.0, TAU),
                scheme: k % rs::FISH_SCHEMES,
                scared_until: 0.0,
                fish,
            });
        }
        for k in 0..cfg.jellyfish as usize {
            let x = w.rng.range(60.0, (w.w - 60.0).max(61.0));
            let y = w.rng.range(0.25, 0.8) * w.h;
            let j = Jelly {
                scheme: k % rs::JELLY_SCHEMES,
                phase: w.rng.range(0.0, 1.0),
                rising: w.rng.chance(0.6),
                vx: 0.0,
                vy: 0.0,
                glow: 0.0,
                boing_at: -1e9,
            };
            add_flyer(w, x, y, Kind::Jelly(j), JELLY_EXT);
        }
        if cfg.octopus {
            let (hoo, mv) = (w.rng.range(25.0, 60.0), w.rng.range(60.0, 120.0));
            let o = Octopus {
                perch: Owl::perched(now, hoo as f64, mv as f64),
                scheme: w.rng.below(rs::OCTO_SCHEMES),
                ink_at: -1e9,
            };
            let x = w.rng.range(100.0, (w.w - 100.0).max(101.0));
            let id = add_walker(w, x, 14.0, Kind::Octopus(o), OCTO_EXT);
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
        self.next_turtle = now + w.rng.range(15.0, 50.0) as f64;
        self.next_manta = now + w.rng.range(20.0, 70.0) as f64;
    }

    /// The cursor rushed past `at`: fish scatter and the clownfish hide.
    pub(super) fn startle(&mut self, at: (f32, f32), now: f64) {
        for s in &mut self.schools {
            for f in &mut s.fish {
                let (dx, dy) = (f.x - at.0, f.y - at.1);
                let d = (dx * dx + dy * dy).sqrt().max(1.0);
                if d < SCATTER {
                    let k = 130.0 * (1.2 - d / SCATTER);
                    f.vx = (f.vx + dx / d * k).clamp(-430.0, 430.0);
                    f.vy = (f.vy + dy / d * k).clamp(-330.0, 330.0);
                    s.scared_until = now + 1.5;
                }
            }
        }
        if let Some(x) = self.anemone
            && (x - at.0).abs() < 230.0
            && self.floor_y - at.1 < 280.0
        {
            self.shy_until = now + 2.6;
        }
    }

    pub(super) fn folk(&mut self, w: &mut World, cfg: &Config, now: f64, dt: f32) {
        let t = now as f32;
        self.floor_y = w.h - FLOOR;
        // visitors
        let turtle = w.bodies.iter().any(|b| matches!(b.kind, Kind::Turtle(_)));
        if cfg.sea_turtle && !turtle && now >= self.next_turtle {
            self.next_turtle = now + w.rng.range(110.0, 240.0) as f64;
            let s = Swimmer {
                dir: w.rng.sign(),
                speed: 52.0,
                base_y: w.rng.range(0.35, 0.75) * w.h,
                phase: w.rng.range(0.0, TAU),
                joy_until: 0.0,
                petted: false,
                next_puff: now + 3.0,
            };
            self.launch(w, Kind::Turtle(s));
        }
        match &mut self.manta {
            Some(m) => {
                m.x += m.dir * 66.0 * dt;
                m.y += (t * 0.4 + m.phase).sin() * 9.0 * dt;
                if m.x < -(rs::MANTA_W * rs::S_REEF) || m.x > w.w + (rs::MANTA_W * rs::S_REEF) {
                    self.manta = None;
                    self.next_manta = now + w.rng.range(90.0, 200.0) as f64;
                }
            }
            None if cfg.manta && now >= self.next_manta => {
                let dir = w.rng.sign();
                self.manta = Some(Manta {
                    x: if dir > 0.0 {
                        -(rs::MANTA_W * rs::S_REEF) * 0.9
                    } else {
                        w.w + (rs::MANTA_W * rs::S_REEF) * 0.9
                    },
                    y: w.rng.range(0.15, 0.7) * w.h,
                    dir,
                    phase: w.rng.range(0.0, TAU),
                });
            }
            None => {}
        }
        self.step_schools(w, now, dt);
        for c in &mut self.clowns {
            c.hide = if now < self.shy_until {
                (c.hide + 7.0 * dt).min(1.0)
            } else {
                (c.hide - 0.8 * dt).max(0.0)
            };
        }
        for h in &mut self.horses {
            let near = w
                .cursor_now
                .is_some_and(|c| (c.0 - h.x).abs() < 26.0 && c.1 > w.h - 86.0);
            let goal = if near { 1.0 } else { 0.0 };
            h.joy += (goal - h.joy) * (6.0 * dt).min(1.0);
        }
        // bodies
        let mut floats: Vec<(Bit, f32, f32)> = vec![];
        let mut puffs: Vec<(f32, f32)> = vec![];
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Whale(s) => {
                    let singing = now < s.joy_until;
                    update_swimmer(&mut b, s, w, now, dt, rs::WHALE_W * rs::S_REEF, 12.0);
                    if singing && w.rng.chance(dt * 3.2) {
                        floats.push((Bit::Note, b.x + s.dir * 58.0, b.y - 26.0));
                    }
                    if now > s.next_puff {
                        s.next_puff = now + w.rng.range(5.0, 11.0) as f64;
                        puffs.push((b.x + s.dir * 34.0, b.y - 36.0));
                    }
                }
                Kind::Turtle(s) => {
                    s.petted = !b.dragging
                        && w.cursor_rest.is_some_and(|c| {
                            (c.0 - b.x).abs() < rs::TURTLE_W * rs::S_REEF / 2.0 + 8.0
                                && (c.1 - b.y).abs() < rs::TURTLE_H * rs::S_REEF / 2.0 + 8.0
                        });
                    if s.petted {
                        s.joy_until = now + 0.6;
                    }
                    if now < s.joy_until && now > s.next_puff {
                        s.next_puff = now + 0.7;
                        floats.push((Bit::Heart, b.x + s.dir * 24.0, b.y - 24.0));
                    }
                    update_swimmer(&mut b, s, w, now, dt, rs::TURTLE_W * rs::S_REEF, 16.0);
                }
                Kind::Jelly(j) => update_jelly(&mut b, j, w, t, dt),
                Kind::Octopus(o) => update_owl(&mut b, &mut o.perch, w, now, dt, 0.2),
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
        for (what, x, y) in floats {
            self.float(w, what, x, y);
        }
        for (x, y) in puffs {
            self.burst(w, x, y, 4);
        }
    }

    fn step_schools(&mut self, w: &mut World, now: f64, dt: f32) {
        let t = now as f32;
        for s in &mut self.schools {
            let calm = now > s.scared_until;
            s.x += s.dir * s.speed * dt;
            // glide towards their depth, so a new one never strings them out
            let goal = s.base_y + (t * 0.23 + s.phase).sin() * 46.0;
            let goal = goal.clamp(70.0, w.h - 110.0);
            s.y += ((goal - s.y) * 0.5).clamp(-26.0, 26.0) * dt;
            let margin = (w.w * 0.12).min(170.0);
            if (s.x < margin && s.dir < 0.0) || (s.x > w.w - margin && s.dir > 0.0) {
                s.dir = -s.dir; // the whole school wheels round
                s.base_y = w.rng.range(0.2, 0.75) * w.h;
            }
            let (pull, damp) = if calm { (3.2, 2.6) } else { (0.5, 1.2) };
            for f in &mut s.fish {
                let tx = s.x + f.ox * s.dir + (t * 0.8 + f.phase).sin() * 7.0;
                let ty = s.y + f.oy + (t * 1.1 + f.phase * 1.7).cos() * 6.0;
                let (ax, ay) = (
                    ((tx - f.x) * pull).clamp(-420.0, 420.0),
                    ((ty - f.y) * pull).clamp(-110.0, 110.0),
                );
                f.vx += (ax - (f.vx - s.dir * s.speed) * damp) * dt;
                f.vy += (ay - f.vy * damp) * dt;
                f.x += f.vx * dt;
                f.y = (f.y + f.vy * dt).clamp(12.0, w.h - 46.0);
            }
        }
    }

    pub(super) fn folk_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let away = match w.cursor_now {
            Some(c) if (x - c.0).abs() > 1.0 => (x - c.0).signum(),
            _ => w.rng.sign(),
        };
        match &mut w.bodies[i].kind {
            Kind::Whale(s) => {
                if now >= s.joy_until {
                    s.joy_until = now + SONG;
                    let d = s.dir;
                    w.events.push(Event::WhaleSong);
                    self.float(w, Bit::Note, x + d * 58.0, y - 26.0);
                    self.burst(w, x + d * 34.0, y - 36.0, 14);
                }
            }
            Kind::Turtle(s) => s.joy_until = now + 2.0,
            Kind::Jelly(j) => {
                j.boing_at = now;
                j.vx = away * 250.0;
                j.vy = -150.0;
                self.burst(w, x, y - 10.0, 4);
            }
            Kind::Octopus(o) => {
                o.scheme = (o.scheme + 1) % rs::OCTO_SCHEMES;
                o.ink_at = now;
                o.perch.ruffle = 1.0;
                self.squirt(w, x, y - 14.0);
            }
            _ => {}
        }
    }

    pub(super) fn draw_folk(&self, w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let t = now as f32;
        let mut words: Vec<(&'static str, f32, f32)> = vec![];
        let floor = w.h - FLOOR + 3.0;
        // seahorses holding on to their corals
        for h in &self.horses {
            let (happy, sc) = (h.joy > 0.5, h.scheme);
            let reg = sp_.get(&format!("horse:{sc}:{happy}"), || rs::seahorse(happy, sc));
            let bob = (t * (1.3 + 4.0 * h.joy) + h.phase).sin() * (1.2 + 2.2 * h.joy);
            let mut inst = Inst::pivot(
                &reg,
                h.x,
                floor - 6.0 + bob,
                -reg.w / 2.0,
                -reg.h,
                reg.w,
                reg.h,
                (t * 0.9 + h.phase).sin() * 0.08,
            );
            if h.facing < 0.0 {
                inst = inst.flipped();
            }
            f.front.push(inst);
        }
        // the clownfish family: those tucked in are drawn behind the tentacles
        if let Some(ax) = self.anemone {
            let wave = [0, 1, 2, 1][(t * 2.4) as usize % 4];
            let mut near = vec![];
            for (k, c) in self.clowns.iter().enumerate() {
                let a = t * (0.75 + 0.12 * k as f32) + c.phase;
                let out = (
                    ax + a.cos() * (27.0 + k as f32 * 8.0),
                    floor - 37.0 - k as f32 * 9.0 + (a * 2.0).sin() * 5.0,
                );
                let home = (ax + (k as f32 - 1.0) * 10.0, floor - 21.0);
                let e = c.hide * c.hide * (3.0 - 2.0 * c.hide);
                let (x, y) = (
                    out.0 + (home.0 - out.0) * e,
                    out.1 + (home.1 - out.1) * e + if e > 0.2 { (t * 3.0 + a).sin() } else { 0.0 },
                );
                let pose = if e > 0.5 {
                    "peek"
                } else if (t * 7.0 + c.phase) as i64 % 2 == 0 {
                    "swim1"
                } else {
                    "swim2"
                };
                let reg = sp_.get(&format!("clown:{pose}"), || rs::clown(pose));
                let mut inst = Inst::centered(&reg, x, y, reg.w * c.size, reg.h * c.size);
                if a.sin() > 0.0 {
                    inst = inst.flipped();
                }
                // in front of the tentacles on the near half of their loop
                if e < 0.35 && a.sin() > 0.0 {
                    near.push(inst);
                } else {
                    f.front.push(inst);
                }
            }
            let reg = sp_.get(&format!("anemone:{wave}"), || rs::anemone(wave));
            f.front
                .push(Inst::natural(&reg, ax - reg.w / 2.0, floor - reg.h));
            f.front.extend(near);
        }
        for s in &self.schools {
            for fish in &s.fish {
                let quick = (fish.vx.abs() + fish.vy.abs()) > 140.0;
                let beat = if quick { 16.0 } else { 7.0 };
                let flap = (t * beat + fish.phase * 3.0) as i64 as usize % 2;
                let sc = s.scheme;
                let reg = sp_.get(&format!("fish:{sc}:{flap}"), || rs::fish(sc, flap));
                let left = if fish.vx.abs() > 12.0 {
                    fish.vx < 0.0
                } else {
                    s.dir < 0.0
                };
                let tilt = (fish.vy / 260.0).clamp(-0.5, 0.5);
                let mut inst = Inst::pivot(
                    &reg,
                    fish.x,
                    fish.y,
                    -reg.w / 2.0,
                    -reg.h / 2.0,
                    reg.w,
                    reg.h,
                    if left { -tilt } else { tilt },
                );
                if left {
                    inst = inst.flipped();
                }
                f.front.push(inst);
            }
        }
        for b in w.bodies.iter().filter(|b| !b.hidden) {
            match &b.kind {
                Kind::Whale(s) => {
                    let pose = if now < s.joy_until {
                        "sing"
                    } else if (t * 0.9 + s.phase) % 5.0 < 0.22 {
                        "blink"
                    } else if (t * 1.5 + s.phase).sin() > 0.0 {
                        "swim1"
                    } else {
                        "swim2"
                    };
                    let reg = sp_.get(&format!("whale:{pose}"), || rs::whale(pose));
                    let tilt = (t * 0.5 + s.phase).cos() * 0.05 * s.dir;
                    draw_swimmer(f, &reg, b, s.dir, tilt, 1.0);
                }
                Kind::Turtle(s) => {
                    let joy = now < s.joy_until;
                    let pose = if joy {
                        "happy"
                    } else if (t * 1.8 + s.phase).sin() > 0.0 {
                        "swim1"
                    } else {
                        "swim2"
                    };
                    let reg = sp_.get(&format!("turtle:{pose}"), || rs::turtle(pose));
                    let tilt = if joy {
                        (t * 9.0).sin() * 0.07
                    } else {
                        (t * 0.6 + s.phase).cos() * 0.08 * s.dir
                    };
                    draw_swimmer(f, &reg, b, s.dir, tilt, 1.0);
                }
                Kind::Jelly(j) => {
                    let boing = (now - j.boing_at) as f32;
                    let hit = (0.0..1.1).contains(&boing);
                    let pose = if hit {
                        "boing"
                    } else if (t * 1.6 + j.phase * TAU).sin() > 0.0 {
                        "a"
                    } else {
                        "b"
                    };
                    let sc = j.scheme;
                    let c = rs::JELLY_COLORS[sc];
                    let glow = sp_.get(&format!("jelly-glow:{sc}"), || nt::glow(c, 96));
                    let g = 78.0 + 34.0 * j.glow;
                    f.front.push(
                        Inst::centered(&glow, b.x, b.y - 38.0, g, g).alpha(0.1 + 0.5 * j.glow),
                    );
                    let reg = sp_.get(&format!("jelly:{pose}:{sc}"), || rs::jelly(pose, sc));
                    let k = if hit {
                        // wobbling like pudding
                        (boing * 26.0).sin() * 0.2 * (1.1 - boing)
                    } else {
                        squeeze(t, j.phase) * 0.12
                    };
                    let (jw, jh) = (reg.w * (1.0 - k), reg.h * (1.0 + k));
                    let tilt = (j.vx / 500.0).clamp(-0.4, 0.4);
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y - 34.0 * rs::S_REEF,
                        -jw / 2.0,
                        -jh * 0.43,
                        jw,
                        jh,
                        tilt,
                    ));
                    if hit {
                        words.push(("boing!", b.x, b.y - 80.0));
                    }
                }
                Kind::Octopus(o) => {
                    let p = &o.perch;
                    let startled = now - o.ink_at < 1.1;
                    let pose = if p.state == OwlState::Fly {
                        if (t * 3.5) as i64 % 2 == 0 {
                            "swim1"
                        } else {
                            "swim2"
                        }
                    } else if startled {
                        "puff"
                    } else if now < p.blink_until {
                        "blink"
                    } else {
                        "perch"
                    };
                    let (look, sc) = (p.look, o.scheme);
                    let reg = sp_.get(&format!("octo:{pose}:{look}:{sc}"), || {
                        rs::octopus(pose, look, sc)
                    });
                    let s = 1.0 + p.ruffle * 0.1 * (t * 24.0).sin();
                    let breathe = 1.0 + 0.02 * (t * 1.8).sin();
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y + 1.5,
                        -reg.w * s / 2.0,
                        -reg.h * breathe / s,
                        reg.w * s,
                        reg.h * breathe / s,
                        0.0,
                    ));
                    if startled {
                        words.push(("puff!", b.x, b.y - rs::OCTO_H * rs::S_REEF - 18.0));
                    } else if now < p.hoo_until {
                        words.push(("blub", b.x, b.y - rs::OCTO_H * rs::S_REEF - 18.0));
                    }
                }
                _ => {}
            }
        }
        for (txt, x, y) in words {
            let reg = sp_.get(&format!("rword:{txt}"), || {
                sprites::text::word(txt, 12.0, WORD)
            });
            let y = y.max(2.0);
            f.front.push(Inst::natural(&reg, x - reg.w / 2.0, y));
        }
    }
}

fn draw_swimmer(f: &mut Frame, reg: &sprites::Region, b: &Body, dir: f32, tilt: f32, a: f32) {
    let mut inst = Inst::pivot(
        reg,
        b.x,
        b.y,
        -reg.w / 2.0,
        -reg.h / 2.0,
        reg.w,
        reg.h,
        tilt,
    );
    if dir < 0.0 {
        inst = inst.flipped();
    }
    f.front.push(inst.alpha(a));
}

// ───────────── whale & turtle ─────────────

/// Swim steadily across and off the other side.
fn update_swimmer(
    b: &mut Body,
    s: &mut Swimmer,
    w: &World,
    now: f64,
    dt: f32,
    wide: f32,
    bob: f32,
) {
    b.fixed = true;
    if b.dragging {
        s.base_y = b.y.clamp(60.0, w.h - 80.0);
        return;
    }
    let pace = if s.petted {
        0.0
    } else if now < s.joy_until {
        0.35
    } else {
        1.0
    };
    b.x += s.dir * s.speed * pace * dt;
    let goal = s.base_y + (now as f32 * 0.5 + s.phase).sin() * bob;
    b.y += (goal - b.y) * (2.0 * dt).min(1.0);
    if (s.dir > 0.0 && b.x > w.w + wide / 2.0) || (s.dir < 0.0 && b.x < -wide / 2.0) {
        b.gone = true;
    }
}

// ───────────── jellyfish ─────────────

fn update_jelly(b: &mut Body, j: &mut Jelly, w: &mut World, t: f32, dt: f32) {
    b.fixed = true;
    let near = w.cursor_now.map_or(0.0, |c| {
        let d = ((c.0 - b.x).powi(2) + (c.1 - (b.y - 34.0)).powi(2)).sqrt();
        (1.0 - d / 170.0).clamp(0.0, 1.0)
    });
    j.glow += (near.sqrt() - j.glow) * (4.0 * dt).min(1.0);
    if b.dragging {
        (j.vx, j.vy) = (0.0, 0.0);
        return;
    }
    // flung: the water soon slows it down
    j.vx += b.vx * 0.5;
    j.vy += b.vy * 0.5;
    (b.vx, b.vy) = (0.0, 0.0);
    if b.y < w.h * 0.16 {
        j.rising = false;
    } else if b.y > w.h * 0.84 {
        j.rising = true;
    }
    let push = if j.rising {
        -squeeze(t, j.phase) * 120.0
    } else {
        -squeeze(t, j.phase) * 22.0
    };
    let sink = if j.rising { 8.0 } else { 34.0 };
    j.vy += (push + sink - j.vy * 1.3) * dt;
    j.vx += ((t * 0.21 + j.phase * 9.0).sin() * 9.0 - j.vx * 1.3) * dt;
    b.x += j.vx * dt;
    b.y += j.vy * dt;
    let (lo, hi) = (24.0, (w.w - 24.0).max(25.0));
    if b.x < lo || b.x > hi {
        b.x = b.x.clamp(lo, hi);
        j.vx = -j.vx * 0.6;
    }
    b.y = b.y.clamp(60.0, (w.h - FLOOR - 8.0).max(61.0));
}

#[cfg(test)]
mod tests {
    use super::super::reef::tests::{bare, run, world};
    use super::*;

    fn find(w: &World, f: impl Fn(&Kind) -> bool) -> Option<&Body> {
        w.bodies.iter().find(|b| f(&b.kind))
    }

    #[test]
    fn the_whale_crosses_sings_and_leaves() {
        let mut cfg = bare();
        cfg.density = 0.0;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        s.launch_whale(&mut w, t);
        s.launch_whale(&mut w, t);
        let whales = |w: &World| {
            let is = |b: &&Body| matches!(b.kind, Kind::Whale(_));
            w.bodies.iter().filter(is).count()
        };
        assert_eq!(whales(&w), 1, "one at a time");
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        let id = find(&w, |k| matches!(k, Kind::Whale(_))).unwrap().id;
        s.bits.clear();
        s.on_click(&mut w, id, t);
        s.on_click(&mut w, id, t);
        let songs = w.events.iter().filter(|e| **e == Event::WhaleSong).count();
        assert_eq!(songs, 1);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(s.bits.iter().any(|b| b.what == Bit::Note));
        assert!(!s.bubbles.is_empty());
        run(&mut w, &mut s, &cfg, &mut t, 90.0);
        assert_eq!(whales(&w), 0);
    }

    #[test]
    fn visitors_come_and_go_on_their_timers() {
        let mut cfg = bare();
        cfg.density = 0.0;
        cfg.sea_turtle = true;
        cfg.manta = true;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        let (mut turtle, mut manta) = (vec![], vec![]);
        for _ in 0..420 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0);
            turtle.push(find(&w, |k| matches!(k, Kind::Turtle(_))).is_some());
            manta.push(s.manta.is_some());
        }
        for (who, seen) in [("turtle", turtle), ("manta", manta)] {
            let visits = seen.windows(2).filter(|p| !p[0] && p[1]).count();
            let exits = seen.windows(2).filter(|p| p[0] && !p[1]).count();
            assert!(visits >= 2 && exits >= 1, "{who}: {visits} in, {exits} out");
        }
    }

    #[test]
    fn petting_stops_the_turtle_and_makes_hearts() {
        let mut cfg = bare();
        cfg.density = 0.0;
        cfg.sea_turtle = true;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        s.next_turtle = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 10.0);
        let at = |w: &World| {
            let b = find(w, |k| matches!(k, Kind::Turtle(_))).unwrap();
            (b.x, b.y)
        };
        let here = at(&w);
        w.cursor_rest = Some(here);
        run(&mut w, &mut s, &cfg, &mut t, 1.5);
        assert!((at(&w).0 - here.0).abs() < 3.0);
        assert!(s.bits.iter().any(|b| b.what == Bit::Heart));
        w.cursor_rest = None;
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert!((at(&w).0 - here.0).abs() > 60.0, "off it goes again");
    }

    #[test]
    fn fish_scatter_then_school_again() {
        let mut cfg = bare();
        cfg.fish_schools = 1;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 6.0);
        let spread = |s: &ReefSim| {
            let k = &s.schools[0];
            let d = |f: &Fish| ((f.x - k.x).powi(2) + (f.y - k.y).powi(2)).sqrt();
            k.fish.iter().map(d).sum::<f32>() / k.fish.len() as f32
        };
        let calm = spread(&s);
        assert!(calm < 130.0, "{calm}");
        // they stay together when they turn at the edge for a new depth
        let mut turns = 0;
        for _ in 0..180 {
            let dir = s.schools[0].dir;
            run(&mut w, &mut s, &cfg, &mut t, 1.0);
            turns += (s.schools[0].dir != dir) as i32;
            assert!(spread(&s) < 160.0, "{}", spread(&s));
        }
        assert!(turns > 0);
        let calm = spread(&s);
        let at = (s.schools[0].x, s.schools[0].y);
        // a slow cursor is fine, a fast one isn't
        s.wipe(&mut w, at, (at.0 + 3.0, at.1), 1.0 / 60.0, 26.0);
        assert!(s.schools[0].scared_until < t);
        for _ in 0..4 {
            s.wipe(&mut w, (at.0 - 40.0, at.1), at, 1.0 / 60.0, 26.0);
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
        }
        run(&mut w, &mut s, &cfg, &mut t, 0.7);
        let scared = spread(&s);
        assert!(scared > calm + 40.0, "{calm} -> {scared}");
        run(&mut w, &mut s, &cfg, &mut t, 9.0);
        assert!(spread(&s) < 140.0, "{}", spread(&s));
    }

    #[test]
    fn clownfish_hide_from_a_rushing_cursor_and_peek_out() {
        let mut cfg = bare();
        cfg.clownfish = true;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let x = s.anemone.unwrap();
        assert_eq!(s.clowns.len(), 3);
        assert!(s.clowns.iter().all(|c| c.hide == 0.0));
        let y = w.h - 60.0;
        s.wipe(&mut w, (x - 60.0, y), (x, y), 1.0 / 60.0, 26.0);
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert!(s.clowns.iter().all(|c| c.hide == 1.0));
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        assert!(s.clowns.iter().all(|c| c.hide == 0.0));
    }

    #[test]
    fn the_octopus_rides_its_window_and_moves_house() {
        let mut cfg = bare();
        cfg.octopus = true;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let octo = |w: &World| {
            let b = find(w, |k| matches!(k, Kind::Octopus(_))).unwrap();
            let Kind::Octopus(o) = &b.kind else {
                unreachable!()
            };
            (b.id, b.x, b.y, b.support.clone(), o.scheme)
        };
        let (id, x, y, sup, scheme) = octo(&w);
        assert!(matches!(sup, Some(Support::Win(..))) && y == 300.0);
        w.wins[0].left += 30.0;
        w.wins[0].right += 30.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.05);
        assert!((octo(&w).1 - x - 30.0).abs() < 0.5, "rides along");
        s.on_click(&mut w, id, t);
        assert_ne!(octo(&w).4, scheme, "changes colour");
        assert!(!s.inks.is_empty());
        // its window closes: it swims down to the reef
        w.wins.clear();
        w.alive.clear();
        run(&mut w, &mut s, &cfg, &mut t, 5.0);
        let (_, _, y, sup, _) = octo(&w);
        assert_eq!(sup, Some(Support::Ground));
        assert!((y - (w.h - FLOOR)).abs() < 1.0);
    }

    #[test]
    fn jellyfish_drift_glow_and_boing() {
        let mut cfg = bare();
        cfg.jellyfish = 1;
        let (mut w, mut s) = world(&cfg);
        let mut t = 0.0;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for _ in 0..240 {
            run(&mut w, &mut s, &cfg, &mut t, 1.0);
            let y = find(&w, |k| matches!(k, Kind::Jelly(_))).unwrap().y;
            (lo, hi) = (lo.min(y), hi.max(y));
        }
        assert!(
            lo > 60.0 && hi < w.h - FLOOR && hi - lo > 500.0,
            "{lo} {hi}"
        );
        let jelly = |w: &World| {
            let b = find(w, |k| matches!(k, Kind::Jelly(_))).unwrap();
            let Kind::Jelly(j) = &b.kind else {
                unreachable!()
            };
            (b.id, b.x, b.y, j.glow)
        };
        let (id, x, y, glow) = jelly(&w);
        assert!(glow < 0.05);
        let x = x.clamp(400.0, 3000.0);
        let i = w.body_index(id).unwrap();
        w.bodies[i].x = x;
        w.cursor_now = Some((x - 10.0, y - 34.0));
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(jelly(&w).3 > 0.6);
        let before = jelly(&w).1;
        s.on_click(&mut w, id, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        assert!(jelly(&w).1 > before + 60.0, "bounces away from the cursor");
    }
}
