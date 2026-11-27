//! Autumn sprites.

use super::painter::{Painter, Rgba, Src, linear, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const SHAPES: usize = 5; // maple, oak, birch, willow, ginkgo
pub const HOG_S: f32 = 1.4;
pub const SQ_S: f32 = 1.25;
const SPINE: (f32, f32, f32) = (0.45, 0.3, 0.18);
const SPINE_DARK: (f32, f32, f32) = (0.3, 0.19, 0.11);
const CREAM: (f32, f32, f32) = (0.96, 0.87, 0.7);

fn leaf_path(p: &mut Painter, shape: usize, s: f32) {
    p.new_sub();
    let mut pts = vec![];
    match shape {
        0 => {
            for i in 0..60 {
                let t = i as f32 / 60.0 * 2.0 * PI;
                let r = s * (0.5 - 0.17 * (2.5 * t).sin().abs() - 0.05 * (7.5 * t).sin().abs());
                pts.push((r * t.sin(), -r * t.cos()));
            }
        }
        1 => {
            for i in 0..60 {
                let t = i as f32 / 60.0 * 2.0 * PI;
                pts.push((
                    s * 0.28 * t.sin() * (1.0 + 0.22 * (6.0 * t).sin().powi(2)),
                    -s * 0.48 * t.cos(),
                ));
            }
        }
        2 => {
            for i in 0..40 {
                let t = i as f32 / 40.0 * 2.0 * PI;
                let w = 0.34 * t.sin() * (1.0 + 0.05 * (14.0 * t).sin());
                pts.push((s * w * (1.0 - 0.25 * t.cos()), -s * 0.45 * t.cos()));
            }
        }
        3 => {
            for i in 0..40 {
                let t = i as f32 / 40.0 * 2.0 * PI;
                pts.push((s * 0.16 * t.sin(), -s * 0.5 * t.cos()));
            }
        }
        _ => {
            p.move_to(0.0, s * 0.35);
            p.arc(0.0, s * 0.35, s * 0.55, -PI * 0.82, -PI * 0.18);
            p.close();
            return;
        }
    }
    for (x, y) in pts {
        p.line_to(x, y);
    }
    p.close();
}

pub fn draw_leaf(p: &mut Painter, shape: usize, c: (f32, f32, f32), s: f32) {
    leaf_path(p, shape, s);
    p.fill_shader(linear(
        -s / 2.0,
        -s / 2.0,
        s / 2.0,
        s / 2.0,
        &[
            (
                0.0,
                rgb(
                    (c.0 * 1.12).min(1.0),
                    (c.1 * 1.12).min(1.0),
                    (c.2 * 1.12).min(1.0),
                ),
            ),
            (1.0, rgb(c.0 * 0.82, c.1 * 0.82, c.2 * 0.82)),
        ],
    ));
    p.move_to(0.0, -s * 0.38);
    p.line_to(0.0, s * 0.5);
    p.stroke(
        (c.0 * 0.55, c.1 * 0.5, c.2 * 0.45, 0.9),
        (s * 0.045).max(0.8),
        true,
    );
}

/// One upright leaf (rotation happens on the GPU).
pub fn leaf(shape: usize, c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(32, 32);
    p.translate(16.0, 16.0);
    draw_leaf(&mut p, shape, c, 32.0 * 0.82);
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
        let rot = rng.range(0.0, std::f32::consts::TAU);
        let shape = rng.below(SHAPES);
        let col = colors[rng.below(colors.len())];
        let sz = rng.range(9.0, 15.0);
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

fn spines(p: &mut Painter, cx: f32, cy: f32, rx: f32, ry: f32, n: usize) {
    p.new_sub();
    p.move_to(cx - rx, cy);
    for i in 0..=n {
        let a = PI + i as f32 / n as f32 * PI;
        let out = if i % 2 == 1 { 1.18 } else { 1.0 };
        p.line_to(cx + a.cos() * rx * out, cy + a.sin() * ry * out);
    }
    p.close();
    p.fill_shader(linear(
        0.0,
        cy - ry * 1.2,
        0.0,
        cy,
        &[
            (0.0, rgb(SPINE.0, SPINE.1, SPINE.2)),
            (1.0, rgb(SPINE_DARK.0, SPINE_DARK.1, SPINE_DARK.2)),
        ],
    ));
}

/// pose: walk1 | walk2 | sniff | lookup | ball | burrow | achoo
pub fn hedgehog(pose: &str, facing: f32) -> Painter {
    let (w, h) = (48.0, 34.0);
    let mut p = Painter::new((w * HOG_S) as u32, (h * HOG_S) as u32);
    p.scale(HOG_S, HOG_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 3.0;
    let cream = rgb(CREAM.0, CREAM.1, CREAM.2);
    let ink = rgb(0.12, 0.08, 0.07);
    if pose == "ball" {
        let (cx, cy, r) = (w / 2.0, base - 13.0, 13.0);
        p.circle(cx, cy, r * 0.82);
        p.fill(rgb(SPINE_DARK.0, SPINE_DARK.1, SPINE_DARK.2));
        p.new_sub();
        p.move_to(cx + r, cy);
        for i in 1..29 {
            let a = i as f32 / 28.0 * 2.0 * PI;
            let rr = r * if i % 2 == 1 { 1.0 } else { 0.78 };
            p.line_to(cx + a.cos() * rr, cy + a.sin() * rr);
        }
        p.close();
        p.fill(rgb(SPINE.0, SPINE.1, SPINE.2));
        p.circle(cx + r * 0.35, cy + r * 0.35, 2.2);
        p.fill(ink);
        return p;
    }
    if pose == "burrow" {
        spines(&mut p, 22.0, base, 15.0, 9.0, 9);
        p.save();
        p.translate(33.0, base - 2.0);
        p.scale(1.3, 0.9);
        p.new_sub();
        p.arc(0.0, 0.0, 4.5, PI, 2.0 * PI);
        p.close();
        p.restore();
        p.fill(cream);
        p.circle(39.0, base - 3.0, 1.8);
        p.fill(ink);
        p.new_sub();
        p.arc(33.0, base - 5.0, 1.6, 0.1 * PI, 0.9 * PI);
        p.stroke(rgb(0.15, 0.1, 0.08), 1.1, true);
        return p;
    }
    let feet = match pose {
        "walk1" => (14.0, 28.0),
        "walk2" => (17.0, 25.0),
        _ => (15.0, 27.0),
    };
    for fx in [feet.0, feet.1] {
        p.ellipse(fx, base, 3.45, 1.84);
        p.fill(rgb(0.32, 0.2, 0.14));
    }
    p.ellipse(23.0, base - 9.0, 14.5, 10.0);
    p.fill(cream);
    spines(&mut p, 19.0, base - 6.0, 15.0, 15.0, 13);
    let up = pose == "lookup";
    let snout_y = base - if up { 14.0 } else { 9.0 };
    p.move_to(31.0, base - 14.0);
    p.curve_to(
        38.0,
        snout_y - 3.0,
        44.0,
        snout_y - 1.0,
        44.0,
        snout_y + 1.0,
    );
    p.curve_to(42.0, snout_y + 4.0, 36.0, base - 4.0, 30.0, base - 5.0);
    p.close();
    p.fill(cream);
    let nose_x = if pose == "sniff" { 45.0 } else { 44.0 };
    p.circle(nose_x, snout_y + 0.5, 2.3);
    p.fill(ink);
    let ey = base - if up { 16.0 } else { 13.0 };
    if pose == "achoo" {
        p.move_to(33.5, ey - 1.5);
        p.line_to(36.0, ey);
        p.line_to(33.5, ey + 1.5);
        p.stroke(rgb(0.15, 0.1, 0.08), 1.3, true);
    } else {
        p.circle(35.0, ey, 1.9);
        p.fill(rgb(0.1, 0.07, 0.06));
        p.circle(35.6, ey - 0.6, 0.6);
        p.fill(rgb(1.0, 1.0, 1.0));
    }
    p.circle(36.0, base - 8.5, 2.2);
    p.fill((1.0, 0.55, 0.55, 0.6));
    p.circle(30.0, base - 17.0, 2.4);
    p.fill(rgb(0.55, 0.38, 0.25));
    p
}

pub fn draw_acorn(p: &mut Painter, cx: f32, cy: f32, s: f32) {
    p.save();
    p.translate(cx, cy);
    p.scale(s, s);
    p.ellipse(0.0, 2.0, 4.0, 5.0);
    p.fill_shader(linear(
        -4.0,
        -2.0,
        4.0,
        7.0,
        &[(0.0, rgb(0.85, 0.6, 0.3)), (1.0, rgb(0.6, 0.38, 0.16))],
    ));
    p.save();
    p.scale(1.0, 0.6);
    p.new_sub();
    p.arc(0.0, -2.0, 5.2, PI, 2.0 * PI);
    p.close();
    p.restore();
    p.fill(rgb(0.42, 0.28, 0.15));
    p.move_to(0.0, -4.0);
    p.line_to(1.0, -6.5);
    p.stroke(rgb(0.32, 0.2, 0.1), 1.4, true);
    p.restore();
}

pub fn acorn() -> Painter {
    let mut p = Painter::new(14, 16);
    draw_acorn(&mut p, 7.0, 8.0, 1.0);
    p
}

/// pose: run1 | run2 | alert, optionally carrying an acorn
pub fn squirrel(pose: &str, carry: bool, facing: f32) -> Painter {
    let (w, h) = (44.0, 36.0);
    let mut p = Painter::new((w * SQ_S) as u32, (h * SQ_S) as u32);
    p.scale(SQ_S, SQ_S);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (fur, belly, dark) = (
        rgb(0.84, 0.45, 0.2),
        rgb(0.98, 0.86, 0.68),
        rgb(0.6, 0.3, 0.13),
    );
    let base = h - 2.0;
    p.move_to(14.0, base - 5.0);
    p.curve_to(2.0, base - 8.0, 2.0, base - 28.0, 12.0, base - 28.0);
    p.stroke(dark, 9.0, true);
    p.move_to(14.0, base - 5.0);
    p.curve_to(4.0, base - 8.0, 4.0, base - 27.0, 12.0, base - 27.0);
    p.stroke(fur, 6.0, true);
    let stretch = if pose == "run1" { 1.6 } else { 1.3 };
    p.ellipse(24.0, base - 8.0, 7.5 * stretch, 7.5);
    p.fill(fur);
    p.ellipse(27.0, base - 6.0, 4.8, 3.2);
    p.fill(belly);
    let hy = base - if pose == "alert" { 19.0 } else { 15.0 };
    p.circle(34.0, hy, 6.0);
    p.fill(fur);
    p.move_to(31.0, hy - 4.0);
    p.line_to(32.0, hy - 10.0);
    p.line_to(35.0, hy - 5.0);
    p.close();
    p.fill(fur);
    p.circle(37.0, hy - 1.0, 1.5);
    p.fill(rgb(0.08, 0.06, 0.05));
    p.circle(40.5, hy + 1.0, 1.2);
    p.fill(rgb(0.08, 0.06, 0.05));
    p.circle(36.0, hy + 2.5, 1.6);
    p.fill((1.0, 0.55, 0.55, 0.6));
    let legs: [(f32, f32); 2] = match pose {
        "run1" => [(18.0, 12.0), (30.0, 36.0)],
        "run2" => [(21.0, 21.0), (27.0, 27.0)],
        _ => [(20.0, 20.0), (28.0, 28.0)],
    };
    for (x0, x1) in legs {
        p.move_to(x0, base - 4.0);
        p.line_to(x1 * 0.5 + x0 * 0.5, base);
    }
    p.stroke(dark, 2.4, false);
    if carry {
        draw_acorn(&mut p, 38.0, hy + 8.0, 1.0);
    }
    p
}

pub fn mushroom(kind: usize) -> Painter {
    let mut p = Painter::new(22, 24);
    p.rect(8.0, 10.0, 6.0, 14.0);
    p.fill(rgb(0.97, 0.92, 0.82));
    let cap: Rgba = if kind == 0 {
        rgb(0.82, 0.18, 0.15)
    } else {
        rgb(0.62, 0.42, 0.24)
    };
    p.save();
    p.translate(11.0, 11.0);
    p.scale(1.0, 0.75);
    p.new_sub();
    p.arc(0.0, 0.0, 10.0, PI, 2.0 * PI);
    p.close();
    p.restore();
    p.fill(cap);
    if kind == 0 {
        for (x, y, r) in [(6.0, 7.0, 1.6), (12.0, 4.5, 1.8), (16.5, 8.0, 1.3)] {
            p.circle(x, y, r);
            p.fill(rgb(1.0, 0.97, 0.92));
        }
    }
    for x in [9.4, 12.6] {
        p.circle(x, 15.0, 0.8);
        p.fill(rgb(0.12, 0.08, 0.07));
    }
    p
}

pub fn wisp() -> Painter {
    let mut p = Painter::new(140, 40);
    p.move_to(4.0, 22.0);
    p.curve_to(40.0, 8.0, 80.0, 34.0, 112.0, 18.0);
    p.arc(118.0, 24.0, 7.0, -PI * 0.7, PI * 0.8);
    p.stroke((1.0, 0.97, 0.9, 0.55), 2.2, true);
    p
}
