//! The kinds of bodies and their per-kind state. Behaviour lives in each mode.

use super::core::BodyId;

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
    Owl(Owl),
    Fox(Fox),
    Bat(Bat),
    Raccoon(Raccoon),
    Moth(Butterfly),
    Cricket(Cricket),
    Jar(Jar),
    Star(Star),
    Crab(Crab),
    Hermit(Hermit),
    Gull(Owl),
    Hatchling(Hatchling),
    Otter(Otter),
    Seal(Seal),
    BeachBall(BeachBall),
    Castle(Castle),
    Kite(Kite),
    Whale(Swimmer),
    Turtle(Swimmer),
    Jelly(Jelly),
    Octopus(Octopus),
    WinCoral(WinCoral),
    Clam(Clam),
    Chest(Chest),
    Palace(Palace),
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

// ───────────── summer night ─────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OwlState {
    Perch,
    Fly,
}

#[derive(Clone, Debug)]
pub struct Owl {
    pub state: OwlState,
    /// Head turn: -1 left, 0 ahead, 1 right.
    pub look: i32,
    pub next_blink: f64,
    pub blink_until: f64,
    pub hoo_until: f64,
    pub next_hoo: f64,
    pub ruffle: f32,
    pub next_move: f64,
    /// Where it's flying to: a window (address, x along it) or the grass (None).
    pub dest: Option<(String, f32)>,
    pub dest_x: f32,
    pub from: (f32, f32),
    pub fly_t: f32,
    pub fly_len: f32,
    /// Where it sat last frame (to notice its window being flung).
    pub last: Option<(f32, f32)>,
    pub hidden_since: Option<f64>,
}

