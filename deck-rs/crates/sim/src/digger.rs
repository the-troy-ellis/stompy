//! The digger (docs/specs/09-ground.md, part 4): the demigod that can't really fight and is all
//! about satisfying movement (the owner). Its look (the owner, 2026-11-30): an armadillo-like robot
//! that curls up into a ball to roll and dig; its scoops are spines down its back when it walks
//! and a ring of buckets round the ball when it digs. For the sim it is still a
//! ball 6 m across. Its digging is engaged by holding RT, which puts the buckets out (the owner):
//! with them in, it rolls along its own tunnels without cutting into the ground round them. It
//! rolls freely on the surface and in its tunnels, digs in, bores a tunnel 6 m across as it goes
//! at the angle the right stick tilts it to (centred, level: it holds its depth), comes out where
//! it digs up through the surface or bursts straight up on A, and on the surface scoops bites that
//! chain in a rhythm. Its attacks are its movement: ground that gives way under a demigod
//! knocks it down (a pit, a tunnel, a slam's pit), and so does ramming one fast (`ram`).
//!
//! Played in free play in place of your mech, which is parked off the field (`state::dig_mode`).
use crate::data::*;
use crate::dig::{bite_feel, crater_by, replant};
use crate::effects::particle;
use crate::feel::feel;
use crate::game::*;
use crate::ground::{Bite, Mat};
use crate::math::*;
use crate::spring::Spring;
use crate::tube::At;

/// The ball's radius: its tunnel is 6 m across.
pub const R: f32 = 3.;
/// How far its middle rides off the ground when rolling (its ride wheels' reach): well under a
/// tunnel's radius, so it rolls along its tunnels clear of the roof and walls (a tunnel's walls on
/// the 2 m grid come in a little from the 3 m it bores).
pub const ROLL_R: f32 = 2.2;
/// How fast the buckets go out and in (a share a second).
const BUCKETS: f32 = 6.;
/// Its digging angle (the owner, 2026-11-30: "the digging depth should be controlled by the
/// right joystick ... so you have finer control of the angles"): the stick's full tilt digs this
/// steep (66°), up or down; centred, level. How fast the angle follows the stick (radians a
/// second), so its tunnels bend rather than kink.
pub const PITCH_MAX: f32 = 1.15;
const PITCH_RATE: f32 = 2.2;
/// On the ground with the buckets out, the stick tilted down past this digs it in at that angle.
const PITCH_IN: f32 = -0.3;
/// Diving in on B, it goes in this steeply and this fast until it's this deep (or for at most
/// `DIVE_T`), so it's under a roof before it takes the stick's angle.
const DIVE_PITCH: f32 = -0.9;
const DIVE_SPEED: f32 = 12.;
const DIVE_DEPTH: f32 = 6.;
const DIVE_T: f32 = 1.2;
const GRAV: f32 = 18.;
/// Its speeds, slowest to fastest (the owner): digging, rolling on the surface, rolling through
/// its tunnels, so the tunnels are the quickest way about.
///
/// Rolling on the surface: the stick's push, the most it pushes to (72 km/h), the most it goes
/// downhill (115), how fast it turns, the drag.
const ROLL_ACC: f32 = 11.;
const ROLL_PUSH_MAX: f32 = 20.;
const ROLL_MAX: f32 = 32.;
const ROLL_TURN: f32 = 2.3;
const ROLL_DRAG: f32 = 0.18;
/// Rolling through its tunnels with the buckets in: a harder push to more (122 km/h), the most
/// it goes (150), less drag.
const TUNNEL_ACC: f32 = 18.;
const TUNNEL_PUSH_MAX: f32 = 34.;
const TUNNEL_MAX: f32 = 42.;
const TUNNEL_DRAG: f32 = 0.06;
/// How fast it swings its rolling round to where it faces (its grip).
const GRIP: f32 = 3.5;
/// Hitting a steep bank this hard with the buckets out digs it in.
const DIVE_HIT: f32 = 8.;
/// Boring underground: its top speed (43 km/h, less through earth and rock), how fast it gets
/// there, how fast it turns.
const BORE_MAX: f32 = 12.;
const BORE_ACC: f32 = 9.;
const BORE_TURN: f32 = 1.7;
/// Bursting out: how hard it's thrown up.
const BURST_UP: f32 = 15.;
/// The camera: how fast the right stick swings it (radians a second), how long it holds where
/// it was swung, and how quickly it follows the way the digger's going.
const CAM_SWING: f32 = 2.4;
const CAM_HOLD: f32 = 1.;
const CAM_FOLLOW: f32 = 1.;
/// A hop on A, on the surface.
const HOP: f32 = 8.;
/// Walking, standing (the owner, 2026-12-01: "Lets try out walking as its own thing with the spin
/// up / boost as an option"): slow and sure-footed. Its top speed ahead (16 km/h) and back, how
/// quickly it gets there and stops, how fast it turns on the spot, and the steepest ground it
/// walks up (the normal's height: about 50°).
pub const WALK_MAX: f32 = 4.5;
const WALK_BACK: f32 = 2.2;
const WALK_ACC: f32 = 18.;
const WALK_TURN: f32 = 7.;
const WALK_SLOPE: f32 = 0.64;
/// Told to stand up while rolling fast, it brakes this hard (m/s²) until it's slow enough to.
const UNCURL_BRAKE: f32 = 22.;
/// Its gait: a step cycle this long (m), each foot in the air this share of it, lifted this high,
/// its feet this far out from its middle.
const STRIDE: f32 = 2.8;
const SWING: f32 = 0.4;
const FOOT_LIFT: f32 = 0.55;
pub const FOOT_X: f32 = 0.85;
/// Spinning up (LT held): it braces and stops (m/s²), its spin builds to full in `REV_T`
/// seconds; let go and it launches at up to `BOOST` (108 km/h), or `BOOST_MIN` from a short rev
/// (a rev shorter than `REV_MIN` of full does nothing). It aims while it revs.
pub const REV_T: f32 = 0.8;
const REV_MIN: f32 = 0.15;
const REV_BRAKE: f32 = 30.;
const REV_TURN: f32 = 2.;
pub const BOOST: f32 = 30.;
const BOOST_MIN: f32 = 12.;
/// The gyro (the owner, 2026-12-01: "Would it be a fun mechanic if the center section can spin
/// and act as a gyro when rolling fast?"; "Give it a try"). LT spins up the bucket wheel in its
/// middle; standing still, it braces (slower than `BRACE`, m/s) and launches as before; moving,
/// it rolls on, steadied: it steers stiffer at speed (by up to this share), and can ride walls
/// (faster than `WALL_MIN`, pressed to them at `CLING` m/s², gravity eased by `WALL_GRAV` of
/// itself). Let go and the spin dumps: on the ground `DUMP` m/s more (at least a launch from
/// still), in the air a dash of `DASH` m/s once a jump.
const BRACE: f32 = 3.;
const GYRO_STIFF: f32 = 0.55;
const WALL_MIN: f32 = 9.;
const CLING: f32 = 10.;
const WALL_GRAV: f32 = 0.6;
/// On the gyro, of what it hits a wall with, this share carries it up the wall.
const WALL_CARRY: f32 = 0.8;
const DUMP: f32 = 14.;
const DASH: f32 = 14.;
/// Acrobatics (the owner: "I also want it to feel more acrobatic. The way you can shoot out of a
/// tunnel and get airborne on the surface has some fun potential"). In the air the stick flips
/// and rolls it (radians a second, slower with the gyro spun: it resists turning); landed after
/// whole turns within `CLEAN` radians of upright, each turn is `TRICK_BONUS` m/s more (up to
/// three); landed mid-turn it skids and keeps `WIPE` of its speed. B in the air slams it down at
/// `SLAM` m/s; A on a wall kicks it off at `WALL_JUMP`; a tunnel's mouth flings it up `KICK` m/s
/// (and more the faster it's going).
const FLIP_RATE: f32 = 8.4;
const CLEAN: f32 = 0.6;
const TRICK_BONUS: f32 = 4.;
const WIPE: f32 = 0.55;
const SLAM: f32 = 28.;
const WALL_JUMP: f32 = 9.;
const KICK: f32 = 5.;
/// Climbing (the owner, 2026-12-02: "I think the digger should be able to roll climb up walls"):
/// curled, with the stick held into a wall (buckets in), its grip takes it up the wall, up to
/// `CLIMB_TOP` m/s (`CLIMB_TOP_GYRO` on the gyro) at `CLIMB_ACC`, most of its weight held (only
/// `CLIMB_WEIGHT` of it still pulls). Held at an angle to the wall, it climbs at that angle. Let go
/// and it drops off. Not overhangs. A bucket bites every `CLIMB_GRAIN` s: a scrape, a tick in the
/// hands, grit falling.
const CLIMB_TOP: f32 = 6.;
const CLIMB_TOP_GYRO: f32 = 10.;
const CLIMB_ACC: f32 = 16.;
const CLIMB_WEIGHT: f32 = 0.2;
const CLIMB_GRAIN: f32 = 0.12;
/// Off the top of a wall it's climbing: carried on over the lip at this (m/s, toward where the
/// wall was), still going up at least `MANTLE_UP`.
const MANTLE: f32 = 4.;
const MANTLE_UP: f32 = 2.5;
/// Its attacks (the owner, 2026-12-01, of making its movement count in a fight: "1 and 2 feel
/// like a natural fit"). Rammed into a demigod at more than `RAM_MIN` m/s (closing on it), it
/// shoves it and staggers it; at `RAM_KNOCK` (86 km/h: a launch, a dump, downhill, a fling) it
/// knocks it down; slammed down onto one, it goes down too. It bounces off and is dazed for
/// `RAM_DAZE` s. A slam digs a pit where it lands, `SLAM_PIT` m in radius at the least (a metre
/// more the harder it came down: it can't land nearer than about 4.6 m from a demigod's middle
/// without landing on it, so the pit must reach that far): feet in it that drop `TRIP` go down.
const RAM_MIN: f32 = 10.;
const RAM_KNOCK: f32 = 24.;
const RAM_SHOVE: f32 = 9.;
const RAM_DAZE: f32 = 0.5;
const SLAM_PIT: f32 = 5.;
/// Sensing ore: how far, and how often it feels round.
pub const SENSE: f32 = 20.;
const SENSE_T: f32 = 0.4;
/// Without the gyro (the owner, 2026-12-01: "the digger rolling and tumbling when the gyro isn't
/// engaged and when it is it rolls upright or banks along curves and roll smoothly through
/// tunnels"): a hard hit (faster than `RATTLE` m/s into it) bounces it back this share and
/// knocks it wobbling. On the gyro it doesn't bounce, the wobble dies at once, and it leans into
/// curves at most `LEAN_MAX` radians.
const RATTLE: f32 = 6.;
const BOUNCE: f32 = 0.2;
const LEAN_MAX: f32 = 0.6;
/// Its spin is its own (the owner: "Should we have some better physics for this one since its
/// very motion and control focused?"): how fast the ball's surface turns can differ from how fast
/// it goes, and the ground's grip pulls the two together, up to `SLIP_ACC` (m/s²). What grip takes
/// from the spin it gives to the speed, times `SPIN_I` (its spin's share of its weight), so a ball
/// spun up in place skids and then grips away, and one landing with spin carries on.
const SLIP_K: f32 = 25.;
const SLIP_ACC: f32 = 80.;
const SPIN_I: f32 = 0.4;
/// The most it moves in one step against the ground: faster than this a frame, it takes the frame
/// in smaller steps, so it can't pass through a wall at speed.
const SUBSTEP: f32 = 0.4;
/// A scoop chains if pressed within this window after the last; at most this many in a chain.
pub const CHAIN: (f32, f32) = (0.12, 0.75);
pub const CHAIN_MAX: u32 = 4;
/// How far the trail's points are apart, and how many it keeps (the camera follows it).
const TRAIL_STEP: f32 = 1.5;
const TRAIL_N: usize = 24;

