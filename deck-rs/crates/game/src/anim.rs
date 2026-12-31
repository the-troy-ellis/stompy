//! The body's own motion, on top of what the sim moves: arms that swing against the legs and
//! trail a turn, feet that roll off and onto the ground, pistons that slide as the joints
//! bend, an antenna that whips and pods that bounce, guns that kick. All of it is drawn only:
//! where a mech is, where its feet are and what it hits never change (`docs/specs/03-anim.md`).
//! Each chassis has a profile; one without draws as before.
use stompy_sim::data::Ch;
use stompy_sim::data::{DOWN_FALL, KNEEL_P};
use stompy_sim::gait::swing_now;
use stompy_sim::math::*;
use stompy_sim::spring::Spring;
use stompy_sim::{DownPhase, Mech};

/// How a chassis carries itself. Layer 3 (personality) grows this table.
pub struct Profile {
    /// Arm swing against the stride at full pace, radians.
    pub arm_swing: f32,
    /// How far the arms trail a turn, radians per radian a second of turn.
    pub arm_lag: f32,
    /// Toe-off and heel-strike in the air, radians (the whole foot; small, the toes do the rest).
    pub foot_roll: f32,
    /// The toes: how far they curl under in the air, how far they open before landing, how
    /// much they close together in the air, how hard they spread when they grip.
    pub toe_curl: f32,
    pub toe_open: f32,
    pub toe_close: f32,
    pub toe_grip: f32,
    /// The antenna: how hard the torso's jolts throw it, and its spring.
    pub ant_gain: f32,
    pub ant_k: f32,
    pub ant_zeta: f32,
    /// The pods: how far a jolt drops them, and their spring. Each pod also sways sideways,
    /// takes a knock when the foot on its side lands, and is tuned `pod_spread` apart from
    /// the other (stiffness, damping, gain), so the two never move in step.
    pub pod_gain: f32,
    pub pod_k: f32,
    pub pod_zeta: f32,
    pub pod_spread: f32,
    pub pod_sway: f32,
    pub pod_step: f32,
    /// How far a gun slides back when it fires (metres; double for a big gun).
    pub recoil: f32,
    /// Where the antenna stands on the torso.
    pub ant_base: [f32; 3],
    /// Where the left pod hinges on the torso (the right is its mirror).
    pub pod_hinge: [f32; 3],
    /// The body's walk, on top of the sim's: how far it dips at each footfall (metres), rocks
    /// over the planted foot (metres, and a lean in radians), and how far the torso thrusts
    /// forward each step and nods with it, a bird's head-bob (metres, radians). All at full
    /// pace; standing, none.
    pub bob: f32,
    pub sway: f32,
    pub roll: f32,
    pub peck: f32,
    pub nod: f32,
    /// The shoulders turning against the hips each stride, a heavyweight's swagger (radians).
    pub swagger: f32,
}
/// BARRY: steady and workmanlike. The swing is small and even, the antenna whips, the pods
/// thump down on each footfall and settle.
pub const BARRY: Profile = Profile {
    arm_swing: 0.09,
    arm_lag: 0.11,
    foot_roll: 0.18,
    toe_curl: 0.6,
    toe_open: 0.35,
    toe_close: 0.5,
    toe_grip: 0.3,
    ant_gain: 0.06,
    ant_k: 80.,
    ant_zeta: 0.12,
    pod_gain: 0.07,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.22,
    pod_sway: 0.08,
    pod_step: 0.9,
    recoil: 0.28,
    ant_base: [-0.6, 3.52, -0.4],
    pod_hinge: [1.75, 2.4, -0.1],
    bob: 0.,
    sway: 0.,
    roll: 0.,
    peck: 0.,
    nod: 0.,
    swagger: 0.,
};
/// SKEDADDLE: twitchy, and it walks like a bird (the owner, 2026-11-28: more bob and sway).
/// The body dips at each footfall and rocks over the planted foot, the torso thrusts forward
/// each step and eases back, the arms pump hard and trail a turn, the feet snap off the
/// ground and the long toes grab, the ears flick at every jolt. No pods.
pub const SKEDADDLE: Profile = Profile {
    arm_swing: 0.17,
    arm_lag: 0.2,
    foot_roll: 0.26,
    toe_curl: 0.75,
    toe_open: 0.45,
    toe_close: 0.6,
    toe_grip: 0.38,
    ant_gain: 0.11,
    ant_k: 150.,
    ant_zeta: 0.1,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.16,
    ant_base: [0., 2.5, -0.3],
    pod_hinge: [0.; 3],
    bob: 0.24,
    sway: 0.3,
    roll: 0.07,
    peck: 0.4,
    nod: 0.08,
    swagger: 0.,
};
/// SLOWPOKE: a plod. The pads come down flat and roll off slowly, the guns ride steady in their
/// sponsons, a short antenna sways on the turret. No arm swing, no pods, no toes.
pub const SLOWPOKE: Profile = Profile {
    arm_swing: 0.,
    arm_lag: 0.05,
    foot_roll: 0.08,
    toe_curl: 0.,
    toe_open: 0.,
    toe_close: 0.,
    toe_grip: 0.,
    ant_gain: 0.05,
    ant_k: 40.,
    ant_zeta: 0.15,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.3,
    ant_base: [0.8, 1.6, -0.9],
    pod_hinge: [0.; 3],
    bob: 0.,
    sway: 0.,
    roll: 0.,
    peck: 0.,
    nod: 0.,
    swagger: 0.,
};
/// BIG TROUBLE: a cocky strut. A big bounce and sway every step, the shoulders swaggering, a
/// little peck, the arms pumping, the stubby toes grabbing, the pennant flapping.
pub const BIG_TROUBLE: Profile = Profile {
    arm_swing: 0.2,
    arm_lag: 0.18,
    foot_roll: 0.24,
    toe_curl: 0.65,
    toe_open: 0.4,
    toe_close: 0.5,
    toe_grip: 0.35,
    ant_gain: 0.12,
    ant_k: 110.,
    ant_zeta: 0.1,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.2,
    ant_base: [-0.55, 2.25, -0.35],
    pod_hinge: [0.; 3],
    bob: 0.18,
    sway: 0.18,
    roll: 0.05,
    peck: 0.15,
    nod: 0.05,
    swagger: 0.1,
};
/// LONG LARRY: stately. Long, deliberate strides with a gentle bob and sway, the guns held
/// steady (a sniper doesn't swing its arms), the long toes reaching and settling, the tall
/// rangefinder mast swaying slowly over it all.
pub const LONG_LARRY: Profile = Profile {
    arm_swing: 0.03,
    arm_lag: 0.06,
    foot_roll: 0.2,
    toe_curl: 0.5,
    toe_open: 0.3,
    toe_close: 0.35,
    toe_grip: 0.25,
    ant_gain: 0.05,
    ant_k: 30.,
    ant_zeta: 0.12,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.35,
    ant_base: [0.7, 2.45, -0.55],
    pod_hinge: [0.; 3],
    bob: 0.12,
    sway: 0.12,
    roll: 0.03,
    peck: 0.,
    nod: 0.03,
    swagger: 0.,
};
/// PURPLE PUNCHER: a heavyweight's lumber. It rolls side to side over each planted foot, the
/// shoulders turn against the hips with every stride, the big arms swing heavily and trail a
/// turn, the feet come down flat and the stubby toes hardly curl. No pods, no antenna.
pub const PURPLE_PUNCHER: Profile = Profile {
    arm_swing: 0.2,
    arm_lag: 0.15,
    foot_roll: 0.1,
    toe_curl: 0.25,
    toe_open: 0.15,
    toe_close: 0.15,
    toe_grip: 0.2,
    ant_gain: 0.,
    ant_k: 80.,
    ant_zeta: 0.2,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.3,
    ant_base: [0.; 3],
    pod_hinge: [0.; 3],
    bob: 0.1,
    sway: 0.24,
    roll: 0.06,
    peck: 0.,
    nod: 0.,
    swagger: 0.13,
};
/// ORIDE, walking: slung low between its knees, swinging well over whichever foot is down. (What
/// it does hopping is `stompy_sim::hop`.) No pods, no antenna, no toes that curl.
pub const ORIDE: Profile = Profile {
    arm_swing: 0.,
    arm_lag: 0.1,
    foot_roll: 0.,
    toe_curl: 0.,
    toe_open: 0.,
    toe_close: 0.,
    toe_grip: 0.,
    ant_gain: 0.,
    ant_k: 80.,
    ant_zeta: 0.2,
    pod_gain: 0.,
    pod_k: 170.,
    pod_zeta: 0.22,
    pod_spread: 0.,
    pod_sway: 0.,
    pod_step: 0.,
    recoil: 0.35,
    ant_base: [0.; 3],
    pod_hinge: [0.; 3],
    bob: 0.3,
    sway: 1.5,
    roll: 0.3,
    peck: 0.,
    nod: 0.,
    swagger: 0.2,
};
pub fn profile(ch: Ch) -> Option<&'static Profile> {
    match ch {
        Ch::Kestrel => Some(&BARRY),
        Ch::Jackal => Some(&SKEDADDLE),
        Ch::Puncher => Some(&PURPLE_PUNCHER),
        Ch::Warden => Some(&SLOWPOKE),
        Ch::Sniper1 => Some(&LONG_LARRY),
        Ch::Light1 => Some(&BIG_TROUBLE),
        Ch::Hopper => Some(&ORIDE),
    }
}

