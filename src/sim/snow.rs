//! Snow: flakes, piles you can wipe, snowballs, snowmen, and the winter folk.

use super::core::{
    BIN, BodyId, CIRCLE_WINDOW, LAND_CHANCE, LANDER_FRACTION, MarkKind, Support, World,
};
use super::kinds::{Kind, Snowman};
use super::snowfolk::{self as folk, Perch, Robin, Splat};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sim::core::CircleDetector;
use crate::sprites::{self, Sprites, snow as sp};
use crate::util::parse_color;
use std::collections::VecDeque;
use std::f32::consts::PI;

pub const BALL_K: f32 = 0.75;
pub const BALL_MIN_GATHER: f32 = 70.0;
pub const BALL_MIN_R: f32 = 8.0;
pub const BALL_MAX_R: f32 = 46.0;
pub const THROW_SPEED: f32 = 900.0;
pub const AURORA_LEN: f64 = 45.0;
const OUTFITS: usize = 4;

pub struct SnowSim {
    x: Vec<f32>,
    y: Vec<f32>,
    depth: Vec<u8>,
    lander: Vec<bool>,
    phase: Vec<f32>,
    sway: Vec<f32>,
    size: Vec<f32>,
    speed: Vec<f32>,
    pub splats: Vec<Splat>,
    pub robins: Vec<Robin>,
    notes: Vec<(f32, f32, f64)>,
    texts: Vec<(&'static str, f32, f32, f64)>,
    pub aurora_from: f64,
    next_icicle: f64,
    next_robin: f64,
    started: bool,
}

impl SnowSim {
    pub fn new(w: &mut World, cfg: &Config) -> SnowSim {
        let n = ((w.w * w.h / 8200.0 * cfg.density) as usize).max(1);
        let rng = &mut w.rng;
        let mut s = SnowSim {
            x: (0..n).map(|_| rng.range(0.0, w.w)).collect(),
            y: (0..n).map(|_| rng.range(-20.0, w.h)).collect(),
            depth: (0..n)
                .map(|_| rng.weighted(&[0.35, 0.3, 0.22, 0.13]) as u8)
                .collect(),
            lander: (0..n).map(|_| rng.chance(LANDER_FRACTION)).collect(),
            phase: (0..n)
                .map(|_| rng.range(0.0, std::f32::consts::TAU))
                .collect(),
            sway: (0..n).map(|_| rng.range(8.0, 26.0)).collect(),
            size: vec![0.0; n],
            speed: vec![0.0; n],
            splats: vec![],
            robins: vec![],
            notes: vec![],
            texts: vec![],
            aurora_from: -1e9,
            next_icicle: 0.0,
            next_robin: 0.0,
            started: false,
        };
        for i in 0..n {
            if s.lander[i] {
                s.depth[i] = 2;
                s.size[i] = rng.range(3.0, 4.6);
            } else {
                s.size[i] = [2.2, 3.2, 4.4, 6.0][s.depth[i] as usize] * rng.range(0.8, 1.2);
            }
            s.speed[i] = [28.0, 42.0, 60.0, 85.0][s.depth[i] as usize] * rng.range(0.8, 1.25);
        }
        s
    }

    fn respawn(&mut self, w: &mut World, i: usize) {
        self.x[i] = w.rng.range(-40.0, w.w + 40.0);
        self.y[i] = w.rng.range(-30.0, -5.0);
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        if !self.started {
            self.started = true;
            self.next_icicle = now + 3.0;
            self.next_robin = now + w.rng.range(20.0, 45.0) as f64;
        }
        let amt = 9.0 * cfg.accumulation_rate * cfg.time_scale;
        for i in 0..self.x.len() {
            let sway = (t * 0.9 + self.phase[i]).sin() * self.sway[i];
            let par = (self.depth[i] as f32 + 1.0) / 4.0;
            let oy = self.y[i];
            self.x[i] += (wind * par + sway * 0.5) * dt;
            self.y[i] += self.speed[i] * dt;
            if self.x[i] < -60.0 {
                self.x[i] += w.w + 120.0;
            } else if self.x[i] > w.w + 60.0 {
                self.x[i] -= w.w + 120.0;
            }
            let (x, y) = (self.x[i], self.y[i]);
            if self.lander[i] && !w.wins.is_empty() {
                let roll = w.rng.chance(LAND_CHANCE);
                let mut landed = false;
                for win in w.wins.iter().rev() {
                    let inside = x >= win.left && x < win.right;
                    if inside && oy < win.base && y >= win.base {
                        if roll {
                            if let Some(p) = w.piles.get_mut(&win.addr) {
                                p.deposit(x - win.left, amt);
                            }
                            landed = true;
                        }
                        break;
                    }
                    if inside && y >= win.base && y < win.bottom {
                        break; // behind a higher window
                    }
                }
                if landed {
                    self.respawn(w, i);
                    continue;
                }
            }
            if y >= w.h - 2.0 {
                if self.lander[i] {
                    w.ground.deposit(x, amt * 0.6);
                }
                self.respawn(w, i);
            }
        }
        w.step_debris(dt);
        for id in w.step_bodies(dt) {
            self.on_stack(w, id, now);
        }
        self.folk(w, cfg, dt, now);
        // settle piles; snow spills off window edges
        let wins = w.wins.clone();
        for win in &wins {
            let Some(p) = w.piles.get_mut(&win.addr) else {
                continue;
            };
            let [l, r] = p.settle();
            let mut spills = vec![];
            for (side, v) in [(0usize, l), (1, r)] {
                p.spill[side] += v;
                if p.spill[side] > 6.0 {
                    p.spill[side] = 0.0;
                    spills.push(side);
                }
            }
            for side in spills {
                let x = if side == 0 {
                    win.left - 2.0
                } else {
                    win.right + 2.0
                };
                w.add_debris(
                    x,
                    win.base - 2.0,
                    if side == 0 { -25.0 } else { 25.0 },
                    10.0,
                    3.5,
                    -1.0,
                );
            }
        }
        w.ground.settle();
    }

