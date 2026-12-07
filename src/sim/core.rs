//! Per-monitor world shared by every weather: window geometry, heightmap piles
//! (snow, water or leaves), short-lived particles and draggable "bodies" that
//! sit on window tops / the ground / each other.

use crate::config::Config;
use crate::sim::kinds::Kind;
use crate::util::Rng;
use std::collections::{HashMap, HashSet};

pub const BIN: f32 = 3.0; // px per pile column
pub const LANDER_FRACTION: f32 = 0.18;
pub const LAND_CHANCE: f32 = 0.6;
pub const REPOSE: f32 = 1.0;
pub const GRAVITY: f32 = 900.0;
pub const STACK: f32 = 0.82;
pub const CIRCLE_WINDOW: f64 = 1.5;

// ───────────────────────────── piles ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarkKind {
    Angel,
    Paw,
    Penguin,
}

#[derive(Clone, Debug)]
pub struct Mark {
    pub lx: f32,
    pub kind: MarkKind,
    pub born: f64,
    pub h0: f32,
}

/// A 1D heightmap of stuff sitting on a horizontal edge.
#[derive(Clone, Debug)]
pub struct Pile {
    pub h: Vec<f32>,
    pub cap: f32,
    pub repose: f32,
    pub spill: [f32; 2],
    pub marks: Vec<Mark>,
}

fn bins_for(width: f32) -> usize {
    ((width / BIN).ceil() as usize).max(2)
}

impl Pile {
    pub fn new(width: f32, cap: f32) -> Pile {
        Pile {
            h: vec![0.0; bins_for(width)],
            cap,
            repose: REPOSE,
            spill: [0.0; 2],
            marks: vec![],
        }
    }

    pub fn width(&self) -> f32 {
        self.h.len() as f32 * BIN
    }

    pub fn max(&self) -> f32 {
        self.h.iter().copied().fold(0.0, f32::max)
    }

    pub fn height_under(&self, lx: f32, half: f32) -> f32 {
        let n = self.h.len();
        let a = (((lx - half) / BIN) as isize).clamp(0, n as isize - 1) as usize;
        let b = ((((lx + half) / BIN) as isize) + 1).clamp(a as isize + 1, n as isize) as usize;
        self.h[a..b].iter().copied().fold(0.0, f32::max)
    }

    pub fn resize(&mut self, width: f32) {
        let n = bins_for(width);
        if n != self.h.len() {
            let old = std::mem::take(&mut self.h);
            let m = old.len();
            self.h = (0..n)
                .map(|i| {
                    let f = if n > 1 {
                        i as f32 / (n - 1) as f32 * (m - 1) as f32
                    } else {
                        0.0
                    };
                    let i0 = f.floor() as usize;
                    let i1 = (i0 + 1).min(m - 1);
                    old[i0] + (old[i1] - old[i0]) * (f - i0 as f32)
                })
                .collect();
        }
    }

    /// Add stuff at a local x (5-column spread).
    pub fn deposit(&mut self, lx: f32, amount: f32) {
        let n = self.h.len() as isize;
        let idx = (lx / BIN) as isize;
        for (off, w) in [(-2, 0.1), (-1, 0.22), (0, 0.36), (1, 0.22), (2, 0.1)] {
            let j = (idx + off).clamp(0, n - 1) as usize;
            self.h[j] = (self.h[j] + amount * w).min(self.cap);
        }
    }

    /// Avalanche steep slopes; returns what spilled off (left, right).
    pub fn settle(&mut self) -> [f32; 2] {
        let h = &mut self.h;
        let n = h.len();
        for _ in 0..3 {
            for i in 0..n - 1 {
                let d = h[i + 1] - h[i];
                let excess = d.abs() - self.repose;
                if excess > 0.0 {
                    let flow = d.signum() * excess * 0.25;
                    h[i] += flow;
                    h[i + 1] -= flow;
                }
            }
        }
        let mut out = [0.0; 2];
        for (side, i) in [(0usize, 0usize), (1, n - 1)] {
            let excess = h[i] - self.repose * 1.5;
            if excess > 0.0 {
                let take = excess * 0.3;
                h[i] -= take;
                out[side] = take;
            }
        }
        for v in h.iter_mut() {
            *v = v.max(0.0);
        }
        out
    }

