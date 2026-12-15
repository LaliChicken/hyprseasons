//! Summer night: fireflies, grass, moonflowers and glowing mushrooms, a mason
//! jar, shooting stars, and the night folk (owl, fox cub, bats, raccoon, luna
//! moths and crickets). Everything faces right; `facing < 0` mirrors it.

use super::CRITTER_SCALE;
use super::painter::INK_SOFT;
use super::painter::{Painter, Pt, Rgba, bbox, darker, lighter, linear, lumpy};
use std::f32::consts::{PI, TAU};

/// Night critters are drawn this much bigger than their designs.
pub const S_NIGHT: f32 = CRITTER_SCALE;
pub const OWL_W: f32 = 38.0;
pub const OWL_H: f32 = 44.0;
pub const FOX_W: f32 = 54.0;
pub const FOX_H: f32 = 40.0;
pub const COON_W: f32 = 54.0;
pub const COON_H: f32 = 42.0;
pub const BAT_FLY_W: f32 = 44.0;
pub const BAT_FLY_H: f32 = 26.0;
pub const BAT_HANG_W: f32 = 22.0;
pub const BAT_HANG_H: f32 = 30.0;
pub const CRICKET_W: f32 = 25.0;
pub const CRICKET_H: f32 = 20.0;
pub const JAR_W: f32 = 26.0;
pub const JAR_H: f32 = 32.0;
pub const TUFT_W: f32 = 18.0;
pub const TUFT_H: f32 = 22.0;
pub const TUFTS: usize = 5;
pub const BLOOM_W: f32 = 26.0;
pub const BLOOM_H: f32 = 40.0;
pub const MUSH_W: f32 = 40.0;
pub const MUSH_H: f32 = 30.0;
pub const MUSH_COLORS: [(f32, f32, f32); 3] =
    [(0.45, 0.95, 0.9), (0.8, 0.66, 1.0), (1.0, 0.7, 0.85)];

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

fn solid(c: (f32, f32, f32)) -> Rgba {
    (c.0, c.1, c.2, 1.0)
}

// ───────────────────────────── lights ─────────────────────────────

/// Soft round glow (fireflies, spores, lanterns). White-hot in the middle.
pub fn glow(c: (f32, f32, f32), size: u32) -> Painter {
    let mut p = Painter::new(size, size);
    let r = size as f32 / 2.0;
    p.soft(r, r, r, r, (c.0, c.1, c.2, 0.55));
    p.soft(r, r, r * 0.38, r * 0.38, (c.0, c.1, c.2, 0.9));
    p.soft(
        r,
        r,
        r * 0.16,
        r * 0.16,
        (0.5 + c.0 * 0.5, 0.5 + c.1 * 0.5, 0.5 + c.2 * 0.5, 1.0),
    );
    p
}

/// A tiny firefly body (seen when its light is low).
pub fn firefly_body() -> Painter {
    let mut p = Painter::hires(10, 8);
    for dx in [-1.6f32, 1.6] {
        p.ellipse(5.0 + dx, 2.8, 2.2, 1.4);
        p.fill((0.85, 0.9, 1.0, 0.5));
        p.move_to(5.0, 3.0);
        p.line_to(5.0 + dx * 1.8, 2.4);
        p.stroke((0.7, 0.75, 0.9, 0.5), 0.25, true);
    }
    p.ellipse(5.0, 3.6, 1.6, 1.5);
    p.fill((0.95, 0.45, 0.35, 1.0));
    p.ellipse(5.0, 4.8, 1.9, 2.2);
    p.fill((0.22, 0.18, 0.22, 1.0));
    // the glowing lantern of a tail
    p.ellipse(5.0, 6.3, 1.7, 1.4);
    p.fill_shader(linear(
        0.0,
        5.0,
        0.0,
        7.6,
        &[(0.0, (0.85, 0.95, 0.4, 1.0)), (1.0, (1.0, 1.0, 0.8, 1.0))],
    ));
    for dx in [-0.9f32, 0.9] {
        p.move_to(5.0 + dx * 0.4, 2.4);
        p.line_to(5.0 + dx * 1.6, 0.6);
    }
    p.stroke((0.22, 0.18, 0.22, 1.0), 0.3, true);
    p.soft(5.0, 6.3, 2.6, 2.0, (1.0, 1.0, 0.6, 0.5));
    p
}

/// A shooting star: bright head on the right, tail fading to the left.
pub fn shooting_star(c: (f32, f32, f32)) -> Painter {
    let (w, h) = (130.0, 14.0);
    let mut p = Painter::new(w as u32, h as u32);
    let cy = h / 2.0;
    p.move_to(0.0, cy);
    p.line_to(w - 7.0, cy - 2.2);
    p.line_to(w - 7.0, cy + 2.2);
    p.close();
    p.fill_shader(linear(
        0.0,
        0.0,
        w - 7.0,
        0.0,
        &[
            (0.0, (c.0, c.1, c.2, 0.0)),
            (0.7, (c.0, c.1, c.2, 0.35)),
            (1.0, (1.0, 1.0, 1.0, 0.9)),
        ],
    ));
    p.soft(w - 7.0, cy, 7.0, 7.0, (c.0, c.1, c.2, 0.8));
    p.soft(w - 7.0, cy, 2.6, 2.6, (1.0, 1.0, 1.0, 1.0));
    p
}

/// A little four-pointed twinkle.
pub fn twinkle(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(14, 14);
    let pts: Vec<Pt> = (0..8)
        .map(|i| {
            let a = i as f32 / 8.0 * TAU - PI / 2.0;
            let r = if i % 2 == 0 { 6.5 } else { 1.6 };
            (7.0 + a.cos() * r, 7.0 + a.sin() * r)
        })
        .collect();
    p.move_to(pts[0].0, pts[0].1);
    for q in &pts[1..] {
        p.line_to(q.0, q.1);
    }
    p.close();
    p.fill((c.0, c.1, c.2, 1.0));
    p.soft(7.0, 7.0, 3.0, 3.0, (1.0, 1.0, 1.0, 0.9));
    p
}

/// ♪
pub fn note(c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(12, 16);
    p.save();
    p.translate(4.0, 12.5);
    p.rotate(-0.35);
    p.ellipse(0.0, 0.0, 3.0, 2.2);
    p.restore();
    p.fill(solid(c));
    p.rect(6.0, 2.0, 1.3, 10.5);
    p.fill(solid(c));
    p.spline(&[(6.6, 2.2), (9.5, 4.0), (10.5, 7.5)]);
    p.stroke(solid(c), 1.4, true);
    p
}

// ───────────────────────────── meadow ─────────────────────────────

/// A tuft of grass blades; variants differ in blade count and lean.
pub fn tuft(variant: usize, c: (f32, f32, f32)) -> Painter {
    let mut p = Painter::new(TUFT_W as u32, TUFT_H as u32);
    let mut rng = crate::util::Rng::new(variant as u64 * 7 + 3);
    let n = 4 + variant % 3;
    let base = TUFT_H;
    for k in 0..n {
        let x = 3.0 + (k as f32 + rng.range(-0.3, 0.3)) * (TUFT_W - 6.0) / (n - 1) as f32;
        let lean = (x - TUFT_W / 2.0) * 0.45 + rng.range(-2.5, 2.5);
        let top = rng.range(4.0, 12.0) + if k % 2 == 0 { 0.0 } else { 3.0 };
        let shade = rng.range(0.78, 1.12);
        let col = (
            (c.0 * shade).min(1.0),
            (c.1 * shade).min(1.0),
            (c.2 * shade).min(1.0),
            1.0,
        );
        p.taper(
            &[
                (x, base + 1.0),
                (x + lean * 0.4, (base + top) / 2.0),
                (x + lean, top),
            ],
            2.6,
            0.6,
            col,
        );
    }
    // a soft highlight down one blade catches the moonlight
    p.soft(TUFT_W * 0.45, base - 8.0, 1.2, 5.0, (0.75, 0.9, 1.0, 0.18));
    p
}

