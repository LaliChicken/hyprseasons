//! Winter sprites: soft, rounded and a little lumpy, like things made of snow.

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, bbox, darker, linear, lumpy, radial, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const S_PENG: f32 = 1.25 * CRITTER_SCALE;
pub const S_BUNNY: f32 = 1.2 * CRITTER_SCALE;
pub const S_ROBIN: f32 = CRITTER_SCALE;
/// Unscaled bunny canvas height (feet 2 px above the bottom).
pub const BUNNY_H: f32 = 39.0;
pub const SCARVES: [(f32, f32, f32); 4] = [
    (0.84, 0.25, 0.27),
    (0.27, 0.62, 0.42),
    (0.33, 0.52, 0.86),
    (0.96, 0.56, 0.72),
];
pub const FAIRY: [(f32, f32, f32); 5] = [
    (1.0, 0.3, 0.3),
    (0.35, 0.95, 0.45),
    (1.0, 0.8, 0.3),
    (0.4, 0.6, 1.0),
    (1.0, 0.5, 0.85),
];

const SNOW: Rgba = (0.975, 0.985, 1.0, 1.0);
const SNOW_SHADOW: Rgba = (0.56, 0.67, 0.86, 0.78);
const SNOW_LINE: Rgba = (0.52, 0.62, 0.8, 0.5);
const COAL: Rgba = (0.12, 0.12, 0.16, 1.0);

/// Soft round dot (distant snowflakes, droplets, debris).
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
            (0.4, col(alpha * 0.85)),
            (0.7, col(alpha * 0.3)),
            (1.0, col(0.0)),
        ],
    )));
    p
}

/// A little six-armed snow crystal with a soft glow (the nearest flakes).
pub fn crystal(c: [f32; 3], alpha: f32) -> Painter {
    let s = 32.0;
    let mut p = Painter::new(32, 32);
    let (cx, cy) = (s / 2.0, s / 2.0);
    p.soft(cx, cy, 12.0, 12.0, (c[0], c[1], c[2], alpha * 0.35));
    let ink = (c[0], c[1], c[2], alpha);
    for k in 0..6 {
        let a = k as f32 / 6.0 * 2.0 * PI + 0.26;
        let (dx, dy) = (a.cos(), a.sin());
        p.move_to(cx, cy);
        p.line_to(cx + dx * 11.0, cy + dy * 11.0);
        for (t, len) in [(0.45, 4.0), (0.72, 3.0)] {
            let (bx, by) = (cx + dx * 11.0 * t, cy + dy * 11.0 * t);
            for side in [-1.0f32, 1.0] {
                let b = a + side * 0.75;
                p.move_to(bx, by);
                p.line_to(bx + b.cos() * len, by + b.sin() * len);
            }
        }
        p.stroke(ink, 1.6, true);
    }
    p.circle(cx, cy, 2.2);
    p.fill(ink);
    p
}

/// A packed-snow sphere: lumpy, cool shadow, bright highlight, a few glints.
pub fn sphere(p: &mut Painter, cx: f32, cy: f32, r: f32, seed: u64) {
    let pts = lumpy(cx, cy, r, r, 28, 0.035, seed);
    let bb = bbox(&pts);
    p.shaded(
        &|p: &mut Painter| p.blob(&pts),
        SNOW,
        SNOW_SHADOW,
        Some((SNOW_LINE, 1.0)),
        bb,
    );
    // light bouncing up from the snow below
    p.soft(
        cx + r * 0.1,
        cy + r * 0.66,
        r * 0.55,
        r * 0.2,
        (0.85, 0.92, 1.0, 0.35),
    );
    p.soft(
        cx - r * 0.34,
        cy - r * 0.4,
        r * 0.45,
        r * 0.34,
        (1.0, 1.0, 1.0, 0.95),
    );
    let mut rng = Rng::new(seed + 1);
    for _ in 0..(r * 0.45) as usize {
        let a = rng.range(0.0, 2.0 * PI);
        let d = r * rng.range(0.15, 0.85).sqrt();
        let rr = rng.range(0.8, 2.2);
        p.soft(
            cx + a.cos() * d,
            cy + a.sin() * d,
            rr * 1.6,
            rr,
            (0.62, 0.74, 0.9, 0.3),
        );
    }
    for _ in 0..(r / 9.0).ceil() as usize {
        let a = rng.range(PI * 1.05, PI * 1.6);
        let d = r * rng.range(0.4, 0.8);
        let (x, y) = (cx + a.cos() * d, cy + a.sin() * d);
        glint(p, x, y, rng.range(1.2, 2.2));
    }
}

/// Tiny four-point sparkle.
fn glint(p: &mut Painter, x: f32, y: f32, s: f32) {
    p.move_to(x - s, y);
    p.line_to(x + s, y);
    p.move_to(x, y - s);
    p.line_to(x, y + s);
    p.stroke((1.0, 1.0, 1.0, 0.95), 0.7, true);
}

