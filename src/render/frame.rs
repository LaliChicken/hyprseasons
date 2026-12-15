//! What a mode hands to the renderer each frame: sprite instances and pile strips.

use crate::sim::core::{BIN, Pile, Win};
use crate::sprites::Region;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Inst {
    /// Pivot point on screen.
    pub origin: [f32; 2],
    /// Top-left of the quad relative to the pivot (before rotation).
    pub offset: [f32; 2],
    pub size: [f32; 2],
    pub uv: [f32; 4],
    pub rot: f32,
    pub alpha: f32,
    pub tint: [f32; 4],
}

impl Inst {
    /// Sprite with its top-left at (x, y), drawn at (w, h).
    pub fn at(r: &Region, x: f32, y: f32, w: f32, h: f32) -> Inst {
        Inst {
            origin: [x, y],
            offset: [0.0, 0.0],
            size: [w, h],
            uv: r.uv,
            rot: 0.0,
            alpha: 1.0,
            tint: [1.0; 4],
        }
    }
    /// Sprite at natural size, top-left at (x, y).
    pub fn natural(r: &Region, x: f32, y: f32) -> Inst {
        Inst::at(r, x, y, r.w, r.h)
    }
    /// Sprite centred on (cx, cy).
    pub fn centered(r: &Region, cx: f32, cy: f32, w: f32, h: f32) -> Inst {
        Inst {
            origin: [cx, cy],
            offset: [-w / 2.0, -h / 2.0],
            size: [w, h],
            uv: r.uv,
            rot: 0.0,
            alpha: 1.0,
            tint: [1.0; 4],
        }
    }
    #[allow(clippy::too_many_arguments)]
    /// Sprite rotated (radians) around a pivot; offset is the quad's top-left relative to the pivot.
    pub fn pivot(r: &Region, px: f32, py: f32, ox: f32, oy: f32, w: f32, h: f32, rot: f32) -> Inst {
        Inst {
            origin: [px, py],
            offset: [ox, oy],
            size: [w, h],
            uv: r.uv,
            rot,
            alpha: 1.0,
            tint: [1.0; 4],
        }
    }
    pub fn alpha(mut self, a: f32) -> Inst {
        self.alpha = a.clamp(0.0, 1.0);
        self
    }
    pub fn tint(mut self, c: [f32; 4]) -> Inst {
        self.tint = c;
        self
    }
    pub fn flipped(mut self) -> Inst {
        self.uv = [self.uv[2], self.uv[1], self.uv[0], self.uv[3]];
        self
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PileVert {
    pub pos: [f32; 2],
    /// px below the pile surface at this column
    pub depth: f32,
    /// 0 at the top of the tallest column .. 1 at the base (gradient)
    pub grad: f32,
    pub col_top: [f32; 4],
    pub col_bot: [f32; 4],
    /// x: style (0 snow, 1 water, 2 leaves, 3 petals, 4 sand, 5 hay), y: column height, z/w: unused
    pub style: [f32; 4],
}

#[derive(Clone, Copy, PartialEq)]
pub enum PileStyle {
    Snow,
    Water,
    Leaves,
    Petals,
    Sand,
    Hay,
}

#[derive(Default)]
pub struct Frame {
    /// Drawn before the piles.
    pub back: Vec<Inst>,
    pub piles: Vec<PileVert>,
    /// Drawn after the piles.
    pub front: Vec<Inst>,
    /// Litter tile for leaf, petal, sand and hay piles.
    pub litter: Option<Region>,
}

impl Frame {
    pub fn clear(&mut self) {
        self.back.clear();
        self.piles.clear();
        self.front.clear();
    }

    /// An upright sprite with the windows cut out of it, so it seems to pass
    /// behind them even though we draw in front.
    pub fn behind(&mut self, wins: &[Win], inst: Inst) {
        let [w, h] = inst.size;
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let (x, y) = (
            inst.origin[0] + inst.offset[0],
            inst.origin[1] + inst.offset[1],
        );
        // left, top, right, bottom
        let mut parts = vec![[x, y, x + w, y + h]];
        for win in wins {
            let mut next = Vec::with_capacity(parts.len());
            for [l, t, r, b] in parts {
                let (cl, cr) = (l.max(win.left), r.min(win.right));
                let (ct, cb) = (t.max(win.base), b.min(win.bottom));
                if cl >= cr || ct >= cb {
                    next.push([l, t, r, b]);
                    continue;
                }
                next.extend(
                    [
                        [l, t, r, ct],
                        [l, cb, r, b],
                        [l, ct, cl, cb],
                        [cr, ct, r, cb],
                    ]
                    .into_iter()
                    .filter(|p| p[2] - p[0] > 0.01 && p[3] - p[1] > 0.01),
                );
            }
            parts = next;
        }
        let [u0, v0, u1, v1] = inst.uv;
        let (u, v) = (
            |px: f32| u0 + (u1 - u0) * (px - x) / w,
            |py: f32| v0 + (v1 - v0) * (py - y) / h,
        );
        for [l, t, r, b] in parts {
            self.back.push(Inst {
                origin: [l, t],
                offset: [0.0, 0.0],
                size: [r - l, b - t],
                uv: [u(l), v(t), u(r), v(b)],
                rot: 0.0,
                ..inst
            });
        }
    }

    /// Solid rectangle (or a rotated line segment).
    pub fn rect(&mut self, white: &Region, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        self.front.push(
            Inst::at(white, x, y, w, h)
                .tint([c[0], c[1], c[2], 1.0])
                .alpha(c[3]),
        );
    }

    pub fn line(&mut self, white: &Region, a: (f32, f32), b: (f32, f32), width: f32, c: [f32; 4]) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.01 {
            return;
        }
        let rot = dy.atan2(dx);
        self.front.push(
            Inst::pivot(white, a.0, a.1, 0.0, -width / 2.0, len, width, rot)
                .tint([c[0], c[1], c[2], 1.0])
                .alpha(c[3]),
        );
    }

    /// Turn a heightmap into a shaded strip.
    pub fn pile(
        &mut self,
        pile: &Pile,
        left: f32,
        base: f32,
        style: PileStyle,
        top: [f32; 4],
        bot: [f32; 4],
    ) {
        let n = pile.h.len();
        if n < 2 || pile.max() < 0.4 {
            return;
        }
        // smooth for a soft silhouette (leaves get a bumpier edge)
        let kernel: &[f32] = match style {
            PileStyle::Leaves | PileStyle::Petals | PileStyle::Hay => &[1.0, 2.0, 3.0, 2.0, 1.0],
            _ => &[1.0, 2.0, 3.0, 4.0, 3.0, 2.0, 1.0],
        };
        let ksum: f32 = kernel.iter().sum();
        let half = kernel.len() as isize / 2;
        let hs: Vec<f32> = (0..n as isize)
            .map(|i| {
                kernel
                    .iter()
                    .enumerate()
                    .map(|(k, w)| {
                        pile.h[(i + k as isize - half).clamp(0, n as isize - 1) as usize] * w
                    })
                    .sum::<f32>()
                    / ksum
            })
            .collect();
        let hmax = hs.iter().copied().fold(0.0, f32::max).max(0.5);
        let st = match style {
            PileStyle::Snow => 0.0,
            PileStyle::Water => 1.0,
            PileStyle::Leaves => 2.0,
            PileStyle::Petals => 3.0,
            PileStyle::Sand => 4.0,
            PileStyle::Hay => 5.0,
        };
        let bump = |i: usize, h: f32| -> f32 {
            let k = match style {
                PileStyle::Leaves => 1.6,
                PileStyle::Petals => 0.8,
                PileStyle::Hay => 2.2, // strands sticking up
                _ => 0.0,
            };
            if k > 0.0 {
                // deterministic per column so it doesn't shimmer
                let v = ((i as u32).wrapping_mul(2654435761) >> 16) as f32 / 65535.0;
                (v * 2.0 * k - k) * (h / 6.0).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let top_y = base - hmax;
        let vert = |x: f32, y: f32, depth: f32, h: f32| PileVert {
            pos: [x, y],
            depth,
            grad: ((y - top_y) / (hmax + 1.0)).clamp(0.0, 1.0),
            col_top: top,
            col_bot: bot,
            style: [st, h, 0.0, 0.0],
        };
        let mut prev: Option<(f32, f32, f32)> = None; // (x, surface y, h)
        for (i, &h) in hs.iter().enumerate() {
            let x = left + (i as f32 + 0.5) * BIN;
            let sy = base - h + bump(i, h);
            if let Some((px, psy, ph)) = prev
                && (h > 0.05 || ph > 0.05)
            {
                let (a_top, a_bot) = (vert(px, psy, 0.0, ph), vert(px, base + 1.0, ph + 1.0, ph));
                let (b_top, b_bot) = (vert(x, sy, 0.0, h), vert(x, base + 1.0, h + 1.0, h));
                self.piles
                    .extend_from_slice(&[a_top, b_top, a_bot, a_bot, b_top, b_bot]);
            }
            prev = Some((x, sy, h));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behind_cuts_windows_out_and_keeps_the_picture_in_place() {
        let reg = Region {
            uv: [0.0, 0.0, 1.0, 1.0],
            w: 100.0,
            h: 100.0,
        };
        let win = |left: f32, base: f32, right: f32, bottom: f32| Win {
            addr: "w".into(),
            left,
            base,
            width: right - left,
            right,
            bottom,
        };
        let mut f = Frame::default();
        f.behind(
            &[win(20.0, 30.0, 60.0, 70.0)],
            Inst::at(&reg, 0.0, 0.0, 100.0, 100.0),
        );
        let area: f32 = f.back.iter().map(|i| i.size[0] * i.size[1]).sum();
        assert!((area - (10000.0 - 1600.0)).abs() < 0.5, "{area}");
        for i in &f.back {
            // every piece still shows its own bit of the sprite
            assert!((i.uv[0] - i.origin[0] / 100.0).abs() < 1e-4);
            assert!((i.uv[3] - (i.origin[1] + i.size[1]) / 100.0).abs() < 1e-4);
        }
        // fully covered: nothing at all
        f.clear();
        f.behind(
            &[win(-5.0, -5.0, 105.0, 105.0)],
            Inst::at(&reg, 0.0, 0.0, 100.0, 100.0),
        );
        assert!(f.back.is_empty());
    }
}
