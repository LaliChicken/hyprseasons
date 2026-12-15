//! A tiny cairo-like drawing API on top of tiny-skia, so sprite painters read
//! like the vector drawings they are.

use std::f32::consts::PI;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point,
    RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

pub type Rgba = (f32, f32, f32, f32);

/// Every cartoon eye is drawn this much bigger than its painter asks for.
pub const EYE_K: f32 = 1.3;

/// Width of the cartoon line art round critters and props, in px.
pub const INK: f32 = 1.3;

/// Thinner line art for critters, which are painted at `SUPERSAMPLE`x and so
/// stay crisp with a lighter line.
pub const INK_SOFT: f32 = 1.05;

/// Critters are painted this many times bigger, then box-filtered down, so
/// their outlines and fine fur and feather strokes come out smooth.
pub const SUPERSAMPLE: u32 = 2;

pub fn rgb(r: f32, g: f32, b: f32) -> Rgba {
    (r, g, b, 1.0)
}

pub fn color(c: Rgba) -> Color {
    Color::from_rgba(
        c.0.clamp(0.0, 1.0),
        c.1.clamp(0.0, 1.0),
        c.2.clamp(0.0, 1.0),
        c.3.clamp(0.0, 1.0),
    )
    .unwrap_or(Color::WHITE)
}

pub struct Painter {
    pub pm: Pixmap,
    t: Transform,
    stack: Vec<Transform>,
    pb: PathBuilder,
    cur: Option<(f32, f32)>,
    /// Device pixels per logical pixel (preview scale × supersampling).
    k: f32,
    /// Supersampling still to be undone by `finish`.
    ss: u32,
    clip: Option<Mask>,
    clip_stack: Vec<Option<Mask>>,
}

pub enum Src {
    Solid(Rgba),
    Shader(Shader<'static>),
}

thread_local! {
    /// Supersampling for `sprite-sheet --scale`, so artists can see sprites up close.
    static PREVIEW: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}

/// Paint every new sprite `k` times bigger (sprite-sheet previews only).
pub fn set_preview_scale(k: f32) {
    PREVIEW.with(|c| c.set(k.max(1.0)));
}

fn preview() -> f32 {
    PREVIEW.with(|c| c.get())
}

impl Painter {
    pub fn new(w: u32, h: u32) -> Painter {
        Self::with_ss(w, h, 1)
    }

    /// A canvas painted at `SUPERSAMPLE`x; `finish` brings it back to `w`×`h`.
    pub fn hires(w: u32, h: u32) -> Painter {
        Self::with_ss(w, h, SUPERSAMPLE)
    }

    fn with_ss(w: u32, h: u32, ss: u32) -> Painter {
        let k = preview() * ss as f32;
        let (pw, ph) = (
            ((w.max(1) as f32) * preview()).round() as u32 * ss,
            ((h.max(1) as f32) * preview()).round() as u32 * ss,
        );
        Painter {
            pm: Pixmap::new(pw, ph).expect("pixmap"),
            t: Transform::from_scale(k, k),
            stack: vec![],
            pb: PathBuilder::new(),
            cur: None,
            k,
            ss,
            clip: None,
            clip_stack: vec![],
        }
    }

