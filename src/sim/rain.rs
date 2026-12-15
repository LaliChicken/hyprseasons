//! Rain: a cute thunderstorm. Drops splatter on window tops and the bottom of the
//! screen into puddles with ripples; sleepy clouds, lightning, an umbrella that
//! follows the cursor, a rubber duck and frogs.

use super::core::{Body, BodyId, LAND_CHANCE, Pile, Support, World, ballistic};
use super::kinds::{Duck, Frog, Kind};
use super::{Event, ModeSim, Monitor};
use crate::config::Config;
use crate::render::frame::{Frame, Inst, PileStyle};
use crate::sprites::{Sprites, rain as sp, snow as sps};
use crate::util::{parse_color, rgb};
use std::f32::consts::PI;

const DROP_LANDERS: f32 = 0.25;
const EVAPORATE: f32 = 0.035;

pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    speed: f32,
    phase: f32,
    pub surprised_until: f64,
    pub lit_until: f64,
    pub seed: u64,
}

/// Lightning bolt polylines and when they stop being drawn.
type Bolt = (Vec<Vec<(f32, f32)>>, f64);

pub struct RainSim {
    x: Vec<f32>,
    y: Vec<f32>,
    speed: Vec<f32>,
    depth: Vec<u8>,
    lander: Vec<bool>,
    pub clouds: Vec<Cloud>,
    ripples: Vec<(f32, f32, f64)>,
    pub umbrella: Option<(f32, f32, f32)>, // cursor x, y, alpha
    drip_t: f32,
    pub flash_at: f64,
    pub bolt: Option<Bolt>,
    spawned: bool,
    vx: f32,
}

pub fn umb_origin(px: f32, py: f32) -> (f32, f32) {
    (px - (sp::UMB_W / 2.0 - 10.0), py - (sp::UMB_H - 10.0))
}

pub fn umb_canopy(px: f32, py: f32) -> (f32, f32) {
    let (ox, oy) = umb_origin(px, py);
    (ox + sp::UMB_W / 2.0, oy + sp::UMB_R * 0.62 + 4.0)
}

pub fn flash_curve(age: f64) -> f32 {
    if !(0.0..=0.6).contains(&age) {
        return 0.0;
    }
    let a = age as f32;
    (-((a - 0.02) / 0.05).powi(2)).exp() + 0.75 * (-((a - 0.17) / 0.06).powi(2)).exp()
}

#[allow(clippy::needless_range_loop)]
/// Water finds its level: a box blur that conserves the total (mirrored edges).
fn level(h: &mut [f32], k: usize) {
    let n = h.len();
    if n <= k {
        let m = h.iter().sum::<f32>() / n as f32;
        h.iter_mut().for_each(|v| *v = m);
        return;
    }
    let pad = k / 2;
    let src: Vec<f32> = h.to_vec();
    let at = |i: isize| -> f32 {
        let j = if i < 0 {
            -i
        } else if i >= n as isize {
            2 * (n as isize - 1) - i
        } else {
            i
        };
        src[j as usize]
    };
    let mut acc: f32 = (0..k).map(|j| at(j as isize - pad as isize)).sum();
    for i in 0..n {
        h[i] = acc / k as f32;
        acc += at(i as isize + pad as isize + 1) - at(i as isize - pad as isize);
    }
}

impl RainSim {
    pub fn new(w: &mut World, cfg: &Config) -> RainSim {
        let n = ((w.w * w.h / 7500.0 * cfg.density) as usize).max(1);
        let rng = &mut w.rng;
        let mut depth: Vec<u8> = (0..n)
            .map(|_| rng.weighted(&[0.45, 0.35, 0.2]) as u8)
            .collect();
        let lander: Vec<bool> = (0..n).map(|_| rng.chance(DROP_LANDERS)).collect();
        for i in 0..n {
            if lander[i] {
                depth[i] = 1;
            }
        }
        let speed = (0..n)
            .map(|i| [560.0, 690.0, 830.0][depth[i] as usize] * rng.range(0.9, 1.1))
            .collect();
        let nc = cfg.clouds as usize;
        let clouds = (0..nc)
            .map(|i| {
                let cw = rng.range(120.0, 175.0);
                let ch = cw * 0.55;
                Cloud {
                    x: (i as f32 + rng.range(0.1, 0.9)) / nc as f32 * w.w,
                    y: rng.range(44.0, if w.w > w.h { 100.0 } else { 140.0 }) + ch / 2.0,
                    w: cw,
                    h: ch,
                    speed: rng.range(4.0, 10.0),
                    phase: rng.range(0.0, std::f32::consts::TAU),
                    surprised_until: 0.0,
                    lit_until: 0.0,
                    seed: rng.next_u64() & 0xffff,
                }
            })
            .collect();
        RainSim {
            x: (0..n).map(|_| rng.range(0.0, w.w)).collect(),
            y: (0..n).map(|_| rng.range(-40.0, w.h)).collect(),
            speed,
            depth,
            lander,
            clouds,
            ripples: vec![],
            umbrella: None,
            drip_t: 0.0,
            flash_at: -10.0,
            bolt: None,
            spawned: false,
            vx: 0.0,
        }
    }

