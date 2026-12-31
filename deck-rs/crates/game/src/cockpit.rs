//! The cockpit: the demigod's own head, seen from inside, in 3D (docs/specs/05-cockpit.md).
//! Built in the view's own space (x to the left, y up, z ahead, metres from the eye: a
//! right-handed frame, so faces keep their winding) and drawn with the camera, so every kick, bob
//! and shake moves it with you. Drawing only.
//!
//! There is no pilot (docs/world.md), so nothing in here is an instrument for one. The machine
//! shows its state through its own workings: a six-blade iris that squints when it runs hot,
//! twists shut on a shutdown and flinches when hit, and between those makes its face (a glare, a
//! worried peak, a smug dome after a kill, a sleepy droop, a blink); heat coils under the eye that glow dull red to white and
//! steam when critical; two jet capacitors that fill with light; cracks across the eye as it is
//! hurt; and the maintenance tag the tiny robots tied on, swinging. BARRY's.
//!
//! Each demigod has its own head round the same workings (docs/specs/05-cockpit.md): PURPLE
//! PUNCHER looks out through a wide slit under a heavy brow that scowls, and a punching bag the
//! tiny robots hung for it swings outside. SKEDADDLE looks out through a bubble canopy, blinks
//! with a see-through third eyelid that flicks across sideways, and has lamps that jitter with
//! its nerves. SLOWPOKE looks out through a wide visor between two pillars, its blast shutters
//! rolling down slowly, a pendulum swinging outside. LONG LARRY looks out through a tall arch,
//! focuses with leaves that close in from the sides like a camera's, and when it zooms a scope
//! drops down in front of its eye. BIG TROUBLE looks out through a patched porthole under one
//! heavy lid, cocked, rude; its loose bolts rattle.
use crate::gl::{Gl, Mesh, Mode};
use crate::mesh::Builder;
use stompy_sim::data::{chassis, Ch, Sec};
use stompy_sim::math::*;
use stompy_sim::spring::Spring;
use stompy_sim::{Game, Mech};

const STEEL: [f32; 3] = [0.24, 0.26, 0.31];
const STEEL_DK: [f32; 3] = [0.13, 0.14, 0.17];
const STEEL_LT: [f32; 3] = [0.38, 0.41, 0.47];
const GLASS: [f32; 3] = [0.1, 0.14, 0.17];
const CHARGE: [f32; 3] = [0.45, 1., 0.85];

/// A window: a rounded rectangle (a superellipse) `w` wide and `h` tall either side of the middle,
/// `z` from the eye; `square` is how square its corners are (2 an oval, higher fills them).
#[derive(Clone, Copy, Debug)]
pub struct Win {
    pub w: f32,
    pub h: f32,
    pub z: f32,
    pub square: f32,
    /// How square the top half is: lower than `square` makes an arch.
    pub top: f32,
}
/// BARRY's porthole. Wide, so the battle shows (the owner, 2026-11-28: it was hard to see).
const BARRY_WIN: Win = Win {
    w: 0.95,
    h: 0.57,
    z: 1.0,
    square: 3.5,
    top: 3.5,
};
/// PURPLE PUNCHER's slit: as wide, its corners nearly square, the brow always a little down over
/// it. Kept big (the owner, 2026-11-29): about as much of the battle shows as through BARRY's.
const PUNCHER_WIN: Win = Win {
    w: 0.97,
    h: 0.5,
    z: 1.0,
    square: 7.,
    top: 7.,
};
/// SKEDADDLE's bubble canopy: round, big, its strut down the top middle.
const SKED_WIN: Win = Win {
    w: 1.0,
    h: 0.62,
    z: 1.0,
    square: 2.4,
    top: 2.4,
};
/// SLOWPOKE's visor: wide and square-cornered, between two pillars.
const SLOW_WIN: Win = Win {
    w: 1.0,
    h: 0.47,
    z: 1.0,
    square: 8.,
    top: 8.,
};
/// LONG LARRY's visor: an arch, square below and round above, taller than it is in its
/// outside's but widened so the battle shows.
const LARRY_WIN: Win = Win {
    w: 0.86,
    h: 0.53,
    z: 1.0,
    square: 9.,
    top: 2.2,
};
/// BIG TROUBLE's porthole: round, big, patched round the edges.
const TROUBLE_WIN: Win = Win {
    w: 0.93,
    h: 0.6,
    z: 1.0,
    square: 2.2,
    top: 2.2,
};
/// Where each head keeps its workings, in the view's space.
struct Layout {
    win: Win,
    /// The tag's (or the bag's) hook, outside the eyelid: it closes over it.
    hook: [f32; 3],
    /// How far the tag may swing in toward the eye before it would touch the eyelid.
    tag_in: f32,
    /// The heat coils: a row of fins across the bottom of the eye.
    coil_y: f32,
    coil_z: f32,
    /// The jet capacitors, either side of the coils.
    caps: [[f32; 3]; 2],
    /// Lamps that flicker with the head's nerves.
    lamps: &'static [[f32; 3]],
    /// What hangs outside swings on this spring: stiffness and damping.
    swing: [f32; 2],
    /// How long a blink takes, against BARRY's.
    blink_len: f32,
}
const BARRY: Layout = Layout {
    win: BARRY_WIN,
    hook: [0.14, 0.74, 1.26],
    tag_in: 0.15,
    coil_y: -0.5,
    coil_z: 0.93,
    caps: [[0.47, -0.47, 0.95], [-0.47, -0.47, 0.95]],
    lamps: &[],
    swing: [26., 0.1],
    blink_len: 1.,
};
const PUNCHER: Layout = Layout {
    win: PUNCHER_WIN,
    hook: [0.74, 0.5, 1.3],
    tag_in: 0.12,
    coil_y: -0.53,
    coil_z: 0.9,
    caps: [[0.5, -0.5, 0.92], [-0.5, -0.5, 0.92]],
    lamps: &[],
    swing: [26., 0.1],
    blink_len: 1.,
};
/// Where SKEDADDLE's strut ends, over the middle of the eye, its lamps across the tip.
const STRUT_END: f32 = 0.74;
const SKEDADDLE: Layout = Layout {
    win: SKED_WIN,
    hook: [-0.5, 0.66, 1.3],
    tag_in: 0.12,
    coil_y: -0.5,
    coil_z: 0.93,
    caps: [[0.47, -0.47, 0.95], [-0.47, -0.47, 0.95]],
    lamps: &[
        [0.075, SKED_WIN.h * STRUT_END - 0.01, 0.92],
        [0., SKED_WIN.h * STRUT_END - 0.03, 0.92],
        [-0.075, SKED_WIN.h * STRUT_END - 0.01, 0.92],
    ],
    swing: [26., 0.1],
    blink_len: 1.,
};
const SLOWPOKE: Layout = Layout {
    win: SLOW_WIN,
    hook: [0.5, 0.62, 1.3],
    tag_in: 0.1,
    coil_y: -0.53,
    coil_z: 0.9,
    caps: [[0.5, -0.5, 0.92], [-0.5, -0.5, 0.92]],
    lamps: &[],
    // A long pendulum: slow, and it keeps going.
    swing: [6., 0.1],
    // Its blink is a slow roll down and up.
    blink_len: 4.,
};
const TROUBLE: Layout = Layout {
    win: TROUBLE_WIN,
    hook: [0.46, 0.66, 1.3],
    tag_in: 0.12,
    coil_y: -0.5,
    coil_z: 0.93,
    caps: [[0.47, -0.47, 0.95], [-0.47, -0.47, 0.95]],
    lamps: &[],
    swing: [30., 0.12],
    blink_len: 1.,
};
const LARRY: Layout = Layout {
    win: LARRY_WIN,
    hook: [-0.42, 0.62, 1.3],
    tag_in: 0.12,
    coil_y: -0.55,
    coil_z: 0.93,
    caps: [[0.47, -0.52, 0.95], [-0.47, -0.52, 0.95]],
    lamps: &[],
    swing: [26., 0.1],
    blink_len: 1.,
};
/// The eyelids sit just behind the lip, so the frame covers their outer parts.
const IRIS_Z: f32 = 1.1;
/// The blades, round from the top: the way each one's edge faces (the normal pointing out of the
/// opening, in the view's x-left frame) when the iris is at rest.
const BLADES: [f32; 6] = [
    90f32.to_radians(),
    150f32.to_radians(),
    210f32.to_radians(),
    270f32.to_radians(),
    330f32.to_radians(),
    30f32.to_radians(),
];
/// Each blade's own stiffness, so they ripple rather than move as one.
const BLADE_K: [f32; 6] = [1., 0.86, 1.12, 0.94, 1.06, 0.9];
/// The blade that sticks when the head is hurt.
const STICKY: usize = 4;
/// How many fins the heat coils have.
const COILS: usize = 9;
const CAP_H: f32 = 0.12;

