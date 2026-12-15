//! The night folk: an owl on the window tops, a fox cub and a raccoon in the
//! grass, bats that hang under windows, luna moths and crickets.

use super::core::{Body, BodyId, Support, World, ballistic, move_along};
use super::kinds::*;
use super::night::{FLOOR, NightSim, Note};
use super::springfolk::{add_flyer, add_walker, dist, sign, update_butterfly};
use crate::config::Config;
use crate::render::frame::{Frame, Inst};
use crate::sprites::{self, Sprites, night as nt};
use std::f32::consts::{PI, TAU};

const WORD: (f32, f32, f32) = (1.0, 0.97, 0.98);
const fn scaled(e: [f32; 4]) -> [f32; 4] {
    let k = nt::S_NIGHT;
    [e[0] * k, e[1] * k, e[2] * k, e[3] * k]
}
pub const OWL_EXT: [f32; 4] = scaled([-nt::OWL_W / 2.0, -nt::OWL_H, nt::OWL_W, nt::OWL_H]);
pub(crate) const FOX_EXT: [f32; 4] = scaled([-18.0, -30.0, 40.0, 30.0]);
pub(crate) const COON_EXT: [f32; 4] = scaled([-18.0, -34.0, 40.0, 34.0]);
pub(crate) const CRICKET_EXT: [f32; 4] = scaled([-10.0, -15.0, 20.0, 15.0]);
pub(crate) const MOTH_EXT: [f32; 4] = scaled([-14.0, -14.0, 28.0, 28.0]);
pub(crate) const BAT_FLY_EXT: [f32; 4] = scaled([-20.0, -12.0, 40.0, 24.0]);
pub(crate) const BAT_HANG_EXT: [f32; 4] = scaled([-10.0, 0.0, 20.0, 28.0]);

/// A window top an owl could sit on: (address, x along it).
pub(super) fn perch_spot(w: &mut World, not: Option<&str>) -> Option<(String, f32)> {
    let ok: Vec<_> = w
        .wins
        .iter()
        .filter(|x| x.width > 160.0 && x.base > 70.0 && Some(x.addr.as_str()) != not)
        .cloned()
        .collect();
    if ok.is_empty() {
        return None;
    }
    let win = &ok[w.rng.below(ok.len())];
    Some((win.addr.clone(), w.rng.range(50.0, win.width - 50.0)))
}

/// A window bottom a bat could hang from (with room below it).
fn hang_spot(w: &mut World) -> Option<(String, f32)> {
    let floor = w.h - FLOOR - 70.0;
    let ok: Vec<_> = w
        .wins
        .iter()
        .filter(|x| x.width > 60.0 && x.bottom > 80.0 && x.bottom < floor)
        .cloned()
        .collect();
    if ok.is_empty() {
        return None;
    }
    let win = &ok[w.rng.below(ok.len())];
    Some((win.addr.clone(), w.rng.range(20.0, win.width - 20.0)))
}

/// Where a bat hanging at `spot` should be (if that window is still there with room).
fn hang_point(w: &World, spot: &(String, f32)) -> Option<(f32, f32)> {
    let win = w.win(&spot.0)?;
    (spot.1 >= 0.0 && spot.1 <= win.width && win.bottom < w.h - FLOOR - 40.0)
        .then_some((win.left + spot.1, win.bottom))
}

