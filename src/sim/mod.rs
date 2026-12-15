//! The engine: per-monitor worlds, window tracking, the cursor brush, dragging,
//! and dispatch to the active weather mode. Independent of Wayland so it can be
//! tested headless.

pub mod beach;
pub mod beachfolk;
pub mod core;
pub mod country;
pub mod countryfolk;
pub mod dozer;
pub mod kinds;
pub mod leaves;
pub mod night;
pub mod nightfolk;
pub mod rain;
pub mod reef;
pub mod reeffolk;
pub mod snow;
pub mod snowfolk;
pub mod spring;
pub mod springfolk;

use self::core::{BodyId, Pile, Win, World};
use crate::config::{Config, ModeKind};
use crate::hypr::{Client, Hypr, Monitor as HMon};
use crate::render::frame::Frame;
use crate::sprites::Sprites;
use std::collections::{HashMap, HashSet, VecDeque};

/// Things other parts of the program care about (OpenRGB, logging).
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Sparkle,
    Lightning,
    Gust,
    /// A spring sun-shower of this many seconds is starting.
    Shower(f32),
    /// A summer-night shooting star is crossing the screen.
    ShootingStar,
    /// A big wave is rolling up the beach.
    BigWave,
    /// The whale is singing.
    WhaleSong,
}

pub enum ModeSim {
    Snow(snow::SnowSim),
    Rain(rain::RainSim),
    Leaves(leaves::LeavesSim),
    Spring(spring::SpringSim),
    Night(night::NightSim),
    Beach(beach::BeachSim),
    Reef(reef::ReefSim),
    Country(country::CountrySim),
}

pub enum ModeCtl {
    Snow(snow::SnowCtl),
    Rain(rain::RainCtl),
    Leaves(leaves::LeavesCtl),
    Spring(spring::SpringCtl),
    Night(night::NightCtl),
    Beach(beach::BeachCtl),
    Reef(reef::ReefCtl),
    Country(country::CountryCtl),
}

impl ModeSim {
    /// A window's pile was shaken off: throw the season's own material about.
    pub fn shaken(&mut self, w: &mut World, spots: &[(f32, f32, f32)]) {
        match self {
            ModeSim::Leaves(s) => s.shaken(w, spots),
            ModeSim::Spring(s) => s.shaken(w, spots),
            ModeSim::Country(s) => s.shaken(w, spots),
            ModeSim::Snow(_) | ModeSim::Rain(_) | ModeSim::Beach(_) => w.shaken_debris(spots),
            // nothing piles up at night or under the sea
            ModeSim::Night(_) | ModeSim::Reef(_) => {}
        }
    }
}

pub struct Monitor {
    pub name: String,
    pub gx: f32,
    pub gy: f32,
    pub world: World,
    pub sim: ModeSim,
    pub frame: Frame,
}

struct Drag {
    mon: usize,
    id: BodyId,
    grab: (f32, f32),
    start: (f32, f32),
    hist: VecDeque<(f64, f32, f32)>,
    moved: bool,
}

pub struct Engine {
    pub cfg: Config,
    pub monitors: Vec<Monitor>,
    pub ctl: ModeCtl,
    pub events: Vec<Event>,
    pub sprites: Sprites,
    pub debug: bool,
    border: f32,
    parked: HashMap<String, Pile>,
    last_geo: HashMap<String, (f32, f32, f32, f32, f64, u32)>,
    cursor: Option<(f32, f32)>,
    wind: f32,
    drag: Option<Drag>,
}

impl Engine {
    pub fn new(cfg: Config, border: f32) -> Engine {
        let ctl = match cfg.mode_kind() {
            ModeKind::Snow => ModeCtl::Snow(snow::SnowCtl::new(&cfg)),
            ModeKind::Rain => ModeCtl::Rain(rain::RainCtl::new(&cfg)),
            ModeKind::Leaves => ModeCtl::Leaves(leaves::LeavesCtl::new(&cfg)),
            ModeKind::Spring => ModeCtl::Spring(spring::SpringCtl::new(&cfg)),
            ModeKind::Night => ModeCtl::Night(night::NightCtl::new(&cfg)),
            ModeKind::Beach => ModeCtl::Beach(beach::BeachCtl::new(&cfg)),
            ModeKind::Reef => ModeCtl::Reef(reef::ReefCtl::new(&cfg)),
            ModeKind::Country => ModeCtl::Country(country::CountryCtl::new(&cfg)),
        };
        Engine {
            wind: cfg.wind,
            cfg,
            monitors: vec![],
            ctl,
            events: vec![],
            sprites: Sprites::new(),
            debug: false,
            border,
            parked: HashMap::new(),
            last_geo: HashMap::new(),
            cursor: None,
            drag: None,
        }
    }