/// What the head shows, from the machine (or forced, for the tools' mockups).
#[derive(Clone, Copy)]
pub struct Reading {
    /// 0 cold to 1 at shutdown and past.
    pub heat: f32,
    /// The jets' charge, 0 to 1 (1 ready).
    pub fuel: f32,
    /// How much of the torso is left, 0 to 1.
    pub torso: f32,
    /// Shut down or dead: the iris twists shut and everything goes dark.
    pub off: bool,
    /// Knocked down: the iris clamps.
    pub down: bool,
}
impl Reading {
    pub fn of(m: &Mech) -> Reading {
        let t = Sec::T.i();
        Reading {
            heat: m.heat / 100.,
            fuel: m.fuel.clamp(0., 1.),
            torso: (m.hp[t] / m.max[t].max(1.)).clamp(0., 1.),
            off: !m.alive || m.shutdown,
            down: m.down.is_some(),
        }
    }
    /// The tools' mockups: 0 cool, 1 hot, 2 critical, 3 shut down, 4 hurt; 5 on are moods (and 11,
    /// 12 a blink), cool.
    pub fn pose(n: u8) -> Reading {
        let (heat, fuel, torso, off) = match n {
            1 => (0.72, 0.6, 1., false),
            2 => (0.96, 0.2, 0.8, false),
            3 => (1.02, 0., 0.7, true),
            4 => (0.4, 1., 0.18, false),
            _ => (0.15, 1., 1., false),
        };
        Reading {
            heat,
            fuel,
            torso,
            off,
            down: false,
        }
    }
}
/// What the iris is doing, besides the heat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Relaxed,
    /// Firing or zoomed in: a slight squint from the top. Subtle.
    Glare,
    /// A target locked: the iris tightens a touch, focusing. Subtle.
    Lock,
    /// Close to destroyed: the top blade pulls back and the upper pair close in, a peak that
    /// grows as the torso goes, the blades trembling. Strong.
    Worried,
    /// A beat after a kill: the bottom blades rise a little, an eye that smiles. Subtle.
    Pleased,
    /// Standing about: the top droops a little. Subtle.
    Sleepy,
    /// A big hit: the iris clamps in hard for a moment. Strong.
    Pain,
}
impl Mood {
    /// The tools' mockups, poses 5 on.
    pub fn pose(n: u8) -> Option<Mood> {
        Some(match n {
            5 => Mood::Glare,
            6 => Mood::Worried,
            7 => Mood::Pleased,
            8 => Mood::Sleepy,
            9 => Mood::Pain,
            10 => Mood::Lock,
            _ => return None,
        })
    }
}
/// The iris's shape: for each blade, round from the top, how open it is (`r`: 1 has its edge
/// touching the window's oval, 0 at the middle) and how far it has turned (`phi`, radians, from
/// its rest). The opening is what all six edges leave: a hexagon, always convex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iris {
    pub r: [f32; 6],
    pub phi: [f32; 6],
}
/// A face from: the top blade, the upper pair, the lower pair, the bottom blade (how open), the
/// upper pair turned toward level (a flatter roof), the lower pair
/// turned toward level (a flat keel).
fn shape(top: f32, upper: f32, lower: f32, bottom: f32, roof: f32, keel: f32) -> Iris {
    Iris {
        r: [top, upper, lower, bottom, lower, upper],
        phi: [0., -roof, keel, 0., -keel, roof],
    }
}
pub fn iris(m: Mood) -> Iris {
    match m {
        // The everyday faces are small shifts (the owner, 2026-11-28: subtle, except for pain
        // or being close to destroyed).
        Mood::Relaxed => shape(0.98, 1., 1., 1., 0., 0.),
        Mood::Lock => shape(0.94, 0.94, 0.97, 0.97, 0., 0.),
        Mood::Glare => shape(0.86, 0.9, 1., 0.97, 0.15, 0.),
        Mood::Pleased => shape(1., 1., 0.92, 0.86, 0., 0.15),
        Mood::Sleepy => shape(0.8, 0.9, 1., 1., 0.2, 0.),
        Mood::Worried => shape(1.1, 0.5, 0.88, 0.84, 0.3, 0.),
        Mood::Pain => shape(0.45, 0.5, 0.58, 0.5, 0.2, 0.15),
    }
}
/// How far the window reaches along direction `a`: a blade's edge at `r` 1 just touches it.
fn reach(a: f32) -> f32 {
    let n = v3(a.cos(), a.sin(), 0.);
    (0..64)
        .map(|i| oval(&BARRY_WIN, i as f32 / 64. * TAU, 1., 0.).dot(n))
        .fold(0., f32::max)
}
/// How near the middle of the eye a blade's edge may come outside a blink, so no face covers the
/// crosshair.
const CLEAR: f32 = 0.24;
/// The blades' edges for an iris: each one's facing and its distance from the middle.
pub fn edges(i: &Iris) -> [(f32, f32); 6] {
    std::array::from_fn(|k| {
        let a = BLADES[k] + i.phi[k];
        (a, i.r[k] * reach(a))
    })
}
/// What the face can see of the machine this frame, beyond the reading.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cue {
    /// Fired in the last moment, or zoomed in.
    pub attacking: bool,
    pub locked: bool,
    /// Seconds since the player's last kill (large if none).
    pub since_kill: f32,
    /// Seconds since anything was touched.
    pub idle: f32,
    /// A big hit just landed.
    pub struck: bool,
}
/// Below this much torso the machine is close to destroyed, and shows it.
const DYING: f32 = 0.35;
/// How close to destroyed, 0 (not yet) to 1 (nearly gone).
pub fn dying(torso: f32) -> f32 {
    smooth((DYING - torso) / (DYING - 0.05))
}
/// The mood, by priority: pain, then being close to destroyed (the strong ones), then a kill a
/// beat ago (the joke comes after the fact), a fight, a lock, standing about.
pub fn mood_for(r: &Reading, c: &Cue) -> Mood {
    if c.struck || r.down {
        Mood::Pain
    } else if r.torso < DYING {
        Mood::Worried
    } else if (0.5..3.5).contains(&c.since_kill) {
        Mood::Pleased
    } else if c.attacking {
        Mood::Glare
    } else if c.locked {
        Mood::Lock
    } else if c.idle > 8. {
        Mood::Sleepy
    } else {
        Mood::Relaxed
    }
}
/// How far the heat squints the eye, 0 to 0.22, as it climbs past 55.
pub fn squint(heat: f32) -> f32 {
    0.22 * smooth((heat - 0.55) / 0.42)
}
/// The iris for a reading and a mood: the mood's shape and the heat's squint over it (the top and
/// bottom blades most), every edge held `CLEAR` of the middle; twisted shut when the machine is
/// off.
pub fn iris_for(r: &Reading, m: Mood) -> Iris {
    if r.off {
        return Iris {
            r: [0.; 6],
            phi: [0.6; 6],
        };
    }
    let mut i = iris(m);
    if m == Mood::Worried {
        // The peak grows as the torso goes.
        let (rest, s) = (iris(Mood::Relaxed), dying(r.torso).max(0.15));
        for k in 0..6 {
            i.r[k] = rest.r[k] + (i.r[k] - rest.r[k]) * s;
            i.phi[k] = rest.phi[k] + (i.phi[k] - rest.phi[k]) * s;
        }
    }
    let q = squint(r.heat);
    for (k, w) in [1., 0.6, 0.4, 0.8, 0.4, 0.6].into_iter().enumerate() {
        let a = BLADES[k] + i.phi[k];
        i.r[k] = (i.r[k] * (1. - q * w)).max(CLEAR / reach(a));
    }
    i
}
/// PURPLE PUNCHER's eyelids: a heavy brow in two halves that meet over the middle, and a cheek
/// plate under it. For each half of the brow (0 the left, 1 the right) how high its edge is at the
/// middle (`inner`) and at the side (`outer`), and how high the cheek comes up (`cheek`, counted
/// from below): 1 is at the window's edge as seen from the eye, 0 the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brow {
    pub inner: [f32; 2],
    pub outer: [f32; 2],
    pub cheek: f32,
}
fn brow_shape(inner: f32, outer: f32, cheek: f32) -> Brow {
    Brow {
        inner: [inner; 2],
        outer: [outer; 2],
        cheek,
    }
}
pub fn brow(m: Mood) -> Brow {
    match m {
        // The everyday faces are small shifts, as BARRY's are. At rest the brow hangs a little
        // over the slit: it is never quite unbothered.
        Mood::Relaxed => brow_shape(0.8, 0.84, 1.),
        Mood::Lock => brow_shape(0.74, 0.78, 0.94),
        // A scowl: the middle comes down. Its favourite face, still subtle.
        Mood::Glare => brow_shape(0.62, 0.84, 0.96),
        // Smug: the brow lifts at the middle and the cheeks push up.
        Mood::Pleased => brow_shape(0.92, 0.78, 0.84),
        Mood::Sleepy => brow_shape(0.66, 0.66, 1.),
        // Close to destroyed: the middle goes up and the sides come right down. Strong.
        Mood::Worried => brow_shape(1.05, 0.38, 0.88),
        // A big hit: the brow slams down and the cheek comes up to meet it. Strong.
        Mood::Pain => brow_shape(0.5, 0.3, 0.5),
    }
}
/// The brow for a reading and a mood: the mood's shape and the heat's squint over it (the brow
/// coming down most), the middle held clear of the crosshair; slammed shut when off.
pub fn brow_for(r: &Reading, m: Mood) -> Brow {
    if r.off {
        return brow_shape(-0.12, -0.12, 0.02);
    }
    let mut b = brow(m);
    if m == Mood::Worried {
        let (rest, s) = (brow(Mood::Relaxed), dying(r.torso).max(0.15));
        for k in 0..2 {
            b.inner[k] = rest.inner[k] + (b.inner[k] - rest.inner[k]) * s;
            b.outer[k] = rest.outer[k] + (b.outer[k] - rest.outer[k]) * s;
        }
        b.cheek = rest.cheek + (b.cheek - rest.cheek) * s;
    }
    let (q, clear) = (squint(r.heat), CLEAR / PUNCHER_WIN.h);
    for k in 0..2 {
        b.inner[k] = (b.inner[k] * (1. - q)).max(clear);
        b.outer[k] *= 1. - q * 0.8;
    }
    b.cheek = (b.cheek * (1. - q * 0.5)).max(clear);
    b
}
/// SKEDADDLE's eyelids: two shutters from the sides (0 the left, 1 the right), each edge's place
/// at the top and the bottom of the eye: 1 at the window's side, 0 the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shutter {
    pub top: [f32; 2],
    pub bot: [f32; 2],
}
fn shutter_shape(top: f32, bot: f32) -> Shutter {
    Shutter {
        top: [top; 2],
        bot: [bot; 2],
    }
}
pub fn shutter(m: Mood) -> Shutter {
    match m {
        // The everyday faces are small shifts, as the others' are.
        Mood::Relaxed => shutter_shape(0.97, 0.97),
        Mood::Lock => shutter_shape(0.89, 0.89),
        // Narrowed at the top: a beady look.
        Mood::Glare => shutter_shape(0.8, 0.95),
        // Narrowed at the bottom: a beak's grin.
        Mood::Pleased => shutter_shape(0.95, 0.8),
        // Dozing, the third eyelid creeps across (`film`) as well.
        Mood::Sleepy => shutter_shape(0.86, 0.86),
        // Close to destroyed: the bottoms come right in, a peak. Strong.
        Mood::Worried => shutter_shape(1.05, 0.4),
        // A big hit: both shut in hard. Strong.
        Mood::Pain => shutter_shape(0.45, 0.45),
    }
}
/// How far the third eyelid creeps across for a mood (0 none, 1 right over): dozing, a little.
pub fn film(m: Mood) -> f32 {
    if m == Mood::Sleepy {
        0.3
    } else {
        0.
    }
}
/// The shutters for a reading and a mood: the mood's shape and the heat's squint over it, the
/// middle held clear of the crosshair; shut when off.
pub fn shutter_for(r: &Reading, m: Mood) -> Shutter {
    if r.off {
        return shutter_shape(-0.05, -0.05);
    }
    let mut s = shutter(m);
    if m == Mood::Worried {
        let (rest, k) = (shutter(Mood::Relaxed), dying(r.torso).max(0.15));
        for i in 0..2 {
            s.top[i] = rest.top[i] + (s.top[i] - rest.top[i]) * k;
            s.bot[i] = rest.bot[i] + (s.bot[i] - rest.bot[i]) * k;
        }
    }
    let (q, clear) = (squint(r.heat), CLEAR / SKED_WIN.w);
    for i in 0..2 {
        s.top[i] *= 1. - q;
        s.bot[i] *= 1. - q * 0.8;
        let mid = (s.top[i] + s.bot[i]) * 0.5;
        if mid < clear {
            s.top[i] += clear - mid;
            s.bot[i] += clear - mid;
        }
    }
    s
}
/// SLOWPOKE's eyelids: two roller shutters side by side over the top (0 the left, 1 the right),
/// how high each one's edge is (1 at the window's top as seen from the eye, 0 the middle), and a
/// blast plate up from below (`low`, counted from below).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub top: [f32; 2],
    pub low: f32,
}
pub fn blast(m: Mood) -> Blast {
    let b = |l: f32, r: f32, low: f32| Blast { top: [l, r], low };
    match m {
        // The everyday faces are small shifts: it has seen it all.
        Mood::Relaxed => b(0.92, 0.92, 1.),
        Mood::Lock => b(0.84, 0.84, 0.94),
        // Unimpressed: half-lidded.
        Mood::Glare => b(0.76, 0.76, 0.97),
        // A raised eyebrow: one shutter up, the other down a little.
        Mood::Pleased => b(1.02, 0.8, 0.95),
        // Dozing: both droop.
        Mood::Sleepy => b(0.74, 0.74, 1.),
        // Close to destroyed: the shutters up wide and the blast plate braced high. Strong.
        Mood::Worried => b(1.05, 1.05, 0.45),
        // A big hit: everything slams in. Strong.
        Mood::Pain => b(0.45, 0.45, 0.5),
    }
}
/// The shutters for a reading and a mood: the mood's shape and the heat's squint over it, held
/// clear of the crosshair; rolled shut when off.
pub fn blast_for(r: &Reading, m: Mood) -> Blast {
    if r.off {
        return Blast {
            top: [-0.06; 2],
            low: 0.04,
        };
    }
    let mut b = blast(m);
    if m == Mood::Worried {
        let (rest, k) = (blast(Mood::Relaxed), dying(r.torso).max(0.15));
        for i in 0..2 {
            b.top[i] = rest.top[i] + (b.top[i] - rest.top[i]) * k;
        }
        b.low = rest.low + (b.low - rest.low) * k;
    }
    let (q, clear) = (squint(r.heat), CLEAR / SLOW_WIN.h);
    for t in &mut b.top {
        *t = (*t * (1. - q)).max(clear);
    }
    b.low = (b.low * (1. - q * 0.5)).max(clear);
    b
}
/// BIG TROUBLE's eyelids: one heavy lid over the top, how high its edge is at the middle (`lift`:
/// 1 at the window's top as seen from the eye, 0 the middle) and how far it is cocked (`tilt`,
/// radians, its left side down), and a lower lid up from below (`low`, counted from below).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cocked {
    pub lift: f32,
    pub tilt: f32,
    pub low: f32,
}
pub fn cocked(m: Mood) -> Cocked {
    let c = |lift: f32, tilt: f32, low: f32| Cocked { lift, tilt, low };
    match m {
        // Even at rest the lid is cocked: it is never not rude. The everyday faces are small
        // shifts from there.
        Mood::Relaxed => c(0.74, 0.14, 1.),
        Mood::Lock => c(0.67, 0.17, 0.95),
        // A sneer: lower and more cocked.
        Mood::Glare => c(0.6, 0.24, 0.97),
        // Smug: level, high, the lower lid pushing up.
        Mood::Pleased => c(0.84, -0.04, 0.85),
        Mood::Sleepy => c(0.57, 0.08, 1.),
        // Close to destroyed: the lid flies up and cocks hard the other way, the lower lid
        // high. Strong.
        Mood::Worried => c(1.04, -0.3, 0.55),
        // A big hit: the lid slams down level and the lower lid meets it. Strong.
        Mood::Pain => c(0.48, 0., 0.5),
    }
}
/// The lid for a reading and a mood: the mood's shape and the heat's squint over it, held clear
/// of the crosshair; dropped shut when off.
pub fn cocked_for(r: &Reading, m: Mood) -> Cocked {
    if r.off {
        return Cocked {
            lift: -0.08,
            tilt: 0.05,
            low: 0.04,
        };
    }
    let mut c = cocked(m);
    if m == Mood::Worried {
        let (rest, k) = (cocked(Mood::Relaxed), dying(r.torso).max(0.15));
        c.lift = rest.lift + (c.lift - rest.lift) * k;
        c.tilt = rest.tilt + (c.tilt - rest.tilt) * k;
        c.low = rest.low + (c.low - rest.low) * k;
    }
    let (q, clear) = (squint(r.heat), CLEAR / TROUBLE_WIN.h);
    c.lift = (c.lift * (1. - q)).max(clear);
    c.low = (c.low * (1. - q * 0.5)).max(clear);
    c
}
/// LONG LARRY's eyelids: leaves from each side (0 the left, 1 the right), where the innermost
/// leaf's edge is (1 at the window's side, 0 the middle), and a hood down from the arch (1 up,
/// 0 the middle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    pub side: [f32; 2],
    pub hood: f32,
}
pub fn focus(m: Mood) -> Focus {
    let f = |l: f32, r: f32, hood: f32| Focus { side: [l, r], hood };
    match m {
        // The everyday faces are small shifts.
        Mood::Relaxed => f(0.96, 0.96, 1.),
        // A lock: the leaves come in, focusing.
        Mood::Lock => f(0.84, 0.84, 0.94),
        // Aiming: one side narrows, a squint down the sights.
        Mood::Glare => f(0.8, 0.94, 0.88),
        // Content: the hood comes down a little.
        Mood::Pleased => f(0.94, 0.94, 0.84),
        Mood::Sleepy => f(0.98, 0.98, 0.76),
        // Close to destroyed: the leaves close in to a narrow slot, trembling. Strong.
        Mood::Worried => f(0.42, 0.42, 1.04),
        // A big hit: everything clamps. Strong.
        Mood::Pain => f(0.5, 0.5, 0.5),
    }
}
/// The leaves and hood for a reading and a mood: the mood's shape and the heat's squint over
/// it, held clear of the crosshair; shut when off.
pub fn focus_for(r: &Reading, m: Mood) -> Focus {
    if r.off {
        return Focus {
            side: [-0.03; 2],
            hood: 0.3,
        };
    }
    let mut f = focus(m);
    if m == Mood::Worried {
        let (rest, k) = (focus(Mood::Relaxed), dying(r.torso).max(0.15));
        for i in 0..2 {
            f.side[i] = rest.side[i] + (f.side[i] - rest.side[i]) * k;
        }
        f.hood = rest.hood + (f.hood - rest.hood) * k;
    }
    let q = squint(r.heat);
    for v in &mut f.side {
        *v = (*v * (1. - q * 0.6)).max(CLEAR / LARRY_WIN.w);
    }
    f.hood = (f.hood * (1. - q)).max(CLEAR / LARRY_WIN.h);
    f
}
/// How jumpy the lamps are for a mood, 0 to 1.
pub fn nerves(m: Mood) -> f32 {
    match m {
        Mood::Sleepy => 0.05,
        Mood::Relaxed => 0.25,
        Mood::Pleased => 0.45,
        Mood::Lock => 0.65,
        Mood::Glare => 0.8,
        Mood::Worried | Mood::Pain => 1.,
    }
}
/// Whether lamp `k` is lit at `time` with `nerves`: each on its own stutter, faster and patchier
/// the jumpier the head.
pub fn lamp_on(k: usize, time: f32, nerves: f32) -> bool {
    let rate = (1.5 + 16. * nerves) * [1., 1.37, 0.83][k % 3];
    let tick = (time * rate).floor() + k as f32 * 17.;
    let h = (tick * 12.9898).sin() * 43758.547;
    h - h.floor() > 0.25 + 0.4 * nerves
}
/// The coils' colour for a heat: cold steel, then dull red, orange, and near white at shutdown.
/// The second value is whether they glow.
pub fn coil_colour(heat: f32) -> ([f32; 3], bool) {
    let ramp = [
        (0.35, [0.3, 0.07, 0.05]),
        (0.6, [0.75, 0.16, 0.06]),
        (0.8, [1., 0.45, 0.1]),
        (1., [1., 0.88, 0.55]),
    ];
    if heat < ramp[0].0 {
        return (STEEL_LT, false);
    }
    for w in ramp.windows(2) {
        let ((h0, c0), (h1, c1)) = (w[0], w[1]);
        if heat <= h1 {
            let t = (heat - h0) / (h1 - h0);
            return ([0, 1, 2].map(|k| c0[k] + (c1[k] - c0[k]) * t), true);
        }
    }
    (ramp[3].1, true)
}