    // ── winter folk ──
    fn folk(&mut self, w: &mut World, cfg: &Config, dt: f32, now: f64) {
        if !self.started {
            return;
        }
        if !w
            .bodies
            .iter()
            .any(|b| matches!(b.kind, Kind::Penguin(_) | Kind::Bunny(_)))
            && (!w.wins.is_empty() || now > self.next_icicle)
        {
            if cfg.penguin && !w.bodies.iter().any(|b| matches!(b.kind, Kind::Penguin(_))) {
                folk::new_penguin(w, now);
            }
            if cfg.bunny && !w.bodies.iter().any(|b| matches!(b.kind, Kind::Bunny(_))) {
                folk::new_bunny(w, now);
            }
        }
        if cfg.icicles && now > self.next_icicle {
            self.next_icicle = now + (w.rng.range(6.0, 14.0) / cfg.time_scale.max(1.0)) as f64;
            self.grow_icicle(w);
        }
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], super::core::Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Penguin(p) => folk::update_penguin(&mut b, p, w, now, dt, cfg.footprints),
                Kind::Bunny(s) => folk::update_bunny(&mut b, s, w, now, cfg.footprints),
                Kind::Icicle(ic) => folk::update_icicle(&mut b, ic, w, dt, cfg.time_scale),
                Kind::Snowman(s) => {
                    if now > s.next_blink {
                        s.blink_until = now + 0.16;
                        s.next_blink = now + w.rng.range(2.5, 6.5) as f64;
                    }
                    s.wobble *= 1.0 - 3.0 * dt;
                }
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
        // thrown snowballs splat on whatever they hit
        let thrown: Vec<BodyId> = w.bodies.iter().filter(|b| b.thrown).map(|b| b.id).collect();
        for id in thrown {
            self.thrown_ball(w, id, now);
        }
        w.bodies.retain(|b| !b.gone);
        // robins
        if cfg.robins && now > self.next_robin && self.robins.len() < 2 {
            self.next_robin =
                now + (w.rng.range(50.0, 110.0) / cfg.time_scale.sqrt().max(1.0)) as f64;
            if let Some(p) = self.pick_perch(w) {
                self.robins.push(Robin::new(w, p, now));
            }
        }
        let mut robins = std::mem::take(&mut self.robins);
        for r in &mut robins {
            if let Some((x, y)) = r.update(w, now) {
                self.notes.push((x, y, now));
            }
        }
        robins.retain(|r| !r.gone);
        self.robins = robins;
        // splats slide down windows and fade
        let mut keep = vec![];
        for mut s in std::mem::take(&mut self.splats) {
            if now - s.born < 28.0 && w.alive.contains(&s.addr) {
                if let Some(win) = w.win(&s.addr)
                    && win.base + s.dy < win.bottom - 20.0
                {
                    s.dy += 5.0 * dt;
                }
                keep.push(s);
            }
        }
        let extra = keep.len().saturating_sub(24);
        self.splats = keep.split_off(extra);
        self.notes.retain(|n| now - n.2 < 1.6);
        self.texts.retain(|x| now - x.3 < 1.2);
    }