/// How deep a point is: metres under where the surface was.
pub fn depth_at(g: &Game, p: V3) -> f32 {
    g.ter.undug(p.x, p.z) - p.y
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// On the surface, rolling or standing.
    Rolling,
    /// In the air: a hop, a lip, bursting out, dropping into a tunnel.
    Air,
    /// Boring underground with its buckets out, at the angle the right stick tilts it to.
    Under,
}

#[derive(Clone, Debug)]
pub struct Digger {
    /// Its middle.
    pub pos: V3,
    pub vel: V3,
    /// Where it faces, a yaw like a mech's: forward is (sin, cos).
    pub heading: f32,
    pub phase: Phase,
    /// Its digging angle underground, radians up (+) or down (-) from level.
    pub pitch: f32,
    /// The mouse's share of the digging angle (it moves it and it stays; the stick's springs
    /// back), cleared when the buckets go in.
    pub aim: f32,
    /// Seconds since it went into the ground, and how long a dive still takes it in steeply.
    pub under_t: f32,
    pub diving: f32,
    /// Digging engaged: RT held, the buckets out. Only then does it bore, dive or burst out.
    pub dig: bool,
    /// Curled up in a ball (X, or digging, or spinning up), or standing on its feet.
    pub ball: bool,
    /// How fast the ball's surface turns, m/s along where it faces: its speed when it grips, more
    /// when it's spun up, a skid between.
    pub roll_w: f32,
    /// The gyro: how far its middle wheel is spun up (LT held), 0 to 1 (0 not spinning).
    pub rev: f32,
    /// Riding a wall on the gyro, or climbing one: the wall's normal. None off one.
    pub wall: Option<V3>,
    /// Curled with the stick held into a wall: climbing it if it's on one (`CLIMB_TOP`); and
    /// until its next bucket bites.
    pub climbing: bool,
    pub climb_t: f32,
    /// In the air: how long, its tumble (a flip about its side, a roll about its way, radians)
    /// and how fast it's tumbling; whether it has dashed this jump, and whether it's slamming
    /// down.
    pub air_t: f32,
    pub tumble: [f32; 2],
    pub tumble_v: [f32; 2],
    pub dashed: bool,
    pub slam: bool,
    /// Its last clean landing's turns, and how long the HUD still shows them.
    pub trick: u32,
    pub trick_t: f32,
    /// Seconds since it was last against a tube's walls (a mouth flings it if it comes out
    /// going up), and a moment after a fling before another.
    pub tube_left: f32,
    pub kick_cool: f32,
    /// Ore it senses in the ground near it (the nearest piece, within `SENSE` m), worked out
    /// every `SENSE_T` s, and the time to its next ping.
    pub ore_near: Option<V3>,
    pub sense_t: f32,
    pub ping_t: f32,
    /// Dazed after ramming something (seconds left): the stick does nothing.
    pub daze: f32,
    /// Its wobble off true (about its side and its way, radians) and how fast: knocked by hard
    /// hits when the gyro's not spun, a free ball tumbling; the gyro holds it upright. And its
    /// lean into a curve on the gyro, like a wheel's (drawing, and the camera).
    pub wobble: [f32; 2],
    pub wobble_v: [f32; 2],
    pub lean: f32,
    /// A launch waiting for this frame's movement: the speed it goes at.
    pub launch: Option<f32>,
    /// Its feet, standing: planted where they landed, or swinging to the next spot. `feet_ok` is
    /// false when they aren't on the ground (curled, in the air): they're planted afresh under
    /// it when it stands.
    pub feet: [DigFoot; 2],
    pub feet_ok: bool,
    /// The gait's clock, 0 to 1 round a step cycle; it runs by the ground covered.
    pub cyc: f32,
    /// How far out the buckets are, 0 in to 1 out (drawing).
    pub buckets: f32,
    /// The ball's turn about its axle as it rolls (its two halves), for drawing.
    pub spin: f32,
    /// The bucket wheel's turn, and how fast it turns (radians a second): it spins as it bores
    /// and with each scoop.
    pub wheel: f32,
    pub wheel_v: f32,
    /// How far the arms hold the middle up (+1) or down (-1) from riding height, on a spring: down
    /// to dig down (diving, digging down, scooping), up to dig up (and bursting out).
    pub lift: Spring,
    /// Last frame's A, B and scoop, to see presses.
    pub was: [bool; 3],
    /// The scoop chain: how many, and the time since the last.
    pub chain: u32,
    pub since_scoop: f32,
    /// The scoop's swing, 1 at the bite falling to 0 (drawing).
    pub swing: f32,
    /// The time to the next grain of boring sound and rumble, and of the rush of speed.
    pub grain: f32,
    pub rush: f32,
    /// What it is boring through.
    pub mat: Mat,
    /// Where it has been lately, oldest first, a point every 1.5 m (the camera follows it).
    pub trail: Vec<V3>,
    /// Thrown up by bursting out: it lands with the biggest thunk it makes.
    pub popped: bool,
    /// The body's squash on a spring (drawing).
    pub squash: Spring,
    /// How uncurled it is: 0 a ball, 1 walking (slow on open ground, not digging) (drawing).
    pub open: f32,
    /// Which way the camera looks (a yaw like `heading`): the stick steers relative to it on
    /// the surface. It follows the way the digger's going; the right stick swings it round, and
    /// it holds there a moment before it follows again (`cam_hold`, seconds).
    pub cam_yaw: f32,
    pub cam_hold: f32,
    /// In a tube: rolling against its own round walls lately (seconds left), and where on which
    /// tube (`tube.rs`). There's no track: it rolls freely, and the tube is only the smooth
    /// shape of walls that are really there.
    pub in_tube: f32,
    pub tube_at: Option<At>,
    /// In a tube, how far round its wall it is (radians from the bottom, + up its left side,
    /// the way it faces), from where it really is: the half-pipe. Easing to 0 out of one.
    pub bank: f32,
    /// How well it's carving a bend this frame, 0 to 1 (feel and sound).
    pub carve: f32,
    /// A moment after coming out of the ground before it digs in again.
    pub dig_cool: f32,
    /// Turned round in a tube by holding back, until the stick goes forward again.
    pub turned: bool,
    /// What it did this frame, for the tests and the HUD: dived in, burst out, came out the top.
    pub last: Option<Did>,
}
/// A foot, standing.
#[derive(Clone, Copy, Debug, Default)]
pub struct DigFoot {
    pub pos: V3,
    pub from: V3,
    pub lifted: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    /// Curled up into a ball, stood up out of one.
    Curl,
    Uncurl,
    /// Launched after spinning up, or the gyro dumped into speed.
    Boost,
    /// The gyro dumped in the air: a dash.
    Dash,
    /// Landed clean after this many whole turns in the air, or landed mid-turn.
    Trick(u32),
    Wipe,
    /// Rammed a demigod: knocked it down (true), or shoved it (false).
    Ram(bool),
    /// Slammed down out of the air; kicked off a wall; flung up out of a tunnel's mouth.
    Slam,
    WallJump,
    Kick,
    /// A footfall, walking.
    Step,
    Dive,
    Burst,
    /// Dug up out through the surface.
    Out,
    Hop,
    Scoop(u32),
    Pop,
    Land,
}
impl Digger {
    pub fn new(pos: V3, heading: f32) -> Digger {
        Digger {
            pos,
            vel: V3::ZERO,
            heading,
            phase: Phase::Air,
            pitch: 0.,
            aim: 0.,
            under_t: 0.,
            diving: 0.,
            dig: false,
            ball: false,
            roll_w: 0.,
            rev: 0.,
            wall: None,
            climbing: false,
            climb_t: 0.,
            air_t: 0.,
            tumble: [0.; 2],
            tumble_v: [0.; 2],
            dashed: false,
            slam: false,
            trick: 0,
            trick_t: 0.,
            tube_left: 9.,
            kick_cool: 0.,
            ore_near: None,
            sense_t: 0.,
            ping_t: 0.,
            daze: 0.,
            wobble: [0.; 2],
            wobble_v: [0.; 2],
            lean: 0.,
            launch: None,
            feet: [DigFoot::default(); 2],
            feet_ok: false,
            cyc: 0.45,
            buckets: 0.,
            spin: 0.,
            wheel: 0.,
            wheel_v: 0.,
            lift: Spring::new(60., 0.8),
            was: [false; 3],
            chain: 0,
            since_scoop: 9.,
            swing: 0.,
            grain: 0.,
            rush: 0.,
            mat: Mat::Air,
            trail: vec![pos],
            popped: false,
            squash: Spring::new(160., 0.35),
            open: 1.,
            cam_yaw: heading,
            cam_hold: 0.,
            in_tube: 0.,
            tube_at: None,
            bank: 0.,
            carve: 0.,
            dig_cool: 0.,
            turned: false,
            last: None,
        }
    }
    pub fn fwd(&self) -> V3 {
        v3(self.heading.sin(), 0., self.heading.cos())
    }
    /// Its speed over the ground.
    pub fn speed(&self) -> f32 {
        hypot2(self.vel.x, self.vel.z)
    }
    /// Whether there's ground over it: in a tunnel, not out under the sky.
    pub fn roofed(&self, g: &Game) -> bool {
        g.ter.height(self.pos.x, self.pos.z) > self.pos.y + ROLL_R + 0.5
    }
}
/// The digging angle the stick (and the mouse) asks for.
fn want_pitch(d: &Digger, i: &Input) -> f32 {
    clamp(
        clamp(i.pitch, -1., 1.) * PITCH_MAX + d.aim,
        -PITCH_MAX,
        PITCH_MAX,
    )
}

/// How fast it bores through each material: loose ground is quick, earth steady, rock and ore
/// slow it, its own tunnel is free.
fn bore_speed(m: Mat) -> f32 {
    match m.bite() {
        _ if m == Mat::Air => 1.15,
        Bite::Loose => 1.1,
        Bite::Earth => 0.9,
        Bite::Scrap => 0.8,
        Bite::Rock | Bite::Ore => 0.62,
        Bite::Bedrock => 0.,
    }
}
/// How strongly it is felt from where you are (you are the digger: always).
fn me(g: &mut Game, ev: Feel, k: f32) {
    feel(g, ev, None, k, 0., None, None);
}

