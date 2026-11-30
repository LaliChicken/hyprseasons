//! Summer night: fireflies, grass, moonflowers and glowing mushrooms, a mason
//! jar, shooting stars, and the night folk (owl, fox cub, bats, raccoon, luna
//! moths and crickets). Everything faces right; `facing < 0` mirrors it.

use super::painter::{Painter, Pt, Rgba, bbox, darker, linear, lumpy};
use std::f32::consts::{PI, TAU};

pub const OWL_W: f32 = 38.0;
pub const OWL_H: f32 = 44.0;
pub const FOX_W: f32 = 50.0;
pub const FOX_H: f32 = 34.0;
pub const COON_W: f32 = 50.0;
pub const COON_H: f32 = 36.0;
pub const BAT_FLY_W: f32 = 44.0;
pub const BAT_FLY_H: f32 = 26.0;
pub const BAT_HANG_W: f32 = 22.0;
pub const BAT_HANG_H: f32 = 30.0;
pub const CRICKET_W: f32 = 22.0;
pub const CRICKET_H: f32 = 16.0;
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
    let mut p = Painter::new(10, 8);
    for dx in [-1.6f32, 1.6] {
        p.ellipse(5.0 + dx, 2.8, 2.2, 1.4);
        p.fill((0.85, 0.9, 1.0, 0.55));
    }
    p.ellipse(5.0, 4.5, 2.0, 2.6);
    p.fill((0.22, 0.18, 0.22, 1.0));
    p.ellipse(5.0, 6.2, 1.6, 1.2);
    p.fill((0.95, 1.0, 0.6, 1.0));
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
    let mut p = Painter::new(w as u32, h as u32);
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
            shape(&mut p, &wing, darker(OWL, 0.9), OWL_SHADOW, Some(0.7));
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
    shape(&mut p, &body, OWL, OWL_SHADOW, Some(0.8));
    let belly: Vec<Pt> = vec![
        (cx - 6.5, base - 17.0),
        (cx, base - 19.5),
        (cx + 6.5, base - 17.0),
        (cx + 7.5, base - 6.0),
        (cx, base - 1.8),
        (cx - 7.5, base - 6.0),
    ];
    shape(&mut p, &belly, OWL_BELLY, (0.8, 0.65, 0.6, 0.6), None);
    // chevrons on the belly
    for (dx, dy) in [
        (-3.0f32, 13.0f32),
        (3.0, 13.0),
        (0.0, 9.0),
        (-3.5, 6.0),
        (3.5, 6.0),
    ] {
        p.spline(&[
            (cx + dx - 1.4, base - dy - 0.8),
            (cx + dx, base - dy + 0.4),
            (cx + dx + 1.4, base - dy - 0.8),
        ]);
    }
    p.stroke((0.65, 0.5, 0.55, 0.8), 0.8, true);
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
            shape(&mut p, &wing, darker(OWL, 0.88), OWL_SHADOW, Some(0.7));
        }
    }
    // feet
    for dx in [-3.5f32, 3.5] {
        for k in [-1.0f32, 0.0, 1.0] {
            p.circle(cx + dx + k * 1.2, base - 0.3, 0.9);
        }
    }
    p.fill((0.95, 0.68, 0.35, 1.0));
    // head (turned toward `look`)
    let lk = look as f32;
    let (hx, hy) = (cx + lk * 1.2, base - 28.0);
    for dir in [-1.0f32, 1.0] {
        let tuft: Vec<Pt> = vec![
            (hx + dir * 6.0, hy - 6.0),
            (hx + dir * 10.5, hy - 13.0),
            (hx + dir * 10.0, hy - 5.0),
        ];
        shape(&mut p, &tuft, OWL, OWL_SHADOW, Some(0.6));
    }
    let head = lumpy(hx, hy, 12.0, 9.5, 16, 0.025, 9);
    shape(&mut p, &head, OWL, OWL_SHADOW, Some(0.8));
    // face disc
    let fx = hx + lk * 2.2;
    for dir in [-1.0f32, 1.0] {
        p.ellipse(fx + dir * 4.8, hy + 0.2, 5.2, 5.0);
        p.fill((0.97, 0.9, 0.86, 1.0));
    }
    for dir in [-1.0f32, 1.0] {
        let ex = fx + dir * 4.6;
        if pose == "blink" {
            p.eye_closed(ex, hy + 0.5, 2.6, (0.3, 0.2, 0.25, 1.0));
        } else {
            p.circle(ex, hy, 3.9);
            p.fill((0.98, 0.78, 0.3, 1.0));
            p.eye(ex + lk * 0.6, hy, 2.7);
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
    p
}

// ───────────────────────────── fox cub ─────────────────────────────

const FOX: Rgba = (0.96, 0.58, 0.3, 1.0);
const FOX_SHADOW: Rgba = (0.66, 0.28, 0.12, 0.85);
const FOX_WHITE: Rgba = (1.0, 0.96, 0.9, 1.0);
const FOX_SOCK: Rgba = (0.32, 0.22, 0.24, 1.0);

fn fox_tail(p: &mut Painter, pts: [Pt; 3], fat: f32) {
    p.taper(&pts, fat * 0.6, fat, FOX);
    p.circle(pts[2].0, pts[2].1, fat * 0.5);
    p.fill(FOX_WHITE);
}

fn fox_head(p: &mut Painter, hx: f32, hy: f32, eyes: &str) {
    for (dx, lean) in [(-4.5f32, -1.0f32), (3.5, 1.0)] {
        let ear: Vec<Pt> = vec![
            (hx + dx - 3.0, hy - 4.0),
            (hx + dx + lean, hy - 12.5),
            (hx + dx + 3.2, hy - 4.5),
        ];
        shape(p, &ear, FOX, FOX_SHADOW, Some(0.7));
        p.blob(&[
            (hx + dx - 1.4, hy - 5.0),
            (hx + dx + lean * 0.8, hy - 10.0),
            (hx + dx + 1.6, hy - 5.2),
        ]);
        p.fill((0.4, 0.25, 0.28, 0.9));
    }
    let head = lumpy(hx, hy, 8.5, 7.0, 14, 0.02, 21);
    shape(p, &head, FOX, FOX_SHADOW, Some(0.8));
    let muzzle: Vec<Pt> = vec![
        (hx + 1.0, hy + 0.5),
        (hx + 7.0, hy - 0.2),
        (hx + 11.5, hy + 2.0),
        (hx + 9.5, hy + 5.0),
        (hx + 2.0, hy + 6.2),
        (hx - 5.5, hy + 4.0),
    ];
    shape(p, &muzzle, FOX_WHITE, (0.8, 0.68, 0.6, 0.5), None);
    p.ellipse(hx + 11.0, hy + 2.0, 1.5, 1.2);
    p.fill((0.12, 0.08, 0.1, 1.0));
    for dx in [-1.5f32, 4.0] {
        match eyes {
            "closed" => p.eye_closed(hx + dx, hy - 1.2, 1.4, (0.25, 0.15, 0.12, 1.0)),
            "sleep" => {
                p.spline(&[
                    (hx + dx - 1.4, hy - 1.0),
                    (hx + dx, hy - 0.2),
                    (hx + dx + 1.4, hy - 1.0),
                ]);
                p.stroke((0.25, 0.15, 0.12, 1.0), 0.7, true);
            }
            _ => p.eye(hx + dx, hy - 1.4, 1.6),
        }
    }
    p.blush(hx - 3.8, hy + 2.8, 1.8);
    p.blush(hx + 6.5, hy + 2.8, 1.5);
}

/// pose: "walk1", "walk2", "sit", "wag1", "wag2", "pounce", "nap", "yip".
pub fn fox(pose: &str, facing: f32) -> Painter {
    let (w, h) = (FOX_W, FOX_H);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    if pose == "nap" {
        let body = lumpy(24.0, base - 7.0, 14.0, 7.5, 16, 0.03, 31);
        shape(&mut p, &body, FOX, FOX_SHADOW, Some(0.8));
        // tail curled round over the nose
        fox_tail(
            &mut p,
            [(10.0, base - 4.0), (22.0, base + 0.5), (36.0, base - 2.0)],
            7.0,
        );
        fox_head(&mut p, 34.0, base - 9.0, "sleep");
        return p;
    }
    let sit = matches!(pose, "sit" | "wag1" | "wag2" | "yip");
    let pounce = pose == "pounce";
    // tail
    let tail = match pose {
        "wag1" => [(12.0, base - 5.0), (5.0, base - 12.0), (6.0, base - 22.0)],
        "wag2" => [(12.0, base - 5.0), (3.0, base - 9.0), (1.5, base - 18.0)],
        "pounce" => [(10.0, base - 12.0), (4.0, base - 17.0), (2.5, base - 24.0)],
        _ if sit => [(12.0, base - 2.0), (5.0, base - 4.0), (3.0, base - 12.0)],
        _ => [(10.0, base - 11.0), (4.0, base - 11.0), (1.5, base - 16.0)],
    };
    fox_tail(&mut p, tail, 6.5);
    // legs (behind)
    let step = if pose == "walk2" { 2.5 } else { -2.5 };
    let legs: Vec<(f32, f32)> = if sit {
        vec![(26.0, base), (30.0, base)]
    } else if pounce {
        vec![
            (13.0, base),
            (17.0, base - 1.5),
            (33.0, base - 4.0),
            (37.0, base - 6.0),
        ]
    } else {
        vec![
            (14.0 + step, base),
            (18.0 - step, base),
            (28.0 - step, base),
            (32.0 + step, base),
        ]
    };
    for (x, y) in &legs {
        p.taper(
            &[(*x, y - 9.0), (*x, *y - 1.0)],
            3.4,
            3.0,
            darker(FOX, 0.92),
        );
        p.circle(*x, y - 1.2, 1.8);
        p.fill(FOX_SOCK);
    }
    // body
    let body: Vec<Pt> = if sit {
        vec![
            (13.0, base - 4.0),
            (17.0, base - 15.0),
            (26.0, base - 18.0),
            (31.0, base - 8.0),
            (28.0, base - 0.5),
            (15.0, base - 0.5),
        ]
    } else if pounce {
        vec![
            (9.0, base - 10.0),
            (20.0, base - 15.0),
            (33.0, base - 13.0),
            (37.0, base - 7.0),
            (24.0, base - 5.0),
            (11.0, base - 5.0),
        ]
    } else {
        vec![
            (10.0, base - 9.0),
            (20.0, base - 14.0),
            (31.0, base - 13.0),
            (35.0, base - 8.0),
            (26.0, base - 5.0),
            (12.0, base - 5.0),
        ]
    };
    shape(&mut p, &body, FOX, FOX_SHADOW, Some(0.8));
    let chest: Vec<Pt> = if sit {
        vec![
            (25.0, base - 15.0),
            (30.0, base - 9.0),
            (27.0, base - 3.0),
            (23.5, base - 8.0),
        ]
    } else {
        vec![
            (30.0, base - 12.0),
            (35.0, base - 8.0),
            (30.0, base - 5.5),
            (27.0, base - 8.0),
        ]
    };
    shape(&mut p, &chest, FOX_WHITE, (0.8, 0.7, 0.6, 0.5), None);
    let (hx, hy) = if sit {
        (30.0, base - 21.0)
    } else if pounce {
        (38.0, base - 15.0)
    } else {
        (36.0, base - 17.0)
    };
    let eyes = match pose {
        "wag1" | "wag2" | "yip" => "closed",
        _ => "open",
    };
    fox_head(&mut p, hx, hy, eyes);
    if pose == "yip" {
        p.ellipse(hx + 7.5, hy + 4.2, 1.6, 1.3);
        p.fill((0.55, 0.2, 0.25, 1.0));
    }
    p
}

// ───────────────────────────── bats ─────────────────────────────

const BAT: Rgba = (0.47, 0.4, 0.56, 1.0);
const BAT_SHADOW: Rgba = (0.2, 0.15, 0.28, 0.85);
const BAT_WING: Rgba = (0.34, 0.28, 0.44, 1.0);

fn bat_face(p: &mut Painter, cx: f32, cy: f32, wrapped: bool) {
    for dir in [-1.0f32, 1.0] {
        let ear: Vec<Pt> = vec![
            (cx + dir * 2.0, cy - 3.5),
            (cx + dir * 5.5, cy - 10.0),
            (cx + dir * 6.5, cy - 2.5),
        ];
        shape(p, &ear, BAT, BAT_SHADOW, Some(0.6));
        p.blob(&[
            (cx + dir * 3.2, cy - 4.0),
            (cx + dir * 5.4, cy - 8.0),
            (cx + dir * 5.6, cy - 3.6),
        ]);
        p.fill((1.0, 0.68, 0.78, 0.9));
    }
    let head = lumpy(cx, cy, 6.5, 5.6, 12, 0.03, 41);
    shape(p, &head, BAT, BAT_SHADOW, Some(0.7));
    if wrapped {
        for dx in [-2.3f32, 2.3] {
            p.eye_closed(cx + dx, cy, 1.2, (0.15, 0.1, 0.15, 1.0));
        }
    } else {
        for dx in [-2.3f32, 2.3] {
            p.eye(cx + dx, cy - 0.3, 1.4);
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
    shape(p, &wing, BAT_WING, BAT_SHADOW, Some(0.6));
    p.spline(&[(cx + dir * 5.0, cy), (cx + dir * 13.5, tip + 2.0)]);
    p.stroke((0.25, 0.18, 0.32, 0.6), 0.6, true);
}

/// pose: "fly1", "fly2" (spread), "hang" (upside down), "wrap" (cocooned, upside down).
pub fn bat(pose: &str) -> Painter {
    match pose {
        "hang" | "wrap" => {
            let (w, h) = (BAT_HANG_W, BAT_HANG_H);
            let mut p = Painter::new(w as u32, h as u32);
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
                shape(&mut p, &cocoon, BAT_WING, BAT_SHADOW, Some(0.7));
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
                    shape(&mut p, &wing, BAT_WING, BAT_SHADOW, Some(0.6));
                }
                let body = lumpy(cx, 19.0, 5.0, 7.0, 12, 0.03, 43);
                shape(&mut p, &body, BAT, BAT_SHADOW, Some(0.7));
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
            p
        }
        _ => {
            let (w, h) = (BAT_FLY_W, BAT_FLY_H);
            let mut p = Painter::new(w as u32, h as u32);
            let (cx, cy) = (w / 2.0, 14.0);
            let up = pose == "fly1";
            bat_wing(&mut p, cx, cy, -1.0, up);
            bat_wing(&mut p, cx, cy, 1.0, up);
            let body = lumpy(cx, cy + 3.0, 4.5, 5.5, 12, 0.03, 47);
            shape(&mut p, &body, BAT, BAT_SHADOW, Some(0.7));
            bat_face(&mut p, cx, cy - 1.0, false);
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
    for dx in [-5.0f32, 4.0] {
        let ear = lumpy(hx + dx, hy - 6.0, 3.0, 3.2, 8, 0.05, 51);
        shape(p, &ear, COON, COON_SHADOW, Some(0.6));
        p.circle(hx + dx, hy - 6.0, 1.4);
        p.fill((0.85, 0.75, 0.8, 1.0));
    }
    let head = lumpy(hx, hy, 9.0, 7.0, 14, 0.02, 53);
    shape(p, &head, COON, COON_SHADOW, Some(0.8));
    // white brows & cheeks
    let cheeks: Vec<Pt> = vec![
        (hx - 7.0, hy - 1.0),
        (hx - 3.0, hy - 4.5),
        (hx + 1.5, hy - 2.0),
        (hx + 6.0, hy - 4.5),
        (hx + 9.5, hy - 0.5),
        (hx + 10.5, hy + 3.0),
        (hx + 2.0, hy + 6.0),
        (hx - 6.0, hy + 4.0),
    ];
    shape(p, &cheeks, COON_LIGHT, (0.75, 0.75, 0.82, 0.5), None);
    // the bandit mask
    let mask: Vec<Pt> = vec![
        (hx - 6.5, hy - 1.0),
        (hx - 2.0, hy - 2.6),
        (hx + 1.5, hy - 0.8),
        (hx + 5.0, hy - 2.6),
        (hx + 9.0, hy - 0.5),
        (hx + 7.0, hy + 2.6),
        (hx + 2.0, hy + 1.4),
        (hx - 4.0, hy + 2.6),
    ];
    p.blob(&mask);
    p.fill(COON_DARK);
    for dx in [-2.0f32, 5.0] {
        match eyes {
            "wide" => {
                p.circle(hx + dx, hy, 2.0);
                p.fill((1.0, 1.0, 1.0, 1.0));
                p.circle(hx + dx, hy, 1.1);
                p.fill((0.05, 0.05, 0.08, 1.0));
            }
            "closed" => p.eye_closed(hx + dx, hy, 1.4, (0.95, 0.95, 1.0, 1.0)),
            _ => {
                p.eye(hx + dx, hy, 1.5);
            }
        }
    }
    p.ellipse(hx + 10.5, hy + 2.6, 1.5, 1.2);
    p.fill((0.1, 0.08, 0.12, 1.0));
    p.blush(hx - 4.5, hy + 3.8, 1.6);
    p.blush(hx + 7.0, hy + 4.4, 1.4);
}

/// pose: "walk1", "walk2", "peek", "freeze", "wave", "run1", "run2".
pub fn raccoon(pose: &str, facing: f32) -> Painter {
    let (w, h) = (COON_W, COON_H);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.5;
    let upright = matches!(pose, "freeze" | "wave" | "peek");
    // striped tail
    let tail: [Pt; 3] = if upright {
        [(18.0, base - 3.0), (9.0, base - 4.0), (5.0, base - 12.0)]
    } else {
        [(12.0, base - 9.0), (5.0, base - 11.0), (2.5, base - 17.0)]
    };
    p.taper(&tail, 6.0, 5.0, COON);
    for k in 0..3 {
        let t = 0.35 + k as f32 * 0.24;
        let (x, y) = (
            tail[0].0 + (tail[2].0 - tail[0].0) * t,
            tail[0].1 + (tail[2].1 - tail[0].1) * t,
        );
        p.circle(x, y, 2.7);
        p.fill(COON_DARK);
    }
    // legs
    let step = match pose {
        "walk2" | "run2" => 2.5,
        _ => -2.5,
    };
    let legs: Vec<f32> = if upright {
        vec![20.0, 25.0]
    } else {
        vec![15.0 + step, 19.0 - step, 29.0 - step, 33.0 + step]
    };
    for x in legs {
        p.taper(
            &[(x, base - 8.0), (x, base - 1.0)],
            3.4,
            3.0,
            darker(COON, 0.85),
        );
        p.circle(x, base - 1.2, 1.8);
        p.fill(COON_DARK);
    }
    let body: Vec<Pt> = if upright {
        vec![
            (15.0, base - 4.0),
            (17.0, base - 16.0),
            (25.0, base - 20.0),
            (30.0, base - 10.0),
            (27.0, base - 0.5),
            (17.0, base - 0.5),
        ]
    } else {
        vec![
            (10.0, base - 9.0),
            (20.0, base - 16.0),
            (32.0, base - 14.0),
            (36.0, base - 8.0),
            (27.0, base - 5.0),
            (12.0, base - 5.0),
        ]
    };
    shape(&mut p, &body, COON, COON_SHADOW, Some(0.8));
    let (hx, hy) = if upright {
        (27.0, base - 23.0)
    } else {
        (37.0, base - 17.0)
    };
    // little hands
    match pose {
        "freeze" => {
            for (x, y) in [(27.0f32, base - 15.0), (31.0, base - 14.0)] {
                p.circle(x, y, 2.0);
                p.fill(COON_DARK);
            }
        }
        "wave" => {
            p.taper(
                &[
                    (26.0, base - 14.0),
                    (33.0, base - 22.0),
                    (35.0, base - 28.0),
                ],
                3.0,
                2.6,
                COON,
            );
            p.circle(35.0, base - 28.5, 2.2);
            p.fill(COON_DARK);
        }
        _ => {}
    }
    let eyes = match pose {
        "freeze" => "wide",
        "wave" => "closed",
        _ => "open",
    };
    coon_head(&mut p, hx, hy, eyes);
    p
}

/// The raccoon's little lantern (drawn separately so it can sway).
pub fn coon_lantern() -> Painter {
    let mut p = Painter::new(22, 24);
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
    let mut p = Painter::new(w as u32, h as u32);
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
        shape(&mut p, &hind, mint, shadow, Some(0.6));
        // fore wing
        let fore: Vec<Pt> = vec![
            (cx + dir * 1.5, cy - 1.0),
            (cx + dir * 9.0 * open, cy - 7.0),
            (cx + dir * 13.0 * open, cy - 5.5),
            (cx + dir * 11.0 * open, cy + 2.5),
            (cx + dir * 2.0, cy + 3.0),
        ];
        shape(&mut p, &fore, mint, shadow, Some(0.6));
        if open > 0.5 {
            p.circle(cx + dir * 7.5 * open, cy - 2.0, 1.6);
            p.fill((0.98, 0.84, 0.5, 1.0));
            p.circle(cx + dir * 7.5 * open, cy - 2.0, 0.7);
            p.fill((0.55, 0.35, 0.5, 1.0));
        }
    }
    let body = lumpy(cx, cy + 2.0, 2.2, 5.0, 10, 0.05, 61);
    shape(
        &mut p,
        &body,
        (1.0, 1.0, 0.98, 1.0),
        (0.7, 0.7, 0.75, 0.7),
        None,
    );
    for dir in [-1.0f32, 1.0] {
        p.spline(&[
            (cx + dir * 0.6, cy - 2.5),
            (cx + dir * 2.5, cy - 6.0),
            (cx + dir * 4.5, cy - 7.0),
        ]);
    }
    p.stroke((0.85, 0.75, 0.55, 0.9), 0.8, true);
    p.circle(cx + 0.8, cy - 1.8, 0.7);
    p.fill((0.1, 0.08, 0.1, 1.0));
    p
}

/// pose: "sit", "chirp" (wings raised), "hush" (ducked low).
pub fn cricket(pose: &str, facing: f32) -> Painter {
    let (w, h) = (CRICKET_W, CRICKET_H);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let base = h - 1.0;
    let low = if pose == "hush" { 1.5 } else { 0.0 };
    let green = (0.45, 0.66, 0.35, 1.0);
    let shadow = (0.18, 0.3, 0.15, 0.8);
    // big hind leg
    p.taper(
        &[
            (8.0, base - 4.0 + low),
            (5.0, base - 9.0 + low),
            (2.5, base - 0.5),
        ],
        2.0,
        1.2,
        darker(green, 0.85),
    );
    let body = lumpy(11.0, base - 4.0 + low, 6.0, 3.2, 12, 0.03, 71);
    shape(&mut p, &body, green, shadow, Some(0.6));
    if pose == "chirp" {
        let wing: Vec<Pt> = vec![
            (7.0, base - 6.0),
            (10.0, base - 11.0),
            (14.0, base - 9.0),
            (12.0, base - 5.5),
        ];
        shape(&mut p, &wing, (0.72, 0.88, 0.6, 0.9), shadow, Some(0.5));
    }
    let head = lumpy(16.5, base - 5.0 + low, 3.0, 2.8, 10, 0.03, 73);
    shape(&mut p, &head, green, shadow, Some(0.6));
    p.eye(17.5, base - 5.6 + low, 1.0);
    for k in [0.0f32, 1.0] {
        p.spline(&[
            (17.5, base - 7.0 + low),
            (19.0 + k, base - 11.0 + low * 2.0),
            (21.0, base - 13.5 + k * 2.0 + low * 3.0),
        ]);
    }
    p.stroke((0.3, 0.42, 0.25, 0.9), 0.6, true);
    for x in [10.0f32, 13.5] {
        p.taper(
            &[(x, base - 2.5 + low), (x - 0.5, base)],
            1.0,
            0.8,
            darker(green, 0.8),
        );
    }
    p
}
