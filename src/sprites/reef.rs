//! Coral kingdom: the sea bed, corals and sea grass, sun rays, bubbles, the
//! coral castle, a clam, a treasure chest and an anemone, and the reef folk
//! (whale, jellyfish, reef fish, clownfish, octopus, seahorses, sea turtle and
//! manta ray). Everything that swims faces right; flip it when it's drawn.

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, bbox, darker, linear, lumpy};
use std::f32::consts::{PI, TAU};

type Rgb = (f32, f32, f32);

/// The sea bed tile: its bottom sits on the screen's bottom edge.
pub const BED_W: f32 = 256.0;
pub const BED_H: f32 = 34.0;
pub const CORAL_W: f32 = 64.0;
pub const CORAL_H: f32 = 50.0;
pub const CORAL_KINDS: usize = 4;
pub const MINI_W: f32 = 32.0;
pub const MINI_H: f32 = 26.0;
pub const MINI_KINDS: usize = 4;
pub const GRASS_H: f32 = 36.0;
pub const RAY_W: f32 = 64.0;
pub const RAY_H: f32 = 256.0;
pub const PALACE_W: f32 = 92.0;
pub const PALACE_H: f32 = 84.0;
pub const CLAM_W: f32 = 46.0;
pub const CLAM_H: f32 = 40.0;
pub const CHEST_W: f32 = 42.0;
pub const CHEST_H: f32 = 36.0;
pub const ANEMONE_W: f32 = 56.0;
pub const ANEMONE_H: f32 = 36.0;
/// Reef critters are drawn this much bigger than their designs.
pub const S_REEF: f32 = CRITTER_SCALE;
pub const WHALE_W: f32 = 168.0;
pub const WHALE_H: f32 = 98.0;
pub const FISH_W: f32 = 26.0;
pub const FISH_H: f32 = 20.0;
pub const FISH_SCHEMES: usize = 3;
pub const CLOWN_W: f32 = 28.0;
pub const CLOWN_H: f32 = 20.0;
pub const JELLY_W: f32 = 46.0;
pub const JELLY_H: f32 = 60.0;
pub const JELLY_SCHEMES: usize = 3;
pub const OCTO_W: f32 = 50.0;
pub const OCTO_H: f32 = 42.0;
pub const OCTO_SCHEMES: usize = 4;
pub const HORSE_W: f32 = 26.0;
pub const HORSE_H: f32 = 42.0;
pub const HORSE_SCHEMES: usize = 3;
pub const TURTLE_W: f32 = 74.0;
pub const TURTLE_H: f32 = 50.0;
pub const MANTA_W: f32 = 132.0;
pub const MANTA_H: f32 = 72.0;

/// The castle's windows, from the middle of its base (they're lit separately).
pub const PALACE_WINDOWS: [(f32, f32); 5] = [
    (-29.0, -29.0),
    (0.0, -45.0),
    (29.0, -29.0),
    (-12.0, -25.0),
    (12.0, -25.0),
];

const DARK: Rgba = (0.2, 0.16, 0.26, 1.0);

fn shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let bb = bbox(pts);
    p.shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        line.map(|w| (darker(base, 0.55), w)),
        bb,
    );
}

/// Like `shape`, with the soft critter shading.
fn soft_shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let bb = bbox(pts);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        line.map(|w| (darker(base, 0.55), w * 0.6)),
        bb,
    );
}

fn rgba(c: Rgb, a: f32) -> Rgba {
    (c.0, c.1, c.2, a)
}

fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    (
        a.0 + (b.0 - a.0) * k,
        a.1 + (b.1 - a.1) * k,
        a.2 + (b.2 - a.2) * k,
    )
}

/// A cooler, deeper version of a colour for its shaded side.
fn shade(c: Rgb) -> Rgba {
    let s = mix(c, (0.3, 0.22, 0.6), 0.42);
    (s.0, s.1, s.2, 0.85)
}

fn hash(i: u32, salt: u32) -> f32 {
    let mut v = i.wrapping_add(salt.wrapping_mul(0x9e37_79b9));
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    (v >> 8) as f32 / (1u32 << 24) as f32
}

// ───────────────────────────── water ─────────────────────────────

/// A round bubble with a bright rim and a catch-light.
pub fn bubble(c: Rgb) -> Painter {
    let mut p = Painter::new(32, 32);
    p.circle(16.0, 16.0, 13.5);
    p.fill_shader(linear(
        6.0,
        4.0,
        26.0,
        29.0,
        &[
            (0.0, rgba(c, 0.34)),
            (0.5, rgba(c, 0.1)),
            (1.0, (0.72, 0.8, 1.0, 0.3)),
        ],
    ));
    p.circle(16.0, 16.0, 13.6);
    p.stroke((0.36, 0.68, 0.9, 0.55), 2.4, true);
    p.circle(16.0, 16.0, 13.4);
    p.stroke(rgba(mix(c, (1.0, 1.0, 1.0), 0.5), 0.95), 1.3, true);
    p.save();
    p.translate(11.0, 10.5);
    p.rotate(-0.7);
    p.ellipse(0.0, 0.0, 3.8, 2.1);
    p.restore();
    p.fill((1.0, 1.0, 1.0, 0.95));
    p.circle(21.5, 22.0, 1.4);
    p.fill((1.0, 1.0, 1.0, 0.8));
    p
}

/// What's left of a popped bubble: a ring of little dashes.
pub fn pop(c: Rgb) -> Painter {
    let mut p = Painter::new(32, 32);
    for k in 0..8 {
        let (s, co) = (k as f32 / 8.0 * TAU + 0.2).sin_cos();
        p.spline(&[
            (16.0 + co * 8.5, 16.0 + s * 8.5),
            (16.0 + co * 13.0, 16.0 + s * 13.0),
        ]);
    }
    p.stroke(rgba(c, 0.95), 1.8, true);
    p
}

/// A shaft of light: soft on both sides, fading out towards the bottom.
pub fn ray() -> Painter {
    let (w, h) = (RAY_W, RAY_H);
    let mut p = Painter::new(w as u32, h as u32);
    for i in 0..w as usize {
        let u = (i as f32 + 0.5) / w;
        let side = (u * PI).sin().powf(1.6) * (0.82 + 0.18 * (u * 19.0).sin());
        p.rect(i as f32, 0.0, 1.0, h);
        p.fill_shader(linear(
            0.0,
            0.0,
            0.0,
            h,
            &[
                (0.0, (1.0, 1.0, 0.93, side)),
                (0.45, (0.93, 1.0, 0.98, side * 0.6)),
                (1.0, (0.85, 1.0, 1.0, 0.0)),
            ],
        ));
    }
    p
}

/// A puff of octopus ink (tinted when drawn).
pub fn ink_puff() -> Painter {
    let mut p = Painter::new(40, 40);
    for (x, y, r) in [
        (20.0f32, 20.0f32, 13.0f32),
        (13.0, 17.0, 9.0),
        (27.0, 16.0, 9.0),
        (19.0, 27.0, 9.0),
    ] {
        p.soft(x, y, r * 1.3, r * 1.2, (1.0, 1.0, 1.0, 0.75));
    }
    p
}

// ───────────────────────────── sea bed ─────────────────────────────

/// Height of the bed's lip at `x`, tiling every BED_W.
fn lip(x: f32) -> f32 {
    let u = x / BED_W * TAU;
    17.5 + 1.8 * (u * 2.0 + 0.6).sin() + 1.0 * (u * 5.0).sin() + 0.5 * (u * 11.0).sin()
}

/// Height of the rocks behind it.
fn rocks(x: f32) -> f32 {
    let u = x / BED_W * TAU;
    let v = 0.5 + 0.5 * (u * 3.0 + 1.1).sin();
    14.0 - 9.0 * v * v + 2.2 * (u * 7.0).sin().abs()
}