    /// Undo supersampling: box-filter the canvas down to its real size. Safe
    /// to call more than once; `Sprites` and the sprite sheet call it.
    pub fn finish(&mut self) {
        let ss = self.ss as usize;
        if ss <= 1 {
            return;
        }
        let (pw, ph) = (self.pm.width() as usize, self.pm.height() as usize);
        let (w, h) = (pw / ss, ph / ss);
        let mut out = Pixmap::new(w.max(1) as u32, h.max(1) as u32).expect("pixmap");
        let src = self.pm.data();
        let n = (ss * ss) as u32;
        let dst = out.data_mut();
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0u32; 4];
                for dy in 0..ss {
                    let row = ((y * ss + dy) * pw + x * ss) * 4;
                    for dx in 0..ss {
                        let i = row + dx * 4;
                        for c in 0..4 {
                            acc[c] += src[i + c] as u32;
                        }
                    }
                }
                let o = (y * w + x) * 4;
                for c in 0..4 {
                    dst[o + c] = ((acc[c] + n / 2) / n) as u8;
                }
            }
        }
        self.pm = out;
        let inv = 1.0 / self.ss as f32;
        self.t = self.t.post_scale(inv, inv);
        self.k *= inv;
        self.ss = 1;
        self.clip = None;
        self.clip_stack.clear();
    }

    // ── clipping ──
    /// Clip every later fill and stroke to the current path (intersected with
    /// any clip already set), until `unclip`.
    pub fn clip(&mut self) {
        let path = self.take_path(false);
        self.clip_stack.push(self.clip.clone());
        let (w, h) = (self.pm.width(), self.pm.height());
        let mut m = Mask::new(w, h).expect("mask");
        if let Some(path) = path {
            m.fill_path(&path, FillRule::Winding, true, Transform::identity());
        }
        if let Some(old) = &self.clip {
            for (a, b) in m.data_mut().iter_mut().zip(old.data()) {
                *a = ((*a as u32 * *b as u32 + 127) / 255) as u8;
            }
        }
        self.clip = Some(m);
    }
    pub fn unclip(&mut self) {
        self.clip = self.clip_stack.pop().flatten();
    }

    // ── transforms ──
    pub fn save(&mut self) {
        self.stack.push(self.t);
    }
    pub fn restore(&mut self) {
        if let Some(t) = self.stack.pop() {
            self.t = t;
        }
    }
    pub fn translate(&mut self, x: f32, y: f32) {
        self.t = self.t.pre_translate(x, y);
    }
    pub fn scale(&mut self, x: f32, y: f32) {
        self.t = self.t.pre_scale(x, y);
    }
    pub fn rotate(&mut self, rad: f32) {
        self.t = self.t.pre_concat(Transform::from_rotate(rad.to_degrees()));
    }
    /// Mirror horizontally inside a box of width `w` (cairo: translate(w,0) scale(-1,1)).
    pub fn flip_x(&mut self, w: f32) {
        self.translate(w, 0.0);
        self.scale(-1.0, 1.0);
    }

    // ── paths (points are transformed when added, like cairo) ──
    fn map(&self, x: f32, y: f32) -> (f32, f32) {
        let mut p = [Point::from_xy(x, y)];
        self.t.map_points(&mut p);
        (p[0].x, p[0].y)
    }
    pub fn move_to(&mut self, x: f32, y: f32) {
        let (dx, dy) = self.map(x, y);
        self.pb.move_to(dx, dy);
        self.cur = Some((x, y));
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        let (dx, dy) = self.map(x, y);
        if self.cur.is_none() {
            self.pb.move_to(dx, dy);
        } else {
            self.pb.line_to(dx, dy);
        }
        self.cur = Some((x, y));
    }
    pub fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b) = self.map(x1, y1);
        let (c, d) = self.map(x2, y2);
        let (e, f) = self.map(x, y);
        if self.cur.is_none() {
            self.pb.move_to(a, b);
        }
        self.pb.cubic_to(a, b, c, d, e, f);
        self.cur = Some((x, y));
    }
    pub fn close(&mut self) {
        self.pb.close();
    }
    /// Cairo-style arc: connects from the current point, angles in radians, clockwise in screen space.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
        let mut a1 = a1;
        while a1 < a0 {
            a1 += 2.0 * PI;
        }
        self.arc_inner(cx, cy, r, a0, a1);
    }
    fn arc_inner(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
        let steps = (((a1 - a0).abs() * r.max(1.0)) / 2.0).clamp(6.0, 96.0) as usize;
        for i in 0..=steps {
            let a = a0 + (a1 - a0) * i as f32 / steps as f32;
            self.line_to(cx + a.cos() * r, cy + a.sin() * r);
        }
    }
    /// A full circle as its own sub-path.
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32) {
        self.new_sub();
        self.arc(cx, cy, r, 0.0, 2.0 * PI);
        self.close();
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        self.new_sub();
        let steps = 48;
        for i in 0..=steps {
            let a = i as f32 / steps as f32 * 2.0 * PI;
            self.line_to(cx + a.cos() * rx, cy + a.sin() * ry);
        }
        self.close();
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.new_sub();
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close();
    }
    pub fn new_sub(&mut self) {
        self.cur = None;
    }
    pub fn new_path(&mut self) {
        self.pb = PathBuilder::new();
        self.cur = None;
    }
    fn take_path(&mut self, keep: bool) -> Option<Path> {
        let pb = if keep {
            self.pb.clone()
        } else {
            std::mem::replace(&mut self.pb, PathBuilder::new())
        };
        if !keep {
            self.cur = None;
        }
        pb.finish()
    }

    // ── painting ──
    fn paint_for(&self, src: &Src) -> Paint<'static> {
        let mut p = Paint {
            anti_alias: true,
            ..Default::default()
        };
        match src {
            Src::Solid(c) => p.set_color(color(*c)),
            Src::Shader(s) => {
                let mut s = s.clone();
                s.transform(self.t); // gradients live in user space, like cairo sources
                p.shader = s;
            }
        }
        p
    }
    pub fn fill_src(&mut self, src: Src, keep: bool) {
        if let Some(path) = self.take_path(keep) {
            let paint = self.paint_for(&src);
            self.pm.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                self.clip.as_ref(),
            );
        }
    }
    pub fn fill(&mut self, c: Rgba) {
        self.fill_src(Src::Solid(c), false);
    }
    /// Cut the path out of what's been painted so far.
    pub fn erase(&mut self) {
        if let Some(path) = self.take_path(false) {
            let mut paint = self.paint_for(&Src::Solid((0.0, 0.0, 0.0, 1.0)));
            paint.blend_mode = tiny_skia::BlendMode::DestinationOut;
            self.pm.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                self.clip.as_ref(),
            );
        }
    }
    pub fn fill_shader(&mut self, s: Shader<'static>) {
        self.fill_src(Src::Shader(s), false);
    }
    pub fn stroke(&mut self, c: Rgba, width: f32, round: bool) {
        self.stroke_src(Src::Solid(c), width, round);
    }
    pub fn stroke_src(&mut self, src: Src, width: f32, round: bool) {
        if let Some(path) = self.take_path(false) {
            let paint = self.paint_for(&src);
            let scale = (self.t.sx * self.t.sy - self.t.kx * self.t.ky)
                .abs()
                .sqrt()
                .max(1e-3);
            let mut st = Stroke {
                width: width * scale,
                ..Default::default()
            };
            if round {
                st.line_cap = tiny_skia::LineCap::Round;
                st.line_join = tiny_skia::LineJoin::Round;
            }
            // points are already transformed
            self.pm.stroke_path(
                &path,
                &paint,
                &st,
                Transform::identity(),
                self.clip.as_ref(),
            );
        }
    }
    pub fn paint_all(&mut self, src: Src) {
        let (w, h) = (self.pm.width() as f32, self.pm.height() as f32);
        let saved = self.t;
        self.t = Transform::identity();
        self.rect(0.0, 0.0, w, h);
        self.fill_src(src, false);
        self.t = saved;
        self.new_path();
    }
}

