//! The kinds of bodies and their per-kind state. Behaviour lives in each mode.

#[derive(Clone, Debug)]
pub enum Kind {
    /// Placeholder while a body is being updated in place.
    Empty,
    Ball,
    Snowman(Snowman),
    Penguin(Penguin),
    Bunny(Bunny),
    Icicle(Icicle),
    Frog(Frog),
    Duck(Duck),
    Hedgehog(Hedgehog),
    Squirrel(Squirrel),
    Acorn(Acorn),
    Flower(Flower),
    Butterfly(Butterfly),
    Bee(Bee),
    Duckling(Duckling),
    Kitten(Kitten),
    Shiba(Shiba),
}

#[derive(Clone, Debug, Default)]
pub struct Snowman {
    pub outfit: usize,
    pub next_blink: f64,
    pub blink_until: f64,
    pub wave_until: f64,
    pub wobble: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PengState {
    Walk,
    Stand,
    Slide,
}

#[derive(Clone, Debug)]
pub struct Penguin {
    pub facing: f32,
    pub state: PengState,
    pub until: f64,
    pub slide_v: f32,
    pub step_acc: f32,
    pub was_air: bool,
    pub plop_until: f64,
}

#[derive(Clone, Debug)]
pub struct Bunny {
    pub facing: f32,
    pub next_hop: f64,
    pub alert: bool,
    pub was_air: bool,
}

#[derive(Clone, Debug)]
pub struct Icicle {
    pub addr: String,
    pub dx: f32,
    pub width: f32,
    pub max_len: f32,
    pub length: f32,
    pub grow: f32,
    pub wobble: f32,
    pub hovered: bool,
}

#[derive(Clone, Debug)]
pub struct Frog {
    pub facing: f32,
    pub next_hop: f64,
    pub blink_until: f64,
    pub next_blink: f64,
}

#[derive(Clone, Debug)]
pub struct Duck {
    pub dir: f32,
    pub next_turn: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HogState {
    Walk,
    Sniff,
    Follow,
    Nap,
    Ball,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HogTarget {
    None,
    Cursor(f32),
    Nap(f32),
}

#[derive(Clone, Debug)]
pub struct Hedgehog {
    pub facing: f32,
    pub state: HogState,
    pub until: f64,
    pub next_nap: f64,
    pub target: HogTarget,
    pub roll_v: f32,
    pub angle: f32,
    pub achoo_until: f64,
    pub kick_t: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SqState {
    Run,
    Freeze,
    Dash,
}

#[derive(Clone, Debug)]
pub struct Squirrel {
    pub facing: f32,
    pub state: SqState,
    pub carrying: bool,
    pub until: f64,
    pub next_hop: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Acorn {
    pub bounced: bool,
    pub roll: f32,
}

// ───────────── spring ─────────────

#[derive(Clone, Debug)]
pub struct Flower {
    /// Window it grows on (None = the ground).
    pub addr: Option<String>,
    pub dx: f32,
    pub kind: usize,
    /// 0..1 sprout, 1..2 bud, 2 bloom.
    pub growth: f32,
    pub phase: f32,
    pub wiggle: f32,
}

impl Flower {
    pub fn stage(&self) -> usize {
        (self.growth as usize).min(2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlyState {
    Wander,
    Perch,
    Circle,
    Loop,
    Flee,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PerchOn {
    Flower(u64),
    Win(String, f32),
}

#[derive(Clone, Debug)]
pub struct Butterfly {
    pub scheme: usize,
    pub state: FlyState,
    pub facing: f32,
    pub vx: f32,
    pub vy: f32,
    pub target: (f32, f32),
    pub perch: Option<PerchOn>,
    pub until: f64,
    pub phase: f32,
    pub orbit: f32,
    pub loop_from: (f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BeeState {
    Fly,
    Hover,
    Dizzy,
}

#[derive(Clone, Debug)]
pub struct Bee {
    pub state: BeeState,
    pub facing: f32,
    pub target: (f32, f32),
    pub flower: Option<u64>,
    pub until: f64,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct Duckling {
    pub mama: bool,
    /// Place in the line (1 = right behind mama).
    pub slot: usize,
    /// Mama's body id.
    pub family: u64,
    pub facing: f32,
    pub stop_until: f64,
    pub next_stop: f64,
    pub quack_until: f64,
    pub hurry: bool,
    /// Mama only: where she has walked, newest first.
    pub trail: std::collections::VecDeque<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KitState {
    Sleep,
    Sit,
    Pounce,
    Purr,
    Walk,
}

#[derive(Clone, Debug)]
pub struct Kitten {
    pub facing: f32,
    pub state: KitState,
    pub last_play: f64,
    pub next_pounce: f64,
    pub next_heart: f64,
    pub nap_at: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShibaState {
    Trot,
    Sit,
    Zoom,
    Flop,
    Woof,
}

#[derive(Clone, Debug)]
pub struct Shiba {
    pub facing: f32,
    pub state: ShibaState,
    pub until: f64,
    pub next_turn: f64,
    pub next_woof: f64,
    pub next_hop: f64,
    pub kick_t: f32,
    pub rolling: bool,
}