    /// Swap in a changed config of the same season, live: the particles and
    /// critters start afresh with the new settings, but piles, puddles,
    /// snowmen and what we know about windows carry over.
    pub fn retune(&mut self, cfg: Config) {
        let saved = self.save_bodies();
        let (cap_w, cap_g) = (cfg.max_pile_window, cfg.max_pile_ground);
        let mut fresh = Engine::new(cfg, self.border);
        fresh.debug = self.debug;
        std::mem::swap(&mut fresh.sprites, &mut self.sprites);
        let recap = |p: &mut Pile, cap: f32| {
            p.cap = cap;
            p.h.iter_mut().for_each(|v| *v = v.min(cap));
        };
        if fresh.mode() == self.mode() {
            for old in &mut self.monitors {
                let (w, h) = (old.world.w, old.world.h);
                let i = fresh.add_monitor(&old.name, old.gx, old.gy, w, h);
                if i == usize::MAX {
                    continue;
                }
                let (ow, nw) = (&mut old.world, &mut fresh.monitors[i].world);
                nw.ground = std::mem::replace(&mut ow.ground, Pile::new(1.0, 0.0));
                recap(&mut nw.ground, cap_g);
                nw.piles = std::mem::take(&mut ow.piles);
                nw.piles.values_mut().for_each(|p| recap(p, cap_w));
                nw.wins = std::mem::take(&mut ow.wins);
                nw.alive = std::mem::take(&mut ow.alive);
                nw.hidden = ow.hidden;
                nw.dozers = std::mem::take(&mut ow.dozers);
                nw.cursor_now = ow.cursor_now;
                nw.cursor_rest = ow.cursor_rest;
            }
            fresh.parked = std::mem::take(&mut self.parked);
            fresh.parked.values_mut().for_each(|p| recap(p, cap_w));
            fresh.last_geo = std::mem::take(&mut self.last_geo);
            fresh.cursor = self.cursor;
            fresh.load_bodies(&saved);
        }
        *self = fresh;
    }

    /// Send bulldozers out on every visible monitor.
    pub fn bulldoze(&mut self, now: f64) {
        if matches!(self.mode(), ModeKind::Night | ModeKind::Reef) {
            log::info!("nothing to bulldoze in this season");
            return;
        }
        let n: usize = self
            .monitors
            .iter_mut()
            .filter(|m| !m.world.hidden)
            .map(|m| dozer::start(&mut m.world, now))
            .sum();
        log::info!("bulldozers out: {n}");
    }

    pub fn mode(&self) -> ModeKind {
        self.cfg.mode_kind()
    }

    /// Add (or replace) a monitor overlay of the given logical size.
    pub fn add_monitor(&mut self, name: &str, gx: f32, gy: f32, w: f32, h: f32) -> usize {
        if !self.cfg.monitors.is_empty() && !self.cfg.monitors.iter().any(|m| m == name) {
            return usize::MAX;
        }
        if let Some(i) = self.monitors.iter().position(|m| m.name == name) {
            self.monitors.remove(i);
        }
        let mut world = World::new(name, w, h, &self.cfg);
        let sim = match self.mode() {
            ModeKind::Snow => ModeSim::Snow(snow::SnowSim::new(&mut world, &self.cfg)),
            ModeKind::Rain => ModeSim::Rain(rain::RainSim::new(&mut world, &self.cfg)),
            ModeKind::Leaves => ModeSim::Leaves(leaves::LeavesSim::new(&mut world, &self.cfg)),
            ModeKind::Spring => ModeSim::Spring(spring::SpringSim::new(&mut world, &self.cfg)),
            ModeKind::Night => ModeSim::Night(night::NightSim::new(&mut world, &self.cfg)),
            ModeKind::Beach => ModeSim::Beach(beach::BeachSim::new(&mut world, &self.cfg)),
            ModeKind::Reef => ModeSim::Reef(reef::ReefSim::new(&mut world, &self.cfg)),
            ModeKind::Country => ModeSim::Country(country::CountrySim::new(&mut world, &self.cfg)),
        };
        self.monitors.push(Monitor {
            name: name.to_string(),
            gx,
            gy,
            world,
            sim,
            frame: Frame::default(),
        });
        self.monitors.len() - 1
    }

    pub fn remove_monitor(&mut self, name: &str) {
        self.monitors.retain(|m| m.name != name);
    }

    pub fn monitor_index(&self, name: &str) -> Option<usize> {
        self.monitors.iter().position(|m| m.name == name)
    }

    pub fn clear(&mut self) {
        for p in self.parked.values_mut() {
            p.h.iter_mut().for_each(|v| *v = 0.0);
        }
        for m in &mut self.monitors {
            m.world.ground.h.iter_mut().for_each(|v| *v = 0.0);
            m.world
                .piles
                .values_mut()
                .for_each(|p| p.h.iter_mut().for_each(|v| *v = 0.0));
            m.world.debris.clear();
            m.world.bodies.retain(|b| !(b.is_ball() || b.is_snowman()));
        }
        self.drag = None;
    }