    fn thrown_ball(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let b = w.bodies[i].clone();
        if b.support.is_some() {
            w.bodies[i].thrown = false;
            return;
        }
        let cy = b.y - b.r();
        for (j, o) in w.bodies.iter().enumerate() {
            if j == i || o.hidden || o.dragging || matches!(o.kind, Kind::Icicle(_) | Kind::Empty) {
                continue;
            }
            let [ox, oy, ow, oh] = o.bbox();
            if b.x >= ox - b.r() * 0.5 && b.x <= ox + ow + b.r() * 0.5 && cy >= oy && cy <= oy + oh
            {
                let oid = o.id;
                self.hit_body(w, i, oid, now);
                return;
            }
        }
        for win in w.wins.iter().rev() {
            if b.x > win.left + 2.0
                && b.x < win.right - 2.0
                && cy > win.base + 6.0
                && cy < win.bottom - 4.0
            {
                let seed = w.rng.next_u64() & 0xffff;
                self.splats.push(Splat {
                    addr: win.addr.clone(),
                    dx: b.x - win.left,
                    dy: cy - win.base,
                    seed,
                    scale: (b.r() / 16.0).clamp(0.6, 1.6),
                    born: now,
                });
                pop(w, id);
                return;
            }
        }
    }

    fn hit_body(&mut self, w: &mut World, ball_i: usize, other: BodyId, now: f64) {
        let ball = w.bodies[ball_i].clone();
        if let Some(j) = w.body_index(other) {
            let top = w.bodies[j].bbox()[1];
            let mut kind = std::mem::replace(&mut w.bodies[j].kind, Kind::Empty);
            let mut b = std::mem::replace(&mut w.bodies[j], super::core::Body::placeholder());
            match &mut kind {
                Kind::Snowman(s) => {
                    s.wobble = 1.0;
                    self.texts.push(("oof!", b.x + 10.0, top - 4.0, now));
                }
                Kind::Ball => {
                    b.support = None;
                    b.vx = ball.vx * 0.6;
                    b.vy = -220.0;
                }
                Kind::Penguin(p) => folk::penguin_slide(&b, p),
                Kind::Bunny(s) => folk::bunny_startle(&mut b, s, w),
                _ => {}
            }
            b.kind = kind;
            let j = w.body_index(0).unwrap_or(j);
            w.bodies[j] = b;
        }
        for r in &mut self.robins {
            if ((r.x - ball.x).powi(2) + (r.y - ball.y).powi(2)).sqrt() < 160.0 {
                r.fly_off(w, now);
            }
        }
        pop(w, ball.id);
    }

    fn grow_icicle(&mut self, w: &mut World) {
        let cands: Vec<_> = w
            .wins
            .iter()
            .filter(|x| x.width > 120.0 && x.bottom < w.h - 40.0)
            .cloned()
            .collect();
        if cands.is_empty() {
            return;
        }
        let win = &cands[w.rng.below(cands.len())];
        let mine: Vec<f32> = w
            .bodies
            .iter()
            .filter_map(|b| {
                if let Kind::Icicle(ic) = &b.kind {
                    (ic.addr == win.addr).then_some(ic.dx)
                } else {
                    None
                }
            })
            .collect();
        if mine.len() >= 8.min((win.width / 90.0) as usize) {
            return;
        }
        for _ in 0..6 {
            let dx = w.rng.range(16.0, win.width - 16.0);
            if mine.iter().all(|m| (dx - m).abs() > 26.0) {
                folk::new_icicle(w, &win.addr, dx);
                return;
            }
        }
    }

