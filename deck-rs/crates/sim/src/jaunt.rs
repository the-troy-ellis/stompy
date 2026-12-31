//! The walk at home (docs/specs/31-the-walk-at-home.md). The owner, 2026-12-30: "The outside
//! walking is combat walking but in the city it should be more animated and expressive." While
//! you're outside your demigod (`stroll.rs`) it stands tall, picks its feet up and looks about it.
//! Here: each one's way of walking at home, what that does to its legs, and what it looks at. The
//! rest of its body is drawn only (the game's `jaunt.rs`).
use crate::data::{Ch, Gait};
use crate::game::*;
use crate::math::*;

/// How a demigod carries itself at home.
#[derive(Clone, Copy, Debug)]
pub struct Jaunt {
    /// Its feet go this many times as high, its stride is this share of a fight's, and this share
    /// of a fight's crouch is gone.
    pub lift: f32,
    pub step: f32,
    pub tall: f32,
    /// How far it stands up off its bent knees (m, at its own scale; never past its legs).
    pub rise: f32,
    /// Its hips' dip at each footfall and shift over the planted foot (m, at its own scale), and
    /// how far it leans over that foot (rad).
    pub bounce: f32,
    pub sway: f32,
    pub waddle: f32,
    /// How far its arms swing (rad).
    pub arms: f32,
    /// How far setting off and stopping throw its top half (rad for each m/s²), and how slack the
    /// spring that settles it is (a damping ratio).
    pub give: f32,
    pub slack: f32,
    /// Looking at something: its head on one side this far, how far it bends to it (both rad),
    /// how quickly (a spring's stiffness), and how long it looks (s).
    pub tilt: f32,
    pub stoop: f32,
    pub quick: f32,
    pub gaze: f32,
}
/// First values, for the owner to feel.
pub fn of(ch: Ch) -> Jaunt {
    let barry = Jaunt {
        lift: 1.9,
        step: 0.74,
        tall: 0.9,
        rise: 0.75,
        bounce: 0.42,
        sway: 0.28,
        waddle: 0.12,
        arms: 0.45,
        give: 0.02,
        slack: 0.3,
        tilt: 0.24,
        stoop: 0.32,
        quick: 60.,
        gaze: 1.9,
    };
    match ch {
        Ch::Kestrel => barry,
        Ch::Jackal => Jaunt {
            lift: 1.9,
            step: 0.7,
            rise: 0.95,
            bounce: 0.4,
            sway: 0.16,
            waddle: 0.07,
            arms: 0.3,
            tilt: 0.36,
            stoop: 0.42,
            quick: 170.,
            gaze: 1.1,
            ..barry
        },
        Ch::Light1 => Jaunt {
            lift: 2.1,
            rise: 0.7,
            bounce: 0.55,
            waddle: 0.14,
            arms: 0.65,
            slack: 0.24,
            tilt: 0.28,
            quick: 90.,
            gaze: 1.5,
            ..barry
        },
        Ch::Sniper1 => Jaunt {
            lift: 2.6,
            step: 0.85,
            rise: 0.8,
            bounce: 0.24,
            sway: 0.18,
            waddle: 0.06,
            arms: 0.2,
            tilt: 0.3,
            stoop: 0.45,
            quick: 26.,
            gaze: 2.8,
            ..barry
        },
        Ch::Puncher => Jaunt {
            lift: 1.6,
            step: 0.82,
            rise: 0.55,
            bounce: 0.3,
            sway: 0.4,
            waddle: 0.18,
            arms: 0.55,
            tilt: 0.2,
            quick: 40.,
            gaze: 2.2,
            ..barry
        },
        // (its own way of walking is most of it: `hop.rs`)
        Ch::Hopper => Jaunt {
            lift: 1.35,
            step: 0.85,
            rise: 0.,
            bounce: 0.,
            sway: 0.3,
            waddle: 0.08,
            arms: 0.,
            tilt: 0.2,
            stoop: 0.12,
            quick: 90.,
            gaze: 1.3,
            ..barry
        },
        Ch::Warden => Jaunt {
            lift: 1.6,
            step: 0.7,
            rise: 0.,
            bounce: 0.14,
            sway: 0.22,
            waddle: 0.09,
            arms: 0.,
            give: 0.03,
            tilt: 0.14,
            stoop: 0.16,
            quick: 16.,
            gaze: 3.4,
            ..barry
        },
    }
}
/// When a foot is highest in its swing (`Gait::lift_early`; 1, halfway).
const KNEE_UP: f32 = 1.05;
/// On tiptoe its feet go this much higher again and its stride is this much shorter; its
/// footfalls this much softer.
const TIP_LIFT: f32 = 0.35;
const TIP_STEP: f32 = 0.14;
pub const TIP_HUSH: f32 = 0.55;
/// A robot this near its feet ahead (m, at its own scale) puts it on tiptoe.
const TIP_R: f32 = 7.;
/// Into this walk and out of it (a share a second). Out by the time you're in its eye.
const INTO: f32 = 2.5;
const OUT_OF: f32 = 4.;
/// Easing on to tiptoe and off.
const TIP_EASE: f32 = 5.;

