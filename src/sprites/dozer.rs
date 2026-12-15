//! A red snowplow (facing right), dressed up for winter, the countryside's
//! little red tractor, and their exhaust puff.

use super::painter::INK;
use super::painter::{Painter, Pt, Rgba, bbox, darker, lighter, linear, lumpy};
use std::f32::consts::PI;

pub const DOZER_W: f32 = 90.0;
pub const DOZER_H: f32 = 64.0;
/// x of the blade's front edge on the canvas.
pub const BLADE_X: f32 = 85.0;

/// What comes out to clear the piles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Plain,
    /// The plow with snow on its roof, fairy lights and a wreath.
    Winter,
    /// The countryside's tractor, with a hay blade on the front.
    Tractor,
}

impl Look {
    pub fn paint(self, frame: usize) -> Painter {
        match self {
            Look::Plain => bulldozer(frame, false),
            Look::Winter => bulldozer(frame, true),
            Look::Tractor => tractor(frame),
        }
    }
}

const RED: Rgba = (0.86, 0.14, 0.16, 1.0);
const RED_SHADE: Rgba = (0.38, 0.02, 0.08, 0.85);
const CHROME: Rgba = (0.82, 0.85, 0.9, 1.0);
const TREAD: Rgba = (0.24, 0.24, 0.29, 1.0);

/// A rounded rectangle as blob points.
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Pt> {
    vec![
        (x + r, y),
        (x + w * 0.5, y - 0.3),
        (x + w - r, y),
        (x + w, y + r),
        (x + w, y + h - r),
        (x + w - r, y + h),
        (x + w * 0.5, y + h + 0.3),
        (x + r, y + h),
        (x, y + h - r),
        (x, y + r),
    ]
}

fn shape(p: &mut Painter, pts: &[Pt], base: Rgba, shadow: Rgba, line: f32) {
    let bb = bbox(pts);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        Some((darker(base, 0.5), line)),
        bb,
    );
}

/// Tinted glass with a sky reflection and two diagonal glints.
fn glass(p: &mut Painter, pts: &[Pt]) {
    let (x0, y0, x1, y1) = bbox(pts);
    p.blob(pts);
    p.fill_shader(linear(
        x0,
        y0,
        x1,
        y1,
        &[
            (0.0, (0.55, 0.72, 0.86, 1.0)),
            (0.45, (0.2, 0.32, 0.48, 1.0)),
            (1.0, (0.1, 0.16, 0.28, 1.0)),
        ],
    ));
    p.blob(pts);
    p.clip();
    let w = x1 - x0;
    for (k, wid, a) in [(0.2f32, 0.22f32, 0.5f32), (0.55, 0.1, 0.35)] {
        let x = x0 + w * k;
        p.new_sub();
        p.move_to(x, y1 + 1.0);
        p.line_to(x + w * wid, y1 + 1.0);
        p.line_to(x + w * wid + (y1 - y0) * 0.7, y0 - 1.0);
        p.line_to(x + (y1 - y0) * 0.7, y0 - 1.0);
        p.close();
        p.fill((1.0, 1.0, 1.0, a));
    }
    p.unclip();
    p.blob(pts);
    p.stroke((0.25, 0.04, 0.06, 0.9), 0.9, true);
}

/// A lumpy cap of snow along the top of `x0..x1` at height `y`, with drips.
fn snow_cap(p: &mut Painter, x0: f32, x1: f32, y: f32, depth: f32, seed: u64) {
    let n = ((x1 - x0) / 3.5).max(3.0) as usize;
    let mut top = vec![];
    let mut rng = crate::util::Rng::new(seed);
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i as f32 / n as f32;
        top.push((x, y - depth * rng.range(0.55, 1.0)));
    }
    let mut pts = top.clone();
    pts.push((x1 + 1.0, y + depth * 0.3));
    for i in (0..=n).rev() {
        let x = x0 + (x1 - x0) * i as f32 / n as f32;
        let drip = if i % 3 == 1 {
            depth * 0.9
        } else {
            depth * 0.25
        };
        pts.push((x, y + drip));
    }
    pts.push((x0 - 1.0, y + depth * 0.3));
    let bb = bbox(&pts);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&pts),
        (0.98, 0.99, 1.0, 1.0),
        (0.55, 0.65, 0.85, 0.7),
        Some(((0.55, 0.62, 0.78, 1.0), 0.6)),
        bb,
    );
}

