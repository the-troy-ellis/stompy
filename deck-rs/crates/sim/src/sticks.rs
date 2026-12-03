//! How your sticks drive your demigod (docs/specs/14-aim-and-walk.md). The owner, 2026-12-03:
//! "The mech movement is an improvement but i want to iterate on it. The range of motion is too
//! restricted, we should probably move to a traditional fps control scheme where the left stick
//! is walking direction, right sick is turning and aiming".
//!
//! Then, of #461's first try (the legs turning to walk the way the stick points, a heavy one
//! slowly): "I think titanfall is the feel im aiming for", and "Same aim speed for all, start
//! step 1".
//!
//! Of step 1's side-stepping: "wouldn't mechs that were able to, twist their legs instead of side
//! stepping?", then "Build it, same leg speed for all".
//!
//! `Sticks::Tank`, the old way: the left stick turns the legs and is the throttle, the right
//! stick twists the torso over them. `Sticks::Aim`: the right stick turns the aim, as fast for
//! every demigod, as far round as you like (past the torso's twist it drags the legs round); the
//! left stick is where to walk, as the view faces. A biped's legs swing round, as fast for every
//! one, to walk that way, its torso twisting over them to hold the aim; pointed back, they face
//! the aim and it backpedals. While they swing, it side-steps the difference (`Mech::walk`, the
//! way it walks off its legs). SLOWPOKE, on four legs, keeps facing the aim and side-steps.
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

/// How fast the right stick turns the aim at full tilt, every demigod (rad/s; the old torso
/// twist's 1.6, the legs' 0.6 to 1.9).
pub const AIM_RATE: f32 = 3.;
/// How far a torso twists either way over its legs (rad, about 109°).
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
pub const STILL: f32 = 0.12;

/// How fast the legs swing round to face the way it walks, or under the aim, every demigod
/// (rad/s; the owner: "same leg speed for all").
pub const LEG_RATE: f32 = 4.;
/// The stick pointed further back than this off the aim (rad, about 100°), the legs face the aim
/// and it backpedals, rather than turn its back on it.
pub const BACK_FROM: f32 = 1.75;
/// Standing, the legs shuffle round under the aim once it's this far off them (rad, about 20°).
pub const SETTLE: f32 = 0.35;
const SETTLED: f32 = 0.02;

/// Sideways, its steps are short (`gait::side_cap`, so its feet never cross); it steps at most
/// this many times as quickly as walking ahead, which is what sets how fast it side-steps.
pub const SIDE_CADENCE: f32 = 2.;

/// Whether demigod `m` twists its legs to walk the way it goes, its torso holding the aim (a
/// biped), or keeps facing the aim and side-steps (SLOWPOKE on its four legs: crabbing suits it).
pub fn twists(m: &Mech) -> bool {
    m.geo.n_legs == 2
}
/// The share of its top speed `m` can side-step at, the way it walks off its legs
/// (`Mech::walk`): its short side-steps carry it no faster.
pub fn side_share(m: &Mech) -> f32 {
    use crate::gait::{side_cap, stride_of, swing_now};
    let full = stride_of(m, 1., swing_now(m, 1.));
    (side_cap(m) / full * SIDE_CADENCE).min(1.)
}
/// The share of its top speed demigod `m` walks at, `off` the aim: a little slower off ahead,
/// and no faster than its legs, the way they face, carry it.
pub fn walk_share(m: &Mech, off: f32) -> f32 {
    walk_speed(off).min(side_share(m))
}
/// The share of its top speed a demigod walks at, `off` the aim, before its legs.
pub fn walk_speed(off: f32) -> f32 {
    let a = wrap(off).abs() / FRAC_PI_2;
    if a <= 1. {
        lerp(1., STRAFE, a)
    } else {
        lerp(STRAFE, BACK, a - 1.)
    }
}

/// Turn `from` toward `to` by at most `by`.
fn toward(from: f32, to: f32, by: f32) -> f32 {
    wrap(from + clamp(wrap(to - from), -by, by))
}