    /// Remove stuff under circular brush samples; returns (column x, amount) for every column touched.
    pub fn wipe(
        &mut self,
        base_y: f32,
        left: f32,
        samples: &[(f32, f32)],
        r: f32,
    ) -> Vec<(f32, f32)> {
        let n = self.h.len();
        let mut removed = vec![0.0f32; n];
        for &(sx, sy) in samples {
            let i0 = (((sx - r - left) / BIN).floor() as isize).clamp(0, n as isize) as usize;
            let i1 = (((sx + r - left) / BIN).ceil() as isize + 1).clamp(0, n as isize) as usize;
            for i in i0..i1 {
                let x = left + (i as f32 + 0.5) * BIN;
                let dx = x - sx;
                if dx.abs() >= r {
                    continue;
                }
                let half = (r * r - dx * dx).max(0.0).sqrt();
                let (top, bot) = (sy - half, sy + half);
                let h = self.h[i];
                if top < base_y && bot > base_y - h {
                    let new = (base_y - bot).max(0.0).min(h);
                    removed[i] += h - new;
                    self.h[i] = new;
                }
            }
        }
        removed
            .iter()
            .enumerate()
            .filter(|(_, r)| **r > 0.0)
            .map(|(i, r)| (left + (i as f32 + 0.5) * BIN, *r))
            .collect()
    }

    pub fn add_mark(&mut self, lx: f32, kind: MarkKind, now: f64) {
        let h0 = self.height_under(lx, 2.0);
        self.marks.push(Mark {
            lx,
            kind,
            born: now,
            h0,
        });
        if self.marks.len() > 40 {
            self.marks.remove(0);
        }
    }
}

// ───────────────────────────── particles ─────────────────────────────

/// Debris: life < 0 means it lands again; life >= 0 are puffs that dissolve.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub life: f32,
}

// ───────────────────────────── bodies ─────────────────────────────

pub type BodyId = u64;

#[derive(Clone, Debug, PartialEq)]
pub enum Support {
    Win(String, f32),
    Ground,
    Body(BodyId, f32),
}

#[derive(Clone, Debug)]
pub struct Body {
    pub id: BodyId,
    pub x: f32,
    pub y: f32, // bottom contact point
    pub radii: Vec<f32>,
    pub vx: f32,
    pub vy: f32,
    pub support: Option<Support>,
    pub dragging: bool,
    pub hidden: bool,
    pub fixed: bool,
    pub gone: bool,
    pub thrown: bool,
    pub extent: Option<[f32; 4]>, // rect relative to (x, y)
    pub kind: Kind,
}

impl Body {
    pub fn new(id: BodyId, x: f32, y: f32, radii: Vec<f32>, kind: Kind) -> Body {
        Body {
            id,
            x,
            y,
            radii,
            vx: 0.0,
            vy: 0.0,
            support: None,
            dragging: false,
            hidden: false,
            fixed: false,
            gone: false,
            thrown: false,
            extent: None,
            kind,
        }
    }

    pub fn placeholder() -> Body {
        Body::new(0, 0.0, 0.0, vec![1.0], Kind::Empty)
    }

    pub fn r(&self) -> f32 {
        self.radii[0]
    }

    pub fn is_ball(&self) -> bool {
        matches!(self.kind, Kind::Ball)
    }

    pub fn is_snowman(&self) -> bool {
        matches!(self.kind, Kind::Snowman(_))
    }

    pub fn top(&self) -> f32 {
        self.y - 2.0 * self.r()
    }

    pub fn centers(&self) -> Vec<(f32, f32, f32)> {
        let mut out = vec![];
        let mut cy = 0.0;
        let mut prev: Option<f32> = None;
        for &r in &self.radii {
            cy = match prev {
                None => self.y - r,
                Some(p) => cy - (p + r) * STACK,
            };
            out.push((self.x, cy, r));
            prev = Some(r);
        }
        out
    }

    pub fn bbox(&self) -> [f32; 4] {
        if let Some([ex, ey, ew, eh]) = self.extent {
            return [self.x + ex, self.y + ey, ew, eh];
        }
        let r = self.r();
        [self.x - r, self.y - 2.0 * r, 2.0 * r, 2.0 * r]
    }