pub fn ball(r: f32) -> Painter {
    let pad = 3.0;
    let size = (2.0 * r).ceil() + 2.0 * pad;
    let mut p = Painter::new(size as u32, size as u32);
    sphere(&mut p, size / 2.0, size / 2.0, r, r as u64);
    p.ink(INK);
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

fn coal(p: &mut Painter, x: f32, y: f32, r: f32, seed: u64) {
    let pts = lumpy(x, y, r, r * 0.92, 7, 0.14, seed);
    p.blob(&pts);
    p.fill(COAL);
    p.circle(x - r * 0.3, y - r * 0.35, r * 0.3);
    p.fill((1.0, 1.0, 1.0, 0.45));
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
    // soft shadow on the snow
    p.soft(0.0, -1.0, r0 * 1.1, r0 * 0.18, (0.35, 0.45, 0.65, 0.35));
    sphere(&mut p, 0.0, c0, r0, seed * 7);
    // twig arms (behind the middle ball); the right one waves
    let twig = rgb(0.42, 0.27, 0.16);
    let right = [
        (r1 * 2.15, c1 - r1 * 0.95),
        (r1 * 1.6, c1 - r1 * 1.85),
        (r1 * 2.2, c1 - r1 * 1.45),
    ][wave % 3];
    for sgn in [-1.0f32, 1.0] {
        let (sx, sy) = (sgn * r1 * 0.7, c1 - r1 * 0.05);
        let (ex, ey) = if sgn > 0.0 {
            right
        } else {
            (-r1 * 2.15, c1 - r1 * 0.95)
        };
        let mid = (
            (sx + ex) / 2.0 + sgn * r1 * 0.08,
            (sy + ey) / 2.0 + r1 * 0.12,
        );
        let wd = (r1 * 0.12).max(2.4);
        p.taper(&[(sx, sy), mid, (ex, ey)], wd, wd * 0.45, twig);
        let (fx, fy) = (sx + (ex - sx) * 0.62, sy + (ey - sy) * 0.62);
        p.taper(
            &[
                (fx, fy),
                (fx + sgn * r1 * 0.12, fy - r1 * 0.22),
                (fx + sgn * r1 * 0.1, fy - r1 * 0.42),
            ],
            wd * 0.6,
            wd * 0.3,
            twig,
        );
        p.taper(
            &[(ex, ey), (ex + sgn * r1 * 0.24, ey - r1 * 0.08)],
            wd * 0.5,
            wd * 0.28,
            twig,
        );
        p.taper(
            &[(ex, ey), (ex + sgn * r1 * 0.14, ey - r1 * 0.26)],
            wd * 0.5,
            wd * 0.28,
            twig,
        );
    }
    sphere(&mut p, 0.0, c1, r1, seed * 7 + 1);
    sphere(&mut p, 0.0, c2, r2, seed * 7 + 2);
    for (k, i) in [-1.0f32, 0.0, 1.0].iter().enumerate() {
        coal(
            &mut p,
            r1 * 0.04 * i,
            c1 + i * r1 * 0.36,
            (r1 * 0.09).max(1.7),
            seed * 13 + k as u64,
        );
    }
    scarf(&mut p, r2, c2, SCARVES[outfit % 4]);
    // face
    let er = (r2 * 0.13).max(1.6);
    for sgn in [-1.0f32, 1.0] {
        let (ex, ey) = (sgn * r2 * 0.34, c2 - r2 * 0.18);
        if blink {
            p.eye_closed(ex, ey, er * 1.1, COAL);
        } else {
            p.eye(ex, ey, er);
        }
    }
    for i in 0..5 {
        let a = PI * (0.28 + 0.11 * i as f32);
        let s = if i == 2 { 1.15 } else { 1.0 };
        coal(
            &mut p,
            a.cos() * r2 * 0.46,
            c2 + r2 * 0.08 + a.sin() * r2 * 0.3,
            (r2 * 0.055).max(1.0) * s,
            seed + i as u64,
        );
    }
    for sgn in [-1.0f32, 1.0] {
        p.blush(sgn * r2 * 0.6, c2 + r2 * 0.1, r2 * 0.2);
    }
    carrot(&mut p, r2, c2);
    hat(
        &mut p,
        outfit % 4,
        r2,
        c2,
        g.head_top,
        SCARVES[outfit % 4],
        seed,
    );
    p.ink(INK);
    (p, [-g.half, g.top, w as f32, h as f32])
}

fn carrot(p: &mut Painter, r2: f32, c2: f32) {
    let pts = [
        (0.0, c2 - r2 * 0.02),
        (r2 * 0.4, c2 + r2 * 0.02),
        (r2 * 0.82, c2 + r2 * 0.12),
    ];
    p.taper(&pts, r2 * 0.24, 0.8, rgb(0.96, 0.52, 0.14));
    // shaded underside + ridges
    p.taper(
        &[
            (r2 * 0.02, c2 + r2 * 0.06),
            (r2 * 0.4, c2 + r2 * 0.08),
            (r2 * 0.8, c2 + r2 * 0.13),
        ],
        r2 * 0.08,
        0.5,
        rgb(0.82, 0.36, 0.08),
    );
    for t in [0.25f32, 0.5] {
        let x = r2 * 0.82 * t;
        let y = c2 + r2 * 0.12 * t;
        p.move_to(x, y - r2 * 0.09 * (1.0 - t));
        p.line_to(x + r2 * 0.05, y + r2 * 0.02);
        p.stroke((0.7, 0.3, 0.08, 0.7), 0.8, true);
    }
}

fn scarf(p: &mut Painter, r2: f32, c2: f32, sc: (f32, f32, f32)) {
    let col = rgb(sc.0, sc.1, sc.2);
    let shadow = (sc.0 * 0.55, sc.1 * 0.5, sc.2 * 0.55, 0.85);
    let line = (sc.0 * 0.5, sc.1 * 0.45, sc.2 * 0.5, 0.8);
    let neck = c2 + r2 * 0.84;
    // hanging tail first (behind the wrap)
    let tail: Vec<Pt> = vec![
        (r2 * 0.18, neck),
        (r2 * 0.6, neck + r2 * 0.05),
        (r2 * 0.78, neck + r2 * 0.95),
        (r2 * 0.66, neck + r2 * 1.05),
        (r2 * 0.4, neck + r2 * 0.98),
        (r2 * 0.22, neck + r2 * 0.25),
    ];
    let tb = bbox(&tail);
    p.shaded(
        &|p: &mut Painter| p.blob(&tail),
        col,
        shadow,
        Some((line, 0.9)),
        tb,
    );
    for k in 0..4 {
        let x = r2 * (0.44 + 0.08 * k as f32);
        let y = neck + r2 * (0.98 + 0.01 * k as f32);
        p.move_to(x, y);
        p.line_to(x + r2 * 0.02, y + r2 * 0.16);
        p.stroke(col, (r2 * 0.05).max(1.0), true);
    }
    // the wrap hugging the neck
    let wrap: Vec<Pt> = vec![
        (-r2 * 1.0, neck - r2 * 0.2),
        (-r2 * 0.5, neck - r2 * 0.04),
        (0.0, neck),
        (r2 * 0.5, neck - r2 * 0.04),
        (r2 * 1.0, neck - r2 * 0.2),
        (r2 * 1.02, neck + r2 * 0.1),
        (r2 * 0.5, neck + r2 * 0.28),
        (0.0, neck + r2 * 0.32),
        (-r2 * 0.5, neck + r2 * 0.28),
        (-r2 * 1.02, neck + r2 * 0.1),
    ];
    let wb = bbox(&wrap);
    p.shaded(
        &|p: &mut Painter| p.blob(&wrap),
        col,
        shadow,
        Some((line, 0.9)),
        wb,
    );
    // knitted stripes
    for x in [-0.55f32, -0.1, 0.35, 0.8] {
        p.spline(&[
            (r2 * x, neck - r2 * 0.03),
            (r2 * (x + 0.03), neck + r2 * 0.12),
            (r2 * x, neck + r2 * 0.27),
        ]);
        p.stroke((1.0, 1.0, 1.0, 0.35), (r2 * 0.07).max(1.0), true);
    }
    // knot
    let knot = lumpy(r2 * 0.3, neck + r2 * 0.08, r2 * 0.17, r2 * 0.15, 8, 0.08, 3);
    let kb = bbox(&knot);
    p.shaded(&|p: &mut Painter| p.blob(&knot), col, shadow, None, kb);
}

fn hat(
    p: &mut Painter,
    kind: usize,
    r2: f32,
    c2: f32,
    head_top: f32,
    sc: (f32, f32, f32),
    seed: u64,
) {
    let col = rgb(sc.0, sc.1, sc.2);
    let shadow = (sc.0 * 0.55, sc.1 * 0.5, sc.2 * 0.55, 0.85);
    let line = (sc.0 * 0.5, sc.1 * 0.45, sc.2 * 0.5, 0.8);
    match kind {
        0 => {
            // top hat, tipped a little
            p.save();
            p.translate(0.0, head_top);
            p.rotate(-0.1);
            let ink = rgb(0.16, 0.16, 0.22);
            let ink_shadow = (0.02, 0.02, 0.05, 0.9);
            let ink_line = Some(((0.05, 0.05, 0.08, 1.0), 0.9));
            let crown: Vec<Pt> = vec![
                (-r2 * 0.6, -r2 * 0.1),
                (-r2 * 0.66, -r2 * 1.2),
                (0.0, -r2 * 1.3),
                (r2 * 0.66, -r2 * 1.2),
                (r2 * 0.6, -r2 * 0.1),
                (0.0, -r2 * 0.02),
            ];
            let cb = bbox(&crown);
            p.shaded(
                &|p: &mut Painter| p.blob(&crown),
                ink,
                ink_shadow,
                ink_line,
                cb,
            );
            p.rect(-r2 * 0.62, -r2 * 0.42, r2 * 1.24, r2 * 0.2);
            p.fill(col);
            p.taper(
                &[(-r2 * 0.4, -r2 * 1.12), (-r2 * 0.45, -r2 * 0.6)],
                r2 * 0.12,
                r2 * 0.04,
                (1.0, 1.0, 1.0, 0.18),
            );
            let brim: Vec<Pt> = vec![
                (-r2 * 1.0, -r2 * 0.06),
                (0.0, -r2 * 0.2),
                (r2 * 1.0, -r2 * 0.06),
                (r2 * 0.9, r2 * 0.08),
                (0.0, r2 * 0.02),
                (-r2 * 0.9, r2 * 0.08),
            ];
            let bb = bbox(&brim);
            p.shaded(
                &|p: &mut Painter| p.blob(&brim),
                ink,
                ink_shadow,
                ink_line,
                bb,
            );
            p.restore();
        }
        1 => {
            // knitted beanie with a pompom
            let dome: Vec<Pt> = vec![
                (-r2 * 1.0, c2 - r2 * 0.3),
                (-r2 * 0.85, c2 - r2 * 0.95),
                (0.0, c2 - r2 * 1.28),
                (r2 * 0.85, c2 - r2 * 0.95),
                (r2 * 1.0, c2 - r2 * 0.3),
            ];
            let db = bbox(&dome);
            p.shaded(
                &|p: &mut Painter| p.blob(&dome),
                col,
                shadow,
                Some((line, 0.9)),
                db,
            );
            let cuff: Vec<Pt> = vec![
                (-r2 * 1.06, c2 - r2 * 0.52),
                (0.0, c2 - r2 * 0.62),
                (r2 * 1.06, c2 - r2 * 0.52),
                (r2 * 1.06, c2 - r2 * 0.24),
                (0.0, c2 - r2 * 0.32),
                (-r2 * 1.06, c2 - r2 * 0.24),
            ];
            let light = rgb(
                (sc.0 + 0.2).min(1.0),
                (sc.1 + 0.2).min(1.0),
                (sc.2 + 0.2).min(1.0),
            );
            let cb = bbox(&cuff);
            p.shaded(
                &|p: &mut Painter| p.blob(&cuff),
                light,
                shadow,
                Some((line, 0.9)),
                cb,
            );
            for k in -4..=4 {
                let x = k as f32 * r2 * 0.22;
                p.move_to(x, c2 - r2 * 0.56);
                p.line_to(x, c2 - r2 * 0.3);
                p.stroke(
                    (sc.0 * 0.6, sc.1 * 0.55, sc.2 * 0.6, 0.45),
                    (r2 * 0.05).max(0.8),
                    true,
                );
            }
            let pom = lumpy(0.0, c2 - r2 * 1.35, r2 * 0.3, r2 * 0.28, 12, 0.12, seed);
            let pb = bbox(&pom);
            p.shaded(
                &|p: &mut Painter| p.blob(&pom),
                SNOW,
                SNOW_SHADOW,
                Some((SNOW_LINE, 0.8)),
                pb,
            );
        }
        2 => {
            // fluffy earmuffs
            p.spline(&[
                (-r2 * 0.95, c2 - r2 * 0.1),
                (-r2 * 0.6, c2 - r2 * 0.92),
                (0.0, c2 - r2 * 1.12),
                (r2 * 0.6, c2 - r2 * 0.92),
                (r2 * 0.95, c2 - r2 * 0.1),
            ]);
            p.stroke(rgb(0.32, 0.32, 0.42), (r2 * 0.14).max(2.0), true);
            for sgn in [-1.0f32, 1.0] {
                let muff = lumpy(
                    sgn * r2 * 0.97,
                    c2 - r2 * 0.05,
                    r2 * 0.34,
                    r2 * 0.38,
                    12,
                    0.1,
                    seed + 9,
                );
                let mb = bbox(&muff);
                p.shaded(&|p: &mut Painter| p.blob(&muff), col, shadow, None, mb);
                p.soft(
                    sgn * r2 * 0.9,
                    c2 - r2 * 0.16,
                    r2 * 0.14,
                    r2 * 0.11,
                    (1.0, 1.0, 1.0, 0.55),
                );
            }
        }
        _ => {
            // a big bow
            let (cx, cy) = (r2 * 0.42, c2 - r2 * 0.86);
            for sgn in [-1.0f32, 1.0] {
                let lobe: Vec<Pt> = vec![
                    (cx, cy),
                    (cx + sgn * r2 * 0.35, cy - r2 * 0.4),
                    (cx + sgn * r2 * 0.68, cy - r2 * 0.28),
                    (cx + sgn * r2 * 0.66, cy + r2 * 0.25),
                    (cx + sgn * r2 * 0.32, cy + r2 * 0.3),
                ];
                let lb = bbox(&lobe);
                p.shaded(
                    &|p: &mut Painter| p.blob(&lobe),
                    col,
                    shadow,
                    Some((line, 0.8)),
                    lb,
                );
                p.spline(&[
                    (cx + sgn * r2 * 0.12, cy - r2 * 0.04),
                    (cx + sgn * r2 * 0.36, cy - r2 * 0.06),
                    (cx + sgn * r2 * 0.52, cy + r2 * 0.02),
                ]);
                p.stroke(
                    (sc.0 * 0.6, sc.1 * 0.5, sc.2 * 0.6, 0.6),
                    (r2 * 0.05).max(0.8),
                    true,
                );
            }
            let knot = lumpy(cx, cy, r2 * 0.15, r2 * 0.17, 8, 0.05, seed);
            let kb = bbox(&knot);
            p.shaded(
                &|p: &mut Painter| p.blob(&knot),
                col,
                shadow,
                Some((line, 0.8)),
                kb,
            );
        }
    }
}

fn foot(p: &mut Painter, x: f32, y: f32, w: f32, c: Rgba) {
    let pts: Vec<Pt> = vec![
        (x - w, y - 1.2),
        (x - w * 0.5, y + 0.5),
        (x - w * 0.15, y - 0.1),
        (x + w * 0.25, y + 0.6),
        (x + w * 0.65, y - 0.05),
        (x + w * 1.05, y + 0.35),
        (x + w * 0.8, y - 1.8),
        (x, y - 2.7),
    ];
    let bb = bbox(&pts);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&pts),
        c,
        (0.7, 0.3, 0.05, 0.7),
        None,
        bb,
    );
    // webbing creases between the toes
    for k in [-0.3f32, 0.45] {
        p.move_to(x + w * k, y - 1.6);
        p.line_to(x + w * k, y - 0.1);
    }
    p.stroke(darker(c, 0.7), 0.45, true);
}