pub fn stops(s: &[(f32, Rgba)]) -> Vec<GradientStop> {
    s.iter()
        .map(|(p, c)| GradientStop::new(*p, color(*c)))
        .collect()
}

pub fn linear(x0: f32, y0: f32, x1: f32, y1: f32, s: &[(f32, Rgba)]) -> Shader<'static> {
    LinearGradient::new(
        Point::from_xy(x0, y0),
        Point::from_xy(x1, y1),
        stops(s),
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(color(s[0].1)))
}

pub fn radial(
    x0: f32,
    y0: f32,
    r0: f32,
    x1: f32,
    y1: f32,
    r1: f32,
    s: &[(f32, Rgba)],
) -> Shader<'static> {
    RadialGradient::new(
        Point::from_xy(x0, y0),
        r0,
        Point::from_xy(x1, y1),
        r1,
        stops(s),
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(color(s[0].1)))
}

// ───────────────────────────── organic shapes ─────────────────────────────

pub type Pt = (f32, f32);

impl Painter {
    /// Closed smooth curve through `pts` (Catmull-Rom → cubic Béziers).
    pub fn blob(&mut self, pts: &[Pt]) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        self.new_sub();
        self.move_to(pts[0].0, pts[0].1);
        for i in 0..n {
            let p0 = pts[(i + n - 1) % n];
            let p1 = pts[i];
            let p2 = pts[(i + 1) % n];
            let p3 = pts[(i + 2) % n];
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            self.curve_to(c1.0, c1.1, c2.0, c2.1, p2.0, p2.1);
        }
        self.close();
    }

    /// Open smooth curve through `pts`.
    pub fn spline(&mut self, pts: &[Pt]) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        self.new_sub();
        self.move_to(pts[0].0, pts[0].1);
        for i in 0..n - 1 {
            let p0 = pts[i.saturating_sub(1)];
            let p1 = pts[i];
            let p2 = pts[i + 1];
            let p3 = pts[(i + 2).min(n - 1)];
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            self.curve_to(c1.0, c1.1, c2.0, c2.1, p2.0, p2.1);
        }
    }

    /// A stroke that tapers from `w0` to `w1` along a smooth curve (twigs, tails, whiskers).
    pub fn taper(&mut self, pts: &[Pt], w0: f32, w1: f32, c: Rgba) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        // sample the spline densely, then build an outline polygon
        let mut samples = vec![];
        for i in 0..n - 1 {
            let p0 = pts[i.saturating_sub(1)];
            let p1 = pts[i];
            let p2 = pts[i + 1];
            let p3 = pts[(i + 2).min(n - 1)];
            for k in 0..8 {
                let t = k as f32 / 8.0;
                let (t2, t3) = (t * t, t * t * t);
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (-a + c) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                        + (-a + 3.0 * b - 3.0 * c + d) * t3)
                };
                samples.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
            }
        }
        samples.push(pts[n - 1]);
        let m = samples.len();
        let mut left = vec![];
        let mut right = vec![];
        for i in 0..m {
            let a = samples[i.saturating_sub(1)];
            let b = samples[(i + 1).min(m - 1)];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt().max(1e-4);
            let (nx, ny) = (-dy / len, dx / len);
            let w = (w0 + (w1 - w0) * i as f32 / (m - 1) as f32) / 2.0;
            left.push((samples[i].0 + nx * w, samples[i].1 + ny * w));
            right.push((samples[i].0 - nx * w, samples[i].1 - ny * w));
        }
        self.new_sub();
        self.move_to(left[0].0, left[0].1);
        for p in &left[1..] {
            self.line_to(p.0, p.1);
        }
        // round tip
        let e = samples[m - 1];
        self.line_to(e.0, e.1);
        for p in right.iter().rev() {
            self.line_to(p.0, p.1);
        }
        self.close();
        self.fill(c);
        // round start cap
        self.circle(samples[0].0, samples[0].1, w0 / 2.0);
        self.fill(c);
    }

    /// Soft-edged glow / blush / shadow: an ellipse fading to transparent.
    pub fn soft(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        self.save();
        self.translate(cx, cy);
        self.scale(1.0, ry / rx.max(1e-3));
        self.circle(0.0, 0.0, rx);
        self.fill_shader(radial(
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            rx,
            &[
                (0.0, c),
                (0.55, (c.0, c.1, c.2, c.3 * 0.6)),
                (1.0, (c.0, c.1, c.2, 0.0)),
            ],
        ));
        self.restore();
    }

    /// Fill a shape with a flat base colour, a hard cel-shadow away from a
    /// top-left light, a glossy shine and a bold outline. `shape` traces the path.
    pub fn shaded(
        &mut self,
        shape: &dyn Fn(&mut Painter),
        base: Rgba,
        shadow: Rgba,
        outline: Option<(Rgba, f32)>,
        bbox: (f32, f32, f32, f32),
    ) {
        let (x0, y0, x1, y1) = bbox;
        let (w, h) = (x1 - x0, y1 - y0);
        shape(self);
        self.fill(base);
        // cel shadow: a crisp-edged crescent instead of a soft gradient
        let sh = (shadow.0, shadow.1, shadow.2, (shadow.3 * 0.9).min(1.0));
        shape(self);
        self.fill_shader(radial(
            x0 + w * 0.36,
            y0 + h * 0.3,
            0.0,
            x0 + w * 0.4,
            y0 + h * 0.36,
            w.max(h) * 0.82,
            &[
                (0.0, (sh.0, sh.1, sh.2, 0.0)),
                (0.66, (sh.0, sh.1, sh.2, 0.0)),
                (0.69, (sh.0, sh.1, sh.2, sh.3 * 0.75)),
                (1.0, sh),
            ],
        ));
        // shine
        if w > 7.0 && h > 7.0 {
            self.soft(
                x0 + w * 0.32,
                y0 + h * 0.26,
                w * 0.17,
                h * 0.11,
                (1.0, 1.0, 1.0, 0.42),
            );
        }
        if let Some((oc, ow)) = outline {
            shape(self);
            self.stroke(oc, (ow * 1.6).max(1.1), true);
        }
    }

    /// Bold cartoon line art: darken a rim `width` px wide just inside the
    /// sprite's silhouette, in a deep shade of each pixel's own colour. Never
    /// grows the sprite, so anchors and sizes stay put. Call it before adding
    /// soft glows, which shouldn't get a rim.
    pub fn ink(&mut self, width: f32) {
        let width = width * self.k;
        let (w, h) = (self.pm.width() as i32, self.pm.height() as i32);
        let alpha: Vec<f32> = self
            .pm
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|px| px[3] as f32 / 255.0)
            .collect();
        let out = |x: i32, y: i32| {
            x < 0 || y < 0 || x >= w || y >= h || alpha[(y * w + x) as usize] < 0.5
        };
        let r = width.ceil() as i32 + 1;
        let data = self.pm.data_mut();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let a = alpha[i];
                if a < 0.02 {
                    continue;
                }
                let mut d = if a < 0.5 { 0.0f32 } else { f32::MAX };
                if d > 0.0 {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if out(x + dx, y + dy) {
                                d = d.min(((dx * dx + dy * dy) as f32).sqrt());
                            }
                        }
                    }
                }
                let k = (width + 0.5 - d).clamp(0.0, 1.0);
                if k <= 0.0 {
                    continue;
                }
                let px = &mut data[i * 4..i * 4 + 4];
                let c = [
                    px[0] as f32 / 255.0 / a,
                    px[1] as f32 / 255.0 / a,
                    px[2] as f32 / 255.0 / a,
                ];
                let ink = [0.1 + c[0] * 0.22, 0.06 + c[1] * 0.2, 0.13 + c[2] * 0.24];
                for ch in 0..3 {
                    let v = c[ch] + (ink[ch] - c[ch]) * k;
                    px[ch] = (v.clamp(0.0, 1.0) * a * 255.0).round() as u8;
                }
            }
        }
    }

    /// A big sparkly cartoon eye: dark at the top, melting into a warm iris
    /// at the bottom, with a soft lid shadow and bright catch-lights.
    pub fn eye(&mut self, cx: f32, cy: f32, r: f32) {
        self.eye_c(cx, cy, r, IRIS);
    }

    /// `eye` with an iris colour of its own.
    pub fn eye_c(&mut self, cx: f32, cy: f32, r: f32, iris: Rgba) {
        let r = r * EYE_K;
        let dark = (0.06, 0.04, 0.08, 1.0);
        self.ellipse(cx, cy, r * 0.84, r);
        self.fill_shader(linear(
            0.0,
            cy - r,
            0.0,
            cy + r,
            &[
                (0.0, dark),
                (0.42, mix(dark, iris, 0.25)),
                (0.8, iris),
                (1.0, mix(iris, (1.0, 0.95, 0.9, 1.0), 0.35)),
            ],
        ));
        if r > 1.8 {
            // pupil, and the shadow the upper lid casts
            self.ellipse(cx, cy + r * 0.08, r * 0.42, r * 0.56);
            self.fill((0.04, 0.03, 0.06, 0.85));
            self.ellipse(cx, cy, r * 0.84, r);
            self.clip();
            self.soft(cx, cy - r * 0.95, r * 1.0, r * 0.5, (0.02, 0.01, 0.04, 0.6));
            self.unclip();
        }
        self.ellipse(cx + r * 0.24, cy - r * 0.34, r * 0.36, r * 0.4);
        self.fill((1.0, 1.0, 1.0, 1.0));
        self.circle(cx - r * 0.3, cy + r * 0.4, r * 0.16);
        self.fill((1.0, 1.0, 1.0, 0.85));
        if r > 2.4 {
            self.circle(cx + r * 0.44, cy + r * 0.14, r * 0.09);
            self.fill((1.0, 1.0, 1.0, 0.8));
            self.circle(cx - r * 0.4, cy - r * 0.42, r * 0.07);
            self.fill((1.0, 1.0, 1.0, 0.6));
        }
    }

    /// A closed, happy eye (^ shape).
    pub fn eye_closed(&mut self, cx: f32, cy: f32, r: f32, c: Rgba) {
        self.spline(&[
            (cx - r, cy + r * 0.25),
            (cx, cy - r * 0.35),
            (cx + r, cy + r * 0.25),
        ]);
        self.stroke(c, (r * 0.45).max(1.0), true);
    }

    /// A little ":3" mouth: two bumps hanging under (cx, cy).
    pub fn cat_mouth(&mut self, cx: f32, cy: f32, s: f32, c: Rgba) {
        self.spline(&[
            (cx - s * 1.1, cy + s * 0.25),
            (cx - s * 0.55, cy + s * 0.75),
            (cx, cy + s * 0.15),
        ]);
        self.spline(&[
            (cx, cy + s * 0.15),
            (cx + s * 0.55, cy + s * 0.75),
            (cx + s * 1.1, cy + s * 0.25),
        ]);
        self.stroke(c, (s * 0.4).max(0.7), true);
    }

    /// An open, happy mouth (a little "D" with a tongue).
    pub fn open_mouth(&mut self, cx: f32, cy: f32, s: f32) {
        self.new_sub();
        self.move_to(cx - s, cy);
        self.line_to(cx + s, cy);
        self.arc(cx, cy, s, 0.0, PI);
        self.close();
        self.fill((0.42, 0.14, 0.2, 1.0));
        self.ellipse(cx, cy + s * 0.62, s * 0.6, s * 0.32);
        self.fill((1.0, 0.5, 0.58, 1.0));
    }

    /// Soft pink cheek.
    pub fn blush(&mut self, cx: f32, cy: f32, r: f32) {
        self.soft(cx, cy, r * 1.2, r * 0.75, (1.0, 0.42, 0.55, 0.75));
    }
}