/// What closes over the eye: each head's own.
enum Lid {
    /// BARRY's six-blade iris (one blade's mesh, drawn six times), on springs, a pair for each
    /// blade: how open, how turned.
    Iris {
        blade: Mesh,
        r: [Spring; 6],
        phi: [Spring; 6],
    },
    /// PURPLE PUNCHER's brow (each half its own mesh, and the knot where they meet) and cheek, on
    /// springs: each half's edge at the middle and at the side, and the cheek.
    Brow {
        plate: [Mesh; 2],
        knot: Mesh,
        cheek: Mesh,
        inner: [Spring; 2],
        outer: [Spring; 2],
        low: Spring,
    },
    /// SKEDADDLE's side shutters (each its own mesh) on quick springs, and the third eyelid.
    Shutter {
        side: [Mesh; 2],
        film: Mesh,
        top: [Spring; 2],
        bot: [Spring; 2],
        creep: Spring,
    },
    /// LONG LARRY's leaves (one mesh for each side, drawn `LEAVES` times) and hood, on springs.
    Focus {
        leaf: [Mesh; 2],
        hood: Mesh,
        side: [Spring; 2],
        top: Spring,
    },
    /// BIG TROUBLE's cocked lid and lower lid, on heavy springs.
    Cocked {
        lid: Mesh,
        under: Mesh,
        lift: Spring,
        tilt: Spring,
        low: Spring,
    },
    /// SLOWPOKE's roller shutters (each half its own mesh) and blast plate, on slow springs.
    Blast {
        roller: [Mesh; 2],
        plate: Mesh,
        top: [Spring; 2],
        low: Spring,
    },
}
/// LONG LARRY's leaves on each side, and the scope's ring: its inside and outside radius as seen
/// from the eye (zoomed in, the view is about 0.21 either side of the middle), and its depth.
const LEAVES: usize = 3;
const SCOPE: [f32; 3] = [0.165, 0.19, 0.7];
/// SLOWPOKE's shutter slats: how many, how tall each.
const SLATS: usize = 14;
const SLAT: f32 = 0.075;
/// Each brow half's own stiffness: heavy, and not quite together.
const BROW_K: [f32; 2] = [1., 0.88];
/// Each shutter's: quick, twitchy, not quite together.
const SHUT_K: [f32; 2] = [1., 0.9];
/// SKEDADDLE's lamps, lit and dark.
const LAMP: [f32; 3] = [1., 0.72, 0.2];
const LAMP_DK: [f32; 3] = [0.3, 0.22, 0.1];

