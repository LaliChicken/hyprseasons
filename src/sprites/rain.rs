//! Rainy-day sprites.

use super::painter::{Painter, linear, rgb};
use crate::util::Rng;
use std::f32::consts::PI;

pub const UMB_R: f32 = 34.0;
pub const UMB_W: f32 = 2.0 * UMB_R + 8.0;
pub const UMB_H: f32 = UMB_R * 0.7 + 54.0;

/// A vertical raindrop streak, head at the bottom (rotated on the GPU).
pub fn streak(length: f32, width: f32, c: [f32; 3], alpha: f32) -> Painter {
    let pad = width + 2.0;
    let (w, h) = ((2.0 * pad).ceil(), (length + 2.0 * pad).ceil());
    let mut p = Painter::new(w as u32, h as u32);
    let x = w / 2.0;
    p.move_to(x, pad);
    p.line_to(x, pad + length);
    // gradient stroke: draw a thin filled quad with a vertical gradient
    p.new_path();
    p.rect(x - width / 2.0, pad, width, length);
    p.fill_shader(linear(
        0.0,
        pad,
        0.0,
        pad + length,
        &[
            (0.0, (c[0], c[1], c[2], 0.0)),
            (1.0, (c[0], c[1], c[2], alpha)),
        ],
    ));
    p.circle(x, pad + length, width / 2.0);
    p.fill((c[0], c[1], c[2], alpha));
    p
}

pub fn ripple(color: [f32; 3]) -> Painter {
    // a full-size ring; scaled down/up and faded on the GPU
    let (w, h) = (44.0, 16.0);
    let mut p = Painter::new(w as u32, h as u32);
    p.ellipse(w / 2.0, h / 2.0, w / 2.0 - 2.0, h / 2.0 - 2.0);
    p.stroke((color[0], color[1], color[2], 0.8), 1.4, false);
    p
}

/// state: sleepy | surprised | lit
pub fn cloud(cw: f32, ch: f32, seed: u64, state: &str) -> Painter {
    let (w, h) = (cw + 12.0, ch + 12.0);
    let mut p = Painter::new(w as u32, h as u32);
    let mut rng = Rng::new(seed);
    let (cx, cy) = (w / 2.0, h / 2.0 + 4.0);
    let puffs = [
        (cx - cw * 0.28, cy + ch * 0.05, ch * 0.32),
        (cx - cw * 0.08, cy - ch * 0.17, ch * 0.42),
        (cx + cw * 0.18, cy - ch * 0.08, ch * 0.36),
        (cx + cw * 0.33, cy + ch * 0.1, ch * 0.26),
    ];
    let lit = state == "lit";
    let top = if lit {
        (1.0, 0.98, 1.0)
    } else {
        (0.80, 0.80, 0.93)
    };
    let bot = if lit {
        (0.93, 0.9, 1.0)
    } else {
        (0.56, 0.57, 0.74)
    };
    let grad = || {
        linear(
            0.0,
            cy - ch * 0.5,
            0.0,
            cy + ch * 0.4,
            &[
                (0.0, (top.0, top.1, top.2, 0.88)),
                (1.0, (bot.0, bot.1, bot.2, 0.88)),
            ],
        )
    };
    // draw all puffs and the rounded bottom as one path so overlaps don't double up
    for (x, y, r) in puffs {
        p.circle(x + rng.normal(0.0, 2.0), y + rng.normal(0.0, 2.0), r);
    }
    let (bw, bh) = (cw * 0.78, ch * 0.36);
    p.new_sub();
    p.move_to(cx - bw / 2.0 + bh / 2.0, cy + ch * 0.32);
    p.arc(
        cx + bw / 2.0 - bh / 2.0,
        cy + ch * 0.32 - bh / 2.0,
        bh / 2.0,
        PI / 2.0,
        3.0 * PI / 2.0 - 2.0 * PI + 2.0 * PI,
    );
    p.arc(
        cx - bw / 2.0 + bh / 2.0,
        cy + ch * 0.32 - bh / 2.0,
        bh / 2.0,
        -PI / 2.0,
        PI / 2.0,
    );
    p.close();
    p.fill_shader(grad());
    let (fx, fy, e) = (cx, cy + ch * 0.02, ch * 0.13);
    let ink = rgb(0.22, 0.2, 0.32);
    let lw = (ch * 0.035).max(1.6);
    if state == "surprised" || lit {
        for s in [-1.0f32, 1.0] {
            p.circle(fx + s * e * 1.4, fy - e * 0.2, e * 0.42);
            p.fill(ink);
        }
        p.circle(fx, fy + e * 0.9, e * 0.38);
        p.stroke(ink, lw, true);
    } else {
        for s in [-1.0f32, 1.0] {
            p.new_sub();
            p.arc(
                fx + s * e * 1.4,
                fy - e * 0.35,
                e * 0.5,
                0.15 * PI,
                0.85 * PI,
            );
            p.stroke(ink, lw, true);
        }
        p.new_sub();
        p.arc(fx, fy + e * 0.45, e * 0.45, 0.2 * PI, 0.8 * PI);
        p.stroke(ink, lw, true);
    }
    for s in [-1.0f32, 1.0] {
        p.ellipse(fx + s * e * 2.5, fy + e * 0.55, e * 0.55, e * 0.33);
        p.fill((1.0, 0.6, 0.75, 0.55));
    }
    p
}

