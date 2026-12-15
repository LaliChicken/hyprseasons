//! The countryside folk: a spotted calf, lambs, a hen and her chicks, a
//! piglet, a field mouse, ladybugs, dragonflies and swallows. Everything faces
//! right; `facing < 0` mirrors it.

use super::CRITTER_SCALE;
use super::painter::INK_SOFT;
use super::painter::{Painter, Pt, Rgba, bbox, darker, lighter, linear, lumpy, mix};
use std::f32::consts::{PI, TAU};

/// Countryside critters are drawn this much bigger than their designs.
pub const S_FARM: f32 = CRITTER_SCALE;
pub const CALF_W: f32 = 70.0;
pub const CALF_H: f32 = 54.0;
pub const LAMB_W: f32 = 42.0;
pub const LAMB_H: f32 = 36.0;
pub const HEN_W: f32 = 42.0;
pub const HEN_H: f32 = 42.0;
pub const CHICK_W: f32 = 20.0;
pub const CHICK_H: f32 = 20.0;
pub const PIG_W: f32 = 50.0;
pub const PIG_H: f32 = 36.0;
pub const MOUSE_W: f32 = 42.0;
pub const MOUSE_H: f32 = 34.0;
pub const LADY_W: f32 = 20.0;
pub const LADY_H: f32 = 20.0;
pub const FLY_W: f32 = 48.0;
pub const FLY_H: f32 = 34.0;
pub const SWALLOW_W: f32 = 48.0;
pub const SWALLOW_H: f32 = 40.0;
pub const LAMB_BOWS: usize = 3;
pub const FLY_SCHEMES: usize = 3;

const COW: Rgba = (1.0, 0.985, 0.95, 1.0);
const COW_SHADE: Rgba = (0.62, 0.56, 0.66, 0.75);
const COW_SPOT: Rgba = (0.56, 0.36, 0.26, 1.0);
const MUZZLE: Rgba = (1.0, 0.76, 0.74, 1.0);
const MUZZLE_SHADE: Rgba = (0.82, 0.42, 0.46, 0.7);
const WOOL: Rgba = (1.0, 0.98, 0.93, 1.0);
const WOOL_SHADE: Rgba = (0.66, 0.6, 0.7, 0.7);
const FLEECE_FACE: Rgba = (0.98, 0.83, 0.72, 1.0);
const HEN: Rgba = (1.0, 0.95, 0.86, 1.0);
const HEN_SHADE: Rgba = (0.76, 0.5, 0.32, 0.75);
const COMB: Rgba = (0.94, 0.26, 0.28, 1.0);
const BEAK: Rgba = (1.0, 0.68, 0.22, 1.0);
const CHICK: Rgba = (1.0, 0.89, 0.4, 1.0);
const PIG: Rgba = (1.0, 0.76, 0.78, 1.0);
const PIG_SHADE: Rgba = (0.86, 0.42, 0.5, 0.75);
const MUD: Rgba = (0.52, 0.37, 0.26, 1.0);
const MOUSE: Rgba = (0.88, 0.68, 0.48, 1.0);
const MOUSE_SHADE: Rgba = (0.54, 0.32, 0.2, 0.75);
const CREAM: Rgba = (1.0, 0.95, 0.87, 1.0);
const DARK: Rgba = (0.28, 0.17, 0.16, 1.0);

fn soft_shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: Option<f32>) {
    let outline = line.map(|w| (darker(base, 0.6), w));
    p.soft_shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        outline,
        bbox(pts),
    );
}

fn canvas(w: f32, h: f32, facing: f32) -> Painter {
    let mut p = Painter::hires((w * S_FARM) as u32, (h * S_FARM) as u32);
    p.scale(S_FARM, S_FARM);
    if facing < 0.0 {
        p.flip_x(w);
    }
    p
}

// ───────────────────────────── calf ─────────────────────────────

/// Mood: "" awake, "blink" (or chewing with its eyes shut), "moo".
fn calf_head(p: &mut Painter, hx: f32, hy: f32, mood: &str) {
    // ears droop out to the sides
    for (d, k) in [(-1.0f32, 1.0f32), (1.0, 0.86)] {
        let ear = [
            (hx + d * 8.0, hy - 6.0),
            (hx + d * 15.0 * k, hy - 8.0),
            (hx + d * 18.5 * k, hy - 4.0),
            (hx + d * 14.5 * k, hy - 0.5),
            (hx + d * 9.0, hy - 1.5),
        ];
        let c = if d < 0.0 { COW_SPOT } else { COW };
        soft_shape(p, &ear, c, darker(c, 0.5), Some(0.45));
        p.ellipse(hx + d * 13.6 * k, hy - 4.2, 2.9, 1.7);
        p.fill((1.0, 0.72, 0.74, 1.0));
    }
    // tiny horn buds
    for d in [-1.0f32, 1.0] {
        let bud = [
            (hx + d * 3.6, hy - 8.4),
            (hx + d * 5.4, hy - 12.8),
            (hx + d * 7.6, hy - 8.0),
        ];
        soft_shape(
            p,
            &bud,
            (0.95, 0.86, 0.68, 1.0),
            (0.6, 0.46, 0.3, 0.7),
            Some(0.35),
        );
    }
    let head = vec![
        (hx - 10.8, hy - 1.5),
        (hx - 8.8, hy - 8.0),
        (hx, hy - 10.8),
        (hx + 8.8, hy - 8.0),
        (hx + 10.8, hy - 1.5),
        (hx + 9.4, hy + 6.0),
        (hx, hy + 9.6),
        (hx - 9.4, hy + 6.0),
    ];
    soft_shape(p, &head, COW, COW_SHADE, Some(0.5));
    // a patch over one eye
    p.blob(&head);
    p.clip();
    p.blob(&[
        (hx - 12.0, hy - 10.0),
        (hx - 3.0, hy - 11.0),
        (hx - 1.0, hy - 5.0),
        (hx - 2.2, hy + 1.2),
        (hx - 7.0, hy + 3.2),
        (hx - 13.0, hy + 2.0),
    ]);
    p.fill(COW_SPOT);
    p.fur_patch(
        hx - 6.5,
        hy - 4.5,
        4.5,
        5.0,
        1.3,
        9,
        1.8,
        (0.38, 0.22, 0.16, 0.4),
        4,
    );
    p.unclip();
    // a curly forelock
    for (dx, dy, r) in [
        (-3.0f32, -8.6f32, 2.5f32),
        (2.8, -8.8, 2.4),
        (0.0, -9.8, 3.1),
    ] {
        soft_shape(
            p,
            &lumpy(hx + dx, hy + dy, r, r * 0.95, 9, 0.05, 3),
            (0.98, 0.9, 0.8, 1.0),
            COW_SHADE,
            Some(0.35),
        );
    }
    if mood == "blink" {
        for d in [-5.0f32, 5.0] {
            p.eye_closed(hx + d, hy - 1.2, 2.3, DARK);
        }
    } else {
        for d in [-5.0f32, 5.0] {
            p.eye_c(hx + d, hy - 1.6, 2.5, (0.56, 0.36, 0.28, 1.0));
        }
        // long lashes
        for d in [-1.0f32, 1.0] {
            for k in 0..2 {
                let x = hx + d * (7.0 + k as f32 * 0.5);
                let y = hy - 3.6 + k as f32 * 1.1;
                p.move_to(x, y);
                p.line_to(x + d * 1.5, y - 0.9);
            }
        }
        p.stroke(DARK, 0.55, true);
    }
    let mz = lumpy(hx, hy + 6.2, 8.3, 4.9, 14, 0.015, 7);
    soft_shape(p, &mz, MUZZLE, MUZZLE_SHADE, Some(0.45));
    for d in [-1.0f32, 1.0] {
        p.ellipse(hx + d * 3.4, hy + 4.8, 0.9, 1.2);
        p.fill((0.66, 0.34, 0.38, 1.0));
    }
    if mood == "moo" {
        p.open_mouth(hx, hy + 6.9, 2.7);
    } else {
        p.cat_mouth(hx, hy + 6.6, 1.7, (0.6, 0.3, 0.34, 1.0));
    }
    p.blush(hx - 8.2, hy + 3.2, 2.0);
    p.blush(hx + 8.2, hy + 3.2, 2.0);
}