/// One frame of the digger under your controls: X curls it up or stands it up, LT held spins it
/// up and letting go launches it, RT held puts the buckets out, a punch button scoops, the right
/// stick tilts its digging up or down, A hops (or bursts out), B dives in, the left stick steers.
pub fn step(g: &mut Game, i: &Input, dt: f32) {
    let Some(mut d) = g.digger.take() else {
        return;
    };
    d.last = None;
    // Climbing lasts while the stick is held (over a lip it may be off the wall a moment).
    if hypot2(i.thr, i.turn) < 0.3 || !d.ball {
        d.climbing = false;
    }
    let (a, b, scoop) = (i.jets, i.centre, i.punch);
    let (pa, pb, ps) = (a && !d.was[0], b && !d.was[1], scoop && !d.was[2]);
    d.was = [a, b, scoop];
    // X: curl up, or stand up (not while boring: the buckets are on the ball).
    if i.target && d.phase != Phase::Under {
        if d.ball {
            uncurl(g, &mut d);
        } else {
            curl(g, &mut d);
        }
    }
    // A fresh press of RT, not a hold. Digging curls it up: the buckets are round the ball.
    let engage = i.energy && !d.dig;
    d.dig = i.energy;
    if d.dig && !d.ball {
        curl(g, &mut d);
    }
    // LT: the gyro, anywhere but boring; let go and its spin dumps.
    let can_rev = d.phase != Phase::Under && !d.dig;
    if i.missile && can_rev {
        if !d.ball {
            curl(g, &mut d);
        }
        rev(g, &mut d, dt);
    } else if d.rev > 0. {
        if i.missile || d.rev < REV_MIN || d.dig {
            d.rev = 0.; // too short, or digging: nothing
            d.roll_w = d.vel.dot(d.fwd());
        } else {
            boost(g, &mut d, i);
        }
    }
    d.trick_t = (d.trick_t - dt).max(0.);
    if d.phase != Phase::Air {
        // On the ground (or in it), what's left of a tumble straightens out.
        for a in d.tumble.iter_mut() {
            *a *= (1. - 10. * dt).max(0.);
        }
        d.air_t = 0.;
    }
    d.kick_cool = (d.kick_cool - dt).max(0.);
    d.tube_left = if d.in_tube > 0. { 0. } else { d.tube_left + dt };
    // The mouse moves the digging angle and it stays there, until the buckets go in.
    d.aim = if d.dig {
        clamp(d.aim + i.pitch_by * 1.5, -PITCH_MAX, PITCH_MAX)
    } else {
        0.
    };
    d.dig_cool = (d.dig_cool - dt).max(0.);
    d.buckets = clamp(
        d.buckets + if d.dig { BUCKETS * dt } else { -BUCKETS * dt },
        0.,
        1.,
    );
    match d.phase {
        // Buckets in: it stops boring and drops onto its tunnel's floor.
        Phase::Under if !d.dig => {
            g.tubes.close(d.pos); // its tube ends where it stopped boring, at the middle
            d.phase = Phase::Air;
        }
        // Buckets put out in a tunnel: it bores on from where it is, at the stick's angle.
        Phase::Rolling | Phase::Air if engage && d.roofed(g) => {
            let p = want_pitch(&d, i);
            dig_in(g, &mut d, p);
        }
        _ => {}
    }
    d.since_scoop += dt;
    d.swing = (d.swing - dt * 3.).max(0.);
    camera(g, &mut d, i, dt);
    let (prev, was_heading) = (d.pos, d.heading);
    d.daze = (d.daze - dt).max(0.);
    match d.phase {
        Phase::Rolling | Phase::Air => surface(g, &mut d, i, dt, pa, pb, ps),
        Phase::Under => under(g, &mut d, i, dt, pa),
    }
    if d.phase != Phase::Under {
        ram(g, &mut d);
    }
    // Its wobble: a spring back to true, soft for a free ball, held hard by the gyro.
    let (k, damp) = if d.rev > 0.2 { (400., 40.) } else { (45., 3.) };
    for a in 0..2 {
        d.wobble_v[a] += (-k * d.wobble[a] - damp * d.wobble_v[a]) * dt;
        d.wobble[a] = clamp(d.wobble[a] + d.wobble_v[a] * dt, -0.8, 0.8);
    }
    // On the gyro it leans into a curve like a wheel: as much as its turn throws it out.
    let turning = wrap(d.heading - was_heading) / dt.max(1e-4);
    let want = if d.rev > 0.2 && d.phase == Phase::Rolling && d.in_tube <= 0. {
        clamp((d.speed() * turning / GRAV).atan(), -LEAN_MAX, LEAN_MAX)
    } else {
        0.
    };
    d.lean += (want - d.lean) * (6. * dt).min(1.);
    if d.phase != Phase::Under {
        d.pitch = 0.;
    }
    d.in_tube = (d.in_tube - dt).max(0.);
    if d.in_tube <= 0. {
        // Out of a tube, its lean settles.
        d.bank *= (1. - 6. * dt).max(0.);
        d.carve = 0.;
        d.tube_at = None;
    }
    rush(g, &mut d, dt);
    sense(g, &mut d, dt);
    // Boring, its path is recorded as a tube; done, the tube ends.
    if d.phase == Phase::Under {
        g.tubes.bore(d.pos);
    } else if g.tubes.open.is_some() {
        g.tubes.close(d.pos);
    }
    // The ball turns with its spin.
    d.spin += d.roll_w * dt / ROLL_R;
    // Standing on the ground, its feet walk it.
    let standing = d.open > 0.5 && d.phase == Phase::Rolling;
    if standing {
        let moved = hypot2(d.pos.x - prev.x, d.pos.z - prev.z);
        let turned = wrap(d.heading - was_heading).abs() * FOOT_X;
        legs(g, &mut d, moved + turned, dt);
    } else {
        d.feet_ok = false;
    }
    // The bucket wheel: spinning while it bores, a kick with each scoop, slowing to a stop.
    let bore = match d.phase {
        Phase::Under => 3. + d.vel.len() * 0.6,
        _ if d.rev > 0. => 6. + 22. * d.rev, // the gyro
        _ if d.dig => 4.,
        _ => 0.,
    };
    d.wheel_v = if d.wheel_v < bore {
        bore
    } else {
        (d.wheel_v - 4. * dt).max(bore)
    };
    d.wheel += d.wheel_v * dt;
    // The arms: down to dig down, up to dig up, a little up to ride.
    let lift = match d.phase {
        Phase::Under => clamp(d.pitch / PITCH_MAX * 1.2, -1., 1.) - 0.15,
        Phase::Air if d.popped => 1.,
        _ => 0.3 - d.swing * 1.3,
    };
    d.lift.step(dt, lift);
    // Standing up, once it's slow enough to; curled, a ball.
    let stand = !d.ball && d.phase != Phase::Under && d.speed() <= WALK_MAX + 1.;
    d.open = clamp(d.open + if stand { dt * 3. } else { -dt * 5. }, 0., 1.);
    d.squash.step(dt, 0.);
    if (d.pos - *d.trail.last().unwrap_or(&d.pos)).len() >= TRAIL_STEP {
        d.trail.push(d.pos);
        if d.trail.len() > TRAIL_N {
            d.trail.remove(0);
        }
    }
    g.digger = Some(d);
}