impl NightSim {
    pub(super) fn spawn_folk(&mut self, w: &mut World, cfg: &Config, now: f64) {
        if cfg.owl {
            let owl = Owl {
                state: OwlState::Perch,
                look: 0,
                next_blink: now + 2.0,
                blink_until: 0.0,
                hoo_until: 0.0,
                next_hoo: now + w.rng.range(20.0, 50.0) as f64,
                ruffle: 0.0,
                next_move: now + w.rng.range(80.0, 160.0) as f64,
                dest: None,
                dest_x: 0.0,
                from: (0.0, 0.0),
                fly_t: 0.0,
                fly_len: 1.0,
                last: None,
                hidden_since: None,
            };
            let x = w.rng.range(100.0, w.w - 100.0);
            let id = add_walker(w, x, 14.0, Kind::Owl(owl), OWL_EXT);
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
        if cfg.fox {
            let x = w.rng.range(150.0, w.w - 150.0);
            let fox = Fox {
                facing: w.rng.sign(),
                state: FoxState::Walk,
                until: now + 6.0,
                next_pounce: now + 4.0,
                awake_since: now,
                yip_until: 0.0,
            };
            add_walker(w, x, 12.0, Kind::Fox(fox), FOX_EXT);
        }
        for k in 0..cfg.bats as usize {
            let (x, y) = (w.rng.range(80.0, w.w - 80.0), w.rng.range(60.0, w.h * 0.45));
            let bat = Bat {
                state: BatState::Fly,
                facing: w.rng.sign(),
                vx: 0.0,
                vy: 0.0,
                target: (x, y),
                until: now,
                phase: w.rng.range(0.0, TAU),
                hang: None,
                next_hang: now + 6.0 + k as f64 * 9.0,
                eek_until: 0.0,
            };
            add_flyer(w, x, y, Kind::Bat(bat), BAT_FLY_EXT);
        }
        if cfg.raccoon {
            let coon = Raccoon {
                state: CoonState::Hidden,
                facing: 1.0,
                until: now + w.rng.range(5.0, 15.0) as f64,
            };
            let x = w.rng.range(150.0, w.w - 150.0);
            let id = add_walker(w, x, 12.0, Kind::Raccoon(coon), COON_EXT);
            if let Some(i) = w.body_index(id) {
                w.bodies[i].fixed = true;
                w.bodies[i].hidden = true;
            }
        }
        for k in 0..cfg.moths as usize {
            let (x, y) = (w.rng.range(80.0, w.w - 80.0), w.rng.range(80.0, w.h * 0.7));
            let m = Butterfly {
                scheme: k,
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
            add_flyer(w, x, y, Kind::Moth(m), MOTH_EXT);
        }
        if cfg.crickets {
            for _ in 0..3 {
                let x = w.rng.range(60.0, w.w - 60.0);
                let c = Cricket {
                    facing: w.rng.sign(),
                    chirp_until: 0.0,
                    next_chirp: now + w.rng.range(2.0, 9.0) as f64,
                    hush_until: 0.0,
                    next_note: 0.0,
                };
                add_walker(w, x, 6.0, Kind::Cricket(c), CRICKET_EXT);
            }
        }
    }

    pub(super) fn folk(&mut self, w: &mut World, _cfg: &Config, now: f64, dt: f32) {
        let low: Vec<(f32, f32)> = self
            .ff
            .iter()
            .filter(|f| f.jar.is_none())
            .map(|f| (f.x, f.y))
            .collect();
        let mut notes = vec![];
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Owl(o) => update_owl(&mut b, o, w, now, dt, 0.0),
                Kind::Fox(f) => update_fox(&mut b, f, w, &low, now, dt),
                Kind::Bat(bt) => update_bat(&mut b, bt, w, now, dt),
                Kind::Raccoon(r) => update_coon(&mut b, r, w, now, dt),
                Kind::Moth(m) => update_butterfly(&mut b, m, w, &[], now, dt),
                Kind::Cricket(c) => update_cricket(&mut b, c, w, now, &mut notes),
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
        self.notes.extend(notes);
    }

    pub(super) fn folk_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let (x, y) = (w.bodies[i].x, w.bodies[i].y);
        let grounded = w.bodies[i].support.is_some();
        let mut hop = None;
        match &mut w.bodies[i].kind {
            Kind::Owl(o) => {
                o.hoo_until = now + 1.2;
                o.ruffle = 1.0;
            }
            Kind::Fox(f) => {
                f.yip_until = now + 0.9;
                f.awake_since = now;
                if f.state == FoxState::Nap {
                    f.state = FoxState::Sit;
                    f.until = now + 2.0;
                }
                if grounded {
                    hop = Some((x, 26.0));
                }
            }
            Kind::Bat(bt) => match bt.state {
                BatState::Hang | BatState::Wrap => {
                    bt.state = BatState::Wrap;
                    bt.until = now + 6.0;
                }
                _ => {
                    bt.state = BatState::Flee;
                    bt.eek_until = now + 0.9;
                    bt.until = now + 1.6;
                    bt.hang = None;
                    bt.target = (
                        (x - bt.facing * 400.0).clamp(40.0, w.w - 40.0),
                        (y - 120.0).max(40.0),
                    );
                }
            },
            Kind::Raccoon(r) => {
                if matches!(
                    r.state,
                    CoonState::Sneak | CoonState::Freeze | CoonState::Peek
                ) {
                    r.state = CoonState::Wave;
                    r.until = now + 1.8;
                }
            }
            Kind::Moth(m) => {
                m.state = FlyState::Loop;
                m.until = now + 1.3;
                m.loop_from = (x, y);
                m.perch = None;
            }
            Kind::Cricket(c) if grounded => {
                let dx = c.facing * w.rng.range(30.0, 60.0);
                c.facing = -c.facing;
                hop = Some(((x + dx).clamp(20.0, w.w - 20.0), 22.0));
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
                Kind::Owl(o) => {
                    let pose = if o.state == OwlState::Fly {
                        if (t * 7.0) as i64 % 2 == 0 {
                            "fly1"
                        } else {
                            "fly2"
                        }
                    } else if now < o.hoo_until {
                        "hoo"
                    } else if now < o.blink_until {
                        "blink"
                    } else {
                        "perch"
                    };
                    let look = o.look;
                    let reg = sp_.get(&format!("owl:{pose}:{look}"), || nt::owl(pose, look));
                    let s = 1.0 + o.ruffle * 0.08 * (t * 28.0).sin();
                    let bob = if o.state == OwlState::Fly {
                        (t * 14.0).sin() * 1.5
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
                            "hoo!",
                            b.x + 20.0,
                            b.y - nt::OWL_H * nt::S_NIGHT - 12.0,
                            1.0,
                        ));
                    }
                }
                Kind::Fox(fx) => {
                    let pose = match fx.state {
                        _ if b.support.is_none() => "pounce",
                        _ if now < fx.yip_until => "yip",
                        FoxState::Nap => "nap",
                        FoxState::Wag if (t * 6.0) as i64 % 2 == 0 => "wag1",
                        FoxState::Wag => "wag2",
                        FoxState::Walk if (t * 6.0) as i64 % 2 == 0 => "walk1",
                        FoxState::Walk => "walk2",
                        FoxState::Pounce => "pounce",
                        FoxState::Sit => "sit",
                    };
                    let fc = fx.facing;
                    let reg = sp_.get(&format!("fox:{pose}:{fc}"), || nt::fox(pose, fc));
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + 1.5));
                    if now < fx.yip_until {
                        words.push(("yip!", b.x + fc * 22.0, b.y - 46.0, 1.0));
                    }
                    if fx.state == FoxState::Nap {
                        for (i, size) in [9.0f32, 11.0, 13.0].iter().enumerate() {
                            let ph = ((now * 0.5 + i as f64 / 3.0) % 1.0) as f32;
                            words.push((
                                ["z", "z", "Z"][i],
                                b.x + fc * 14.0 + ph * 16.0 + i as f32 * 4.0,
                                b.y - 30.0 - ph * 30.0,
                                (1.0 - ph) * size / 13.0,
                            ));
                        }
                    }
                }
                Kind::Bat(bt) => {
                    if matches!(bt.state, BatState::Hang | BatState::Wrap) {
                        let pose = if bt.state == BatState::Wrap {
                            "wrap"
                        } else {
                            "hang"
                        };
                        let reg = sp_.get(&format!("bat:{pose}"), || nt::bat(pose));
                        let swing = (t * 1.6 + bt.phase).sin() * 0.08;
                        f.front.push(Inst::pivot(
                            &reg,
                            b.x,
                            b.y,
                            -reg.w / 2.0,
                            0.0,
                            reg.w,
                            reg.h,
                            swing,
                        ));
                    } else {
                        let pose = if (t * 12.0 + bt.phase) as i64 % 2 == 0 {
                            "fly1"
                        } else {
                            "fly2"
                        };
                        let reg = sp_.get(&format!("bat:{pose}"), || nt::bat(pose));
                        let tilt = (bt.vx / 600.0).clamp(-0.25, 0.25);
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
                    if now < bt.eek_until {
                        words.push(("eek!", b.x, b.y - 26.0, 1.0));
                    }
                }
                Kind::Raccoon(r) => {
                    let pose = match r.state {
                        CoonState::Peek => "peek",
                        CoonState::Freeze => "freeze",
                        CoonState::Wave => "wave",
                        CoonState::Scurry if (t * 12.0) as i64 % 2 == 0 => "run1",
                        CoonState::Scurry => "run2",
                        _ if (t * 5.0) as i64 % 2 == 0 => "walk1",
                        _ => "walk2",
                    };
                    let fc = r.facing;
                    let reg = sp_.get(&format!("coon:{pose}:{fc}"), || nt::raccoon(pose, fc));
                    // peeking: only the head shows above the grass
                    let sink = if r.state == CoonState::Peek {
                        20.0 * nt::S_NIGHT
                    } else {
                        0.0
                    };
                    let carry = matches!(r.state, CoonState::Sneak | CoonState::Freeze);
                    let lantern = sp_.get("coon-lantern", nt::coon_lantern);
                    // hangs from the paw: the grip sits 1.5 px below the sprite's bottom line
                    let (lx, ly) = (
                        b.x + fc * nt::COON_GRIP.0 * nt::S_NIGHT,
                        b.y + (1.5 + nt::COON_GRIP.1 - 2.0) * nt::S_NIGHT,
                    );
                    if carry && fc < 0.0 {
                        let sw = (t * 3.0).sin() * 0.15;
                        f.front.push(Inst::pivot(
                            &lantern,
                            lx,
                            ly,
                            -lantern.w / 2.0,
                            0.0,
                            lantern.w,
                            lantern.h,
                            sw,
                        ));
                    }
                    f.front.push(Inst::natural(
                        &reg,
                        b.x - reg.w / 2.0,
                        b.y - reg.h + 1.5 + sink,
                    ));
                    if carry && fc > 0.0 {
                        let sw = (t * 3.0).sin() * 0.15;
                        f.front.push(Inst::pivot(
                            &lantern,
                            lx,
                            ly,
                            -lantern.w / 2.0,
                            0.0,
                            lantern.w,
                            lantern.h,
                            sw,
                        ));
                    }
                    match r.state {
                        CoonState::Freeze => words.push(("!", b.x + fc * 8.0, b.y - 52.0, 1.0)),
                        CoonState::Wave => words.push(("hi!", b.x + fc * 18.0, b.y - 56.0, 1.0)),
                        _ => {}
                    }
                }
                Kind::Moth(m) => {
                    let wing = if m.state == FlyState::Perch {
                        if (t * 0.9 + m.phase).sin() > 0.6 {
                            2
                        } else {
                            0
                        }
                    } else {
                        [0, 1, 2, 1][((t * 11.0 + m.phase) as usize) % 4]
                    };
                    let fc = m.facing;
                    let reg = sp_.get(&format!("moth:{wing}:{fc}"), || nt::moth(wing, fc));
                    let tilt = if m.state == FlyState::Perch {
                        0.0
                    } else {
                        (m.vy / 400.0).clamp(-0.3, 0.3) * fc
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
                Kind::Cricket(c) => {
                    let pose = if now < c.hush_until {
                        "hush"
                    } else if now < c.chirp_until && (t * 14.0) as i64 % 2 == 0 {
                        "chirp"
                    } else {
                        "sit"
                    };
                    let fc = c.facing;
                    let reg = sp_.get(&format!("cricket:{pose}:{fc}"), || nt::cricket(pose, fc));
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + 1.0));
                }
                _ => {}
            }
        }
        for (txt, x, y, a) in words {
            let reg = sp_.get(&format!("nword:{txt}"), || {
                sprites::text::word(txt, 12.0, WORD)
            });
            f.front
                .push(Inst::natural(&reg, x - reg.w / 2.0, y).alpha(a));
        }
    }
}