/// A soft little feather tuft for a bird's head.
fn crest(p: &mut Painter, x: f32, y: f32, c: Rgba) {
    p.tuft(x - 1.2, y + 0.6, -1.95, 3.2, 1.8, -0.25, c);
    p.tuft(x, y + 0.4, -1.45, 4.2, 2.0, 0.2, c);
    p.tuft(x + 1.3, y + 0.8, -1.05, 2.8, 1.6, 0.25, c);
}

/// pose: stand | walk1 | walk2 | slide | flap
pub fn penguin(pose: &str, facing: f32) -> Painter {
    let (w, h) = if pose == "slide" {
        (44.0, 24.0)
    } else {
        (32.0, 42.0)
    };
    let mut p = Painter::hires((w * S_PENG) as u32, (h * S_PENG) as u32);
    p.scale(S_PENG, S_PENG);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let navy = rgb(0.2, 0.25, 0.4);
    let navy_shadow = (0.03, 0.04, 0.12, 0.85);
    let navy_line = Some(((0.06, 0.07, 0.14, 0.9), 0.5));
    let feather = (0.36, 0.43, 0.62, 0.55);
    let white = rgb(0.99, 0.99, 1.0);
    let white_shadow = (0.62, 0.7, 0.9, 0.7);
    let orange = rgb(1.0, 0.64, 0.2);
    let iris = (0.32, 0.5, 0.85, 1.0);
    let base = h - 2.0;
    if pose == "slide" {
        let body: Vec<Pt> = vec![
            (4.0, base - 9.0),
            (12.0, base - 15.0),
            (26.0, base - 16.0),
            (37.0, base - 13.0),
            (41.0, base - 7.0),
            (36.0, base - 1.0),
            (20.0, base + 0.5),
            (7.0, base - 2.0),
        ];
        let bb = bbox(&body);
        p.soft_shaded(
            &|p: &mut Painter| p.blob(&body),
            navy,
            navy_shadow,
            navy_line,
            bb,
        );
        p.blob(&body);
        p.clip();
        for row in 0..2 {
            let y = base - 13.5 + row as f32 * 2.6;
            let pts: Vec<Pt> = (0..6)
                .map(|i| (9.0 + i as f32 * 3.6 + row as f32 * 1.8, y))
                .collect();
            p.scallops(&pts, 1.4, feather, 0.5);
        }
        p.unclip();
        let belly: Vec<Pt> = vec![
            (9.0, base - 4.0),
            (20.0, base - 6.5),
            (33.0, base - 6.0),
            (37.0, base - 3.0),
            (28.0, base),
            (14.0, base),
        ];
        let lb = bbox(&belly);
        p.soft_shaded(
            &|p: &mut Painter| p.blob(&belly),
            white,
            white_shadow,
            None,
            lb,
        );
        let face: Vec<Pt> = vec![
            (31.0, base - 13.0),
            (36.5, base - 12.5),
            (39.0, base - 8.0),
            (35.0, base - 6.0),
            (30.5, base - 8.5),
        ];
        p.blob(&face);
        p.fill(white);
        p.eye_c(35.2, base - 10.4, 1.5, iris);
        p.blush(36.0, base - 7.2, 1.6);
        p.blob(&[(39.5, base - 10.0), (43.5, base - 8.6), (39.6, base - 7.2)]);
        p.fill(orange);
        p.ellipse(40.8, base - 9.3, 1.0, 0.4);
        p.fill((1.0, 0.95, 0.8, 0.7));
        crest(&mut p, 33.0, base - 13.0, navy);
        p.taper(
            &[(14.0, base - 13.0), (9.0, base - 17.0), (4.0, base - 17.5)],
            4.0,
            1.5,
            navy,
        );
        foot(&mut p, 3.0, base - 4.5, 3.0, orange);
        p.ink(INK_SOFT);
        return p;
    }
    let fy = match pose {
        "walk1" => (-1.0, 0.8),
        "walk2" => (0.8, -1.0),
        _ => (0.0, 0.0),
    };
    foot(&mut p, 11.5, base + fy.0, 4.0, orange);
    foot(&mut p, 21.0, base + fy.1, 4.0, orange);
    // head tuft, behind the body outline
    crest(&mut p, 16.5, 6.6, navy);
    // body: a soft egg
    let body: Vec<Pt> = vec![
        (16.0, 5.5),
        (23.5, 8.5),
        (27.5, 19.0),
        (28.0, 30.0),
        (24.0, 37.5),
        (16.0, 39.5),
        (8.5, 37.5),
        (4.2, 30.0),
        (4.8, 19.0),
        (8.8, 8.5),
    ];
    let bb = bbox(&body);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&body),
        navy,
        navy_shadow,
        navy_line,
        bb,
    );
    // feather texture across the back
    p.blob(&body);
    p.clip();
    for row in 0..5 {
        let y = 11.0 + row as f32 * 5.0;
        let pts: Vec<Pt> = (0..3)
            .map(|i| {
                (
                    6.5 + i as f32 * 3.4 + (row % 2) as f32 * 1.7,
                    y + i as f32 * 0.4,
                )
            })
            .collect();
        p.scallops(&pts, 1.5, feather, 0.5);
    }
    p.unclip();
    // white face + belly, shifted toward the way it faces
    let belly: Vec<Pt> = vec![
        (19.5, 10.5),
        (24.5, 13.0),
        (25.8, 22.0),
        (25.0, 31.0),
        (20.5, 37.2),
        (14.5, 37.4),
        (10.5, 32.0),
        (10.4, 23.0),
        (12.5, 15.5),
        (15.5, 12.0),
    ];
    let lb = bbox(&belly);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&belly),
        white,
        white_shadow,
        None,
        lb,
    );
    // fluffy chest down
    p.blob(&belly);
    p.clip();
    for (x, y) in [
        (13.0f32, 27.0f32),
        (17.5, 29.5),
        (22.0, 27.5),
        (15.0, 33.0),
        (20.0, 34.0),
    ] {
        p.spline(&[(x - 1.4, y), (x, y + 1.0), (x + 1.4, y)]);
    }
    p.stroke((0.7, 0.76, 0.92, 0.7), 0.5, true);
    p.unclip();
    // flipper, tipped with pale feathers
    let rot = if pose == "flap" { -0.95 } else { 0.2 };
    p.save();
    p.translate(7.5, 19.0);
    p.rotate(rot);
    let flip: Vec<Pt> = vec![
        (0.0, -1.0),
        (2.6, 2.0),
        (2.2, 10.0),
        (0.0, 13.5),
        (-2.0, 10.0),
        (-2.2, 2.0),
    ];
    let fb = bbox(&flip);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&flip),
        navy,
        navy_shadow,
        navy_line,
        fb,
    );
    p.blob(&flip);
    p.clip();
    p.spline(&[(-2.4, 9.0), (0.0, 11.6), (2.4, 9.0)]);
    p.stroke((0.55, 0.62, 0.8, 0.8), 1.0, true);
    p.unclip();
    p.restore();
    // face
    p.eye_c(16.0, 17.0, 2.0, iris);
    p.eye_c(22.5, 17.0, 2.0, iris);
    p.blush(14.2, 21.0, 2.1);
    p.blush(24.8, 21.0, 2.1);
    // two-part beak with a shine
    p.blob(&[(17.4, 19.1), (21.2, 19.1), (19.3, 21.0)]);
    p.fill(orange);
    p.blob(&[(17.9, 20.4), (20.7, 20.4), (19.3, 22.6)]);
    p.fill(darker(orange, 0.85));
    p.ellipse(18.6, 19.6, 0.9, 0.35);
    p.fill((1.0, 0.95, 0.8, 0.75));
    p.ink(INK_SOFT);
    p
}

