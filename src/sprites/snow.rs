//! Winter sprites.

use super::painter::{Painter, Rgba, linear, radial, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const S_PENG: f32 = 1.25;
pub const S_BUNNY: f32 = 1.2;
pub const SCARVES: [(f32, f32, f32); 4] = [
    (0.78, 0.2, 0.22),
    (0.2, 0.55, 0.32),
    (0.25, 0.45, 0.8),
    (0.95, 0.5, 0.7),
];
pub const FAIRY: [(f32, f32, f32); 5] = [
    (1.0, 0.3, 0.3),
    (0.35, 0.95, 0.45),
    (1.0, 0.8, 0.3),
    (0.4, 0.6, 1.0),
    (1.0, 0.5, 0.85),
];

/// Soft round dot (snowflakes, droplets, debris).
pub fn flake(c: [f32; 3], alpha: f32) -> Painter {
    let s = 32.0;
    let mut p = Painter::new(32, 32);
    let col = |a: f32| -> Rgba { (c[0], c[1], c[2], a) };
    p.paint_all(super::painter::Src::Shader(radial(
        s / 2.0,
        s / 2.0,
        0.0,
        s / 2.0,
        s / 2.0,
        s / 2.0,
        &[
            (0.0, col(alpha)),
            (0.45, col(alpha * 0.85)),
            (1.0, col(0.0)),
        ],
    )));
    p
}

pub fn sphere(p: &mut Painter, cx: f32, cy: f32, r: f32, seed: u64) {
    let g = radial(
        cx - r * 0.35,
        cy - r * 0.4,
        r * 0.05,
        cx,
        cy,
        r * 1.05,
        &[
            (0.0, rgb(1.0, 1.0, 1.0)),
            (0.55, rgb(0.95, 0.97, 0.99)),
            (1.0, rgb(0.72, 0.8, 0.89)),
        ],
    );
    p.circle(cx, cy, r);
    p.fill_shader_preserve(g);
    p.stroke((0.45, 0.56, 0.7, 0.45), 1.0, false);
    let mut rng = Rng::new(seed + 1);
    for _ in 0..(r * 0.6) as usize {
        let a = rng.range(0.0, 2.0 * PI);
        let d = r * rng.range(0.0, 0.8).sqrt();
        let rr = rng.range(0.6, 1.4);
        p.circle(cx + a.cos() * d, cy + a.sin() * d, rr);
        p.fill((0.62, 0.72, 0.84, 0.35));
    }
}

pub fn ball(r: f32) -> Painter {
    let pad = 3.0;
    let size = (2.0 * r).ceil() + 2.0 * pad;
    let mut p = Painter::new(size as u32, size as u32);
    sphere(&mut p, size / 2.0, size / 2.0, r, r as u64);
    p
}

/// Geometry shared by every snowman variant so they all line up.
pub struct ManGeo {
    pub r: [f32; 3],
    pub c: [f32; 3],
    pub head_top: f32,
    pub top: f32,
    pub half: f32,
}

pub fn snowman_geo(radii: &[f32]) -> ManGeo {
    let (r0, r1, r2) = (radii[0], radii[1], radii[2]);
    let c0 = -r0;
    let c1 = c0 - (r0 + r1) * 0.82;
    let c2 = c1 - (r1 + r2) * 0.82;
    let head_top = c2 - r2 * 0.75;
    let top = head_top - r2 * 0.18 - r2 * 1.15 - 4.0;
    let half = r0.max(r1 * 2.3).max(r2 * 1.7) + 4.0;
    ManGeo {
        r: [r0, r1, r2],
        c: [c0, c1, c2],
        head_top,
        top,
        half,
    }
}

/// Extent [x, y, w, h] relative to the bottom contact point (same for every outfit).
pub fn snowman_extent(radii: &[f32]) -> [f32; 4] {
    let g = snowman_geo(radii);
    [
        -g.half,
        g.top,
        (2.0 * g.half).floor(),
        (-g.top + 6.0).floor(),
    ]
}

/// Returns the painter and the extent [x, y, w, h] relative to the bottom contact point.
pub fn snowman(
    radii: &[f32],
    seed: u64,
    outfit: usize,
    blink: bool,
    wave: usize,
) -> (Painter, [f32; 4]) {
    let g = snowman_geo(radii);
    let [r0, r1, r2] = g.r;
    let [c0, c1, c2] = g.c;
    let (w, h) = ((2.0 * g.half) as u32, (-g.top + 6.0) as u32);
    let mut p = Painter::new(w, h);
    p.translate(g.half, -g.top);
    sphere(&mut p, 0.0, c0, r0, seed * 7);
    let right = [
        (r1 * 2.15, c1 - r1 * 0.95),
        (r1 * 1.75, c1 - r1 * 1.75),
        (r1 * 2.2, c1 - r1 * 1.35),
    ][wave % 3];
    for sgn in [-1.0f32, 1.0] {
        let (sx, sy) = (sgn * r1 * 0.75, c1 - r1 * 0.1);
        let (ex, ey) = if sgn > 0.0 {
            right
        } else {
            (-r1 * 2.15, c1 - r1 * 0.95)
        };
        p.move_to(sx, sy);
        p.line_to(ex, ey);
        let (mx, my) = (sx + (ex - sx) * 0.72, sy + (ey - sy) * 0.72);
        p.move_to(mx, my);
        p.line_to(mx + sgn * r1 * 0.12, my - r1 * 0.38);
        p.move_to(ex, ey);
        p.line_to(ex + sgn * r1 * 0.25, ey + r1 * 0.02);
        p.stroke(rgb(0.36, 0.23, 0.13), (r1 * 0.09).max(2.0), true);
    }
    sphere(&mut p, 0.0, c1, r1, seed * 7 + 1);
    sphere(&mut p, 0.0, c2, r2, seed * 7 + 2);
    let coal = rgb(0.11, 0.12, 0.15);
    for i in [-1.0f32, 0.0, 1.0] {
        p.circle(0.0, c1 + i * r1 * 0.38, (r1 * 0.09).max(1.6));
        p.fill(coal);
    }
    let sc = SCARVES[outfit % 4];
    let scol = rgb(sc.0, sc.1, sc.2);
    let neck = c2 + r2 * 0.82;
    p.rect(-r2, neck - r2 * 0.17, r2 * 2.0, r2 * 0.34);
    p.fill(scol);
    p.move_to(r2 * 0.35, neck);
    p.line_to(r2 * 0.75, neck + r2 * 0.95);
    p.line_to(r2 * 0.35, neck + r2);
    p.line_to(r2 * 0.05, neck);
    p.close();
    p.fill(scol);
    for i in -3..4 {
        let x = i as f32 * r2 * 0.28;
        p.move_to(x, neck - r2 * 0.17);
        p.line_to(x, neck + r2 * 0.17);
    }
    p.stroke((1.0, 1.0, 1.0, 0.35), (r2 * 0.06).max(1.0), false);
    for sgn in [-1.0f32, 1.0] {
        if blink {
            p.new_sub();
            p.arc(
                sgn * r2 * 0.33,
                c2 - r2 * 0.25,
                r2 * 0.12,
                0.15 * PI,
                0.85 * PI,
            );
            p.stroke(coal, (r2 * 0.07).max(1.2), true);
        } else {
            p.circle(sgn * r2 * 0.33, c2 - r2 * 0.22, (r2 * 0.11).max(1.5));
            p.fill(coal);
        }
    }
    for i in 0..5 {
        let a = PI * (0.25 + 0.125 * i as f32);
        p.circle(
            a.cos() * r2 * 0.5,
            c2 + r2 * 0.05 + a.sin() * r2 * 0.35,
            (r2 * 0.06).max(1.0),
        );
        p.fill(coal);
    }
    for sgn in [-1.0f32, 1.0] {
        p.circle(sgn * r2 * 0.62, c2 + r2 * 0.12, r2 * 0.16);
        p.fill((1.0, 0.55, 0.6, 0.45));
    }
    p.move_to(-r2 * 0.02, c2 - r2 * 0.1);
    p.line_to(r2 * 0.85, c2 + r2 * 0.02);
    p.line_to(-r2 * 0.02, c2 + r2 * 0.12);
    p.close();
    p.fill(rgb(0.95, 0.5, 0.12));
    outfit_hat(&mut p, outfit % 4, r2, c2, g.head_top, sc);
    (p, [-g.half, g.top, w as f32, h as f32])
}

fn outfit_hat(p: &mut Painter, kind: usize, r2: f32, c2: f32, head_top: f32, sc: (f32, f32, f32)) {
    let scol = rgb(sc.0, sc.1, sc.2);
    match kind {
        0 => {
            let (brim, hat_h) = (r2 * 0.18, r2 * 1.15);
            let hat = rgb(0.12, 0.13, 0.17);
            p.rect(-r2 * 0.95, head_top - brim, r2 * 1.9, brim);
            p.fill(hat);
            p.rect(-r2 * 0.62, head_top - brim - hat_h, r2 * 1.24, hat_h);
            p.fill(hat);
            p.rect(-r2 * 0.62, head_top - brim - r2 * 0.32, r2 * 1.24, r2 * 0.2);
            p.fill(scol);
        }
        1 => {
            p.save();
            p.translate(0.0, c2 - r2 * 0.35);
            p.scale(1.0, 0.95);
            p.new_sub();
            p.arc(0.0, 0.0, r2 * 0.98, PI, 2.0 * PI);
            p.close();
            p.restore();
            p.fill(scol);
            p.rect(-r2 * 1.02, c2 - r2 * 0.5, r2 * 2.04, r2 * 0.3);
            p.fill(rgb(
                (sc.0 + 0.25).min(1.0),
                (sc.1 + 0.25).min(1.0),
                (sc.2 + 0.25).min(1.0),
            ));
            p.circle(0.0, c2 - r2 * 1.35, r2 * 0.28);
            p.fill(rgb(1.0, 1.0, 1.0));
        }
        2 => {
            p.new_sub();
            p.arc(0.0, c2 - r2 * 0.1, r2 * 1.02, PI * 1.05, PI * 1.95);
            p.stroke(rgb(0.3, 0.3, 0.38), (r2 * 0.14).max(2.0), true);
            for sgn in [-1.0f32, 1.0] {
                p.circle(sgn * r2 * 0.98, c2 - r2 * 0.05, r2 * 0.34);
                p.fill(scol);
            }
            for sgn in [-1.0f32, 1.0] {
                p.circle(sgn * r2 * 0.92, c2 - r2 * 0.14, r2 * 0.12);
                p.fill((1.0, 1.0, 1.0, 0.45));
            }
        }
        _ => {
            let (cx, cy) = (r2 * 0.45, c2 - r2 * 0.85);
            for sgn in [-1.0f32, 1.0] {
                p.move_to(cx, cy);
                p.line_to(cx + sgn * r2 * 0.6, cy - r2 * 0.35);
                p.line_to(cx + sgn * r2 * 0.6, cy + r2 * 0.35);
                p.close();
                p.fill(scol);
            }
            p.circle(cx, cy, r2 * 0.15);
            p.fill(rgb(sc.0 * 0.75, sc.1 * 0.75, sc.2 * 0.75));
        }
    }
}

fn ell(p: &mut Painter, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, c: Rgba) {
    p.save();
    p.translate(cx, cy);
    p.rotate(rot);
    p.ellipse(0.0, 0.0, rx, ry);
    p.restore();
    p.fill(c);
}

/// pose: stand | walk1 | walk2 | slide | flap
pub fn penguin(pose: &str, facing: f32) -> Painter {
    let (w, h) = if pose == "slide" {
        (44.0, 24.0)
    } else {
        (32.0, 42.0)
    };
    let mut p = Painter::new((w * S_PENG) as u32, (h * S_PENG) as u32);
    p.scale(S_PENG, S_PENG);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (dark, belly, orange) = (
        rgb(0.14, 0.16, 0.24),
        rgb(0.98, 0.98, 1.0),
        rgb(1.0, 0.6, 0.15),
    );
    let base = h - 2.0;
    if pose == "slide" {
        ell(&mut p, 21.0, base - 8.0, 17.1, 7.65, 0.0, dark);
        ell(&mut p, 22.0, base - 5.0, 13.6, 4.0, 0.0, belly);
        p.circle(36.0, base - 11.0, 1.6);
        p.fill(rgb(1.0, 1.0, 1.0));
        p.circle(36.4, base - 11.0, 0.9);
        p.fill(rgb(0.0, 0.0, 0.0));
        p.move_to(39.0, base - 10.0);
        p.line_to(44.0, base - 8.5);
        p.line_to(39.0, base - 7.5);
        p.close();
        p.fill(orange);
        p.move_to(2.0, base - 9.0);
        p.line_to(1.0, base - 12.0);
        p.line_to(2.0, base - 6.0);
        p.close();
        p.fill(orange);
        return p;
    }
    let fy = match pose {
        "walk1" => (-1.0, 1.0),
        "walk2" => (1.0, -1.0),
        _ => (0.0, 0.0),
    };
    for (i, fx) in [11.0f32, 21.0].iter().enumerate() {
        let dy = if i == 0 { fy.0 } else { fy.1 };
        ell(&mut p, *fx, base - 1.0 + dy * 0.8, 4.8, 2.1, 0.0, orange);
    }
    ell(&mut p, 16.0, base - 16.0, 11.05, 14.56, 0.0, dark);
    ell(&mut p, 18.0, base - 13.0, 7.0, 10.0, 0.0, belly);
    let wing = if pose == "flap" { -0.9 } else { 0.25 };
    p.save();
    p.translate(8.0, base - 22.0);
    p.rotate(wing);
    p.ellipse(0.0, 6.0, 2.8, 7.0);
    p.restore();
    p.fill(dark);
    p.circle(21.0, base - 28.0, 2.6);
    p.fill(rgb(1.0, 1.0, 1.0));
    p.circle(21.7, base - 28.0, 1.5);
    p.fill(rgb(0.0, 0.0, 0.0));
    p.circle(22.2, base - 28.7, 0.5);
    p.fill(rgb(1.0, 1.0, 1.0));
    p.move_to(25.0, base - 26.0);
    p.line_to(31.0, base - 24.5);
    p.line_to(25.0, base - 23.0);
    p.close();
    p.fill(orange);
    p.circle(21.0, base - 22.5, 2.0);
    p.fill((1.0, 0.55, 0.65, 0.65));
    p
}

/// pose: sit | hop | alert
pub fn bunny(pose: &str, facing: f32) -> Painter {
    let (w, h) = (32.0, 36.0);
    let mut p = Painter::new((w * S_BUNNY) as u32, (h * S_BUNNY) as u32);
    p.scale(S_BUNNY, S_BUNNY);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 2.0;
    let (white, shade, pink) = (
        rgb(1.0, 1.0, 1.0),
        rgb(0.82, 0.86, 0.94),
        rgb(1.0, 0.7, 0.78),
    );
    let stretch = pose == "hop";
    ell(&mut p, 6.0, base - 9.0, 4.0, 4.0, 0.0, white);
    ell(
        &mut p,
        14.0,
        base - 8.0,
        if stretch { 12.0 } else { 10.0 },
        if stretch { 6.5 } else { 7.5 },
        0.0,
        shade,
    );
    ell(
        &mut p,
        14.0,
        base - 8.5,
        if stretch { 11.0 } else { 9.2 },
        if stretch { 6.0 } else { 7.0 },
        0.0,
        white,
    );
    let (hx, hy) = if pose != "alert" {
        (23.0, base - 15.0)
    } else {
        (22.0, base - 18.0)
    };
    let ears = match pose {
        "sit" => [0.35, 0.6],
        "alert" => [-0.05, 0.12],
        _ => [0.8, 1.0],
    };
    for (i, rot) in ears.iter().enumerate() {
        let rot: &f32 = rot;
        let ex = hx - 2.0 + i as f32 * 3.0;
        let ox = ex + (-*rot).sin() * -6.0;
        ell(&mut p, ox, hy - 8.0, 2.6, 7.5, -rot, white);
        ell(&mut p, ox, hy - 8.0, 1.2, 5.5, -rot, pink);
    }
    ell(&mut p, hx, hy, 6.5, 5.8, 0.0, white);
    p.circle(hx + 2.5, hy - 1.0, 1.3);
    p.fill(rgb(0.1, 0.08, 0.12));
    p.circle(hx + 2.9, hy - 1.5, 0.45);
    p.fill(rgb(1.0, 1.0, 1.0));
    p.circle(hx + 6.0, hy + 1.0, 1.1);
    p.fill(pink);
    p.circle(hx + 1.5, hy + 2.5, 1.7);
    p.fill((1.0, 0.6, 0.7, 0.6));
    ell(
        &mut p,
        if stretch { 22.0 } else { 19.0 },
        base - 1.5,
        3.0,
        1.5,
        0.0,
        shade,
    );
    p
}

/// pose: perch | up | down
pub fn robin(pose: &str, facing: f32) -> Painter {
    let (w, h) = (26.0, 22.0);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (brown, breast) = (rgb(0.45, 0.33, 0.26), rgb(0.95, 0.42, 0.22));
    let base = h - 2.0;
    p.move_to(3.0, base - 9.0);
    p.line_to(1.0, base - 4.0);
    p.line_to(7.0, base - 7.0);
    p.close();
    p.fill(brown);
    ell(&mut p, 12.0, base - 8.0, 8.1, 6.5, 0.0, brown);
    ell(&mut p, 15.0, base - 7.0, 4.3, 4.8, 0.0, breast);
    p.circle(18.0, base - 13.0, 4.2);
    p.fill(brown);
    p.circle(19.5, base - 14.0, 1.1);
    p.fill(rgb(0.05, 0.05, 0.05));
    p.move_to(22.0, base - 13.5);
    p.line_to(25.5, base - 12.5);
    p.line_to(22.0, base - 11.5);
    p.close();
    p.fill(rgb(0.95, 0.75, 0.2));
    let wing = rgb(0.36, 0.26, 0.2);
    match pose {
        "up" => {
            p.move_to(9.0, base - 10.0);
            p.line_to(6.0, base - 20.0);
            p.line_to(15.0, base - 11.0);
        }
        "down" => {
            p.move_to(9.0, base - 7.0);
            p.line_to(6.0, base + 1.0);
            p.line_to(15.0, base - 6.0);
        }
        _ => {
            p.move_to(7.0, base - 9.0);
            p.curve_to(10.0, base - 4.0, 14.0, base - 5.0, 16.0, base - 8.0);
        }
    }
    p.close();
    p.fill(wing);
    if pose == "perch" {
        for x in [11.0, 14.0] {
            p.move_to(x, base - 2.0);
            p.line_to(x, base);
        }
        p.stroke(rgb(0.35, 0.25, 0.2), 1.0, false);
    }
    p
}

pub fn icicle(length: f32, width: f32) -> Painter {
    let (w, h) = (width + 4.0, length + 4.0);
    let mut p = Painter::new(w as u32, h as u32);
    let cx = w / 2.0;
    p.move_to(cx - width / 2.0, 0.0);
    p.curve_to(
        cx - width * 0.35,
        length * 0.4,
        cx - width * 0.12,
        length * 0.8,
        cx,
        length,
    );
    p.curve_to(
        cx + width * 0.12,
        length * 0.8,
        cx + width * 0.35,
        length * 0.4,
        cx + width / 2.0,
        0.0,
    );
    p.close();
    p.fill_shader(linear(
        cx - width / 2.0,
        0.0,
        cx + width / 2.0,
        0.0,
        &[
            (0.0, (0.75, 0.88, 1.0, 0.85)),
            (0.45, (1.0, 1.0, 1.0, 0.95)),
            (1.0, (0.6, 0.78, 0.95, 0.85)),
        ],
    ));
    p.move_to(cx - width * 0.15, 2.0);
    p.line_to(cx - width * 0.05, length * 0.6);
    p.stroke((1.0, 1.0, 1.0, 0.9), 0.8, false);
    p.circle(cx, length + 0.5, 1.3);
    p.fill((0.85, 0.95, 1.0, 0.9));
    p
}

pub fn splat(seed: u64) -> Painter {
    let s = 48.0;
    let mut p = Painter::new(48, 48);
    let mut rng = Rng::new(seed + 3);
    let c = s / 2.0;
    for i in 0..18 {
        let a = i as f32 / 18.0 * 2.0 * PI;
        let r = if i % 2 == 1 {
            rng.range(9.0, 15.0)
        } else {
            rng.range(13.0, 21.0)
        };
        p.line_to(c + a.cos() * r, c + a.sin() * r);
    }
    p.close();
    p.fill_shader(radial(
        c - 3.0,
        c - 3.0,
        1.0,
        c,
        c,
        20.0,
        &[(0.0, (1.0, 1.0, 1.0, 0.97)), (1.0, (0.82, 0.88, 0.96, 0.9))],
    ));
    for _ in 0..6 {
        let a = rng.range(0.0, 2.0 * PI);
        let d = rng.range(19.0, 23.0);
        let r = rng.range(1.0, 2.2);
        p.circle(c + a.cos() * d, c + a.sin() * d, r);
        p.fill((1.0, 1.0, 1.0, 0.9));
    }
    p
}

pub fn bulb(c: (f32, f32, f32), level: f32) -> Painter {
    let s = 16.0;
    let mut p = Painter::new(16, 16);
    p.paint_all(super::painter::Src::Shader(radial(
        s / 2.0,
        s / 2.0,
        0.0,
        s / 2.0,
        s / 2.0,
        s / 2.0,
        &[
            (0.0, (c.0, c.1, c.2, 0.75 * level)),
            (1.0, (c.0, c.1, c.2, 0.0)),
        ],
    )));
    let k = 0.5 + 0.5 * level;
    p.circle(s / 2.0, s / 2.0 + 1.0, 2.6);
    p.fill(rgb(
        c.0 * k + 0.3 * level,
        c.1 * k + 0.3 * level,
        c.2 * k + 0.3 * level,
    ));
    p.rect(s / 2.0 - 1.2, s / 2.0 - 3.4, 2.4, 2.0);
    p.fill(rgb(0.2, 0.35, 0.22));
    p
}

pub fn aurora(w: u32, h: u32, seed: u64) -> Painter {
    let mut p = Painter::new(w, h);
    let mut rng = Rng::new(seed);
    let cols = [(0.3, 1.0, 0.65), (0.3, 0.9, 0.95), (0.65, 0.45, 1.0)];
    let ph = [
        rng.range(0.0, std::f32::consts::TAU),
        rng.range(0.0, std::f32::consts::TAU),
        rng.range(0.0, std::f32::consts::TAU),
    ];
    let (wf, hf) = (w as f32, h as f32);
    let mut x = 0.0;
    while x < wf {
        let f = x / wf;
        let top = hf * (0.25 + 0.15 * (f * 7.0 + ph[0]).sin() + 0.08 * (f * 19.0 + ph[1]).sin());
        let len = hf * (0.35 + 0.2 * (0.5 + 0.5 * (f * 11.0 + ph[2]).sin()));
        let mix = 0.5 + 0.5 * (f * 5.0 + ph[1]).sin();
        let c0 = cols[0];
        let c1 = (
            cols[1].0 * (1.0 - mix) + cols[2].0 * mix,
            cols[1].1 * (1.0 - mix) + cols[2].1 * mix,
            cols[1].2 * (1.0 - mix) + cols[2].2 * mix,
        );
        let streak = 0.5 + 0.5 * (x * 0.9 + ph[0] * 3.0).sin();
        p.rect(x, top, 3.0, len);
        p.fill_shader(linear(
            0.0,
            top,
            0.0,
            top + len,
            &[
                (0.0, (c1.0, c1.1, c1.2, 0.0)),
                (0.35, (c1.0, c1.1, c1.2, 0.35 + 0.2 * streak)),
                (0.75, (c0.0, c0.1, c0.2, 0.55 + 0.3 * streak)),
                (1.0, (c0.0, c0.1, c0.2, 0.0)),
            ],
        ));
        x += 3.0;
    }
    p
}

/// Decals pressed into snow.
pub fn mark(kind: crate::sim::core::MarkKind, size: f32) -> Painter {
    use crate::sim::core::MarkKind;
    match kind {
        MarkKind::Angel => {
            let (w, h) = (size * 1.6, size * 1.4);
            let mut p = Painter::new(w as u32, h as u32);
            let (cx, cy) = (w / 2.0, h * 0.32);
            let shadow = (0.55, 0.65, 0.82, 0.55);
            for sgn in [-1.0f32, 1.0] {
                let mid = PI * (1.5 + sgn * 0.42);
                p.move_to(cx, cy + size * 0.15);
                p.arc(cx, cy + size * 0.15, size * 0.75, mid - 0.45, mid + 0.45);
                p.close();
                p.fill(shadow);
            }
            p.move_to(cx - size * 0.18, cy + size * 0.35);
            p.line_to(cx - size * 0.5, cy + size);
            p.line_to(cx + size * 0.5, cy + size);
            p.line_to(cx + size * 0.18, cy + size * 0.35);
            p.close();
            p.fill(shadow);
            p.circle(cx, cy - size * 0.08, size * 0.2);
            p.fill(shadow);
            p.new_sub();
            p.arc(cx, cy - size * 0.08, size * 0.2, PI, 2.0 * PI);
            p.stroke((1.0, 1.0, 1.0, 0.5), 1.0, false);
            p
        }
        MarkKind::Paw => {
            let mut p = Painter::new(14, 8);
            for x in [4.0, 10.0] {
                p.ellipse(x, 4.0, 1.6, 2.9);
                p.fill((0.5, 0.6, 0.78, 0.6));
            }
            p
        }
        MarkKind::Penguin => {
            let mut p = Painter::new(14, 8);
            for a in [-0.6f32, 0.0, 0.6] {
                p.move_to(7.0, 6.0);
                p.line_to(7.0 + a.sin() * 5.0, 6.0 - a.cos() * 5.0);
            }
            p.stroke((0.5, 0.6, 0.78, 0.6), 1.3, true);
            p
        }
    }
}

/// A little ♪ (drawn, so no font needs the glyph).
pub fn note() -> Painter {
    let mut p = Painter::new(16, 20);
    let ink = (1.0, 0.85, 0.9, 1.0);
    p.ellipse(5.0, 15.5, 3.6, 2.7);
    p.fill(ink);
    p.rect(7.6, 3.0, 1.7, 12.5);
    p.fill(ink);
    p.move_to(9.3, 3.0);
    p.curve_to(12.0, 4.0, 14.5, 6.0, 13.5, 10.0);
    p.curve_to(13.0, 7.5, 11.5, 6.8, 9.3, 6.6);
    p.close();
    p.fill(ink);
    p
}