/// A tileable strip of pale sand in front of blue-violet reef rock.
pub fn bed() -> Painter {
    let (w, h) = (BED_W, BED_H);
    let mut p = Painter::new(w as u32, h as u32);
    let trace = |p: &mut Painter, f: &dyn Fn(f32) -> f32| {
        p.new_sub();
        p.move_to(0.0, h);
        let mut x = 0.0;
        while x <= w {
            p.line_to(x, f(x));
            x += 2.0;
        }
        p.line_to(w, h);
        p.close();
    };
    trace(&mut p, &rocks);
    p.fill_shader(linear(
        0.0,
        4.0,
        0.0,
        26.0,
        &[
            (0.0, (0.43, 0.55, 0.9, 1.0)),
            (1.0, (0.25, 0.29, 0.66, 1.0)),
        ],
    ));
    // a sunlit edge and a few dabs of algae on the rock
    let edge = |f: &dyn Fn(f32) -> f32, d: f32| -> Vec<Pt> {
        (0..=64)
            .map(|k| {
                let x = k as f32 * w / 64.0;
                (x, f(x) + d)
            })
            .collect()
    };
    p.spline(&edge(&rocks, 0.9));
    p.stroke((0.72, 0.85, 1.0, 0.9), 1.4, true);
    for i in 0..26u32 {
        let x = 4.0 + hash(i, 11) * (w - 8.0);
        let y = rocks(x) + 3.0 + hash(i, 12) * 7.0;
        let c = [(0.9, 0.5, 0.75), (0.55, 0.85, 0.85), (0.68, 0.6, 0.98)][i as usize % 3];
        p.ellipse(x, y, 1.2 + hash(i, 13) * 1.8, 0.8 + hash(i, 14));
        p.fill(rgba(c, 0.7));
    }
    trace(&mut p, &lip);
    p.fill_shader(linear(
        0.0,
        15.0,
        0.0,
        h,
        &[
            (0.0, (0.99, 0.94, 0.85, 1.0)),
            (0.6, (0.93, 0.83, 0.78, 1.0)),
            (1.0, (0.74, 0.69, 0.86, 1.0)),
        ],
    ));
    p.spline(&edge(&lip, 0.8));
    p.stroke((1.0, 1.0, 0.97, 0.95), 1.3, true);
    for i in 0..150u32 {
        let x = hash(i, 1) * w;
        let y = lip(x) + 2.5 + hash(i, 2) * (h - lip(x) - 3.0);
        p.circle(x, y, 0.4 + hash(i, 4) * 0.5);
        p.fill(if hash(i, 3) < 0.6 {
            (0.6, 0.48, 0.6, 0.5)
        } else {
            (1.0, 1.0, 0.96, 0.8)
        });
    }
    // pebbles, shells and a starfish
    for i in 0..9u32 {
        let x = 12.0 + hash(i, 7) * (w - 24.0);
        let y = 23.0 + hash(i, 8) * 7.0;
        match i % 3 {
            0 => {
                p.new_sub();
                p.move_to(x, y + 1.6);
                p.arc(x, y + 1.6, 2.8, PI, TAU);
                p.close();
                p.fill((1.0, 0.7, 0.75, 1.0));
                for k in -1..=1 {
                    p.spline(&[(x, y + 1.6), (x + k as f32 * 1.7, y - 0.8)]);
                }
                p.stroke((0.82, 0.42, 0.55, 0.9), 0.5, true);
            }
            1 => {
                let r = 1.4 + hash(i, 9) * 1.2;
                p.ellipse(x, y, r * 1.4, r);
                p.fill((0.55, 0.6, 0.86, 1.0));
                p.circle(x - r * 0.4, y - r * 0.35, r * 0.35);
                p.fill((1.0, 1.0, 1.0, 0.6));
            }
            _ => {
                star(&mut p, x, y, 3.6, (1.0, 0.58, 0.42));
            }
        }
    }
    p
}

/// A chubby five-armed sea star.
fn star(p: &mut Painter, cx: f32, cy: f32, r: f32, c: Rgb) {
    let pts: Vec<Pt> = (0..10)
        .map(|i| {
            let a = i as f32 / 10.0 * TAU - PI / 2.0;
            let k = if i % 2 == 0 { r } else { r * 0.52 };
            (cx + a.cos() * k, cy + a.sin() * k)
        })
        .collect();
    shape(p, &pts, rgba(c, 1.0), shade(c), None);
}

/// A branch that forks on its way up; returns nothing, just paints.
#[allow(clippy::too_many_arguments)]
fn branch(
    p: &mut Painter,
    x: f32,
    y: f32,
    a: f32,
    len: f32,
    w: f32,
    depth: u32,
    c: Rgb,
    seed: u32,
) {
    let (s, co) = a.sin_cos();
    let (ex, ey) = (x + s * len, y - co * len);
    let bend = (hash(seed, 5) - 0.5) * len * 0.35;
    let mid = ((x + ex) / 2.0 + bend * co, (y + ey) / 2.0 + bend * s);
    p.taper(&[(x, y), mid, (ex, ey)], w, w * 0.78, rgba(c, 1.0));
    if depth == 0 {
        // a pale, round tip
        p.circle(ex, ey, w * 0.5);
        p.fill(rgba(mix(c, (1.0, 1.0, 0.95), 0.6), 1.0));
        return;
    }
    let forks = if depth > 1 && hash(seed, 6) > 0.45 {
        3
    } else {
        2
    };
    for k in 0..forks {
        let spread = (k as f32 - (forks - 1) as f32 / 2.0) * 0.72;
        let na = a * 0.7 + spread + (hash(seed, 20 + k) - 0.5) * 0.3;
        branch(
            p,
            ex,
            ey,
            na,
            len * (0.66 + hash(seed, 30 + k) * 0.14),
            w * 0.8,
            depth - 1,
            c,
            seed.wrapping_mul(3).wrapping_add(k + 1),
        );
    }
}

/// A big reef coral: 0 staghorn, 1 sea fan, 2 brain coral, 3 tube sponges.
pub fn coral(kind: usize, c: Rgb, seed: u32) -> Painter {
    let (w, h) = (CORAL_W, CORAL_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 1.0);
    match kind {
        0 => {
            for (k, a) in [-0.5f32, 0.05, 0.55].iter().enumerate() {
                branch(
                    &mut p,
                    cx + a * 8.0,
                    base,
                    *a,
                    15.0,
                    6.0,
                    2,
                    c,
                    seed + k as u32 * 17,
                );
            }
        }
        1 => {
            // a lacy fan on a short stalk
            p.taper(&[(cx, base), (cx, base - 14.0)], 5.0, 3.5, rgba(c, 1.0));
            let pale = mix(c, (1.0, 1.0, 1.0), 0.35);
            let fan: Vec<Pt> = (0..=12)
                .map(|k| {
                    let a = -1.25 + 2.5 * k as f32 / 12.0;
                    let r = 33.0 + 2.5 * (k as f32 * 2.1 + seed as f32).sin();
                    (cx + a.sin() * r * 0.72, base - 11.0 - a.cos() * r)
                })
                .chain([(cx + 4.0, base - 10.0), (cx - 4.0, base - 10.0)])
                .collect();
            shape(&mut p, &fan, rgba(pale, 0.82), shade(c), None);
            for k in 0..=8 {
                let a = -1.15 + 2.3 * k as f32 / 8.0;
                p.spline(&[
                    (cx, base - 10.0),
                    (cx + a.sin() * 12.0, base - 12.0 - a.cos() * 15.0),
                    (cx + a.sin() * 23.0, base - 11.0 - a.cos() * 31.0),
                ]);
            }
            p.stroke(rgba(c, 1.0), 1.5, true);
            for r in [13.0f32, 20.0, 27.0] {
                let pts: Vec<Pt> = (0..=8)
                    .map(|k| {
                        let a = -1.15 + 2.3 * k as f32 / 8.0;
                        (cx + a.sin() * r * 0.74, base - 11.0 - a.cos() * r)
                    })
                    .collect();
                p.spline(&pts);
            }
            p.stroke(rgba(c, 0.8), 1.0, true);
        }
        2 => {
            let dome: Vec<Pt> = lumpy(cx, base, 21.0, 24.0, 22, 0.03, seed as u64)
                .into_iter()
                .map(|(x, y)| (x, y.min(base)))
                .collect();
            shape(&mut p, &dome, rgba(c, 1.0), shade(c), Some(0.8));
            for k in 0..4 {
                let r = 5.0 + k as f32 * 4.6;
                let pts: Vec<Pt> = (0..=14)
                    .map(|i| {
                        let a = PI + PI * i as f32 / 14.0;
                        let rr = r + 1.5 * (i as f32 * 1.7 + k as f32 * 2.0).sin();
                        (cx + a.cos() * rr, base - 2.0 + a.sin() * rr * 1.12)
                    })
                    .collect();
                p.spline(&pts);
            }
            p.stroke(rgba(mix(c, (1.0, 1.0, 0.95), 0.5), 0.9), 1.5, true);
        }
        _ => {
            for (dx, th, tw) in [
                (-13.0f32, 20.0f32, 10.0f32),
                (12.0, 25.0, 10.5),
                (0.0, 35.0, 12.5),
            ] {
                let th = th + hash(seed, dx.to_bits()) * 6.0;
                let x = cx + dx;
                let tube: Vec<Pt> = vec![
                    (x - tw * 0.36, base),
                    (x - tw * 0.4, base - th * 0.5),
                    (x - tw * 0.5, base - th),
                    (x + tw * 0.5, base - th),
                    (x + tw * 0.4, base - th * 0.5),
                    (x + tw * 0.36, base),
                ];
                shape(&mut p, &tube, rgba(c, 1.0), shade(c), Some(0.7));
                p.ellipse(x, base - th, tw * 0.52, tw * 0.28);
                p.fill(rgba(mix(c, (1.0, 1.0, 1.0), 0.5), 1.0));
                p.ellipse(x, base - th + 0.4, tw * 0.33, tw * 0.16);
                p.fill(rgba(mix(c, (0.2, 0.1, 0.35), 0.65), 1.0));
            }
        }
    }
    p.ink(INK);
    p
}

