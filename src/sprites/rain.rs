//! Rainy-day sprites: puffy clouds, a chubby frog, a glossy rubber duck.

use super::CRITTER_SCALE;
use super::painter::{INK, INK_SOFT};
use super::painter::{Painter, Pt, Rgba, bbox, linear, lumpy, radial, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const S_FROG: f32 = CRITTER_SCALE;
pub const S_DUCK: f32 = CRITTER_SCALE;
pub const UMB_R: f32 = 34.0;
pub const UMB_W: f32 = 2.0 * UMB_R + 8.0;
pub const UMB_H: f32 = UMB_R * 0.7 + 54.0;

/// A vertical raindrop: a fading trail with a little round head at the bottom
/// (rotated on the GPU to follow the wind).
pub fn streak(length: f32, width: f32, c: [f32; 3], alpha: f32) -> Painter {
    let pad = width + 2.0;
    let (w, h) = ((2.0 * pad + 1.0).ceil(), (length + 2.0 * pad).ceil());
    let mut p = Painter::new(w as u32, h as u32);
    let x = w / 2.0;
    let (top, head) = (pad, pad + length);
    p.blob(&[
        (x, top),
        (x + width * 0.5, head - width * 1.4),
        (x + width * 0.62, head - width * 0.2),
        (x, head + width * 0.55),
        (x - width * 0.62, head - width * 0.2),
        (x - width * 0.5, head - width * 1.4),
    ]);
    p.fill_shader(linear(
        0.0,
        top,
        0.0,
        head,
        &[
            (0.0, (c[0], c[1], c[2], 0.0)),
            (0.7, (c[0], c[1], c[2], alpha * 0.55)),
            (1.0, (c[0], c[1], c[2], alpha)),
        ],
    ));
    p.circle(x - width * 0.15, head - width * 0.25, width * 0.22);
    p.fill((1.0, 1.0, 1.0, alpha * 0.8));
    p
}

/// A ring on the water; scaled and faded on the GPU.
pub fn ripple(color: [f32; 3]) -> Painter {
    let (w, h) = (44.0, 16.0);
    let mut p = Painter::new(w as u32, h as u32);
    p.ellipse(w / 2.0, h / 2.0, w / 2.0 - 2.0, h / 2.0 - 2.0);
    p.stroke((color[0], color[1], color[2], 0.75), 1.3, false);
    p.ellipse(w / 2.0, h / 2.0 + 0.4, w / 2.0 - 7.0, h / 2.0 - 4.2);
    p.stroke((color[0], color[1], color[2], 0.3), 0.9, false);
    p
}

/// Outline of a puffy cloud: the outer edge of a few overlapping round puffs
/// sitting on a soft flat base, traced with rays from the centre.
fn cloud_shape(cx: f32, cy: f32, cw: f32, ch: f32, seed: u64) -> Vec<Pt> {
    let mut rng = Rng::new(seed + 5);
    let mut j = |v: f32| v * rng.range(0.92, 1.08);
    // (centre x, centre y, rx, ry)
    let puffs = [
        (cx - cw * 0.27, cy + ch * 0.04, j(ch * 0.3), j(ch * 0.3)),
        (cx - cw * 0.07, cy - ch * 0.15, j(ch * 0.4), j(ch * 0.38)),
        (cx + cw * 0.17, cy - ch * 0.1, j(ch * 0.34), j(ch * 0.33)),
        (cx + cw * 0.33, cy + ch * 0.07, j(ch * 0.25), j(ch * 0.25)),
        (cx, cy + ch * 0.16, cw * 0.44, ch * 0.2),
    ];
    let n = 96;
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            let (dx, dy) = (a.cos(), a.sin());
            let mut best = 0.0f32;
            for &(ex, ey, rx, ry) in &puffs {
                // ray (cx,cy)+t(dx,dy) against the ellipse
                let (ox, oy) = ((cx - ex) / rx, (cy - ey) / ry);
                let (ux, uy) = (dx / rx, dy / ry);
                let qa = ux * ux + uy * uy;
                let qb = 2.0 * (ox * ux + oy * uy);
                let qc = ox * ox + oy * oy - 1.0;
                let disc = qb * qb - 4.0 * qa * qc;
                if disc >= 0.0 {
                    best = best.max((-qb + disc.sqrt()) / (2.0 * qa));
                }
            }
            (cx + dx * best, cy + dy * best)
        })
        .collect()
}