    pub fn hit(&self, px: f32, py: f32) -> bool {
        if !self.is_ball() {
            let [x, y, w, h] = self.bbox();
            return px >= x && px <= x + w && py >= y && py <= y + h;
        }
        ((px - self.x).powi(2) + (py - (self.y - self.r())).powi(2)).sqrt() <= self.r() + 4.0
    }
}

// ───────────────────────────── world ─────────────────────────────

#[derive(Clone, Debug)]
pub struct Win {
    pub addr: String,
    pub left: f32,
    pub base: f32, // top edge (pile base), local
    pub width: f32,
    pub right: f32,
    pub bottom: f32,
}

pub struct World {
    pub name: String,
    pub w: f32,
    pub h: f32,
    pub rng: Rng,
    pub ground: Pile,
    pub piles: HashMap<String, Pile>,
    pub wins: Vec<Win>, // visible, stacking bottom -> top
    pub alive: HashSet<String>,
    pub hidden: bool,
    pub debris: Vec<Particle>,
    pub bodies: Vec<Body>,
    pub drag: Option<BodyId>,
    next_id: BodyId,
    /// Cursor in local coordinates (None when it's on another monitor).
    pub cursor_now: Option<(f32, f32)>,
    pub cursor_moving: bool,
    pub cursor_rest: Option<(f32, f32)>,
    /// Events for the rest of the program (OpenRGB sparkles, lightning, …).
    pub events: Vec<crate::sim::Event>,
    pub dozers: Vec<crate::sim::dozer::Dozer>,
    /// How far above the screen's bottom edge the ground is (summer night's grass).
    pub floor: f32,
}

impl World {
    /// Is (x, y) over a window? Falling bits there are hidden when they
    /// should pass behind windows.
    pub fn covered(&self, x: f32, y: f32) -> bool {
        self.wins
            .iter()
            .any(|w| x >= w.left && x < w.right && y >= w.base && y < w.bottom)
    }

    pub fn new(name: &str, w: f32, h: f32, cfg: &Config) -> World {
        World {
            name: name.to_string(),
            w,
            h,
            rng: Rng::from_time(),
            ground: Pile::new(w, cfg.max_pile_ground),
            piles: HashMap::new(),
            wins: vec![],
            alive: HashSet::new(),
            hidden: false,
            debris: vec![],
            bodies: vec![],
            drag: None,
            next_id: 1,
            cursor_now: None,
            cursor_moving: false,
            cursor_rest: None,
            events: vec![],
            dozers: vec![],
            floor: 0.0,
        }
    }

    pub fn new_id(&mut self) -> BodyId {
        self.next_id += 1;
        self.next_id
    }

    pub fn add_body(&mut self, x: f32, y: f32, radii: Vec<f32>, kind: Kind) -> BodyId {
        let id = self.new_id();
        self.bodies.push(Body::new(id, x, y, radii, kind));
        id
    }

    pub fn body_index(&self, id: BodyId) -> Option<usize> {
        self.bodies.iter().position(|b| b.id == id)
    }

    pub fn win(&self, addr: &str) -> Option<&Win> {
        self.wins.iter().find(|w| w.addr == addr)
    }
    /// Every pile with its (left, base) in local coordinates, ground last.
    pub fn pile_targets(&self) -> Vec<(Option<String>, f32, f32)> {
        let mut v: Vec<_> = self
            .wins
            .iter()
            .map(|w| (Some(w.addr.clone()), w.left, w.base))
            .collect();
        v.push((None, 0.0, self.h));
        v
    }

    fn pile_by(&mut self, addr: &Option<String>) -> Option<&mut Pile> {
        match addr {
            None => Some(&mut self.ground),
            Some(a) => self.piles.get_mut(a),
        }
    }

    // ── particles ──

    pub fn add_debris(&mut self, x: f32, y: f32, vx: f32, vy: f32, size: f32, life: f32) {
        self.debris.push(Particle {
            x,
            y,
            vx,
            vy,
            size,
            life,
        });
        if self.debris.len() > 1500 {
            let extra = self.debris.len() - 1500;
            self.debris.drain(..extra);
        }
    }