// ─────────────────────────── critter helpers ───────────────────────────

/// Default warm plum-brown iris.
pub const IRIS: Rgba = (0.55, 0.32, 0.4, 1.0);

impl Painter {
    /// Soft, painterly shading for critters: a light-to-shade gradient, a
    /// gentle shadow away from a top-left light, a warm bounce light along
    /// the bottom, a rim light and a glossy shine, all kept inside the shape.
    pub fn soft_shaded(
        &mut self,
        shape: &dyn Fn(&mut Painter),
        base: Rgba,
        shade: Rgba,
        outline: Option<(Rgba, f32)>,
        bbox: (f32, f32, f32, f32),
    ) {
        let (x0, y0, x1, y1) = bbox;
        let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
        let deep = mix(base, (shade.0, shade.1, shade.2, 1.0), 0.3);
        shape(self);
        self.fill_shader(linear(
            x0 + w * 0.2,
            y0,
            x1 - w * 0.2,
            y1,
            &[(0.0, lighter(base, 0.18)), (0.5, base), (1.0, deep)],
        ));
        shape(self);
        self.clip();
        shape(self);
        self.fill_shader(radial(
            x0 + w * 0.36,
            y0 + h * 0.3,
            0.0,
            x0 + w * 0.4,
            y0 + h * 0.34,
            w.max(h) * 0.85,
            &[
                (0.0, (shade.0, shade.1, shade.2, 0.0)),
                (0.5, (shade.0, shade.1, shade.2, 0.0)),
                (1.0, (shade.0, shade.1, shade.2, shade.3 * 0.8)),
            ],
        ));
        self.soft(
            x0 + w * 0.55,
            y1 + h * 0.04,
            w * 0.45,
            h * 0.18,
            (1.0, 0.92, 0.8, 0.24),
        );
        if w > 6.0 && h > 6.0 {
            self.soft(
                x0 + w * 0.33,
                y0 + h * 0.24,
                w * 0.2,
                h * 0.12,
                (1.0, 1.0, 1.0, 0.36),
            );
        }
        shape(self);
        self.stroke_src(
            Src::Shader(linear(
                x0,
                y0,
                x0 + w * 0.55,
                y0 + h * 0.55,
                &[(0.0, (1.0, 1.0, 1.0, 0.5)), (1.0, (1.0, 1.0, 1.0, 0.0))],
            )),
            (w.min(h) * 0.09).clamp(0.7, 2.0),
            true,
        );
        self.unclip();
        if let Some((oc, ow)) = outline {
            shape(self);
            self.stroke(oc, ow, true);
        }
    }