/// Little growths for window tops: 0 branching, 1 tubes, 2 button polyps,
/// 3 a sea star. `stage` 0 is a nub, 2 is full grown.
pub fn mini(kind: usize, stage: usize, c: Rgb) -> Painter {
    let (w, h) = (MINI_W, MINI_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 0.5);
    p.translate(cx, base);
    let k = [0.5, 0.76, 1.0][stage.min(2)];
    p.scale(k, k);
    match kind {
        0 => {
            let d = if stage == 0 { 0 } else { 1 };
            // thicker when small, so the line art doesn't swallow it
            let wd = [7.0, 6.2, 5.4][stage.min(2)];
            for (i, a) in [-0.6f32, 0.0, 0.6].iter().enumerate() {
                let seed = 5 + i as u32 * 7;
                branch(&mut p, a * 6.0, 0.0, *a, 10.0, wd, d, c, seed);
            }
        }
        1 => {
            for (x, th) in [(-7.2f32, 9.0f32), (7.0, 12.0), (0.0, 19.0)] {
                let tube: Vec<Pt> = vec![
                    (x - 2.2, 0.0),
                    (x - 3.2, -th),
                    (x + 3.2, -th),
                    (x + 2.2, 0.0),
                ];
                shape(&mut p, &tube, rgba(c, 1.0), shade(c), Some(0.5));
                p.ellipse(x, -th, 3.2, 1.6);
                p.fill(rgba(mix(c, (1.0, 1.0, 1.0), 0.55), 1.0));
                p.ellipse(x, -th + 0.2, 1.8, 0.8);
                p.fill(rgba(mix(c, (0.2, 0.1, 0.35), 0.6), 1.0));
            }
        }
        2 => {
            for (x, y, r) in [
                (-5.5f32, -4.0f32, 4.4f32),
                (5.5, -4.2, 4.6),
                (0.0, -8.0, 5.6),
            ] {
                let head = lumpy(x, y, r, r * 0.86, 12, 0.05, 3);
                shape(&mut p, &head, rgba(c, 1.0), shade(c), None);
                for q in 0..6 {
                    let (s, co) = (q as f32 / 6.0 * TAU).sin_cos();
                    p.circle(x + co * r * 0.52, y + s * r * 0.45, r * 0.17);
                }
                p.fill(rgba(mix(c, (1.0, 1.0, 0.9), 0.7), 1.0));
            }
        }
        _ => {
            star(&mut p, 0.0, -8.5, 9.5, c);
            for q in 0..5 {
                let a = q as f32 / 5.0 * TAU - PI / 2.0;
                p.circle(a.cos() * 5.2, -8.5 + a.sin() * 5.2, 0.8);
            }
            p.fill(rgba(mix(c, (1.0, 1.0, 0.9), 0.75), 1.0));
            if stage == 2 {
                p.circle(-1.9, -9.4, 0.95);
                p.circle(1.9, -9.4, 0.95);
                p.fill(DARK);
                p.cat_mouth(0.0, -8.0, 1.0, DARK);
            }
        }
    }
    p.ink(INK * (0.35 + 0.5 * k));
    p
}

/// A blade of sea grass, planted at the bottom middle.
pub fn grass(variant: usize) -> Painter {
    let mut p = Painter::new(18, GRASS_H as u32);
    let base = GRASS_H;
    let cols = [(0.24, 0.72, 0.6), (0.35, 0.8, 0.52), (0.2, 0.6, 0.66)];
    for k in 0..3usize {
        let c = cols[(variant + k) % 3];
        let x = 9.0 + (k as f32 - 1.0) * 3.5;
        let hh = [31.0f32, 24.0, 27.0][(k + variant) % 3];
        let lean = (k as f32 - 1.0) * 2.0;
        p.taper(
            &[
                (x, base),
                (x + lean - 1.8, base - hh * 0.35),
                (x + lean + 1.8, base - hh * 0.7),
                (x + lean * 1.4, base - hh),
            ],
            4.0,
            1.0,
            rgba(c, 1.0),
        );
    }
    p.ink(INK * 0.8);
    p
}

// ───────────────────────────── the kingdom ─────────────────────────────

fn turret(p: &mut Painter, x: f32, base: f32, w: f32, h: f32, wall: Rgb, roof: Rgb) {
    let r = w / 2.0;
    let body: Vec<Pt> = vec![
        (x - r * 0.92, base),
        (x - r * 0.84, base - h * 0.5),
        (x - r, base - h),
        (x + r, base - h),
        (x + r * 0.84, base - h * 0.5),
        (x + r * 0.92, base),
    ];
    shape(p, &body, rgba(wall, 1.0), shade(wall), Some(0.8));
    // a swirly shell roof
    let rh = w * 1.15;
    let cone: Vec<Pt> = vec![
        (x - r * 1.3, base - h + 1.0),
        (x - r * 0.75, base - h - rh * 0.5),
        (x, base - h - rh),
        (x + r * 0.75, base - h - rh * 0.5),
        (x + r * 1.3, base - h + 1.0),
        (x, base - h + 2.6),
    ];
    shape(p, &cone, rgba(roof, 1.0), shade(roof), Some(0.8));
    for k in [0.28f32, 0.56] {
        let hw = r * (1.15 - k);
        let y = base - h - rh * k;
        p.spline(&[(x - hw, y + 1.4), (x, y + 1.8), (x + hw, y - 1.4)]);
    }
    p.stroke(rgba(mix(roof, (1.0, 1.0, 1.0), 0.6), 0.95), 1.2, true);
}

/// The coral castle; `wave` is the flags' flutter (0 or 1).
pub fn palace(wave: usize) -> Painter {
    let (w, h) = (PALACE_W, PALACE_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 1.0);
    let pink = (1.0, 0.66, 0.7);
    let cream = (1.0, 0.86, 0.8);
    let lilac = (0.72, 0.6, 0.97);
    let coral = (1.0, 0.45, 0.5);
    let aqua = (0.36, 0.78, 0.86);
    let flag = |p: &mut Painter, x: f32, top: f32, c: Rgb| {
        p.spline(&[(x, top + 1.0), (x, top - 9.0)]);
        p.stroke((0.5, 0.36, 0.55, 1.0), 1.2, true);
        let d = if wave == 0 { 1.2 } else { -1.2 };
        p.blob(&[
            (x + 0.4, top - 9.5),
            (x + 5.0, top - 9.0 + d),
            (x + 10.0, top - 6.8 - d),
            (x + 5.0, top - 5.6 + d),
            (x + 0.4, top - 4.2),
        ]);
        p.fill(rgba(c, 1.0));
    };
    flag(&mut p, cx - 29.0, base - 52.5, aqua);
    flag(&mut p, cx + 29.0, base - 52.5, aqua);
    flag(&mut p, cx, base - 72.0, (1.0, 0.82, 0.36));
    turret(&mut p, cx - 29.0, base - 2.0, 17.0, 31.0, pink, lilac);
    turret(&mut p, cx + 29.0, base - 2.0, 17.0, 31.0, pink, lilac);
    turret(&mut p, cx, base - 10.0, 19.0, 40.0, cream, coral);
    // front wall with scalloped battlements
    for k in 0..6 {
        let x = cx - 20.0 + k as f32 * 8.0;
        p.circle(x, base - 31.0, 4.0);
        p.fill(rgba(mix(cream, pink, 0.5), 1.0));
    }
    let wall: Vec<Pt> = vec![
        (cx - 25.0, base),
        (cx - 24.0, base - 16.0),
        (cx - 24.0, base - 31.0),
        (cx, base - 31.5),
        (cx + 24.0, base - 31.0),
        (cx + 24.0, base - 16.0),
        (cx + 25.0, base),
    ];
    shape(&mut p, &wall, rgba(cream, 1.0), shade(cream), Some(0.8));
    // a scallop-shell door
    p.new_sub();
    p.move_to(cx - 7.0, base);
    p.line_to(cx - 7.0, base - 9.0);
    p.arc(cx, base - 9.0, 7.0, PI, TAU);
    p.line_to(cx + 7.0, base);
    p.close();
    p.fill((0.52, 0.36, 0.72, 1.0));
    for a in [-0.8f32, 0.0, 0.8] {
        p.spline(&[
            (cx, base - 1.0),
            (cx + a * 6.0, base - 14.0 + a.abs() * 3.0),
        ]);
    }
    p.stroke((0.78, 0.62, 0.95, 1.0), 1.1, true);
    // dark window holes, waiting for their lights
    for (dx, dy) in PALACE_WINDOWS {
        p.ellipse(cx + dx, base + dy, 2.9, 3.8);
        p.fill((0.45, 0.32, 0.62, 1.0));
    }
    // sprigs of coral round its feet
    for (x, a, c) in [
        (cx - 40.0, -0.2f32, coral),
        (cx - 35.0, 0.35, (1.0, 0.78, 0.4)),
        (cx + 40.0, 0.2, coral),
        (cx + 34.0, -0.3, (0.6, 0.85, 0.8)),
    ] {
        branch(&mut p, x, base, a, 7.0, 3.4, 1, c, (x * 3.0) as u32);
    }
    p.ink(INK);
    p
}