/// The aim turned with the right stick (and pitched), and the legs dragged round past the
/// twist. Returns the aim.
fn turn_aim(m: &mut Mech, i: &Input, guiding: bool, slow: f32, dt: f32) -> f32 {
    let mut aim = m.yaw + m.twist;
    if !guiding {
        aim += (i.twist * AIM_RATE * dt + i.twist_by) * slow;
        m.pitch = clamp(m.pitch + i.pitch * 0.9 * dt + i.pitch_by, -0.4, 0.45);
    }
    let aim = wrap(aim);
    // The aim is never held back: past the twist, it drags the legs round (the feet stay put and
    // step to catch up). One that doesn't twist faces the aim, legs and all.
    let max = if twists(m) { TWIST_MAX } else { 0. };
    let tw = wrap(aim - m.yaw);
    if tw.abs() > max {
        m.yaw = wrap(aim - max * sign(tw));
    }
    m.twist = wrap(aim - m.yaw);
    aim
}
/// Mid-dash (docs/specs/15-dash.md): the aim still turns, but the legs don't swing and the
/// stick doesn't walk it.
pub fn aim_only(m: &mut Mech, i: &Input, guiding: bool, slow: f32, dt: f32) {
    turn_aim(m, i, guiding, slow, dt);
    m.throttle = 0.;
    m.centring = false;
}

/// The player's demigod `m` on aim and walk: the aim turned with the right stick (`slow`, a share,
/// when it's lame, punching or staggered), the legs, the way it walks and the throttle set from
/// the left. Returns the stick as its legs face (along, across), for steering a jump.
pub fn aim_walk(m: &mut Mech, i: &Input, guiding: bool, slow: f32, dt: f32) -> (f32, f32) {
    let aim = turn_aim(m, i, guiding, slow, dt);
    let twists = twists(m);
    let max = if twists { TWIST_MAX } else { 0. };
    let legs = LEG_RATE * slow * dt;
    let (across, along) = (clamp(i.turn, -1., 1.), clamp(i.thr, -1., 1.));
    let push = hypot2(across, along).min(1.);
    if push < STILL || i.stop {
        // Standing: the legs shuffle round under the aim once it's far enough off.
        m.throttle = 0.;
        if wrap(aim - m.yaw).abs() > SETTLE || i.centre {
            m.centring = true;
        }
        if m.centring {
            m.yaw = toward(m.yaw, aim, legs);
            // (while you're turning the aim they keep after it; a light touch, the gyro's
            // tremor, doesn't count)
            let turning = i.twist.abs() > 0.05 || i.twist_by.abs() > 0.0015;
            m.centring = turning || wrap(aim - m.yaw).abs() > SETTLED;
        }
        m.twist = wrap(aim - m.yaw);
        return (0., 0.);
    }
    m.centring = false;
    let off = across.atan2(along); // the way the stick asks, off the aim, left positive
    let want = wrap(aim + off); // and in the world
                                // The way it's going (in the world) swings round to it: at once from slow, stopping first to
                                // go back the way it came.
    let going = m.yaw + m.walk;
    let d = wrap(want - going);
    let (going, round) = if m.speed.abs() < WALK_SNAP {
        (want, 1.)
    } else if d.abs() > FRAC_PI_2 {
        (going, 0.) // it stops first (braking stamps), then goes
    } else {
        let g = toward(going, want, WALK_TURN * dt);
        (g, wrap(want - g).cos().max(0.))
    };
    // The legs swing round to face the way it goes (or, going back, the aim, to backpedal); while
    // they're swinging it side-steps the difference.
    if twists {
        let face = if off.abs() > BACK_FROM {
            wrap(want - PI * sign(off))
        } else {
            want
        };
        m.yaw = toward(m.yaw, face, legs);
        let tw = wrap(aim - m.yaw);
        if tw.abs() > max {
            m.yaw = wrap(aim - max * sign(tw));
        }
    }
    m.walk = wrap(going - m.yaw);
    m.twist = wrap(aim - m.yaw);
    m.throttle = push * walk_share(m, off) * round;
    let rel = wrap(want - m.yaw);
    (push * rel.cos(), push * rel.sin())
}
