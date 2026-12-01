//! Winter folk: penguin, snow bunny, icicles, robins and snowball splats.

use super::core::{
    Body, BodyId, MarkKind, Support, World, ballistic, move_along, pile_height, surface_of,
};
use super::kinds::{Bunny, Icicle, Kind, PengState, Penguin};
use crate::sprites::snow::{BUNNY_H, S_BUNNY, S_PENG};

pub fn new_penguin(w: &mut World, now: f64) -> BodyId {
    let x = w.rng.range(80.0, (w.w - 80.0).max(81.0));
    let facing = w.rng.sign();
    let until = now + w.rng.range(4.0, 9.0) as f64;
    let id = w.add_body(
        x,
        w.h,
        vec![13.0 * S_PENG],
        Kind::Penguin(Penguin {
            facing,
            state: PengState::Walk,
            until,
            slide_v: 0.0,
            step_acc: 0.0,
            was_air: false,
            plop_until: 0.0,
        }),
    );
    let i = w.body_index(id).unwrap();
    w.bodies[i].support = Some(Support::Ground);
    w.bodies[i].extent = Some([-16.0 * S_PENG, -40.0 * S_PENG, 32.0 * S_PENG, 42.0 * S_PENG]);
    id
}

pub fn new_bunny(w: &mut World, now: f64) -> BodyId {
    let x = w.rng.range(80.0, (w.w - 80.0).max(81.0));
    let facing = w.rng.sign();
    let next_hop = now + w.rng.range(1.0, 2.0) as f64;
    let id = w.add_body(
        x,
        w.h,
        vec![11.0 * S_BUNNY],
        Kind::Bunny(Bunny {
            facing,
            next_hop,
            alert: false,
            was_air: false,
        }),
    );
    let i = w.body_index(id).unwrap();
    w.bodies[i].support = Some(Support::Ground);
    w.bodies[i].extent = Some([
        -16.0 * S_BUNNY,
        -(BUNNY_H - 1.0) * S_BUNNY,
        32.0 * S_BUNNY,
        BUNNY_H * S_BUNNY,
    ]);
    id
}

pub fn penguin_pose(b: &Body, p: &Penguin, now: f64) -> &'static str {
    if p.state == PengState::Slide {
        "slide"
    } else if now < p.plop_until || b.support.is_none() {
        "flap"
    } else if p.state == PengState::Stand {
        "stand"
    } else if (now * 6.0) as i64 % 2 == 0 {
        "walk1"
    } else {
        "walk2"
    }
}

pub fn penguin_tilt(b: &Body, p: &Penguin, now: f64) -> f32 {
    if p.state == PengState::Walk && b.support.is_some() {
        ((now * 12.0).sin() * 7.0) as f32
    } else {
        0.0
    }
}

pub fn penguin_slide(b: &Body, p: &mut Penguin) {
    if b.support.is_some() {
        p.state = PengState::Slide;
        p.slide_v = 300.0 * p.facing;
    }
}

pub fn update_penguin(
    b: &mut Body,
    p: &mut Penguin,
    w: &mut World,
    now: f64,
    dt: f32,
    footprints: bool,
) {
    if b.dragging {
        return;
    }
    if b.support.is_none() {
        p.was_air = true;
        return;
    }
    if p.was_air {
        p.was_air = false;
        p.plop_until = now + 0.6;
        w.sparkle(b.x, b.y - 4.0, 10.0, 8);
        if p.state == PengState::Slide {
            p.state = PengState::Stand;
            p.until = now + 1.2;
        }
    }
    let surf = surface_of(w, b);
    if p.state == PengState::Slide {
        if !move_along(w, b, p.slide_v * dt, 10.0, 1.0) {
            p.slide_v = -p.slide_v * 0.4;
            p.facing = -p.facing;
        }
        p.slide_v *= 1.0 - 0.7 * dt;
        if let Some((which, lx, _)) = &surf {
            let pile = match which {
                None => Some(&mut w.ground),
                Some(a) => w.piles.get_mut(a),
            };
            if let Some(pile) = pile {
                let i = ((lx / super::core::BIN) as usize).min(pile.h.len() - 1);
                pile.h[i] = (pile.h[i] - 0.6).max(0.0);
            }
        }
        if p.slide_v.abs() < 25.0 {
            p.state = PengState::Stand;
            p.until = now + 1.0;
        }
        return;
    }
    if p.state == PengState::Stand {
        if now > p.until {
            p.state = PengState::Walk;
            p.until = now + w.rng.range(5.0, 10.0) as f64;
        }
        return;
    }
    let step = p.facing * 26.0 * dt;
    if !move_along(w, b, step, 16.0, 0.15) {
        p.facing = -p.facing;
    }
    p.step_acc += step.abs();
    if let Some((which, lx, _)) = &surf
        && p.step_acc > 22.0
        && footprints
        && pile_height(w, which, *lx, 2.0) > 3.0
    {
        p.step_acc = 0.0;
        let pile = match which {
            None => Some(&mut w.ground),
            Some(a) => w.piles.get_mut(a),
        };
        if let Some(pile) = pile {
            pile.add_mark(*lx, MarkKind::Penguin, now);
        }
    }
    if now > p.until {
        let r = w.rng.f();
        if r < 0.25 {
            penguin_slide(b, p);
        } else if r < 0.6 {
            p.state = PengState::Stand;
            p.until = now + w.rng.range(1.5, 3.5) as f64;
        } else {
            p.facing = -p.facing;
            p.until = now + w.rng.range(5.0, 10.0) as f64;
        }
    }
}