    // ───────────── window tracking (≈20 Hz) ─────────────

    pub fn poll(&mut self, hypr: &Hypr, now: f64) {
        let (Some(mons), Some(clients)) = (hypr.monitors(), hypr.clients()) else {
            return;
        };
        self.apply_windows(&mons, &clients, now);
    }

    pub fn apply_windows(&mut self, mons: &[HMon], clients: &[Client], now: f64) {
        for hm in mons {
            if let Some(m) = self.monitors.iter_mut().find(|m| m.name == hm.name) {
                m.gx = hm.x;
                m.gy = hm.y;
            }
        }
        let mut visible_ws = HashSet::new();
        for m in mons {
            visible_ws.insert(m.active_ws);
            if m.special_ws != 0 {
                visible_ws.insert(m.special_ws);
            }
        }
        // gather every window pile so windows can move between monitors
        let mut piles: HashMap<String, Pile> = std::mem::take(&mut self.parked);
        for m in &mut self.monitors {
            piles.extend(m.world.piles.drain());
        }
        let b = self.border;
        let alive: HashSet<String> = clients.iter().map(|c| c.address.clone()).collect();
        let mut per_mon: Vec<Vec<((i32, i64), Win)>> = vec![vec![]; self.monitors.len()];
        let mut fullscreen = HashSet::new();
        let mut shakes: Vec<(usize, String)> = vec![];
        for c in clients {
            if !c.mapped || c.hidden || !visible_ws.contains(&c.workspace) {
                continue;
            }
            let Some(hm) = mons.iter().find(|m| m.id == c.monitor) else {
                continue;
            };
            let Some(mi) = self.monitors.iter().position(|m| m.name == hm.name) else {
                continue;
            };
            let (x, y, w, h) = (c.x - b, c.y - b, c.w + 2.0 * b, c.h + 2.0 * b);
            if c.fullscreen & 2 != 0 {
                fullscreen.insert(mi);
            }
            let pile = piles
                .entry(c.address.clone())
                .or_insert_with(|| Pile::new(w, self.cfg.max_pile_window));
            pile.resize(w);
            pile.cap = self.cfg.max_pile_window;
            let (lx, ly) = (x - hm.x, y - hm.y);
            // windows being dragged around shake their pile off
            let mut streak = 0;
            if let Some(&(px, py, pw, ph, pt, ps)) = self.last_geo.get(&c.address) {
                let moved = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
                if moved > 2.0 && (pw, ph) == (w, h) {
                    streak = ps + 1;
                    if streak >= 2 && moved / ((now - pt) as f32).max(1e-3) > 500.0 {
                        shakes.push((mi, c.address.clone()));
                    }
                }
            }
            self.last_geo
                .insert(c.address.clone(), (x, y, w, h, now, streak));
            let order = (if c.floating { 1 } else { 0 }, -c.focus_history);
            per_mon[mi].push((
                order,
                Win {
                    addr: c.address.clone(),
                    left: lx,
                    base: ly,
                    width: w,
                    right: lx + w,
                    bottom: ly + h,
                },
            ));
        }
        for (mi, items) in per_mon.into_iter().enumerate() {
            let mut items = items;
            items.sort_by_key(|it| it.0);
            let m = &mut self.monitors[mi];
            m.world.wins = items.into_iter().map(|it| it.1).collect();
            for w in &m.world.wins {
                if let Some(p) = piles.remove(&w.addr) {
                    m.world.piles.insert(w.addr.clone(), p);
                }
            }
            m.world.alive = alive.clone();
            m.world.hidden = fullscreen.contains(&mi);
        }
        for (mi, addr) in shakes {
            let m = &mut self.monitors[mi];
            let w = &mut m.world;
            if let (Some(mut p), Some(win)) = (w.piles.remove(&addr), w.win(&addr).cloned()) {
                let spots = w.shake_pile(&mut p, win.left, win.base, 0.45);
                w.piles.insert(addr, p);
                m.sim.shaken(&mut m.world, &spots);
            }
        }
        // closed windows drop their pile
        for (addr, mut pile) in piles {
            if alive.contains(&addr) {
                self.parked.insert(addr, pile);
                continue;
            }
            if let Some(geo) = self.last_geo.remove(&addr)
                && let Some(m) = self.monitors.iter_mut().find(|m| {
                    geo.0 - m.gx >= 0.0
                        && geo.0 - m.gx < m.world.w
                        && geo.1 - m.gy >= 0.0
                        && geo.1 - m.gy < m.world.h
                })
            {
                let (l, t) = (geo.0 - m.gx, geo.1 - m.gy);
                let spots = m.world.shake_pile(&mut pile, l, t, 1.0);
                m.sim.shaken(&mut m.world, &spots);
            }
        }
    }

    // ───────────── per frame ─────────────

