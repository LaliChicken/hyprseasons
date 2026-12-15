//! Bulldozers that clear the piles: little ones trundle along every window top,
//! then a big one crosses the bottom of the screen. They push the pile itself,
//! so the heap in front of the blade is real snow, leaves, petals or water, and
//! they work the same in every season.

use super::core::{BIN, Pile, World};
use crate::render::frame::{Frame, Inst};
use crate::sprites::{
    self, Sprites,
    dozer::{self as sp, Look},
};

const GROUND_SPEED: f32 = 220.0;
const WIN_SPEED: f32 = 140.0;
const WIN_SCALE: f32 = 0.6;
/// The big dozer sets off this long after the little ones finish (so what they
/// tipped over the edge has landed), and never later than GROUND_MAX_WAIT.
const GROUND_DELAY: f64 = 3.0;
const GROUND_MAX_WAIT: f64 = 25.0;
/// Bins in front of the blade that the heap is spread over.
const HEAP_BINS: isize = 7;
const PARK_FADE: f64 = 0.8;
const BEEP_LEN: f64 = 1.4;

#[derive(Clone, Debug)]
pub struct Dozer {
    /// The window it works on (None = the ground).
    pub on: Option<String>,
    /// Blade front, in the pile's local x.
    pub x: f32,
    pub dir: f32,
    pub speed: f32,
    pub scale: f32,
    pub start: f64,
    /// Ground dozer only: waiting for the window dozers, at the latest until then.
    wait_until: Option<f64>,
    /// When it reached the end of its window (then it fades away).
    pub parked: Option<f64>,
    pub done: bool,
    next_puff: f64,
    puffs: Vec<(f32, f32, f64)>,
}

impl Dozer {
    fn new(on: Option<String>, x: f32, dir: f32, speed: f32, scale: f32, start: f64) -> Dozer {
        Dozer {
            on,
            x,
            dir,
            speed,
            scale,
            start,
            wait_until: None,
            parked: None,
            done: false,
            next_puff: start,
            puffs: vec![],
        }
    }

    /// From the back of the treads to the blade.
    fn len(&self) -> f32 {
        (sp::BLADE_X - 4.0) * self.scale
    }
}

/// Send the bulldozers out on this monitor. Returns how many set off.
pub fn start(w: &mut World, now: f64) -> usize {
    let mut n = 0;
    for win in w.wins.clone() {
        let busy = w.dozers.iter().any(|d| d.on.as_deref() == Some(&win.addr));
        let has_pile = w.piles.get(&win.addr).is_some_and(|p| p.max() >= 1.0);
        if win.width < 120.0 || busy || !has_pile {
            continue;
        }
        let dir = w.rng.sign();
        let len = (sp::BLADE_X - 4.0) * WIN_SCALE;
        let x = if dir > 0.0 { len } else { win.width - len };
        w.dozers.push(Dozer::new(
            Some(win.addr.clone()),
            x,
            dir,
            WIN_SPEED,
            WIN_SCALE,
            now,
        ));
        n += 1;
    }
    if !w.dozers.iter().any(|d| d.on.is_none()) {
        let dir = w.rng.sign();
        let x = if dir > 0.0 { 0.0 } else { w.w };
        let mut d = Dozer::new(None, x, dir, GROUND_SPEED, 1.0, now);
        if n > 0 {
            d.start = f64::INFINITY;
            d.wait_until = Some(now + GROUND_MAX_WAIT);
        }
        w.dozers.push(d);
        n += 1;
    }
    n
}