pub struct Cockpit {
    ch: Ch,
    lay: &'static Layout,
    frame: Mesh,
    lid: Lid,
    coils: Mesh,
    fins: Mesh,
    caps: Mesh,
    fill: Mesh,
    puff: Mesh,
    cracks: [Mesh; 3],
    /// What hangs outside the eye: BARRY's tag, PURPLE PUNCHER's punching bag, SKEDADDLE's bell.
    tag: Mesh,
    /// One lamp, drawn at each of the layout's.
    lamp: Mesh,
    /// LONG LARRY's scope: its ring and bracket, and the dark round it; and how far down it is
    /// (0 up out of sight, 1 in front of the eye), on a spring.
    scope: Option<[Mesh; 2]>,
    drop: Spring,
    /// Loose bolts (one mesh, drawn at each place) and how hard they are rattling, 0 to 1.
    bolt: Mesh,
    loose: Vec<V3>,
    rattle: f32,
    swing_x: Spring,
    swing_z: Spring,
    torso_was: f32,
    hp_was: f32,
    kills_was: i32,
    kill_at: f32,
    fired_at: f32,
    busy_at: f32,
    /// A big hit holds the eye wide until then, and the flinch follows.
    struck_till: f32,
    blink_at: f32,
    blinks: u32,
    /// The head knocked about the eye by a wrecking ball: sideways and down, on loose springs.
    jolt: [Spring; 2],
    stagger_was: f32,
    /// A fist was out on its chain last frame.
    flail_was: bool,
    t: f32,
    eye: V3,
    vel: V3,
    /// Last frame's view axes: when the head turns or tips, the tag lags behind.
    dir: V3,
    up: V3,
}
/// A point of the window's edge at angle `a`, scaled by `k`, at depth `z`.
fn oval(w: &Win, a: f32, k: f32, z: f32) -> V3 {
    let (c, s) = (a.cos(), a.sin());
    let e = 2. / if s > 0. { w.top } else { w.square };
    v3(
        c.signum() * c.abs().powf(e) * w.w * k,
        s.signum() * s.abs().powf(e) * w.h * k,
        z,
    )
}
/// Where the ray from the window's middle at angle `a` meets a rectangle `x` by `y` (the frame's
/// outer edge, wider than the screen).
fn edge(a: f32, x: f32, y: f32, z: f32) -> V3 {
    let (c, s) = (a.cos(), a.sin());
    let t = (x / c.abs().max(1e-4)).min(y / s.abs().max(1e-4));
    v3(c * t, s * t, z)
}
/// A jagged crack across the eye: a walk from `from` in roughly direction `dir`, with branches.
fn crack(b: &mut Builder, from: V3, dir: f32, steps: usize, seed: f32, branch: bool) {
    let mut p = from;
    let mut a = dir;
    for i in 0..steps {
        let h = ((i as f32 + seed) * 12.9898).sin() * 43758.547;
        let r = h - h.floor();
        a += (r - 0.5) * 1.1;
        let len = 0.035 + r * 0.05;
        let q = p + v3(a.cos() * len, a.sin() * len, 0.);
        b.rod(p, q, 0.0045, 3, [0.82, 0.9, 0.95]);
        if branch && i % 3 == 1 {
            crack(
                b,
                q,
                a + if r > 0.5 { 0.9 } else { -0.9 },
                steps / 3,
                seed + 7.3,
                false,
            );
        }
        p = q;
    }
}
/// When the next blink comes, put off while a trigger is held or was just let go (`fired`): it's
/// never over a shot. One that has begun is finished.
fn hold_blink(at: f32, now: f32, fired: f32) -> f32 {
    if now < at && now - fired < 0.7 {
        at.max(now + 0.3)
    } else {
        at
    }
}
/// A blink, `t` seconds in: an aperture. It snaps shut in 0.05 s, holds, and opens in
/// 0.1 s; 0 outside it.
fn blink(t: f32) -> f32 {
    match t {
        t if (0.0..0.05).contains(&t) => t / 0.05,
        t if (0.05..0.08).contains(&t) => 1.,
        t if (0.08..0.18).contains(&t) => 1. - (t - 0.08) / 0.1,
        _ => 0.,
    }
}
/// The frame round the window: the lip (the edge has depth), a raised ring, faceted, and a dished
/// panel out past the screen's edge, curving round toward the eye; `bolts` bolts `bolt` across
/// round the ring.
fn frame(b: &mut Builder, w: &Win, bolts: usize, bolt: f32) {
    let n = 40;
    let away = v3(0., 0., 5.); // faces point back at the eye
    for i in 0..n {
        let (a0, a1) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        let (p0, p1) = (oval(w, a0, 1., w.z), oval(w, a1, 1., w.z));
        let (q0, q1) = (oval(w, a0, 1.05, w.z - 0.06), oval(w, a1, 1.05, w.z - 0.06));
        b.quad(p0, p1, q1, q0, STEEL_DK, away);
        let (r0, r1) = (oval(w, a0, 1.12, w.z - 0.08), oval(w, a1, 1.12, w.z - 0.08));
        b.quad(q0, q1, r1, r0, STEEL_LT, away);
        let (s0, s1) = (oval(w, a0, 1.2, w.z - 0.05), oval(w, a1, 1.2, w.z - 0.05));
        b.quad(r0, r1, s1, s0, STEEL, away);
        let (e0, e1) = (edge(a0, 2.2, 1.6, 0.55), edge(a1, 2.2, 1.6, 0.55));
        let shade = if i % 2 == 0 { STEEL } else { STEEL_DK };
        b.quad(s0, s1, e1, e0, shade, away);
    }
    for i in 0..bolts {
        let a = (i as f32 + 0.5) / bolts as f32 * TAU;
        let p = oval(w, a, 1.16, w.z - 0.085);
        b.sphere(M4::t(p.x, p.y, p.z) * M4::s1(bolt), STEEL_LT, 6, 3);
    }
}
/// Cracks across the eye, in three stages, as the torso is hurt: BARRY's, stretched to the window.
fn cracks(gl: &Gl, w: &Win) -> [Mesh; 3] {
    let mut b = Builder::default();
    let z = w.z - 0.015;
    let at = |x: f32, y: f32| v3(x * w.w / 0.95, y * w.h / 0.57, z);
    crack(&mut b, at(-0.55, -0.32), 2.2, 9, 1., true);
    let c1 = b.upload(gl);
    crack(&mut b, at(-0.55, -0.32), 1.2, 7, 3., true);
    crack(&mut b, at(0.62, -0.2), 0.4, 8, 5., true);
    let c2 = b.upload(gl);
    crack(&mut b, at(0.5, 0.3), -2.3, 10, 9., true);
    crack(&mut b, at(-0.1, 0.42), -1.3, 8, 11., true);
    let c3 = b.upload(gl);
    [c1, c2, c3]
}
/// One half of PURPLE PUNCHER's brow, its edge along x from the middle out to the side `s` (1 the
/// left, -1 the right), the plate above it: a slab of steel with a heavy rolled edge, a stripe of
/// the purple over it, a seam and bolts.
fn brow_plate(b: &mut Builder, s: f32, acc: [f32; 3]) {
    let away = v3(0., 0., 5.);
    let x = |v: f32| v * s;
    b.quad(
        v3(x(-0.1), 0., 0.),
        v3(x(1.5), 0., 0.),
        v3(x(1.5), 0.9, 0.),
        v3(x(-0.1), 0.9, 0.),
        STEEL,
        away,
    );
    b.bbox(
        M4::t(x(0.7), 0.035, -0.035),
        v3(1.62, 0.075, 0.075),
        0.02,
        1.,
        STEEL_LT,
    );
    b.bbox(
        M4::t(x(0.7), 0.1, -0.012),
        v3(1.62, 0.03, 0.02),
        0.006,
        1.,
        acc,
    );
    b.rod(
        v3(x(-0.1), 0.24, -0.006),
        v3(x(1.5), 0.24, -0.006),
        0.01,
        4,
        STEEL_DK,
    );
    for k in 0..4 {
        let bx = x(0.12 + 0.3 * k as f32);
        b.sphere(M4::t(bx, 0.17, -0.01) * M4::s1(0.03), STEEL_LT, 6, 3);
    }
}
/// The cheek: a plate up from below, its top edge rolled.
fn cheek_plate(b: &mut Builder) {
    b.quad(
        v3(-1.5, 0., 0.),
        v3(1.5, 0., 0.),
        v3(1.5, -0.9, 0.),
        v3(-1.5, -0.9, 0.),
        STEEL_DK,
        v3(0., 0., 5.),
    );
    b.bbox(
        M4::t(0., -0.025, -0.03),
        v3(3., 0.05, 0.06),
        0.015,
        1.,
        STEEL,
    );
}
/// The heat coils (a bracket and its fins), the capacitors (a cage, and the column of charge that
/// fills it) and a puff of steam, where the layout puts them.
fn workings(gl: &Gl, lay: &Layout) -> [Mesh; 5] {
    let mut b = Builder::default();
    let (cy, cz) = (lay.coil_y, lay.coil_z);
    b.bbox(
        M4::t(0., cy - 0.05, cz),
        v3(0.84, 0.04, 0.07),
        0.01,
        1.,
        STEEL_DK,
    );
    for x in [-0.43, 0.43] {
        b.bbox(
            M4::t(x, cy - 0.02, cz),
            v3(0.04, 0.1, 0.07),
            0.01,
            1.,
            STEEL,
        );
    }
    let coils = b.upload(gl);
    for i in 0..COILS {
        let x = -0.36 + 0.72 * i as f32 / (COILS - 1) as f32;
        b.bbox(M4::t(x, cy, cz), v3(0.022, 0.075, 0.05), 0.006, 1., [1.; 3]);
    }
    let fins = b.upload(gl);
    // The jet capacitors: a cage of thin bars between steel caps, its charge a column of light
    // inside (open, so the light shows), a dark core when empty.
    for c in lay.caps {
        let m = M4::t(c[0], c[1], c[2]);
        b.cyl(m * M4::s(0.03, CAP_H, 0.03), GLASS, 6, 1.);
        for k in 0..5 {
            let a = k as f32 / 5. * TAU;
            let (x, z) = (a.cos() * 0.036, a.sin() * 0.036);
            let (lo, hi) = (
                m.apply(v3(x, -CAP_H * 0.5, z)),
                m.apply(v3(x, CAP_H * 0.5, z)),
            );
            b.rod(lo, hi, 0.008, 4, STEEL_LT);
        }
        for y in [CAP_H * 0.5 + 0.012, -CAP_H * 0.5 - 0.012] {
            b.cyl(
                m * M4::t(0., y, 0.) * M4::s(0.085, 0.024, 0.085),
                STEEL_LT,
                10,
                1.,
            );
        }
    }
    let caps = b.upload(gl);
    b.cyl(
        M4::t(0., 0.5, 0.) * M4::s(0.058, 1., 0.058),
        [1.; 3],
        10,
        1.,
    );
    let fill = b.upload(gl);
    // Steam: a soft lump.
    b.lump(M4::ID, [1.; 3], 1, 0.25, 5.);
    let puff = b.upload(gl);
    [coils, fins, caps, fill, puff]
}
impl Lid {
    /// Straight to the face's shape, no springing (a fresh start, a mockup).
    fn snap(&mut self, rd: &Reading, mood: Mood) {
        let set = |sp: &mut Spring, to: f32| {
            sp.x = to;
            sp.v = 0.;
        };
        match self {
            Lid::Iris { r, phi, .. } => {
                let i = iris_for(rd, mood);
                for (sp, to) in r.iter_mut().zip(i.r).chain(phi.iter_mut().zip(i.phi)) {
                    set(sp, to);
                }
            }
            Lid::Brow {
                inner, outer, low, ..
            } => {
                let b = brow_for(rd, mood);
                for (sp, to) in inner
                    .iter_mut()
                    .zip(b.inner)
                    .chain(outer.iter_mut().zip(b.outer))
                {
                    set(sp, to);
                }
                set(low, b.cheek);
            }
            Lid::Shutter {
                top, bot, creep, ..
            } => {
                let s = shutter_for(rd, mood);
                for (sp, to) in top.iter_mut().zip(s.top).chain(bot.iter_mut().zip(s.bot)) {
                    set(sp, to);
                }
                set(creep, if rd.off { 0. } else { film(mood) });
            }
            Lid::Cocked {
                lift, tilt, low, ..
            } => {
                let c = cocked_for(rd, mood);
                set(lift, c.lift);
                set(tilt, c.tilt);
                set(low, c.low);
            }
            Lid::Focus { side, top, .. } => {
                let f = focus_for(rd, mood);
                for (sp, to) in side.iter_mut().zip(f.side) {
                    set(sp, to);
                }
                set(top, f.hood);
            }
            Lid::Blast { top, low, .. } => {
                let b = blast_for(rd, mood);
                for (sp, to) in top.iter_mut().zip(b.top) {
                    set(sp, to);
                }
                set(low, b.low);
            }
        }
    }
    /// Toward the face's shape. Hurt, one blade (one end of the brow) sticks and twitches; close
    /// to destroyed, it all trembles; a small hit (`flinch`) jumps it a little.
    fn step(&mut self, dt: f32, rd: &Reading, mood: Mood, time: f32, flinch: bool) {
        let hurt = rd.torso < 0.5 && !rd.off;
        let tremble = |k: usize| {
            if mood == Mood::Worried {
                0.04 * dying(rd.torso) * (time * 9. + k as f32 * 1.7).sin()
            } else {
                0.
            }
        };
        let twitch = 0.05 * ((time * 11.).sin() * (time * 3.7).sin()).max(0.);
        match self {
            Lid::Iris { r, phi, .. } => {
                let mut to = iris_for(rd, mood);
                if hurt {
                    to.r[STICKY] -= twitch;
                    r[STICKY].tune(60., 0.4);
                } else {
                    r[STICKY].tune(220. * BLADE_K[STICKY], 0.7);
                }
                for k in 0..6 {
                    r[k].step(dt, to.r[k] + tremble(k));
                    phi[k].step(dt, to.phi[k]);
                }
                if flinch {
                    r.iter_mut().for_each(|sp| sp.kick(-2.));
                }
                for sp in r.iter_mut() {
                    sp.x = sp.x.clamp(0., 1.2);
                }
            }
            Lid::Brow {
                inner, outer, low, ..
            } => {
                let mut to = brow_for(rd, mood);
                // The right half's side sticks and drops in twitches.
                if hurt {
                    to.outer[1] -= twitch * 2.;
                    outer[1].tune(50., 0.35);
                } else {
                    outer[1].tune(160. * BROW_K[1], 0.75);
                }
                for k in 0..2 {
                    inner[k].step(dt, to.inner[k] + tremble(k));
                    outer[k].step(dt, to.outer[k] + tremble(k + 2));
                }
                low.step(dt, to.cheek + tremble(4));
                if flinch {
                    inner.iter_mut().for_each(|sp| sp.kick(-1.5));
                    low.kick(-1.);
                }
                for sp in inner.iter_mut().chain(outer.iter_mut()) {
                    sp.x = sp.x.clamp(-0.2, 1.2);
                }
                low.x = low.x.clamp(0., 1.2);
            }
            Lid::Shutter {
                top, bot, creep, ..
            } => {
                let mut to = shutter_for(rd, mood);
                // The right shutter's foot sticks and jerks.
                if hurt {
                    to.bot[1] -= twitch * 2.;
                    bot[1].tune(70., 0.3);
                } else {
                    bot[1].tune(300. * SHUT_K[1], 0.55);
                }
                for k in 0..2 {
                    top[k].step(dt, to.top[k] + tremble(k));
                    bot[k].step(dt, to.bot[k] + tremble(k + 2));
                }
                // Dozing, the third eyelid creeps in and drifts.
                let f = if rd.off { 0. } else { film(mood) };
                creep.step(dt, f * (1. + 0.15 * (time * 0.7).sin()));
                if flinch {
                    top.iter_mut().for_each(|sp| sp.kick(-2.));
                    bot.iter_mut().for_each(|sp| sp.kick(-2.));
                }
                for sp in top.iter_mut().chain(bot.iter_mut()) {
                    sp.x = sp.x.clamp(-0.2, 1.2);
                }
            }
            Lid::Cocked {
                lift, tilt, low, ..
            } => {
                let mut to = cocked_for(rd, mood);
                // Hurt, the lid's hinge catches: it sags at a slant and jerks.
                if hurt {
                    to.tilt += twitch * 2.;
                    tilt.tune(40., 0.3);
                } else {
                    tilt.tune(120., 0.6);
                }
                lift.step(dt, to.lift + tremble(0));
                tilt.step(dt, to.tilt + tremble(1) * 0.5);
                low.step(dt, to.low + tremble(2));
                if flinch {
                    lift.kick(-1.5);
                    tilt.kick(1.);
                }
                lift.x = lift.x.clamp(-0.2, 1.2);
                tilt.x = tilt.x.clamp(-0.5, 0.5);
                low.x = low.x.clamp(0., 1.2);
            }
            Lid::Focus { side, top, .. } => {
                let mut to = focus_for(rd, mood);
                // The right leaves' track catches, and they jerk.
                if hurt {
                    to.side[1] -= twitch * 2.;
                    side[1].tune(80., 0.3);
                } else {
                    side[1].tune(260., 0.8);
                }
                for k in 0..2 {
                    side[k].step(dt, to.side[k] + tremble(k));
                }
                top.step(dt, to.hood + tremble(2));
                if flinch {
                    side.iter_mut().for_each(|sp| sp.kick(-1.5));
                }
                for sp in side.iter_mut() {
                    sp.x = sp.x.clamp(-0.2, 1.2);
                }
                top.x = top.x.clamp(0., 1.2);
            }
            Lid::Blast { top, low, .. } => {
                let mut to = blast_for(rd, mood);
                // The right shutter's roller catches, and it drops in jerks.
                if hurt {
                    to.top[1] -= twitch * 2.;
                    top[1].tune(30., 0.3);
                } else {
                    top[1].tune(50., 0.9);
                }
                for k in 0..2 {
                    top[k].step(dt, to.top[k] + tremble(k));
                }
                low.step(dt, to.low + tremble(2));
                if flinch {
                    top.iter_mut().for_each(|sp| sp.kick(-0.8));
                }
                for sp in top.iter_mut() {
                    sp.x = sp.x.clamp(-0.2, 1.2);
                }
                low.x = low.x.clamp(0., 1.2);
            }
        }
    }
    /// Draws it, `shut(n)` how far blink has closed part `n` (a blade; a brow half, 2 the cheek).
    fn draw(&self, gl: &mut Gl, view: &M4, w: &Win, shut: impl Fn(usize) -> f32) {
        match self {
            Lid::Iris { blade, r, phi } => {
                // Each blade's edge on its line, every blade sliding along it as it closes. A
                // blink twists the iris shut to a point and open again, the blades a moment apart.
                let now = Iris {
                    r: std::array::from_fn(|n| r[n].x * (1. - shut(n))),
                    phi: std::array::from_fn(|n| phi[n].x + 0.6 * shut(n)),
                };
                for (a, d) in edges(&now) {
                    let n = v3(a.cos(), a.sin(), 0.);
                    let at = *view
                        * M4::t(n.x * d, n.y * d, IRIS_Z)
                        * M4::rz(a - std::f32::consts::FRAC_PI_2)
                        * M4::t(0.4 * (1. - d / reach(a)), 0., 0.);
                    gl.draw_plain(blade, &at);
                }
            }
            Lid::Brow {
                plate,
                knot,
                cheek,
                inner,
                outer,
                low,
            } => {
                // From the eye's units (1 the window's edge) to the plates' depth.
                let k = IRIS_Z / w.z;
                let (hh, ww) = (w.h * k, w.w * k);
                // A blink is a brow slam: it comes down most of the way and the cheek meets it.
                let cy = -low.x * hh;
                let mid = (inner[0].x + inner[1].x) * 0.5 * hh;
                let meet = cy + (mid - cy) * 0.3;
                let ch = cy + (meet - 0.02 - cy) * shut(2);
                let mut knot_y = f32::MAX;
                for (s, side) in [(1f32, 0), (-1., 1)] {
                    let f = shut(side);
                    let yi = inner[side].x * hh;
                    let yo = outer[side].x * hh;
                    let (yi, yo) = (yi + (meet - yi) * f, yo + (meet - yo) * f);
                    knot_y = knot_y.min(yi);
                    let at = *view
                        * M4::t(0., yi, IRIS_Z + 0.006 * side as f32)
                        * M4::rz(s * (yo - yi).atan2(ww));
                    gl.draw_plain(&plate[side], &at);
                }
                gl.draw_plain(knot, &(*view * M4::t(0., knot_y + 0.035, IRIS_Z - 0.05)));
                gl.draw_plain(cheek, &(*view * M4::t(0., ch, IRIS_Z + 0.02)));
            }
            Lid::Shutter {
                side,
                film,
                top,
                bot,
                creep,
            } => {
                let k = IRIS_Z / w.z;
                let (hh, ww) = (w.h * k, w.w * k);
                for (s, i) in [(1f32, 0), (-1., 1)] {
                    let (xt, xb) = (top[i].x * ww, bot[i].x * ww);
                    let at = *view
                        * M4::t(s * (xt + xb) * 0.5, 0., IRIS_Z + 0.006 * i as f32)
                        * M4::rz(-(s * (xt - xb)).atan2(2. * hh));
                    gl.draw_plain(&side[i], &at);
                }
                // The third eyelid: see-through, it flicks across from the left and back for a
                // blink, and creeps in when dozing.
                let across = shut(0).max(creep.x);
                if across > 0.01 {
                    let x = ww * 1.05 - (2.1 * ww) * across;
                    gl.dither(0.5);
                    gl.draw_plain(film, &(*view * M4::t(x, 0., IRIS_Z - 0.02)));
                    gl.dither(1.);
                }
            }
            Lid::Cocked {
                lid,
                under,
                lift,
                tilt,
                low,
            } => {
                // A blink drops the lid onto the lower lid, levelling as it falls, and back.
                let k = IRIS_Z / w.z;
                let hh = w.h * k;
                let f = shut(0);
                let floor = -low.x * hh;
                let y = lift.x * hh;
                let y = y + (floor - 0.02 - y) * f;
                let at = *view * M4::t(0., y, IRIS_Z) * M4::rz(tilt.x * (1. - f));
                gl.draw_plain(lid, &at);
                gl.draw_plain(under, &(*view * M4::t(0., floor, IRIS_Z + 0.02)));
            }
            Lid::Focus {
                leaf,
                hood,
                side,
                top,
            } => {
                // The leaves of a side telescope out to its edge, the innermost in front. A blink
                // snaps them all to the middle and back, a camera's shutter.
                let k = IRIS_Z / w.z;
                let (hh, ww) = (w.h * k, w.w * k);
                for (s, i) in [(1f32, 0), (-1., 1)] {
                    let e = side[i].x * (1. - shut(i)) * ww;
                    for j in 0..LEAVES {
                        let f = (j + 1) as f32 / LEAVES as f32;
                        let x = ww * 1.1 + (e - ww * 1.1) * f;
                        let z = IRIS_Z + 0.012 * (LEAVES - 1 - j) as f32 + 0.004 * i as f32;
                        gl.draw_plain(&leaf[i], &(*view * M4::t(s * x, 0., z)));
                    }
                }
                gl.draw_plain(hood, &(*view * M4::t(0., top.x * hh, IRIS_Z + 0.04)));
            }
            Lid::Blast {
                roller,
                plate,
                top,
                low,
            } => {
                // A blink rolls both shutters right down to the plate, slowly, and back up.
                let k = IRIS_Z / w.z;
                let hh = w.h * k;
                let floor = -low.x * hh;
                for (i, r) in roller.iter().enumerate() {
                    let y = top[i].x * hh;
                    let y = y + (floor - 0.02 - y) * shut(i);
                    let at = *view * M4::t(0., y, IRIS_Z + 0.006 * i as f32);
                    gl.draw_plain(r, &at);
                }
                gl.draw_plain(plate, &(*view * M4::t(0., floor, IRIS_Z + 0.02)));
            }
        }
    }
}
impl Cockpit {
    /// The head for a chassis.
    pub fn new(gl: &Gl, ch: Ch) -> Cockpit {
        match ch {
            Ch::Kestrel => Cockpit::barry(gl),
            Ch::Puncher => Cockpit::puncher(gl),
            Ch::Jackal => Cockpit::skedaddle(gl),
            Ch::Warden => Cockpit::slowpoke(gl),
            Ch::Sniper1 => Cockpit::larry(gl),
            Ch::Light1 => Cockpit::trouble(gl),
            // (a stand-in: docs/specs/32-oride.md)
            Ch::Hopper => Cockpit::lent(gl, ch),
        }
    }
    /// BARRY's head, on somebody else.
    fn lent(gl: &Gl, ch: Ch) -> Cockpit {
        Cockpit {
            ch,
            ..Cockpit::barry(gl)
        }
    }
    /// Whose head it is.
    pub fn ch(&self) -> Ch {
        self.ch
    }
    fn with(gl: &Gl, ch: Ch, lay: &'static Layout, frame: Mesh, lid: Lid, tag: Mesh) -> Cockpit {
        let [coils, fins, caps, fill, puff] = workings(gl, lay);
        let mut b = Builder::default();
        b.sphere(M4::s(0.032, 0.032, 0.02), [1.; 3], 8, 4);
        let lamp = b.upload(gl);
        // A hex bolt head facing the eye, on a washer.
        b.cyl(
            M4::rx(std::f32::consts::FRAC_PI_2) * M4::s(0.06, 0.012, 0.06),
            STEEL_DK,
            10,
            1.,
        );
        b.cyl(
            M4::t(0., 0., -0.014) * M4::rx(std::f32::consts::FRAC_PI_2) * M4::s(0.042, 0.02, 0.042),
            STEEL_LT,
            6,
            1.,
        );
        let bolt = b.upload(gl);
        Cockpit {
            ch,
            lay,
            frame,
            lid,
            coils,
            fins,
            caps,
            fill,
            puff,
            cracks: cracks(gl, &lay.win),
            tag,
            lamp,
            scope: None,
            drop: Spring::new(110., 0.4),
            bolt,
            loose: Vec::new(),
            rattle: 0.,
            swing_x: Spring::new(lay.swing[0], lay.swing[1]),
            swing_z: Spring::new(lay.swing[0], lay.swing[1]),
            torso_was: 1.,
            hp_was: 1.,
            kills_was: 0,
            kill_at: -100.,
            fired_at: -100.,
            busy_at: 0.,
            struck_till: -1.,
            blink_at: 3.,
            blinks: 0,
            jolt: [Spring::new(70., 0.25), Spring::new(90., 0.3)],
            stagger_was: 0.,
            flail_was: false,
            t: -1.,
            eye: V3::ZERO,
            vel: V3::ZERO,
            dir: v3(0., 0., 1.),
            up: v3(0., 1., 0.),
        }
    }
    /// BARRY's head: a porthole and a six-blade iris.
    fn barry(gl: &Gl) -> Cockpit {
        let mut b = Builder::default();
        frame(&mut b, &BARRY_WIN, 24, 0.026);
        let frame = b.upload(gl);

        // An iris blade: a plate with its edge along x, reaching out along y, tipped a little in
        // depth along its length so six of them overlap each other round the circle, each over
        // the next, as an iris's do. A rolled edge, a rib, and the pin it turns on.
        let tip = |x: f32| v3(x, 0., x * 0.05);
        let at = |x: f32, y: f32| tip(x) + v3(0., y, 0.);
        b.quad(
            at(-1.7, 0.),
            at(1.7, 0.),
            at(1.7, 1.3),
            at(-1.7, 1.3),
            STEEL,
            v3(0., 0., 5.),
        );
        b.rod(tip(-1.7), tip(1.7), 0.012, 5, STEEL_LT);
        b.rod(
            at(-0.9, 0.16) - v3(0., 0., 0.01),
            at(0.5, 0.16) - v3(0., 0., 0.01),
            0.012,
            4,
            STEEL_DK,
        );
        b.sphere(
            M4::t(-0.62, 0.62, -0.62 * 0.05 - 0.02) * M4::s1(0.035),
            STEEL_LT,
            6,
            3,
        );
        let blade = b.upload(gl);

        // The tag: six links of chain down from the hook, then the plate, in the accent.
        let acc = chassis(Ch::Kestrel).acc;
        let dk = [acc[0] * 0.5, acc[1] * 0.5, acc[2] * 0.5];
        for k in 0..6 {
            let y = -0.025 - k as f32 * 0.045;
            let m = M4::t(0., y, 0.) * M4::ry(k as f32 * 1.57);
            b.bbox(m, v3(0.012, 0.04, 0.02), 0.003, 1., STEEL_LT);
        }
        b.bbox(M4::t(0., -0.33, 0.), v3(0.075, 0.1, 0.008), 0.008, 1., acc);
        b.bbox(
            M4::t(0., -0.315, -0.006),
            v3(0.05, 0.008, 0.004),
            0.002,
            1.,
            dk,
        );
        b.bbox(
            M4::t(0., -0.34, -0.006),
            v3(0.04, 0.008, 0.004),
            0.002,
            1.,
            dk,
        );
        let tag = b.upload(gl);
        let lid = Lid::Iris {
            blade,
            r: BLADE_K.map(|k| Spring::new(220. * k, 0.7)),
            phi: BLADE_K.map(|k| Spring::new(140. * k, 0.7)),
        };
        Cockpit::with(gl, Ch::Kestrel, &BARRY, frame, lid, tag)
    }
    /// PURPLE PUNCHER's head: a wide slit under a heavy brow that scowls, a cheek plate under
    /// it, and a punching bag outside.
    fn puncher(gl: &Gl) -> Cockpit {
        let w = &PUNCHER_WIN;
        let acc = chassis(Ch::Puncher).acc;
        let mut b = Builder::default();
        frame(&mut b, w, 16, 0.04);
        let frame = b.upload(gl);
        brow_plate(&mut b, 1., acc);
        let left = b.upload(gl);
        brow_plate(&mut b, -1., acc);
        let right = b.upload(gl);
        // The knot where the halves meet: a bolt-head in the purple, turned to a diamond.
        b.bbox(
            M4::rz(std::f32::consts::FRAC_PI_4),
            v3(0.06, 0.06, 0.04),
            0.012,
            1.,
            acc,
        );
        let knot = b.upload(gl);
        cheek_plate(&mut b);
        let cheek = b.upload(gl);

        // The punching bag the tiny robots hung for it: three links down from the hook, a strap,
        // and the bag, red leather with steel bands.
        let leather = [0.5, 0.13, 0.12];
        for k in 0..3 {
            let y = -0.025 - k as f32 * 0.04;
            let m = M4::t(0., y, 0.) * M4::ry(k as f32 * 1.57);
            b.bbox(m, v3(0.01, 0.035, 0.018), 0.003, 1., STEEL_LT);
        }
        let cyl = |b: &mut Builder, y: f32, d: f32, h: f32, col: [f32; 3]| {
            b.cyl(M4::t(0., y, 0.) * M4::s(d, h, d), col, 10, 1.);
        };
        cyl(&mut b, -0.14, 0.035, 0.025, STEEL_LT);
        cyl(&mut b, -0.24, 0.08, 0.17, leather);
        cyl(&mut b, -0.335, 0.07, 0.02, leather.map(|c| c * 0.7));
        for y in [-0.185, -0.29] {
            cyl(&mut b, y, 0.085, 0.015, STEEL_LT);
        }
        let tag = b.upload(gl);
        let lid = Lid::Brow {
            plate: [left, right],
            knot,
            cheek,
            inner: BROW_K.map(|k| Spring::new(160. * k, 0.75)),
            outer: BROW_K.map(|k| Spring::new(160. * k, 0.75)),
            low: Spring::new(120., 0.8),
        };
        Cockpit::with(gl, Ch::Puncher, &PUNCHER, frame, lid, tag)
    }

