//! Autumn sprites: real leaf silhouettes with veins, a spiky-soft hedgehog, a
//! bushy squirrel, acorns and mushrooms.

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, Src, bbox, darker, linear, lumpy, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const SHAPES: usize = 5; // maple, oak, birch, willow, ginkgo
pub const HOG_S: f32 = 1.4 * CRITTER_SCALE;
pub const SQ_S: f32 = 1.25 * CRITTER_SCALE;
const SPINE: Rgba = (0.5, 0.34, 0.21, 1.0);
const SPINE_DARK: Rgba = (0.27, 0.17, 0.1, 1.0);
const SPINE_TIP: Rgba = (0.9, 0.8, 0.62, 1.0);
const CREAM: Rgba = (0.97, 0.89, 0.74, 1.0);
const CREAM_SHADOW: Rgba = (0.72, 0.55, 0.38, 0.75);

// ───────────────────────────── leaves ─────────────────────────────

/// Leaf outline (pointing up, stem at the bottom), size s, centred on (0, 0).
fn leaf_outline(shape: usize, s: f32) -> Vec<Pt> {
    let mut pts: Vec<Pt> = vec![];
    match shape {
        0 => {
            // maple: five pointed lobes with little teeth
            let lobes = [
                (0.0f32, 0.5f32),
                (0.95, 0.44),
                (1.85, 0.34),
                (-1.85, 0.34),
                (-0.95, 0.44),
            ];
            let mut order: Vec<(f32, f32)> = lobes.to_vec();
            order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            // walk clockwise from the bottom-left notch
            let angles: Vec<(f32, f32)> =
                order.iter().map(|&(a, r)| (a - PI / 2.0, r * s)).collect();
            let notch = 0.16 * s;
            pts.push((-0.06 * s, 0.32 * s));
            for (k, &(a, r)) in angles.iter().enumerate() {
                let side = (a - 0.32, a + 0.32);
                pts.push((side.0.cos() * r * 0.62, side.0.sin() * r * 0.62));
                pts.push(((a - 0.1).cos() * r * 0.8, (a - 0.1).sin() * r * 0.8));
                pts.push(((a - 0.16).cos() * r * 0.74, (a - 0.16).sin() * r * 0.74));
                pts.push((a.cos() * r, a.sin() * r));
                pts.push(((a + 0.16).cos() * r * 0.74, (a + 0.16).sin() * r * 0.74));
                pts.push(((a + 0.1).cos() * r * 0.8, (a + 0.1).sin() * r * 0.8));
                pts.push((side.1.cos() * r * 0.62, side.1.sin() * r * 0.62));
                if k + 1 < angles.len() {
                    let am = (a + angles[k + 1].0) / 2.0;
                    pts.push((am.cos() * notch * 1.4, am.sin() * notch * 1.4));
                }
            }
            pts.push((0.06 * s, 0.32 * s));
        }
        1 => {
            // oak: rounded lobes down both sides
            let n = 30;
            let half = |v: f32| {
                s * 0.3
                    * (PI * v).sin().max(0.0).powf(0.7)
                    * (0.72 + 0.32 * (3.5 * PI * v).cos().abs())
            };
            for i in 0..=n {
                let v = i as f32 / n as f32;
                pts.push((half(v), -s * 0.48 + s * 0.92 * v));
            }
            for i in (1..n).rev() {
                let v = i as f32 / n as f32;
                pts.push((-half(v) * 0.96, -s * 0.48 + s * 0.92 * v));
            }
        }
        2 => {
            // birch: an ovate leaf with a fine serrated edge
            let n = 36;
            let half = |v: f32, k: usize| {
                let e = s * 0.34 * (PI * v).sin().max(0.0).powf(0.85) * (1.0 + 0.25 * (v - 0.5));
                e + if k.is_multiple_of(2) { s * 0.025 } else { 0.0 }
            };
            for i in 0..=n {
                let v = i as f32 / n as f32;
                pts.push((half(v, i), -s * 0.46 + s * 0.88 * v));
            }
            for i in (1..n).rev() {
                let v = i as f32 / n as f32;
                pts.push((-half(v, i), -s * 0.46 + s * 0.88 * v));
            }
        }
        3 => {
            // willow: long and slender
            let n = 24;
            let half = |v: f32| s * 0.14 * (PI * v).sin().max(0.0).powf(1.1);
            for i in 0..=n {
                let v = i as f32 / n as f32;
                pts.push((half(v) + (v * PI).sin() * s * 0.03, -s * 0.5 + s * 0.94 * v));
            }
            for i in (1..n).rev() {
                let v = i as f32 / n as f32;
                pts.push((
                    -half(v) + (v * PI).sin() * s * 0.03,
                    -s * 0.5 + s * 0.94 * v,
                ));
            }
        }
        _ => {
            // ginkgo: a fan with a notch in the middle
            let n = 28;
            let r = s * 0.55;
            pts.push((0.0, s * 0.36));
            for i in 0..=n {
                let a = -PI * 0.83 + (PI * 0.66) * i as f32 / n as f32;
                let notch = 1.0 - 0.18 * (-(((i as f32 / n as f32) - 0.5) * 14.0).powi(2)).exp();
                let wave = 1.0 + 0.025 * (i as f32 * 1.7).sin();
                pts.push((
                    a.cos() * r * notch * wave,
                    s * 0.36 + a.sin() * r * notch * wave,
                ));
            }
        }
    }
    pts
}

