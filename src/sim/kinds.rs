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
