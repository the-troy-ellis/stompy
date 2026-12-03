//! How your sticks drive your demigod (docs/specs/14-aim-and-walk.md). The owner, 2026-12-03:
//! "The mech movement is an improvement but i want to iterate on it. The range of motion is too
//! restricted, we should probably move to a traditional fps control scheme where the left stick
//! is walking direction, right sick is turning and aiming".
//!
//! `Sticks::Tank`, the old way: the left stick turns the legs and is the throttle, the right
//! stick twists the torso over them. `Sticks::Aim`: the right stick turns where you aim, as far
//! round as you like; the left stick is where to walk, as the view faces (up ahead, sideways a
//! strafe, back a backpedal). The legs do the rest: they turn to walk the way the stick points,
//! the torso twisting over them to hold the aim, and walk backward rather than turn their back
//! on it. Standing, they shuffle round under the aim once it's far enough off.
//!
//! A demigod still only ever walks the way its legs face (`mech::step_mech`), at its own turn
//! rate, so its feet never slide and a heavy one still swings round heavily. The torso turns
//! faster than the legs, up to its twist: past that, the aim is held there until the legs catch
//! up.
use crate::game::*;
use crate::math::*;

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

/// How far the torso twists either way over its legs (rad, about 109°).
pub const TWIST_MAX: f32 = 1.9;
/// How fast the right stick turns the aim at full tilt (rad/s; the old torso twist's 1.6).
pub const AIM_RATE: f32 = 2.4;
/// The stick pointed further back than this off the aim (rad, about 100°), the legs face the
/// aim and walk backward (slowly, `update::REVERSE`) rather than turn their back on it.
pub const BACK_FROM: f32 = 1.75;
/// Standing, the legs shuffle round under the aim once it's this far off them (rad, about 20°),
/// and stop when they're under it.
pub const SETTLE: f32 = 0.35;
const SETTLED: f32 = 0.02;
/// Less than this on the left stick is standing.
const STILL: f32 = 0.12;

/// The player's demigod `m` on aim and walk: the aim turned, the legs turned and the throttle
/// set. `leg_rate` is how far the legs may turn this frame. Returns the stick as the legs face
/// it (along, across), for steering a jump.
pub fn aim_walk(m: &mut Mech, i: &Input, guiding: bool, leg_rate: f32, dt: f32) -> (f32, f32) {
    let mut aim = m.yaw + m.twist;
    if !guiding {
        aim += i.twist * AIM_RATE * dt + i.twist_by;
        m.pitch = clamp(m.pitch + i.pitch * 0.9 * dt + i.pitch_by, -0.4, 0.45);
    }
    let (across, along) = (clamp(i.turn, -1., 1.), clamp(i.thr, -1., 1.));
    let push = hypot2(across, along).min(1.);
    // Which way the legs should face, and whether that's walking forward or back.
    let (want, back) = if push < STILL {
        if wrap(aim - m.yaw).abs() > SETTLE || i.centre {
            m.centring = true;
        }
        (aim, false)
    } else {
        m.centring = false;
        let th = across.atan2(along); // off the aim, left positive
        if th.abs() <= BACK_FROM {
            (aim + th, false)
        } else {
            (aim + th - PI * sign(th), true)
        }
    };
    let walking = push >= STILL;
    if walking || m.centring {
        let err = wrap(want - m.yaw);
        m.yaw = wrap(m.yaw + clamp(err, -leg_rate, leg_rate));
        if !walking && wrap(want - m.yaw).abs() < SETTLED {
            m.centring = false;
        }
    }
    // Walk as hard as the stick asks once the legs face the way; turning, less.
    let err = wrap(want - m.yaw);
    let go = push * err.cos().max(0.);
    m.throttle = if i.stop || !walking {
        0.
    } else if back {
        -go * crate::update::REVERSE
    } else {
        go
    };
    // The torso holds the aim, as far as it twists.
    m.twist = clamp(wrap(aim - m.yaw), -TWIST_MAX, TWIST_MAX);
    // The stick as the legs face it, for steering a jump.
    let rel = wrap(aim + across.atan2(along) - m.yaw);
    if walking {
        (push * rel.cos(), push * rel.sin())
    } else {
        (0., 0.)
    }
}