    /// SKEDADDLE's head: a bubble canopy with a strut down the top middle and lamps on its tip,
    /// side shutters, a see-through third eyelid, and a bell outside.
    fn skedaddle(gl: &Gl) -> Cockpit {
        let w = &SKED_WIN;
        let mut b = Builder::default();
        frame(&mut b, w, 20, 0.02);
        // The canopy's strut, down the glass to above the middle, and the bar its lamps sit on.
        let (y0, y1) = (w.h * 1.4, w.h * STRUT_END);
        b.bbox(
            M4::t(0., (y0 + y1) * 0.5, w.z - 0.03),
            v3(0.07, y0 - y1, 0.05),
            0.02,
            1.,
            STEEL,
        );
        b.bbox(
            M4::t(0., y1 - 0.015, w.z - 0.05),
            v3(0.24, 0.06, 0.04),
            0.015,
            1.,
            STEEL_DK,
        );
        let frame = b.upload(gl);
        let away = v3(0., 0., 5.);
        let mut side = |s: f32| {
            let x = |v: f32| v * s;
            b.quad(
                v3(x(-0.06), -1.3, 0.),
                v3(x(1.4), -1.3, 0.),
                v3(x(1.4), 1.3, 0.),
                v3(x(-0.06), 1.3, 0.),
                STEEL,
                away,
            );
            b.rod(v3(0., -1.3, -0.02), v3(0., 1.3, -0.02), 0.035, 5, STEEL_LT);
            b.rod(
                v3(x(0.16), -1.3, -0.006),
                v3(x(0.16), 1.3, -0.006),
                0.01,
                4,
                STEEL_DK,
            );
            for k in 0..5 {
                let y = -0.5 + 0.25 * k as f32;
                b.sphere(M4::t(x(0.09), y, -0.01) * M4::s1(0.022), STEEL_LT, 6, 3);
            }
            b.upload(gl)
        };
        let (left, right) = (side(1.), side(-1.));
        // The third eyelid: a pale film with a rolled leading edge.
        b.quad(
            v3(0., -1.4, 0.),
            v3(2.4, -1.4, 0.),
            v3(2.4, 1.4, 0.),
            v3(0., 1.4, 0.),
            [0.72, 0.82, 0.88],
            away,
        );
        b.rod(
            v3(0., -1.4, -0.01),
            v3(0., 1.4, -0.01),
            0.02,
            4,
            [0.85, 0.92, 0.95],
        );
        let film = b.upload(gl);

        // The bell the tiny robots hung on it: two links, a brass bell, its clapper.
        let brass = [0.78, 0.6, 0.22];
        for k in 0..2 {
            let y = -0.025 - k as f32 * 0.04;
            let m = M4::t(0., y, 0.) * M4::ry(k as f32 * 1.57);
            b.bbox(m, v3(0.01, 0.035, 0.018), 0.003, 1., STEEL_LT);
        }
        b.cyl(
            M4::t(0., -0.125, 0.) * M4::s(0.085, 0.07, 0.085),
            brass,
            10,
            0.45,
        );
        b.cyl(
            M4::t(0., -0.162, 0.) * M4::s(0.092, 0.012, 0.092),
            brass.map(|c| c * 0.7),
            10,
            1.,
        );
        b.sphere(M4::t(0., -0.175, 0.) * M4::s1(0.03), STEEL_DK, 6, 3);
        let tag = b.upload(gl);
        let lid = Lid::Shutter {
            side: [left, right],
            film,
            top: SHUT_K.map(|k| Spring::new(300. * k, 0.55)),
            bot: SHUT_K.map(|k| Spring::new(300. * k, 0.55)),
            creep: Spring::new(8., 1.),
        };
        Cockpit::with(gl, Ch::Jackal, &SKEDADDLE, frame, lid, tag)
    }

    /// SLOWPOKE's head: a wide visor between two pillars striped like a loading dock, roller
    /// shutters that come down slowly and a blast plate under them, and a pendulum outside.
    fn slowpoke(gl: &Gl) -> Cockpit {
        let w = &SLOW_WIN;
        let acc = chassis(Ch::Warden).acc;
        let stripe_dk = [0.08, 0.08, 0.09];
        let mut b = Builder::default();
        frame(&mut b, w, 18, 0.034);
        // The pillars either side: heavy columns on the glass, with a band of stripes down their
        // inner edges.
        for s in [1f32, -1.] {
            let x = s * 0.8;
            b.bbox(
                M4::t(x, 0., w.z - 0.05),
                v3(0.14, w.h * 2.6, 0.1),
                0.03,
                1.,
                STEEL,
            );
            for k in 0..12 {
                let y = -w.h * 1.2 + k as f32 * w.h * 0.2 + w.h * 0.1;
                let col = if k % 2 == 0 { acc } else { stripe_dk };
                b.bbox(
                    M4::t(x - s * 0.055, y, w.z - 0.105),
                    v3(0.03, w.h * 0.2, 0.012),
                    0.004,
                    1.,
                    col,
                );
            }
        }
        let frame = b.upload(gl);
        // A roller shutter half: slats up from its bottom edge, a heavy bottom bar with a stripe.
        let mut roller = |s: f32| {
            // Behind the slats, so nothing shows between them.
            b.quad(
                v3(s * -0.03, 0.05, 0.02),
                v3(s * 1.43, 0.05, 0.02),
                v3(s * 1.43, 0.06 + SLATS as f32 * SLAT, 0.02),
                v3(s * -0.03, 0.06 + SLATS as f32 * SLAT, 0.02),
                STEEL_DK,
                v3(0., 0., 5.),
            );
            for k in 0..SLATS {
                let y = 0.06 + k as f32 * SLAT;
                b.bbox(
                    M4::t(s * 0.7, y + SLAT * 0.5, 0.),
                    v3(1.45, SLAT - 0.012, 0.03),
                    0.008,
                    1.,
                    if k % 2 == 0 { STEEL } else { STEEL_DK },
                );
            }
            b.bbox(
                M4::t(s * 0.7, 0.03, -0.01),
                v3(1.45, 0.06, 0.06),
                0.015,
                1.,
                STEEL_LT,
            );
            for k in 0..9 {
                let col = if k % 2 == 0 { acc } else { stripe_dk };
                b.bbox(
                    M4::t(s * (0.02 + 0.16 * k as f32 + 0.08), 0.03, -0.045),
                    v3(0.16, 0.035, 0.01),
                    0.003,
                    1.,
                    col,
                );
            }
            b.upload(gl)
        };
        let (left, right) = (roller(1.), roller(-1.));
        // The blast plate: a thick slab up from below, its top edge capped.
        b.quad(
            v3(-1.5, 0., 0.),
            v3(1.5, 0., 0.),
            v3(1.5, -0.9, 0.),
            v3(-1.5, -0.9, 0.),
            STEEL_DK,
            v3(0., 0., 5.),
        );
        b.bbox(M4::t(0., -0.04, -0.03), v3(3., 0.08, 0.07), 0.02, 1., STEEL);
        for k in 0..8 {
            let x = -0.7 + 0.2 * k as f32;
            b.sphere(M4::t(x, -0.04, -0.07) * M4::s1(0.025), STEEL_LT, 6, 3);
        }
        let plate = b.upload(gl);

        // The pendulum: a long rod from the hook, and a heavy plumb bob in the accent.
        b.rod(v3(0., 0., 0.), v3(0., -0.36, 0.), 0.012, 5, STEEL_LT);
        b.sphere(M4::t(0., -0.36, 0.) * M4::s1(0.025), STEEL_LT, 6, 3);
        b.cyl(M4::t(0., -0.4, 0.) * M4::s(0.08, 0.06, 0.08), acc, 8, 1.);
        b.cyl(
            M4::t(0., -0.46, 0.) * M4::rx(std::f32::consts::PI) * M4::s(0.08, 0.06, 0.08),
            acc.map(|c| c * 0.7),
            8,
            0.,
        );
        let tag = b.upload(gl);
        let lid = Lid::Blast {
            roller: [left, right],
            plate,
            top: [Spring::new(50., 0.9), Spring::new(46., 0.9)],
            low: Spring::new(40., 0.95),
        };
        Cockpit::with(gl, Ch::Warden, &SLOWPOKE, frame, lid, tag)
    }