    fn respawn(&mut self, w: &mut World, i: usize) {
        if !self.clouds.is_empty() && w.rng.chance(0.6) {
            let c = &self.clouds[w.rng.below(self.clouds.len())];
            self.x[i] = c.x + w.rng.range(-0.38, 0.38) * c.w;
            self.y[i] = c.y + c.h * 0.55;
        } else {
            self.x[i] = w.rng.range(-60.0, w.w + 60.0);
            self.y[i] = w.rng.range(-40.0, -5.0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn splash(
        &mut self,
        w: &mut World,
        x: f32,
        y: f32,
        scale: f32,
        spread: f32,
        splash_cfg: f32,
        now: f64,
        ripple: bool,
    ) {
        let per = ((3.0 * splash_cfg * scale).round() as usize).max(1);
        for _ in 0..per {
            let (vx, vy, s, life) = (
                w.rng.range(-95.0, 95.0) * spread,
                -w.rng.range(80.0, 210.0),
                w.rng.range(1.0, 2.0),
                w.rng.range(0.25, 0.5),
            );
            w.add_debris(x, y - 1.0, vx, vy, s, life);
        }
        if ripple {
            self.ripples.push((x, y, now));
            if self.ripples.len() > 70 {
                self.ripples.remove(0);
            }
        }
    }

    pub fn step(&mut self, w: &mut World, cfg: &Config, dt: f32, t: f32, wind: f32, now: f64) {
        if !self.spawned && (!w.wins.is_empty() || t > 1.5) {
            self.spawn_critters(w, cfg, now);
        }
        self.vx = wind;
        let amt = 3.5 * cfg.accumulation_rate * cfg.time_scale;
        let fall = cfg.fall_speed.max(0.05);
        let umb = self
            .umbrella
            .filter(|u| u.2 > 0.3)
            .map(|u| umb_canopy(u.0, u.1));
        for i in 0..self.x.len() {
            let oy = self.y[i];
            let par = 0.6 + 0.2 * self.depth[i] as f32;
            self.x[i] += wind * par * dt;
            self.y[i] += self.speed[i] * fall * dt;
            if self.x[i] < -80.0 {
                self.x[i] += w.w + 160.0;
            } else if self.x[i] > w.w + 80.0 {
                self.x[i] -= w.w + 160.0;
            }
            let (x, y) = (self.x[i], self.y[i]);
            // umbrella canopy catches drops
            if let Some((ux, uy)) = umb {
                let dx = x - ux;
                if dx.abs() < sp::UMB_R {
                    let yc = uy - (sp::UMB_R * sp::UMB_R - dx * dx).max(0.0).sqrt() * 0.6;
                    if oy < yc && y >= yc {
                        self.splash(w, x, yc, 0.5, 0.8, cfg.splash, now, false);
                        self.respawn(w, i);
                        continue;
                    }
                }
            }
            if self.lander[i] && !w.wins.is_empty() {
                let roll = w.rng.chance(LAND_CHANCE);
                let mut hit: Option<(String, f32, f32)> = None;
                for win in w.wins.iter().rev() {
                    let inside = x >= win.left && x < win.right;
                    if inside && oy < win.base && y >= win.base {
                        if roll {
                            hit = Some((win.addr.clone(), win.left, win.base));
                        }
                        break;
                    }
                    if inside && y >= win.base && y < win.bottom {
                        break;
                    }
                }
                if let Some((addr, left, base)) = hit {
                    let surf = if let Some(p) = w.piles.get_mut(&addr) {
                        let s = base - p.height_under(x - left, 1.0);
                        p.deposit(x - left, amt);
                        s
                    } else {
                        base
                    };
                    self.splash(w, x, surf, 1.0, 1.0, cfg.splash, now, true);
                    self.respawn(w, i);
                    continue;
                }
            }
            if y >= w.h - 2.0 {
                if self.lander[i] {
                    w.ground.deposit(x, amt * 0.3);
                    let s = w.h - w.ground.height_under(x, 1.0);
                    self.splash(w, x, s, 1.0, 1.0, cfg.splash, now, true);
                } else if w.rng.chance(0.2) {
                    self.splash(w, x, w.h - 1.0, 0.3, 1.0, cfg.splash, now, false);
                }
                self.respawn(w, i);
            }
        }
        if let Some((ux, uy)) = umb {
            self.drip_t += dt;
            if self.drip_t > 0.22 {
                self.drip_t = 0.0;
                let side = w.rng.sign();
                w.add_debris(
                    ux + side * sp::UMB_R * 0.97,
                    uy + 1.0,
                    side * 10.0,
                    30.0,
                    1.8,
                    -1.0,
                );
            }
        }
        self.water(w, dt);
        self.step_clouds(w, dt, now, wind);
        self.critters(w, now);
        w.step_debris(dt);
        w.step_bodies(dt);
        self.ripples.retain(|r| now - r.2 < 0.7);
    }

    fn water(&mut self, w: &mut World, dt: f32) {
        let wins = w.wins.clone();
        for win in &wins {
            let Some(p) = w.piles.get_mut(&win.addr) else {
                continue;
            };
            level(&mut p.h, 9);
            let mut drips = vec![];
            let n = p.h.len();
            for (side, i) in [(0usize, 0usize), (1, n - 1)] {
                if p.h[i] > 0.4 {
                    let take = p.h[i] * 0.08;
                    p.h[i] -= take;
                    p.spill[side] += take;
                    if p.spill[side] > 3.0 {
                        p.spill[side] = 0.0;
                        drips.push(side);
                    }
                }
            }
            let cap = p.cap;
            p.h.iter_mut()
                .for_each(|v| *v = (*v - EVAPORATE * dt).clamp(0.0, cap));
            for side in drips {
                let x = if side == 0 {
                    win.left + 1.0
                } else {
                    win.right - 1.0
                };
                w.add_debris(
                    x,
                    win.base + 1.0,
                    if side == 0 { -12.0 } else { 12.0 },
                    20.0,
                    2.2,
                    -1.0,
                );
            }
        }
        let g = &mut w.ground;
        level(&mut g.h, 21);
        let cap = g.cap;
        g.h.iter_mut()
            .for_each(|v| *v = (*v - (EVAPORATE + 0.012 * *v) * dt).clamp(0.0, cap));
    }

    fn step_clouds(&mut self, w: &World, dt: f32, _now: f64, wind: f32) {
        for c in &mut self.clouds {
            c.x += (c.speed + wind * 0.12) * dt;
            if c.x - c.w / 2.0 > w.w + 40.0 {
                c.x = -c.w / 2.0 - 40.0;
            } else if c.x + c.w / 2.0 < -40.0 {
                c.x = w.w + c.w / 2.0 + 40.0;
            }
        }
    }

    fn spawn_critters(&mut self, w: &mut World, cfg: &Config, now: f64) {
        self.spawned = true;
        let wins: Vec<_> = w
            .wins
            .iter()
            .filter(|x| x.width > 80.0 && x.base > 40.0)
            .cloned()
            .collect();
        for _ in 0..cfg.frogs {
            let (x, y) = if !wins.is_empty() {
                let win = &wins[w.rng.below(wins.len())];
                (
                    w.rng.range(win.left + 25.0, win.right - 25.0),
                    (win.base - 200.0).max(20.0),
                )
            } else {
                (w.rng.range(40.0, w.w - 40.0), w.h - 200.0)
            };
            let frog = Frog {
                facing: w.rng.sign(),
                next_hop: now + w.rng.range(5.0, 14.0) as f64,
                blink_until: 0.0,
                next_blink: now + w.rng.range(1.0, 5.0) as f64,
            };
            let k = sp::S_FROG;
            let id = w.add_body(x, y, vec![13.0 * k], Kind::Frog(frog));
            let i = w.body_index(id).unwrap();
            w.bodies[i].extent = Some([-17.0 * k, -27.0 * k, 34.0 * k, 29.0 * k]);
        }
        if cfg.duck {
            let duck = Duck {
                dir: w.rng.sign(),
                next_turn: now + w.rng.range(8.0, 20.0) as f64,
            };
            let x = w.rng.range(80.0, w.w - 80.0);
            let k = sp::S_DUCK;
            let id = w.add_body(x, w.h, vec![14.0 * k], Kind::Duck(duck));
            let i = w.body_index(id).unwrap();
            w.bodies[i].extent = Some([-21.0 * k, -30.0 * k, 42.0 * k, 32.0 * k]);
            w.bodies[i].support = Some(Support::Ground);
        }
    }

    fn critters(&mut self, w: &mut World, now: f64) {
        for i in 0..w.bodies.len() {
            let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
            let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
            match &mut kind {
                Kind::Frog(f) => {
                    if now > f.next_blink {
                        f.blink_until = now + 0.15;
                        f.next_blink = now + w.rng.range(2.0, 6.0) as f64;
                    }
                    if b.support.is_some() && !b.dragging && now > f.next_hop {
                        frog_hop(&mut b, f, w, now);
                    }
                }
                Kind::Duck(d) => duck_update(&mut b, d, w, now),
                _ => {}
            }
            b.kind = kind;
            w.bodies[i] = b;
        }
    }

    pub fn strike(&mut self, w: &mut World, now: f64) {
        let src = if self.clouds.is_empty() {
            None
        } else {
            Some(w.rng.below(self.clouds.len()))
        };
        let (sx, sy) = match src {
            Some(i) => (self.clouds[i].x, self.clouds[i].y + self.clouds[i].h * 0.5),
            None => (w.rng.range(0.2, 0.8) * w.w, 0.0),
        };
        let targets: Vec<(f32, f32)> = w
            .wins
            .iter()
            .filter(|x| x.base > sy + 120.0 && ((x.left + x.right) / 2.0 - sx).abs() < 700.0)
            .map(|x| (x.left + 10.0 + (x.width - 20.0) * 0.5, x.base))
            .collect();
        let (tx, ty) = if !targets.is_empty() && w.rng.chance(0.7) {
            let (tx, ty) = targets[w.rng.below(targets.len())];
            (tx + w.rng.range(-60.0, 60.0), ty)
        } else {
            (sx + w.rng.range(-250.0, 250.0), w.h)
        };
        let n = 9;
        let mut pts = vec![(sx, sy)];
        for i in 1..n {
            let f = i as f32 / n as f32;
            pts.push((
                sx + (tx - sx) * f + w.rng.normal(0.0, 22.0),
                sy + (ty - sy) * f,
            ));
        }
        pts.push((tx, ty));
        let j = 2 + w.rng.below(n - 4);
        let (mut bx, mut by) = pts[j];
        let mut branch = vec![pts[j]];
        for _ in 0..3 {
            bx += w.rng.normal(0.0, 18.0) + if tx < sx { 25.0 } else { -25.0 };
            by += (ty - sy) / n as f32 * 0.8;
            branch.push((bx, by));
        }
        self.bolt = Some((vec![pts, branch], now + 0.3));
        for _ in 0..3 {
            self.splash(w, tx, ty, 1.5, 1.6, 1.0, now, true);
        }
        if let Some(i) = src {
            self.clouds[i].surprised_until = now + 1.3;
            self.clouds[i].lit_until = now + 0.35;
        }
    }

    pub fn startle(&mut self, w: &mut World, now: f64) {
        self.flash_at = now;
        for c in &mut self.clouds {
            c.surprised_until = c.surprised_until.max(now + 0.6);
        }
        for b in &mut w.bodies {
            if matches!(b.kind, Kind::Frog(_)) && b.support.is_some() && !b.dragging {
                b.vy = -280.0;
                b.vx = 0.0;
                b.support = None;
            }
        }
    }

    pub fn on_click(&mut self, w: &mut World, id: BodyId, now: f64) {
        let Some(i) = w.body_index(id) else { return };
        let mut b = std::mem::replace(&mut w.bodies[i], Body::placeholder());
        let mut kind = std::mem::replace(&mut b.kind, Kind::Empty);
        match &mut kind {
            Kind::Frog(f) => frog_hop(&mut b, f, w, now),
            Kind::Duck(d) if b.support.is_some() && !b.dragging => {
                b.vy = -230.0;
                b.support = None;
                d.dir = -d.dir;
            }
            _ => {}
        }
        b.kind = kind;
        w.bodies[i] = b;
    }

    // ── drawing ──
    pub fn emit(&self, w: &World, cfg: &Config, sp_: &mut Sprites, f: &mut Frame, now: f64) {
        let (top, bot) = (
            parse_color(&cfg.puddle_color_top),
            parse_color(&cfg.puddle_color_bottom),
        );
        for win in &w.wins {
            if let Some(p) = w.piles.get(&win.addr) {
                f.pile(p, win.left, win.base, PileStyle::Water, top, bot);
            }
        }
        f.pile(&w.ground, 0.0, w.h, PileStyle::Water, top, bot);
        let ring = sp_.get("ripple", || sp::ripple(rgb("#e1e8ff")));
        for &(x, y, born) in &self.ripples {
            let a = ((now - born) / 0.7) as f32;
            if a >= 1.0 {
                continue;
            }
            let r = 2.5 + a * 16.0;
            f.front
                .push(Inst::centered(&ring, x, y, r * 2.0 + 4.0, r * 0.6 + 4.0).alpha(1.0 - a));
        }
        for b in &w.bodies {
            if b.hidden {
                continue;
            }
            match &b.kind {
                Kind::Frog(fr) => {
                    let state = if b.support.is_none() && !b.dragging {
                        "jump"
                    } else if now < fr.blink_until {
                        "blink"
                    } else {
                        "sit"
                    };
                    let facing = fr.facing;
                    let reg = sp_.get(&format!("frog:{state}:{facing}"), || {
                        sp::frog(state, facing)
                    });
                    f.front.push(Inst::natural(
                        &reg,
                        b.x - reg.w / 2.0,
                        b.y - 26.0 * sp::S_FROG,
                    ));
                }
                Kind::Duck(d) => {
                    let dir = d.dir;
                    let reg = sp_.get(&format!("duck:{dir}"), || sp::duck(dir));
                    let (bob, tilt) = if b.support.is_some() {
                        (
                            (now * 2.4 + b.id as f64).sin() as f32 * 1.4,
                            (now * 1.7 + b.id as f64).sin() as f32 * 5.0,
                        )
                    } else {
                        (0.0, 0.0)
                    };
                    f.front.push(Inst::pivot(
                        &reg,
                        b.x,
                        b.y + 4.0 * sp::S_DUCK + bob,
                        -21.0 * sp::S_DUCK,
                        -30.0 * sp::S_DUCK,
                        reg.w,
                        reg.h,
                        tilt * PI / 180.0,
                    ));
                }
                _ => {}
            }
        }
        // rain streaks rotated to follow the wind
        let angle = -(self.vx * 0.8).atan2(700.0);
        let dc = rgb(&cfg.drop_color);
        let streaks: Vec<_> = (0..3)
            .map(|d| {
                let (len, wid, a) = [(13.0, 1.1, 0.45), (19.0, 1.4, 0.7), (26.0, 1.9, 0.85)][d];
                sp_.get(&format!("streak:{d}:{}", cfg.drop_color), || {
                    sp::streak(len, wid, dc, a)
                })
            })
            .collect();
        let mask = cfg.mask_windows();
        for i in 0..self.x.len() {
            if mask && w.covered(self.x[i], self.y[i]) {
                continue;
            }
            if self.y[i] > -30.0 {
                let r = &streaks[self.depth[i] as usize];
                // pivot on the drop's head (bottom-centre of the streak sprite)
                f.front.push(Inst::pivot(
                    r,
                    self.x[i],
                    self.y[i],
                    -r.w / 2.0,
                    -r.h + 3.0,
                    r.w,
                    r.h,
                    angle,
                ));
            }
        }
        let deb = sp_.get("droplet", || sps::flake(rgb("#e6ecff"), 0.95));
        for p in &w.debris {
            f.front.push(Inst::at(
                &deb,
                p.x - p.size,
                p.y - p.size,
                p.size * 2.0,
                p.size * 2.0,
            ));
        }
        for c in &self.clouds {
            let state = if now < c.lit_until {
                "lit"
            } else if now < c.surprised_until {
                "surprised"
            } else {
                "sleepy"
            };
            let (cw, ch, seed) = (c.w, c.h, c.seed);
            let reg = sp_.get(&format!("cloud:{seed}:{state}"), || {
                sp::cloud(cw, ch, seed, state)
            });
            let bob = (now as f32 * 0.6 + c.phase).sin() * 2.5;
            f.front.push(Inst::natural(
                &reg,
                c.x - reg.w / 2.0,
                c.y - reg.h / 2.0 + bob,
            ));
        }
        if let Some((px, py, a)) = self.umbrella
            && a > 0.02
        {
            let reg = sp_.get("umbrella", sp::umbrella);
            let (ox, oy) = umb_origin(px, py);
            f.front.push(Inst::natural(&reg, ox, oy).alpha(a));
        }
        let white = sp_.white;
        if let Some((lines, until)) = &self.bolt
            && now < *until
        {
            for line in lines {
                for seg in line.windows(2) {
                    f.line(
                        &white,
                        seg[0],
                        seg[1],
                        7.0,
                        [200.0 / 255.0, 180.0 / 255.0, 1.0, 0.45],
                    );
                }
                for seg in line.windows(2) {
                    f.line(&white, seg[0], seg[1], 2.2, [1.0, 1.0, 1.0, 1.0]);
                }
            }
        }
        let fl = flash_curve(now - self.flash_at) * cfg.lightning_flash;
        if fl > 0.01 {
            f.rect(&white, 0.0, 0.0, w.w, w.h, [0.957, 0.94, 1.0, fl.min(0.8)]);
        }
    }
}

fn frog_hop(b: &mut Body, f: &mut Frog, w: &mut World, now: f64) {
    f.next_hop = now + w.rng.range(6.0, 18.0) as f64;
    let mut targets: Vec<(f32, f32)> = vec![];
    for win in &w.wins {
        if win.width > 60.0 && win.base > 40.0 {
            let tx = w.rng.range(win.left + 20.0, win.right - 20.0);
            if (tx - b.x).abs() < 1100.0 {
                let h = w
                    .piles
                    .get(&win.addr)
                    .map_or(0.0, |p: &Pile| p.height_under(tx - win.left, 6.0));
                targets.push((tx, win.base - h));
            }
        }
    }
    if targets.is_empty() || w.rng.chance(0.25) {
        let tx = (b.x + w.rng.range(-120.0, 120.0)).clamp(20.0, w.w - 20.0);
        targets = vec![(tx, b.y)];
    }
    let (tx, ty) = targets[w.rng.below(targets.len())];
    f.facing = if tx >= b.x { 1.0 } else { -1.0 };
    ballistic(b, tx, ty, 45.0);
}

fn duck_update(b: &mut Body, d: &mut Duck, w: &mut World, now: f64) {
    if b.dragging || b.support.is_none() {
        return;
    }
    if now > d.next_turn {
        d.dir = -d.dir;
        d.next_turn = now + w.rng.range(8.0, 20.0) as f64;
    }
    let step = d.dir * 14.0 / 60.0;
    match b.support.clone() {
        Some(Support::Ground) => {
            b.x += step;
            if b.x < 30.0 || b.x > w.w - 30.0 {
                d.dir = -d.dir;
                b.x = b.x.clamp(30.0, w.w - 30.0);
            }
        }
        Some(Support::Win(addr, dx)) => {
            if let Some(win) = w.win(&addr) {
                let mut ndx = dx + step;
                if ndx < 22.0 || ndx > win.width - 22.0 {
                    d.dir = -d.dir;
                    ndx = ndx.clamp(22.0, win.width - 22.0);
                }
                b.support = Some(Support::Win(addr, ndx));
            }
        }
        _ => {}
    }
}

// ───────────── controller ─────────────

pub struct RainCtl {
    rng: crate::util::Rng,
    next_strike: f64,
    last_move: f64,
    umb_alpha: f32,
    started: bool,
}

impl RainCtl {
    pub fn new(_cfg: &Config) -> RainCtl {
        RainCtl {
            rng: crate::util::Rng::from_time(),
            next_strike: 0.0,
            last_move: 0.0,
            umb_alpha: 0.0,
            started: false,
        }
    }

    pub fn on_cursor(
        &mut self,
        mons: &mut [Monitor],
        cfg: &Config,
        now: f64,
        _cur: Option<(f32, f32)>,
        dragging: bool,
        moving: bool,
    ) {
        let [lo, hi] = cfg.lightning_interval;
        if !self.started {
            self.started = true;
            self.next_strike = now + self.rng.range(lo, hi) as f64 * 0.5;
        }
        if moving {
            self.last_move = now;
        }
        let target = if cfg.umbrella && now - self.last_move < 3.0 && !dragging {
            1.0
        } else {
            0.0
        };
        self.umb_alpha += (target - self.umb_alpha) * 0.12;
        for m in mons.iter_mut() {
            if let ModeSim::Rain(s) = &mut m.sim {
                s.umbrella = m.world.cursor_now.map(|c| (c.0, c.1, self.umb_alpha));
            }
        }
        if now >= self.next_strike {
            self.next_strike = now + self.rng.range(lo, hi) as f64;
            if cfg.behind() {
                return; // no lightning while the weather is behind windows
            }
            let vis: Vec<usize> = (0..mons.len()).filter(|&i| !mons[i].world.hidden).collect();
            if vis.is_empty() {
                return;
            }
            let weights: Vec<f32> = vis
                .iter()
                .map(|&i| mons[i].world.w * mons[i].world.h)
                .collect();
            let pick = vis[self.rng.weighted(&weights)];
            for &i in &vis {
                let m = &mut mons[i];
                if let ModeSim::Rain(s) = &mut m.sim {
                    if i == pick {
                        s.strike(&mut m.world, now);
                    }
                    s.startle(&mut m.world, now);
                }
            }
            mons[pick].world.events.push(Event::Lightning);
            log::info!("lightning");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ModeKind;
    use crate::sim::core::Win;

    #[test]
    fn puddles_settle_at_a_steady_level() {
        let cfg = Config::defaults(ModeKind::Rain);
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
        w.wins.push(Win {
            addr: "w".into(),
            left: 0.0,
            base: 50.0,
            width: 1700.0,
            right: 1700.0,
            bottom: 1400.0,
        });
        w.piles.insert("w".into(), Pile::new(1700.0, 6.0));
        w.alive.insert("w".into());
        let mut s = RainSim::new(&mut w, &cfg);
        let mut t = 0.0;
        for _ in 0..(60 * 420) {
            t += 1.0 / 60.0;
            s.step(&mut w, &cfg, 1.0 / 60.0, t as f32, 40.0, t);
        }
        let win_mean = w.piles["w"].h.iter().sum::<f32>() / w.piles["w"].h.len() as f32;
        let ground_mean = w.ground.h.iter().sum::<f32>() / w.ground.h.len() as f32;
        assert!(
            win_mean > 2.5 && win_mean <= 6.0,
            "window puddle {win_mean}"
        );
        // typically ~5 px (seeded runs: 3.7..7.0); the low bound only checks it isn't dry
        assert!(
            ground_mean > 2.0 && ground_mean < 12.0,
            "ground puddle {ground_mean}"
        );
    }

    #[test]
    fn umbrella_blocks_rain() {
        let cfg = Config::defaults(ModeKind::Rain);
        let mut w = World::new("T", 1600.0, 900.0, &cfg);
        let mut s = RainSim::new(&mut w, &cfg);
        s.umbrella = Some((800.0, 600.0, 1.0));
        let (ux, uy) = umb_canopy(800.0, 600.0);
        let mut under = 0;
        let mut t = 0.0;
        for _ in 0..240 {
            t += 1.0 / 60.0;
            s.step(&mut w, &cfg, 1.0 / 60.0, t as f32, 0.0, t);
            if t > 1.0 {
                under += (0..s.x.len())
                    .filter(|&i| {
                        (s.x[i] - ux).abs() < sp::UMB_R * 0.8
                            && s.y[i] > uy + 5.0
                            && s.y[i] < uy + 60.0
                    })
                    .count();
            }
        }
        assert!(under < 15, "{under} drops got under the umbrella");
    }

    #[test]
    fn no_lightning_behind_windows() {
        let strikes = |placement: &str| {
            let mut cfg = Config::defaults(ModeKind::Rain);
            cfg.lightning_interval = [0.5, 1.0];
            cfg.placement = placement.into();
            let mut e = crate::sim::Engine::new(cfg, 0.0);
            e.add_monitor("DP", 0.0, 0.0, 3440.0, 1440.0);
            let mut t = 0.0;
            for _ in 0..(60 * 10) {
                t += 1.0 / 60.0;
                e.tick(None, 1.0 / 60.0, t, t);
            }
            e.events.iter().filter(|e| **e == Event::Lightning).count()
        };
        assert!(strikes("front") > 3);
        assert_eq!(strikes("behind"), 0);
    }
}