    /// A pointed tuft of fur (or a feather tip) growing from (x, y) in
    /// direction `angle`, `len` long and `wid` wide at the root, its tip
    /// curling sideways by `curl` (a fraction of `len`).
    #[allow(clippy::too_many_arguments)]
    pub fn tuft(&mut self, x: f32, y: f32, angle: f32, len: f32, wid: f32, curl: f32, c: Rgba) {
        let (dx, dy) = (angle.cos(), angle.sin());
        let (nx, ny) = (-dy, dx);
        let hw = wid * 0.5;
        let tip = (
            x + dx * len + nx * curl * len,
            y + dy * len + ny * curl * len,
        );
        self.new_sub();
        self.move_to(x - nx * hw, y - ny * hw);
        self.curve_to(
            x + dx * len * 0.5 - nx * hw * 0.9,
            y + dy * len * 0.5 - ny * hw * 0.9,
            tip.0 - dx * len * 0.2,
            tip.1 - dy * len * 0.2,
            tip.0,
            tip.1,
        );
        self.curve_to(
            tip.0 - dx * len * 0.3 + nx * hw * 0.3,
            tip.1 - dy * len * 0.3 + ny * hw * 0.3,
            x + dx * len * 0.4 + nx * hw * 0.9,
            y + dy * len * 0.4 + ny * hw * 0.9,
            x + nx * hw,
            y + ny * hw,
        );
        self.close();
        self.fill(c);
    }

