//! OpenRGB lighting: a tiny SDK client (protocol v4) and per-season effects,
//! running on their own thread.

use crate::config::{ModeKind, RgbConfig};
use crate::sim::Event;
use crate::util::{Rng, rgb};
use anyhow::{Result, anyhow, bail};
use std::f32::consts::TAU;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const PROTO: u32 = 4;
const RESTORE: &str = "hyprseasons-restore";
/// How long the lights glow along with the whale's song.
const SONG_SECS: f32 = 4.0;

// ───────────────────────────── protocol ─────────────────────────────

pub struct Client {
    sock: TcpStream,
    proto: u32,
    pub list_changed: bool,
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub count: usize,
    pub start: usize,
    pub matrix: Option<(usize, usize, Vec<u32>)>,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub idx: u32,
    pub kind: i32,
    pub name: String,
    pub zones: Vec<Zone>,
    pub leds: usize,
}

impl Client {
    pub fn connect(port: u16) -> Result<Client> {
        let sock = TcpStream::connect_timeout(
            &format!("127.0.0.1:{port}").parse()?,
            Duration::from_secs(2),
        )?;
        sock.set_read_timeout(Some(Duration::from_secs(5)))?;
        sock.set_nodelay(true)?;
        let mut c = Client {
            sock,
            proto: PROTO,
            list_changed: false,
        };
        c.send(0, 50, b"hyprseasons\0")?;
        c.send(0, 40, &PROTO.to_le_bytes())?;
        let v = c.recv(40)?;
        c.proto = PROTO.min(u32::from_le_bytes(v[..4].try_into()?));
        Ok(c)
    }

    fn send(&mut self, dev: u32, pid: u32, data: &[u8]) -> Result<()> {
        let mut pkt = Vec::with_capacity(16 + data.len());
        pkt.extend_from_slice(b"ORGB");
        pkt.extend_from_slice(&dev.to_le_bytes());
        pkt.extend_from_slice(&pid.to_le_bytes());
        pkt.extend_from_slice(&(data.len() as u32).to_le_bytes());
        pkt.extend_from_slice(data);
        self.sock.write_all(&pkt)?;
        Ok(())
    }

    fn read_packet(&mut self) -> Result<(u32, Vec<u8>)> {
        let mut h = [0u8; 16];
        self.sock.read_exact(&mut h)?;
        if &h[..4] != b"ORGB" {
            bail!("bad OpenRGB packet");
        }
        let pid = u32::from_le_bytes(h[8..12].try_into()?);
        let size = u32::from_le_bytes(h[12..16].try_into()?) as usize;
        let mut data = vec![0u8; size];
        self.sock.read_exact(&mut data)?;
        if pid == 100 {
            self.list_changed = true; // DEVICE_LIST_UPDATED
        }
        Ok((pid, data))
    }

    fn recv(&mut self, want: u32) -> Result<Vec<u8>> {
        loop {
            let (pid, data) = self.read_packet()?;
            if pid == want {
                return Ok(data);
            }
        }
    }

    /// Drain unsolicited packets without blocking.
    pub fn poll(&mut self) -> Result<()> {
        self.sock.set_nonblocking(true)?;
        let mut h = [0u8; 1];
        let has = matches!(self.sock.peek(&mut h), Ok(n) if n > 0);
        self.sock.set_nonblocking(false)?;
        if has {
            self.read_packet()?;
        }
        Ok(())
    }

    pub fn count(&mut self) -> Result<u32> {
        self.send(0, 0, &[])?;
        let v = self.recv(0)?;
        Ok(u32::from_le_bytes(v[..4].try_into()?))
    }

    pub fn device(&mut self, idx: u32) -> Result<Device> {
        self.send(idx, 1, &self.proto.to_le_bytes())?;
        let data = self.recv(1)?;
        let mut d = parse_device(&data, self.proto)?;
        d.idx = idx;
        Ok(d)
    }

    pub fn custom_mode(&mut self, idx: u32) -> Result<()> {
        self.send(idx, 1100, &[])
    }

    pub fn update_leds(&mut self, idx: u32, colors: &[[u8; 3]]) -> Result<()> {
        self.send(idx, 1050, &update_leds_packet(colors))
    }

    pub fn save_profile(&mut self, name: &str) -> Result<()> {
        self.send(0, 151, format!("{name}\0").as_bytes())
    }

    pub fn load_profile(&mut self, name: &str) -> Result<()> {
        self.send(0, 152, format!("{name}\0").as_bytes())
    }
}

pub fn update_leds_packet(colors: &[[u8; 3]]) -> Vec<u8> {
    let n = colors.len();
    let mut body = Vec::with_capacity(6 + 4 * n);
    body.extend_from_slice(&((4 + 2 + 4 * n) as u32).to_le_bytes());
    body.extend_from_slice(&(n as u16).to_le_bytes());
    for c in colors {
        body.extend_from_slice(&[c[0], c[1], c[2], 0]);
    }
    body
}

struct Rd<'a> {
    d: &'a [u8],
    o: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let s = self
            .d
            .get(self.o..self.o + n)
            .ok_or(anyhow!("short controller blob"))?;
        self.o += n;
        Ok(s)
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn string(&mut self) -> Result<String> {
        let n = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?)
            .trim_end_matches('\0')
            .to_string())
    }
}