// ───────────── owl ─────────────

/// Take off for another window top (or, `ground` of the time, the ground).
fn owl_fly(b: &mut Body, o: &mut Owl, w: &mut World, now: f64, ground: f32) {
    let current = match &b.support {
        Some(Support::Win(a, _)) => Some(a.clone()),
        _ => o.dest.as_ref().map(|d| d.0.clone()),
    };
    o.dest = if ground > 0.0 && w.rng.chance(ground) {
        None
    } else {
        perch_spot(w, current.as_deref()).or_else(|| perch_spot(w, None))
    };
    o.dest_x = w.rng.range(80.0, w.w - 80.0);
    o.from = (b.x, b.y);
    o.fly_t = 0.0;
    let to = owl_dest(w, o).unwrap_or((o.dest_x, w.h - w.floor));
    o.fly_len = (dist(o.from, to) / 240.0).clamp(0.9, 3.0);
    o.state = OwlState::Fly;
    o.next_move = now + w.rng.range(80.0, 170.0) as f64;
    b.fixed = true;
    b.support = None;
    b.hidden = false;
}

fn owl_dest(w: &World, o: &Owl) -> Option<(f32, f32)> {
    match &o.dest {
        Some((a, dx)) => {
            let win = w.win(a)?;
            Some((win.left + dx, win.base))
        }
        None => Some((o.dest_x, w.h - w.floor)),
    }
}