/// state: sleepy | surprised | lit
pub fn cloud(cw: f32, ch: f32, seed: u64, state: &str) -> Painter {
    let (w, h) = (cw + 12.0, ch + 12.0);
    let mut p = Painter::hires(w as u32, h as u32);
    let (cx, cy) = (w / 2.0, h / 2.0 + 4.0);
    let lit = state == "lit";
    let base: Rgba = if lit {
        (1.0, 0.99, 0.96, 0.95)
    } else {
        (0.86, 0.86, 0.96, 0.92)
    };
    let shadow: Rgba = if lit {
        (0.95, 0.88, 0.7, 0.6)
    } else {
        (0.5, 0.5, 0.7, 0.8)
    };
    let line: Rgba = if lit {
        (1.0, 0.92, 0.6, 0.9)
    } else {
        (0.48, 0.48, 0.66, 0.7)
    };
    let pts = cloud_shape(cx, cy, cw, ch, seed);
    let bb = bbox(&pts);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&pts),
        base,
        shadow,
        Some((line, 1.2)),
        bb,
    );
    // soft highlights on the top puffs
    p.soft(
        cx - cw * 0.18,
        cy - ch * 0.3,
        cw * 0.16,
        ch * 0.12,
        (1.0, 1.0, 1.0, 0.7),
    );
    p.soft(
        cx + cw * 0.12,
        cy - ch * 0.36,
        cw * 0.1,
        ch * 0.08,
        (1.0, 1.0, 1.0, 0.5),
    );
    // face
    let (fx, fy, e) = (cx, cy + ch * 0.04, ch * 0.12);
    let ink: Rgba = (0.24, 0.21, 0.34, 1.0);
    if state == "surprised" || lit {
        for s in [-1.0f32, 1.0] {
            p.eye(fx + s * e * 1.5, fy - e * 0.2, e * 0.55);
        }
        p.ellipse(fx, fy + e * 0.95, e * 0.32, e * 0.42);
        p.fill((0.35, 0.2, 0.3, 1.0));
        p.ellipse(fx, fy + e * 1.12, e * 0.18, e * 0.16);
        p.fill((1.0, 0.55, 0.6, 1.0));
    } else {
        // peaceful sleeping eyes and a tiny smile
        for s in [-1.0f32, 1.0] {
            let ex = fx + s * e * 1.5;
            p.spline(&[
                (ex - e * 0.6, fy - e * 0.35),
                (ex, fy + e * 0.05),
                (ex + e * 0.6, fy - e * 0.35),
            ]);
            p.stroke(ink, (ch * 0.03).max(1.4), true);
        }
        p.spline(&[
            (fx - e * 0.35, fy + e * 0.6),
            (fx, fy + e * 0.85),
            (fx + e * 0.35, fy + e * 0.6),
        ]);
        p.stroke(ink, (ch * 0.025).max(1.2), true);
    }
    for s in [-1.0f32, 1.0] {
        p.blush(fx + s * e * 2.6, fy + e * 0.6, e * 0.75);
    }
    p.ink(INK);
    p
}

/// Three round toe pads on the end of a frog's hand or foot.
fn toe_pads(p: &mut Painter, x: f32, y: f32, spread: f32, r: f32, c: Rgba) {
    for k in [-1.0f32, 0.0, 1.0] {
        p.circle(x + k * spread, y - k.abs() * r * 0.3, r);
        p.fill(c);
    }
}

