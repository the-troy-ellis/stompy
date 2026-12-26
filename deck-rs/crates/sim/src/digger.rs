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
use crate::dig::{crater_by, replant};
use crate::effects::particle;
use crate::feel::feel;
use crate::game::*;
use crate::ground::{Bite, Mat};
use crate::math::*;
use crate::spring::Spring;
use crate::tube::At;

/// The ball's radius: its tunnel is 6 m across.
pub const R: f32 = 3.;
/// How its tunnels are bored and ridden (DEVELOPER's, to compare on the Deck; the owner,
/// 2026-12-02, of the tunnels feeling unsatisfying: "Lets try those options"): the tunnel's
/// radius (4 m: "8m tunnels have a good balance feel"; it was `R`, 3 m, which left the 2.2 m
/// ball only 0.8 m of room), whether the bore turns and pitches gently at speed (`BEND_R`,
/// `CREST_R`; on: "Gentle bore yes").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DigOpts {
    pub tunnel_r: f32,
    pub gentle: bool,
    /// Curled, the stick pushes it the way it points, from the camera, in its tunnels too (the
    /// owner, 2026-12-04: "there is a 'direction' the ball is supposed to face to move instead
    /// of just rolling freely"); or, as it was, in a tunnel the stick drives it on the way it
    /// faces and leans it up the sides.
    pub free: bool,
    /// On the gyro it climbs walls (the owner, 2026-12-04: "if the gyro is engaged it should be
    /// able to climb walls"): its buckets cling to anything, pushed at a wall it climbs from still,
    /// it drives up under overhangs, leans further round a tunnel, and let go on a wall it's off up
    /// it. Off, the gyro as it was before.
    pub climb: bool,
}
impl Default for DigOpts {
    fn default() -> Self {
        DigOpts {
            tunnel_r: TUNNEL_SIZES[1],
            gentle: true,
            free: true,
            climb: true,
        }
    }
}
/// The tunnel sizes DEVELOPER offers (radius, m).
pub const TUNNEL_SIZES: [f32; 3] = [3., 4., 5.];
/// Gentle boring: at speed it turns along a curve no tighter than `BEND_R` m in radius, and goes over a crest or through a dip no tighter than `CREST_R` (at 12 m/s: 0.67
/// rad/s of turn and 0.5 of pitch, against 1.7 and 2.2), so a ball can ride what it bores.
const BEND_R: f32 = 18.;
const CREST_R: f32 = 24.;
/// (Never slower than this, rad/s, so steering a slow bore, through rock, isn't sluggish: there
/// its curves are a little tighter.)
const BEND_MIN: f32 = 0.5;
const CREST_MIN: f32 = 0.4;
/// Slower than this (m/s) a bore turns quicker, up to its full `BORE_TURN` from a stop: a ball
/// can turn on the spot, and stopped in a tunnel it can face a branch and bore off (bug 11).
const SPOT_V: f32 = 8.;
/// Boring with the stick pushed sideways, it creeps on at this share of its speed as it turns.
const SIDE_PUSH: f32 = 0.25;
/// How far its middle rides off the ground when rolling (its ride wheels' reach): well under a
/// tunnel's radius, so it rolls along its tunnels clear of the roof and walls (a tunnel's walls on
/// the 2 m grid come in a little from the 3 m it bores).
pub const ROLL_R: f32 = 2.2;
/// Rolling on the ground, a puff of dust off each side every this many metres.
pub const DUST_EVERY: f32 = 0.45;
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
/// Rolling on the surface: the most the stick drives it to (72 km/h), the most it goes downhill
/// (115, softly), how fast it turns, its rolling resistance.
const ROLL_PUSH_MAX: f32 = 20.;
const ROLL_MAX: f32 = 32.;
const ROLL_TURN: f32 = 2.3;
const ROLL_DRAG: f32 = 0.18;
/// Rolling through its tunnels with the buckets in: driven to more (122 km/h), the most it goes
/// (150), less resistance.
const TUNNEL_PUSH_MAX: f32 = 34.;
const TUNNEL_MAX: f32 = 42.;
const TUNNEL_DRAG: f32 = 0.06;
/// The engine (docs/specs/11-digger-engine.md). The ball's spin inertia, a share of a solid
/// ball's (I = HEFT m R²: less spins up and skids quicker). The ground's grip: friction up to this
/// times how hard it's pressed on. The motor in its wheel: at most this much (m/s² at its rim),
/// and this much power ((m/s)²/s: its push falls off as it spins faster, so it climbs slower than
/// it rolls), the gyro adding this share of it at full spin. The buckets' grip, driving (m/s²
/// onto what it touches; more than gravity, so it climbs walls and holds on to a slight
/// overhang), and the gyro's at full spin; they hold it to ground this near it (round a lip) but
/// not for `GRIP_OFF` s after a hop, a kick, a ram or bursting out.
const HEFT: f32 = 0.67;
const GRIP_MU: f32 = 1.2;
const MOTOR_ACC: f32 = 50.;
const MOTOR_POWER: f32 = 260.;
const GYRO_POWER: f32 = 0.8;
/// Agile (the owner, 2026-12-03: "Can we make the ball feel more agile? Rolling on the surface
/// feels tedious"): out in the open its motor has this much power, and a free
/// ball pushed off the way it's rolling carves round toward it, its speed and spin with it (the
/// buckets bite and turn it, rather than it grinding round on the ground's grip alone), up to
/// `STEER_TURN` radians a second, and no harder than `STEER_LAT` m/s² across its way; pushed
/// back against the way it's going (past `STEER_BACK` radians off), it brakes instead.
const AGILE_POWER: f32 = 420.;
const STEER_TURN: f32 = 3.;
const STEER_LAT: f32 = 40.;
const STEER_BACK: f32 = 2.;
/// In its own tunnels its motor has this many times the power (they're the quick way about). The
/// stick sideways is the line it rides (riding your line, the owner, 2026-12-02): full over, up
/// that side of the wall to `LEAN_LINE` radians from the bottom; between, that share of the way.
/// It's steered there by its speed up the wall: toward what closes on its line in `1/LEAN_K` s
/// (at most `LEAN_D` m/s), taken up `LEAN_RATE` a second, its weight held up, at most `LEAN_PUSH`
/// m/s². Let go, it swings back down freely, a half-pipe.
const TUNNEL_POWER: f32 = 2.;
const LEAN_LINE: f32 = 1.2;
/// On the gyro, full lean takes it this far round (up past the tube's side, toward its roof).
const LEAN_LINE_GYRO: f32 = 2.4;
const LEAN_K: f32 = 3.;
const LEAN_D: f32 = 6.;
const LEAN_RATE: f32 = 15.;
const LEAN_PUSH: f32 = 60.;
/// Carving (an assist): leaning into the wall a bend presses it against gains up to `CARVE` m/s²
/// (as hard as the bend presses, past 15 m/s² of it all); leaning away from it scrubs.
const CARVE: f32 = 12.;
const LEAN_SCRUB: f32 = 8.;
/// Round a bend its line is measured from where it would ride by itself (the tunnels' review,
/// 2026-12-04): up the outside wall as far as the bend's pull outweighs its weight (`tube_frame`:
/// the bend judged over `BEND_LOOK` m either way, its lean there at most `BEND_LEAN`). Let go,
/// it swings as a half-pipe, but its swing across the tunnel dies away at `SWING_DAMP` a second,
/// so it settles there rather than swinging up over the roof and off.
const BEND_LOOK: f32 = 4.;
/// Pushed freely in a tunnel, the stick no further across than this leans it nowhere.
const LEAN_DEAD: f32 = 0.12;
const BEND_LEAN: f32 = 1.3;
const SWING_DAMP: f32 = 3.;
/// Rolling resistance's still part: let go and slower than `SETTLE` m/s, it slows this much more
/// (m/s²), so it settles where it is rather than rocking or creeping on.
const SETTLE: f32 = 3.;
const SETTLE_ACC: f32 = 4.;
/// Let go in its tunnels, it slows this much more (m/s²) at any speed: from 30 m/s it still has
/// 10 after 9 s, and from 5 it stops in about 2 (the tunnels' review: with the brake gone that
/// hid in every touch of the ground, a slow roll there crept on for a minute).
const COAST: f32 = 1.;
/// Grip across its way (its wheel's tread) holds on gentle ground (normal up past `TREAD_LO` to
/// `TREAD_HI`, fading in); on a steep bank or a tunnel's wall it rolls sideways freely.
const TREAD_LO: f32 = 0.5;
const TREAD_HI: f32 = 0.85;
const GRIP: f32 = 1.2 * GRAV;
const GYRO_GRIP: f32 = 0.6 * GRAV;
/// On the gyro (an assist: the owner, 2026-12-04, "if the gyro is engaged it should be able to
/// climb walls") its buckets bite into anything it touches, overhangs and a tunnel's roof too,
/// and hold its weight on: `CLING` of its weight, pressing it on more the further the ground
/// faces down past `CLING_FROM` (a wall 0.6 g, a roof 1.6 g), at full spin. With `GYRO_GRIP`
/// that's enough to hang on a wall and roll round a roof with the stick let go.
const CLING: f32 = GRAV;
const CLING_FROM: f32 = 0.6;
const REACH: f32 = 0.3;
const GRIP_OFF: f32 = 0.25;
/// A hit going into the ground at less than this share of its speed is a glance: it's turned,
/// keeping its speed. On the gyro, and against the smooth walls of its own tunnels (the owner,
/// 2026-12-01: tunnels mustn't catch "in a way that ruins the momentum"), firmer hits glance too.
const GLANCE: f32 = 0.35;
const GLANCE_SLICK: f32 = 0.75;
/// Slower than this into the ground (m/s) is resting on it, not a hit: a ball pressed on by its
/// weight and its buckets meets the ground a little every step, and that took 15% of it off its
/// speed each time, a steady brake of 3 to 6 m/s² that held it under its top speed in its tunnels
/// (the tunnels' review, 2026-12-04).
const REST: f32 = 1.;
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
/// In its tunnel, steered freely (bug 13, the owner, 2026-12-04: "Why does the camera swing
/// around so much in the tunnels?"): the camera looks along the tunnel's line, not the way the
/// ball rolls (which in a round tunnel is as much across and up its walls), toward a point
/// `CAM_AHEAD` seconds of its speed on (3 to 12 m), turning there at `CAM_LINE` a second. It
/// turns round only once the ball has rolled back along the tunnel faster than `CAM_BACK_V` for
/// `CAM_BACK_T` s, the stick not pulling it back (rocking at the bottom doesn't).
const CAM_LINE: f32 = 5.;
const CAM_AHEAD: f32 = 0.4;
const CAM_BACK_V: f32 = 2.;
const CAM_BACK_T: f32 = 0.5;
/// Where its tunnel meets another, the one it's been looking along is kept if it's no more than
/// `LINE_NEAR` m further than the nearest; and through a gap in its walls (a fork's mouth, a
/// crossing) the camera keeps looking along it for up to `CAM_GAP` s.
const LINE_NEAR: f32 = 1.5;
const CAM_GAP: f32 = 0.4;
/// A hop on A, on the surface.
const HOP: f32 = 8.;
/// Curling up from standing on the ground (X), it leaps (the owner, 2026-12-03: "I think he
/// should leap forward when transforming so the ball starts out with some momentum"): off the
/// way the stick points (as the camera faces), or the way it faces let go, this fast (m/s; on
/// top of what it walked that way), and up this fast: about 7 m on, curled up in the air, landing
/// rolling.
const LEAP_V: f32 = 11.;
const LEAP_UP: f32 = 6.;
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
pub const SWING: f32 = 0.4;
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
/// it rolls on, steadied: it steers stiffer at speed (by up to this share), its buckets press
/// harder (`GYRO_GRIP`) and its motor has more (`GYRO_POWER`). Let go and the spin dumps: on the
/// ground `DUMP` m/s more (at least a launch from still); in the air, into its wheel, so it goes
/// when it lands.
const BRACE: f32 = 3.;
const GYRO_STIFF: f32 = 0.55;
const DUMP: f32 = 14.;
/// Held on the move, the gyro builds speed (the owner, 2026-12-05: "if you hold down the gyro the
/// speed will slowly accelerate as if the gyro is adding speed"): it spins the ball's rim on
/// `GYRO_ACC` m/s² the way it's rolling (gripping, it goes about 3.5 m/s faster a second), stick or no
/// stick, up to `GYRO_TOP` times its top in a tunnel (59 m/s, 212 km/h). Out in the open, less
/// (the owner, 2026-12-05: "Build in the open too, but not as much as the tunnels"): `GYRO_ACC_OPEN`
/// (more than in a tunnel: the open ground drags more; about 3 m/s faster a second),
/// up to `GYRO_TOP_OPEN` times its top there (38 m/s, 138 km/h). Its top is that while it's
/// held; let go, it eases back to the usual top.
const GYRO_ACC: f32 = 18.;
pub const GYRO_TOP: f32 = 1.4;
const GYRO_ACC_OPEN: f32 = 26.;
pub const GYRO_TOP_OPEN: f32 = 1.2;
/// Past its top, the rush of speed in the hands and the view is up to this many times harder
/// (the owner, 2026-12-05: "Some speed vibration and tunnel vision would look good when it gets
/// going fast enough").
const RUSH_OVER: f32 = 2.;
/// Climbing (the owner, 2026-12-02: "I think the digger should be able to roll climb up walls"):
/// the engine's own (the buckets' grip and the motor), not a rule. Climbing, a bucket bites every
/// `CLIMB_GRAIN` s: a scrape, a tick in the hands, grit falling.
const CLIMB_GRAIN: f32 = 0.12;
/// Its attacks (the owner, 2026-12-01, of making its movement count in a fight: "1 and 2 feel
/// like a natural fit"). Rammed into a demigod at more than `RAM_MIN` m/s (closing on it), it
/// shoves it and staggers it; at `RAM_KNOCK` (86 km/h: a launch, a dump, downhill) it knocks it
/// down. It bounces off and is dazed for `RAM_DAZE` s.
const RAM_MIN: f32 = 10.;
const RAM_KNOCK: f32 = 24.;
const RAM_SHOVE: f32 = 9.;
const RAM_DAZE: f32 = 0.5;
/// Sensing ore: how far, and how often it feels round.
pub const SENSE: f32 = 40.;
const SENSE_T: f32 = 0.4;
/// Against a chunk of ore: how fast it's put back out of it (m/s), the slowest hit that clangs, and
/// how fast it slides round one it's boring at.
const ORE_OUT: f32 = 40.;
const ORE_CLONK: f32 = 3.;
const ORE_SLIDE: f32 = 5.;
/// Without the gyro (the owner, 2026-12-01: "the digger rolling and tumbling when the gyro isn't
/// engaged and when it is it rolls upright or banks along curves and roll smoothly through
/// tunnels"; 2026-12-02: "the ball should roll like a ball unless the gyro is engaged"), a free
/// ball: its spin is its own, any way, so knocked it tumbles and skids as a ball does (the
/// grip at what it hits turns its spin). Let go (not driving: its buckets aren't biting), a hard
/// hit (faster than `RATTLE` m/s into it) bounces it back `BOUNCE` of the hit. On the gyro it
/// doesn't bounce, its axle is held level, and it leans into curves at most `LEAN_MAX` radians.
const RATTLE: f32 = 6.;
const BOUNCE: f32 = 0.4;
const LEAN_MAX: f32 = 0.6;
/// The most it moves in one step against the ground: faster than this a frame, it takes the frame
/// in smaller steps, so it can't pass through a wall at speed.
const SUBSTEP: f32 = 0.4;
/// Off the ground no longer than this (s) and still within reach of it, the stick still steers
/// it: rolling down a tunnel that runs across the ground's 2 m grid it skips a hand's width off
/// every facet (the tunnels' review measured 30 skips in 5 s), and each skip was a frame
/// the stick did nothing.
const COYOTE: f32 = 0.12;
/// The ground's normal from one step to the next, turned less than this (its cosine: 15°), is
/// eased half way from the last: the grid's facets don't jolt its grip, its lean and its spin.
const SOFT: f32 = 0.966;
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
    /// The ball's spin (radians a second about this axis): a ball's, any way at all; on the gyro,
    /// a wheel's, about its axle. Gripping, it's the spin that rolls it at its speed.
    pub w: V3,
    /// Its shell's axes in the world (its axle through the shields, its up, its front), turned
    /// by its spin as it rolls, held level by the gyro, upright standing (drawing).
    pub shell: [V3; 3],
    /// What it last touched (its normal), kept through the air: in a tunnel its spin is carried
    /// round from it to what it touches next.
    pub touched: V3,
    /// The gyro: how far its middle wheel is spun up (LT held), 0 to 1 (0 not spinning).
    pub rev: f32,
    /// The ground it's on (its normal), and that ground if it's a wall (steeper than about 63°).
    /// None in the air.
    pub floor: Option<V3>,
    pub wall: Option<V3>,
    /// Driving up a wall: climbing it; and the time until its next bucket bites.
    pub climbing: bool,
    pub climb_t: f32,
    /// A moment after a hop, a ram or bursting out when its buckets don't hold it on.
    pub grip_off: f32,
    /// A moment while a tunnel's mouth draws it in (`funnel`): it rolls as it does in a tunnel,
    /// facing the way it goes, so the stick doesn't steer it back out.
    pub drawn: f32,
    /// The next fork along its tunnel, and the way on it would take riding as it is (`ride_fork`).
    pub fork: Option<Fork>,
    /// Ore it senses in the ground near it (the nearest piece, within `SENSE` m), worked out
    /// every `SENSE_T` s, and the time to its next ping.
    pub ore_near: Option<V3>,
    /// Time till a chunk of ore can clang on it again, and to the next grain of scraping round one.
    pub clonk_t: f32,
    pub grind_t: f32,
    pub sense_t: f32,
    pub ping_t: f32,
    /// Dazed after ramming something (seconds left): the stick does nothing.
    pub daze: f32,
    /// Its lean into a curve on the gyro, like a wheel's (drawing, and the camera).
    pub lean: f32,
    /// A launch waiting for this frame's movement: the speed it goes at. And the gyro dumped in
    /// the air: how much faster it goes when it lands.
    pub launch: Option<f32>,
    pub dumped: f32,
    /// Its feet, standing: planted where they landed, or swinging to the next spot. `feet_ok` is
    /// false when they aren't on the ground (curled, in the air): they're planted afresh under
    /// it when it stands.
    pub feet: [DigFoot; 2],
    pub feet_ok: bool,
    /// The gait's clock, 0 to 1 round a step cycle; it runs by the ground covered.
    pub cyc: f32,
    /// How far out the buckets are, 0 in to 1 out (drawing).
    pub buckets: f32,
    /// The bucket wheel's turn, and how fast it turns (radians a second): it spins as it bores
    /// and with each scoop.
    pub wheel: f32,
    pub wheel_v: f32,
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
    /// How far on to its next puffs of rolling dust (one each side at 1).
    pub dust: f32,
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
    /// Turned round in a tube by holding back, until the stick goes forward again. (Braked to a
    /// stop with it held back counts too: it turns round only on a fresh pull back.)
    pub turned: bool,
    /// Steered last frame the way the stick points as the camera faces (a free ball, the gyro's
    /// wheel, walking), not along its tunnel or its bore: then the camera mustn't chase its
    /// heading, which chases the camera (bug 10).
    pub cam_steer: bool,
    /// In its tunnel, steered freely (bug 13): the way along the tunnel the camera looks (flat,
    /// kept from frame to frame round the bends), and how long it's been rolling back the other
    /// way along it (seconds) with the stick not pulling it back.
    pub cam_line: Option<V3>,
    pub cam_back: f32,
    /// How long its tunnel's line has been lost from under it (seconds: `CAM_GAP`).
    pub cam_gap: f32,
    /// How long it's been off the ground (seconds; 0 on it): a hop over a bump of the ground's
    /// grid this short still steers (`COYOTE`).
    pub air_t: f32,
    /// What it did this frame, for the tests and the HUD: dived in, burst out, came out the top.
    pub last: Option<Did>,
}
/// A fork in its tunnel ahead: how far on along the tunnel, where, and the way on it would take
/// riding as it is now (`ride_fork`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fork {
    pub dist: f32,
    pub at: V3,
    pub way: V3,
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
    /// Curled up into a ball, stood up out of one; curled up leaping off its feet (the leap
    /// follows the curl the same frame).
    Curl,
    Uncurl,
    Leap,
    /// Launched after spinning up, or the gyro dumped into speed.
    Boost,
    /// Rammed a demigod: knocked it down (true), or shoved it (false).
    Ram(bool),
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
            w: V3::ZERO,
            shell: [v3(1., 0., 0.), v3(0., 1., 0.), v3(0., 0., 1.)],
            touched: v3(0., 1., 0.),
            rev: 0.,
            floor: None,
            wall: None,
            climbing: false,
            climb_t: 0.,
            grip_off: 0.,
            drawn: 0.,
            fork: None,
            ore_near: None,
            clonk_t: 0.,
            grind_t: 0.,
            sense_t: 0.,
            ping_t: 0.,
            daze: 0.,
            lean: 0.,
            launch: None,
            dumped: 0.,
            feet: [DigFoot::default(); 2],
            feet_ok: false,
            cyc: 0.45,
            buckets: 0.,
            wheel: 0.,
            wheel_v: 0.,
            was: [false; 3],
            chain: 0,
            since_scoop: 9.,
            swing: 0.,
            grain: 0.,
            rush: 0.,
            dust: 0.,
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
            cam_steer: false,
            cam_line: None,
            cam_back: 0.,
            cam_gap: 0.,
            air_t: 0.,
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
    /// How fast its spin turns its surface along `dir` on ground with normal `n` (m/s): the speed
    /// it would roll at that way, gripping.
    pub fn rim(&self, dir: V3, n: V3) -> f32 {
        self.w.cross(n).dot(dir) * ROLL_R
    }
    /// Its rim's speed along where it faces, on the level (m/s): its rolling speed, gripping.
    pub fn roll_w(&self) -> f32 {
        self.rim(self.fwd(), v3(0., 1., 0.))
    }
    /// Spun to roll `sp` m/s along `dir` on ground with normal `n`, and no other way.
    pub fn spin_to(&mut self, n: V3, dir: V3, sp: f32) {
        self.w = n.cross(dir).norm() * (sp / ROLL_R);
    }
    /// Spun to roll exactly as it's going over ground with normal `n` (no slip).
    pub fn rolling(&mut self, n: V3) {
        let vt = self.vel - n * self.vel.dot(n);
        self.w = n.cross(vt) * (1. / ROLL_R);
    }
    /// Its roll as it's heard: how fast it's rolling, a share of its top speed where it is, and
    /// whether in a tunnel; `None` when it isn't rolling to be heard (standing, boring, braced,
    /// out in the open air, or slow). The game plays it as one smooth rumble, rising with its
    /// speed (the owner, 2026-12-02, of the ticks it was: "it sounds too much like a roller
    /// coaster").
    pub fn roll_sound(&self) -> Option<(f32, bool)> {
        if self.phase == Phase::Under || self.rev > 0. || self.open > 0.5 || !self.ball {
            return None;
        }
        let tube = self.in_tube > 0.;
        let k = clamp(
            self.vel.len() / if tube { TUNNEL_MAX } else { ROLL_MAX },
            0.,
            1.,
        );
        (k >= 0.1 && (self.phase != Phase::Air || tube)).then_some((k, tube))
    }
    /// The boring's rumble, while it bores through the ground: how hard it's going (its share of
    /// its boring top speed), how often a bucket bites (a second), and how hard what it's cutting
    /// is (0 loose to 1 bedrock).
    pub fn bore_sound(&self) -> Option<(f32, f32, f32)> {
        (self.phase == Phase::Under && self.mat != Mat::Air).then(|| {
            (
                clamp(self.vel.len() / BORE_MAX, 0., 1.),
                self.wheel_v * 8. / TAU,
                bite_hard(self.mat.bite()) - 1.,
            )
        })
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
/// How hard each bucket's bite is felt boring (the bore row, times `bite_hard`).
const BITE_THUNK: f32 = 0.25;
/// How hard a bite is, for its thunk and the rumble's grit: 1 loose to 2 bedrock.
fn bite_hard(b: Bite) -> f32 {
    match b {
        Bite::Loose => 1.,
        Bite::Earth => 1.35,
        Bite::Scrap => 1.6,
        Bite::Rock => 1.8,
        Bite::Bedrock => 2.,
    }
}
fn bore_speed(m: Mat) -> f32 {
    match m.bite() {
        _ if m == Mat::Air => 1.15,
        Bite::Loose => 1.1,
        Bite::Earth => 0.9,
        Bite::Scrap => 0.8,
        Bite::Rock => 0.62,
        Bite::Bedrock => 0.,
    }
}
/// How strongly it is felt from where you are: always, in the digger; left waiting, not at all.
fn me(g: &mut Game, ev: Feel, k: f32) {
    if !g.digging() {
        return;
    }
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
    let (a, b, scoop) = (i.jets, i.centre, i.punch || i.dash); // L4 scoops as R4 does
    let (pa, pb, ps) = (a && !d.was[0], b && !d.was[1], scoop && !d.was[2]);
    d.was = [a, b, scoop];
    // X: curl up, or stand up (not while boring: the buckets are on the ball).
    if i.target && d.phase != Phase::Under {
        if d.ball {
            uncurl(g, &mut d);
        } else {
            let standing = d.phase == Phase::Rolling && d.open > 0.5;
            curl(g, &mut d);
            if standing {
                leap(g, &mut d, i);
            }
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
        let climb = climbs(g, &d, i);
        rev(g, &mut d, climb, dt);
    } else if d.rev > 0. {
        if i.missile || d.rev < REV_MIN || d.dig {
            d.rev = 0.; // too short, or digging: nothing
            d.rolling(v3(0., 1., 0.));
        } else {
            boost(g, &mut d);
        }
    }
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
        against_ore(g, &mut d, 0., dt);
        against_town(g, &mut d, 0., dt);
        if crate::wreck::ball(g, &mut d, dt) {
            me(g, Feel::Wade, 1.);
        }
    }
    shell(&mut d, dt);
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
    // Standing up, once it's slow enough to; curled, a ball.
    let stand = !d.ball && d.phase != Phase::Under && d.speed() <= WALK_MAX + 1.;
    // (under half a second to curl and to stand: long enough to see it transform)
    d.open = clamp(d.open + if stand { dt * 2.2 } else { -dt * 2.4 }, 0., 1.);
    d.squash.step(dt, 0.);
    if (d.pos - *d.trail.last().unwrap_or(&d.pos)).len() >= TRAIL_STEP {
        d.trail.push(d.pos);
        if d.trail.len() > TRAIL_N {
            d.trail.remove(0);
        }
    }
    g.digger = Some(d);
}

/// On the surface, in a tunnel or in the air. Curled, a rolling ball (`roll`, the engine of
/// docs/specs/11-digger-engine.md): its own spin, gripping the ground where it touches, driven by
/// a motor in its wheel, held to what it rolls on by its buckets. Standing, it walks: slow,
/// sure-footed, stopping where it's let go and holding on a slope.
fn surface(g: &mut Game, d: &mut Digger, i: &Input, dt: f32, pa: bool, pb: bool, ps: bool) {
    let grounded = d.phase == Phase::Rolling;
    // (for steering: on the ground, or skipped off it for a moment over a bump)
    let steers = grounded || (d.air_t < COYOTE && near_ground(g, d));
    // Standing (or about to: it stands once it's slow enough).
    let walking = !d.ball && d.speed() <= WALK_MAX + 1.;
    // Spinning the gyro up from still: braced where it is.
    // (on the ground or just off it: a free ball resting in a tube's round floor can lift a
    // hand's width off it for a frame, and its stored spin mustn't grip and go)
    // (not pushed at a wall right in front of it: on the gyro, that climbs it)
    let braced =
        d.rev > 0. && d.speed() < BRACE && (grounded || near_ground(g, d)) && !climbs(g, d, i);
    // In the air, curled: the stick does nothing; it goes where it was thrown.
    let flying = !steers && d.ball && !walking;
    // Steering: the stick points where to go, relative to the camera (the owner, 2026-12-01, of
    // the tank steering: "Steering"). A free ball (the owner, 2026-12-02: "the ball should roll
    // like a ball unless the gyro is engaged") is pushed the way it points: no heading to turn,
    // it rolls any way, and turning is pushing against the way it's going. On the gyro it's a
    // wheel (an assist): its heading turns that way, quicker the slower it's going, and pushes on
    // as it comes round; pointed back against the way it's rolling, it brakes first.
    let along = d.vel.dot(d.fwd());
    let gyro = d.rev > 0.2;
    let (mut thr, mut shove) = (0., 0.);
    let mut aim = None;
    d.cam_steer = false;
    // In its tunnels (an assist: the half-pipe, the owner, 2026-12-01): it faces the way it's
    // going, the stick up drives it on, sideways pushes it up that side of the wall (a steady
    // push: full lean holds it about 35° up), held back brakes it and then turns it round.
    // (pushed freely, as on open ground, unless DEVELOPER asks for this as it was)
    let tunnel = !g.dig_opts.free && steers && d.ball && !braced && (d.roofed(g) || d.drawn > 0.);
    let (f, l) = (clamp(i.thr, -1., 1.), clamp(i.turn, -1., 1.));
    if d.daze > 0. {
        // Dazed from a ram: no steering, no push.
    } else if flying {
    } else if tunnel {
        // (the way the tunnel goes, from its recorded line: riding up a wall, its own way
        // points across the tunnel, which isn't where it's heading)
        let h = match tube_way(g, d) {
            Some(t) if v3(d.vel.x, 0., d.vel.z).len() > 2. => {
                let t = if t.dot(d.vel) >= 0. { t } else { t * -1. };
                v3(t.x, 0., t.z) * 10.
            }
            _ => v3(d.vel.x, 0., d.vel.z),
        };
        if h.len() > 2. && f >= 0. {
            let s = if h.dot(d.fwd()) >= 0. { 1. } else { -1. };
            let way = (h * s).x.atan2((h * s).z);
            d.heading += wrap(way - d.heading) * (10. * dt).min(1.);
        }
        if f < -0.3 && along > 1. {
            thr = f; // braking
            d.turned = true; // and stopped, it stays facing on (bug 10): pull back again to turn
        } else if f < -0.3 {
            if !d.turned {
                d.heading = wrap(d.heading + PI); // stopped: turned round
                d.turned = true;
            }
        } else {
            d.turned = false;
            thr = f.max(0.);
            shove = l;
        }
    } else if let (Some((want, m)), true) = (
        stick(d, i),
        g.dig_opts.free
            && d.ball
            && !braced
            && steers
            && (d.roofed(g) || d.drawn > 0.)
            && (gyro || tube_way(g, d).is_some()),
    ) {
        // In a tunnel, pushed freely (the free ball in its own tunnels, the gyro in any): the push
        // (from the camera) splits. Along the tunnel drives it on (or brakes it, and stopped,
        // turns it round to go); across leans it up that side to a line it holds (round toward
        // the roof on the gyro), as the stick's sideways did before. (Pushed straight at a wall,
        // the free ball drove up it and over the top: the tunnels' review, 2026-12-04, measured
        // it off the ground a third of the time and spinning round.)
        d.cam_steer = true;
        // (the camera looks along the tunnel to a point ahead of it, so round a bend it looks a
        // little across: the stick is taken along the tunnel where the ball is, so held straight
        // up it doesn't lean it in)
        let want = match d.cam_line {
            Some(c) if wrap(c.x.atan2(c.z) - d.cam_yaw).abs() < 0.8 => {
                want + wrap(c.x.atan2(c.z) - d.cam_yaw)
            }
            _ => want,
        };
        let push = v3(want.sin(), 0., want.cos()) * m;
        let flat = v3(d.vel.x, 0., d.vel.z);
        let t = match tube_way(g, d) {
            Some(t) if v3(t.x, 0., t.z).len() > 0.1 => v3(t.x, 0., t.z).norm(),
            _ if flat.len() > 0.5 => flat.norm(),
            _ => d.fwd(),
        };
        let s = if flat.len() > 2. {
            flat.dot(t)
        } else if push.dot(t).abs() > 0.3 {
            push.dot(t)
        } else {
            d.fwd().dot(t)
        };
        let way = if s >= 0. { t } else { t * -1. };
        d.heading += wrap(way.x.atan2(way.z) - d.heading) * (10. * dt).min(1.);
        thr = push.dot(way);
        // (a thumb a little off straight doesn't lean it)
        let across = push.dot(v3(0., 1., 0.).cross(way).norm());
        shove = if across.abs() < LEAN_DEAD { 0. } else { across };
    } else if let (Some((want, m)), true) = (stick(d, i), d.ball && !gyro && !braced && steers) {
        // A free ball: pushed the way the stick points. Its heading (where it digs, where the
        // camera looks) is the way it goes; slow, the way it's pushed.
        d.cam_steer = true;
        aim = Some(v3(want.sin(), 0., want.cos()));
        thr = m;
        let h = v3(d.vel.x, 0., d.vel.z);
        let face = if h.len() > 2. { h.x.atan2(h.z) } else { want };
        d.heading += wrap(face - d.heading) * (6. * dt).min(1.);
    } else if let Some((want, m)) = stick(d, i) {
        d.cam_steer = true;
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
    } else if grounded && d.ball && d.speed() > 2. {
        // Let go, rolling: it faces the way it's going.
        let h = v3(d.vel.x, 0., d.vel.z);
        let s = if h.dot(d.fwd()) >= 0. { 1. } else { -1. };
        let want = (h * s).x.atan2((h * s).z);
        d.heading += wrap(want - d.heading) * (4. * dt).min(1.);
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
    if let Some(sp) = d.launch.take() {
        let n = d.floor.unwrap_or(v3(0., 1., 0.));
        let way = drive_dir(fwd, n);
        if grounded && (d.roofed(g) || (g.dig_opts.climb && n.y < 0.45)) {
            // In a tunnel, off at once the way it faces, like a pinball off the plunger; hanging
            // on a wall on the gyro, off up it (its grip goes with the gyro: spun up the wall it
            // would only drop).
            d.vel = d.vel - way * d.vel.dot(way) + way * sp;
            d.spin_to(n, way, sp);
        } else {
            // Launched: all that spin, gripping away with a skid. (A ball spinning `u` at its rim
            // and going `v` grips to (v + HEFT u) / (1 + HEFT).)
            let v0 = d.vel.dot(way);
            d.spin_to(n, way, (sp * (1. + HEFT) - v0) / HEFT);
        }
    }
    if grounded && walking {
        walk(g, d, thr, dt);
    } else {
        let pitch = want_pitch(d, i);
        let aim = aim.unwrap_or(fwd);
        if roll(g, d, thr, aim, shove, braced, pitch, dt) {
            return; // rolled into a bank with the buckets out: in it goes
        }
    }
    // A (an assist): a hop, off whatever it's on (on a wall, away from it).
    if grounded && pa {
        let n = d.floor.unwrap_or(v3(0., 1., 0.));
        d.vel += n * HOP;
        d.wall = None;
        d.last = Some(Did::Hop);
        d.phase = Phase::Air;
        d.grip_off = GRIP_OFF;
        g.sfx(Sfx::Land(0.4), None);
    }
    // Scooping on the ground, or just over it (dropping into its own pit keeps the chain going).
    if ps && !d.roofed(g) && d.pos.y - ROLL_R - g.ter.height(d.pos.x, d.pos.z) < 2.5 {
        scoop(g, d, i);
    }
    // A tunnel's mouth draws it in, and at a fork the line it rides picks the branch (assists).
    if d.ball && !walking {
        funnel(g, d, dt);
        if d.roofed(g) {
            ride_fork(g, d, dt);
        } else {
            d.fork = None;
        }
    }
    // Speed is capped, softly (an assist): faster than its top (a dumped gyro, downhill) it eases
    // back down to it over a second or so. The gyro held, its top is higher (`GYRO_TOP`).
    let top = if d.rev > 0.2 {
        gyro_top(g, d)
    } else {
        top_speed(g, d)
    };
    let sp = d.speed();
    if sp > top {
        let k = (sp - (sp - top) * (2. * dt).min(1.)) / sp;
        d.vel = v3(d.vel.x * k, d.vel.y, d.vel.z * k);
    }
}

/// Its top speed where it is (in a tunnel, or out in the open), without the gyro.
pub fn top_speed(g: &Game, d: &Digger) -> f32 {
    if d.roofed(g) || d.in_tube > 0. {
        TUNNEL_MAX
    } else {
        ROLL_MAX
    }
}
/// Its top speed where it is on the gyro, held: `GYRO_TOP` times its top in a tunnel,
/// `GYRO_TOP_OPEN` out in the open.
pub fn gyro_top(g: &Game, d: &Digger) -> f32 {
    let top = top_speed(g, d);
    top * if top == TUNNEL_MAX {
        GYRO_TOP
    } else {
        GYRO_TOP_OPEN
    }
}
/// How far past its top speed it is, toward the gyro's (`gyro_top`): 0 at its top or under, 1
/// flat out on the gyro (the camera's tremble, and the streaks and the smear).
pub fn overspeed(g: &Game, d: &Digger) -> f32 {
    let top = top_speed(g, d);
    clamp((d.vel.len() - top) / (gyro_top(g, d) - top), 0., 1.)
}
/// How much ground with normal `n` is gentle ground, 0 (a steep bank, a wall) to 1: where a
/// wheel's tread holds (`TREAD_LO` to `TREAD_HI`).
fn tread(n: V3) -> f32 {
    clamp((n.y - TREAD_LO) / (TREAD_HI - TREAD_LO), 0., 1.)
}

/// Agile (`STEER_TURN`): a free ball pushed off the way it's rolling over ground with normal `n`
/// turns toward `md`, its speed over the ground and its rolling spin turned with it, for `h` s,
/// as hard as the stick's push `m`, on gentle ground. Pushed back against its way, nothing: it
/// brakes.
fn carve_round(d: &mut Digger, md: V3, n: V3, m: f32, h: f32) {
    let vt = d.vel - n * d.vel.dot(n);
    let sp = vt.len();
    if sp < 1. {
        return;
    }
    let way = vt * (1. / sp);
    let off = way.cross(md).dot(n).atan2(way.dot(md));
    if off.abs() > STEER_BACK {
        return;
    }
    // (on gentle ground only, as the gyro's tread: up a bank or a wall it rolls as it rolls)
    let rate = STEER_TURN.min(STEER_LAT / sp) * m * tread(n);
    let a = clamp(off, -rate * h, rate * h);
    let (c, s) = (a.cos(), a.sin());
    // Turned about `n`: v cos a + (n × v) sin a, for the part along the ground.
    let turn = |v: V3| {
        let flat = v - n * v.dot(n);
        n * v.dot(n) + flat * c + n.cross(flat) * s
    };
    d.vel = turn(d.vel);
    d.w = turn(d.w);
}

/// Whether it's within half a metre of the ground.
fn near_ground(g: &Game, d: &Digger) -> bool {
    g.ter.nearest(d.pos, ROLL_R, 0.5).is_some()
}

/// Which way the wheel drives on ground with normal `n`, heading `fwd`: along the ground the way
/// it faces; facing into a bank or a wall, up it (and along it as far as it faces along it). Not
/// under an overhang, where up is off it: there, along it the way it faces.
fn drive_dir(fwd: V3, n: V3) -> V3 {
    drive_on(fwd, n, false)
}
/// `drive_dir`, or on the gyro (`cling`), where its buckets hold it on under an overhang too: up
/// that as well.
fn drive_on(fwd: V3, n: V3, cling: bool) -> V3 {
    let along = fwd - n * fwd.dot(n);
    let up = v3(0., 1., 0.) - n * n.y;
    let over = if cling {
        1.
    } else {
        clamp((n.y + 0.2) / 0.3, 0., 1.)
    };
    let into = (-fwd.dot(n)).max(0.) * over;
    let dir = along
        + if up.len() > 1e-3 {
            up.norm() * into
        } else {
            V3::ZERO
        };
    if dir.len() > 1e-3 {
        dir.norm()
    } else {
        along.norm()
    }
}

/// The ground's normal `n` eased half way from the last it touched (`SOFT`).
fn soft(n: V3, last: V3) -> V3 {
    if n.dot(last) > SOFT {
        (n + last).norm()
    } else {
        n
    }
}

/// The engine (docs/specs/11-digger-engine.md): the curled digger as a ball of radius `ROLL_R`.
/// Its spin (`w`, any way at all) and its speed are tied by the ground's grip where it touches:
/// the slip between them is taken out by friction, as much as `GRIP_MU` times how hard it's
/// pressed on (its weight into the ground, what it hits it with, the buckets' grip); past that it
/// skids. The stick drives its spin to roll it the way it points (`aim`; a motor of `MOTOR_ACC`
/// at most and `MOTOR_POWER`, so it climbs slower than it rolls); driving (or on the gyro) its
/// buckets press it onto what it touches (`GRIP`), so it holds to walls and round lips and
/// climbs; let go, it drops off. On the gyro its spin is held about the axle across its heading:
/// a wheel, gripping across its way. Every surface is the same smooth ground.
///
/// Returns true if it dug in (rolled into a bank with the buckets out, at `pitch`).
#[allow(clippy::too_many_arguments)]
fn roll(
    g: &mut Game,
    d: &mut Digger,
    thr: f32,
    aim: V3,
    shove: f32,
    braced: bool,
    pitch: f32,
    dt: f32,
) -> bool {
    let was_air = d.phase == Phase::Air;
    let tunnel = d.roofed(g) || d.drawn > 0.;
    let gyro = d.rev > 0.2;
    // In its tunnel: the way along it it's going, and how it bends there (`tube_frame`); out of
    // one, the way it faces, straight.
    let frame = if tunnel { tube_frame(g, d) } else { None };
    let (way_t, bend) = frame.unwrap_or((d.fwd(), 0.));
    // Driven on along its tunnel, it holds the line it would ride by itself (as leaning does)
    let riding = frame.is_some() && thr > 0.1 && d.ball && !braced;
    let left_t = v3(0., 1., 0.).cross(way_t).norm();
    // (on the gyro, clinging: its buckets bite into anything)
    let cling = gyro && g.dig_opts.climb;
    let (push, drag) = if tunnel {
        (TUNNEL_PUSH_MAX, TUNNEL_DRAG)
    } else {
        (ROLL_PUSH_MAX, ROLL_DRAG)
    };
    let driving = d.ball && thr.abs() > 0.1 && d.daze <= 0. && !braced;
    d.grip_off = (d.grip_off - dt).max(0.);
    d.drawn = (d.drawn - dt).max(0.);
    // How hard the buckets press it on (m/s²): driving, and the gyro's spin.
    let press = if d.grip_off > 0. || !d.ball {
        0.
    } else {
        GRIP * driving as u8 as f32 + GYRO_GRIP * d.rev
    };
    let agile = !tunnel;
    let (gyro_top, gyro_acc) = if tunnel {
        (GYRO_TOP * TUNNEL_MAX, GYRO_ACC)
    } else {
        (GYRO_TOP_OPEN * ROLL_MAX, GYRO_ACC_OPEN)
    };
    let power = MOTOR_POWER * (1. + GYRO_POWER * d.rev) * if tunnel { TUNNEL_POWER } else { 1. };
    let target = if thr >= 0. {
        thr * push
    } else {
        thr * push * 0.4
    };
    // How hard it's pressed onto ground with normal `n` (m/s²): the buckets' grip where they
    // bite, and on the gyro its cling.
    let held = |d: &Digger, n: V3| {
        if press <= 0. {
            return 0.;
        }
        if cling {
            press + CLING * d.rev.min(1.) * (CLING_FROM - n.y).max(0.)
        } else {
            press * clamp((n.y + 0.45) / 0.3, 0., 1.)
        }
    };
    // (how near the ground counts as on it: further when it's held to it, or riding a line)
    let reach = if press > 0. || (tunnel && shove != 0.) {
        REACH
    } else {
        0.02
    };
    d.carve = 0.;
    let n_steps = ((d.vel.len() * dt) / SUBSTEP).ceil().clamp(1., 8.) as usize;
    let h = dt / n_steps as f32;
    let (mut touching, mut floor, mut hit) = (false, None::<V3>, 0f32);
    // Where it last touched (in a tunnel its spin is carried round with it, below).
    let mut last_n = d.touched;
    for _ in 0..n_steps {
        d.vel.y -= GRAV * h;
        // The ground near it: pressed onto it, its spin driven, rolling slowed.
        let near = g.ter.nearest(d.pos, ROLL_R, reach);
        if let Some((_, n)) = near {
            let n = soft(n, last_n);
            // The buckets bite into floors, banks and walls; under an overhang the ball's weight
            // pulls it off the bite. On the gyro they bite into anything, and cling.
            d.vel = d.vel - n * (held(d, n) * h);
            // The motor spins it to roll the way it's driven, up to the stick's speed (or back,
            // held back); it never holds it down to it: downhill, launched or landing quick it
            // goes faster still.
            let md = drive_on(aim, n, cling);
            let u = d.rim(md, n);
            if driving && (target - u) * thr > 0. {
                // (agile, more on gentle ground: it still climbs at a climb's pace)
                let power = if agile {
                    power * (1. + (AGILE_POWER / MOTOR_POWER - 1.) * tread(n))
                } else {
                    power
                };
                let a = MOTOR_ACC.min(power / u.abs().max(1.));
                let du = clamp(target - u, -a * h, a * h);
                d.w += n.cross(md).norm() * (du / ROLL_R);
            }
            // The gyro held on the move: its spin builds the way it's rolling.
            if gyro && d.ball && !braced && d.grip_off <= 0. {
                let vt = d.vel - n * d.vel.dot(n);
                let sp = vt.len();
                if sp > BRACE {
                    let way = vt * (1. / sp);
                    if d.rim(way, n) < gyro_top {
                        d.w += n.cross(way).norm() * (gyro_acc * d.rev * h / ROLL_R);
                    }
                }
            }
            // Agile, a free ball steered: it carves round toward where it's pushed.
            if agile && driving && !gyro {
                carve_round(d, md, n, thr.abs(), h);
            }
            // Leaning in a tunnel: up that side of the wall to its line, and held there; round a
            // bend, its line is from where it would ride by itself (`BEND_LEAN`). Let go, its
            // swing across the tunnel dies away.
            let b = (-n.dot(left_t)).atan2(n.y); // how far up the left wall (- the right)
            let side = n.cross(drive_dir(way_t, n)).norm(); // up the left wall
            if shove != 0. || riding {
                // The speed up the wall that brings it to its line (easing in as it gets there),
                // and its weight and the bend's pull held up there.
                let room = g.dig_opts.tunnel_r - ROLL_R;
                let line = if cling {
                    LEAN_LINE + (LEAN_LINE_GYRO - LEAN_LINE) * clamp(d.rev, 0., 1.)
                } else {
                    LEAN_LINE
                };
                let pull = d.vel.dot(way_t).powi(2) * bend; // m/s², toward the bend's inside
                let rides = clamp((-pull / GRAV).atan(), -BEND_LEAN, BEND_LEAN);
                let top = line.max(BEND_LEAN);
                let to = clamp(rides + shove * line, -top, top);
                let want = clamp((to - b) * LEAN_K * room, -LEAN_D, LEAN_D);
                let a = (want - d.vel.dot(side)) * LEAN_RATE + GRAV * b.sin() + pull * b.cos();
                // (rolled: its spin with it, so its spin doesn't carry it on past its line)
                let dv = clamp(a, -LEAN_PUSH, LEAN_PUSH) * h;
                d.vel += side * dv;
                d.w += n.cross(side) * (dv / ROLL_R);
            } else if tunnel && !braced && d.vel.dot(side) * b > 0. {
                // (a swing dying away as it climbs: its speed up the wall, and its spin with it;
                // falling back it swings freely)
                let dv = -d.vel.dot(side) * (SWING_DAMP * h).min(1.);
                d.vel += side * dv;
                d.w += n.cross(side) * (dv / ROLL_R);
            }
            // (Let go, it slows quicker; but not while it skids away from a launch.)
            let vt = d.vel - n * d.vel.dot(n);
            let slip = (vt - d.w.cross(n) * ROLL_R).len();
            // (in its tunnels only at the bottom: up its wall its swing dies away instead, else
            // it would stop part way up and stay there)
            let settle = thr == 0. && shove == 0. && slip < 2. && (!tunnel || n.y > 0.985);
            // (in its tunnels, the quick way about, it coasts on: the tunnels' review)
            let k = (1. - drag * h * if settle && !tunnel { 2.5 } else { 1. }).max(0.);
            d.vel = d.vel - vt * (1. - k);
            d.w = d.w * k;
            let vt = d.vel - n * d.vel.dot(n);
            let sp = vt.len();
            // (let go in its tunnels, its rolling resistance: a steady `COAST`, so a slow roll
            // comes to rest and a quick one carries)
            let still = if settle && sp < SETTLE {
                SETTLE_ACC
            } else {
                0.
            } + if tunnel && thr == 0. && shove == 0. {
                COAST
            } else {
                0.
            };
            if still > 0. && sp > 1e-4 {
                let k = (sp - still * h).max(0.) / sp;
                d.vel = d.vel - vt * (1. - k);
                d.w = d.w * k;
            }
        }
        d.pos += d.vel * h;
        // Out of the ground, and what it hit it with lost (a hard hit bounces a free ball).
        let mut jn = 0.;
        let mut n_hit = None;
        for _ in 0..3 {
            let Some((gap, n)) = g.ter.nearest(d.pos, ROLL_R, 0.) else {
                break;
            };
            if gap >= 0. {
                break;
            }
            d.pos += n * (-gap).min(ROLL_R * 0.2);
            let into = -d.vel.dot(n);
            // Rolling hard into a steep bank with the buckets out: it goes in.
            if d.dig && d.dig_cool <= 0. && n.y < 0.6 && into > DIVE_HIT {
                dig_in(g, d, pitch);
                return true;
            }
            if into > 0. {
                let was = d.vel.len();
                d.vel += n * into;
                jn += into;
                // A glancing hit turns it rather than stopping it: it keeps its speed (85% to all
                // of it, the more glancing the more), a wall or a slope it comes down onto alike;
                // on the gyro, firmer hits glance too. Head-on, or dropped flat onto the ground,
                // what went in is lost. Resting on it (slower into it than `REST`: its weight,
                // its buckets' grip, a bend pressing it on, a facet of the ground's grid), it
                // loses nothing.
                let glance = if gyro || tunnel { GLANCE_SLICK } else { GLANCE };
                if into < REST {
                    // (resting on it: what went in is only taken out, not turned along it, which
                    // would roll it on for ever)
                } else if d.ball && was > 3. && into < was * glance {
                    let k = 1. - 0.15 * into / was;
                    d.vel = d.vel.norm() * (was * k);
                } else {
                    hit = hit.max(into);
                    if into > RATTLE && d.ball && !gyro && !d.roofed(g) && !driving {
                        d.vel += n * (into * BOUNCE);
                    }
                }
            }
            n_hit = Some(n);
        }
        let Some(n) = n_hit.or(near.filter(|c| c.0 <= 0.02).map(|c| c.1)) else {
            continue;
        };
        let n = soft(n, last_n);
        // Carving: leaning into the wall a bend presses it against (how hard: what the ground
        // pushes back with past its weight and its buckets), or away from it.
        if tunnel && shove != 0. {
            let up_side = -n.dot(left_t); // + up its left wall
            let high = clamp(up_side.abs() / 0.3, 0., 1.);
            let into = clamp(shove * up_side.signum(), 0., 1.) * high;
            let away = clamp(-shove * up_side.signum(), 0., 1.) * high;
            let bend = clamp((jn / h - GRAV * n.y.max(0.) - press) / 15., 0., 1.);
            d.carve = d.carve.max(into * bend);
            let sp = d.vel.len();
            if sp > 1. {
                let gain = (CARVE * into - LEAN_SCRUB * away) * bend * h;
                d.vel = d.vel * ((sp + gain).max(0.) / sp);
            }
        }
        // Standing (or about to), only ground it could stand on holds it up.
        if !d.ball && n.y < WALK_SLOPE {
            continue;
        }
        touching = true;
        floor = Some(n);
        if braced {
            // Braced: held where it is, its spin its own.
            let vt = d.vel - n * d.vel.dot(n);
            let sp = vt.len();
            let k = (sp - REV_BRAKE * h).max(0.) / sp.max(1e-6);
            d.vel = d.vel - vt * (1. - k);
            continue;
        }
        if !d.ball {
            // Told to stand up: no grip to roll with; it brakes until it's slow enough to.
            let vt = d.vel - n * d.vel.dot(n);
            let sp = vt.len();
            let k = (sp - UNCURL_BRAKE * h).max(0.) / sp.max(1e-6);
            d.vel = d.vel - vt * (1. - k);
            d.rolling(n);
            continue;
        }
        // On the gyro, a wheel: its spin held about the axle across its heading, so across its
        // way it grips rather than rolls. On steep banks and walls the hold lets go, as the old
        // tread did; in a tunnel it rolls the way it's going and slides freely across (the
        // half-pipe: up the walls, along a bend's outside wall met head on).
        let vt = d.vel - n * d.vel.dot(n);
        let wheel = gyro.then(|| {
            let way = if tunnel && vt.len() > 2. {
                vt.norm()
            } else {
                drive_dir(d.fwd(), n)
            };
            let hold = if tunnel {
                1.
            } else {
                clamp((n.y - TREAD_LO) / (TREAD_HI - TREAD_LO), 0., 1.)
            };
            let across = if tunnel { 0. } else { hold };
            (n.cross(way).norm(), way, hold, across)
        });
        // (the spin turned onto the axle, not trimmed to it: a wheel's spin turns with it)
        // (rolling it on along its way, or back: whichever it was spinning more)
        let axle = |d: &mut Digger| {
            if let Some((ax, way, hold, _)) = wheel {
                let roll = d.w - n * d.w.dot(n); // (its twist about the ground isn't rolling)
                let on = ax * (roll.len() * d.rim(way, n).signum());
                d.w = on * hold + d.w * (1. - hold);
            }
        };
        // In a tunnel (an assist: the half-pipe), as what it touches turns round the tube's
        // curve its spin turns with it, so it rolls on round the wall as it rolled on the floor
        // rather than scrubbing against it at every facet.
        // (it rolls the same way along what it touches now as it rolled along what it touched
        // before, as far as that way lies along this; its twist about the ground is kept)
        if let Some((ax, way, hold, _)) = wheel {
            // (a wheel keeps its rolling speed, whatever it touches now)
            let roll = d.w - last_n * d.w.dot(last_n);
            let sign = d.w.cross(last_n).dot(way).signum();
            d.w = ax * (roll.len() * sign) * hold + d.w * (1. - hold);
        } else if tunnel && (last_n - n).len() > 1e-4 {
            let u = d.w.cross(last_n) * ROLL_R;
            let ut = u - n * u.dot(n);
            d.w = n.cross(ut) * (1. / ROLL_R) + n * d.w.dot(last_n);
        }
        last_n = n;
        // The ground's grip where it touches: the slip of its underside over the ground (its
        // speed against its spin), taken out as far as friction allows. A ball's spin takes up
        // a share of the push (`HEFT`); a wheel's axle can't turn across, so across its way the
        // ground takes it all.
        let slip = vt - d.w.cross(n) * ROLL_R;
        let share = HEFT / (1. + HEFT);
        let f = match wheel {
            // (across: all of it gripped, none in a tunnel, a ball's share between)
            Some((ax, way, _, across)) => {
                way * (-slip.dot(way) * share)
                    - ax * (slip.dot(ax) * (across + (1. - across) * share))
            }
            None => slip * -share,
        };
        let mut f = f;
        let on = if cling { held(d, n) } else { press };
        let most = GRIP_MU * (jn + (on + GRAV * n.y.max(0.)) * h);
        let fl = f.len();
        if fl > most {
            f = f * (most / fl);
        }
        d.vel += f;
        d.w = d.w - n.cross(f) * (1. / (HEFT * ROLL_R));
        axle(d);
        if slip.len() > 6. {
            skid(g, d, slip.dot(d.fwd()), h);
        }
    }
    // Rolling or in the air: landing, the wall it's on, the bank of the ground under it.
    d.touched = last_n;
    d.floor = floor;
    d.air_t = if touching { 0. } else { d.air_t + dt };
    d.wall = floor.filter(|n| n.y < 0.45);
    d.climbing = driving && d.wall.is_some();
    if d.climbing && d.vel.y > 0.5 {
        climb_grain(g, d, dt);
    }
    if touching {
        if was_air {
            land(g, d, hit);
            let dumped = std::mem::take(&mut d.dumped);
            if d.phase == Phase::Under {
                return true; // in, digging
            }
            // (bouncing off, it keeps it for the landing that holds)
            if dumped > 0. && d.vel.y > 2. {
                d.dumped = dumped;
            } else if dumped > 0. {
                let along = d.vel.dot(d.fwd()).max(0.);
                d.launch = Some(along + dumped);
            }
        } else if hit > RATTLE {
            // Knocked rolling (a bank, a lip, a wall met head on): the landing's thump.
            let k = clamp(hit / 18., 0.2, 1.);
            d.squash.kick(6. * k);
            me(g, Feel::Land, k * 0.7);
            g.sfx(Sfx::Land(k), None);
        }
        d.phase = Phase::Rolling;
        if let Some(n) = floor {
            if d.roofed(g) {
                d.in_tube = 0.15;
            }
            let b = (-n.dot(left_t)).atan2(n.y);
            d.bank = wrap(d.bank + wrap(b - d.bank) * (12. * dt).min(1.));
        }
    } else {
        d.phase = Phase::Air;
        // In the air a free ball's spin is its own, but in a tunnel (an assist: the half-pipe)
        // it's eased to its flight, so it lands on the far wall rolling, not scrubbing. On the
        // gyro the wheel keeps turning with it (so it lands rolling, not skidding).
        if tunnel && !gyro {
            let n = d.touched;
            let vt = d.vel - n * d.vel.dot(n);
            let want = n.cross(vt) * (1. / ROLL_R);
            d.w += (want - d.w) * (3. * dt).min(1.);
        } else if gyro {
            // (its rolling speed eased to its speed along its heading, its axle where it was)
            let n = d.touched;
            let way = drive_dir(d.fwd(), n);
            let along = d.vel.dot(d.fwd());
            let roll = d.w - n * d.w.dot(n);
            let u = roll.len() * d.w.cross(n).dot(way).signum() * ROLL_R;
            d.spin_to(n, way, u + (along - u) * (3. * dt).min(1.));
        }
    }
    false
}

/// Its shell turned by its spin (`shell`, drawing). On the gyro its axle is held level, across
/// its way and leaning into a curve; standing (or standing up), it's turned upright, facing its
/// way.
fn shell(d: &mut Digger, dt: f32) {
    let r = d.w * dt;
    for a in d.shell.iter_mut() {
        *a = rotate(*a, r);
    }
    let up = v3(0., 1., 0.);
    let fwd = d.fwd();
    let level = up.cross(fwd).norm();
    // Turns the shell so its axis `k` comes toward `to`, a share `t` of the way.
    let turn = |sh: &mut [V3; 3], k: usize, to: V3, t: f32| {
        let c = sh[k].cross(to);
        let ang = c.len().atan2(sh[k].dot(to));
        if c.len() > 1e-6 {
            let r = c.norm() * (ang * t);
            for a in sh.iter_mut() {
                *a = rotate(*a, r);
            }
        }
    };
    if !d.ball || d.open > 0.05 {
        let t = (8. * dt).min(1.);
        turn(&mut d.shell, 0, level, t);
        turn(&mut d.shell, 1, up, t);
    } else if d.rev > 0.2 {
        let n = d.floor.unwrap_or(up);
        let way = drive_dir(fwd, n);
        let ax = rotate(n.cross(way).norm(), way * -d.lean);
        turn(&mut d.shell, 0, ax, (12. * d.rev * dt).min(1.));
    }
    // (kept square)
    let x = d.shell[0].norm();
    let y = (d.shell[1] - x * x.dot(d.shell[1])).norm();
    d.shell = [x, y, x.cross(y)];
}

/// Standing, walking: the stick sets its pace, ahead or back, and it gets there quickly and stops
/// where it's let go; it doesn't drift sideways or slide, and it holds on a slope. Ground too
/// steep to walk up is a wall: it doesn't climb it.
fn walk(g: &mut Game, d: &mut Digger, thr: f32, dt: f32) {
    let fwd = d.fwd();
    let want = if thr >= 0. {
        thr * WALK_MAX
    } else {
        thr * WALK_BACK
    };
    let along = d.vel.dot(fwd);
    let along = along + clamp(want - along, -WALK_ACC * dt, WALK_ACC * dt);
    d.vel = v3(fwd.x * along, 0., fwd.z * along);
    d.w = V3::ZERO;
    d.pos += d.vel * dt;
    // Down onto the ground under it (following it down a slope), and out of any it's in.
    let mut floor = None;
    for _ in 0..4 {
        let Some((gap, n)) = g.ter.nearest(d.pos, ROLL_R, 0.6) else {
            break;
        };
        let mut push = n * (-gap);
        if n.y < WALK_SLOPE && gap < 0. {
            push.y = push.y.min(0.); // a wall: pushed off it, not up it
        } else if n.y >= WALK_SLOPE {
            floor = Some(n);
        }
        if gap.abs() < 1e-3 {
            break;
        }
        d.pos += push;
    }
    match floor {
        Some(n) => {
            d.floor = Some(n);
            d.wall = None;
        }
        None => d.phase = Phase::Air,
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
        if (id == g.player && g.parked()) || !m.alive {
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
        // Fast enough: down it goes.
        let down = enemy && closing >= RAM_KNOCK && crate::down::can_fall(&g.mechs[id]);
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
        d.rolling(v3(0., 1., 0.));
        d.rev = 0.;
        d.phase = Phase::Air;
        d.grip_off = GRIP_OFF;
        d.daze = RAM_DAZE;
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
/// Up against a chunk of ore (`ore.rs`): it doesn't give. Hit, it clangs and jolts; pushed on into,
/// the ball slides round its side, scraping, and boring it digs out the ground there as it goes.
/// `push` is how fast it's being driven on, boring.
fn against_ore(g: &mut Game, d: &mut Digger, push: f32, dt: f32) {
    d.clonk_t = (d.clonk_t - dt).max(0.);
    d.grind_t = (d.grind_t - dt).max(0.);
    let under = d.phase == Phase::Under;
    for k in 0..g.chunks.len() {
        let c = &g.chunks[k];
        let reach = c.r() + ROLL_R;
        let mut to = d.pos - c.pos;
        let dist = to.len();
        if dist >= reach {
            continue;
        }
        // Out the way it's in by; not down into the ground, off one that's over it.
        if !under && to.y < 0. {
            to.y = 0.;
        }
        let n = if to.len() > 0.05 {
            to.norm()
        } else {
            d.fwd() * -1.
        };
        let at = c.pos + n * c.r();
        let bright = crate::ore::col(g).map(|v| (v * 1.5 + 0.2).min(1.));
        stopped(g, d, n, reach - dist, at, bright, push, dt);
    }
}
/// Up against what stands in a city and doesn't give: its furnace and its temple, boring too, all
/// the way down (the ground right under them stays), and its wall, which it can bore under.
/// `push` as for `against_ore`.
fn against_town(g: &mut Game, d: &mut Digger, push: f32, dt: f32) {
    let under = d.phase == Phase::Under;
    let body = if under {
        g.dig_opts.tunnel_r + 0.5
    } else {
        ROLL_R
    };
    let iron = [0.85, 0.75, 0.55];
    for c in 0..g.cities.len() {
        let o = g.cities[c].pos;
        if hypot2(d.pos.x - o.x, d.pos.z - o.z) > crate::sprawl::WALL_R + 20. {
            continue;
        }
        for (p, r) in crate::city::posts(g, c) {
            let to = v3(d.pos.x - p.x, 0., d.pos.z - p.z);
            let (dist, reach) = (to.len(), r + body);
            if dist >= reach {
                continue;
            }
            let n = if dist > 0.05 {
                to.norm()
            } else {
                d.fwd() * -1.
            };
            stopped(g, d, n, reach - dist, d.pos - n * body, iron, push, dt);
        }
        let below = under && depth_at(g, d.pos) > body;
        if g.cities[c].wall && !below && d.pos.y - ROLL_R < o.y + crate::sprawl::WALL_H {
            let (x, z) =
                crate::sprawl::wall_push(o, &g.cities[c].wall_hp, d.pos.x, d.pos.z, ROLL_R);
            let off = v3(x - d.pos.x, 0., z - d.pos.z);
            let over = off.len();
            if over > 1e-4 {
                let n = off.norm();
                stopped(g, d, n, over, d.pos - n * ROLL_R, iron, push, dt);
            }
        }
    }
}
/// Stopped by something hard: `over` into it, `n` the way out, touching it at `at`; `bright` the
/// colour of the sparks off it. A clang and a jolt for a hit; a scrape and a slide pushed on.
#[allow(clippy::too_many_arguments)]
fn stopped(
    g: &mut Game,
    d: &mut Digger,
    n: V3,
    over: f32,
    at: V3,
    bright: [f32; 3],
    push: f32,
    dt: f32,
) {
    let under = d.phase == Phase::Under;
    let sp = d.vel.len();
    let closing = -d.vel.dot(n);
    d.pos += n * over.min(ORE_OUT * dt);
    if closing <= 0. {
        return;
    }
    d.vel += n * closing;
    if under {
        // Pushed on, round it: the way it's already to one side of it, dead on it to its right.
        let went = d.fwd();
        let along = went - n * went.dot(n);
        let side = if along.len() > 0.15 {
            along.norm()
        } else {
            v3(-went.z, 0., went.x)
        };
        d.pos += side * (clamp(push, 0., ORE_SLIDE) * dt);
    }
    let sparks = |g: &mut Game, n_of: usize, fast: f32| {
        for _ in 0..n_of {
            let mut q = || g.rng.range(-1., 1.);
            let v = (n + v3(q(), q() + 0.4, q()) * 0.9) * fast;
            particle(g, at, v, 0.5, 0.22, bright, PKind::Spark, 16.);
        }
    };
    if closing > ORE_CLONK && d.clonk_t <= 0. {
        let k = clamp(closing / 16., 0.35, 1.);
        d.clonk_t = 0.5;
        d.squash.kick(3. + 6. * k);
        if !under {
            d.vel += n * (closing * 0.3); // a bounce off it
        }
        sparks(g, 8, 6. + 6. * k);
        g.sfx(Sfx::Clonk(k), Some(at));
        me(g, Feel::Clonk, k);
    } else if sp > 1. && d.grind_t <= 0. {
        let k = clamp(sp / 8., 0.3, 1.);
        d.grind_t = CLIMB_GRAIN;
        sparks(g, 2, 5.);
        g.sfx(Sfx::Climb(k), Some(at));
        me(g, Feel::Climb, k);
    }
}
/// You go up out of it (a city game): it lets go of everything and stops where it is, boring in
/// its tunnel, else it stands up as soon as it's still enough to.
pub fn leave(g: &mut Game) {
    let Some(mut d) = g.digger.take() else {
        return;
    };
    (d.rev, d.aim, d.last) = (0., 0., None);
    d.launch = None;
    if d.phase == Phase::Under {
        d.vel = V3::ZERO;
        d.diving = 0.;
    } else {
        d.dig = false;
        if d.ball {
            uncurl(g, &mut d);
        }
    }
    g.digger = Some(d);
}
/// The digger with nobody in it: boring, it stays where it stopped; else it comes to rest and
/// stands there, and falls if the ground goes from under it. It does nothing by itself.
pub fn wait(g: &mut Game, dt: f32) {
    let Some(d) = &g.digger else {
        return;
    };
    let still = d.phase == Phase::Rolling && d.open >= 1. && d.vel.len() < 0.05;
    if d.phase == Phase::Under || (still && near_ground(g, d)) {
        return;
    }
    let n = g.events.len();
    step(g, &Input::default(), dt);
    // What it does is heard from where it is, not in your ears.
    let from = g.digger.as_ref().map(|d| d.pos);
    for e in &mut g.events[n..] {
        if let Event::Sfx { at: at @ None, .. } = e {
            *at = from;
        }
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
fn drop(g: &Game) -> f32 {
    g.dig_opts.tunnel_r - ROLL_R
}
/// A tunnel's mouth, open to the sky, funnels it in: within this far of the mouth and heading
/// in, its way turns toward the tunnel's (a share a second) and it's drawn toward the tube's line
/// (m/s² a metre off it, at most 2 m's worth).
const FUNNEL: f32 = 7.;
const FUNNEL_K: f32 = 10.;
const FUNNEL_TURN: f32 = 5.;

/// Riding your line (the owner, 2026-12-02, asked how branches should be handled; "Yes, build
/// ride your line"): at a fork, where it rides in the tunnel picks the way on. Up a wall past
/// `LINE` radians (its bank), the branch on that side; nearer the middle, the straightest way
/// on; in the air going up (a hop), the one that rises most. Physics does most of it (riding up
/// the left wall, its speed carries it into the left branch); at the fork a gentle pull toward the
/// way it's taking helps, `FORK_PULL` radians a second at most, never a snap. Forks are looked
/// for `FORK_LOOK` s ahead along its tunnel (at least `FORK_MIN` m), and a new one is told with a
/// chime and a tick in the hands, an arrow on the HUD and the camera leaning toward it.
const LINE: f32 = 0.3;
const FORK_PULL: f32 = 1.5;
/// Hopped up at a fork with a branch rising out of the tunnel's roof (its floor's only there to
/// land on once it's out of the tunnel's own space, up near the roof): in the air, rising, its
/// way is turned up toward it harder, `FORK_LIFT` radians a second, for `FORK_UP` m either side
/// of the fork. Fast, that carries it up and in; slow, it can't make it.
const FORK_LIFT: f32 = 3.;
const FORK_UP: f32 = 10.;
const FORK_LIFT_V: f32 = 22.;
const FORK_LOOK: f32 = 1.6;
const FORK_MIN: f32 = 12.;

/// How far on a way is judged by (where it leads), and how far apart two must lead to be two.
const FORK_ON: f32 = 20.;

/// The first fork along the tunnel it's in within `look` m, the way it's going: how far on,
/// where, and the ways on from it (each toward where it leads `FORK_ON` m on, so a branch that
/// peels away gently counts as soon as it leads somewhere else: more than the tunnel's radius
/// from the others).
fn fork_ahead(g: &Game, d: &Digger, look: f32) -> Option<(f32, V3, Vec<V3>)> {
    let sp = d.vel.len();
    if sp < 3. {
        return None;
    }
    let go = d.vel * (1. / sp);
    let tr = g.dig_opts.tunnel_r;
    let centre = d.pos + v3(0., drop(g), 0.);
    let (mut a, _) = g
        .tubes
        .near(centre, tr + 1.)
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let sign = if g.tubes.along(a).dot(go) >= 0. {
        1.
    } else {
        -1.
    };
    let mut dist = 0.;
    loop {
        let p = g.tubes.point(a);
        // The ways on from here: its own tunnel going on, and any other that goes on from here
        // (a branch starting, or one it crosses), each at least 6 m on; where each leads.
        let mut ends: Vec<V3> = vec![];
        let add = |o: At, s: f32, ends: &mut Vec<V3>| {
            let (to, off) = g.tubes.advance(o, s * FORK_ON);
            let end = g.tubes.point(to);
            let new = ends.iter().all(|e| (*e - end).len() > tr);
            if (end - p).len() > 6. && new && !(off && (end - p).len() < 6.) {
                ends.push(end);
            }
        };
        add(a, sign, &mut ends);
        let on = g.tubes.along(a) * sign;
        let mut seen = vec![a.tube];
        for (o, _) in g.tubes.near(p, tr) {
            if seen.contains(&o.tube) {
                continue;
            }
            seen.push(o.tube);
            for s in [1f32, -1.] {
                if g.tubes.along(o).dot(on) * s > 0.2 {
                    add(o, s, &mut ends);
                }
            }
        }
        if ends.len() >= 2 {
            let ways = ends.iter().map(|e| (*e - p).norm()).collect();
            return Some((dist, p, ways));
        }
        if dist >= look {
            return None;
        }
        let (next, _) = g.tubes.advance(a, sign * 2.);
        if next == a {
            return None; // its tunnel's end
        }
        a = next;
        dist += 2.;
    }
}

/// The way the tunnel it's in goes there (its recorded line, either way along it), if it's in
/// one the digger bored: walled close on both sides, not out in a dug-out hall where an old
/// tunnel's line runs (nothing pulls it along that).
fn tube_way(g: &Game, d: &Digger) -> Option<V3> {
    line_at(g, d).map(|at| g.tubes.along(at))
}
/// Where on its tunnel's recorded line it is, if it's in one: walled both sides (not an open
/// trench or a cavern), and not a shaft going straight up or down.
fn line_at(g: &Game, d: &Digger) -> Option<At> {
    let tr = g.dig_opts.tunnel_r;
    let centre = d.pos + v3(0., drop(g), 0.);
    // (the nearest place on each tube)
    let mut near: Vec<(At, f32)> = vec![];
    for (a, dist) in g.tubes.near(centre, tr + 1.) {
        match near.iter_mut().find(|(b, _)| b.tube == a.tube) {
            Some(b) if dist < b.1 => *b = (a, dist),
            Some(_) => {}
            None => near.push((a, dist)),
        }
    }
    let (_, best) = near.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
    // (where two meet, a fork or a crossing, the one going the way the camera's been looking
    // along, of those about as near: it doesn't swap to the other for a moment and swing round)
    let along = |a: &At| d.cam_line.map_or(0., |c| g.tubes.along(*a).dot(c).abs());
    let (at, _) = near
        .iter()
        .filter(|(_, dist)| *dist < best + LINE_NEAR)
        .max_by(|a, b| {
            along(&a.0)
                .total_cmp(&along(&b.0))
                .then(b.1.total_cmp(&a.1))
        })
        .copied()?;
    let t = g.tubes.along(at);
    let across = v3(0., 1., 0.).cross(t);
    if across.len() < 0.3 {
        return None; // going straight up or down
    }
    let (p, across) = (g.tubes.point(at), across.norm());
    let walled = [1f32, -1.]
        .iter()
        .all(|s| g.ter.solid(p + across * (s * (tr + 0.8))));
    walled.then_some(at)
}
/// In its tunnel: the way along it it's going (flat: by its speed along it, or slow, the way it
/// faces), and how sharply the tunnel bends there (radians a metre, + toward that way's left:
/// the turn between its line `BEND_LOOK` m back and on). None out of one (`line_at`).
fn tube_frame(g: &Game, d: &Digger) -> Option<(V3, f32)> {
    let at = line_at(g, d)?;
    let t = g.tubes.along(at);
    let t = v3(t.x, 0., t.z).norm();
    let s = if d.vel.dot(t).abs() > 1. {
        d.vel.dot(t).signum()
    } else if d.fwd().dot(t) >= 0. {
        1.
    } else {
        -1.
    };
    let p = |k: f32| {
        let q = g.tubes.point(g.tubes.advance(at, k * s).0);
        v3(q.x, 0., q.z)
    };
    let (a, b, c) = (p(-BEND_LOOK), p(0.), p(BEND_LOOK));
    let (u, v) = (b - a, c - b);
    let span = (u.len() + v.len()) * 0.5;
    if u.len() < 1. || v.len() < 1. {
        return Some((t * s, 0.)); // (at its end)
    }
    let (u, v) = (u.norm(), v.norm());
    Some((t * s, u.cross(v).y.atan2(u.dot(v)) / span))
}
/// In its tunnel, steered freely: the camera along the tunnel's line (bug 13; `CAM_LINE`).
fn line_camera(g: &Game, d: &mut Digger, i: &Input, at: At, dt: f32) {
    let t = g.tubes.along(at);
    let t = v3(t.x, 0., t.z).norm();
    // Which way along it: as it looked last frame (round a bend, the way that's nearest it);
    // coming into it, the way it's rolling, or slow, the way the camera faces.
    let look = v3(d.cam_yaw.sin(), 0., d.cam_yaw.cos());
    let mut s = match d.cam_line {
        Some(c) => c.dot(t).signum(),
        None if d.vel.dot(t).abs() > 1. => d.vel.dot(t).signum(),
        None => look.dot(t).signum(),
    };
    // Rolling back along it a moment, the stick not pulling it back: it comes round behind.
    let pulling = clamp(i.thr, -1., 1.) < -0.3;
    if d.vel.dot(t * s) < -CAM_BACK_V && !pulling {
        d.cam_back += dt;
    } else {
        d.cam_back = 0.;
    }
    if d.cam_back > CAM_BACK_T {
        (s, d.cam_back) = (-s, 0.);
    }
    d.cam_line = Some(t * s);
    // A little way on along the line, so it's already turning into a bend as it gets there.
    let ahead = clamp(d.speed() * CAM_AHEAD, 3., 12.);
    let (to, _) = g.tubes.advance(at, ahead * s);
    let dir = g.tubes.point(to) - g.tubes.point(at);
    let dir = v3(dir.x, 0., dir.z);
    let dir = if dir.len() > 0.5 { dir } else { t * s };
    let want = dir.x.atan2(dir.z);
    d.cam_yaw = wrap(d.cam_yaw + wrap(want - d.cam_yaw) * (CAM_LINE * dt).min(1.));
}

/// Which way on it takes, riding as it is (`LINE`).
fn pick(d: &Digger, ways: &[V3]) -> V3 {
    let go = d.vel.norm();
    let left = v3(0., 1., 0.).cross(go).norm();
    let best = |f: &dyn Fn(V3) -> f32| {
        *ways
            .iter()
            .max_by(|a, b| f(**a).total_cmp(&f(**b)))
            .unwrap()
    };
    if d.phase == Phase::Air && d.vel.y > 1. {
        let up = best(&|w| w.y);
        let low = ways.iter().map(|w| w.y).fold(f32::MAX, f32::min);
        if up.y > low + 0.15 {
            return up;
        }
    }
    if d.bank.abs() > LINE {
        let side = d.bank.signum();
        return best(&|w| w.dot(left) * side);
    }
    best(&|w| w.dot(go))
}

/// In a tunnel: the fork ahead, told as it comes into sight, and at it a gentle pull toward the
/// way its line takes it.
fn ride_fork(g: &mut Game, d: &mut Digger, dt: f32) {
    let sp = d.vel.len();
    let Some((dist, at, ways)) = fork_ahead(g, d, (sp * FORK_LOOK).max(FORK_MIN)) else {
        d.fork = None;
        return;
    };
    let way = pick(d, &ways);
    if d.fork.is_none_or(|f| (f.at - at).len() > 6.) {
        // A new fork ahead: a chime, and a tick in the hands.
        g.sfx(Sfx::Fork, None);
        me(g, Feel::Fork, 0.6);
    }
    d.fork = Some(Fork { dist, at, way });
    let go = d.vel * (1. / sp);
    let lifting = d.phase == Phase::Air && d.vel.y > 1. && way.y > go.y + 0.15;
    let (zone, rate) = if lifting {
        // (turned up as far over the zone however fast it goes: quicker, it's there sooner)
        (FORK_UP, FORK_LIFT * (sp / FORK_LIFT_V).max(1.))
    } else {
        (g.dig_opts.tunnel_r + 2., FORK_PULL)
    };
    if dist < zone && sp > 3. {
        let k = (rate * dt).min(1.);
        d.vel = (go + (way - go) * k).norm() * sp;
    }
}

/// A tunnel's mouth, open to the sky: rolling at it, heading in, it's drawn toward the tube's
/// line, so going in isn't a matter of lining up just so. Only at a mouth you can see: nowhere
/// else does a tube pull it.
fn funnel(g: &Game, d: &mut Digger, dt: f32) {
    let sp = d.vel.len();
    if sp < 3. {
        return;
    }
    let centre = d.pos + v3(0., drop(g), 0.);
    for (at, dist) in g.tubes.near(centre, g.dig_opts.tunnel_r + 1.) {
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
        d.heading = d.vel.x.atan2(d.vel.z); // its wheel turns with it
        d.drawn = 0.2;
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
    if g.dig_opts.free && tunnel && d.ball && d.phase != Phase::Under {
        if let Some(at) = line_at(g, d) {
            d.cam_gap = 0.;
            line_camera(g, d, i, at, dt);
            return;
        }
        if let Some(c) = d.cam_line.filter(|_| d.cam_gap < CAM_GAP) {
            d.cam_gap += dt;
            d.cam_yaw =
                wrap(d.cam_yaw + wrap(c.x.atan2(c.z) - d.cam_yaw) * (CAM_LINE * dt).min(1.));
            return;
        }
    }
    (d.cam_line, d.cam_back, d.cam_gap) = (None, 0., 0.);
    if tunnel && (d.phase == Phase::Under || !d.cam_steer) {
        // In a tunnel, close behind it: it faces along its tunnel or its bore, whatever the
        // camera does.
        d.cam_yaw = wrap(d.cam_yaw + wrap(d.heading - d.cam_yaw) * (8. * dt).min(1.));
        return;
    }
    // Out in the open, or steered as the camera faces (bug 10: in a tunnel too, else the
    // camera chases a heading that chases the camera, round and round), nearly still it stays
    // put (so turning round to go back toward it doesn't swing it away).
    if sp < 2. {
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
/// On the gyro, the stick pushed at a wall just in front of it (within 3 m: a bank too steep to
/// roll up, the wall it's on, a tunnel's end or a shaft): it rolls to it and climbs it rather
/// than bracing.
fn climbs(g: &Game, d: &Digger, i: &Input) -> bool {
    if !g.dig_opts.climb || !d.ball || d.rev <= 0. {
        return false;
    }
    let Some((want, m)) = stick(d, i) else {
        return false;
    };
    let fwd = d.fwd();
    // (in a tunnel, not its sides: facing across it, it's turning on the spot, and leaning is how
    // it goes up them; its end, a bend or a shaft, yes)
    if let Some(t) = tube_way(g, d) {
        let flat = v3(t.x, 0., t.z);
        if flat.len() > 1e-3 && flat.norm().dot(fwd).abs() < 0.7 {
            return false;
        }
    }
    m > 0.3
        && wrap(want - d.heading).cos() > 0.5
        && (d.wall.is_some_and(|n| n.dot(fwd) < -0.3)
            || [0.8, 1.6, 2.4, 3.2].iter().any(|&k| {
                g.ter.solid(d.pos + fwd * (ROLL_R + k))
                    || g.ter
                        .solid(d.pos + fwd * (ROLL_R + k) - v3(0., ROLL_R * 0.45, 0.))
            }))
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
/// `SENSE_T` s it feels round itself for a chunk still in the ground within `SENSE` m, and pings: a
/// chime and a light buzz, quicker and louder the nearer (the HUD shows which way and how far).
fn sense(g: &mut Game, d: &mut Digger, dt: f32) {
    d.sense_t -= dt;
    if d.sense_t <= 0. {
        d.sense_t = SENSE_T;
        d.ore_near = crate::ore::hidden_near(g, d.pos, SENSE);
    }
    if !g.digging() {
        return; // it pings for you, not for itself
    }
    let Some(at) = d.ore_near.filter(|p| (*p - d.pos).len() < SENSE) else {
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
    let k = clamp(d.vel.len() / 6., 0.3, 1.);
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
    // (spinning up braced, the gyro's grind is what's felt)
    if d.phase == Phase::Under || (d.rev > 0. && d.speed() < BRACE) || d.open > 0.5 {
        return;
    }
    let sp = d.vel.len();
    let tube = d.in_tube > 0.;
    let k = clamp(sp / if tube { TUNNEL_MAX } else { ROLL_MAX }, 0., 1.);
    // Past its top on the gyro: harder, up to `RUSH_OVER` times.
    let over = overspeed(g, d);
    if k < 0.15 || (d.phase == Phase::Air && !tube) {
        return;
    }
    if !tube && k > 0.35 {
        dust_stream(g, d, k, dt);
    }
    d.rush -= dt;
    if d.rush > 0. {
        return;
    }
    // (felt in the hands; heard as one smooth rumble, `roll_sound`, not a tick a grain)
    d.rush = lerp(0.16, 0.06, k) * (1. - 0.35 * over);
    me(
        g,
        Feel::Roll,
        k * (0.6 + 0.6 * d.carve) * (1. + (RUSH_OVER - 1.) * over),
    );
}
/// Rolling on the ground, a stream of dust off either side where it touches (the owner,
/// 2026-12-03: "More dust when its rolling so its a stream of dust instead of puffs"): small
/// puffs, one each side every `DUST_EVERY` metres it rolls, spread along the way it went so they
/// overlap at any speed, each kicked out a little and left where it was kicked up
/// (bug 12: one big puff thrown up straight behind it, between it and the camera, went along
/// with them and filled the view).
fn dust_stream(g: &mut Game, d: &mut Digger, k: f32, dt: f32) {
    let col = crate::effects::dust_col(g, 0.8);
    let ahead = v3(d.vel.x, 0., d.vel.z).norm();
    let side = v3(ahead.z, 0., -ahead.x);
    d.dust += d.speed() * dt / DUST_EVERY;
    while d.dust >= 1. {
        d.dust -= 1.;
        for flank in [1., -1.] {
            let r = &mut g.rng;
            // Somewhere along this frame's way, so a fast ball leaves no gaps.
            let at = d.pos - d.vel * (dt * r.range(0., 1.)) - v3(0., ROLL_R * 0.9, 0.)
                + side * (flank * ROLL_R * r.range(0.55, 0.7));
            let v = side * (flank * r.range(1., 2.5) * (0.6 + k))
                + ahead * (d.speed() * r.range(0., 0.1))
                + v3(0., r.range(0.5, 1.3), 0.);
            let (life, s) = (r.range(0.45, 0.8), r.range(0.35, 0.6) + 0.2 * k);
            particle(g, at, v, life, s, col, PKind::Dust, -0.2);
        }
    }
}
/// Curling up into a ball: a clunk as the shields close.
fn curl(g: &mut Game, d: &mut Digger) {
    d.ball = true;
    d.rolling(v3(0., 1., 0.));
    d.last = Some(Did::Curl);
    d.squash.kick(3.);
    me(g, Feel::Curl, 0.7);
    g.sfx(Sfx::Curl(true), None);
}
/// Curling up from standing: a leap off its feet, the way the stick points or the way it faces,
/// spinning as it'll roll when it lands. A stamp, dust off its feet, the curl's thump.
fn leap(g: &mut Game, d: &mut Digger, i: &Input) {
    let way = stick(d, i).map_or(d.heading, |(w, _)| w);
    d.heading = way;
    let fwd = d.fwd();
    let h = v3(d.vel.x, 0., d.vel.z);
    let sp = LEAP_V + h.dot(fwd).max(0.);
    d.vel = fwd * sp + v3(0., LEAP_UP, 0.);
    d.spin_to(v3(0., 1., 0.), fwd, sp);
    d.phase = Phase::Air;
    d.wall = None;
    d.grip_off = GRIP_OFF;
    d.last = Some(Did::Leap);
    d.squash.kick(5.);
    me(g, Feel::Curl, 1.);
    g.sfx(Sfx::Land(0.6), None);
    dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 8);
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
fn rev(g: &mut Game, d: &mut Digger, climb: bool, dt: f32) {
    if d.rev <= 0. {
        d.grain = 0.;
    }
    d.rev = (d.rev + dt / REV_T).min(1.);
    let braced = !climb && (d.phase == Phase::Rolling || near_ground(g, d)) && d.speed() < BRACE;
    if braced {
        let fwd = d.fwd();
        d.spin_to(
            v3(0., 1., 0.),
            fwd,
            lerp(BOOST_MIN, BOOST, d.rev) * (1. + HEFT) / HEFT,
        );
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
/// into its wheel: it goes when it lands.
fn boost(g: &mut Game, d: &mut Digger) {
    let k = d.rev;
    d.rev = 0.;
    if d.phase == Phase::Air && d.in_tube <= 0. {
        // (held in its wheel till it lands, then a launch `DUMP` m/s faster than it lands)
        d.dumped = DUMP * k;
        d.last = Some(Did::Boost);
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
    let tr = g.dig_opts.tunnel_r;
    let at = d.pos - v3(0., tr * 0.5, 0.) + d.fwd() * tr;
    crater_by(g, at, tr + 0.5, true);
    dig_in(g, d, DIVE_PITCH);
    d.diving = DIVE_T;
    d.vel = d.vel.norm() * d.vel.len().max(8.);
    d.squash.kick(2.);
}
/// It starts boring, at `pitch`: its tube starts here, and it carries its speed in.
fn dig_in(g: &mut Game, d: &mut Digger, pitch: f32) {
    let tr = g.dig_opts.tunnel_r;
    g.tubes.close(d.pos);
    g.tubes.bore(d.pos + v3(0., drop(g), 0.));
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
    let bite = g.ter.material(d.pos + dir * (tr + 0.6)).bite();
    g.sfx(Sfx::Bore(bite), None);
    me(g, Feel::Layer, 0.8);
}
/// Out of the ground on A, from any depth: straight up through the roof with a spray of what was
/// over it.
fn burst(g: &mut Game, d: &mut Digger) {
    let tr = g.dig_opts.tunnel_r;
    let top = g.ter.height(d.pos.x, d.pos.z);
    // Its tube ends up the chimney, at the mouth on top.
    g.tubes.bore(d.pos);
    g.tubes.close(v3(d.pos.x, top + tr, d.pos.z));
    let up = v3(d.pos.x, top + 1., d.pos.z);
    g.ter.dig(d.pos, up, tr);
    crater_by(g, v3(d.pos.x, top, d.pos.z), tr + 1., true);
    d.phase = Phase::Air;
    d.popped = true;
    d.vel.y = BURST_UP + d.speed() * 0.2;
    d.pos.y = d.pos.y.max(top - tr * 0.5);
    d.last = Some(Did::Burst);
    me(g, Feel::Burst, 1.);
    g.sfx(Sfx::Burst, None);
}

/// Underground: it bores the way it faces, tilted up or down by the right stick (level when it's
/// centred, so it holds its depth), while the left stick steers and pushes. A bursts it straight
/// up and out. Digging up through the surface, it comes out; into open space with nothing to dig,
/// it falls.
fn under(g: &mut Game, d: &mut Digger, i: &Input, dt: f32, pa: bool) {
    let tr = g.dig_opts.tunnel_r;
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
    // Gently (DEVELOPER's), no tighter than a ball can ride at the speed it's boring.
    // Slow, it turns quicker, on the spot from a stop (bug 11).
    let (turn_rate, pitch_rate) = if g.dig_opts.gentle {
        let sp = d.vel.len().max(1.);
        let spot = BORE_TURN * clamp(1. - sp / SPOT_V, 0., 1.);
        (
            (sp / BEND_R).clamp(BEND_MIN, BORE_TURN).max(spot),
            (sp / CREST_R).clamp(CREST_MIN, PITCH_RATE),
        )
    } else {
        (BORE_TURN, PITCH_RATE)
    };
    d.heading += clamp(i.turn, -1., 1.) * turn_rate * dt;
    // The angle follows the stick, a little behind, so the tunnel bends; a dive goes in steeply.
    let mut want = want_pitch(d, i);
    if d.diving > 0. {
        want = want.min(DIVE_PITCH);
    }
    d.pitch += clamp(want - d.pitch, -pitch_rate * dt, pitch_rate * dt);
    let fwd = d.fwd();
    let dir = fwd * d.pitch.cos() + v3(0., d.pitch.sin(), 0.);
    // What's ahead sets the pace.
    let ahead = g.ter.material(d.pos + dir * (tr + 0.6));
    if ahead != Mat::Air {
        d.mat = ahead;
    }
    // Its side turns it and its ahead drives it on; pushed sideways it creeps on as it turns,
    // slow enough to turn quickly: pushed toward a branch from a stop, it comes round and bores
    // off (bug 11). Held back, it backs.
    let (f, l) = (clamp(i.thr, -1., 1.), clamp(i.turn, -1., 1.));
    let thr = if f < 0. && -f >= l.abs() {
        f
    } else {
        (f.max(0.) + l.abs() * SIDE_PUSH).min(1.)
    };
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
    let fwd = d.fwd();
    d.spin_to(v3(0., 1., 0.), fwd, sp);
    let from = d.pos;
    d.pos += d.vel * dt;
    against_ore(g, d, want, dt);
    against_town(g, d, want, dt);
    // Boring: the tunnel behind it, and ground that gives way over anyone standing on it.
    let (n, _) = g.ter.dig(from, d.pos, tr);
    if n > 0 {
        crate::dig::shifted(g, d.pos, tr + 2., true);
    }
    if n > 0 {
        replant(g, d.pos, tr + 3., true);
        // Each bucket that comes round to the face bites (eight a turn of the wheel): what it
        // cut thrown back over the ball.
        let step = TAU / 8.;
        let bites = (((d.wheel + d.wheel_v * dt) / step).floor() - (d.wheel / step).floor()) as i32;
        for _ in 0..bites.clamp(0, 3) {
            spoil(g, d, dir);
        }
        // Each bite a chunk, heard and felt: a low thud of what it cut, a thunk in the seat and
        // the hands, in the buckets' rhythm (faster the faster it bores), over the boring's
        // rumble (`bore_sound`). (The owner, 2026-12-05: "The digging doesn't feel thunky
        // enough. The sound sounds like clicking instead of rumbly digging".)
        if bites > 0 {
            let bite = d.mat.bite();
            g.sfx(Sfx::Bore(bite), None);
            me(g, Feel::Bore, BITE_THUNK * bite_hard(bite));
        }
    }
    // Ground it's digging into: ahead the way it's going, or straight ahead (up the side of a
    // pit, it bores up the wall in front of it).
    let solid_ahead =
        g.ter.solid(d.pos + dir * (tr + 0.6)) || g.ter.solid(d.pos + fwd * (tr + 0.6));
    // Out the top: open sky over it and nothing left in front to dig.
    let sky = g.ter.height(d.pos.x, d.pos.z) < d.pos.y + 0.5;
    if sky && !solid_ahead && d.pitch > 0.15 && d.under_t > 0.3 {
        // Dug up through the surface: out it comes, with what it was carrying.
        d.phase = Phase::Air;
        d.vel += v3(0., 3., 0.);
        d.dig_cool = 0.5;
        d.last = Some(Did::Out);
        d.squash.kick(3.);
        crater_by(g, d.pos - v3(0., tr * 0.5, 0.), tr, true);
        me(g, Feel::Pop, 0.5);
        g.sfx(Sfx::Land(0.5), None);
    } else if !solid_ahead && !g.ter.solid(d.pos - v3(0., tr + 1., 0.)) && d.diving <= 0. {
        // Out into open space, nothing ahead to dig and nothing under it (a pit, a cliff): it
        // falls.
        d.phase = Phase::Air;
        d.dig_cool = 0.3;
    }
}

/// A bucket's bite at the face, boring along `dir` (the owner, 2026-12-03: "the digging looks
/// like its just pushing the walls out of the way instead of carving into the soil"): clods of
/// what it cut flung up off the face and back over the ball, faster than it goes, to fall on the
/// tunnel's floor behind it (a spray of loose ground, clods of earth, a chip of rock); off rock,
/// sparks from the teeth; dust streaming back past its sides; the ball shudders, harder the
/// harder the ground.
fn spoil(g: &mut Game, d: &mut Digger, dir: V3) {
    let mat = d.mat;
    let bite = mat.bite();
    let (col, _, size) = crate::dig::clod(g, mat);
    let side = {
        let s = v3(0., 1., 0.).cross(dir);
        if s.len() > 1e-3 {
            s.norm()
        } else {
            v3(1., 0., 0.)
        }
    };
    let up = dir.cross(side).norm() * -1.;
    let up = if up.y < 0. { up * -1. } else { up };
    // (twice what it was: "More dust and dirt/rubble should be flinging back from the scoops")
    let (n, hard) = match bite {
        Bite::Loose => (6, 0.3),
        Bite::Earth => (4, 0.55),
        Bite::Scrap => (4, 0.7),
        Bite::Rock | Bite::Bedrock => (3, 0.9),
    };
    let r = ROLL_R;
    for _ in 0..n {
        let rr = &mut g.rng;
        // Off the top of the face, where the buckets lift out of it.
        let a = rr.range(-1.3, 1.3);
        let at = d.pos + dir * (r * 0.9) + side * (a.sin() * r * 0.85) + up * (a.cos() * r * 0.6);
        let v = d.vel - dir * rr.range(14., 24.)
            + up * rr.range(3., 9.)
            + side * (a.sin() * rr.range(1., 4.));
        let (life, s) = (
            rr.range(0.8, 1.4),
            rr.range(size[0], size[1]) * rr.range(0.35, 0.7),
        );
        particle(g, at, v, life, s, col, PKind::Debris, 22.);
    }
    if matches!(bite, Bite::Rock | Bite::Bedrock) {
        for _ in 0..2 {
            let rr = &mut g.rng;
            let a = rr.range(0., TAU);
            let rim = side * a.cos() + up * a.sin();
            let at = d.pos + dir * (r * 0.95) + rim * (r * 0.9);
            let v = d.vel - dir * rr.range(4., 9.) + rim * rr.range(3., 7.);
            let life = rr.range(0.2, 0.45);
            particle(g, at, v, life, 0.18, [1., 0.82, 0.45], PKind::Spark, 10.);
        }
    }
    // The dust of the cut, small puffs streaming back past its flanks where the rim meets the
    // walls (big ones read as slabs beside it), and a plume thrown back off the top of the
    // buckets with the spoil.
    let dust = crate::effects::dust_col(g, 0.75);
    for _ in 0..2 {
        let rr = &mut g.rng;
        let at = d.pos
            + up * (r * rr.range(0.8, 1.05))
            + dir * (r * rr.range(0., 0.5))
            + side * rr.range(-0.8, 0.8);
        let v =
            d.vel - dir * rr.range(9., 16.) + up * rr.range(2., 5.) + side * rr.range(-1.5, 1.5);
        let (life, s) = (rr.range(0.5, 0.9), rr.range(0.35, 0.65));
        particle(g, at, v, life, s, dust, PKind::Dust, -0.4);
    }
    for flank in [1., -1.] {
        let rr = &mut g.rng;
        let at = d.pos + dir * (r * 0.5) + side * (flank * r * 0.95) + up * rr.range(-0.6, 0.9);
        let v = d.vel - dir * rr.range(7., 11.) + side * (flank * 0.8);
        let (life, s) = (rr.range(0.3, 0.5), rr.range(0.3, 0.5));
        particle(g, at, v, life, s, dust, PKind::Dust, -0.2);
    }
    d.squash.kick(hard);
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

/// Where you are: the digger, if you're in it; up at a surgeon, the cursor; else your mech.
pub fn here(g: &Game) -> V3 {
    match (g.seat, &g.digger) {
        (Seat::Digger, Some(d)) => d.pos,
        (Seat::Surgeon(c), _) => g.cities[c].surgeon.cursor,
        _ => g.p().pos(),
    }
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