/// The owl (and the beach's seagull, which perches the same way).
pub(super) fn update_owl(b: &mut Body, o: &mut Owl, w: &mut World, now: f64, dt: f32, ground: f32) {
    o.ruffle = (o.ruffle - dt * 1.2).max(0.0);
    if b.dragging {
        o.state = OwlState::Perch;
        o.last = None;
        b.fixed = false;
        return;
    }
    if let Some(c) = w.cursor_now {
        let d = c.0 - b.x;
        o.look = if d < -70.0 {
            -1
        } else if d > 70.0 {
            1
        } else {
            0
        };
    } else if w.rng.chance(dt * 0.15) {
        o.look = w.rng.below(3) as i32 - 1;
    }
    if now > o.next_blink {
        o.blink_until = now + 0.22;
        o.next_blink = now + w.rng.range(2.5, 6.5) as f64;
    }
    if now > o.next_hoo {
        o.hoo_until = now + 1.0;
        o.next_hoo = now + w.rng.range(50.0, 120.0) as f64;
    }
    match o.state {
        OwlState::Fly => {
            o.fly_t += dt;
            let to = match owl_dest(w, o) {
                Some(p) => p,
                None => {
                    // that window went away mid-flight: pick another spot
                    owl_fly(b, o, w, now, ground);
                    return;
                }
            };
            let s = (o.fly_t / o.fly_len).min(1.0);
            let e = s * s * (3.0 - 2.0 * s);
            let arc = (dist(o.from, to) * 0.3).clamp(30.0, 90.0);
            b.x = o.from.0 + (to.0 - o.from.0) * e;
            b.y = o.from.1 + (to.1 - o.from.1) * e - arc * (PI * s).sin();
            if s >= 1.0 {
                b.fixed = false;
                b.support = Some(match &o.dest {
                    Some((a, dx)) => Support::Win(a.clone(), *dx),
                    None => Support::Ground,
                });
                o.state = OwlState::Perch;
                o.last = None;
            }
        }
        OwlState::Perch => {
            if b.support.is_none() {
                owl_fly(b, o, w, now, ground); // its window closed under it
                return;
            }
            if b.hidden {
                // its window is on another workspace
                let since = *o.hidden_since.get_or_insert(now);
                if now - since > 0.6 {
                    o.hidden_since = None;
                    b.y = -20.0;
                    owl_fly(b, o, w, now, ground);
                }
                return;
            }
            o.hidden_since = None;
            if let Some(l) = o.last
                && dist(l, (b.x, b.y)) > 60.0
            {
                o.ruffle = 1.0;
                owl_fly(b, o, w, now, ground); // its window was flung
                return;
            }
            o.last = Some((b.x, b.y));
            if now > o.next_move {
                owl_fly(b, o, w, now, ground);
            }
        }
    }
}