/// Moonflower: 0 bud, 1 opening, 2 open (glowing).
pub fn moonflower(stage: usize) -> Painter {
    let (w, h) = (BLOOM_W, BLOOM_H);
    let mut p = Painter::new(w as u32, h as u32);
    let stem_c = (0.24, 0.45, 0.4, 1.0);
    let cx = w / 2.0;
    let top = 14.0;
    p.taper(
        &[(cx, h), (cx - 1.0, h - 12.0), (cx + 0.5, top + 4.0)],
        2.2,
        1.4,
        stem_c,
    );
    for (dir, y) in [(-1.0f32, h - 10.0), (1.0, h - 16.0)] {
        let leaf: Vec<Pt> = vec![
            (cx, y),
            (cx + dir * 5.0, y - 4.0),
            (cx + dir * 9.0, y - 3.0),
            (cx + dir * 5.0, y + 1.0),
        ];
        shape(
            &mut p,
            &leaf,
            (0.3, 0.55, 0.46, 1.0),
            (0.1, 0.25, 0.25, 0.8),
            None,
        );
    }
    let white = (0.96, 0.96, 1.0, 1.0);
    let shadow = (0.62, 0.6, 0.85, 0.8);
    match stage {
        0 => {
            let bud: Vec<Pt> = vec![
                (cx, top - 6.0),
                (cx + 3.0, top),
                (cx + 2.0, top + 5.0),
                (cx - 2.0, top + 5.0),
                (cx - 3.0, top),
            ];
            shape(&mut p, &bud, (0.85, 0.9, 0.88, 1.0), shadow, Some(0.6));
        }
        1 => {
            let cup: Vec<Pt> = vec![
                (cx - 6.0, top - 3.0),
                (cx - 2.0, top - 1.0),
                (cx, top - 4.0),
                (cx + 2.0, top - 1.0),
                (cx + 6.0, top - 3.0),
                (cx + 3.0, top + 5.0),
                (cx - 3.0, top + 5.0),
            ];
            p.soft(cx, top - 1.0, 9.0, 7.0, (0.85, 0.9, 1.0, 0.35));
            shape(&mut p, &cup, white, shadow, Some(0.6));
        }
        _ => {
            p.soft(cx, top - 1.0, 13.0, 11.0, (0.85, 0.92, 1.0, 0.5));
            let petals: Vec<Pt> = (0..10)
                .map(|i| {
                    let a = i as f32 / 10.0 * TAU;
                    let r = if i % 2 == 0 { 9.0 } else { 7.2 };
                    (cx + a.cos() * r, top - 1.0 + a.sin() * r * 0.8)
                })
                .collect();
            shape(&mut p, &petals, white, shadow, Some(0.6));
            // star-shaped folds
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                p.spline(&[
                    (cx + a.cos() * 2.0, top - 1.0 + a.sin() * 1.6),
                    (cx + a.cos() * 8.0, top - 1.0 + a.sin() * 6.4),
                ]);
            }
            p.stroke((0.75, 0.75, 0.95, 0.6), 0.6, true);
            p.soft(cx, top - 1.0, 3.2, 2.8, (1.0, 0.97, 0.7, 1.0));
        }
    }
    p
}

/// A cluster of glowing mushrooms.
pub fn mushrooms(variant: usize) -> Painter {
    let mut p = Painter::new(MUSH_W as u32, MUSH_H as u32);
    // the cluster is 28x22; the margin leaves room for its glow
    p.translate(6.0, MUSH_H - 22.0);
    let h = 22.0;
    let c = MUSH_COLORS[variant % MUSH_COLORS.len()];
    let caps: &[(f32, f32, f32)] = match variant % 3 {
        0 => &[(9.0, 9.0, 6.5), (19.0, 12.0, 4.5)],
        1 => &[(14.0, 8.0, 7.0), (6.0, 13.0, 3.8), (22.0, 14.0, 3.2)],
        _ => &[(10.0, 10.0, 5.5), (18.5, 7.0, 6.0)],
    };
    for &(x, y, r) in caps {
        p.soft(x, y, r * 2.2, r * 1.8, (c.0, c.1, c.2, 0.3));
    }
    for &(x, y, r) in caps {
        let stem: Vec<Pt> = vec![
            (x - r * 0.3, y),
            (x + r * 0.3, y),
            (x + r * 0.38, h - 0.5),
            (x - r * 0.38, h - 0.5),
        ];
        shape(
            &mut p,
            &stem,
            (0.95, 0.92, 0.85, 1.0),
            (0.6, 0.55, 0.6, 0.7),
            None,
        );
        let cap: Vec<Pt> = vec![
            (x - r, y + 0.5),
            (x - r * 0.75, y - r * 0.55),
            (x, y - r * 0.85),
            (x + r * 0.75, y - r * 0.55),
            (x + r, y + 0.5),
            (x, y + r * 0.25),
        ];
        shape(
            &mut p,
            &cap,
            solid(c),
            (c.0 * 0.45, c.1 * 0.45, c.2 * 0.6, 0.8),
            Some(0.6),
        );
        for (dx, dy) in [(-0.4f32, -0.3f32), (0.35, -0.45), (0.05, -0.1)] {
            p.circle(x + dx * r, y + dy * r, r * 0.13);
            p.fill((1.0, 1.0, 1.0, 0.8));
        }
    }
    p
}

/// A mason jar: glass with a gold lid (or no lid once it's opened).
pub fn jar(lid: bool) -> Painter {
    let (w, h) = (JAR_W, JAR_H);
    let mut p = Painter::new(w as u32, h as u32);
    let glass: Vec<Pt> = vec![
        (6.0, 7.0),
        (13.0, 6.2),
        (20.0, 7.0),
        (23.0, 12.0),
        (23.0, 27.0),
        (19.5, 31.0),
        (13.0, 31.6),
        (6.5, 31.0),
        (3.0, 27.0),
        (3.0, 12.0),
    ];
    p.blob(&glass);
    p.fill((0.75, 0.88, 1.0, 0.16));
    p.blob(&glass);
    p.stroke((0.85, 0.93, 1.0, 0.75), 1.1, true);
    p.spline(&[(6.5, 13.0), (6.0, 20.0), (6.8, 27.0)]);
    p.stroke((1.0, 1.0, 1.0, 0.6), 1.6, true);
    p.spline(&[(19.5, 25.0), (20.0, 28.0)]);
    p.stroke((1.0, 1.0, 1.0, 0.35), 1.0, true);
    // neck & twine
    p.rect(6.5, 6.0, 13.0, 3.0);
    p.fill((0.8, 0.9, 1.0, 0.25));
    p.spline(&[(5.5, 9.5), (13.0, 10.6), (20.5, 9.5)]);
    p.stroke((0.86, 0.72, 0.52, 0.95), 1.3, true);
    p.spline(&[(20.0, 10.0), (21.8, 13.5), (20.5, 15.0)]);
    p.stroke((0.86, 0.72, 0.52, 0.9), 1.0, true);
    if lid {
        let l: Vec<Pt> = vec![
            (5.5, 2.5),
            (13.0, 1.5),
            (20.5, 2.5),
            (21.0, 6.0),
            (13.0, 6.8),
            (5.0, 6.0),
        ];
        shape(
            &mut p,
            &l,
            (0.96, 0.76, 0.47, 1.0),
            (0.6, 0.4, 0.2, 0.8),
            Some(0.7),
        );
        p.spline(&[(6.5, 4.0), (19.5, 4.0)]);
        p.stroke((1.0, 0.92, 0.7, 0.8), 0.8, true);
    }
    p
}

// ───────────────────────────── owl ─────────────────────────────

const OWL: Rgba = (0.63, 0.52, 0.62, 1.0);
const OWL_SHADOW: Rgba = (0.32, 0.22, 0.35, 0.85);
const OWL_BELLY: Rgba = (0.98, 0.9, 0.82, 1.0);

