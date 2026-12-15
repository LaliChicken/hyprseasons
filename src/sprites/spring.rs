//! Spring sprites: sakura petals and blossoms, a little garden, paper lanterns,
//! and the spring folk (butterflies, a bumblebee, a duck family, a kitten and a
//! shiba inu).

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, Src, bbox, darker, linear, lumpy};
use crate::util::Rng;
use std::f32::consts::{PI, TAU};

pub const KITTY_S: f32 = 1.2 * CRITTER_SCALE;
pub const SHIBA_S: f32 = 1.25 * CRITTER_SCALE;
pub const S_BFLY: f32 = CRITTER_SCALE;
pub const S_BEE: f32 = CRITTER_SCALE;
pub const S_SDUCK: f32 = CRITTER_SCALE;
/// Unscaled canvas sizes; feet sit 1.5 px above the bottom.
pub const SHIBA_W: f32 = 50.0;
pub const SHIBA_H: f32 = 40.0;
pub const KIT_H: f32 = 32.0;
pub const PETALS: usize = 3;
type Rgb = (f32, f32, f32);

/// (upper wing, lower wing) for each butterfly scheme.
pub const BUTTERFLY_COLORS: [(Rgb, Rgb); 3] = [
    ((1.0, 0.72, 0.84), (0.98, 0.5, 0.68)),
    ((0.72, 0.84, 1.0), (0.5, 0.62, 0.98)),
    ((1.0, 0.9, 0.55), (1.0, 0.7, 0.3)),
];
pub const LANTERNS: [(f32, f32, f32); 4] = [
    (1.0, 0.62, 0.7),
    (1.0, 0.78, 0.6),
    (1.0, 0.92, 0.75),
    (0.98, 0.7, 0.82),
];

/// Like `shape`, with the soft critter shading.
fn soft_shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let bb = bbox(pts);
    let outline = line.map(|w| (darker(base, 0.6), w));
    p.soft_shaded(&|p: &mut Painter| p.blob(pts), base, shadow, outline, bb);
}

/// Fill a blob with shading and a soft outline in a darker tint.
fn shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let bb = bbox(pts);
    let outline = line.map(|w| (darker(base, 0.6), w));
    p.shaded(&|p: &mut Painter| p.blob(pts), base, shadow, outline, bb);
}

fn tint(c: (f32, f32, f32)) -> Rgba {
    (c.0, c.1, c.2, 1.0)
}

// ───────────────────────────── petals & blossoms ─────────────────────────────

/// One petal outline, pointing up (notched tip), length s, centred on (0, 0).
fn petal_outline(shape: usize, s: f32) -> Vec<Pt> {
    let (w, notch) = match shape {
        0 => (0.36, 0.1),  // classic sakura petal with a notch
        1 => (0.44, 0.04), // round
        _ => (0.26, 0.12), // slim
    };
    vec![
        (0.0, s * 0.5),
        (s * w * 0.6, s * 0.3),
        (s * w, -s * 0.05),
        (s * w * 0.75, -s * 0.38),
        (s * 0.08, -s * 0.48),
        (0.0, -s * (0.48 - notch)),
        (-s * 0.08, -s * 0.48),
        (-s * w * 0.75, -s * 0.38),
        (-s * w, -s * 0.05),
        (-s * w * 0.6, s * 0.3),
    ]
}

pub fn draw_petal(p: &mut Painter, shape: usize, c: (f32, f32, f32), s: f32) {
    let pts = petal_outline(shape, s);
    p.blob(&pts);
    p.fill_shader(linear(
        0.0,
        s * 0.5,
        0.0,
        -s * 0.5,
        &[
            (0.0, (c.0 * 0.92, c.1 * 0.7, c.2 * 0.78, 1.0)),
            (0.55, tint(c)),
            (
                1.0,
                (
                    (c.0 + 0.06).min(1.0),
                    (c.1 + 0.12).min(1.0),
                    (c.2 + 0.1).min(1.0),
                    1.0,
                ),
            ),
        ],
    ));
    // a faint vein and a soft blush at the base
    p.spline(&[(0.0, s * 0.42), (0.0, s * 0.05), (0.0, -s * 0.3)]);
    p.stroke((1.0, 1.0, 1.0, 0.35), (s * 0.04).max(0.5), true);
    p.soft(0.0, s * 0.32, s * 0.16, s * 0.12, (0.95, 0.45, 0.6, 0.45));
    p.blob(&pts);
    p.stroke(
        (c.0 * 0.85, c.1 * 0.6, c.2 * 0.7, 0.55),
        (s * 0.035).max(0.5),
        true,
    );
}

pub fn petal(shape: usize, c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(24, 24);
    p.translate(12.0, 12.0);
    draw_petal(&mut p, shape, c, 20.0);
    p.ink(INK * 0.7);
    p
}

/// A whole five-petal sakura blossom.
pub fn draw_blossom(p: &mut Painter, c: (f32, f32, f32), s: f32) {
    for k in 0..5 {
        p.save();
        p.rotate(k as f32 / 5.0 * TAU);
        p.translate(0.0, -s * 0.24);
        draw_petal(p, 0, c, s * 0.5);
        p.restore();
    }
    p.soft(0.0, 0.0, s * 0.18, s * 0.18, (0.95, 0.35, 0.5, 0.8));
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU;
        p.move_to(0.0, 0.0);
        p.line_to(a.cos() * s * 0.17, a.sin() * s * 0.17);
        p.stroke((0.95, 0.4, 0.55, 0.9), (s * 0.03).max(0.5), true);
        p.circle(a.cos() * s * 0.18, a.sin() * s * 0.18, (s * 0.035).max(0.6));
        p.fill((1.0, 0.85, 0.4, 1.0));
    }
}

pub fn blossom(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(30, 30);
    p.translate(15.0, 15.0);
    draw_blossom(&mut p, c, 26.0);
    p.ink(INK * 0.7);
    p
}

/// A seamless tile of overlapping petals used to fill petal piles.
pub fn petal_litter(colors: &[(f32, f32, f32)]) -> Painter {
    let (w, h) = (192.0, 96.0);
    let mut p = Painter::new(w as u32, h as u32);
    p.paint_all(Src::Solid((0.93, 0.74, 0.8, 1.0)));
    let mut rng = Rng::new(11);
    for i in 0..230 {
        let (x, y) = (rng.range(0.0, w), rng.range(0.0, h));
        let rot = rng.range(0.0, TAU);
        let col = colors[rng.below(colors.len())];
        let sz = rng.range(9.0, 14.0);
        let shape = rng.below(PETALS);
        let whole = i % 23 == 0;
        for ox in [-w, 0.0, w] {
            for oy in [-h, 0.0, h] {
                if x + ox > -12.0 && x + ox < w + 12.0 && y + oy > -12.0 && y + oy < h + 12.0 {
                    p.save();
                    p.translate(x + ox, y + oy);
                    p.rotate(rot);
                    if whole {
                        draw_blossom(&mut p, col, sz * 1.5);
                    } else {
                        draw_petal(&mut p, shape, col, sz);
                    }
                    p.restore();
                }
            }
        }
    }
    p
}

