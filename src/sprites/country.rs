//! Summer countryside: the meadow strip, wildflowers and picket fence,
//! dandelions and their fluff, hay, sunflowers, a windmill, a red barn, hay
//! bales, hot air balloons, clouds, a picnic and the washing line. The folk
//! who live there are in `countryfolk.rs`.

use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, Src, bbox, darker, lighter, linear, lumpy, mix};
use crate::util::Rng;
use std::f32::consts::{PI, TAU};

/// The meadow tile: its bottom sits on the screen's bottom edge.
pub const MEADOW_W: f32 = 256.0;
pub const MEADOW_H: f32 = 30.0;
pub const FENCE_W: f32 = 120.0;
pub const FENCE_H: f32 = 40.0;
pub const WILD: usize = 5;
/// The barn, mill, picnic and sunflowers are painted at this scale: big enough
/// to enjoy, small enough not to sit on top of your work.
pub const S_FARMYARD: f32 = 0.7;
pub const SUN_W: f32 = 46.0;
pub const SUN_H: f32 = 104.0;
pub const MILL_W: f32 = 96.0;
pub const MILL_H: f32 = 156.0;
/// Where the sails turn, from the mill's top-left corner.
pub const HUB: (f32, f32) = (48.0, 44.0);
pub const SAILS: f32 = 148.0;
pub const BARN_W: f32 = 168.0;
pub const BARN_H: f32 = 136.0;
pub const PEEKERS: usize = 3;
pub const BALE_R: f32 = 19.0;
pub const BALLOON_W: f32 = 84.0;
pub const BALLOON_H: f32 = 122.0;
pub const BALLOONS: usize = 4;
pub const CLOUDS: usize = 3;
pub const PICNIC_W: f32 = 136.0;
pub const PICNIC_H: f32 = 56.0;
/// Bites until only the rind is left.
pub const BITES: usize = 4;
pub const LAUNDRY: usize = 6;

type Rgb = (f32, f32, f32);

fn yard(w: f32, h: f32) -> Painter {
    let k = S_FARMYARD;
    let mut p = Painter::hires((w * k) as u32, (h * k) as u32);
    p.scale(k, k);
    p
}

pub(super) const WHITE: Rgba = (1.0, 0.99, 0.96, 1.0);
const WHITE_SHADE: Rgba = (0.6, 0.62, 0.74, 0.7);
const GREEN: Rgba = (0.45, 0.7, 0.28, 1.0);
const LEAF: Rgba = (0.38, 0.62, 0.26, 1.0);
const LEAF_SHADE: Rgba = (0.12, 0.34, 0.14, 0.8);
const SUN: Rgba = (1.0, 0.8, 0.2, 1.0);
const WOOD: Rgba = (0.72, 0.5, 0.3, 1.0);
const WOOD_SHADE: Rgba = (0.42, 0.24, 0.12, 0.8);
const STRAW: Rgba = (0.93, 0.76, 0.36, 1.0);
const STRAW_SHADE: Rgba = (0.66, 0.42, 0.12, 0.8);
const RED: Rgba = (0.84, 0.22, 0.2, 1.0);
const RED_SHADE: Rgba = (0.48, 0.06, 0.1, 0.8);

fn shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let outline = line.map(|w| (darker(base, 0.58), w));
    p.soft_shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        outline,
        bbox(pts),
    );
}

/// A straight-edged shape.
fn poly(p: &mut Painter, pts: &[Pt]) {
    p.new_sub();
    p.move_to(pts[0].0, pts[0].1);
    for q in &pts[1..] {
        p.line_to(q.0, q.1);
    }
    p.close();
}

fn panel(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let outline = line.map(|w| (darker(base, 0.58), w));
    p.soft_shaded(
        &|p: &mut Painter| poly(p, pts),
        base,
        shadow,
        outline,
        bbox(pts),
    );
}

fn stroke_line(p: &mut Painter, pts: &[Pt], c: Rgba, w: f32) {
    p.move_to(pts[0].0, pts[0].1);
    for q in &pts[1..] {
        p.line_to(q.0, q.1);
    }
    p.stroke(c, w, true);
}

// ───────────────────────────── meadow ─────────────────────────────

/// A strip of grass with clover in it; tiles sideways.
pub fn meadow(c: Rgb) -> Painter {
    let (w, h) = (MEADOW_W, MEADOW_H);
    let mut p = Painter::hires(w as u32, h as u32);
    let base = (c.0, c.1, c.2, 1.0);
    p.rect(0.0, 11.0, w, h);
    p.fill_shader(linear(
        0.0,
        9.0,
        0.0,
        h,
        &[
            (0.0, lighter(base, 0.12)),
            (0.45, base),
            (1.0, darker(base, 0.62)),
        ],
    ));
    let mut rng = Rng::new(41);
    for row in 0..3 {
        let root = [15.0, 21.0, 29.0][row];
        let tint = [darker(base, 0.86), lighter(base, 0.1), darker(base, 0.94)][row];
        let n = 58;
        for k in 0..n {
            let x = (k as f32 + rng.range(-0.4, 0.4)) * w / n as f32;
            let len = rng.range(6.0, 12.0);
            let lean = rng.range(-3.5, 3.5);
            let col = mix(tint, (0.86, 0.9, 0.4, 1.0), rng.range(0.0, 0.28));
            for ox in [-w, 0.0, w] {
                if x + ox < -12.0 || x + ox > w + 12.0 {
                    continue;
                }
                p.taper(
                    &[
                        (x + ox, root),
                        (x + ox + lean * 0.35, root - len * 0.55),
                        (x + ox + lean, root - len),
                    ],
                    2.5,
                    0.4,
                    col,
                );
            }
        }
    }
    // clover: three round leaves, and a few pale heads
    for _ in 0..13 {
        let (x, y) = (rng.range(10.0, w - 10.0), rng.range(19.0, 26.0));
        for a in [-PI / 2.0, 0.5, PI - 0.5] {
            p.circle(x + a.cos() * 1.9, y + a.sin() * 1.9, 1.7);
            p.fill(lighter(base, 0.22));
        }
    }
    for _ in 0..5 {
        let (x, y) = (rng.range(10.0, w - 10.0), rng.range(15.0, 21.0));
        p.circle(x, y, 2.1);
        p.fill((1.0, 0.82, 0.88, 1.0));
        p.circle(x - 0.5, y - 0.6, 1.1);
        p.fill((1.0, 0.97, 0.98, 1.0));
    }
    p
}