// ───────────── fox cub ─────────────

fn update_fox(b: &mut Body, f: &mut Fox, w: &mut World, prey: &[(f32, f32)], now: f64, dt: f32) {
    if b.dragging {
        f.state = FoxState::Sit;
        f.awake_since = now;
        return;
    }
    if b.support.is_none() {
        return;
    }
    if f.state == FoxState::Pounce {
        f.state = FoxState::Sit;
        f.until = now + 1.5;
    }
    let pet = w
        .cursor_rest
        .is_some_and(|c| (c.0 - b.x).abs() < 30.0 && c.1 > b.y - 38.0 && c.1 < b.y + 8.0);
    match f.state {
        FoxState::Nap => {
            if pet {
                f.state = FoxState::Wag;
                f.awake_since = now;
            }
            return;
        }
        FoxState::Wag => {
            if !pet {
                f.state = FoxState::Sit;
                f.until = now + 2.0;
                f.awake_since = now;
            }
            return;
        }
        _ if pet => {
            f.state = FoxState::Wag;
            return;
        }
        _ => {}
    }
    if now < f.yip_until {
        f.state = FoxState::Sit;
        return;
    }
    if now > f.next_pounce
        && let Some(&(px, _)) = prey
            .iter()
            .find(|p| (p.0 - b.x).abs() < 130.0 && p.1 > b.y - 120.0 && p.1 < b.y - 8.0)
    {
        f.facing = sign(px - b.x);
        let tx = (b.x + (px - b.x).clamp(-110.0, 110.0)).clamp(30.0, w.w - 30.0);
        ballistic(b, tx, b.y, 32.0);
        f.state = FoxState::Pounce;
        f.next_pounce = now + w.rng.range(3.0, 7.0) as f64;
        return;
    }
    if now - f.awake_since > 70.0 && w.rng.chance(dt * 0.05) {
        f.state = FoxState::Nap;
        return;
    }
    match f.state {
        FoxState::Walk => {
            if !move_along(w, b, f.facing * 42.0 * dt, 30.0, 0.0) {
                f.facing = -f.facing;
            }
            if now > f.until {
                f.state = FoxState::Sit;
                f.until = now + w.rng.range(2.0, 5.0) as f64;
            }
        }
        _ => {
            if now > f.until {
                f.state = FoxState::Walk;
                f.until = now + w.rng.range(4.0, 10.0) as f64;
                if w.rng.chance(0.4) {
                    f.facing = -f.facing;
                }
            }
        }
    }
}

// ───────────── bats ─────────────