/// pose: "perch", "blink", "hoo", "fly1", "fly2"; look -1/0/1 turns the head.
pub fn owl(pose: &str, look: i32) -> Painter {
    let (w, h) = (OWL_W, OWL_H);
    let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    let cx = w / 2.0;
    let base = h - 1.5;
    let fly = pose.starts_with("fly");
    // wings
    if fly {
        let up = pose == "fly1";
        for dir in [-1.0f32, 1.0] {
            let tip_y = if up { 8.0 } else { base - 8.0 };
            let wing: Vec<Pt> = vec![
                (cx + dir * 6.0, base - 22.0),
                (cx + dir * 14.0, (tip_y + base - 22.0) / 2.0 - 2.0),
                (cx + dir * 18.5, tip_y),
                (cx + dir * 13.0, tip_y + 4.0),
                (cx + dir * 7.0, base - 14.0),
            ];
            soft_shape(&mut p, &wing, darker(OWL, 0.9), OWL_SHADOW, Some(0.7));
        }
    }
    // body
    let body: Vec<Pt> = vec![
        (cx - 11.0, base - 20.0),
        (cx, base - 26.0),
        (cx + 11.0, base - 20.0),
        (cx + 12.0, base - 7.0),
        (cx + 6.0, base - 0.5),
        (cx - 6.0, base - 0.5),
        (cx - 12.0, base - 7.0),
    ];
    soft_shape(&mut p, &body, OWL, OWL_SHADOW, Some(0.8));
    let belly: Vec<Pt> = vec![
        (cx - 6.5, base - 17.0),
        (cx, base - 19.5),
        (cx + 6.5, base - 17.0),
        (cx + 7.5, base - 6.0),
        (cx, base - 1.8),
        (cx - 7.5, base - 6.0),
    ];
    soft_shape(&mut p, &belly, OWL_BELLY, (0.8, 0.65, 0.6, 0.6), None);
    // rows of soft breast feathers
    p.blob(&belly);
    p.clip();
    for row in 0..5 {
        let y = base - 16.0 + row as f32 * 3.0;
        let off = (row % 2) as f32 * 1.4;
        let pts: Vec<Pt> = (0..5)
            .map(|i| (cx - 5.6 + off + i as f32 * 2.8, y))
            .collect();
        p.scallops(&pts, 1.2, (0.72, 0.56, 0.6, 0.75), 0.5);
    }
    p.unclip();
    // folded wings
    if !fly {
        let ruffle = pose == "hoo";
        for dir in [-1.0f32, 1.0] {
            let out = if ruffle { 3.0 } else { 0.0 };
            let wing: Vec<Pt> = vec![
                (cx + dir * 9.0, base - 20.0),
                (cx + dir * (13.0 + out), base - 12.0),
                (cx + dir * (11.0 + out * 0.5), base - 3.0),
                (cx + dir * 7.5, base - 6.0),
            ];
            soft_shape(&mut p, &wing, darker(OWL, 0.88), OWL_SHADOW, Some(0.7));
            p.blob(&wing);
            p.clip();
            // covert spots and long flight feathers
            for k in 0..3 {
                let y = base - 17.0 + k as f32 * 3.4;
                p.circle(cx + dir * (10.5 + out * 0.6), y, 0.7);
                p.fill((0.95, 0.88, 0.85, 0.7));
            }
            for k in 0..3 {
                let x = cx + dir * (8.5 + k as f32 * 1.4 + out * 0.5);
                p.move_to(x, base - 11.0 + k as f32);
                p.line_to(x + dir * 0.6, base - 3.5);
            }
            p.stroke((0.3, 0.2, 0.32, 0.45), 0.4, true);
            p.unclip();
        }
    }
    // feet with little dark talons
    for dx in [-3.5f32, 3.5] {
        for k in [-1.0f32, 0.0, 1.0] {
            p.ellipse(cx + dx + k * 1.25, base - 0.5, 0.85, 1.1);
            p.fill((0.95, 0.68, 0.35, 1.0));
            p.circle(cx + dx + k * 1.25, base + 0.4, 0.4);
            p.fill((0.25, 0.18, 0.2, 1.0));
        }
    }
    // head (turned toward `look`)
    let lk = look as f32;
    let (hx, hy) = (cx + lk * 1.2, base - 28.0);
    for dir in [-1.0f32, 1.0] {
        let tuft: Vec<Pt> = vec![
            (hx + dir * 6.0, hy - 6.0),
            (hx + dir * 10.5, hy - 13.0),
            (hx + dir * 10.0, hy - 5.0),
        ];
        soft_shape(&mut p, &tuft, OWL, OWL_SHADOW, Some(0.6));
        let a = if dir > 0.0 { -1.2 } else { -1.94 };
        p.tuft(hx + dir * 9.6, hy - 9.0, a, 4.6, 2.2, 0.15 * dir, OWL);
        p.tuft(
            hx + dir * 8.2,
            hy - 8.0,
            a - 0.2 * dir,
            3.6,
            1.8,
            0.1 * dir,
            darker(OWL, 0.92),
        );
    }
    let head = lumpy(hx, hy, 12.0, 9.5, 16, 0.025, 9);
    soft_shape(&mut p, &head, OWL, OWL_SHADOW, Some(0.8));
    // face disc
    let fx = hx + lk * 2.2;
    for dir in [-1.0f32, 1.0] {
        p.ellipse(fx + dir * 4.8, hy + 0.2, 5.2, 5.0);
        p.fill((0.97, 0.9, 0.86, 1.0));
        // fine feathers radiating round the eye
        for k in 0..9 {
            let a = k as f32 / 9.0 * TAU;
            let (ux, uy) = (a.cos(), a.sin());
            p.move_to(fx + dir * 4.8 + ux * 4.0, hy + 0.2 + uy * 3.9);
            p.line_to(fx + dir * 4.8 + ux * 5.0, hy + 0.2 + uy * 4.9);
        }
        p.stroke((0.75, 0.62, 0.66, 0.55), 0.35, true);
    }
    for dir in [-1.0f32, 1.0] {
        let ex = fx + dir * 4.6;
        if pose == "blink" {
            p.eye_closed(ex, hy + 0.5, 2.6, (0.3, 0.2, 0.25, 1.0));
        } else {
            p.circle(ex, hy, 3.9);
            p.fill_shader(linear(
                0.0,
                hy - 3.9,
                0.0,
                hy + 3.9,
                &[(0.0, (1.0, 0.86, 0.4, 1.0)), (1.0, (0.95, 0.62, 0.2, 1.0))],
            ));
            p.eye_c(ex + lk * 0.6, hy, 2.7, (0.5, 0.3, 0.2, 1.0));
        }
    }
    p.blush(fx - 8.5, hy + 4.0, 1.8);
    p.blush(fx + 8.5, hy + 4.0, 1.8);
    // beak
    if pose == "hoo" {
        p.ellipse(fx, hy + 5.0, 1.6, 2.0);
        p.fill((0.45, 0.2, 0.2, 1.0));
    }
    p.blob(&[(fx - 1.6, hy + 2.2), (fx + 1.6, hy + 2.2), (fx, hy + 5.2)]);
    p.fill((0.96, 0.66, 0.3, 1.0));
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── fox cub ─────────────────────────────

const FOX: Rgba = (0.96, 0.58, 0.3, 1.0);
const FOX_SHADOW: Rgba = (0.66, 0.28, 0.12, 0.85);
const FOX_WHITE: Rgba = (1.0, 0.96, 0.9, 1.0);
const FOX_SOCK: Rgba = (0.32, 0.22, 0.24, 1.0);

fn fox_tail(p: &mut Painter, pts: [Pt; 3], fat: f32) {
    // a big fluffy brush: fat in the middle, white tip
    let (a, b, c) = (pts[0], pts[1], pts[2]);
    let n = (c.0 - b.0, c.1 - b.1);
    let len = (n.0 * n.0 + n.1 * n.1).sqrt().max(1e-3);
    let (nx, ny) = (-n.1 / len, n.0 / len);
    let (ux, uy) = (n.0 / len, n.1 / len);
    let brush: Vec<Pt> = vec![
        a,
        (b.0 + nx * fat * 0.5, b.1 + ny * fat * 0.5),
        (
            c.0 + nx * fat * 0.55 - ux * fat * 0.2,
            c.1 + ny * fat * 0.55 - uy * fat * 0.2,
        ),
        (
            c.0 + nx * fat * 0.25 + ux * fat * 0.3,
            c.1 + ny * fat * 0.25 + uy * fat * 0.3,
        ),
        (c.0 + ux * fat * 0.45, c.1 + uy * fat * 0.45),
        (
            c.0 - nx * fat * 0.25 + ux * fat * 0.3,
            c.1 - ny * fat * 0.25 + uy * fat * 0.3,
        ),
        (
            c.0 - nx * fat * 0.55 - ux * fat * 0.2,
            c.1 - ny * fat * 0.55 - uy * fat * 0.2,
        ),
        (b.0 - nx * fat * 0.5, b.1 - ny * fat * 0.5),
    ];
    // fluff along both edges of the brush
    for (side, k) in [(1.0f32, 0.55f32), (-1.0, 0.55)] {
        for t in [0.35f32, 0.6, 0.85] {
            let (x, y) = (b.0 + (c.0 - b.0) * t, b.1 + (c.1 - b.1) * t);
            let ang = (ny * side).atan2(nx * side) + 0.4 * side;
            p.tuft(
                x + nx * side * fat * k * 0.85,
                y + ny * side * fat * k * 0.85,
                ang,
                fat * 0.3,
                fat * 0.3,
                0.3 * side,
                FOX,
            );
        }
    }
    soft_shape(p, &brush, FOX, FOX_SHADOW, Some(0.7));
    p.blob(&brush);
    p.clip();
    p.fur_patch(
        (b.0 + c.0) * 0.5,
        (b.1 + c.1) * 0.5,
        fat * 0.6,
        fat * 0.6,
        (c.1 - b.1).atan2(c.0 - b.0),
        14,
        fat * 0.3,
        (0.7, 0.3, 0.1, 0.4),
        9,
    );
    p.unclip();
    p.blob(&[
        (
            c.0 + nx * fat * 0.42 - ux * fat * 0.05,
            c.1 + ny * fat * 0.42 - uy * fat * 0.05,
        ),
        (
            c.0 + nx * fat * 0.22 + ux * fat * 0.3,
            c.1 + ny * fat * 0.22 + uy * fat * 0.3,
        ),
        (c.0 + ux * fat * 0.44, c.1 + uy * fat * 0.44),
        (
            c.0 - nx * fat * 0.22 + ux * fat * 0.3,
            c.1 - ny * fat * 0.22 + uy * fat * 0.3,
        ),
        (
            c.0 - nx * fat * 0.42 - ux * fat * 0.05,
            c.1 - ny * fat * 0.42 - uy * fat * 0.05,
        ),
        (c.0 - ux * fat * 0.12, c.1 - uy * fat * 0.12 + 0.6),
    ]);
    p.fill(FOX_WHITE);
}

/// A big round chibi fox face; (hx, hy) is the middle of the head.
fn fox_head(p: &mut Painter, hx: f32, hy: f32, eyes: &str) {
    for (dx, lean) in [(-6.5f32, -1.5f32), (5.5, 1.5)] {
        p.ear(
            (hx + dx - 4.5, hy - 5.0),
            (hx + dx + lean, hy - 15.8),
            (hx + dx + 4.5, hy - 5.5),
            FOX,
            (0.5, 0.28, 0.3, 1.0),
        );
        // dark ear tips
        p.tuft(
            hx + dx + lean * 0.9,
            hy - 13.2,
            -1.57 + lean * 0.08,
            2.6,
            2.6,
            0.0,
            FOX_SOCK,
        );
    }
    let head = lumpy(hx, hy, 11.0, 9.5, 16, 0.02, 21);
    soft_shape(p, &head, FOX, FOX_SHADOW, Some(0.8));
    // white cheek fluff along the bottom of the face, with two little points
    let cheeks: Vec<Pt> = vec![
        (hx - 10.5, hy + 1.5),
        (hx - 13.0, hy + 5.0),
        (hx - 6.0, hy + 8.8),
        (hx, hy + 9.4),
        (hx + 6.0, hy + 8.8),
        (hx + 13.0, hy + 5.0),
        (hx + 10.5, hy + 1.5),
        (hx, hy + 3.0),
    ];
    for sgn in [-1.0f32, 1.0] {
        p.tuft(
            hx + sgn * 12.0,
            hy + 4.6,
            if sgn > 0.0 { 0.5 } else { PI - 0.5 },
            2.6,
            2.4,
            0.3 * sgn,
            FOX_WHITE,
        );
    }
    soft_shape(p, &cheeks, FOX_WHITE, (0.85, 0.72, 0.62, 0.5), None);
    // tiny nose, whiskers and a ":3" mouth
    p.nose(hx + 1.0, hy + 3.3, 1.4, (0.15, 0.08, 0.1, 1.0));
    for sgn in [-1.0f32, 1.0] {
        p.whiskers(
            hx + 1.0 + sgn * 3.0,
            hy + 4.2,
            5.0,
            sgn,
            (0.55, 0.35, 0.3, 0.45),
        );
    }
    match eyes {
        "yip" => p.open_mouth(hx + 1.0, hy + 5.0, 2.0),
        _ => p.cat_mouth(hx + 1.0, hy + 4.3, 1.4, (0.3, 0.16, 0.14, 1.0)),
    }
    for dx in [-4.5f32, 6.0] {
        match eyes {
            "closed" | "yip" => p.eye_closed(hx + dx, hy - 1.0, 2.0, (0.25, 0.15, 0.12, 1.0)),
            "sleep" => {
                p.spline(&[
                    (hx + dx - 2.0, hy - 1.0),
                    (hx + dx, hy + 0.2),
                    (hx + dx + 2.0, hy - 1.0),
                ]);
                p.stroke((0.25, 0.15, 0.12, 1.0), 0.9, true);
            }
            _ => p.eye_c(hx + dx, hy - 1.2, 2.2, (0.65, 0.38, 0.15, 1.0)),
        }
    }
    p.blush(hx - 8.0, hy + 3.2, 2.0);
    p.blush(hx + 9.5, hy + 3.2, 2.0);
}

/// pose: "walk1", "walk2", "sit", "wag1", "wag2", "pounce", "nap", "yip".
pub fn fox(pose: &str, facing: f32) -> Painter {
    let (w, h) = (FOX_W, FOX_H);
    let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    if pose == "nap" {
        let body = lumpy(24.0, base - 7.5, 15.0, 8.0, 16, 0.03, 31);
        soft_shape(&mut p, &body, FOX, FOX_SHADOW, Some(0.8));
        fox_head(&mut p, 37.0, base - 10.0, "sleep");
        // tail curled round in front, over the chin
        fox_tail(
            &mut p,
            [(10.0, base - 3.0), (26.0, base - 0.5), (42.0, base - 3.0)],
            9.0,
        );
        p.ink(INK_SOFT);
        return p;
    }
    let sit = matches!(pose, "sit" | "wag1" | "wag2" | "yip");
    let pounce = pose == "pounce";
    let tail = match pose {
        "wag1" => [(16.0, base - 6.0), (8.0, base - 13.0), (7.0, base - 24.0)],
        "wag2" => [(16.0, base - 6.0), (6.0, base - 10.0), (2.5, base - 20.0)],
        "pounce" => [(13.0, base - 13.0), (7.0, base - 19.0), (5.0, base - 27.0)],
        _ if sit => [(16.0, base - 3.0), (8.0, base - 5.0), (5.0, base - 14.0)],
        _ => [(13.0, base - 10.0), (6.5, base - 13.0), (4.0, base - 21.0)],
    };
    fox_tail(&mut p, tail, 10.0);
    // stubby legs
    let step = if pose == "walk2" { 1.6 } else { -1.6 };
    let legs: Vec<(f32, f32)> = if sit {
        vec![(23.5, base), (30.0, base)]
    } else if pounce {
        vec![
            (15.0, base),
            (20.0, base - 1.0),
            (29.0, base - 3.0),
            (34.0, base - 4.5),
        ]
    } else {
        vec![
            (16.0 + step, base),
            (21.0 - step, base),
            (28.0 - step, base),
            (33.0 + step, base),
        ]
    };
    for (x, y) in &legs {
        p.leg(
            (*x, y - 8.0),
            (*x, y - 1.0),
            4.4,
            darker(FOX, 0.94),
            FOX_SOCK,
            (0.55, 0.45, 0.48, 0.8),
            1.0,
        );
        p.taper(&[(*x, y - 4.2), (*x, y - 1.6)], 4.2, 4.0, FOX_SOCK);
    }
    // a round little bean of a body
    let (bx, by, brx, bry) = if sit {
        (25.0, base - 8.0, 8.5, 8.5)
    } else if pounce {
        (24.0, base - 10.5, 12.0, 6.5)
    } else {
        (24.0, base - 10.0, 12.0, 6.5)
    };
    let body = lumpy(bx, by, brx, bry, 14, 0.015, 33);
    soft_shape(&mut p, &body, FOX, FOX_SHADOW, Some(0.8));
    p.blob(&body);
    p.clip();
    p.fur_patch(
        bx - 2.0,
        by - 1.0,
        brx * 0.7,
        bry * 0.6,
        0.25,
        12,
        2.4,
        (0.7, 0.3, 0.1, 0.35),
        3,
    );
    p.unclip();
    p.ellipse(bx + brx * 0.45, by + bry * 0.15, brx * 0.42, bry * 0.62);
    p.fill(FOX_WHITE);
    p.tuft_row(
        &[
            (bx + brx * 0.25, by - bry * 0.3),
            (bx + brx * 0.45, by - bry * 0.42),
            (bx + brx * 0.65, by - bry * 0.3),
        ],
        -1.5,
        2.8,
        2.4,
        FOX_WHITE,
    );
    let (hx, hy) = if sit {
        (28.0, base - 24.0)
    } else if pounce {
        (37.5, base - 18.0)
    } else {
        (36.0, base - 19.0)
    };
    let eyes = match pose {
        "wag1" | "wag2" => "closed",
        "yip" => "yip",
        _ => "open",
    };
    fox_head(&mut p, hx, hy, eyes);
    p.ink(INK_SOFT);
    p
}

// ───────────────────────────── bats ─────────────────────────────

const BAT: Rgba = (0.47, 0.4, 0.56, 1.0);
const BAT_SHADOW: Rgba = (0.2, 0.15, 0.28, 0.85);
const BAT_WING: Rgba = (0.34, 0.28, 0.44, 1.0);

fn bat_face(p: &mut Painter, cx: f32, cy: f32, wrapped: bool) {
    for dir in [-1.0f32, 1.0] {
        p.ear(
            (cx + dir * 2.0, cy - 3.5),
            (cx + dir * 5.5, cy - 10.3),
            (cx + dir * 6.5, cy - 2.5),
            BAT,
            (1.0, 0.66, 0.78, 1.0),
        );
    }
    // fuzzy head
    for k in 0..7 {
        let a = PI * (0.75 + k as f32 * 0.25);
        p.tuft(
            cx + a.cos() * 6.0,
            cy + a.sin() * 5.1,
            a,
            1.2,
            2.0,
            0.3,
            BAT,
        );
    }
    let head = lumpy(cx, cy, 6.5, 5.6, 12, 0.03, 41);
    soft_shape(p, &head, BAT, BAT_SHADOW, Some(0.7));
    // pale muzzle and a little nose
    p.ellipse(cx, cy + 2.0, 3.0, 1.9);
    p.fill(lighter(BAT, 0.3));
    p.nose(cx, cy + 1.2, 0.7, (0.95, 0.6, 0.72, 1.0));
    if wrapped {
        for dx in [-2.3f32, 2.3] {
            p.eye_closed(cx + dx, cy, 1.2, (0.15, 0.1, 0.15, 1.0));
        }
    } else {
        for dx in [-2.3f32, 2.3] {
            p.eye_c(cx + dx, cy - 0.3, 1.4, (0.6, 0.35, 0.6, 1.0));
        }
    }
    p.blush(cx - 4.2, cy + 2.2, 1.3);
    p.blush(cx + 4.2, cy + 2.2, 1.3);
    // tiny fangs
    for dx in [-0.9f32, 0.9] {
        p.blob(&[
            (cx + dx - 0.5, cy + 2.6),
            (cx + dx + 0.5, cy + 2.6),
            (cx + dx, cy + 3.8),
        ]);
    }
    p.fill((1.0, 1.0, 1.0, 0.95));
}

fn bat_wing(p: &mut Painter, cx: f32, cy: f32, dir: f32, up: bool) {
    let tip = if up { cy - 11.0 } else { cy + 8.0 };
    let wing: Vec<Pt> = vec![
        (cx + dir * 4.0, cy - 2.0),
        (cx + dir * 12.0, (cy + tip) / 2.0 - 3.0),
        (cx + dir * 20.0, tip),
        (cx + dir * 17.0, tip + 4.0),
        (cx + dir * 13.5, tip + 2.5),
        (cx + dir * 10.0, cy + 4.5),
        (cx + dir * 4.0, cy + 3.0),
    ];
    soft_shape(p, &wing, BAT_WING, BAT_SHADOW, Some(0.6));
    // finger bones fanning from the wrist, with see-through membrane between
    let wrist = (cx + dir * 11.5, (cy + tip) / 2.0 - 2.0);
    p.blob(&wing);
    p.clip();
    for (x, y) in [(cx + dir * 13.5, tip + 2.5), (cx + dir * 10.0, cy + 4.5)] {
        p.soft(
            (wrist.0 + x) * 0.5,
            (wrist.1 + y) * 0.5 + 1.0,
            2.6,
            2.0,
            (0.75, 0.6, 0.85, 0.35),
        );
    }
    p.unclip();
    p.spline(&[(cx + dir * 4.5, cy - 1.0), wrist]);
    p.stroke((0.22, 0.16, 0.3, 0.75), 0.7, true);
    for end in [
        (cx + dir * 20.0, tip),
        (cx + dir * 13.5, tip + 2.5),
        (cx + dir * 10.0, cy + 4.5),
    ] {
        p.spline(&[
            wrist,
            ((wrist.0 + end.0) * 0.5, (wrist.1 + end.1) * 0.5 - 0.3),
            end,
        ]);
    }
    p.stroke((0.22, 0.16, 0.3, 0.6), 0.45, true);
    p.circle(wrist.0, wrist.1, 0.6);
    p.fill((0.22, 0.16, 0.3, 0.9));
}

/// pose: "fly1", "fly2" (spread), "hang" (upside down), "wrap" (cocooned, upside down).
pub fn bat(pose: &str) -> Painter {
    match pose {
        "hang" | "wrap" => {
            let (w, h) = (BAT_HANG_W, BAT_HANG_H);
            let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
            p.scale(S_NIGHT, S_NIGHT);
            let cx = w / 2.0;
            // drawn upright, then flipped vertically: feet at the top
            p.save();
            p.translate(0.0, h);
            p.scale(1.0, -1.0);
            if pose == "wrap" {
                let cocoon: Vec<Pt> = vec![
                    (cx - 7.0, 11.0),
                    (cx, 7.0),
                    (cx + 7.0, 11.0),
                    (cx + 6.5, 22.0),
                    (cx, 28.5),
                    (cx - 6.5, 22.0),
                ];
                soft_shape(&mut p, &cocoon, BAT_WING, BAT_SHADOW, Some(0.7));
                p.spline(&[(cx - 5.0, 15.0), (cx, 19.0), (cx + 5.0, 15.0)]);
                p.stroke((0.25, 0.18, 0.32, 0.6), 0.7, true);
            } else {
                for dir in [-1.0f32, 1.0] {
                    let wing: Vec<Pt> = vec![
                        (cx + dir * 3.0, 12.0),
                        (cx + dir * 8.5, 14.0),
                        (cx + dir * 7.5, 25.0),
                        (cx + dir * 3.0, 27.0),
                    ];
                    soft_shape(&mut p, &wing, BAT_WING, BAT_SHADOW, Some(0.6));
                }
                let body = lumpy(cx, 19.0, 5.0, 7.0, 12, 0.03, 43);
                soft_shape(&mut p, &body, BAT, BAT_SHADOW, Some(0.7));
            }
            p.restore();
            // face drawn the right way up would look odd; keep it upside down like a real bat
            p.save();
            p.translate(0.0, h);
            p.scale(1.0, -1.0);
            bat_face(&mut p, cx, 10.0, pose == "wrap");
            p.restore();
            // toes gripping the edge
            for dx in [-2.0f32, 2.0] {
                p.taper(
                    &[(cx + dx, 0.5), (cx + dx * 0.8, 3.5)],
                    1.2,
                    1.0,
                    (0.3, 0.24, 0.35, 1.0),
                );
            }
            p.ink(INK_SOFT);
            p
        }
        _ => {
            let (w, h) = (BAT_FLY_W, BAT_FLY_H);
            let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
            p.scale(S_NIGHT, S_NIGHT);
            let (cx, cy) = (w / 2.0, 14.0);
            let up = pose == "fly1";
            bat_wing(&mut p, cx, cy, -1.0, up);
            bat_wing(&mut p, cx, cy, 1.0, up);
            let body = lumpy(cx, cy + 3.0, 4.5, 5.5, 12, 0.03, 47);
            for k in 0..6 {
                let a = PI * (0.1 + k as f32 * 0.16);
                p.tuft(
                    cx + a.cos() * 4.2,
                    cy + 3.0 + a.sin() * 5.2,
                    a,
                    1.2,
                    1.8,
                    0.3,
                    BAT,
                );
            }
            soft_shape(&mut p, &body, BAT, BAT_SHADOW, Some(0.7));
            p.blob(&body);
            p.clip();
            p.fur_patch(
                cx,
                cy + 4.0,
                3.0,
                3.6,
                1.57,
                10,
                1.4,
                (0.65, 0.58, 0.75, 0.5),
                7,
            );
            p.unclip();
            bat_face(&mut p, cx, cy - 1.0, false);
            p.ink(INK_SOFT);
            p
        }
    }
}

// ───────────────────────────── raccoon ─────────────────────────────

const COON: Rgba = (0.62, 0.62, 0.7, 1.0);
const COON_SHADOW: Rgba = (0.3, 0.3, 0.4, 0.85);
const COON_DARK: Rgba = (0.22, 0.21, 0.28, 1.0);
const COON_LIGHT: Rgba = (0.96, 0.95, 0.98, 1.0);

fn coon_head(p: &mut Painter, hx: f32, hy: f32, eyes: &str) {
    for dx in [-7.0f32, 6.0] {
        let ear = lumpy(hx + dx, hy - 8.0, 4.0, 4.2, 8, 0.05, 51);
        soft_shape(p, &ear, COON, COON_SHADOW, Some(0.6));
        p.circle(hx + dx, hy - 7.6, 2.0);
        p.fill_shader(linear(
            0.0,
            hy - 9.6,
            0.0,
            hy - 5.6,
            &[
                (0.0, (0.82, 0.62, 0.72, 1.0)),
                (1.0, (0.98, 0.85, 0.9, 1.0)),
            ],
        ));
        p.blob(&ear);
        p.clip();
        p.blob(&ear);
        p.stroke(COON_LIGHT, 1.4, true);
        p.unclip();
    }
    // cheek ruffs
    for sgn in [-1.0f32, 1.0] {
        p.tuft(
            hx + sgn * 11.0,
            hy + 3.0,
            if sgn > 0.0 { 0.35 } else { PI - 0.35 },
            3.0,
            3.0,
            0.3 * sgn,
            COON_LIGHT,
        );
        p.tuft(
            hx + sgn * 10.0,
            hy + 5.6,
            if sgn > 0.0 { 0.8 } else { PI - 0.8 },
            2.6,
            2.6,
            0.3 * sgn,
            COON,
        );
    }
    let head = lumpy(hx, hy, 11.5, 9.5, 16, 0.02, 53);
    soft_shape(p, &head, COON, COON_SHADOW, Some(0.8));
    // white brows & cheeks
    let cheeks: Vec<Pt> = vec![
        (hx - 10.5, hy + 0.5),
        (hx - 5.5, hy - 5.5),
        (hx + 0.5, hy - 3.0),
        (hx + 6.5, hy - 5.5),
        (hx + 11.0, hy + 0.5),
        (hx + 10.0, hy + 6.0),
        (hx, hy + 9.0),
        (hx - 10.0, hy + 6.0),
    ];
    soft_shape(p, &cheeks, COON_LIGHT, (0.75, 0.75, 0.82, 0.5), None);
    // the bandit mask
    let mask: Vec<Pt> = vec![
        (hx - 10.5, hy - 0.5),
        (hx - 5.0, hy - 3.6),
        (hx, hy - 1.4),
        (hx + 5.0, hy - 3.6),
        (hx + 10.5, hy - 0.5),
        (hx + 8.0, hy + 3.6),
        (hx + 3.0, hy + 3.0),
        (hx, hy + 1.2),
        (hx - 3.0, hy + 3.0),
        (hx - 8.0, hy + 3.6),
    ];
    p.blob(&mask);
    p.fill(COON_DARK);
    // soften the mask's edge with a fuzzy fringe
    p.blob(&mask);
    p.stroke((COON_DARK.0, COON_DARK.1, COON_DARK.2, 0.35), 1.2, true);
    // white brow stripe between the eyes
    p.taper(&[(hx, hy - 6.0), (hx, hy - 1.8)], 1.6, 0.8, COON_LIGHT);
    for dx in [-4.6f32, 4.6] {
        match eyes {
            "wide" => {
                p.circle(hx + dx, hy, 2.8);
                p.fill((1.0, 1.0, 1.0, 1.0));
                p.circle(hx + dx, hy, 1.3);
                p.fill((0.05, 0.05, 0.08, 1.0));
            }
            "closed" => p.eye_closed(hx + dx, hy + 0.3, 2.0, (0.95, 0.95, 1.0, 1.0)),
            _ => p.eye_c(hx + dx, hy, 2.1, (0.55, 0.42, 0.3, 1.0)),
        }
    }
    p.nose(hx, hy + 4.3, 1.5, (0.1, 0.08, 0.12, 1.0));
    for sgn in [-1.0f32, 1.0] {
        p.whiskers(hx + sgn * 3.0, hy + 5.0, 5.0, sgn, (0.4, 0.38, 0.48, 0.5));
    }
    match eyes {
        "wide" => {
            p.ellipse(hx, hy + 7.0, 1.2, 1.4);
            p.fill((0.42, 0.14, 0.2, 1.0));
        }
        "closed" => p.open_mouth(hx, hy + 5.8, 1.8),
        _ => p.cat_mouth(hx, hy + 5.2, 1.3, (0.3, 0.26, 0.34, 1.0)),
    }
    p.blush(hx - 8.0, hy + 4.6, 1.9);
    p.blush(hx + 8.0, hy + 4.6, 1.9);
}

/// A little dark raccoon hand with finger creases.
fn coon_hand(p: &mut Painter, x: f32, y: f32, r: f32) {
    p.circle(x, y, r);
    p.fill(COON_DARK);
    for k in [-0.4f32, 0.0, 0.4] {
        p.move_to(x + k * r * 1.2, y - r * 0.9);
        p.line_to(x + k * r, y - r * 0.2);
    }
    p.stroke((0.45, 0.43, 0.52, 0.8), (r * 0.15).max(0.3), true);
}

/// Where the raccoon's paw holds the lantern, relative to the sprite's
/// bottom centre (facing right).
pub const COON_GRIP: (f32, f32) = (21.0, -15.0);

/// pose: "walk1", "walk2", "peek", "freeze", "wave", "run1", "run2".
pub fn raccoon(pose: &str, facing: f32) -> Painter {
    let (w, h) = (COON_W, COON_H);
    let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let upright = matches!(pose, "freeze" | "wave" | "peek");
    // big fluffy striped tail
    let tail: [Pt; 3] = if upright {
        [(20.0, base - 4.0), (11.0, base - 6.0), (6.0, base - 16.0)]
    } else {
        [(15.0, base - 10.0), (8.0, base - 13.0), (5.0, base - 21.0)]
    };
    // fluffy edges along the tail
    for t in [0.2f32, 0.45, 0.7] {
        let (x, y) = (
            tail[0].0 + (tail[2].0 - tail[0].0) * t,
            tail[0].1 + (tail[2].1 - tail[0].1) * t,
        );
        p.tuft(x - 3.6, y, PI + 0.3, 2.0, 2.6, 0.3, COON);
        p.tuft(x + 3.0, y + 1.0, 0.5, 1.8, 2.4, 0.3, COON);
    }
    p.taper(&tail, 8.0, 7.5, COON);
    for k in 0..3 {
        let t = 0.3 + k as f32 * 0.27;
        let (x, y) = (
            tail[0].0 + (tail[2].0 - tail[0].0) * t,
            tail[0].1 + (tail[2].1 - tail[0].1) * t,
        );
        p.ellipse(x, y, 3.8, 2.4);
        p.fill(COON_DARK);
    }
    p.circle(tail[2].0, tail[2].1, 3.6);
    p.fill(COON_DARK);
    p.tuft(tail[2].0, tail[2].1 - 2.5, -1.7, 2.6, 3.0, 0.2, COON_DARK);
    // stubby legs
    let step = match pose {
        "walk2" | "run2" => 1.8,
        _ => -1.8,
    };
    let legs: Vec<f32> = if upright {
        vec![22.0, 29.0]
    } else {
        vec![16.0 + step, 21.0 - step, 28.0 - step, 33.0 + step]
    };
    for x in legs {
        p.leg(
            (x, base - 8.0),
            (x, base - 1.0),
            4.6,
            darker(COON, 0.86),
            COON_DARK,
            (0.5, 0.48, 0.58, 0.9),
            1.0,
        );
        p.taper(&[(x, base - 3.8), (x, base - 1.6)], 4.4, 4.2, COON_DARK);
    }
    let (bx, by, brx, bry) = if upright {
        (26.0, base - 8.5, 9.0, 8.5)
    } else {
        (24.5, base - 10.0, 12.5, 7.0)
    };
    let body = lumpy(bx, by, brx, bry, 14, 0.015, 55);
    soft_shape(&mut p, &body, COON, COON_SHADOW, Some(0.8));
    p.blob(&body);
    p.clip();
    p.fur_patch(
        bx - 2.0,
        by - 1.5,
        brx * 0.7,
        bry * 0.55,
        0.3,
        14,
        2.4,
        (0.42, 0.42, 0.52, 0.4),
        11,
    );
    p.unclip();
    p.ellipse(bx + brx * 0.35, by + bry * 0.2, brx * 0.45, bry * 0.6);
    p.fill(darker(COON_LIGHT, 0.95));
    let (hx, hy) = if upright {
        (29.0, base - 25.0)
    } else {
        (37.0, base - 21.0)
    };
    let (gx, gy) = (w / 2.0 + COON_GRIP.0, base + 1.5 + COON_GRIP.1);
    // little arms
    match pose {
        "freeze" => {
            // one paw up in surprise, the other still holding the lantern out
            coon_hand(&mut p, 25.0, base - 14.0, 2.6);
            p.taper(
                &[(32.0, base - 9.0), (gx - 3.0, gy + 2.0), (gx, gy)],
                4.0,
                3.4,
                COON,
            );
            coon_hand(&mut p, gx, gy, 2.5);
        }
        "wave" => {
            p.taper(
                &[
                    (30.0, base - 11.0),
                    (38.0, base - 18.0),
                    (42.0, base - 27.0),
                ],
                4.0,
                3.6,
                COON,
            );
            coon_hand(&mut p, 42.0, base - 28.0, 2.8);
        }
        "walk1" | "walk2" => {
            // reaching forward with the lantern
            p.taper(
                &[(32.0, base - 9.0), (gx - 3.0, gy + 2.0), (gx, gy)],
                4.0,
                3.4,
                COON,
            );
            coon_hand(&mut p, gx, gy, 2.5);
        }
        _ => {}
    }
    let eyes = match pose {
        "freeze" => "wide",
        "wave" => "closed",
        _ => "open",
    };
    coon_head(&mut p, hx, hy, eyes);
    p.ink(INK_SOFT);
    p
}

/// The raccoon's little lantern (drawn separately so it can sway).
pub fn coon_lantern() -> Painter {
    let mut p = Painter::hires((22.0 * S_NIGHT) as u32, (24.0 * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    p.soft(11.0, 15.0, 10.0, 9.0, (1.0, 0.8, 0.4, 0.5));
    p.spline(&[(8.0, 7.0), (11.0, 2.0), (14.0, 7.0)]);
    p.stroke((0.3, 0.26, 0.3, 1.0), 1.0, true);
    p.rect(7.5, 7.0, 7.0, 2.0);
    p.fill((0.35, 0.3, 0.35, 1.0));
    let glass: Vec<Pt> = vec![
        (8.0, 9.0),
        (14.0, 9.0),
        (15.0, 15.0),
        (14.0, 19.0),
        (8.0, 19.0),
        (7.0, 15.0),
    ];
    p.blob(&glass);
    p.fill((1.0, 0.85, 0.5, 0.95));
    p.soft(11.0, 14.5, 3.0, 3.5, (1.0, 1.0, 0.85, 1.0));
    p.rect(7.5, 19.0, 7.0, 2.0);
    p.fill((0.35, 0.3, 0.35, 1.0));
    p
}

// ───────────────────────────── moths & crickets ─────────────────────────────

/// A luna moth. wing 0 open .. 2 folded; drawn facing right.
pub fn moth(wing: usize, facing: f32) -> Painter {
    let (w, h) = (30.0, 30.0);
    let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (cx, cy) = (w / 2.0, 12.0);
    let open = [1.0f32, 0.72, 0.48][wing.min(2)];
    let mint = (0.78, 0.96, 0.84, 1.0);
    let shadow = (0.35, 0.6, 0.55, 0.8);
    for dir in [-1.0f32, 1.0] {
        // hind wing with a long trailing tail
        let hind: Vec<Pt> = vec![
            (cx + dir * 1.5, cy + 2.0),
            (cx + dir * 8.0 * open, cy + 4.0),
            (cx + dir * 9.0 * open, cy + 9.0),
            (cx + dir * 6.0 * open, cy + 16.5),
            (cx + dir * 3.5 * open, cy + 13.0),
            (cx + dir * 1.5, cy + 6.0),
        ];
        soft_shape(&mut p, &hind, mint, shadow, Some(0.6));
        // fore wing
        let fore: Vec<Pt> = vec![
            (cx + dir * 1.5, cy - 1.0),
            (cx + dir * 9.0 * open, cy - 7.0),
            (cx + dir * 13.0 * open, cy - 5.5),
            (cx + dir * 11.0 * open, cy + 2.5),
            (cx + dir * 2.0, cy + 3.0),
        ];
        soft_shape(&mut p, &fore, mint, shadow, Some(0.6));
        // veins and a pale leading edge
        p.blob(&fore);
        p.clip();
        p.spline(&[
            (cx + dir * 1.5, cy - 1.5),
            (cx + dir * 6.0 * open, cy - 5.5),
            (cx + dir * 12.5 * open, cy - 6.0),
        ]);
        p.stroke((0.98, 0.9, 0.7, 0.8), 0.9, true);
        for (x, y) in [(10.5f32, 1.5f32), (12.0, -3.0)] {
            p.spline(&[
                (cx + dir * 2.0, cy + 1.0),
                (cx + dir * x * open * 0.6, cy + y * 0.6),
                (cx + dir * x * open, cy + y),
            ]);
        }
        p.stroke((0.4, 0.68, 0.6, 0.45), 0.35, true);
        p.unclip();
        p.blob(&hind);
        p.clip();
        p.spline(&[
            (cx + dir * 2.0, cy + 4.0),
            (cx + dir * 6.0 * open, cy + 9.0),
            (cx + dir * 6.0 * open, cy + 15.5),
        ]);
        p.stroke((0.4, 0.68, 0.6, 0.45), 0.35, true);
        p.unclip();
        if open > 0.5 {
            p.circle(cx + dir * 7.5 * open, cy - 2.0, 1.6);
            p.fill((0.98, 0.84, 0.5, 1.0));
            p.circle(cx + dir * 7.5 * open, cy - 2.0, 0.7);
            p.fill((0.55, 0.35, 0.5, 1.0));
        }
    }
    // a fluffy little body and a round fuzzy face
    let body = lumpy(cx, cy + 4.0, 3.0, 5.0, 10, 0.08, 61);
    shape(
        &mut p,
        &body,
        (1.0, 1.0, 0.97, 1.0),
        (0.72, 0.72, 0.78, 0.7),
        None,
    );
    // feathery antennae: a stem with fine combs
    for dir in [-1.0f32, 1.0] {
        let stem = [
            (cx + dir * 1.2, cy - 4.0),
            (cx + dir * 3.0, cy - 7.5),
            (cx + dir * 5.5, cy - 8.5),
        ];
        p.spline(&stem);
        p.stroke((0.85, 0.72, 0.5, 1.0), 0.6, true);
        for k in 0..5 {
            let t = 0.2 + k as f32 * 0.17;
            let (x, y) = if t < 0.5 {
                let u = t / 0.5;
                (
                    stem[0].0 + (stem[1].0 - stem[0].0) * u,
                    stem[0].1 + (stem[1].1 - stem[0].1) * u,
                )
            } else {
                let u = (t - 0.5) / 0.5;
                (
                    stem[1].0 + (stem[2].0 - stem[1].0) * u,
                    stem[1].1 + (stem[2].1 - stem[1].1) * u,
                )
            };
            let l = 1.0 * (1.0 - (t - 0.55).abs());
            p.move_to(x, y);
            p.line_to(x - dir * l * 0.5, y - l);
            p.move_to(x, y);
            p.line_to(x + dir * l, y + l * 0.2);
        }
        p.stroke((0.95, 0.88, 0.7, 0.7), 0.25, true);
    }
    // fuzzy white collar
    for k in 0..7 {
        let a = PI * (0.1 + k as f32 * 0.13);
        p.tuft(
            cx + a.cos() * 3.4,
            cy + 2.0 + a.sin() * 1.2,
            a,
            1.8,
            1.8,
            0.25,
            (1.0, 1.0, 0.97, 1.0),
        );
    }
    let face = lumpy(cx, cy - 1.0, 4.4, 3.9, 12, 0.08, 63);
    shape(
        &mut p,
        &face,
        (1.0, 1.0, 0.97, 1.0),
        (0.72, 0.72, 0.78, 0.7),
        None,
    );
    p.eye_c(cx - 1.7, cy - 1.2, 1.0, (0.4, 0.55, 0.5, 1.0));
    p.eye_c(cx + 1.7, cy - 1.2, 1.0, (0.4, 0.55, 0.5, 1.0));
    p.blush(cx - 3.0, cy + 0.9, 0.9);
    p.blush(cx + 3.0, cy + 0.9, 0.9);
    p.ink(INK_SOFT);
    p
}

/// pose: "sit", "chirp" (wings raised), "hush" (ducked low).
pub fn cricket(pose: &str, facing: f32) -> Painter {
    let (w, h) = (CRICKET_W, CRICKET_H);
    let mut p = Painter::hires((w * S_NIGHT) as u32, (h * S_NIGHT) as u32);
    p.scale(S_NIGHT, S_NIGHT);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.0;
    let low = if pose == "hush" { 2.0 } else { 0.0 };
    let green = (0.5, 0.76, 0.38, 1.0);
    let shadow = (0.2, 0.36, 0.17, 0.8);
    // big springy hind leg: a fat thigh and a thin spiny shin
    p.taper(
        &[
            (9.5, base - 4.0 + low),
            (7.0, base - 8.0 + low),
            (5.0, base - 10.5 + low),
        ],
        3.4,
        2.2,
        darker(green, 0.85),
    );
    p.taper(
        &[
            (5.0, base - 10.5 + low),
            (3.6, base - 5.5),
            (2.5, base - 0.5),
        ],
        1.2,
        0.9,
        darker(green, 0.75),
    );
    for k in 0..3 {
        let y = base - 8.0 + k as f32 * 2.4;
        p.move_to(4.4 - k as f32 * 0.5, y);
        p.line_to(3.4 - k as f32 * 0.5, y + 0.6);
    }
    p.stroke(darker(green, 0.6), 0.3, true);
    let body = lumpy(10.5, base - 4.5 + low, 6.0, 4.0, 12, 0.03, 71);
    soft_shape(&mut p, &body, green, shadow, Some(0.6));
    // segmented belly and a glossy back
    p.blob(&body);
    p.clip();
    for k in 0..4 {
        let x = 6.5 + k as f32 * 2.2;
        p.move_to(x, base - 3.5 + low);
        p.line_to(x + 0.4, base - 0.5 + low);
    }
    p.stroke(darker(green, 0.7), 0.35, true);
    p.unclip();
    p.soft(9.5, base - 7.0 + low, 3.0, 0.8, (1.0, 1.0, 0.9, 0.6));
    if pose == "chirp" {
        let wing: Vec<Pt> = vec![
            (6.0, base - 7.0),
            (9.0, base - 13.0),
            (14.0, base - 10.5),
            (12.0, base - 6.0),
        ];
        soft_shape(&mut p, &wing, (0.78, 0.93, 0.62, 0.95), shadow, Some(0.5));
    }
    for k in [0.0f32, 1.0] {
        p.spline(&[
            (17.5 - k * 2.0, base - 10.0 + low),
            (19.5 + k, base - 14.0 + low * 1.5),
            (22.5 - k * 2.0, base - 16.0 + k * 1.5 + low * 2.0),
        ]);
    }
    p.stroke((0.3, 0.45, 0.24, 1.0), 0.8, true);
    // jointed little legs
    for x in [9.0f32, 13.0] {
        p.spline(&[
            (x, base - 2.5 + low),
            (x + 1.2, base - 1.6 + low * 0.5),
            (x + 0.6, base - 0.2),
        ]);
    }
    p.stroke(darker(green, 0.72), 0.8, true);
    // big round head
    let head = lumpy(17.0, base - 6.5 + low, 4.8, 4.5, 12, 0.02, 73);
    soft_shape(&mut p, &head, green, shadow, Some(0.6));
    if pose == "hush" {
        p.eye_closed(18.0, base - 7.0 + low, 1.4, (0.15, 0.22, 0.12, 1.0));
    } else {
        p.eye_c(18.2, base - 7.2 + low, 1.5, (0.35, 0.5, 0.2, 1.0));
    }
    p.blush(19.5, base - 4.0 + low, 1.1);
    if pose == "chirp" {
        p.open_mouth(20.3, base - 5.2, 0.9);
    }
    p.ink(INK_SOFT);
    p
}