pub fn bunny_pose(b: &Body, s: &Bunny) -> &'static str {
    if b.support.is_none() {
        "hop"
    } else if s.alert {
        "alert"
    } else {
        "sit"
    }
}

pub fn bunny_hop(b: &mut Body, s: &mut Bunny, w: &mut World, big: bool) {
    let Some(sup) = b.support.clone() else { return };
    if big && !w.wins.is_empty() {
        let win = w.wins[w.rng.below(w.wins.len())].clone();
        if win.width > 80.0 && ((win.left + win.right) / 2.0 - b.x).abs() < 900.0 {
            let tx = w.rng.range(win.left + 20.0, win.right - 20.0);
            s.facing = if tx > b.x { 1.0 } else { -1.0 };
            let ty = win.base
                - w.piles
                    .get(&win.addr)
                    .map_or(0.0, |p| p.height_under(tx - win.left, 4.0));
            ballistic(b, tx, ty, 50.0);
            return;
        }
    }
    let d = w.rng.range(30.0, 70.0) * s.facing;
    let (tx, ty) = match &sup {
        Support::Ground => {
            let tx = b.x + d;
            if tx < 20.0 || tx > w.w - 20.0 {
                s.facing = -s.facing;
                return;
            }
            (tx, w.surface_y(&sup, tx).unwrap_or(w.h))
        }
        Support::Win(addr, dx) => {
            let Some(win) = w.win(addr).cloned() else {
                return;
            };
            let ndx = dx + d;
            if ndx < 14.0 || ndx > win.width - 14.0 {
                s.facing = -s.facing;
                return;
            }
            (win.left + ndx, w.surface_y(&sup, ndx).unwrap_or(win.base))
        }
        Support::Body(..) => return,
    };
    ballistic(b, tx, ty, 22.0);
}

pub fn update_bunny(b: &mut Body, s: &mut Bunny, w: &mut World, now: f64, footprints: bool) {
    if b.dragging {
        return;
    }
    if b.support.is_none() {
        s.was_air = true;
        return;
    }
    if s.was_air {
        s.was_air = false;
        if let Some((which, lx, _)) = surface_of(w, b)
            && footprints
            && pile_height(w, &which, lx, 2.0) > 3.0
        {
            let pile = match &which {
                None => Some(&mut w.ground),
                Some(a) => w.piles.get_mut(a),
            };
            if let Some(p) = pile {
                p.add_mark(lx, MarkKind::Paw, now);
            }
        }
    }
    s.alert = w
        .cursor_rest
        .is_some_and(|c| (c.0 - b.x).abs() < 220.0 && c.1 - b.y > -220.0 && c.1 - b.y < 60.0);
    if s.alert {
        let c = w.cursor_rest.unwrap();
        s.facing = if c.0 > b.x { 1.0 } else { -1.0 };
        s.next_hop = now + 1.0;
        return;
    }
    if now > s.next_hop {
        s.next_hop = now + w.rng.range(0.7, 1.8) as f64;
        if w.rng.chance(0.15) {
            s.facing = -s.facing;
        }
        let big = w.rng.chance(0.08);
        bunny_hop(b, s, w, big);
    }
}