    pub fn sparkle(&mut self, x: f32, y: f32, r: f32, n: usize) {
        for _ in 0..n {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let (s, c) = a.sin_cos();
            let v = self.rng.range(40.0, 120.0);
            let size = self.rng.range(1.6, 3.0);
            let life = self.rng.range(0.4, 0.8);
            self.add_debris(x + c * r, y + s * r, c * v, s * v - 40.0, size, life);
        }
    }

    pub fn step_debris(&mut self, dt: f32) {
        if self.debris.is_empty() {
            return;
        }
        let mut keep = Vec::with_capacity(self.debris.len());
        let deb = std::mem::take(&mut self.debris);
        for mut p in deb {
            let oy = p.y;
            let puff = p.life >= 0.0;
            p.vy += if puff { GRAVITY * 0.12 } else { GRAVITY * 0.35 } * dt;
            p.vx *= 1.0 - 2.5 * dt;
            p.vy = p.vy.min(260.0);
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if puff {
                p.life -= dt;
                if p.life < 0.4 {
                    p.size *= 1.0 - 2.2 * dt;
                }
                if p.life <= 0.0 {
                    continue;
                }
            } else {
                // lands on the topmost window edge it crosses, or the ground
                let mut landed = false;
                for w in self.wins.iter().rev() {
                    let inside = p.x >= w.left && p.x < w.right;
                    if inside && oy < w.base && p.y >= w.base && p.vy > 0.0 {
                        if let Some(pile) = self.piles.get_mut(&w.addr) {
                            pile.deposit(p.x - w.left, p.size * 2.2);
                        }
                        landed = true;
                        break;
                    }
                    if inside && p.y >= w.base && p.y < w.bottom {
                        break; // hidden behind a higher window
                    }
                }
                if landed {
                    continue;
                }
                if p.y >= self.h - 1.0 {
                    self.ground.deposit(p.x, p.size * 2.2);
                    continue;
                }
            }
            if p.x > -50.0 && p.x < self.w + 50.0 && p.y < self.h + 10.0 {
                keep.push(p);
            }
        }
        self.debris = keep;
    }