/// On the surface, in a tunnel or in the air. Curled, a ball with momentum and its own spin:
/// faster downhill, launching off lips, rolling along the floor and walls of its tunnels. Standing,
/// it walks: slow, sure-footed, stopping where it's let go and holding on a slope.
fn surface(g: &mut Game, d: &mut Digger, i: &Input, dt: f32, pa: bool, pb: bool, ps: bool) {
    let grounded = d.phase == Phase::Rolling;
    // Standing (or about to: it stands once it's slow enough).
    let walking = !d.ball && d.speed() <= WALK_MAX + 1.;
    // Spinning the gyro up from still: braced where it is.
    let braced = d.rev > 0. && d.speed() < BRACE && (grounded || d.in_tube > 0.);
    // Rolling in a tube, against its own walls: the half-pipe's controls, not the open ground's.
    let tube = d.in_tube > 0. && !walking && !braced;
    // In the air, curled: the stick flips and rolls it rather than steering.
    let flying = !grounded && !tube && d.ball && !walking;
    // The stick points where to go, relative to the camera (the owner, 2026-12-01, of the tank
    // steering: "Steering"): it turns that way, quicker the slower it's going, and pushes on
    // as it comes round; pointed back against the way it's rolling, it brakes first.
    let along = d.vel.dot(d.fwd());
    let mut thr = 0.;
    if d.daze > 0. {
        // Dazed from a ram: no steering, no push.
    } else if tube {
        thr = clamp(i.thr, -1., 1.);
    } else if flying {
        air(d, i, dt);
    } else if let Some((want, m)) = stick(d, i) {
        let off = wrap(want - d.heading);
        // The gyro spun up at speed steers stiffer: it resists being turned.
        let stiff = 1. - GYRO_STIFF * d.rev * clamp(along / 15., 0., 1.);
        let rate = match (grounded, walking) {
            _ if braced => REV_TURN,
            (true, true) => WALK_TURN,
            (true, false) => ROLL_TURN * (1. + 1.5 * clamp(1. - along.abs() / 15., 0., 1.)) * stiff,
            _ => ROLL_TURN * 0.4,
        };
        let c = off.cos();
        if !walking && c < -0.2 && along > 2. {
            thr = m * c; // the wrong way: brake, then turn
        } else {
            d.heading += clamp(off, -rate * dt, rate * dt);
            thr = m * c.max(0.);
        }
    }
    let fwd = d.fwd();
    // With the buckets out, one way of digging wherever it is (the owner, 2026-11-30: "a bit of
    // a disconnect with the digging and raising and lowering digging"): B, or the right stick
    // tilted down, digs it in on the ground; pushing into a wall or bank bores into it at the
    // stick's angle, up, level or down. Up a bank or out of a pit alike.
    if d.dig && d.dig_cool <= 0. {
        let want = want_pitch(d, i);
        if grounded && pb {
            dive(g, d);
            return;
        }
        if grounded && want < PITCH_IN {
            dig_in(g, d, want);
            return;
        }
        let wall = g.ter.solid(d.pos + fwd * (ROLL_R + 1.))
            || g.ter
                .solid(d.pos + fwd * (ROLL_R + 0.5) - v3(0., ROLL_R * 0.45, 0.));
        if wall && thr > 0.2 && d.vel.dot(fwd) > -1. {
            dig_in(g, d, want);
            return;
        }
    }
    // In its tunnels it rolls faster than out on the surface.
    let tunnel = d.roofed(g);
    let (acc, push, drag, top) = if tunnel {
        (TUNNEL_ACC, TUNNEL_PUSH_MAX, TUNNEL_DRAG, TUNNEL_MAX)
    } else {
        (ROLL_ACC, ROLL_PUSH_MAX, ROLL_DRAG, ROLL_MAX)
    };
    if let Some(sp) = d.launch.take() {
        if let Some(at) = d.tube_at.filter(|_| d.in_tube > 0.) {
            // In a tube, off at once along it the way it faces, like a pinball off the plunger.
            let t = g.tubes.along(at);
            let way = if fwd.dot(t) >= 0. { t } else { t * -1. };
            d.vel = way * sp;
            d.roll_w = sp;
        } else {
            // Launched: all that spin, gripping away.
            d.roll_w = sp * (1. + SPIN_I) - d.vel.dot(fwd) * SPIN_I;
        }
    }
    // Curled, the stick held into what's ahead (not digging it): it will climb a wall. (In the
    // air the stick flips it: climbing carries on from the ground while the stick is held.)
    if grounded {
        d.climbing = d.ball && !walking && !tube && !d.dig && thr > 0.3;
    }
    if grounded && walking {
        // Walking: the stick sets its pace, ahead or back, and it gets there quickly and stops
        // where it's let go; it doesn't drift sideways or slide.
        let want = if thr >= 0. {
            thr * WALK_MAX
        } else {
            thr * WALK_BACK
        };
        let along = d.vel.dot(fwd);
        let along = along + clamp(want - along, -WALK_ACC * dt, WALK_ACC * dt);
        d.vel = v3(fwd.x * along, 0., fwd.z * along);
        d.roll_w = 0.;
    } else if braced {
        // Spinning up from still: braced, it stops where it is.
        let h = v3(d.vel.x, 0., d.vel.z);
        let sp = h.len();
        let k = (sp - REV_BRAKE * dt).max(0.) / sp.max(1e-6);
        d.vel = v3(d.vel.x * k, d.vel.y, d.vel.z * k);
    } else if tube {
        in_tube(g, d, i, dt);
        let drag = (1. - TUNNEL_DRAG * dt * if thr == 0. { 2.5 } else { 1. }).max(0.);
        d.vel = d.vel * drag;
        // Let go and slow, it settles where it is rather than creeping along.
        if let Some(at) = d.tube_at {
            let t = g.tubes.along(at);
            let sp = d.vel.dot(t);
            if thr == 0. && sp.abs() < SETTLE {
                let k = (sp.abs() - SETTLE_ACC * dt).max(0.) * sp.signum();
                d.vel += t * (k - sp);
            }
        }
    } else if grounded {
        // On a wall, "ahead" is along the wall; climbing, up it (and along it as far as it faces
        // along it).
        let fwd = match d.wall {
            Some(n) if d.climbing => {
                let up = (v3(0., 1., 0.) - n * n.y).norm();
                let side = fwd - n * fwd.dot(n) - up * fwd.dot(up);
                (up + side).norm()
            }
            Some(n) => (fwd - n * fwd.dot(n)).norm(),
            None => fwd,
        };
        let climb = d.wall.is_some() && d.climbing;
        let (acc, push) = match (climb, d.rev > 0.2) {
            (true, true) => (CLIMB_ACC, CLIMB_TOP_GYRO),
            (true, false) => (CLIMB_ACC, CLIMB_TOP),
            _ => (acc, push),
        };
        // The stick drives its spin and its speed together, up to a speed; downhill it goes
        // faster still.
        let along = d.vel.dot(fwd);
        if (thr > 0. && along < push) || (thr < 0. && along > -push * 0.4) {
            d.vel += fwd * (thr * acc * dt);
            d.roll_w += thr * acc * dt;
        }
        // Riding a wall on the gyro, or climbing it: pressed to it.
        if let Some(n) = d.wall {
            d.vel = d.vel - n * (CLING * dt);
        }
        if climb {
            climb_grain(g, d, dt);
        }
        // Its grip swings its rolling round to where it faces (on the ground: on a wall it
        // rolls where it's going).
        let h = v3(d.vel.x, 0., d.vel.z);
        let sp = h.len();
        if sp > 0.5 && d.wall.is_none() {
            let s = if h.dot(fwd) >= 0. { 1. } else { -1. };
            let want = fwd * (sp * s);
            let k = (GRIP * dt).min(1.);
            d.vel = v3(lerp(d.vel.x, want.x, k), d.vel.y, lerp(d.vel.z, want.z, k));
        }
        // The ground's grip pulls its spin and its speed together: spun faster than it's
        // going, it skids and gets away; going faster than it spins, it's dragged round.
        let along = d.vel.dot(fwd);
        let slip = d.roll_w - along;
        let x = clamp(slip * SLIP_K * dt, -SLIP_ACC * dt, SLIP_ACC * dt);
        d.vel += fwd * x;
        d.roll_w -= x * SPIN_I;
        if slip.abs() > 6. {
            skid(g, d, slip, dt);
        }
        // (Let go, it slows quicker; but not while it skids away from a launch.)
        let settle = thr == 0. && slip.abs() < 2.;
        let drag = (1. - drag * dt * if settle { 2.5 } else { 1. }).max(0.);
        d.vel = v3(d.vel.x * drag, d.vel.y, d.vel.z * drag);
        d.roll_w *= drag;
        // Told to stand up: it brakes until it's slow enough to.
        if !d.ball {
            let sp = d.speed();
            let k = (sp - UNCURL_BRAKE * dt).max(0.) / sp.max(1e-6);
            d.vel = v3(d.vel.x * k, d.vel.y, d.vel.z * k);
            d.roll_w = d.vel.dot(fwd);
        }
    } else {
        d.roll_w *= 1. - 0.3 * dt; // in the air its spin carries
    }
    if !tube && d.ball && !walking {
        funnel(g, d, dt);
    }
    if (grounded || tube) && pa {
        if let Some(n) = d.wall {
            // Kicked off the wall it's riding.
            d.vel += n * WALL_JUMP + v3(0., 7., 0.);
            d.wall = None;
            d.last = Some(Did::WallJump);
            d.squash.kick(4.);
            me(g, Feel::Land, 0.5);
        } else {
            d.vel.y += HOP;
            d.last = Some(Did::Hop);
        }
        d.phase = Phase::Air;
        g.sfx(Sfx::Land(0.4), None);
    }
    // B in the air: slammed down.
    if flying && pb && !d.slam {
        d.slam = true;
        d.vel = v3(d.vel.x * 0.3, -SLAM, d.vel.z * 0.3);
        d.tumble_v = [0.; 2];
        d.squash.kick(-3.);
        g.sfx(Sfx::Boost(0.3), None);
    }
    // Scooping on the ground, or just over it (dropping into its own pit keeps the chain going).
    if ps && !d.roofed(g) && d.pos.y - ROLL_R - g.ter.height(d.pos.x, d.pos.z) < 2.5 {
        scoop(g, d, i);
    }
    // Speed is capped, softly: faster than its top (a dumped gyro, a clean landing) it eases
    // back down to it over a second or so.
    let sp = d.speed();
    if sp > top {
        let k = (sp - (sp - top) * (2. * dt).min(1.)) / sp;
        d.vel = v3(d.vel.x * k, d.vel.y, d.vel.z * k);
    }
    // Standing on the ground it doesn't fall or slide; otherwise gravity pulls. Fast, it moves in
    // smaller steps against the ground, so it can't pass through it.
    let hold = walking && grounded && d.phase == Phase::Rolling;
    let n = ((d.vel.len() * dt) / SUBSTEP).ceil().clamp(1., 8.) as usize;
    let h = dt / n as f32;
    // Against the ground: pushed out of it, and what pushed into it is lost (a hard landing is
    // felt); the rest rolls along it.
    let (mut floor, mut hit): (Option<V3>, f32) = (None, 0.);
    let gyro_fast = d.ball && d.rev > 0.2 && d.speed() > WALL_MIN && !tube;
    // How glancing a touch on a tube's wall keeps its speed (a share of its speed into the wall).
    let glance = if d.rev > 0.2 { GLANCE_GYRO } else { GLANCE };
    let mut tube_touch = false;
    // On a wall, the gyro holds it up against some of its weight; climbing, its grip most of it.
    let weight = match (d.wall.is_some(), d.climbing) {
        (true, true) => CLIMB_WEIGHT.min(1. - WALL_GRAV * d.rev),
        (true, false) => 1. - WALL_GRAV * d.rev,
        _ => 1.,
    };
    // Climbing, a wall it's driving into is what it rolls on, even with the ground still under it.
    let mut climb_wall: Option<V3> = None;
    for _ in 0..n {
        if !hold {
            d.vel.y -= GRAV * weight * h;
        }
        d.pos += d.vel * h;
        for _ in 0..3 {
            let Some((mut push, mut n)) = g.ter.contact(d.pos, ROLL_R) else {
                break;
            };
            // Against a tube's own wall (really there): its smooth round wall, not the facets.
            if let Some(w) = tube_wall(g, d.pos).filter(|w| n.dot(w.n) > 0.5) {
                (push, n) = (w.n * clamp(w.depth, 0., 0.15), w.n);
                d.in_tube = 0.15;
                d.tube_at = Some(w.at);
                let face = if d.fwd().dot(w.t) >= 0. { 1. } else { -1. };
                let (n0, left) = section(w.t, face, d.fwd());
                let b = w.off.dot(left).atan2(w.off.dot(n0));
                d.bank = wrap(d.bank + wrap(b - d.bank) * (12. * h).min(1.));
                tube_touch = true;
            }
            // Standing, ground too steep to walk up is a wall: it doesn't climb it.
            if walking && n.y < WALK_SLOPE {
                push.y = push.y.min(0.);
            }
            d.pos += push;
            let into = -d.vel.dot(n);
            let was = d.vel.len();
            if into > 0. {
                // Slamming into a steep bank with the buckets out: it goes in.
                if d.dig && d.dig_cool <= 0. && n.y < 0.6 && into > DIVE_HIT {
                    let want = want_pitch(d, i);
                    dig_in(g, d, want);
                    return;
                }
                d.vel += n * into;
                // A tube's round wall turns it rather than stopping it: a glancing touch keeps its
                // speed (on the gyro, a firmer one too); only a real hit loses it.
                // (A wall, moving: not the floor it rests its weight on.)
                if tube_touch && n.y < 0.7 && was > 3. && into < was * glance {
                    let k = 1. - 0.15 * into / was.max(1e-3);
                    d.vel = d.vel.norm() * (was * k);
                } else if into > RATTLE && d.ball && d.rev <= 0.2 && !walking {
                    // A free ball hit hard: knocked wobbling, and out on the open ground it bounces a
                    // little (not in a tunnel: those stay smooth).
                    if d.in_tube <= 0. {
                        d.vel += n * (into * BOUNCE);
                    }
                    let f = d.fwd();
                    let side = v3(f.z, 0., -f.x);
                    let k = into * 0.08;
                    // Hit from ahead it rocks back; slammed down rolling on, it pitches over the
                    // way it's going; hit from a side, it rolls away from it.
                    let on = if d.vel.dot(f) >= 0. { 1. } else { -1. };
                    d.wobble_v[0] += (-n.dot(f) + 0.6 * n.y.max(0.) * on) * k * 6.;
                    d.wobble_v[1] += n.dot(side) * k * 6.;
                }
                tube_touch = false;
                // On the gyro, what it hit a wall with carries it up the wall, as a ramp would.
                if gyro_fast && n.y < 0.45 && n.y > -0.3 {
                    let up = (v3(0., 1., 0.) - n * n.y).norm();
                    d.vel += up * (into * WALL_CARRY);
                } else {
                    hit = hit.max(into);
                }
            }
            if d.climbing && n.y < 0.45 && n.y > -0.3 && d.fwd().dot(n) < -0.3 {
                climb_wall = Some(n);
            }
            if floor.is_none_or(|f: V3| n.y > f.y) {
                floor = Some(n);
            }
        }
    }
    if hold {
        d.vel.y = 0.;
    }
    if climb_wall.is_some() {
        floor = climb_wall;
    }
    // Following the ground down a gentle slope (or round a wall it's riding) rather than
    // skipping off it.
    let onto = d.wall.map(|n| n * -1.).unwrap_or(v3(0., -1., 0.));
    if floor.is_none() && grounded && (d.vel.y <= 0. || d.wall.is_some()) {
        let probe = d.pos + onto * (0.3 + d.speed() * 0.01);
        if let Some((push, n)) = g.ter.contact(probe, ROLL_R) {
            d.pos = probe + push;
            let into = -d.vel.dot(n);
            if into > 0. {
                d.vel += n * into;
            }
            floor = Some(n);
        }
    }
    // What it can roll on: walking, gentle ground; curled, up to steep banks; on the gyro, fast,
    // walls too.
    let footing = if walking {
        WALK_SLOPE
    } else if gyro_fast || d.climbing {
        -0.3
    } else {
        0.45
    };
    let was_wall = d.wall;
    let was_wall_at = was_wall.is_some();
    d.wall = None;
    match floor {
        Some(n) if n.y > footing => {
            // Off a wall it's climbing onto the slope at its top: it rolls over, rather than
            // carrying on straight up off it.
            if d.climbing && was_wall_at {
                let away = d.vel.dot(n);
                if away > 0. {
                    d.vel = d.vel - n * away;
                }
            }
            if d.phase == Phase::Air {
                land(g, d, hit);
                if d.phase == Phase::Under {
                    return; // slammed in, digging
                }
            }
            d.phase = Phase::Rolling;
            if n.y < 0.45 {
                d.wall = Some(n);
            }
        }
        _ => {
            // Climbing, off the top of the wall: on over the lip.
            if let (true, Some(n)) = (d.climbing, was_wall) {
                d.vel = d.vel - n * MANTLE;
                d.vel.y = d.vel.y.max(MANTLE_UP);
            }
            d.phase = Phase::Air;
        }
    }
    // Out of a tunnel's mouth going up: flung into the air.
    if d.tube_left < 0.5 && d.kick_cool <= 0. && d.ball && d.vel.y > 2. && !d.roofed(g) {
        let sp = d.vel.len();
        d.vel.y += KICK + sp * 0.12;
        d.phase = Phase::Air;
        d.kick_cool = 1.;
        d.tube_left = 9.;
        d.last = Some(Did::Kick);
        d.squash.kick(3.);
        me(g, Feel::Boost, 0.4);
        g.sfx(Sfx::Boost(0.3), None);
        dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 8);
    }
}
/// Rolling into a demigod (curled): faster than `RAM_MIN` closing on it, a ram. An enemy is
/// shoved and staggered, or at `RAM_KNOCK` knocked down; a friend just stops it. Either way it
/// bounces off, dazed a moment. Slower, it's only stopped: it doesn't pass through them.
fn ram(g: &mut Game, d: &mut Digger) {
    if !d.ball {
        return; // standing, it's small enough to stand among them
    }
    let mine = g.mechs[g.player].team;
    for id in 0..g.mechs.len() {
        let m = &g.mechs[id];
        if id == g.player || !m.alive {
            continue;
        }
        // The nearest point of it to the ball: on a line up its middle, its feet to its top.
        let y = clamp(d.pos.y, m.y, m.top());
        let to = v3(m.x, y, m.z) - d.pos;
        let dist = to.len();
        let reach = ROLL_R + m.radius();
        if dist >= reach || dist < 1e-3 {
            continue;
        }
        let dir = to * (1. / dist);
        let closing = d.vel.dot(dir);
        // Out of it, and what was closing on it is lost.
        d.pos = d.pos - dir * (reach - dist);
        if closing <= 0. {
            continue;
        }
        if closing < RAM_MIN || !d.ball || d.daze > 0. {
            d.vel = d.vel - dir * closing;
            continue;
        }
        let enemy = m.team != mine;
        let flat = [dir.x, dir.z];
        let l = hypot2(flat[0], flat[1]).max(1e-3);
        let flat = [flat[0] / l, flat[1] / l];
        // Fast enough, or slammed down onto it from above: down it goes.
        let onto = d.slam && dir.y < -0.3;
        let down = enemy && (closing >= RAM_KNOCK || onto) && crate::down::can_fall(&g.mechs[id]);
        if down {
            crate::down::knock_down(g, id, flat);
        } else if enemy {
            crate::melee::knock(g, id, None, RAM_SHOVE * closing / RAM_KNOCK, flat, false);
            let m = &mut g.mechs[id];
            m.stagger = m.stagger.max(0.25 + 0.25 * closing / RAM_KNOCK);
        }
        // It bounces off, dazed.
        let k = clamp(closing / RAM_KNOCK, 0., 1.);
        d.vel = d.vel - dir * (closing * 1.35) + v3(0., 3. + 3. * k, 0.);
        d.roll_w = d.vel.dot(d.fwd());
        d.rev = 0.;
        d.phase = Phase::Air;
        d.daze = RAM_DAZE;
        d.slam = false;
        d.squash.kick(6. + 4. * k);
        d.last = Some(Did::Ram(down));
        me(g, Feel::Punch, 0.4 + 0.6 * k);
        let at = d.pos + dir * ROLL_R;
        g.sfx(Sfx::Ram(k), Some(at));
        if enemy {
            g.sfx(Sfx::Clang(Sec::T), Some(at));
        }
        return;
    }
}
/// In the air, curled: the stick flips it (ahead and back) and rolls it (sideways), quicker the
/// further it's pushed; let go and the tumble carries on, slowing. The gyro spun up resists it.
fn air(d: &mut Digger, i: &Input, dt: f32) {
    d.air_t += dt;
    if d.slam || d.air_t < 0.12 {
        return;
    }
    let (f, l) = (clamp(i.thr, -1., 1.), clamp(i.turn, -1., 1.));
    let rate = FLIP_RATE * (1. - 0.7 * d.rev);
    for (k, want) in [f * rate, -l * rate].into_iter().enumerate() {
        let v = &mut d.tumble_v[k];
        if want != 0. {
            *v += (want - *v) * (10. * dt).min(1.);
        } else {
            *v *= (1. - 12. * dt).max(0.); // let go, it stops turning quickly
        }
        d.tumble[k] += *v * dt;
    }
}
/// A skid: spun faster than it's going (just launched), or dragged faster than it spins (landing
/// at speed): grit spraying from under it and a grind.
fn skid(g: &mut Game, d: &mut Digger, slip: f32, dt: f32) {
    d.grain -= dt;
    if d.grain > 0. {
        return;
    }
    d.grain = 0.07;
    let k = clamp(slip.abs() / 25., 0.2, 1.);
    g.sfx(Sfx::Rev(k * 0.6), None);
    let col = crate::effects::dust_col(g, 0.8);
    let under = d.pos - v3(0., ROLL_R * 0.9, 0.) - d.fwd() * (ROLL_R * 0.6 * slip.signum());
    let v = d.fwd() * (-8. * slip.signum() * k) + v3(0., 2.5, 0.);
    particle(g, under, v, 0.7, 1.3, col, PKind::Dust, -0.2);
}
/// How far under a tube's middle the digger rolls on its floor.
const DROP: f32 = R - ROLL_R;
/// Holding back in a tube brakes this hard before it turns round.
const TUBE_BRAKE: f32 = 30.;
/// The half-pipe (the owner, 2026-12-01). In a tube the stick sideways pushes it up that side
/// of the wall (m/s²: full lean holds it about 35° up), its sway across the tube dies away at
/// this rate, and a bend's pull is read this far ahead and behind. Carving a bend gains up to
/// `CARVE` (m/s²); leaning against one scrubs.
const LEAN_FORCE: f32 = 12.;
const SWAY_DAMP: f32 = 3.;
/// In a tube, let go below this speed, it slows to a stop this hard (m/s²).
const SETTLE: f32 = 3.;
/// A touch on a tube's wall going into it at less than this share of its speed is a glance: it's
/// turned, keeping its speed (85% to all of it, the more glancing the more). On the gyro, firmer
/// touches glance too.
const GLANCE: f32 = 0.35;
const GLANCE_GYRO: f32 = 0.7;
/// At a fork, leaning toward a branch turns its way toward the branch's this fast (a share a
/// second).
const FORK_K: f32 = 5.;
const SETTLE_ACC: f32 = 4.;
const BEND_LOOK: f32 = 3.;
const CARVE: f32 = 12.;
const LEAN_SCRUB: f32 = 8.;
/// A tube's walls are its own only for a ball inside its bore: its middle this near the path.
const BORE: f32 = DROP + 0.6;
/// A tunnel's mouth, open to the sky, funnels it in: within this far of the mouth and heading
/// in, its way turns toward the tunnel's (a share a second) and it's drawn toward the tube's line
/// (m/s² a metre off it, at most 2 m's worth).
const FUNNEL: f32 = 7.;
const FUNNEL_K: f32 = 10.;
const FUNNEL_TURN: f32 = 5.;

