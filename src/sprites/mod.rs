//! Sprite painters plus the texture atlas they're packed into.

pub mod beach;
pub mod country;
pub mod countryfolk;
pub mod dozer;
pub mod leaves;
pub mod night;
pub mod painter;
pub mod rain;
pub mod reef;
pub mod sheet;
pub mod snow;
pub mod spring;
pub mod text;

use painter::Painter;
use std::collections::HashMap;

/// Every critter is painted this much bigger than its original design, so
/// fur, feathers and toes have room to show.
pub const CRITTER_SCALE: f32 = 1.25;

pub const ATLAS_W: u32 = 4096;
pub const ATLAS_H: u32 = 2048;
const PAD: u32 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub uv: [f32; 4],
    /// size in pixels (without padding)
    pub w: f32,
    pub h: f32,
}

pub struct Upload {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

/// Shelf-packed atlas. Sprites are rasterised on first use and uploaded by the renderer.
pub struct Sprites {
    map: HashMap<String, Region>,
    shelf_x: u32,
    shelf_y: u32,
    shelf_h: u32,
    pub uploads: Vec<Upload>,
    pub white: Region,
    pub generation: u64,
}

impl Default for Sprites {
    fn default() -> Self {
        Self::new()
    }
}

impl Sprites {
    pub fn new() -> Sprites {
        let mut s = Sprites {
            map: HashMap::new(),
            shelf_x: 0,
            shelf_y: 0,
            shelf_h: 0,
            uploads: vec![],
            white: Region {
                uv: [0.0; 4],
                w: 1.0,
                h: 1.0,
            },
            generation: 0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.map.clear();
        self.shelf_x = 0;
        self.shelf_y = 0;
        self.shelf_h = 0;
        self.generation += 1;
        let mut white = Painter::new(8, 8);
        white.paint_all(painter::Src::Solid((1.0, 1.0, 1.0, 1.0)));
        let r = self.pack(&white).expect("white texel");
        // sample the very middle so filtering never sees the border
        let (cu, cv) = ((r.uv[0] + r.uv[2]) * 0.5, (r.uv[1] + r.uv[3]) * 0.5);
        self.white = Region {
            uv: [cu, cv, cu, cv],
            w: 1.0,
            h: 1.0,
        };
    }

    fn pack(&mut self, p: &Painter) -> Option<Region> {
        let (w, h) = (p.pm.width(), p.pm.height());
        let (bw, bh) = (w + 2 * PAD, h + 2 * PAD);
        if bw > ATLAS_W || bh > ATLAS_H {
            return None;
        }
        if self.shelf_x + bw > ATLAS_W {
            self.shelf_y += self.shelf_h;
            self.shelf_x = 0;
            self.shelf_h = 0;
        }
        if self.shelf_y + bh > ATLAS_H {
            return None;
        }
        let (x, y) = (self.shelf_x + PAD, self.shelf_y + PAD);
        self.shelf_x += bw;
        self.shelf_h = self.shelf_h.max(bh);
        // upload with a transparent border so neighbours never bleed
        let mut data = vec![0u8; (bw * bh * 4) as usize];
        let src = p.pm.data();
        for row in 0..h {
            let s = (row * w * 4) as usize;
            let d = (((row + PAD) * bw + PAD) * 4) as usize;
            data[d..d + (w * 4) as usize].copy_from_slice(&src[s..s + (w * 4) as usize]);
        }
        self.uploads.push(Upload {
            x: x - PAD,
            y: y - PAD,
            w: bw,
            h: bh,
            data,
        });
        let (aw, ah) = (ATLAS_W as f32, ATLAS_H as f32);
        Some(Region {
            uv: [
                x as f32 / aw,
                y as f32 / ah,
                (x + w) as f32 / aw,
                (y + h) as f32 / ah,
            ],
            w: w as f32,
            h: h as f32,
        })
    }

    /// Get a sprite, painting it the first time it's asked for.
    pub fn get(&mut self, key: &str, paint: impl FnOnce() -> Painter) -> Region {
        if let Some(r) = self.map.get(key) {
            return *r;
        }
        let mut p = paint();
        p.finish();
        let r = match self.pack(&p) {
            Some(r) => r,
            None => {
                log::info!("sprite atlas full, repacking");
                self.reset();
                self.pack(&p).unwrap_or(self.white)
            }
        };
        self.map.insert(key.to_string(), r);
        r
    }
}