fn poly(p: &mut Painter, pts: &[Pt]) {
    p.new_sub();
    p.move_to(pts[0].0, pts[0].1);
    for q in &pts[1..] {
        p.line_to(q.0, q.1);
    }
    p.close();
}

pub fn draw_leaf(p: &mut Painter, shape: usize, c: (f32, f32, f32), s: f32) {
    let pts = leaf_outline(shape, s);
    let base: Rgba = (c.0, c.1, c.2, 1.0);
    let light: Rgba = (
        (c.0 * 1.15 + 0.05).min(1.0),
        (c.1 * 1.15 + 0.05).min(1.0),
        (c.2 * 1.1).min(1.0),
        1.0,
    );
    let edge = darker(base, 0.62);
    // stem
    let stem_top = if shape == 4 { s * 0.36 } else { s * 0.3 };
    p.taper(
        &[(0.0, stem_top), (s * 0.03, s * 0.42), (s * 0.08, s * 0.52)],
        (s * 0.06).max(1.0),
        (s * 0.03).max(0.6),
        edge,
    );
    // body with a soft tip-to-base colour shift
    poly(p, &pts);
    p.fill_shader(linear(
        0.0,
        -s * 0.5,
        0.0,
        s * 0.4,
        &[(0.0, light), (1.0, darker(base, 0.88))],
    ));
    // the leaf folds along its midrib: one half a touch darker
    let right: Vec<Pt> = pts.iter().map(|&(x, y)| (x.max(0.0), y)).collect();
    poly(p, &right);
    p.fill((edge.0, edge.1, edge.2, 0.18));
    // veins
    let vein = (light.0, light.1, (light.2 + 0.1).min(1.0), 0.55);
    if shape == 4 {
        for k in 0..7 {
            let a = -PI * 0.78 + PI * 0.56 * k as f32 / 6.0;
            p.move_to(0.0, s * 0.36);
            p.line_to(a.cos() * s * 0.45, s * 0.36 + a.sin() * s * 0.45);
        }
        p.stroke(vein, (s * 0.025).max(0.5), true);
    } else if shape == 0 {
        for a in [
            -PI / 2.0,
            -PI / 2.0 + 0.95,
            -PI / 2.0 - 0.95,
            -PI / 2.0 + 1.85,
            -PI / 2.0 - 1.85,
        ] {
            p.move_to(0.0, s * 0.08);
            p.line_to(a.cos() * s * 0.36, s * 0.08 + a.sin() * s * 0.36);
        }
        p.stroke(vein, (s * 0.035).max(0.6), true);
    } else {
        let top = if shape == 3 { -s * 0.45 } else { -s * 0.4 };
        p.taper(
            &[(0.0, s * 0.36), (0.0, 0.0), (0.0, top)],
            (s * 0.045).max(0.7),
            0.3,
            vein,
        );
        let n = if shape == 3 { 3 } else { 4 };
        for k in 0..n {
            let y = s * 0.26 - k as f32 * s * 0.16;
            let w = s * if shape == 3 { 0.09 } else { 0.22 };
            for sgn in [-1.0f32, 1.0] {
                p.move_to(0.0, y);
                p.line_to(sgn * w, y - s * 0.1);
            }
        }
        p.stroke((vein.0, vein.1, vein.2, 0.4), (s * 0.025).max(0.5), true);
    }
    poly(p, &pts);
    p.stroke((edge.0, edge.1, edge.2, 0.75), (s * 0.03).max(0.6), true);
}