    fn pick_perch(&self, w: &mut World) -> Option<Perch> {
        let men: Vec<_> = w
            .bodies
            .iter()
            .filter(|b| b.is_snowman() && !b.hidden)
            .map(|b| b.id)
            .collect();
        if !men.is_empty() {
            return Some(Perch::Snowman(men[w.rng.below(men.len())]));
        }
        let ics: Vec<_> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Icicle(_)) && b.fixed && !b.hidden)
            .map(|b| b.id)
            .collect();
        if !ics.is_empty() {
            return Some(Perch::Icicle(ics[w.rng.below(ics.len())]));
        }
        if w.wins.is_empty() {
            return None;
        }
        let win = w.wins[w.rng.below(w.wins.len())].clone();
        let dx = w.rng.range(30.0, (win.width - 30.0).max(31.0));
        Some(Perch::Win(win.addr, dx))
    }

    /// Cursor held still on a snow pile: press a snow angel into it.
    pub fn try_angel(&mut self, w: &mut World, lx: f32, ly: f32, now: f64) -> bool {
        for (addr, left, base) in w.pile_targets() {
            let pile = match &addr {
                None => &mut w.ground,
                Some(a) => match w.piles.get_mut(a) {
                    Some(p) => p,
                    None => continue,
                },
            };
            let px = lx - left;
            if px < 0.0 || px >= pile.width() {
                continue;
            }
            let h = pile.height_under(px, 2.0);
            if h >= 9.0 && ly >= base - h - 6.0 && ly <= base + 4.0 {
                let i = (px / BIN) as usize;
                let (a, b) = (i.saturating_sub(5), (i + 6).min(pile.h.len()));
                pile.h[a..b].iter_mut().for_each(|v| *v *= 0.8);
                pile.add_mark(px, MarkKind::Angel, now);
                w.sparkle(lx, base - h * 0.5, 14.0, 12);
                log::info!("snow angel at {} {:.0}", w.name, lx);
                return true;
            }
        }
        false
    }

    // ── interactions ──
    pub fn on_click(&mut self, w: &mut World, cfg: &Config, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let mut b = std::mem::replace(&mut w.bodies[i], super::core::Body::placeholder());
        let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
        match &mut kind {
            Kind::Snowman(s) if cfg.living_snowmen => {
                s.outfit = (s.outfit + 1) % OUTFITS;
                s.wave_until = now + 1.6;
                w.sparkle(b.x, b.bbox()[1] + 10.0, 12.0, 10);
                let top = b.bbox()[1];
                for r in &mut self.robins {
                    if ((r.x - b.x).powi(2) + (r.y - top).powi(2)).sqrt() < 60.0 {
                        r.fly_off(w, now);
                    }
                }
            }
            Kind::Penguin(p) => folk::penguin_slide(&b, p),
            Kind::Bunny(s) => folk::bunny_startle(&mut b, s, w),
            Kind::Icicle(ic) => folk::icicle_snap(&mut b, ic),
            _ => {}
        }
        b.kind = kind;
        w.bodies[i] = b;
    }

    pub fn on_release(&mut self, w: &mut World, cfg: &Config, id: BodyId) {
        if let Some(i) = w.body_index(id) {
            let b = &mut w.bodies[i];
            if b.is_ball()
                && cfg.throw_snowballs
                && (b.vx * b.vx + b.vy * b.vy).sqrt() > THROW_SPEED
            {
                b.thrown = true;
            }
        }
    }

    /// Dragging a snowball through snow picks it up.
    pub fn roll(&mut self, w: &mut World, id: BodyId, a: (f32, f32), c: (f32, f32)) {
        let Some(i) = w.body_index(id) else { return };
        if !w.bodies[i].is_ball() {
            return;
        }
        let r = w.bodies[i].r();
        let got = w.wipe(a, c, 1.0 / 60.0, r * 0.9);
        if got > 0.0 {
            let b = &mut w.bodies[i];
            b.radii[0] = (b.r().powi(2) + got * BALL_K * 0.6).sqrt().min(BALL_MAX_R);
        }
    }

    pub fn make_snowball(
        &mut self,
        w: &mut World,
        cx: f32,
        cy: f32,
        amount: f32,
    ) -> Option<BodyId> {
        let near = w.bodies.iter().position(|b| {
            b.is_ball()
                && !b.dragging
                && !b.hidden
                && ((cx - b.x).powi(2) + (cy - (b.y - b.r())).powi(2)).sqrt() < b.r() + 30.0
        });
        if let Some(i) = near {
            let b = &mut w.bodies[i];
            b.radii[0] = (b.r().powi(2) + amount * BALL_K).sqrt().min(BALL_MAX_R);
            let (x, y, r, id) = (b.x, b.y - b.r(), b.r(), b.id);
            w.sparkle(x, y, r, 8);
            return Some(id);
        }
        if amount < BALL_MIN_GATHER {
            return None;
        }
        let r = (amount * BALL_K).sqrt().clamp(BALL_MIN_R, BALL_MAX_R);
        let x = cx.clamp(r, w.w - r);
        let id = w.add_body(x, cy + r, vec![r], Kind::Ball);
        w.sparkle(x, cy, r, 10);
        log::info!("snowball r={r:.0} at {} {x:.0},{cy:.0}", w.name);
        Some(id)
    }

    pub fn on_stack(&mut self, w: &mut World, top: BodyId, now: f64) {
        let mut chain = vec![top];
        while chain.len() < 3 {
            let Some(i) = w.body_index(*chain.last().unwrap()) else {
                return;
            };
            match &w.bodies[i].support {
                Some(Support::Body(id, _)) => {
                    let Some(j) = w.body_index(*id) else { return };
                    if !w.bodies[j].is_ball() {
                        return;
                    }
                    chain.push(*id);
                }
                _ => break,
            }
        }
        if chain.len() < 3 {
            return;
        }
        let bottom = w.bodies[w.body_index(chain[2]).unwrap()].clone();
        let mut radii: Vec<f32> = chain
            .iter()
            .map(|id| w.bodies[w.body_index(*id).unwrap()].r())
            .collect();
        radii.sort_by(|a, b| b.partial_cmp(a).unwrap());
        w.bodies.retain(|b| !chain.contains(&b.id));
        let outfit = w.rng.below(OUTFITS);
        let id = w.add_body(
            bottom.x,
            bottom.y,
            radii,
            Kind::Snowman(Snowman {
                outfit,
                wave_until: now + 2.0,
                ..Default::default()
            }),
        );
        let i = w.body_index(id).unwrap();
        w.bodies[i].support = bottom.support.clone();
        w.bodies[i].extent = Some(sp::snowman_extent(&w.bodies[i].radii));
        for (cx, cy, r) in w.bodies[i].centers() {
            w.sparkle(cx, cy, r, 14);
        }
        log::info!("built a snowman!");
        w.events.push(Event::Sparkle);
    }

    // ── drawing ──
    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        // aurora, far behind everything
        let age = now - self.aurora_from;
        if (0.0..AURORA_LEN).contains(&age) {
            let r = sp_.get("aurora", || sp::aurora((w.w as u32).min(1920), 220, 3));
            let env = ((age / AURORA_LEN * std::f64::consts::PI).sin() as f32 * 1.6).min(1.0) * 0.5;
            for (k, (speed, off)) in [(14.0f32, 0.0f32), (-9.0, 400.0)].iter().enumerate() {
                let shift = (now as f32 * speed + off).rem_euclid(w.w);
                let a = env * if k == 0 { 1.0 } else { 0.6 };
                for dx in [-w.w, 0.0] {
                    f.back.push(
                        Inst::at(&r, shift + dx, 34.0 + k as f32 * 18.0, w.w, 220.0).alpha(a),
                    );
                }
            }
        }
        // piles and what's pressed into them
        let (top, bot) = (
            parse_color(&cfg.pile_color_top),
            parse_color(&cfg.pile_color_bottom),
        );
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Snow, top, bot);
                marks(f, sp_, p, win.left, win.base, now);
            }
        }
        f.pile(&w.ground, 0.0, w.h, PileStyle::Snow, top, bot);
        marks(f, sp_, &w.ground, 0.0, w.h, now);
        // splats on windows
        for s in &self.splats {
            let Some(win) = w.win(&s.addr) else { continue };
            let seed = s.seed;
            let r = sp_.get(&format!("splat:{seed}"), || sp::splat(seed));
            let a = 1.0 - (((now - s.born - 20.0) / 8.0) as f32).max(0.0);
            let d = r.w * s.scale;
            f.front
                .push(Inst::centered(&r, win.left + s.dx, win.base + s.dy, d, d).alpha(a));
        }
        if cfg.fairy_lights {
            fairy(f, sp_, w, now);
        }
        draw_bodies(f, sp_, w, now);
        // flakes
        let flakes: Vec<_> = (0..4)
            .map(|d| {
                let a = [0.45, 0.65, 0.85, 0.95][d];
                let c = crate::util::rgb(&cfg.flake_color);
                // the nearest layer are little six-armed crystals
                sp_.get(&format!("flake:{d}:{}", cfg.flake_color), || {
                    if d == 3 {
                        sp::crystal(c, a)
                    } else {
                        sp::flake(c, a)
                    }
                })
            })
            .collect();
        for i in 0..self.x.len() {
            let (x, y, mut s) = (self.x[i], self.y[i], self.size[i]);
            if self.depth[i] == 3 {
                s *= 1.6; // crystals need a bit more room for their arms
            }
            if y > -10.0 {
                f.front.push(Inst::at(
                    &flakes[self.depth[i] as usize],
                    x - s,
                    y - s,
                    s * 2.0,
                    s * 2.0,
                ));
            }
        }
        let c = crate::util::rgb(&cfg.flake_color);
        let deb = sp_.get(&format!("flake:debris:{}", cfg.flake_color), || {
            sp::flake(c, 1.0)
        });
        for p in &w.debris {
            f.front.push(Inst::at(
                &deb,
                p.x - p.size,
                p.y - p.size,
                p.size * 2.0,
                p.size * 2.0,
            ));
        }
        // robins, notes and words
        for r in &self.robins {
            let pose = r.pose(now);
            let facing = r.facing;
            let reg = sp_.get(&format!("robin:{pose}:{facing}"), || {
                sp::robin(pose, facing)
            });
            f.front.push(Inst::natural(&reg, r.x - 13.0, r.y - 21.0));
        }
        let note = sp_.get("note", sp::note);
        for &(x, y, born) in &self.notes {
            let a = ((now - born) / 1.6) as f32;
            f.front
                .push(Inst::natural(&note, x + (a * 6.0).sin() * 4.0, y - a * 26.0).alpha(1.0 - a));
        }
        for &(word, x, y, born) in &self.texts {
            let reg = sp_.get(&format!("word:{word}"), || {
                sprites::text::word(word, 12.0, (0.98, 0.95, 0.85))
            });
            let a = ((now - born) / 1.2) as f32;
            f.front
                .push(Inst::natural(&reg, x - reg.w / 2.0, y - reg.h - a * 14.0).alpha(1.0 - a));
        }
    }
}