pub fn heart(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(16, 15);
    let pts: Vec<Pt> = vec![
        (8.0, 13.5),
        (2.0, 8.0),
        (1.2, 4.0),
        (4.2, 1.4),
        (8.0, 4.0),
        (11.8, 1.4),
        (14.8, 4.0),
        (14.0, 8.0),
    ];
    shape(
        &mut p,
        &pts,
        tint(c),
        (c.0 * 0.6, c.1 * 0.3, c.2 * 0.4, 0.8),
        Some(0.7),
    );
    p.soft(5.0, 4.5, 1.8, 1.2, (1.0, 1.0, 1.0, 0.8));
    p.ink(INK);
    p
}

/// A heart made of gathered petals (the circle-gesture toy).
pub fn petal_heart(colors: &[(f32, f32, f32)]) -> Painter {
    let mut p = Painter::new(64, 60);
    let heart = |t: f32| {
        // classic parametric heart, scaled into the canvas
        let x = 16.0 * t.sin().powi(3);
        let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        (32.0 + x * 1.85, 27.0 - y * 1.85)
    };
    let outline: Vec<Pt> = (0..48).map(|i| heart(i as f32 / 48.0 * TAU)).collect();
    p.soft(32.0, 30.0, 34.0, 32.0, (1.0, 0.7, 0.82, 0.55));
    p.blob(&outline);
    p.fill((1.0, 0.8, 0.87, 1.0));
    let mut rng = Rng::new(5);
    for i in 0..70 {
        // scatter petals inside the heart, denser toward the middle
        let (x, y) = loop {
            let (x, y) = (rng.range(6.0, 58.0), rng.range(4.0, 56.0));
            let inside = {
                let (u, v) = ((x - 32.0) / 30.0, (27.0 - y) / 28.0 + 0.1);
                (u * u + v * v - 1.0).powi(3) - u * u * v.powi(3) < 0.0
            };
            if inside {
                break (x, y);
            }
        };
        p.save();
        p.translate(x, y);
        p.rotate(rng.range(0.0, TAU));
        let c = colors[i % colors.len()];
        draw_petal(&mut p, rng.below(PETALS), c, rng.range(8.0, 12.0));
        p.restore();
    }
    p.blob(&outline);
    p.stroke((0.95, 0.5, 0.65, 0.8), 1.2, true);
    p.soft(22.0, 16.0, 7.0, 4.0, (1.0, 1.0, 1.0, 0.6));
    p
}

// ───────────────────────────── garden ─────────────────────────────

pub const FLOWER_W: f32 = 22.0;
pub const FLOWER_H: f32 = 34.0;
pub const TULIP_COLORS: [(f32, f32, f32); 3] =
    [(1.0, 0.55, 0.7), (1.0, 0.85, 0.35), (0.95, 0.35, 0.38)];

fn stem_and_leaves(p: &mut Painter, top: f32, base: f32, lean: f32) {
    let green = (0.42, 0.72, 0.4, 1.0);
    p.taper(
        &[
            (11.0, base),
            (11.0 + lean * 0.5, (top + base) / 2.0),
            (11.0 + lean, top),
        ],
        2.2,
        1.6,
        green,
    );
    for (sgn, y) in [(-1.0f32, base - 4.0), (1.0, base - 8.0)] {
        if y < top + 2.0 {
            continue;
        }
        let leaf: Vec<Pt> = vec![
            (11.0, y),
            (11.0 + sgn * 4.0, y - 3.0),
            (11.0 + sgn * 7.5, y - 6.5),
            (11.0 + sgn * 3.0, y - 1.5),
        ];
        shape(
            p,
            &leaf,
            (0.5, 0.8, 0.45, 1.0),
            (0.2, 0.45, 0.2, 0.7),
            Some(0.6),
        );
    }
}

