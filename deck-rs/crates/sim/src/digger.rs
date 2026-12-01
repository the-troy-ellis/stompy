//! The digger (docs/specs/09-ground.md, part 4): the demigod that can't really fight and is all
//! about satisfying movement (the owner). Its look (the owner, 2026-11-30): an armadillo-like robot
//! that curls up into a ball to roll and dig; its scoops are spines down its back when it walks
//! and a ring of buckets round the ball when it digs. For the sim it is still a
//! ball 6 m across. Its digging is engaged by holding RT, which puts the buckets out (the owner):
//! with them in, it rolls along its own tunnels without cutting into the ground round them. It
//! rolls freely on the surface and in its tunnels, digs in, bores a tunnel 6 m across as it goes
//! at the angle the right stick tilts it to (centred, level: it holds its depth), comes out where
//! it digs up through the surface or bursts straight up on A, and on the surface scoops bites that
//! chain in a rhythm. Its only attack: ground that gives way
//! under a demigod knocks it down.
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
    /// Spinning up (LT held): how far, 0 to 1 (0 not spinning up).
    pub rev: f32,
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
    /// Riding a tube, its swing round the tube's wall (radians from the bottom, + up its left
    /// side, going the way it's going) and how fast it's swinging: the half-pipe.
    pub bank: f32,
    pub bank_v: f32,
    /// How well it's carving a bend this frame, 0 to 1 (feel and sound).
    pub carve: f32,
    /// Riding a tube: where on it (`tube.rs`). None off one.
    pub rail: Option<At>,
    /// How far it still is off the tube's path, easing to nothing: it glides onto a tube it
    /// catches rather than snapping (the owner: "like a pinball machine").
    pub rail_off: V3,
    /// How far it has ridden through open space on a tube (no walls either side), metres: a tube
    /// through a dug-out cavity lets it go and it rolls free.
    pub open_run: f32,
    /// A moment after leaving a tube before it can get on one again (seconds), and after a
    /// junction before it takes another.
    pub rail_cool: f32,
    /// A moment after coming out of the ground before it digs in again.
    pub dig_cool: f32,
    pub junction_cool: f32,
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
    /// Launched after spinning up.
    Boost,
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
            bank: 0.,
            bank_v: 0.,
            carve: 0.,
            rail: None,
            rail_off: V3::ZERO,
            open_run: 0.,
            rail_cool: 0.,
            dig_cool: 0.,
            junction_cool: 0.,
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
    // LT: spinning up, on the ground or in a tube; let go and it launches.
    let can_rev = d.phase == Phase::Rolling && !d.dig;
    if i.missile && can_rev {
        if !d.ball {
            curl(g, &mut d);
        }
        rev(g, &mut d, dt);
    } else if d.rev > 0. {
        if i.missile || d.rev < REV_MIN || d.dig {
            d.rev = 0.; // in the air, or too short: nothing
            d.roll_w = d.vel.dot(d.fwd());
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
    match d.phase {
        Phase::Rolling | Phase::Air => surface(g, &mut d, i, dt, pa, pb, ps),
        Phase::Under => under(g, &mut d, i, dt, pa),
    }
    if d.phase != Phase::Under {
        d.pitch = 0.;
    }
    if d.rail.is_none() {
        // Off a tube, its swing settles back to the bottom.
        d.bank *= (1. - 6. * dt).max(0.);
        d.bank_v = 0.;
        d.carve = 0.;
    }
    rush(g, &mut d, dt);
    // Boring, its path is recorded as a tube; done, the tube ends.
    if d.phase == Phase::Under {
        g.tubes.bore(d.pos);
    } else if g.tubes.open.is_some() {
        g.tubes.close(d.pos);
    }
    // The ball turns with its spin.
    d.spin += d.roll_w * dt / ROLL_R;
    // Standing on the ground, its feet walk it.
    let standing = d.open > 0.5 && d.phase == Phase::Rolling && d.rail.is_none();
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
    if ride(g, d, i, dt, pa) {
        return;
    }
    let grounded = d.phase == Phase::Rolling;
    // Standing (or about to: it stands once it's slow enough).
    let walking = !d.ball && d.speed() <= WALK_MAX + 1.;
    // The stick points where to go, relative to the camera (the owner, 2026-12-01, of the tank
    // steering: "Steering"): it turns that way, quicker the slower it's going, and pushes on
    // as it comes round; pointed back against the way it's rolling, it brakes first.
    let along = d.vel.dot(d.fwd());
    let mut thr = 0.;
    if let Some((want, m)) = stick(d, i) {
        let off = wrap(want - d.heading);
        let rate = match (grounded, walking) {
            _ if d.rev > 0. => REV_TURN,
            (true, true) => WALK_TURN,
            (true, false) => ROLL_TURN * (1. + 1.5 * clamp(1. - along.abs() / 15., 0., 1.)),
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
        // Launched: all that spin, gripping away.
        d.roll_w = sp * (1. + SPIN_I) - d.vel.dot(fwd) * SPIN_I;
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
    } else if grounded && d.rev > 0. {
        // Spinning up: braced, it stops where it is.
        let h = v3(d.vel.x, 0., d.vel.z);
        let sp = h.len();
        let k = (sp - REV_BRAKE * dt).max(0.) / sp.max(1e-6);
        d.vel = v3(d.vel.x * k, d.vel.y, d.vel.z * k);
    } else if grounded {
        // The stick drives its spin and its speed together, up to a speed; downhill it goes
        // faster still.
        let along = d.vel.dot(fwd);
        if (thr > 0. && along < push) || (thr < 0. && along > -push * 0.4) {
            d.vel += fwd * (thr * acc * dt);
            d.roll_w += thr * acc * dt;
        }
        // Its grip swings its rolling round to where it faces.
        let h = v3(d.vel.x, 0., d.vel.z);
        let sp = h.len();
        if sp > 0.5 {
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
    if grounded && pa {
        d.vel.y += HOP;
        d.phase = Phase::Air;
        d.last = Some(Did::Hop);
        g.sfx(Sfx::Land(0.4), None);
    }
    // Scooping on the ground, or just over it (dropping into its own pit keeps the chain going).
    if ps && !d.roofed(g) && d.pos.y - ROLL_R - g.ter.height(d.pos.x, d.pos.z) < 2.5 {
        scoop(g, d, i);
    }
    // Speed is capped.
    let sp = d.speed();
    if sp > top {
        let k = top / sp;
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
    for _ in 0..n {
        if !hold {
            d.vel.y -= GRAV * h;
        }
        d.pos += d.vel * h;
        for _ in 0..3 {
            let Some((mut push, n)) = g.ter.contact(d.pos, ROLL_R) else {
                break;
            };
            // Standing, ground too steep to walk up is a wall: it doesn't climb it.
            if walking && n.y < WALK_SLOPE {
                push.y = push.y.min(0.);
            }
            d.pos += push;
            let into = -d.vel.dot(n);
            if into > 0. {
                // Slamming into a steep bank with the buckets out: it goes in.
                if d.dig && d.dig_cool <= 0. && n.y < 0.6 && into > DIVE_HIT {
                    let want = want_pitch(d, i);
                    dig_in(g, d, want);
                    return;
                }
                d.vel += n * into;
                hit = hit.max(into);
            }
            if floor.is_none_or(|f: V3| n.y > f.y) {
                floor = Some(n);
            }
        }
    }
    if hold {
        d.vel.y = 0.;
    }
    // Following the ground down a gentle slope rather than skipping off it.
    if floor.is_none() && grounded && d.vel.y <= 0. {
        let probe = d.pos - v3(0., 0.3 + d.speed() * 0.01, 0.);
        if let Some((push, n)) = g.ter.contact(probe, ROLL_R) {
            d.pos = probe + push;
            let into = -d.vel.dot(n);
            if into > 0. {
                d.vel += n * into;
            }
            floor = Some(n);
        }
    }
    let footing = if walking { WALK_SLOPE } else { 0.45 };
    match floor {
        Some(n) if n.y > footing => {
            if d.phase == Phase::Air {
                land(g, d, hit);
            }
            d.phase = Phase::Rolling;
        }
        _ => d.phase = Phase::Air,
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
/// How far under a tube's middle the digger rides (on its floor).
const DROP: f32 = R - ROLL_R;
/// Holding back in a tube brakes this hard before it turns round.
const TUBE_BRAKE: f32 = 30.;
/// The half-pipe: how deep a pipe it swings as if in (m: a 3.5 m pipe swings once in about
/// 2.8 s), how quickly a swing dies, how hard the stick leans it (full lean holds it about 50°
/// up a wall), how far along it looks for a bend, and what carving a bend gains (m/s²) and
/// swinging against one, or leaning against it, scrubs.
const SWING_R: f32 = 3.5;
const SWING_DAMP: f32 = 2.5;
const LEAN_ACC: f32 = 4.;
const BEND_LOOK: f32 = 3.;
const CARVE: f32 = 12.;
const SCRUB: f32 = 5.;
const LEAN_SCRUB: f32 = 8.;
/// How far a tube's path catches it from (its middle to the path), like a pinball's lane.
const CATCH: f32 = 3.5;
/// How quickly it glides onto a path it caught (a share a second).
const GLIDE: f32 = 7.;
/// A tube is only ridden where it is still a tube: it catches the digger only between walls this
/// far out on both sides, and through more than this of open space on both sides (a dug-out
/// cavity, not a crossing tunnel or a fork) it lets go.
const WALL: f32 = R + 1.2;
const OPEN_RUN: f32 = 7.5;

/// How many sides of a tube at `p` going `t` have a wall close by: 2 in a tunnel, 1 at a fork, 0
/// in a crossing or out in a dug-out cavity.
fn walls(g: &Game, p: V3, t: V3) -> u32 {
    let h = v3(t.x, 0., t.z);
    let side = if h.len() > 0.2 {
        v3(-h.z, 0., h.x).norm()
    } else {
        v3(1., 0., 0.)
    };
    let wall = |s: f32| {
        let q = p + side * (s * WALL);
        g.ter.solid(q) || g.ter.solid(q + v3(0., 1.5, 0.))
    };
    wall(1.) as u32 + wall(-1.) as u32
}

/// Riding a tube with the buckets in: on its path, round every bend and up and down, clear of the
/// walls. It catches the digger from a little way off and keeps its speed, gliding onto the path
/// like a pinball into a lane. The stick pushes it along where it faces (downhill it goes faster);
/// held back, it brakes and turns round. At a junction the stick picks the way. At a dead end it
/// stops; out of a mouth it launches. Out into a dug-out cavity it lets go and the digger rolls
/// free. A hops it off. Returns whether it's riding.
fn ride(g: &mut Game, d: &mut Digger, i: &Input, dt: f32, pa: bool) -> bool {
    d.rail_cool = (d.rail_cool - dt).max(0.);
    d.junction_cool = (d.junction_cool - dt).max(0.);
    if d.dig || d.phase == Phase::Under || !d.ball {
        d.rail = None;
        return false;
    }
    let centre = d.pos + v3(0., DROP, 0.);
    let caught = d.rail.is_none();
    let at = match d.rail {
        Some(a) => a,
        None => {
            if d.rail_cool > 0. {
                return false;
            }
            // Onto one: in a tunnel near its path, or rolling into its mouth along it; only where
            // it is still a tube (walls both sides), or out in the open by its mouth.
            let roofed = d.roofed(g);
            let vel = d.vel;
            let tubes = &g.tubes;
            let pick = tubes
                .near(centre, CATCH)
                .into_iter()
                .filter(|(a, _)| roofed || vel.dot(tubes.along(*a)).abs() > 3.)
                .filter(|(a, _)| {
                    let p = tubes.point(*a);
                    walls(g, p, tubes.along(*a)) == 2
                        || (!roofed && {
                            let pts = &tubes.list[a.tube];
                            let (s, e) = (pts[0], *pts.last().unwrap());
                            (p - s).len().min((p - e).len()) < 6.
                        })
                })
                .min_by(|x, y| x.1.total_cmp(&y.1));
            match pick {
                Some((a, _)) => a,
                None => return false,
            }
        }
    };
    if caught {
        // It glides onto the path from where it is, and keeps its speed: all of it along the
        // tube, unless it came in nearly across it.
        let t = g.tubes.along(at);
        let along = d.vel.dot(t);
        let all = d.vel.len();
        let sp = if along.abs() > 0.3 * all {
            along.signum() * all
        } else {
            along
        };
        d.vel = t * sp;
        // Where round the wall it comes on (if it's inside the tube; from further off it comes
        // on at the bottom and glides there): its swing.
        let off = d.pos - g.tubes.point(at); // its middle from the tube's
        let (n0, left) = section(t, if sp >= 0. { 1. } else { -1. }, d.fwd());
        let across = off - t * off.dot(t);
        d.bank = if across.len() > 0.3 && across.len() < DROP + 0.4 {
            off.dot(left).atan2(off.dot(n0))
        } else {
            0.
        };
        d.bank_v = 0.;
        d.rail_off = off - (n0 * d.bank.cos() + left * d.bank.sin()) * DROP;
        d.open_run = 0.;
        if all > 4. {
            d.squash.kick(1.);
            me(g, Feel::Layer, 0.25);
        }
    }
    if pa {
        d.rail = None;
        d.rail_cool = 0.5;
        d.vel.y += HOP;
        d.phase = Phase::Air;
        d.last = Some(Did::Hop);
        g.sfx(Sfx::Land(0.4), None);
        return true;
    }
    let t = g.tubes.along(at);
    let mut sp = d.vel.dot(t);
    // Which way along it is forward: where it faces.
    let k = d.fwd().dot(t);
    let face = if k.abs() > 0.2 {
        k.signum()
    } else if sp.abs() > 0.5 {
        sp.signum()
    } else {
        1.
    };
    let thr = clamp(i.thr, -1., 1.);
    if d.rev > 0. {
        // Spinning up in a tube: braced, it stops; let go and it shoots off the way it faces,
        // like a pinball off the plunger.
        sp -= sp.signum() * (REV_BRAKE * dt).min(sp.abs());
        d.heading += clamp(i.turn, -1., 1.) * REV_TURN * dt;
    } else if let Some(go) = d.launch.take() {
        sp = face * go;
        d.turned = false;
    } else if thr > 0. {
        d.turned = false;
        if sp * face < TUNNEL_PUSH_MAX {
            sp += face * TUNNEL_ACC * thr * dt;
        }
    } else if thr < -0.3 {
        // Held back: it brakes, then turns round to go the other way.
        if sp.abs() > 1. {
            sp -= sp.signum() * (TUBE_BRAKE * dt).min(sp.abs());
        } else if !d.turned {
            d.heading += PI;
            d.turned = true;
            sp = 0.;
        }
    }
    sp -= GRAV * t.y * dt; // downhill faster, uphill slower
    sp = swing(g, d, i, at, sp, dt);
    sp *= 1. - TUNNEL_DRAG * dt * if thr == 0. { 2.5 } else { 1. };
    sp = clamp(sp, -TUNNEL_MAX, TUNNEL_MAX);
    let (mut next, off) = g.tubes.advance(at, sp * dt);
    let dir = if sp >= 0. { 1. } else { -1. };
    // A junction: another tube close by that goes more the way the stick wants.
    if d.junction_cool <= 0. && sp.abs() > 1. {
        let travel = g.tubes.along(next) * dir;
        let a = clamp(i.turn, -1., 1.) * 0.9;
        let want = v3(
            travel.x * a.cos() + travel.z * a.sin(),
            travel.y,
            -travel.x * a.sin() + travel.z * a.cos(),
        );
        let here = travel.dot(want);
        let best = g
            .tubes
            .near(g.tubes.point(next), 1.6)
            .into_iter()
            .filter(|(c, _)| c.tube != next.tube)
            .map(|(c, _)| {
                let al = g.tubes.along(c);
                let s = if al.dot(want) >= 0. { 1. } else { -1. };
                (c, s, (al * s).dot(want))
            })
            .max_by(|x, y| x.2.total_cmp(&y.2));
        if let Some((c, s, score)) = best {
            if score > here + 0.15 {
                next = c;
                sp = sp.abs() * s;
                d.junction_cool = 0.4;
                d.squash.kick(1.5);
                me(g, Feel::Layer, 0.4);
            }
        }
    }
    // At the end of a tube, on along another that carries on from it (where a tunnel was bored
    // on from), the one going most the way it's going.
    let mut carried = false;
    if off {
        let travel = g.tubes.along(next) * dir;
        let carry = g
            .tubes
            .near(g.tubes.point(next), 1.6)
            .into_iter()
            .filter(|(c, _)| c.tube != next.tube)
            .map(|(c, _)| {
                let al = g.tubes.along(c);
                let s = if al.dot(travel) >= 0. { 1. } else { -1. };
                (c, s, (al * s).dot(travel))
            })
            .max_by(|x, y| x.2.total_cmp(&y.2));
        if let Some((c, s, score)) = carry {
            if score > 0.3 {
                let (c2, off2) = g.tubes.advance(c, s * 0.01);
                if !off2 {
                    next = c2;
                    sp = sp.abs() * s;
                    carried = true;
                }
            }
        }
    }
    let off = off && !carried;
    let dir = if sp >= 0. { 1. } else { -1. };
    let t = g.tubes.along(next);
    let p = g.tubes.point(next);
    if off {
        let end = g.tubes.end(next, dir);
        let mouth = g.ter.height(end.x, end.z) < end.y + 1.;
        if mouth && sp.abs() > 1. {
            // Out of a mouth: it launches, off the tube.
            d.rail = None;
            d.rail_cool = 0.6;
            d.pos = p - v3(0., DROP, 0.);
            d.vel = t * sp;
            d.phase = Phase::Air;
            return true;
        }
        sp = 0.; // a dead end: it stops
    }
    // Ground fallen in ahead (sand caved in over it): it stops short.
    if sp != 0. {
        let ahead = g.tubes.advance(next, dir * (ROLL_R + 0.5)).0;
        if g.ter.solid(g.tubes.point(ahead)) {
            sp = 0.;
        }
    }
    // Out into open space (a cavity it dug out, not a tunnel crossing): the tube lets it go.
    let roofed = g.ter.height(p.x, p.z) > p.y + R;
    if roofed && walls(g, p, t) == 0 {
        d.open_run += (sp * dt).abs();
        if d.open_run > OPEN_RUN {
            d.rail = None;
            d.rail_cool = 0.4;
            d.vel = t * sp;
            d.phase = Phase::Air;
            return false;
        }
    } else {
        d.open_run = 0.;
    }
    d.rail_off = d.rail_off * (1. - GLIDE * dt).max(0.);
    let (n0, left) = section(t, dir, d.fwd());
    d.pos = p + (n0 * d.bank.cos() + left * d.bank.sin()) * DROP + d.rail_off;
    d.vel = t * sp;
    // It faces the way it's going (not while held back: that's turning round).
    if thr >= 0. && sp.abs() > 1. {
        let go = t * sp.signum();
        if hypot2(go.x, go.z) > 0.3 {
            let want = go.x.atan2(go.z);
            d.heading += wrap(want - d.heading) * (10. * dt).min(1.);
        }
    }
    d.rail = Some(next);
    d.phase = Phase::Rolling;
    if d.rev <= 0. {
        d.roll_w = d.vel.dot(d.fwd());
    }
    true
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
    let tunnel = d.phase == Phase::Under || d.rail.is_some() || d.roofed(g);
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
fn rush(g: &mut Game, d: &mut Digger, dt: f32) {
    if d.phase == Phase::Under || d.rev > 0. || d.open > 0.5 {
        return;
    }
    let sp = d.vel.len();
    let tube = d.rail.is_some();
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
/// The half-pipe (the owner, 2026-12-01, picked it for the tunnels): riding a tube, it swings on
/// its wall like a ball in a pipe. The bottom pulls it back down; a bend at speed flings it up the
/// outside wall (round the top, if it's going fast enough); the stick sideways leans it up a
/// side. Leaning into a bend's outside wall carves it and gains speed; swinging against a bend
/// scrubs speed off. Returns the speed along the tube.
fn swing(g: &Game, d: &mut Digger, i: &Input, at: At, sp: f32, dt: f32) -> f32 {
    let t = g.tubes.along(at);
    let s = if sp >= 0. { 1. } else { -1. };
    let way = |dist: f32| g.tubes.along(g.tubes.advance(at, dist).0) * s;
    // How it's bending here (the travel's turn a metre, toward the inside), and so how hard a
    // bend at this speed flings it outward.
    let bend = (way(s * BEND_LOOK) - way(-s * BEND_LOOK)) * (0.5 / BEND_LOOK);
    let inward = bend * (sp * sp);
    let (n0, left) = section(t, s, d.fwd());
    let felt = v3(0., -GRAV, 0.) - inward;
    let (gn, gl) = (felt.dot(n0), felt.dot(left));
    let pull = hypot2(gn, gl);
    let rest = gl.atan2(gn);
    let lean = clamp(i.turn, -1., 1.);
    let acc = -(pull / SWING_R) * (d.bank - rest).sin() - SWING_DAMP * d.bank_v + lean * LEAN_ACC;
    d.bank_v += acc * dt;
    d.bank = wrap(d.bank + d.bank_v * dt);
    // Carving: in a bend, riding the outside wall where it's flung and leaning into it.
    let bending = (inward.len() / 15.).min(1.);
    let groove = (d.bank - rest).cos();
    let into = clamp(lean * rest.signum(), 0., 1.) * clamp((groove - 0.85) / 0.15, 0., 1.);
    d.carve = into * bending;
    let mut v = sp.abs();
    v += CARVE * d.carve * dt;
    let against = clamp(-lean * rest.signum(), 0., 1.);
    v -= (SCRUB * (1. - groove) + LEAN_SCRUB * against) * bending * dt;
    s * v.max(0.)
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
    if d.rail.take().is_some() {
        d.rail_cool = 0.4;
        d.phase = Phase::Air;
    }
    d.last = Some(Did::Uncurl);
    d.squash.kick(2.);
    me(g, Feel::Curl, 0.5);
    g.sfx(Sfx::Curl(false), None);
}
/// Spinning up: braced, its spin building, grinding louder and rumbling harder as it goes.
fn rev(g: &mut Game, d: &mut Digger, dt: f32) {
    if d.rev <= 0. {
        d.grain = 0.;
    }
    d.rev = (d.rev + dt / REV_T).min(1.);
    d.roll_w = lerp(BOOST_MIN, BOOST, d.rev) * (1. + SPIN_I);
    d.grain -= dt;
    if d.grain <= 0. {
        d.grain = 0.09;
        g.sfx(Sfx::Rev(d.rev), None);
        me(g, Feel::Rev, 0.25 + 0.75 * d.rev);
        let col = crate::effects::dust_col(g, 0.8);
        let back = d.pos - d.fwd() * ROLL_R - v3(0., ROLL_R * 0.8, 0.);
        let v = d.fwd() * -6. + v3(0., 3., 0.);
        particle(g, back, v, 0.8, 1.2, col, PKind::Dust, -0.2);
    }
}
/// Let go after spinning up: off it goes, as fast as it was spun (in a tube, at once; on the
/// ground, gripping away with a skid).
fn boost(g: &mut Game, d: &mut Digger) {
    let k = d.rev;
    d.rev = 0.;
    d.launch = Some(lerp(BOOST_MIN, BOOST, k));
    d.last = Some(Did::Boost);
    d.squash.kick(6. * k);
    me(g, Feel::Boost, 0.4 + 0.6 * k);
    g.sfx(Sfx::Boost(k), None);
    dust_ring(g, d.pos - v3(0., ROLL_R, 0.), 6 + (6. * k) as usize);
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
    d.rail = None;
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
    d.rail_cool = 1.5; // it comes down on the ground, not back into its chimney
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
        d.rail_cool = 0.6;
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