/// pose: sit | hop | alert
pub fn bunny(pose: &str, facing: f32) -> Painter {
    let (w, h) = (32.0, BUNNY_H);
    let mut p = Painter::hires((w * S_BUNNY) as u32, (h * S_BUNNY) as u32);
    p.scale(S_BUNNY, S_BUNNY);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 2.0;
    let white = rgb(1.0, 1.0, 1.0);
    let shadow = (0.66, 0.72, 0.9, 0.75);
    let fur = (0.72, 0.78, 0.94, 0.5);
    let line = Some(((0.6, 0.64, 0.8, 0.8), 0.5));
    let pink = (1.0, 0.62, 0.72, 1.0);
    let (hx, hy, body, ear_rot) = match pose {
        "hop" => (
            23.0,
            base - 13.0,
            (14.0, base - 8.0, 11.5, 6.6),
            (1.05f32, 1.25f32),
        ),
        "alert" => (
            21.5,
            base - 18.5,
            (14.5, base - 9.0, 8.8, 8.4),
            (-0.08, 0.1),
        ),
        _ => (
            22.0,
            base - 15.0,
            (14.0, base - 7.5, 10.0, 7.6),
            (0.4, 0.65),
        ),
    };
    // cotton tail: a fluffy pompom
    let (tx, ty) = (body.0 - body.2 + 1.0, body.1 - 1.5);
    for i in 0..12 {
        let a = i as f32 / 12.0 * 2.0 * PI;
        p.tuft(
            tx + a.cos() * 1.5,
            ty + a.sin() * 1.5,
            a,
            2.5,
            3.0,
            0.3,
            white,
        );
    }
    p.circle(tx, ty, 3.2);
    p.fill(white);
    p.soft(tx + 0.8, ty + 1.2, 2.4, 1.8, (0.7, 0.76, 0.92, 0.6));
    // ears (behind the head)
    for (i, rot) in [ear_rot.0, ear_rot.1].iter().enumerate() {
        p.save();
        p.translate(hx - 3.0 + i as f32 * 4.2, hy - 5.0);
        p.rotate(-rot);
        let ear: Vec<Pt> = vec![
            (0.0, 1.0),
            (3.0, -3.5),
            (3.0, -9.5),
            (0.0, -12.8),
            (-2.8, -9.5),
            (-2.8, -3.5),
        ];
        let eb = bbox(&ear);
        p.soft_shaded(&|p: &mut Painter| p.blob(&ear), white, shadow, line, eb);
        p.blob(&[
            (0.0, -1.5),
            (1.5, -4.5),
            (1.4, -9.0),
            (0.0, -10.8),
            (-1.3, -9.0),
            (-1.5, -4.5),
        ]);
        p.fill_shader(linear(
            0.0,
            -12.0,
            0.0,
            0.0,
            &[(0.0, (1.0, 0.66, 0.76, 1.0)), (1.0, (1.0, 0.86, 0.9, 0.7))],
        ));
        // fine veins and a wisp of fluff at the root
        p.spline(&[(0.0, -2.5), (0.1, -6.0), (0.0, -9.5)]);
        p.stroke((0.95, 0.5, 0.62, 0.45), 0.4, true);
        p.tuft(-0.6, 0.0, -1.7, 3.2, 1.4, 0.15, white);
        p.tuft(0.8, 0.2, -1.4, 2.6, 1.2, -0.15, white);
        p.restore();
    }
    // hind foot, peeking out under the body
    let hind = if pose == "hop" {
        (body.0 - body.2 * 0.7, base - 2.5)
    } else {
        (body.0 - 1.0, base - 1.2)
    };
    p.ellipse(hind.0, hind.1, 4.6, 1.8);
    p.fill(white);
    // fluffy body
    let bpts = lumpy(body.0, body.1, body.2, body.3, 16, 0.05, 7);
    let bb = bbox(&bpts);
    p.soft_shaded(&|p: &mut Painter| p.blob(&bpts), white, shadow, line, bb);
    p.blob(&bpts);
    p.clip();
    p.fur_patch(
        body.0 - 2.0,
        body.1 - 1.0,
        body.2 * 0.7,
        body.3 * 0.6,
        2.6,
        14,
        2.4,
        fur,
        3,
    );
    p.unclip();
    // chest fluff where the head meets the body
    p.tuft_row(
        &[
            (hx - 3.5, hy + 5.0),
            (hx - 1.5, hy + 6.0),
            (hx + 0.5, hy + 6.3),
        ],
        1.9,
        3.0,
        2.2,
        white,
    );
    // head
    let head = lumpy(hx, hy, 8.8, 7.8, 14, 0.03, 4);
    let hb = bbox(&head);
    p.soft_shaded(&|p: &mut Painter| p.blob(&head), white, shadow, line, hb);
    // cheek fluff
    p.tuft(hx - 6.5, hy + 3.5, 2.5, 3.2, 2.4, -0.2, white);
    p.tuft(hx - 7.6, hy + 1.2, 3.0, 2.8, 2.2, -0.2, white);
    p.eye_c(hx + 3.0, hy - 1.0, 2.1, (0.75, 0.3, 0.42, 1.0));
    p.blush(hx + 2.0, hy + 3.4, 2.1);
    // nose, whiskers and a tiny ":3" mouth
    p.nose(hx + 8.0, hy + 1.2, 0.95, pink);
    p.whiskers(hx + 6.8, hy + 2.6, 4.6, 1.0, (0.62, 0.66, 0.8, 0.6));
    p.cat_mouth(hx + 7.9, hy + 2.3, 1.0, (0.75, 0.5, 0.55, 0.9));
    // front paw with toe lines
    let paw_x = if pose == "hop" { 23.0 } else { 19.5 };
    p.leg(
        (paw_x - 0.5, base - 5.5),
        (paw_x, base - 1.6),
        3.4,
        white,
        white,
        (0.68, 0.72, 0.86, 0.8),
        1.0,
    );
    p.ink(INK_SOFT);
    p
}