/// Wildflowers: daisy, poppy, cornflower, buttercup, lavender.
pub fn wildflower(kind: usize) -> Painter {
    let (w, h) = (24.0, 38.0);
    let mut p = Painter::hires(w as u32, h as u32);
    let (cx, cy) = (12.0, 9.5);
    p.taper(
        &[(cx - 1.0, h), (cx + 1.2, h - 14.0), (cx, cy + 2.0)],
        2.2,
        1.3,
        LEAF,
    );
    for (d, y) in [(-1.0f32, h - 8.0), (1.0, h - 14.0)] {
        let leaf = [
            (cx, y),
            (cx + d * 4.0, y - 4.5),
            (cx + d * 8.0, y - 5.0),
            (cx + d * 5.0, y - 0.5),
        ];
        shape(&mut p, &leaf, LEAF, LEAF_SHADE, None);
    }
    let petals = |p: &mut Painter, n: usize, r: f32, wid: f32, c: Rgba| {
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU - PI / 2.0;
            p.save();
            p.translate(cx, cy);
            p.rotate(a);
            p.ellipse(r * 0.62, 0.0, r * 0.45, wid);
            p.fill(if k % 2 == 0 { c } else { darker(c, 0.93) });
            p.restore();
        }
    };
    match kind % WILD {
        0 => {
            petals(&mut p, 11, 8.0, 1.5, WHITE);
            p.circle(cx, cy, 2.9);
            p.fill(SUN);
            p.circle(cx - 0.7, cy - 0.8, 1.1);
            p.fill((1.0, 0.95, 0.6, 1.0));
        }
        1 => {
            let red = (0.98, 0.33, 0.24, 1.0);
            for (dx, dy, r) in [
                (-3.6f32, 0.5f32, 4.6f32),
                (3.6, 0.5, 4.6),
                (0.0, -2.6, 4.8),
                (0.0, 2.2, 4.4),
            ] {
                let c = lumpy(cx + dx, cy + dy, r, r * 0.9, 9, 0.05, 3);
                shape(&mut p, &c, red, (0.65, 0.08, 0.1, 0.7), Some(0.35));
            }
            p.circle(cx, cy, 2.1);
            p.fill((0.2, 0.1, 0.16, 1.0));
            for k in 0..7 {
                let a = k as f32 / 7.0 * TAU;
                p.circle(cx + a.cos() * 3.0, cy + a.sin() * 2.7, 0.45);
                p.fill((0.2, 0.1, 0.16, 0.9));
            }
        }
        2 => {
            petals(&mut p, 9, 8.0, 1.9, (0.42, 0.56, 0.98, 1.0));
            petals(&mut p, 5, 4.6, 1.3, (0.6, 0.46, 0.95, 1.0));
            p.circle(cx, cy, 1.5);
            p.fill((0.32, 0.24, 0.66, 1.0));
        }
        3 => {
            petals(&mut p, 5, 7.4, 2.9, (1.0, 0.87, 0.26, 1.0));
            p.circle(cx, cy, 2.1);
            p.fill((0.96, 0.66, 0.14, 1.0));
        }
        _ => {
            for k in 0..7 {
                let y = 3.0 + k as f32 * 2.7;
                let r = 1.5 + k as f32 * 0.2;
                for d in [-1.0f32, 1.0] {
                    p.ellipse(cx + d * r * 0.95, y, r, 1.5);
                    p.fill(if k % 2 == 0 {
                        (0.72, 0.56, 0.96, 1.0)
                    } else {
                        (0.62, 0.46, 0.9, 1.0)
                    });
                }
            }
        }
    }
    p.ink(INK_SOFT * 0.5);
    p
}

/// A run of white picket fence; tiles sideways.
pub fn fence() -> Painter {
    let mut p = Painter::hires(FENCE_W as u32, FENCE_H as u32);
    for y in [15.0f32, 28.0] {
        p.rect(0.0, y, FENCE_W, 3.6);
        p.fill((0.93, 0.92, 0.9, 1.0));
        p.rect(0.0, y + 2.7, FENCE_W, 0.9);
        p.fill((0.7, 0.71, 0.78, 1.0));
    }
    let n = 8;
    for k in 0..n {
        let cx = (k as f32 + 0.5) * FENCE_W / n as f32;
        let top = 3.0 + [0.0, 1.0, 0.4, 1.4, 0.2, 0.9, 1.2, 0.5][k];
        let lean = [0.0, 0.3, -0.2, 0.1, -0.4, 0.2, 0.0, -0.1][k];
        let pts = [
            (cx + lean - 3.9, top + 4.6),
            (cx + lean, top),
            (cx + lean + 3.9, top + 4.6),
            (cx + 3.9, FENCE_H),
            (cx - 3.9, FENCE_H),
        ];
        panel(&mut p, &pts, WHITE, WHITE_SHADE, Some(0.7));
        stroke_line(
            &mut p,
            &[(cx + 0.9, top + 9.0), (cx + 0.7, FENCE_H - 6.0)],
            (0.76, 0.76, 0.82, 0.55),
            0.6,
        );
        for y in [16.8f32, 29.8] {
            p.circle(cx, y, 0.75);
            p.fill((0.55, 0.55, 0.62, 0.9));
        }
    }
    p
}

// ───────────────────────────── dandelions ─────────────────────────────

/// How much fluff is left on a dandelion: 0 a yellow flower, 1 full, 2 half
/// blown, 3 bare.
pub fn dandelion(stage: usize) -> Painter {
    let (w, h) = (34.0, 50.0);
    let mut p = Painter::hires(w as u32, h as u32);
    let (cx, cy) = (17.0, 14.0);
    for (d, len) in [(-1.0f32, 12.0f32), (1.0, 10.0)] {
        // jagged dandelion leaves
        let pts = [
            (cx, h),
            (cx + d * len * 0.35, h - 5.0),
            (cx + d * len * 0.5, h - 3.8),
            (cx + d * len * 0.75, h - 8.0),
            (cx + d * len, h - 8.0),
            (cx + d * len * 0.8, h - 2.5),
            (cx + d * len * 0.3, h - 0.5),
        ];
        shape(&mut p, &pts, LEAF, LEAF_SHADE, Some(0.4));
    }
    p.taper(
        &[(cx + 0.6, h), (cx - 1.4, h - 18.0), (cx, cy + 1.0)],
        2.3,
        1.7,
        (0.6, 0.76, 0.4, 1.0),
    );
    if stage == 0 {
        for ring in 0..3 {
            let (n, r) = [(16, 7.6f32), (12, 5.2), (8, 2.8)][ring];
            for k in 0..n {
                let a = (k as f32 + ring as f32 * 0.5) / n as f32 * TAU;
                p.tuft(
                    cx + a.cos() * r * 0.3,
                    cy + a.sin() * r * 0.3,
                    a,
                    r,
                    2.4,
                    0.06,
                    mix(
                        (1.0, 0.76, 0.12, 1.0),
                        (1.0, 0.92, 0.42, 1.0),
                        ring as f32 / 2.0,
                    ),
                );
            }
        }
        p.ink(INK_SOFT * 0.45);
        return p;
    }
    if stage < 3 {
        // a hint of shade, so it shows up on a pale window too
        let (gx, gw) = if stage == 2 {
            (cx - 5.5, 8.5)
        } else {
            (cx, 14.5)
        };
        p.soft(gx, cy, gw, 14.5, (0.42, 0.47, 0.58, 0.3));
        p.soft(gx, cy, gw - 1.5, 13.0, (1.0, 1.0, 1.0, 0.5));
        for ring in 0..2 {
            let (n, r) = [(20, 11.5f32), (12, 7.6)][ring];
            for k in 0..n {
                let a = (k as f32 + ring as f32 * 0.5) / n as f32 * TAU;
                // half blown: the windward side has gone
                if stage == 2 && a.cos() > -0.15 {
                    continue;
                }
                let (tx, ty) = (cx + a.cos() * r, cy + a.sin() * r);
                stroke_line(
                    &mut p,
                    &[(cx + a.cos() * 2.5, cy + a.sin() * 2.5), (tx, ty)],
                    (0.82, 0.8, 0.74, 0.9),
                    0.45,
                );
                for b in [-0.9f32, -0.45, 0.0, 0.45, 0.9] {
                    stroke_line(
                        &mut p,
                        &[
                            (tx, ty),
                            (tx + (a + b).cos() * 3.1, ty + (a + b).sin() * 3.1),
                        ],
                        (1.0, 1.0, 1.0, 0.95),
                        0.5,
                    );
                }
            }
        }
    }
    p.circle(cx, cy, 2.6);
    p.fill((0.72, 0.6, 0.4, 1.0));
    p.circle(cx - 0.6, cy - 0.7, 1.0);
    p.fill((0.9, 0.82, 0.62, 1.0));
    p
}