/// pose: walk1 | walk2 | stand | blink | moo | graze1 | graze2 | swish1 | swish2
pub fn calf(pose: &str, facing: f32) -> Painter {
    let mut p = canvas(CALF_W, CALF_H, facing);
    let base = CALF_H - 1.5;
    // a tail with a tuft, swishing
    let (sx, sy) = match pose {
        "swish1" => (-5.0, -8.0),
        "swish2" => (3.5, -3.0),
        _ => (0.0, 0.0),
    };
    let tip = (4.5 + sx * 0.4 + 2.0, base - 11.0 + sy);
    p.taper(
        &[
            (11.5, base - 25.0),
            (6.0 + sx * 0.2, base - 23.0 + sy * 0.4),
            (tip.0 - 1.0, base - 16.5 + sy * 0.8),
            tip,
        ],
        2.6,
        1.6,
        COW,
    );
    for a in [1.2f32, 1.6, 2.0] {
        p.tuft(tip.0, tip.1 - 0.8, a + sx * 0.08, 5.0, 3.2, 0.2, COW_SPOT);
    }
    let s = match pose {
        "walk1" => 2.2,
        "walk2" => -2.2,
        _ => 0.0,
    };
    let hoof = (0.42, 0.3, 0.28, 1.0);
    for (k, x) in [13.5 + s, 33.0 - s, 19.5 - s, 39.5 + s].iter().enumerate() {
        let back = k < 2;
        let c = if back { darker(COW, 0.86) } else { COW };
        let knee = (*x, base - 6.5);
        p.taper(&[(*x, base - 14.0), knee, (*x, base - 2.5)], 6.4, 5.2, c);
        p.blob(&[
            (x - 2.9, base - 3.6),
            (x + 2.9, base - 3.6),
            (x + 3.4, base),
            (x - 3.2, base),
        ]);
        p.fill(hoof);
        p.move_to(x + 0.5, base - 3.0);
        p.line_to(x + 0.5, base);
        p.stroke((0.24, 0.16, 0.16, 0.9), 0.5, true);
    }
    let body = lumpy(26.5, base - 18.5, 18.0, 11.2, 16, 0.012, 6);
    soft_shape(&mut p, &body, COW, COW_SHADE, Some(0.5));
    p.blob(&body);
    p.clip();
    for (x, y, rx, ry, seed) in [
        (14.5f32, 25.0f32, 7.0f32, 5.6f32, 3u64),
        (28.5, 25.5, 6.4, 5.4, 5),
        (23.0, 12.5, 5.6, 4.0, 9),
        (39.5, 13.5, 4.2, 4.0, 4),
    ] {
        p.blob(&lumpy(x, base - y, rx, ry, 11, 0.1, seed));
        p.fill(COW_SPOT);
    }
    p.fur_patch(
        25.0,
        base - 19.0,
        14.0,
        7.5,
        0.3,
        22,
        2.2,
        (0.5, 0.4, 0.44, 0.22),
        7,
    );
    p.unclip();
    let graze = pose.starts_with("graze");
    let (hx, hy) = if graze {
        (51.0, base - 11.0 + if pose == "graze2" { 1.2 } else { 0.0 })
    } else {
        (49.0, base - 33.0 + if pose == "moo" { -1.2 } else { 0.0 })
    };
    // neck
    p.taper(
        &[
            (37.5, base - 21.0),
            ((37.5 + hx) / 2.0, (base - 21.0 + hy) / 2.0),
            (hx - 2.0, hy),
        ],
        15.0,
        13.0,
        COW,
    );
    // red collar with a bell
    let (cx, cy) = if graze {
        (43.0, base - 17.0)
    } else {
        (44.6, base - 23.4)
    };
    p.spline(&[(cx - 6.0, cy - 2.4), (cx, cy + 1.6), (cx + 6.4, cy + 0.6)]);
    p.stroke((0.9, 0.3, 0.3, 1.0), 2.4, true);
    calf_head(
        &mut p,
        hx,
        hy,
        match pose {
            "moo" => "moo",
            "blink" | "graze1" | "graze2" => "blink",
            _ => "",
        },
    );
    if graze {
        // a mouthful of grass and a daisy
        for (d, a) in [(-3.5f32, 2.5f32), (-1.0, 1.9), (2.0, 1.2), (4.0, 0.6)] {
            p.tuft(hx + d, hy + 8.0, a, 5.4, 1.7, 0.25, (0.46, 0.72, 0.3, 1.0));
        }
    } else {
        let bell = [
            (cx - 0.4, cy + 1.0),
            (cx + 2.4, cy + 3.2),
            (cx + 3.4, cy + 7.2),
            (cx - 2.8, cy + 7.2),
            (cx - 2.2, cy + 3.2),
        ];
        soft_shape(
            &mut p,
            &bell,
            (1.0, 0.82, 0.32, 1.0),
            (0.78, 0.46, 0.1, 0.8),
            Some(0.45),
        );
        p.circle(cx + 0.3, cy + 7.8, 1.0);
        p.fill((0.6, 0.38, 0.14, 1.0));
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── lambs ─────────────────────────────

const BOWS: [Rgba; LAMB_BOWS] = [
    (1.0, 0.56, 0.66, 1.0),
    (0.5, 0.74, 0.98, 1.0),
    (1.0, 0.8, 0.34, 1.0),
];

fn curls(p: &mut Painter, cx: f32, cy: f32, rx: f32, ry: f32, n: usize, r: f32) {
    // a ring of woolly puffs, then the middle
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let pts = lumpy(
            cx + a.cos() * rx,
            cy + a.sin() * ry,
            r,
            r * 0.95,
            9,
            0.03,
            i as u64,
        );
        p.blob(&pts);
        p.fill(if a.sin() > 0.35 {
            mix(WOOL, (0.8, 0.76, 0.84, 1.0), 0.45)
        } else {
            WOOL
        });
    }
}

fn lamb_head(p: &mut Painter, hx: f32, hy: f32, mood: &str) {
    for d in [-1.0f32, 1.0] {
        let ear = [
            (hx + d * 5.5, hy - 3.2),
            (hx + d * 10.0, hy - 2.6),
            (hx + d * 12.6, hy + 1.4),
            (hx + d * 10.4, hy + 3.2),
            (hx + d * 6.2, hy + 0.2),
        ];
        soft_shape(p, &ear, FLEECE_FACE, (0.76, 0.46, 0.4, 0.7), Some(0.4));
        p.ellipse(hx + d * 9.6, hy + 0.4, 1.7, 1.2);
        p.fill((1.0, 0.68, 0.7, 1.0));
    }
    let face = [
        (hx - 7.0, hy - 2.0),
        (hx - 4.6, hy - 6.6),
        (hx + 4.6, hy - 6.6),
        (hx + 7.0, hy - 2.0),
        (hx + 5.8, hy + 4.0),
        (hx, hy + 7.0),
        (hx - 5.8, hy + 4.0),
    ];
    soft_shape(p, &face, FLEECE_FACE, (0.82, 0.5, 0.42, 0.7), Some(0.45));
    // a woolly cap
    for (dx, dy, r) in [
        (-4.4f32, -5.4f32, 3.1f32),
        (4.4, -5.4, 3.1),
        (0.0, -7.4, 4.0),
        (-2.4, -8.0, 3.0),
        (2.6, -8.2, 3.0),
    ] {
        p.blob(&lumpy(
            hx + dx,
            hy + dy,
            r,
            r,
            9,
            0.04,
            (dx * 3.0 + 20.0) as u64,
        ));
        p.fill(WOOL);
    }
    for d in [-1.0f32, 1.0] {
        if mood == "happy" {
            p.eye_closed(hx + d * 3.4, hy - 0.4, 1.7, DARK);
        } else {
            p.eye_c(hx + d * 3.4, hy - 0.6, 1.85, (0.5, 0.34, 0.3, 1.0));
        }
    }
    p.nose(hx, hy + 2.6, 1.15, (0.96, 0.5, 0.54, 1.0));
    if mood == "baa" {
        p.open_mouth(hx, hy + 3.9, 1.7);
    } else {
        p.cat_mouth(hx, hy + 3.5, 1.1, (0.62, 0.34, 0.32, 1.0));
    }
    p.blush(hx - 5.0, hy + 2.0, 1.5);
    p.blush(hx + 5.0, hy + 2.0, 1.5);
}

/// pose: walk1 | walk2 | stand | hop | happy | baa
pub fn lamb(pose: &str, bow: usize, facing: f32) -> Painter {
    let mut p = canvas(LAMB_W, LAMB_H, facing);
    let base = LAMB_H - 1.2;
    let hop = pose == "hop";
    let s = match pose {
        "walk1" => 1.5,
        "walk2" => -1.5,
        _ => 0.0,
    };
    let leg = (0.96, 0.8, 0.7, 1.0);
    let hoof = (0.5, 0.36, 0.34, 1.0);
    let feet: [(f32, f32); 4] = if hop {
        [(6.0, -2.4), (22.0, -4.8), (9.5, -1.4), (26.5, -5.4)]
    } else {
        [
            (9.5 + s, 0.0),
            (20.0 - s, 0.0),
            (13.0 - s, 0.0),
            (23.5 + s, 0.0),
        ]
    };
    for (k, (x, dy)) in feet.iter().enumerate() {
        let c = if k < 2 { darker(leg, 0.86) } else { leg };
        let top = [11.0, 20.0, 13.0, 22.0][k];
        p.taper(
            &[
                (top, base - 10.0),
                ((top + x) / 2.0, base - 5.5 + dy * 0.6),
                (*x, base - 1.4 + dy),
            ],
            3.6,
            3.0,
            c,
        );
        p.ellipse(*x, base - 0.9 + dy, 1.9, 1.2);
        p.fill(hoof);
    }
    // stubby tail
    p.blob(&lumpy(4.6, base - 15.5, 3.4, 2.9, 9, 0.05, 2));
    p.fill(WOOL);
    let (bx, by) = (16.0, base - 13.5);
    curls(&mut p, bx, by, 9.2, 5.8, 12, 4.3);
    let body = lumpy(bx, by, 10.6, 7.4, 14, 0.02, 3);
    soft_shape(&mut p, &body, WOOL, WOOL_SHADE, None);
    // swirls of fleece
    for (x, y) in [
        (9.5f32, 16.5f32),
        (15.0, 17.6),
        (12.0, 12.0),
        (17.8, 12.6),
        (20.6, 17.0),
    ] {
        let y = base - y;
        p.spline(&[
            (x - 1.9, y + 0.4),
            (x - 0.6, y - 1.5),
            (x + 1.5, y - 0.5),
            (x + 0.7, y + 1.1),
            (x - 0.3, y + 0.5),
        ]);
    }
    p.stroke((0.78, 0.72, 0.76, 0.75), 0.7, true);
    let (hx, hy) = (28.4, base - 21.6 + if hop { -1.0 } else { 0.0 });
    lamb_head(
        &mut p,
        hx,
        hy,
        match pose {
            "happy" => "happy",
            "baa" => "baa",
            _ => "",
        },
    );
    // ribbon
    let c = BOWS[bow % LAMB_BOWS];
    let (rx, ry) = (hx - 1.0, hy + 8.4);
    for d in [-1.0f32, 1.0] {
        let loop_ = [
            (rx, ry),
            (rx + d * 3.4, ry - 2.2),
            (rx + d * 4.6, ry + 0.4),
            (rx + d * 3.0, ry + 2.0),
        ];
        soft_shape(&mut p, &loop_, c, darker(c, 0.6), Some(0.35));
    }
    p.circle(rx, ry + 0.1, 1.3);
    p.fill(darker(c, 0.85));
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── hen & chicks ─────────────────────────────

/// Feet drawn after the ink, so thin toes stay bright.
fn bird_feet(p: &mut Painter, feet: &[(f32, f32)], top: f32, base: f32, w: f32) {
    let c = (0.98, 0.62, 0.22, 1.0);
    for pass in 0..2 {
        for &(x, fx) in feet {
            p.move_to(x, top);
            p.line_to(fx, base - w * 0.7);
            for a in [-2.0f32, 0.5, 2.4] {
                p.move_to(fx, base - w * 0.8);
                p.line_to(fx + a * w, base - w * 0.3);
            }
        }
        if pass == 0 {
            p.stroke((0.52, 0.26, 0.12, 1.0), w * 1.7, true);
        } else {
            p.stroke(c, w, true);
        }
    }
}

/// pose: walk1 | walk2 | stand | peck | cluck
pub fn hen(pose: &str, facing: f32) -> Painter {
    let mut p = canvas(HEN_W, HEN_H, facing);
    let base = HEN_H - 1.2;
    let s = match pose {
        "walk1" => 2.0,
        "walk2" => -2.0,
        _ => 0.0,
    };
    // plump tail feathers, fanned up
    for (k, (x, y, a)) in [
        (5.4f32, 18.0f32, -2.5f32),
        (6.4, 20.6, -2.1),
        (9.0, 22.0, -1.75),
    ]
    .iter()
    .enumerate()
    {
        let c = if k == 1 {
            (0.9, 0.66, 0.46, 1.0)
        } else {
            darker(HEN, 0.94)
        };
        p.save();
        p.translate(*x, base - y);
        p.rotate(*a);
        soft_shape(
            &mut p,
            &[
                (-5.0, -2.6),
                (3.0, -3.0),
                (7.0, 0.0),
                (3.0, 3.0),
                (-5.0, 2.6),
            ],
            c,
            HEN_SHADE,
            Some(0.4),
        );
        p.restore();
    }
    let body = [
        (4.6, base - 17.5),
        (10.0, base - 20.0),
        (19.0, base - 19.6),
        (28.0, base - 20.5),
        (33.0, base - 13.6),
        (29.6, base - 6.4),
        (19.0, base - 3.6),
        (8.6, base - 6.4),
        (3.8, base - 12.0),
    ];
    let peck = pose == "peck";
    let (hx, hy) = if peck {
        (32.0, base - 10.0)
    } else {
        (27.6, base - 25.0)
    };
    soft_shape(&mut p, &body, HEN, HEN_SHADE, Some(0.5));
    let from = if peck {
        (24.0, base - 13.0)
    } else {
        (25.6, base - 15.0)
    };
    p.taper(
        &[from, ((from.0 + hx) / 2.0, (from.1 + hy) / 2.0), (hx, hy)],
        16.0,
        14.0,
        HEN,
    );
    // freckled breast feathers
    for row in 0..3 {
        let y = base - 15.5 + row as f32 * 3.2;
        let pts: Vec<Pt> = (0..3)
            .map(|i| (22.4 + i as f32 * 3.0 - row as f32 * 0.8, y + i as f32 * 0.3))
            .collect();
        p.scallops(&pts, 1.4, (0.84, 0.6, 0.42, 0.75), 0.55);
    }
    // wing
    let wing = [
        (8.6, base - 14.6),
        (15.0, base - 17.2),
        (21.4, base - 14.0),
        (18.2, base - 8.8),
        (11.6, base - 8.6),
    ];
    let wc = (0.96, 0.8, 0.62, 1.0);
    soft_shape(&mut p, &wing, wc, HEN_SHADE, Some(0.45));
    for k in 0..3 {
        let y = base - 14.0 + k as f32 * 1.9;
        p.spline(&[
            (10.6 + k as f32, y + 0.9),
            (15.0, y + 1.6),
            (19.6 - k as f32 * 0.7, y),
        ]);
    }
    p.stroke((0.72, 0.46, 0.3, 0.8), 0.55, true);
    // comb, wattle, beak
    for (dx, dy, r) in [
        (-2.8f32, -7.4f32, 2.2f32),
        (0.4, -8.8, 2.6),
        (3.4, -7.4, 2.1),
    ] {
        p.circle(hx + dx, hy + dy, r);
        p.fill(COMB);
        p.circle(hx + dx - 0.6, hy + dy - 0.7, r * 0.35);
        p.fill((1.0, 0.66, 0.64, 1.0));
    }
    let head = lumpy(hx, hy, 7.8, 7.4, 14, 0.012, 3);
    soft_shape(&mut p, &head, HEN, HEN_SHADE, Some(0.45));
    for dx in [4.0f32, 6.4] {
        p.ellipse(hx + dx, hy + 5.4, 1.5, 2.5);
        p.fill(COMB);
    }
    let open = if pose == "cluck" { 1.7 } else { 0.0 };
    let beak = [
        (hx + 5.4, hy - 1.6),
        (hx + 9.0, hy - 0.6 - open),
        (hx + 11.6, hy + 1.2 - open),
        (hx + 5.6, hy + 2.4),
    ];
    if open > 0.0 {
        p.blob(&[
            (hx + 5.6, hy + 1.4),
            (hx + 10.0, hy + 2.8),
            (hx + 6.0, hy + 4.0),
        ]);
        p.fill(darker(BEAK, 0.8));
    }
    soft_shape(&mut p, &beak, BEAK, (0.8, 0.36, 0.06, 0.7), Some(0.4));
    if peck {
        p.eye_closed(hx + 1.4, hy - 1.0, 1.8, DARK);
    } else {
        p.eye_c(hx + 1.8, hy - 1.2, 2.0, (0.66, 0.36, 0.16, 1.0));
    }
    p.blush(hx - 0.6, hy + 3.2, 1.9);
    p.ink(INK_SOFT);
    bird_feet(
        &mut p,
        &[(16.0, 16.0 + s), (21.5, 21.5 - s)],
        base - 3.8,
        base,
        1.3,
    );
    p
}

/// pose: walk1 | walk2 | peck | peep
pub fn chick(pose: &str, facing: f32) -> Painter {
    let mut p = canvas(CHICK_W, CHICK_H, facing);
    let base = CHICK_H - 1.0;
    let s = match pose {
        "walk1" => 1.1,
        "walk2" => -1.1,
        _ => 0.0,
    };
    let (bx, by, r) = (9.2, base - 7.2, 6.0);
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        p.tuft(
            bx + a.cos() * r * 0.92,
            by + a.sin() * r * 0.86,
            a,
            1.2,
            2.2,
            if i % 2 == 0 { 0.3 } else { -0.3 },
            CHICK,
        );
    }
    soft_shape(
        &mut p,
        &lumpy(bx, by, r, r * 0.92, 14, 0.02, 3),
        CHICK,
        (0.92, 0.58, 0.12, 0.75),
        None,
    );
    let (hx, hy) = if pose == "peck" {
        (13.0, base - 6.4)
    } else {
        (11.2, base - 12.4)
    };
    for a in [-1.95f32, -1.5, -1.1] {
        p.tuft(hx - 0.4, hy - 4.2, a, 2.6, 1.4, 0.25, CHICK);
    }
    soft_shape(
        &mut p,
        &lumpy(hx, hy, 5.3, 5.0, 14, 0.015, 5),
        CHICK,
        (0.94, 0.62, 0.16, 0.7),
        None,
    );
    let open = if pose == "peep" { 1.0 } else { 0.0 };
    p.blob(&[
        (hx + 3.6, hy - 0.4 - open),
        (hx + 7.2, hy + 0.8 - open),
        (hx + 3.8, hy + 1.6),
    ]);
    p.fill(BEAK);
    if open > 0.0 {
        p.blob(&[
            (hx + 3.8, hy + 1.2),
            (hx + 6.4, hy + 2.0),
            (hx + 4.0, hy + 2.6),
        ]);
        p.fill(darker(BEAK, 0.8));
    }
    if pose == "peck" {
        p.eye_closed(hx + 1.2, hy - 0.6, 1.2, DARK);
    } else {
        p.eye_c(hx + 1.4, hy - 0.8, 1.45, (0.5, 0.3, 0.16, 1.0));
    }
    p.blush(hx - 0.4, hy + 1.8, 1.3);
    // a stub of a wing
    soft_shape(
        &mut p,
        &[
            (bx - 3.6, by - 0.6),
            (bx + 0.4, by - 1.4),
            (bx + 1.4, by + 1.2),
            (bx - 1.8, by + 2.4),
        ],
        darker(CHICK, 0.94),
        (0.9, 0.54, 0.1, 0.7),
        Some(0.3),
    );
    p.ink(INK_SOFT * 0.85);
    bird_feet(
        &mut p,
        &[(7.8, 7.8 + s), (11.0, 11.0 - s)],
        base - 1.7,
        base,
        0.75,
    );
    p
}

// ───────────────────────────── piglet ─────────────────────────────

fn pig_head(p: &mut Painter, hx: f32, hy: f32, mood: &str) {
    for (d, lean) in [(-1.0f32, -2.4f32), (1.0, 2.6)] {
        // ears folded over at the tip
        let ear = [
            (hx + d * 3.4, hy - 8.0),
            (hx + d * 6.0 + lean * 0.4, hy - 13.6),
            (hx + d * 10.4, hy - 11.4),
            (hx + d * 10.2, hy - 5.0),
        ];
        soft_shape(p, &ear, PIG, PIG_SHADE, Some(0.45));
        p.blob(&[
            (hx + d * 5.4, hy - 8.0),
            (hx + d * 7.2, hy - 11.4),
            (hx + d * 9.4, hy - 7.0),
        ]);
        p.fill((0.96, 0.56, 0.62, 1.0));
    }
    let head = lumpy(hx, hy, 11.0, 9.6, 16, 0.012, 4);
    soft_shape(p, &head, PIG, PIG_SHADE, Some(0.5));
    for d in [-1.0f32, 1.0] {
        if mood == "happy" {
            p.eye_closed(hx + d * 5.2 + 0.6, hy - 1.8, 2.1, DARK);
        } else {
            p.eye_c(hx + d * 5.2 + 0.6, hy - 2.0, 2.2, (0.46, 0.3, 0.4, 1.0));
        }
    }
    let sn = lumpy(hx + 0.8, hy + 2.4, 4.5, 3.2, 12, 0.01, 2);
    soft_shape(
        p,
        &sn,
        (1.0, 0.64, 0.68, 1.0),
        (0.82, 0.3, 0.42, 0.7),
        Some(0.5),
    );
    for d in [-1.0f32, 1.0] {
        p.ellipse(hx + 0.8 + d * 1.5, hy + 2.4, 0.7, 1.15);
        p.fill((0.64, 0.24, 0.34, 1.0));
    }
    if mood == "oink" {
        p.open_mouth(hx + 0.8, hy + 6.0, 1.8);
    } else {
        p.cat_mouth(hx + 0.8, hy + 5.6, 1.3, (0.66, 0.28, 0.36, 1.0));
    }
    p.blush(hx - 7.0, hy + 2.6, 2.1);
    p.blush(hx + 8.4, hy + 2.6, 2.1);
}

/// pose: walk1 | walk2 | stand | happy | oink | roll1 | roll2. `muddy` after a roll.
pub fn piglet(pose: &str, muddy: bool, facing: f32) -> Painter {
    let mut p = canvas(PIG_W, PIG_H, facing);
    let base = PIG_H - 1.2;
    let splash = |p: &mut Painter, spots: &[(f32, f32, f32)]| {
        for (i, &(x, y, r)) in spots.iter().enumerate() {
            p.blob(&lumpy(x, y, r, r * 0.8, 9, 0.16, i as u64 + 3));
            p.fill(MUD);
            p.ellipse(x - r * 0.3, y - r * 0.3, r * 0.3, r * 0.16);
            p.fill((0.8, 0.66, 0.54, 0.7));
        }
    };
    if pose.starts_with("roll") {
        // on its back, trotters waving
        let k = if pose == "roll1" { 1.0 } else { -1.0 };
        let body = lumpy(19.0, base - 9.6, 15.0, 9.6, 16, 0.012, 5);
        for (i, x) in [8.5f32, 14.0, 19.5, 24.5].iter().enumerate() {
            let d = if i % 2 == 0 { k } else { -k };
            p.leg(
                (*x, base - 15.0),
                (x + d * 2.2, base - 23.4 - d),
                4.8,
                PIG,
                (0.74, 0.42, 0.46, 1.0),
                (0.5, 0.24, 0.3, 0.9),
                0.0,
            );
        }
        soft_shape(&mut p, &body, PIG, PIG_SHADE, Some(0.5));
        p.ellipse(17.0, base - 12.0, 9.0, 4.8);
        p.fill((1.0, 0.88, 0.88, 0.9));
        splash(
            &mut p,
            &[
                (9.0, base - 5.6, 3.6),
                (21.0, base - 4.2, 4.0),
                (25.0, base - 9.6, 2.2),
            ],
        );
        // upside down and delighted
        p.save();
        p.translate(35.6, base - 11.6);
        p.rotate(2.75 + k * 0.1);
        p.scale(0.84, 0.84);
        pig_head(&mut p, 0.0, 0.0, "happy");
        p.restore();
        p.ink(INK_SOFT);
        return p;
    }
    let s = match pose {
        "walk1" => 1.7,
        "walk2" => -1.7,
        _ => 0.0,
    };
    // a corkscrew tail
    p.spline(&[
        (7.4, base - 14.5),
        (3.4, base - 16.0),
        (3.4, base - 19.4),
        (6.2, base - 18.6),
        (4.6, base - 16.4),
        (1.6, base - 18.4),
    ]);
    p.stroke((0.96, 0.6, 0.66, 1.0), 1.9, true);
    for (k, x) in [11.5 + s, 25.5 - s, 16.0 - s, 30.0 + s].iter().enumerate() {
        let c = if k < 2 { darker(PIG, 0.88) } else { PIG };
        p.leg(
            (*x, base - 8.0),
            (*x, base - 1.6),
            5.0,
            c,
            (0.74, 0.42, 0.46, 1.0),
            (0.5, 0.24, 0.3, 0.9),
            0.4,
        );
    }
    let body = lumpy(20.5, base - 12.6, 15.0, 9.6, 16, 0.012, 5);
    soft_shape(&mut p, &body, PIG, PIG_SHADE, Some(0.5));
    if muddy {
        p.blob(&body);
        p.clip();
        splash(
            &mut p,
            &[
                (9.0, base - 9.0, 3.6),
                (16.0, base - 5.2, 4.4),
                (23.0, base - 14.0, 2.4),
                (13.5, base - 17.0, 2.0),
            ],
        );
        p.unclip();
    }
    pig_head(
        &mut p,
        35.4,
        base - 18.0,
        match pose {
            "happy" => "happy",
            "oink" => "oink",
            _ => "",
        },
    );
    if muddy {
        splash(&mut p, &[(29.5, base - 23.0, 1.9)]);
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── in the barn ─────────────────────────────

/// Whoever is looking out of the barn, with the middle of the head at (0, 0).
pub fn peeker(p: &mut Painter, who: usize) {
    match who {
        0 => {
            p.taper(&[(0.0, 24.0), (0.0, 6.0)], 24.0, 16.0, COW);
            calf_head(p, 0.0, 0.0, "");
        }
        1 => {
            p.taper(&[(0.0, 24.0), (0.0, 6.0)], 25.0, 18.0, PIG);
            pig_head(p, 0.0, 2.0, "");
        }
        _ => {
            curls(p, 0.0, 15.0, 9.0, 5.0, 10, 5.0);
            p.save();
            p.scale(1.3, 1.3);
            lamb_head(p, 0.0, 1.0, "");
            p.restore();
        }
    }
}

// ───────────────────────────── field mouse ─────────────────────────────

fn mouse_head(p: &mut Painter, hx: f32, hy: f32, happy: bool) {
    for (d, r) in [(-4.4f32, 5.4f32), (4.6, 5.0)] {
        let ear = lumpy(hx + d, hy - 6.6, r, r, 12, 0.01, 2);
        soft_shape(p, &ear, MOUSE, MOUSE_SHADE, Some(0.45));
        p.circle(hx + d + 0.2, hy - 6.2, r * 0.62);
        p.fill((1.0, 0.7, 0.72, 1.0));
    }
    let head = [
        (hx - 7.0, hy - 0.6),
        (hx - 4.6, hy - 5.6),
        (hx + 2.0, hy - 6.4),
        (hx + 6.8, hy - 2.4),
        (hx + 8.8, hy + 1.6),
        (hx + 5.0, hy + 4.8),
        (hx - 2.6, hy + 5.2),
    ];
    soft_shape(p, &head, MOUSE, MOUSE_SHADE, Some(0.45));
    p.blob(&[
        (hx + 0.6, hy + 2.0),
        (hx + 7.0, hy + 1.0),
        (hx + 5.6, hy + 4.4),
        (hx - 1.4, hy + 4.8),
    ]);
    p.fill(CREAM);
    if happy {
        p.eye_closed(hx + 2.2, hy - 0.8, 1.8, DARK);
    } else {
        p.eye_c(hx + 2.2, hy - 1.0, 2.0, (0.42, 0.26, 0.22, 1.0));
    }
    p.circle(hx + 8.7, hy + 1.2, 1.25);
    p.fill((1.0, 0.5, 0.56, 1.0));
    p.circle(hx + 8.3, hy + 0.8, 0.4);
    p.fill((1.0, 0.9, 0.9, 1.0));
    p.whiskers(hx + 5.6, hy + 2.4, 5.6, 1.0, (0.5, 0.36, 0.3, 0.8));
    p.blush(hx - 0.4, hy + 2.4, 1.6);
}

/// An ear of wheat leaning `lean`, its foot at (x, y).
fn wheat(p: &mut Painter, x: f32, y: f32, len: f32, lean: f32) {
    let gold = (0.95, 0.74, 0.32, 1.0);
    let top = (x + lean, y - len);
    p.taper(
        &[(x, y), (x + lean * 0.4, y - len * 0.5), top],
        1.2,
        0.9,
        (0.82, 0.68, 0.34, 1.0),
    );
    let a = (top.1 - y).atan2(top.0 - x);
    for k in 0..4 {
        let t = k as f32 * 1.9;
        let (cx, cy) = (top.0 + a.cos() * t, top.1 + a.sin() * t);
        for d in [-0.7f32, 0.7] {
            p.tuft(cx, cy, a + d, 3.4, 2.1, 0.0, gold);
        }
    }
    p.tuft(
        top.0 + a.cos() * 7.0,
        top.1 + a.sin() * 7.0,
        a,
        3.6,
        1.8,
        0.0,
        lighter(gold, 0.2),
    );
}

/// pose: run1 | run2 | sit | nibble1 | nibble2 | alert
pub fn mouse(pose: &str, facing: f32) -> Painter {
    let mut p = canvas(MOUSE_W, MOUSE_H, facing);
    let base = MOUSE_H - 1.0;
    let pink = (1.0, 0.7, 0.7, 1.0);
    let running = pose.starts_with("run");
    let up = pose == "run2";
    p.spline(&[
        (12.0, base - 3.4),
        (6.6, base - 2.0),
        (3.0, base - 6.0 - if up { 2.5 } else { 0.0 }),
        (5.0, base - 10.5),
        (1.8, base - 13.0),
    ]);
    p.stroke((0.94, 0.6, 0.6, 1.0), 1.6, true);
    if running {
        let k = if up { 2.8 } else { -1.6 };
        for (x, d) in [(12.5f32, -k), (16.0, k), (23.5, k), (26.5, -k)] {
            p.ellipse(x + d, base - 1.0, 2.3, 1.3);
            p.fill(pink);
        }
        let body = lumpy(18.0, base - 7.0, 10.2, 6.2, 14, 0.012, 3);
        soft_shape(&mut p, &body, MOUSE, MOUSE_SHADE, Some(0.45));
        p.ellipse(20.0, base - 3.6, 6.6, 2.2);
        p.fill(CREAM);
        mouse_head(&mut p, 29.0, base - 11.0, false);
    } else {
        // sitting up like a little loaf
        for x in [16.5f32, 23.5] {
            p.ellipse(x, base - 1.1, 3.2, 1.5);
            p.fill(pink);
        }
        let body = [
            (12.2, base - 6.0),
            (15.2, base - 13.0),
            (21.0, base - 15.6),
            (26.0, base - 12.0),
            (27.2, base - 5.0),
            (23.6, base - 1.2),
            (15.4, base - 1.4),
        ];
        soft_shape(&mut p, &body, MOUSE, MOUSE_SHADE, Some(0.45));
        p.ellipse(23.0, base - 6.4, 3.7, 5.0);
        p.fill(CREAM);
        let nib = pose.starts_with("nibble");
        let dy = match pose {
            "nibble2" => 0.9,
            "alert" => -1.6,
            _ => 0.0,
        };
        mouse_head(&mut p, 22.6, base - 17.2 + dy, nib);
        // little arms, folded or holding lunch
        let hand = if nib {
            (29.6, base - 7.6)
        } else {
            (26.0, base - 8.0)
        };
        p.taper(
            &[(20.6, base - 11.4), (23.4, base - 8.0), hand],
            3.6,
            2.4,
            darker(MOUSE, 0.94),
        );
        p.circle(hand.0, hand.1, 1.4);
        p.fill(pink);
        p.ink(INK_SOFT);
        if nib {
            wheat(&mut p, 29.0, base - 2.0, 15.0, 4.5);
            p.circle(hand.0, hand.1, 1.5);
            p.fill(darker(MOUSE, 0.62));
            p.circle(hand.0, hand.1, 1.15);
            p.fill(pink);
        }
        return p;
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── ladybugs ─────────────────────────────

/// Seen from above, head up. pose: walk1 | walk2 | fly1 | fly2
pub fn ladybug(pose: &str) -> Painter {
    let mut p = canvas(LADY_W, LADY_H, 1.0);
    let (cx, cy) = (LADY_W / 2.0, 11.4);
    let black = (0.2, 0.15, 0.2, 1.0);
    let fly = pose.starts_with("fly");
    let k = if pose.ends_with('1') { 1.0 } else { -1.0 };
    for (i, y) in [-2.6f32, 0.6, 3.6].iter().enumerate() {
        for d in [-1.0f32, 1.0] {
            let sw = if (i % 2 == 0) == (d > 0.0) { k } else { -k } * 0.8;
            p.move_to(cx + d * 4.0, cy + y);
            p.line_to(cx + d * 7.6, cy + y + sw + (y * 0.25));
        }
    }
    p.stroke(black, 1.1, true);
    if fly {
        for d in [-1.0f32, 1.0] {
            p.save();
            p.translate(cx, cy - 1.0);
            p.rotate(-d * (1.0 + k * 0.2));
            p.ellipse(0.0, 5.6, 2.7, 5.4);
            p.fill((0.92, 0.95, 1.0, 0.75));
            p.restore();
        }
    }
    // head with two pale cheeks
    p.circle(cx, cy - 5.6, 3.5);
    p.fill(black);
    for d in [-1.0f32, 1.0] {
        p.spline(&[
            (cx + d * 1.4, cy - 8.4),
            (cx + d * 2.2, cy - 10.0),
            (cx + d * 3.6, cy - 10.4),
        ]);
        p.stroke(black, 0.75, true);
        p.circle(cx + d * 1.9, cy - 6.6, 1.15);
        p.fill((1.0, 1.0, 1.0, 1.0));
        p.circle(cx + d * 1.8, cy - 6.9, 0.6);
        p.fill((0.1, 0.06, 0.1, 1.0));
    }
    let red = (0.97, 0.27, 0.24, 1.0);
    if fly {
        p.ellipse(cx, cy + 0.6, 3.8, 5.2);
        p.fill(black);
    }
    for d in [-1.0f32, 1.0] {
        p.save();
        p.translate(cx, cy - 4.0);
        if fly {
            p.rotate(-d * (0.62 + k * 0.08));
        }
        p.translate(-cx, -(cy - 4.0));
        let half = [
            (cx, cy - 5.0),
            (cx + d * 3.8, cy - 4.2),
            (cx + d * 6.0, cy + 0.2),
            (cx + d * 4.2, cy + 4.8),
            (cx, cy + 6.2),
            (cx + d * 0.2, cy),
        ];
        soft_shape(&mut p, &half, red, (0.6, 0.05, 0.12, 0.8), Some(0.4));
        for (x, y, r) in [(2.6f32, -1.8f32, 1.2f32), (3.6, 2.0, 1.1), (1.5, 4.0, 0.9)] {
            p.circle(cx + d * x, cy + y, r);
            p.fill(black);
        }
        p.restore();
    }
    p.ellipse(cx - 2.2, cy - 2.6, 1.3, 0.8);
    p.fill((1.0, 1.0, 1.0, 0.6));
    p.ink(INK_SOFT * 0.7);
    p
}

// ───────────────────────────── dragonflies ─────────────────────────────

const FLY_COLORS: [(Rgba, Rgba); FLY_SCHEMES] = [
    ((0.2, 0.7, 0.76, 1.0), (0.7, 0.95, 0.95, 0.72)),
    ((0.4, 0.5, 0.95, 1.0), (0.82, 0.86, 1.0, 0.72)),
    ((0.95, 0.46, 0.34, 1.0), (1.0, 0.9, 0.76, 0.75)),
];

/// wing 0 up, 1 level, 2 down.
pub fn dragonfly(scheme: usize, wing: usize, facing: f32) -> Painter {
    let mut p = canvas(FLY_W, FLY_H, facing);
    let (c, w) = FLY_COLORS[scheme % FLY_SCHEMES];
    let (tx, ty) = (31.0, 18.0);
    let wings = |p: &mut Painter, near: bool| {
        let tilt = [-0.32f32, 0.0, 0.34][wing % 3];
        for (k, (a, len)) in [(-2.0f32, 15.5f32), (-2.62, 14.0)].iter().enumerate() {
            let a = a + tilt * if near { 1.0 } else { 0.8 } + if near { 0.0 } else { 0.5 };
            p.save();
            p.translate(tx - 1.0 - k as f32 * 2.8, ty - 2.6);
            p.rotate(a);
            let pts = [
                (0.0, 0.0),
                (len * 0.45, -2.6),
                (len * 0.92, -2.3),
                (*len, 0.4),
                (len * 0.8, 2.3),
                (len * 0.35, 1.7),
            ];
            let fill = if near { w } else { (w.0, w.1, w.2, 0.6) };
            p.blob(&pts);
            p.fill_shader(linear(
                0.0,
                0.0,
                *len,
                0.0,
                &[(0.0, fill), (1.0, (1.0, 1.0, 1.0, fill.3))],
            ));
            p.blob(&pts);
            p.stroke((c.0 * 0.6, c.1 * 0.6, c.2 * 0.6, 0.75), 0.45, true);
            if near {
                p.move_to(1.0, 0.0);
                p.line_to(len * 0.9, -0.2);
                for j in 1..4 {
                    let x = len * (0.2 + j as f32 * 0.18);
                    p.move_to(x, -0.1);
                    p.line_to(x + 1.6, 1.5);
                }
                p.stroke((c.0 * 0.6, c.1 * 0.6, c.2 * 0.6, 0.5), 0.35, true);
                p.ellipse(len * 0.88, -1.4, 1.4, 0.6);
                p.fill((c.0 * 0.7, c.1 * 0.7, c.2 * 0.7, 0.9));
            }
            p.restore();
        }
    };
    wings(&mut p, false);
    // a long banded tail
    let tail = [
        (tx - 2.0, ty),
        (tx - 12.0, ty + 1.8),
        (tx - 21.0, ty + 2.6),
        (tx - 28.6, ty + 1.2),
    ];
    p.taper(&tail, 4.0, 2.2, c);
    for k in 0..7 {
        let t = k as f32 / 7.0;
        let x = tx - 6.0 - t * 21.0;
        let y = ty + 0.8 + (t * PI * 0.85).sin() * 1.8;
        p.move_to(x, y - 1.7);
        p.line_to(x - 0.3, y + 1.7);
    }
    p.stroke(darker(c, 0.62), 0.7, true);
    for x in [tx - 1.0, tx + 2.5] {
        p.move_to(x, ty + 2.0);
        p.line_to(x + 1.6, ty + 5.0);
        p.line_to(x + 0.8, ty + 6.6);
    }
    p.stroke(darker(c, 0.45), 0.6, true);
    let thorax = lumpy(tx, ty - 0.2, 5.0, 4.0, 12, 0.02, 3);
    soft_shape(&mut p, &thorax, c, darker(c, 0.4), Some(0.4));
    // big shiny eyes
    let head = lumpy(tx + 6.6, ty - 0.6, 4.4, 4.2, 12, 0.01, 1);
    soft_shape(&mut p, &head, lighter(c, 0.18), darker(c, 0.45), Some(0.4));
    p.eye_c(tx + 7.8, ty - 1.4, 2.3, lighter(c, 0.2));
    p.cat_mouth(tx + 8.8, ty + 1.2, 0.8, darker(c, 0.4));
    p.blush(tx + 5.2, ty + 1.2, 1.2);
    p.ink(INK_SOFT * 0.6);
    wings(&mut p, true);
    p
}

// ───────────────────────────── swallows ─────────────────────────────

const NAVY: Rgba = (0.27, 0.36, 0.62, 1.0);
const NAVY_SHADE: Rgba = (0.1, 0.13, 0.32, 0.8);
const RUST: Rgba = (0.93, 0.5, 0.32, 1.0);

/// pose: perch | blink | tweet (looking -1, 0, 1), fly1 | fly2 (facing right).
pub fn swallow(pose: &str, look: i32) -> Painter {
    let mut p = canvas(SWALLOW_W, SWALLOW_H, 1.0);
    if pose.starts_with("fly") {
        let up = pose == "fly1";
        let (cx, cy) = (25.0, 21.0);
        let wing = |p: &mut Painter, near: bool| {
            let k = if near { 1.0 } else { 0.82 };
            let tip = if up {
                (cx - 14.0 * k, cy - 18.5 * k)
            } else {
                (cx - 15.0 * k, cy + 15.0 * k)
            };
            let d = if up { -1.0 } else { 1.0 };
            let pts = [
                (cx + 4.0, cy - 1.0),
                (cx + 1.0, cy + d * 9.0 * k),
                tip,
                (cx - 8.0, cy + d * 5.0),
                (cx - 5.0, cy),
            ];
            let c = if near { NAVY } else { darker(NAVY, 0.75) };
            soft_shape(p, &pts, c, NAVY_SHADE, Some(0.4));
        };
        wing(&mut p, false);
        // streaming forked tail
        for (dy, b) in [(-4.4f32, -1.0f32), (4.6, 1.0)] {
            p.taper(
                &[
                    (cx - 8.0, cy + 0.6),
                    (cx - 15.0, cy + 1.0 + dy * 0.4),
                    (cx - 23.0, cy + 0.6 + dy + b),
                ],
                4.0,
                0.6,
                NAVY,
            );
        }
        let body = [
            (cx - 10.0, cy),
            (cx - 2.0, cy - 5.0),
            (cx + 8.0, cy - 5.0),
            (cx + 12.0, cy),
            (cx + 6.0, cy + 5.4),
            (cx - 4.0, cy + 4.4),
        ];
        soft_shape(&mut p, &body, NAVY, NAVY_SHADE, Some(0.45));
        p.blob(&body);
        p.clip();
        p.ellipse(cx + 0.5, cy + 5.0, 11.0, 5.0);
        p.fill(CREAM);
        p.unclip();
        let (hx, hy) = (cx + 11.0, cy - 2.6);
        let beak = [
            (hx + 5.4, hy - 0.6),
            (hx + 10.0, hy + 1.2),
            (hx + 5.2, hy + 2.6),
        ];
        soft_shape(&mut p, &beak, (0.36, 0.3, 0.34, 1.0), DARK, None);
        let head = lumpy(hx, hy, 6.7, 6.3, 14, 0.01, 3);
        soft_shape(&mut p, &head, NAVY, NAVY_SHADE, Some(0.4));
        p.blob(&head);
        p.clip();
        p.ellipse(hx + 4.6, hy + 4.6, 5.6, 4.4);
        p.fill(RUST);
        p.unclip();
        p.eye_c(hx + 2.4, hy - 0.4, 1.9, (0.5, 0.36, 0.36, 1.0));
        p.blush(hx - 0.8, hy + 2.8, 1.4);
        wing(&mut p, true);
        p.ink(INK_SOFT);
        return p;
    }
    if look < 0 {
        p.flip_x(SWALLOW_W);
    }
    let base = SWALLOW_H - 1.4;
    // long forked tail streaming out behind
    for (a, b) in [(-13.5f32, 0.4f32), (-9.4, 3.2)] {
        p.taper(
            &[
                (17.0, base - 9.0),
                (9.0, base + a * 0.4 - 2.6),
                (1.6, base + a * 0.5 + b),
            ],
            4.2,
            1.0,
            darker(NAVY, 0.84),
        );
    }
    // a plump, upright little body
    let body = [
        (14.0, base - 8.6),
        (17.4, base - 16.0),
        (24.0, base - 20.0),
        (32.0, base - 18.0),
        (34.6, base - 11.6),
        (31.0, base - 4.6),
        (22.6, base - 2.8),
    ];
    soft_shape(&mut p, &body, CREAM, (0.72, 0.6, 0.56, 0.65), Some(0.45));
    p.scallops(
        &[(26.6, base - 9.4), (29.4, base - 10.0), (28.2, base - 6.8)],
        1.2,
        (0.86, 0.74, 0.64, 0.8),
        0.5,
    );
    // folded wing, its tips crossed over the tail
    let wing = [
        (24.6, base - 18.6),
        (27.0, base - 12.4),
        (21.6, base - 6.6),
        (12.0, base - 4.2),
        (4.6, base - 4.6),
        (12.6, base - 10.6),
        (18.0, base - 16.6),
    ];
    soft_shape(&mut p, &wing, NAVY, NAVY_SHADE, Some(0.45));
    for k in 0..3 {
        let o = k as f32 * 2.1;
        p.spline(&[
            (23.8 - o * 0.6, base - 13.4 + o * 0.9),
            (18.0 - o * 0.5, base - 8.8 + o * 0.7),
            (10.5 + o * 0.4, base - 6.0 + o * 0.3),
        ]);
    }
    p.stroke((0.56, 0.66, 0.9, 0.75), 0.55, true);
    let (hx, hy) = (29.6, base - 24.4);
    let open = if pose == "tweet" { 1.6 } else { 0.0 };
    let beak = [
        (hx + 7.4, hy - 0.2),
        (hx + 12.6, hy + 1.6 - open),
        (hx + 7.4, hy + 3.2 - open * 0.4),
    ];
    if open > 0.0 {
        p.blob(&[
            (hx + 7.0, hy + 2.2),
            (hx + 11.4, hy + 4.0),
            (hx + 6.8, hy + 4.8),
        ]);
        p.fill((1.0, 0.76, 0.36, 1.0));
    }
    soft_shape(&mut p, &beak, (0.36, 0.3, 0.34, 1.0), DARK, None);
    let head = lumpy(hx, hy, 9.2, 8.5, 16, 0.01, 4);
    soft_shape(&mut p, &head, NAVY, NAVY_SHADE, Some(0.45));
    p.blob(&head);
    p.clip();
    p.ellipse(hx + 5.6, hy + 6.2, 8.0, 5.8);
    p.fill(RUST);
    p.ellipse(hx + 7.2, hy - 3.4, 3.0, 2.2);
    p.fill(RUST);
    p.unclip();
    if pose == "blink" {
        p.eye_closed(hx + 3.2, hy - 0.2, 2.0, (0.9, 0.92, 1.0, 1.0));
    } else {
        p.circle(hx + 3.2, hy - 0.4, 3.0);
        p.fill((0.8, 0.86, 1.0, 0.5));
        p.eye_c(hx + 3.2, hy - 0.4, 2.4, (0.5, 0.36, 0.36, 1.0));
    }
    p.blush(hx - 0.8, hy + 3.4, 1.8);
    p.ink(INK_SOFT);
    bird_feet(&mut p, &[(23.6, 24.2), (27.4, 28.0)], base - 3.2, base, 0.8);
    p
}