/// kind: 0..3 tulips (colour), 3 daisy, 4 bluebell. stage: 0 sprout, 1 bud, 2 bloom.
pub fn flower(kind: usize, stage: usize) -> Painter {
    let mut p = Painter::new(FLOWER_W as u32, FLOWER_H as u32);
    let base = FLOWER_H - 1.0;
    let green = (0.5, 0.8, 0.45, 1.0);
    if stage == 0 {
        // a tiny two-leaf sprout
        p.taper(
            &[(11.0, base), (11.0, base - 6.0)],
            1.8,
            1.4,
            (0.42, 0.72, 0.4, 1.0),
        );
        for sgn in [-1.0f32, 1.0] {
            let leaf: Vec<Pt> = vec![
                (11.0, base - 6.0),
                (11.0 + sgn * 3.0, base - 9.5),
                (11.0 + sgn * 5.5, base - 8.0),
                (11.0 + sgn * 2.5, base - 5.5),
            ];
            shape(&mut p, &leaf, green, (0.2, 0.45, 0.2, 0.7), Some(0.6));
        }
        return p;
    }
    let top = if stage == 1 { base - 18.0 } else { base - 22.0 };
    stem_and_leaves(&mut p, top, base, 0.0);
    match kind {
        0..=2 => {
            let c = TULIP_COLORS[kind];
            if stage == 1 {
                let bud: Vec<Pt> = vec![
                    (11.0, top + 1.0),
                    (14.0, top - 2.0),
                    (13.5, top - 7.0),
                    (11.0, top - 9.0),
                    (8.5, top - 7.0),
                    (8.0, top - 2.0),
                ];
                shape(
                    &mut p,
                    &bud,
                    tint(c),
                    (c.0 * 0.6, c.1 * 0.4, c.2 * 0.5, 0.8),
                    Some(0.7),
                );
            } else {
                let cup: Vec<Pt> = vec![
                    (11.0, top + 1.5),
                    (16.0, top - 1.5),
                    (17.0, top - 7.0),
                    (15.0, top - 10.5),
                    (13.5, top - 7.5),
                    (11.0, top - 11.0),
                    (8.5, top - 7.5),
                    (7.0, top - 10.5),
                    (5.0, top - 7.0),
                    (6.0, top - 1.5),
                ];
                shape(
                    &mut p,
                    &cup,
                    tint(c),
                    (c.0 * 0.6, c.1 * 0.4, c.2 * 0.5, 0.8),
                    Some(0.7),
                );
                p.spline(&[(11.0, top + 0.5), (11.0, top - 5.0), (11.0, top - 9.0)]);
                p.stroke((c.0 * 0.75, c.1 * 0.55, c.2 * 0.6, 0.6), 0.6, true);
                p.soft(8.5, top - 6.0, 1.4, 2.4, (1.0, 1.0, 1.0, 0.55));
            }
        }
        3 => {
            // daisy
            let cy = top - 5.0;
            if stage == 1 {
                p.blob(&lumpy(11.0, cy + 1.0, 3.0, 3.6, 8, 0.05, 3));
                p.fill(green);
                p.soft(11.0, cy - 1.5, 2.0, 1.5, (1.0, 1.0, 1.0, 0.9));
            } else {
                for k in 0..12 {
                    p.save();
                    p.translate(11.0, cy);
                    p.rotate(k as f32 / 12.0 * TAU);
                    p.ellipse(0.0, -5.0, 1.5, 3.6);
                    p.restore();
                    p.fill((1.0, 1.0, 1.0, 1.0));
                }
                p.circle(11.0, cy, 2.8);
                p.fill_shader(super::painter::radial(
                    10.0,
                    cy - 1.0,
                    0.0,
                    11.0,
                    cy,
                    3.0,
                    &[
                        (0.0, (1.0, 0.92, 0.45, 1.0)),
                        (1.0, (0.95, 0.68, 0.15, 1.0)),
                    ],
                ));
            }
        }
        _ => {
            // bluebell: a nodding stem of little bells
            let blue = (0.58, 0.66, 1.0, 1.0);
            p.taper(
                &[(11.0, top), (14.0, top - 3.0), (17.0, top)],
                1.4,
                1.0,
                (0.42, 0.72, 0.4, 1.0),
            );
            let n = if stage == 1 { 2 } else { 3 };
            for k in 0..n {
                let (x, y) = (12.5 + k as f32 * 2.4, top + 1.0 + k as f32 * 3.0);
                if stage == 1 {
                    p.blob(&lumpy(x, y, 1.5, 2.0, 6, 0.04, k as u64));
                    p.fill(green);
                } else {
                    let bell: Vec<Pt> = vec![
                        (x - 0.5, y - 2.5),
                        (x + 2.0, y - 1.5),
                        (x + 3.0, y + 2.5),
                        (x, y + 3.2),
                        (x - 3.0, y + 2.5),
                        (x - 2.2, y - 1.0),
                    ];
                    shape(&mut p, &bell, blue, (0.3, 0.35, 0.8, 0.7), Some(0.6));
                }
            }
        }
    }
    p.ink(INK * 0.8);
    p
}

// ───────────────────────────── lanterns ─────────────────────────────

pub fn lantern(c: (f32, f32, f32), glow: f32) -> Painter {
    let (w, h) = (20.0, 30.0);
    let mut p = Painter::new(w as u32, h as u32);
    let cx = w / 2.0;
    p.soft(
        cx,
        15.0,
        9.5,
        11.0,
        (c.0, c.1 * 0.9, c.2 * 0.6, 0.55 * glow),
    );
    // string + top cap
    p.move_to(cx, 0.0);
    p.line_to(cx, 5.0);
    p.stroke((0.35, 0.25, 0.25, 0.8), 0.8, true);
    p.rect(cx - 3.5, 4.0, 7.0, 2.4);
    p.fill((0.3, 0.22, 0.25, 1.0));
    // paper body
    let body: Vec<Pt> = vec![
        (cx, 5.5),
        (cx + 6.5, 8.0),
        (cx + 7.5, 14.5),
        (cx + 6.5, 21.0),
        (cx, 23.5),
        (cx - 6.5, 21.0),
        (cx - 7.5, 14.5),
        (cx - 6.5, 8.0),
    ];
    let k = 0.75 + 0.25 * glow;
    let bright = (
        (c.0 * k + 0.2 * glow).min(1.0),
        (c.1 * k + 0.2 * glow).min(1.0),
        (c.2 * k + 0.15 * glow).min(1.0),
        1.0,
    );
    p.blob(&body);
    p.fill_shader(super::painter::radial(
        cx - 1.5,
        12.0,
        0.0,
        cx,
        14.5,
        8.5,
        &[
            (0.0, (1.0, 0.97, 0.88, 1.0)),
            (0.5, bright),
            (1.0, darker(bright, 0.8)),
        ],
    ));
    // ribs
    for k in 1..4 {
        let y = 6.0 + k as f32 * 4.3;
        let half = 7.4 * (1.0 - ((y - 14.5) / 9.5).powi(2)).max(0.0).sqrt();
        p.spline(&[(cx - half, y), (cx, y + 0.8), (cx + half, y)]);
        p.stroke((c.0 * 0.6, c.1 * 0.45, c.2 * 0.45, 0.5), 0.6, true);
    }
    p.blob(&body);
    p.stroke((c.0 * 0.55, c.1 * 0.4, c.2 * 0.42, 0.8), 0.8, true);
    // bottom cap + tassel
    p.rect(cx - 3.0, 22.6, 6.0, 2.0);
    p.fill((0.3, 0.22, 0.25, 1.0));
    p.taper(
        &[(cx, 24.5), (cx + 0.3, 27.0), (cx, 29.5)],
        1.6,
        0.6,
        (0.9, 0.35, 0.4, 1.0),
    );
    p
}

// ───────────────────────────── butterflies & bee ─────────────────────────────