/// state: sit | blink | jump
pub fn frog(state: &str, facing: f32) -> Painter {
    let (w, h) = (34.0, 29.0);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (green, dark, belly) = (
        rgb(0.55, 0.82, 0.52),
        rgb(0.33, 0.6, 0.35),
        rgb(0.85, 0.95, 0.72),
    );
    let base = h - 2.0;
    if state == "jump" {
        p.move_to(10.0, base - 6.0);
        p.line_to(3.0, base);
        p.move_to(24.0, base - 6.0);
        p.line_to(31.0, base);
        p.stroke(dark, 3.0, true);
    } else {
        for x in [8.0, 26.0] {
            p.ellipse(x, base - 1.0, 4.8, 2.4);
            p.fill(dark);
        }
    }
    p.ellipse(17.0, base - 8.0, 11.9, 9.5);
    p.fill(green);
    p.ellipse(17.0, base - 5.0, 7.15, 4.4);
    p.fill(belly);
    for ex in [11.0f32, 23.0] {
        p.circle(ex, base - 17.0, 5.0);
        p.fill(green);
        if state == "blink" {
            p.move_to(ex - 3.0, base - 17.0);
            p.line_to(ex + 3.0, base - 17.0);
            p.stroke(rgb(0.15, 0.2, 0.15), 1.4, true);
        } else {
            p.circle(ex, base - 17.0, 3.4);
            p.fill(rgb(1.0, 1.0, 1.0));
            p.circle(ex + 0.8, base - 17.0, 1.9);
            p.fill(rgb(0.1, 0.1, 0.12));
            p.circle(ex + 1.4, base - 17.8, 0.6);
            p.fill(rgb(1.0, 1.0, 1.0));
        }
    }
    for bx in [9.0, 25.0] {
        p.ellipse(bx, base - 9.0, 2.5, 1.45);
        p.fill((1.0, 0.55, 0.65, 0.7));
    }
    p.new_sub();
    p.arc(17.0, base - 11.0, 3.2, 0.2 * PI, 0.8 * PI);
    p.stroke(rgb(0.2, 0.32, 0.2), 1.1, true);
    p
}

pub fn duck(facing: f32) -> Painter {
    let (w, h) = (42.0, 32.0);
    let mut p = Painter::new(w as u32, h as u32);
    if facing < 0.0 {
        p.flip_x(w);
    }
    let (yellow, shade) = (rgb(1.0, 0.86, 0.3), rgb(0.95, 0.72, 0.18));
    let base = h - 2.0;
    let body = || linear(0.0, base - 18.0, 0.0, base, &[(0.0, yellow), (1.0, shade)]);
    p.ellipse(18.0, base - 8.0, 15.5, 9.0);
    p.fill_shader(body());
    p.move_to(4.0, base - 12.0);
    p.line_to(1.0, base - 18.0);
    p.line_to(9.0, base - 13.0);
    p.close();
    p.fill_shader(body());
    p.circle(28.0, base - 19.0, 8.0);
    p.fill(yellow);
    p.move_to(34.0, base - 20.0);
    p.curve_to(42.0, base - 21.0, 42.0, base - 15.0, 34.0, base - 16.0);
    p.close();
    p.fill(rgb(1.0, 0.5, 0.15));
    p.circle(30.0, base - 21.0, 1.6);
    p.fill(rgb(0.1, 0.1, 0.12));
    p.circle(30.5, base - 21.6, 0.5);
    p.fill(rgb(1.0, 1.0, 1.0));
    p.circle(27.0, base - 16.5, 2.0);
    p.fill((1.0, 0.5, 0.55, 0.6));
    p.new_sub();
    p.arc(15.0, base - 9.0, 6.0, 1.1 * PI, 1.9 * PI);
    p.stroke(shade, 1.6, true);
    p
}

/// Umbrella whose hook sits at (UMB_W/2 - 10, UMB_H - 10).
pub fn umbrella() -> Painter {
    let r = UMB_R;
    let (w, h) = (UMB_W, UMB_H);
    let mut p = Painter::new(w as u32, h as u32);
    let (cx, cy) = (w / 2.0, r * 0.62 + 4.0);
    p.move_to(cx, cy - 2.0);
    p.line_to(cx, h - 12.0);
    p.arc(cx - 5.0, h - 12.0, 5.0, 0.0, PI);
    p.stroke(rgb(0.42, 0.33, 0.5), 2.4, true);
    let cols = [rgb(0.98, 0.76, 0.86), rgb(0.78, 0.8, 1.0)];
    let panels = 6;
    for i in 0..panels {
        let a0 = PI + i as f32 * PI / panels as f32;
        let a1 = a0 + PI / panels as f32;
        p.save();
        p.translate(cx, cy);
        p.scale(1.0, 0.62);
        p.move_to(0.0, 0.0);
        p.arc(0.0, 0.0, r, a0, a1);
        p.close();
        p.restore();
        p.fill(cols[i % 2]);
    }
    for i in 0..panels {
        let x0 = cx - r + i as f32 * 2.0 * r / panels as f32;
        p.new_sub();
        p.arc(x0 + r / panels as f32, cy, r / panels as f32, 0.0, PI);
        p.close();
        p.fill(rgb(0.96, 0.7, 0.82));
    }
    p.circle(cx, cy - r * 0.62 - 1.5, 2.4);
    p.fill(rgb(0.42, 0.33, 0.5));
    p
}