/// A holly wreath with berries and a red bow.
fn wreath(p: &mut Painter, cx: f32, cy: f32, r: f32) {
    let green = (0.12, 0.5, 0.24, 1.0);
    let dark = (0.05, 0.3, 0.14, 1.0);
    p.circle(cx, cy, r);
    p.stroke(dark, r * 0.55, true);
    for i in 0..10 {
        let a = i as f32 / 10.0 * 2.0 * PI;
        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
        p.tuft(
            x,
            y,
            a + 1.9,
            r * 0.75,
            r * 0.45,
            0.2,
            if i % 2 == 0 {
                green
            } else {
                darker(green, 0.8)
            },
        );
    }
    for a in [0.4f32, 2.3, 3.6, 5.3] {
        p.circle(cx + a.cos() * r, cy + a.sin() * r, r * 0.2);
        p.fill((0.92, 0.1, 0.14, 1.0));
    }
    // bow
    let bow = (0.95, 0.12, 0.18, 1.0);
    let by = cy + r * 0.95;
    p.blob(&[
        (cx, by),
        (cx - r * 0.9, by - r * 0.45),
        (cx - r * 0.85, by + r * 0.35),
    ]);
    p.blob(&[
        (cx, by),
        (cx + r * 0.9, by - r * 0.45),
        (cx + r * 0.85, by + r * 0.35),
    ]);
    p.fill(bow);
    p.taper(
        &[(cx, by), (cx - r * 0.3, by + r * 0.9)],
        r * 0.28,
        r * 0.18,
        bow,
    );
    p.taper(
        &[(cx, by), (cx + r * 0.35, by + r * 0.85)],
        r * 0.28,
        r * 0.18,
        bow,
    );
    p.circle(cx, by, r * 0.22);
    p.fill(darker(bow, 0.8));
}