/// One upright leaf (rotation happens on the GPU).
pub fn leaf(shape: usize, c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(32, 32);
    p.translate(16.0, 15.0);
    draw_leaf(&mut p, shape, c, 32.0 * 0.8);
    p.ink(INK * 0.7);
    p
}

/// A seamless tile of overlapping leaves used to fill piles.
pub fn litter(colors: &[(f32, f32, f32)]) -> Painter {
    let (w, h) = (192.0, 96.0);
    let mut p = Painter::new(w as u32, h as u32);
    p.paint_all(Src::Solid(rgb(0.24, 0.16, 0.1)));
    let mut rng = Rng::new(7);
    for _ in 0..170 {
        let (x, y) = (rng.range(0.0, w), rng.range(0.0, h));
        let rot = rng.range(0.0, 2.0 * PI);
        let shape = rng.below(SHAPES);
        let col = colors[rng.below(colors.len())];
        let sz = rng.range(10.0, 16.0);
        for ox in [-w, 0.0, w] {
            for oy in [-h, 0.0, h] {
                if x + ox > -12.0 && x + ox < w + 12.0 && y + oy > -12.0 && y + oy < h + 12.0 {
                    p.save();
                    p.translate(x + ox, y + oy);
                    p.rotate(rot);
                    draw_leaf(&mut p, shape, col, sz);
                    p.restore();
                }
            }
        }
    }
    p
}

// ───────────────────────────── hedgehog ─────────────────────────────

/// A coat of spines on a dome: dark base, then rows of short tapered spines
/// with pale tips, back to front.
#[allow(clippy::too_many_arguments)]
fn spine_coat(p: &mut Painter, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, seed: u64) {
    let mut rng = Rng::new(seed);
    // silhouette with a fuzzy, spiky edge
    let n = 34;
    let mut outline = vec![(cx + a0.cos() * rx * 0.55, cy + a0.sin() * ry * 0.55)];
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let k = if i % 2 == 0 { 1.12 } else { 0.98 };
        outline.push((cx + a.cos() * rx * k, cy + a.sin() * ry * k));
    }
    outline.push((cx + a1.cos() * rx * 0.55, cy + a1.sin() * ry * 0.55));
    outline.push((cx, cy + ry * 0.15));
    let bb = bbox(&outline);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&outline),
        SPINE,
        (0.15, 0.08, 0.04, 0.85),
        Some(((0.2, 0.12, 0.07, 0.9), 0.8)),
        bb,
    );
    for row in 0..4 {
        let rr = 0.5 + row as f32 * 0.16;
        let count = 9 + row * 3;
        for i in 0..count {
            let a = a0 + (a1 - a0) * (i as f32 + rng.range(0.1, 0.9)) / count as f32;
            let (x, y) = (cx + a.cos() * rx * rr, cy + a.sin() * ry * rr);
            let len = rx * rng.range(0.28, 0.38);
            let tilt = a + rng.range(-0.25, 0.25) - 0.15;
            let tip = (x + tilt.cos() * len, y + tilt.sin() * len);
            p.taper(
                &[(x, y), tip],
                1.6,
                0.4,
                if (i + row) % 3 == 0 {
                    SPINE_DARK
                } else {
                    SPINE
                },
            );
            p.circle(tip.0, tip.1, 0.45);
            p.fill(SPINE_TIP);
        }
    }
}