fn update_bat(b: &mut Body, bt: &mut Bat, w: &mut World, now: f64, dt: f32) {
    if b.dragging {
        bt.state = BatState::Fly;
        bt.hang = None;
        bt.vx = 0.0;
        bt.vy = 0.0;
        bt.target = (b.x, b.y);
        bt.until = now + 1.0;
        b.extent = Some(BAT_FLY_EXT);
        return;
    }
    let t = now as f32;
    if matches!(bt.state, BatState::Hang | BatState::Wrap) {
        match bt.hang.as_ref().and_then(|s| hang_point(w, s)) {
            Some((x, y)) => {
                b.x = x;
                b.y = y;
                b.extent = Some(BAT_HANG_EXT);
                if bt.state == BatState::Wrap && now > bt.until {
                    bt.state = BatState::Hang;
                    bt.until = now + w.rng.range(3.0, 8.0) as f64;
                }
                if bt.state == BatState::Hang && now > bt.until {
                    bt.state = BatState::Fly;
                    bt.hang = None;
                    bt.vy = 60.0;
                    bt.next_hang = now + w.rng.range(12.0, 30.0) as f64;
                    bt.until = now;
                }
                return;
            }
            None => {
                bt.state = BatState::Fly;
                bt.hang = None;
                bt.until = now;
            }
        }
    }
    b.extent = Some(BAT_FLY_EXT);
    if bt.state == BatState::Flee && now > bt.until {
        bt.state = BatState::Fly;
        bt.until = now;
    }
    if bt.state == BatState::Fly && bt.hang.is_none() && now > bt.next_hang {
        bt.hang = hang_spot(w);
        bt.next_hang = now + 8.0;
    }
    if let Some(spot) = &bt.hang {
        match hang_point(w, spot) {
            Some((x, y)) => {
                bt.target = (x, y + 4.0);
                if dist(bt.target, (b.x, b.y)) < 10.0 {
                    bt.state = BatState::Hang;
                    bt.until = now + w.rng.range(15.0, 40.0) as f64;
                    b.x = x;
                    b.y = y;
                    return;
                }
            }
            None => bt.hang = None,
        }
    } else if bt.state == BatState::Fly && (now > bt.until || dist(bt.target, (b.x, b.y)) < 20.0) {
        bt.target = (w.rng.range(60.0, w.w - 60.0), w.rng.range(40.0, w.h * 0.55));
        bt.until = now + w.rng.range(2.0, 5.0) as f64;
    }
    let speed = if bt.state == BatState::Flee {
        280.0
    } else {
        160.0
    };
    let (dx, dy) = (bt.target.0 - b.x, bt.target.1 - b.y);
    let d = (dx * dx + dy * dy).sqrt().max(1.0);
    let k = if bt.hang.is_some() {
        (d / 60.0).min(1.0)
    } else {
        1.0
    };
    bt.vx += (dx / d * speed * k - bt.vx) * 3.0 * dt;
    bt.vy += (dy / d * speed * k - bt.vy) * 3.0 * dt;
    let flutter = if bt.hang.is_some() && d < 60.0 {
        0.0
    } else {
        (t * 9.0 + bt.phase).sin() * 50.0
    };
    b.x = (b.x + bt.vx * dt).clamp(-40.0, w.w + 40.0);
    b.y = (b.y + (bt.vy + flutter) * dt).clamp(15.0, w.h - FLOOR - 30.0);
    if bt.vx.abs() > 10.0 {
        bt.facing = sign(bt.vx);
    }
}

// ───────────── raccoon ─────────────

fn coon_hide(b: &mut Body, r: &mut Raccoon, w: &mut World, now: f64) {
    r.state = CoonState::Hidden;
    r.until = now + w.rng.range(15.0, 40.0) as f64;
    b.fixed = true;
    b.hidden = true;
}