/// Scoop everything under the dozer into a heap just ahead of the blade.
/// Returns (amount pushed past the end of the pile, overflow above the heap cap).
fn push(pile: &mut Pile, d: &Dozer) -> (f32, f32) {
    let n = pile.h.len() as isize;
    let blade = (d.x / BIN).floor() as isize;
    let body = (d.len() / BIN).ceil() as isize;
    let step = if d.dir > 0.0 { 1 } else { -1 };
    let (lo, hi) = if d.dir > 0.0 {
        (blade - body, blade)
    } else {
        (blade, blade + body)
    };
    let mut carried = 0.0;
    for i in lo.max(0)..=hi.min(n - 1) {
        carried += pile.h[i as usize];
        pile.h[i as usize] = 0.0;
    }
    let (x0, x1) = (lo as f32 * BIN, (hi + 1) as f32 * BIN);
    pile.marks.retain(|m| m.lx < x0 || m.lx > x1);
    // tallest right at the blade, tapering away from it
    let total_w: f32 = (1..=HEAP_BINS).map(|k| (HEAP_BINS + 1 - k) as f32).sum();
    let cap = pile.cap * 2.2;
    let (mut off_edge, mut overflow) = (0.0, 0.0);
    for k in 1..=HEAP_BINS {
        let amt = carried * (HEAP_BINS + 1 - k) as f32 / total_w;
        let i = blade + step * k;
        if i < 0 || i >= n {
            off_edge += amt;
            continue;
        }
        let h = &mut pile.h[i as usize];
        *h += amt;
        if *h > cap {
            overflow += *h - cap;
            *h = cap;
        }
    }
    (off_edge, overflow)
}

/// Drive every dozer. Returns material pushed off the end of a window, as
/// `(x, y, amount)` spots for the mode to drop as its own snow / leaves / petals.
pub fn step(w: &mut World, now: f64, dt: f32) -> Vec<(f32, f32, f32)> {
    if w.dozers.is_empty() {
        return vec![];
    }
    let mut spilled = vec![];
    let mut dozers = std::mem::take(&mut w.dozers);
    let windows_busy = dozers
        .iter()
        .any(|d| d.on.is_some() && d.parked.is_none() && !d.done);
    for d in &mut dozers {
        if let Some(until) = d.wait_until
            && (!windows_busy || now >= until)
        {
            d.wait_until = None;
            d.start = now + if windows_busy { 0.0 } else { GROUND_DELAY };
            d.next_puff = d.start;
        }
        d.puffs.retain(|p| now - p.2 < 1.2);
        if now < d.start || d.done {
            continue;
        }
        let (left, base, width) = match &d.on {
            None => (0.0, w.h, w.w),
            Some(a) => match w.win(a) {
                Some(win) => (win.left, win.base, win.width),
                None => {
                    // on another workspace: wait; closed: gone
                    d.done = !w.alive.contains(a);
                    continue;
                }
            },
        };
        if let Some(t) = d.parked {
            if now - t > PARK_FADE {
                d.done = true;
                w.sparkle(
                    left + d.x - d.dir * d.len() * 0.5,
                    base - 14.0 * d.scale,
                    6.0,
                    6,
                );
            }
            continue;
        }
        d.x += d.dir * d.speed * dt;
        let len = d.len();
        // a window dozer stops at the edge, having shoved the heap over it
        let at_end =
            d.on.is_some() && ((d.dir > 0.0 && d.x >= width) || (d.dir < 0.0 && d.x <= 0.0));
        if at_end {
            d.x = d.x.clamp(0.0, width);
        }
        let pile = match &d.on {
            None => &mut w.ground,
            Some(a) => match w.piles.get_mut(a) {
                Some(p) => p,
                None => {
                    d.done = true;
                    continue;
                }
            },
        };
        let (mut off_edge, overflow) = push(pile, d);
        if at_end {
            // whatever is left ahead goes over the edge too
            off_edge += pile.h.iter().sum::<f32>();
            pile.h.iter_mut().for_each(|v| *v = 0.0);
            d.parked = Some(now);
        }
        // a window heap tumbles over the edge; the ground heap just goes off-screen
        if d.on.is_some() && off_edge > 0.5 {
            let ex = if d.dir > 0.0 { left + width } else { left };
            for k in 0..3 {
                spilled.push((ex - d.dir * (k as f32) * BIN, base, off_edge / 3.0));
            }
        }
        let bx = left + d.x;
        if overflow > 0.5 {
            for _ in 0..((overflow / 4.0) as usize + 1).min(3) {
                let (vx, vy) = (d.dir * w.rng.range(30.0, 90.0), -w.rng.range(60.0, 140.0));
                let size = w.rng.range(1.6, 2.8);
                w.add_debris(bx + d.dir * 4.0, base - 30.0 * d.scale, vx, vy, size, 0.5);
            }
        }
        if now >= d.next_puff {
            d.next_puff = now + 0.3;
            let top = base - sp::DOZER_H * d.scale;
            let sx = if d.dir > 0.0 {
                bx - (sp::BLADE_X - 49.0) * d.scale
            } else {
                bx + (sp::BLADE_X - 49.0) * d.scale
            };
            d.puffs.push((sx, top + 12.0 * d.scale, now));
        }
        if d.on.is_none()
            && ((d.dir > 0.0 && d.x - len > w.w + 10.0) || (d.dir < 0.0 && d.x + len < -10.0))
        {
            d.done = true;
        }
    }
    dozers.retain(|d| !d.done);
    w.dozers = dozers;
    spilled
}