/// A tube's round wall where the ball touches it: only inside the tube's bore, and only where
/// the ground really is there in the wall (not where it's been dug away round it: a cavity, a
/// crossing, a fork, a mouth). Rolling against it, the ball meets the smooth round wall the
/// tube was bored as, not the facets the ground's grid draws it with, so it never snags.
struct TubeWall {
    at: At,
    /// The tube's way there, the wall's normal (in, toward the tube's middle), how far the ball
    /// is into the round wall, and the ball's middle from the tube's (square to it).
    t: V3,
    n: V3,
    depth: f32,
    off: V3,
}
fn tube_wall(g: &Game, pos: V3) -> Option<TubeWall> {
    // The tube's path rounded off, so its wall has no creases at the path's corners.
    let near = g.tubes.near_smooth(pos, BORE)?;
    let (at, p, t) = (near.at, near.p, near.t);
    let rel = pos - p;
    let off = rel - t * rel.dot(t);
    let d = off.len();
    if d < 0.05 {
        return None;
    }
    let out = off * (1. / d);
    // A wall where it touches, and one at a side of it: enclosed, as a tube is (the floor of a
    // dug-out space has no walls at its sides).
    let side = t.cross(out).norm();
    let wall = |dir: V3| g.ter.solid(p + dir * (R + 0.4));
    if !wall(out) || !(wall(side) || wall(side * -1.)) {
        return None;
    }
    Some(TubeWall {
        at,
        t,
        n: out * -1.,
        depth: d + ROLL_R - R,
        off,
    })
}
/// A tunnel's mouth, open to the sky: rolling at it, heading in, it's drawn toward the tube's
/// line, so going in isn't a matter of lining up just so. Only at a mouth you can see: nowhere
/// else does a tube pull it.
fn funnel(g: &Game, d: &mut Digger, dt: f32) {
    let sp = d.vel.len();
    if sp < 3. {
        return;
    }
    let centre = d.pos + v3(0., DROP, 0.);
    for (at, dist) in g.tubes.near(centre, 4.) {
        let pts = &g.tubes.list[at.tube];
        let p = g.tubes.point(at);
        let t = g.tubes.along(at);
        // Which end is a mouth here, and the way in from it.
        let (first, last) = (pts[0], *pts.last().unwrap());
        let open = |e: V3| g.ter.height(e.x, e.z) < e.y + 1.;
        let inward = if (p - first).len() < FUNNEL && open(first) {
            t
        } else if (p - last).len() < FUNNEL && open(last) {
            t * -1.
        } else {
            continue;
        };
        if d.vel.dot(inward) < 0.7 * sp || dist < 0.2 {
            continue;
        }
        // Its way turns toward the tunnel's (down into it, if it slopes down), and it's drawn
        // toward the tunnel's line, its drift across dying away so it settles in.
        let go = d.vel * (1. / sp);
        let k = (FUNNEL_TURN * dt).min(1.);
        d.vel = (go + (inward - go) * k).norm() * sp;
        let rel = centre - p;
        let off = rel - t * rel.dot(t);
        let side = v3(off.x, 0., off.z);
        let k = side.len().min(2.);
        if k > 0.05 {
            d.vel = d.vel - side.norm() * (FUNNEL_K * k * dt);
            let across = side.norm() * d.vel.dot(side.norm());
            d.vel = d.vel - across * (4. * dt).min(1.);
        }
        return;
    }
}