/// pose: perch | up | down
pub fn robin(pose: &str, facing: f32) -> Painter {
    let (w, h) = (26.0, 22.0);
    let mut p = Painter::hires((w * S_ROBIN) as u32, (h * S_ROBIN) as u32);
    p.scale(S_ROBIN, S_ROBIN);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let brown = rgb(0.56, 0.41, 0.31);
    let shadow = (0.22, 0.13, 0.08, 0.8);
    let line = Some(((0.25, 0.16, 0.12, 0.85), 0.45));
    let base = h - 2.0;
    // tail fan: separate feathers with pale edges
    for (k, a) in [-0.35f32, -0.1, 0.15].iter().enumerate() {
        p.save();
        p.translate(6.5, base - 8.5);
        p.rotate(PI * 0.88 + a);
        let fth: Vec<Pt> = vec![(0.0, -1.4), (6.5, -1.7), (7.8, 0.0), (6.5, 1.7), (0.0, 1.4)];
        p.blob(&fth);
        p.fill(darker(brown, 0.78 + 0.08 * k as f32));
        p.move_to(0.5, 0.0);
        p.line_to(7.0, 0.0);
        p.stroke((0.3, 0.2, 0.14, 0.5), 0.35, true);
        p.restore();
    }
    if pose == "perch" {
        let leg = rgb(0.5, 0.36, 0.28);
        for x in [11.0f32, 14.0] {
            p.move_to(x, base - 3.0);
            p.line_to(x - 0.5, base);
            // three little toes
            p.move_to(x - 0.5, base);
            p.line_to(x + 1.5, base + 0.1);
            p.move_to(x - 0.5, base);
            p.line_to(x + 0.6, base + 0.8);
            p.move_to(x - 0.5, base);
            p.line_to(x - 1.6, base + 0.3);
        }
        p.stroke(leg, 0.7, true);
    }
    // a round little ball of a bird
    let body = lumpy(13.5, base - 8.0, 8.5, 7.2, 14, 0.02, 3);
    let bb = bbox(&body);
    p.soft_shaded(&|p: &mut Painter| p.blob(&body), brown, shadow, line, bb);
    let head = lumpy(17.0, base - 12.0, 6.0, 5.6, 12, 0.02, 5);
    let hb = bbox(&head);
    p.soft_shaded(&|p: &mut Painter| p.blob(&head), brown, shadow, line, hb);
    crest(&mut p, 16.0, base - 17.0, brown);
    // pale belly, then the red breast melting into it
    let belly: Vec<Pt> = vec![
        (12.0, base - 5.0),
        (18.0, base - 5.5),
        (19.0, base - 2.6),
        (14.0, base - 1.0),
        (10.0, base - 2.5),
    ];
    p.blob(&belly);
    p.fill(rgb(0.98, 0.93, 0.85));
    let breast: Vec<Pt> = vec![
        (16.0, base - 10.0),
        (21.5, base - 10.5),
        (22.0, base - 7.0),
        (18.5, base - 3.6),
        (14.0, base - 3.2),
        (12.5, base - 6.0),
    ];
    let rb = bbox(&breast);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&breast),
        rgb(0.99, 0.52, 0.25),
        (0.7, 0.22, 0.08, 0.65),
        None,
        rb,
    );
    // fluffy lower edge of the breast
    for (x, y, a) in [
        (14.5f32, base - 3.6, 1.9f32),
        (16.6, base - 3.8, 1.6),
        (18.6, base - 4.6, 1.2),
    ] {
        p.tuft(x, y - 0.6, a, 2.0, 1.6, 0.15, rgb(0.99, 0.6, 0.32));
    }
    p.blob(&breast);
    p.clip();
    for (x, y) in [
        (18.0f32, base - 8.5),
        (19.6, base - 6.4),
        (16.6, base - 6.0),
    ] {
        p.spline(&[(x - 1.0, y), (x, y + 0.7), (x + 1.0, y)]);
    }
    p.stroke((0.8, 0.3, 0.12, 0.45), 0.4, true);
    p.unclip();
    // wing: coverts and long flight feathers
    let (wy, wr) = match pose {
        "up" => (base - 12.0, -0.9),
        "down" => (base - 9.0, 0.7),
        _ => (base - 9.5, 0.12),
    };
    p.save();
    p.translate(11.0, wy);
    p.rotate(wr);
    let wing_c = darker(brown, 0.85);
    for k in 0..3 {
        let y = 0.4 + k as f32 * 0.9;
        p.taper(
            &[(-1.5, y - 0.5), (-4.5, y + 0.3), (-7.0, y + 1.4)],
            2.0,
            0.5,
            darker(wing_c, 0.85 + k as f32 * 0.05),
        );
    }
    let wing: Vec<Pt> = vec![
        (-4.5, -1.5),
        (1.0, -3.0),
        (5.5, -1.0),
        (4.0, 2.0),
        (-3.0, 2.0),
    ];
    let wb = bbox(&wing);
    p.soft_shaded(&|p: &mut Painter| p.blob(&wing), wing_c, shadow, line, wb);
    p.blob(&wing);
    p.clip();
    p.scallops(
        &[(-2.0, -1.0), (0.5, -1.4), (3.0, -0.9)],
        1.2,
        (0.82, 0.68, 0.55, 0.7),
        0.4,
    );
    p.scallops(
        &[(-3.0, 0.8), (-0.5, 0.6), (2.0, 0.8)],
        1.1,
        (0.3, 0.2, 0.14, 0.45),
        0.4,
    );
    p.unclip();
    p.restore();
    p.eye_c(19.0, base - 13.0, 1.6, (0.5, 0.3, 0.2, 1.0));
    p.blush(17.5, base - 10.0, 1.2);
    // two-tone beak
    p.blob(&[
        (22.2, base - 13.4),
        (25.0, base - 12.6),
        (22.2, base - 12.2),
    ]);
    p.fill(rgb(0.96, 0.78, 0.25));
    p.blob(&[
        (22.2, base - 12.3),
        (24.6, base - 12.4),
        (22.2, base - 11.4),
    ]);
    p.fill(rgb(0.85, 0.6, 0.18));
    p.ink(INK_SOFT);
    p
}