/// pose: walk1 | walk2 | sniff | lookup | ball | burrow | achoo
pub fn hedgehog(pose: &str, facing: f32) -> Painter {
    let (w, h) = (48.0, 34.0);
    let mut p = Painter::hires((w * HOG_S) as u32, (h * HOG_S) as u32);
    p.scale(HOG_S, HOG_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 3.0;
    let ink = (0.1, 0.07, 0.07, 1.0);
    if pose == "ball" {
        let (cx, cy, r) = (w / 2.0, base - 13.0, 12.0);
        spine_coat(&mut p, cx, cy, r, r, -PI, PI, 3);
        // tucked-in face peeking out
        p.blob(&lumpy(cx + r * 0.42, cy + r * 0.42, 3.6, 2.8, 8, 0.05, 2));
        p.fill(CREAM);
        p.eye_closed(cx + r * 0.28, cy + r * 0.32, 1.2, ink);
        p.circle(cx + r * 0.72, cy + r * 0.52, 1.3);
        p.fill(ink);
        p.ink(INK_SOFT);
        return p;
    }
    if pose == "burrow" {
        spine_coat(&mut p, 22.0, base + 2.0, 15.0, 10.0, -PI, 0.0, 5);
        let snout: Vec<Pt> = vec![
            (29.0, base - 1.0),
            (34.0, base - 5.5),
            (40.0, base - 3.5),
            (41.5, base - 1.0),
            (35.0, base + 0.5),
        ];
        let sb = bbox(&snout);
        p.soft_shaded(
            &|p: &mut Painter| p.blob(&snout),
            CREAM,
            CREAM_SHADOW,
            Some(((0.6, 0.45, 0.3, 0.8), 0.7)),
            sb,
        );
        p.eye_closed(33.5, base - 3.8, 1.3, (0.2, 0.12, 0.08, 1.0));
        p.circle(41.0, base - 2.2, 1.7);
        p.fill(ink);
        p.blush(36.0, base - 1.5, 1.6);
        p.ink(INK_SOFT);
        return p;
    }
    // stubby feet
    let step = match pose {
        "walk1" => 1.5,
        "walk2" => -1.5,
        _ => 0.0,
    };
    let leg_c = (0.5, 0.34, 0.25, 1.0);
    for fx in [13.0 + step, 18.0 - step, 28.0 - step, 33.0 + step] {
        p.leg(
            (fx, base - 5.0),
            (fx + 0.2, base - 0.6),
            3.6,
            leg_c,
            (0.62, 0.45, 0.34, 1.0),
            (0.3, 0.18, 0.12, 0.8),
            1.0,
        );
    }
    // round cream tummy
    let belly = lumpy(23.0, base - 8.0, 13.0, 7.5, 14, 0.02, 4);
    let bb = bbox(&belly);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&belly),
        CREAM,
        CREAM_SHADOW,
        Some(((0.6, 0.45, 0.3, 0.8), 0.8)),
        bb,
    );
    // a tall round dome of spines
    spine_coat(
        &mut p,
        19.0,
        base - 8.0,
        15.0,
        14.5,
        -PI * 1.04,
        -PI * 0.12,
        9,
    );
    // big round face with a little button snout
    let up = pose == "lookup";
    let (hx, hy) = (33.0, base - if up { 15.0 } else { 12.0 });
    p.ear(
        (hx - 6.0, hy - 5.0),
        (hx - 3.2, hy - 10.6),
        (hx - 0.4, hy - 5.6),
        (0.88, 0.7, 0.55, 1.0),
        (1.0, 0.66, 0.68, 1.0),
    );
    // a soft fringe where the spines meet the face
    for (dx, dy, a) in [
        (-6.0f32, -5.5f32, -2.5f32),
        (-7.6, -1.5, 3.0),
        (-7.4, 2.5, 2.8),
        (-5.8, 6.0, 2.5),
    ] {
        p.tuft(hx + dx - 0.6, hy + dy, a, 3.6, 2.8, 0.2, CREAM);
    }
    let face = lumpy(hx, hy, 8.5, 8.0, 14, 0.02, 6);
    let fb = bbox(&face);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&face),
        CREAM,
        CREAM_SHADOW,
        Some(((0.6, 0.45, 0.3, 0.8), 0.8)),
        fb,
    );
    let sniff = if pose == "sniff" { 1.0 } else { 0.0 };
    let snout = lumpy(hx + 7.5 + sniff, hy + 1.2, 4.0, 3.2, 10, 0.02, 7);
    let sb = bbox(&snout);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&snout),
        CREAM,
        CREAM_SHADOW,
        None,
        sb,
    );
    // shiny button nose
    let nx = hx + 11.0 + sniff;
    p.ellipse(nx, hy + 0.6, 2.0, 1.8);
    p.fill(ink);
    p.circle(nx - 0.6, hy - 0.1, 0.6);
    p.fill((1.0, 1.0, 1.0, 0.8));
    if pose == "achoo" {
        p.spline(&[(hx + 0.6, hy - 3.6), (hx + 3.0, hy - 1.8), (hx + 0.6, hy)]);
        p.stroke(ink, 1.1, true);
        p.open_mouth(hx + 6.5, hy + 4.0, 1.5);
    } else {
        p.eye_c(hx + 2.4, hy - 1.8, 2.1, (0.45, 0.28, 0.18, 1.0));
        p.spline(&[
            (hx + 5.0, hy + 4.2),
            (hx + 6.5, hy + 5.2),
            (hx + 8.0, hy + 4.4),
        ]);
        p.stroke((0.4, 0.25, 0.18, 0.9), 0.8, true);
    }
    p.blush(hx - 1.0, hy + 3.4, 2.1);
    p.whiskers(nx - 2.0, hy + 2.2, 3.6, 1.0, (0.55, 0.4, 0.3, 0.55));
    // freckles on the snout
    for (dx, dy) in [(-3.6f32, 1.6f32), (-2.6, 2.6), (-4.4, 2.8)] {
        p.circle(nx + dx, hy + dy, 0.3);
        p.fill((0.6, 0.42, 0.3, 0.6));
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── squirrel ─────────────────────────────

/// pose: run1 | run2 | alert, optionally carrying an acorn
pub fn squirrel(pose: &str, carry: bool, facing: f32) -> Painter {
    let (w, h) = (44.0, 36.0);
    let mut p = Painter::hires((w * SQ_S) as u32, (h * SQ_S) as u32);
    p.scale(SQ_S, SQ_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let fur = (0.86, 0.48, 0.22, 1.0);
    let fur_shadow = (0.5, 0.2, 0.06, 0.85);
    let fur_line = Some(((0.45, 0.22, 0.08, 0.85), 0.8));
    let belly = (0.99, 0.88, 0.7, 1.0);
    let base = h - 2.0;
    // big bushy tail: a fluffy outline around an S-shaped spine
    let spine = [
        (14.0f32, base - 5.0),
        (5.5, base - 9.5),
        (4.2, base - 18.5),
        (8.2, base - 25.5),
        (14.5, base - 26.5),
        (17.0, base - 22.5),
    ];
    let mut left = vec![];
    let mut right = vec![];
    for i in 0..spine.len() {
        let a = spine[i.saturating_sub(1)];
        let b = spine[(i + 1).min(spine.len() - 1)];
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (nx, ny) = (-dy / l, dx / l);
        let t = i as f32 / (spine.len() - 1) as f32;
        let wdt = 2.8 + 3.6 * (t * PI).sin() + if i % 2 == 0 { 0.5 } else { 0.0 };
        left.push((spine[i].0 + nx * wdt, spine[i].1 + ny * wdt));
        right.push((spine[i].0 - nx * wdt * 0.9, spine[i].1 - ny * wdt * 0.9));
    }
    let mut tail = left.clone();
    tail.extend(right.iter().rev().copied());
    // fluffy tufts sticking out of the tail's outer edge (drawn under the tail body)
    let outer: Vec<Pt> = left.iter().chain(right.iter()).copied().collect();
    for i in 1..outer.len() {
        if i == left.len() {
            continue; // don't bridge the two edges
        }
        let (x, y) = outer[i];
        let (px, py) = outer[i - 1];
        let sgn = if i < left.len() { 1.0 } else { -1.0 };
        let (dx, dy) = (x - px, y - py);
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (nx, ny) = (-dy / l, dx / l);
        for k in 0..3 {
            let t = k as f32 / 3.0;
            let (bx, by) = (px + dx * t, py + dy * t);
            let (nx, ny) = (nx * sgn, ny * sgn);
            p.taper(
                &[
                    (bx - nx * 1.5, by - ny * 1.5),
                    (bx + nx * 2.2 + dx / l * 1.0, by + ny * 2.2 + dy / l * 1.0),
                ],
                2.4,
                0.5,
                (0.84, 0.46, 0.2, 1.0),
            );
        }
    }
    let tb = bbox(&tail);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&tail),
        (0.82, 0.44, 0.19, 1.0),
        fur_shadow,
        None,
        tb,
    );
    // lighter fluff toward the tip
    let tip = spine[spine.len() - 2];
    p.soft(tip.0, tip.1 + 1.0, 5.0, 4.0, (1.0, 0.78, 0.5, 0.55));
    // fur streaks along the tail
    let streak: Vec<Pt> = spine.iter().map(|&(x, y)| (x + 0.6, y + 0.4)).collect();
    p.spline(&streak);
    p.stroke((1.0, 0.75, 0.48, 0.45), 1.6, true);
    for (k, w) in [(-1.6f32, 0.35f32), (1.4, 0.3)] {
        let st: Vec<Pt> = spine.iter().map(|&(x, y)| (x + k, y + k * 0.5)).collect();
        p.spline(&st);
        p.stroke((0.55, 0.25, 0.08, w), 0.8, true);
    }
    // legs (behind body)
    let legs: [(Pt, Pt); 2] = match pose {
        "run1" => [
            ((18.0, base - 4.0), (12.0, base)),
            ((30.0, base - 4.0), (36.0, base)),
        ],
        "run2" => [
            ((21.0, base - 4.0), (21.5, base)),
            ((27.0, base - 4.0), (27.5, base)),
        ],
        _ => [
            ((20.0, base - 4.0), (19.5, base)),
            ((28.0, base - 4.0), (28.5, base)),
        ],
    };
    for (a, b) in legs {
        p.leg(
            a,
            (b.0, b.1 - 0.8),
            3.8,
            darker(fur, 0.82),
            darker(fur, 0.72),
            (0.35, 0.15, 0.05, 0.8),
            1.0,
        );
    }
    // a round little body
    let stretch = if pose == "run1" { 1.4 } else { 1.15 };
    let body = lumpy(24.0, base - 8.0, 7.5 * stretch, 7.5, 12, 0.02, 3);
    let bb = bbox(&body);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&body),
        fur,
        fur_shadow,
        fur_line,
        bb,
    );
    p.blob(&body);
    p.clip();
    p.fur_patch(
        22.0,
        base - 10.0,
        7.0 * stretch,
        4.0,
        2.9,
        12,
        2.6,
        (0.6, 0.28, 0.08, 0.45),
        5,
    );
    p.unclip();
    p.blob(&lumpy(27.5, base - 6.0, 5.0, 3.8, 10, 0.03, 4));
    p.fill(belly);
    // chest fluff
    p.tuft_row(
        &[(26.0, base - 8.5), (28.0, base - 9.0), (30.0, base - 8.2)],
        -1.4,
        2.6,
        2.2,
        belly,
    );
    // big round head with a tufted ear
    let hy = base - if pose == "alert" { 20.0 } else { 17.0 };
    let ear: Vec<Pt> = vec![
        (28.0, hy - 4.0),
        (29.0, hy - 10.5),
        (30.5, hy - 12.0),
        (33.5, hy - 6.0),
    ];
    let _ = ear;
    p.ear(
        (28.0, hy - 4.0),
        (30.0, hy - 11.8),
        (33.5, hy - 6.0),
        darker(fur, 0.88),
        (1.0, 0.7, 0.68, 1.0),
    );
    p.taper(
        &[(30.3, hy - 11.0), (29.5, hy - 13.5)],
        1.8,
        0.4,
        darker(fur, 0.6),
    );
    let head = lumpy(33.5, hy, 8.6, 7.8, 14, 0.02, 5);
    let hb = bbox(&head);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&head),
        fur,
        fur_shadow,
        fur_line,
        hb,
    );
    p.blob(&lumpy(37.5, hy + 3.2, 4.4, 3.0, 8, 0.03, 6));
    p.fill(belly);
    // cheek fluff
    p.tuft(29.0, hy + 3.5, 2.6, 3.0, 2.6, -0.25, fur);
    p.tuft(28.2, hy + 1.0, 3.0, 2.6, 2.2, -0.2, fur);
    p.eye_c(35.6, hy - 1.6, 2.1, (0.45, 0.25, 0.15, 1.0));
    p.nose(41.3, hy + 1.4, 1.3, (0.2, 0.1, 0.08, 1.0));
    p.whiskers(40.0, hy + 2.4, 4.4, 1.0, (0.45, 0.25, 0.12, 0.55));
    p.cat_mouth(40.6, hy + 2.6, 1.0, (0.45, 0.22, 0.12, 1.0));
    p.blush(32.0, hy + 3.2, 1.9);
    if carry {
        draw_acorn(&mut p, 37.5, hy + 10.5, 1.0);
    }
    // little front paws
    for dx in [0.0f32, 3.2] {
        p.blob(&lumpy(33.5 + dx, hy + 9.5, 2.0, 1.6, 6, 0.05, 7));
        p.fill(darker(fur, 0.9));
        p.move_to(33.5 + dx + 0.6, hy + 8.6);
        p.line_to(33.5 + dx + 0.8, hy + 10.4);
        p.stroke((0.4, 0.18, 0.06, 0.6), 0.35, true);
    }
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── props ─────────────────────────────