pub fn bunny_startle(b: &mut Body, s: &mut Bunny, w: &mut World) {
    s.alert = false;
    s.facing = -s.facing;
    bunny_hop(b, s, w, true);
}

// ───────────── icicles ─────────────

pub fn new_icicle(w: &mut World, addr: &str, dx: f32) -> BodyId {
    let ic = Icicle {
        addr: addr.to_string(),
        dx,
        width: w.rng.range(5.0, 9.0),
        max_len: w.rng.range(12.0, 34.0),
        length: 2.0,
        grow: w.rng.range(0.08, 0.2),
        wobble: 0.0,
        hovered: false,
    };
    let id = w.new_id();
    let mut b = Body::new(id, 0.0, 0.0, vec![4.0], Kind::Icicle(ic));
    b.fixed = true;
    b.hidden = true;
    w.bodies.insert(0, b);
    id
}

pub fn icicle_extent(ic: &Icicle, fixed: bool) -> [f32; 4] {
    if fixed {
        [-ic.width / 2.0 - 2.0, -2.0, ic.width + 4.0, ic.length + 4.0]
    } else {
        [
            -ic.width / 2.0 - 2.0,
            -ic.length - 2.0,
            ic.width + 4.0,
            ic.length + 4.0,
        ]
    }
}

pub fn icicle_snap(b: &mut Body, ic: &Icicle) {
    if b.fixed {
        b.fixed = false;
        b.support = None;
        b.y += ic.length; // fall tip-first
        b.vy = 0.0;
        b.extent = Some(icicle_extent(ic, false));
    }
}

pub fn update_icicle(b: &mut Body, ic: &mut Icicle, w: &mut World, dt: f32, time_scale: f32) {
    if b.fixed {
        if b.dragging {
            icicle_snap(b, ic);
            return;
        }
        if let Some(win) = w.win(&ic.addr).cloned() {
            if ic.dx > win.width - 4.0 {
                b.gone = true;
                return;
            }
            b.x = win.left + ic.dx;
            b.y = win.bottom;
            b.hidden = false;
        } else if w.alive.contains(&ic.addr) {
            b.hidden = true;
        } else {
            b.gone = true;
            return;
        }
        ic.length = (ic.length + ic.grow * dt * time_scale).min(ic.max_len);
        b.extent = Some(icicle_extent(ic, true));
        // hover: wobble and tinkle
        let over = w.cursor_now.is_some_and(|c| {
            (c.0 - b.x).abs() < ic.width / 2.0 + 6.0
                && c.1 > b.y - 4.0
                && c.1 < b.y + ic.length + 6.0
        });
        if over && !ic.hovered {
            ic.wobble = 1.0;
            for _ in 0..3 {
                let (vx, vy) = (w.rng.range(-30.0, 30.0), w.rng.range(-40.0, 10.0));
                w.add_debris(b.x, b.y + ic.length, vx, vy, 1.4, 0.4);
            }
        }
        ic.hovered = over;
    } else if b.support.is_some() {
        // landed: shatter
        for _ in 0..2 {
            w.sparkle(b.x, b.y - 3.0, 8.0, 7);
        }
        b.gone = true;
    }
    ic.wobble *= 1.0 - 3.0 * dt;
}

// ───────────── splats & robins ─────────────