/// The plow, facing right. Frame 0/1 animates the treads (and twinkles the
/// fairy lights); `festive` dresses it for winter.
pub fn bulldozer(frame: usize, festive: bool) -> Painter {
    let mut p = Painter::hires(DOZER_W as u32, DOZER_H as u32);
    // exhaust stack (behind the cab)
    p.rect(46.5, 11.0, 4.5, 22.0);
    p.fill_shader(linear(
        46.5,
        0.0,
        51.0,
        0.0,
        &[
            (0.0, (0.55, 0.57, 0.62, 1.0)),
            (0.4, CHROME),
            (1.0, (0.4, 0.42, 0.48, 1.0)),
        ],
    ));
    p.rect(45.5, 9.5, 6.5, 3.0);
    p.fill((0.25, 0.25, 0.3, 1.0));
    // cab: enclosed, with a rounded roof
    let cab: Vec<Pt> = vec![
        (13.0, 14.0),
        (17.0, 7.5),
        (28.0, 6.0),
        (38.5, 7.0),
        (43.5, 12.0),
        (45.0, 22.0),
        (45.5, 33.0),
        (12.5, 33.0),
        (12.0, 22.0),
    ];
    shape(&mut p, &cab, RED, RED_SHADE, 1.0);
    // roof rim
    p.spline(&[
        (14.0, 10.5),
        (20.0, 6.6),
        (28.0, 5.6),
        (37.5, 6.4),
        (43.0, 10.5),
    ]);
    p.stroke(CHROME, 1.3, true);
    // side window and front window, both tinted
    glass(&mut p, &rounded(15.0, 12.0, 20.0, 10.5, 1.4));
    glass(
        &mut p,
        &[
            (37.0, 11.2),
            (39.2, 11.2),
            (41.6, 13.5),
            (43.4, 22.5),
            (37.0, 22.5),
        ],
    );
    // door seam and handle
    p.move_to(36.0, 10.0);
    p.line_to(36.0, 32.0);
    p.stroke((0.45, 0.04, 0.08, 0.8), 0.7, true);
    p.rect(30.5, 25.0, 3.5, 1.2);
    p.fill(CHROME);
    // roof beacon
    p.blob(&[(25.0, 6.2), (26.0, 2.6), (31.0, 2.6), (32.0, 6.2)]);
    p.fill_shader(linear(
        0.0,
        2.6,
        0.0,
        6.2,
        &[(0.0, (1.0, 0.85, 0.35, 1.0)), (1.0, (1.0, 0.5, 0.1, 1.0))],
    ));
    p.ellipse(27.2, 3.8, 0.9, 0.6);
    p.fill((1.0, 1.0, 0.9, 0.9));
    // engine hood
    let body = rounded(5.0, 29.0, 58.0, 18.0, 5.0);
    shape(&mut p, &body, RED, RED_SHADE, 1.0);
    // chrome stripe along the hood
    p.spline(&[(8.0, 37.5), (35.0, 37.0), (58.0, 37.5)]);
    p.stroke((0.98, 0.9, 0.85, 0.55), 1.1, true);
    // chrome grille
    let grille = rounded(53.5, 31.0, 8.0, 13.0, 2.0);
    p.blob(&grille);
    p.fill_shader(linear(
        53.5,
        0.0,
        61.5,
        0.0,
        &[
            (0.0, (0.6, 0.62, 0.68, 1.0)),
            (0.5, CHROME),
            (1.0, (0.5, 0.52, 0.58, 1.0)),
        ],
    ));
    for k in 0..4 {
        let y = 33.5 + k as f32 * 2.6;
        p.move_to(54.5, y);
        p.line_to(60.5, y);
    }
    p.stroke((0.3, 0.32, 0.38, 0.8), 0.7, true);
    // headlight
    p.circle(60.0, 31.5, 2.3);
    p.fill(CHROME);
    p.circle(60.0, 31.5, 1.6);
    p.fill((1.0, 0.98, 0.85, 1.0));
    // arms
    p.taper(
        &[(55.0, 41.0), (66.0, 43.0), (76.0, 45.0)],
        4.5,
        3.2,
        darker(CHROME, 0.62),
    );
    p.taper(
        &[(52.0, 32.0), (64.0, 34.0), (75.0, 37.0)],
        3.0,
        2.4,
        darker(CHROME, 0.62),
    );
    // curved plow blade
    let blade: Vec<Pt> = vec![
        (73.0, 23.5),
        (80.0, 22.0),
        (87.0, 22.8),
        (85.5, 32.0),
        (85.0, 43.0),
        (85.8, 54.0),
        (88.0, 61.5),
        (80.0, 63.0),
        (72.5, 61.5),
        (76.0, 43.0),
    ];
    shape(&mut p, &blade, RED, RED_SHADE, 1.0);
    // red-and-white striped cutting edge on its face
    let edge: Vec<Pt> = vec![
        (82.5, 23.0),
        (87.0, 22.8),
        (85.5, 32.0),
        (85.0, 43.0),
        (85.8, 54.0),
        (88.0, 61.5),
        (83.5, 62.4),
        (81.6, 54.0),
        (81.2, 43.0),
        (81.6, 32.0),
    ];
    p.blob(&edge);
    p.fill((0.98, 0.97, 0.96, 1.0));
    p.blob(&edge);
    p.clip();
    for k in 0..8 {
        let y = 18.0 + k as f32 * 6.5;
        p.new_sub();
        p.move_to(78.0, y);
        p.line_to(90.0, y - 5.0);
        p.line_to(90.0, y - 2.0);
        p.line_to(78.0, y + 3.0);
        p.close();
        p.fill((0.85, 0.1, 0.14, 1.0));
    }
    p.unclip();
    p.spline(&[(78.5, 27.0), (78.0, 44.0), (78.6, 58.0)]);
    p.stroke((1.0, 0.85, 0.85, 0.45), 1.1, true);
    for y in [31.0f32, 52.0] {
        p.circle(75.8, y, 1.0);
        p.fill(darker(CHROME, 0.5));
    }
    // treads
    let tread = rounded(6.0, 46.0, 58.0, 16.5, 8.0);
    shape(&mut p, &tread, TREAD, (0.08, 0.08, 0.1, 0.8), 1.0);
    let off = if frame.is_multiple_of(2) { 0.0 } else { 3.0 };
    for k in 0..10 {
        let x = 12.0 + off + k as f32 * 5.8;
        if x > 60.0 {
            continue;
        }
        p.rect(x, 46.3, 2.4, 1.6);
        p.rect(x - 1.5, 60.8, 2.4, 1.6);
    }
    p.fill((0.45, 0.45, 0.5, 1.0));
    for x in [15.0f32, 26.0, 37.0, 48.0, 57.5] {
        let r = if x == 15.0 || x == 57.5 { 5.0 } else { 4.0 };
        p.circle(x, 54.3, r);
        p.fill(CHROME);
        p.circle(x, 54.3, r * 0.72);
        p.fill_shader(linear(
            x - r,
            54.3 - r,
            x + r,
            54.3 + r,
            &[(0.0, (0.98, 0.3, 0.3, 1.0)), (1.0, (0.6, 0.05, 0.1, 1.0))],
        ));
        p.circle(x, 54.3, r * 0.28);
        p.fill(CHROME);
    }
    if festive {
        snow_cap(&mut p, 15.0, 43.0, 7.4, 3.2, 5);
        snow_cap(&mut p, 73.5, 87.0, 23.0, 2.6, 9);
        snow_cap(&mut p, 8.0, 52.0, 29.4, 1.8, 13);
        wreath(&mut p, 22.0, 39.5, 4.2);
    }
    p.ink(INK);
    if festive {
        // a string of fairy lights draped along the roof, twinkling in turn
        let wire: Vec<Pt> = vec![
            (13.5, 11.0),
            (16.5, 10.6),
            (19.5, 8.2),
            (23.0, 9.0),
            (26.5, 6.8),
            (30.0, 7.8),
            (33.5, 6.9),
            (37.0, 8.6),
            (40.5, 8.2),
            (43.8, 11.4),
        ];
        p.spline(&wire);
        p.stroke((0.1, 0.25, 0.12, 0.95), 0.6, true);
        let colours = [
            (1.0, 0.25, 0.3, 1.0),
            (0.3, 0.95, 0.4, 1.0),
            (1.0, 0.85, 0.25, 1.0),
            (0.35, 0.65, 1.0, 1.0),
        ];
        for (i, &(x, y)) in wire.iter().enumerate().skip(1).step_by(2) {
            let c = colours[i % 4];
            let lit = (i + frame).is_multiple_of(2);
            if lit {
                p.soft(x, y + 1.2, 3.0, 3.0, (c.0, c.1, c.2, 0.55));
            }
            p.ellipse(x, y + 1.5, 1.15, 1.55);
            p.fill(if lit {
                lighter(c, 0.35)
            } else {
                darker(c, 0.7)
            });
        }
    }
    // beacon glow
    p.soft(28.5, 4.4, 5.0, 3.2, (1.0, 0.65, 0.2, 0.55));
    // headlight glow
    p.soft(61.0, 31.5, 4.0, 3.2, (1.0, 0.97, 0.7, 0.7));
    p
}