fn update_coon(b: &mut Body, r: &mut Raccoon, w: &mut World, now: f64, dt: f32) {
    if b.dragging {
        r.state = CoonState::Freeze;
        r.until = now + 1.0;
        return;
    }
    let near = |b: &Body, reach: f32| {
        w.cursor_now
            .filter(|c| w.cursor_moving && (c.0 - b.x).abs() < reach && c.1 > b.y - reach)
    };
    match r.state {
        CoonState::Hidden => {
            b.hidden = true;
            b.fixed = true;
            if now > r.until {
                b.x = w.rng.range(120.0, w.w - 120.0);
                b.y = w.h - FLOOR;
                b.support = Some(Support::Ground);
                b.fixed = false;
                b.hidden = false;
                r.facing = w.rng.sign();
                r.state = CoonState::Peek;
                r.until = now + w.rng.range(2.0, 4.0) as f64;
            }
        }
        CoonState::Peek => {
            if near(b, 140.0).is_some() {
                coon_hide(b, r, w, now);
                r.until = now + w.rng.range(8.0, 20.0) as f64;
            } else if now > r.until {
                r.state = CoonState::Sneak;
                r.until = now + w.rng.range(10.0, 25.0) as f64;
            }
        }
        CoonState::Sneak => {
            if b.support.is_none() {
                return;
            }
            if near(b, 150.0).is_some() {
                r.state = CoonState::Freeze;
                r.until = now + 1.3;
                return;
            }
            if !move_along(w, b, r.facing * 28.0 * dt, 40.0, 0.0) {
                r.facing = -r.facing;
            }
            if now > r.until {
                coon_hide(b, r, w, now);
            }
        }
        CoonState::Freeze => {
            if now > r.until {
                if let Some(c) = w.cursor_now {
                    r.facing = sign(b.x - c.0);
                }
                r.state = CoonState::Scurry;
                r.until = now + 1.6;
            }
        }
        CoonState::Scurry => {
            let blocked =
                b.support.is_some() && !move_along(w, b, r.facing * 170.0 * dt, 30.0, 0.0);
            if blocked || now > r.until {
                coon_hide(b, r, w, now);
            }
        }
        CoonState::Wave => {
            if now > r.until {
                r.state = CoonState::Sneak;
                r.until = now + w.rng.range(5.0, 12.0) as f64;
            }
        }
    }
}

// ───────────── crickets ─────────────

fn update_cricket(b: &mut Body, c: &mut Cricket, w: &mut World, now: f64, notes: &mut Vec<Note>) {
    if b.support.is_none() || b.dragging {
        return;
    }
    let near = w
        .cursor_now
        .is_some_and(|p| (p.0 - b.x).abs() < 80.0 && p.1 > b.y - 80.0);
    if near {
        c.hush_until = now + 3.0;
        c.chirp_until = 0.0;
    }
    if now < c.hush_until {
        return;
    }
    if now > c.next_chirp {
        c.chirp_until = now + w.rng.range(1.0, 2.0) as f64;
        c.next_chirp = now + w.rng.range(4.0, 11.0) as f64;
    }
    if now < c.chirp_until && now > c.next_note {
        notes.push(Note {
            x: b.x + c.facing * 5.0,
            y: b.y - 14.0,
            born: now,
            phase: w.rng.range(0.0, TAU),
        });
        c.next_note = now + 0.4;
    }
}

#[cfg(test)]
mod tests {
    use super::super::night::tests::{run, setup};
    use super::*;

    fn find(w: &World, f: impl Fn(&Kind) -> bool) -> BodyId {
        w.bodies.iter().find(|b| f(&b.kind)).unwrap().id
    }

    fn body(w: &World, id: BodyId) -> &Body {
        &w.bodies[w.body_index(id).unwrap()]
    }