pub fn parse_device(d: &[u8], proto: u32) -> Result<Device> {
    let mut r = Rd { d, o: 4 };
    let kind = r.i32()?;
    let name = r.string()?;
    if proto >= 1 {
        r.string()?; // vendor
    }
    for _ in 0..4 {
        r.string()?; // description, version, serial, location
    }
    let nmodes = r.u16()?;
    r.i32()?; // active mode
    for _ in 0..nmodes {
        r.string()?;
        r.i32()?; // value
        for _ in 0..3 {
            r.u32()?; // flags, speed min/max
        }
        if proto >= 3 {
            r.u32()?;
            r.u32()?;
        }
        for _ in 0..3 {
            r.u32()?; // colors min/max, speed
        }
        if proto >= 3 {
            r.u32()?;
        }
        r.u32()?; // direction
        r.u32()?; // color mode
        let ncol = r.u16()? as usize;
        r.take(4 * ncol)?;
    }
    let nz = r.u16()?;
    let mut zones = vec![];
    let mut start = 0;
    for _ in 0..nz {
        r.string()?; // zone name
        r.i32()?;
        r.u32()?;
        r.u32()?;
        let count = r.u32()? as usize;
        let mlen = r.u16()?;
        let matrix = if mlen > 0 {
            let h = r.u32()? as usize;
            let w = r.u32()? as usize;
            let mut m = Vec::with_capacity(h * w);
            for _ in 0..h * w {
                m.push(r.u32()?);
            }
            Some((h, w, m))
        } else {
            None
        };
        if proto >= 4 {
            let nseg = r.u16()?;
            for _ in 0..nseg {
                r.string()?;
                r.i32()?;
                r.u32()?;
                r.u32()?;
            }
        }
        zones.push(Zone {
            count,
            start,
            matrix,
        });
        start += count;
    }
    let leds = r.u16()? as usize;
    Ok(Device {
        idx: 0,
        kind,
        name,
        zones,
        leds,
    })
}

// ───────────────────────────── effects ─────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Fx {
    Snow,
    Rain,
    Leaves,
    Spring,
    Night,
    Beach,
    Reef,
    Country,
}

struct Flake {
    x: f32,
    y: f32,
    speed: f32,
    color: usize,
}

pub struct ZoneFx {
    n: usize,
    start: usize,
    matrix: Option<(usize, usize, Vec<u32>)>,
    reverse: bool,
    fx: Fx,
    fairy: bool,
    flakes: Vec<Flake>,
    tw: Vec<f32>,
    phase: Vec<f32>,
    pile: Vec<f32>,
    pile_col: Vec<usize>,
    ripples: Vec<(f32, f32)>,
    /// Per-LED accent colour (for multicoloured effects).
    pub colors: Option<Vec<[f32; 3]>>,
}

pub fn fairy_level(i: usize, t: f64) -> f32 {
    crate::sim::snow::fairy_level(i, t)
}

impl ZoneFx {
    fn new(z: &Zone, reverse: bool, fx: Fx, fairy: bool, rng: &mut Rng) -> ZoneFx {
        let w = z.matrix.as_ref().map_or(0, |m| m.1);
        ZoneFx {
            n: z.count,
            start: z.start,
            matrix: z.matrix.clone(),
            reverse,
            fx,
            fairy,
            flakes: vec![],
            tw: vec![0.0; z.count],
            phase: (0..z.count)
                .map(|_| rng.range(0.0, std::f32::consts::TAU))
                .collect(),
            pile: vec![0.0; w],
            pile_col: vec![0; w],
            ripples: vec![],
            colors: None,
        }
    }

