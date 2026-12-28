//! The whole game state in one struct, the input snapshot it takes, and the
//! events it emits. Mechs are referred to by index into `Game::mechs`; the
//! player is always index 0, and a mech stays in the list for the whole match
//! (the dead become wrecks), so an index is good for the match.
use crate::data::names::Verdict;
use crate::data::*;
use crate::gait::LEGS_UP;
use crate::math::*;
use crate::rng::Rng;
use crate::spring::Spring;
use crate::terrain::Terrain;

pub type MechId = usize;
pub const PLAYER: MechId = 0;
pub const MAX_MECHS: usize = 256;
pub const MAX_SHOTS: usize = 256;
pub const MAX_PARTS: usize = 4000;
pub const MAX_DEBRIS: usize = 40;
pub const MAX_WRECKS: usize = 24;
pub const MAX_SCORCH: usize = 64;
pub const MAX_MSGS: usize = 4;

/// One frame of controls. Rates are -1..1; the `*_by` fields are radians this frame (gyro, mouse).
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub thr: f32,
    pub turn: f32,
    pub twist: f32,
    pub pitch: f32,
    pub twist_by: f32,
    pub pitch_by: f32,
    pub stop: bool,
    pub centre: bool,
    pub jets: bool,
    pub punch: bool,
    pub target: bool,
    pub energy: bool,
    pub ballistic: bool,
    pub missile: bool,
    pub fusion: bool,
    pub missile_tap: bool,
    /// D-pad up, a press: from inside a demigod, up to the nearest crane; up at a crane, into the
    /// demigod picked (`city.rs`).
    pub up: bool,
    /// Up at a surgeon, a press: over to your next city's surgeon (with something in hand from
    /// the wheel: drop it).
    pub next_city: bool,
    /// Up at a surgeon, a press: place what the wheel put in hand (A).
    pub place: bool,
    /// The same two buttons held (A, B), and a press of a bumper (-1 left, 1 right): a factory
    /// city's surgeon's (docs/specs/27-the-factory-city.md).
    pub place_held: bool,
    pub drop_held: bool,
    pub flick: i32,
    /// A press: a dash the way the left stick points (docs/specs/15-dash.md).
    pub dash: bool,
    /// Up at a surgeon (docs/specs/16-city-menus.md): Y held, the wheel open; and the left stick
    /// as it leans (`px` right, `py` up, -1..1, no curve), what the wheel points at.
    pub wheel: bool,
    pub px: f32,
    pub py: f32,
    /// X held: the city, all of it (only the HUD reads it).
    pub city: bool,
    /// At home (docs/specs/30-outside-at-home.md): the dash held, a run; and a press, out of
    /// your demigod's eye or back in.
    pub run: bool,
    pub view: bool,
}