/// A chunky tyre with a cream wheel; `turn` rolls its lugs along.
fn wheel(p: &mut Painter, cx: f32, cy: f32, r: f32, turn: f32) {
    let n = (r * 0.9) as usize;
    for i in 0..n {
        let a = (i as f32 + turn) / n as f32 * 2.0 * PI;
        p.tuft(
            cx + a.cos() * (r - 2.6),
            cy + a.sin() * (r - 2.6),
            a + 0.3,
            3.1,
            3.8,
            0.1,
            TREAD,
        );
    }
    let tyre = lumpy(cx, cy, r - 1.2, r - 1.2, 20, 0.0, 1);
    shape(p, &tyre, TREAD, (0.08, 0.08, 0.1, 0.8), 0.8);
    let hub = (1.0, 0.86, 0.46, 1.0);
    let rim = lumpy(cx, cy, r * 0.6, r * 0.6, 18, 0.0, 1);
    shape(p, &rim, hub, (0.8, 0.46, 0.1, 0.8), 0.7);
    for i in 0..6 {
        let a = (i as f32 + turn) / 6.0 * 2.0 * PI;
        p.circle(cx + a.cos() * r * 0.38, cy + a.sin() * r * 0.38, r * 0.085);
        p.fill((0.74, 0.46, 0.14, 1.0));
    }
    p.circle(cx, cy, r * 0.18);
    p.fill(RED);
}