/// state: sit | blink | jump
pub fn frog(state: &str, facing: f32) -> Painter {
    let (w, h) = (34.0, 29.0);
    let mut p = Painter::hires((w * S_FROG) as u32, (h * S_FROG) as u32);
    p.scale(S_FROG, S_FROG);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let green = rgb(0.5, 0.8, 0.44);
    let leg_c = rgb(0.42, 0.7, 0.38);
    let shadow: Rgba = (0.12, 0.4, 0.16, 0.8);
    let line = Some(((0.2, 0.42, 0.22, 0.85), 0.5));
    let toe = rgb(0.62, 0.86, 0.5);
    let base = h - 2.0;
    if state == "jump" {
        for (y, len) in [(base - 6.0, 6.5f32), (base - 3.5, 5.5)] {
            p.taper(
                &[(11.0, y), (7.0, y + 1.5), (11.0 - len, y + 2.5)],
                4.2,
                3.0,
                leg_c,
            );
            // webbed foot
            let fx = 11.0 - len - 0.5;
            p.blob(&[
                (fx + 1.5, y + 1.6),
                (fx - 2.5, y + 1.0),
                (fx - 3.2, y + 3.0),
                (fx - 2.4, y + 4.6),
                (fx + 1.5, y + 4.0),
            ]);
            p.fill(leg_c);
            for k in 0..3 {
                p.circle(fx - 2.9 + k as f32 * 0.2, y + 1.2 + k as f32 * 1.6, 0.8);
                p.fill(toe);
            }
        }
    } else {
        // folded back legs, toes peeking out in front
        for x in [7.0f32, 27.0] {
            let leg = lumpy(x, base - 3.5, 4.6, 3.2, 10, 0.04, x as u64);
            let lb = bbox(&leg);
            p.soft_shaded(&|p: &mut Painter| p.blob(&leg), green, shadow, line, lb);
            p.spline(&[
                (x - 3.0, base - 4.5),
                (x, base - 6.0),
                (x + 3.0, base - 4.5),
            ]);
            p.stroke((0.25, 0.5, 0.25, 0.45), 0.5, true);
            toe_pads(
                &mut p,
                x + if x < 17.0 { -3.4 } else { 3.4 },
                base - 0.4,
                1.2,
                0.8,
                toe,
            );
        }
    }
    // chubby body
    let body: Vec<Pt> = vec![
        (4.5, base - 4.0),
        (6.5, base - 12.0),
        (12.0, base - 16.0),
        (22.0, base - 16.0),
        (27.5, base - 12.0),
        (29.5, base - 4.0),
        (24.0, base + 0.4),
        (10.0, base + 0.4),
    ];
    let bb = bbox(&body);
    p.soft_shaded(&|p: &mut Painter| p.blob(&body), green, shadow, line, bb);
    p.blob(&body);
    p.clip();
    // spots with pale rims, like a little tree frog
    for (x, y, r) in [
        (8.0f32, base - 10.0, 1.5f32),
        (26.0, base - 11.0, 1.3),
        (10.8, base - 13.6, 1.0),
        (23.5, base - 13.8, 0.9),
        (6.5, base - 6.5, 1.0),
    ] {
        p.circle(x, y, r + 0.5);
        p.fill((0.66, 0.9, 0.55, 0.7));
        p.circle(x, y, r);
        p.fill((0.22, 0.5, 0.26, 0.75));
    }
    p.unclip();
    // pale belly with soft throat lines
    let belly = lumpy(17.0, base - 4.6, 7.4, 4.4, 10, 0.02, 1);
    p.blob(&belly);
    p.fill_shader(linear(
        0.0,
        base - 9.0,
        0.0,
        base,
        &[(0.0, (0.94, 0.99, 0.8, 1.0)), (1.0, (0.78, 0.9, 0.6, 1.0))],
    ));
    for k in 0..3 {
        let y = base - 7.5 + k as f32 * 1.4;
        p.spline(&[
            (14.0 + k as f32 * 0.4, y),
            (17.0, y + 0.5),
            (20.0 - k as f32 * 0.4, y),
        ]);
    }
    p.stroke((0.7, 0.82, 0.55, 0.6), 0.4, true);
    // eye bumps with big glossy eyes
    for ex in [11.0f32, 23.0] {
        let bump = lumpy(ex, base - 16.5, 5.0, 4.6, 10, 0.02, ex as u64);
        let bb = bbox(&bump);
        p.soft_shaded(&|p: &mut Painter| p.blob(&bump), green, shadow, line, bb);
        if state == "blink" {
            p.eye_closed(ex, base - 16.5, 2.4, (0.12, 0.2, 0.12, 1.0));
        } else {
            p.circle(ex, base - 16.8, 3.5);
            p.fill(rgb(1.0, 1.0, 0.97));
            p.eye_c(ex + 0.6, base - 16.6, 2.2, (0.55, 0.6, 0.2, 1.0));
        }
    }
    for bx in [8.5f32, 25.5] {
        p.blush(bx, base - 8.5, 2.3);
    }
    // wide happy smile with a dimple at each end
    p.spline(&[(13.0, base - 10.5), (17.0, base - 8.4), (21.0, base - 10.5)]);
    p.stroke((0.18, 0.35, 0.18, 1.0), 0.9, true);
    for (x, d) in [(13.0f32, -0.6f32), (21.0, 0.6)] {
        p.move_to(x, base - 10.5);
        p.line_to(x + d, base - 11.2);
    }
    p.stroke((0.18, 0.35, 0.18, 1.0), 0.6, true);
    // little front hands with round toe pads
    for x in [12.5f32, 21.5] {
        p.taper(&[(x, base - 4.5), (x, base - 1.0)], 2.4, 2.0, leg_c);
        toe_pads(&mut p, x, base - 0.4, 1.0, 0.75, toe);
    }
    p.ink(INK_SOFT);
    // wet shine
    p.soft(13.0, base - 14.5, 2.2, 0.9, (1.0, 1.0, 1.0, 0.75));
    p.soft(24.5, base - 9.0, 1.4, 0.7, (1.0, 1.0, 1.0, 0.5));
    p
}