/// The plow wears its winter finery (roof snow, fairy lights, a wreath) only
/// in the snow season; in the countryside a little tractor comes instead.
pub fn look(mode: crate::config::ModeKind) -> Look {
    use crate::config::ModeKind;
    match mode {
        ModeKind::Snow => Look::Winter,
        ModeKind::Country => Look::Tractor,
        _ => Look::Plain,
    }
}

pub fn emit(w: &World, sp_: &mut Sprites, f: &mut Frame, now: f64, look: Look) {
    for d in &w.dozers {
        let (left, base) = match &d.on {
            None => (0.0, w.h),
            Some(a) => match w.win(a) {
                Some(win) => (win.left, win.base),
                None => continue,
            },
        };
        let puff = sp_.get("dozer-puff", sp::puff);
        for &(x, y, born) in &d.puffs {
            let age = (now - born) as f32;
            let s = (7.0 + age * 16.0) * d.scale;
            f.front.push(
                Inst::centered(&puff, x - d.dir * age * 10.0, y - age * 22.0, s, s)
                    .alpha(0.8 * (1.0 - age / 1.2)),
            );
        }
        if now < d.start {
            continue;
        }
        let moving = d.parked.is_none();
        let frame = if moving {
            ((now * 10.0) as usize) % 2
        } else {
            0
        };
        let reg = sp_.get(&format!("dozer:{frame}:{look:?}"), || look.paint(frame));
        let (dw, dh) = (reg.w * d.scale, reg.h * d.scale);
        let bx = left + d.x;
        let bob = if moving {
            (now as f32 * 16.0).sin() * 0.6 * d.scale
        } else {
            0.0
        };
        let alpha = d
            .parked
            .map_or(1.0, |t| 1.0 - ((now - t) / PARK_FADE) as f32);
        let x = if d.dir > 0.0 {
            bx - sp::BLADE_X * d.scale
        } else {
            bx - (sp::DOZER_W - sp::BLADE_X) * d.scale
        };
        let mut inst = Inst::at(&reg, x, base - dh + 1.0 + bob, dw, dh).alpha(alpha);
        if d.dir < 0.0 {
            inst = inst.flipped();
        }
        f.front.push(inst);
        if now - d.start < BEEP_LEN {
            let word = sp_.get("word:beep", || {
                sprites::text::word("beep beep!", 12.0, (1.0, 0.97, 0.9))
            });
            f.front.push(Inst::natural(
                &word,
                x + dw / 2.0 - word.w / 2.0,
                base - dh - word.h - 2.0,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, ModeKind};
    use crate::sim::core::Win;

    fn world() -> World {
        let cfg = Config::defaults(ModeKind::Snow);
        let mut w = World::new("DP", 3440.0, 1440.0, &cfg);
        w.wins.push(Win {
            addr: "w".into(),
            left: 100.0,
            base: 300.0,
            width: 1700.0,
            right: 1800.0,
            bottom: 1400.0,
        });
        let mut p = Pile::new(1700.0, 24.0);
        p.h.iter_mut().for_each(|v| *v = 12.0);
        w.piles.insert("w".into(), p);
        w.alive.insert("w".into());
        w.ground.h.iter_mut().for_each(|v| *v = 15.0);
        w
    }

    /// Like a mode's frame: piles settle, then the dozers drive.
    fn run(w: &mut World, t: &mut f64, secs: f64, spilled: &mut f32) {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 60.0;
            w.ground.settle();
            for p in w.piles.values_mut() {
                p.settle();
            }
            *spilled += step(w, *t, 1.0 / 60.0).iter().map(|s| s.2).sum::<f32>();
        }
    }

    #[test]
    fn dozers_clear_window_tops_then_the_ground() {
        let mut w = world();
        let mut t = 0.0;
        assert_eq!(start(&mut w, t), 2);
        assert_eq!(start(&mut w, t), 0, "no second fleet while one is out");
        let mut spilled = 0.0;
        run(&mut w, &mut t, 10.0, &mut spilled);
        assert!(
            w.ground.max() > 14.0,
            "the big one waits for the little ones"
        );
        run(&mut w, &mut t, 30.0, &mut spilled);
        assert!(w.piles["w"].max() < 0.5, "window top cleared");
        assert!(w.ground.max() < 0.5, "ground cleared: {}", w.ground.max());
        // the heap is capped (the excess puffs away), and what's left goes over the edge
        assert!(
            spilled > 50.0,
            "the window heap went over the edge: {spilled}"
        );
        assert!(w.dozers.is_empty(), "everyone went home");
    }

    #[test]
    fn bulldozing_works_in_every_season() {
        for mode in ModeKind::ALL {
            if matches!(mode, ModeKind::Night | ModeKind::Reef) {
                continue; // nothing piles up there
            }
            let mut cfg = Config::defaults(mode);
            cfg.accumulation_rate = 0.0; // only what's there now
            let cap = cfg.max_pile_window;
            let mut e = crate::sim::Engine::new(cfg, 0.0);
            let mi = e.add_monitor("DP", 0.0, 0.0, 3440.0, 1440.0);
            {
                let w = &mut e.monitors[mi].world;
                w.wins.push(Win {
                    addr: "w".into(),
                    left: 100.0,
                    base: 300.0,
                    width: 1700.0,
                    right: 1800.0,
                    bottom: 1400.0,
                });
                let mut p = Pile::new(1700.0, cap);
                p.h.iter_mut().for_each(|v| *v = cap * 0.6);
                w.piles.insert("w".into(), p);
                w.alive.insert("w".into());
                w.ground.h.iter_mut().for_each(|v| *v = 8.0);
            }
            let mut t = 100.0;
            e.tick(None, 1.0 / 60.0, 0.0, t);
            e.bulldoze(t);
            for _ in 0..(60 * 50) {
                t += 1.0 / 60.0;
                e.tick(None, 1.0 / 60.0, t - 100.0, t);
            }
            let w = &e.monitors[mi].world;
            let mean = |p: &Pile| p.h.iter().sum::<f32>() / p.h.len() as f32;
            assert!(
                mean(&w.piles["w"]) < 0.3,
                "{mode:?}: window {}",
                mean(&w.piles["w"])
            );
            assert!(
                mean(&w.ground) < 0.5,
                "{mode:?}: ground {}",
                mean(&w.ground)
            );
            assert!(w.dozers.is_empty(), "{mode:?}: dozers went home");
        }
    }

    #[test]
    fn the_heap_travels_ahead_of_the_blade() {
        let mut w = world();
        w.wins.clear();
        w.piles.clear();
        let mut t = 0.0;
        start(&mut w, t);
        let dir = w.dozers[0].dir;
        let peak = |w: &World| {
            w.ground
                .h
                .iter()
                .enumerate()
                .fold((0, 0.0f32), |a, (i, v)| if *v > a.1 { (i, *v) } else { a })
        };
        let mut s = 0.0;
        run(&mut w, &mut t, 4.0, &mut s);
        let (p1, h1) = peak(&w);
        let blade1 = w.dozers[0].x;
        run(&mut w, &mut t, 2.0, &mut s);
        let (p2, h2) = peak(&w);
        assert!(h1 > 15.0 && h2 > 15.0, "a heap builds up: {h1} {h2}");
        let moved = (p2 as f32 - p1 as f32) * BIN * dir;
        assert!(
            (moved - GROUND_SPEED * 2.0).abs() < 30.0,
            "heap moved {moved}"
        );
        assert!(
            (p1 as f32 * BIN - blade1).abs() < 30.0,
            "heap sits at the blade"
        );
    }
}