    /// A row of tufts along `pts`, pointing `angle`, alternating long and short.
    pub fn tuft_row(&mut self, pts: &[Pt], angle: f32, len: f32, wid: f32, c: Rgba) {
        for (i, &(x, y)) in pts.iter().enumerate() {
            let k = if i % 2 == 0 { 1.0 } else { 0.7 };
            let a = angle + if i % 2 == 0 { 0.12 } else { -0.1 };
            self.tuft(x, y, a, len * k, wid, 0.15, c);
        }
    }

    /// Fine fur texture: `n` short tapered strands scattered over an ellipse,
    /// all leaning along `angle`. Usually drawn inside a `clip`.
    #[allow(clippy::too_many_arguments)]
    pub fn fur_patch(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        angle: f32,
        n: usize,
        len: f32,
        c: Rgba,
        seed: u64,
    ) {
        let mut rng = crate::util::Rng::new(seed.wrapping_mul(7919).wrapping_add(3));
        let w = (len * 0.22).clamp(0.35, 1.2);
        for _ in 0..n {
            let a = rng.range(0.0, 2.0 * PI);
            let rr = rng.range(0.0, 1.0).sqrt();
            let (x, y) = (cx + a.cos() * rx * rr, cy + a.sin() * ry * rr);
            let ang = angle + rng.range(-0.3, 0.3);
            let l = len * rng.range(0.6, 1.1);
            let bend = rng.range(-0.25, 0.25) * l;
            let (dx, dy) = (ang.cos(), ang.sin());
            self.taper(
                &[
                    (x, y),
                    (x + dx * l * 0.5 - dy * bend, y + dy * l * 0.5 + dx * bend),
                    (x + dx * l, y + dy * l),
                ],
                w,
                0.1,
                c,
            );
        }
    }