/// One mech's drawn-only state, carried frame to frame.
pub struct Anim {
    t: f32,
    look: f32,
    base: V3,
    vel: V3,
    pub lag: Spring,
    pub ant_x: Spring,
    pub ant_z: Spring,
    /// Each pod's drop and sideways sway, left (x > 0) then right.
    pub pod: [Spring; 2],
    pub sway: [Spring; 2],
    /// When each foot last came down, and whether it was up last frame.
    planted: [f32; 4],
    was_up: [bool; 4],
}
impl Anim {
    pub fn new(p: &Profile, t: f32) -> Anim {
        Anim {
            t,
            look: 0.,
            base: V3::ZERO,
            vel: V3::ZERO,
            lag: Spring::new(60., 0.5),
            ant_x: Spring::new(p.ant_k, p.ant_zeta),
            ant_z: Spring::new(p.ant_k, p.ant_zeta),
            pod: [0, 1].map(|j| {
                let d = pod_detune(p, j);
                Spring::new(p.pod_k * (1. + d), p.pod_zeta * (1. - d * 0.8))
            }),
            sway: [0, 1].map(|j| {
                let d = pod_detune(p, j);
                Spring::new(p.pod_k * 0.55 * (1. - d), p.pod_zeta * (1. + d))
            }),
            planted: [-9.; 4],
            was_up: [false; 4],
        }
    }
    /// Moves the springs on by the sim's time since last frame (none while paused). `tb` is the
    /// torso's frame as drawn.
    pub fn tick(&mut self, p: &Profile, m: &Mech, time: f32, tb: &M4) {
        let dt = time - self.t;
        let look = m.view_yaw();
        let base = tb.apply(v3(p.ant_base[0], p.ant_base[1], p.ant_base[2]));
        if !(0.0..0.1).contains(&dt) || dt == 0. {
            // A new match, a pause or a hitch: start from rest here.
            if !(0.0..0.1).contains(&dt) {
                *self = Anim::new(p, time);
                self.look = look;
                self.base = base;
            }
            return;
        }
        self.t = time;
        for (i, f) in m.feet.iter().enumerate().take(m.geo.n_legs) {
            if self.was_up[i] && !f.lifted {
                self.planted[i] = time;
                // The pod over this foot takes the knock; the other only the body's share.
                let left = m.geo.legs()[i].hx > 0.;
                let (j, k) = (if left { 0 } else { 1 }, p.pod_step * pace(m).min(1.));
                self.pod[j].v -= k;
                // and rocks outward over the foot that landed.
                self.sway[j].v += k * 0.8;
            }
            self.was_up[i] = f.lifted;
        }
        // The arms trail a turn.
        let turn = wrap_angle(look - self.look) / dt;
        self.look = look;
        self.lag.step(dt, clamp(-turn * p.arm_lag, -0.35, 0.35));
        // The torso's jolt, in its own frame: sideways and fore-aft throw the antenna,
        // up and down throws the pods.
        let vel = (base - self.base) * (1. / dt);
        let acc = (vel - self.vel) * (1. / dt);
        self.base = base;
        self.vel = vel;
        let (s, c) = (look.sin(), look.cos());
        let (side, fore) = (acc.x * c - acc.z * s, acc.x * s + acc.z * c);
        let lim = |a: f32| clamp(a, -60., 60.);
        self.ant_x.v -= lim(fore) * p.ant_gain * dt;
        self.ant_z.v += lim(side) * p.ant_gain * dt;
        for j in 0..2 {
            let d = pod_detune(p, j);
            self.pod[j].v -= lim(acc.y) * p.pod_gain * (1. + d * 0.6) * dt;
            self.sway[j].v += lim(side) * p.pod_sway * (1. - d) * dt;
            self.pod[j].step(dt, 0.);
            self.sway[j].step(dt, 0.);
            self.pod[j].x = clamp(self.pod[j].x, -0.2, 0.12);
            self.sway[j].x = clamp(self.sway[j].x, -0.25, 0.25);
        }
        self.ant_x.step(dt, 0.);
        self.ant_z.step(dt, 0.);
        self.ant_x.x = clamp(self.ant_x.x, -0.6, 0.6);
        self.ant_z.x = clamp(self.ant_z.x, -0.6, 0.6);
    }
}
/// How far pod `j` is tuned from the middle: the left a little stiffer, the right a little
/// looser and not by the same amount, so their rhythms never line up.
fn pod_detune(p: &Profile, j: usize) -> f32 {
    if j == 0 {
        p.pod_spread
    } else {
        -p.pod_spread * 0.7
    }
}
fn wrap_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// How far along its pace a mech is walking, 0 standing to 1 flat out.
pub fn pace(m: &Mech) -> f32 {
    clamp(m.speed.abs() / m.max_speed.max(0.1), 0., 1.2)
}
/// An arm's swing now: against the leg on its own side.
pub fn arm_swing(p: &Profile, m: &Mech, side: f32) -> f32 {
    let legs = m.geo.legs();
    let Some(l) = legs.iter().find(|l| l.hx * side > 0.) else {
        return 0.;
    };
    -p.arm_swing * pace(m).min(1.) * (1. - m.jaunt) * (TAU * (m.cyc - l.ph)).sin()
}
/// How far through its swing a foot is (0 lifting, 1 landing), or None planted.
fn swing_u(m: &Mech, i: usize) -> Option<f32> {
    if !m.feet[i].lifted {
        return None;
    }
    let sw = swing_now(m, pace(m)).max(0.05);
    let u = (m.cyc - m.geo.legs()[i].ph).rem_euclid(1.) / sw;
    (u < 1.).then_some(u)
}
/// The body's walk now, on top of the sim's (drawn only).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    /// Up (metres); sideways, toward +x (metres), and the lean that goes with it (radians,
    /// about z); the torso's thrust forward (metres) and its nod (radians, forward).
    pub bob: f32,
    pub sway: f32,
    pub roll: f32,
    pub peck: f32,
    pub nod: f32,
    /// The shoulders' turn against the hips (radians, about y).
    pub yaw: f32,
}
/// The body's walk for where a mech is in its stride. It dips as each foot lands and rises
/// over the planted leg; it rocks over whichever foot is down; each step the torso thrusts
/// forward fast and eases back while the body catches up, as a bird's head does.
pub fn body(p: &Profile, m: &Mech) -> Body {
    // (at home it walks another way: `jaunt.rs`)
    // (and hopping isn't walking: `stompy_sim::hop`)
    let k = pace(m).min(1.2) * (1. - m.jaunt) * m.hop.walk;
    let legs = m.geo.legs();
    if k < 0.02 || m.air || legs.len() != 2 {
        return Body::default();
    }
    let (ph, side) = (legs[0].ph, legs[0].hx.signum());
    let sw = swing_now(m, pace(m));
    // Steps since the first foot last landed: a footfall at every whole and half.
    let since = m.cyc - ph - sw;
    let bob = -p.bob * k * (TAU * 2. * since).cos();
    // Over the first foot halfway through its stance, over the other half a stride later.
    let over = (TAU * (since - (1. - sw) * 0.5)).cos();
    let f = (2. * since).rem_euclid(1.);
    let thrust = if f < 0.22 {
        f / 0.22
    } else {
        1. - (f - 0.22) / 0.78
    };
    Body {
        bob,
        sway: p.sway * k * side * over,
        roll: -p.roll * k * side * over,
        peck: p.peck * k * (smooth(thrust) - 0.5),
        nod: p.nod * k * (smooth(thrust) - 0.5),
        // The shoulder over the planted foot swings back, the other forward.
        yaw: p.swagger * k * side * over,
    }
}
/// The digger's walk (drawn only, as the demigods'; the owner, 2026-12-03: "The digger needs to
/// bob and sway when it walks, like the other mechs do"): a stocky waddle. It dips as each foot
/// lands, rocks and leans over the planted one, nods into each step, and its shoulders turn a
/// little against its hips. At full walking pace; standing still, curled or in the air, none.
pub const DIG_BOB: f32 = 0.16;
pub const DIG_SWAY: f32 = 0.2;
pub const DIG_ROLL: f32 = 0.09;
pub const DIG_NOD: f32 = 0.06;
pub const DIG_SWAGGER: f32 = 0.08;
pub fn digger_body(d: &stompy_sim::digger::Digger) -> Body {
    use stompy_sim::digger::{Phase, SWING, WALK_MAX};
    let k = clamp(d.speed() / WALK_MAX, 0., 1.2) * clamp((d.open - 0.5) * 2., 0., 1.);
    if k < 0.02 || !d.feet_ok || d.phase != Phase::Rolling {
        return Body::default();
    }
    // Steps since its first foot (the +x one) last landed: a footfall at every whole and half.
    let since = d.cyc - SWING;
    let over = (TAU * (since - (1. - SWING) * 0.5)).cos();
    let f = (2. * since).rem_euclid(1.);
    let thrust = if f < 0.22 {
        f / 0.22
    } else {
        1. - (f - 0.22) / 0.78
    };
    Body {
        bob: -DIG_BOB * k * (TAU * 2. * since).cos(),
        sway: DIG_SWAY * k * over,
        roll: -DIG_ROLL * k * over,
        peck: 0.,
        nod: DIG_NOD * k * (smooth(thrust) - 0.5),
        yaw: DIG_SWAGGER * k * over,
    }
}
/// The body's walk as a matrix in its own frame (x across, y up, z ahead), and its inverse (to
/// take a planted foot, where it is, into the walking body's frame: the feet never move).
pub fn body_m(b: &Body) -> (M4, M4) {
    let m = M4::t(b.sway, b.bob, b.peck) * M4::rz(b.roll) * M4::rx(b.nod) * M4::ry(b.yaw);
    let inv = M4::ry(-b.yaw) * M4::rx(-b.nod) * M4::rz(-b.roll) * M4::t(-b.sway, -b.bob, -b.peck);
    (m, inv)
}
/// A knocked-down mech's pose, drawn: where its hips are and how they're turned, the torso's lean,
/// each foot, each arm. Hips: height as a share of the standing hip height, forward (metres),
/// leaned back and rolled (radians). Feet: [x, height, z] in the mech's ground frame (metres; legs
/// in order). Arms: the shoulder's swing, back positive (left, right).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownPose {
    pub hip_x: f32,
    pub hip_h: f32,
    pub hip_z: f32,
    /// The body's heading against the mech's (radians, about y).
    pub turn: f32,
    pub back: f32,
    pub roll: f32,
    pub lean: f32,
    pub feet: [[f32; 3]; 2],
    pub arms: [f32; 2],
}
impl DownPose {
    /// A weighted sum of poses, field by field (headings summed as they are: the get-up's keys
    /// all face straight ahead).
    fn sum(parts: &[(&DownPose, f32)]) -> DownPose {
        let f = |get: &dyn Fn(&DownPose) -> f32| parts.iter().map(|(p, w)| get(p) * w).sum::<f32>();
        DownPose {
            hip_x: f(&|p| p.hip_x),
            hip_h: f(&|p| p.hip_h),
            hip_z: f(&|p| p.hip_z),
            turn: f(&|p| p.turn),
            back: f(&|p| p.back),
            roll: f(&|p| p.roll),
            lean: f(&|p| p.lean),
            feet: [0, 1].map(|i| [0, 1, 2].map(|k| f(&|p| p.feet[i][k]))),
            arms: [f(&|p| p.arms[0]), f(&|p| p.arms[1])],
        }
    }
    fn lerp(a: &DownPose, b: &DownPose, t: f32) -> DownPose {
        let l = |x: f32, y: f32| x + (y - x) * t;
        DownPose {
            hip_x: l(a.hip_x, b.hip_x),
            hip_h: l(a.hip_h, b.hip_h),
            hip_z: l(a.hip_z, b.hip_z),
            turn: a.turn + wrap_angle(b.turn - a.turn) * t,
            back: l(a.back, b.back),
            roll: l(a.roll, b.roll),
            lean: l(a.lean, b.lean),
            feet: [0, 1].map(|i| [0, 1, 2].map(|k| l(a.feet[i][k], b.feet[i][k]))),
            arms: [l(a.arms[0], b.arms[0]), l(a.arms[1], b.arms[1])],
        }
    }
}
/// The get-up, a boxer's off the canvas, as poses along `p` (0 flat on its back, 1 standing):
/// lying with the legs out; sitting up, knees in, a fist planted behind; rolling onto a knee, a
/// fist pushing off the ground in front; up on one knee, a fist on the other; standing, hunched.
/// `hip` and `l` are the standing hip height and the leg's length; `fx` is a foot's rest x.
/// `prone`: it landed on its face, so it starts flat on its front and pushes up off its fists
/// onto a knee instead of sitting up.
fn getup_keys(hip: f32, l: f32, fx: f32, rest: [[f32; 3]; 2], prone: bool) -> [(f32, DownPose); 5] {
    let low = 0.14;
    let mut keys = [
        (
            0.,
            DownPose {
                hip_x: 0.,
                turn: 0.,
                hip_h: low,
                hip_z: 0.,
                back: 1.5,
                roll: 0.,
                lean: 0.,
                feet: [[fx, 0., 0.88 * l], [-fx, 0., 0.88 * l]],
                arms: [0.5, 0.4],
            },
        ),
        (
            0.3,
            DownPose {
                hip_x: 0.,
                turn: 0.,
                hip_h: low,
                hip_z: -0.1 * hip,
                back: 0.75,
                roll: 0.08,
                lean: 0.3,
                feet: [[fx, 0., 0.5 * l], [-fx * 1.2, 0., 0.55 * l]],
                arms: [-0.3, 1.15],
            },
        ),
        (
            0.55,
            DownPose {
                hip_x: 0.,
                turn: 0.,
                hip_h: 0.34,
                hip_z: 0.,
                back: -0.35,
                roll: 0.16,
                lean: 0.25,
                feet: [[fx, 0., 0.42 * l], [-fx * 0.8, 0., -0.34 * l]],
                arms: [-0.6, -1.05],
            },
        ),
        (
            KNEEL_P,
            DownPose {
                hip_x: 0.,
                turn: 0.,
                hip_h: 0.52,
                hip_z: 0.05 * hip,
                back: -0.25,
                roll: 0.,
                lean: 0.15,
                feet: [[fx, 0., 0.4 * l], [-fx, 0., -0.3 * l]],
                arms: [-0.75, -0.2],
            },
        ),
        (
            1.,
            DownPose {
                hip_x: 0.,
                turn: 0.,
                hip_h: 1.,
                hip_z: 0.,
                back: 0.,
                roll: 0.,
                lean: 0.,
                feet: rest,
                arms: [0., 0.],
            },
        ),
    ];
    if prone {
        keys[0].1 = DownPose {
            hip_x: 0.,
            turn: 0.,
            hip_h: low,
            hip_z: 0.,
            back: -1.45,
            roll: 0.,
            lean: 0.,
            feet: [[fx, 0., -0.88 * l], [-fx, 0., -0.88 * l]],
            arms: [-1.4, -1.2],
        };
        keys[1].1 = DownPose {
            hip_x: 0.,
            turn: 0.,
            hip_h: 0.24,
            hip_z: 0.,
            back: -0.95,
            roll: -0.06,
            lean: -0.15,
            feet: [[fx, 0., -0.55 * l], [-fx * 1.1, 0., -0.62 * l]],
            arms: [-0.85, -0.95],
        };
    }
    keys
}
/// A knocked-down mech's pose now, or None standing. Falling, it buckles and goes over on its
/// back, the legs shooting out and the arms flung; then the get-up along `p`.
/// `rag` is the ragdoll's pose and how far the get-up has taken over from it (0 to 1).
pub fn down_pose(m: &Mech, rag: Option<(DownPose, f32)>) -> Option<DownPose> {
    let d = m.down?;
    let g = &m.geo;
    let legs = g.legs();
    if legs.len() != 2 {
        return None;
    }
    let (l, fx) = (g.l1 + g.l2, legs[0].fx.abs());
    let rest = [[legs[0].fx, 0., legs[0].fz], [legs[1].fx, 0., legs[1].fz]];
    // Landed on its face (the ragdoll tipped forward): the push-up get-up.
    let prone = rag.is_some_and(|(f, _)| f.back < -0.3);
    let keys = getup_keys(g.hip, l, fx, rest, prone);
    // One smooth curve through all the poses (a Catmull-Rom spline), so the body never stops at
    // a pose on its way up; it starts and ends at rest.
    let at = |p: f32| {
        let n = keys.len();
        let p = p.clamp(0., 1.);
        let k = keys
            .iter()
            .rposition(|(q, _)| *q <= p)
            .unwrap_or(0)
            .min(n - 2);
        let (q0, a) = keys[k];
        let (q1, b) = keys[k + 1];
        let h = q1 - q0;
        let t = ((p - q0) / h).clamp(0., 1.);
        // Each key's slope (per unit of p): from its neighbours, flat at the ends.
        let slope = |i: usize| -> Vec<(&DownPose, f32)> {
            if i == 0 || i == n - 1 {
                vec![]
            } else {
                let w = 1. / (keys[i + 1].0 - keys[i - 1].0);
                vec![(&keys[i + 1].1, w), (&keys[i - 1].1, -w)]
            }
        };
        let (t2, t3) = (t * t, t * t * t);
        let (h00, h10, h01, h11) = (
            2. * t3 - 3. * t2 + 1.,
            t3 - 2. * t2 + t,
            -2. * t3 + 3. * t2,
            t3 - t2,
        );
        let mut parts = vec![(&a, h00), (&b, h01)];
        parts.extend(slope(k).into_iter().map(|(p, w)| (p, w * h10 * h)));
        parts.extend(slope(k + 1).into_iter().map(|(p, w)| (p, w * h11 * h)));
        DownPose::sum(&parts)
    };
    let mut keyed = at(d.p);
    // The ragdoll carries it from the blow until it has settled on its back; then the get-up's
    // poses take over, blended in.
    if let Some((f, w)) = rag {
        // It gets up facing the way it came to rest, turning to face ahead as it rises.
        keyed.turn = wrap_angle(f.turn) * (1. - smooth(d.p));
        return Some(DownPose::lerp(&f, &keyed, smooth(w.clamp(0., 1.))));
    }
    Some(match d.phase {
        DownPhase::Falling => {
            // Standing to flat: the knees go first, then it tips back faster and faster.
            let u = (d.t / DOWN_FALL).min(1.);
            let (stand, flat) = (keys[4].1, keys[0].1);
            let mut f = DownPose::lerp(&stand, &flat, smooth(u));
            f.hip_h = stand.hip_h + (flat.hip_h - stand.hip_h) * (u * 1.6).min(1.).powf(0.8);
            f.back = flat.back * u * u;
            f.arms = [-0.9 * smooth(u), -0.7 * smooth(u)];
            f
        }
        _ => keyed,
    })
}
/// How big the step's gestures are: full at a walk, still there for a shuffle or a turn.
fn step_k(m: &Mech) -> f32 {
    (pace(m) * 2.).clamp(0.5, 1.)
}
/// A foot's roll now: toes down as it leaves the ground, toes up as it comes in, flat planted.
pub fn foot_roll(p: &Profile, m: &Mech, i: usize) -> f32 {
    swing_u(m, i).map_or(0., |u| p.foot_roll * step_k(m) * (TAU * u).sin())
}
/// The toes now, as (curl, spread): curl in radians, under is positive; spread a multiple of
/// their resting splay. Lifting, the heel comes up and the toes stay on the ground; in the air
/// they curl under and close like a claw; before landing they open and reach; down, they
/// grip: spread wide and flat, then settle.
pub fn toe_pose(p: &Profile, m: &Mech, a: &Anim, i: usize, time: f32) -> (f32, f32) {
    let k = step_k(m);
    match swing_u(m, i) {
        Some(u) => {
            let close = smooth(u / 0.35);
            let open = smooth((u - 0.6) / 0.3);
            let curled = close * (1. - open);
            let peel = foot_roll(p, m, i) * (1. - smooth(u / 0.25));
            (
                k * (p.toe_curl * curled - p.toe_open * open) - peel,
                1. - p.toe_close * curled * k + 0.25 * open,
            )
        }
        None => {
            let t = time - a.planted[i];
            if !(0.0..1.).contains(&t) {
                return (0., 1.);
            }
            (
                -p.toe_open * k * (-t * 16.).exp(),
                1. + p.toe_grip * k * (-t * 7.).exp() * (t * 18.).cos().max(0.),
            )
        }
    }
}
/// How far back a gun sits now after a shot `frames` ago: a hard kick, then a slower return.
pub fn kick(p: &Profile, frames: u64, big: bool) -> f32 {
    let t = frames as f32 / 60.;
    let k = if t < 0.04 {
        t / 0.04
    } else if t < 0.3 {
        1. - smooth((t - 0.04) / 0.26)
    } else {
        0.
    };
    k * p.recoil * if big { 2. } else { 1. }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digger_bobs_and_sways_walking_and_its_feet_stay_put() {
        use stompy_sim::digger::{Digger, Phase, SWING, WALK_MAX};
        let mut d = Digger::new(v3(0., 0., 0.), 0.);
        (d.phase, d.feet_ok, d.open) = (Phase::Rolling, true, 1.);
        // Standing still, none.
        assert_eq!(digger_body(&d), Body::default());
        // Walking at its pace: lowest as each foot lands, highest between; over one foot, then
        // the other, a stride apart.
        d.vel = v3(0., 0., WALK_MAX);
        let at = |d: &mut Digger, c: f32| {
            d.cyc = c.rem_euclid(1.);
            digger_body(d)
        };
        let land = at(&mut d, SWING);
        let mid = at(&mut d, SWING + 0.25);
        assert!(land.bob < -0.1 && mid.bob > 0.1, "{} {}", land.bob, mid.bob);
        let (a, b) = (
            at(&mut d, SWING + (1. - SWING) * 0.5),
            at(&mut d, SWING + (1. - SWING) * 0.5 + 0.5),
        );
        assert!(a.sway > 0.15 && b.sway < -0.15, "{} {}", a.sway, b.sway);
        assert!(a.roll * a.sway < 0., "it leans over the planted foot");
        // Curled, none.
        d.open = 0.;
        assert_eq!(at(&mut d, SWING), Body::default());
        // Its feet are drawn where they are: the body's walk and its undoing cancel out.
        d.open = 1.;
        for k in 0..20 {
            let (m, inv) = body_m(&at(&mut d, k as f32 / 20.));
            let p = v3(0.85, -1.5, 0.6);
            assert!((m.apply(inv.apply(p)) - p).len() < 1e-4);
        }
    }
    /// The most the get-up's hips may change speed in a frame (m/s).
    const GETUP_JERK: f32 = 3.;
    #[test]
    fn a_kick_is_quick_out_and_home_by_a_third_of_a_second() {
        assert_eq!(kick(&BARRY, 0, false), 0.);
        // Out in under three frames (it peaks at 0.04 s), most of the way already at two.
        assert!(kick(&BARRY, 2, false) > 0.75 * BARRY.recoil);
        assert!(kick(&BARRY, 3, false) <= BARRY.recoil);
        assert!(kick(&BARRY, 10, false) < kick(&BARRY, 3, false));
        assert!(kick(&BARRY, 2, true) > kick(&BARRY, 2, false));
        assert_eq!(kick(&BARRY, 20, true), 0.);
    }
    #[test]
    fn skedaddle_bobs_and_rocks_like_a_bird_and_barry_does_not() {
        use stompy_sim::data::{Biome, Diff, TimeOfDay, Weather};
        use stompy_sim::state::start_free_play;
        let mut g = stompy_sim::Game::new(1);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            1,
            1,
            Ch::Jackal,
            Diff::Normal,
            true,
        );
        let m = &mut g.mechs[0];
        assert_eq!(body(&SKEDADDLE, m), Body::default(), "standing, still");
        m.speed = m.max_speed;
        let (mut lo, mut hi, mut left, mut right, mut fwd, mut back) =
            (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
        for i in 0..100 {
            m.cyc = i as f32 / 100.;
            let b = body(&SKEDADDLE, m);
            (lo, hi) = (lo.min(b.bob), hi.max(b.bob));
            (left, right) = (left.max(b.sway), right.min(b.sway));
            (fwd, back) = (fwd.max(b.peck), back.min(b.peck));
            // It leans the way it rocks.
            assert!(b.sway * b.roll <= 0.);
        }
        assert!(hi - lo > 0.4, "a bob: {lo}..{hi}");
        assert!(
            left > 0.25 && right < -0.25,
            "a sway both ways: {right}..{left}"
        );
        assert!(fwd > 0.15 && back < -0.15, "a peck: {back}..{fwd}");
        assert_eq!(body(&BARRY, m), Body::default(), "BARRY walks as before");
    }
    #[test]
    fn purple_puncher_swaggers_and_rolls_without_pecking() {
        use stompy_sim::data::{Biome, Diff, TimeOfDay, Weather};
        use stompy_sim::state::start_free_play;
        let mut g = stompy_sim::Game::new(1);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            1,
            1,
            Ch::Puncher,
            Diff::Normal,
            true,
        );
        let m = &mut g.mechs[0];
        m.speed = m.max_speed;
        let (mut turn, mut rock) = (0f32, 0f32);
        for i in 0..100 {
            m.cyc = i as f32 / 100.;
            let b = body(&PURPLE_PUNCHER, m);
            assert_eq!(b.peck, 0., "no peck");
            assert!(b.yaw * b.sway >= 0., "the shoulders turn with the roll");
            (turn, rock) = (turn.max(b.yaw.abs()), rock.max(b.sway.abs()));
        }
        assert!(turn > 0.1 && rock > 0.2, "{turn} {rock}");
    }
    #[test]
    fn the_get_up_moves_smoothly_under_a_steady_mash() {
        use stompy_sim::data::{Biome, Diff, TimeOfDay, Weather};
        use stompy_sim::state::start_free_play;
        let mut g = stompy_sim::Game::new(1);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            0,
            1,
            Ch::Kestrel,
            Diff::Normal,
            true,
        );
        stompy_sim::down::knock_down(&mut g, 0, [0., -1.]);
        let mut i = stompy_sim::Input::default();
        // Fall and land, then mash about six times a second until it's up.
        let (mut h, mut worst, mut f) = (Vec::new(), 0f32, 0);
        while g.mechs[0].down.is_some() && f < 900 {
            i.jets = f > 60 && (f / 5) % 2 == 0;
            stompy_sim::update::update(&mut g, &i, 1. / 60.);
            if let Some(p) = down_pose(&g.mechs[0], None) {
                if g.mechs[0].down.unwrap().phase != DownPhase::Falling {
                    h.push(p.hip_h * g.mechs[0].geo.hip);
                }
            }
            f += 1;
        }
        assert!(g.mechs[0].down.is_none(), "up");
        // How sharply the hips' speed changes, frame to frame (m/s per frame).
        for w in h.windows(3) {
            worst = worst.max(((w[2] - w[1]) - (w[1] - w[0])).abs() * 60.);
        }
        println!("worst change in the hips' speed: {worst:.3} m/s a frame");
        assert!(worst < GETUP_JERK, "a jerk of {worst} m/s in a frame");
    }
    #[test]
    fn the_pods_take_the_same_jolt_out_of_step() {
        let mut a = Anim::new(&BARRY, 0.);
        a.pod[0].v = -1.;
        a.pod[1].v = -1.;
        let (mut apart, mut most) = (0f32, 0f32);
        for _ in 0..40 {
            a.pod[0].step(1. / 60., 0.);
            a.pod[1].step(1. / 60., 0.);
            apart = apart.max((a.pod[0].x - a.pod[1].x).abs());
            most = most.max(a.pod[0].x.abs());
        }
        assert!(apart > 0.3 * most, "apart {apart}, most {most}");
    }
    #[test]
    fn toes_curl_in_the_air_reach_before_landing_and_lie_flat_down() {
        use stompy_sim::data::{Biome, Diff, TimeOfDay, Weather};
        use stompy_sim::state::start_free_play;
        let mut g = stompy_sim::Game::new(1);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            1,
            1,
            Ch::Kestrel,
            Diff::Normal,
            true,
        );
        let a = Anim::new(&BARRY, 0.);
        let m = &mut g.mechs[0];
        m.speed = m.max_speed;
        let (ph, sw) = (m.geo.legs()[0].ph, swing_now(m, 1.));
        m.feet[0].lifted = true;
        m.cyc = ph + sw * 0.45; // mid-swing
        let (curl, spread) = toe_pose(&BARRY, m, &a, 0, 5.);
        assert!(curl > 0.3 && spread < 0.9, "mid-air: {curl} {spread}");
        m.cyc = ph + sw * 0.95; // about to land
        let (curl, spread) = toe_pose(&BARRY, m, &a, 0, 5.);
        assert!(curl < 0. && spread > 1., "reaching: {curl} {spread}");
        m.feet[0].lifted = false; // down long since
        assert_eq!(toe_pose(&BARRY, m, &a, 0, 5.), (0., 1.));
    }
}