pub fn duck(facing: f32) -> Painter {
    let (w, h) = (42.0, 32.0);
    let mut p = Painter::hires((w * S_DUCK) as u32, (h * S_DUCK) as u32);
    p.scale(S_DUCK, S_DUCK);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let yellow = rgb(1.0, 0.86, 0.28);
    let shadow: Rgba = (0.9, 0.5, 0.05, 0.8);
    let line = Some(((0.82, 0.5, 0.1, 0.8), 0.5));
    let base = h - 2.0;
    // body with a perky curled tail
    let body: Vec<Pt> = vec![
        (2.5, base - 16.0),
        (5.5, base - 13.5),
        (8.5, base - 11.0),
        (17.0, base - 13.0),
        (27.0, base - 12.0),
        (33.5, base - 8.0),
        (31.0, base - 1.5),
        (18.0, base + 0.3),
        (7.0, base - 2.5),
        (3.5, base - 8.0),
    ];
    let bb = bbox(&body);
    p.soft_shaded(&|p: &mut Painter| p.blob(&body), yellow, shadow, line, bb);
    // head with a little curl on top
    p.tuft(26.0, base - 26.5, -1.9, 3.2, 2.2, -0.45, yellow);
    let head = lumpy(27.0, base - 19.5, 7.8, 7.4, 12, 0.01, 2);
    let hb = bbox(&head);
    p.soft_shaded(&|p: &mut Painter| p.blob(&head), yellow, shadow, line, hb);
    // two-part bill with a nostril and a shine
    let bill: Vec<Pt> = vec![
        (33.0, base - 21.0),
        (38.5, base - 21.8),
        (41.2, base - 19.6),
        (38.5, base - 18.6),
        (33.0, base - 18.4),
    ];
    let bl = bbox(&bill);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&bill),
        rgb(1.0, 0.58, 0.2),
        (0.8, 0.3, 0.05, 0.7),
        Some(((0.75, 0.3, 0.08, 0.8), 0.5)),
        bl,
    );
    let lower: Vec<Pt> = vec![
        (33.2, base - 18.6),
        (38.0, base - 18.8),
        (40.2, base - 18.2),
        (38.0, base - 16.4),
        (33.2, base - 16.8),
    ];
    p.blob(&lower);
    p.fill(rgb(0.95, 0.45, 0.15));
    p.ellipse(36.4, base - 20.2, 0.6, 0.35);
    p.fill((0.6, 0.25, 0.05, 0.7));
    p.ellipse(36.0, base - 21.0, 1.6, 0.4);
    p.fill((1.0, 0.95, 0.8, 0.6));
    p.eye_c(29.5, base - 21.0, 1.7, (0.3, 0.45, 0.8, 1.0));
    p.blush(28.0, base - 16.2, 2.2);
    // wing, moulded with three feather ridges
    let wing: Vec<Pt> = vec![
        (10.0, base - 9.5),
        (16.0, base - 11.5),
        (22.0, base - 9.0),
        (19.0, base - 5.5),
        (12.5, base - 5.5),
        (8.5, base - 6.5),
    ];
    let wb = bbox(&wing);
    p.soft_shaded(
        &|p: &mut Painter| p.blob(&wing),
        rgb(1.0, 0.8, 0.22),
        shadow,
        Some(((0.85, 0.55, 0.1, 0.7), 0.5)),
        wb,
    );
    for k in 0..3 {
        let y = base - 8.8 + k as f32 * 1.2;
        p.spline(&[
            (11.0 + k as f32, y + 0.8),
            (15.5, y),
            (20.0 - k as f32 * 0.8, y + 0.6),
        ]);
    }
    p.stroke((0.88, 0.58, 0.1, 0.6), 0.45, true);
    p.ink(INK_SOFT);
    // shiny rubber highlights
    p.soft(24.0, base - 23.5, 2.6, 1.6, (1.0, 1.0, 1.0, 0.85));
    p.soft(14.0, base - 11.8, 4.5, 1.4, (1.0, 1.0, 0.95, 0.6));
    p.soft(30.0, base - 6.0, 2.0, 1.0, (1.0, 1.0, 0.95, 0.4));
    p
}