/// One floating dandelion seed, hanging from its parachute.
pub fn seed(c: Rgb) -> Painter {
    let mut p = Painter::hires(24, 26);
    let (cx, cy) = (12.0, 11.0);
    let fluff = (c.0, c.1, c.2, 1.0);
    // a hint of shade, so it shows up on a pale window too
    p.soft(cx, cy - 3.0, 11.5, 9.0, (0.4, 0.46, 0.58, 0.42));
    p.soft(cx, cy - 2.5, 9.0, 6.2, (c.0, c.1, c.2, 0.45));
    for k in 0..11 {
        let a = PI + (k as f32 + 0.5) / 11.0 * PI;
        let r = 8.6 + if k % 2 == 0 { 0.8 } else { -0.6 };
        let tip = (cx + a.cos() * r, cy + a.sin() * r * 0.82);
        p.spline(&[
            (cx, cy),
            (cx + a.cos() * r * 0.5, cy + a.sin() * r * 0.55),
            tip,
        ]);
        p.stroke(fluff, 0.75, true);
        p.circle(tip.0, tip.1, 0.75);
        p.fill(fluff);
    }
    stroke_line(
        &mut p,
        &[(cx, cy), (cx + 0.2, cy + 9.0)],
        (0.62, 0.52, 0.38, 0.95),
        0.9,
    );
    p.ellipse(cx + 0.2, cy + 10.8, 1.2, 2.5);
    p.fill((0.5, 0.36, 0.22, 1.0));
    p
}

// ───────────────────────────── hay ─────────────────────────────

const STRAWS: [Rgba; 4] = [
    (0.97, 0.83, 0.46, 1.0),
    (0.9, 0.71, 0.32, 1.0),
    (0.84, 0.64, 0.28, 1.0),
    (0.99, 0.9, 0.6, 1.0),
];

/// Tile of tangled straw for hay piles.
pub fn hay_litter() -> Painter {
    let (w, h) = (192.0, 64.0);
    let mut p = Painter::new(w as u32, h as u32);
    p.paint_all(Src::Solid((0.74, 0.54, 0.22, 1.0)));
    let mut rng = Rng::new(23);
    for _ in 0..620 {
        let (x, y) = (rng.range(0.0, w), rng.range(0.0, h));
        let a = rng.normal(0.0, 0.45);
        let len = rng.range(7.0, 17.0);
        let bend = rng.range(-1.6, 1.6);
        let c = STRAWS[rng.below(STRAWS.len())];
        let wid = rng.range(0.9, 1.5);
        let (dx, dy) = (a.cos() * len, a.sin() * len);
        for ox in [-w, 0.0, w] {
            for oy in [-h, 0.0, h] {
                let (x, y) = (x + ox, y + oy);
                if x > -20.0 && x < w + 20.0 && y > -20.0 && y < h + 20.0 {
                    p.spline(&[
                        (x, y),
                        (x + dx * 0.5, y + dy * 0.5 + bend),
                        (x + dx, y + dy),
                    ]);
                    p.stroke(c, wid, true);
                }
            }
        }
    }
    p
}

/// A blown wisp of straw.
pub fn straw(v: usize) -> Painter {
    let mut p = Painter::hires(18, 8);
    let bend = [-1.8f32, 1.4, 0.4][v % 3];
    let c = STRAWS[v % 4];
    p.taper(&[(1.5, 4.0), (9.0, 4.0 + bend), (16.5, 4.0)], 1.7, 0.9, c);
    p.taper(
        &[(2.0, 3.6), (9.0, 3.6 + bend), (14.0, 3.7)],
        0.6,
        0.3,
        lighter(c, 0.5),
    );
    if v % 3 == 2 {
        p.taper(&[(6.0, 4.1), (11.0, 2.0)], 1.0, 0.5, c);
    }
    p
}