/// The camera's way: the right stick swings it round (and it holds there a moment); otherwise it
/// follows the way the digger's going, quicker the faster it goes, and close behind underground
/// and in a tube.
fn camera(g: &Game, d: &mut Digger, i: &Input, dt: f32) {
    let swing = i.twist * CAM_SWING * dt + i.twist_by;
    if swing != 0. {
        d.cam_yaw = wrap(d.cam_yaw + swing);
        d.cam_hold = CAM_HOLD;
        return;
    }
    d.cam_hold = (d.cam_hold - dt).max(0.);
    if d.cam_hold > 0. {
        return;
    }
    let tunnel = d.phase == Phase::Under || d.in_tube > 0. || d.roofed(g);
    let sp = d.speed();
    // Out in the open and nearly still, it stays put (so turning round to go back toward it
    // doesn't swing it away).
    if !tunnel && sp < 2. {
        return;
    }
    if tunnel {
        // In a tunnel, close behind it.
        d.cam_yaw = wrap(d.cam_yaw + wrap(d.heading - d.cam_yaw) * (8. * dt).min(1.));
        return;
    }
    // Out in the open it comes round after the way it's going when that's off to a side or
    // ahead; coming back toward the camera, it just watches (else the stick's "back" would swing
    // round with it and it would go in circles).
    let off = wrap(d.vel.x.atan2(d.vel.z) - d.cam_yaw);
    if off.abs() < 1.75 {
        let k = CAM_FOLLOW * clamp(sp / 10., 0.35, 1.);
        d.cam_yaw = wrap(d.cam_yaw + off.sin() * (k * dt).min(1.));
    }
}
/// The left stick on the surface, relative to the camera: the way it points (a yaw) and how far
/// it's pushed (0 to 1), or None let go.
fn stick(d: &Digger, i: &Input) -> Option<(f32, f32)> {
    let (f, l) = (clamp(i.thr, -1., 1.), clamp(i.turn, -1., 1.));
    let m = hypot2(f, l).min(1.);
    if m < 0.15 {
        return None;
    }
    let c = d.cam_yaw;
    let dir = v3(c.sin(), 0., c.cos()) * f + v3(c.cos(), 0., -c.sin()) * l;
    Some((dir.x.atan2(dir.z), m))
}
/// The rush of speed: a grain of rolling or whooshing sound and a buzz in the hands, quicker and
/// stronger the faster it goes; dust thrown up behind it on the surface.
/// Sensing ore (the tiny robots need it found, and boring about blind for it is a chore): every
/// `SENSE_T` s it feels round itself for ore still in the ground within `SENSE` m, and pings: a
/// chime and a light buzz, quicker and louder the nearer (the HUD shows which way and how far).
fn sense(g: &mut Game, d: &mut Digger, dt: f32) {
    d.sense_t -= dt;
    if d.sense_t <= 0. {
        d.sense_t = SENSE_T;
        d.ore_near = None;
        let mut best = f32::INFINITY;
        // Points on shells round it, spread evenly (a golden-angle spiral on each).
        for (ring, r) in [4f32, 7., 10., 13., 16., 20.].into_iter().enumerate() {
            let n = 12 + ring * 10;
            for k in 0..n {
                let y = 1. - 2. * (k as f32 + 0.5) / n as f32;
                let rr = (1. - y * y).max(0.).sqrt();
                let a = k as f32 * 2.399_963 + ring as f32;
                let p = d.pos + v3(a.cos() * rr, y, a.sin() * rr) * r;
                if r < best && g.ter.material(p) == Mat::Ore {
                    best = r;
                    d.ore_near = Some(p);
                }
            }
            if d.ore_near.is_some() {
                break; // the nearest shell with ore
            }
        }
    }
    let Some(at) = d.ore_near else {
        return;
    };
    let k = clamp(1. - (at - d.pos).len() / SENSE, 0., 1.);
    d.ping_t -= dt;
    if d.ping_t <= 0. {
        d.ping_t = lerp(1.3, 0.25, k);
        g.sfx(Sfx::Ping(k), None);
        me(g, Feel::Ping, 0.3 + 0.7 * k);
    }
}
/// Climbing a wall: a bucket bites every `CLIMB_GRAIN` s, a scrape and a tick in the hands, the
/// ball squashed a little against the wall, grit falling from where it bit.
fn climb_grain(g: &mut Game, d: &mut Digger, dt: f32) {
    d.climb_t -= dt;
    if d.climb_t > 0. {
        return;
    }
    d.climb_t = CLIMB_GRAIN;
    let k = clamp(d.vel.len() / CLIMB_TOP, 0.3, 1.);
    g.sfx(Sfx::Climb(k), None);
    me(g, Feel::Climb, k);
    d.squash.kick(1.2);
    let Some(n) = d.wall else {
        return;
    };
    let col = crate::effects::dust_col(g, 0.8);
    let at = d.pos - n * ROLL_R;
    let r = &mut g.rng;
    let v = n * r.range(1., 2.5) + v3(r.range(-1., 1.), r.range(-1., 0.5), r.range(-1., 1.));
    let life = r.range(0.4, 0.8);
    crate::effects::particle(g, at, v, life, 0.5, col, PKind::Dust, 9.);
}
fn rush(g: &mut Game, d: &mut Digger, dt: f32) {
    if d.phase == Phase::Under || d.rev > 0. || d.open > 0.5 {
        return;
    }
    let sp = d.vel.len();
    let tube = d.in_tube > 0.;
    let k = clamp(sp / if tube { TUNNEL_MAX } else { ROLL_MAX }, 0., 1.);
    if k < 0.15 || (d.phase == Phase::Air && !tube) {
        return;
    }
    d.rush -= dt;
    if d.rush > 0. {
        return;
    }
    d.rush = lerp(0.16, 0.06, k);
    g.sfx(Sfx::Roll { k, tube }, None);
    me(g, Feel::Roll, k * (0.6 + 0.6 * d.carve));
    if !tube && k > 0.35 {
        let col = crate::effects::dust_col(g, 0.8);
        let at = d.pos - d.vel.norm() * ROLL_R - v3(0., ROLL_R * 0.8, 0.);
        let v = d.vel * -0.15 + v3(0., 2. + 3. * k, 0.);
        particle(g, at, v, 0.9, 1.4 + k, col, PKind::Dust, -0.2);
    }
}
/// The tube's cross-section where it is, going `s` (+1 along it, -1 back): its bottom (down,
/// square to the tube) and its left, going that way.
fn section(t: V3, s: f32, fwd: V3) -> (V3, V3) {
    let tau = t * s;
    let down = v3(0., -1., 0.);
    let flat = down - tau * down.dot(tau);
    let n0 = if flat.len() > 0.2 {
        flat.norm()
    } else {
        (fwd - tau * fwd.dot(tau)).norm() // straight up or down: "down" is toward its back
    };
    (n0, tau.cross(n0).norm())
}
/// In a tube (the half-pipe: the owner, 2026-12-01): it faces the way it's going, the stick
/// up pushes it along the tube, held back brakes it and then turns it round, and sideways leans
/// it, pushing it up that side of the wall. Its sway across dies away. In a bend at speed it's
/// flung up the outside wall by itself; leaning into the outside wall where it's flung carves
/// the bend and gains speed, and leaning against the bend scrubs it off.
fn in_tube(g: &mut Game, d: &mut Digger, i: &Input, dt: f32) {
    let Some(at) = d.tube_at.filter(|a| a.tube < g.tubes.list.len()) else {
        return;
    };
    let t = g.tubes.along(at);
    let face = if d.fwd().dot(t) >= 0. { 1. } else { -1. };
    let way = t * face;
    let (f, l) = (clamp(i.thr, -1., 1.), clamp(i.turn, -1., 1.));
    let along = d.vel.dot(way);
    // It faces the way it's going.
    let h = v3(d.vel.x, 0., d.vel.z);
    if h.len() > 2. && f >= 0. {
        let want = h.x.atan2(h.z);
        d.heading += wrap(want - d.heading) * (10. * dt).min(1.);
    }
    if f > 0. {
        d.turned = false;
        if along < TUNNEL_PUSH_MAX {
            d.vel += way * (f * TUNNEL_ACC * dt);
        }
    } else if f < -0.3 {
        if along > 1. {
            d.vel = d.vel - way * (TUBE_BRAKE * dt).min(along);
        } else if !d.turned {
            d.heading += PI;
            d.turned = true;
        }
    }
    // Leaning, and the sway across dying away.
    let (n0, left) = section(t, face, d.fwd());
    // At a fork (where tunnels open off each other: the ball is in more than one), leaning
    // toward a branch bends its way into it, as a curved wall would; there's no wall on that
    // side to do it, so at speed it would otherwise hit the point between them.
    let sp = d.vel.len();
    if l.abs() > 0.3 && sp > 2. {
        let go = d.vel * (1. / sp);
        let centre = d.pos + v3(0., DROP, 0.);
        // Each tube it's in, by its nearest point, the way it goes there.
        let mut ways: Vec<(usize, f32, V3)> = vec![];
        for (a, dist) in g.tubes.near(centre, BORE + 1.5) {
            let tb = g.tubes.along(a);
            let tb = if tb.dot(go) >= 0. { tb } else { tb * -1. };
            match ways.iter_mut().find(|w| w.0 == a.tube) {
                Some(w) if dist < w.1 => *w = (a.tube, dist, tb),
                Some(_) => {}
                None => ways.push((a.tube, dist, tb)),
            }
        }
        let lean_way = |tb: V3| (tb - go).dot(left) * l;
        let branch = ways
            .iter()
            .map(|w| w.2)
            .filter(|tb| ways.len() > 1 && tb.dot(go) > 0.5 && lean_way(*tb) > 0.01)
            .max_by(|x, y| lean_way(*x).total_cmp(&lean_way(*y)));
        if let Some(tb) = branch {
            let k = (FORK_K * l.abs() * dt).min(1.);
            d.vel = (go + (tb - go) * k).norm() * sp;
        }
    }
    d.vel += left * (l * LEAN_FORCE * dt);
    d.vel = d.vel - left * (d.vel.dot(left) * (SWAY_DAMP * dt).min(1.));
    // A bend's pull, where it rides against it, and carving.
    let s = if d.vel.dot(t) >= 0. { 1. } else { -1. };
    let bend_at = |dist: f32| g.tubes.along(g.tubes.advance(at, dist).0) * s;
    let bend = (bend_at(s * BEND_LOOK) - bend_at(-s * BEND_LOOK)) * (0.5 / BEND_LOOK);
    let sp = d.vel.dot(t);
    let inward = bend * (sp * sp);
    let felt = v3(0., -GRAV, 0.) - inward;
    let (gn, gl) = (felt.dot(n0), felt.dot(left));
    let rest = gl.atan2(gn);
    let bending = (inward.len() / 15.).min(1.);
    let groove = (d.bank - rest).cos();
    let into = clamp(l * rest.signum(), 0., 1.) * clamp((groove - 0.85) / 0.15, 0., 1.);
    let against = clamp(-l * rest.signum(), 0., 1.);
    d.carve = into * bending;
    let gain = CARVE * d.carve - LEAN_SCRUB * against * bending;
    let v = (sp.abs() + gain * dt).max(0.);
    d.vel += t * (s * v - sp);
    d.roll_w = d.vel.dot(d.fwd());
}