/// wing: 0 open, 1 half, 2 nearly closed (side view of a flap).
pub fn butterfly(scheme: usize, wing: usize, facing: f32) -> Painter {
    let (w, h) = (28.0, 24.0);
    let mut p = Painter::hires((w * S_BFLY) as u32, (h * S_BFLY) as u32);
    p.scale(S_BFLY, S_BFLY);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (c0, c1) = BUTTERFLY_COLORS[scheme % 3];
    let squash = [1.0, 0.55, 0.18][wing % 3];
    let (cx, cy) = (14.0, 12.0);
    for (top, sgn) in [(true, -1.0f32), (true, 1.0), (false, -1.0), (false, 1.0)] {
        p.save();
        p.translate(cx, cy);
        p.scale(squash, 1.0);
        let wing_pts: Vec<Pt> = if top {
            vec![
                (0.0, -0.5),
                (sgn * 4.0, -6.5),
                (sgn * 10.0, -9.5),
                (sgn * 12.0, -5.0),
                (sgn * 8.0, 0.5),
            ]
        } else {
            vec![
                (0.0, 0.5),
                (sgn * 7.0, 1.0),
                (sgn * 9.0, 6.0),
                (sgn * 5.0, 9.0),
                (sgn * 1.5, 5.0),
            ]
        };
        let base = if top { tint(c0) } else { tint(c1) };
        soft_shape(
            &mut p,
            &wing_pts,
            base,
            (c1.0 * 0.6, c1.1 * 0.5, c1.2 * 0.6, 0.6),
            Some(0.45),
        );
        p.blob(&wing_pts);
        p.clip();
        // a darker border dotted with white, like a real wing
        p.blob(&wing_pts);
        p.stroke(darker(tint(c1), 0.62), 2.2, true);
        let rim: Vec<Pt> = if top {
            vec![(sgn * 9.6, -8.4), (sgn * 11.2, -6.0), (sgn * 10.6, -3.0)]
        } else {
            vec![(sgn * 8.2, 4.5), (sgn * 7.6, 7.2), (sgn * 5.0, 8.2)]
        };
        for (x, y) in rim {
            p.circle(x, y, 0.45);
            p.fill((1.0, 1.0, 1.0, 0.9));
        }
        // veins fanning out from the body
        let veins: Vec<Pt> = if top {
            vec![(sgn * 9.5, -8.0), (sgn * 11.0, -5.0), (sgn * 8.0, -1.0)]
        } else {
            vec![(sgn * 7.5, 2.5), (sgn * 7.0, 6.5), (sgn * 3.5, 7.5)]
        };
        for (x, y) in veins {
            p.spline(&[(0.0, 0.0), (x * 0.5, y * 0.55 - 0.4), (x, y)]);
        }
        p.stroke(
            (
                darker(tint(c1), 0.55).0,
                darker(tint(c1), 0.55).1,
                darker(tint(c1), 0.55).2,
                0.45,
            ),
            0.35,
            true,
        );
        p.unclip();
        // an eyespot on each wing
        let (sx, sy) = if top {
            (sgn * 7.5, -5.5)
        } else {
            (sgn * 5.0, 4.5)
        };
        p.circle(sx, sy, 1.6);
        p.fill((1.0, 1.0, 1.0, 0.9));
        p.circle(sx, sy, 0.8);
        p.fill(darker(tint(c1), 0.7));
        p.restore();
    }
    // body + antennae
    p.blob(&[
        (cx, cy - 5.0),
        (cx + 1.2, cy - 2.0),
        (cx + 1.0, cy + 5.0),
        (cx, cy + 7.0),
        (cx - 1.0, cy + 5.0),
        (cx - 1.2, cy - 2.0),
    ]);
    p.fill((0.3, 0.22, 0.28, 1.0));
    // fuzzy thorax and a striped abdomen
    for k in 0..6 {
        let a = PI * (0.1 + k as f32 * 0.16) + PI;
        p.tuft(cx, cy - 1.5, a, 2.2, 1.4, 0.0, (0.42, 0.32, 0.38, 1.0));
    }
    for k in 0..3 {
        let y = cy + 1.5 + k as f32 * 1.6;
        p.move_to(cx - 0.9, y);
        p.line_to(cx + 0.9, y);
    }
    p.stroke((0.55, 0.45, 0.5, 0.7), 0.35, true);
    for sgn in [-1.0f32, 1.0] {
        p.spline(&[
            (cx, cy - 4.5),
            (cx + sgn * 1.5, cy - 7.5),
            (cx + sgn * 3.0, cy - 9.2),
            (cx + sgn * 4.4, cy - 9.4),
        ]);
        p.stroke((0.3, 0.22, 0.28, 1.0), 0.55, true);
        p.ellipse(cx + sgn * 4.6, cy - 9.3, 0.9, 0.7);
        p.fill((0.3, 0.22, 0.28, 1.0));
    }
    p.ink(INK_SOFT);
    p
}

/// wing: 0 up, 1 down; dizzy draws swirly eyes.
pub fn bee(wing: usize, dizzy: bool, facing: f32) -> Painter {
    let (w, h) = (26.0, 22.0);
    let mut p = Painter::hires((w * S_BEE) as u32, (h * S_BEE) as u32);
    p.scale(S_BEE, S_BEE);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (cx, cy) = (12.0, 13.0);
    let yellow = (1.0, 0.82, 0.2, 1.0);
    let brown = (0.25, 0.18, 0.15, 1.0);
    // little legs tucked under
    for dx in [-2.0f32, 0.5, 3.0] {
        p.spline(&[
            (cx + dx, cy + 4.5),
            (cx + dx - 0.5, cy + 6.2),
            (cx + dx + 0.3, cy + 7.0),
        ]);
    }
    p.stroke(brown, 0.6, true);
    // fuzzy round body with stripes
    let body = lumpy(cx, cy, 7.5, 6.0, 16, 0.04, 2);
    for (i, &(x, y)) in body.iter().enumerate() {
        let a = (y - cy).atan2(x - cx);
        p.tuft(
            x,
            y,
            a,
            1.0,
            1.8,
            if i % 2 == 0 { 0.3 } else { -0.3 },
            yellow,
        );
    }
    soft_shape(&mut p, &body, yellow, (0.85, 0.45, 0.05, 0.75), Some(0.45));
    p.blob(&body);
    p.clip();
    for x in [cx - 3.0, cx + 1.2] {
        p.spline(&[(x - 0.6, cy - 6.5), (x + 0.6, cy), (x - 0.4, cy + 6.5)]);
        p.stroke((0.25, 0.18, 0.15, 0.92), 2.6, true);
    }
    p.fur_patch(
        cx - 1.0,
        cy,
        6.0,
        4.5,
        -1.2,
        10,
        1.4,
        (1.0, 0.95, 0.7, 0.5),
        2,
    );
    p.unclip();
    // stinger
    p.blob(&[
        (cx - 7.0, cy - 0.3),
        (cx - 9.8, cy + 0.8),
        (cx - 7.0, cy + 1.8),
    ]);
    p.fill(brown);
    // see-through veined wings, over the body
    let wy = if wing == 0 { -6.5 } else { -3.5 };
    for (dx, s) in [(-2.5f32, 1.0f32), (1.5, 0.85)] {
        p.ellipse(cx + dx, cy + wy, 3.4 * s, 4.6 * s);
        p.fill((0.9, 0.96, 1.0, 0.6));
        p.ellipse(cx + dx, cy + wy, 3.4 * s, 4.6 * s);
        p.stroke((0.6, 0.72, 0.85, 0.7), 0.45, true);
        p.move_to(cx + dx, cy + wy + 4.0 * s);
        p.line_to(cx + dx - 0.3, cy + wy - 3.0 * s);
        p.move_to(cx + dx, cy + wy + 1.0 * s);
        p.line_to(cx + dx + 2.0 * s, cy + wy - 2.0 * s);
        p.stroke((0.6, 0.72, 0.85, 0.5), 0.3, true);
        p.soft(
            cx + dx - 0.8 * s,
            cy + wy - 1.5 * s,
            1.2 * s,
            2.0 * s,
            (1.0, 1.0, 1.0, 0.6),
        );
    }
    // face
    if dizzy {
        for ex in [cx + 3.6, cx + 6.2] {
            p.new_sub();
            p.arc(ex, cy - 1.2, 1.1, 0.0, 1.6 * TAU / 2.0);
            p.stroke((0.2, 0.15, 0.12, 1.0), 0.6, true);
        }
    } else {
        p.eye_c(cx + 4.0, cy - 1.0, 1.3, (0.45, 0.3, 0.2, 1.0));
        p.eye_c(cx + 6.4, cy - 1.0, 1.1, (0.45, 0.3, 0.2, 1.0));
    }
    p.blush(cx + 4.8, cy + 2.0, 1.4);
    p.spline(&[
        (cx + 4.3, cy + 2.5),
        (cx + 5.3, cy + 3.3),
        (cx + 6.3, cy + 2.5),
    ]);
    p.stroke((0.3, 0.2, 0.15, 0.8), 0.5, true);
    for sgn in [0.0f32, 1.0] {
        p.spline(&[
            (cx + 4.0 + sgn * 2.0, cy - 5.0),
            (cx + 5.0 + sgn * 2.0, cy - 8.0),
            (cx + 6.5 + sgn * 2.0, cy - 9.0),
        ]);
        p.stroke((0.25, 0.18, 0.15, 1.0), 0.5, true);
        p.circle(cx + 6.5 + sgn * 2.0, cy - 9.0, 0.6);
        p.fill((0.25, 0.18, 0.15, 1.0));
    }
    p.ink(INK_SOFT);
    p
}