    /// Run the cursor brush over every pile. Returns (x, surface y, amount) per touched column.
    pub fn wipe_collect(&mut self, a: (f32, f32), b: (f32, f32), r: f32) -> Vec<(f32, f32, f32)> {
        let dist = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        if dist < 0.5 {
            return vec![];
        }
        let k = ((dist / (r * 0.5)) as usize).max(1);
        let samples: Vec<(f32, f32)> = (1..=k)
            .map(|i| {
                let f = i as f32 / k as f32;
                (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
            })
            .collect();
        let mut out = vec![];
        for (addr, left, base) in self.pile_targets() {
            if let Some(pile) = self.pile_by(&addr) {
                for (x, amt) in pile.wipe(base, left, &samples, r) {
                    out.push((x, base, amt));
                }
            }
        }
        out
    }

    /// Default brush: wipe and throw dissolving puffs in the direction of motion.
    pub fn wipe(&mut self, a: (f32, f32), b: (f32, f32), dt: f32, r: f32) -> f32 {
        let hits = self.wipe_collect(a, b, r);
        let vx = ((b.0 - a.0) / dt.max(1e-3)).clamp(-2200.0, 2200.0) * 0.55;
        let vy = ((b.1 - a.1) / dt.max(1e-3)).clamp(-2200.0, 2200.0) * 0.55;
        let mut total = 0.0;
        for (x, base, amt) in hits {
            total += amt;
            if amt <= 0.05 {
                continue;
            }
            let count = ((amt / 7.0 + self.rng.f()) as usize).min(2);
            for _ in 0..count {
                let y = base - self.rng.f() * amt.max(2.0);
                let (jx, nvx, nvy) = (
                    self.rng.range(-1.5, 1.5),
                    self.rng.normal(0.0, 70.0),
                    self.rng.range(40.0, 160.0),
                );
                let size = self.rng.range(2.0, 3.8);
                let life = self.rng.range(0.5, 1.1);
                self.add_debris(x + jx, y, vx + nvx, vy - nvy, size, life);
            }
        }
        total
    }

    /// Throw part of a pile into the air as debris that lands again.
    /// Knock `frac` of a pile off (a window was flung or closed). Returns where
    /// the material came from, `(x, y, amount)`, for the mode to throw about.
    pub fn shake_pile(
        &mut self,
        pile: &mut Pile,
        left: f32,
        base: f32,
        frac: f32,
    ) -> Vec<(f32, f32, f32)> {
        let mut spots = vec![];
        for i in 0..pile.h.len() {
            let take = pile.h[i] * frac;
            pile.h[i] -= take;
            if take > 0.5 {
                spots.push((left + i as f32 * BIN, base, take));
            }
        }
        spots
    }

    /// Shaken-off material as clumps that fall and land again (snow, water).
    pub fn shaken_debris(&mut self, spots: &[(f32, f32, f32)]) {
        for &(x, y, take) in spots {
            let n = ((take / 3.0) as usize + 1).min(4);
            for _ in 0..n {
                let (dy, vx, vy, s) = (
                    self.rng.range(0.0, 6.0),
                    self.rng.normal(0.0, 40.0),
                    self.rng.range(-30.0, 30.0),
                    self.rng.range(2.4, 4.2),
                );
                self.add_debris(x, y - dy, vx, vy, s, -1.0);
            }
        }
    }

    pub fn burst(&mut self, id: BodyId) {
        if let Some(i) = self.body_index(id) {
            let b = self.bodies.remove(i);
            for (cx, cy, r) in b.centers() {
                self.sparkle(cx, cy, r, (r * 1.5) as usize);
            }
        }
    }

    // ── bodies ──

    fn rests_on(&self, mut i: usize, other: BodyId) -> bool {
        for _ in 0..8 {
            match &self.bodies[i].support {
                Some(Support::Body(id, _)) => {
                    if *id == other {
                        return true;
                    }
                    match self.body_index(*id) {
                        Some(j) => i = j,
                        None => return false,
                    }
                }
                _ => return false,
            }
        }
        false
    }

    /// Every surface under a body's footprint: (y, support).
    pub fn surfaces(&self, i: usize) -> Vec<(f32, Support)> {
        let b = &self.bodies[i];
        let (x, half) = (b.x, b.r() * 0.5);
        let mut out = vec![];
        for w in &self.wins {
            if x >= w.left && x < w.right {
                let h = self
                    .piles
                    .get(&w.addr)
                    .map_or(0.0, |p| p.height_under(x - w.left, half));
                out.push((w.base - h, Support::Win(w.addr.clone(), x - w.left)));
            }
        }
        out.push((
            self.h - self.floor - self.ground.height_under(x, half),
            Support::Ground,
        ));
        for (j, o) in self.bodies.iter().enumerate() {
            if j == i
                || !o.is_ball()
                || o.dragging
                || o.hidden
                || o.support.is_none()
                || (x - o.x).abs() > o.r() * 0.8
            {
                continue;
            }
            if self.rests_on(j, b.id) {
                continue;
            }
            out.push((
                o.top() + o.r() * (1.0 - STACK) * 2.0,
                Support::Body(o.id, x - o.x),
            ));
        }
        out
    }

    /// Physics for every body. Returns ids of balls that just landed on another ball.
    pub fn step_bodies(&mut self, dt: f32) -> Vec<BodyId> {
        let n = self.bodies.len();
        let mut done = vec![false; n];
        let mut stacked = vec![];
        for i in 0..n {
            self.resolve(i, dt, &mut done, &mut stacked);
        }
        stacked
    }

    fn resolve(&mut self, i: usize, dt: f32, done: &mut [bool], stacked: &mut Vec<BodyId>) {
        if done[i] {
            return;
        }
        done[i] = true;
        if self.bodies[i].dragging
            || self.bodies[i].fixed
            || matches!(self.bodies[i].kind, Kind::Empty)
        {
            return;
        }
        let support = self.bodies[i].support.clone();
        match support {
            None => self.fall(i, dt, stacked),
            Some(Support::Win(addr, dx)) => {
                if let Some(w) = self.win(&addr).cloned() {
                    if dx >= 0.0 && dx < w.width {
                        let half = self.bodies[i].r() * 0.5;
                        let h = self
                            .piles
                            .get(&addr)
                            .map_or(0.0, |p| p.height_under(dx, half));
                        let b = &mut self.bodies[i];
                        b.x = w.left + dx;
                        b.y = w.base - h;
                        b.hidden = false;
                    } else {
                        self.bodies[i].support = None;
                    }
                } else if self.alive.contains(&addr) {
                    self.bodies[i].hidden = true; // window is on another workspace
                } else {
                    self.bodies[i].support = None;
                    self.bodies[i].hidden = false;
                }
            }
            Some(Support::Ground) => {
                let half = self.bodies[i].r() * 0.5;
                let h = self.ground.height_under(self.bodies[i].x, half);
                let floor = self.floor;
                let b = &mut self.bodies[i];
                b.y = self.h - floor - h;
                b.hidden = false;
            }
            Some(Support::Body(id, dx)) => {
                let j = self.body_index(id);
                if let Some(j) = j {
                    self.resolve(j, dt, done, stacked);
                }
                let ok = j.map(|j| {
                    let o = &self.bodies[j];
                    o.support.is_some() && !o.dragging && o.is_ball()
                });
                if ok == Some(true) {
                    let o = &self.bodies[j.unwrap()];
                    let (ox, otop, orr, ohid) = (o.x, o.top(), o.r(), o.hidden);
                    let b = &mut self.bodies[i];
                    b.x = ox + dx;
                    b.y = otop + orr * (1.0 - STACK) * 2.0;
                    b.hidden = ohid;
                } else {
                    self.bodies[i].support = None;
                }
            }
        }
    }

    fn fall(&mut self, i: usize, dt: f32, stacked: &mut Vec<BodyId>) {
        let w = self.w;
        let h = self.h;
        let prev;
        let new;
        {
            let b = &mut self.bodies[i];
            prev = b.y;
            b.vy = (b.vy + GRAVITY * dt).min(1500.0);
            if b.is_ball() {
                b.vx *= 1.0 - 1.5 * dt;
            }
            b.x += b.vx * dt;
            let r = b.r();
            if b.x < r || b.x > w - r {
                b.x = b.x.clamp(r, (w - r).max(r));
                b.vx *= -0.4;
            }
            new = b.y + b.vy * dt;
        }
        if self.bodies[i].vy > 0.0 {
            let hits: Vec<_> = self
                .surfaces(i)
                .into_iter()
                .filter(|(sy, _)| prev - 1.0 <= *sy && *sy <= new)
                .collect();
            if let Some((sy, sup)) = hits
                .into_iter()
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
            {
                let is_body = matches!(sup, Support::Body(..));
                let b = &mut self.bodies[i];
                b.y = sy;
                b.vx = 0.0;
                b.vy = 0.0;
                b.support = Some(sup);
                if is_body {
                    stacked.push(b.id);
                }
                return;
            }
        }
        let b = &mut self.bodies[i];
        b.y = new;
        if b.y > h + 4.0 * b.r() {
            b.y = h - 1.0;
            b.vy = 0.0;
        }
    }

    /// Surface height (screen y) at a local x on a support.
    pub fn surface_y(&self, support: &Support, lx: f32) -> Option<f32> {
        match support {
            Support::Ground => Some(self.h - self.floor - self.ground.height_under(lx, 4.0)),
            Support::Win(addr, _) => {
                let w = self.win(addr)?;
                Some(
                    w.base
                        - self
                            .piles
                            .get(addr)
                            .map_or(0.0, |p| p.height_under(lx, 4.0)),
                )
            }
            Support::Body(..) => None,
        }
    }
}

// ───────────────────────────── critter helpers ─────────────────────────────

/// Give `b` the velocity to jump from where it is to (tx, ty).
pub fn ballistic(b: &mut Body, tx: f32, ty: f32, extra: f32) {
    let g = GRAVITY;
    let h = (b.y - ty + extra).max(40.0);
    let t_up = (2.0 * h / g).sqrt();
    let t_down = (2.0 * (ty - (b.y - h)).max(1.0) / g).sqrt();
    b.vx = (tx - b.x) / (t_up + t_down);
    b.vy = -(2.0 * g * h).sqrt();
    b.support = None;
}

/// The pile under a supported body: (which pile, local x, surface width if a window).
pub fn surface_of(world: &World, b: &Body) -> Option<(Option<String>, f32, Option<f32>)> {
    match &b.support {
        Some(Support::Ground) => Some((None, b.x, None)),
        Some(Support::Win(addr, dx)) => world
            .win(addr)
            .map(|w| (Some(addr.clone()), *dx, Some(w.width))),
        _ => None,
    }
}

pub fn pile_height(world: &World, which: &Option<String>, lx: f32, half: f32) -> f32 {
    match which {
        None => world.ground.height_under(lx, half),
        Some(a) => world.piles.get(a).map_or(0.0, |p| p.height_under(lx, half)),
    }
}

/// Walk a supported body sideways. Returns false when it bumped an edge.
/// A body already past the margin (rolled or dropped there) can always step back in.
pub fn move_along(
    world: &mut World,
    b: &mut Body,
    step: f32,
    margin: f32,
    fall_chance: f32,
) -> bool {
    match b.support.clone() {
        Some(Support::Ground) => {
            let nx = b.x + step;
            if (nx < margin && step < 0.0) || (nx > world.w - margin && step > 0.0) {
                return false;
            }
            b.x = nx;
            true
        }
        Some(Support::Win(addr, dx)) => {
            let Some(w) = world.win(&addr) else {
                return true;
            };
            let width = w.width;
            let ndx = dx + step;
            if (ndx < margin && step < 0.0) || (ndx > width - margin && step > 0.0) {
                if fall_chance > 0.0 && world.rng.chance(fall_chance) {
                    b.support = None;
                    b.vx = 70.0f32.copysign(step);
                    b.vy = -60.0;
                }
                return false;
            }
            b.support = Some(Support::Win(addr, ndx));
            true
        }
        _ => true,
    }
}

// ───────────────────────────── circle gesture ─────────────────────────────

/// Spots the cursor drawing a loop: the heading turns through ~360°
/// within a short time while staying inside a roundish, hand-sized area.
#[derive(Default)]
pub struct CircleDetector {
    trail: std::collections::VecDeque<(f64, f32, f32)>,
    turns: std::collections::VecDeque<(f64, f32)>,
    heading: Option<f32>,
    last: Option<(f64, f32, f32)>,
}

impl CircleDetector {
    pub fn reset(&mut self) {
        *self = CircleDetector::default();
    }