pub fn draw_acorn(p: &mut Painter, cx: f32, cy: f32, s: f32) {
    p.save();
    p.translate(cx, cy);
    p.scale(s, s);
    let nut: Vec<Pt> = vec![
        (-4.0, -0.5),
        (-3.6, 3.5),
        (-1.6, 6.2),
        (0.0, 7.4),
        (1.6, 6.2),
        (3.6, 3.5),
        (4.0, -0.5),
    ];
    let nb = bbox(&nut);
    p.shaded(
        &|p: &mut Painter| p.blob(&nut),
        (0.82, 0.58, 0.3, 1.0),
        (0.45, 0.25, 0.1, 0.85),
        Some(((0.4, 0.22, 0.1, 0.85), 0.6)),
        nb,
    );
    p.soft(-1.4, 2.0, 1.0, 2.0, (1.0, 0.95, 0.85, 0.6));
    let cap: Vec<Pt> = vec![
        (-5.0, 0.4),
        (-4.4, -2.6),
        (0.0, -4.4),
        (4.4, -2.6),
        (5.0, 0.4),
        (0.0, 1.2),
    ];
    let cb = bbox(&cap);
    p.shaded(
        &|p: &mut Painter| p.blob(&cap),
        (0.5, 0.35, 0.2, 1.0),
        (0.22, 0.13, 0.06, 0.9),
        Some(((0.25, 0.15, 0.07, 0.9), 0.6)),
        cb,
    );
    // scaly cap texture
    for (x, y) in [
        (-2.8f32, -1.2f32),
        (-0.8, -2.2),
        (1.2, -2.2),
        (3.0, -1.0),
        (-1.8, 0.0),
        (0.2, -0.6),
        (2.0, 0.0),
    ] {
        p.spline(&[(x - 0.8, y), (x, y + 0.6), (x + 0.8, y)]);
        p.stroke((0.75, 0.6, 0.42, 0.7), 0.5, true);
    }
    p.taper(
        &[(0.0, -4.0), (0.6, -5.6), (1.6, -6.6)],
        1.2,
        0.8,
        (0.35, 0.22, 0.1, 1.0),
    );
    p.restore();
}