fn pop(w: &mut World, id: BodyId) {
    if let Some(i) = w.body_index(id) {
        let b = w.bodies.remove(i);
        for _ in 0..2 {
            w.sparkle(b.x, b.y - b.r(), b.r(), 10);
        }
    }
}

fn marks(
    f: &mut Frame,
    sp_: &mut Sprites,
    pile: &super::core::Pile,
    left: f32,
    base: f32,
    now: f64,
) {
    for m in &pile.marks {
        let life = if m.kind == MarkKind::Angel {
            70.0
        } else {
            40.0
        };
        let h = pile.height_under(m.lx, 2.0);
        let fade = 1.0 - ((now - m.born) / life) as f32 - (h - m.h0 * 0.8).max(0.0) / 8.0;
        if fade <= 0.0 || h < 2.0 {
            continue;
        }
        let kind = m.kind;
        let reg = sp_.get(&format!("mark:{kind:?}"), || sp::mark(kind, 22.0));
        let (ww, hh, y) = if kind == MarkKind::Angel {
            let s = (h / 22.0).min(1.0);
            (reg.w * s, reg.h * s, base - h * 0.55 - reg.h * s / 2.0)
        } else {
            (reg.w, reg.h, base - h - 1.0)
        };
        f.front
            .push(Inst::at(&reg, left + m.lx - ww / 2.0, y, ww, hh).alpha(fade.min(1.0)));
    }
}