/// A sound the sim asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sfx {
    /// A laser's lance: the crack (docs/specs/18-lasers.md).
    Laser {
        small: bool,
    },
    /// A laser let go before the least charge: a tick, nothing fired.
    Fizzle,
    /// Your lasers full.
    Full,
    Cannon,
    Thunderclap,
    Bonker,
    Peashooter,
    Toaster,
    Missile,
    Boom {
        big: bool,
    },
    /// Taking a hit: arms ring, legs thud, the torso is dull.
    Clang(Sec),
    Step {
        vol: f32,
        scale: f32,
    },
    Land(f32),
    Blastoff(f32),
    /// A dash (true): a short cough of the jets; or none to dash with (false): a flat tick.
    Dash(bool),
    /// Fuel enough for a dash again: a soft click.
    DashBack,
    Punch {
        hit: bool,
    },
    /// The chain paying out or reeling in; the wrecking ball landing; the ring in your own head
    /// after one lands on you.
    Chain {
        back: bool,
    },
    Wreck,
    Ring,
    Whine,
    Powerdown,
    Powerup,
    Beep,
    Lock,
    FusionCrack,
    Fusion,
    /// A bite out of the ground, by what it bit: a hiss, a thud, a crack, a chime, a clank, a
    /// clang.
    Bite(crate::ground::Bite),
    /// The digger boring: a grain of what it's going through.
    Bore(crate::ground::Bite),
    /// The digger: stepping a layer, bursting out, landing after it (the biggest thunk it makes).
    Layer,
    Burst,
    Pop,
    /// The digger curling up (true) or standing up (false).
    Curl(bool),
    /// Spinning up, a grain, 0 to 1 of the way to full (and a skid's grind).
    Rev(f32),
    /// Launched after spinning up, 0 to 1 of full.
    Boost(f32),
    /// The digger landing clean after this many whole turns in the air.
    /// The digger ramming a demigod, 0 to 1 of a knockdown's speed.
    Ram(f32),
    /// The digger hitting a chunk of ore, 0 to 1 by how fast; a chunk cut free landing, by its
    /// size and its fall (docs/specs/19-ore-and-the-third-body.md).
    Clonk(f32),
    Drop(f32),
    /// A chunk of ore dug out enough to work: a chime.
    Bare,
    /// Tiny robots flattened under the digger (how many), a piece of ore mined, one more
    /// joining a camp.
    Squish(u8),
    /// The tiny robots answering you (docs/specs/20-the-crowd-answers.md): a camp's cheer, k by
    /// how many; one squeal as it turns afraid; feet pattering, running from you, k by how many.
    Cheer(f32),
    Squeal,
    Patter(f32),
    /// A city (docs/specs/13-furnace-and-surgeon.md): something tipped into a furnace, k by how
    /// big; a building placed (or nowhere to place it); a layer printed; a storey or the temple
    /// printed (or a bay's part on a demigod being made), k by how big; a demigod walking out of
    /// its temple; a pick in BUILD. Stepping into a demigod; going back up to a surgeon.
    Smelt(f32),
    Place(bool),
    Print,
    Raise(f32),
    Birth,
    Pick,
    /// The digger climbing a wall: a bucket biting, k by how fast it climbs.
    Climb(f32),
    StepIn,
    /// Into the digger, the same but lower.
    StepDig,
    StepOut,
    Mined,
    Grow,
    /// The digger sensing ore near it, 0 far to 1 near.
    Ping(f32),
    /// A fork in the digger's tunnel ahead.
    Fork,
    /// Tiny robots cheering their demigod, 0 a few to 1 a crowd.
    Chirp(f32),
    /// Loose ground sliding into a hole.
    Settle,
    /// A shop's thump, by what it makes (`works.rs`): legs, bodies, weapons.
    Shop(u8),
    /// Ground cut free falling.
    Collapse,
    /// A storey (or a shack) giving way, k by what drops on it; a home flattened whole from the
    /// air, k by how tall it was (docs/specs/17-breaking-buildings.md).
    Crunch(f32),
    /// Weapons against buildings (`bite.rs`): a plate pushed in; plates knocked out, k by how
    /// many; a storey catching fire; the nearest fire's crackle.
    Dent,
    Plate(f32),
    Catch,
    Crackle,
    /// A surgeon's arm mending a plate, and cutting up a fallen demigod.
    Mend,
    Cut,
    /// Raids (`raid.rs`): an ember taken; a stamp by a furnace; a flame gone out and one catching,
    /// by how big; raiders near.
    Ember,
    Douse,
    FlameOut(f32),
    Lit(f32),
    Alarm,
    Crumple(f32),
}
impl Sfx {
    pub fn kind(&self) -> &'static str {
        match self {
            Sfx::Laser { .. } => "laser",
            Sfx::Fizzle => "fizzle",
            Sfx::Full => "full",
            Sfx::Cannon => "cannon",
            Sfx::Thunderclap => "thunderclap",
            Sfx::Bonker => "bonker",
            Sfx::Peashooter => "peashooter",
            Sfx::Toaster => "toaster",
            Sfx::Missile => "missile",
            Sfx::Boom { .. } => "boom",
            Sfx::Clang(_) => "clang",
            Sfx::Step { .. } => "step",
            Sfx::Land(_) => "land",
            Sfx::Blastoff(_) => "blastoff",
            Sfx::Dash(_) => "dash",
            Sfx::DashBack => "dashback",
            Sfx::Punch { .. } => "punch",
            Sfx::Chain { .. } => "chain",
            Sfx::Wreck => "wreck",
            Sfx::Ring => "ring",
            Sfx::Whine => "whine",
            Sfx::Powerdown => "powerdown",
            Sfx::Powerup => "powerup",
            Sfx::Beep => "beep",
            Sfx::Lock => "lock",
            Sfx::FusionCrack => "fusioncrack",
            Sfx::Fusion => "fusion",
            Sfx::Bite(_) => "bite",
            Sfx::Bore(_) => "bore",
            Sfx::Layer => "layer",
            Sfx::Burst => "burst",
            Sfx::Pop => "pop",
            Sfx::Curl(_) => "curl",
            Sfx::Rev(_) => "rev",
            Sfx::Boost(_) => "boost",
            Sfx::Ram(_) => "ram",
            Sfx::Squish(_) => "squish",
            Sfx::Cheer(_) => "cheer",
            Sfx::Squeal => "squeal",
            Sfx::Patter(_) => "patter",
            Sfx::Smelt(_) => "smelt",
            Sfx::Place(_) => "place",
            Sfx::Print => "print",
            Sfx::Raise(_) => "raise",
            Sfx::Birth => "birth",
            Sfx::Pick => "pick",
            Sfx::Climb(_) => "climb",
            Sfx::Clonk(_) => "clonk",
            Sfx::Drop(_) => "drop",
            Sfx::Bare => "bare",
            Sfx::StepIn => "stepin",
            Sfx::StepDig => "stepdig",
            Sfx::StepOut => "stepout",
            Sfx::Mined => "mined",
            Sfx::Grow => "grow",
            Sfx::Ping(_) => "ping",
            Sfx::Fork => "fork",
            Sfx::Chirp(_) => "chirp",
            Sfx::Settle => "settle",
            Sfx::Shop(_) => "shop",
            Sfx::Collapse => "collapse",
            Sfx::Crunch(_) => "crunch",
            Sfx::Dent => "dent",
            Sfx::Plate(_) => "plate",
            Sfx::Catch => "catch",
            Sfx::Crackle => "crackle",
            Sfx::Mend => "mend",
            Sfx::Cut => "cut",
            Sfx::Ember => "ember",
            Sfx::Douse => "douse",
            Sfx::FlameOut(_) => "flameOut",
            Sfx::Lit(_) => "lit",
            Sfx::Alarm => "alarm",
            Sfx::Crumple(_) => "crumple",
        }
    }
}
/// What the sim asks the outside world to do. The app drains `Game::events` every frame.
/// `at: None` means your own mech: full and centred.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Say {
        line: String,
        force: bool,
        delay: f32,
    },
    Sfx {
        sfx: Sfx,
        at: Option<V3>,
    },
    /// The feel table's sound columns: the sub-bass, the loops' duck, the pad's rumble (ms).
    Thump {
        bass: f32,
        duck: f32,
        haptic: f32,
        at: Option<V3>,
    },
    FusionSound {
        on: bool,
        p: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub key: Wpn,
    pub def: &'static WeaponDef,
    pub mount: Sec,
    pub cd: f32,
    pub ammo: i32,
    pub dead: bool,
    /// Which of its category this one is (missile racks alternate sides).
    pub side: i32,
    pub burst_left: i32,
    pub burst_t: f32,
    pub burst_aim: V3,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub pos: V3,
    pub from: V3,
    pub lifted: bool,
    pub yaw: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitBy {
    Punch,
    Stomp,
    /// The OOPS BUTTON.
    Light,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwingPhase {
    Windup,
    Recover,
}
/// Knocked down: falling, lying until mashed up, rising. `pose` is the body's lean, drawn like a
/// death's topple (without the dying).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DownPhase {
    #[default]
    Falling,
    Lying,
    Rising,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Down {
    pub phase: DownPhase,
    pub t: f32,
    pub pose: Dying,
    pub buckle: f32,
    /// How far the mashing has heaved it up, 0 to 1 (up).
    pub up: f32,
    pub last_press: f32,
    /// The player's A last frame, so a hold counts once.
    pub held: bool,
    /// Rising, 0 to 1.
    pub rise: f32,
    /// How fast the get-up is moving (its spring's speed).
    pub pv: f32,
    /// When it hit the ground (its `t`): the mash counts from a moment after, once the body
    /// has finished tumbling.
    pub lay: f32,
    /// The get-up as drawn, 0 flat on its back to 1 standing: it follows the heaves (up to on one
    /// knee) and then the rise, smoothly, so each press visibly shoves it on and it sinks back
    /// when the presses stop.
    pub p: f32,
    /// The heading it falls backward from: the blow turns it as it goes over.
    pub yaw_to: f32,
    /// Where the blow landed (the world point the wrecking ball met), for how it tumbles.
    pub hit: Option<V3>,
}
/// A wrecking-ball fist on its chain: which arm, which way it flies, how far out it is, whether
/// it is coming back, and where it is.
#[derive(Clone, Copy, Debug)]
pub struct Flail {
    pub arm: Sec,
    pub dir: V3,
    pub out: f32,
    pub back: bool,
    pub at: V3,
}
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    pub t: f32,
    pub phase: SwingPhase,
    pub arm: Option<Sec>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct FusionScan {
    pub mech: Option<MechId>,
    pub t: f32,
    pub off: f32,
    pub on: bool,
    pub slipping: bool,
    pub end: V3,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct JetState {
    pub charge: f32,
    pub blasted: bool,
    pub top: f32,
    pub fly: [f32; 2],
    pub lock: Option<MechId>,
    /// The lock is real: this charge lands on it.
    pub on: bool,
    /// Where this flight (or this charge) comes down, when, and on whom.
    pub at: Option<V3>,
    pub at_t: f32,
    pub at_mech: Option<MechId>,
    pub base: Option<f32>,
    pub used: f32,
    pub away: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Dying {
    pub t: f32,
    pub exploded: bool,
    pub angle: f32,
    pub drop: f32,
    pub buckle: f32,
    pub fall_yaw: f32,
    pub roll: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Flash {
    pub frame: u64,
    pub p: V3,
    pub dir: V3,
    pub big: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiState {
    Fight,
    Search,
}
#[derive(Clone, Copy, Debug)]
pub struct Ai {
    pub aware: bool,
    pub seen: bool,
    pub state: AiState,
    pub profile: Profile,
    /// A target on the range that never wakes or moves.
    pub still: bool,
    pub strafe: f32,
    pub strafe_t: f32,
    pub jitter: f32,
    pub cool_t: f32,
    pub hit_at: Option<f32>,
    pub lock_t: f32,
    pub aim_phase: Option<f32>,
    pub hot: bool,
    pub wp: Option<[f32; 2]>,
    pub beam_aim: V3,
    /// Where it believes its target is, and how fast it was going.
    pub belief: Option<(V3, [f32; 2], f32)>,
    pub last_seen: f32,
    pub look_t: f32,
    pub react_at: Option<f32>,
    pub shout_at: Option<f32>,
    pub jump: Option<(f32, f32)>,
    pub jump_cd: f32,
    pub cover: Option<([f32; 2], f32)>,
    pub cover_look_t: f32,
    pub cover_cd: f32,
    pub ridge: Option<[f32; 2]>,
    pub ridge_look_t: f32,
    pub move_off: Option<[f32; 2]>,
    pub flipped_at: Option<f32>,
    pub flip_t: f32,
    pub shots: i32,
    pub shots_at: i32,
    /// The enemy it is fighting: the nearest it has seen, or whoever last hit it. None: no
    /// enemy yet (it patrols).
    pub target: Option<MechId>,
    /// What it's been told to do, in a city game (`raid.rs`).
    pub order: Option<crate::raid::Order>,
}

#[derive(Clone, Debug)]
pub struct Mech {
    pub ch: &'static Chassis,
    pub geo: Geo,
    pub team: u8,
    pub alive: bool,
    /// Mending, near one of its side's cities (`city.rs`).
    pub mending: bool,
    /// Its death is over: it is a wreck now.
    pub gone: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vy: f32,
    /// The legs' heading; the torso's twist and pitch on top.
    pub yaw: f32,
    pub twist: f32,
    pub pitch: f32,
    pub speed: f32,
    pub throttle: f32,
    /// The drive (`drive.rs`): the speed the stick asks for this frame, the footfall's push in
    /// progress, how long a gap has been open with no footfall, and the hull's lean into the ask.
    pub ask: f32,
    pub drv: crate::drive::Push,
    pub drv_wait: f32,
    pub drive_lean: Spring,
    pub heat: f32,
    pub fuel: f32,
    pub jetting: bool,
    pub air: bool,
    pub shutdown: bool,
    pub was_air: bool,
    pub centring: bool,
    pub air_t: f32,
    pub hp: [f32; Sec::N],
    pub max: [f32; Sec::N],
    pub sink_rate: f32,
    pub max_speed: f32,
    pub jets: u8,
    pub w: Vec<Weapon>,
    // The gait (gait.rs): planted feet, the distance clock, the drawn body.
    pub feet: [Foot; 4],
    pub cyc: f32,
    pub bob: f32,
    pub lean: f32,
    pub sway: f32,
    pub hip_yaw: f32,
    pub surge: f32,
    pub last_yaw: f32,
    /// Which way it walks, off the way it faces (rad, left positive): 0 ahead, the way every
    /// demigod walked before aim and walk (docs/specs/14-aim-and-walk.md). Sideways is a strafe,
    /// pi a backpedal; the feet step that way (`gait::rest_foot`).
    pub walk: f32,
    /// A dash under way, or landing from one (`dash.rs`, docs/specs/15-dash.md).
    pub dash: Option<crate::dash::Dash>,
    pub run_k: f32,
    pub run_lean: f32,
    pub step_at: f32,
    pub dig: f32,
    pub slide: f32,
    pub p_walk: f32,
    pub p_drop: f32,
    pub p_mean: f32,
    pub p_vault: Option<f32>,
    pub p_ahead: f32,
    pub torso_drop: f32,
    pub torso_nod: f32,
    pub hull: Option<Spring>,
    pub torso: Option<Spring>,
    // Beams and the melt, which is the target's.
    pub melt: f32,
    pub melt_at: f32,
    pub melt_rate: f32,
    pub melt_frame: u64,
    pub beam_on: bool,
    pub beaming: bool,
    pub beam_mech: Option<MechId>,
    /// Seconds its lasers have charged (docs/specs/18-lasers.md), the next grain of the charge's
    /// feel, and the spots lances have left glowing on it.
    pub charge: f32,
    pub charge_grain: f32,
    /// Its lasers let go: the frame, and how full they were (the guns kick back by it).
    pub lanced: (u64, f32),
    pub hot: Vec<HotSpot>,
    pub fusion: FusionScan,
    pub melee: Option<Swing>,
    pub melee_cd: f32,
    /// A wrecking-ball fist out on its chain.
    pub flail: Option<Flail>,
    /// Seconds left staggering from a wrecking ball: legs buckled, no walking, slow turns.
    pub stagger: f32,
    /// Moving slowly enough to step round homes (`wreck::CAREFUL`), and what's left of the hitch
    /// in its stride after wading through a storey (s).
    pub careful: bool,
    pub hitch: f32,
    /// Thrown off its feet by a wrecking ball: in the air until it meets the ground itself (not
    /// the terrain-following snap), then a skid.
    pub thrown: bool,
    /// Seconds left skidding: its feet slide with it, scraping, until the shove dies down.
    pub skid: f32,
    pub last_arm: Sec,
    pub last_hit: Option<HitBy>,
    /// When it last destroyed another mech (the game's time; very negative if never): its eyes
    /// look pleased a beat after.
    pub kill_t: f32,
    pub jet: JetState,
    pub push: [f32; 2],
    /// Carrying an ember of its side's flame, and how long it has stood for one (`raid.rs`).
    pub ember: bool,
    pub ember_t: f32,
    pub squash: Spring,
    pub wob_p: Spring,
    pub wob_r: Spring,
    pub sag: Spring,
    pub tilt_p: Spring,
    pub tilt_r: Spring,
    pub tilt_was: Option<(f32, f32)>,
    pub scramble: f32,
    pub flash: Flash,
    pub dying: Option<Dying>,
    /// Knocked down (a wrecking ball): disabled until mashed back up.
    pub down: Option<Down>,
    /// Your own view stays where the fall left it until the debrief.
    pub fallen: Option<Dying>,
    pub ai: Ai,
}
impl Mech {
    pub fn key(&self) -> Ch {
        self.ch.key
    }
    pub fn scale(&self) -> f32 {
        self.ch.scale
    }
    pub fn view_yaw(&self) -> f32 {
        self.yaw + self.twist
    }
    pub fn pos(&self) -> V3 {
        v3(self.x, self.y, self.z)
    }
    pub fn radius(&self) -> f32 {
        self.geo.radius * self.ch.scale
    }
    pub fn top(&self) -> f32 {
        // Lying down, it's low.
        let lie = self.down.map_or(0., |d| d.pose.angle / DOWN_ANGLE);
        self.y + self.geo.height * self.ch.scale * (1. - 0.65 * lie)
    }
    /// The roof as drawn, where a stomp's soles land (`top` is the cylinder shots meet).
    pub fn roof(&self) -> f32 {
        self.y + (self.top() - self.y) * ROOF[self.key().i()] / self.geo.height
    }
    /// The soles: under it on the ground, up under the body in a jump or a fall.
    pub fn soles(&self) -> f32 {
        let hang = self.air && self.dash.is_none() && self.down.is_none();
        self.y + if hang { LEGS_UP * self.ch.scale } else { 0. }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub kind: WKind,
    pub wpn: Wpn,
    pub p: V3,
    pub v: V3,
    pub owner: MechId,
    pub target: Option<MechId>,
    pub dmg: f32,
    pub life: f32,
    pub smoke: f32,
    pub age: f32,
    pub vid: u32,
    pub guided: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PKind {
    Smoke,
    Fire,
    Spark,
    Debris,
    Shock,
    Dust,
    Flame,
}
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub p: V3,
    pub v: V3,
    pub life: f32,
    pub life0: f32,
    pub size: f32,
    pub grav: f32,
    pub col: [f32; 3],
    pub kind: PKind,
    /// Its own turn (radians, 0 to TAU), set when it's made and kept: what it's drawn turned by
    /// (bug 12: drawn by its place in the list, every one after a particle that went jumped to a
    /// new turn, and they flickered).
    pub turn: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Arm,
    ULeg,
    LLeg,
    Foot,
    Plate,
}
#[derive(Clone, Copy, Debug)]
pub struct Debris {
    pub part: Part,
    pub ch: Ch,
    /// Whose it was (its paint is its side's).
    pub team: u8,
    pub scale: f32,
    pub p: V3,
    pub v: V3,
    pub rot: V3,
    pub spin: V3,
    pub landed: bool,
    pub bounced: bool,
    pub t: f32,
    pub life: f32,
}
#[derive(Clone, Debug)]
pub struct Wreck {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub ch: Ch,
    /// Whose it was (its paint is its side's).
    pub team: u8,
    pub scale: f32,
    pub t: f32,
    pub roll: f32,
    pub pops: Vec<f32>,
    pub big_pop: Option<f32>,
    pub settle: f32,
    /// How many pieces a surgeon's arm has cut off it (`print::cut`).
    pub cut: u32,
    /// Its own number, for as long as it lies there.
    pub id: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub a: V3,
    pub b: V3,
    pub target: MechId,
    pub shooter: MechId,
    pub t: f32,
    pub dur: f32,
    pub hit: bool,
    pub seed: f32,
}
/// A laser's lance, drawn as it thins away (docs/specs/18-lasers.md).
#[derive(Clone, Copy, Debug)]
pub struct Lance {
    pub a: V3,
    pub b: V3,
    pub col: [f32; 3],
    pub w: f32,
    pub t: f32,
    pub stutter: f32,
    /// How full a charge it was, 0 to 1.
    pub k: f32,
}
/// Where a lance hit, glowing on the armour: in the torso's frame, unscaled (`at`), how old (s),
/// and how big a charge made it (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct HotSpot {
    pub at: V3,
    pub t: f32,
    pub k: f32,
}
/// A glow drawn this frame: a charging muzzle, a hot spot.
#[derive(Clone, Copy, Debug)]
pub struct Glow {
    pub p: V3,
    pub r: f32,
    pub col: [f32; 3],
    /// At a muzzle (the renderer moves your own to the barrels you see).
    pub muzzle: bool,
    /// Charging, how full (0 to 1): sparks are drawn into it.
    pub fill: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct CBeam {
    pub a: V3,
    pub b: V3,
    pub col: [f32; 3],
    pub w: f32,
}
#[derive(Clone, Debug)]
pub struct Msg {
    pub text: String,
    pub t: f32,
    pub warn: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Scorch {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub shots: f32,
    pub hits: f32,
    pub dealt: f32,
    pub taken: f32,
    pub kills: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Brief,
    Play,
    Over,
    Debrief,
}
/// A guided volley, flown from its nose camera.
#[derive(Clone, Copy, Debug)]
pub struct Guide {
    pub vid: u32,
    pub yaw: f32,
    pub pitch: f32,
    pub dir: V3,
    pub pos: V3,
    pub nose: V3,
    pub lost: f32,
    pub fuel: f32,
    pub n: usize,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DeathInfo {
    pub melee: Option<HitBy>,
    pub shutdown: bool,
    pub foe_shutdown: bool,
}
#[derive(Clone, Debug, Default)]
pub struct VoiceBook {
    pub last_dry: Option<f32>,
    pub used: Vec<&'static str>,
}

/// What you're controlling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    /// In your demigod (`Game::player`): the cockpit.
    #[default]
    Mech,
    /// Driving the digger. In Free Play's DIGGER your demigod is parked off the field; in a city
    /// game the one you were last in thinks for itself.
    Digger,
    /// Up at a city's crane (which city); your demigod (the one you were last in) thinks for
    /// itself.
    Surgeon(usize),
    /// Watching a battle with the free camera; your demigod is parked off the field, and the
    /// match ends when either side is gone.
    Watch,
}
pub struct Game {
    pub state: State,
    pub paused: bool,
    pub won: bool,
    pub end_t: f32,
    pub mechs: Vec<Mech>,
    /// The demigod you are in (or were last in, while you're up at a crane): an index into
    /// `mechs`. `PLAYER` (0) at the start; jumping in changes it (`city.rs`).
    pub player: MechId,
    pub shots: Vec<Shot>,
    pub parts: Vec<Particle>,
    pub debris: Vec<Debris>,
    pub wrecks: Vec<Wreck>,
    pub pulses: Vec<Pulse>,
    /// Continuous beams, redrawn every frame they're on.
    pub cbeams: Vec<CBeam>,
    pub lances: Vec<Lance>,
    /// Glows, redrawn every frame they're on.
    pub glows: Vec<Glow>,
    pub msgs: Vec<Msg>,
    pub scorch: Vec<Scorch>,
    pub scorch_at: usize,
    pub eye: V3,
    pub view: V3,
    pub aim: V3,
    pub aim_mech: Option<MechId>,
    pub target: Option<MechId>,
    pub lock: bool,
    pub lock_on: bool,
    pub flash: f32,
    pub shake: f32,
    pub kick: f32,
    pub white_flash: f32,
    pub hit_mark: f32,
    pub hit_stop: f32,
    pub twist_rate: f32,
    pub last_twist: f32,
    pub beam_on_at: Option<f32>,
    pub bob: Spring,
    pub bob_in: Spring,
    pub zoom: bool,
    pub reduced_motion: bool,
    /// Play on the diggable ground (docs/specs/09-ground.md), not the old height map. Kept when a
    /// match starts, like the difficulty.
    pub grid_ground: bool,
    /// The diggable ground at 2 m, not 4 (DEVELOPER, GROUND DETAIL). Kept the same way.
    pub grid_fine: bool,
    /// How the digger's tunnels are bored and ridden (DEVELOPER's). Kept the same way.
    pub dig_opts: crate::digger::DigOpts,
    /// How the cities' buildings come (docs/specs/13-furnace-and-surgeon.md; DEVELOPER's
    /// BUILDING): by themselves, or placed by you. Kept the same way.
    pub build: crate::print::Build,
    /// No dashing (docs/specs/15-dash.md; DEVELOPER's DASH OFF). Kept the same way.
    pub no_dash: bool,
    /// At home, outside your demigod (docs/specs/30-outside-at-home.md).
    pub stroll: crate::stroll::Stroll,
    /// The demo, and how far along it is (`tour.rs`); none outside it.
    pub tour: Option<crate::tour::Tour>,
    /// The stress test is on (`stress`): it keeps itself at its worst; when it next tops itself
    /// up (s), and which way out from its city each side comes from.
    pub stress: bool,
    pub stress_t: f32,
    /// Until the nearest burning home next crackles (`bite::burn`).
    pub crackle_t: f32,
    /// Until the robots next look for something to fetch (`haul.rs`).
    pub haul_t: f32,
    /// Where the ground moved this frame, for what stands on it (`under.rs`).
    pub moved: Vec<crate::under::Moved>,
    /// The rival's raids under way, when the next goes (game time), and until orders are next
    /// looked at (`raid.rs`).
    pub raids: Vec<crate::raid::Raid>,
    pub raid_next: f32,
    pub raid_look: f32,
    pub stress_side: [V3; 2],
    /// How many robots the stress test keeps (as many as it started with).
    pub stress_bots: usize,
    /// What you're controlling (`Seat`): the controls, the camera and the HUD follow it.
    pub seat: Seat,
    /// The digger (docs/specs/09-ground.md, part 4), if there is one in the world; you drive it
    /// in `Seat::Digger` (`state::dig_mode`).
    pub digger: Option<crate::digger::Digger>,
    /// Every tunnel's path (`tube.rs`): what the digger rides through them.
    pub tubes: crate::tube::Tubes,
    /// The tiny robots, their camps, and the ore the digger has cut for them (`crowd.rs`).
    pub crowd: crate::crowd::Crowd,
    /// The cities, each with its surgeon (`city.rs`).
    pub cities: Vec<crate::city::City>,
    /// The chunks of ore in the ground, and dug out of it (`ore.rs`).
    pub chunks: Vec<crate::ore::Chunk>,
    /// Rubble from broken homes and shacks, lying where it fell (`wreck.rs`).
    pub rubble: Vec<crate::wreck::Rubble>,
    /// Places in the cities' print queues, counted (`print.rs`).
    pub print_seq: u32,
    /// The last wreck's number.
    pub wreck_seq: u32,
    /// Your demigod destroyed: seconds until you're back up at a crane.
    pub up_in: Option<f32>,
    pub guide: Option<Guide>,
    pub m_down: bool,
    pub m_at: f32,
    pub m_vid: u32,
    pub volley_seq: u32,
    pub last_volley: u32,
    pub time: f32,
    pub frame: u64,
    pub ter: Terrain,
    pub biome: Biome,
    pub time_of_day: TimeOfDay,
    pub weather: Weather,
    pub pal: Light,
    pub ramp: Option<(Light, Light, f32)>,
    /// The times of day a ramp runs between (the renderer blends their palettes the same way).
    pub ramp_tod: Option<(TimeOfDay, TimeOfDay)>,
    pub rng: Rng,
    pub events: Vec<Event>,
    pub input: Input,
    pub diff: Diff,
    /// The mission (an index into MISSIONS), or Free Play.
    pub mission: Option<usize>,
    pub stats: Stats,
    pub farthest_shove: f32,
    /// How many times you fell.
    pub fell: u32,
    /// The odd things you did, till the hall has them (`records.rs`).
    pub odds: crate::records::Odds,
    pub punch_ready: bool,
    pub death: DeathInfo,
    pub last_kill: Option<Option<HitBy>>,
    /// Every foe you brought down yourself, and how (`deeds.rs`).
    pub deeds: Vec<crate::deeds::Did>,
    /// The two of you at the biggest of them.
    pub moment: Option<Box<crate::deeds::Moment>>,
    /// How the last city you lost felt about you as it fell.
    pub last_felt: Option<crate::deeds::Feeling>,
    pub voice: VoiceBook,
}
impl Game {
    pub fn p(&self) -> &Mech {
        &self.mechs[self.player]
    }
    pub fn pm(&mut self) -> &mut Mech {
        &mut self.mechs[self.player]
    }
    pub fn sfx(&mut self, sfx: Sfx, at: Option<V3>) {
        self.events.push(Event::Sfx { sfx, at });
    }
    /// A sound placed at a mech: your own is centred, anyone else's is where it is.
    pub fn sfx_by(&mut self, who: MechId, sfx: Sfx, at: V3) {
        self.sfx(sfx, if who == self.player { None } else { Some(at) });
    }
    pub fn say(&mut self, line: impl Into<String>, force: bool, delay: f32) {
        self.events.push(Event::Say {
            line: line.into(),
            force,
            delay,
        });
    }
    pub fn verdict(&self) -> Verdict {
        if self.won {
            if self.stats.taken <= 0. {
                Verdict::Untouched
            } else if matches!(self.last_kill, Some(Some(HitBy::Punch | HitBy::Stomp))) {
                Verdict::Punched
            } else {
                Verdict::Won
            }
        } else if self.death.shutdown && self.death.foe_shutdown {
            Verdict::Awkward
        } else if self.death.melee == Some(HitBy::Stomp) {
            Verdict::Flattened
        } else {
            Verdict::Lost
        }
    }
    pub fn enemies_left(&self) -> usize {
        self.mechs.iter().filter(|m| m.team != 0 && m.alive).count()
    }
    /// The player's side still standing, the player's own mech not counted.
    pub fn allies_left(&self) -> usize {
        self.mechs
            .iter()
            .enumerate()
            .filter(|(i, m)| *i != self.player && m.team == 0 && m.alive)
            .count()
    }
    /// Whether an AI may take this mech as its target (a parked spectator's is out of it).
    pub fn targetable(&self, id: MechId) -> bool {
        self.mechs[id].alive && !(self.parked() && id == self.player)
    }
    /// Watching a battle, not playing (`state::spectate`).
    pub fn watching(&self) -> bool {
        self.seat == Seat::Watch
    }
    /// Driving the digger (`state::dig_mode`).
    pub fn digging(&self) -> bool {
        self.seat == Seat::Digger
    }
    /// The city whose crane you're up at, if you are (`city.rs`).
    pub fn surgeon(&self) -> Option<usize> {
        match self.seat {
            Seat::Surgeon(c) => Some(c),
            _ => None,
        }
    }
    /// Your demigod (`player`) is parked off the field: you're watching, or in Free Play's
    /// DIGGER. Nobody targets it.
    pub fn parked(&self) -> bool {
        self.watching() || (self.digging() && !self.city_game())
    }
    /// You're out of your demigod (`player`) and it thinks for itself: up at a surgeon, or in the
    /// digger in a city game.
    pub fn away(&self) -> bool {
        self.surgeon().is_some() || (self.digging() && self.city_game())
    }
    /// A city game (Free Play's CITY): a sandbox that never ends, where losing your demigod
    /// puts you back up at a crane.
    pub fn city_game(&self) -> bool {
        !self.cities.is_empty()
    }
}