#[derive(Clone, Debug)]
pub struct Splat {
    pub addr: String,
    pub dx: f32,
    pub dy: f32,
    pub seed: u64,
    pub scale: f32,
    pub born: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Perch {
    Snowman(BodyId),
    Icicle(BodyId),
    Win(String, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RobinState {
    In,
    Perch,
    Out,
}

#[derive(Clone, Debug)]
pub struct Robin {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub state: RobinState,
    pub perch: Perch,
    p0: (f32, f32),
    t0: f64,
    dur: f32,
    dest: (f32, f32),
    leave_at: f64,
    next_chirp: f64,
    pub gone: bool,
}

pub fn perch_pos(w: &World, p: &Perch) -> Option<(f32, f32)> {
    match p {
        Perch::Snowman(id) => {
            let b = &w.bodies[w.body_index(*id)?];
            (!b.hidden && !b.dragging && b.extent.is_some())
                .then(|| (b.x + b.r() * 0.1, b.bbox()[1] + 6.0))
        }
        Perch::Icicle(id) => {
            let b = &w.bodies[w.body_index(*id)?];
            (b.fixed && !b.hidden).then_some((b.x, b.y + 1.0))
        }
        Perch::Win(addr, dx) => {
            let win = w.win(addr)?;
            Some((
                win.left + dx,
                win.base - w.piles.get(addr).map_or(0.0, |p| p.height_under(*dx, 3.0)),
            ))
        }
    }
}

impl Robin {
    pub fn new(w: &mut World, perch: Perch, now: f64) -> Robin {
        let side = w.rng.sign();
        let p0 = (
            w.w / 2.0 + side * (w.w / 2.0 + 40.0),
            w.rng.range(40.0, 200.0),
        );
        let leave_at = now + w.rng.range(18.0, 40.0) as f64;
        Robin {
            x: p0.0,
            y: p0.1,
            facing: 1.0,
            state: RobinState::In,
            perch,
            p0,
            t0: now,
            dur: 2.4,
            dest: (0.0, 0.0),
            leave_at,
            next_chirp: now + 3.0,
            gone: false,
        }
    }

    pub fn pose(&self, now: f64) -> &'static str {
        if self.state == RobinState::Perch {
            "perch"
        } else if (now * 12.0) as i64 % 2 == 0 {
            "up"
        } else {
            "down"
        }
    }

    pub fn fly_off(&mut self, w: &mut World, now: f64) {
        if self.state == RobinState::Out {
            return;
        }
        self.state = RobinState::Out;
        self.p0 = (self.x, self.y);
        self.t0 = now;
        self.dest = (self.x + w.rng.sign() * w.w * 0.6, -60.0);
        self.facing = if self.dest.0 > self.x { 1.0 } else { -1.0 };
        self.dur = 1.8;
    }

    /// Returns a chirp position when it sings.
    pub fn update(&mut self, w: &mut World, now: f64) -> Option<(f32, f32)> {
        let tgt = if self.state != RobinState::Out {
            perch_pos(w, &self.perch)
        } else {
            None
        };
        if self.state != RobinState::Out && tgt.is_none() {
            self.fly_off(w, now);
        }
        let mut chirp = None;
        match self.state {
            RobinState::In => {
                let tgt = tgt.unwrap();
                let f = (((now - self.t0) as f32) / self.dur).min(1.0);
                let mid = ((self.p0.0 + tgt.0) / 2.0, self.p0.1.min(tgt.1) - 120.0);
                self.x =
                    (1.0 - f).powi(2) * self.p0.0 + 2.0 * (1.0 - f) * f * mid.0 + f * f * tgt.0;
                self.y =
                    (1.0 - f).powi(2) * self.p0.1 + 2.0 * (1.0 - f) * f * mid.1 + f * f * tgt.1;
                self.facing = if tgt.0 >= self.p0.0 { 1.0 } else { -1.0 };
                if f >= 1.0 {
                    self.state = RobinState::Perch;
                }
            }
            RobinState::Perch => {
                let tgt = tgt.unwrap();
                self.x = tgt.0;
                self.y = tgt.1;
                if now > self.next_chirp {
                    self.next_chirp = now + w.rng.range(2.5, 6.0) as f64;
                    chirp = Some((self.x + self.facing * 8.0, self.y - 20.0));
                }
                if now > self.leave_at {
                    self.fly_off(w, now);
                }
            }
            RobinState::Out => {
                let f = (((now - self.t0) as f32) / self.dur).min(1.0);
                self.x = self.p0.0 + (self.dest.0 - self.p0.0) * f;
                self.y = self.p0.1 + (self.dest.1 - self.p0.1) * f
                    - (f * std::f32::consts::PI).sin() * 60.0;
                if f >= 1.0 {
                    self.gone = true;
                }
            }
        }
        if self.state != RobinState::Out
            && let Some(c) = w.cursor_now
            && w.cursor_moving
            && ((c.0 - self.x).powi(2) + (c.1 - self.y).powi(2)).sqrt() < 90.0
        {
            self.fly_off(w, now);
        }
        chirp
    }
}