pub fn icicle(length: f32, width: f32) -> Painter {
    let (w, h) = (width + 4.0, length + 4.0);
    let mut p = Painter::new(w as u32, h as u32);
    let cx = w / 2.0;
    let mut pts: Vec<Pt> = vec![(cx - width / 2.0, 0.0)];
    let steps = 5;
    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let half = width / 2.0 * (1.0 - t).powf(0.8) * (1.0 + 0.12 * (t * 9.0).sin());
        pts.push((cx - half, length * t));
    }
    pts.push((cx, length));
    for i in (1..steps).rev() {
        let t = i as f32 / steps as f32;
        let half = width / 2.0 * (1.0 - t).powf(0.8) * (1.0 + 0.1 * (t * 7.0 + 1.0).sin());
        pts.push((cx + half, length * t));
    }
    pts.push((cx + width / 2.0, 0.0));
    p.spline(&pts);
    p.close();
    p.fill_shader(linear(
        cx - width / 2.0,
        0.0,
        cx + width / 2.0,
        0.0,
        &[
            (0.0, (0.68, 0.84, 1.0, 0.8)),
            (0.4, (0.96, 0.99, 1.0, 0.92)),
            (1.0, (0.58, 0.76, 0.96, 0.82)),
        ],
    ));
    p.taper(
        &[
            (cx - width * 0.15, 1.5),
            (cx - width * 0.08, length * 0.35),
            (cx - width * 0.02, length * 0.7),
        ],
        width * 0.22,
        0.4,
        (1.0, 1.0, 1.0, 0.85),
    );
    p.circle(cx, length + 0.6, 1.4);
    p.fill((0.82, 0.93, 1.0, 0.9));
    p.circle(cx - 0.4, length + 0.2, 0.5);
    p.fill((1.0, 1.0, 1.0, 1.0));
    p
}