    /// Scalloped feather (or scale) marks: little cups along `pts`, each
    /// `r` wide, opening towards `-normal` of the path's left side.
    pub fn scallops(&mut self, pts: &[Pt], r: f32, c: Rgba, width: f32) {
        for i in 0..pts.len() {
            let p = pts[i];
            let a = pts[i.saturating_sub(1)];
            let b = pts[(i + 1).min(pts.len() - 1)];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = (dx * dx + dy * dy).sqrt().max(1e-3);
            let (tx, ty) = (dx / l, dy / l);
            let (nx, ny) = (-ty, tx);
            self.spline(&[
                (p.0 - tx * r, p.1 - ty * r),
                (p.0 + nx * r * 0.8, p.1 + ny * r * 0.8),
                (p.0 + tx * r, p.1 + ty * r),
            ]);
        }
        self.stroke(c, width, true);
    }

    /// A leg from `top` to `foot`, `w` thick, ending in a rounded paw that
    /// points along `dir` (+1 right, -1 left, 0 straight at you) with little
    /// toe lines in `toe`.
    #[allow(clippy::too_many_arguments)]
    pub fn leg(&mut self, top: Pt, foot: Pt, w: f32, c: Rgba, paw: Rgba, toe: Rgba, dir: f32) {
        let mid = ((top.0 + foot.0) * 0.5, (top.1 + foot.1) * 0.5);
        self.taper(&[top, mid, foot], w, w * 0.85, c);
        let (pw, ph) = (w * (0.62 + dir.abs() * 0.12), w * 0.42);
        let px = foot.0 + dir * w * 0.22;
        let py = foot.1 + w * 0.02;
        self.ellipse(px, py, pw, ph);
        self.fill(paw);
        let tw = (w * 0.12).max(0.35);
        if dir.abs() < 0.3 {
            for k in [-1.0f32, 1.0] {
                self.move_to(px + k * pw * 0.33, py + ph * 0.05);
                self.line_to(px + k * pw * 0.3, py + ph * 0.95);
            }
        } else {
            for k in [0.25f32, 0.6] {
                let x = px + dir * pw * k;
                self.move_to(x, py + ph * 0.1);
                self.line_to(x + dir * pw * 0.05, py + ph * 0.95);
            }
        }
        self.stroke(toe, tw, true);
    }

    /// A soft pink paw pad: one main bean and three toe beans.
    pub fn beans(&mut self, cx: f32, cy: f32, r: f32) {
        let pink = (1.0, 0.62, 0.7, 1.0);
        self.ellipse(cx, cy + r * 0.25, r * 0.55, r * 0.42);
        self.fill(pink);
        for k in [-1.0f32, 0.0, 1.0] {
            self.circle(
                cx + k * r * 0.5,
                cy - r * 0.42 + k.abs() * r * 0.12,
                r * 0.22,
            );
            self.fill(pink);
        }
    }