/// Little spinning stars for a dizzy bee.
pub fn dizzy_star() -> Painter {
    let mut p = Painter::new(8, 8);
    let pts: Vec<Pt> = (0..10)
        .map(|i| {
            let a = i as f32 / 10.0 * TAU - PI / 2.0;
            let r = if i % 2 == 0 { 3.6 } else { 1.5 };
            (4.0 + a.cos() * r, 4.0 + a.sin() * r)
        })
        .collect();
    p.new_sub();
    p.move_to(pts[0].0, pts[0].1);
    for q in &pts[1..] {
        p.line_to(q.0, q.1);
    }
    p.close();
    p.fill((1.0, 0.9, 0.35, 1.0));
    p
}

// ───────────────────────────── duck family ─────────────────────────────

/// pose: walk1 | walk2 | quack. adult = mama duck, otherwise a fluffy duckling.
pub fn duck(adult: bool, pose: &str, facing: f32) -> Painter {
    let (w, h) = if adult { (40.0, 34.0) } else { (22.0, 20.0) };
    let mut p = Painter::hires((w * S_SDUCK) as u32, (h * S_SDUCK) as u32);
    p.scale(S_SDUCK, S_SDUCK);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let s = if adult { 1.0 } else { 0.55 };
    let (body, shadow) = if adult {
        ((1.0, 0.99, 0.96, 1.0), (0.62, 0.66, 0.8, 0.75))
    } else {
        ((1.0, 0.88, 0.35, 1.0), (0.9, 0.55, 0.1, 0.8))
    };
    let orange = (1.0, 0.58, 0.18, 1.0);
    // feet
    let step = match pose {
        "walk1" => 1.5,
        "walk2" => -1.5,
        _ => 0.0,
    };
    for (k, fx) in [(0, 15.0f32), (1, 22.0)] {
        let x = fx * s + if k == 0 { step } else { -step } * s;
        p.blob(&[
            (x - 3.0 * s, base),
            (x - 0.5 * s, base + 0.3 * s),
            (x + 1.2 * s, base - 0.1 * s),
            (x + 3.5 * s, base + 0.2 * s),
            (x + 1.0 * s, base - 2.6 * s),
        ]);
        p.fill(orange);
        for k in [0.0f32, 1.6] {
            p.move_to(x + k * s, base - 1.6 * s);
            p.line_to(x + k * s + 0.3 * s, base - 0.1);
        }
        p.stroke(darker(orange, 0.7), 0.35, true);
    }
    // body with a perky tail
    let b: Vec<Pt> = [
        (2.0, 13.0),
        (6.0, 17.0),
        (16.0, 15.0),
        (26.0, 16.0),
        (32.0, 21.0),
        (29.0, 29.0),
        (17.0, 31.0),
        (7.0, 27.5),
        (4.0, 21.0),
    ]
    .iter()
    .map(|&(x, y)| (x * s, base - (32.0 - y) * s))
    .collect();
    if adult {
        soft_shape(&mut p, &b, body, shadow, Some(0.5));
        // breast feathers
        p.blob(&b);
        p.clip();
        for row in 0..2 {
            let y = base - 12.0 + row as f32 * 3.0;
            let pts: Vec<Pt> = (0..3)
                .map(|i| (21.0 + i as f32 * 3.0 - row as f32 * 1.5, y + i as f32 * 0.6))
                .collect();
            p.scallops(&pts, 1.3, (0.75, 0.78, 0.9, 0.6), 0.4);
        }
        p.unclip();
    } else {
        // downy fluff all round
        for (i, &(x, y)) in b.iter().enumerate() {
            let c = (
                b.iter().map(|q| q.0).sum::<f32>() / b.len() as f32,
                b.iter().map(|q| q.1).sum::<f32>() / b.len() as f32,
            );
            let a = (y - c.1).atan2(x - c.0);
            p.tuft(x, y, a, 1.1, 2.2, if i % 2 == 0 { 0.3 } else { -0.3 }, body);
        }
        soft_shape(&mut p, &b, body, shadow, Some(0.4));
    }
    // a big round head (babies get an even bigger one)
    let hr = if adult { 9.0 } else { 10.0 };
    let (hx, hy) = (26.5 * s, base - 23.0 * s);
    let head = lumpy(hx, hy, hr * s, (hr - 0.6) * s, 14, 0.02, 3);
    if !adult {
        // downy head and a fluffy tuft on top
        for i in 0..10 {
            let a = PI * (0.9 + i as f32 * 0.13);
            p.tuft(
                hx + a.cos() * hr * s * 0.95,
                hy + a.sin() * hr * s * 0.95,
                a,
                1.0,
                2.0,
                0.3,
                body,
            );
        }
        p.tuft(hx - 0.6, hy - hr * s * 0.9, -1.75, 3.2, 1.8, 0.35, body);
        p.tuft(hx + 0.6, hy - hr * s * 0.9, -1.25, 2.4, 1.5, 0.3, body);
    } else {
        p.tuft(hx - 1.5, hy - hr * 0.9, -1.9, 2.6, 2.0, -0.3, body);
    }
    soft_shape(
        &mut p,
        &head,
        body,
        shadow,
        Some(if adult { 0.5 } else { 0.4 }),
    );
    // bill (open when quacking)
    let bx = hx + (hr - 3.0) * s;
    let open = if pose == "quack" { 2.4 * s } else { 0.0 };
    let top_bill: Vec<Pt> = vec![
        (bx, hy - 0.5 * s - open * 0.3),
        (bx + 5.0 * s, hy - 0.2 * s - open),
        (bx + 5.6 * s, hy + 1.6 * s - open * 0.6),
        (bx, hy + 2.6 * s),
    ];
    soft_shape(&mut p, &top_bill, orange, (0.8, 0.3, 0.05, 0.6), Some(0.4));
    p.ellipse(
        bx + 3.0 * s,
        hy + 0.4 * s - open * 0.7,
        0.45 * s.max(0.7),
        0.25 * s.max(0.7),
    );
    p.fill((0.6, 0.25, 0.05, 0.7));
    if open > 0.0 {
        let lower: Vec<Pt> = vec![
            (bx, hy + 2.6 * s),
            (bx + 4.5 * s, hy + 3.2 * s),
            (bx, hy + 4.4 * s),
        ];
        p.blob(&lower);
        p.fill(darker(orange, 0.85));
    }
    p.eye_c(
        hx + 2.8 * s,
        hy - 2.0 * s,
        (2.2 * s).max(1.5),
        (0.35, 0.3, 0.55, 1.0),
    );
    p.blush(hx + 1.0 * s, hy + 3.2 * s, (2.4 * s).max(1.4));
    // wing
    let wing: Vec<Pt> = [
        (10.0, 20.0),
        (17.0, 18.5),
        (23.0, 21.5),
        (19.0, 25.5),
        (12.0, 25.0),
    ]
    .iter()
    .map(|&(x, y)| (x * s, base - (32.0 - y) * s))
    .collect();
    soft_shape(&mut p, &wing, darker(body, 0.94), shadow, Some(0.4));
    // layered wing feathers
    let tip_c = darker(body, if adult { 0.86 } else { 0.9 });
    for k in 0..3 {
        let y = base - (32.0 - 22.0 - k as f32 * 1.2) * s;
        p.spline(&[
            ((12.0 + k as f32) * s, y + 0.8 * s),
            (17.0 * s, y),
            ((22.0 - k as f32) * s, y + 0.6 * s),
        ]);
    }
    p.stroke(tip_c, 0.4, true);
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── kitten ─────────────────────────────

const KIT: Rgba = (1.0, 0.82, 0.55, 1.0);
const KIT_SHADOW: Rgba = (0.8, 0.45, 0.2, 0.8);
const KIT_STRIPE: Rgba = (0.9, 0.55, 0.25, 0.85);

fn kitten_head(p: &mut Painter, hx: f32, hy: f32, happy: bool, sleepy: bool) {
    for sgn in [-1.0f32, 1.0] {
        p.ear(
            (hx + sgn * 2.5, hy - 5.5),
            (hx + sgn * 7.0, hy - 12.8),
            (hx + sgn * 8.8, hy - 3.0),
            KIT,
            (1.0, 0.68, 0.74, 1.0),
        );
    }
    // cheek fluff
    for sgn in [-1.0f32, 1.0] {
        p.tuft(
            hx + sgn * 8.6,
            hy + 2.5,
            if sgn > 0.0 { 0.3 } else { PI - 0.3 },
            2.6,
            2.6,
            0.2 * sgn,
            KIT,
        );
        p.tuft(
            hx + sgn * 8.0,
            hy + 4.6,
            if sgn > 0.0 { 0.7 } else { PI - 0.7 },
            2.2,
            2.2,
            0.2 * sgn,
            KIT,
        );
    }
    let head = lumpy(hx, hy, 9.5, 8.0, 14, 0.02, 9);
    soft_shape(p, &head, KIT, KIT_SHADOW, Some(0.5));
    // pale muzzle
    p.ellipse(hx, hy + 3.0, 4.2, 2.6);
    p.fill((1.0, 0.95, 0.88, 0.9));
    for dx in [-2.0f32, 0.0, 2.0] {
        p.taper(
            &[(hx + dx, hy - 7.5), (hx + dx * 0.8, hy - 4.5)],
            1.4,
            0.4,
            KIT_STRIPE,
        );
    }
    for sgn in [-1.0f32, 1.0] {
        let (ex, ey) = (hx + sgn * 3.8, hy - 0.5);
        if sleepy {
            p.spline(&[(ex - 1.8, ey), (ex, ey + 1.2), (ex + 1.8, ey)]);
            p.stroke((0.35, 0.22, 0.15, 1.0), 0.9, true);
        } else if happy {
            p.eye_closed(ex, ey, 1.8, (0.35, 0.22, 0.15, 1.0));
        } else {
            p.eye_c(ex, ey, 2.1, (0.35, 0.6, 0.35, 1.0));
        }
        p.blush(hx + sgn * 6.0, hy + 2.8, 1.8);
        p.whiskers(hx + sgn * 4.5, hy + 2.6, 5.6, sgn, (0.45, 0.28, 0.2, 0.55));
    }
    p.nose(hx, hy + 2.2, 1.0, (1.0, 0.5, 0.58, 1.0));
    if happy && !sleepy {
        p.open_mouth(hx, hy + 3.4, 1.5);
    } else {
        p.cat_mouth(hx, hy + 3.0, 1.2, (0.45, 0.28, 0.2, 0.9));
    }
}

/// pose: sleep | sit | pounce | purr
pub fn kitten(pose: &str, facing: f32) -> Painter {
    let (w, h) = (36.0, KIT_H);
    let mut p = Painter::hires((w * KITTY_S) as u32, (h * KITTY_S) as u32);
    p.scale(KITTY_S, KITTY_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    match pose {
        "sleep" => {
            // curled into a loaf, tail wrapped round
            let body = lumpy(15.0, base - 6.5, 11.5, 7.0, 16, 0.03, 4);
            soft_shape(&mut p, &body, KIT, KIT_SHADOW, Some(0.5));
            p.blob(&body);
            p.clip();
            for x in [9.0f32, 13.0, 17.0] {
                p.taper(
                    &[(x, base - 13.5), (x + 1.0, base - 9.5), (x, base - 6.0)],
                    1.8,
                    0.3,
                    KIT_STRIPE,
                );
            }
            p.fur_patch(
                15.0,
                base - 7.0,
                9.0,
                4.0,
                0.3,
                14,
                2.0,
                (0.85, 0.55, 0.3, 0.35),
                4,
            );
            p.unclip();
            p.taper(
                &[(4.0, base - 3.0), (13.0, base - 0.5), (22.0, base - 1.5)],
                4.0,
                3.0,
                darker(KIT, 0.95),
            );
            for x in [10.0f32, 15.0] {
                p.taper(
                    &[(x, base - 3.4), (x + 0.4, base - 0.8)],
                    1.6,
                    0.4,
                    KIT_STRIPE,
                );
            }
            // a hind paw peeking out, toe beans showing
            p.ellipse(5.0, base - 4.6, 2.6, 2.2);
            p.fill((1.0, 0.94, 0.86, 1.0));
            p.beans(5.0, base - 4.6, 1.9);
            kitten_head(&mut p, 25.0, base - 9.0, false, true);
        }
        _ => {
            let pounce = pose == "pounce";
            // tail
            let tail = if pounce {
                [(7.0, base - 9.0), (2.5, base - 14.0), (3.5, base - 20.0)]
            } else {
                [(7.0, base - 4.0), (2.0, base - 9.0), (3.5, base - 15.0)]
            };
            p.taper(&tail, 3.8, 3.0, KIT);
            for k in [0.45f32, 0.75] {
                let i = if k < 0.6 { 1 } else { 2 };
                let (x, y) = (
                    tail[i - 1].0 + (tail[i].0 - tail[i - 1].0) * k,
                    tail[i - 1].1 + (tail[i].1 - tail[i - 1].1) * k,
                );
                p.ellipse(x, y, 2.0, 1.0);
                p.fill(KIT_STRIPE);
            }
            p.tuft(tail[2].0, tail[2].1, -1.3, 2.4, 2.8, 0.2, KIT);
            // paws
            let paws: Vec<Pt> = if pounce {
                vec![
                    (8.0, base),
                    (12.0, base),
                    (23.0, base - 2.5),
                    (26.5, base - 3.5),
                ]
            } else {
                vec![(10.0, base), (16.0, base), (20.0, base)]
            };
            for (x, y) in &paws {
                p.leg(
                    (*x, y - 6.0),
                    (*x, y - 0.9),
                    3.8,
                    darker(KIT, 0.95),
                    (1.0, 0.94, 0.86, 1.0),
                    (0.8, 0.55, 0.4, 0.8),
                    1.0,
                );
            }
            // a round bean of a body
            let (bx, by, brx, bry) = if pounce {
                (16.0, base - 7.0, 10.5, 5.8)
            } else {
                (14.5, base - 6.5, 8.5, 6.5)
            };
            let body = lumpy(bx, by, brx, bry, 14, 0.02, 5);
            soft_shape(&mut p, &body, KIT, KIT_SHADOW, Some(0.5));
            p.blob(&body);
            p.clip();
            for x in [bx - 5.0, bx - 1.2, bx + 2.4] {
                p.taper(
                    &[(x, by - bry - 0.5), (x + 1.0, by - 2.0), (x, by + 1.5)],
                    1.9,
                    0.3,
                    KIT_STRIPE,
                );
            }
            p.fur_patch(
                bx - 1.0,
                by,
                brx * 0.8,
                bry * 0.6,
                1.2,
                10,
                1.8,
                (0.85, 0.55, 0.3, 0.3),
                5,
            );
            p.unclip();
            p.ellipse(bx + brx * 0.5, by + 1.5, brx * 0.32, bry * 0.5);
            p.fill((1.0, 0.94, 0.86, 1.0));
            // chest fluff
            p.tuft_row(
                &[
                    (bx + brx * 0.35, by - 1.5),
                    (bx + brx * 0.55, by - 2.2),
                    (bx + brx * 0.75, by - 1.4),
                ],
                -1.5,
                2.4,
                2.0,
                (1.0, 0.94, 0.86, 1.0),
            );
            let (hx, hy) = if pounce {
                (25.5, base - 13.0)
            } else {
                (21.0, base - 17.0)
            };
            kitten_head(&mut p, hx, hy, pose == "purr", false);
        }
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── shiba inu ─────────────────────────────

const SHIBA: Rgba = (0.94, 0.62, 0.32, 1.0);
const SHIBA_SHADOW: Rgba = (0.62, 0.3, 0.1, 0.8);
const URAJIRO: Rgba = (1.0, 0.96, 0.88, 1.0);

/// A big round shiba face; (hx, hy) is the middle of the head.
fn shiba_head(p: &mut Painter, hx: f32, hy: f32, happy: bool, tongue: bool) {
    for (dx, lean) in [(-6.0f32, -1.0f32), (5.5, 1.0)] {
        p.ear(
            (hx + dx - 4.0, hy - 5.0),
            (hx + dx + lean, hy - 14.2),
            (hx + dx + 4.0, hy - 5.5),
            SHIBA,
            (1.0, 0.86, 0.76, 1.0),
        );
    }
    // fluffy cheeks
    for sgn in [-1.0f32, 1.0] {
        p.tuft(
            hx + sgn * 9.6,
            hy + 3.4,
            if sgn > 0.0 { 0.6 } else { PI - 0.6 },
            1.8,
            3.0,
            0.35 * sgn,
            URAJIRO,
        );
        p.tuft(
            hx + sgn * 8.6,
            hy + 5.8,
            if sgn > 0.0 { 1.0 } else { PI - 1.0 },
            1.6,
            2.6,
            0.35 * sgn,
            URAJIRO,
        );
    }
    let head = lumpy(hx, hy, 11.0, 9.3, 16, 0.02, 5);
    soft_shape(p, &head, SHIBA, SHIBA_SHADOW, Some(0.5));
    // white cheeks & muzzle (urajiro)
    let muzzle: Vec<Pt> = vec![
        (hx - 10.0, hy + 1.5),
        (hx - 5.0, hy + 0.5),
        (hx, hy + 2.0),
        (hx + 5.0, hy + 0.5),
        (hx + 10.0, hy + 1.5),
        (hx + 8.0, hy + 7.5),
        (hx, hy + 9.4),
        (hx - 8.0, hy + 7.5),
    ];
    soft_shape(p, &muzzle, URAJIRO, (0.8, 0.7, 0.6, 0.45), None);
    // eyebrow dots
    for dx in [-4.0f32, 4.5] {
        p.ellipse(hx + dx, hy - 5.0, 1.3, 0.9);
        p.fill(URAJIRO);
    }
    for dx in [-4.0f32, 4.5] {
        if happy {
            p.eye_closed(hx + dx, hy - 1.4, 1.9, (0.2, 0.12, 0.08, 1.0));
        } else {
            p.eye_c(hx + dx, hy - 1.6, 2.1, (0.5, 0.3, 0.18, 1.0));
        }
    }
    p.ellipse(hx + 0.3, hy + 3.2, 1.9, 1.4);
    p.fill((0.1, 0.07, 0.07, 1.0));
    p.circle(hx - 0.3, hy + 2.7, 0.5);
    p.fill((1.0, 1.0, 1.0, 0.8));
    if tongue {
        p.open_mouth(hx + 0.3, hy + 5.0, 2.0);
    } else {
        p.cat_mouth(hx + 0.3, hy + 4.4, 1.4, (0.3, 0.18, 0.12, 0.95));
    }
    p.blush(hx - 7.5, hy + 3.5, 2.0);
    p.blush(hx + 8.0, hy + 3.5, 2.0);
    for sgn in [-1.0f32, 1.0] {
        for (dx, dy) in [(2.6f32, 3.6f32), (3.6, 4.4), (3.0, 5.2)] {
            p.circle(hx + 0.3 + sgn * dx, hy + dy, 0.25);
            p.fill((0.5, 0.35, 0.25, 0.6));
        }
    }
}

/// pose: walk1 | walk2 | sit1 | sit2 (tail wags) | zoom | flop
pub fn shiba(pose: &str, facing: f32) -> Painter {
    let (w, h) = (SHIBA_W, SHIBA_H);
    let mut p = Painter::hires((w * SHIBA_S) as u32, (h * SHIBA_S) as u32);
    p.scale(SHIBA_S, SHIBA_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let leg = darker(SHIBA, 0.92);
    match pose {
        "flop" => {
            // lying on its side, tongue out, very content
            let body = lumpy(20.0, base - 6.0, 14.0, 6.5, 16, 0.02, 2);
            soft_shape(&mut p, &body, SHIBA, SHIBA_SHADOW, Some(0.5));
            p.blob(&body);
            p.clip();
            p.fur_patch(
                18.0,
                base - 8.0,
                11.0,
                3.5,
                0.2,
                14,
                2.4,
                (0.7, 0.38, 0.14, 0.35),
                2,
            );
            p.unclip();
            p.blob(&lumpy(22.0, base - 3.0, 8.0, 3.0, 10, 0.03, 2));
            p.fill(URAJIRO);
            for x in [14.0f32, 22.0] {
                p.taper(&[(x, base - 4.0), (x + 4.0, base - 1.5)], 4.4, 4.0, leg);
            }
            p.taper(
                &[
                    (7.0, base - 7.0),
                    (2.5, base - 10.0),
                    (4.5, base - 14.0),
                    (8.5, base - 13.0),
                ],
                5.0,
                3.8,
                SHIBA,
            );
            shiba_head(&mut p, 38.0, base - 10.0, true, true);
        }
        _ => {
            let zoom = pose == "zoom";
            let sit = pose.starts_with("sit");
            // curly tail
            let wag = if pose == "sit2" { 2.5 } else { 0.0 };
            let tail = if zoom {
                [
                    (10.0, base - 13.0),
                    (4.0, base - 17.0),
                    (5.0, base - 22.0),
                    (10.0, base - 20.0),
                ]
            } else {
                [
                    (11.0, base - 12.0),
                    (6.0 - wag, base - 18.0),
                    (9.0 - wag, base - 24.0),
                    (13.0, base - 21.0),
                ]
            };
            p.taper(&tail, 6.0, 4.2, SHIBA);
            // fluff along the outside of the curl
            for i in 0..3 {
                let (a, b) = (tail[i], tail[i + 1]);
                let ang = (b.1 - a.1).atan2(b.0 - a.0) - PI / 2.0;
                for t in [0.3f32, 0.7] {
                    p.tuft(
                        a.0 + (b.0 - a.0) * t,
                        a.1 + (b.1 - a.1) * t,
                        ang,
                        2.6,
                        2.4,
                        0.3,
                        SHIBA,
                    );
                }
            }
            p.taper(&[tail[2], tail[3]], 3.2, 2.6, URAJIRO);
            p.tuft(tail[3].0, tail[3].1, 0.3, 2.0, 2.4, 0.2, URAJIRO);
            // stubby legs
            let legs: Vec<Pt> = if zoom {
                vec![
                    (9.0, base - 2.0),
                    (13.0, base - 1.0),
                    (29.0, base - 2.0),
                    (33.0, base - 3.0),
                ]
            } else if sit {
                vec![(14.0, base), (19.0, base), (25.0, base), (29.5, base)]
            } else {
                let s = if pose == "walk1" { 1.6 } else { -1.6 };
                vec![
                    (13.0 + s, base),
                    (18.0 - s, base),
                    (26.0 - s, base),
                    (31.0 + s, base),
                ]
            };
            for (k, (x, y)) in legs.iter().enumerate() {
                let c = if k % 2 == 0 { darker(leg, 0.92) } else { leg };
                p.leg(
                    (*x, y - 8.0),
                    (*x, y - 1.1),
                    4.6,
                    c,
                    URAJIRO,
                    (0.75, 0.62, 0.5, 0.8),
                    1.0,
                );
            }
            // a chubby bean of a body
            let (bx, by, brx, bry) = if sit {
                (22.0, base - 9.0, 11.0, 8.5)
            } else {
                (22.0, base - 10.0, 13.0, 7.0)
            };
            let body = lumpy(bx, by, brx, bry, 14, 0.015, 6);
            soft_shape(&mut p, &body, SHIBA, SHIBA_SHADOW, Some(0.5));
            p.blob(&body);
            p.clip();
            p.fur_patch(
                bx - 2.0,
                by - 1.0,
                brx * 0.75,
                bry * 0.6,
                0.25,
                14,
                2.6,
                (0.7, 0.38, 0.14, 0.35),
                6,
            );
            p.unclip();
            p.ellipse(bx + brx * 0.5, by + bry * 0.15, brx * 0.38, bry * 0.62);
            p.fill(URAJIRO);
            p.tuft_row(
                &[
                    (bx + brx * 0.3, by - bry * 0.3),
                    (bx + brx * 0.5, by - bry * 0.42),
                    (bx + brx * 0.7, by - bry * 0.3),
                ],
                -1.5,
                3.0,
                2.6,
                URAJIRO,
            );
            let (hx, hy) = if sit {
                (30.0, base - 24.0)
            } else if zoom {
                (36.0, base - 19.0)
            } else {
                (35.0, base - 21.0)
            };
            shiba_head(&mut p, hx, hy, zoom || sit, sit || zoom);
        }
    }
    p.ink(INK_SOFT);
    p
}