    /// Per-LED intensity 0..1 for this zone.
    fn step(
        &mut self,
        dt: f32,
        t: f32,
        wall: f64,
        palette: &[[f32; 3]],
        rng: &mut Rng,
    ) -> Vec<f32> {
        let n = self.n;
        if self.fx == Fx::Night {
            return self.fireflies(dt, t, rng);
        }
        if self.fx == Fx::Beach {
            return self.swell(dt, t, palette, rng);
        }
        if self.fx == Fx::Reef {
            return self.reef(dt, t, palette, rng);
        }
        if self.fx == Fx::Country {
            return self.wheat(dt, t, palette, rng);
        }
        let mut out = vec![0.0f32; n];
        // leaves and petals are multicoloured and pile up gently
        let leaves = matches!(self.fx, Fx::Leaves | Fx::Spring);
        let rain = self.fx == Fx::Rain;
        if let Some((hgt, wid, mp)) = self.matrix.clone() {
            let rate = match self.fx {
                Fx::Leaves => 0.07,
                Fx::Spring => 0.09,
                Fx::Rain => 0.45,
                Fx::Snow | Fx::Night | Fx::Beach | Fx::Reef | Fx::Country => 0.12,
            };
            if rng.chance(dt * wid as f32 * rate) {
                let speed = match self.fx {
                    Fx::Leaves => rng.range(1.0, 2.0),
                    Fx::Spring => rng.range(0.8, 1.6),
                    Fx::Rain => rng.range(8.0, 13.0),
                    Fx::Snow | Fx::Night | Fx::Beach | Fx::Reef | Fx::Country => {
                        rng.range(2.0, 4.0)
                    }
                };
                let color = rng.below(palette.len().max(1));
                self.flakes.push(Flake {
                    x: rng.range(0.0, wid as f32),
                    y: -0.5,
                    speed,
                    color,
                });
            }
            let mut grid = vec![0.0f32; hgt * wid];
            let mut gcol = vec![0usize; hgt * wid];
            let mut keep = vec![];
            for mut f in std::mem::take(&mut self.flakes) {
                f.y += f.speed * dt;
                if leaves {
                    f.x += (t * 1.7 + f.speed * 7.0).sin() * 1.2 * dt;
                } else if !rain {
                    f.x += (t * 1.3 + f.speed * 5.0).sin() * 0.4 * dt;
                }
                let col = (f.x.max(0.0) as usize) % wid;
                if f.y >= (hgt - 1) as f32 {
                    if rain {
                        self.ripples.push((col as f32, 0.0));
                    } else {
                        self.pile[col] =
                            (self.pile[col] + if leaves { 0.35 } else { 0.2 }).min(1.0);
                        self.pile_col[col] = f.color;
                    }
                    continue;
                }
                let row = f.y.max(0.0) as usize;
                let frac = f.y - row as f32;
                grid[row * wid + col] = grid[row * wid + col].max(1.0 - frac * 0.6);
                gcol[row * wid + col] = f.color;
                if row + 1 < hgt {
                    grid[(row + 1) * wid + col] = grid[(row + 1) * wid + col].max(frac);
                    gcol[(row + 1) * wid + col] = f.color;
                }
                keep.push(f);
            }
            self.flakes = keep;
            let last = (hgt - 1) * wid;
            if rain {
                let mut live = vec![];
                for (c, mut age) in std::mem::take(&mut self.ripples) {
                    age += dt;
                    if age < 0.45 {
                        for x in 0..wid {
                            let ring = (-(((x as f32 - c).abs() - age * 9.0).powi(2)) / 0.6).exp()
                                * (1.0 - age / 0.45);
                            grid[last + x] = grid[last + x].max(ring);
                        }
                        live.push((c, age));
                    }
                }
                let extra = live.len().saturating_sub(20);
                self.ripples = live.split_off(extra);
            } else {
                for x in 0..wid {
                    self.pile[x] = (self.pile[x] - dt * 0.015).max(0.0);
                    if self.pile[x] * 0.85 >= grid[last + x] {
                        grid[last + x] = self.pile[x] * 0.85;
                        gcol[last + x] = self.pile_col[x];
                    }
                }
            }
            let mut cols = vec![palette.first().copied().unwrap_or([1.0; 3]); n];
            for (k, &led) in mp.iter().enumerate() {
                let led = led as usize;
                if led < n && grid[k] > out[led] {
                    out[led] = grid[k];
                    cols[led] = palette.get(gcol[k]).copied().unwrap_or(cols[led]);
                }
            }
            self.colors = leaves.then_some(cols);
        } else if n >= 4 {
            let (rate, lo, hi, width) = match self.fx {
                Fx::Spring => (
                    (n as f32 * 0.03).max(0.4),
                    n as f32 / 6.0,
                    n as f32 / 3.5,
                    1.5,
                ),
                Fx::Leaves => (
                    (n as f32 * 0.025).max(0.35),
                    n as f32 / 5.0,
                    n as f32 / 3.0,
                    1.8,
                ),
                Fx::Rain => (
                    (n as f32 * 0.12).max(1.5),
                    n as f32 / 0.7,
                    n as f32 / 0.4,
                    0.5,
                ),
                Fx::Snow | Fx::Night | Fx::Beach | Fx::Reef | Fx::Country => (
                    (n as f32 * 0.05).max(0.6),
                    n as f32 / 3.5,
                    n as f32 / 1.8,
                    1.2,
                ),
            };
            if rng.chance(dt * rate) {
                let color = rng.below(palette.len().max(1));
                self.flakes.push(Flake {
                    x: 0.0,
                    y: -1.0,
                    speed: rng.range(lo, hi),
                    color,
                });
            }
            let mut cols = vec![palette.first().copied().unwrap_or([1.0; 3]); n];
            self.flakes.retain_mut(|f| {
                f.y += f.speed * dt;
                if f.y > n as f32 + 1.0 {
                    return false;
                }
                for (i, o) in out.iter_mut().enumerate() {
                    let blob = (-((i as f32 - f.y).powi(2)) / width).exp();
                    if blob > *o {
                        *o = blob;
                        cols[i] = palette.get(f.color).copied().unwrap_or(cols[i]);
                    }
                }
                true
            });
            if self.reverse {
                out.reverse();
                cols.reverse();
            }
            self.colors = leaves.then_some(cols);
        } else {
            if self.fx == Fx::Spring && self.fairy {
                // paper lanterns, glowing in time with the ones on screen
                let ids: Vec<usize> = (0..n).map(|k| self.start + k).collect();
                let lc = crate::sprites::spring::LANTERNS;
                self.colors = Some(
                    ids.iter()
                        .map(|i| {
                            let c = lc[i % lc.len()];
                            [c.0, c.1, c.2]
                        })
                        .collect(),
                );
                return ids
                    .iter()
                    .map(|&i| crate::sim::spring::lantern_level(i, wall))
                    .collect();
            }
            if self.fx == Fx::Snow && self.fairy {
                // fairy lights, twinkling in sync with the ones on screen
                let ids: Vec<usize> = (0..n).map(|k| self.start + k).collect();
                let fc = crate::sprites::snow::FAIRY;
                self.colors = Some(
                    ids.iter()
                        .map(|i| {
                            let c = fc[i % fc.len()];
                            [c.0, c.1, c.2]
                        })
                        .collect(),
                );
                return ids.iter().map(|&i| fairy_level(i, wall)).collect();
            }
            if leaves {
                self.colors = Some(vec![palette.get(1).copied().unwrap_or([1.0, 0.8, 0.3]); n]);
            }
            for k in 0..n {
                if rng.chance(dt * if rain { 0.6 } else { 0.25 }) {
                    self.tw[k] = if rain { 0.8 } else { 1.0 };
                }
                self.tw[k] *= 1.0 - if rain { 3.5 } else { 2.0 } * dt;
                out[k] = self.tw[k];
            }
        }
        for (k, o) in out.iter_mut().enumerate() {
            *o = (*o + 0.06 * ((t * 0.8 + self.phase[k]).sin() * 0.5 + 0.5)).clamp(0.0, 1.0);
        }
        out
    }
}