    /// Feed a cursor sample; returns (centre x, centre y, loop start time) when a loop completes.
    pub fn feed(&mut self, t: f64, x: f32, y: f32) -> Option<(f32, f32, f64)> {
        let Some((lt, lx, ly)) = self.last else {
            self.last = Some((t, x, y));
            return None;
        };
        let d = ((x - lx).powi(2) + (y - ly).powi(2)).sqrt();
        if d < 3.0 {
            if t - lt > 0.35 {
                self.reset();
                self.last = Some((t, x, y));
            }
            return None;
        }
        let hd = (y - ly).atan2(x - lx);
        if let Some(h0) = self.heading {
            let pi = std::f32::consts::PI;
            let turn = (hd - h0 + pi).rem_euclid(2.0 * pi) - pi;
            self.turns.push_back((t, turn));
        }
        self.heading = Some(hd);
        self.last = Some((t, x, y));
        self.trail.push_back((t, x, y));
        while self.trail.front().is_some_and(|p| t - p.0 > CIRCLE_WINDOW) {
            self.trail.pop_front();
        }
        while self.turns.front().is_some_and(|p| t - p.0 > CIRCLE_WINDOW) {
            self.turns.pop_front();
        }
        let total: f32 = self.turns.iter().map(|p| p.1).sum();
        if total.abs() < std::f32::consts::TAU * 0.92 {
            return None;
        }
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        let (mut sx, mut sy) = (0.0, 0.0);
        for &(_, px, py) in &self.trail {
            x0 = x0.min(px);
            x1 = x1.max(px);
            y0 = y0.min(py);
            y1 = y1.max(py);
            sx += px;
            sy += py;
        }
        let n = self.trail.len() as f32;
        let t0 = self.trail.front().map_or(t, |p| p.0);
        let (w, h) = (x1 - x0, y1 - y0);
        let size = w.max(h);
        self.reset();
        if (24.0..=300.0).contains(&size) && w.min(h) >= 0.4 * size {
            Some((sx / n, sy / n, t0))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let cfg = Config::defaults(crate::config::ModeKind::Snow);
        let mut w = World::new("T", 1000.0, 800.0, &cfg);
        w.wins.push(Win {
            addr: "w1".into(),
            left: 100.0,
            base: 300.0,
            width: 500.0,
            right: 600.0,
            bottom: 700.0,
        });
        let mut p = Pile::new(500.0, 24.0);
        p.h.iter_mut().for_each(|v| *v = 10.0);
        w.piles.insert("w1".into(), p);
        w.alive.insert("w1".into());
        w
    }

    fn run(w: &mut World, frames: usize) -> Vec<BodyId> {
        let mut st = vec![];
        for _ in 0..frames {
            st.extend(w.step_bodies(1.0 / 60.0));
        }
        st
    }

    #[test]
    fn ball_lands_on_window_pile() {
        let mut w = world();
        let id = w.add_body(300.0, 270.0, vec![20.0], Kind::Ball);
        run(&mut w, 120);
        let b = &w.bodies[w.body_index(id).unwrap()];
        assert_eq!(b.support, Some(Support::Win("w1".into(), 200.0)));
        assert!((b.y - 290.0).abs() < 0.01);
    }

    #[test]
    fn stacking_and_window_close() {
        let mut w = world();
        let a = w.add_body(300.0, 270.0, vec![20.0], Kind::Ball);
        run(&mut w, 120);
        let top = w.bodies[0].top();
        let b = w.add_body(303.0, top - 40.0, vec![14.0], Kind::Ball);
        let st = run(&mut w, 120);
        assert!(st.contains(&b));
        assert_eq!(w.bodies[1].support, Some(Support::Body(a, 3.0)));
        // window closes: everything falls to the ground
        w.wins.clear();
        w.piles.clear();
        w.alive.clear();
        run(&mut w, 300);
        assert_eq!(w.bodies[0].support, Some(Support::Ground));
    }

    #[test]
    fn pile_deposit_settle_wipe() {
        let mut p = Pile::new(300.0, 20.0);
        for _ in 0..200 {
            p.deposit(150.0, 5.0);
            p.settle();
        }
        assert!(p.max() <= 20.0);
        assert!(p.h.windows(2).all(|w| (w[1] - w[0]).abs() <= REPOSE * 3.0));
        let removed = p.wipe(500.0, 0.0, &[(150.0, 500.0 - p.max())], 20.0);
        assert!(!removed.is_empty());
    }

    #[test]
    fn shaken_snow_falls_as_clumps() {
        let mut w = world();
        let mut p = w.piles.remove("w1").unwrap();
        let spots = w.shake_pile(&mut p, 100.0, 300.0, 1.0);
        assert!(p.max() < 0.01 && !spots.is_empty());
        w.shaken_debris(&spots);
        assert!(!w.debris.is_empty());
    }

    #[test]
    fn walkers_past_the_margin_can_step_back_in() {
        let mut w = world();
        let id = w.add_body(995.0, 800.0, vec![10.0], Kind::Ball);
        let i = w.body_index(id).unwrap();
        let mut b = w.bodies.remove(i);
        b.support = Some(Support::Ground);
        assert!(
            !move_along(&mut w, &mut b, 1.0, 18.0, 0.0),
            "can't go further out"
        );
        assert!(
            move_along(&mut w, &mut b, -1.0, 18.0, 0.0),
            "can step back in"
        );
        assert_eq!(b.x, 994.0);
    }

    #[test]
    fn circle_vs_zigzag() {
        let mut c = CircleDetector::default();
        let mut hit = None;
        for i in 0..40 {
            let a = i as f32 / 36.0 * std::f32::consts::TAU;
            hit = hit.or(c.feed(
                i as f64 * 0.016,
                500.0 + 30.0 * a.cos(),
                300.0 + 30.0 * a.sin(),
            ));
        }
        assert!(hit.is_some());
        let mut c = CircleDetector::default();
        let mut hit = None;
        for i in 0..80 {
            hit = hit.or(c.feed(
                i as f64 * 0.016,
                100.0 + i as f32 * 8.0,
                300.0 + (i % 2) as f32 * 6.0,
            ));
        }
        assert!(hit.is_none());
    }
}