    /// LONG LARRY's head: a tall arch, leaves that close in from the sides like a camera's, a
    /// hood down from the arch, a scope that drops in front of the eye on zoom, and a pennant
    /// outside to read the wind by.
    fn larry(gl: &Gl) -> Cockpit {
        let w = &LARRY_WIN;
        let acc = chassis(Ch::Sniper1).acc;
        let away = v3(0., 0., 5.);
        let mut b = Builder::default();
        frame(&mut b, w, 22, 0.024);
        let frame = b.upload(gl);
        // A leaf: a tall plate out from its edge, the edge rolled, a stripe of the accent and a
        // groove along it.
        let mut leaf = |s: f32| {
            b.quad(
                v3(0., -1.3, 0.),
                v3(s * 0.6, -1.3, 0.),
                v3(s * 0.6, 1.3, 0.),
                v3(0., 1.3, 0.),
                STEEL,
                away,
            );
            b.rod(
                v3(0., -1.3, -0.012),
                v3(0., 1.3, -0.012),
                0.024,
                5,
                STEEL_LT,
            );
            b.bbox(
                M4::t(s * 0.045, 0., -0.006),
                v3(0.018, 2.6, 0.006),
                0.002,
                1.,
                acc,
            );
            b.rod(
                v3(s * 0.11, -1.3, -0.004),
                v3(s * 0.11, 1.3, -0.004),
                0.008,
                4,
                STEEL_DK,
            );
            b.upload(gl)
        };
        let (left, right) = (leaf(1.), leaf(-1.));
        // The hood: a plate down from the arch, its edge rolled.
        b.quad(
            v3(-1.2, 0., 0.),
            v3(1.2, 0., 0.),
            v3(1.2, 1., 0.),
            v3(-1.2, 1., 0.),
            STEEL_DK,
            away,
        );
        b.rod(v3(-1.2, 0., -0.02), v3(1.2, 0., -0.02), 0.04, 5, STEEL);
        let hood = b.upload(gl);

        // The scope: a ring round the middle of the view (sized for the zoomed view), a lip
        // inside it, four ticks in the accent, and a bracket up out of sight. And the dark round
        // it, to the edge of the zoomed view and past.
        let z = SCOPE[2];
        let n = 32;
        let ring = |r: f32, a: f32| v3(a.cos() * r * z, a.sin() * r * z, z);
        for i in 0..n {
            let (a0, a1) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            b.quad(
                ring(SCOPE[0], a0),
                ring(SCOPE[0], a1),
                ring(SCOPE[1], a1),
                ring(SCOPE[1], a0),
                STEEL_DK,
                away,
            );
            let lip = |r: f32, a: f32| ring(r, a) - v3(0., 0., 0.004);
            b.quad(
                lip(SCOPE[0], a0),
                lip(SCOPE[0], a1),
                lip(SCOPE[0] + 0.006, a1),
                lip(SCOPE[0] + 0.006, a0),
                STEEL_LT,
                away,
            );
        }
        for k in 0..4 {
            let a = k as f32 * std::f32::consts::FRAC_PI_2;
            let p = ring(SCOPE[0] - 0.008, a) - v3(0., 0., 0.006);
            b.bbox(
                M4::t(p.x, p.y, p.z) * M4::rz(a),
                v3(0.02 * z, 0.005 * z, 0.004),
                0.001,
                1.,
                acc,
            );
        }
        b.bbox(
            M4::t(0., (SCOPE[1] + 0.5) * 0.5 * z, z + 0.01),
            v3(0.03 * z, (0.5 - SCOPE[1]) * z, 0.02),
            0.004,
            1.,
            STEEL,
        );
        let scope_ring = b.upload(gl);
        for i in 0..n {
            let (a0, a1) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            let far = |r: f32, a: f32| ring(r, a) + v3(0., 0., 0.01);
            b.quad(
                far(SCOPE[1] - 0.002, a0),
                far(SCOPE[1] - 0.002, a1),
                far(1.2, a1),
                far(1.2, a0),
                [0.03, 0.03, 0.04],
                away,
            );
        }
        let scope_dark = b.upload(gl);

        // The pennant: a thread from the hook, a small flag in the accent, a bead to weight it.
        b.rod(v3(0., 0., 0.), v3(0., -0.24, 0.), 0.005, 3, STEEL_LT);
        let (p0, p1, p2) = (v3(0., -0.12, 0.), v3(0., -0.22, 0.), v3(-0.13, -0.17, 0.));
        b.tri(p0, p1, p2, acc, Some(v3(0., 0., 5.)), false);
        b.tri(
            p0,
            p1,
            p2,
            acc.map(|c| c * 0.7),
            Some(v3(0., 0., -5.)),
            false,
        );
        b.sphere(M4::t(0., -0.245, 0.) * M4::s1(0.018), STEEL_LT, 6, 3);
        let tag = b.upload(gl);
        let lid = Lid::Focus {
            leaf: [left, right],
            hood,
            side: [Spring::new(260., 0.8), Spring::new(240., 0.8)],
            top: Spring::new(150., 0.85),
        };
        let mut c = Cockpit::with(gl, Ch::Sniper1, &LARRY, frame, lid, tag);
        c.scope = Some([scope_ring, scope_dark]);
        c
    }

    /// BIG TROUBLE's head: a porthole patched round its edges and once over the glass, a crack
    /// taped over, big hex bolts (some loose, one gone), one heavy lid cocked at a slant, a
    /// lower lid, and a wrench the tiny robots left tied on outside.
    fn trouble(gl: &Gl) -> Cockpit {
        let w = &TROUBLE_WIN;
        let acc = chassis(Ch::Light1).acc;
        let (bare, rust) = ([0.52, 0.53, 0.55], [0.42, 0.26, 0.17]);
        let away = v3(0., 0., 5.);
        let mut b = Builder::default();
        frame(&mut b, w, 0, 0.);
        // Patches on the panel round the window, each a different plate, welded on.
        let panel = |a: f32, t: f32| {
            oval(w, a, 1.2, w.z - 0.05).mix(edge(a, 2.2, 1.6, 0.55), t) - v3(0., 0., 0.012)
        };
        for (k, (a, da, t0, t1)) in [
            (0.5f32, 0.35f32, 0.05f32, 0.55f32),
            (1.9, 0.3, 0.0, 0.4),
            (3.4, 0.4, 0.1, 0.6),
            (4.3, 0.25, 0.0, 0.35),
            (5.6, 0.3, 0.05, 0.5),
        ]
        .into_iter()
        .enumerate()
        {
            let col = [bare, rust, STEEL_DK, STEEL_LT, rust][k];
            let j = (k as f32 * 1.3).sin() * 0.06;
            let c = [
                panel(a - da, t0),
                panel(a + da + j, t0 + j.abs()),
                panel(a + da, t1),
                panel(a - da - j, t1 - j.abs()),
            ];
            b.quad(c[0], c[1], c[2], c[3], col, away);
            for e in 0..6 {
                let p = c[0].mix(c[1], (e as f32 + 0.5) / 6.) - v3(0., 0., 0.006);
                b.sphere(M4::t(p.x, p.y, p.z) * M4::s1(0.016), STEEL_LT, 4, 2);
            }
        }
        // A patch over the glass, at the top right: a plate cutting off the corner, welded.
        let a = std::f32::consts::PI - 0.75;
        let z = w.z - 0.02;
        let c = [
            oval(w, a - 0.28, 0.84, z),
            oval(w, a + 0.24, 0.9, z),
            oval(w, a + 0.26, 1.2, z),
            oval(w, a - 0.3, 1.2, z),
        ];
        b.quad(c[0], c[1], c[2], c[3], bare, away);
        for e in 0..8 {
            let p = c[0].mix(c[1], (e as f32 + 0.5) / 8.) - v3(0., 0., 0.006);
            b.sphere(M4::t(p.x, p.y, p.z) * M4::s1(0.014), STEEL_LT, 4, 2);
        }
        // Its bolts are loose (drawn on their own, so they rattle).
        let mut loose: Vec<V3> = (0..3)
            .map(|k| c[0].mix(c[2], 0.25 + 0.22 * k as f32) - v3(0., 0., 0.01))
            .collect();
        // An old crack at the bottom left, taped over in the accent.
        let z = w.z - 0.012;
        crack(&mut b, v3(0.62, -0.42, z), 2.3, 6, 21., false);
        for (r, l) in [(0.5f32, 0.17f32), (-0.6, 0.14)] {
            b.bbox(
                M4::t(0.56, -0.38, z - 0.004) * M4::rz(r),
                v3(l, 0.028, 0.004),
                0.001,
                1.,
                acc,
            );
        }
        // Big hex bolts round the ring, one loose, one gone (just its hole).
        for i in 0..14 {
            let a = (i as f32 + 0.5) / 14. * TAU;
            let p = oval(w, a, 1.16, w.z - 0.09);
            match i {
                12 => loose.push(p),
                10 => b.cyl(
                    M4::t(p.x, p.y, p.z + 0.005)
                        * M4::rx(std::f32::consts::FRAC_PI_2)
                        * M4::s(0.035, 0.004, 0.035),
                    [0.04, 0.04, 0.05],
                    8,
                    1.,
                ),
                _ => {
                    b.cyl(
                        M4::t(p.x, p.y, p.z)
                            * M4::rx(std::f32::consts::FRAC_PI_2)
                            * M4::s(0.06, 0.012, 0.06),
                        STEEL_DK,
                        10,
                        1.,
                    );
                    b.cyl(
                        M4::t(p.x, p.y, p.z - 0.014)
                            * M4::rx(std::f32::consts::FRAC_PI_2)
                            * M4::s(0.042, 0.02, 0.042),
                        STEEL_LT,
                        6,
                        1.,
                    );
                }
            }
        }
        let frame = b.upload(gl);
        // The lid: a heavy slab, its edge rolled thick, a stripe of the accent, a rusty patch
        // welded on and rivets.
        b.quad(
            v3(-1.6, 0., 0.),
            v3(1.6, 0., 0.),
            v3(1.6, 1., 0.),
            v3(-1.6, 1., 0.),
            STEEL,
            away,
        );
        b.rod(
            v3(-1.6, 0.02, -0.03),
            v3(1.6, 0.02, -0.03),
            0.07,
            6,
            STEEL_LT,
        );
        b.bbox(
            M4::t(0., 0.085, -0.012),
            v3(3.2, 0.03, 0.02),
            0.006,
            1.,
            acc,
        );
        let pc = [
            v3(0.15, 0.13, -0.008),
            v3(0.55, 0.15, -0.008),
            v3(0.5, 0.42, -0.008),
            v3(0.18, 0.38, -0.008),
        ];
        b.quad(pc[0], pc[1], pc[2], pc[3], rust, away);
        for e in 0..5 {
            let p = pc[0].mix(pc[1], (e as f32 + 0.5) / 5.) - v3(0., 0., 0.006);
            b.sphere(M4::t(p.x, p.y, p.z) * M4::s1(0.014), STEEL_LT, 4, 2);
        }
        for k in 0..7 {
            let x = -0.75 + 0.25 * k as f32;
            b.sphere(M4::t(x, 0.16, -0.012) * M4::s1(0.024), STEEL_LT, 6, 3);
        }
        let lid = b.upload(gl);
        b.quad(
            v3(-1.6, 0., 0.),
            v3(1.6, 0., 0.),
            v3(1.6, -0.9, 0.),
            v3(-1.6, -0.9, 0.),
            STEEL_DK,
            away,
        );
        b.rod(
            v3(-1.6, -0.02, -0.03),
            v3(1.6, -0.02, -0.03),
            0.05,
            5,
            STEEL,
        );
        let under = b.upload(gl);

        // The wrench: a string from the hook, the handle, an open jaw at the bottom.
        b.rod(v3(0., 0., 0.), v3(0., -0.1, 0.), 0.005, 3, STEEL_LT);
        b.bbox(M4::t(0., -0.19, 0.), v3(0.03, 0.18, 0.012), 0.004, 1., bare);
        b.bbox(
            M4::t(0., -0.29, 0.),
            v3(0.075, 0.04, 0.014),
            0.006,
            1.,
            bare,
        );
        for s in [1f32, -1.] {
            b.bbox(
                M4::t(s * 0.027, -0.325, 0.),
                v3(0.022, 0.04, 0.014),
                0.004,
                1.,
                bare,
            );
        }
        b.cyl(
            M4::t(0., -0.1, 0.) * M4::rx(std::f32::consts::FRAC_PI_2) * M4::s(0.045, 0.012, 0.045),
            bare,
            8,
            1.,
        );
        let tag = b.upload(gl);
        let lid = Lid::Cocked {
            lid,
            under,
            lift: Spring::new(140., 0.7),
            tilt: Spring::new(120., 0.6),
            low: Spring::new(120., 0.8),
        };
        let mut c = Cockpit::with(gl, Ch::Light1, &TROUBLE, frame, lid, tag);
        c.loose = loose;
        c
    }