impl ZoneFx {
    /// Summer night: fireflies blink on and off, drifting a little while lit.
    /// `flakes` hold them: x/y position, `speed` is age (s), `color` a seed.
    fn fireflies(&mut self, dt: f32, t: f32, rng: &mut Rng) -> Vec<f32> {
        const LIFE: f32 = 1.3;
        let n = self.n;
        let mut out = vec![0.03f32; n];
        let blink = |age: f32| (age / LIFE * std::f32::consts::PI).sin().max(0.0).powi(2);
        let (hgt, wid, mp) = match self.matrix.clone() {
            Some(m) => m,
            None => (1, n, (0..n as u32).collect()),
        };
        let cells = hgt * wid;
        let want = if n < 4 {
            n as f32 * 0.35
        } else {
            (cells as f32 / 10.0).max(1.0)
        };
        if (self.flakes.len() as f32) < want && rng.chance(dt * want.max(0.3) * 0.9) {
            self.flakes.push(Flake {
                x: rng.range(0.0, wid as f32),
                y: rng.range(0.0, hgt as f32),
                speed: 0.0,
                color: rng.below(1000),
            });
        }
        let mut grid = vec![0.0f32; cells];
        self.flakes.retain_mut(|f| {
            f.speed += dt;
            if f.speed > LIFE {
                return false;
            }
            let seed = f.color as f32;
            f.x = (f.x + (t * 0.9 + seed).sin() * 0.6 * dt).clamp(0.0, wid as f32 - 0.01);
            f.y = (f.y + (t * 0.7 + seed * 1.7).cos() * 0.4 * dt).clamp(0.0, hgt as f32 - 0.01);
            let b = blink(f.speed);
            for (k, g) in grid.iter_mut().enumerate() {
                let (gx, gy) = ((k % wid) as f32 + 0.5, (k / wid) as f32 + 0.5);
                let d2 = (gx - f.x).powi(2) + (gy - f.y).powi(2);
                if d2 < 4.0 {
                    *g = g.max(b * (-d2 / 0.7).exp());
                }
            }
            true
        });
        for (k, &led) in mp.iter().enumerate() {
            let led = led as usize;
            if led < n && k < cells {
                out[led] = out[led].max(grid[k]);
            }
        }
        if self.reverse && self.matrix.is_none() {
            out.reverse();
        }
        self.colors = None;
        out
    }
}

impl ZoneFx {
    /// Coastal summer: a slow sea swell rolls along the LEDs, white foam
    /// riding its crests, with the odd golden sun glint. `palette` is
    /// [sea, foam, glint].
    fn swell(&mut self, dt: f32, t: f32, palette: &[[f32; 3]], rng: &mut Rng) -> Vec<f32> {
        let n = self.n;
        let pick = |i: usize| palette.get(i).copied().unwrap_or([1.0; 3]);
        let (sea, foam, glint) = (pick(0), pick(1), pick(2));
        let mut out = vec![0.0f32; n];
        let mut cols = vec![sea; n];
        if n < 4 {
            // single LEDs breathe in sea colours
            for k in 0..n {
                let b = (t * 0.6 + self.phase[k]).sin() * 0.5 + 0.5;
                out[k] = 0.35 + 0.45 * b;
                let c = b.powi(6);
                for ch in 0..3 {
                    cols[k][ch] = sea[ch] + (foam[ch] - sea[ch]) * c;
                }
            }
            self.colors = Some(cols);
            return out;
        }
        // where each LED sits along the swell
        let pos: Vec<(usize, f32)> = match &self.matrix {
            Some((hgt, wid, mp)) => mp
                .iter()
                .enumerate()
                .filter(|&(_, &led)| (led as usize) < n)
                .map(|(k, &led)| {
                    let (x, y) = (k % wid, k / wid);
                    (
                        led as usize,
                        x as f32 / *wid as f32 + y as f32 / (*hgt).max(1) as f32 * 0.15,
                    )
                })
                .collect(),
            None => (0..n)
                .map(|k| {
                    let k2 = if self.reverse { n - 1 - k } else { k };
                    (k2, k as f32 / n as f32)
                })
                .collect(),
        };
        for tw in self.tw.iter_mut() {
            if rng.chance(dt * 0.08) {
                *tw = 1.0;
            }
            *tw *= 1.0 - 2.5 * dt;
        }
        for (led, u) in pos {
            let s = (TAU * (u * 1.3 - t * 0.16) + 0.6 * (TAU * (u * 2.7 + t * 0.07)).sin()).sin()
                * 0.5
                + 0.5;
            let crest = ((s - 0.82) / 0.18).clamp(0.0, 1.0).powi(2);
            let mut level = 0.3 + 0.5 * s;
            let mut c = [0.0; 3];
            for ch in 0..3 {
                c[ch] = sea[ch] + (foam[ch] - sea[ch]) * crest;
            }
            let g = self.tw[led];
            if g > crest {
                level = level.max(g);
                for ch in 0..3 {
                    c[ch] = c[ch] + (glint[ch] - c[ch]) * g;
                }
            }
            if level > out[led] {
                out[led] = level.clamp(0.0, 1.0);
                cols[led] = c;
            }
        }
        self.colors = Some(cols);
        out
    }
}

impl ZoneFx {
    /// Summer countryside: a wheat field in the breeze. Waves of wind turn it
    /// from green to gold and back, and dandelion fluff twinkles over it.
    /// `palette` is [green, gold, fluff].
    fn wheat(&mut self, dt: f32, t: f32, palette: &[[f32; 3]], rng: &mut Rng) -> Vec<f32> {
        let n = self.n;
        let pick = |i: usize| palette.get(i).copied().unwrap_or([1.0; 3]);
        let (green, gold) = (pick(0), pick(1));
        let fluff = palette.last().copied().unwrap_or([1.0; 3]);
        let mix =
            |a: [f32; 3], b: [f32; 3], k: f32| [0, 1, 2].map(|ch| a[ch] + (b[ch] - a[ch]) * k);
        let mut out = vec![0.0f32; n];
        let mut cols = vec![green; n];
        for tw in self.tw.iter_mut() {
            if rng.chance(dt * 0.07) {
                *tw = 1.0;
            }
            *tw *= (1.0 - 2.2 * dt).max(0.0);
        }
        let (hgt, wid, mp) = match self.matrix.clone() {
            Some(m) => m,
            None => (1, n, (0..n as u32).collect()),
        };
        for (k, &led) in mp.iter().enumerate() {
            let led = led as usize;
            if led >= n {
                continue;
            }
            let (x, y) = ((k % wid) as f32 + 0.5, (k / wid) as f32 + 0.5);
            let u = if n < 4 {
                self.phase[led] / TAU // single LEDs each stand somewhere in the field
            } else {
                x / wid as f32 - y / hgt as f32 * 0.12 // the wind bends the rows
            };
            let sway = (TAU * (u * 1.5 - t * 0.14)).sin() * 0.65
                + (TAU * (u * 3.2 - t * 0.23) + 1.3).sin() * 0.35;
            let ripe = (sway * 0.5 + 0.5).clamp(0.0, 1.0);
            let k = ripe * ripe * (3.0 - 2.0 * ripe);
            let tw = self.tw[led];
            out[led] = (0.42 + 0.45 * k).max(tw).clamp(0.0, 1.0);
            cols[led] = mix(mix(green, gold, k), fluff, tw);
        }
        if self.reverse && self.matrix.is_none() {
            out.reverse();
            cols.reverse();
        }
        self.colors = Some(cols);
        out
    }
}