/// A fight's legs, made a stroll's: `k` of the way, on tiptoe by `tip`.
pub fn legs(g: &mut Gait, j: &Jaunt, k: f32, tip: f32) {
    let up = lerp(1., j.lift + TIP_LIFT * tip, k);
    g.lift = g.lift.map(|l| l * up);
    // (its knee comes up in front of it, not its heel behind)
    g.lift_early = lerp(g.lift_early, KNEE_UP, k);
    g.crouch *= 1. - j.tall * k;
    g.drop *= 1. - 0.5 * k;
}
/// Its stride's share of a fight's.
pub fn stride(j: &Jaunt, k: f32, tip: f32) -> f32 {
    lerp(1., j.step - TIP_STEP * tip, k)
}

/// What it's looking at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eye {
    /// A robot, there.
    Bot(V3),
    /// The top of something built.
    Up(V3),
    /// Its own two guns.
    Hands,
}
impl Eye {
    pub fn at(self) -> Option<V3> {
        match self {
            Eye::Bot(p) | Eye::Up(p) => Some(p),
            Eye::Hands => None,
        }
    }
}

/// How far into the walk at home demigod `id` is, this frame.
pub fn ease(g: &mut Game, id: MechId, dt: f32) {
    let on = id == g.player && g.stroll.on;
    if !on && g.mechs[id].jaunt == 0. {
        return;
    }
    let near = on && {
        let m = &g.mechs[id];
        let (s, way) = (m.ch.scale, m.yaw + m.walk);
        let ahead = if m.speed.abs() > 0.5 { 2.5 } else { 0. };
        let (x, z) = (m.x + way.sin() * ahead * s, m.z + way.cos() * ahead * s);
        let r2 = (TIP_R * s) * (TIP_R * s);
        g.crowd.bots.iter().any(|b| {
            let (dx, dz) = (b.pos.x - x, b.pos.z - z);
            dx * dx + dz * dz < r2 && (b.pos.y - m.y).abs() < 6.
        })
    };
    let m = &mut g.mechs[id];
    // (at a run it's past minding its feet)
    let want = near && m.speed.abs() < 0.6 * m.max_speed;
    m.tiptoe += (want as u8 as f32 - m.tiptoe) * (TIP_EASE * dt).min(1.);
    m.jaunt = if on {
        (m.jaunt + INTO * dt).min(1.)
    } else {
        (m.jaunt - OUT_OF * dt).max(0.)
    };
    if m.jaunt == 0. {
        m.tiptoe = 0.;
    }
}

/// How far round and how far off (m) it notices things, walking and standing.
const ROUND: f32 = 1.15;
const NEAR: f32 = 5.;
const FAR: f32 = 38.;
/// The robot it's looking at walks on: it's the one within this of where it was (m).
const SAME: f32 = 1.5;

/// Something for it to look at: mostly a robot, now and then a home's top or (standing) its own
/// guns; sometimes nothing. `k` picks. Off the clock, not the game's dice: it's only looks.
pub fn notice(g: &Game, walking: bool, k: usize) -> Option<Eye> {
    let p = g.p();
    let ahead = p.yaw + p.walk;
    let seen = |at: V3, far: f32| {
        let (dx, dz) = (at.x - p.x, at.z - p.z);
        let d = hypot2(dx, dz);
        d > NEAR * p.ch.scale && d < far && wrap(dx.atan2(dz) - ahead).abs() < ROUND
    };
    let up = || {
        let tops: Vec<V3> = g
            .cities
            .iter()
            .flat_map(|c| &c.buildings)
            .filter(|b| b.standing() > 0)
            .map(|b| b.pos + v3(0., b.height(), 0.))
            .filter(|&at| seen(at, FAR * 1.6))
            .collect();
        (!tops.is_empty()).then(|| Eye::Up(tops[k % tops.len()]))
    };
    match k % 7 {
        0 => return None,
        3 if !walking => return Some(Eye::Hands),
        5 => return up(),
        _ => {}
    }
    let bots: Vec<V3> = g
        .crowd
        .bots
        .iter()
        .map(|b| b.pos)
        .filter(|&at| seen(at, FAR))
        .collect();
    if bots.is_empty() {
        return up();
    }
    Some(Eye::Bot(bots[k % bots.len()]))
}
/// It keeps its eye on the robot it's looking at as it walks on.
pub fn follow(g: &Game, eye: Eye) -> Eye {
    let Eye::Bot(at) = eye else { return eye };
    let off = |p: V3| hypot2(p.x - at.x, p.z - at.z);
    g.crowd
        .bots
        .iter()
        .map(|b| b.pos)
        .min_by(|a, b| off(*a).total_cmp(&off(*b)))
        .filter(|&p| off(p) < SAME)
        .map_or(eye, Eye::Bot)
}