/// Curling up into a ball: a clunk as the shields close.
fn curl(g: &mut Game, d: &mut Digger) {
    d.ball = true;
    d.roll_w = d.vel.dot(d.fwd());
    d.last = Some(Did::Curl);
    d.squash.kick(3.);
    me(g, Feel::Curl, 0.7);
    g.sfx(Sfx::Curl(true), None);
}
/// Standing up out of a ball (once it's slow enough: until then it brakes): off any tube.
fn uncurl(g: &mut Game, d: &mut Digger) {
    d.ball = false;
    d.rev = 0.;
    d.last = Some(Did::Uncurl);
    d.squash.kick(2.);
    me(g, Feel::Curl, 0.5);
    g.sfx(Sfx::Curl(false), None);
}
/// Spinning up: braced, its spin building, grinding louder and rumbling harder as it goes.
/// The gyro spinning up: a rising grind and hum, and a harder buzz in the hands. Still on the
/// ground, it braces and the whole ball spins in place, grit spraying; moving, it rolls on.
fn rev(g: &mut Game, d: &mut Digger, dt: f32) {
    if d.rev <= 0. {
        d.grain = 0.;
    }
    d.rev = (d.rev + dt / REV_T).min(1.);
    let braced = d.phase == Phase::Rolling && d.speed() < BRACE;
    if braced {
        d.roll_w = lerp(BOOST_MIN, BOOST, d.rev) * (1. + SPIN_I);
    }
    d.grain -= dt;
    if d.grain <= 0. {
        d.grain = if d.rev < 1. { 0.09 } else { 0.14 };
        g.sfx(Sfx::Rev(d.rev), None);
        me(g, Feel::Rev, 0.25 + 0.75 * d.rev);
        if braced {
            let col = crate::effects::dust_col(g, 0.8);
            let back = d.pos - d.fwd() * ROLL_R - v3(0., ROLL_R * 0.8, 0.);
            let v = d.fwd() * -6. + v3(0., 3., 0.);
            particle(g, back, v, 0.8, 1.2, col, PKind::Dust, -0.2);
        }
    }
}
/// Let go of the gyro: its spin dumps. On the ground or in a tube, into speed (from still, a
/// launch as fast as it was spun; moving, more on top, gripping away with a skid); in the air,
/// a dash the way the stick points (once a jump; after that the spin's just lost).
fn boost(g: &mut Game, d: &mut Digger, i: &Input) {
    let k = d.rev;
    d.rev = 0.;
    if d.phase == Phase::Air && d.in_tube <= 0. {
        if d.dashed {
            return;
        }
        d.dashed = true;
        let h = v3(d.vel.x, 0., d.vel.z);
        let dir = match stick(d, i) {
            Some((want, _)) => v3(want.sin(), 0., want.cos()),
            None if h.len() > 1. => h.norm(),
            None => d.fwd(),
        };
        d.vel += dir * (DASH * k) + v3(0., 3. * k, 0.);
        d.vel.y = d.vel.y.max(2. * k);
        d.heading = dir.x.atan2(dir.z);
        d.last = Some(Did::Dash);
    } else {
        let along = d.vel.dot(d.fwd()).max(0.);
        d.launch = Some((along + DUMP * k).max(lerp(BOOST_MIN, BOOST, k)));
        d.last = Some(Did::Boost);
        dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 6 + (6. * k) as usize);
    }
    d.squash.kick(6. * k);
    me(g, Feel::Boost, 0.4 + 0.6 * k);
    g.sfx(Sfx::Boost(k), None);
}
/// The top of the ground under (x, z), searching down from `y` (in a tunnel, its floor, not the
/// surface over it).
fn floor_at(g: &Game, x: f32, z: f32, y: f32) -> f32 {
    let mut lo = y;
    while lo > y - 8. {
        if g.ter.solid(v3(x, lo, z)) {
            break;
        }
        lo -= 0.5;
    }
    let mut hi = lo + 0.5;
    for _ in 0..5 {
        let mid = (lo + hi) * 0.5;
        if g.ter.solid(v3(x, mid, z)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}
/// Where foot `k` (0 its left, +x) rests, `ahead` metres along where it faces, on the ground.
fn rest_foot(g: &Game, d: &Digger, k: usize, ahead: f32) -> V3 {
    let side = if k == 0 { 1. } else { -1. };
    let f = d.fwd();
    let across = v3(f.z, 0., -f.x);
    let p = d.pos + across * (side * FOOT_X) + f * ahead;
    v3(p.x, floor_at(g, p.x, p.z, d.pos.y), p.z)
}
/// Walking: planted feet stay exactly where they landed while the body moves over them; a foot
/// lifts when its turn in the cycle comes, arcs, and lands half a stride ahead of where the body
/// will be. The cycle runs by the ground covered (and turning on the spot), so faster walking is
/// quicker steps, and standing still, a foot in the air finishes its step. Each footfall is felt.
fn legs(g: &mut Game, d: &mut Digger, moved: f32, dt: f32) {
    if !d.feet_ok {
        for k in 0..2 {
            let p = rest_foot(g, d, k, 0.);
            d.feet[k] = DigFoot {
                pos: p,
                from: p,
                lifted: false,
            };
        }
        d.feet_ok = true;
        d.cyc = 0.45;
        return;
    }
    let mid = |c: f32| (0..2).any(|k| (c - k as f32 * 0.5).rem_euclid(1.) < SWING);
    if moved > 1e-3 {
        d.cyc = (d.cyc + moved / STRIDE).rem_euclid(1.);
    } else if mid(d.cyc) {
        d.cyc = (d.cyc + dt * 1.6).rem_euclid(1.); // a foot in the air puts itself down
    }
    let along = d.vel.dot(d.fwd());
    let dir = if along.abs() < 0.3 {
        0.
    } else {
        along.signum()
    };
    let pace = clamp(d.speed() / WALK_MAX, 0., 1.);
    for k in 0..2 {
        let u = (d.cyc - k as f32 * 0.5).rem_euclid(1.);
        let swinging = u < SWING;
        if swinging {
            let f = &mut d.feet[k];
            if !f.lifted {
                f.lifted = true;
                f.from = f.pos;
            }
            let s = u / SWING;
            let ahead = dir * ((1. - s) * SWING * STRIDE + (1. - SWING) * 0.5 * STRIDE);
            let to = rest_foot(g, d, k, ahead);
            let f = &mut d.feet[k];
            let e = s * s * (3. - 2. * s);
            f.pos = f.from + (to - f.from) * e + v3(0., (s * PI).sin() * FOOT_LIFT, 0.);
        } else if d.feet[k].lifted {
            // Down: where it was going, on the ground.
            let to = rest_foot(g, d, k, dir * (1. - SWING) * 0.5 * STRIDE);
            d.feet[k] = DigFoot {
                pos: to,
                from: to,
                lifted: false,
            };
            d.last = Some(Did::Step);
            d.squash.kick(0.6 + pace);
            me(g, Feel::Step, 0.25 + 0.4 * pace);
            g.sfx(
                Sfx::Step {
                    vol: 0.3 + 0.4 * pace,
                    scale: 0.8,
                },
                None,
            );
        } else {
            // Planted: it stays put, unless the body has been thrown well clear of it.
            let r = rest_foot(g, d, k, 0.);
            if hypot2(d.feet[k].pos.x - r.x, d.feet[k].pos.z - r.z) > 3.2 {
                d.feet[k].pos = r;
            }
        }
    }
}
fn land(g: &mut Game, d: &mut Digger, into: f32) {
    let (air_t, slam) = (d.air_t, d.slam);
    (d.air_t, d.dashed, d.slam, d.tumble_v) = (0., false, false, [0.; 2]);
    if slam {
        // Slammed down: the biggest thunk short of bursting out; with the buckets out, straight
        // on into the ground.
        d.last = Some(Did::Slam);
        d.squash.kick(8.);
        me(g, Feel::Pop, 0.8);
        g.sfx(Sfx::Pop, None);
        dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 10);
        if d.dig {
            dive(g, d);
        } else {
            // A pit where it lands: what's standing in it goes down.
            let r = SLAM_PIT + clamp(into / SLAM, 0., 1.);
            crater_by(g, d.pos - v3(0., ROLL_R + 0.5, 0.), r, true);
            d.vel.y = d.vel.y.max(4.); // it bounces up out of its own pit
        }
        return;
    }
    // Landed after tumbling: clean if it came down upright after whole turns, else a wipe.
    let near = |a: f32| (a / TAU).round();
    let (nf, nr) = (near(d.tumble[0]), near(d.tumble[1]));
    let err = (d.tumble[0] - nf * TAU)
        .abs()
        .max((d.tumble[1] - nr * TAU).abs());
    let turns = (nf.abs() + nr.abs()) as u32;
    d.tumble = [d.tumble[0] - nf * TAU, d.tumble[1] - nr * TAU];
    if air_t > 0.3 && err < CLEAN && turns > 0 {
        let fwd = d.fwd();
        let bonus = TRICK_BONUS * turns.min(3) as f32;
        let h = v3(d.vel.x, 0., d.vel.z);
        let way = if h.len() > 1. { h.norm() } else { fwd };
        d.vel += way * bonus;
        d.roll_w = d.vel.dot(fwd);
        d.last = Some(Did::Trick(turns));
        (d.trick, d.trick_t) = (turns, 1.2);
        d.squash.kick(5.);
        me(g, Feel::Trick, 0.4 + 0.2 * turns.min(3) as f32);
        g.sfx(Sfx::Trick(turns), None);
        return;
    }
    if air_t > 0.3 && err >= CLEAN {
        // Mid-turn: it comes down wrong, skids and loses most of its way.
        d.vel = v3(d.vel.x * WIPE, d.vel.y, d.vel.z * WIPE);
        d.last = Some(Did::Wipe);
        d.squash.kick(7.);
        me(g, Feel::Land, 0.8);
        g.sfx(Sfx::Land(0.8), None);
        dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 6);
        return;
    }
    if d.popped {
        d.popped = false;
        d.last = Some(Did::Pop);
        d.squash.kick(9.);
        me(g, Feel::Pop, 1.);
        g.sfx(Sfx::Pop, None);
        dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 10);
    } else if into > 3. {
        d.last = Some(Did::Land);
        let k = clamp(into / 18., 0.2, 1.);
        d.squash.kick(6. * k);
        me(g, Feel::Land, k * 0.7);
        g.sfx(Sfx::Land(k), None);
    }
}
fn dust_ring(g: &mut Game, at: V3, n: usize) {
    let col = crate::effects::dust_col(g, 0.8);
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU;
        let v = v3(a.cos() * 6., 1.5, a.sin() * 6.);
        particle(g, at, v, 1.2, 1.6, col, PKind::Dust, -0.3);
    }
}