impl ZoneFx {
    /// Coral kingdom: rippling lagoon light with drifting patches of coral
    /// colour, and bubbles rising through it. `palette` is the water first,
    /// then the corals, and the bubbles last.
    fn reef(&mut self, dt: f32, t: f32, palette: &[[f32; 3]], rng: &mut Rng) -> Vec<f32> {
        let n = self.n;
        let water = palette.first().copied().unwrap_or([0.2, 0.75, 0.95]);
        let bubble = palette.last().copied().unwrap_or([1.0; 3]);
        let corals = palette.get(1..palette.len().max(2) - 1).unwrap_or(&[]);
        let mix =
            |a: [f32; 3], b: [f32; 3], k: f32| [0, 1, 2].map(|ch| a[ch] + (b[ch] - a[ch]) * k);
        // the light at (u along, v up) for this moment
        let at = |u: f32, v: f32| -> (f32, [f32; 3]) {
            let caustic = ((TAU * (u * 2.1 + t * 0.09)).sin()
                + (TAU * (u * 3.4 - v * 0.8 - t * 0.13)).sin())
                * 0.25
                + 0.5;
            let mut c = water;
            for (k, &col) in corals.iter().enumerate() {
                let drift = TAU * (u * 0.8 + t * 0.025 + k as f32 / corals.len() as f32);
                c = mix(c, col, ((drift.sin() - 0.35) / 0.65).clamp(0.0, 1.0) * 0.9);
            }
            (0.35 + 0.5 * caustic, c)
        };
        let (hgt, wid, mp) = match self.matrix.clone() {
            Some(m) => m,
            // a strip is a single column the bubbles climb
            None => (n, 1, (0..n as u32).collect()),
        };
        let mut out = vec![0.0f32; n];
        let mut cols = vec![water; n];
        if n >= 4 && rng.chance(dt * (0.35 + wid as f32 * 0.12)) && self.flakes.len() < 24 {
            self.flakes.push(Flake {
                x: rng.range(0.0, wid as f32),
                y: hgt as f32,
                speed: rng.range(0.16, 0.3) * hgt as f32,
                color: 0,
            });
        }
        self.flakes.retain_mut(|f| {
            f.y -= f.speed * dt;
            f.y > -1.0
        });
        for (k, &led) in mp.iter().enumerate() {
            let led = led as usize;
            if led >= n {
                continue;
            }
            let (x, y) = ((k % wid) as f32 + 0.5, (k / wid) as f32 + 0.5);
            let (u, v) = if wid == 1 {
                (
                    y / hgt as f32 + self.phase[led] * if n < 4 { 0.16 } else { 0.0 },
                    0.0,
                )
            } else {
                (x / wid as f32, y / hgt as f32)
            };
            let (mut level, mut c) = at(u, v);
            for f in &self.flakes {
                let d2 = if wid == 1 {
                    (y - f.y).powi(2)
                } else {
                    (x - f.x).powi(2) + (y - f.y).powi(2)
                };
                let b = (-d2 / 0.6).exp();
                if b > 0.02 {
                    level = level.max(b);
                    c = mix(c, bubble, b);
                }
            }
            out[led] = level.clamp(0.0, 1.0);
            cols[led] = c;
        }
        if self.reverse && self.matrix.is_none() {
            out.reverse();
            cols.reverse();
        }
        self.colors = Some(cols);
        out
    }
}

// ───────────────────────────── thread ─────────────────────────────

pub enum Msg {
    Event(Event),
    Stop,
}

/// One worker thread per server: OpenRGB itself, plus any `extra_servers`
/// (other programs speaking the OpenRGB SDK, like OpenLinkHub).
pub struct RgbHandle {
    workers: Vec<(Sender<Msg>, Option<JoinHandle<()>>)>,
}

impl RgbHandle {
    pub fn start(cfg: RgbConfig, mode: ModeKind) -> RgbHandle {
        let mut ports = vec![(cfg.port, false)];
        ports.extend(
            cfg.extra_servers
                .iter()
                .filter(|&&p| p != cfg.port)
                .map(|&p| (p, true)),
        );
        let workers = ports
            .into_iter()
            .map(|(port, extra)| {
                let (tx, rx) = std::sync::mpsc::channel();
                let cfg = cfg.clone();
                let join = std::thread::Builder::new()
                    .name(format!("hyprseasons-rgb-{port}"))
                    .spawn(move || {
                        let mut w = Worker {
                            cfg,
                            mode,
                            rx,
                            port,
                            extra,
                            server: None,
                            client: None,
                        };
                        if let Err(e) = w.run() {
                            log::warn!("rgb (port {port}): {e:#}");
                        }
                        w.restore();
                    })
                    .ok();
                (tx, join)
            })
            .collect();
        RgbHandle { workers }
    }

