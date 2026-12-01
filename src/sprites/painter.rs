//! A tiny cairo-like drawing API on top of tiny-skia, so sprite painters read
//! like the vector drawings they are.

use std::f32::consts::PI;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, Path, PathBuilder, Pixmap, Point,
    RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

pub type Rgba = (f32, f32, f32, f32);

/// Every cartoon eye is drawn this much bigger than its painter asks for.
pub const EYE_K: f32 = 1.3;

/// Width of the cartoon line art round critters and props, in px.
pub const INK: f32 = 1.3;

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
        let k = preview();
        Painter {
            pm: Pixmap::new(
                ((w.max(1) as f32) * k).round() as u32,
                ((h.max(1) as f32) * k).round() as u32,
            )
            .expect("pixmap"),
            t: Transform::from_scale(k, k),
            stack: vec![],
            pb: PathBuilder::new(),
            cur: None,
        }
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
                None,
            );
        }
    }
    pub fn fill(&mut self, c: Rgba) {
        self.fill_src(Src::Solid(c), false);
    }
    pub fn fill_shader(&mut self, s: Shader<'static>) {
        self.fill_src(Src::Shader(s), false);
    }
    pub fn stroke(&mut self, c: Rgba, width: f32, round: bool) {
        if let Some(path) = self.take_path(false) {
            let paint = self.paint_for(&Src::Solid(c));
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
            self.pm
                .stroke_path(&path, &paint, &st, Transform::identity(), None); // points are already transformed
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
        let width = width * preview();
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

    /// A big sparkly cartoon eye: dark oval, warm glint at the bottom and
    /// two bright catch-lights.
    pub fn eye(&mut self, cx: f32, cy: f32, r: f32) {
        let r = r * EYE_K;
        self.ellipse(cx, cy, r * 0.84, r);
        self.fill_shader(radial(
            cx,
            cy + r * 0.45,
            0.0,
            cx,
            cy,
            r,
            &[
                (0.0, (0.42, 0.28, 0.36, 1.0)),
                (0.55, (0.13, 0.09, 0.14, 1.0)),
                (1.0, (0.05, 0.04, 0.07, 1.0)),
            ],
        ));
        self.circle(cx + r * 0.26, cy - r * 0.34, r * 0.4);
        self.fill((1.0, 1.0, 1.0, 1.0));
        self.circle(cx - r * 0.3, cy + r * 0.38, r * 0.17);
        self.fill((1.0, 1.0, 1.0, 0.85));
        if r > 2.4 {
            self.circle(cx + r * 0.42, cy + r * 0.12, r * 0.09);
            self.fill((1.0, 1.0, 1.0, 0.8));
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

    /// A stubby cartoon leg: a fat capsule from `top` down to `bottom` at `x`,
    /// with an optional paw (sock) colour on the end.
    pub fn stub(&mut self, x: f32, top: f32, bottom: f32, w: f32, c: Rgba, paw: Option<Rgba>) {
        let r = w / 2.0;
        self.new_sub();
        self.move_to(x - r, top);
        self.line_to(x + r, top);
        self.line_to(x + r, bottom - r);
        self.arc(x, bottom - r, r, 0.0, PI);
        self.close();
        self.fill(c);
        if let Some(pc) = paw {
            self.ellipse(x, bottom - r * 0.75, r * 1.02, r * 0.78);
            self.fill(pc);
        }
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