pub fn acorn() -> Painter {
    let mut p = Painter::new(14, 16);
    draw_acorn(&mut p, 7.0, 7.5, 1.0);
    p.ink(INK);
    p
}

pub fn mushroom(kind: usize) -> Painter {
    let mut p = Painter::new(22, 24);
    // plump stem with a little face
    let stem: Vec<Pt> = vec![
        (8.0, 10.5),
        (14.0, 10.5),
        (15.0, 17.0),
        (14.2, 23.0),
        (7.8, 23.0),
        (7.0, 17.0),
    ];
    let sb = bbox(&stem);
    p.shaded(
        &|p: &mut Painter| p.blob(&stem),
        (0.99, 0.95, 0.86, 1.0),
        (0.75, 0.62, 0.5, 0.7),
        Some(((0.62, 0.5, 0.4, 0.8), 0.6)),
        sb,
    );
    // cap
    let (cap, shadow, line): (Rgba, Rgba, Rgba) = if kind == 0 {
        (
            (0.88, 0.22, 0.18, 1.0),
            (0.45, 0.05, 0.05, 0.85),
            (0.45, 0.08, 0.07, 0.9),
        )
    } else {
        (
            (0.7, 0.5, 0.3, 1.0),
            (0.35, 0.2, 0.1, 0.85),
            (0.35, 0.22, 0.12, 0.9),
        )
    };
    // gills under the cap
    p.ellipse(11.0, 11.2, 8.2, 1.8);
    p.fill((0.93, 0.84, 0.72, 1.0));
    let dome: Vec<Pt> = vec![
        (1.0, 11.5),
        (2.6, 5.5),
        (7.0, 1.6),
        (11.0, 1.0),
        (15.0, 1.6),
        (19.4, 5.5),
        (21.0, 11.5),
        (11.0, 10.2),
    ];
    let db = bbox(&dome);
    p.shaded(
        &|p: &mut Painter| p.blob(&dome),
        cap,
        shadow,
        Some((line, 0.7)),
        db,
    );
    if kind == 0 {
        for (x, y, r) in [
            (6.0f32, 6.5f32, 1.6f32),
            (11.5, 3.6, 1.5),
            (16.2, 6.8, 1.3),
            (11.0, 8.0, 0.9),
            (3.8, 9.5, 0.8),
        ] {
            p.blob(&lumpy(x, y, r, r * 0.85, 7, 0.1, (x * 10.0) as u64));
            p.fill((1.0, 0.97, 0.93, 1.0));
        }
    } else {
        for (x, y) in [
            (6.0f32, 6.0f32),
            (10.0, 4.0),
            (14.5, 5.0),
            (12.0, 7.5),
            (17.0, 8.0),
        ] {
            p.soft(x, y, 1.3, 1.0, (0.95, 0.85, 0.7, 0.7));
        }
    }
    p.soft(7.5, 4.0, 2.6, 1.4, (1.0, 1.0, 1.0, 0.55));
    for x in [9.4f32, 12.6] {
        p.circle(x, 16.0, 0.8);
        p.fill((0.15, 0.1, 0.08, 1.0));
    }
    p.blush(8.4, 17.4, 1.0);
    p.blush(13.6, 17.4, 1.0);
    p.spline(&[(10.3, 17.6), (11.0, 18.2), (11.7, 17.6)]);
    p.stroke((0.4, 0.25, 0.2, 0.8), 0.5, true);
    p.ink(INK);
    p
}

pub fn wisp() -> Painter {
    let mut p = Painter::new(140, 40);
    p.taper(
        &[
            (4.0, 22.0),
            (40.0, 12.0),
            (78.0, 30.0),
            (108.0, 18.0),
            (120.0, 16.0),
            (125.0, 24.0),
            (118.0, 29.0),
            (113.0, 24.0),
        ],
        0.6,
        2.6,
        (1.0, 0.97, 0.9, 0.55),
    );
    p.taper(
        &[(30.0, 30.0), (60.0, 24.0), (82.0, 34.0)],
        0.4,
        1.4,
        (1.0, 0.97, 0.9, 0.35),
    );
    p
}