    pub fn event(&self, e: Event) {
        for (tx, _) in &self.workers {
            let _ = tx.send(Msg::Event(e.clone()));
        }
    }

    pub fn stop(mut self) {
        for (tx, _) in &self.workers {
            let _ = tx.send(Msg::Stop);
        }
        for (_, j) in &mut self.workers {
            if let Some(j) = j.take() {
                let _ = j.join();
            }
        }
    }
}

struct Worker {
    cfg: RgbConfig,
    mode: ModeKind,
    rx: Receiver<Msg>,
    port: u16,
    /// An extra SDK server: never started by us, and it keeps its own profiles.
    extra: bool,
    server: Option<Child>,
    client: Option<Client>,
}

struct Dev {
    d: Device,
    fx: Vec<ZoneFx>,
    last: Vec<[u8; 3]>,
    next: Instant,
}

impl Worker {
    fn stopped(&mut self, wait: Duration) -> bool {
        matches!(
            self.rx.recv_timeout(wait),
            Ok(Msg::Stop) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
        )
    }

    fn connect(&mut self) -> Result<Client> {
        if let Ok(c) = Client::connect(self.port) {
            return Ok(c);
        }
        if self.extra {
            // e.g. OpenLinkHub still starting up: keep trying for a while
            for _ in 0..60 {
                if self.stopped(Duration::from_secs(2)) {
                    bail!("stopped");
                }
                if let Ok(c) = Client::connect(self.port) {
                    return Ok(c);
                }
            }
            bail!("no SDK server on port {}", self.port);
        }
        if !self.cfg.start_server {
            bail!("no OpenRGB server on port {}", self.port);
        }
        log::info!("rgb: starting openrgb --server");
        self.server = Some(
            Command::new("openrgb")
                .args([
                    "--server",
                    "--server-port",
                    &self.port.to_string(),
                    "--noautoconnect",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| anyhow!("can't start openrgb: {e}"))?,
        );
        for _ in 0..60 {
            if self.stopped(Duration::from_millis(500)) {
                bail!("stopped");
            }
            if let Ok(c) = Client::connect(self.port) {
                return Ok(c);
            }
        }
        bail!("openrgb server did not come up")
    }

    fn devices(&mut self, c: &mut Client) -> Result<Vec<Device>> {
        // wait for detection to settle (count stable for ~5 s)
        let (mut last, mut stable) = (u32::MAX, 0);
        for _ in 0..60 {
            let n = c.count()?;
            stable = if n == last && n > 0 { stable + 1 } else { 0 };
            last = n;
            if stable >= 10 {
                break;
            }
            if self.stopped(Duration::from_millis(500)) {
                return Ok(vec![]);
            }
        }
        let mut out = vec![];
        for i in 0..last.min(256) {
            let d = c.device(i)?;
            if self
                .cfg
                .exclude
                .iter()
                .any(|x| d.name.to_lowercase().contains(&x.to_lowercase()))
            {
                log::info!("rgb: skipping {}", d.name);
                continue;
            }
            out.push(d);
        }
        Ok(out)
    }

    fn run(&mut self) -> Result<()> {
        let mut c = self.connect()?;
        let devs = self.devices(&mut c)?;
        if devs.is_empty() {
            self.client = Some(c);
            return Ok(());
        }
        if !self.extra {
            c.save_profile(RESTORE)?;
        }
        let fx = match self.mode {
            ModeKind::Snow => Fx::Snow,
            ModeKind::Rain => Fx::Rain,
            ModeKind::Leaves => Fx::Leaves,
            ModeKind::Spring => Fx::Spring,
            ModeKind::Night => Fx::Night,
            ModeKind::Beach => Fx::Beach,
            ModeKind::Reef => Fx::Reef,
            ModeKind::Country => Fx::Country,
        };
        let base = rgb(&self.cfg.color);
        let accent = rgb(match self.mode {
            ModeKind::Snow => &self.cfg.snow_color,
            ModeKind::Rain => &self.cfg.drop_color,
            ModeKind::Leaves => &self.cfg.gust_color,
            ModeKind::Spring => self
                .cfg
                .petal_colors
                .first()
                .unwrap_or(&self.cfg.snow_color),
            ModeKind::Night => &self.cfg.firefly_color,
            ModeKind::Beach => &self.cfg.sea_color,
            ModeKind::Reef => self.cfg.reef_colors.first().unwrap_or(&self.cfg.sea_color),
            ModeKind::Country => self
                .cfg
                .wheat_colors
                .first()
                .unwrap_or(&self.cfg.gust_color),
        });
        let flash_col = rgb(&self.cfg.flash_color);
        let gust_col = rgb(&self.cfg.gust_color);
        let palette: Vec<[f32; 3]> = match self.mode {
            ModeKind::Leaves => self.cfg.leaf_colors.iter().map(|x| rgb(x)).collect(),
            ModeKind::Spring => self.cfg.petal_colors.iter().map(|x| rgb(x)).collect(),
            ModeKind::Beach => vec![
                accent,
                rgb(&self.cfg.foam_color),
                rgb(&self.cfg.glint_color),
            ],
            // the bubbles come last, after however many reef colours there are
            ModeKind::Reef => self
                .cfg
                .reef_colors
                .iter()
                .chain([&self.cfg.bubble_color])
                .map(|x| rgb(x))
                .collect(),
            // the dandelion fluff comes last
            ModeKind::Country => self
                .cfg
                .wheat_colors
                .iter()
                .chain([&self.cfg.fluff_color])
                .map(|x| rgb(x))
                .collect(),
            _ => vec![accent],
        };
        let shower_col = rgb(&self.cfg.shower_color);
        let star_col = rgb(&self.cfg.star_color);
        let foam_col = rgb(&self.cfg.foam_color);
        let song_col = rgb(&self.cfg.bubble_color);
        let mut rng = Rng::from_time();
        let port = self.port;
        let setup = |c: &mut Client,
                     devs: Vec<Device>,
                     rng: &mut Rng,
                     cfg: &RgbConfig|
         -> Result<Vec<Dev>> {
            let mut out = vec![];
            for d in devs {
                c.custom_mode(d.idx)?;
                let reverse = cfg
                    .reverse
                    .iter()
                    .any(|r| d.name.to_lowercase().contains(&r.to_lowercase()));
                let fx = d
                    .zones
                    .iter()
                    .map(|z| ZoneFx::new(z, reverse, fx, cfg.fairy, rng))
                    .collect();
                log::info!("rgb: {} ({} LEDs, port {})", d.name, d.leds, port);
                out.push(Dev {
                    last: vec![],
                    fx,
                    next: Instant::now(),
                    d,
                });
            }
            Ok(out)
        };
        let mut devs = setup(&mut c, devs, &mut rng, &self.cfg)?;
        c.list_changed = false;
        let fps = self.cfg.fps.max(5);
        let t0 = Instant::now();
        let mut last = t0;
        let (mut flash, mut bolt_at, mut gust_at) = (0.0f32, None::<Instant>, None::<Instant>);
        let (mut shower_at, mut shower_len) = (None::<Instant>, 1.0f32);
        let mut star_at = None::<Instant>;
        let mut wave_at = None::<Instant>;
        let mut song_at = None::<Instant>;
        let wall0 = crate::wall_clock();
        loop {
            match self
                .rx
                .recv_timeout(Duration::from_secs_f32(1.0 / fps as f32))
            {
                Ok(Msg::Stop) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(Msg::Event(e)) => match e {
                    Event::Sparkle => flash = 1.0,
                    Event::Lightning => bolt_at = Some(Instant::now()),
                    Event::Gust => gust_at = Some(Instant::now()),
                    Event::Shower(len) => {
                        shower_at = Some(Instant::now());
                        shower_len = len;
                    }
                    Event::ShootingStar => star_at = Some(Instant::now()),
                    Event::BigWave => wave_at = Some(Instant::now()),
                    Event::WhaleSong => song_at = Some(Instant::now()),
                },
                Err(_) => {}
            }
            // drain any queued events too
            loop {
                match self.rx.try_recv() {
                    Ok(Msg::Stop) | Err(TryRecvError::Disconnected) => {
                        self.client = Some(c);
                        return Ok(());
                    }
                    Ok(Msg::Event(Event::Sparkle)) => flash = 1.0,
                    Ok(Msg::Event(Event::Lightning)) => bolt_at = Some(Instant::now()),
                    Ok(Msg::Event(Event::Gust)) => gust_at = Some(Instant::now()),
                    Ok(Msg::Event(Event::Shower(len))) => {
                        shower_at = Some(Instant::now());
                        shower_len = len;
                    }
                    Ok(Msg::Event(Event::ShootingStar)) => star_at = Some(Instant::now()),
                    Ok(Msg::Event(Event::BigWave)) => wave_at = Some(Instant::now()),
                    Ok(Msg::Event(Event::WhaleSong)) => song_at = Some(Instant::now()),
                    Err(TryRecvError::Empty) => break,
                }
            }
            let now = Instant::now();
            let dt = (now - last).as_secs_f32().min(0.2);
            let t = (now - t0).as_secs_f32();
            let wall = wall0 + (now - t0).as_secs_f64();
            last = now;
            c.poll()?;
            if c.list_changed {
                c.list_changed = false;
                log::info!("rgb: device list changed, rescanning");
                let d = self.devices(&mut c)?;
                devs = setup(&mut c, d, &mut rng, &self.cfg)?;
                continue;
            }
            flash = (flash - dt * 1.4).max(0.0);
            let bolt = bolt_at.map_or(0.0, |b| {
                let a = (now - b).as_secs_f32();
                if a < 0.6 {
                    ((-((a - 0.03) / 0.06).powi(2)).exp()
                        + 0.8 * (-((a - 0.2) / 0.07).powi(2)).exp())
                    .min(1.0)
                } else {
                    0.0
                }
            });
            let gage = gust_at.map_or(9.0, |g| (now - g).as_secs_f32());
            let sage = star_at.map_or(9.0, |g| (now - g).as_secs_f32());
            let wage = wave_at.map_or(9.0, |g| (now - g).as_secs_f32());
            // the whale's song: two slow swells of pale light
            let song = song_at.map_or(0.0, |g| {
                let a = (now - g).as_secs_f32() / SONG_SECS;
                if a < 1.0 {
                    (a * TAU).sin().powi(2) * (1.0 - a * 0.4)
                } else {
                    0.0
                }
            });
            let shower = shower_at.map_or(0.0, |g| {
                let a = (now - g).as_secs_f32();
                if a < shower_len {
                    (a / shower_len * std::f32::consts::PI).sin()
                } else {
                    0.0
                }
            });
            for dev in &mut devs {
                let slow = matches!(dev.d.kind, 0..=2); // motherboard, DRAM, GPU over i2c
                if now < dev.next && bolt < 0.01 && gage >= 1.0 && sage >= 0.8 && wage >= 2.0 {
                    continue;
                }
                let ddt = if slow { dt * 3.0 } else { dt };
                dev.next = now
                    + if slow {
                        Duration::from_secs_f32(3.0 / fps as f32)
                    } else {
                        Duration::ZERO
                    };
                let n = dev.d.leds;
                let mut inten = vec![0.0f32; n];
                let mut acc = vec![accent; n];
                for (z, zf) in dev.d.zones.iter().zip(dev.fx.iter_mut()) {
                    if z.count == 0 || z.start + z.count > n {
                        continue;
                    }
                    let v = zf.step(ddt, t, wall, &palette, &mut rng);
                    inten[z.start..z.start + z.count].copy_from_slice(&v);
                    if let Some(cols) = &zf.colors {
                        acc[z.start..z.start + z.count].copy_from_slice(cols);
                    }
                }
                let cols: Vec<[u8; 3]> = (0..n)
                    .map(|k| {
                        let mut i = inten[k].max(flash);
                        let mut a = acc[k];
                        if shower > 0.0 {
                            // little droplets glinting here and there
                            let drop = (k as f32 * 7.31 + t * 9.0).sin().max(0.0).powi(16) * shower;
                            if drop > i {
                                i = drop;
                                a = shower_col;
                            }
                        }
                        if gage < 1.0 {
                            let wave = (-(((k as f32 / n.max(1) as f32) - gage / 0.8) / 0.12)
                                .powi(2))
                            .exp()
                                * 0.85;
                            if wave > i {
                                i = wave;
                                a = gust_col;
                            }
                        }
                        if sage < 0.8 {
                            // a shooting star streaks along every strip, tail trailing
                            let pos = k as f32 / n.max(1) as f32;
                            let head = sage / 0.55;
                            let behind = head - pos;
                            let streak = if behind >= 0.0 {
                                (-behind / 0.12).exp()
                            } else {
                                (-(behind / 0.03).powi(2)).exp()
                            } * (1.0 - sage / 0.8);
                            if streak > i {
                                i = streak;
                                a = star_col;
                            }
                        }
                        if song * 0.8 > i {
                            i = song * 0.8;
                            a = song_col;
                        }
                        if wage < 2.0 {
                            // a big wave: one bright crest of foam sweeps down every strip
                            let pos = k as f32 / n.max(1) as f32;
                            let crest =
                                (-((pos - wage / 1.5) / 0.09).powi(2)).exp() * (1.0 - wage / 2.0);
                            if crest > i {
                                i = crest;
                                a = foam_col;
                            }
                        }
                        let mut c = [0.0f32; 3];
                        for ch in 0..3 {
                            c[ch] = base[ch] * (1.0 - i) + a[ch] * i;
                            if bolt > 0.01 {
                                c[ch] = c[ch] * (1.0 - bolt) + flash_col[ch] * bolt;
                            }
                        }
                        [
                            (c[0] * 255.0) as u8,
                            (c[1] * 255.0) as u8,
                            (c[2] * 255.0) as u8,
                        ]
                    })
                    .collect();
                if cols != dev.last {
                    c.update_leds(dev.d.idx, &cols)?;
                    dev.last = cols;
                }
            }
        }
        self.client = Some(c);
        Ok(())
    }

    fn restore(&mut self) {
        if let Some(mut c) = self.client.take()
            && !self.extra
        {
            let _ = c.load_profile(RESTORE);
            std::thread::sleep(Duration::from_millis(500));
        }
        if let Some(mut s) = self.server.take() {
            std::thread::sleep(Duration::from_millis(500));
            let _ = s.kill();
            let _ = s.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(b: &mut Vec<u8>, x: &str) {
        b.extend_from_slice(&((x.len() + 1) as u16).to_le_bytes());
        b.extend_from_slice(x.as_bytes());
        b.push(0);
    }

    #[test]
    fn parses_a_controller_blob() {
        // a DRAM stick with one mode and one 8-LED zone, protocol 4
        let mut b = vec![0u8; 4];
        b.extend_from_slice(&1i32.to_le_bytes());
        s(&mut b, "ENE DRAM");
        for x in ["ENE", "desc", "v1", "", "i2c"] {
            s(&mut b, x);
        }
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        s(&mut b, "Direct");
        b.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..11 {
            b.extend_from_slice(&0u32.to_le_bytes());
        }
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        s(&mut b, "DRAM");
        b.extend_from_slice(&1i32.to_le_bytes());
        for v in [8u32, 8, 8] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&0u16.to_le_bytes()); // no matrix
        b.extend_from_slice(&0u16.to_le_bytes()); // no segments
        b.extend_from_slice(&8u16.to_le_bytes());
        let d = parse_device(&b, 4).unwrap();
        assert_eq!(d.name, "ENE DRAM");
        assert_eq!(d.leds, 8);
        assert_eq!(d.zones[0].count, 8);
    }

    #[test]
    fn led_packet() {
        let p = update_leds_packet(&[[1, 2, 3], [4, 5, 6]]);
        assert_eq!(u32::from_le_bytes(p[..4].try_into().unwrap()), 14);
        assert_eq!(&p[6..10], &[1, 2, 3, 0]);
    }

    #[test]
    fn effects_stay_in_range() {
        let mut rng = Rng::new(3);
        let pal = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let kb = Zone {
            count: 94,
            start: 0,
            matrix: Some((
                6,
                17,
                (0..102)
                    .map(|i| if i < 94 { i } else { u32::MAX })
                    .collect(),
            )),
        };
        let strip = Zone {
            count: 8,
            start: 0,
            matrix: None,
        };
        let one = Zone {
            count: 1,
            start: 2,
            matrix: None,
        };
        for fx in [
            Fx::Snow,
            Fx::Rain,
            Fx::Leaves,
            Fx::Spring,
            Fx::Night,
            Fx::Beach,
            Fx::Reef,
            Fx::Country,
        ] {
            let mut a = ZoneFx::new(&kb, false, fx, true, &mut rng);
            let mut b = ZoneFx::new(&strip, false, fx, true, &mut rng);
            let mut c = ZoneFx::new(&one, false, fx, true, &mut rng);
            for i in 0..300 {
                for v in a
                    .step(0.05, i as f32 * 0.05, 0.0, &pal, &mut rng)
                    .into_iter()
                    .chain(b.step(0.05, i as f32 * 0.05, 0.0, &pal, &mut rng))
                    .chain(c.step(0.05, i as f32 * 0.05, 0.0, &pal, &mut rng))
                {
                    assert!((0.0..=1.0).contains(&v));
                }
            }
        }
    }
}