/// Umbrella whose hook sits at (UMB_W/2 - 10, UMB_H - 10).
pub fn umbrella() -> Painter {
    let r = UMB_R;
    let (w, h) = (UMB_W, UMB_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, cy) = (w / 2.0, r * 0.62 + 4.0);
    let handle = (0.42, 0.3, 0.48, 1.0);
    // shaft and J hook
    p.taper(
        &[(cx, cy - 2.0), (cx, (cy + h - 12.0) / 2.0), (cx, h - 12.0)],
        2.4,
        2.4,
        handle,
    );
    p.new_sub();
    p.arc(cx - 5.0, h - 12.0, 5.0, 0.0, PI);
    p.stroke(handle, 2.8, true);
    p.circle(cx - 10.0, h - 12.0, 1.6);
    p.fill(handle);
    // canopy: panels between curved ribs ("meridians") from the tip to the rim
    let cols = [(0.99, 0.74, 0.85, 1.0), (0.76, 0.8, 1.0, 1.0)];
    let panels = 6;
    let meridian = |u: f32| -> Vec<(f32, f32)> {
        (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0 * PI / 2.0;
                (cx + u * r * t.sin(), cy - r * 0.62 * t.cos())
            })
            .collect()
    };
    for i in 0..panels {
        let u0 = -1.0 + 2.0 * i as f32 / panels as f32;
        let u1 = -1.0 + 2.0 * (i + 1) as f32 / panels as f32;
        let (m0, m1) = (meridian(u0), meridian(u1));
        p.new_sub();
        p.move_to(m0[0].0, m0[0].1);
        for q in &m0[1..] {
            p.line_to(q.0, q.1);
        }
        let (a0, a1) = (m0[12], m1[12]);
        let dip = 4.0;
        p.curve_to(
            a0.0 + (a1.0 - a0.0) * 0.2,
            a0.1 + dip,
            a0.0 + (a1.0 - a0.0) * 0.8,
            a1.1 + dip,
            a1.0,
            a1.1,
        );
        for q in m1.iter().rev() {
            p.line_to(q.0, q.1);
        }
        p.close();
        let c = cols[i % 2];
        p.fill_shader(radial(
            cx - r * 0.35,
            cy - r * 0.55,
            0.0,
            cx,
            cy - r * 0.15,
            r * 1.15,
            &[
                (0.0, (1.0, 1.0, 1.0, 1.0)),
                (0.3, c),
                (1.0, (c.0 * 0.8, c.1 * 0.78, c.2 * 0.9, 1.0)),
            ],
        ));
    }
    for i in 1..panels {
        let u = -1.0 + 2.0 * i as f32 / panels as f32;
        let m = meridian(u);
        p.spline(&m);
        p.stroke((0.62, 0.52, 0.72, 0.5), 0.8, true);
    }
    // outline of the whole canopy
    p.spline(&meridian(-1.0));
    p.stroke((0.62, 0.5, 0.7, 0.7), 1.0, true);
    p.spline(&meridian(1.0));
    p.stroke((0.62, 0.5, 0.7, 0.7), 1.0, true);
    p.soft(
        cx - r * 0.35,
        cy - r * 0.38,
        r * 0.25,
        r * 0.12,
        (1.0, 1.0, 1.0, 0.55),
    );
    p.circle(cx, cy - r * 0.62 - 2.0, 2.4);
    p.fill(handle);
    p.ink(INK);
    p
}
