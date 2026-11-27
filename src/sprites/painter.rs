//! A tiny cairo-like drawing API on top of tiny-skia, so sprite painters read
//! like the vector drawings they are.

use std::f32::consts::PI;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, Path, PathBuilder, Pixmap, Point,
    RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

pub type Rgba = (f32, f32, f32, f32);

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

impl Painter {
    pub fn new(w: u32, h: u32) -> Painter {
        Painter {
            pm: Pixmap::new(w.max(1), h.max(1)).expect("pixmap"),
            t: Transform::identity(),
            stack: vec![],
            pb: PathBuilder::new(),
            cur: None,
        }
    }

    pub fn w(&self) -> f32 {
        self.pm.width() as f32
    }

    pub fn h(&self) -> f32 {
        self.pm.height() as f32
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
    pub fn fill_shader_preserve(&mut self, s: Shader<'static>) {
        self.fill_src(Src::Shader(s), true);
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
            self.pm.stroke_path(&path, &paint, &st, self.t, None);
        }
    }
    pub fn paint_all(&mut self, src: Src) {
        let (w, h) = (self.w(), self.h());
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
