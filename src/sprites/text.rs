//! Little outlined words ("oof!", "achoo!", "z") rendered with the bundled font.

use super::painter::Painter;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use tiny_skia::{ColorU8, PremultipliedColorU8};

static FONT: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Bold.ttf");

pub fn word(text: &str, size: f32, fill: (f32, f32, f32)) -> Painter {
    let font = FontRef::try_from_slice(FONT).expect("bundled font");
    let sf = font.as_scaled(PxScale::from(size));
    // lay out on one line
    let mut glyphs = vec![];
    let mut x = 0.0f32;
    let mut prev = None;
    for ch in text.chars() {
        let id = font.glyph_id(ch);
        if let Some(p) = prev {
            x += sf.kern(p, id);
        }
        glyphs
            .push(id.with_scale_and_position(PxScale::from(size), ab_glyph::point(x, sf.ascent())));
        x += sf.h_advance(id);
        prev = Some(id);
    }
    let pad = 4usize;
    let w = x.ceil() as usize + pad * 2;
    let h = (sf.ascent() - sf.descent()).ceil() as usize + pad * 2;
    let mut cov = vec![0.0f32; w * h];
    for g in glyphs {
        if let Some(og) = font.outline_glyph(g) {
            let b = og.px_bounds();
            og.draw(|gx, gy, c| {
                let px = gx as i32 + b.min.x as i32 + pad as i32;
                let py = gy as i32 + b.min.y as i32 + pad as i32;
                if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                    let i = py as usize * w + px as usize;
                    cov[i] = (cov[i] + c).min(1.0);
                }
            });
        }
    }
    // outline: dilate the coverage by ~1.5px
    let mut outline = vec![0.0f32; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut m = 0.0f32;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if dx * dx + dy * dy > 5 {
                        continue;
                    }
                    let (sx, sy) = (x + dx, y + dy);
                    if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                        m = m.max(cov[sy as usize * w + sx as usize]);
                    }
                }
            }
            outline[y as usize * w + x as usize] = m;
        }
    }
    let mut p = Painter::new(w as u32, h as u32);
    let data = p.pm.pixels_mut();
    let ink = (0.2f32, 0.13f32, 0.08f32);
    for i in 0..w * h {
        let f = cov[i];
        let o = outline[i] * 0.8;
        // fill over outline (both straight colours, composite then premultiply)
        let a = f + o * (1.0 - f);
        if a <= 0.0 {
            continue;
        }
        let mix = |fc: f32, oc: f32| (fc * f + oc * o * (1.0 - f)) / a;
        let c = ColorU8::from_rgba(
            (mix(fill.0, ink.0) * 255.0) as u8,
            (mix(fill.1, ink.1) * 255.0) as u8,
            (mix(fill.2, ink.2) * 255.0) as u8,
            (a * 255.0) as u8,
        );
        data[i] = c.premultiply();
    }
    let _ = PremultipliedColorU8::TRANSPARENT;
    p
}