pub fn splat(seed: u64) -> Painter {
    let mut p = Painter::new(48, 48);
    let mut rng = Rng::new(seed + 3);
    let c = 24.0;
    let mut pts = vec![];
    for i in 0..16 {
        let a = i as f32 / 16.0 * 2.0 * PI + rng.range(-0.1, 0.1);
        let r = if i % 2 == 1 {
            rng.range(9.0, 12.0)
        } else {
            rng.range(14.0, 19.0)
        };
        pts.push((c + a.cos() * r, c + a.sin() * r));
    }
    let bb = bbox(&pts);
    p.shaded(
        &|p: &mut Painter| p.blob(&pts),
        SNOW,
        (0.6, 0.7, 0.88, 0.6),
        Some((SNOW_LINE, 0.8)),
        bb,
    );
    p.soft(c - 4.0, c - 4.0, 6.0, 4.5, (1.0, 1.0, 1.0, 0.9));
    for _ in 0..7 {
        let a = rng.range(0.0, 2.0 * PI);
        let d = rng.range(19.0, 22.5);
        let r = rng.range(1.0, 2.2);
        p.circle(c + a.cos() * d, c + a.sin() * d, r);
        p.fill((1.0, 1.0, 1.0, 0.95));
    }
    p
}

pub fn bulb(c: (f32, f32, f32), level: f32) -> Painter {
    let s = 16.0;
    let mut p = Painter::new(16, 16);
    p.soft(
        s / 2.0,
        s / 2.0 + 1.5,
        7.5,
        7.5,
        (c.0, c.1, c.2, 0.7 * level),
    );
    let k = 0.45 + 0.55 * level;
    let glass: Vec<Pt> = vec![
        (s / 2.0, 4.2),
        (s / 2.0 + 2.4, 6.8),
        (s / 2.0 + 2.1, 10.2),
        (s / 2.0, 12.2),
        (s / 2.0 - 2.1, 10.2),
        (s / 2.0 - 2.4, 6.8),
    ];
    p.blob(&glass);
    p.fill(rgb(
        (c.0 * k + 0.35 * level).min(1.0),
        (c.1 * k + 0.35 * level).min(1.0),
        (c.2 * k + 0.35 * level).min(1.0),
    ));
    p.soft(
        s / 2.0 - 0.8,
        7.2,
        1.0,
        1.6,
        (1.0, 1.0, 1.0, 0.5 + 0.4 * level),
    );
    p.blob(&[
        (s / 2.0 - 1.6, 2.4),
        (s / 2.0 + 1.6, 2.4),
        (s / 2.0 + 1.4, 4.9),
        (s / 2.0 - 1.4, 4.9),
    ]);
    p.fill(rgb(0.22, 0.38, 0.25));
    p
}