pub fn fairy_level(i: usize, t: f64) -> f32 {
    let (i, t) = (i as f32, t as f32);
    0.45 + 0.55 * (0.5 + 0.5 * (t * 2.6 + i * 1.7).sin()) * (0.6 + 0.4 * (t * 0.9 + i * 0.6).sin())
}

fn fairy(f: &mut Frame, sp_: &mut Sprites, w: &World, now: f64) {
    let white = sp_.white;
    let mut idx = 0usize;
    for win in &w.wins {
        if win.width < 120.0 {
            continue;
        }
        let hooks = ((win.width / 140.0) as usize + 1).max(2);
        let mut pts = vec![];
        for i in 0..hooks - 1 {
            let x0 = win.left + 6.0 + (win.width - 12.0) * i as f32 / (hooks - 1) as f32;
            let x1 = win.left + 6.0 + (win.width - 12.0) * (i + 1) as f32 / (hooks - 1) as f32;
            let n = (((x1 - x0) / 28.0) as usize).max(2);
            let last = if i == hooks - 2 { 1 } else { 0 };
            for j in 0..n + last {
                let t = j as f32 / n as f32;
                pts.push((x0 + (x1 - x0) * t, win.base + 1.0 + 28.0 * t * (1.0 - t)));
            }
        }
        for seg in pts.windows(2) {
            f.line(
                &white,
                seg[0],
                seg[1],
                1.2,
                [40.0 / 255.0, 70.0 / 255.0, 45.0 / 255.0, 0.85],
            );
        }
        for &(x, y) in &pts[1..pts.len() - 1] {
            let c = idx % sp::FAIRY.len();
            let lvl = ((fairy_level(idx, now) * 4.0) as usize).min(3);
            let reg = sp_.get(&format!("bulb:{c}:{lvl}"), || {
                sp::bulb(sp::FAIRY[c], (lvl + 1) as f32 / 4.0)
            });
            f.front.push(Inst::at(&reg, x - 8.0, y - 6.0, 16.0, 16.0));
            idx += 1;
        }
    }
}

fn draw_bodies(f: &mut Frame, sp_: &mut Sprites, w: &World, now: f64) {
    for b in &w.bodies {
        if b.hidden {
            continue;
        }
        match &b.kind {
            Kind::Snowman(s) => {
                let blink = now < s.blink_until;
                let wave = if now < s.wave_until {
                    1 + (now * 5.0) as usize % 2
                } else {
                    0
                };
                let key = format!("man:{}:{}:{}:{}", b.id, s.outfit, blink, wave);
                let (radii, id, outfit) = (b.radii.clone(), b.id, s.outfit);
                let reg = sp_.get(&key, || sp::snowman(&radii, id, outfit, blink, wave).0);
                let ext = b.extent.unwrap_or_else(|| sp::snowman_extent(&b.radii));
                let rot = if s.wobble > 0.02 {
                    ((now * 22.0).sin() as f32) * s.wobble * 7.0 * PI / 180.0
                } else {
                    0.0
                };
                f.front.push(Inst::pivot(
                    &reg,
                    b.x,
                    b.y,
                    ext[0],
                    ext[1] + b.r() * 0.06,
                    ext[2],
                    ext[3],
                    rot,
                ));
            }
            Kind::Ball => {
                let key = (b.r() * 2.0).round() / 2.0;
                let reg = sp_.get(&format!("ball:{key}"), || sp::ball(key));
                let size = reg.w;
                f.front.push(Inst::at(
                    &reg,
                    b.x - size / 2.0,
                    b.y - 2.0 * key - 3.0 + key * 0.06,
                    size,
                    size,
                ));
            }
            Kind::Icicle(ic) => {
                let (ln, wd) = (ic.length as u32, ic.width.round() as u32);
                let reg = sp_.get(&format!("icicle:{ln}:{wd}"), || {
                    sp::icicle(ln as f32, wd as f32)
                });
                let top = if b.fixed { b.y } else { b.y - ic.length };
                let rot = (now * 18.0).sin() as f32 * ic.wobble * 9.0 * PI / 180.0;
                f.front.push(Inst::pivot(
                    &reg,
                    b.x,
                    top,
                    -reg.w / 2.0,
                    -1.0,
                    reg.w,
                    reg.h,
                    rot,
                ));
            }
            Kind::Penguin(p) => {
                let pose = folk::penguin_pose(b, p, now);
                let facing = p.facing;
                let reg = sp_.get(&format!("penguin:{pose}:{facing}"), || {
                    sp::penguin(pose, facing)
                });
                if pose == "slide" {
                    f.front
                        .push(Inst::natural(&reg, b.x - reg.w / 2.0, b.y - reg.h + 3.0));
                } else {
                    let [ex, ey, _, _] = b.extent.unwrap_or([-20.0, -52.0, 40.0, 52.0]);
                    let rot = folk::penguin_tilt(b, p, now) * PI / 180.0;
                    f.front
                        .push(Inst::pivot(&reg, b.x, b.y + 2.0, ex, ey, reg.w, reg.h, rot));
                }
            }
            Kind::Bunny(s) => {
                let pose = folk::bunny_pose(b, s);
                let facing = s.facing;
                let reg = sp_.get(&format!("bunny:{pose}:{facing}"), || {
                    sp::bunny(pose, facing)
                });
                let [ex, ey, _, _] = b.extent.unwrap();
                f.front.push(Inst::natural(&reg, b.x + ex, b.y + ey + 2.0));
            }
            _ => {}
        }
    }
}