/// A dive on B: earth sprays where it goes in, and it goes in steeply until it's under a roof
/// before it takes the stick's angle.
fn dive(g: &mut Game, d: &mut Digger) {
    let at = d.pos - v3(0., R * 0.5, 0.) + d.fwd() * R;
    crater_by(g, at, R + 0.5, true);
    dig_in(g, d, DIVE_PITCH);
    d.diving = DIVE_T;
    d.vel = d.vel.norm() * d.vel.len().max(8.);
    d.squash.kick(2.);
}
/// It starts boring, at `pitch`: its tube starts here, and it carries its speed in.
fn dig_in(g: &mut Game, d: &mut Digger, pitch: f32) {
    g.tubes.close(d.pos);
    g.tubes.bore(d.pos + v3(0., DROP, 0.));
    d.phase = Phase::Under;
    d.pitch = pitch;
    d.under_t = 0.;
    d.diving = 0.;
    let fwd = d.fwd();
    let dir = fwd * pitch.cos() + v3(0., pitch.sin(), 0.);
    let sp = clamp(d.vel.dot(fwd), 3., BORE_MAX * 1.6);
    d.vel = dir * sp;
    d.last = Some(Did::Dive);
    d.squash.kick(4.);
    let bite = g.ter.material(d.pos + dir * (R + 0.6)).bite();
    g.sfx(Sfx::Bore(bite), None);
    me(g, Feel::Layer, 0.8);
}
/// Out of the ground on A, from any depth: straight up through the roof with a spray of what was
/// over it.
fn burst(g: &mut Game, d: &mut Digger) {
    let top = g.ter.height(d.pos.x, d.pos.z);
    // Its tube ends up the chimney, at the mouth on top.
    g.tubes.bore(d.pos);
    g.tubes.close(v3(d.pos.x, top + R, d.pos.z));
    let up = v3(d.pos.x, top + 1., d.pos.z);
    g.ter.dig(d.pos, up, R);
    crater_by(g, v3(d.pos.x, top, d.pos.z), R + 1., true);
    d.phase = Phase::Air;
    d.popped = true;
    d.vel.y = BURST_UP + d.speed() * 0.2;
    d.pos.y = d.pos.y.max(top - R * 0.5);
    d.last = Some(Did::Burst);
    me(g, Feel::Burst, 1.);
    g.sfx(Sfx::Burst, None);
}

/// Underground: it bores the way it faces, tilted up or down by the right stick (level when it's
/// centred, so it holds its depth), while the left stick steers and pushes. A bursts it straight
/// up and out. Digging up through the surface, it comes out; into open space with nothing to dig,
/// it falls.
fn under(g: &mut Game, d: &mut Digger, i: &Input, dt: f32, pa: bool) {
    if pa {
        burst(g, d);
        return;
    }
    d.under_t += dt;
    d.diving = if depth_at(g, d.pos) < DIVE_DEPTH {
        (d.diving - dt).max(0.)
    } else {
        0.
    };
    d.heading += clamp(i.turn, -1., 1.) * BORE_TURN * dt;
    // The angle follows the stick, a little behind, so the tunnel bends; a dive goes in steeply.
    let mut want = want_pitch(d, i);
    if d.diving > 0. {
        want = want.min(DIVE_PITCH);
    }
    d.pitch += clamp(want - d.pitch, -PITCH_RATE * dt, PITCH_RATE * dt);
    let fwd = d.fwd();
    let dir = fwd * d.pitch.cos() + v3(0., d.pitch.sin(), 0.);
    // What's ahead sets the pace.
    let ahead = g.ter.material(d.pos + dir * (R + 0.6));
    if ahead != d.mat && ahead == Mat::Ore {
        g.sfx(Sfx::Bite(Bite::Ore), None); // the reveal
    }
    if ahead == Mat::Ore {
        // A face of ore cut: the tiny robots can mine it, from its tunnel's floor here.
        crate::crowd::reveal(g, d.pos - v3(0., R - 0.1, 0.));
    }
    if ahead != Mat::Air {
        d.mat = ahead;
    }
    let thr = clamp(i.thr, -1., 1.);
    let top = BORE_MAX * bore_speed(ahead);
    let want = if d.diving > 0. {
        DIVE_SPEED
    } else if thr >= 0. {
        thr * top
    } else {
        thr * top * 0.35
    };
    let sp = d.vel.dot(dir);
    // Momentum carries: it eases to the stick's speed, slower to shed it than to gain it.
    let rate = if want.abs() > sp.abs() {
        BORE_ACC
    } else {
        BORE_ACC * 0.6
    };
    let sp = sp + clamp(want - sp, -rate * dt, rate * dt);
    d.vel = dir * sp;
    d.roll_w = sp;
    let from = d.pos;
    d.pos += d.vel * dt;
    // Boring: the tunnel behind it, and ground that gives way over anyone standing on it.
    let (n, _) = g.ter.dig(from, d.pos, R);
    if n > 0 {
        replant(g, d.pos, R + 3., true);
    }
    // Grains of boring: the sound and rumble of what it's going through, faster the faster.
    d.grain -= dt * (sp.abs() / 8.).max(0.25);
    if d.grain <= 0. && n > 0 {
        d.grain = 0.14;
        let bite = d.mat.bite();
        g.sfx(Sfx::Bore(bite), None);
        me(
            g,
            bite_feel(bite),
            if bite == Bite::Rock { 0.35 } else { 0.2 },
        );
    }
    // Ground it's digging into: ahead the way it's going, or straight ahead (up the side of a
    // pit, it bores up the wall in front of it).
    let solid_ahead = g.ter.solid(d.pos + dir * (R + 0.6)) || g.ter.solid(d.pos + fwd * (R + 0.6));
    // Out the top: open sky over it and nothing left in front to dig.
    let sky = g.ter.height(d.pos.x, d.pos.z) < d.pos.y + 0.5;
    if sky && !solid_ahead && d.pitch > 0.15 && d.under_t > 0.3 {
        // Dug up through the surface: out it comes, with what it was carrying.
        d.phase = Phase::Air;
        d.vel += v3(0., 3., 0.);
        d.dig_cool = 0.5;
        d.last = Some(Did::Out);
        d.squash.kick(3.);
        crater_by(g, d.pos - v3(0., R * 0.5, 0.), R, true);
        me(g, Feel::Pop, 0.5);
        g.sfx(Sfx::Land(0.5), None);
    } else if !solid_ahead && !g.ter.solid(d.pos - v3(0., R + 1., 0.)) && d.diving <= 0. {
        // Out into open space, nothing ahead to dig and nothing under it (a pit, a cliff): it
        // falls.
        d.phase = Phase::Air;
        d.dig_cool = 0.3;
    }
}

/// A scoop with its shields: a bite ahead and down (or straight down, standing still), bigger
/// in a chain pressed in rhythm, and a lunge into it.
fn scoop(g: &mut Game, d: &mut Digger, i: &Input) {
    let t = d.since_scoop;
    d.chain = if t >= CHAIN.0 && t <= CHAIN.1 {
        (d.chain + 1).min(CHAIN_MAX)
    } else if t < CHAIN.0 {
        return; // too quick: mashing doesn't chain
    } else {
        1
    };
    d.since_scoop = 0.;
    d.swing = 1.;
    d.wheel_v += 7. + 2. * d.chain as f32;
    let r = 2.2 + 0.5 * d.chain as f32;
    let fwd = d.fwd();
    // Ahead only when the stick says so: falling into its own pit doesn't turn a chain
    // straight down into one that tunnels forward.
    let moving = i.thr > 0.2;
    let at = if moving {
        d.pos + fwd * (R + r * 0.5) - v3(0., R * 0.7, 0.)
    } else {
        d.pos - v3(0., R * 0.6, 0.)
    };
    crater_by(g, at, r, true);
    if moving {
        d.vel += fwd * (2. + d.chain as f32);
    }
    d.squash.kick(2. + d.chain as f32);
    if d.chain == CHAIN_MAX {
        me(g, Feel::Land, 0.5); // the top of a chain lands harder
    }
    d.last = Some(Did::Scoop(d.chain));
}

/// Where you are: the digger, if you're it, else your mech.
pub fn here(g: &Game) -> V3 {
    g.digger.as_ref().map_or_else(|| g.p().pos(), |d| d.pos)
}
/// The digger's trip: a mech whose feet dropped this far when the ground under it gave way goes
/// down.
pub const TRIP: f32 = 2.;
/// Used by `dig::replant`: knocks it down, falling away from `from`.
pub fn trip(g: &mut Game, id: MechId, from: V3) {
    let m = &g.mechs[id];
    let (dx, dz) = (m.x - from.x, m.z - from.z);
    let l = hypot2(dx, dz).max(1e-3);
    crate::down::knock_down(g, id, [dx / l, dz / l]);
}