    #[test]
    fn walkers_stand_in_the_grass() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.fox = true;
        cfg.crickets = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.5);
        let id = find(&w, |k| matches!(k, Kind::Fox(_)));
        assert!((body(&w, id).y - (w.h - FLOOR)).abs() < 0.5);
        let id = find(&w, |k| matches!(k, Kind::Cricket(_)));
        assert!((body(&w, id).y - (w.h - FLOOR)).abs() < 0.5);
    }

    #[test]
    fn owl_perches_follows_the_cursor_and_moves_when_its_window_closes() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.owl = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Owl(_)));
        let b = body(&w, id);
        assert_eq!(
            b.support,
            Some(Support::Win(
                "w".into(),
                match &b.support {
                    Some(Support::Win(_, dx)) => *dx,
                    _ => -1.0,
                }
            ))
        );
        assert!((b.y - 300.0).abs() < 0.5, "sits on the window top");
        w.cursor_now = Some((b.x + 400.0, 600.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        let look = |w: &World| match &body(w, id).kind {
            Kind::Owl(o) => (o.look, o.state),
            _ => unreachable!(),
        };
        assert_eq!(look(&w).0, 1);
        s.on_click(&mut w, id, t);
        assert!(matches!(&body(&w, id).kind, Kind::Owl(o) if o.hoo_until > t));
        // the window closes: off it flies, and lands on the grass (no other windows)
        w.wins.clear();
        w.alive.clear();
        w.piles.clear();
        run(&mut w, &mut s, &cfg, &mut t, 0.2);
        assert_eq!(look(&w).1, OwlState::Fly);
        run(&mut w, &mut s, &cfg, &mut t, 4.0);
        assert_eq!(look(&w).1, OwlState::Perch);
        let b = body(&w, id);
        assert_eq!(b.support, Some(Support::Ground));
        assert!((b.y - (w.h - FLOOR)).abs() < 0.5);
    }

    #[test]
    fn fox_pounces_naps_and_wakes_for_a_pet() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.fox = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Fox(_)));
        let x = body(&w, id).x;
        // a firefly drifts low, right in front of it
        for f in s.ff.iter_mut() {
            f.x = x + 60.0;
            f.y = w.h - FLOOR - 40.0;
        }
        let i = w.body_index(id).unwrap();
        if let Kind::Fox(f) = &mut w.bodies[i].kind {
            f.next_pounce = 0.0;
        }
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(body(&w, id).support.is_none(), "pounced");
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let i = w.body_index(id).unwrap();
        if let Kind::Fox(f) = &mut w.bodies[i].kind {
            f.state = FoxState::Nap;
        }
        for f in s.ff.iter_mut() {
            f.y = 100.0;
        }
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let state = |w: &World| match &body(w, id).kind {
            Kind::Fox(f) => f.state,
            _ => unreachable!(),
        };
        assert_eq!(state(&w), FoxState::Nap);
        let b = body(&w, id);
        w.cursor_rest = Some((b.x, b.y - 12.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert_eq!(state(&w), FoxState::Wag);
        w.cursor_rest = None;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert_eq!(state(&w), FoxState::Sit);
    }

    #[test]
    fn bats_hang_under_windows_and_wrap_up_when_clicked() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.bats = 1;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 1.0);
        let id = find(&w, |k| matches!(k, Kind::Bat(_)));
        let i = w.body_index(id).unwrap();
        if let Kind::Bat(bt) = &mut w.bodies[i].kind {
            bt.next_hang = 0.0;
        }
        let state = |w: &World| match &body(w, id).kind {
            Kind::Bat(bt) => bt.state,
            _ => unreachable!(),
        };
        let mut hung = false;
        for _ in 0..(60 * 30) {
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
            if state(&w) == BatState::Hang {
                hung = true;
                break;
            }
        }
        assert!(hung, "bat never hung");
        let b = body(&w, id);
        assert!((b.y - 1100.0).abs() < 0.5, "hangs from the window bottom");
        assert!(b.x >= 100.0 && b.x <= 1800.0);
        s.on_click(&mut w, id, t);
        assert_eq!(state(&w), BatState::Wrap);
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        assert_eq!(state(&w), BatState::Wrap);
        // no room under a window that reaches the bottom: it won't hang there
        w.wins[0].bottom = w.h - 20.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert!(matches!(state(&w), BatState::Fly));
    }

    #[test]
    fn raccoon_freezes_when_the_cursor_comes_near() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.raccoon = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let id = find(&w, |k| matches!(k, Kind::Raccoon(_)));
        assert!(body(&w, id).hidden);
        let i = w.body_index(id).unwrap();
        if let Kind::Raccoon(r) = &mut w.bodies[i].kind {
            r.until = 0.0;
        }
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        let state = |w: &World| match &body(w, id).kind {
            Kind::Raccoon(r) => r.state,
            _ => unreachable!(),
        };
        assert_eq!(state(&w), CoonState::Peek);
        assert!(!body(&w, id).hidden);
        run(&mut w, &mut s, &cfg, &mut t, 4.5);
        assert_eq!(state(&w), CoonState::Sneak);
        let b = body(&w, id);
        w.cursor_now = Some((b.x + 60.0, b.y - 30.0));
        w.cursor_moving = true;
        run(&mut w, &mut s, &cfg, &mut t, 0.1);
        assert_eq!(state(&w), CoonState::Freeze);
        w.cursor_moving = false;
        run(&mut w, &mut s, &cfg, &mut t, 1.5);
        assert_eq!(state(&w), CoonState::Scurry);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert_eq!(state(&w), CoonState::Hidden);
        assert!(body(&w, id).hidden);
    }

    #[test]
    fn crickets_chirp_and_hush() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.crickets = true;
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        for b in w.bodies.iter_mut() {
            if let Kind::Cricket(c) = &mut b.kind {
                c.next_chirp = 0.0;
            }
        }
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert!(!s.notes.is_empty(), "chirped");
        for b in w.bodies.iter_mut() {
            if let Kind::Cricket(c) = &mut b.kind {
                c.next_chirp = 0.0;
            }
        }
        let xs: Vec<f32> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Cricket(_)))
            .map(|b| b.x)
            .collect();
        w.cursor_now = Some((xs[0], w.h - 30.0));
        run(&mut w, &mut s, &cfg, &mut t, 0.2);
        let hushed = w.bodies.iter().find(|b| (b.x - xs[0]).abs() < 0.1).unwrap();
        assert!(matches!(&hushed.kind, Kind::Cricket(c) if c.hush_until > t && c.chirp_until < t));
    }
}