/// The light in one castle window.
pub fn lamp() -> Painter {
    let mut p = Painter::new(22, 22);
    p.soft(11.0, 11.0, 11.0, 11.0, (1.0, 0.85, 0.42, 0.75));
    p.ellipse(11.0, 11.0, 2.7, 3.6);
    p.fill((1.0, 0.95, 0.62, 1.0));
    p
}

/// A giant clam with a shy face; `open` 0 shut, 1 ajar, 2 wide with a pearl.
pub fn clam(open: usize) -> Painter {
    let (w, h) = (CLAM_W, CLAM_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 1.0);
    let shell = (0.76, 0.66, 0.98);
    let lips = (0.98, 0.5, 0.68);
    let hinge = base - 11.0;
    let lift = [0.0f32, 5.0, 12.0][open.min(2)];
    let wavy = |y: f32, up: f32, rx: f32| -> Vec<Pt> {
        // a scalloped half shell: its edge at `y`, bulging `up` px (negative: down)
        let mut v: Vec<Pt> = (0..=10)
            .map(|k| {
                let a = PI * k as f32 / 10.0;
                let r = 1.0 + if k % 2 == 0 { 0.05 } else { -0.03 };
                (cx - a.cos() * rx * r, y - a.sin() * up * r)
            })
            .collect();
        for k in (1..10).rev() {
            let x = cx - (PI * k as f32 / 10.0).cos() * rx * 0.95;
            v.push((x, y + if k % 2 == 0 { 1.6 } else { -1.2 }));
        }
        v
    };
    if open > 0 {
        // inside: a soft pink mantle, and the pearl
        p.ellipse(cx, hinge - lift * 0.45, 17.5, 4.0 + lift * 0.62);
        p.fill(rgba(mix(lips, (0.45, 0.2, 0.5), 0.45), 1.0));
        p.ellipse(cx, hinge + 0.5, 16.5, 3.6);
        p.fill(rgba(lips, 1.0));
    }
    let top = wavy(hinge - lift, 15.0, 20.0);
    shape(&mut p, &top, rgba(shell, 1.0), shade(shell), Some(0.8));
    for a in [-0.9f32, -0.45, 0.0, 0.45, 0.9] {
        p.spline(&[
            (cx + a * 5.0, hinge - lift - 13.0 + a.abs() * 2.0),
            (cx + a * 17.0, hinge - lift - 1.5),
        ]);
    }
    p.stroke(rgba(mix(shell, (1.0, 1.0, 1.0), 0.5), 0.9), 1.3, true);
    if open == 2 {
        p.circle(cx, hinge - 3.4, 4.6);
        p.fill((1.0, 0.98, 0.95, 1.0));
        p.soft(cx + 1.4, hinge - 1.6, 3.4, 2.6, (0.8, 0.7, 0.98, 0.8));
        p.circle(cx - 1.5, hinge - 5.0, 1.3);
        p.fill((1.0, 1.0, 1.0, 1.0));
    }
    let bottom = wavy(hinge, -11.0, 20.5);
    shape(&mut p, &bottom, rgba(shell, 1.0), shade(shell), Some(0.8));
    for dx in [-5.5f32, 5.5] {
        if open == 0 {
            p.eye_closed(cx + dx, hinge + 4.5, 2.0, DARK);
        } else {
            p.eye(cx + dx, hinge + 4.2, 1.9);
        }
    }
    p.cat_mouth(cx, hinge + 5.6, 1.2, DARK);
    p.blush(cx - 10.0, hinge + 6.0, 1.9);
    p.blush(cx + 10.0, hinge + 6.0, 1.9);
    p.ink(INK);
    p
}

/// The treasure chest, shut or open on its gold.
pub fn chest(open: bool) -> Painter {
    let (w, h) = (CHEST_W, CHEST_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 1.0);
    let wood = (0.7, 0.45, 0.32);
    let gold = (1.0, 0.8, 0.32);
    let quad = |x0: f32, y0: f32, x1: f32, y1: f32| {
        move |p: &mut Painter| {
            p.rect(x0, y0, x1 - x0, y1 - y0);
        }
    };
    let lid = |p: &mut Painter, y: f32, hh: f32| {
        let pts: Vec<Pt> = (0..=10)
            .map(|k| {
                let a = PI * k as f32 / 10.0;
                (cx - a.cos() * 16.5, y - a.sin() * hh)
            })
            .collect();
        shape(p, &pts, rgba(wood, 1.0), shade(wood), Some(0.8));
        for x in [cx - 10.0, cx + 10.0] {
            let top = y - hh * (1.0 - ((x - cx) / 16.5).powi(2)).sqrt();
            p.rect(x - 1.5, top, 3.0, y - top);
            p.fill(rgba(gold, 1.0));
        }
    };
    if open {
        lid(&mut p, base - 20.0, 12.0);
        p.ellipse(cx, base - 16.0, 15.5, 6.0);
        p.fill((0.32, 0.18, 0.26, 1.0));
        p.soft(cx, base - 18.0, 15.0, 8.0, (1.0, 0.85, 0.4, 0.8));
        for (k, (x, y)) in [
            (-9.0f32, -15.5f32),
            (-3.0, -17.5),
            (4.0, -17.0),
            (9.5, -15.0),
            (0.5, -15.0),
        ]
        .iter()
        .enumerate()
        {
            p.ellipse(cx + x, base + y, 3.6, 3.0);
            p.fill(rgba(mix(gold, (1.0, 0.62, 0.2), (k % 2) as f32 * 0.4), 1.0));
            p.ellipse(cx + x - 0.8, base + y - 0.8, 1.2, 0.9);
            p.fill((1.0, 0.97, 0.75, 1.0));
        }
        p.circle(cx - 6.0, base - 19.0, 2.0);
        p.fill((1.0, 0.42, 0.55, 1.0));
        p.circle(cx + 6.5, base - 19.5, 2.0);
        p.fill((0.42, 0.85, 0.95, 1.0));
    } else {
        lid(&mut p, base - 14.0, 11.5);
    }
    let body = quad(cx - 16.5, base - 14.5, cx + 16.5, base);
    p.shaded(
        &body,
        rgba(wood, 1.0),
        shade(wood),
        Some((darker(rgba(wood, 1.0), 0.55), 0.8)),
        (cx - 16.5, base - 14.5, cx + 16.5, base),
    );
    for x in [cx - 10.0, cx + 10.0] {
        p.rect(x - 1.5, base - 14.5, 3.0, 14.5);
    }
    p.rect(cx - 16.5, base - 14.5, 33.0, 2.6);
    p.fill(rgba(gold, 1.0));
    p.ellipse(cx, base - 10.5, 3.2, 3.8);
    p.fill(rgba(mix(gold, (1.0, 1.0, 0.8), 0.4), 1.0));
    p.circle(cx, base - 11.0, 1.1);
    p.fill(DARK);
    p.ink(INK);
    p
}

/// The clownfish family's anemone; `wave` 0..2 sways its tentacles.
pub fn anemone(wave: usize) -> Painter {
    let (w, h) = (ANEMONE_W, ANEMONE_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, base) = (w / 2.0, h - 1.0);
    let c = (0.98, 0.62, 0.82);
    let foot = [
        (cx - 14.0, base),
        (cx - 16.0, base - 9.0),
        (cx, base - 13.0),
        (cx + 16.0, base - 9.0),
        (cx + 14.0, base),
    ];
    for row in 0..2 {
        for k in 0..9 {
            let u = k as f32 / 8.0 * 2.0 - 1.0;
            let s = ((wave as f32 - 1.0) * 1.4 + (k as f32 * 1.3).sin()) * 1.7;
            let len = 20.0 - u.abs() * 5.0 - row as f32 * 5.0;
            let x = cx + u * 15.0;
            let cc = if row == 0 {
                mix(c, (0.62, 0.36, 0.78), 0.38)
            } else {
                c
            };
            let tip = (x + u * 7.5 + s, base - 9.0 - len);
            p.taper(
                &[
                    (x, base - 8.0),
                    (x + u * 4.0 - s * 0.6, base - 9.0 - len * 0.5),
                    tip,
                ],
                4.2,
                3.2,
                rgba(cc, 1.0),
            );
            p.circle(tip.0, tip.1, 2.1);
            p.fill(rgba(mix(cc, (1.0, 1.0, 0.88), 0.65), 1.0));
        }
    }
    let f = (0.72, 0.5, 0.92);
    shape(&mut p, &foot, rgba(f, 1.0), shade(f), None);
    p.ink(INK);
    p
}