/// A little red tractor with a cream roof, nobody at the wheel, pushing a hay
/// blade. Same size and blade as the plow.
pub fn tractor(frame: usize) -> Painter {
    let mut p = Painter::hires(DOZER_W as u32, DOZER_H as u32);
    let turn = if frame.is_multiple_of(2) { 0.0 } else { 0.5 };
    let cream = (1.0, 0.95, 0.83, 1.0);
    // exhaust stack, level with the plow's so the puffs line up
    p.rect(47.0, 15.0, 3.6, 20.0);
    p.fill_shader(linear(
        47.0,
        0.0,
        50.6,
        0.0,
        &[
            (0.0, (0.5, 0.52, 0.58, 1.0)),
            (0.4, CHROME),
            (1.0, (0.4, 0.42, 0.48, 1.0)),
        ],
    ));
    p.rect(46.0, 12.6, 5.6, 3.0);
    p.fill((0.28, 0.28, 0.33, 1.0));
    // cab: glass all round under a cream roof
    glass(
        &mut p,
        &[
            (14.5, 12.0),
            (37.0, 12.0),
            (41.5, 34.0),
            (27.0, 35.5),
            (13.0, 34.0),
        ],
    );
    for (a, b) in [
        ((15.0, 12.0), (13.6, 34.0)),
        ((36.5, 12.0), (41.5, 34.0)),
        ((28.0, 12.0), (28.6, 34.0)),
    ] {
        p.taper(&[a, b], 2.6, 2.6, RED);
    }
    // steering wheel through the glass
    p.taper(&[(37.0, 33.0), (33.6, 27.5)], 1.5, 1.2, TREAD);
    p.ellipse(33.2, 26.6, 1.5, 4.0);
    p.stroke(TREAD, 1.3, true);
    let roof = rounded(9.5, 6.4, 33.0, 6.4, 2.8);
    shape(&mut p, &roof, cream, (0.74, 0.56, 0.36, 0.75), 0.9);
    // beacon
    p.blob(&[(23.5, 6.6), (24.4, 3.0), (29.0, 3.0), (29.9, 6.6)]);
    p.fill((1.0, 0.64, 0.2, 1.0));
    p.ellipse(25.6, 4.2, 0.9, 0.6);
    p.fill((1.0, 1.0, 0.9, 0.9));
    // long rounded bonnet
    let bonnet = [
        (36.0, 33.0),
        (50.0, 31.4),
        (62.0, 32.2),
        (66.4, 36.0),
        (66.8, 46.0),
        (62.0, 49.5),
        (38.0, 50.0),
        (34.0, 42.0),
    ];
    shape(&mut p, &bonnet, RED, RED_SHADE, 1.0);
    p.spline(&[(37.5, 39.6), (50.0, 38.6), (64.0, 39.4)]);
    p.stroke(cream, 1.8, true);
    for k in 0..4 {
        let x = 44.0 + k as f32 * 3.4;
        p.move_to(x, 43.0);
        p.line_to(x, 46.8);
    }
    p.stroke((0.45, 0.04, 0.08, 0.8), 1.0, true);
    // a daisy tucked by the headlight
    for i in 0..7 {
        let a = i as f32 / 7.0 * 2.0 * PI;
        p.circle(58.0 + a.cos() * 2.2, 35.4 + a.sin() * 2.2, 1.35);
        p.fill((1.0, 1.0, 0.97, 1.0));
    }
    p.circle(58.0, 35.4, 1.5);
    p.fill((1.0, 0.78, 0.2, 1.0));
    p.circle(64.8, 37.0, 2.6);
    p.fill(CHROME);
    p.circle(65.0, 37.0, 1.8);
    p.fill((1.0, 0.98, 0.82, 1.0));
    // arms and blade
    p.taper(
        &[(50.0, 49.0), (64.0, 50.5), (76.0, 48.0)],
        4.2,
        3.2,
        darker(CHROME, 0.62),
    );
    let blade: Vec<Pt> = vec![
        (74.0, 30.0),
        (80.0, 28.0),
        (86.4, 28.8),
        (84.6, 38.0),
        (84.2, 46.0),
        (85.2, 55.0),
        (88.0, 61.5),
        (80.0, 63.0),
        (73.0, 61.5),
        (76.4, 45.0),
    ];
    shape(
        &mut p,
        &blade,
        (1.0, 0.8, 0.32, 1.0),
        (0.78, 0.42, 0.06, 0.8),
        1.0,
    );
    p.spline(&[(82.6, 31.0), (81.2, 45.0), (83.0, 60.0)]);
    p.stroke(cream, 2.2, true);
    // mudguard, then the wheels
    p.new_sub();
    p.arc(22.0, 45.0, 19.0, PI * 1.02, PI * 1.82);
    p.stroke(darker(RED, 0.5), 5.4, true);
    p.new_sub();
    p.arc(22.0, 45.0, 19.0, PI * 1.02, PI * 1.82);
    p.stroke(RED, 3.8, true);
    wheel(&mut p, 22.0, 45.6, 17.4, turn);
    wheel(&mut p, 57.0, 52.4, 10.6, turn);
    p.ink(INK);
    // a bit of hay riding along on top
    for (x, a, len) in [
        (77.0f32, -2.2f32, 6.0f32),
        (79.0, -1.8, 7.0),
        (81.0, -1.4, 6.4),
        (83.0, -1.0, 6.0),
        (84.4, -0.5, 4.6),
    ] {
        p.tuft(x, 30.6, a, len + 0.8, 3.2, 0.15, (0.62, 0.42, 0.14, 1.0));
        p.tuft(x, 30.0, a, len, 2.2, 0.15, (0.97, 0.83, 0.46, 1.0));
    }
    p.soft(26.7, 4.8, 5.0, 3.2, (1.0, 0.7, 0.25, 0.5));
    p.soft(66.0, 37.0, 4.0, 3.2, (1.0, 0.97, 0.7, 0.6));
    p
}

/// A soft grey puff of exhaust.
pub fn puff() -> Painter {
    let mut p = Painter::new(18, 18);
    p.blob(&lumpy(9.0, 9.0, 7.0, 6.0, 10, 0.12, 3));
    p.fill((0.85, 0.86, 0.9, 0.75));
    p.soft(7.0, 7.0, 3.0, 2.5, (1.0, 1.0, 1.0, 0.6));
    p
}