    /// Draws the player's head round the eye. `right`, `up`, `dir` are the camera's own axes this
    /// frame; `pose` forces a reading or a mood (the tools' mockups).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        eye: V3,
        right: V3,
        up: V3,
        dir: V3,
        pose: Option<u8>,
    ) {
        let (m, time) = (g.p(), g.time);
        let r = match pose {
            Some(6) => Reading {
                torso: 0.06,
                ..Reading::pose(0)
            },
            Some(n) if n >= 5 => Reading::pose(0),
            Some(n) => Reading::pose(n),
            None => Reading::of(m),
        };
        // What the face can see: the triggers, the stick, kills and hits.
        let fresh = !(0.0..0.1).contains(&(time - self.t));
        let i = &g.input;
        if i.energy || i.ballistic || i.missile || i.fusion || i.punch {
            self.fired_at = time;
        }
        let touched = [i.thr, i.turn, i.twist, i.pitch]
            .iter()
            .any(|v| v.abs() > 0.05)
            || i.twist_by != 0.
            || i.pitch_by != 0.
            || i.jets
            || time - self.fired_at < 0.1;
        if touched || fresh {
            self.busy_at = time;
        }
        if fresh {
            self.kills_was = g.stats.kills;
            self.struck_till = -1.;
        } else if g.stats.kills > self.kills_was {
            self.kills_was = g.stats.kills;
            self.kill_at = time;
        }
        let hp = m.hp.iter().sum::<f32>() / m.max.iter().sum::<f32>().max(1.);
        if !fresh && hp < self.hp_was - 0.04 {
            self.struck_till = time + 0.4;
        }
        let struck = self.struck_till > time;
        if time >= self.blink_at + 0.25 * self.lay.blink_len {
            // The next blink, 2.5 to 6.5 seconds on.
            self.blinks += 1;
            let h = (self.blinks as f32 * 12.9898).sin() * 43758.547;
            self.blink_at = time + 2.5 + 4. * (h - h.floor());
        }
        self.blink_at = hold_blink(self.blink_at, time, self.fired_at);
        let cue = Cue {
            attacking: time - self.fired_at < 1.2 || g.zoom,
            locked: g.target.is_some(),
            since_kill: time - self.kill_at,
            idle: time - self.busy_at,
            struck,
        };
        let mood = match pose {
            Some(n) => Mood::pose(n).unwrap_or(Mood::Relaxed),
            None => mood_for(&r, &cue),
        };
        let left = right * -1.;
        let dt = time - self.t;
        // A wrecking ball: the whole head is knocked about the eye, sideways and down, and
        // rattles back on loose springs.
        if m.stagger > self.stagger_was + 0.5 {
            self.rattle = 1.;
            let side = if (time * 7.3).sin() >= 0. { 1. } else { -1. };
            self.jolt[0].kick(side * 2.6);
            self.jolt[1].kick(-2.2);
        }
        self.stagger_was = m.stagger;
        // A fist launched on its chain: the bag outside swings away from it.
        let flail = m.flail.is_some();
        if flail && !self.flail_was {
            let side = if m.flail.is_some_and(|f| f.arm == Sec::LA) {
                1.
            } else {
                -1.
            };
            self.swing_z.kick(side * 2.);
            self.swing_x.kick(-2.5);
        }
        self.flail_was = flail;
        if (0.0..0.1).contains(&dt) && dt > 0. {
            for j in &mut self.jolt {
                j.step(dt, 0.);
                j.x = j.x.clamp(-0.3, 0.3);
            }
        }
        let shake = if m.stagger > 0. {
            0.012 * (m.stagger / stompy_sim::data::FIST_CHAIN.stagger).min(1.)
        } else {
            0.
        };
        let eye = eye
            + right * (self.jolt[0].x + shake * (time * 61.).sin())
            + up * (self.jolt[1].x + shake * (time * 53.).cos());
        let view = M4([
            left.x, left.y, left.z, 0., up.x, up.y, up.z, 0., dir.x, dir.y, dir.z, 0., eye.x,
            eye.y, eye.z, 1.,
        ]);
        if (0.0..0.1).contains(&dt) && dt > 0. {
            let vel = (eye - self.eye) * (1. / dt);
            let acc = (vel - self.vel) * (1. / dt);
            self.vel = vel;
            let lim = |a: f32| a.clamp(-80., 80.);
            // The tag: jolts, turns and tips leave it behind; a footfall sets it bobbing.
            self.swing_z.v += lim(acc.dot(right)) * 0.03 * dt;
            self.swing_x.v += lim(acc.dot(dir)) * 0.03 * dt;
            let (yaw, pitch, roll) = (
                (dir - self.dir).dot(right) / dt,
                (dir - self.dir).dot(up) / dt,
                (up - self.up).dot(right) / dt,
            );
            self.swing_z.v += (yaw * 0.8 - roll * 1.2).clamp(-6., 6.) * dt * 20.;
            self.swing_x.v -= pitch.clamp(-6., 6.) * dt * 16.;
            let sway = if self.swing_z.x >= 0. { 1. } else { -1. };
            self.swing_z.v += lim(-acc.dot(up)).max(0.) * 0.006 * dt * sway;
            self.swing_x.step(dt, 0.);
            self.swing_z.step(dt, 0.);
            // The scope drops in front of the eye when zoomed in, with a bounce, and lifts away.
            self.drop.step(dt, if g.zoom && !r.off { 1. } else { 0. });
            // Loose bolts rattle with every jolt: footfalls, shots, hits; and settle.
            let thump = (acc.dot(up).abs() / 120.).min(1.);
            let shot = if time - self.fired_at < dt * 1.5 {
                0.5
            } else {
                0.
            };
            let hit = if r.torso < self.torso_was - 0.005 || struck {
                1.
            } else {
                0.
            };
            self.rattle = (self.rattle * (-5. * dt).exp()).max(thump.max(shot).max(hit));
            self.swing_x.x = self.swing_x.x.clamp(-0.9, self.lay.tag_in);
            self.swing_z.x = self.swing_z.x.clamp(-0.9, 0.9);
            // The eyelid: toward the mood's shape, with the heat's squint over it. A small hit
            // flinches it a little; a big one is pain (the mood).
            let flinch = r.torso < self.torso_was - 0.005 && !struck;
            self.lid.step(dt, &r, mood, time, flinch);
        } else if !(0.0..0.1).contains(&dt) {
            self.vel = V3::ZERO;
            self.lid.snap(&r, mood);
        }
        if pose.is_some() {
            self.lid.snap(&r, mood); // a mockup shows the pose at rest
        }
        self.hp_was = hp;
        self.torso_was = r.torso;
        self.t = time;
        self.eye = eye;
        (self.dir, self.up) = (dir, up);

        gl.mode(Mode::Lit);
        gl.world(false);
        gl.draw_plain(&self.frame, &view);
        gl.draw_plain(&self.coils, &view);
        gl.draw_plain(&self.caps, &view);
        // The eyelid, and a blink: the iris twists shut, the brow slams; parts a moment apart.
        let shut = |n: usize| match pose {
            Some(11) => 0.5, // the tools' mockups: a blink half shut, nearly shut
            Some(12) => 0.85,
            Some(_) => 0.,
            None if r.off => 0.,
            None => blink((time - self.blink_at) / self.lay.blink_len - n as f32 * 0.01),
        };
        self.lid.draw(gl, &view, &self.lay.win, shut);
        if let Some([ring, dark]) = &self.scope {
            let d = if pose.is_some() {
                if g.zoom {
                    1.
                } else {
                    0.
                }
            } else {
                self.drop.x
            };
            if d > 0.02 {
                let at = view * M4::t(0., (1. - d) * 0.8 * SCOPE[2], 0.);
                gl.draw_plain(ring, &at);
                if g.zoom {
                    gl.dither(0.7);
                    gl.draw_plain(dark, &at);
                    gl.dither(1.);
                }
            }
        }
        let tag = view
            * M4::t(self.lay.hook[0], self.lay.hook[1], self.lay.hook[2])
            * M4::rx(self.swing_x.x)
            * M4::rz(self.swing_z.x);
        gl.draw_plain(&self.tag, &tag);
        // Cracks, as the torso is hurt.
        let stage = [0.75, 0.5, 0.25].iter().filter(|&&k| r.torso < k).count();
        for c in &self.cracks[..stage] {
            gl.draw_plain(c, &view);
        }
        // The loose bolts, each shaking on its own beat as they rattle.
        for (k, p) in self.loose.iter().enumerate() {
            let a = self.rattle * if pose.is_some() { 0. } else { 1. };
            let kf = k as f32;
            let (dx, dy) = (
                (time * 53. + kf * 1.7).sin() * 0.008 * a,
                (time * 47. + kf * 2.3).cos() * 0.008 * a,
            );
            let at = view
                * M4::t(p.x + dx, p.y + dy, p.z)
                * M4::rz((time * 31. + kf).sin() * 0.5 * a + kf);
            gl.draw_plain(&self.bolt, &at);
        }

        // The coils glow with the heat (flickering when critical); off, they cool to a dull red.
        let heat = if r.off { r.heat.min(0.5) } else { r.heat };
        let (col, glows) = coil_colour(heat);
        let flicker = if heat > 0.85 {
            0.85 + 0.15 * (time * 37.).sin()
        } else {
            1.
        };
        gl.mode(if glows { Mode::Emissive } else { Mode::Lit });
        let c = col.map(|v| v * flicker);
        gl.draw(&self.fins, &view, c, if glows { 1. } else { 0. });
        // The capacitors fill with the jets' charge, and hum bright when full.
        for cap in self.lay.caps {
            let m = view * M4::t(cap[0], cap[1], cap[2]);
            let f = if r.off { 0. } else { r.fuel };
            if f > 0.02 {
                let hum = if f >= 1. {
                    0.85 + 0.15 * (time * 9.).sin()
                } else {
                    0.6
                };
                gl.mode(Mode::Emissive);
                let at = m * M4::t(0., -CAP_H * 0.5, 0.) * M4::s(1., CAP_H * f, 1.);
                gl.draw(&self.fill, &at, CHARGE.map(|v| v * hum), 1.);
            }
        }
        // The lamps stutter with the head's nerves; off, they go dark.
        let jumpy = (nerves(mood) + squint(r.heat)).min(1.);
        for (k, l) in self.lay.lamps.iter().enumerate() {
            let at = view * M4::t(l[0], l[1], l[2]);
            if !r.off && lamp_on(k, time, jumpy) {
                gl.mode(Mode::Emissive);
                gl.draw(&self.lamp, &at, LAMP, 1.);
            } else {
                gl.mode(Mode::Lit);
                gl.draw(&self.lamp, &at, LAMP_DK, 0.);
            }
        }
        // Steam, when critical: puffs rising off the coils and thinning out.
        if heat > 0.85 && !r.off {
            gl.mode(Mode::Lit);
            for k in 0..6 {
                let ph = (time * 0.8 + k as f32 * 0.37).fract();
                let x = -0.3 + 0.12 * k as f32 + (time * 2. + k as f32).sin() * 0.03;
                let at =
                    view * M4::t(
                        x,
                        self.lay.coil_y + 0.03 + ph * 0.32,
                        self.lay.coil_z - 0.02,
                    ) * M4::s1(0.05 + ph * 0.1);
                let solid = ((1. - ph) * 16.).round().clamp(1., 15.);
                gl.draw(&self.puff, &at, [0.78, 0.8, 0.82], 0.4 + 2. * solid);
            }
        }
        gl.mode(Mode::Lit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_iris_rests_open_squints_when_hot_and_shuts_when_off() {
        let at = |n| iris_for(&Reading::pose(n), Mood::Relaxed);
        let (cool, hot, critical) = (at(0), at(1), at(2));
        assert!(cool.r.iter().all(|&r| r > 0.9), "open at rest: {cool:?}");
        assert!(
            cool.r[0] > hot.r[0] && hot.r[0] > critical.r[0] && critical.r[0] > 0.5,
            "a squint, not shut"
        );
        let off = iris_for(&Reading::pose(3), Mood::Glare);
        assert!(off.r.iter().all(|&r| r == 0.), "shut");
    }
    #[test]
    fn the_moods_make_shapes() {
        let rest = iris(Mood::Relaxed);
        let (glare, pleased) = (iris(Mood::Glare), iris(Mood::Pleased));
        // The everyday faces are subtle: every blade within a fifth of rest, turned a little.
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let i = iris(m);
            for k in 0..6 {
                assert!((i.r[k] - rest.r[k]).abs() <= 0.2, "{m:?} blade {k}");
                assert!(i.phi[k].abs() <= 0.2, "{m:?} blade {k}");
            }
        }
        // But each still reads. The upper-left blade faces 150 degrees: toward level is less.
        assert!(
            glare.r[0] < rest.r[0] && glare.phi[1] < 0.,
            "the top comes down"
        );
        assert!(
            pleased.r[3] < rest.r[3] && pleased.phi[2] > 0.,
            "the bottom rises"
        );
        assert!(iris(Mood::Sleepy).r[0] < glare.r[0], "a droop");
        assert!(iris(Mood::Lock).r.iter().all(|&r| r < 0.98), "focusing");
        // Pain and being close to destroyed are strong.
        assert!(
            iris(Mood::Pain).r.iter().all(|&r| r < 0.6),
            "pain clamps in"
        );
        let worried = iris(Mood::Worried);
        assert!(worried.r[0] > 1. && worried.r[1] < 0.6, "a peak");
        // Every face is symmetric: blade k mirrors blade 6 - k.
        for m in [
            Mood::Glare,
            Mood::Worried,
            Mood::Pleased,
            Mood::Sleepy,
            Mood::Pain,
        ] {
            let i = iris(m);
            for k in 1..3 {
                assert_eq!(i.r[k], i.r[6 - k]);
                assert_eq!(i.phi[k], -i.phi[6 - k]);
            }
        }
    }
    #[test]
    fn the_mood_goes_by_priority() {
        let cool = Reading::pose(0);
        let hurt = Reading::pose(4);
        let calm = Cue {
            since_kill: 100.,
            ..Cue::default()
        };
        assert_eq!(mood_for(&cool, &calm), Mood::Relaxed);
        let idle = Cue { idle: 9., ..calm };
        assert_eq!(mood_for(&cool, &idle), Mood::Sleepy);
        let locked = Cue {
            locked: true,
            ..idle
        };
        assert_eq!(mood_for(&cool, &locked), Mood::Lock);
        assert_eq!(mood_for(&hurt, &locked), Mood::Worried);
        let fighting = Cue {
            attacking: true,
            ..locked
        };
        assert_eq!(mood_for(&cool, &fighting), Mood::Glare);
        // Close to destroyed outranks the everyday faces.
        assert_eq!(mood_for(&hurt, &fighting), Mood::Worried);
        // The joke comes after the fact: not the instant of the kill, a beat later, and not long.
        let kill = |t| Cue {
            since_kill: t,
            ..fighting
        };
        assert_eq!(mood_for(&cool, &kill(0.2)), Mood::Glare);
        assert_eq!(mood_for(&cool, &kill(1.)), Mood::Pleased);
        assert_eq!(mood_for(&cool, &kill(5.)), Mood::Glare);
        let hit = Cue {
            struck: true,
            ..kill(1.)
        };
        assert_eq!(mood_for(&cool, &hit), Mood::Pain);
        assert_eq!(mood_for(&hurt, &hit), Mood::Pain);
    }
    #[test]
    fn the_closer_to_destroyed_the_stronger_the_peak() {
        let at = |torso| {
            iris_for(
                &Reading {
                    torso,
                    ..Reading::pose(0)
                },
                Mood::Worried,
            )
        };
        let (start, half, gone) = (at(0.34), at(0.2), at(0.05));
        assert!(start.r[1] > half.r[1] && half.r[1] > gone.r[1]);
        assert!(start.r[1] > 0.9, "it starts gently");
        assert_eq!(dying(0.5), 0.);
        assert_eq!(dying(0.04), 1.);
    }
    #[test]
    fn no_face_covers_the_crosshair_however_hot() {
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                for (a, d) in edges(&iris_for(&r, m)) {
                    assert!(
                        d >= CLEAR - 1e-4,
                        "{m:?} at {heat}: the blade at {a} is at {d}"
                    );
                }
            }
        }
    }
    const MOODS: [Mood; 7] = [
        Mood::Relaxed,
        Mood::Glare,
        Mood::Lock,
        Mood::Worried,
        Mood::Pleased,
        Mood::Sleepy,
        Mood::Pain,
    ];
    #[test]
    fn the_brow_scowls_subtly_and_hurts_plainly() {
        let rest = brow(Mood::Relaxed);
        // At rest it hangs a little over the slit.
        assert!(rest.inner[0] < 0.9 && rest.cheek == 1.);
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let b = brow(m);
            for k in 0..2 {
                assert!((b.inner[k] - rest.inner[k]).abs() <= 0.2, "{m:?}");
                assert!((b.outer[k] - rest.outer[k]).abs() <= 0.2, "{m:?}");
            }
            assert!((b.cheek - rest.cheek).abs() <= 0.2, "{m:?}");
        }
        let glare = brow(Mood::Glare);
        assert!(
            glare.inner[0] < rest.inner[0] && glare.inner[0] < glare.outer[0] - 0.1,
            "a scowl: the middle comes down"
        );
        assert!(brow(Mood::Pleased).cheek < rest.cheek, "smug cheeks");
        let worried = brow(Mood::Worried);
        assert!(worried.inner[0] > 1. && worried.outer[0] < 0.5, "a peak");
        let pain = brow(Mood::Pain);
        assert!(pain.inner[0] < 0.6 && pain.cheek < 0.6, "a clamp");
        for m in MOODS {
            let b = brow(m);
            assert_eq!(b.inner[0], b.inner[1], "{m:?} is symmetric");
            assert_eq!(b.outer[0], b.outer[1], "{m:?} is symmetric");
        }
    }
    #[test]
    fn the_brow_squints_when_hot_and_slams_shut_when_off() {
        let at = |n| brow_for(&Reading::pose(n), Mood::Relaxed);
        let (cool, hot, critical) = (at(0), at(1), at(2));
        assert!(cool.inner[0] > hot.inner[0] && hot.inner[0] > critical.inner[0]);
        assert!(cool.cheek > critical.cheek);
        let off = brow_for(&Reading::pose(3), Mood::Glare);
        for k in 0..2 {
            assert!(
                off.inner[k] <= -off.cheek && off.outer[k] <= -off.cheek,
                "shut"
            );
        }
        // Close to destroyed, the peak grows as the torso goes.
        let w = |torso| {
            brow_for(
                &Reading {
                    torso,
                    ..Reading::pose(0)
                },
                Mood::Worried,
            )
            .outer[0]
        };
        assert!(w(0.34) > w(0.2) && w(0.2) > w(0.05));
    }
    #[test]
    fn no_brow_covers_the_crosshair_however_hot() {
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                let b = brow_for(&r, m);
                for k in 0..2 {
                    assert!(
                        b.inner[k] * PUNCHER_WIN.h >= CLEAR - 1e-4,
                        "{m:?} at {heat}"
                    );
                }
                assert!(b.cheek * PUNCHER_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
            }
        }
    }
    #[test]
    fn the_shutters_make_bird_faces() {
        let rest = shutter(Mood::Relaxed);
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let s = shutter(m);
            for k in 0..2 {
                assert!((s.top[k] - rest.top[k]).abs() <= 0.2, "{m:?}");
                assert!((s.bot[k] - rest.bot[k]).abs() <= 0.2, "{m:?}");
            }
        }
        let (glare, pleased) = (shutter(Mood::Glare), shutter(Mood::Pleased));
        assert!(glare.top[0] < glare.bot[0], "beady: narrowed at the top");
        assert!(
            pleased.bot[0] < pleased.top[0],
            "a grin: narrowed at the bottom"
        );
        let worried = shutter(Mood::Worried);
        assert!(worried.top[0] > 1. && worried.bot[0] < 0.5, "a peak");
        assert!(shutter(Mood::Pain).top[0] < 0.5, "pain shuts in hard");
        assert!(
            film(Mood::Sleepy) > 0. && film(Mood::Glare) == 0.,
            "dozing, the film creeps in"
        );
        for m in MOODS {
            let s = shutter(m);
            assert_eq!(s.top[0], s.top[1], "{m:?} is symmetric");
            assert_eq!(s.bot[0], s.bot[1], "{m:?} is symmetric");
        }
        let off = shutter_for(&Reading::pose(3), Mood::Glare);
        assert!(off.top.iter().chain(&off.bot).all(|&v| v <= 0.), "shut");
        let (cool, hot) = (
            shutter_for(&Reading::pose(0), Mood::Relaxed),
            shutter_for(&Reading::pose(2), Mood::Relaxed),
        );
        assert!(hot.top[0] < cool.top[0], "a squint when hot");
    }
    #[test]
    fn no_shutter_covers_the_crosshair_however_hot() {
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                let s = shutter_for(&r, m);
                for k in 0..2 {
                    let mid = (s.top[k] + s.bot[k]) * 0.5 * SKED_WIN.w;
                    assert!(mid >= CLEAR - 1e-4, "{m:?} at {heat}");
                }
            }
        }
    }
    #[test]
    fn it_never_blinks_over_a_shot() {
        // Due at 3 s, with the trigger held from 1 s to 5: nothing till well after it's let go.
        let mut at = 3.;
        for i in 60..360 {
            let t = i as f32 / 60.;
            at = hold_blink(at, t, t.min(5.));
            assert!(t > 5.5 || blink(t - at) == 0., "shut at {t}");
        }
        assert!(at < 6.2, "and then it does");
        assert_eq!(hold_blink(3., 3.01, 3.), 3., "one begun is finished");
    }
    #[test]
    fn the_lamps_jitter_with_the_nerves() {
        // Count how often a lamp changes over ten seconds, calm and frightened.
        let flips = |n: f32| {
            (0..600)
                .map(|i| lamp_on(0, i as f32 / 60., n))
                .collect::<Vec<_>>()
                .windows(2)
                .filter(|w| w[0] != w[1])
                .count()
        };
        assert!(nerves(Mood::Sleepy) < nerves(Mood::Relaxed));
        assert!(nerves(Mood::Relaxed) < nerves(Mood::Glare));
        assert!(flips(1.) > flips(0.05) * 3, "{} {}", flips(1.), flips(0.05));
        // Never stuck: calm, it still blinks now and then.
        assert!(flips(0.05) > 2);
    }
    #[test]
    fn the_blast_shutters_are_unimpressed_and_slow() {
        let rest = blast(Mood::Relaxed);
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let b = blast(m);
            for k in 0..2 {
                assert!((b.top[k] - rest.top[k]).abs() <= 0.2, "{m:?}");
            }
            assert!((b.low - rest.low).abs() <= 0.2, "{m:?}");
        }
        assert!(blast(Mood::Glare).top[0] < rest.top[0], "half-lidded");
        let smug = blast(Mood::Pleased);
        assert!(
            smug.top[0] > rest.top[0] && smug.top[1] < rest.top[1],
            "a raised eyebrow"
        );
        for m in MOODS.into_iter().filter(|&m| m != Mood::Pleased) {
            assert_eq!(blast(m).top[0], blast(m).top[1], "{m:?} is symmetric");
        }
        assert!(blast(Mood::Worried).low < 0.5, "braced");
        assert!(blast(Mood::Pain).top[0] < 0.5, "slammed");
        let off = blast_for(&Reading::pose(3), Mood::Glare);
        assert!(off.top.iter().all(|&t| t <= -off.low), "rolled shut");
        assert!(
            blast_for(&Reading::pose(2), Mood::Relaxed).top[0]
                < blast_for(&Reading::pose(0), Mood::Relaxed).top[0],
            "a squint when hot"
        );
        // Its blink is a slow roll, its pendulum slow too.
        const { assert!(SLOWPOKE.blink_len >= 3. && BARRY.blink_len == 1.) };
        const { assert!(SLOWPOKE.swing[0] < BARRY.swing[0] / 3.) };
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                let b = blast_for(&r, m);
                for k in 0..2 {
                    assert!(b.top[k] * SLOW_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
                }
                assert!(b.low * SLOW_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
            }
        }
    }
    #[test]
    fn the_leaves_focus_and_aim() {
        let rest = focus(Mood::Relaxed);
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let f = focus(m);
            for k in 0..2 {
                assert!((f.side[k] - rest.side[k]).abs() <= 0.2, "{m:?}");
            }
            assert!((f.hood - rest.hood).abs() <= 0.25, "{m:?}");
        }
        let (lock, aim) = (focus(Mood::Lock), focus(Mood::Glare));
        assert!(lock.side.iter().all(|&v| v < rest.side[0]), "focusing");
        assert!(aim.side[0] < aim.side[1], "aiming: one side narrows");
        for m in MOODS.into_iter().filter(|&m| m != Mood::Glare) {
            assert_eq!(focus(m).side[0], focus(m).side[1], "{m:?} is symmetric");
        }
        assert!(focus(Mood::Worried).side[0] < 0.5, "a narrow slot");
        assert!(focus(Mood::Pain).hood < 0.6, "a clamp");
        let off = focus_for(&Reading::pose(3), Mood::Glare);
        assert!(off.side.iter().all(|&v| v <= 0.), "shut");
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                let f = focus_for(&r, m);
                for k in 0..2 {
                    assert!(f.side[k] * LARRY_WIN.w >= CLEAR - 1e-4, "{m:?} at {heat}");
                }
                assert!(f.hood * LARRY_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
            }
        }
        // The scope's ring sits inside the zoomed view (0.42 radians top to bottom).
        assert!(SCOPE[1] < (0.21f32).tan());
    }
    #[test]
    fn the_arch_is_round_above_and_square_below() {
        // At the same angle up and down, the top corner is cut further in than the bottom.
        let (up, down) = (
            oval(&LARRY_WIN, 0.6, 1., 0.),
            oval(&LARRY_WIN, -0.6, 1., 0.),
        );
        assert!(up.len() < down.len() - 0.03, "{up:?} {down:?}");
    }
    #[test]
    fn the_lid_is_cocked_and_rude() {
        let rest = cocked(Mood::Relaxed);
        assert!(rest.tilt.abs() > 0.1, "cocked even at rest");
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let c = cocked(m);
            assert!((c.lift - rest.lift).abs() <= 0.2, "{m:?}");
            assert!((c.tilt - rest.tilt).abs() <= 0.2, "{m:?}");
            assert!((c.low - rest.low).abs() <= 0.2, "{m:?}");
        }
        let sneer = cocked(Mood::Glare);
        assert!(sneer.lift < rest.lift && sneer.tilt > rest.tilt, "a sneer");
        assert!(cocked(Mood::Pleased).low < rest.low, "smug");
        let worried = cocked(Mood::Worried);
        assert!(worried.lift > 1. && worried.tilt < -0.2 && worried.low < 0.6);
        let pain = cocked(Mood::Pain);
        assert!(pain.lift < 0.5 && pain.low < 0.6, "a clamp");
        let off = cocked_for(&Reading::pose(3), Mood::Glare);
        assert!(off.lift <= -off.low, "dropped shut");
        for m in MOODS {
            for heat in [0., 0.6, 0.8, 0.99] {
                let r = Reading {
                    heat,
                    ..Reading::pose(0)
                };
                let c = cocked_for(&r, m);
                // The lid turns about the middle, so its edge there is at its lift.
                assert!(c.lift * TROUBLE_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
                assert!(c.low * TROUBLE_WIN.h >= CLEAR - 1e-4, "{m:?} at {heat}");
            }
        }
    }
    #[test]
    fn a_blink_snaps_shut_holds_and_opens() {
        assert_eq!(blink(-0.01), 0.);
        assert!(
            (blink(0.025) - 0.5).abs() < 0.01,
            "shut in a twentieth of a second"
        );
        assert_eq!(blink(0.06), 1.);
        assert!((blink(0.13) - 0.5).abs() < 0.01, "open again over a tenth");
        assert_eq!(blink(0.19), 0.);
    }
    #[test]
    fn the_coils_go_from_cold_steel_through_red_and_orange_to_near_white() {
        assert!(!coil_colour(0.1).1);
        let (red, _) = coil_colour(0.5);
        let (orange, _) = coil_colour(0.78);
        let (white, _) = coil_colour(1.);
        assert!(red[0] > red[1] * 3.);
        assert!(orange[1] > red[1] && white[2] > orange[2]);
    }
}