// ───────────── controller ─────────────

pub struct SnowCtl {
    circle: CircleDetector,
    gathered: VecDeque<(f64, usize, f32)>,
    next_aurora: f64,
    last_move: f64,
    angel_done: bool,
    started: bool,
}

impl SnowCtl {
    pub fn new(_cfg: &Config) -> SnowCtl {
        SnowCtl {
            circle: CircleDetector::default(),
            gathered: VecDeque::new(),
            next_aurora: 0.0,
            last_move: 0.0,
            angel_done: false,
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
            let mut r = crate::util::Rng::from_time();
            self.next_aurora =
                now + r.range(cfg.aurora_interval[0], cfg.aurora_interval[1]) as f64 * 0.25;
        }
        if moving {
            self.last_move = now;
            self.angel_done = false;
        }
        let resting = cur.is_some() && now - self.last_move > 1.2 && !dragging;
        for m in mons.iter_mut() {
            let lc = m.world.cursor_now;
            m.world.cursor_rest = if resting { lc } else { None };
            if let (Some(c), true, true) = (lc, moving, cfg.living_snowmen) {
                for b in &mut m.world.bodies {
                    if b.hidden || b.extent.is_none() {
                        continue;
                    }
                    let [x, y, w, h] = b.bbox();
                    if let Kind::Snowman(s) = &mut b.kind
                        && c.0 > x - 120.0
                        && c.0 < x + w + 120.0
                        && c.1 > y - 80.0
                        && c.1 < y + h + 40.0
                        && now > s.wave_until + 2.5
                    {
                        s.wave_until = now + 1.6;
                    }
                }
            }
            if let (Some(c), true, false, true) = (lc, resting, self.angel_done, cfg.snow_angels)
                && let ModeSim::Snow(s) = &mut m.sim
            {
                self.angel_done =
                    s.try_angel(&mut m.world, c.0, c.1, now) || now - self.last_move > 3.0;
            }
        }
        while self
            .gathered
            .front()
            .is_some_and(|g| now - g.0 > CIRCLE_WINDOW + 0.5)
        {
            self.gathered.pop_front();
        }
        if let (Some(c), true) = (cur, cfg.snowmen) {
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
                    if let ModeSim::Snow(s) = &mut m.sim {
                        s.make_snowball(&mut m.world, lx, ly, amount);
                    }
                    break;
                }
            }
        }
        if cfg.aurora && now >= self.next_aurora {
            let mut r = crate::util::Rng::from_time();
            self.next_aurora = now + r.range(cfg.aurora_interval[0], cfg.aurora_interval[1]) as f64;
            for m in mons.iter_mut() {
                if let ModeSim::Snow(s) = &mut m.sim {
                    s.aurora_from = now;
                }
                m.world.events.push(Event::Aurora(AURORA_LEN as f32));
            }
            log::info!("aurora");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::{Pile, Win};

    fn setup() -> (World, SnowSim, Config) {
        let cfg = Config::defaults(ModeKind::Snow);
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
        w.wins.push(Win {
            addr: "w".into(),
            left: 200.0,
            base: 400.0,
            width: 1500.0,
            right: 1700.0,
            bottom: 1100.0,
        });
        let mut p = Pile::new(1500.0, 24.0);
        p.h.iter_mut().for_each(|v| *v = 5.0);
        w.piles.insert("w".into(), p);
        w.alive.insert("w".into());
        let s = SnowSim::new(&mut w, &cfg);
        (w, s, cfg)
    }

    fn run(w: &mut World, s: &mut SnowSim, cfg: &Config, t: &mut f64, secs: f64) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            s.step(w, cfg, 1.0 / 60.0, *t as f32, 12.0, *t);
        }
    }

    #[test]
    fn three_balls_make_a_snowman_and_outfits_cycle() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        let a = s.make_snowball(&mut w, 900.0, 340.0, 900.0).unwrap();
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let top = w.bodies[w.body_index(a).unwrap()].top();
        w.add_body(902.0, top - 40.0, vec![16.0], Kind::Ball);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        let top = w
            .bodies
            .iter()
            .filter(|b| b.is_ball())
            .map(|b| b.top())
            .fold(f32::MAX, f32::min);
        w.add_body(898.0, top - 40.0, vec![12.0], Kind::Ball);
        run(&mut w, &mut s, &cfg, &mut t, 3.0);
        let man = w
            .bodies
            .iter()
            .find(|b| b.is_snowman())
            .expect("snowman")
            .id;
        assert!(w.events.contains(&Event::Sparkle));
        let outfit = |w: &World| {
            if let Kind::Snowman(m) = &w.bodies[w.body_index(man).unwrap()].kind {
                m.outfit
            } else {
                99
            }
        };
        let o0 = outfit(&w);
        s.on_click(&mut w, &cfg, man, t);
        assert_eq!(outfit(&w), (o0 + 1) % OUTFITS);
    }

    #[test]
    fn icicles_grow_snap_and_shatter() {
        let (mut w, mut s, mut cfg) = setup();
        cfg.time_scale = 10.0;
        let mut t = 0.0;
        for _ in 0..40 {
            s.next_icicle = 0.0;
            run(&mut w, &mut s, &cfg, &mut t, 0.5);
        }
        let ics: Vec<BodyId> = w
            .bodies
            .iter()
            .filter(|b| matches!(b.kind, Kind::Icicle(_)))
            .map(|b| b.id)
            .collect();
        assert!(!ics.is_empty());
        let b = &w.bodies[w.body_index(ics[0]).unwrap()];
        assert_eq!(b.y, 1100.0);
        s.on_click(&mut w, &cfg, ics[0], t);
        run(&mut w, &mut s, &cfg, &mut t, 2.0);
        assert!(
            w.body_index(ics[0]).is_none(),
            "snapped icicle should shatter"
        );
    }

    #[test]
    fn thrown_snowball_splats_on_a_window() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        let id = w.add_body(600.0, 700.0, vec![12.0], Kind::Ball);
        let i = w.body_index(id).unwrap();
        w.bodies[i].vx = 950.0;
        w.bodies[i].vy = -50.0;
        s.on_release(&mut w, &cfg, id);
        run(&mut w, &mut s, &cfg, &mut t, 0.5);
        assert_eq!(s.splats.len(), 1);
        assert!(w.body_index(id).is_none());
    }

    #[test]
    fn penguin_slides_and_bunny_freezes() {
        let (mut w, mut s, cfg) = setup();
        let mut t = 0.0;
        run(&mut w, &mut s, &cfg, &mut t, 4.0);
        let pg = w
            .bodies
            .iter()
            .find(|b| matches!(b.kind, Kind::Penguin(_)))
            .unwrap()
            .id;
        let x0 = w.bodies[w.body_index(pg).unwrap()].x;
        s.on_click(&mut w, &cfg, pg, t);
        run(&mut w, &mut s, &cfg, &mut t, 1.5);
        assert!((w.bodies[w.body_index(pg).unwrap()].x - x0).abs() > 100.0);
        let bn = w
            .bodies
            .iter()
            .find(|b| matches!(b.kind, Kind::Bunny(_)))
            .unwrap()
            .clone();
        // (a bunny in mid-hop only notices once it lands)
        for _ in 0..120 {
            let b = &w.bodies[w.body_index(bn.id).unwrap()];
            w.cursor_rest = Some((b.x + 100.0, b.y - 40.0));
            run(&mut w, &mut s, &cfg, &mut t, 1.0 / 60.0);
        }
        assert!(matches!(&w.bodies[w.body_index(bn.id).unwrap()].kind, Kind::Bunny(b) if b.alert));
    }

    #[test]
    fn snow_angel() {
        let (mut w, mut s, _cfg) = setup();
        w.piles
            .get_mut("w")
            .unwrap()
            .h
            .iter_mut()
            .for_each(|v| *v = 20.0);
        assert!(s.try_angel(&mut w, 800.0, 390.0, 1.0));
        assert_eq!(w.piles["w"].marks.len(), 1);
    }
}
