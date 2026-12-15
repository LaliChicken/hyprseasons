//! Coastal summer: the shore strip (sand, swash and foam), sea-spray glints,
//! sand grains, sandcastles, a beach ball, a sailboat, kites, and the beach
//! folk (crabs, a hermit crab, a seagull, turtle hatchlings, a sea otter and a
//! seal pup). Everything faces right; `facing < 0` mirrors it.

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, bbox, darker, lighter, linear, lumpy};
use std::f32::consts::{PI, TAU};

/// The sand tile: its bottom sits on the screen's bottom edge.
pub const SAND_W: f32 = 256.0;
pub const SAND_H: f32 = 38.0;
pub const SWASH_W: f32 = 128.0;
pub const SWASH_H: f32 = 48.0;
pub const FOAM_H: f32 = 12.0;
/// Beach critters are drawn this much bigger than their designs.
pub const S_BEACH: f32 = CRITTER_SCALE;
pub const GULL_W: f32 = 42.0;
pub const GULL_H: f32 = 40.0;
pub const CRAB_W: f32 = 38.0;
pub const CRAB_H: f32 = 28.0;
pub const HERMIT_W: f32 = 32.0;
pub const HERMIT_H: f32 = 26.0;
pub const HATCH_W: f32 = 24.0;
pub const HATCH_H: f32 = 16.0;
pub const OTTER_W: f32 = 56.0;
pub const OTTER_H: f32 = 30.0;
pub const SEAL_W: f32 = 54.0;
pub const SEAL_H: f32 = 32.0;
pub const BALL_D: f32 = 32.0;
pub const CASTLE_W: f32 = 64.0;
pub const CASTLE_H: f32 = 54.0;
pub const BOAT_W: f32 = 44.0;
pub const BOAT_H: f32 = 50.0;
pub const KITE_W: f32 = 32.0;
pub const KITE_H: f32 = 40.0;
pub const CASTLE_DECOS: usize = 4;
pub const CRAB_SCHEMES: usize = 3;
pub const KITE_SCHEMES: usize = 3;

const SAND: Rgba = (0.95, 0.83, 0.6, 1.0);
const SAND_SHADOW: Rgba = (0.72, 0.53, 0.32, 0.85);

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

fn rgba(c: (f32, f32, f32), a: f32) -> Rgba {
    (c.0, c.1, c.2, a)
}

