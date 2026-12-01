//! A cheerful little bulldozer (facing right) and its exhaust puff.

use super::painter::INK;
use super::painter::{Painter, Pt, Rgba, bbox, darker, lumpy};

pub const DOZER_W: f32 = 90.0;
pub const DOZER_H: f32 = 64.0;
/// x of the blade's front edge on the canvas.
pub const BLADE_X: f32 = 85.0;

const YELLOW: Rgba = (1.0, 0.78, 0.22, 1.0);
const YELLOW_SHADOW: Rgba = (0.78, 0.42, 0.05, 0.85);
const STEEL: Rgba = (0.64, 0.67, 0.73, 1.0);
const STEEL_SHADOW: Rgba = (0.3, 0.32, 0.38, 0.85);
const TREAD: Rgba = (0.28, 0.28, 0.33, 1.0);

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
    p.shaded(
        &|p: &mut Painter| p.blob(pts),
        base,
        shadow,
        Some((darker(base, 0.55), line)),
        bb,
    );
}

/// frame 0/1 animates the treads.
pub fn bulldozer(frame: usize) -> Painter {
    let mut p = Painter::new(DOZER_W as u32, DOZER_H as u32);
    // exhaust stack (behind the cab)
    p.rect(47.0, 14.0, 4.5, 20.0);
    p.fill((0.32, 0.32, 0.36, 1.0));
    p.rect(46.0, 12.5, 6.5, 3.0);
    p.fill((0.22, 0.22, 0.26, 1.0));
    // cab
    let cab = rounded(14.0, 7.0, 29.0, 27.0, 6.0);
    shape(&mut p, &cab, YELLOW, YELLOW_SHADOW, 1.0);
    // roof light
    p.soft(28.5, 6.0, 4.0, 3.0, (1.0, 0.55, 0.2, 0.9));
    p.circle(28.5, 6.5, 1.8);
    p.fill((1.0, 0.45, 0.2, 1.0));
    // window with a happy face looking out
    let glass = rounded(18.0, 11.0, 21.0, 13.0, 4.0);
    p.blob(&glass);
    p.fill_shader(super::painter::linear(
        0.0,
        11.0,
        0.0,
        24.0,
        &[(0.0, (0.85, 0.95, 1.0, 1.0)), (1.0, (0.6, 0.78, 0.95, 1.0))],
    ));
    p.blob(&glass);
    p.stroke((0.45, 0.32, 0.1, 0.8), 0.9, true);
    p.eye(24.5, 17.0, 2.1);
    p.eye(32.5, 17.0, 2.1);
    p.blush(22.0, 21.0, 1.6);
    p.blush(35.0, 21.0, 1.6);
    p.spline(&[(26.5, 20.6), (28.5, 22.2), (30.5, 20.6)]);
    p.stroke((0.25, 0.15, 0.1, 0.9), 0.8, true);
    p.soft(21.0, 13.5, 2.5, 1.2, (1.0, 1.0, 1.0, 0.7));
    // engine body
    let body = rounded(5.0, 29.0, 57.0, 18.0, 5.0);
    shape(&mut p, &body, YELLOW, YELLOW_SHADOW, 1.0);
    // grille slats + headlight
    for k in 0..3 {
        let x = 50.0 + k as f32 * 3.2;
        p.move_to(x, 33.0);
        p.line_to(x, 42.0);
    }
    p.stroke((0.6, 0.38, 0.08, 0.7), 1.0, true);
    p.soft(59.0, 34.0, 3.5, 3.0, (1.0, 0.95, 0.6, 0.9));
    p.circle(59.0, 34.0, 1.6);
    p.fill((1.0, 1.0, 0.9, 1.0));
    // arm + blade
    p.taper(
        &[(55.0, 40.0), (66.0, 42.0), (77.0, 45.0)],
        4.5,
        3.2,
        darker(STEEL, 0.7),
    );
    p.taper(
        &[(52.0, 31.0), (64.0, 33.0), (75.0, 36.0)],
        3.0,
        2.4,
        darker(STEEL, 0.7),
    );
    let blade: Vec<Pt> = vec![
        (73.5, 24.0),
        (80.0, 22.6),
        (86.0, 24.0),
        (86.5, 43.0),
        (87.0, 61.5),
        (80.0, 63.0),
        (73.0, 61.5),
        (74.5, 43.0),
    ];
    shape(&mut p, &blade, STEEL, STEEL_SHADOW, 1.0);
    p.spline(&[(79.5, 27.0), (78.5, 44.0), (79.0, 59.0)]);
    p.stroke((1.0, 1.0, 1.0, 0.45), 1.2, true);
    for y in [31.0f32, 52.0] {
        p.circle(76.5, y, 1.0);
        p.fill((0.35, 0.37, 0.42, 1.0));
    }
    // treads
    let tread = rounded(6.0, 46.0, 58.0, 16.5, 8.0);
    shape(&mut p, &tread, TREAD, (0.1, 0.1, 0.12, 0.8), 1.0);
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
        p.fill((0.55, 0.56, 0.62, 1.0));
        p.circle(x, 54.3, r * 0.4);
        p.fill((0.32, 0.32, 0.37, 1.0));
    }
    p.ink(INK);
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