    pub fn tick(&mut self, cur: Option<(f32, f32)>, dt: f32, t: f64, now: f64) {
        let base = self.cfg.wind;
        let tf = t as f32;
        self.wind =
            base + base * 0.8 * (tf * 0.07).sin() + 10.0 * (tf * 0.31).sin() * (tf * 0.05).sin();
        let r = self.cfg.brush_radius;
        let dragging = self.drag.is_some();
        let moving = matches!((cur, self.cursor), (Some(a), Some(b)) if (a.0 - b.0).abs() + (a.1 - b.1).abs() > 1.0);
        for (mi, m) in self.monitors.iter_mut().enumerate() {
            let w = &mut m.world;
            let local = cur.and_then(|c| {
                let (x, y) = (c.0 - m.gx, c.1 - m.gy);
                (x >= 0.0 && x < w.w && y >= 0.0 && y < w.h).then_some((x, y))
            });
            w.cursor_now = local;
            w.cursor_moving = moving;
            if w.hidden {
                continue;
            }
            if let (Some(c), Some(p), false) = (cur, self.cursor, dragging) {
                let a = (p.0 - m.gx, p.1 - m.gy);
                let b = (c.0 - m.gx, c.1 - m.gy);
                let near = |q: (f32, f32)| q.0 > -r && q.0 < w.w + r && q.1 > -r && q.1 < w.h + r;
                if near(a) || near(b) {
                    let got = match &mut m.sim {
                        ModeSim::Leaves(s) => s.wipe(w, a, b, dt, r),
                        ModeSim::Spring(s) => s.wipe(w, a, b, dt, r),
                        ModeSim::Night(s) => s.wipe(w, a, b, dt, r),
                        ModeSim::Reef(s) => s.wipe(w, a, b, dt, r),
                        ModeSim::Country(s) => s.wipe(w, a, b, dt, r),
                        _ => w.wipe(a, b, dt, r),
                    };
                    if got > 0.0 {
                        match &mut self.ctl {
                            ModeCtl::Snow(c) => c.on_wiped(now, mi, got),
                            ModeCtl::Leaves(c) => c.on_wiped(now, mi, got),
                            ModeCtl::Spring(c) => c.on_wiped(now, mi, got),
                            ModeCtl::Rain(_)
                            | ModeCtl::Night(_)
                            | ModeCtl::Beach(_)
                            | ModeCtl::Reef(_)
                            | ModeCtl::Country(_) => {}
                        }
                    }
                }
            }
            let cfg = &self.cfg;
            match &mut m.sim {
                ModeSim::Snow(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Rain(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Leaves(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Spring(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Night(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Beach(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Reef(s) => s.step(w, cfg, dt, tf, self.wind, now),
                ModeSim::Country(s) => s.step(w, cfg, dt, tf, self.wind, now),
            }
            let spilled = dozer::step(w, now, dt);
            if !spilled.is_empty() {
                m.sim.shaken(w, &spilled);
            }
            self.events.append(&mut w.events);
        }
        match &mut self.ctl {
            ModeCtl::Snow(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Rain(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Leaves(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Spring(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Night(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Beach(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Reef(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
            ModeCtl::Country(c) => {
                c.on_cursor(&mut self.monitors, &self.cfg, now, cur, dragging, moving)
            }
        }
        for m in &mut self.monitors {
            self.events.append(&mut m.world.events);
        }
        self.cursor = cur;
    }

    /// Build the draw list for one monitor.
    pub fn emit(&mut self, mi: usize, now: f64) {
        let look = dozer::look(self.mode());
        let cfg = &self.cfg;
        let sprites = &mut self.sprites;
        let m = &mut self.monitors[mi];
        m.frame.clear();
        if m.world.hidden {
            return;
        }
        match &m.sim {
            ModeSim::Snow(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Rain(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Leaves(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Spring(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Night(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Beach(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Reef(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
            ModeSim::Country(s) => s.emit(&m.world, cfg, sprites, &mut m.frame, now),
        }
        dozer::emit(&m.world, sprites, &mut m.frame, now, look);
    }

    /// Screen rects (local) that should catch clicks on this monitor.
    pub fn input_rects(&self, mi: usize) -> Vec<[i32; 4]> {
        let m = &self.monitors[mi];
        if m.world.hidden {
            return vec![];
        }
        if self.drag.as_ref().is_some_and(|d| d.mon == mi) {
            return vec![[0, 0, m.world.w as i32, m.world.h as i32]];
        }
        m.world
            .bodies
            .iter()
            .filter(|b| !b.hidden && !matches!(b.kind, kinds::Kind::Empty))
            .map(|b| {
                let [x, y, w, h] = b.bbox();
                [
                    (x - 3.0) as i32,
                    (y - 3.0) as i32,
                    (w + 6.0) as i32,
                    (h + 6.0) as i32,
                ]
            })
            .collect()
    }

    // ───────────── pointer (only reaches us over bodies) ─────────────

    fn body_at(&self, mi: usize, x: f32, y: f32) -> Option<BodyId> {
        self.monitors[mi]
            .world
            .bodies
            .iter()
            .rev()
            .find(|b| !b.hidden && b.hit(x, y))
            .map(|b| b.id)
    }

    pub fn press(&mut self, mi: usize, x: f32, y: f32, button: u32, now: f64) -> bool {
        if mi >= self.monitors.len() {
            return false;
        }
        let Some(id) = self.body_at(mi, x, y) else {
            return false;
        };
        if self.debug {
            log::info!("press at {x:.0},{y:.0} -> body {id} (button {button})");
        }
        if button == 0x111 {
            // BTN_RIGHT
            self.right_click(mi, id, now);
            return true;
        }
        let w = &mut self.monitors[mi].world;
        let Some(i) = w.body_index(id) else {
            return false;
        };
        let mut b = w.bodies.remove(i);
        b.dragging = true;
        b.support = None;
        b.vx = 0.0;
        b.vy = 0.0;
        let grab = (x - b.x, y - b.y);
        w.bodies.push(b); // bring to front
        w.drag = Some(id);
        let mut hist = VecDeque::new();
        hist.push_back((now, x - grab.0, y - grab.1));
        self.drag = Some(Drag {
            mon: mi,
            id,
            grab,
            start: (x, y),
            hist,
            moved: false,
        });
        true
    }

    pub fn motion(&mut self, mi: usize, x: f32, y: f32, now: f64) {
        let Some(d) = self.drag.as_mut() else { return };
        if d.mon != mi {
            return;
        }
        if (x - d.start.0).abs() >= 4.0 || (y - d.start.1).abs() >= 4.0 {
            d.moved = true;
        }
        let (gx, gy) = d.grab;
        let id = d.id;
        let m = &mut self.monitors[mi];
        let w = &mut m.world;
        let Some(i) = w.body_index(id) else { return };
        let r = w.bodies[i].r();
        let prev = (w.bodies[i].x, w.bodies[i].y - r);
        let nx = (x - gx).clamp(r, (w.w - r).max(r));
        let ny = (y - gy).min(w.h);
        w.bodies[i].x = nx;
        w.bodies[i].y = ny;
        if let ModeSim::Snow(s) = &mut m.sim {
            s.roll(w, id, prev, (nx, ny - r));
        }
        d.hist.push_back((now, nx, ny));
        if d.hist.len() > 6 {
            d.hist.pop_front();
        }
    }

    pub fn release(&mut self, mi: usize, now: f64) {
        let Some(d) = self.drag.take() else { return };
        let m = &mut self.monitors[d.mon];
        m.world.drag = None;
        let Some(i) = m.world.body_index(d.id) else {
            return;
        };
        m.world.bodies[i].dragging = false;
        if !d.moved {
            self.click(d.mon, d.id, now);
            return;
        }
        let (t0, x0, y0) = d.hist[0];
        let (t1, x1, y1) = *d.hist.back().unwrap();
        let b = &mut m.world.bodies[i];
        if t1 - t0 > 0.005 && now - t1 < 0.08 {
            let dt = (t1 - t0) as f32;
            b.vx = ((x1 - x0) / dt).clamp(-1800.0, 1800.0);
            b.vy = ((y1 - y0) / dt).clamp(-1800.0, 1800.0);
        }
        let _ = mi;
        let id = d.id;
        let cfg = &self.cfg;
        if let ModeSim::Snow(s) = &mut m.sim {
            s.on_release(&mut m.world, cfg, id);
        }
    }

    fn click(&mut self, mi: usize, id: BodyId, now: f64) {
        let cfg = &self.cfg;
        let m = &mut self.monitors[mi];
        match &mut m.sim {
            ModeSim::Snow(s) => s.on_click(&mut m.world, cfg, id, now),
            ModeSim::Rain(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Leaves(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Spring(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Night(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Beach(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Reef(s) => s.on_click(&mut m.world, id, now),
            ModeSim::Country(s) => s.on_click(&mut m.world, id, now),
        }
    }

    fn right_click(&mut self, mi: usize, id: BodyId, now: f64) {
        let m = &mut self.monitors[mi];
        let w = &m.world;
        let critter = w
            .body_index(id)
            .map(|i| !(w.bodies[i].is_ball() || w.bodies[i].is_snowman()))
            .unwrap_or(false);
        if critter {
            self.click(mi, id, now);
        } else {
            m.world.burst(id);
        }
    }
    // ───────────── persistence (snowballs & snowmen) ─────────────

    pub fn save_bodies(&self) -> serde_json::Value {
        let mut out = serde_json::Map::new();
        for m in &self.monitors {
            let items: Vec<_> = m
                .world
                .bodies
                .iter()
                .filter(|b| b.is_ball() || b.is_snowman())
                .map(|b| {
                    let outfit = if let kinds::Kind::Snowman(s) = &b.kind {
                        s.outfit
                    } else {
                        0
                    };
                    serde_json::json!({"x": b.x, "y": b.y, "radii": b.radii, "outfit": outfit})
                })
                .collect();
            out.insert(m.name.clone(), serde_json::Value::Array(items));
        }
        serde_json::Value::Object(out)
    }

    pub fn load_bodies(&mut self, v: &serde_json::Value) {
        if self.mode() != ModeKind::Snow {
            return;
        }
        let Some(obj) = v.as_object() else { return };
        for m in &mut self.monitors {
            let Some(items) = obj.get(&m.name).and_then(|v| v.as_array()) else {
                continue;
            };
            for it in items {
                let radii: Vec<f32> = it["radii"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_f64())
                            .map(|v| v as f32)
                            .collect()
                    })
                    .unwrap_or_default();
                if radii.is_empty() {
                    continue;
                }
                let kind = if radii.len() > 1 {
                    kinds::Kind::Snowman(kinds::Snowman {
                        outfit: it["outfit"].as_u64().unwrap_or(0) as usize,
                        ..Default::default()
                    })
                } else {
                    kinds::Kind::Ball
                };
                let x = it["x"].as_f64().unwrap_or(100.0) as f32;
                let y = (it["y"].as_f64().unwrap_or(0.0) as f32).min(m.world.h) - 2.0;
                let man = radii.len() > 1;
                let ext = man.then(|| crate::sprites::snow::snowman_extent(&radii));
                let id = m.world.add_body(x, y, radii, kind);
                if let Some(i) = m.world.body_index(id) {
                    m.world.bodies[i].extent = ext;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client(addr: &str, x: f32, y: f32, w: f32, h: f32) -> Client {
        Client {
            address: addr.into(),
            x,
            y,
            w,
            h,
            workspace: 1,
            monitor: 0,
            floating: false,
            fullscreen: 0,
            focus_history: 0,
            mapped: true,
            hidden: false,
        }
    }

    #[test]
    fn retune_keeps_piles_windows_and_snowmen() {
        let mut e = Engine::new(Config::defaults(ModeKind::Snow), 2.0);
        e.add_monitor("A", 0.0, 0.0, 1200.0, 800.0);
        let mons = [HMon {
            id: 0,
            name: "A".into(),
            x: 0.0,
            y: 0.0,
            active_ws: 1,
            special_ws: 0,
        }];
        let clients = [client("0xw", 200.0, 300.0, 500.0, 300.0)];
        e.apply_windows(&mons, &clients, 0.0);
        let w = &mut e.monitors[0].world;
        assert_eq!(w.wins.len(), 1);
        let addr = w.wins[0].addr.clone();
        w.piles.get_mut(&addr).unwrap().deposit(100.0, 50.0);
        w.ground.deposit(300.0, 50.0);
        w.add_body(
            600.0,
            790.0,
            vec![20.0, 14.0, 10.0],
            kinds::Kind::Snowman(Default::default()),
        );
        let before = w.piles[&addr].max();
        assert!(before > 0.0);

        let mut cfg = Config::defaults(ModeKind::Snow);
        cfg.density = 2.0;
        cfg.max_pile_window = before / 2.0;
        cfg.penguin = false;
        e.retune(cfg);
        let w = &e.monitors[0].world;
        assert_eq!(e.cfg.density, 2.0);
        assert_eq!(w.wins.len(), 1, "windows carry over");
        assert!(
            (w.piles[&addr].max() - before / 2.0).abs() < 1e-3,
            "pile kept, trimmed to the new cap"
        );
        assert!(w.ground.max() > 0.0, "ground pile kept");
        assert_eq!(w.bodies.iter().filter(|b| b.is_snowman()).count(), 1);

        // a different season starts afresh
        e.retune(Config::defaults(ModeKind::Rain));
        assert_eq!(e.mode(), ModeKind::Rain);
        assert!(e.monitors.is_empty());
    }

    #[test]
    fn covered_means_over_a_window() {
        let mut e = Engine::new(Config::defaults(ModeKind::Spring), 2.0);
        e.add_monitor("A", 0.0, 0.0, 1200.0, 800.0);
        let w = &mut e.monitors[0].world;
        w.wins.push(Win {
            addr: "a".into(),
            left: 100.0,
            base: 100.0,
            width: 200.0,
            right: 300.0,
            bottom: 400.0,
        });
        assert!(w.covered(150.0, 200.0));
        assert!(!w.covered(150.0, 90.0));
        assert!(!w.covered(350.0, 200.0));
        let mut cfg = Config::defaults(ModeKind::Spring);
        assert!(!cfg.mask_windows());
        cfg.pass_behind_windows = true;
        assert!(cfg.mask_windows());
        cfg.placement = "behind".into();
        assert!(!cfg.mask_windows(), "already under the windows");
    }
}

#[cfg(test)]
mod critter_size_tests {
    use crate::sprites::painter::Painter;
    use crate::sprites::{
        CRITTER_SCALE, beach as bs, countryfolk as cf, night as nt, reef as rs, spring as sp,
    };

    /// Box (w, h) round the visibly painted pixels of a finished sprite.
    fn painted(mut p: Painter) -> (f32, f32, u32, u32) {
        p.finish();
        let (w, h) = (p.pm.width(), p.pm.height());
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (i, px) in p.pm.data().chunks(4).enumerate() {
            if px[3] > 40 {
                let (x, y) = (i as u32 % w, i as u32 / w);
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        ((x1 + 1 - x0) as f32, (y1 + 1 - y0) as f32, w, h)
    }

    /// (name, hit box, a typical pose, design size before scaling)
    type Case = (&'static str, [f32; 4], Painter, (f32, f32));

    #[test]
    fn hit_boxes_grow_with_their_sprites() {
        let cases: Vec<Case> = vec![
            (
                "butterfly",
                super::springfolk::BFLY_EXT,
                sp::butterfly(0, 0, 1.0),
                (28.0, 24.0),
            ),
            (
                "bee",
                super::springfolk::BEE_EXT,
                sp::bee(0, false, 1.0),
                (26.0, 22.0),
            ),
            (
                "mama duck",
                super::springfolk::MAMA_EXT,
                sp::duck(true, "walk1", 1.0),
                (40.0, 34.0),
            ),
            (
                "duckling",
                super::springfolk::BABY_EXT,
                sp::duck(false, "walk1", 1.0),
                (22.0, 20.0),
            ),
            (
                "fox",
                super::nightfolk::FOX_EXT,
                nt::fox("walk1", 1.0),
                (nt::FOX_W, nt::FOX_H),
            ),
            (
                "raccoon",
                super::nightfolk::COON_EXT,
                nt::raccoon("walk1", 1.0),
                (nt::COON_W, nt::COON_H),
            ),
            (
                "cricket",
                super::nightfolk::CRICKET_EXT,
                nt::cricket("sit", 1.0),
                (nt::CRICKET_W, nt::CRICKET_H),
            ),
            (
                "moth",
                super::nightfolk::MOTH_EXT,
                nt::moth(0, 1.0),
                (30.0, 30.0),
            ),
            (
                "bat",
                super::nightfolk::BAT_FLY_EXT,
                nt::bat("fly1"),
                (nt::BAT_FLY_W, nt::BAT_FLY_H),
            ),
            (
                "hanging bat",
                super::nightfolk::BAT_HANG_EXT,
                nt::bat("hang"),
                (nt::BAT_HANG_W, nt::BAT_HANG_H),
            ),
            (
                "owl",
                super::nightfolk::OWL_EXT,
                nt::owl("perch", 0),
                (nt::OWL_W, nt::OWL_H),
            ),
            (
                "crab",
                super::beachfolk::CRAB_EXT,
                bs::crab("walk1", 0),
                (bs::CRAB_W, bs::CRAB_H),
            ),
            (
                "hermit",
                super::beachfolk::HERMIT_EXT,
                bs::hermit("walk1", 1.0),
                (bs::HERMIT_W, bs::HERMIT_H),
            ),
            (
                "gull",
                super::beachfolk::GULL_EXT,
                bs::gull("perch", 0),
                (bs::GULL_W, bs::GULL_H),
            ),
            (
                "hatchling",
                super::beachfolk::HATCH_EXT,
                bs::hatchling("walk1", 1.0),
                (bs::HATCH_W, bs::HATCH_H),
            ),
            (
                "otter",
                super::beachfolk::OTTER_EXT,
                bs::otter("float"),
                (bs::OTTER_W, bs::OTTER_H),
            ),
            (
                "seal",
                super::beachfolk::SEAL_EXT,
                bs::seal("rest", 1.0),
                (bs::SEAL_W, bs::SEAL_H),
            ),
            (
                "whale",
                super::reeffolk::WHALE_EXT,
                rs::whale("swim1"),
                (rs::WHALE_W, rs::WHALE_H),
            ),
            (
                "turtle",
                super::reeffolk::TURTLE_EXT,
                rs::turtle("swim1"),
                (rs::TURTLE_W, rs::TURTLE_H),
            ),
            (
                "jellyfish",
                super::reeffolk::JELLY_EXT,
                rs::jelly("a", 0),
                (rs::JELLY_W, rs::JELLY_H),
            ),
            (
                "octopus",
                super::reeffolk::OCTO_EXT,
                rs::octopus("perch", 0, 0),
                (rs::OCTO_W, rs::OCTO_H),
            ),
            (
                "calf",
                super::countryfolk::CALF_EXT,
                cf::calf("walk1", 1.0),
                (cf::CALF_W, cf::CALF_H),
            ),
            (
                "lamb",
                super::countryfolk::LAMB_EXT,
                cf::lamb("stand", 0, 1.0),
                (cf::LAMB_W, cf::LAMB_H),
            ),
            (
                "hen",
                super::countryfolk::HEN_EXT,
                cf::hen("stand", 1.0),
                (cf::HEN_W, cf::HEN_H),
            ),
            (
                "chick",
                super::countryfolk::CHICK_EXT,
                cf::chick("walk1", 1.0),
                (cf::CHICK_W, cf::CHICK_H),
            ),
            (
                "piglet",
                super::countryfolk::PIG_EXT,
                cf::piglet("walk1", false, 1.0),
                (cf::PIG_W, cf::PIG_H),
            ),
            (
                "field mouse",
                super::countryfolk::MOUSE_EXT,
                cf::mouse("sit", 1.0),
                (cf::MOUSE_W, cf::MOUSE_H),
            ),
            (
                "ladybug",
                super::countryfolk::LADY_EXT,
                cf::ladybug("walk1"),
                (cf::LADY_W, cf::LADY_H),
            ),
            (
                "dragonfly",
                super::countryfolk::FLY_EXT,
                cf::dragonfly(0, 1, 1.0),
                (cf::FLY_W, cf::FLY_H),
            ),
            (
                "swallow",
                super::countryfolk::SWALLOW_EXT,
                cf::swallow("perch", 1),
                (cf::SWALLOW_W, cf::SWALLOW_H),
            ),
        ];
        for (name, ext, painter, design) in cases {
            let (pw, ph, cw, ch) = painted(painter);
            // the canvas is the design, scaled up (supersampling undone)
            assert_eq!(
                cw,
                (design.0 * CRITTER_SCALE) as u32,
                "{name}: canvas width"
            );
            assert_eq!(
                ch,
                (design.1 * CRITTER_SCALE) as u32,
                "{name}: canvas height"
            );
            // and the hit box still covers most of what's painted, as it did
            // before the redraw (an unscaled box would fall well short)
            let (kw, kh) = (ext[2] / pw, ext[3] / ph);
            assert!(
                kw > 0.72 && kw < 1.7,
                "{name}: hit box {} wide for {pw} px of art",
                ext[2]
            );
            assert!(
                kh > 0.72 && kh < 1.7,
                "{name}: hit box {} tall for {ph} px of art",
                ext[3]
            );
        }
    }

    #[test]
    fn supersampled_sprites_keep_their_size() {
        let mut p = Painter::hires(31, 17);
        assert_eq!((p.pm.width(), p.pm.height()), (62, 34));
        p.circle(15.0, 8.0, 6.3);
        p.fill((1.0, 0.5, 0.2, 1.0));
        p.finish();
        assert_eq!((p.pm.width(), p.pm.height()), (31, 17));
        // the disc kept its place and size, with soft edges
        let px = |x: u32, y: u32| p.pm.pixel(x, y).unwrap().alpha();
        assert_eq!(px(15, 8), 255);
        assert_eq!(px(2, 2), 0);
        let edge = px(21, 8);
        assert!(edge > 0 && edge < 255, "edge pixel is blended: {edge}");
        // finishing twice is harmless
        p.finish();
        assert_eq!((p.pm.width(), p.pm.height()), (31, 17));
    }

    #[test]
    fn only_the_winter_plow_is_festive() {
        use crate::config::ModeKind;
        use crate::sprites::dozer::Look;
        for mode in ModeKind::ALL {
            let want = match mode {
                ModeKind::Snow => Look::Winter,
                ModeKind::Country => Look::Tractor,
                _ => Look::Plain,
            };
            assert_eq!(super::dozer::look(mode), want, "{mode:?}");
        }
        let mut plain = Look::Plain.paint(0);
        let mut fancy = Look::Winter.paint(0);
        let mut tractor = Look::Tractor.paint(0);
        tractor.finish();
        plain.finish();
        fancy.finish();
        assert_eq!(plain.pm.width(), fancy.pm.width());
        assert_eq!(plain.pm.height(), fancy.pm.height());
        assert_ne!(
            plain.pm.data(),
            fancy.pm.data(),
            "the winter plow is dressed up"
        );
        // the tractor is the same size, so it clears piles the same way
        assert_eq!(plain.pm.width(), tractor.pm.width());
        assert_eq!(plain.pm.height(), tractor.pm.height());
        assert_ne!(plain.pm.data(), tractor.pm.data());
        // it's red: the hood is much redder than it is green or blue
        let hood = plain.pm.pixel(30, 41).unwrap();
        assert!(
            hood.red() > hood.green() * 2 && hood.red() > hood.blue() * 2,
            "{hood:?}"
        );
    }
}
