//! Small helpers: a fast deterministic RNG and colour parsing.

use std::f32::consts::TAU;

/// xorshift64* — tiny, fast, good enough for particles.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn from_time() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345);
        Rng::new(t ^ (std::process::id() as u64) << 32)
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in [0, 1).
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }

    /// Integer in [0, n).
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }

    pub fn sign(&mut self) -> f32 {
        if self.f() < 0.5 { -1.0 } else { 1.0 }
    }

    /// Normal distribution (Box–Muller).
    pub fn normal(&mut self, mean: f32, sd: f32) -> f32 {
        let u1 = self.f().max(1e-7);
        let u2 = self.f();
        mean + sd * (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }

    /// Weighted choice of an index.
    pub fn weighted(&mut self, weights: &[f32]) -> usize {
        let total: f32 = weights.iter().sum();
        let mut r = self.f() * total;
        for (i, w) in weights.iter().enumerate() {
            if r < *w {
                return i;
            }
            r -= w;
        }
        weights.len() - 1
    }
}

/// Parse "#rrggbb", "#rrggbbaa" or "rgba(r,g,b,a)" into linear-ish 0..1 floats (sRGB values).
pub fn parse_color(s: &str) -> [f32; 4] {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let v = |i: usize| {
            u8::from_str_radix(hex.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255) as f32 / 255.0
        };
        let a = if hex.len() >= 8 { v(6) } else { 1.0 };
        return [v(0), v(2), v(4), a];
    }
    if let Some(body) = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb(")) {
        let nums: Vec<f32> = body
            .trim_end_matches(')')
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if nums.len() >= 3 {
            let a = nums.get(3).copied().unwrap_or(1.0);
            return [nums[0] / 255.0, nums[1] / 255.0, nums[2] / 255.0, a];
        }
    }
    [1.0, 1.0, 1.0, 1.0]
}

pub fn rgb(s: &str) -> [f32; 3] {
    let c = parse_color(s);
    [c[0], c[1], c[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_ranges() {
        let mut r = Rng::new(7);
        for _ in 0..1000 {
            let v = r.range(-3.0, 5.0);
            assert!((-3.0..5.0).contains(&v));
            assert!(r.below(10) < 10);
        }
    }

    #[test]
    fn colors() {
        assert_eq!(parse_color("#ff0000"), [1.0, 0.0, 0.0, 1.0]);
        let c = parse_color("rgba(255,0,0,0.5)");
        assert!((c[3] - 0.5).abs() < 1e-6);
    }
}