fn mix(a: (f32, f32, f32), b: (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (
        a.0 + (b.0 - a.0) * k,
        a.1 + (b.1 - a.1) * k,
        a.2 + (b.2 - a.2) * k,
    )
}

/// Deterministic little hash for speckles.
fn hash(i: u32, salt: u32) -> f32 {
    let mut v = i.wrapping_add(salt.wrapping_mul(0x9e37_79b9));
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    (v >> 8) as f32 / (1u32 << 24) as f32
}

// ───────────────────────────── the shore ─────────────────────────────

/// Height of the dry sand's wavy top edge at x (periodic over the tile).
fn dune(x: f32) -> f32 {
    let u = x / SAND_W * TAU;
    4.0 + 1.8 * (u * 2.0).sin() + 1.1 * (u * 5.0 + 1.0).sin() + 0.6 * (u * 9.0 + 2.0).sin()
}

/// A tileable strip of beach sand with a soft wavy top, speckles, pebbles and
/// the odd shell fragment.
pub fn sand_tile(c: (f32, f32, f32)) -> Painter {
    let (w, h) = (SAND_W, SAND_H);
    let mut p = Painter::new(w as u32, h as u32);
    p.new_sub();
    p.move_to(0.0, h);
    let mut x = 0.0;
    while x <= w {
        p.line_to(x, dune(x));
        x += 2.0;
    }
    p.line_to(w, h);
    p.close();
    let top = mix(c, (1.0, 0.98, 0.9), 0.25);
    let bot = mix(c, (0.75, 0.58, 0.38), 0.3);
    p.fill_shader(linear(
        0.0,
        2.0,
        0.0,
        h,
        &[
            (0.0, rgba(top, 1.0)),
            (0.55, rgba(c, 1.0)),
            (1.0, rgba(bot, 1.0)),
        ],
    ));
    // a bright line along the dune's lip
    let mut lip = vec![];
    let mut x = 0.0;
    while x <= w {
        lip.push((x, dune(x) + 0.8));
        x += 4.0;
    }
    p.spline(&lip);
    p.stroke((1.0, 0.98, 0.9, 0.8), 1.2, true);
    // speckles
    for i in 0..260u32 {
        let x = hash(i, 1) * w;
        let y = dune(x) + 3.0 + hash(i, 2) * (h - dune(x) - 4.0);
        let dark = hash(i, 3) < 0.6;
        let r = 0.45 + hash(i, 4) * 0.6;
        p.circle(x, y, r);
        p.fill(if dark {
            rgba(mix(c, (0.5, 0.36, 0.22), 0.55), 0.55)
        } else {
            (1.0, 0.99, 0.94, 0.7)
        });
    }
    // pebbles and shell bits
    for i in 0..7u32 {
        let x = 14.0 + hash(i, 7) * (w - 28.0);
        let y = 16.0 + hash(i, 8) * 12.0;
        if i % 3 == 0 {
            // a tiny pink scallop
            let s = 2.6;
            p.new_sub();
            p.move_to(x, y + s * 0.6);
            p.arc(x, y + s * 0.6, s, PI, TAU);
            p.close();
            p.fill((1.0, 0.76, 0.72, 1.0));
            for k in -1..=1 {
                p.spline(&[(x, y + s * 0.6), (x + k as f32 * s * 0.6, y - s * 0.3)]);
            }
            p.stroke((0.85, 0.5, 0.5, 0.9), 0.5, true);
        } else {
            let r = 1.2 + hash(i, 9) * 1.2;
            p.ellipse(x, y, r * 1.3, r);
            p.fill(rgba(mix(c, (0.55, 0.5, 0.48), 0.6), 1.0));
            p.circle(x - r * 0.4, y - r * 0.4, r * 0.35);
            p.fill((1.0, 1.0, 1.0, 0.5));
        }
    }
    p
}

/// A soft vertical fade (transparent at the top), tinted when drawn: the wet sand.
pub fn wet_band() -> Painter {
    let mut p = Painter::new(64, 16);
    p.rect(0.0, 0.0, 64.0, 16.0);
    p.fill_shader(linear(
        0.0,
        0.0,
        0.0,
        16.0,
        &[
            (0.0, (1.0, 1.0, 1.0, 0.0)),
            (0.35, (1.0, 1.0, 1.0, 0.7)),
            (1.0, (1.0, 1.0, 1.0, 1.0)),
        ],
    ));
    p
}

/// One tongue of sea washing up the sand: rounded, fading ends so
/// neighbours blend. Stretched to its reach when drawn.
pub fn swash(cols: &[(f32, f32, f32)]) -> Painter {
    let (w, h) = (SWASH_W, SWASH_H);
    let mut p = Painter::new(w as u32, h as u32);
    let pick = |i: usize| {
        cols.get(i)
            .or(cols.last())
            .copied()
            .unwrap_or((0.3, 0.75, 0.82))
    };
    let (light, mid, deep) = (pick(0), pick(1), pick(2));
    // body, with soft ends
    for (inset, a) in [(0.0f32, 0.35f32), (10.0, 0.45), (20.0, 0.2)] {
        p.new_sub();
        p.move_to(inset, h);
        p.curve_to(inset + 2.0, 10.0, inset + 10.0, 3.0, w * 0.5, 3.0);
        p.curve_to(w - inset - 10.0, 3.0, w - inset - 2.0, 10.0, w - inset, h);
        p.close();
        p.fill_shader(linear(
            0.0,
            3.0,
            0.0,
            h,
            &[
                (0.0, rgba(light, a)),
                (0.35, rgba(mid, a * 1.6)),
                (1.0, rgba(deep, a * 1.9)),
            ],
        ));
    }
    // light shimmer lines
    for (y, a) in [(14.0f32, 0.35f32), (24.0, 0.25), (34.0, 0.2)] {
        p.spline(&[
            (26.0, y),
            (44.0, y - 1.5),
            (62.0, y + 0.5),
            (80.0, y - 1.0),
            (100.0, y),
        ]);
        p.stroke((1.0, 1.0, 1.0, a), 1.2, true);
    }
    p
}

/// The lacy white foam at a wave's edge. Stretched sideways when drawn.
pub fn foam() -> Painter {
    let (w, h) = (SWASH_W, FOAM_H);
    let mut p = Painter::new(w as u32, h as u32);
    let edge = |x: f32| ((x / 18.0).min((w - x) / 18.0)).clamp(0.0, 1.0);
    let mut x = 3.0;
    let mut i = 0u32;
    while x < w - 2.0 {
        let r = 2.2 + hash(i, 21) * 2.2;
        let y = 5.0 + hash(i, 22) * 1.6;
        p.circle(x, y, r);
        p.fill((1.0, 1.0, 1.0, 0.9 * edge(x)));
        x += r * 1.3;
        i += 1;
    }
    // a lighter band of bubbles just behind the edge
    for i in 0..40u32 {
        let x = 4.0 + hash(i, 23) * (w - 8.0);
        let y = 8.0 + hash(i, 24) * 3.0;
        p.circle(x, y, 0.6 + hash(i, 25) * 0.9);
        p.fill((1.0, 1.0, 1.0, 0.7 * edge(x)));
    }
    p
}

/// A tile of sand for drifts on window tops (opaque, speckled, tileable).
pub fn sand_litter(c: (f32, f32, f32)) -> Painter {
    let s = 48.0;
    let mut p = Painter::new(s as u32, s as u32);
    p.rect(0.0, 0.0, s, s);
    p.fill(rgba(c, 1.0));
    for i in 0..120u32 {
        let (x, y) = (2.0 + hash(i, 31) * (s - 4.0), 2.0 + hash(i, 32) * (s - 4.0));
        let dark = hash(i, 33) < 0.55;
        p.circle(x, y, 0.4 + hash(i, 34) * 0.55);
        p.fill(if dark {
            rgba(mix(c, (0.5, 0.36, 0.22), 0.5), 0.8)
        } else {
            (1.0, 0.99, 0.94, 0.85)
        });
    }
    p
}

/// A grain of blown sand.
pub fn grain(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(6, 6);
    p.circle(3.0, 3.0, 1.9);
    p.fill(rgba(mix(c, (0.62, 0.46, 0.28), 0.35), 1.0));
    p.circle(2.5, 2.4, 0.8);
    p.fill((1.0, 0.98, 0.9, 0.9));
    p
}

/// A droplet of sea spray (soft) for splashes.
pub fn droplet(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(10, 10);
    p.soft(5.0, 5.0, 5.0, 5.0, rgba(c, 0.7));
    p.circle(5.0, 5.0, 2.0);
    p.fill((1.0, 1.0, 1.0, 0.95));
    p
}

// ───────────────────────────── props ─────────────────────────────

/// A sand mound wiggling with turtle hatchlings about to pop out.
pub fn nest() -> Painter {
    let mut p = Painter::new(30, 14);
    let mound: Vec<Pt> = vec![
        (2.0, 13.0),
        (7.0, 6.0),
        (15.0, 3.0),
        (23.0, 6.0),
        (28.0, 13.0),
    ];
    shape(&mut p, &mound, SAND, SAND_SHADOW, Some(0.6));
    p.spline(&[(11.0, 6.0), (14.0, 8.5), (16.5, 6.5), (19.0, 9.0)]);
    p.stroke((0.55, 0.38, 0.22, 0.9), 0.9, true);
    p.ink(INK);
    p
}

fn tower(p: &mut Painter, cx: f32, base: f32, w: f32, h: f32, seed: u64) {
    // a bucket-shaped tower with crenellations
    let (l, r, t) = (cx - w / 2.0, cx + w / 2.0, base - h);
    let k = w * 0.1;
    let mut pts: Vec<Pt> = vec![(l, base), (l + k, t)];
    let n = 3;
    let step = (w - 2.0 * k) / (2 * n - 1) as f32;
    for i in 0..(2 * n - 1) {
        let x0 = l + k + i as f32 * step;
        let dy = if i % 2 == 0 { -3.5 } else { 0.0 };
        pts.push((x0, t + dy));
        pts.push((x0 + step, t + dy));
    }
    pts.push((r - k, t));
    pts.push((r, base));
    let bb = bbox(&pts);
    p.shaded(
        &|p: &mut Painter| {
            p.new_sub();
            p.move_to(pts[0].0, pts[0].1);
            for q in &pts[1..] {
                p.line_to(q.0, q.1);
            }
            p.close();
        },
        SAND,
        SAND_SHADOW,
        Some((darker(SAND, 0.6), 0.7)),
        bb,
    );
    // bucket ridges
    for i in 1..3 {
        let y = t + h * i as f32 / 3.0;
        p.spline(&[(l + 2.0, y), (r - 2.0, y)]);
        p.stroke((0.75, 0.58, 0.36, 0.7), 0.7, true);
    }
    let mut rng = crate::util::Rng::new(seed);
    for _ in 0..5 {
        p.circle(
            rng.range(l + 2.0, r - 2.0),
            rng.range(t + 2.0, base - 2.0),
            0.5,
        );
        p.fill((0.6, 0.45, 0.28, 0.6));
    }
}

/// A sandcastle at `stage` 0 (a mound) .. 3 (towers, walls and a flag).
/// `deco` cycles shells, a starfish and a flag colour.
pub fn castle(stage: usize, deco: usize, seed: u64) -> Painter {
    let (w, h) = (CASTLE_W, CASTLE_H);
    let mut p = Painter::new(w as u32, h as u32);
    let cx = w / 2.0;
    let base = h - 1.5;
    let mound = lumpy(cx, base, 26.0, 7.0, 18, 0.05, seed);
    let mound: Vec<Pt> = mound.into_iter().map(|(x, y)| (x, y.min(base))).collect();
    shape(&mut p, &mound, SAND, SAND_SHADOW, Some(0.6));
    if stage == 0 {
        // a bucket print waiting to be filled
        p.ellipse(cx, base - 5.0, 7.0, 2.2);
        p.fill((0.75, 0.58, 0.36, 0.8));
        p.ink(INK);
        return p;
    }
    if stage >= 2 {
        // walls between the towers, with a door
        let wall: Vec<Pt> = vec![
            (cx - 20.0, base - 3.0),
            (cx - 20.0, base - 15.0),
            (cx + 20.0, base - 15.0),
            (cx + 20.0, base - 3.0),
        ];
        let bb = bbox(&wall);
        p.shaded(
            &|p: &mut Painter| {
                p.new_sub();
                p.move_to(wall[0].0, wall[0].1);
                for q in &wall[1..] {
                    p.line_to(q.0, q.1);
                }
                p.close();
            },
            SAND,
            SAND_SHADOW,
            Some((darker(SAND, 0.6), 0.7)),
            bb,
        );
        tower(&mut p, cx - 18.0, base - 2.0, 11.0, 20.0, seed + 1);
        tower(&mut p, cx + 18.0, base - 2.0, 11.0, 20.0, seed + 2);
    }
    tower(&mut p, cx, base - 3.0, 15.0, 27.0, seed + 3);
    // door and windows
    p.new_sub();
    p.move_to(cx - 3.5, base - 3.0);
    p.line_to(cx - 3.5, base - 9.0);
    p.arc(cx, base - 9.0, 3.5, PI, TAU);
    p.line_to(cx + 3.5, base - 3.0);
    p.close();
    p.fill((0.55, 0.38, 0.22, 1.0));
    p.ellipse(cx, base - 20.0, 1.6, 2.2);
    p.fill((0.55, 0.38, 0.22, 1.0));
    if stage >= 3 {
        let top = base - 3.0 - 27.0 - 3.5;
        p.spline(&[(cx, top), (cx, top - 13.0)]);
        p.stroke((0.45, 0.32, 0.22, 1.0), 1.1, true);
        let flag = match deco {
            2 => (0.3, 0.7, 0.95),
            3 => (0.45, 0.82, 0.5),
            _ => (1.0, 0.42, 0.42),
        };
        p.blob(&[
            (cx + 0.5, top - 13.0),
            (cx + 10.0, top - 10.5),
            (cx + 0.5, top - 7.5),
        ]);
        p.fill(rgba(flag, 1.0));
    }
    // decorations
    match deco {
        1 => {
            for (dx, c) in [
                (-12.0f32, (1.0, 0.75, 0.72)),
                (-5.0, (1.0, 0.9, 0.8)),
                (9.0, (0.95, 0.7, 0.85)),
            ] {
                let y = if stage >= 2 { base - 10.0 } else { base - 5.0 };
                let (x, s) = (cx + dx, 3.0);
                p.new_sub();
                p.move_to(x, y + s * 0.6);
                p.arc(x, y + s * 0.6, s, PI, TAU);
                p.close();
                p.fill(rgba(c, 1.0));
            }
        }
        2 if stage >= 2 => {
            let (sx, sy) = (cx + 18.0, base - 12.0);
            let pts: Vec<Pt> = (0..10)
                .map(|i| {
                    let a = i as f32 / 10.0 * TAU - PI / 2.0;
                    let r = if i % 2 == 0 { 4.5 } else { 2.0 };
                    (sx + a.cos() * r, sy + a.sin() * r)
                })
                .collect();
            shape(
                &mut p,
                &pts,
                (1.0, 0.6, 0.4, 1.0),
                (0.8, 0.35, 0.25, 0.8),
                None,
            );
        }
        3 => {
            // a strand of seaweed draped over the wall
            p.spline(&[
                (cx - 16.0, base - 14.0),
                (cx - 10.0, base - 11.0),
                (cx - 4.0, base - 13.0),
            ]);
            p.stroke((0.3, 0.6, 0.35, 1.0), 1.6, true);
        }
        _ => {}
    }
    p.ink(INK);
    p
}

/// A striped beach ball (drawn upright; spun by the renderer): panels
/// running pole to pole, a white cap on top.
pub fn beach_ball() -> Painter {
    let d = BALL_D;
    let mut p = Painter::new(d as u32, d as u32);
    let (c, r) = (d / 2.0, d / 2.0 - 1.0);
    p.circle(c, c, r);
    p.fill((1.0, 0.98, 0.95, 1.0));
    let cols: [Rgba; 4] = [
        (1.0, 0.36, 0.36, 1.0),
        (1.0, 0.98, 0.95, 1.0),
        (1.0, 0.8, 0.22, 1.0),
        (0.25, 0.6, 0.95, 1.0),
    ];
    // a point on the meridian at longitude `lon`, latitude `lat`
    let pt = |lon: f32, lat: f32| (c + r * lat.cos() * lon.sin(), c - r * lat.sin());
    for (k, col) in cols.iter().enumerate() {
        let (l0, l1) = (
            -PI / 2.0 + k as f32 * PI / 4.0,
            -PI / 2.0 + (k + 1) as f32 * PI / 4.0,
        );
        p.new_sub();
        let steps = 24;
        for i in 0..=steps {
            let lat = PI / 2.0 - i as f32 / steps as f32 * PI;
            let q = pt(l0, lat);
            p.line_to(q.0, q.1);
        }
        for i in 0..=steps {
            let lat = -PI / 2.0 + i as f32 / steps as f32 * PI;
            let q = pt(l1, lat);
            p.line_to(q.0, q.1);
        }
        p.close();
        p.fill(*col);
    }
    // cel shading and a shine
    p.circle(c, c, r);
    p.fill_shader(super::painter::radial(
        c - r * 0.3,
        c - r * 0.35,
        0.0,
        c - r * 0.2,
        c - r * 0.2,
        r * 1.25,
        &[
            (0.0, (0.0, 0.0, 0.0, 0.0)),
            (0.7, (0.0, 0.0, 0.0, 0.0)),
            (0.74, (0.1, 0.15, 0.35, 0.22)),
            (1.0, (0.1, 0.15, 0.35, 0.3)),
        ],
    ));
    p.ellipse(c, c - r + 1.8, 3.6, 1.6);
    p.fill((1.0, 1.0, 1.0, 1.0));
    p.soft(
        c - r * 0.4,
        c - r * 0.4,
        r * 0.3,
        r * 0.2,
        (1.0, 1.0, 1.0, 0.6),
    );
    p.ink(INK);
    p
}

/// A little sailboat bobbing along the horizon of the water.
pub fn boat() -> Painter {
    let (w, h) = (BOAT_W, BOAT_H);
    let mut p = Painter::new(w as u32, h as u32);
    let base = h - 2.0;
    // sail
    let sail: Vec<Pt> = vec![(22.0, 6.0), (36.0, base - 14.0), (22.5, base - 14.0)];
    p.new_sub();
    p.move_to(sail[0].0, sail[0].1);
    p.curve_to(30.0, 14.0, 35.0, 24.0, sail[1].0, sail[1].1);
    p.line_to(sail[2].0, sail[2].1);
    p.close();
    p.fill((1.0, 0.99, 0.96, 1.0));
    p.new_sub();
    p.move_to(22.3, 22.0);
    p.line_to(31.0, 22.0);
    p.line_to(32.6, 26.0);
    p.line_to(22.3, 26.0);
    p.close();
    p.fill((0.3, 0.62, 0.95, 1.0));
    let jib: Vec<Pt> = vec![(21.0, 10.0), (21.0, base - 14.0), (9.0, base - 14.0)];
    p.blob(&jib);
    p.fill((1.0, 0.92, 0.8, 1.0));
    // mast and flag
    p.spline(&[(22.0, 4.0), (22.0, base - 10.0)]);
    p.stroke((0.45, 0.3, 0.22, 1.0), 1.4, true);
    p.blob(&[(22.5, 3.0), (29.0, 4.5), (22.5, 6.5)]);
    p.fill((1.0, 0.4, 0.4, 1.0));
    // hull
    let hull: Vec<Pt> = vec![
        (4.0, base - 13.0),
        (40.0, base - 13.0),
        (34.0, base - 1.0),
        (10.0, base - 1.0),
    ];
    p.new_sub();
    p.move_to(hull[0].0, hull[0].1);
    for q in &hull[1..] {
        p.line_to(q.0, q.1);
    }
    p.close();
    p.fill((1.0, 0.45, 0.4, 1.0));
    p.rect(6.0, base - 10.0, 32.0, 2.5);
    p.fill((1.0, 0.98, 0.95, 1.0));
    p.circle(30.0, base - 6.0, 1.6);
    p.fill((0.85, 0.95, 1.0, 1.0));
    p.ink(INK);
    p
}

type Rgb = (f32, f32, f32);

const KITES: [(Rgb, Rgb); KITE_SCHEMES] = [
    ((1.0, 0.45, 0.45), (1.0, 0.85, 0.35)),
    ((0.35, 0.7, 1.0), (1.0, 0.98, 0.95)),
    ((0.6, 0.45, 0.95), (0.45, 0.9, 0.8)),
];

/// A diamond kite.
pub fn kite(scheme: usize) -> Painter {
    let (w, h) = (KITE_W, KITE_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (a, b) = KITES[scheme % KITE_SCHEMES];
    let (cx, top, mid, bot) = (w / 2.0, 1.5, 14.0, h - 1.5);
    let (l, r) = (1.5, w - 1.5);
    let quads: [([Pt; 3], (f32, f32, f32)); 4] = [
        ([(cx, top), (l, mid), (cx, mid)], a),
        ([(cx, top), (r, mid), (cx, mid)], b),
        ([(l, mid), (cx, bot), (cx, mid)], b),
        ([(r, mid), (cx, bot), (cx, mid)], a),
    ];
    for (q, c) in quads {
        p.new_sub();
        p.move_to(q[0].0, q[0].1);
        p.line_to(q[1].0, q[1].1);
        p.line_to(q[2].0, q[2].1);
        p.close();
        p.fill(rgba(c, 1.0));
    }
    p.spline(&[(cx, top), (cx, bot)]);
    p.spline(&[(l, mid), (r, mid)]);
    p.stroke((0.45, 0.3, 0.25, 0.9), 0.9, true);
    // a happy face
    p.eye(cx - 4.5, mid + 4.0, 1.6);
    p.eye(cx + 4.5, mid + 4.0, 1.6);
    p.spline(&[
        (cx - 2.0, mid + 7.5),
        (cx, mid + 8.8),
        (cx + 2.0, mid + 7.5),
    ]);
    p.stroke((0.35, 0.18, 0.2, 1.0), 0.8, true);
    p.blush(cx - 7.5, mid + 7.0, 1.4);
    p.blush(cx + 7.5, mid + 7.0, 1.4);
    p.ink(INK);
    p
}

/// A bow on a kite's tail.
pub fn bow(scheme: usize) -> Painter {
    let mut p = Painter::new(12, 8);
    let (a, _) = KITES[scheme % KITE_SCHEMES];
    p.blob(&[(6.0, 4.0), (1.0, 1.0), (1.0, 7.0)]);
    p.blob(&[(6.0, 4.0), (11.0, 1.0), (11.0, 7.0)]);
    p.fill(rgba(a, 1.0));
    p.circle(6.0, 4.0, 1.4);
    p.fill(darker(rgba(a, 1.0), 0.75));
    p
}

// ───────────────────────────── crabs ─────────────────────────────

const CRABS: [Rgba; CRAB_SCHEMES] = [
    (0.98, 0.42, 0.32, 1.0),
    (1.0, 0.56, 0.5, 1.0),
    (0.98, 0.6, 0.3, 1.0),
];

fn claw(p: &mut Painter, x: f32, y: f32, dir: f32, open: bool, c: Rgba) {
    // a round pincer: a big bottom jaw and a smaller top one
    let jaw: Vec<Pt> = vec![
        (x - dir * 3.0, y + 1.5),
        (x + dir * 1.0, y - 2.5),
        (x + dir * 5.5, y - 3.0),
        (x + dir * 6.0, y + 0.5),
        (x + dir * 2.0, y + 4.0),
    ];
    soft_shape(p, &jaw, c, darker(c, 0.6), Some(0.6));
    let a: f32 = if open { 0.7 } else { 0.25 };
    let (tx, ty) = (x + dir * 1.5, y - 2.5);
    let top: Vec<Pt> = vec![
        (tx, ty + 1.0),
        (tx + dir * 2.5 * a.cos(), ty - 4.0 * a - 1.0),
        (tx + dir * 6.0, ty - 3.5 * a - 0.5),
        (tx + dir * 4.0, ty + 0.5),
    ];
    soft_shape(p, &top, c, darker(c, 0.6), Some(0.6));
    // little teeth along the jaws and a glossy shine
    for k in 0..3 {
        let x0 = x + dir * (2.2 + k as f32 * 1.2);
        p.circle(x0, y - 2.4, 0.35);
        p.fill(lighter(c, 0.6));
    }
    p.soft(x + dir * 2.0, y + 0.8, 1.6, 0.8, (1.0, 1.0, 1.0, 0.5));
}

/// A jointed crab leg: a thicker upper segment, a knee, and a pointed tip.
fn crab_leg(p: &mut Painter, root: Pt, knee: Pt, foot: Pt, w: f32, c: Rgba) {
    p.taper(&[root, knee], w, w * 0.85, c);
    p.taper(&[knee, foot], w * 0.8, w * 0.25, darker(c, 0.92));
    p.circle(knee.0, knee.1, w * 0.45);
    p.fill(lighter(c, 0.2));
}

/// A chibi crab seen from the front. pose: "walk1", "walk2", "rest",
/// "wave1", "wave2", "up" (claws up, running), "snap", "poke".
pub fn crab(pose: &str, scheme: usize) -> Painter {
    let (w, h) = (CRAB_W, CRAB_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    let c = CRABS[scheme % CRAB_SCHEMES];
    let sh = darker(c, 0.6);
    let cx = w / 2.0;
    let base = h - 1.5;
    let by = base - 8.0;
    // legs: three a side, bent at the knee
    let step = if pose == "walk2" { 1.5 } else { -1.5 };
    for dir in [-1.0f32, 1.0] {
        for k in 0..3 {
            let kk = k as f32;
            let s = if k % 2 == 0 { step } else { -step } * dir;
            let root = (cx + dir * (5.0 + kk * 2.0), by + 2.0);
            let knee = (cx + dir * (10.0 + kk * 2.5), by - 1.0 + kk * 0.8);
            let foot = (cx + dir * (12.0 + kk * 2.8) + s, base);
            crab_leg(&mut p, root, knee, foot, 1.9, darker(c, 0.85));
        }
    }
    // arms and claws
    let (lu, ru, open) = match pose {
        "wave1" => (false, true, true),
        "wave2" => (false, true, false),
        "up" => (true, true, false),
        "snap" => (true, true, true),
        "poke" => (false, true, false),
        _ => (false, false, false),
    };
    for (dir, up) in [(-1.0f32, lu), (1.0, ru)] {
        let (ex, ey) = if up {
            (cx + dir * 14.0, by - 14.0)
        } else if pose == "poke" && dir > 0.0 {
            (cx + dir * 15.0, by - 2.0)
        } else {
            (cx + dir * 13.0, by - 4.0)
        };
        p.spline(&[
            (cx + dir * 7.0, by - 1.0),
            (cx + dir * 11.0, (by + ey) / 2.0),
            (ex, ey + 2.0),
        ]);
        p.stroke(darker(c, 0.85), 2.0, true);
        claw(&mut p, ex, ey, dir, open || (pose == "wave1" && up), c);
    }
    // body: a round shell
    let body = lumpy(cx, by, 10.5, 6.5, 16, 0.02, 41);
    soft_shape(&mut p, &body, c, sh, Some(0.8));
    // bumpy shell: pale freckles and a scalloped rim
    p.blob(&body);
    p.clip();
    for (dx, dy, r) in [
        (-5.5f32, -3.0f32, 0.9f32),
        (-2.5, -4.5, 0.7),
        (2.8, -4.6, 0.75),
        (6.0, -2.6, 0.85),
        (0.2, -5.4, 0.55),
        (-7.8, 0.2, 0.6),
        (8.0, 0.4, 0.6),
    ] {
        p.circle(cx + dx, by + dy, r);
        p.fill(lighter(c, 0.45));
    }
    let rim: Vec<Pt> = (0..7)
        .map(|i| (cx - 7.5 + i as f32 * 2.5, by + 4.2))
        .collect();
    p.scallops(&rim, 1.2, darker(c, 0.75), 0.45);
    p.unclip();
    // eye stalks
    for dir in [-1.0f32, 1.0] {
        let (ex, ey) = (cx + dir * 4.0, by - 10.5);
        p.taper(
            &[(cx + dir * 3.0, by - 5.0), (ex, ey + 2.0)],
            1.8,
            1.3,
            darker(c, 0.85),
        );
        p.circle(ex, ey, 3.2);
        p.fill((1.0, 1.0, 1.0, 1.0));
        if pose == "snap" {
            p.eye_closed(ex, ey + 0.3, 1.8, (0.2, 0.1, 0.1, 1.0));
        } else {
            p.eye_c(ex + dir * 0.3, ey + 0.3, 2.0, (0.45, 0.2, 0.25, 1.0));
        }
    }
    // face
    match pose {
        "up" | "snap" => p.open_mouth(cx, by + 1.0, 1.8),
        _ => {
            p.spline(&[(cx - 2.0, by + 1.0), (cx, by + 2.4), (cx + 2.0, by + 1.0)]);
            p.stroke((0.35, 0.1, 0.1, 1.0), 0.9, true);
        }
    }
    p.blush(cx - 6.5, by + 1.0, 1.7);
    p.blush(cx + 6.5, by + 1.0, 1.7);
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── hermit crab ─────────────────────────────

const SHELL: Rgba = (1.0, 0.84, 0.78, 1.0);
const SHELL_SHADOW: Rgba = (0.78, 0.5, 0.5, 0.85);
const HERMIT: Rgba = (0.98, 0.56, 0.42, 1.0);

/// pose: "walk1", "walk2", "rest", "hide", "peek".
pub fn hermit(pose: &str, facing: f32) -> Painter {
    let (w, h) = (HERMIT_W, HERMIT_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let (sx, sy) = (13.0, base - 9.5);
    let out = matches!(pose, "walk1" | "walk2" | "rest");
    if out {
        // legs and a claw poking out of the shell's mouth
        let step = if pose == "walk2" { 1.5 } else { -1.5 };
        for (k, x) in [19.0f32, 22.0, 25.0].iter().enumerate() {
            let s = if k % 2 == 0 { step } else { -step };
            crab_leg(
                &mut p,
                (x - 2.0, base - 6.0),
                (x + 1.0, base - 4.0),
                (x + 1.5 + s, base),
                1.7,
                darker(HERMIT, 0.85),
            );
        }
        let body: Vec<Pt> = vec![
            (18.0, base - 10.0),
            (24.0, base - 11.0),
            (27.0, base - 7.0),
            (22.0, base - 4.0),
            (17.0, base - 5.0),
        ];
        soft_shape(&mut p, &body, HERMIT, darker(HERMIT, 0.6), Some(0.6));
        claw(&mut p, 27.0, base - 6.5, 1.0, false, HERMIT);
    }
    // the spiral shell
    let shell: Vec<Pt> = vec![
        (sx - 10.0, base - 2.0),
        (sx - 11.5, base - 10.0),
        (sx - 6.0, base - 18.0),
        (sx + 2.0, base - 20.0),
        (sx + 8.0, base - 15.0),
        (sx + 9.0, base - 6.0),
        (sx + 4.0, base - 1.0),
    ];
    soft_shape(&mut p, &shell, SHELL, SHELL_SHADOW, Some(0.8));
    // ridges and zigzag stripes following the whorl
    p.blob(&shell);
    p.clip();
    for k in 0..6 {
        let a = -2.6 + k as f32 * 0.55;
        p.spline(&[
            (sx + a.cos() * 3.0, sy + a.sin() * 3.0),
            (sx + (a + 0.25).cos() * 7.0, sy + (a + 0.25).sin() * 7.0),
            (sx + (a + 0.45).cos() * 13.0, sy + (a + 0.45).sin() * 13.0),
        ]);
    }
    p.stroke((0.85, 0.58, 0.56, 0.6), 0.55, true);
    for k in 0..5 {
        let x = sx - 8.0 + k as f32 * 3.4;
        p.move_to(x, base - 3.0);
        p.line_to(x + 1.2, base - 5.0);
        p.line_to(x + 2.4, base - 3.0);
    }
    p.stroke((0.92, 0.55, 0.5, 0.55), 0.6, true);
    p.unclip();
    p.spline(&[
        (sx + 4.0, sy + 6.0),
        (sx + 6.5, sy - 2.0),
        (sx + 1.0, sy - 7.5),
        (sx - 5.5, sy - 3.0),
        (sx - 3.0, sy + 3.0),
        (sx + 1.5, sy + 0.5),
        (sx, sy - 2.5),
    ]);
    p.stroke((0.8, 0.5, 0.5, 1.0), 1.0, true);
    for (dx, dy) in [(-7.0f32, -12.0f32), (-2.0, -16.0), (4.0, -14.0)] {
        p.circle(sx + dx, base + dy, 1.0);
        p.fill((0.95, 0.6, 0.62, 1.0));
    }
    // the shell's mouth
    p.ellipse(sx + 7.0, base - 5.0, 3.0, 4.5);
    p.fill_shader(linear(
        sx + 4.0,
        0.0,
        sx + 10.0,
        0.0,
        &[
            (0.0, (0.3, 0.14, 0.18, 1.0)),
            (1.0, (0.85, 0.55, 0.55, 1.0)),
        ],
    ));
    p.ellipse(sx + 7.0, base - 5.0, 3.0, 4.5);
    p.stroke((1.0, 0.92, 0.88, 0.9), 0.7, true);
    if out || pose == "peek" {
        let peek = pose == "peek";
        for k in [0.0f32, 1.0] {
            let (ex, ey) = if peek {
                (sx + 7.0 + k * 3.0, base - 9.0 - k * 0.6)
            } else {
                (22.0 + k * 3.5, base - 15.0 - k * 0.6)
            };
            let root = if peek {
                (sx + 7.0 + k * 1.5, base - 6.0)
            } else {
                (21.0 + k * 2.5, base - 10.0)
            };
            p.taper(&[root, (ex, ey + 1.5)], 1.4, 1.0, darker(HERMIT, 0.85));
            p.circle(ex, ey, 2.2);
            p.fill((1.0, 1.0, 1.0, 1.0));
            p.eye_c(ex + 0.3, ey + 0.2, 1.4, (0.45, 0.2, 0.25, 1.0));
        }
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── seagull ─────────────────────────────

const GULL: Rgba = (0.99, 0.99, 0.98, 1.0);
const GULL_SHADOW: Rgba = (0.66, 0.72, 0.8, 0.85);
const GULL_WING: Rgba = (0.72, 0.77, 0.84, 1.0);
const BEAK: Rgba = (1.0, 0.8, 0.25, 1.0);

/// pose: "perch", "blink", "squawk", "fly1", "fly2"; look -1/0/1 turns the head.
pub fn gull(pose: &str, look: i32) -> Painter {
    let (w, h) = (GULL_W, GULL_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    let cx = w / 2.0;
    let base = h - 1.5;
    let fly = pose.starts_with("fly");
    if fly {
        let up = pose == "fly1";
        for dir in [-1.0f32, 1.0] {
            let tip_y = if up { 4.0 } else { base - 10.0 };
            let wing: Vec<Pt> = vec![
                (cx + dir * 5.0, base - 18.0),
                (cx + dir * 13.0, (tip_y + base - 18.0) / 2.0 - 3.0),
                (cx + dir * 20.0, tip_y),
                (cx + dir * 15.0, tip_y + 4.0),
                (cx + dir * 6.0, base - 11.0),
            ];
            soft_shape(&mut p, &wing, GULL_WING, GULL_SHADOW, Some(0.7));
            p.blob(&wing);
            p.clip();
            // dark primaries with a white mirror spot, and covert rows
            let root = (cx + dir * 6.0, base - 15.0);
            for k in 0..3 {
                let t = (cx + dir * (20.0 - k as f32 * 2.0), tip_y + k as f32 * 1.6);
                p.taper(
                    &[((root.0 + t.0) * 0.5 + dir * 3.0, (root.1 + t.1) * 0.5), t],
                    2.6,
                    0.8,
                    (0.25, 0.27, 0.32, 1.0),
                );
            }
            p.circle(cx + dir * 17.5, tip_y + 1.2, 0.7);
            p.fill((1.0, 1.0, 1.0, 0.9));
            let mid = (tip_y + base - 18.0) / 2.0;
            p.scallops(
                &[
                    (cx + dir * 7.0, base - 15.0),
                    (cx + dir * 9.5, mid + 3.0),
                    (cx + dir * 12.0, mid),
                ],
                1.3,
                (0.9, 0.93, 0.97, 0.7),
                0.45,
            );
            p.unclip();
        }
    }
    // body
    let body: Vec<Pt> = vec![
        (cx - 10.0, base - 17.0),
        (cx, base - 22.0),
        (cx + 10.0, base - 17.0),
        (cx + 11.0, base - 7.0),
        (cx + 5.0, base - 2.5),
        (cx - 5.0, base - 2.5),
        (cx - 11.0, base - 7.0),
    ];
    soft_shape(&mut p, &body, GULL, GULL_SHADOW, Some(0.8));
    p.blob(&body);
    p.clip();
    for row in 0..3 {
        let y = base - 14.0 + row as f32 * 3.4;
        let pts: Vec<Pt> = (0..4)
            .map(|i| (cx - 4.5 + i as f32 * 3.0 + (row % 2) as f32 * 1.5, y))
            .collect();
        p.scallops(&pts, 1.2, (0.8, 0.85, 0.92, 0.55), 0.4);
    }
    p.unclip();
    if !fly {
        let ruffle = pose == "squawk";
        for dir in [-1.0f32, 1.0] {
            let out = if ruffle { 3.0 } else { 0.0 };
            let wing: Vec<Pt> = vec![
                (cx + dir * 8.0, base - 17.0),
                (cx + dir * (12.5 + out), base - 10.0),
                (cx + dir * (11.0 + out * 0.5), base - 2.0),
                (cx + dir * 6.5, base - 5.5),
            ];
            soft_shape(&mut p, &wing, GULL_WING, GULL_SHADOW, Some(0.7));
            p.blob(&wing);
            p.clip();
            p.scallops(
                &[
                    (cx + dir * 9.0, base - 15.0),
                    (cx + dir * (10.5 + out * 0.5), base - 12.0),
                    (cx + dir * (11.0 + out * 0.6), base - 9.0),
                ],
                1.3,
                (0.9, 0.93, 0.97, 0.75),
                0.45,
            );
            for k in 0..3 {
                let x = cx + dir * (8.0 + k as f32 * 1.4 + out * 0.4);
                p.move_to(x, base - 9.0 + k as f32 * 0.6);
                p.line_to(x + dir * 0.6, base - 3.5);
            }
            p.stroke((0.5, 0.55, 0.62, 0.5), 0.4, true);
            p.unclip();
            p.blob(&[
                (cx + dir * (11.0 + out * 0.5), base - 2.0),
                (cx + dir * (12.5 + out), base - 5.0),
                (cx + dir * 9.0, base - 4.0),
            ]);
            p.fill((0.25, 0.27, 0.32, 1.0));
            p.circle(cx + dir * (11.0 + out * 0.6), base - 3.6, 0.5);
            p.fill((1.0, 1.0, 1.0, 0.9));
        }
    }
    // feet
    for dx in [-3.5f32, 3.5] {
        p.spline(&[(cx + dx, base - 3.0), (cx + dx, base - 0.5)]);
        p.stroke((1.0, 0.62, 0.35, 1.0), 1.6, true);
        p.blob(&[
            (cx + dx - 2.2, base - 0.1),
            (cx + dx - 1.1, base + 0.3),
            (cx + dx, base - 0.1),
            (cx + dx + 1.1, base + 0.3),
            (cx + dx + 2.2, base - 0.1),
            (cx + dx, base - 1.6),
        ]);
        p.fill((1.0, 0.62, 0.35, 1.0));
        for k in [-1.0f32, 1.0] {
            p.move_to(cx + dx, base - 1.2);
            p.line_to(cx + dx + k * 1.2, base);
        }
        p.stroke((0.85, 0.45, 0.25, 0.7), 0.3, true);
    }
    // head
    let lk = look as f32;
    let (hx, hy) = (cx + lk * 2.0, base - 26.0);
    p.tuft(hx - 1.0, hy - 8.0, -1.9, 2.8, 2.2, -0.3, GULL);
    p.tuft(hx + 1.0, hy - 8.2, -1.4, 2.2, 1.8, 0.3, GULL);
    let head = lumpy(hx, hy, 9.5, 8.5, 16, 0.02, 51);
    soft_shape(&mut p, &head, GULL, GULL_SHADOW, Some(0.8));
    let fx = hx + lk * 2.5;
    for dir in [-1.0f32, 1.0] {
        let ex = fx + dir * 4.2;
        if pose == "blink" {
            p.eye_closed(ex, hy - 0.5, 2.0, (0.25, 0.25, 0.3, 1.0));
        } else {
            p.eye_c(ex, hy - 1.0, 2.1, (0.75, 0.6, 0.25, 1.0));
        }
    }
    p.blush(fx - 6.5, hy + 2.5, 1.5);
    p.blush(fx + 6.5, hy + 2.5, 1.5);
    // beak (open when squawking), with the red spot
    let bx = fx + lk * 3.0;
    if pose == "squawk" {
        p.blob(&[
            (bx - 3.0, hy + 1.5),
            (bx + 3.0, hy + 1.5),
            (bx + lk * 1.5, hy + 4.0),
        ]);
        p.fill(BEAK);
        p.blob(&[
            (bx - 2.5, hy + 5.5),
            (bx + 2.5, hy + 5.5),
            (bx + lk * 1.5, hy + 8.5),
        ]);
        p.fill(BEAK);
        p.ellipse(bx, hy + 4.8, 2.0, 1.2);
        p.fill((0.45, 0.15, 0.2, 1.0));
    } else {
        p.blob(&[
            (bx - 2.8, hy + 1.8),
            (bx + 2.8, hy + 1.8),
            (bx + lk * 2.5, hy + 6.5),
        ]);
        p.fill(BEAK);
        p.circle(bx + lk * 1.2, hy + 4.8, 0.8);
        p.fill((0.95, 0.3, 0.3, 1.0));
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── turtle hatchlings ─────────────────────────────

const TURTLE: Rgba = (0.42, 0.66, 0.5, 1.0);
const TURTLE_SKIN: Rgba = (0.58, 0.8, 0.62, 1.0);

/// pose: "walk1", "walk2", "swim1", "swim2".
pub fn hatchling(pose: &str, facing: f32) -> Painter {
    let (w, h) = (HATCH_W, HATCH_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let swim = pose.starts_with("swim");
    let a = if pose.ends_with('1') { 1.0 } else { -1.0 };
    // flippers
    for (x, k) in [(6.0f32, -1.0f32), (15.0, 1.0)] {
        let tip = if swim {
            (x + 4.0 * k + a * 2.0, base - 3.0 - a * 1.5)
        } else {
            (x + a * k * 2.0, base)
        };
        p.taper(&[(x, base - 4.0), tip], 3.2, 1.6, TURTLE_SKIN);
        p.circle((x + tip.0) * 0.5, (base - 4.0 + tip.1) * 0.5, 0.45);
        p.fill(darker(TURTLE_SKIN, 0.8));
    }
    // head
    let head = lumpy(19.5, base - 7.0, 4.2, 3.6, 12, 0.02, 61);
    shape(
        &mut p,
        &head,
        TURTLE_SKIN,
        darker(TURTLE_SKIN, 0.65),
        Some(0.6),
    );
    for (x, y) in [(18.2f32, -9.2f32), (17.5, -6.8)] {
        p.circle(x, base + y, 0.45);
        p.fill(darker(TURTLE_SKIN, 0.8));
    }
    p.eye_c(20.5, base - 7.8, 1.7, (0.35, 0.3, 0.2, 1.0));
    p.blush(22.0, base - 5.6, 0.9);
    p.spline(&[(21.8, base - 5.2), (22.8, base - 4.8), (23.4, base - 5.5)]);
    p.stroke((0.25, 0.4, 0.28, 0.9), 0.4, true);
    // shell
    let shell: Vec<Pt> = vec![
        (2.0, base - 3.0),
        (5.0, base - 10.0),
        (11.0, base - 12.0),
        (16.5, base - 9.0),
        (17.0, base - 3.0),
    ];
    soft_shape(&mut p, &shell, TURTLE, darker(TURTLE, 0.6), Some(0.7));
    // scutes: hexagon plates with pale centres, and a rim of little plates
    p.blob(&shell);
    p.clip();
    for (x, y, r) in [
        (7.0f32, -7.0f32, 2.2f32),
        (11.5, -8.6, 2.2),
        (14.8, -5.6, 1.9),
        (10.0, -4.4, 1.9),
        (4.6, -4.4, 1.7),
    ] {
        p.new_sub();
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU + 0.5;
            p.line_to(x + a.cos() * r, base + y + a.sin() * r * 0.85);
        }
        p.close();
        p.stroke(darker(TURTLE, 0.65), 0.45, true);
        p.circle(x, base + y, r * 0.45);
        p.fill((0.62, 0.84, 0.62, 0.7));
    }
    p.unclip();
    p.spline(&[(2.5, base - 3.0), (9.0, base - 2.2), (16.8, base - 3.0)]);
    p.stroke((0.82, 0.9, 0.62, 0.9), 0.9, true);
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── sea otter ─────────────────────────────

const OTTER: Rgba = (0.62, 0.44, 0.32, 1.0);
const OTTER_SHADOW: Rgba = (0.38, 0.24, 0.16, 0.85);
const OTTER_FACE: Rgba = (0.95, 0.88, 0.78, 1.0);

/// Floating on its back. pose: "float", "tap" (cracking a shell on its
/// tummy), "paws" (both paws up), "spin" (rolled over).
pub fn otter(pose: &str) -> Painter {
    let (w, h) = (OTTER_W, OTTER_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    let wl = h - 9.0; // its waterline
    if pose == "spin" {
        let back = lumpy(27.0, wl, 19.0, 6.0, 16, 0.03, 71);
        soft_shape(&mut p, &back, OTTER, OTTER_SHADOW, Some(0.8));
        let head = lumpy(46.0, wl - 2.0, 7.0, 6.0, 14, 0.02, 72);
        soft_shape(&mut p, &head, OTTER, OTTER_SHADOW, Some(0.8));
        p.eye_closed(48.0, wl - 3.0, 1.8, (0.25, 0.15, 0.1, 1.0));
        p.ink(INK_SOFT);
        return p;
    }
    // tail and feet sticking up on the left
    p.taper(
        &[(14.0, wl - 1.0), (6.0, wl - 3.0), (2.5, wl - 6.0)],
        5.5,
        3.0,
        OTTER,
    );
    for (x, k) in [(10.0f32, 0.0f32), (14.5, 1.0)] {
        let foot = lumpy(x, wl - 7.0 - k, 2.4, 3.2, 10, 0.03, 73 + k as u64);
        soft_shape(&mut p, &foot, darker(OTTER, 0.9), OTTER_SHADOW, Some(0.6));
        for d in [-0.8f32, 0.8] {
            p.move_to(x + d, wl - 9.6 - k);
            p.line_to(x + d * 0.8, wl - 8.2 - k);
        }
        p.stroke((0.3, 0.18, 0.12, 0.6), 0.35, true);
    }
    // body
    let body = lumpy(26.0, wl - 1.0, 15.5, 6.5, 18, 0.02, 75);
    soft_shape(&mut p, &body, OTTER, OTTER_SHADOW, Some(0.8));
    p.blob(&body);
    p.clip();
    p.fur_patch(
        24.0,
        wl,
        13.0,
        4.0,
        0.15,
        18,
        2.6,
        (0.42, 0.28, 0.18, 0.45),
        8,
    );
    p.unclip();
    p.ellipse(26.0, wl - 3.5, 11.0, 3.6);
    p.fill(darker(OTTER_FACE, 0.95));
    p.ellipse(26.0, wl - 3.5, 11.0, 3.6);
    p.clip();
    p.fur_patch(
        26.0,
        wl - 3.5,
        10.0,
        2.8,
        0.1,
        12,
        2.0,
        (0.8, 0.7, 0.58, 0.5),
        9,
    );
    p.unclip();
    // head, face up
    let (hx, hy) = (44.0, wl - 6.0);
    let head = lumpy(hx, hy, 8.0, 7.0, 16, 0.02, 76);
    soft_shape(&mut p, &head, OTTER, OTTER_SHADOW, Some(0.8));
    for sgn in [-1.0f32, 1.0] {
        p.tuft(
            hx + sgn * 6.4,
            hy + 2.0,
            if sgn > 0.0 { 0.5 } else { PI - 0.5 },
            2.2,
            2.2,
            0.3 * sgn,
            OTTER_FACE,
        );
    }
    p.ellipse(hx + 0.5, hy + 0.5, 6.0, 4.6);
    p.fill(OTTER_FACE);
    // little round ears
    for sgn in [-1.0f32, 1.0] {
        p.circle(hx + sgn * 6.0, hy - 4.6, 1.5);
        p.fill(darker(OTTER, 0.85));
    }
    for dx in [-2.8f32, 2.8] {
        if pose == "paws" {
            p.eye_closed(hx + dx, hy - 1.0, 1.6, (0.25, 0.15, 0.1, 1.0));
        } else {
            p.eye_c(hx + dx, hy - 1.0, 1.6, (0.5, 0.3, 0.2, 1.0));
        }
    }
    p.nose(hx, hy + 1.5, 1.3, (0.2, 0.12, 0.1, 1.0));
    p.cat_mouth(hx, hy + 2.3, 1.1, (0.3, 0.18, 0.12, 1.0));
    p.blush(hx - 4.8, hy + 2.0, 1.3);
    p.blush(hx + 4.8, hy + 2.0, 1.3);
    for side in [-1.0f32, 1.0] {
        p.whiskers(
            hx + side * 2.6,
            hy + 2.2,
            5.0,
            side,
            (0.35, 0.25, 0.2, 0.55),
        );
        for (dx, dy) in [(1.8f32, 2.4f32), (2.6, 2.0), (2.2, 3.0)] {
            p.circle(hx + side * dx, hy + dy, 0.22);
            p.fill((0.45, 0.32, 0.25, 0.7));
        }
    }
    // paws (and the shell)
    let (py, shell) = match pose {
        "tap" => (wl - 13.0, true),
        "paws" => (wl - 15.0, false),
        _ => (wl - 9.0, true),
    };
    if shell {
        let sy = if pose == "tap" { wl - 15.5 } else { wl - 10.5 };
        p.new_sub();
        p.move_to(29.0, sy + 1.5);
        p.arc(32.0, sy + 1.5, 3.0, PI, TAU);
        p.close();
        p.fill((1.0, 0.82, 0.75, 1.0));
    }
    for x in [29.0f32, 35.0] {
        p.taper(
            &[(x, wl - 6.0), (x + 0.5, py)],
            3.2,
            2.8,
            darker(OTTER, 0.9),
        );
        p.circle(x + 0.5, py, 2.0);
        p.fill(darker(OTTER, 0.8));
        for d in [-0.7f32, 0.7] {
            p.move_to(x + 0.5 + d, py - 1.8);
            p.line_to(x + 0.5 + d * 0.8, py - 0.6);
        }
        p.stroke((0.3, 0.18, 0.12, 0.6), 0.35, true);
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── seal pup ─────────────────────────────

const SEAL: Rgba = (0.97, 0.97, 0.98, 1.0);
const SEAL_SHADOW: Rgba = (0.66, 0.74, 0.84, 0.85);
const FLIPPER: Rgba = (0.82, 0.86, 0.92, 1.0);

/// A fluffy white seal pup. pose: "rest", "hop1", "hop2", "nap", "roll",
/// "clap1", "clap2".
pub fn seal(pose: &str, facing: f32) -> Painter {
    let (w, h) = (SEAL_W, SEAL_H);
    let mut p = Painter::hires((w * S_BEACH) as u32, (h * S_BEACH) as u32);
    p.scale(S_BEACH, S_BEACH);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    if pose == "roll" {
        // on its back, tummy up, flippers waving
        let body = lumpy(26.0, base - 7.0, 18.0, 7.0, 18, 0.03, 81);
        soft_shape(&mut p, &body, SEAL, SEAL_SHADOW, Some(0.8));
        for x in [20.0f32, 30.0] {
            p.taper(
                &[(x, base - 12.0), (x - 2.0, base - 18.0)],
                4.0,
                2.4,
                FLIPPER,
            );
        }
        p.taper(&[(9.0, base - 6.0), (3.0, base - 10.0)], 4.0, 3.0, FLIPPER);
        let head = lumpy(42.0, base - 9.0, 9.0, 8.0, 16, 0.02, 82);
        soft_shape(&mut p, &head, SEAL, SEAL_SHADOW, Some(0.8));
        p.eye_closed(40.0, base - 10.0, 2.0, (0.2, 0.2, 0.25, 1.0));
        p.eye_closed(46.0, base - 10.0, 2.0, (0.2, 0.2, 0.25, 1.0));
        p.open_mouth(43.0, base - 6.0, 1.6);
        p.blush(37.5, base - 7.0, 1.6);
        p.blush(48.5, base - 7.0, 1.6);
        p.ink(INK_SOFT);
        return p;
    }
    let arch = match pose {
        "hop1" => 3.0,
        "clap1" | "clap2" => 2.0,
        _ => 0.0,
    };
    let lift = if matches!(pose, "clap1" | "clap2" | "rest") {
        4.0
    } else {
        0.0
    };
    // tail flippers
    p.taper(
        &[(10.0, base - 3.0), (3.0, base - 4.0 - arch)],
        4.5,
        3.2,
        FLIPPER,
    );
    // body: a fluffy teardrop
    let body: Vec<Pt> = vec![
        (6.0, base - 2.5),
        (12.0, base - 9.0 - arch),
        (24.0, base - 14.0 - arch - lift * 0.5),
        (36.0, base - 13.0 - lift),
        (40.0, base - 4.0),
        (30.0, base - 0.5),
        (14.0, base - 0.5),
    ];
    soft_shape(&mut p, &body, SEAL, SEAL_SHADOW, Some(0.8));
    // fluffy fur texture and a few fluff tufts along the back
    p.blob(&body);
    p.clip();
    p.fur_patch(
        22.0,
        base - 7.0,
        13.0,
        5.0,
        0.2,
        22,
        2.6,
        (0.72, 0.78, 0.88, 0.55),
        12,
    );
    p.unclip();

    // head
    let nap = pose == "nap";
    let (hx, hy) = if nap {
        (42.0, base - 8.0)
    } else {
        (41.0, base - 14.0 - lift)
    };
    let head = lumpy(hx, hy, 9.5, 8.5, 16, 0.02, 83);
    soft_shape(&mut p, &head, SEAL, SEAL_SHADOW, Some(0.8));
    p.ellipse(hx + 1.0, hy + 3.0, 4.6, 2.8);
    p.fill((1.0, 1.0, 1.0, 0.85));
    // front flippers
    match pose {
        "clap1" => {
            p.taper(
                &[(33.0, base - 8.0), (37.0, base - 16.0)],
                4.0,
                2.6,
                FLIPPER,
            );
            p.taper(
                &[(36.0, base - 7.0), (38.5, base - 16.5)],
                4.0,
                2.6,
                FLIPPER,
            );
        }
        "clap2" => {
            p.taper(
                &[(33.0, base - 8.0), (30.0, base - 15.0)],
                4.0,
                2.6,
                FLIPPER,
            );
            p.taper(
                &[(36.0, base - 7.0), (42.0, base - 13.0)],
                4.0,
                2.6,
                FLIPPER,
            );
        }
        _ => {
            p.taper(&[(32.0, base - 5.0), (35.0, base - 0.5)], 4.2, 3.0, FLIPPER);
            // tiny claws
            for k in 0..3 {
                p.move_to(34.0 + k as f32 * 0.7, base - 1.6);
                p.line_to(34.3 + k as f32 * 0.7, base - 0.6);
            }
            p.stroke((0.5, 0.55, 0.65, 0.8), 0.3, true);
        }
    }
    // face
    for dx in [-3.5f32, 3.5] {
        if nap {
            p.spline(&[
                (hx + dx - 2.0, hy - 1.0),
                (hx + dx, hy + 0.2),
                (hx + dx + 2.0, hy - 1.0),
            ]);
            p.stroke((0.2, 0.2, 0.25, 1.0), 0.9, true);
        } else if pose.starts_with("clap") {
            p.eye_closed(hx + dx, hy - 1.5, 2.0, (0.2, 0.2, 0.25, 1.0));
        } else {
            p.eye_c(hx + dx, hy - 1.5, 2.6, (0.35, 0.4, 0.55, 1.0));
        }
    }
    p.nose(hx + 1.0, hy + 2.1, 1.5, (0.2, 0.15, 0.18, 1.0));
    for side in [-1.0f32, 1.0] {
        for (dx, dy) in [(2.0f32, 3.0f32), (3.0, 2.6), (2.6, 3.8), (3.6, 3.4)] {
            p.circle(hx + 1.0 + side * dx, hy + dy, 0.25);
            p.fill((0.55, 0.6, 0.7, 0.8));
        }
    }
    if pose.starts_with("clap") {
        p.open_mouth(hx + 1.0, hy + 3.6, 1.8);
    } else {
        p.cat_mouth(hx + 1.0, hy + 3.0, 1.3, (0.3, 0.25, 0.3, 1.0));
    }
    for side in [-1.0f32, 1.0] {
        for k in [0.0f32, 1.2] {
            p.spline(&[
                (hx + 1.0 + side * 3.0, hy + 2.5 + k),
                (hx + 1.0 + side * 7.5, hy + 2.0 + k * 1.5),
            ]);
        }
    }
    p.stroke((0.55, 0.6, 0.68, 0.8), 0.5, true);
    p.blush(hx - 6.0, hy + 2.5, 1.7);
    p.blush(hx + 7.0, hy + 2.5, 1.7);
    p.ink(INK_SOFT);
    p
}