/// A round hay bale, seen end on: it rolls, so its spiral turns.
pub fn bale() -> Painter {
    let r = BALE_R;
    let d = r * 2.0 + 4.0;
    let mut p = Painter::hires(d as u32, d as u32);
    let c = d / 2.0;
    let mut rng = Rng::new(9);
    // whiskery edge
    for k in 0..46 {
        let a = k as f32 / 46.0 * TAU + rng.range(-0.05, 0.05);
        let len = rng.range(1.6, 3.4);
        p.tuft(
            c + a.cos() * (r - 1.5),
            c + a.sin() * (r - 1.5),
            a + rng.range(-0.5, 0.5),
            len,
            1.5,
            0.1,
            STRAWS[k % 3],
        );
    }
    let ring = lumpy(c, c, r, r, 18, 0.01, 4);
    shape(&mut p, &ring, STRAW, STRAW_SHADE, Some(0.8));
    p.blob(&ring);
    p.clip();
    // the rolled-up spiral, and loose straws following it
    let mut pts = vec![];
    for i in 0..=64 {
        let t = i as f32 / 64.0;
        let a = t * TAU * 3.2;
        pts.push((c + a.cos() * r * 0.93 * t, c + a.sin() * r * 0.93 * t));
    }
    p.spline(&pts);
    p.stroke((0.66, 0.44, 0.16, 0.75), 1.1, true);
    for _ in 0..90 {
        let a = rng.range(0.0, TAU);
        let rr = rng.range(2.0, r - 1.0);
        let da = rng.range(2.5, 6.0) / rr.max(3.0);
        let col = STRAWS[rng.below(4)];
        p.spline(&[
            (c + a.cos() * rr, c + a.sin() * rr),
            (
                c + (a + da * 0.5).cos() * (rr + 0.4),
                c + (a + da * 0.5).sin() * (rr + 0.4),
            ),
            (c + (a + da).cos() * rr, c + (a + da).sin() * rr),
        ]);
        p.stroke((col.0, col.1, col.2, 0.8), 0.7, true);
    }
    p.unclip();
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── sunflowers ─────────────────────────────

/// `look` turns the flower's face: -2 (left) .. 2 (right).
pub fn sunflower(look: i32) -> Painter {
    let (w, h) = (SUN_W, SUN_H);
    let mut p = yard(w, h);
    let k = look as f32 / 2.0;
    let (cx, cy) = (w / 2.0 + k * 2.2, 23.0 - k.abs() * 0.6);
    let root = w / 2.0;
    p.taper(
        &[
            (root, h),
            (root - 1.6, h - 34.0),
            (root + 0.5, h - 60.0),
            (cx, cy + 6.0),
        ],
        4.2,
        2.8,
        LEAF,
    );
    for (d, y, s) in [
        (-1.0f32, h - 22.0, 1.0f32),
        (1.0, h - 34.0, 0.95),
        (-1.0, h - 50.0, 0.72),
    ] {
        // heart-shaped leaves on little stalks
        let x0 = root - 0.8;
        let leaf = [
            (x0 + d * 2.0, y),
            (x0 + d * 8.0 * s, y - 7.5 * s),
            (x0 + d * 15.0 * s, y - 6.5 * s),
            (x0 + d * 20.0 * s, y + 0.5 * s),
            (x0 + d * 12.0 * s, y + 4.5 * s),
            (x0 + d * 6.0 * s, y + 3.5 * s),
        ];
        shape(&mut p, &leaf, LEAF, LEAF_SHADE, Some(0.5));
        p.spline(&[
            (x0 + d * 2.0, y),
            (x0 + d * 10.0 * s, y - 2.0 * s),
            (x0 + d * 18.0 * s, y + 0.2 * s),
        ]);
        p.stroke((0.62, 0.8, 0.42, 0.8), 0.6, true);
    }
    // two rings of petals, foreshortened as the face turns
    let sq = 1.0 - k.abs() * 0.22;
    for ring in 0..2 {
        let n = 15;
        for i in 0..n {
            let a = (i as f32 + ring as f32 * 0.5) / n as f32 * TAU;
            let (r0, len) = (7.0, if ring == 0 { 13.5 } else { 11.5 });
            let (ca, sa) = (a.cos(), a.sin());
            let at = |r: f32, o: f32| (cx + (ca * r - sa * o) * sq, cy + sa * r + ca * o);
            let pts = [
                at(r0, -1.9),
                at(r0 + len * 0.55, -2.7),
                at(r0 + len, 0.0),
                at(r0 + len * 0.55, 2.7),
                at(r0, 1.9),
            ];
            let c = if ring == 0 {
                (0.98, 0.68, 0.14, 1.0)
            } else {
                SUN
            };
            p.blob(&pts);
            p.fill(c);
            p.blob(&pts);
            p.stroke(darker(c, 0.78), 0.35, true);
        }
    }
    let hx = cx + k * 2.4;
    let disc = lumpy(hx, cy, 9.6 * sq, 9.6, 16, 0.01, 2);
    shape(
        &mut p,
        &disc,
        (0.52, 0.32, 0.18, 1.0),
        (0.22, 0.1, 0.06, 0.85),
        Some(0.6),
    );
    // seeds in a golden-angle spiral
    for i in 0..58 {
        let a = i as f32 * 2.399_963;
        let r = (i as f32 / 58.0).sqrt() * 8.4;
        p.circle(hx + a.cos() * r * sq, cy + a.sin() * r, 0.55);
        p.fill(if i < 18 {
            (0.82, 0.62, 0.28, 0.95)
        } else {
            (0.32, 0.17, 0.1, 0.9)
        });
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── windmill ─────────────────────────────

pub fn mill() -> Painter {
    let (w, h) = (MILL_W, MILL_H);
    let mut p = yard(w, h);
    let cx = w / 2.0;
    let tower = [
        (cx - 18.0, 46.0),
        (cx + 18.0, 46.0),
        (cx + 31.0, h),
        (cx - 31.0, h),
    ];
    panel(
        &mut p,
        &tower,
        (1.0, 0.95, 0.86, 1.0),
        (0.74, 0.58, 0.46, 0.75),
        Some(1.0),
    );
    poly(&mut p, &tower);
    p.clip();
    // a few courses of brick showing through the plaster
    for (x, y) in [
        (cx - 20.0, 72.0),
        (cx + 12.0, 88.0),
        (cx - 24.0, 118.0),
        (cx + 18.0, 136.0),
        (cx + 4.0, 62.0),
    ] {
        for (dx, dy) in [(0.0f32, 0.0f32), (8.0, 0.0), (4.0, 4.4)] {
            let b = [
                (x + dx, y + dy),
                (x + dx + 6.6, y + dy),
                (x + dx + 6.6, y + dy + 3.2),
                (x + dx, y + dy + 3.2),
            ];
            poly(&mut p, &b);
            p.fill((0.9, 0.68, 0.54, 0.75));
        }
    }
    // a stone foot
    p.rect(0.0, h - 9.0, w, 9.0);
    p.fill((0.78, 0.72, 0.68, 1.0));
    for k in 0..9 {
        p.move_to(12.0 + k as f32 * 9.0, h - 9.0);
        p.line_to(12.0 + k as f32 * 9.0, h);
    }
    p.move_to(0.0, h - 9.0);
    p.line_to(w, h - 9.0);
    p.stroke((0.56, 0.5, 0.48, 0.8), 0.8, true);
    p.unclip();
    // balcony
    p.rect(cx - 27.0, 93.0, 54.0, 3.4);
    p.fill(WOOD);
    for k in 0..8 {
        let x = cx - 25.5 + k as f32 * 7.3;
        p.rect(x - 0.7, 84.0, 1.4, 9.0);
        p.fill(darker(WOOD, 0.85));
    }
    p.rect(cx - 27.0, 83.0, 54.0, 1.9);
    p.fill(lighter(WOOD, 0.12));
    // door, round-topped, with one little window above
    let door: Vec<Pt> = vec![
        (cx - 8.0, h - 2.0),
        (cx - 8.0, h - 20.0),
        (cx - 6.0, h - 27.0),
        (cx, h - 30.0),
        (cx + 6.0, h - 27.0),
        (cx + 8.0, h - 20.0),
        (cx + 8.0, h - 2.0),
    ];
    panel(
        &mut p,
        &door,
        (0.36, 0.56, 0.62, 1.0),
        (0.14, 0.28, 0.36, 0.8),
        Some(0.9),
    );
    for dx in [-3.0f32, 2.8] {
        stroke_line(
            &mut p,
            &[(cx + dx, h - 27.0), (cx + dx, h - 3.0)],
            (0.2, 0.36, 0.42, 0.7),
            0.6,
        );
    }
    p.circle(cx + 5.0, h - 14.0, 1.1);
    p.fill((1.0, 0.84, 0.4, 1.0));
    p.circle(cx, 72.0, 5.4);
    p.fill(WOOD);
    p.circle(cx, 72.0, 4.0);
    p.fill((0.6, 0.82, 0.94, 1.0));
    stroke_line(&mut p, &[(cx - 4.0, 72.0), (cx + 4.0, 72.0)], WOOD, 0.9);
    stroke_line(&mut p, &[(cx, 68.0), (cx, 76.0)], WOOD, 0.9);
    // red cap
    let cap: Vec<Pt> = vec![
        (cx - 22.0, 47.5),
        (cx - 19.0, 33.0),
        (cx - 9.0, 22.5),
        (cx, 19.0),
        (cx + 9.0, 22.5),
        (cx + 19.0, 33.0),
        (cx + 22.0, 47.5),
        (cx, 49.5),
    ];
    shape(&mut p, &cap, RED, RED_SHADE, Some(0.9));
    p.blob(&cap);
    p.clip();
    for row in 0..4 {
        let y = 28.0 + row as f32 * 6.0;
        let pts: Vec<Pt> = (0..9)
            .map(|i| (cx - 24.0 + i as f32 * 6.0 + (row % 2) as f32 * 3.0, y))
            .collect();
        p.scallops(&pts, 3.0, (0.58, 0.1, 0.12, 0.6), 0.7);
    }
    p.unclip();
    p.ink(INK);
    p
}

/// The four sails, centred: they turn around the hub.
pub fn sails() -> Painter {
    let s = SAILS;
    let mut p = yard(s, s);
    let c = s / 2.0;
    for k in 0..4 {
        p.save();
        p.translate(c, c);
        p.rotate(k as f32 * PI / 2.0 + 0.35);
        // canvas stretched over a lattice, on one side of the spar
        let cloth = [(18.0, 1.5), (69.0, 1.5), (69.0, 17.0), (18.0, 14.0)];
        poly(&mut p, &cloth);
        p.fill((1.0, 0.98, 0.92, 0.96));
        for i in 0..7 {
            let x = 18.0 + i as f32 * 8.5;
            let y = 14.0 + i as f32 * 0.5;
            stroke_line(&mut p, &[(x, 1.0), (x, y)], darker(WOOD, 0.9), 1.1);
        }
        stroke_line(&mut p, &[(18.0, 7.8), (69.0, 9.0)], darker(WOOD, 0.9), 0.9);
        poly(&mut p, &cloth);
        p.stroke(darker(WOOD, 0.8), 1.4, true);
        p.taper(&[(0.0, 0.0), (36.0, 0.0), (71.0, 0.0)], 4.4, 2.6, WOOD);
        p.restore();
    }
    p.ink(INK_SOFT);
    p.circle(c, c, 5.6);
    p.fill(darker(WOOD, 0.62));
    p.circle(c, c, 4.2);
    p.fill(WOOD);
    p.circle(c - 1.2, c - 1.2, 1.4);
    p.fill(lighter(WOOD, 0.5));
    p
}

// ───────────────────────────── barn ─────────────────────────────

/// `open` 0 shut, 1 ajar, 2 wide open with somebody (`who`) looking out.
pub fn barn(open: usize, who: usize) -> Painter {
    let (w, h) = (BARN_W, BARN_H);
    let mut p = yard(w, h);
    let cx = w / 2.0;
    let wall = [
        (cx - 62.0, h),
        (cx - 62.0, 62.0),
        (cx - 43.0, 30.0),
        (cx, 11.0),
        (cx + 43.0, 30.0),
        (cx + 62.0, 62.0),
        (cx + 62.0, h),
    ];
    panel(&mut p, &wall, RED, RED_SHADE, Some(1.0));
    poly(&mut p, &wall);
    p.clip();
    for k in 0..17 {
        let x = cx - 62.0 + k as f32 * 7.75;
        stroke_line(&mut p, &[(x, 8.0), (x, h)], (0.56, 0.08, 0.1, 0.4), 0.8);
    }
    p.rect(0.0, h - 6.0, w, 6.0);
    p.fill((0.72, 0.68, 0.66, 1.0));
    p.unclip();
    // gambrel roof: shingled eaves with a white edge
    let eaves = [
        (cx - 70.0, 66.0),
        (cx - 47.0, 27.0),
        (cx, 6.0),
        (cx + 47.0, 27.0),
        (cx + 70.0, 66.0),
    ];
    stroke_line(&mut p, &eaves, (0.36, 0.22, 0.24, 1.0), 9.0);
    stroke_line(&mut p, &eaves, (0.56, 0.4, 0.38, 1.0), 6.0);
    let trim: Vec<Pt> = vec![
        (cx - 62.5, 66.0),
        (cx - 42.5, 33.0),
        (cx, 14.0),
        (cx + 42.5, 33.0),
        (cx + 62.5, 66.0),
    ];
    stroke_line(&mut p, &trim, WHITE, 3.0);
    // hayloft, with hay spilling out
    let loft = [
        (cx - 13.0, 54.0),
        (cx - 13.0, 38.0),
        (cx, 29.0),
        (cx + 13.0, 38.0),
        (cx + 13.0, 54.0),
    ];
    poly(&mut p, &loft);
    p.fill((0.26, 0.12, 0.12, 1.0));
    poly(&mut p, &loft);
    p.clip();
    let heap = lumpy(cx, 55.0, 14.0, 10.0, 12, 0.06, 3);
    shape(&mut p, &heap, STRAW, STRAW_SHADE, None);
    p.unclip();
    poly(&mut p, &loft);
    p.stroke(WHITE, 2.6, true);
    for (i, x) in [-9.0f32, -5.0, -1.0, 3.5, 8.0].iter().enumerate() {
        p.tuft(
            cx + x,
            53.0,
            PI / 2.0 + x * 0.04,
            5.0 + (i % 2) as f32 * 2.6,
            2.8,
            0.1,
            STRAWS[i % 4],
        );
    }
    // doorway
    let (dl, dr, dt) = (cx - 26.0, cx + 26.0, 74.0);
    let hole = [(dl, h - 2.0), (dl, dt), (dr, dt), (dr, h - 2.0)];
    if open > 0 {
        poly(&mut p, &hole);
        p.fill_shader(linear(
            0.0,
            dt,
            0.0,
            h,
            &[(0.0, (0.22, 0.1, 0.1, 1.0)), (1.0, (0.52, 0.3, 0.16, 1.0))],
        ));
        p.soft(cx + 12.0, dt + 12.0, 22.0, 18.0, (1.0, 0.78, 0.36, 0.55));
        poly(&mut p, &hole);
        p.clip();
        let floor = lumpy(cx, h + 2.0, 30.0, 9.0, 14, 0.05, 8);
        shape(&mut p, &floor, STRAW, STRAW_SHADE, None);
        if open > 1 {
            p.save();
            let (s, x, y) = (1.28, cx - 1.0, h - 27.0);
            p.translate(x, y);
            p.scale(s, s);
            super::countryfolk::peeker(&mut p, who % PEEKERS);
            p.restore();
        }
        p.unclip();
    }
    let plank = |p: &mut Painter, pts: [Pt; 4], cross: bool| {
        panel(p, &pts, lighter(RED, 0.04), RED_SHADE, None);
        if cross {
            stroke_line(p, &[pts[0], pts[2]], WHITE, 2.4);
            stroke_line(p, &[pts[1], pts[3]], WHITE, 2.4);
        }
        poly(p, &pts);
        p.stroke(WHITE, 2.6, true);
    };
    let bot = h - 2.0;
    match open {
        0 => {
            plank(&mut p, [(dl, dt), (cx, dt), (cx, bot), (dl, bot)], true);
            plank(&mut p, [(cx, dt), (dr, dt), (dr, bot), (cx, bot)], true);
            for d in [-3.2f32, 3.2] {
                p.circle(cx + d, 104.0, 1.2);
                p.fill((0.3, 0.2, 0.2, 1.0));
            }
        }
        n => {
            // doors swung outwards, foreshortened
            let k = if n == 1 { 14.0 } else { 21.0 };
            let inner = if n == 1 { 12.0 } else { 0.0 };
            plank(
                &mut p,
                [
                    (dl + inner, dt + 2.5),
                    (dl - k + inner, dt - 2.5),
                    (dl - k + inner, bot + 1.0),
                    (dl + inner, bot),
                ],
                true,
            );
            plank(
                &mut p,
                [
                    (dr - inner, dt + 2.5),
                    (dr + k - inner, dt - 2.5),
                    (dr + k - inner, bot + 1.0),
                    (dr - inner, bot),
                ],
                true,
            );
        }
    }
    p.ink(INK);
    p
}

// ───────────────────────────── sky ─────────────────────────────

/// Two colours for each balloon's stripes.
const BALLOON_COLORS: [(Rgba, Rgba); BALLOONS] = [
    ((0.98, 0.45, 0.4, 1.0), (1.0, 0.93, 0.8, 1.0)),
    ((1.0, 0.8, 0.3, 1.0), (1.0, 0.55, 0.3, 1.0)),
    ((0.4, 0.72, 0.9, 1.0), (1.0, 0.97, 0.9, 1.0)),
    ((0.56, 0.78, 0.46, 1.0), (1.0, 0.9, 0.5, 1.0)),
];

pub fn balloon(scheme: usize) -> Painter {
    let (w, h) = (BALLOON_W, BALLOON_H);
    let mut p = Painter::hires(w as u32, h as u32);
    let (cx, cy, r) = (w / 2.0, 41.0, 38.0);
    let (a, b) = BALLOON_COLORS[scheme % BALLOONS];
    // ropes and a wicker basket
    for d in [-1.0f32, -0.35, 0.35, 1.0] {
        stroke_line(
            &mut p,
            &[(cx + d * 12.0, cy + r + 4.0), (cx + d * 7.6, h - 16.0)],
            (0.5, 0.36, 0.24, 1.0),
            0.8,
        );
    }
    let basket = [
        (cx - 9.0, h - 17.0),
        (cx + 9.0, h - 17.0),
        (cx + 7.6, h - 2.0),
        (cx - 7.6, h - 2.0),
    ];
    panel(&mut p, &basket, WOOD, WOOD_SHADE, Some(0.8));
    for k in 0..3 {
        let y = h - 13.0 + k as f32 * 3.6;
        stroke_line(
            &mut p,
            &[(cx - 8.4, y), (cx + 8.4, y)],
            (0.48, 0.3, 0.16, 0.75),
            0.7,
        );
    }
    p.rect(cx - 10.0, h - 18.5, 20.0, 2.8);
    p.fill(lighter(WOOD, 0.2));
    let env: Vec<Pt> = vec![
        (cx, cy - r),
        (cx + r * 0.72, cy - r * 0.72),
        (cx + r, cy),
        (cx + r * 0.8, cy + r * 0.55),
        (cx + 13.0, cy + r + 5.0),
        (cx, cy + r + 6.5),
        (cx - 13.0, cy + r + 5.0),
        (cx - r * 0.8, cy + r * 0.55),
        (cx - r, cy),
        (cx - r * 0.72, cy - r * 0.72),
    ];
    p.blob(&env);
    p.fill(b);
    p.blob(&env);
    p.clip();
    // gores: each stripe bulges out from the crown to the mouth
    let edge = |k: f32| -> Vec<Pt> {
        (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                let y = cy - r + t * (2.0 * r + 8.0);
                let bulge = (t * PI).sin().max(0.0).powf(0.7) * r * 1.02 + t * t * 9.0;
                (cx + k * bulge, y)
            })
            .collect()
    };
    for (k0, k1) in [(-1.1f32, -0.72f32), (-0.26, 0.26), (0.72, 1.1)] {
        let mut pts = edge(k0);
        let mut back = edge(k1);
        back.reverse();
        pts.extend(back);
        poly(&mut p, &pts);
        p.fill(a);
    }
    // a band of bunting round the middle
    p.spline(&[(cx - r, cy + 6.0), (cx, cy + 13.0), (cx + r, cy + 6.0)]);
    p.stroke(WHITE, 4.6, true);
    for k in 0..9 {
        let t = (k as f32 + 0.5) / 9.0 * 2.0 - 1.0;
        let (x, y) = (cx + t * r, cy + 13.0 - t * t * 7.0);
        poly(
            &mut p,
            &[(x - 3.0, y - 1.6), (x + 3.0, y - 1.6), (x, y + 2.6)],
        );
        p.fill(darker(a, 0.82));
    }
    p.soft(
        cx + r * 0.75,
        cy + 6.0,
        r * 0.6,
        r * 1.2,
        (0.3, 0.15, 0.35, 0.28),
    );
    p.soft(
        cx - r * 0.42,
        cy - r * 0.45,
        r * 0.34,
        r * 0.4,
        (1.0, 1.0, 1.0, 0.55),
    );
    p.unclip();
    p.ink(INK);
    p
}

/// A fat summer cloud.
pub fn cloud(v: usize) -> Painter {
    let (w, h) = [(210.0f32, 84.0f32), (160.0, 66.0), (120.0, 50.0)][v % CLOUDS];
    let mut p = Painter::hires(w as u32, h as u32);
    let mut rng = Rng::new(60 + v as u64);
    let base = h - 6.0;
    let mut puffs: Vec<(f32, f32, f32)> = vec![];
    let n = 7 - v % CLOUDS;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let big = if k % 2 == 1 { 1.16 } else { 0.8 };
        let r = h * (0.18 + 0.23 * (t * PI).sin()) * big * rng.range(0.95, 1.06);
        let x = (r + 3.0) + t * (w - 2.0 * r - 6.0);
        puffs.push((x, (base - r * 0.82).max(r + 2.0), r));
    }
    let all = |p: &mut Painter, dx: f32, dy: f32, k: f32, c: Rgba| {
        for &(x, y, r) in &puffs {
            p.circle(x + dx, y + dy, r * k);
            p.fill(c);
        }
    };
    all(&mut p, 0.0, 2.0, 1.0, (0.78, 0.86, 0.96, 1.0));
    let (x0, x1) = (puffs[0].0, puffs[n - 1].0);
    p.rect(x0, base - 12.0, x1 - x0, 13.0);
    p.fill((0.78, 0.86, 0.96, 1.0));
    all(&mut p, -0.5, -1.0, 0.93, (0.93, 0.96, 1.0, 1.0));
    all(&mut p, -2.5, -3.5, 0.74, (1.0, 1.0, 1.0, 1.0));
    // keep it airy: fade out towards the flat bottom
    let data_h = p.pm.height() as usize;
    let data_w = p.pm.width() as usize;
    for (i, px) in
        p.pm.data_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
    {
        let t = (i / data_w) as f32 / data_h as f32;
        let a = 0.95 - 0.3 * ((t - 0.55) / 0.45).clamp(0.0, 1.0);
        for c in px {
            *c = (*c as f32 * a) as u8;
        }
    }
    p
}

// ───────────────────────────── picnic ─────────────────────────────

pub fn picnic(bites: usize) -> Painter {
    let (w, h) = (PICNIC_W, PICNIC_H);
    let mut p = yard(w, h);
    let cloth: [Pt; 4] = [
        (22.0, h - 19.0),
        (w - 24.0, h - 19.0),
        (w - 2.0, h - 2.0),
        (2.0, h - 2.0),
    ];
    poly(&mut p, &cloth);
    p.fill(WHITE);
    poly(&mut p, &cloth);
    p.clip();
    // gingham, in perspective
    let at = |u: f32, v: f32| {
        let l = 22.0 + (2.0 - 22.0) * v;
        let r = (w - 24.0) + 22.0 * v;
        (l + (r - l) * u, h - 19.0 + 17.0 * v)
    };
    for k in 0..7 {
        let (u0, u1) = (k as f32 / 7.0, (k as f32 + 0.5) / 7.0);
        poly(
            &mut p,
            &[at(u0, 0.0), at(u1, 0.0), at(u1, 1.0), at(u0, 1.0)],
        );
        p.fill((0.94, 0.28, 0.28, 0.55));
    }
    for k in 0..3 {
        let (v0, v1) = (k as f32 / 3.0, (k as f32 + 0.5) / 3.0);
        poly(
            &mut p,
            &[at(0.0, v0), at(1.0, v0), at(1.0, v1), at(0.0, v1)],
        );
        p.fill((0.94, 0.28, 0.28, 0.5));
    }
    p.unclip();
    poly(&mut p, &cloth);
    p.stroke((0.7, 0.2, 0.22, 1.0), 0.9, true);
    for x in [28.0f32, 66.0, 100.0] {
        p.soft(x, h - 9.0, 17.0, 4.0, (0.4, 0.1, 0.15, 0.3));
    }
    // wicker basket with a cloth peeking out
    let by = h - 9.0;
    p.spline(&[(13.0, by - 17.0), (28.0, by - 40.0), (43.0, by - 17.0)]);
    p.stroke(lighter(WOOD, 0.1), 4.2, true);
    let peek = lumpy(28.0, by - 19.0, 13.0, 6.0, 12, 0.05, 2);
    shape(
        &mut p,
        &peek,
        (1.0, 0.95, 0.75, 1.0),
        (0.8, 0.6, 0.36, 0.6),
        Some(0.5),
    );
    let basket = [(11.0, by - 19.0), (45.0, by - 19.0), (42.0, by), (14.0, by)];
    panel(
        &mut p,
        &basket,
        (0.84, 0.62, 0.36, 1.0),
        WOOD_SHADE,
        Some(0.8),
    );
    poly(&mut p, &basket);
    p.clip();
    for row in 0..5 {
        let y = by - 16.5 + row as f32 * 4.0;
        for k in 0..8 {
            let x = 10.0 + k as f32 * 5.0 + (row % 2) as f32 * 2.5;
            p.ellipse(x, y, 2.2, 1.3);
            p.fill((0.68, 0.45, 0.22, 0.75));
        }
    }
    p.unclip();
    p.rect(9.5, by - 20.5, 37.0, 3.2);
    p.fill((0.74, 0.5, 0.28, 1.0));
    // a jug of lemonade
    let (jx, jy) = (62.0, h - 8.0);
    p.spline(&[
        (jx + 7.0, jy - 18.0),
        (jx + 13.0, jy - 16.0),
        (jx + 12.0, jy - 8.0),
        (jx + 7.5, jy - 6.0),
    ]);
    p.stroke((0.74, 0.88, 0.94, 1.0), 2.0, true);
    let jug = [
        (jx - 6.5, jy - 24.0),
        (jx + 6.5, jy - 24.0),
        (jx + 8.0, jy),
        (jx - 8.0, jy),
    ];
    poly(&mut p, &jug);
    p.fill((0.86, 0.95, 0.98, 1.0));
    poly(&mut p, &jug);
    p.clip();
    p.rect(jx - 9.0, jy - 18.0, 18.0, 19.0);
    p.fill_shader(linear(
        0.0,
        jy - 18.0,
        0.0,
        jy,
        &[(0.0, (1.0, 0.93, 0.5, 1.0)), (1.0, (1.0, 0.8, 0.3, 1.0))],
    ));
    p.circle(jx + 1.5, jy - 10.0, 4.2);
    p.fill((1.0, 0.86, 0.26, 1.0));
    p.circle(jx + 1.5, jy - 10.0, 3.2);
    p.fill((1.0, 0.97, 0.7, 1.0));
    for k in 0..3 {
        let a = k as f32 * PI / 3.0;
        stroke_line(
            &mut p,
            &[
                (jx + 1.5 - a.cos() * 3.0, jy - 10.0 - a.sin() * 3.0),
                (jx + 1.5 + a.cos() * 3.0, jy - 10.0 + a.sin() * 3.0),
            ],
            (1.0, 0.84, 0.3, 1.0),
            0.6,
        );
    }
    p.rect(jx - 5.2, jy - 22.0, 1.8, 18.0);
    p.fill((1.0, 1.0, 1.0, 0.75));
    p.unclip();
    poly(&mut p, &jug);
    p.stroke((0.56, 0.72, 0.8, 1.0), 0.9, true);
    // a big slice of watermelon that gets eaten from the top corner
    let (mx, my) = (101.0, h - 8.5);
    let r = 20.0;
    let wedge = |p: &mut Painter, r: f32, lift: f32| {
        p.new_sub();
        p.move_to(mx - r, my - 13.0 + lift);
        p.curve_to(
            mx - r * 0.9,
            my + 4.0,
            mx + r * 0.9,
            my + 4.0,
            mx + r,
            my - 13.0 + lift,
        );
        p.close();
    };
    if bites < BITES {
        // the flesh rises to a point
        let flesh = [
            (mx - r + 2.5, my - 12.0),
            (mx - 1.0, my - 35.0),
            (mx + 2.0, my - 35.0),
            (mx + r - 2.5, my - 12.0),
            (mx + 10.0, my - 3.0),
            (mx - 10.0, my - 3.0),
        ];
        let eaten: Vec<Pt> = [
            (mx + 1.0, my - 35.0),
            (mx + 9.5, my - 26.0),
            (mx - 7.5, my - 25.0),
            (mx + 1.5, my - 19.0),
            (mx + 15.0, my - 15.0),
        ][..[0, 2, 4, 5][bites]]
            .to_vec();
        poly(&mut p, &flesh);
        p.fill_shader(linear(
            0.0,
            my - 36.0,
            0.0,
            my,
            &[
                (0.0, (1.0, 0.42, 0.42, 1.0)),
                (1.0, (0.96, 0.28, 0.34, 1.0)),
            ],
        ));
        for (dx, dy) in [
            (-8.0f32, -14.0f32),
            (-2.5, -18.0),
            (4.0, -13.0),
            (9.5, -14.0),
            (-4.5, -9.0),
            (0.5, -26.0),
        ] {
            if eaten
                .iter()
                .any(|e| (e.0 - mx - dx).hypot(e.1 - my - dy) < 9.0)
            {
                continue;
            }
            p.ellipse(mx + dx, my + dy, 0.9, 1.5);
            p.fill((0.2, 0.1, 0.1, 1.0));
        }
        for (x, y) in eaten {
            p.circle(x, y, 7.4);
            p.erase();
        }
        if bites > 1 {
            p.circle(mx, my - 35.0, 8.0);
            p.erase();
        }
    }
    wedge(&mut p, r, 0.0);
    p.fill((0.3, 0.62, 0.3, 1.0));
    wedge(&mut p, r - 2.0, 0.0);
    p.fill((0.93, 0.98, 0.8, 1.0));
    if bites < BITES {
        wedge(&mut p, r - 4.0, 0.0);
        p.fill((0.98, 0.34, 0.38, 1.0));
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── washing line ─────────────────────────────

/// Washing: shirt, sock, towel, little dress, sock, dungarees. Hangs from the
/// top middle of its sprite.
pub fn laundry(kind: usize) -> Painter {
    let (w, h) = (40.0, 46.0);
    let mut p = Painter::hires(w as u32, h as u32);
    let cx = w / 2.0;
    let top = 4.0;
    let mut pegs = vec![cx - 8.0, cx + 8.0];
    match kind % LAUNDRY {
        0 => {
            let c = (0.6, 0.8, 0.96, 1.0);
            let shirt = [
                (cx - 8.0, top),
                (cx - 3.0, top + 2.4),
                (cx + 3.0, top + 2.4),
                (cx + 8.0, top),
                (cx + 17.0, top + 9.0),
                (cx + 12.5, top + 14.5),
                (cx + 9.5, top + 12.0),
                (cx + 10.5, top + 29.0),
                (cx, top + 30.5),
                (cx - 10.5, top + 29.0),
                (cx - 9.5, top + 12.0),
                (cx - 12.5, top + 14.5),
                (cx - 17.0, top + 9.0),
            ];
            panel(&mut p, &shirt, c, (0.26, 0.42, 0.66, 0.7), Some(0.7));
            poly(&mut p, &shirt);
            p.clip();
            for k in 0..3 {
                p.rect(0.0, top + 14.0 + k as f32 * 5.6, w, 2.4);
                p.fill((1.0, 1.0, 1.0, 0.8));
            }
            p.unclip();
        }
        1 | 4 => {
            let c = if kind % LAUNDRY == 1 {
                (1.0, 0.66, 0.4, 1.0)
            } else {
                (0.96, 0.56, 0.68, 1.0)
            };
            pegs = vec![cx];
            let sock = [
                (cx - 4.6, top),
                (cx + 4.6, top),
                (cx + 4.8, top + 13.0),
                (cx + 12.0, top + 18.0),
                (cx + 11.5, top + 23.5),
                (cx + 2.0, top + 24.0),
                (cx - 4.6, top + 18.0),
            ];
            shape(&mut p, &sock, c, darker(c, 0.5), Some(0.6));
            p.blob(&sock);
            p.clip();
            for y in [top + 5.0, top + 10.0] {
                p.rect(0.0, y, w, 2.0);
                p.fill((1.0, 1.0, 1.0, 0.85));
            }
            p.circle(cx + 11.0, top + 21.0, 4.0);
            p.fill((1.0, 1.0, 1.0, 0.85));
            p.unclip();
        }
        2 => {
            let c = (1.0, 0.95, 0.82, 1.0);
            let towel = [
                (cx - 12.0, top),
                (cx + 12.0, top),
                (cx + 12.4, top + 33.0),
                (cx + 4.0, top + 32.0),
                (cx - 4.0, top + 33.4),
                (cx - 12.4, top + 32.2),
            ];
            panel(&mut p, &towel, c, (0.72, 0.58, 0.4, 0.6), Some(0.7));
            poly(&mut p, &towel);
            p.clip();
            for k in 0..3 {
                p.rect(cx - 10.5 + k as f32 * 8.4, 0.0, 4.2, h);
                p.fill((0.95, 0.34, 0.34, 0.42));
            }
            for k in 0..4 {
                p.rect(0.0, top + 2.0 + k as f32 * 8.4, w, 4.2);
                p.fill((0.95, 0.34, 0.34, 0.42));
            }
            p.unclip();
        }
        3 => {
            let c = (1.0, 0.84, 0.4, 1.0);
            let dress = [
                (cx - 7.5, top),
                (cx - 3.5, top + 3.5),
                (cx + 3.5, top + 3.5),
                (cx + 7.5, top),
                (cx + 8.2, top + 8.0),
                (cx + 5.6, top + 13.5),
                (cx + 14.5, top + 33.0),
                (cx, top + 35.5),
                (cx - 14.5, top + 33.0),
                (cx - 5.6, top + 13.5),
                (cx - 8.2, top + 8.0),
            ];
            panel(&mut p, &dress, c, (0.8, 0.5, 0.14, 0.7), Some(0.7));
            poly(&mut p, &dress);
            p.clip();
            for (dx, dy) in [
                (-6.0f32, 22.0f32),
                (2.0, 19.0),
                (7.5, 26.0),
                (-1.0, 28.0),
                (-9.5, 30.0),
            ] {
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU;
                    p.circle(cx + dx + a.cos() * 1.5, top + dy + a.sin() * 1.5, 1.1);
                    p.fill(WHITE);
                }
                p.circle(cx + dx, top + dy, 0.9);
                p.fill((1.0, 0.6, 0.2, 1.0));
            }
            p.rect(0.0, top + 12.4, w, 2.4);
            p.fill((0.95, 0.5, 0.42, 1.0));
            p.unclip();
        }
        _ => {
            let c = (0.4, 0.56, 0.82, 1.0);
            let dung = [
                (cx - 6.0, top + 1.0),
                (cx + 6.0, top + 1.0),
                (cx + 7.0, top + 11.0),
                (cx + 10.0, top + 14.0),
                (cx + 11.5, top + 36.0),
                (cx + 2.0, top + 36.0),
                (cx, top + 22.0),
                (cx - 2.0, top + 36.0),
                (cx - 11.5, top + 36.0),
                (cx - 10.0, top + 14.0),
                (cx - 7.0, top + 11.0),
            ];
            panel(&mut p, &dung, c, (0.14, 0.24, 0.5, 0.75), Some(0.7));
            p.rect(cx - 3.4, top + 5.0, 6.8, 5.4);
            p.fill(lighter(c, 0.25));
            let patch = [
                (cx + 4.0, top + 25.0),
                (cx + 9.0, top + 24.5),
                (cx + 9.4, top + 30.0),
                (cx + 4.4, top + 30.4),
            ];
            poly(&mut p, &patch);
            p.fill((0.96, 0.5, 0.42, 1.0));
            pegs = vec![cx - 5.0, cx + 5.0];
        }
    }
    p.ink(INK_SOFT);
    for x in pegs {
        p.rect(x - 1.3, 0.5, 2.6, 7.0);
        p.fill((0.86, 0.66, 0.42, 1.0));
        p.rect(x - 1.3, 3.2, 2.6, 0.9);
        p.fill((0.55, 0.38, 0.22, 1.0));
    }
    p
}

// ───────────────────────────── odds and ends ─────────────────────────────

/// A muddy puddle for the piglet.
pub fn puddle() -> Painter {
    let mut p = Painter::hires(92, 18);
    let mud = lumpy(46.0, 10.0, 43.0, 6.8, 16, 0.04, 5);
    shape(
        &mut p,
        &mud,
        (0.5, 0.35, 0.24, 1.0),
        (0.26, 0.15, 0.1, 0.8),
        Some(0.7),
    );
    p.ellipse(34.0, 8.0, 15.0, 2.0);
    p.fill((0.78, 0.66, 0.54, 0.6));
    p.ellipse(60.0, 11.5, 10.0, 1.3);
    p.fill((0.76, 0.62, 0.5, 0.45));
    p
}

/// A flying fleck: mud, straw dust, crumbs.
pub fn fleck(c: Rgb) -> Painter {
    let mut p = Painter::new(8, 8);
    p.circle(4.0, 4.0, 2.8);
    p.fill((c.0, c.1, c.2, 1.0));
    p.circle(3.2, 3.1, 1.0);
    p.fill((1.0, 1.0, 1.0, 0.5));
    p
}

/// Grass colour used where a season colour isn't set.
pub const MEADOW_GREEN: Rgb = (GREEN.0, GREEN.1, GREEN.2);