// ───────────────────────────── folk ─────────────────────────────

/// The whale: "swim1"/"swim2" (tail up/down), "blink" or "sing".
pub fn whale(pose: &str) -> Painter {
    let (w, h) = (WHALE_W, WHALE_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let body = (0.82, 0.86, 0.99);
    let dark = (0.63, 0.68, 0.95);
    let tail = if pose == "swim2" { 7.0 } else { -3.0 };
    // flukes
    let ty = 30.0 + tail;
    let low: Vec<Pt> = vec![
        (30.0, ty + 3.0),
        (17.0, ty - 1.0),
        (7.0, ty + 4.0),
        (1.5, ty + 14.0),
        (13.0, ty + 14.0),
        (26.0, ty + 10.0),
    ];
    let high: Vec<Pt> = vec![
        (31.0, ty + 7.0),
        (28.0, ty - 5.0),
        (19.0, ty - 15.0),
        (7.0, ty - 20.0),
        (7.5, ty - 8.0),
        (16.0, ty + 5.0),
    ];
    for lobe in [low, high] {
        soft_shape(&mut p, &lobe, rgba(dark, 1.0), shade(dark), Some(0.7));
    }
    // far flipper
    let far: Vec<Pt> = vec![(112.0, 70.0), (120.0, 82.0), (118.0, 92.0), (106.0, 82.0)];
    soft_shape(&mut p, &far, rgba(dark, 1.0), shade(dark), None);
    // body: a big round head sweeping back to a slim tail
    let pts: Vec<Pt> = vec![
        (21.0, 30.0 + tail),
        (42.0, 34.0 + tail * 0.4),
        (70.0, 25.0),
        (104.0, 15.0),
        (138.0, 19.0),
        (158.0, 40.0),
        (156.0, 62.0),
        (134.0, 79.0),
        (98.0, 81.0),
        (62.0, 68.0),
        (36.0, 51.0 + tail * 0.3),
        (21.0, 39.0 + tail),
    ];
    // shaded as if it were all head, so the shine lands on its back
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&pts),
        rgba(body, 1.0),
        (0.52, 0.56, 0.92, 0.6),
        Some((darker(rgba(body, 1.0), 0.55), 0.6)),
        (66.0, 15.0, 160.0, 81.0),
    );
    // a blowhole on top of the head
    p.ellipse(118.0, 18.4, 3.2, 1.0);
    p.fill((0.55, 0.6, 0.9, 0.8));
    // pale, grooved belly
    let belly: Vec<Pt> = vec![
        (154.0, 60.0),
        (136.0, 78.0),
        (100.0, 80.0),
        (66.0, 69.0),
        (92.0, 69.0),
        (126.0, 66.0),
    ];
    p.blob(&belly);
    p.fill((0.97, 0.98, 1.0, 0.95));
    for k in 0..4 {
        let d = k as f32 * 3.2;
        p.spline(&[
            (138.0 - d * 2.0, 68.5 + d * 0.8),
            (110.0 - d, 71.5 + d * 0.7),
            (82.0 + d, 69.5 + d * 0.55),
        ]);
    }
    p.stroke((0.66, 0.72, 0.96, 0.85), 0.8, true);
    p.blob(&belly);
    p.clip();
    p.soft(110.0, 76.0, 30.0, 6.0, (0.75, 0.8, 1.0, 0.35));
    p.unclip();
    // dappled light along its back
    for i in 0..16u32 {
        let u = hash(i, 1);
        let x = 48.0 + u * 88.0;
        let top = if x < 104.0 {
            33.0 - (x - 48.0) * 0.32
        } else {
            15.0 + (x - 104.0) * 0.12
        };
        let y = top + 6.5 + hash(i, 2) * 15.0;
        p.ellipse(x, y, 1.6 + hash(i, 3) * 3.4, 1.0 + hash(i, 4) * 1.5);
        p.fill(if i % 4 == 0 {
            (1.0, 0.84, 0.94, 0.7)
        } else {
            (1.0, 1.0, 1.0, 0.62)
        });
    }
    // near flipper
    let fl = if pose == "swim2" { 3.0 } else { -2.0 };
    let near: Vec<Pt> = vec![
        (106.0, 66.0),
        (97.0, 76.0),
        (84.0, 88.0 + fl),
        (79.0, 93.0 + fl * 0.5),
        (92.0, 92.0 + fl),
        (112.0, 79.0),
        (116.0, 69.0),
    ];
    soft_shape(&mut p, &near, rgba(dark, 1.0), shade(dark), Some(0.8));
    p.spline(&[(104.0, 70.0), (95.0, 79.0), (86.0, 89.0 + fl)]);
    p.stroke((0.92, 0.94, 1.0, 0.6), 1.2, true);
    // face
    match pose {
        "sing" => {
            p.eye_closed(124.0, 48.0, 4.4, DARK);
            p.eye_closed(150.0, 47.0, 3.6, DARK);
            p.open_mouth(139.0, 54.5, 4.6);
        }
        "blink" => {
            p.eye_closed(124.0, 49.0, 4.2, DARK);
            p.eye_closed(150.0, 48.0, 3.4, DARK);
            p.cat_mouth(139.0, 53.5, 3.4, DARK);
        }
        _ => {
            p.eye_c(124.0, 47.0, 4.0, (0.35, 0.42, 0.75, 1.0));
            p.eye_c(150.0, 46.0, 3.5, (0.35, 0.42, 0.75, 1.0));
            p.cat_mouth(139.0, 53.0, 3.4, DARK);
        }
    }
    p.blush(115.0, 57.0, 5.0);
    p.blush(153.0, 56.0, 3.4);
    p.ink(INK_SOFT * 1.2);
    p
}