impl Owl {
    /// Sitting still: first call after `hoo` seconds, first move after `mv`.
    pub fn perched(now: f64, hoo: f64, mv: f64) -> Owl {
        Owl {
            state: OwlState::Perch,
            look: 0,
            next_blink: now + 2.0,
            blink_until: 0.0,
            hoo_until: 0.0,
            next_hoo: now + hoo,
            ruffle: 0.0,
            next_move: now + mv,
            dest: None,
            dest_x: 0.0,
            from: (0.0, 0.0),
            fly_t: 0.0,
            fly_len: 1.0,
            last: None,
            hidden_since: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoxState {
    Walk,
    Sit,
    Pounce,
    Nap,
    Wag,
}

#[derive(Clone, Debug)]
pub struct Fox {
    pub facing: f32,
    pub state: FoxState,
    pub until: f64,
    pub next_pounce: f64,
    pub awake_since: f64,
    pub yip_until: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BatState {
    Fly,
    Hang,
    Wrap,
    Flee,
}

#[derive(Clone, Debug)]
pub struct Bat {
    pub state: BatState,
    pub facing: f32,
    pub vx: f32,
    pub vy: f32,
    pub target: (f32, f32),
    pub until: f64,
    pub phase: f32,
    /// Window bottom it hangs from (address, x along it).
    pub hang: Option<(String, f32)>,
    pub next_hang: f64,
    pub eek_until: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CoonState {
    Hidden,
    Peek,
    Sneak,
    Freeze,
    Scurry,
    Wave,
}

#[derive(Clone, Debug)]
pub struct Raccoon {
    pub state: CoonState,
    pub facing: f32,
    pub until: f64,
}

#[derive(Clone, Debug)]
pub struct Cricket {
    pub facing: f32,
    pub chirp_until: f64,
    pub next_chirp: f64,
    pub hush_until: f64,
    pub next_note: f64,
}

#[derive(Clone, Debug)]
pub struct Jar {
    /// Fireflies inside.
    pub count: usize,
    /// When the lid popped (it fades away after).
    pub opened: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Star {
    pub vx: f32,
    pub vy: f32,
    pub born: f64,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrabState {
    Scuttle,
    Rest,
    /// Running from the foam, claws up.
    Flee,
    /// Clicked: a hop and a snap.
    Snap,
    /// Poking at a sandcastle.
    Poke,
}

#[derive(Clone, Debug)]
pub struct Crab {
    pub scheme: usize,
    pub state: CrabState,
    pub facing: f32,
    pub until: f64,
    pub phase: f32,
    /// Waving its claws at a nearby cursor.
    pub wave: bool,
    pub castle: Option<BodyId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HermitState {
    Walk,
    Rest,
    /// Tucked into its shell.
    Hide,
    /// Just the eyes, checking it's safe.
    Peek,
    /// Tucked in and rolling (clicked, or tumbled by a big wave).
    Roll,
}

#[derive(Clone, Debug)]
pub struct Hermit {
    pub state: HermitState,
    pub facing: f32,
    pub until: f64,
    pub rot: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HatchState {
    Waddle,
    Pause,
    Swim,
}

#[derive(Clone, Debug)]
pub struct Hatchling {
    pub state: HatchState,
    pub facing: f32,
    pub speed: f32,
    pub phase: f32,
    pub until: f64,
    pub born: f64,
    /// When it reached the water.
    pub swim_at: f64,
}

#[derive(Clone, Debug)]
pub struct Otter {
    pub home: f32,
    pub phase: f32,
    pub facing: f32,
    /// Clicked: a spin, then paws up.
    pub spin_at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SealState {
    Flop,
    Rest,
    Nap,
    /// Rolled over for a tummy rub.
    Roll,
    Clap,
}

#[derive(Clone, Debug)]
pub struct Seal {
    pub state: SealState,
    pub facing: f32,
    pub until: f64,
    pub awake_since: f64,
    pub hop: f32,
}

#[derive(Clone, Debug)]
pub struct BeachBall {
    pub rot: f32,
    pub spin: f32,
}

#[derive(Clone, Debug)]
pub struct Castle {
    /// 0 a mound .. 3 towers with a flag.
    pub stage: f32,
    pub deco: usize,
    pub crumble: Option<f64>,
    /// Hidden until then while a new one is being started.
    pub regrow_at: f64,
    pub seed: u64,
}

#[derive(Clone, Debug)]
pub struct Kite {
    pub scheme: usize,
    pub vx: f32,
    pub base_y: f32,
    pub phase: f32,
    pub loop_at: f64,
    pub loop_from: (f32, f32),
}

// ───────────── coral kingdom ─────────────

/// Something big that swims right across the screen and away (whale, turtle).
#[derive(Clone, Debug)]
pub struct Swimmer {
    pub dir: f32,
    pub speed: f32,
    pub base_y: f32,
    pub phase: f32,
    /// Singing (the whale) or wriggling happily (the turtle) until then.
    pub joy_until: f64,
    /// Resting under a resting cursor, being petted.
    pub petted: bool,
    pub next_puff: f64,
}

#[derive(Clone, Debug)]
pub struct Jelly {
    pub scheme: usize,
    pub phase: f32,
    /// Swimming up (true) or sinking back down.
    pub rising: bool,
    pub vx: f32,
    pub vy: f32,
    /// 0..1, how close the cursor is.
    pub glow: f32,
    pub boing_at: f64,
}

#[derive(Clone, Debug)]
pub struct Octopus {
    /// It moves house just like the owl does.
    pub perch: Owl,
    pub scheme: usize,
    pub ink_at: f64,
}

/// A little coral (or a sea star) growing on a window top.
#[derive(Clone, Debug)]
pub struct WinCoral {
    pub addr: String,
    pub dx: f32,
    pub kind: usize,
    pub color: usize,
    /// 0..1 a nub, 1..2 half grown, 2 full grown.
    pub growth: f32,
    pub phase: f32,
    pub wiggle: f32,
    /// How hard its window is being shaken.
    pub shake: f32,
    /// Its window's left, top and width last frame.
    pub last: Option<(f32, f32, f32)>,
}

impl WinCoral {
    pub fn stage(&self) -> usize {
        (self.growth as usize).min(2)
    }
}

#[derive(Clone, Debug)]
pub struct Clam {
    pub home: f32,
    /// 0 shut .. 1 wide open.
    pub open: f32,
    pub open_until: f64,
    pub next_peek: f64,
}

#[derive(Clone, Debug)]
pub struct Chest {
    pub home: f32,
    pub open_until: f64,
    pub next_burp: f64,
}

/// The coral castle.
#[derive(Clone, Debug)]
pub struct Palace {
    pub home: f32,
    pub lit_at: f64,
}