/// Decals pressed into snow.
pub fn mark(kind: crate::sim::core::MarkKind, size: f32) -> Painter {
    use crate::sim::core::MarkKind;
    let shadow = (0.5, 0.62, 0.82, 0.55);
    match kind {
        MarkKind::Angel => {
            let (w, h) = (size * 1.6, size * 1.4);
            let mut p = Painter::new(w as u32, h as u32);
            let (cx, cy) = (w / 2.0, h * 0.3);
            for sgn in [-1.0f32, 1.0] {
                p.blob(&[
                    (cx + sgn * size * 0.1, cy + size * 0.25),
                    (cx + sgn * size * 0.45, cy - size * 0.2),
                    (cx + sgn * size * 0.75, cy + size * 0.05),
                    (cx + sgn * size * 0.6, cy + size * 0.45),
                    (cx + sgn * size * 0.2, cy + size * 0.5),
                ]);
                p.fill(shadow);
            }
            p.blob(&[
                (cx - size * 0.16, cy + size * 0.3),
                (cx + size * 0.16, cy + size * 0.3),
                (cx + size * 0.5, cy + size),
                (cx, cy + size * 1.08),
                (cx - size * 0.5, cy + size),
            ]);
            p.fill(shadow);
            p.circle(cx, cy, size * 0.2);
            p.fill(shadow);
            p.soft(
                cx - size * 0.05,
                cy - size * 0.05,
                size * 0.1,
                size * 0.08,
                (1.0, 1.0, 1.0, 0.5),
            );
            p
        }
        MarkKind::Paw => {
            let mut p = Painter::new(14, 9);
            for (x, y) in [(4.0f32, 6.0f32), (10.0, 6.0)] {
                p.ellipse(x, y, 1.8, 2.3);
                p.fill(shadow);
                for dx in [-1.4f32, 0.0, 1.4] {
                    p.circle(x + dx, y - 3.2, 0.7);
                    p.fill(shadow);
                }
            }
            p
        }
        MarkKind::Penguin => {
            let mut p = Painter::new(14, 8);
            for a in [-0.6f32, 0.0, 0.6] {
                p.taper(
                    &[(7.0, 6.5), (7.0 + a.sin() * 5.0, 6.5 - a.cos() * 5.0)],
                    1.6,
                    0.8,
                    shadow,
                );
            }
            p
        }
    }
}

/// A little ♪ (drawn, so no font needs the glyph).
pub fn note() -> Painter {
    let mut p = Painter::new(16, 20);
    let ink = (1.0, 0.82, 0.88, 1.0);
    p.save();
    p.translate(5.0, 15.5);
    p.rotate(-0.35);
    p.ellipse(0.0, 0.0, 3.6, 2.6);
    p.restore();
    p.fill(ink);
    p.taper(&[(8.2, 15.0), (8.4, 9.0), (8.6, 3.0)], 1.6, 1.6, ink);
    p.taper(&[(8.6, 3.2), (12.0, 5.0), (13.6, 9.5)], 2.4, 0.8, ink);
    p
}