/// Reef fish for the schools: 0 butterflyfish, 1 blue tang, 2 pink anthias.
pub fn fish(scheme: usize, flap: usize) -> Painter {
    let (w, h) = (FISH_W, FISH_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let (body, fin, band): (Rgb, Rgb, Rgba) = match scheme % FISH_SCHEMES {
        0 => (
            (1.0, 0.86, 0.42),
            (1.0, 0.96, 0.8),
            (0.45, 0.26, 0.28, 0.95),
        ),
        1 => ((0.32, 0.56, 1.0), (1.0, 0.86, 0.34), (0.1, 0.16, 0.5, 0.9)),
        _ => ((1.0, 0.56, 0.68), (1.0, 0.78, 0.5), (1.0, 0.95, 0.92, 0.95)),
    };
    let cy = h / 2.0;
    let d = if flap == 0 { 1.4 } else { -1.4 };
    let tail: Vec<Pt> = vec![
        (9.0, cy),
        (2.0, cy - 5.5 + d),
        (4.0, cy + d * 0.5),
        (2.0, cy + 5.5 + d),
    ];
    soft_shape(&mut p, &tail, rgba(fin, 1.0), shade(fin), None);
    // fin rays
    for k in [-3.5f32, -1.5, 1.5, 3.5] {
        p.move_to(8.0, cy + k * 0.3);
        p.line_to(3.2, cy + k + d * 0.6);
    }
    p.stroke(rgba(mix(fin, body, 0.6), 0.6), 0.35, true);
    let dorsal: Vec<Pt> = vec![(9.0, cy - 5.0), (14.0, 1.0), (19.0, cy - 5.0)];
    soft_shape(&mut p, &dorsal, rgba(fin, 1.0), shade(fin), None);
    for k in [11.5f32, 14.0, 16.5] {
        p.move_to(k, cy - 4.8);
        p.line_to(k - 0.4, 2.6 + (k - 14.0).abs() * 0.4);
    }
    p.stroke(rgba(mix(fin, body, 0.6), 0.6), 0.3, true);
    let oval: Vec<Pt> = vec![
        (7.0, cy),
        (11.0, cy - 5.8),
        (18.0, cy - 6.4),
        (24.5, cy - 0.5),
        (18.0, cy + 6.2),
        (11.0, cy + 5.6),
    ];
    soft_shape(&mut p, &oval, rgba(body, 1.0), shade(body), None);
    p.blob(&oval);
    p.clip();
    // shimmering scales
    for row in 0..3 {
        let y = cy - 3.0 + row as f32 * 2.6;
        let pts: Vec<Pt> = (0..4)
            .map(|i| (9.5 + i as f32 * 2.4 + (row % 2) as f32 * 1.2, y))
            .collect();
        p.scallops(&pts, 1.0, rgba(mix(body, (1.0, 1.0, 1.0), 0.5), 0.45), 0.35);
    }
    for (x, hh) in [(11.5f32, 4.6f32), (15.8, 5.4)] {
        p.spline(&[(x, cy - hh), (x - 1.0, cy), (x, cy + hh)]);
    }
    p.stroke(band, 1.9, true);
    // gill line
    p.spline(&[(18.2, cy - 3.6), (17.4, cy), (18.2, cy + 3.6)]);
    p.stroke(rgba(mix(body, (0.3, 0.2, 0.4), 0.4), 0.5), 0.4, true);
    p.unclip();
    // little side fin
    p.blob(&[(15.5, cy + 1.0), (12.5, cy + 3.2), (15.0, cy + 3.6)]);
    p.fill(rgba(fin, 0.9));
    p.eye_c(20.4, cy - 1.2, 1.7, (0.3, 0.3, 0.5, 1.0));
    p.blush(19.5, cy + 2.4, 1.2);
    p.ink(INK_SOFT * 0.85);
    p
}

/// A clownfish, "swim1", "swim2" or a "peek" (just its face).
pub fn clown(pose: &str) -> Painter {
    let (w, h) = (CLOWN_W, CLOWN_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let orange = (1.0, 0.56, 0.26);
    let white = (1.0, 0.98, 0.95, 1.0);
    let cy = h / 2.0;
    let d = if pose == "swim2" { -1.5 } else { 1.5 };
    if pose != "peek" {
        let tail: Vec<Pt> = vec![
            (9.0, cy),
            (2.5, cy - 4.5 + d),
            (1.5, cy + d * 0.6),
            (2.5, cy + 4.5 + d),
        ];
        soft_shape(&mut p, &tail, rgba(orange, 1.0), shade(orange), None);
    }
    let fin: Vec<Pt> = vec![(9.5, cy - 5.5), (14.0, 0.8), (20.0, cy - 5.5)];
    soft_shape(&mut p, &fin, rgba(orange, 1.0), shade(orange), None);
    let oval: Vec<Pt> = vec![
        (6.5, cy),
        (11.0, cy - 6.0),
        (19.0, cy - 7.4),
        (26.5, cy - 0.5),
        (19.0, cy + 7.2),
        (11.0, cy + 5.8),
    ];
    soft_shape(&mut p, &oval, rgba(orange, 1.0), shade(orange), None);
    p.blob(&oval);
    p.clip();
    // white bands edged in black
    for (x, hh, wd) in [(16.6f32, 7.4f32, 3.0f32), (9.6, 5.0, 2.2)] {
        p.spline(&[(x, cy - hh), (x + 1.0, cy), (x, cy + hh)]);
        p.stroke(DARK, wd + 1.1, false);
        p.spline(&[(x, cy - hh), (x + 1.0, cy), (x, cy + hh)]);
        p.stroke(white, wd, false);
    }
    p.unclip();
    // black-tipped fins
    for (a, b) in [
        ((10.0f32, cy - 5.2), (14.0, 1.2)),
        ((14.0, 1.2), (19.6, cy - 5.2)),
    ] {
        p.move_to(a.0, a.1);
        p.line_to(b.0, b.1);
    }
    p.stroke((DARK.0, DARK.1, DARK.2, 0.8), 0.6, true);
    p.blob(&[(16.0, cy + 1.6), (12.8, cy + 4.0), (15.6, cy + 4.4)]);
    p.fill(rgba(orange, 1.0));
    p.move_to(12.8, cy + 4.0);
    p.line_to(15.6, cy + 4.4);
    p.stroke((DARK.0, DARK.1, DARK.2, 0.8), 0.5, true);
    p.eye_c(21.8, cy - 1.4, 2.0, (0.55, 0.35, 0.2, 1.0));
    p.spline(&[(23.4, cy + 2.8), (24.6, cy + 3.0), (25.4, cy + 2.0)]);
    p.stroke(DARK, 0.9, true);
    p.blush(20.4, cy + 3.0, 1.4);
    p.ink(INK_SOFT);
    p
}

pub const JELLY_COLORS: [Rgb; JELLY_SCHEMES] =
    [(0.97, 0.93, 1.0), (1.0, 0.78, 0.88), (0.72, 0.88, 1.0)];

/// A smiling jellyfish; `pose` "a"/"b" wave the tentacles, "boing" is clicked.
pub fn jelly(pose: &str, scheme: usize) -> Painter {
    let (w, h) = (JELLY_W, JELLY_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let c = JELLY_COLORS[scheme % JELLY_SCHEMES];
    let deep = mix(c, (0.56, 0.56, 0.95), 0.45);
    let cx = w / 2.0;
    let s = match pose {
        "a" => 1.0,
        "b" => -1.0,
        _ => 2.0,
    };
    // long fine tentacles trailing behind
    for k in 0..6 {
        let x = cx - 14.0 + k as f32 * 5.6;
        let sw = s * if k % 2 == 0 { 1.6 } else { -1.2 };
        p.spline(&[
            (x, 29.0),
            (x + sw, 38.0),
            (x - sw, 47.0),
            (x + sw * 0.5, 57.0),
        ]);
    }
    p.stroke(rgba(deep, 0.55), 0.6, true);
    // frilly arms behind
    for k in 0..4 {
        let x = cx - 10.5 + k as f32 * 7.0;
        let sw = s * if k % 2 == 0 { 2.2 } else { 1.5 };
        let len = if k == 0 || k == 3 { 19.0 } else { 25.0 };
        p.taper(
            &[
                (x, 28.0),
                (x + sw, 28.0 + len * 0.35),
                (x - sw, 28.0 + len * 0.7),
                (x + sw * 0.6, 28.0 + len),
            ],
            6.0,
            2.2,
            rgba(if k % 2 == 0 { deep } else { c }, 0.95),
        );
        // ruffles along each arm
        for t in [0.3f32, 0.55, 0.8] {
            let y = 28.0 + len * t;
            p.circle(x + sw * (if t < 0.5 { 1.0 } else { -0.8 }) + 2.4, y, 1.1);
            p.fill(rgba(mix(c, (1.0, 1.0, 1.0), 0.4), 0.85));
        }
    }
    // bell
    let wide = if pose == "boing" { 2.0 } else { 0.0 };
    let bell: Vec<Pt> = vec![
        (cx - 19.0 - wide, 27.0),
        (cx - 18.5 - wide, 16.0 + wide),
        (cx - 10.0, 5.0 + wide),
        (cx, 2.5 + wide),
        (cx + 10.0, 5.0 + wide),
        (cx + 18.5 + wide, 16.0 + wide),
        (cx + 19.0 + wide, 27.0),
        (cx + 12.0, 32.0),
        (cx + 6.0, 29.5),
        (cx, 32.5),
        (cx - 6.0, 29.5),
        (cx - 12.0, 32.0),
    ];
    soft_shape(&mut p, &bell, rgba(c, 1.0), shade(c), Some(0.8));
    p.blob(&bell);
    p.clip();
    // a soft glow inside and faint ribs running down the bell
    p.soft(cx, 18.0, 14.0, 10.0, (1.0, 1.0, 1.0, 0.45));
    for k in -3..=3 {
        let x = cx + k as f32 * 5.5;
        p.spline(&[
            (cx + k as f32 * 1.5, 4.0 + wide),
            (x, 16.0 + wide),
            (x * 1.0 + k as f32 * 0.8, 31.0),
        ]);
    }
    p.stroke(rgba(deep, 0.25), 0.45, true);
    // a frilled rim
    let rim: Vec<Pt> = (0..8).map(|i| (cx - 16.0 + i as f32 * 4.5, 29.0)).collect();
    p.scallops(&rim, 2.0, rgba(mix(c, (1.0, 1.0, 1.0), 0.6), 0.8), 0.6);
    p.unclip();
    for (x, y, r) in [
        (-11.0f32, 10.5f32, 2.4f32),
        (-6.0, 6.8, 1.5),
        (9.0, 9.0, 1.9),
    ] {
        p.ellipse(cx + x, y + wide, r * 1.2, r);
    }
    p.fill((1.0, 1.0, 1.0, 0.85));
    let (ex, ey) = (7.0, 18.5);
    if pose == "boing" {
        p.eye_closed(cx - ex, ey, 2.8, DARK);
        p.eye_closed(cx + ex, ey, 2.8, DARK);
        p.open_mouth(cx, ey + 3.4, 2.8);
    } else {
        p.eye_c(cx - ex, ey, 2.2, (0.5, 0.4, 0.75, 1.0));
        p.eye_c(cx + ex, ey, 2.2, (0.5, 0.4, 0.75, 1.0));
        p.open_mouth(cx, ey + 2.6, 1.9);
    }
    p.blush(cx - 12.0, ey + 4.2, 2.6);
    p.blush(cx + 12.0, ey + 4.2, 2.6);
    p.ink(INK_SOFT);
    p
}

pub const OCTO_COLORS: [Rgb; OCTO_SCHEMES] = [
    (1.0, 0.56, 0.52),
    (0.74, 0.6, 1.0),
    (1.0, 0.76, 0.4),
    (0.44, 0.84, 0.82),
];

/// The octopus: "perch", "blink", "puff" (startled) or "swim1"/"swim2";
/// `look` is where its eyes point (-1, 0, 1).
pub fn octopus(pose: &str, look: i32, scheme: usize) -> Painter {
    let (w, h) = (OCTO_W, OCTO_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let c = OCTO_COLORS[scheme % OCTO_SCHEMES];
    let pale = mix(c, (1.0, 1.0, 0.95), 0.6);
    let deep = mix(c, (0.5, 0.2, 0.55), 0.25);
    let (cx, base) = (w / 2.0, h - 1.0);
    let swim = pose.starts_with("swim");
    if swim {
        let k = if pose == "swim1" { 1.0 } else { 0.35 };
        for i in 0..6 {
            let u = i as f32 / 5.0 * 2.0 - 1.0;
            p.taper(
                &[
                    (cx + u * 9.0, base - 14.0),
                    (cx + u * (9.0 + 9.0 * k), base - 8.0),
                    (cx + u * (10.0 + 6.0 * k), base - 1.5),
                ],
                6.0,
                2.6,
                rgba(if i % 2 == 0 { deep } else { c }, 1.0),
            );
            for t in [0.5f32, 0.8] {
                let x = cx + u * (9.0 + (9.0 * k) * t);
                p.circle(x - u * 1.4, base - 14.0 + 12.0 * t, 0.9);
                p.fill(rgba(pale, 0.9));
            }
        }
    } else {
        // arms curled on the ledge
        for (dx, dy, cur) in [
            (-20.0f32, -2.5f32, -1.0f32),
            (20.0, -2.5, 1.0),
            (-12.0, -2.0, -1.0),
            (12.0, -2.0, 1.0),
        ] {
            let inner = dx.abs() < 15.0;
            p.taper(
                &[
                    (cx + dx * 0.3, base - 11.0),
                    (cx + dx * 0.8, base - 4.0),
                    (cx + dx, base + dy),
                    (cx + dx + cur * 2.8, base + dy - 4.5),
                ],
                6.6,
                2.8,
                rgba(if inner { c } else { deep }, 1.0),
            );
            // suckers along the curl
            for (t, r) in [(0.55f32, 1.1f32), (0.8, 0.9)] {
                let x = cx + dx * (0.3 + 0.7 * t) + cur * 0.4;
                let y = base - 11.0 + (11.0 + dy) * (0.5 + t * 0.6) - 0.6;
                p.circle(x, y, r);
                p.fill(rgba(pale, 0.95));
                p.circle(x, y, r * 0.45);
                p.fill(rgba(mix(c, (0.6, 0.3, 0.4), 0.3), 0.8));
            }
        }
        p.taper(
            &[(cx - 3.0, base - 10.0), (cx - 4.5, base - 2.5)],
            6.4,
            5.0,
            rgba(c, 1.0),
        );
        p.taper(
            &[(cx + 3.0, base - 10.0), (cx + 4.5, base - 2.5)],
            6.4,
            5.0,
            rgba(c, 1.0),
        );
    }
    let puff = if pose == "puff" { 1.5 } else { 0.0 };
    let top = if swim { 3.0 } else { 2.5 };
    let head: Vec<Pt> = vec![
        (cx - 11.0, base - 10.0),
        (cx - 15.5 - puff, base - 21.0),
        (cx - 12.0 - puff, top + 6.0 - puff),
        (cx, top),
        (cx + 12.0 + puff, top + 6.0 - puff),
        (cx + 15.5 + puff, base - 21.0),
        (cx + 11.0, base - 10.0),
        (cx, base - 7.5),
    ];
    soft_shape(&mut p, &head, rgba(c, 1.0), shade(c), Some(0.8));
    for (x, y, r) in [(-8.0f32, 7.5f32, 2.2f32), (-3.0, 5.5, 1.3), (8.5, 9.0, 1.7)] {
        p.ellipse(cx + x, top + y - 2.0, r * 1.1, r * 0.85);
    }
    p.fill(rgba(pale, 0.95));
    p.blob(&head);
    p.clip();
    for (x, y, r) in [
        (-12.0f32, 14.0f32, 0.8f32),
        (10.0, 4.0, 0.7),
        (12.5, 15.0, 0.9),
        (-5.0, 2.0, 0.6),
        (4.0, 3.5, 0.55),
    ] {
        p.circle(cx + x, top + y, r);
        p.fill(rgba(deep, 0.6));
    }
    p.unclip();
    let ey = base - 19.0;
    let lx = look as f32 * 2.4;
    match pose {
        "blink" => {
            p.eye_closed(cx - 6.5 + lx, ey, 2.8, DARK);
            p.eye_closed(cx + 6.5 + lx, ey, 2.8, DARK);
            p.cat_mouth(cx + lx, ey + 3.6, 1.5, DARK);
        }
        "puff" => {
            p.eye_c(cx - 6.5, ey, 3.2, (0.6, 0.35, 0.45, 1.0));
            p.eye_c(cx + 6.5, ey, 3.2, (0.6, 0.35, 0.45, 1.0));
            p.ellipse(cx, ey + 6.0, 2.0, 2.5);
            p.fill((0.45, 0.16, 0.3, 1.0));
        }
        _ => {
            p.eye_c(cx - 6.5 + lx, ey, 2.6, (0.6, 0.35, 0.45, 1.0));
            p.eye_c(cx + 6.5 + lx, ey, 2.6, (0.6, 0.35, 0.45, 1.0));
            p.cat_mouth(cx + lx, ey + 3.6, 1.5, DARK);
        }
    }
    p.blush(cx - 11.5 + lx, ey + 4.5, 2.2);
    p.blush(cx + 11.5 + lx, ey + 4.5, 2.2);
    p.ink(INK_SOFT);
    p
}

/// A seahorse holding on with its tail (anchor: bottom middle).
pub fn seahorse(happy: bool, scheme: usize) -> Painter {
    let (w, h) = (HORSE_W, HORSE_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let c = [(1.0, 0.8, 0.38), (1.0, 0.62, 0.72), (0.56, 0.84, 0.74)][scheme % HORSE_SCHEMES];
    let fin = mix(c, (1.0, 1.0, 1.0), 0.5);
    // back fin
    let back: Vec<Pt> = vec![(8.0, 17.0), (2.0, 19.0), (2.5, 24.5), (8.0, 26.0)];
    soft_shape(&mut p, &back, rgba(fin, 1.0), shade(c), None);
    for k in 0..4 {
        let y = 18.0 + k as f32 * 2.3;
        p.move_to(7.8, y + 0.4);
        p.line_to(2.6, y + 0.6 - (k as f32 - 1.5) * 0.5);
    }
    p.stroke(rgba(mix(c, (0.5, 0.3, 0.3), 0.3), 0.5), 0.3, true);
    // curly tail
    p.taper(
        &[
            (11.0, 26.0),
            (9.0, 33.0),
            (12.5, 38.5),
            (17.5, 36.5),
            (15.5, 33.0),
        ],
        8.0,
        2.4,
        rgba(c, 1.0),
    );
    // belly
    let body: Vec<Pt> = vec![
        (8.5, 14.0),
        (6.5, 21.0),
        (8.0, 28.5),
        (13.0, 29.0),
        (17.0, 23.0),
        (15.5, 15.0),
    ];
    // little knobbly ridges down its back
    for k in 0..5 {
        let y = 15.0 + k as f32 * 3.0;
        let x = 8.2 - (k as f32 - 2.0).abs() * 0.4 - if k == 2 { 1.0 } else { 0.0 };
        p.tuft(x, y, PI + 0.3, 1.5, 1.6, 0.0, rgba(c, 1.0));
    }
    soft_shape(&mut p, &body, rgba(c, 1.0), shade(c), None);
    for y in [19.0f32, 22.5, 26.0] {
        p.spline(&[(11.5, y), (15.6, y - 0.8)]);
    }
    p.stroke(rgba(mix(c, (1.0, 1.0, 0.95), 0.7), 0.95), 1.1, true);
    // tail rings
    for (x, y) in [(10.0f32, 30.5f32), (10.4, 34.0), (12.6, 36.6)] {
        p.circle(x, y, 1.0);
        p.fill(rgba(mix(c, (1.0, 1.0, 0.95), 0.6), 0.8));
    }
    // snout, head and crest
    p.taper(&[(16.0, 11.0), (23.5, 12.8)], 5.2, 4.0, rgba(c, 1.0));
    p.ellipse(23.4, 12.8, 1.2, 1.8);
    p.fill(rgba(mix(c, (0.5, 0.3, 0.3), 0.3), 1.0));
    for (x, y) in [(7.0f32, 4.2f32), (10.5, 2.4), (14.0, 2.8)] {
        p.circle(x, y, 2.0);
    }
    p.fill(rgba(fin, 1.0));
    let head = lumpy(11.5, 9.8, 7.4, 6.9, 14, 0.02, 4);
    soft_shape(&mut p, &head, rgba(c, 1.0), shade(c), None);
    if happy {
        p.eye_closed(13.0, 9.0, 2.5, DARK);
    } else {
        p.eye_c(13.0, 9.0, 2.2, (0.5, 0.35, 0.25, 1.0));
    }
    p.blush(11.6, 13.2, if happy { 2.8 } else { 1.7 });
    p.ink(INK_SOFT);
    p
}

/// The sea turtle: "swim1"/"swim2" or "happy" (being petted).
pub fn turtle(pose: &str) -> Painter {
    let (w, h) = (TURTLE_W, TURTLE_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let skin = (0.6, 0.86, 0.66);
    let shell = (0.35, 0.68, 0.6);
    let up = pose == "swim2";
    // back flippers and far front flipper
    p.taper(
        &[(19.0, 30.0), (9.0, if up { 30.0 } else { 36.0 })],
        9.0,
        5.0,
        rgba(mix(skin, (0.3, 0.5, 0.6), 0.25), 1.0),
    );
    let far: &[Pt] = if up {
        &[(47.0, 24.0), (43.0, 12.0), (34.0, 3.5)]
    } else {
        &[(47.0, 32.0), (50.0, 41.0), (45.0, 46.0)]
    };
    p.taper(far, 9.0, 4.0, rgba(mix(skin, (0.3, 0.5, 0.6), 0.3), 1.0));
    // head
    let head = lumpy(60.0, 23.0, 11.0, 10.4, 18, 0.015, 8);
    soft_shape(&mut p, &head, rgba(skin, 1.0), shade(skin), Some(0.8));
    // head scales
    p.blob(&head);
    p.clip();
    for (x, y, r) in [
        (56.0f32, 15.0f32, 2.6f32),
        (61.0, 13.5, 2.4),
        (66.0, 15.5, 2.2),
        (53.0, 20.0, 2.0),
    ] {
        p.new_sub();
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            p.line_to(x + a.cos() * r, y + a.sin() * r * 0.8);
        }
        p.close();
        p.stroke(rgba(mix(skin, (0.2, 0.4, 0.3), 0.4), 0.6), 0.4, true);
    }
    p.unclip();
    // shell
    let dome: Vec<Pt> = vec![
        (10.0, 29.0),
        (14.0, 18.0),
        (26.0, 9.5),
        (40.0, 11.0),
        (50.0, 21.0),
        (51.0, 30.0),
        (40.0, 36.0),
        (20.0, 35.5),
    ];
    soft_shape(&mut p, &dome, rgba(shell, 1.0), shade(shell), Some(0.9));
    for (x, y, r) in [
        (30.0f32, 19.0f32, 6.2f32),
        (18.5, 23.5, 4.2),
        (42.0, 22.5, 4.6),
        (30.0, 30.5, 4.0),
    ] {
        let hex: Vec<Pt> = (0..6)
            .map(|k| {
                let a = k as f32 / 6.0 * TAU;
                (x + a.cos() * r, y + a.sin() * r * 0.82)
            })
            .collect();
        p.blob(&hex);
        p.fill((0.62, 0.88, 0.68, 0.9));
        p.blob(&hex);
        p.stroke(rgba(mix(shell, (0.1, 0.25, 0.25), 0.5), 0.7), 0.6, true);
        p.ellipse(x - r * 0.25, y - r * 0.25, r * 0.4, r * 0.25);
        p.fill((1.0, 1.0, 1.0, 0.35));
    }
    // marginal plates round the rim
    p.blob(&dome);
    p.clip();
    p.spline(&[(11.0, 29.5), (20.0, 33.5), (40.0, 34.0), (50.0, 29.5)]);
    p.stroke(rgba(mix(shell, (1.0, 1.0, 0.9), 0.35), 0.8), 2.4, true);
    for k in 0..8 {
        let x = 14.0 + k as f32 * 4.6;
        p.move_to(x, 31.0);
        p.line_to(x + 0.3, 36.0);
    }
    p.stroke(rgba(mix(shell, (0.1, 0.25, 0.25), 0.5), 0.5), 0.45, true);
    p.unclip();
    // near front flipper
    let near: &[Pt] = if up {
        &[(42.0, 33.0), (34.0, 40.0), (24.0, 42.0)]
    } else {
        &[(42.0, 33.0), (38.0, 43.0), (29.0, 48.0)]
    };
    p.taper(near, 10.5, 5.0, rgba(skin, 1.0));
    // flipper scales and a claw
    for (i, &(x, y)) in near.iter().enumerate().skip(1) {
        p.circle(x + 1.0, y - 1.5, 1.4 - i as f32 * 0.3);
        p.stroke(rgba(mix(skin, (0.2, 0.4, 0.3), 0.4), 0.6), 0.4, true);
    }
    if pose == "happy" {
        p.eye_closed(58.5, 21.5, 2.7, DARK);
        p.eye_closed(67.0, 21.5, 2.2, DARK);
        p.open_mouth(63.0, 25.0, 2.0);
    } else {
        p.eye_c(58.5, 21.5, 2.5, (0.4, 0.35, 0.2, 1.0));
        p.eye_c(66.8, 21.5, 2.1, (0.4, 0.35, 0.2, 1.0));
        p.cat_mouth(63.0, 25.0, 1.4, DARK);
    }
    p.blush(54.0, 26.5, 2.4);
    p.blush(69.0, 26.0, 1.5);
    p.ink(INK_SOFT);
    p
}

/// The manta ray seen from below as it glides by; `beat` 0..2 moves its wings.
pub fn manta(beat: usize) -> Painter {
    let (w, h) = (MANTA_W, MANTA_H);
    let mut p = Painter::hires((w * S_REEF) as u32, (h * S_REEF) as u32);
    p.scale(S_REEF, S_REEF);
    let c = (0.4, 0.5, 0.88);
    let cy = h / 2.0;
    let d = [-12.0f32, 0.0, 12.0][beat.min(2)];
    // tail
    p.taper(
        &[(36.0, cy), (16.0, cy + 2.0), (2.0, cy - 2.0)],
        5.0,
        1.0,
        rgba(c, 1.0),
    );
    // far wing, body, near wing
    let reach = 1.0 - d.abs() / 60.0;
    let pts: Vec<Pt> = vec![
        (34.0, cy),
        (46.0, cy - 13.0),
        (50.0 - d * 0.4, cy - 33.0 * reach),
        (70.0, cy - 21.0),
        (92.0, cy - 12.0),
        (103.0, cy - 5.0),
        (103.0, cy + 5.0),
        (92.0, cy + 12.0),
        (70.0, cy + 21.0),
        (50.0 + d * 0.4, cy + 33.0 * reach),
        (46.0, cy + 13.0),
    ];
    shape(
        &mut p,
        &pts,
        rgba(c, 1.0),
        (0.22, 0.26, 0.62, 0.8),
        Some(0.9),
    );
    // curled head fins
    for s in [-1.0f32, 1.0] {
        p.taper(
            &[
                (99.0, cy + s * 6.0),
                (110.0, cy + s * 9.0),
                (114.0, cy + s * 5.0),
            ],
            5.5,
            3.0,
            rgba(c, 1.0),
        );
    }
    // pale belly, gills and a smile
    let belly: Vec<Pt> = vec![
        (46.0, cy),
        (64.0, cy - 9.0),
        (90.0, cy - 8.5),
        (101.0, cy),
        (90.0, cy + 8.5),
        (64.0, cy + 9.0),
    ];
    p.blob(&belly);
    p.fill((0.9, 0.94, 1.0, 0.95));
    for s in [-1.0f32, 1.0] {
        for k in 0..3 {
            let x = 72.0 + k as f32 * 5.0;
            p.spline(&[(x, cy + s * 3.0), (x + 1.5, cy + s * 6.5)]);
        }
    }
    p.stroke((0.5, 0.58, 0.9, 0.9), 1.1, true);
    p.eye_c(94.5, cy - 4.6, 1.7, (0.35, 0.4, 0.75, 1.0));
    p.eye_c(94.5, cy + 4.6, 1.7, (0.35, 0.4, 0.75, 1.0));
    p.spline(&[(98.0, cy - 2.5), (99.4, cy), (98.0, cy + 2.5)]);
    p.stroke(DARK, 1.0, true);
    for (x, y) in [
        (56.0f32, -19.0f32),
        (62.0, 17.0),
        (52.0, 22.0),
        (66.0, -15.0),
    ] {
        p.ellipse(x, cy + y * reach, 2.6, 1.6);
    }
    p.fill((0.75, 0.83, 1.0, 0.7));
    p.ink(INK_SOFT * 1.1);
    p
}