    /// A pointy ear from `l` over `tip` to `r`, with a gradient inner ear and
    /// a wisp of fluff at its base.
    pub fn ear(&mut self, l: Pt, tip: Pt, r: Pt, outer: Rgba, inner: Rgba) {
        let trace = |p: &mut Painter, l: Pt, tip: Pt, r: Pt, bulge: f32| {
            let base = ((l.0 + r.0) * 0.5, (l.1 + r.1) * 0.5);
            let out = |a: Pt| (a.0 + (a.0 - base.0) * bulge, a.1 + (a.1 - base.1) * bulge);
            let ml = out(((l.0 + tip.0) * 0.5, (l.1 + tip.1) * 0.5));
            let mr = out(((r.0 + tip.0) * 0.5, (r.1 + tip.1) * 0.5));
            p.new_sub();
            p.move_to(l.0, l.1);
            p.curve_to(
                ml.0,
                ml.1,
                tip.0 - (tip.0 - ml.0) * 0.4,
                tip.1 - (tip.1 - ml.1) * 0.4,
                tip.0,
                tip.1,
            );
            p.curve_to(
                tip.0 - (tip.0 - mr.0) * 0.4,
                tip.1 - (tip.1 - mr.1) * 0.4,
                mr.0,
                mr.1,
                r.0,
                r.1,
            );
            p.close();
        };
        trace(self, l, tip, r, 0.25);
        self.fill(outer);
        let base = ((l.0 + r.0) * 0.5, (l.1 + r.1) * 0.5);
        let shrink = |a: Pt, k: f32| (base.0 + (a.0 - base.0) * k, base.1 + (a.1 - base.1) * k);
        let (il, it, ir) = (shrink(l, 0.62), shrink(tip, 0.78), shrink(r, 0.62));
        trace(self, il, it, ir, 0.2);
        self.fill_shader(linear(
            it.0,
            it.1,
            base.0,
            base.1,
            &[(0.0, darker(inner, 0.85)), (1.0, lighter(inner, 0.25))],
        ));
        let len = ((tip.0 - base.0).powi(2) + (tip.1 - base.1).powi(2)).sqrt();
        let ang = (tip.1 - base.1).atan2(tip.0 - base.0);
        for k in [-0.18f32, 0.05, 0.22] {
            self.tuft(
                base.0 + (r.0 - l.0) * k,
                base.1 + (r.1 - l.1) * k,
                ang + k,
                len * 0.32,
                len * 0.1,
                0.1,
                lighter(outer, 0.75),
            );
        }
    }

    /// A small rounded nose with a shine.
    pub fn nose(&mut self, cx: f32, cy: f32, s: f32, c: Rgba) {
        self.blob(&[
            (cx - s, cy - s * 0.45),
            (cx, cy - s * 0.6),
            (cx + s, cy - s * 0.45),
            (cx, cy + s * 0.55),
        ]);
        self.fill(c);
        self.ellipse(cx - s * 0.25, cy - s * 0.25, s * 0.35, s * 0.18);
        self.fill((1.0, 1.0, 1.0, 0.65));
    }

    /// Two or three fine whiskers fanning out from (x, y) towards `dir`.
    pub fn whiskers(&mut self, x: f32, y: f32, len: f32, dir: f32, c: Rgba) {
        for k in [-0.22f32, 0.0, 0.2] {
            let a = if dir >= 0.0 { k } else { PI - k };
            self.spline(&[
                (x, y),
                (
                    x + a.cos() * len * 0.55,
                    y + a.sin() * len * 0.55 - len * 0.04,
                ),
                (x + a.cos() * len, y + a.sin() * len + len * 0.05),
            ]);
        }
        self.stroke(c, (len * 0.06).max(0.3), true);
    }
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
        a.3 + (b.3 - a.3) * t,
    )
}

pub fn lighter(c: Rgba, k: f32) -> Rgba {
    let m = mix(c, (1.0, 1.0, 1.0, c.3), k);
    (m.0, m.1, m.2, c.3)
}

/// Points around a lumpy circle (for snowballs, fluffy fur, clouds).
pub fn lumpy(cx: f32, cy: f32, rx: f32, ry: f32, n: usize, amount: f32, seed: u64) -> Vec<Pt> {
    let mut rng = crate::util::Rng::new(seed.wrapping_add(11));
    let ph1 = rng.range(0.0, 6.0);
    let ph2 = rng.range(0.0, 6.0);
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            let k = 1.0
                + amount * (0.6 * (a * 3.0 + ph1).sin() + 0.4 * (a * 5.0 + ph2).sin())
                + rng.range(-amount, amount) * 0.4;
            (cx + a.cos() * rx * k, cy + a.sin() * ry * k)
        })
        .collect()
}

pub fn bbox(pts: &[Pt]) -> (f32, f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in pts {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    (x0, y0, x1, y1)
}

pub fn darker(c: Rgba, k: f32) -> Rgba {
    (c.0 * k, c.1 * k, c.2 * (k + (1.0 - k) * 0.25), c.3)
}
