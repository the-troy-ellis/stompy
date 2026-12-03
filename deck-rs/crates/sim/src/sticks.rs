//! How your sticks drive your demigod (docs/specs/14-aim-and-walk.md). The owner, 2026-12-03:
//! "The mech movement is an improvement but i want to iterate on it. The range of motion is too
//! restricted, we should probably move to a traditional fps control scheme where the left stick
//! is walking direction, right sick is turning and aiming".
//!
//! Then, of #461's first try (the legs turning to walk the way the stick points, a heavy one
//! slowly): "I think titanfall is the feel im aiming for", and "Same aim speed for all, start
//! step 1".
//!
//! `Sticks::Tank`, the old way: the left stick turns the legs and is the throttle, the right
//! stick twists the torso over them. `Sticks::Aim`: the right stick turns the whole demigod, as
//! fast for every one of them, as far round as you like; the left stick is where to walk, as the
//! view faces. It keeps facing the aim and steps that way: ahead, sideways (a strafe), back (a
//! backpedal), or between (`Mech::walk`), a little slower off ahead.
//!
//! The weight is in the steps (spec 12 pushes it at each footfall), the camera, the sound and the
//! rumble, not in slow turning: heavy, not slow. Its feet never slide: turning, they're planted
//! where they were and the legs step round to catch up; walking any way, they're put down along
//! it (`gait::rest_foot`).
use crate::game::*;
use crate::math::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sticks {
    /// The legs and the torso, apart: the throttle and turning on the left stick, the torso's
    /// twist on the right.
    #[default]
    Tank,
    /// Aim and walk: the right stick turns and aims, the left stick walks that way, as the view
    /// faces.
    Aim,
}

/// How fast the right stick turns a demigod at full tilt, every one of them (rad/s; the old
/// torso twist's 1.6, the legs' 0.6 to 1.9).
pub const AIM_RATE: f32 = 3.;
/// How far the old sticks' torso twists either way over its legs (rad, about 109°).
pub const TWIST_MAX: f32 = 1.9;
/// Off ahead, it walks a little slower: this share of its top speed sideways, and this
/// backward.
pub const STRAFE: f32 = 0.85;
pub const BACK: f32 = 0.7;
/// Changing the way it walks while it's moving, the way swings round this fast (rad/s), and it
/// walks less until it's round; asked to go more than 90° from the way it's going, it stops
/// first. Slower than this (m/s), it just goes the new way.
pub const WALK_TURN: f32 = 5.;
const WALK_SNAP: f32 = 1.;
/// Less than this on the left stick is standing.
const STILL: f32 = 0.12;

/// Sideways, its steps are short (`gait::side_cap`, so its feet never cross); it steps at most
/// this many times as quickly as walking ahead, which is what sets how fast it strafes.
pub const SIDE_CADENCE: f32 = 2.;

/// The share of its top speed demigod `m` walks at the way it's walking (`Mech::walk`): a little
/// slower off ahead, and sideways no faster than its short side-steps carry it.
pub fn walk_share(m: &Mech) -> f32 {
    use crate::gait::{side_cap, stride_of, swing_now};
    let full = stride_of(m, 1., swing_now(m, 1.));
    walk_speed(m.walk).min(side_cap(m) / full * SIDE_CADENCE)
}
/// The share of its top speed a demigod walks at, `walk` off ahead, before its stance.
pub fn walk_speed(walk: f32) -> f32 {
    let a = wrap(walk).abs() / FRAC_PI_2;
    if a <= 1. {
        lerp(1., STRAFE, a)
    } else {
        lerp(STRAFE, BACK, a - 1.)
    }
}

/// The player's demigod `m` on aim and walk: turned with the right stick (`slow`, a share, when
/// it's lame, punching or staggered), the way it walks and the throttle set from the left. Returns
/// the stick as it faces (along, across), for steering a jump.
pub fn aim_walk(m: &mut Mech, i: &Input, guiding: bool, slow: f32, dt: f32) -> (f32, f32) {
    // The old sticks' twist, if any, is folded in: it faces where it aims.
    m.yaw = wrap(m.yaw + m.twist);
    m.twist = 0.;
    m.centring = false;
    if !guiding {
        m.yaw = wrap(m.yaw + (i.twist * AIM_RATE * dt + i.twist_by) * slow);
        m.pitch = clamp(m.pitch + i.pitch * 0.9 * dt + i.pitch_by, -0.4, 0.45);
    }
    let (across, along) = (clamp(i.turn, -1., 1.), clamp(i.thr, -1., 1.));
    let push = hypot2(across, along).min(1.);
    if push < STILL || i.stop {
        m.throttle = 0.;
        return (0., 0.);
    }
    let want = across.atan2(along); // off the aim, left positive
    let d = wrap(want - m.walk);
    if m.speed.abs() < WALK_SNAP {
        m.walk = want;
    } else if d.abs() > FRAC_PI_2 {
        // Asked to go back the way it came: it stops first (braking stamps), then goes.
        m.throttle = 0.;
        return (along, across);
    } else {
        m.walk = wrap(m.walk + clamp(d, -WALK_TURN * dt, WALK_TURN * dt));
    }
    let round = wrap(want - m.walk).cos().max(0.);
    m.throttle = push * walk_share(m) * round;
    (along, across)
}
