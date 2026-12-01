//! Detailed models, chassis by chassis, built on the same joints as `mesh.rs`'s boxes: every
//! pivot, the legs' lengths and the gun's muzzle stay where the sim expects them. Every face is
//! still one colour; detail comes from bevels, round joints, pistons, plates and vents.
//! `level` 1 is about 1,500 triangles a mech, 2 about 4,000 (`docs/specs/02-look.md`).
use crate::mesh::Builder;
use stompy_sim::data::*;
use stompy_sim::math::*;

const GLASS: [f32; 3] = [0.08, 0.1, 0.13];
/// BIG TROUBLE's patches: bare metal, and an old rusty plate.
const STEEL_BARE: [f32; 3] = [0.52, 0.53, 0.55];
const RUST: [f32; 3] = [0.42, 0.26, 0.17];
const TUBE: [f32; 3] = [0.06, 0.06, 0.07];
const STEEL: [f32; 3] = [0.3, 0.31, 0.34];

fn t(x: f32, y: f32, z: f32) -> M4 {
    M4::t(x, y, z)
}
fn mulc(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}
/// A joint across x: a drum with a cap on each end.
fn drum(b: &mut Builder, at: V3, d: f32, len: f32, n: usize, col: [f32; 3], cap: [f32; 3]) {
    let x = v3(len * 0.5, 0., 0.);
    b.rod(at - x, at + x, d, n, col);
    for s in [1., -1.] {
        let e = at + x * s;
        b.rod(e, e + x * (0.12 * s), d * 0.6, n, cap);
    }
}
/// Where BARRY's eye sits on its head, in the torso's frame (its glow is drawn there, scene.rs).
pub const BARRY_EYE: [f32; 3] = [0., 2.98, 1.13];
/// The demigods' signature (the owner, 2026-11-30): a glowing teal pupil like BARRY's, each in
/// its own style, some with two. Each pupil's frame in the torso's (a flat disc of radius 1 in
/// its x and y, facing +z), at time `t`, for a mech whose own number is `seed` (so a crowd's
/// eyes don't move together):
/// - BARRY: one, a hexagon of light behind his iris (the blades in front make the shape);
/// - PURPLE PUNCHER: two small round ones close together in its wide slit, under the brow;
/// - SKEDADDLE: two in its glass dome that dart about, each on its own, nervy as its lamps;
/// - SLOWPOKE: one wide letterbox across its visor, drifting slowly side to side;
/// - LONG LARRY: one tall narrow slit in its tall visor, a marksman's;
/// - BIG TROUBLE: one, low and off-centre in its porthole under the cocked lid, twitching now
///   and then.
///
/// `look` is the face's expression (`pupil.rs`): it opens and squints them, sizes them, moves
/// their gaze within each one's eye (far along PURPLE PUNCHER's slit and SLOWPOKE's visor, up
/// and down LONG LARRY's), trembles them, and lets them wander.
pub fn pupils(ch: Ch, t: f32, seed: f32, look: &crate::pupil::Look) -> Vec<M4> {
    use std::f32::consts::FRAC_PI_2;
    let l = look;
    let shake = |k: f32| {
        (
            (t * 41. + seed + k).sin() * 0.018 * l.shake,
            (t * 37. + seed * 2. + k).cos() * 0.014 * l.shake,
        )
    };
    // A pupil at `at` (in the frame `f`), `w` by `h`, its gaze reaching `rx` across and `ry` up.
    let disc = |f: M4, at: V3, w: f32, h: f32, rx: f32, ry: f32, k: f32| {
        let (sx, sy) = shake(k);
        let p = at + v3(l.dx * rx + sx, l.dy * ry + sy, 0.);
        f * M4::t(p.x, p.y, p.z)
            * M4::rx(FRAC_PI_2)
            * M4::s(w * l.size, 1., (h * l.size * l.open).max(0.004))
    };
    // A step to somewhere new every so often: which step it's on, and how far into it.
    let hop = |t: f32, every: f32, k: f32| {
        let n = (t / every + k).floor();
        let h = |n: f32, j: f32| {
            let v = ((n + j) * 12.9898 + seed * 78.233).sin() * 43758.547;
            v - v.floor() - 0.5
        };
        let f = smooth(((t / every + k) - n) * 6.); // a quick dart, then still
        (
            lerp(h(n - 1., k), h(n, k), f),
            lerp(h(n - 1., k + 3.1), h(n, k + 3.1), f),
        )
    };
    let id = M4::ID;
    match ch {
        Ch::Kestrel => {
            let e = BARRY_EYE;
            vec![disc(
                id,
                v3(e[0], e[1], e[2] - 0.045),
                0.32,
                0.32,
                0.08,
                0.06,
                0.,
            )]
        }
        Ch::Puncher => [-0.2, 0.2]
            .into_iter()
            .map(|x| disc(id, v3(x, 1.8, 1.585), 0.11, 0.105, 0.6, 0.03, x))
            .collect(),
        Ch::Jackal => [-0.17f32, 0.17]
            .into_iter()
            .enumerate()
            .map(|(k, x)| {
                let (dx, dy) = hop(t, 0.55 + 0.2 * k as f32, k as f32 * 0.37);
                let (x, y) = (
                    x + dx * 0.12 * l.wander + l.dx * 0.08,
                    dy * 0.08 * l.wander + l.dy * 0.05,
                );
                // On the dome's face, wherever it has darted to.
                let f = (1. - (x / 0.5).powi(2) - (y / 0.275).powi(2)).max(0.);
                let at = v3(x, 2.2 + y, 1.07 + 0.425 * f.sqrt());
                let look = crate::pupil::Look {
                    dx: 0.,
                    dy: 0.,
                    ..*l
                };
                let (sx, sy) = shake(k as f32);
                M4::t(at.x + sx, at.y + sy, at.z)
                    * M4::rx(FRAC_PI_2)
                    * M4::s(
                        0.1 * look.size,
                        1.,
                        (0.1 * look.size * look.open).max(0.004),
                    )
            })
            .collect(),
        Ch::Warden => {
            let drift = (t * 0.35 + seed).sin() * 0.25 * l.wander;
            vec![disc(id, v3(drift, 0.93, 1.335), 0.3, 0.085, 0.4, 0.04, 0.)]
        }
        Ch::Sniper1 => vec![disc(id, v3(0., 2.58, 1.245), 0.06, 0.24, 0.03, 0.18, 0.)],
        Ch::Light1 => {
            let (dx, dy) = hop(t, 1.7, 0.);
            let twitch = if dx.abs() > 0.3 {
                dx * 0.08 * l.wander
            } else {
                0.
            };
            let eye = t3(0., 1.15, 0.05) * M4::rx(0.18) * t3(0.15, 0.55, 1.05);
            vec![disc(
                eye,
                v3(-0.05 + twitch, -0.05 + dy * 0.03 * l.wander, 0.155),
                0.1,
                0.1,
                0.06,
                0.05,
                0.,
            )]
        }
    }
}
fn t3(x: f32, y: f32, z: f32) -> M4 {
    M4::t(x, y, z)
}
/// BARRY's eye, as its cockpit window (`cockpit::WIN`, `SQUARE`): half its width and height.
const EYE: [f32; 2] = [0.58, 0.35];
/// A point on the eye's rounded-square edge at angle `a`, scaled by `k`.
fn eye_edge(a: f32, k: f32) -> (f32, f32) {
    let e = 2. / 3.5;
    let (c, s) = (a.cos(), a.sin());
    (
        c.signum() * c.abs().powf(e) * EYE[0] * k,
        s.signum() * s.abs().powf(e) * EYE[1] * k,
    )
}
/// BARRY's eye on the front of the head, centred at `at` and facing +z.
fn eye(b: &mut Builder, at: V3, hi: bool, dark: [f32; 3], acc: [f32; 3]) {
    let n = if hi { 40 } else { 24 };
    let p = |a: f32, k: f32, z: f32| {
        let (x, y) = eye_edge(a, k);
        at + v3(x, y, z)
    };
    let behind = at - v3(0., 0., 5.);
    let ang = |i: usize| i as f32 / n as f32 * TAU;
    for i in 0..n {
        let (a0, a1) = (ang(i), ang(i + 1));
        // The socket's wall, the raised faceted ring, the panel's edge.
        b.quad(
            p(a0, 1., -0.06),
            p(a1, 1., -0.06),
            p(a1, 1., 0.02),
            p(a0, 1., 0.02),
            dark,
            at,
        );
        b.quad(
            p(a0, 1., 0.02),
            p(a1, 1., 0.02),
            p(a1, 1.14, 0.06),
            p(a0, 1.14, 0.06),
            STEEL,
            behind,
        );
        b.quad(
            p(a0, 1.14, 0.06),
            p(a1, 1.14, 0.06),
            p(a1, 1.26, 0.02),
            p(a0, 1.26, 0.02),
            mulc(STEEL, 0.75),
            behind,
        );
        // The dark lens at the back of the socket.
        b.tri(
            at - v3(0., 0., 0.06),
            p(a0, 1., -0.06),
            p(a1, 1., -0.06),
            GLASS,
            Some(behind),
            false,
        );
    }
    if hi {
        for i in 0..12 {
            let q = p((i as f32 + 0.5) / 12. * TAU, 1.2, 0.05);
            b.sphere(M4::t(q.x, q.y, q.z) * M4::s1(0.05), STEEL, 6, 3);
        }
    }
    // The iris: six blades, each between the window's edge and its side of a hexagonal opening.
    let open = 0.21;
    let m = if hi { 6 } else { 3 };
    for k in 0..6 {
        let a = (90. + 60. * k as f32).to_radians();
        let corner = |da: f32| {
            let c = a + da.to_radians();
            at + v3(c.cos(), c.sin(), 0.) * (open / 30f32.to_radians().cos()) - v3(0., 0., 0.03)
        };
        let (h0, h1) = (corner(-30.), corner(30.));
        // Light steel, every other blade a shade darker, so the hexagonal opening reads.
        let col = if k % 2 == 0 {
            [0.55, 0.57, 0.62]
        } else {
            [0.44, 0.46, 0.51]
        };
        for i in 0..m {
            let (u0, u1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            let (e0, e1) = (
                p(a + (-30. + 60. * u0).to_radians(), 1., -0.03),
                p(a + (-30. + 60. * u1).to_radians(), 1., -0.03),
            );
            let (i0, i1) = (h0 + (h1 - h0) * u0, h0 + (h1 - h0) * u1);
            b.quad(i0, i1, e1, e0, col, behind);
        }
    }
    // The brow over it.
    b.bbox(
        M4::t(at.x, at.y + EYE[1] * 1.3 + 0.06, at.z + 0.02) * M4::rx(-0.3),
        v3(EYE[0] * 2.9, 0.12, 0.3),
        0.04,
        0.9,
        dark,
    );
    // The heat coils' fins under it, on a bracket, and a jet capacitor either side.
    let y = at.y - EYE[1] * 1.3 - 0.1;
    b.bbox(
        M4::t(at.x, y - 0.08, at.z),
        v3(0.8, 0.05, 0.1),
        0.01,
        1.,
        dark,
    );
    for i in 0..7 {
        let x = -0.3 + 0.1 * i as f32;
        b.bbox(
            M4::t(at.x + x, y, at.z + 0.01),
            v3(0.035, 0.13, 0.08),
            0.008,
            1.,
            STEEL,
        );
    }
    for s in [1., -1.] {
        let c = at + v3(s * 0.52, y - at.y, 0.03);
        b.rod(
            c - v3(0., 0.09, 0.),
            c + v3(0., 0.09, 0.),
            0.09,
            8,
            [0.3, 0.75, 0.66],
        );
        for dy in [-0.1, 0.1] {
            b.rod(
                c + v3(0., dy - 0.015, 0.),
                c + v3(0., dy + 0.015, 0.),
                0.12,
                8,
                STEEL,
            );
        }
    }
    // The tag, off-centre on the brow, on two links.
    let hook = at + v3(0.18, EYE[1] * 1.3, 0.16);
    for k in 0..2 {
        b.bbox(
            M4::t(hook.x, hook.y - 0.04 - 0.07 * k as f32, hook.z),
            v3(0.02, 0.06, 0.03),
            0.005,
            1.,
            STEEL,
        );
    }
    b.bbox(
        M4::t(hook.x, hook.y - 0.24, hook.z),
        v3(0.13, 0.16, 0.02),
        0.01,
        1.,
        acc,
    );
}
/// Slats across a vent: `k` thin bars in a frame.
fn vent(b: &mut Builder, m: M4, w: f32, h: f32, k: usize, col: [f32; 3]) {
    b.bbox(m, v3(w, h, 0.08), 0.03, 1., mulc(col, 0.6));
    for i in 0..k {
        let y = -h * 0.5 + h * (i as f32 + 0.5) / k as f32;
        b.bbox(
            m * t(0., y, 0.07) * M4::rx(-0.5),
            v3(w * 0.92, h / k as f32 * 0.55, 0.06),
            0.01,
            1.,
            col,
        );
    }
}

pub struct Parts {
    pub hip: Builder,
    pub uleg: Builder,
    pub lleg: Builder,
    pub foot: Builder,
    pub torso: Builder,
    pub arm: Builder,
    /// The gun on the arm, or the fist (PURPLE PUNCHER's), each hung where the box's was.
    pub barrel: Option<Builder>,
    pub fist: Option<Builder>,
    /// The shoulder pods, left (x > 0) then right, in the torso's frame, each on its hinge.
    pub pods: Option<[Builder; 2]>,
    /// The antenna, standing at its own origin; drawn at its socket.
    pub antenna: Option<Builder>,
    /// A toe's two segments, each standing at its own knuckle, pointing along z.
    pub toe1: Builder,
    pub toe2: Builder,
    /// Where the toes' knuckles sit, the near segment's length, and the pistons drawn live.
    pub toes: &'static [[f32; 4]],
    /// How many legs it stands on (each leg's parts are drawn that many times); counted by the
    /// triangle budget's tests.
    #[cfg_attr(not(test), allow(dead_code))]
    pub legs: usize,
    pub toe_len: f32,
    pub knee: Piston,
    pub ankle: Piston,
}
/// BARRY's three toes: where each knuckle sits on the foot (x, y, z) and which way it points.
pub const TOES: [[f32; 4]; 3] = [
    [-0.42, -0.3, 0.68, -0.35],
    [0., -0.3, 0.72, 0.],
    [0.42, -0.3, 0.68, 0.35],
];
/// The near segment's length: where the claw's knuckle is.
pub const TOE_1: f32 = 0.55;
/// A piston drawn live between two parts: `from` in the upper part's frame, `to` in the
/// lower's, a fat cylinder `fat` long from `from`, a rod the rest of the way.
#[derive(Clone, Copy)]
pub struct Piston {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub d: f32,
    pub fat: f32,
}
/// BARRY's: the knee (thigh to shin, behind) and the ankle (shin to heel).
pub const KNEE: Piston = Piston {
    from: [0., -0.5, -0.62],
    to: [0., -0.7, -0.58],
    d: 0.27,
    fat: 1.15,
};
pub const ANKLE: Piston = Piston {
    from: [0., -1.15, -0.62],
    to: [0., -0.02, -0.55],
    d: 0.22,
    fat: 0.7,
};
impl Parts {
    /// Triangles drawn for one whole mech: one hip and torso, two of everything else.
    #[cfg(test)]
    pub fn tris(&self) -> usize {
        self.hip.tris()
            + self.torso.tris()
            + self.pods.as_ref().map_or(0, |p| p[0].tris() + p[1].tris())
            + self.antenna.as_ref().map_or(0, |a| a.tris())
            + self.legs * self.toes.len() * (self.toe1.tris() + self.toe2.tris())
            + self.legs
                * [&self.uleg, &self.lleg, &self.foot]
                    .iter()
                    .map(|b| b.tris())
                    .sum::<usize>()
            + 2 * self.arm.tris()
            + 2 * [&self.barrel, &self.fist]
                .iter()
                .map(|b| b.as_ref().map_or(0, |b| b.tris()))
                .sum::<usize>()
    }
}

/// BARRY: forward knees, a square torso, a domed cockpit, missile pods on the shoulders.
pub fn barry(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Kestrel);
    let g = geo_for(Ch::Kestrel);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let hi = level >= 2;
    let n = if hi { 16 } else { 8 }; // sides on anything round
    let (l1, l2, w) = (g.l1, g.l2, g.girth);

    // The pelvis: a bevelled block, a spine up into the torso, armour hanging in front.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(2.4 * w, 0.9 * w, 1.5 * w), 0.16, 1., dark);
    hip.bbox(t(0., 0.5, -0.05), v3(1.1, 0.5, 1.1), 0.12, 0.85, col);
    hip.bbox(
        t(0., -0.3, 0.82 * w) * M4::rx(0.15),
        v3(1.0, 0.75, 0.22),
        0.06,
        1.2,
        col,
    );
    for s in [1., -1.] {
        hip.rod(
            v3(s * 1.2 * w, 0., 0.),
            v3(s * 1.4 * w, 0., 0.),
            0.75 * w,
            n,
            STEEL,
        );
    }
    if hi {
        vent(
            &mut hip,
            t(0., 0.05, -0.78 * w) * M4::ry(PI),
            1.4,
            0.55,
            4,
            dark,
        );
        for s in [1., -1.] {
            hip.bbox(
                t(s * 0.85, -0.38, 0.55) * M4::rz(s * 0.12),
                v3(0.55, 0.5, 0.18),
                0.05,
                1.,
                col,
            );
        }
    }

    // The thigh: a tapered core, an armour plate down the front, a piston down the back.
    let mut uleg = Builder::default();
    uleg.bbox(
        t(0., -l1 / 2., 0.),
        v3(0.95 * w, l1 + 0.2, 1.2 * w),
        0.14,
        0.88,
        col,
    );
    uleg.bbox(
        t(0., -l1 * 0.42, 0.66 * w) * M4::rx(-0.06),
        v3(1.05 * w, l1 * 0.72, 0.24),
        0.07,
        1.08,
        col,
    );
    uleg.sphere(M4::s1(1.3 * w), dark, n, n / 2);
    drum(
        &mut uleg,
        v3(0., -l1, 0.05),
        1.35 * w,
        1.15 * w,
        n,
        dark,
        STEEL,
    );
    uleg.bbox(
        t(0., -l1 + 0.05, 0.72 * w),
        v3(0.7, 0.6, 0.32),
        0.1,
        0.8,
        col,
    );
    // The knee piston is drawn live (`PISTONS`); here, the lug it hangs from.
    uleg.bbox(t(0., -0.5, -0.6 * w), v3(0.36, 0.36, 0.3), 0.06, 1., dark);
    if hi {
        for s in [1., -1.] {
            uleg.bbox(
                t(s * 0.5 * w, -l1 * 0.5, 0.1),
                v3(0.08, l1 * 0.55, 0.7),
                0.02,
                1.,
                dark,
            );
            for k in 0..3 {
                let y = -0.6 - k as f32 * 0.6;
                uleg.rod(
                    v3(s * 0.49 * w, y, 0.55),
                    v3(s * 0.57 * w, y, 0.55),
                    0.12,
                    6,
                    STEEL,
                );
            }
        }
    }

    // The shin: a core, a guard plate in front, a calf piston, the ankle ball.
    let mut lleg = Builder::default();
    lleg.bbox(
        t(0., -l2 / 2., -0.1),
        v3(0.8 * w, l2, 1.05 * w),
        0.12,
        1.08,
        col,
    );
    lleg.bbox(
        t(0., -l2 * 0.42, 0.48 * w) * M4::rx(0.08),
        v3(0.92 * w, l2 * 0.78, 0.28),
        0.08,
        0.9,
        col,
    );
    // Lugs for the knee piston's lower end and the ankle piston's upper end.
    lleg.bbox(t(0., -0.7, -0.56 * w), v3(0.34, 0.34, 0.3), 0.06, 1., dark);
    lleg.bbox(t(0., -1.15, -0.6 * w), v3(0.32, 0.32, 0.3), 0.06, 1., dark);
    lleg.sphere(t(0., -l2, -0.05) * M4::s1(1.0 * w), dark, n, n / 2);
    if hi {
        vent(
            &mut lleg,
            t(0., -l2 * 0.35, -0.66 * w) * M4::ry(PI),
            0.5,
            0.8,
            3,
            dark,
        );
        lleg.bbox(t(0., -0.25, 0.3), v3(0.85 * w, 0.35, 0.6), 0.08, 1., dark);
    }

    // The foot: a base, three splayed toes, a heel spur, a cuff round the ankle.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.12, 0.), v3(0., -0.2, 0.), 0.95 * w, n, col);
    foot.bbox(t(0., -0.25, 0.05), v3(1.25 * w, 0.36, 1.3), 0.1, 0.9, dark);
    // The toes are their own pieces, two joints each, so they can curl and grip (anim.rs).
    // Here: the knuckle housings they hinge from at the front of the base.
    for h in TOES {
        foot.rod(
            v3(h[0] - 0.22 * w, h[1] + 0.02, h[2]),
            v3(h[0] + 0.22 * w, h[1] + 0.02, h[2]),
            0.32,
            if hi { 10 } else { 8 },
            STEEL,
        );
    }
    // A toe, standing at its knuckle and pointing along z: the near segment, then the claw.
    let mut toe1 = Builder::default();
    toe1.bbox(
        t(0., 0., TOE_1 * 0.5),
        v3(0.36 * w, 0.3, TOE_1 + 0.08),
        0.07,
        0.85,
        dark,
    );
    toe1.rod(
        v3(-0.17 * w, 0.0, TOE_1),
        v3(0.17 * w, 0.0, TOE_1),
        0.24,
        if hi { 10 } else { 8 },
        STEEL,
    );
    let mut toe2 = Builder::default();
    toe2.bbox(
        t(0., -0.01, 0.24),
        v3(0.32 * w, 0.26, 0.52),
        0.06,
        0.8,
        dark,
    );
    toe2.bbox(
        t(0., -0.06, 0.55) * M4::rx(0.4),
        v3(0.24 * w, 0.18, 0.32),
        0.05,
        0.6,
        STEEL,
    );
    foot.bbox(
        t(0., -0.3, -0.75) * M4::rx(-0.2),
        v3(0.45 * w, 0.3, 0.75),
        0.07,
        0.8,
        dark,
    );
    // The ankle piston's heel lug.
    foot.bbox(t(0., -0.02, -0.52), v3(0.3, 0.3, 0.3), 0.06, 1., dark);

    // The torso: a bevelled hull, chest plates, a waist ring, the dome, the canopy, the pods.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.2, -0.1), v3(0., 0.35, -0.1), 2.1, n, dark);
    torso.bbox(t(0., 1.35, 0.), v3(3.2, 2.5, 2.4), 0.28, 0.92, col);
    for s in [1., -1.] {
        torso.bbox(
            t(s * 0.74, 1.55, 1.22) * M4::rx(-0.14) * M4::ry(s * 0.1),
            v3(1.3, 1.25, 0.24),
            0.08,
            0.9,
            col,
        );
        // Shoulder mounts the arms hang from.
        torso.bbox(t(s * 1.72, 2.0, 0.), v3(0.45, 0.85, 1.1), 0.1, 1., dark);
    }
    // The head: a helm with BARRY's one eye, as it is from inside (cockpit.rs): a wide
    // rounded-square window in a faceted, riveted ring, a six-blade iris over a dark lens, the
    // heat coils' fins under it, a jet capacitor either side of them, a brow over it, and the
    // tiny robots' maintenance tag hanging off the brow (the owner, 2026-11-29: the head should
    // match the aperture eye).
    torso.bbox(t(0., 2.95, 0.35), v3(1.9, 1.0, 1.4), 0.18, 0.92, col);
    torso.sphere(t(0., 3.45, 0.35) * M4::s(1.9, 0.5, 1.4), col, n, n / 2);
    // Proud of the head's face by its socket's depth, so the lens and blades show.
    eye(
        &mut torso,
        v3(BARRY_EYE[0], BARRY_EYE[1], BARRY_EYE[2]),
        hi,
        dark,
        acc,
    );
    // Each pod rides its own hinge, so they can bounce out of step (anim.rs). Left (x > 0)
    // first.
    let mut pods = [Builder::default(), Builder::default()];
    for (k, s) in [1., -1.].into_iter().enumerate() {
        let pods = &mut pods[k];
        let pod = t(s * 1.75, 3.0, -0.1);
        pods.bbox(pod, v3(1.25, 1.25, 1.45), 0.12, 1., acc);
        for i in 0..3 {
            for j in 0..3 {
                let (x, y) = ((i as f32 - 1.) * 0.34, (j as f32 - 1.) * 0.34);
                let at = pod.apply(v3(x, y, 0.7));
                pods.rod(
                    at - v3(0., 0., 0.1),
                    at + v3(0., 0., 0.04),
                    0.22,
                    if hi { 8 } else { 6 },
                    TUBE,
                );
            }
        }
        if hi {
            pods.bbox(pod * t(s * 0.66, 0., 0.), v3(0.1, 1.0, 1.2), 0.03, 1., dark);
            pods.bbox(pod * t(0., 0.66, -0.2), v3(1.0, 0.1, 0.9), 0.03, 1., dark);
        }
    }
    torso.bbox(t(0., 1.0, -1.38), v3(2.0, 1.6, 0.5), 0.12, 1., dark);
    vent(
        &mut torso,
        t(0., 1.0, -1.66) * M4::ry(PI),
        1.6,
        1.2,
        if hi { 6 } else { 4 },
        dark,
    );
    // The antenna is its own piece, so it can whip (anim.rs); its socket stays.
    torso.rod(v3(-0.6, 3.42, -0.4), v3(-0.6, 3.58, -0.4), 0.2, 8, dark);
    let mut antenna = Builder::default();
    antenna.rod(V3::ZERO, v3(-0.02, 1.4, -0.15), 0.05, 6, dark);
    if hi {
        for s in [1., -1.] {
            torso.rod(
                v3(s * 0.6, 0.6, -1.6),
                v3(s * 0.6, 0.6, -2.0),
                0.4,
                n,
                STEEL,
            );
            torso.bbox(
                t(s * 1.62, 0.8, 0.6) * M4::rz(s * 0.1),
                v3(0.2, 1.2, 1.0),
                0.05,
                1.,
                col,
            );
        }
        antenna.sphere(t(-0.02, 1.4, -0.15) * M4::s1(0.14), [1., 0.3, 0.2], 6, 3);
    }

    // The arm: the shoulder drum, the upper arm, a pauldron, a gun mount.
    let mut arm = Builder::default();
    drum(&mut arm, v3(0., 0.15, 0.), 1.4, 1.15, n, dark, STEEL);
    arm.bbox(t(0., -0.6, 0.1), v3(0.95, 1.6, 1.15), 0.12, 1.05, col);
    arm.bbox(t(0., 0.5, 0.05), v3(1.25, 0.5, 1.45), 0.12, 0.8, col);
    arm.bbox(t(0., -1.15, 0.35), v3(0.8, 0.6, 1.1), 0.1, 1., dark);
    if hi {
        for k in 0..3 {
            let y = -0.2 - k as f32 * 0.4;
            arm.bbox(t(0., y, 0.68), v3(0.7, 0.08, 0.06), 0.01, 1., dark);
        }
    }

    // The gun: a housing, a barrel, cooling rings, a muzzle. It ends where the box did (z 2.6).
    let mut barrel = Builder::default();
    barrel.bbox(t(0., -1.15, 0.85), v3(0.62, 0.62, 1.1), 0.1, 1., dark);
    barrel.rod(v3(0., -1.15, 1.3), v3(0., -1.15, 2.42), 0.34, n, STEEL);
    let rings: &[f32] = if hi {
        &[1.45, 1.6, 1.75, 1.9, 2.05]
    } else {
        &[1.5, 1.75, 2.0]
    };
    for &z in rings {
        barrel.rod(v3(0., -1.15, z), v3(0., -1.15, z + 0.06), 0.46, n, dark);
    }
    barrel.rod(v3(0., -1.15, 2.42), v3(0., -1.15, 2.6), 0.48, n, dark);
    if hi {
        barrel.rod(v3(0., -0.85, 0.5), v3(0., -0.85, 1.3), 0.14, 8, STEEL);
    }
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: Some(barrel),
        fist: None,
        pods: Some(pods),
        antenna: Some(antenna),
        toe1,
        toe2,
        toes: &TOES,
        legs: 2,
        toe_len: TOE_1,
        knee: KNEE,
        ankle: ANKLE,
    }
}

/// SKEDADDLE's toes: three long ones, splayed wide for grip at a sprint.
pub const SKED_TOES: [[f32; 4]; 3] = [
    [-0.4, -0.3, 0.62, -0.42],
    [0., -0.3, 0.72, 0.],
    [0.4, -0.3, 0.62, 0.42],
];
pub const SKED_TOE_1: f32 = 0.62;
/// SKEDADDLE's: the knee ram in front of the backward knee (thigh to shin), and the ankle ram
/// down the back of the shin to the heel. A bird leg's limb frame has +z toward the knee, which
/// points back, so the front is -z.
pub const SKED_KNEE: Piston = Piston {
    from: [0., -0.75, -0.62],
    to: [0., -0.75, -0.42],
    d: 0.22,
    fat: 1.0,
};
pub const SKED_ANKLE: Piston = Piston {
    from: [0., -0.9, 0.42],
    to: [0., 0.05, -0.5],
    d: 0.18,
    fat: 0.8,
};

/// SKEDADDLE: a lean sprinter on bird legs. A forward-leaning hull with a wraparound canopy and
/// gulping side intakes, a counterweight behind, thick thighs over slim shins, long
/// three-toed claws with a spur, slim arms with the LIL ZAPPERs, and two twitchy ears. Light
/// plates over an open frame: it runs fast, it breaks fast.
pub fn skedaddle(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Jackal);
    let g = geo_for(Ch::Jackal);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let hi = level >= 2;
    let n = if hi { 14 } else { 8 };
    let (l1, l2) = (g.l1, g.l2);

    // The pelvis: a narrow keel, hip balls at the sides.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(2.2, 0.85, 1.5), 0.14, 0.9, dark);
    hip.bbox(t(0., 0.45, 0.1), v3(1.2, 0.45, 1.0), 0.1, 0.8, col);
    for s in [1., -1.] {
        hip.rod(v3(s * 0.9, 0., 0.), v3(s * 1.25, 0., 0.), 0.8, n, STEEL);
    }
    // A counterweight behind (the owner, 2026-11-28: a tail was too much).
    hip.bbox(
        t(0., 0.1, -0.95) * M4::rx(-0.15),
        v3(1.3, 0.7, 0.6),
        0.1,
        0.8,
        col,
    );
    if hi {
        vent(&mut hip, t(0., 0.1, -1.27) * M4::ry(PI), 1.0, 0.45, 3, dark);
        vent(&mut hip, t(0., 0., 0.76), 1.2, 0.5, 3, dark);
    }

    // The thigh: thick, an armour shell on the outside and the front (-z: the knee points back).
    let mut uleg = Builder::default();
    uleg.sphere(M4::s1(1.4), dark, n, n / 2);
    uleg.bbox(
        t(0., -l1 * 0.48, -0.05),
        v3(1.1, l1 + 0.1, 1.35),
        0.16,
        0.72,
        col,
    );
    uleg.bbox(
        t(0., -l1 * 0.4, -0.66) * M4::rx(0.08),
        v3(1.15, l1 * 0.7, 0.22),
        0.06,
        0.8,
        col,
    );
    drum(&mut uleg, v3(0., -l1, 0.), 1.3, 1.05, n, dark, STEEL);
    // The knee ram's lug, in front.
    uleg.bbox(t(0., -0.75, -0.62), v3(0.3, 0.3, 0.28), 0.05, 1., dark);
    if hi {
        for s in [1., -1.] {
            uleg.bbox(
                t(s * 0.58, -l1 * 0.45, -0.1),
                v3(0.08, l1 * 0.6, 0.9),
                0.02,
                0.9,
                dark,
            );
        }
        for k in 0..3 {
            let y = -0.5 - k as f32 * 0.55;
            uleg.bbox(t(0., y, -0.78), v3(0.9, 0.07, 0.05), 0.01, 1., dark);
        }
    }

    // The shin: slim and long, an open frame of two struts round a core, a guard down the front,
    // the ankle ball.
    let mut lleg = Builder::default();
    lleg.bbox(t(0., -l2 * 0.5, 0.), v3(0.55, l2, 0.6), 0.1, 0.8, dark);
    for s in [1., -1.] {
        lleg.rod(
            v3(s * 0.34, -0.2, 0.1),
            v3(s * 0.3, -l2 + 0.25, 0.05),
            0.16,
            if hi { 8 } else { 6 },
            STEEL,
        );
    }
    lleg.bbox(
        t(0., -l2 * 0.42, -0.34) * M4::rx(-0.05),
        v3(0.7, l2 * 0.7, 0.16),
        0.05,
        0.7,
        col,
    );
    lleg.bbox(t(0., -0.75, -0.42), v3(0.28, 0.28, 0.26), 0.05, 1., dark);
    lleg.bbox(t(0., -0.9, 0.42), v3(0.26, 0.26, 0.26), 0.05, 1., dark);
    lleg.sphere(t(0., -l2, 0.) * M4::s1(0.8), dark, n, n / 2);
    if hi {
        lleg.bbox(t(0., -0.25, 0.), v3(0.8, 0.35, 0.75), 0.08, 0.9, col);
        for k in 0..4 {
            let y = -0.9 - k as f32 * 0.35;
            lleg.bbox(t(0., y, -0.44), v3(0.5, 0.05, 0.04), 0.01, 1., dark);
        }
    }

    // The foot: a cuff, a narrow pad, the knuckles, a long spur behind.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.15, 0.), v3(0., -0.18, 0.), 0.75, n, col);
    foot.bbox(t(0., -0.25, 0.1), v3(1.0, 0.32, 1.1), 0.09, 0.85, dark);
    for h in SKED_TOES {
        foot.rod(
            v3(h[0] - 0.17, h[1] + 0.02, h[2]),
            v3(h[0] + 0.17, h[1] + 0.02, h[2]),
            0.28,
            if hi { 10 } else { 8 },
            STEEL,
        );
    }
    foot.bbox(
        t(0., -0.28, -0.8) * M4::rx(-0.3),
        v3(0.26, 0.24, 0.85),
        0.05,
        0.5,
        dark,
    );
    foot.bbox(
        t(0., -0.4, -1.2) * M4::rx(0.5),
        v3(0.18, 0.14, 0.35),
        0.03,
        0.4,
        STEEL,
    );
    foot.bbox(t(0., 0.05, -0.5), v3(0.26, 0.26, 0.26), 0.05, 1., dark);
    // A toe: a long slim segment, then a hooked claw.
    let mut toe1 = Builder::default();
    toe1.bbox(
        t(0., 0., SKED_TOE_1 * 0.5),
        v3(0.28, 0.24, SKED_TOE_1 + 0.06),
        0.06,
        0.8,
        dark,
    );
    toe1.rod(
        v3(-0.13, 0., SKED_TOE_1),
        v3(0.13, 0., SKED_TOE_1),
        0.2,
        if hi { 8 } else { 6 },
        STEEL,
    );
    let mut toe2 = Builder::default();
    toe2.bbox(t(0., -0.02, 0.22), v3(0.24, 0.2, 0.46), 0.05, 0.7, dark);
    toe2.bbox(
        t(0., -0.1, 0.52) * M4::rx(0.6),
        v3(0.16, 0.14, 0.36),
        0.03,
        0.4,
        STEEL,
    );

    // The torso: a wedge leaning into the run, the canopy wrapped round the front, intakes at
    // the sides, cooling fins behind, the ears' socket on top.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.2, 0.), v3(0., 0.3, 0.), 1.7, n, dark);
    torso.bbox(
        t(0., 1.25, -0.1) * M4::rx(0.08),
        v3(2.9, 2.2, 2.4),
        0.24,
        0.78,
        col,
    );
    torso.bbox(
        t(0., 0.75, 1.25) * M4::rx(0.45),
        v3(2.0, 1.1, 0.9),
        0.14,
        0.7,
        col,
    );
    // The canopy, a dome of glass with a frame over it.
    torso.sphere(t(0., 2.2, 1.05) * M4::s(1.0, 0.55, 0.85), GLASS, n, n / 2);
    torso.rod(v3(0., 2.75, 0.4), v3(0., 2.3, 1.85), 0.09, 6, dark);
    for s in [1., -1.] {
        // The intakes: a cowl and a dark throat.
        let at = v3(s * 1.5, 1.35, 0.5);
        torso.rod(at - v3(0., 0., 0.9), at + v3(0., 0., 0.5), 0.78, n, col);
        torso.rod(at + v3(0., 0., 0.45), at + v3(0., 0., 0.52), 0.6, n, TUBE);
        // Shoulder mounts.
        torso.bbox(t(s * 1.6, 2.0, -0.2), v3(0.4, 0.7, 0.9), 0.08, 1., dark);
        // Cooling fins, raked back.
        torso.bbox(
            t(s * 0.55, 2.55, -0.9) * M4::rx(-0.5) * M4::rz(s * 0.12),
            v3(0.08, 0.9, 0.9),
            0.02,
            0.6,
            acc,
        );
    }
    torso.bbox(t(0., 1.0, -1.45), v3(1.8, 1.4, 0.5), 0.1, 0.9, dark);
    torso.rod(v3(0., 2.35, -0.3), v3(0., 2.55, -0.3), 0.22, 8, dark);
    if hi {
        vent(
            &mut torso,
            t(0., 1.0, -1.72) * M4::ry(PI),
            1.4,
            1.0,
            5,
            dark,
        );
        for s in [1., -1.] {
            torso.bbox(
                t(s * 1.0, 1.55, 1.12) * M4::rx(-0.1) * M4::ry(s * 0.35),
                v3(0.7, 1.0, 0.16),
                0.05,
                0.85,
                col,
            );
            torso.rod(
                v3(s * 1.5, 1.35, -0.5),
                v3(s * 1.5, 1.35, -0.75),
                0.5,
                n,
                STEEL,
            );
            for k in 0..3 {
                let z = -0.1 + k as f32 * 0.25;
                torso.rod(
                    v3(s * 1.5, 1.35, z),
                    v3(s * 1.5, 1.35, z + 0.05),
                    0.84,
                    n,
                    dark,
                );
            }
        }
        torso.bbox(
            t(0., 2.0, 1.72) * M4::rx(-0.5),
            v3(0.9, 0.1, 0.2),
            0.02,
            1.,
            dark,
        );
    }
    // The ears: two thin aerials in a V from one socket, so they twitch together (anim.rs).
    let mut antenna = Builder::default();
    for s in [1., -1.] {
        antenna.rod(V3::ZERO, v3(s * 0.35, 1.1, -0.35), 0.045, 5, dark);
        if hi {
            antenna.sphere(t(s * 0.35, 1.1, -0.35) * M4::s1(0.1), acc, 6, 3);
        }
    }

    // The arm: a small shoulder drum and a slim strut: two rods and a light plate.
    let mut arm = Builder::default();
    drum(&mut arm, v3(0., 0.15, 0.), 1.0, 0.9, n, dark, STEEL);
    for z in [-0.2, 0.35] {
        arm.rod(
            v3(0., 0.0, z),
            v3(0., -1.0, z),
            0.16,
            if hi { 8 } else { 6 },
            STEEL,
        );
    }
    arm.bbox(t(0.2, -0.5, 0.08), v3(0.12, 1.0, 0.8), 0.03, 0.85, col);
    arm.bbox(t(0., -1.15, 0.2), v3(0.6, 0.5, 0.8), 0.08, 1., dark);

    // The gun (a LIL ZAPPER): a slim housing, an emitter, two focusing rings, a lens. It ends
    // where the box did (z 2.6).
    let mut barrel = Builder::default();
    barrel.bbox(t(0., -1.15, 0.8), v3(0.5, 0.5, 1.0), 0.08, 0.9, dark);
    barrel.rod(v3(0., -1.15, 1.25), v3(0., -1.15, 2.45), 0.22, n, STEEL);
    for z in if hi {
        &[1.6, 1.95, 2.25][..]
    } else {
        &[1.8][..]
    } {
        barrel.rod(v3(0., -1.15, *z), v3(0., -1.15, z + 0.05), 0.34, n, dark);
    }
    barrel.rod(v3(0., -1.15, 2.45), v3(0., -1.15, 2.6), 0.36, n, dark);
    barrel.rod(v3(0., -1.15, 2.59), v3(0., -1.15, 2.61), 0.22, n, GLASS);
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: Some(barrel),
        fist: None,
        pods: None,
        antenna: Some(antenna),
        toe1,
        toe2,
        toes: &SKED_TOES,
        legs: 2,
        toe_len: SKED_TOE_1,
        knee: SKED_KNEE,
        ankle: SKED_ANKLE,
    }
}

/// PURPLE PUNCHER's toes: three short thick ones on a broad foot. It stomps; it doesn't grab.
pub const PUNCH_TOES: [[f32; 4]; 3] = [
    [-0.58, -0.3, 0.86, -0.22],
    [0., -0.3, 0.92, 0.],
    [0.58, -0.3, 0.86, 0.22],
];
pub const PUNCH_TOE_1: f32 = 0.42;
/// PURPLE PUNCHER's wrecking ball: its centre in the arm's frame and its radius. Flying, it is
/// drawn with this point at the ball's place in the sim.
pub const BALL: [f32; 3] = [0., -2.35, 0.3];
pub const BALL_R: f32 = 1.05;
/// PURPLE PUNCHER's: BARRY's layout, thicker, for its girth.
pub const PUNCH_KNEE: Piston = Piston {
    from: [0., -0.55, -0.84],
    to: [0., -0.75, -0.8],
    d: 0.36,
    fat: 1.1,
};
pub const PUNCH_ANKLE: Piston = Piston {
    from: [0., -1.2, -0.84],
    to: [0., -0.02, -0.72],
    d: 0.3,
    fat: 0.7,
};

/// PURPLE PUNCHER: a heavyweight. A barrel chest under huge rounded shoulders, a low flat head
/// with an eye slit under a brow, a belt with a big buckle, thick legs on broad flat feet,
/// short thick arms, and two big fists in its purple. The BIG BOOMER sits low in the chest,
/// the FIRECRACKERS on the right shoulder. Wider than tall.
pub fn puncher(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Puncher);
    let g = geo_for(Ch::Puncher);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let acc_dk = mulc(acc, 0.65);
    let hi = level >= 2;
    let n = if hi { 16 } else { 8 };
    let (l1, l2, w) = (g.l1, g.l2, g.girth);

    // The pelvis: a broad block, the belt round it with its buckle, armour skirts.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(2.3 * w, 0.9 * w, 1.5 * w), 0.16, 1., dark);
    hip.bbox(t(0., 0.15, 0.), v3(2.45 * w, 0.42, 1.62 * w), 0.08, 1., col);
    hip.bbox(t(0., 0.15, 0.84 * w), v3(0.9, 0.62, 0.18), 0.06, 1., acc);
    for s in [1., -1.] {
        hip.rod(
            v3(s * 1.15 * w, 0., 0.),
            v3(s * 1.35 * w, 0., 0.),
            0.75 * w,
            n,
            STEEL,
        );
    }
    if hi {
        hip.bbox(t(0., 0.15, 0.95 * w), v3(0.5, 0.3, 0.08), 0.03, 1., acc_dk);
        for s in [1., -1.] {
            hip.bbox(
                t(s * 0.85 * w, -0.45, 0.62 * w) * M4::rz(s * 0.1) * M4::rx(0.1),
                v3(0.8, 0.6, 0.18),
                0.05,
                1.,
                col,
            );
        }
        vent(
            &mut hip,
            t(0., 0., -0.78 * w) * M4::ry(PI),
            1.6,
            0.5,
            4,
            dark,
        );
    }

    // The thigh: massive, an armour plate down the front, rivets, the knee drum.
    let mut uleg = Builder::default();
    uleg.bbox(
        t(0., -l1 / 2., 0.),
        v3(1.0 * w, l1 + 0.2, 1.2 * w),
        0.16,
        0.9,
        col,
    );
    uleg.bbox(
        t(0., -l1 * 0.42, 0.66 * w) * M4::rx(-0.06),
        v3(1.1 * w, l1 * 0.74, 0.26),
        0.08,
        1.05,
        col,
    );
    uleg.sphere(M4::s1(1.3 * w), dark, n, n / 2);
    drum(
        &mut uleg,
        v3(0., -l1, 0.05),
        1.35 * w,
        1.2 * w,
        n,
        dark,
        STEEL,
    );
    uleg.bbox(
        t(0., -l1 + 0.05, 0.74 * w),
        v3(0.8 * w, 0.62, 0.34),
        0.1,
        0.8,
        col,
    );
    uleg.bbox(t(0., -0.55, -0.82), v3(0.44, 0.44, 0.36), 0.07, 1., dark);
    if hi {
        for k in 0..3 {
            for s in [1., -1.] {
                uleg.sphere(
                    t(s * 0.4 * w, -0.5 - k as f32 * 0.6, 0.82 * w) * M4::s1(0.07),
                    STEEL,
                    6,
                    3,
                );
            }
        }
        for s in [1., -1.] {
            uleg.bbox(
                t(s * 0.52 * w, -l1 * 0.5, 0.),
                v3(0.08, l1 * 0.6, 0.9 * w),
                0.02,
                1.,
                dark,
            );
        }
    }

    // The shin: a thick column, a guard in front, the calf, the ankle ball.
    let mut lleg = Builder::default();
    lleg.bbox(
        t(0., -l2 / 2., -0.1),
        v3(0.85 * w, l2, 1.1 * w),
        0.14,
        1.12,
        col,
    );
    lleg.bbox(
        t(0., -l2 * 0.42, 0.5 * w) * M4::rx(0.08),
        v3(0.95 * w, l2 * 0.78, 0.3),
        0.09,
        0.9,
        col,
    );
    lleg.bbox(t(0., -0.75, -0.8), v3(0.42, 0.42, 0.36), 0.07, 1., dark);
    lleg.bbox(t(0., -1.2, -0.84), v3(0.4, 0.4, 0.36), 0.07, 1., dark);
    lleg.sphere(t(0., -l2, -0.05) * M4::s1(1.0 * w), dark, n, n / 2);
    if hi {
        vent(
            &mut lleg,
            t(0., -l2 * 0.4, -0.7 * w) * M4::ry(PI),
            0.6,
            0.8,
            3,
            dark,
        );
        lleg.bbox(t(0., -0.25, 0.3), v3(0.9 * w, 0.4, 0.7), 0.08, 1., dark);
    }

    // The foot: broad and flat, the knuckles of three stubby toes, a heel block.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.12, 0.), v3(0., -0.2, 0.), 1.0 * w, n, col);
    foot.bbox(t(0., -0.25, 0.1), v3(1.35 * w, 0.38, 1.55), 0.1, 0.92, dark);
    for h in PUNCH_TOES {
        foot.rod(
            v3(h[0] - 0.26, h[1] + 0.02, h[2]),
            v3(h[0] + 0.26, h[1] + 0.02, h[2]),
            0.34,
            if hi { 10 } else { 8 },
            STEEL,
        );
    }
    foot.bbox(t(0., -0.28, -0.82), v3(1.0, 0.34, 0.6), 0.08, 0.85, dark);
    foot.bbox(t(0., -0.02, -0.7), v3(0.38, 0.38, 0.36), 0.07, 1., dark);
    let mut toe1 = Builder::default();
    toe1.bbox(
        t(0., 0., PUNCH_TOE_1 * 0.5),
        v3(0.5, 0.34, PUNCH_TOE_1 + 0.08),
        0.08,
        0.9,
        dark,
    );
    toe1.rod(
        v3(-0.22, 0., PUNCH_TOE_1),
        v3(0.22, 0., PUNCH_TOE_1),
        0.28,
        if hi { 10 } else { 8 },
        STEEL,
    );
    let mut toe2 = Builder::default();
    toe2.bbox(t(0., -0.02, 0.18), v3(0.46, 0.3, 0.4), 0.07, 0.8, dark);
    toe2.bbox(
        t(0., -0.08, 0.4) * M4::rx(0.3),
        v3(0.4, 0.2, 0.2),
        0.05,
        0.7,
        STEEL,
    );

    // The torso: a barrel chest, shoulders like fridges, a low flat head with its slit and
    // brow, the BIG BOOMER in the chest, the FIRECRACKERS on the right shoulder.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.2, -0.1), v3(0., 0.3, -0.1), 2.6, n, dark);
    torso.bbox(t(0., 1.2, 0.), v3(4.2, 2.4, 2.9), 0.32, 0.9, col);
    torso.bbox(
        t(0., 1.35, 1.4) * M4::rx(-0.1),
        v3(3.0, 1.6, 0.3),
        0.1,
        0.9,
        col,
    );
    for s in [1., -1.] {
        // The shoulders: a big rounded mass, a cap of armour over it.
        let at = t(s * 2.35, 1.85, -0.05);
        torso.bbox(at, v3(1.7, 1.8, 2.3), 0.4, 0.9, dark);
        torso.bbox(
            at * t(s * 0.1, 0.35, 0.) * M4::rz(s * -0.2),
            v3(1.7, 0.6, 2.5),
            0.2,
            0.85,
            col,
        );
        torso.bbox(
            at * t(s * 0.15, 0.68, 0.) * M4::rz(s * -0.2),
            v3(1.2, 0.16, 2.0),
            0.05,
            0.9,
            acc,
        );
    }
    // The head: low and flat, sunk between the shoulders.
    torso.bbox(t(0., 2.55, 0.25), v3(1.9, 0.6, 1.7), 0.16, 0.85, col);
    torso.bbox(t(0., 2.0, 1.25), v3(2.2, 0.7, 0.6), 0.12, 0.9, col);
    torso.bbox(t(0., 1.8, 1.53), v3(2.3, 0.24, 0.08), 0.02, 1., GLASS);
    torso.bbox(
        t(0., 2.03, 1.56) * M4::rx(-0.25),
        v3(2.5, 0.16, 0.3),
        0.05,
        1.,
        dark,
    );
    // The BIG BOOMER: a housing in the chest, a short fat barrel, a muzzle.
    torso.bbox(t(-0.9, 0.9, 1.45), v3(0.7, 0.7, 0.4), 0.08, 1., dark);
    torso.rod(v3(-0.9, 0.9, 1.5), v3(-0.9, 0.9, 2.2), 0.42, n, STEEL);
    torso.rod(v3(-0.9, 0.9, 2.2), v3(-0.9, 0.9, 2.35), 0.56, n, dark);
    // The FIRECRACKERS: a box on the right shoulder, six tubes.
    torso.bbox(t(-1.25, 2.55, 0.1), v3(1.0, 0.7, 1.2), 0.08, 1., acc);
    for i in 0..3 {
        for j in 0..2 {
            let at = v3(-1.25 + (i as f32 - 1.) * 0.28, 2.42 + j as f32 * 0.28, 0.72);
            torso.rod(at - v3(0., 0., 0.1), at + v3(0., 0., 0.04), 0.18, 6, TUBE);
        }
    }
    torso.bbox(t(0., 0.95, -1.62), v3(2.8, 1.6, 0.5), 0.12, 1., dark);
    if hi {
        vent(
            &mut torso,
            t(0., 0.95, -1.9) * M4::ry(PI),
            2.2,
            1.2,
            6,
            dark,
        );
        for s in [1., -1.] {
            // Exhaust stacks behind the shoulders.
            torso.rod(
                v3(s * 1.1, 1.8, -1.45),
                v3(s * 1.1, 3.0, -1.6),
                0.36,
                n,
                STEEL,
            );
            torso.rod(
                v3(s * 1.1, 2.95, -1.59),
                v3(s * 1.1, 3.1, -1.61),
                0.42,
                n,
                dark,
            );
            // Pectoral plates and their bolts.
            torso.bbox(
                t(s * 0.95, 1.1, 1.58) * M4::ry(s * 0.12),
                v3(1.2, 0.9, 0.12),
                0.04,
                0.9,
                col,
            );
            for k in 0..2 {
                torso.sphere(
                    t(s * (0.55 + k as f32 * 0.8), 1.5, 1.66) * M4::s1(0.07),
                    STEEL,
                    6,
                    3,
                );
            }
        }
        torso.bbox(t(-1.25, 2.95, 0.1), v3(0.8, 0.08, 1.0), 0.02, 1., acc_dk);
    }

    // The arm: a big shoulder drum, a short thick upper arm, an elbow, a forearm into the wrist.
    let mut arm = Builder::default();
    drum(&mut arm, v3(0., 0.15, 0.), 1.75, 1.5, n, dark, STEEL);
    arm.bbox(t(0., -0.45, 0.1), v3(1.3, 1.2, 1.4), 0.16, 0.92, col);
    arm.sphere(t(0., -0.95, 0.15) * M4::s1(1.05), dark, n, n / 2);
    arm.bbox(t(0., -0.95, 0.2), v3(1.25, 0.5, 1.35), 0.12, 1., col);
    if hi {
        for s in [1., -1.] {
            arm.rod(
                v3(s * 0.6, -0.2, -0.45),
                v3(s * 0.55, -0.95, -0.45),
                0.16,
                8,
                STEEL,
            );
        }
        arm.bbox(t(0., 0.6, 0.05), v3(1.55, 0.45, 1.6), 0.12, 0.85, col);
    }

    // The fist: a wrecking ball in the accent, bigger than the arm (the owner, 2026-11-28: the
    // fists are wrecking balls on chains). Knuckle studs across its face, a steel band round
    // it, and the shackle the chain runs from, docked in a socket at the wrist.
    let mut fist = Builder::default();
    fist.rod(v3(0., -1.0, 0.3), v3(0., -1.3, 0.3), 1.15, n, dark);
    fist.rod(v3(0., -1.3, 0.3), v3(0., -1.42, 0.3), 0.5, n, STEEL);
    fist.sphere(
        t(BALL[0], BALL[1], BALL[2]) * M4::s1(2. * BALL_R),
        acc,
        n,
        n / 2,
    );
    fist.rod(
        v3(BALL[0], BALL[1] - 0.12, BALL[2]),
        v3(BALL[0], BALL[1] + 0.12, BALL[2]),
        BALL_R * 2.08,
        n,
        STEEL,
    );
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.36;
        for y in [-0.25, 0.22] {
            fist.sphere(
                t(x, BALL[1] + y, BALL[2] + BALL_R * 0.93) * M4::s1(0.16),
                acc_dk,
                if hi { 8 } else { 5 },
                if hi { 4 } else { 3 },
            );
        }
    }
    if hi {
        for k in 0..8 {
            let a = k as f32 / 8. * TAU;
            fist.sphere(
                t(
                    BALL[0] + a.cos() * BALL_R * 1.04,
                    BALL[1],
                    BALL[2] + a.sin() * BALL_R * 1.04,
                ) * M4::s1(0.07),
                dark,
                6,
                3,
            );
        }
        fist.bbox(
            t(BALL[0], BALL[1] + BALL_R * 0.98, BALL[2]),
            v3(0.18, 0.3, 0.5),
            0.05,
            1.,
            STEEL,
        );
    }
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: None,
        fist: Some(fist),
        pods: None,
        antenna: None,
        toe1,
        toe2,
        toes: &PUNCH_TOES,
        legs: 2,
        toe_len: PUNCH_TOE_1,
        knee: PUNCH_KNEE,
        ankle: PUNCH_ANKLE,
    }
}

/// SLOWPOKE's: under each leg, from the thigh's underside to the shin's, and down the shin to
/// the foot. A quad's knee bends outward, so the limb's +z is out and these sit at -z, inside.
pub const SLOW_KNEE: Piston = Piston {
    from: [0., -0.6, -0.5],
    to: [0., -0.55, -0.38],
    d: 0.3,
    fat: 1.0,
};
pub const SLOW_ANKLE: Piston = Piston {
    from: [0., -1.0, -0.36],
    to: [0., 0.1, -0.5],
    d: 0.22,
    fat: 0.8,
};

/// SLOWPOKE: a siege tortoise. A low, plated carapace with a sloped glacis, side skirts and a
/// row of raised shell plates, big hip drums at its four corners, an engine block and stacks
/// behind; four arched, armoured legs on broad elephant pads; a squat turret on a ring, its eye
/// a wide visor between two heavy pillars under a brow; the ANGRY BEES box on the turret's back;
/// the guns in sponsons either side (BIG BOOMER right, BIG ZAPPER left). Four legs. Slow. Does
/// not stop.
pub fn slowpoke(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Warden);
    let g = geo_for(Ch::Warden);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let hi = level >= 2;
    let n = if hi { 14 } else { 8 };
    let (l1, l2) = (g.l1, g.l2);

    // The carapace (the hips): a wide bevelled hull, a sloped glacis in front, skirts along
    // the sides, a ridge of shell plates on top, the hip drums at the corners, the engine
    // behind.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(3.4, 1.3, 4.4), 0.25, 0.86, col);
    hip.bbox(
        t(0., 0.15, 2.35) * M4::rx(0.55),
        v3(2.6, 1.1, 0.4),
        0.1,
        0.85,
        col,
    );
    hip.bbox(t(0., -0.35, 2.45), v3(2.2, 0.6, 0.5), 0.08, 0.9, dark);
    for s in [1., -1.] {
        hip.bbox(
            t(s * 1.78, -0.35, 0.) * M4::rz(s * 0.12),
            v3(0.18, 0.9, 3.2),
            0.04,
            0.95,
            col,
        );
        for sz in [1., -1.] {
            hip.sphere(t(s * 1.4, 0., sz * 1.6) * M4::s1(1.25), dark, n, n / 2);
            hip.rod(
                v3(s * 1.1, 0., sz * 1.6),
                v3(s * 1.75, 0., sz * 1.6),
                0.95,
                n,
                STEEL,
            );
        }
    }
    // The engine behind, two stacks.
    hip.bbox(t(0., 0.2, -2.35), v3(2.6, 1.0, 0.6), 0.1, 0.9, dark);
    for s in [1., -1.] {
        hip.rod(
            v3(s * 0.8, 0.4, -2.55),
            v3(s * 0.8, 1.5, -2.7),
            0.32,
            n,
            STEEL,
        );
        hip.rod(
            v3(s * 0.8, 1.45, -2.69),
            v3(s * 0.8, 1.6, -2.72),
            0.4,
            n,
            dark,
        );
    }
    if hi {
        // Shell plates along the back, lapped like a tortoise's.
        for k in 0..4 {
            let z = 1.4 - k as f32 * 0.95;
            for s in [1., -1.] {
                hip.bbox(
                    t(s * 0.85, 0.72, z) * M4::rz(s * -0.18) * M4::rx(0.12),
                    v3(1.2, 0.16, 0.9),
                    0.05,
                    0.8,
                    if k % 2 == 0 { col } else { mulc(col, 0.85) },
                );
            }
        }
        vent(&mut hip, t(0., 0.25, -2.66) * M4::ry(PI), 2.0, 0.7, 4, dark);
        for s in [1., -1.] {
            hip.rod(
                v3(s * 1.0, -0.2, 2.75),
                v3(s * 1.0, -0.2, 2.95),
                0.18,
                6,
                STEEL,
            );
        }
    }

    // The thigh: arched and armoured, a plate along its top, the knee drum.
    let mut uleg = Builder::default();
    uleg.bbox(
        t(0., -l1 * 0.5, 0.),
        v3(0.85, l1 + 0.2, 0.95),
        0.14,
        0.85,
        col,
    );
    uleg.bbox(
        t(0., -l1 * 0.45, 0.52) * M4::rx(-0.05),
        v3(1.0, l1 * 0.8, 0.22),
        0.06,
        0.9,
        col,
    );
    drum(&mut uleg, v3(0., -l1, 0.), 1.2, 1.0, n, dark, STEEL);
    uleg.bbox(t(0., -0.6, -0.5), v3(0.34, 0.34, 0.3), 0.06, 1., dark);
    if hi {
        for k in 0..3 {
            uleg.bbox(
                t(0., -0.45 - k as f32 * 0.55, 0.66),
                v3(0.8, 0.07, 0.05),
                0.01,
                1.,
                dark,
            );
        }
    }

    // The shin: a tapered column, a guard on its outer face, the ankle.
    let mut lleg = Builder::default();
    lleg.bbox(t(0., -l2 * 0.5, 0.), v3(0.7, l2, 0.78), 0.12, 0.7, col);
    lleg.bbox(
        t(0., -l2 * 0.4, 0.42),
        v3(0.8, l2 * 0.7, 0.2),
        0.06,
        0.75,
        col,
    );
    lleg.bbox(t(0., -0.55, -0.38), v3(0.32, 0.32, 0.28), 0.06, 1., dark);
    lleg.bbox(t(0., -1.0, -0.36), v3(0.28, 0.28, 0.26), 0.05, 1., dark);
    lleg.sphere(t(0., -l2, 0.) * M4::s1(0.8), dark, n, n / 2);
    if hi {
        vent(
            &mut lleg,
            t(0., -l2 * 0.35, -0.42) * M4::ry(PI),
            0.45,
            0.7,
            3,
            dark,
        );
    }

    // The foot: a broad round pad, a cuff, claw ridges round its front.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.15, 0.), v3(0., -0.15, 0.), 0.8, n, col);
    foot.rod(v3(0., -0.12, 0.), v3(0., -0.35, 0.), 1.35, n, dark);
    for k in 0..5 {
        let a = (k as f32 - 2.) * 0.45;
        foot.bbox(
            t(a.sin() * 0.62, -0.3, a.cos() * 0.62) * M4::ry(a),
            v3(0.16, 0.14, 0.3),
            0.03,
            0.6,
            STEEL,
        );
    }
    foot.bbox(t(0., 0.1, -0.5), v3(0.28, 0.28, 0.26), 0.05, 1., dark);

    // The turret: a ring, a squat bevelled house, the eye a wide visor between two pillars
    // under a brow, a short antenna's socket, the ANGRY BEES box behind.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.15, 0.), v3(0., 0.2, 0.), 2.6, n, dark);
    torso.bbox(t(0., 0.85, 0.), v3(2.6, 1.3, 2.6), 0.22, 0.85, col);
    // The visor between its pillars, and the brow.
    torso.bbox(t(0., 0.95, 1.26), v3(1.5, 0.38, 0.12), 0.05, 1., GLASS);
    for s in [1., -1.] {
        torso.bbox(t(s * 0.9, 0.9, 1.25), v3(0.32, 0.9, 0.36), 0.06, 0.9, dark);
    }
    torso.bbox(
        t(0., 1.32, 1.28) * M4::rx(-0.3),
        v3(2.1, 0.16, 0.36),
        0.05,
        0.95,
        dark,
    );
    torso.bbox(t(0., 0.55, 1.3), v3(1.6, 0.18, 0.16), 0.04, 1., dark);
    // The ANGRY BEES box, eight tubes.
    let bees = t(0., 1.75, -0.35);
    torso.bbox(bees, v3(1.8, 0.75, 1.5), 0.1, 1., acc);
    for i in 0..4 {
        for j in 0..2 {
            let at = bees.apply(v3((i as f32 - 1.5) * 0.4, (j as f32 - 0.5) * 0.3, 0.76));
            torso.rod(
                at - v3(0., 0., 0.1),
                at + v3(0., 0., 0.04),
                0.22,
                if hi { 8 } else { 6 },
                TUBE,
            );
        }
    }
    torso.rod(v3(0.8, 1.4, -0.9), v3(0.8, 1.6, -0.9), 0.18, 8, dark);
    torso.bbox(t(0., 0.8, -1.32), v3(1.8, 0.9, 0.2), 0.05, 1., dark);
    if hi {
        vent(
            &mut torso,
            t(0., 0.8, -1.44) * M4::ry(PI),
            1.5,
            0.7,
            4,
            dark,
        );
        torso.bbox(
            t(0., 2.15, -0.35),
            v3(1.6, 0.06, 1.3),
            0.02,
            1.,
            mulc(acc, 0.7),
        );
        for s in [1., -1.] {
            torso.bbox(
                t(s * 1.33, 0.85, 0.3) * M4::rz(s * 0.08),
                v3(0.12, 0.9, 1.7),
                0.03,
                0.9,
                col,
            );
        }
    }
    // A short whip antenna, so it sways (anim.rs).
    let mut antenna = Builder::default();
    antenna.rod(V3::ZERO, v3(0., 1.1, -0.05), 0.05, 6, dark);
    if hi {
        antenna.sphere(t(0., 1.1, -0.05) * M4::s1(0.12), acc, 6, 3);
    }

    // The arm: a sponson, a drum on the turret's side with an armoured housing.
    let mut arm = Builder::default();
    drum(&mut arm, V3::ZERO, 1.15, 0.9, n, dark, STEEL);
    arm.bbox(t(0., -0.35, 0.25), v3(0.85, 1.0, 1.5), 0.12, 0.85, col);
    if hi {
        arm.bbox(t(0., 0.15, 0.35), v3(0.95, 0.12, 1.4), 0.03, 1., dark);
    }

    // The gun: a housing, a long heavy barrel, a muzzle brake. It ends where the box did
    // (z 2.8, at y -0.5).
    let mut barrel = Builder::default();
    barrel.bbox(t(0., -0.5, 0.95), v3(0.5, 0.5, 0.9), 0.08, 1., dark);
    barrel.rod(v3(0., -0.5, 1.3), v3(0., -0.5, 2.6), 0.3, n, STEEL);
    barrel.rod(v3(0., -0.5, 2.55), v3(0., -0.5, 2.8), 0.44, n, dark);
    if hi {
        for z in [1.55, 1.9, 2.25] {
            barrel.rod(v3(0., -0.5, z), v3(0., -0.5, z + 0.06), 0.4, n, dark);
        }
        for s in [1., -1.] {
            barrel.bbox(t(s * 0.2, -0.5, 2.68), v3(0.06, 0.2, 0.12), 0.01, 1., STEEL);
        }
    }
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: Some(barrel),
        fist: None,
        pods: None,
        antenna: Some(antenna),
        toe1: Builder::default(),
        toe2: Builder::default(),
        toes: &[],
        legs: 4,
        toe_len: 0.,
        knee: SLOW_KNEE,
        ankle: SLOW_ANKLE,
    }
}

/// LONG LARRY's toes: three slim ones, close together, a wader's.
pub const LARRY_TOES: [[f32; 4]; 3] = [
    [-0.3, -0.3, 0.55, -0.28],
    [0., -0.3, 0.62, 0.],
    [0.3, -0.3, 0.55, 0.28],
];
pub const LARRY_TOE_1: f32 = 0.5;
/// LONG LARRY's: BARRY's layout (behind the forward knee), longer and slimmer.
pub const LARRY_KNEE: Piston = Piston {
    from: [0., -0.6, -0.5],
    to: [0., -0.8, -0.46],
    d: 0.2,
    fat: 1.4,
};
pub const LARRY_ANKLE: Piston = Piston {
    from: [0., -1.3, -0.48],
    to: [0., -0.02, -0.45],
    d: 0.16,
    fat: 0.9,
};

/// LONG LARRY: a sniper on stilts, a heron with a rail gun. Long slender legs with long
/// pistons on slim three-toed feet; a narrow torso and a prow of a head, its eye a tall narrow
/// visor (a cyclops standing upright); a rangefinder mast with a scope head on its shoulder;
/// long rail guns on slim arms, the length running back past the shoulder so the muzzle stays
/// where the sim fires from. Long legs. Long gun.
pub fn larry(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Sniper1);
    let g = geo_for(Ch::Sniper1);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let hi = level >= 2;
    let n = if hi { 14 } else { 8 };
    let (l1, l2, w) = (g.l1, g.l2, g.girth);

    // The pelvis: narrow, the hip drums close together, a tail plate behind.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(1.7 * w, 0.8, 1.2), 0.12, 0.9, dark);
    hip.bbox(t(0., 0.4, -0.1), v3(0.9, 0.45, 0.9), 0.08, 0.85, col);
    for s in [1., -1.] {
        hip.rod(v3(s * 0.55, 0., 0.), v3(s * 0.95, 0., 0.), 0.75, n, STEEL);
    }
    hip.bbox(
        t(0., -0.2, -0.7) * M4::rx(-0.4),
        v3(0.7, 0.6, 0.12),
        0.04,
        0.8,
        col,
    );

    // The thigh: long and slim, a narrow plate down its front, the knee drum.
    let mut uleg = Builder::default();
    uleg.bbox(t(0., -l1 / 2., 0.), v3(0.6, l1 + 0.1, 0.75), 0.1, 0.75, col);
    uleg.bbox(
        t(0., -l1 * 0.45, 0.42) * M4::rx(-0.04),
        v3(0.66, l1 * 0.72, 0.16),
        0.05,
        0.8,
        col,
    );
    uleg.sphere(M4::s1(0.95), dark, n, n / 2);
    drum(&mut uleg, v3(0., -l1, 0.04), 0.95, 0.8, n, dark, STEEL);
    uleg.bbox(t(0., -0.6, -0.5), v3(0.26, 0.26, 0.24), 0.05, 1., dark);
    if hi {
        for k in 0..4 {
            uleg.bbox(
                t(0., -0.5 - k as f32 * 0.6, 0.51),
                v3(0.5, 0.05, 0.04),
                0.01,
                1.,
                dark,
            );
        }
    }

    // The shin: longer still, a strut beside the core, a guard in front, the ankle.
    let mut lleg = Builder::default();
    lleg.bbox(t(0., -l2 / 2., -0.05), v3(0.5, l2, 0.6), 0.08, 0.8, col);
    lleg.bbox(
        t(0., -l2 * 0.42, 0.3) * M4::rx(0.06),
        v3(0.56, l2 * 0.75, 0.14),
        0.04,
        0.85,
        col,
    );
    lleg.bbox(t(0., -0.8, -0.46), v3(0.24, 0.24, 0.22), 0.04, 1., dark);
    lleg.bbox(t(0., -1.3, -0.48), v3(0.22, 0.22, 0.2), 0.04, 1., dark);
    lleg.sphere(t(0., -l2, -0.04) * M4::s1(0.62), dark, n, n / 2);
    if hi {
        for s in [1., -1.] {
            lleg.rod(
                v3(s * 0.3, -0.3, 0.05),
                v3(s * 0.28, -l2 + 0.3, 0.02),
                0.08,
                6,
                STEEL,
            );
        }
    }

    // The foot: a slim cuff and pad, the knuckles, a spur behind.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.12, 0.), v3(0., -0.18, 0.), 0.6, n, col);
    foot.bbox(t(0., -0.25, 0.08), v3(0.85, 0.3, 0.95), 0.08, 0.85, dark);
    for h in LARRY_TOES {
        foot.rod(
            v3(h[0] - 0.13, h[1] + 0.02, h[2]),
            v3(h[0] + 0.13, h[1] + 0.02, h[2]),
            0.24,
            if hi { 10 } else { 8 },
            STEEL,
        );
    }
    foot.bbox(
        t(0., -0.3, -0.65) * M4::rx(-0.25),
        v3(0.2, 0.2, 0.7),
        0.04,
        0.6,
        dark,
    );
    foot.bbox(t(0., -0.02, -0.45), v3(0.22, 0.22, 0.22), 0.04, 1., dark);
    let mut toe1 = Builder::default();
    toe1.bbox(
        t(0., 0., LARRY_TOE_1 * 0.5),
        v3(0.22, 0.2, LARRY_TOE_1 + 0.05),
        0.05,
        0.8,
        dark,
    );
    toe1.rod(
        v3(-0.1, 0., LARRY_TOE_1),
        v3(0.1, 0., LARRY_TOE_1),
        0.17,
        if hi { 8 } else { 6 },
        STEEL,
    );
    let mut toe2 = Builder::default();
    toe2.bbox(t(0., -0.02, 0.2), v3(0.18, 0.16, 0.4), 0.04, 0.7, dark);
    toe2.bbox(
        t(0., -0.08, 0.45) * M4::rx(0.5),
        v3(0.12, 0.1, 0.26),
        0.02,
        0.5,
        STEEL,
    );

    // The torso: narrow and deep, a keel in front, and the head: a prow, its eye a tall narrow
    // visor in a ring, under a brow.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.2, 0.), v3(0., 0.3, 0.), 1.5, n, dark);
    torso.bbox(t(0., 1.2, -0.05), v3(2.2, 2.0, 2.0), 0.22, 0.78, col);
    torso.bbox(
        t(0., 0.9, 1.0) * M4::rx(0.3),
        v3(1.2, 1.4, 0.3),
        0.08,
        0.7,
        col,
    );
    let head = t(0., 2.55, 0.35);
    torso.bbox(head, v3(1.05, 1.2, 1.4), 0.16, 0.8, col);
    torso.bbox(
        head * t(0., -0.15, 0.72) * M4::rx(0.12),
        v3(0.75, 0.95, 0.2),
        0.06,
        0.8,
        col,
    );
    // The visor: tall and narrow, in a raised frame, a slit under the brow.
    torso.bbox(head * t(0., 0.0, 0.83), v3(0.34, 0.8, 0.06), 0.03, 1., dark);
    torso.bbox(
        head * t(0., 0.0, 0.86),
        v3(0.2, 0.66, 0.05),
        0.02,
        1.,
        GLASS,
    );
    torso.bbox(
        head * t(0., 0.5, 0.8) * M4::rx(-0.35),
        v3(0.85, 0.1, 0.3),
        0.03,
        1.,
        dark,
    );
    // The LIL ZAPPER under the chin, where the sim fires it from.
    torso.bbox(t(-0.9, g.ac_y, 1.3), v3(0.28, 0.28, 0.5), 0.05, 1., dark);
    torso.rod(v3(-0.9, g.ac_y, 1.5), v3(-0.9, g.ac_y, 1.62), 0.18, n, acc);
    for s in [1., -1.] {
        torso.bbox(t(s * 1.25, 1.95, 0.), v3(0.4, 0.75, 0.95), 0.08, 1., dark);
    }
    torso.bbox(t(0., 0.9, -1.15), v3(1.6, 1.2, 0.4), 0.1, 1., dark);
    // The mast's socket on the shoulder.
    torso.rod(v3(0.7, 2.2, -0.55), v3(0.7, 2.45, -0.55), 0.3, 8, dark);
    if hi {
        vent(
            &mut torso,
            t(0., 0.9, -1.37) * M4::ry(PI),
            1.3,
            0.9,
            5,
            dark,
        );
        for s in [1., -1.] {
            torso.bbox(
                t(s * 1.12, 1.0, 0.5) * M4::rz(s * 0.06),
                v3(0.12, 1.3, 1.1),
                0.03,
                0.9,
                col,
            );
            torso.sphere(head * t(s * 0.3, 0.38, 0.85) * M4::s1(0.06), STEEL, 6, 3);
        }
        torso.bbox(head * t(0., 0.62, -0.2), v3(0.6, 0.08, 0.9), 0.02, 1., dark);
    }
    // The rangefinder mast: a tall pole with the scope's head on top, in the accent. It sways
    // (anim.rs).
    let mut antenna = Builder::default();
    antenna.rod(V3::ZERO, v3(0., 2.0, 0.), 0.12, 8, dark);
    antenna.bbox(t(0., 2.15, 0.1), v3(0.45, 0.4, 0.75), 0.06, 1., acc);
    antenna.rod(v3(0., 2.15, 0.45), v3(0., 2.15, 0.62), 0.28, 10, dark);
    antenna.rod(v3(0., 2.15, 0.6), v3(0., 2.15, 0.63), 0.2, 10, GLASS);
    if hi {
        antenna.bbox(t(0., 1.2, 0.), v3(0.2, 0.08, 0.2), 0.02, 1., STEEL);
        antenna.rod(v3(0.15, 2.35, -0.1), v3(0.15, 2.7, -0.15), 0.03, 5, dark);
    }

    // The arm: a shoulder drum, a slim strut down to the gun's cradle.
    let mut arm = Builder::default();
    drum(&mut arm, v3(0., 0.15, 0.), 1.05, 0.95, n, dark, STEEL);
    arm.bbox(t(0., -0.45, 0.05), v3(0.6, 1.2, 0.75), 0.08, 0.85, col);
    arm.bbox(t(0., -1.15, 0.2), v3(0.55, 0.4, 1.2), 0.06, 1., dark);

    // The gun: a long rail gun, its length running back past the shoulder: a capacitor bank
    // behind, twin rails out to the muzzle block, coil rings along them. The muzzle stays where
    // the box's was (z 2.6).
    let mut barrel = Builder::default();
    let y = -1.15;
    barrel.bbox(t(0., y, -0.55), v3(0.44, 0.44, 1.3), 0.06, 1., dark);
    barrel.bbox(t(0., y, 0.6), v3(0.36, 0.36, 1.1), 0.05, 1., col);
    for s in [1., -1.] {
        barrel.bbox(t(s * 0.11, y, 1.65), v3(0.08, 0.2, 1.9), 0.02, 1., STEEL);
    }
    let rings: &[f32] = if hi {
        &[1.0, 1.4, 1.8, 2.2]
    } else {
        &[1.2, 2.0]
    };
    for &z in rings {
        barrel.bbox(t(0., y, z), v3(0.42, 0.42, 0.07), 0.02, 1., acc);
    }
    barrel.bbox(t(0., y, 2.55), v3(0.4, 0.4, 0.14), 0.03, 1., dark);
    if hi {
        barrel.rod(
            v3(0., y + 0.25, -1.1),
            v3(0., y + 0.25, 0.2),
            0.08,
            6,
            STEEL,
        );
        for z in [-0.9, -0.55, -0.2] {
            barrel.bbox(t(0., y, z), v3(0.5, 0.5, 0.05), 0.01, 1., STEEL);
        }
    }
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: Some(barrel),
        fist: None,
        pods: None,
        antenna: Some(antenna),
        toe1,
        toe2,
        toes: &LARRY_TOES,
        legs: 2,
        toe_len: LARRY_TOE_1,
        knee: LARRY_KNEE,
        ankle: LARRY_ANKLE,
    }
}

/// BIG TROUBLE's toes: three stubby ones on a big foot, for a small mech.
pub const TROUBLE_TOES: [[f32; 4]; 3] = [
    [-0.42, -0.3, 0.6, -0.4],
    [0., -0.3, 0.68, 0.],
    [0.42, -0.3, 0.6, 0.4],
];
pub const TROUBLE_TOE_1: f32 = 0.42;
/// BIG TROUBLE's: as SKEDADDLE's (a bird leg's front is -z), the ankle ram inside a coil
/// spring drawn on the shin.
pub const TROUBLE_KNEE: Piston = Piston {
    from: [0., -0.7, -0.6],
    to: [0., -0.7, -0.42],
    d: 0.24,
    fat: 0.9,
};
pub const TROUBLE_ANKLE: Piston = Piston {
    from: [0., -0.9, 0.44],
    to: [0., 0.05, -0.5],
    d: 0.2,
    fat: 0.7,
};

/// BIG TROUBLE: small and rude, a scrapper. A squat hunched barrel of a body covered in
/// mismatched riveted patches from old fights, a small cramped eye squinting under a heavy lid,
/// a mohawk of a fin in its orange, a jaw of a chin guard, the RATATAT a stubby gatling in the
/// chest, two jet nozzles on its back; short chunky bird legs with springy shins on big stubby
/// feet; short arms with stubby quad-barrel blasters; a bent aerial with a pennant.
pub fn trouble(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Light1);
    let g = geo_for(Ch::Light1);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let hi = level >= 2;
    let n = if hi { 14 } else { 8 };
    let (l1, l2) = (g.l1, g.l2);
    // A patch: never quite the paint. Bare steel, faded paint, a darker plate, a rusty one.
    let patch = |k: usize| match k % 4 {
        0 => STEEL_BARE,
        1 => mulc(col, 1.3),
        2 => mulc(col, 0.6),
        _ => RUST,
    };

    // The pelvis: a stout block, hip balls, a short spur of a tail.
    let mut hip = Builder::default();
    hip.bbox(M4::ID, v3(1.9, 0.85, 1.4), 0.14, 0.9, dark);
    hip.bbox(t(0., 0.4, 0.05), v3(1.1, 0.45, 1.0), 0.1, 0.8, col);
    for s in [1., -1.] {
        hip.rod(v3(s * 0.8, 0., 0.), v3(s * 1.15, 0., 0.), 0.85, n, STEEL);
    }
    hip.bbox(
        t(0., 0.1, -0.85) * M4::rx(-0.5),
        v3(0.5, 0.35, 0.7),
        0.06,
        0.7,
        col,
    );

    // The thigh: short and thick, a patched plate on its front (-z: the knee points back).
    let mut uleg = Builder::default();
    uleg.sphere(M4::s1(1.25), dark, n, n / 2);
    uleg.bbox(
        t(0., -l1 * 0.48, -0.05),
        v3(1.0, l1 + 0.1, 1.2),
        0.16,
        0.75,
        col,
    );
    uleg.bbox(
        t(0., -l1 * 0.42, -0.6) * M4::rx(0.08) * M4::rz(0.06),
        v3(0.9, l1 * 0.55, 0.18),
        0.05,
        0.9,
        patch(1),
    );
    drum(&mut uleg, v3(0., -l1, 0.), 1.15, 0.95, n, dark, STEEL);
    uleg.bbox(t(0., -0.7, -0.6), v3(0.28, 0.28, 0.26), 0.05, 1., dark);
    if hi {
        for (x, y) in [(-0.3, -0.7), (0.3, -0.75), (-0.3, -1.4), (0.28, -1.45)] {
            uleg.sphere(t(x, y, -0.7) * M4::s1(0.07), STEEL, 6, 3);
        }
    }

    // The shin: a slim core, a coil spring round the ankle ram's line, a guard in front.
    let mut lleg = Builder::default();
    lleg.bbox(t(0., -l2 * 0.5, 0.), v3(0.5, l2, 0.55), 0.08, 0.8, dark);
    lleg.bbox(
        t(0., -l2 * 0.4, -0.32) * M4::rx(-0.05),
        v3(0.62, l2 * 0.6, 0.14),
        0.04,
        0.8,
        col,
    );
    // The spring: rings stacked down the back of the shin.
    let rings = if hi { 9 } else { 5 };
    for k in 0..rings {
        let y = -0.95 - k as f32 * (l2 - 1.4) / rings as f32;
        lleg.rod(
            v3(0., y, 0.42),
            v3(0., y - 0.05, 0.42),
            0.42,
            if hi { 10 } else { 6 },
            acc,
        );
    }
    lleg.bbox(t(0., -0.7, -0.42), v3(0.26, 0.26, 0.24), 0.05, 1., dark);
    lleg.bbox(t(0., -0.9, 0.44), v3(0.24, 0.24, 0.24), 0.05, 1., dark);
    lleg.sphere(t(0., -l2, 0.) * M4::s1(0.75), dark, n, n / 2);

    // The foot: big for its size, a cuff, the knuckles, a spur.
    let mut foot = Builder::default();
    foot.rod(v3(0., 0.15, 0.), v3(0., -0.18, 0.), 0.75, n, col);
    foot.bbox(t(0., -0.25, 0.1), v3(1.1, 0.34, 1.15), 0.1, 0.85, dark);
    for h in TROUBLE_TOES {
        foot.rod(
            v3(h[0] - 0.18, h[1] + 0.02, h[2]),
            v3(h[0] + 0.18, h[1] + 0.02, h[2]),
            0.3,
            if hi { 10 } else { 8 },
            STEEL,
        );
    }
    foot.bbox(
        t(0., -0.3, -0.7) * M4::rx(-0.3),
        v3(0.26, 0.24, 0.6),
        0.05,
        0.5,
        dark,
    );
    foot.bbox(t(0., 0.05, -0.5), v3(0.24, 0.24, 0.24), 0.04, 1., dark);
    let mut toe1 = Builder::default();
    toe1.bbox(
        t(0., 0., TROUBLE_TOE_1 * 0.5),
        v3(0.32, 0.28, TROUBLE_TOE_1 + 0.06),
        0.07,
        0.85,
        dark,
    );
    toe1.rod(
        v3(-0.15, 0., TROUBLE_TOE_1),
        v3(0.15, 0., TROUBLE_TOE_1),
        0.22,
        if hi { 8 } else { 6 },
        STEEL,
    );
    let mut toe2 = Builder::default();
    toe2.bbox(t(0., -0.02, 0.16), v3(0.28, 0.22, 0.34), 0.05, 0.75, dark);
    toe2.bbox(
        t(0., -0.07, 0.36) * M4::rx(0.5),
        v3(0.18, 0.14, 0.2),
        0.03,
        0.5,
        STEEL,
    );

    // The body: a squat barrel hunched forward, patched all over.
    let mut torso = Builder::default();
    torso.rod(v3(0., -0.2, 0.), v3(0., 0.3, 0.), 1.6, n, dark);
    let body = t(0., 1.15, 0.05) * M4::rx(0.18);
    torso.sphere(body * M4::s(2.3, 2.2, 2.2), col, n, n / 2);
    torso.bbox(body * t(0., -0.45, 0.), v3(2.0, 0.9, 1.9), 0.25, 0.9, col);
    let patches: &[([f32; 3], [f32; 3], f32)] = &[
        ([0.55, 0.5, 0.9], [0.7, 0.6, 0.1], 0.2),
        ([-0.6, 0.15, 0.95], [0.6, 0.55, 0.1], -0.25),
        ([0.85, -0.3, 0.6], [0.5, 0.6, 0.1], 0.5),
        ([-0.95, 0.45, 0.2], [0.1, 0.7, 0.8], 0.1),
        ([0.95, 0.5, -0.3], [0.1, 0.6, 0.7], -0.15),
        ([0.2, 0.95, -0.3], [0.8, 0.1, 0.7], 0.3),
        ([-0.4, -0.5, 0.95], [0.55, 0.4, 0.1], 0.1),
    ];
    let shown = if hi { patches.len() } else { 4 };
    for (k, (p, sz, r)) in patches.iter().take(shown).enumerate() {
        let at = body * t(p[0], p[1], p[2]) * M4::rz(*r);
        torso.bbox(at, v3(sz[0], sz[1], sz[2]), 0.03, 1., patch(k + 2));
        if hi {
            for (dx, dy) in [(-1., -1.), (1., 1.)] {
                let rv = at.apply(v3(dx * sz[0] * 0.4, dy * sz[1] * 0.4, sz[2] * 0.5));
                torso.sphere(M4::t(rv.x, rv.y, rv.z) * M4::s1(0.06), STEEL, 6, 3);
            }
        }
    }
    // The eye: small and cramped, a porthole squinting under a heavy lid.
    let eye = body * t(0.15, 0.55, 1.05);
    torso.rod(
        eye.apply(v3(0., 0., -0.05)),
        eye.apply(v3(0., 0., 0.12)),
        0.55,
        n,
        dark,
    );
    torso.rod(
        eye.apply(v3(0., 0., 0.1)),
        eye.apply(v3(0., 0., 0.14)),
        0.36,
        n,
        GLASS,
    );
    torso.bbox(
        eye * t(0., 0.22, 0.1) * M4::rx(-0.35) * M4::rz(-0.18),
        v3(0.75, 0.16, 0.34),
        0.04,
        0.9,
        dark,
    );
    // The mohawk: a fin crest front to back, in the accent, cut in steps.
    for k in 0..if hi { 5 } else { 3 } {
        let u = k as f32 / 4.;
        torso.bbox(
            body * t(0., 1.15 - u * 0.15, 0.6 - u * 1.4) * M4::rx(-0.3),
            v3(0.1, 0.45 - u * 0.12, 0.32),
            0.02,
            0.7,
            acc,
        );
    }
    // The jaw: a chin guard jutting out.
    torso.bbox(
        body * t(0., -0.55, 1.0) * M4::rx(0.3),
        v3(1.4, 0.4, 0.5),
        0.08,
        0.75,
        dark,
    );
    // The RATATAT: a stubby gatling in the chest, where the sim fires it from.
    let ac = v3(-0.9, g.ac_y, 1.2);
    torso.bbox(
        t(ac.x, ac.y, ac.z - 0.2),
        v3(0.42, 0.42, 0.4),
        0.06,
        1.,
        dark,
    );
    for k in 0..if hi { 6 } else { 4 } {
        let a = k as f32 / if hi { 6. } else { 4. } * TAU;
        let o = v3(a.cos() * 0.1, a.sin() * 0.1, 0.);
        torso.rod(ac + o, ac + o + v3(0., 0., 0.45), 0.07, 5, STEEL);
    }
    // Two jet nozzles on the back.
    for s in [1., -1.] {
        let at = v3(s * 0.5, 0.9, -1.05);
        torso.rod(at, at + v3(0., -0.25, -0.35), 0.45, n, dark);
        torso.rod(
            at + v3(0., -0.22, -0.3),
            at + v3(0., -0.3, -0.42),
            0.52,
            n,
            STEEL,
        );
    }
    torso.rod(v3(-0.55, 2.1, -0.35), v3(-0.55, 2.25, -0.35), 0.18, 8, dark);
    if hi {
        vent(
            &mut torso,
            t(0., 1.4, -1.15) * M4::ry(PI),
            0.9,
            0.5,
            3,
            dark,
        );
    }
    // The aerial, bent, with a pennant: it flaps (anim.rs).
    let mut antenna = Builder::default();
    antenna.rod(V3::ZERO, v3(0., 0.7, 0.), 0.05, 5, dark);
    antenna.rod(v3(0., 0.7, 0.), v3(0., 1.05, -0.25), 0.04, 5, dark);
    antenna.tri(
        v3(0., 1.05, -0.25),
        v3(0., 0.82, -0.12),
        v3(0., 0.95, -0.65),
        acc,
        Some(v3(-5., 0.9, -0.3)),
        false,
    );
    antenna.tri(
        v3(0., 1.05, -0.25),
        v3(0., 0.95, -0.65),
        v3(0., 0.82, -0.12),
        acc,
        Some(v3(5., 0.9, -0.3)),
        false,
    );

    // The arm: a stubby shoulder drum and a short thick forearm.
    let mut arm = Builder::default();
    drum(&mut arm, v3(0., 0.1, 0.), 1.0, 0.85, n, dark, STEEL);
    arm.bbox(t(0., -0.5, 0.1), v3(0.75, 1.0, 0.85), 0.12, 0.85, patch(9));
    arm.bbox(t(0., -1.15, 0.3), v3(0.6, 0.45, 0.9), 0.08, 1., dark);

    // The gun: a stubby quad-barrel blaster, ending where the sim fires from (z 2.35).
    let mut barrel = Builder::default();
    let y = -1.15;
    barrel.bbox(t(0., y, 1.05), v3(0.55, 0.55, 0.8), 0.08, 0.9, col);
    for (dx, dy) in [(-0.12, -0.12), (0.12, -0.12), (-0.12, 0.12), (0.12, 0.12)] {
        barrel.rod(v3(dx, y + dy, 1.4), v3(dx, y + dy, 2.35), 0.16, 6, STEEL);
    }
    barrel.bbox(t(0., y, 2.2), v3(0.5, 0.5, 0.08), 0.02, 1., dark);
    if hi {
        barrel.bbox(t(0., y + 0.32, 1.1), v3(0.2, 0.12, 0.5), 0.02, 1., acc);
    }
    Parts {
        hip,
        uleg,
        lleg,
        foot,
        torso,
        arm,
        barrel: Some(barrel),
        fist: None,
        pods: None,
        antenna: Some(antenna),
        toe1,
        toe2,
        toes: &TROUBLE_TOES,
        legs: 2,
        toe_len: TROUBLE_TOE_1,
        knee: TROUBLE_KNEE,
        ankle: TROUBLE_ANKLE,
    }
}

/// The digger's parts (docs/specs/09-ground.md, part 4; the owner's reference: a robot that
/// curls up into a ball), each in its own frame, posed by `scene.rs` between standing and
/// curled. Ball radius `ROLL_R`; the band (the bucket wheel) is `DIG_BAND` either side of the
/// middle.
pub struct DiggerParts {
    /// The ball's two sides, standing its shields: left (x < 0) and right.
    pub shield: [Builder; 2],
    /// The bucket wheel (its body standing, the band round the ball curled), and one scoop on
    /// it, out along +y from its seat, teeth leading toward -z.
    pub wheel: Builder,
    pub scoop: Builder,
    /// What holds the wheel standing: the axle's bearings, a backpack, the neck.
    pub frame: Builder,
    /// The head, facing +z, its eyes' sockets at `DIG_EYES` (their glow is drawn there).
    pub head: Builder,
    /// An arm, from the shoulder at its origin out along x (+x the right one) to the shield's
    /// grip at `DIG_ARM` along it.
    pub arm: [Builder; 2],
    /// A thigh and a shin, each from its top joint down -y one unit (scaled to the leg), and a
    /// foot at the ankle, toes toward +z.
    pub thigh: Builder,
    pub shin: Builder,
    pub foot: Builder,
}
pub const DIG_BAND: f32 = 0.72;
pub const DIG_ARM: f32 = 1.3;
/// Where the eyes sit on the head, either side of x = 0.
pub const DIG_EYES: [f32; 3] = [0.36, -0.28, 1.08];
impl DiggerParts {
    /// Triangles drawn for the whole digger standing (both legs and arms, eight scoops).
    #[cfg(test)]
    pub fn tris(&self) -> usize {
        self.shield[0].tris()
            + self.shield[1].tris()
            + self.wheel.tris()
            + 8 * self.scoop.tris()
            + self.frame.tris()
            + self.head.tris()
            + self.arm[0].tris()
            + self.arm[1].tris()
            + 2 * (self.thigh.tris() + self.shin.tris() + self.foot.tris())
    }
}

/// The digger in `paint` (its side's), its trim a hazard orange.
pub fn digger(level: u8, paint: [f32; 3]) -> DiggerParts {
    use stompy_sim::digger::ROLL_R;
    let r = ROLL_R;
    let (col, dark, acc) = (paint, mulc(paint, 0.55), [0.95, 0.52, 0.12]);
    let acc_dk = mulc(acc, 0.7);
    let hi = level >= 2;
    let n = if hi { 16 } else { 8 };

    // A shield: the dome from its pole on the axle in to the band, in panels; a raised rim at
    // its edge; ribs from the hub out (its slots between); a hub boss with bolts; a dark face
    // behind, toward the band.
    let shield = |side: f32| {
        let mut b = Builder::default();
        let (bands, around) = (if hi { 6 } else { 4 }, if hi { 20 } else { 14 });
        let top = (DIG_BAND / r).acos();
        let at = |rad: f32, j: usize, i: usize| {
            let t = top * j as f32 / bands as f32;
            let a = i as f32 / around as f32 * TAU;
            v3(
                side * rad * t.cos(),
                rad * t.sin() * a.cos(),
                rad * t.sin() * a.sin(),
            )
        };
        for j in 0..bands {
            for i in 0..around {
                let c = if j == bands - 1 { dark } else { col };
                let (p, q, s, t) = (
                    at(r, j, i),
                    at(r, j, i + 1),
                    at(r, j + 1, i + 1),
                    at(r, j + 1, i),
                );
                if j == 0 {
                    b.tri(p, s, t, c, Some(V3::ZERO), false);
                } else {
                    b.quad(p, q, s, t, c, V3::ZERO);
                }
            }
        }
        // The face behind, toward the band, and an inner ring.
        let face = v3(side * DIG_BAND, 0., 0.);
        for i in 0..around {
            b.tri(
                face,
                at(r, bands, i),
                at(r, bands, i + 1),
                dark,
                Some(v3(side * r, 0., 0.)),
                false,
            );
        }
        // Ribs: six raised plates from near the hub to the rim, along the dome.
        let ribs = if hi { 6 } else { 4 };
        for k in 0..ribs {
            let a = k as f32 / ribs as f32 * TAU;
            for seg in 0..if hi { 3 } else { 1 } {
                let tt = top * (0.3 + 0.22 * seg as f32);
                let p = v3(
                    side * r * tt.cos(),
                    r * tt.sin() * a.cos(),
                    r * tt.sin() * a.sin(),
                );
                // Its frame: out along the normal, long across the latitude.
                let nrm = p.norm();
                let along = v3(-side * tt.sin(), tt.cos() * a.cos(), tt.cos() * a.sin()).norm();
                let across = nrm.cross(along).norm();
                let m = M4([
                    across.x, across.y, across.z, 0., nrm.x, nrm.y, nrm.z, 0., along.x, along.y,
                    along.z, 0., p.x, p.y, p.z, 1.,
                ]);
                b.bbox(
                    m,
                    v3(0.28, 0.16, 0.62),
                    0.05,
                    0.85,
                    if seg == 1 { acc } else { dark },
                );
            }
        }
        // The hub boss on the pole, and its bolts.
        let pole = v3(side * r, 0., 0.);
        b.rod(
            pole - v3(side * 0.1, 0., 0.),
            pole + v3(side * 0.18, 0., 0.),
            0.95,
            n,
            dark,
        );
        b.rod(
            pole + v3(side * 0.18, 0., 0.),
            pole + v3(side * 0.3, 0., 0.),
            0.55,
            n,
            STEEL,
        );
        if hi {
            for k in 0..6 {
                let a = k as f32 / 6. * TAU;
                b.sphere(
                    t(side * (r + 0.19), 0.34 * a.cos(), 0.34 * a.sin()) * M4::s1(0.12),
                    STEEL,
                    6,
                    3,
                );
            }
        }
        b
    };

    // The bucket wheel: a dark drum, the band's armour ridges round its rim between the scoops'
    // seats, side rings, and the hub.
    let mut wheel = Builder::default();
    let rim = if hi { n * 2 } else { 12 };
    wheel.rod(
        v3(-DIG_BAND + 0.04, 0., 0.),
        v3(DIG_BAND - 0.04, 0., 0.),
        3.5,
        rim,
        dark,
    );
    for s in [1., -1.] {
        wheel.rod(
            v3(s * (DIG_BAND - 0.18), 0., 0.),
            v3(s * (DIG_BAND - 0.02), 0., 0.),
            3.75,
            rim,
            col,
        );
        wheel.rod(
            v3(s * DIG_BAND, 0., 0.),
            v3(s * (DIG_BAND + 0.12), 0., 0.),
            1.2,
            n,
            STEEL,
        );
    }
    for k in 0..8 {
        let a = (k as f32 + 0.5) / 8. * TAU;
        wheel.bbox(
            M4::rx(a) * t(0., 1.72, 0.),
            v3(1.1, 0.22, 0.9),
            0.06,
            0.85,
            col,
        );
        if hi {
            wheel.bbox(
                M4::rx(a) * t(0., 1.85, 0.),
                v3(0.5, 0.08, 0.5),
                0.02,
                1.,
                acc_dk,
            );
        }
    }

    // A scoop: a tapered bucket open toward its leading side, cheek plates, a hinge, three teeth.
    let mut scoop = Builder::default();
    scoop.bbox(M4::ID, v3(1.2, 0.8, 0.9), 0.08, 0.8, acc);
    scoop.bbox(
        t(0., -0.05, -0.38),
        v3(1.0, 0.55, 0.12),
        0.03,
        1.,
        mulc(acc, 0.35),
    );
    for s in [1., -1.] {
        scoop.bbox(
            t(s * 0.62, 0., 0.05),
            v3(0.08, 0.85, 0.95),
            0.02,
            0.9,
            acc_dk,
        );
    }
    scoop.rod(v3(-0.55, -0.4, 0.3), v3(0.55, -0.4, 0.3), 0.22, 8, STEEL);
    for x in [-0.4, 0., 0.4] {
        scoop.rod(v3(x, 0.32, -0.45), v3(x, 0.55, -0.72), 0.18, 6, STEEL);
    }

    // The frame, standing: bearings on the axle, a backpack behind with vents, the neck up.
    let mut frame = Builder::default();
    for s in [1., -1.] {
        drum(&mut frame, v3(s * 0.95, 0., 0.), 1.0, 0.3, n, dark, STEEL);
        frame.bbox(
            t(s * 0.95, 0.75, -0.55) * M4::rx(-0.5),
            v3(0.28, 1.6, 0.4),
            0.06,
            1.,
            col,
        );
    }
    frame.bbox(t(0., 1.35, -1.15), v3(2.1, 1.0, 0.7), 0.12, 0.85, col);
    frame.bbox(t(0., 1.35, -1.52), v3(1.7, 0.7, 0.12), 0.03, 1., dark);
    if hi {
        vent(
            &mut frame,
            t(0., 1.35, -1.6) * M4::ry(PI),
            1.3,
            0.5,
            4,
            dark,
        );
        for s in [1., -1.] {
            frame.rod(
                v3(s * 0.75, 1.0, -1.4),
                v3(s * 0.75, 2.0, -1.2),
                0.18,
                6,
                STEEL,
            );
        }
    }
    frame.rod(v3(0., 1.2, -0.2), v3(0., 1.75, 0.15), 0.6, n, STEEL);

    // The head: a domed shell with a crest, a brow over two eye sockets, a dark jaw, cheek vents.
    let mut head = Builder::default();
    head.sphere(t(0., 0.1, 0.) * M4::s(2.3, 1.35, 2.4), col, n, n / 2 + 1);
    head.bbox(t(0., 0.62, -0.1), v3(0.3, 0.32, 2.2), 0.08, 0.7, acc);
    head.bbox(
        t(0., -0.05, 0.98) * M4::rx(-0.15),
        v3(1.6, 0.32, 0.4),
        0.08,
        1.,
        dark,
    );
    head.bbox(t(0., -0.45, 0.72), v3(1.5, 0.75, 0.9), 0.1, 0.85, dark);
    for s in [1., -1.] {
        head.bbox(
            t(s * DIG_EYES[0], DIG_EYES[1], DIG_EYES[2] - 0.08),
            v3(0.48, 0.34, 0.12),
            0.04,
            1.,
            GLASS,
        );
        if hi {
            vent(
                &mut head,
                t(s * 1.08, -0.15, 0.2) * M4::ry(s * PI / 2.),
                0.7,
                0.45,
                3,
                dark,
            );
        }
    }
    head.bbox(t(0., -0.78, 0.95), v3(0.9, 0.16, 0.3), 0.04, 1., STEEL);

    // An arm: the shoulder drum, the upper arm, an elbow, the forearm with its piston, the grip.
    let arm = |side: f32| {
        let mut b = Builder::default();
        let x = |v: f32| side * v;
        drum(&mut b, V3::ZERO, 0.7, 0.45, n, dark, STEEL);
        b.bbox(
            t(x(0.4), 0., 0.) * M4::rz(PI / 2.),
            v3(0.6, 0.7, 0.6),
            0.1,
            0.85,
            col,
        );
        b.sphere(t(x(0.75), 0., 0.) * M4::s1(0.55), dark, n, n / 2);
        b.bbox(
            t(x(1.0), 0., 0.) * M4::rz(PI / 2.),
            v3(0.5, 0.55, 0.5),
            0.08,
            0.9,
            col,
        );
        b.rod(
            v3(x(0.5), -0.32, 0.),
            v3(x(1.15), -0.25, 0.),
            0.14,
            6,
            STEEL,
        );
        b.rod(v3(x(1.15), 0., 0.), v3(x(DIG_ARM), 0., 0.), 0.4, n, dark);
        b
    };

    // A thigh: an armoured block down from the hip, a plate in front, the knee drum.
    let mut thigh = Builder::default();
    thigh.sphere(M4::s1(0.75), dark, n, n / 2);
    thigh.bbox(t(0., -0.5, 0.), v3(0.62, 1.0, 0.7), 0.1, 0.85, col);
    thigh.bbox(
        t(0., -0.45, 0.4) * M4::rx(-0.08),
        v3(0.66, 0.75, 0.16),
        0.05,
        1.,
        col,
    );
    drum(&mut thigh, v3(0., -1., 0.), 0.62, 0.66, n, dark, STEEL);
    if hi {
        for k in 0..2 {
            for s in [1., -1.] {
                thigh.sphere(
                    t(s * 0.22, -0.3 - k as f32 * 0.35, 0.49) * M4::s1(0.07),
                    STEEL,
                    6,
                    3,
                );
            }
        }
    }
    // A shin: a column with a guard in front, a piston behind, the ankle ball.
    let mut shin = Builder::default();
    shin.bbox(t(0., -0.5, 0.), v3(0.5, 1.0, 0.56), 0.08, 1.1, col);
    shin.bbox(
        t(0., -0.4, 0.33) * M4::rx(0.1),
        v3(0.56, 0.8, 0.14),
        0.04,
        0.9,
        acc,
    );
    shin.rod(v3(0., -0.1, -0.35), v3(0., -0.85, -0.32), 0.16, 6, STEEL);
    shin.sphere(t(0., -1., 0.) * M4::s1(0.5), dark, n, n / 2);
    // A foot: big and flat, a heel block, three stubby toes.
    let mut foot = Builder::default();
    foot.bbox(t(0., -0.15, 0.3), v3(1.0, 0.3, 1.5), 0.08, 0.85, dark);
    foot.bbox(t(0., 0.05, 0.1), v3(0.7, 0.22, 0.9), 0.05, 0.9, col);
    foot.bbox(t(0., -0.1, -0.5), v3(0.6, 0.35, 0.35), 0.05, 1., dark);
    for x in [-0.3, 0., 0.3] {
        foot.rod(v3(x, -0.15, 1.0), v3(x, -0.2, 1.35), 0.24, 6, STEEL);
    }

    DiggerParts {
        shield: [shield(-1.), shield(1.)],
        wheel,
        scoop,
        frame,
        head,
        arm: [arm(-1.), arm(1.)],
        thigh,
        shin,
        foot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn barry_is_on_budget() {
        let c = chassis(Ch::Kestrel);
        let (a, b) = (barry(1, c.col).tris(), barry(2, c.col).tris());
        println!("BARRY drawn: level 1 {a} triangles, level 2 {b}");
        // A whole mech, both legs and arms. The Deck draws millions a frame; the budget is the
        // look's, not the GPU's: enough faces for detail, few enough that the facets show.
        assert!((2500..6000).contains(&a), "level 1: {a}");
        assert!((6000..12000).contains(&b), "level 2: {b}");
        assert!(b > a * 3 / 2);
    }
    #[test]
    fn purple_puncher_is_on_budget_with_fists_and_no_guns() {
        let c = chassis(Ch::Puncher);
        let (a, b) = (puncher(1, c.col), puncher(2, c.col));
        let (ta, tb) = (a.tris(), b.tris());
        println!("PURPLE PUNCHER drawn: level 1 {ta} triangles, level 2 {tb}");
        assert!((2500..6000).contains(&ta), "level 1: {ta}");
        assert!((6000..12000).contains(&tb), "level 2: {tb}");
        assert!(b.fist.is_some() && b.barrel.is_none() && b.antenna.is_none());
    }
    #[test]
    fn slowpoke_is_on_budget_on_four_legs() {
        let c = chassis(Ch::Warden);
        let (a, b) = (slowpoke(1, c.col), slowpoke(2, c.col));
        let (ta, tb) = (a.tris(), b.tris());
        println!("SLOWPOKE drawn: level 1 {ta} triangles, level 2 {tb}");
        assert!((2500..7000).contains(&ta), "level 1: {ta}");
        assert!((6000..13000).contains(&tb), "level 2: {tb}");
        assert!(b.legs == 4 && b.toes.is_empty() && b.pods.is_none());
    }
    #[test]
    fn long_larry_is_on_budget() {
        let c = chassis(Ch::Sniper1);
        let (a, b) = (larry(1, c.col).tris(), larry(2, c.col).tris());
        println!("LONG LARRY drawn: level 1 {a} triangles, level 2 {b}");
        assert!((2500..6500).contains(&a), "level 1: {a}");
        assert!((5000..12000).contains(&b), "level 2: {b}");
    }
    #[test]
    fn big_trouble_is_on_budget() {
        let c = chassis(Ch::Light1);
        let (a, b) = (trouble(1, c.col).tris(), trouble(2, c.col).tris());
        println!("BIG TROUBLE drawn: level 1 {a} triangles, level 2 {b}");
        assert!((2500..6500).contains(&a), "level 1: {a}");
        assert!((5000..12000).contains(&b), "level 2: {b}");
    }
    #[test]
    fn skedaddle_is_on_budget_and_lighter_than_barry() {
        let c = chassis(Ch::Jackal);
        let (a, b) = (skedaddle(1, c.col).tris(), skedaddle(2, c.col).tris());
        println!("SKEDADDLE drawn: level 1 {a} triangles, level 2 {b}");
        assert!((2000..6000).contains(&a), "level 1: {a}");
        assert!((5000..12000).contains(&b), "level 2: {b}");
        assert!(b > a * 3 / 2);
    }
    #[test]
    fn the_digger_is_on_budget_like_the_other_demigods() {
        let paint = [0.42, 0.52, 0.68];
        let (a, b) = (digger(1, paint).tris(), digger(2, paint).tris());
        println!("DIGGER drawn: level 1 {a} triangles, level 2 {b}");
        assert!((2500..6500).contains(&a), "level 1: {a}");
        assert!((5000..12000).contains(&b), "level 2: {b}");
    }
}
#[cfg(test)]
mod pupils_test {
    use super::*;
    /// Every demigod has the signature teal pupil, in its own style: some two.
    #[test]
    fn every_demigod_has_its_pupils_on_its_face() {
        for (ch, n) in [
            (Ch::Kestrel, 1),
            (Ch::Puncher, 2),
            (Ch::Jackal, 2),
            (Ch::Warden, 1),
            (Ch::Sniper1, 1),
            (Ch::Light1, 1),
        ] {
            let g = geo_for(ch);
            for t in [0., 0.7, 3.3, 9.1] {
                let ps = pupils(ch, t, 2., &crate::pupil::Look::default());
                assert_eq!(ps.len(), n, "{ch:?}");
                for m in &ps {
                    let at = m.apply(V3::ZERO);
                    // On the front of the head, up near the shoulders, facing forward.
                    assert!(
                        at.z > 0.8 && at.y > 0.5 && at.y < g.arm_y + 1.5,
                        "{ch:?} {at:?}"
                    );
                    let face = m.apply(v3(0., 1., 0.)) - at;
                    assert!(face.z > 0., "{ch:?} faces forward");
                }
            }
        }
        // SKEDADDLE's dart about.
        let rest = crate::pupil::Look::default();
        let (a, b) = (
            pupils(Ch::Jackal, 0.1, 2., &rest),
            pupils(Ch::Jackal, 5.3, 2., &rest),
        );
        assert!((a[0].apply(V3::ZERO) - b[0].apply(V3::ZERO)).len() > 0.005);
    }
}
#[cfg(test)]
mod shoulders {
    use super::*;
    use crate::mesh::{shoulder_overlap, socket, SOCKET_IN};
    /// Bug 5: on some demigods the shoulder joints only grazed the body or hung clear of it.
    #[test]
    fn every_demigods_shoulders_reach_into_its_body() {
        type Model = fn(u8, [f32; 3]) -> Parts;
        let models: [(Ch, Model); 6] = [
            (Ch::Kestrel, barry),
            (Ch::Jackal, skedaddle),
            (Ch::Puncher, puncher),
            (Ch::Warden, slowpoke),
            (Ch::Sniper1, larry),
            (Ch::Light1, trouble),
        ];
        for (ch, f) in models {
            for level in [1, 2] {
                let g = geo_for(ch);
                let mut p = f(level, [0.5, 0.5, 0.5]);
                let before = shoulder_overlap(&p.torso, &p.arm, &g);
                socket(&mut p.torso, &p.arm, &g, STEEL);
                let after = shoulder_overlap(&p.torso, &p.arm, &g);
                println!("{ch:?} {level}: {before:?} -> {after:?}");
                assert!(
                    after.iter().all(|o| *o >= SOCKET_IN - 1e-3),
                    "{ch:?} {level}: {after:?}"
                );
            }
        }
    }
}

/// The tiny robots, the cities' people (`docs/specs/07-crowd.md`). The owner, 2026-12-01: 1.6 m
/// "is right but i want more distinct shapes for them" (and few polygons: there will be tons).
/// So six body plans, each read at a glance by its outline rather than its detail, a metre or so
/// tall here and drawn 1.6 times that: a squat one on a single wheel, one on long stilts, a fat
/// barrel, a wide low hopper on four legs carrying an ore bin, a three-legged one with one big
/// eye lamp, and a worker in
/// a bucket hat. No hands holding tools (the owner: "A pick is too human like, I assume these
/// robots would have dedicated tool arms"): each has a tool built into its right arm, fitting its
/// shape: a shovel scoop, a long grabber, a drill, a magnet, two claws, a pick head. Bare metal
/// with the side's paint, dark joints, dark eyes (the teal pupil is the demigods' own). Standing
/// on the origin, facing +z. Under 300 triangles.
pub const CULTIST_SHAPES: usize = 6;
/// The tool built into a tiny robot's right arm.
#[derive(Clone, Copy)]
enum Tool {
    Scoop,
    Grabber,
    Drill,
    Magnet,
    Pick,
}
/// A tool where a hand would be, at the end of the arm (`at`), pointing down and a little ahead.
fn tool_arm(b: &mut Builder, tool: Tool, at: V3, paint: [f32; 3]) {
    let (metal, dark) = ([0.56, 0.57, 0.6], [0.17, 0.17, 0.2]);
    let steel = [0.72, 0.73, 0.76];
    // A socket where it fits on.
    b.cyl(
        M4::t(at.x, at.y, at.z) * M4::s(0.09, 0.07, 0.09),
        dark,
        6,
        1.,
    );
    let tip = at + v3(0., -0.04, 0.);
    // Big enough to read from the cockpit: the tool is what it is.
    const K: f32 = 1.4;
    let t = |x: f32, y: f32, z: f32| M4::t(tip.x, tip.y, tip.z) * M4::s1(K) * M4::t(x, y, z);
    match tool {
        // A shovel scoop: a dished blade, open ahead.
        Tool::Scoop => {
            b.cube1(
                t(0., -0.06, 0.06) * M4::rx(0.5) * M4::s(0.17, 0.03, 0.16),
                steel,
            );
            for side in [-1f32, 1.] {
                b.cube1(
                    t(side * 0.085, -0.04, 0.06) * M4::rx(0.5) * M4::s(0.02, 0.07, 0.15),
                    metal,
                );
            }
        }
        // A long grabber: a reach out ahead, two prongs at its end.
        Tool::Grabber => {
            let end = tip + v3(0., -0.06, 0.22) * K;
            b.rod(tip, end, 0.03 * K, 3, dark);
            for side in [-1f32, 1.] {
                b.rod(
                    end,
                    end + v3(side * 0.05, -0.02, 0.09) * K,
                    0.022 * K,
                    3,
                    paint,
                );
            }
        }
        // A drill: a cone pointing ahead and down, a band of the side's paint at its root.
        Tool::Drill => {
            b.cyl(
                t(0., -0.02, 0.09) * M4::rx(1.2) * M4::s(0.11, 0.24, 0.11),
                steel,
                7,
                0.,
            );
            b.cyl(
                t(0., 0.02, 0.02) * M4::rx(1.2) * M4::s(0.12, 0.04, 0.12),
                paint,
                7,
                1.,
            );
        }
        // A magnet: a U of the side's paint with steel tips.
        Tool::Magnet => {
            b.cube1(t(0., -0.02, 0.) * M4::s(0.16, 0.05, 0.06), paint);
            for side in [-1f32, 1.] {
                b.cube1(t(side * 0.065, -0.09, 0.) * M4::s(0.04, 0.11, 0.06), paint);
                b.cube1(
                    t(side * 0.065, -0.16, 0.) * M4::s(0.045, 0.04, 0.065),
                    steel,
                );
            }
        }
        // A pick head built on: a curved spike ahead and a flat blade behind, across the arm.
        Tool::Pick => {
            b.cube1(t(0., -0.03, 0.) * M4::s(0.06, 0.08, 0.06), metal);
            b.cyl(
                t(0., -0.04, 0.13) * M4::rx(PI / 2. + 0.3) * M4::s(0.06, 0.2, 0.06),
                steel,
                5,
                0.,
            );
            b.cube1(
                t(0., -0.02, -0.1) * M4::rx(-0.3) * M4::s(0.09, 0.03, 0.12),
                steel,
            );
        }
    }
}
#[cfg(test)]
pub fn cultist(shape: usize, paint: [f32; 3]) -> Builder {
    cultist_posed(shape, paint, BotPose::default())
}
/// A tiny robot's pose, baked into its own mesh (one mesh a frame, so thousands cost no more to
/// draw than standing still): how far through its walk cycle (0 to 1: legs, wheel and arms), and
/// how far into a cheer (arms and tools up).
#[derive(Clone, Copy, Default)]
pub struct BotPose {
    pub step: f32,
    pub cheer: f32,
}
/// The walk frames baked for each shape, and the cheer after them.
pub const BOT_WALK_FRAMES: usize = 6;
pub const BOT_FRAMES: usize = BOT_WALK_FRAMES + 1;
/// The pose of frame `k` (the last is the cheer).
pub fn bot_frame(k: usize) -> BotPose {
    if k >= BOT_WALK_FRAMES {
        BotPose {
            step: 0.,
            cheer: 1.,
        }
    } else {
        BotPose {
            step: k as f32 / BOT_WALK_FRAMES as f32,
            cheer: 0.,
        }
    }
}
/// How far each shape goes in one walk cycle (m, at 1.6 m tall): the wheel a spoke's turn, the
/// stilts a long stride, the tripod a quick skitter.
pub const BOT_STRIDE: [f32; CULTIST_SHAPES] = [0.32, 1.6, 0.8, 0.95, 0.8, 1.1];
pub fn cultist_posed(shape: usize, paint: [f32; 3], pose: BotPose) -> Builder {
    let mut b = Builder::default();
    let s = pose.step * TAU;
    let (swing, lift) = (s.sin(), s.cos());
    let cheer = pose.cheer;
    let metal = [0.56, 0.57, 0.6];
    let dark = [0.17, 0.17, 0.2];
    let eye = [0.06, 0.06, 0.08];
    // A pair of thin arms from the shoulders: a round hand on the left, and on the right (its
    // -x, facing +z) the tool it was built with.
    let arms = |b: &mut Builder, y: f32, x: f32, len: f32, tool: Tool| {
        for side in [-1f32, 1.] {
            let sh = v3(side * x, y, 0.);
            // Swinging against its legs as it walks; up in a cheer.
            let rest = v3(side * (x + 0.07), y - len, 0.05 + side * swing * 0.07);
            let up = v3(side * (x + 0.12), y + len * 0.9, 0.08);
            let hand = rest + (up - rest) * cheer;
            b.rod(sh, hand, 0.045, 4, dark);
            if side > 0. {
                b.sphere(M4::t(hand.x, hand.y, hand.z) * M4::s1(0.075), metal, 5, 3);
            } else {
                tool_arm(b, tool, hand, paint);
            }
        }
    };
    // Stepping: one foot ahead, the other back, the one coming forward lifted.
    let legs = |b: &mut Builder, x: f32, h: f32| {
        for side in [-1f32, 1.] {
            let (z, up) = (-side * swing * 0.08, (-side * lift).max(0.) * 0.05);
            b.cube1(
                M4::t(side * x, h * 0.5 + 0.04 + up, z) * M4::s(0.09, h, 0.1),
                dark,
            );
            b.cube1(
                M4::t(side * x, 0.03 + up, 0.03 + z) * M4::s(0.13, 0.06, 0.2),
                metal,
            );
        }
    };
    match shape {
        // Wheelie: squat, on one big wheel, a wide flat head with a long visor. 0.85 tall.
        0 => {
            // The wheel turns a spoke a cycle (its eight sides look the same a spoke on).
            let turn = pose.step * TAU / 8.;
            b.cyl(
                M4::t(0., 0.16, 0.) * M4::rx(turn) * M4::rz(PI / 2.) * M4::s(0.32, 0.12, 0.32),
                dark,
                8,
                1.,
            );
            b.cyl(
                M4::t(0., 0.16, 0.) * M4::rz(PI / 2.) * M4::s(0.14, 0.14, 0.14),
                metal,
                6,
                1.,
            );
            for side in [-1f32, 1.] {
                b.cube1(M4::t(side * 0.1, 0.27, 0.) * M4::s(0.04, 0.22, 0.06), metal);
            }
            b.cube(M4::t(0., 0.5, 0.) * M4::s(0.36, 0.3, 0.28), metal, 0.9, 0.9);
            b.cube1(M4::t(0., 0.5, 0.145) * M4::s(0.22, 0.16, 0.02), paint);
            b.cube(
                M4::t(0., 0.75, 0.) * M4::s(0.46, 0.16, 0.3),
                paint,
                0.95,
                0.95,
            );
            b.cube1(M4::t(0., 0.76, 0.15) * M4::s(0.36, 0.06, 0.02), eye);
            arms(&mut b, 0.6, 0.2, 0.2, Tool::Scoop);
        }
        // Stilts: a little round body high on two long thin legs, long arms, a small head with
        // an aerial. 1.3 tall.
        1 => {
            for side in [-1f32, 1.] {
                // Long strides.
                let (z, up) = (-side * swing * 0.16, (-side * lift).max(0.) * 0.07);
                b.rod(
                    v3(side * 0.08, 0.72, 0.),
                    v3(side * 0.12, 0.04 + up, z),
                    0.05,
                    4,
                    dark,
                );
                b.cube1(
                    M4::t(side * 0.12, 0.025 + up, 0.04 + z) * M4::s(0.09, 0.05, 0.16),
                    metal,
                );
            }
            b.sphere(M4::t(0., 0.82, 0.) * M4::s(0.3, 0.28, 0.26), metal, 7, 4);
            b.cube1(M4::t(0., 0.84, 0.12) * M4::s(0.16, 0.1, 0.04), paint);
            arms(&mut b, 0.9, 0.15, 0.4, Tool::Grabber);
            b.cyl(
                M4::t(0., 1.05, 0.) * M4::s(0.16, 0.14, 0.16),
                paint,
                6,
                0.85,
            );
            b.cube1(M4::t(0., 1.06, 0.075) * M4::s(0.1, 0.035, 0.02), eye);
            b.rod(v3(0., 1.12, 0.), v3(0.03, 1.32, -0.02), 0.02, 3, dark);
            b.sphere(M4::t(0.03, 1.33, -0.02) * M4::s1(0.05), paint, 5, 3);
        }
        // Barrel: a fat round body on stubby legs, a little dome head with no neck and one
        // wide eye stripe, stubby arms. 0.95 tall.
        2 => {
            legs(&mut b, 0.12, 0.16);
            b.cyl(M4::t(0., 0.45, 0.) * M4::s(0.56, 0.5, 0.56), metal, 8, 1.);
            // A band of the side's paint round its top.
            b.cyl(M4::t(0., 0.63, 0.) * M4::s(0.6, 0.06, 0.6), paint, 8, 1.);
            b.sphere(M4::t(0., 0.72, 0.) * M4::s(0.4, 0.36, 0.4), paint, 7, 3);
            b.cube1(M4::t(0., 0.8, 0.16) * M4::s(0.26, 0.05, 0.06), eye);
            arms(&mut b, 0.55, 0.29, 0.14, Tool::Drill);
        }
        // Hopper: a hauler, wide and low on four short splayed legs like a crab, an open bin
        // on its back for carrying ore home, no head: a sensor bar across its front holds its
        // eyes, and its magnet reaches out ahead. 0.65 tall. (It replaced a TV head: the owner,
        // "too human shaped. Why would a robot here have something tv looking?")
        3 => {
            for (sx, sz) in [(-1f32, -1f32), (1., -1.), (-1., 1.), (1., 1.)] {
                // A splayed strut from under its corner down to the ground, shuffling in
                // diagonal pairs.
                let pair = sx * sz;
                let (z, up) = (pair * swing * 0.06, (pair * lift).max(0.) * 0.04);
                b.rod(
                    v3(sx * 0.2, 0.3, sz * 0.15),
                    v3(sx * 0.34, 0.02 + up, sz * 0.27 + z),
                    0.055,
                    4,
                    dark,
                );
            }
            b.cube(
                M4::t(0., 0.32, 0.) * M4::s(0.48, 0.16, 0.4),
                metal,
                0.92,
                0.92,
            );
            // The bin: four walls of the side's paint, open on top, a lump of ore in it.
            for (x, z, w, d) in [
                (0., 0.18, 0.46, 0.04),
                (0., -0.18, 0.46, 0.04),
                (0.21, 0., 0.04, 0.32),
                (-0.21, 0., 0.04, 0.32),
            ] {
                b.cube1(M4::t(x, 0.5, z) * M4::s(w, 0.2, d), paint);
            }
            b.cube1(M4::t(0., 0.41, 0.) * M4::s(0.38, 0.02, 0.32), dark);
            b.lump(
                M4::t(0.04, 0.48, -0.02) * M4::s(0.2, 0.14, 0.18),
                [0.35, 0.3, 0.28],
                0,
                0.25,
                3.,
            );
            // The sensor bar across its front, where its eyes are.
            b.cube1(M4::t(0., 0.33, 0.215) * M4::s(0.32, 0.07, 0.05), eye);
            // The magnet, out ahead on a short arm from its front corner.
            let (from, hand) = (v3(-0.17, 0.3, 0.2), v3(-0.22, 0.24 + 0.22 * cheer, 0.34));
            b.rod(from, hand, 0.045, 4, dark);
            tool_arm(&mut b, Tool::Magnet, hand, paint);
        }
        // Tripod: three thin legs splayed out, a drum body, one big eye lamp in a ring of the
        // side's paint, two little claws. 1.0 tall.
        4 => {
            for k in 0..3 {
                let a = k as f32 / 3. * TAU + PI;
                // A skitter: each foot steps in turn.
                let ph = s + k as f32 * TAU / 3.;
                let foot = v3(
                    a.sin() * 0.3,
                    0.02 + ph.cos().max(0.) * 0.05,
                    a.cos() * 0.3 + ph.sin() * 0.06,
                );
                b.rod(
                    v3(a.sin() * 0.08, 0.42, a.cos() * 0.08),
                    foot,
                    0.04,
                    4,
                    dark,
                );
            }
            b.cyl(M4::t(0., 0.6, 0.) * M4::s(0.34, 0.4, 0.34), metal, 8, 0.8);
            b.cyl(
                M4::t(0., 0.72, 0.15) * M4::rx(PI / 2.) * M4::s(0.28, 0.04, 0.28),
                paint,
                8,
                1.,
            );
            b.cyl(
                M4::t(0., 0.72, 0.175) * M4::rx(PI / 2.) * M4::s(0.18, 0.02, 0.18),
                eye,
                8,
                1.,
            );
            b.cyl(M4::t(0., 0.85, 0.) * M4::s(0.22, 0.1, 0.22), paint, 7, 0.6);
            for side in [-1f32, 1.] {
                let claw = v3(side * 0.25, 0.46 + 0.34 * cheer, 0.18);
                b.rod(v3(side * 0.16, 0.62, 0.05), claw, 0.04, 3, dark);
                b.cube1(
                    M4::t(claw.x, claw.y, claw.z) * M4::s(0.06, 0.06, 0.08),
                    metal,
                );
            }
        }
        // Bucket: a worker, a bucket for a hat with an eye slot under its rim, a pick head built
        // onto its right forearm. 1.0 tall.
        _ => {
            legs(&mut b, 0.1, 0.3);
            b.cube(
                M4::t(0., 0.5, 0.) * M4::s(0.32, 0.32, 0.24),
                metal,
                0.85,
                0.9,
            );
            b.cube1(M4::t(0., 0.52, 0.125) * M4::s(0.18, 0.18, 0.02), paint);
            arms(&mut b, 0.62, 0.18, 0.24, Tool::Pick);
            b.cyl(M4::t(0., 0.74, 0.) * M4::s(0.22, 0.12, 0.22), metal, 6, 1.);
            b.cyl(M4::t(0., 0.9, 0.) * M4::s(0.34, 0.24, 0.34), paint, 8, 1.3);
            b.cube1(M4::t(0., 0.8, 0.13) * M4::s(0.16, 0.035, 0.03), eye);
        }
    }
    b
}

/// A tiny robot's teal pupils (the owner, 2026-12-01: "They need teal pupils too. Its the
/// robots soul"): each shape's in its own eye, as `pupils` places the demigods'. Discs (as
/// `Fx::Disc`, in the robot's frame before it's scaled to 1.6 m), drawn glowing over the eye:
/// two in the wheelie's visor, one slit in the stilts' eye slot, two in the barrel's stripe, two
/// in the hopper's sensor bar, one in the tripod's lamp, two small ones under the bucket's brim.
pub fn cultist_pupils(shape: usize) -> Vec<M4> {
    use std::f32::consts::FRAC_PI_2;
    // A quarter smaller than first drawn (the owner: "Their pupils are slightly too big").
    const K: f32 = 0.75;
    let disc = |x: f32, y: f32, z: f32, w: f32, h: f32| {
        M4::t(x, y, z) * M4::rx(FRAC_PI_2) * M4::s(w * K, 1., h * K)
    };
    let pair =
        |dx: f32, y: f32, z: f32, w: f32, h: f32| vec![disc(-dx, y, z, w, h), disc(dx, y, z, w, h)];
    match shape {
        0 => pair(0.08, 0.76, 0.163, 0.07, 0.045),
        1 => vec![disc(0., 1.06, 0.088, 0.07, 0.028)],
        2 => pair(0.065, 0.8, 0.193, 0.055, 0.04),
        3 => pair(0.08, 0.33, 0.243, 0.06, 0.04),
        4 => vec![disc(0., 0.72, 0.188, 0.085, 0.085)],
        _ => pair(0.042, 0.8, 0.148, 0.05, 0.03),
    }
}

#[cfg(test)]
mod cultist_tests {
    use super::*;
    #[test]
    fn every_tiny_robot_has_its_teal_pupils_on_its_face() {
        for shape in 0..CULTIST_SHAPES {
            let p = cultist_pupils(shape);
            assert!(!p.is_empty(), "shape {shape} has a pupil");
            for m in p {
                let at = m.apply(V3::ZERO);
                assert!(
                    at.z > 0.08 && at.y > 0.25,
                    "shape {shape}: on its face, {at:?}"
                );
            }
        }
    }
    #[test]
    fn every_tiny_robot_walks_and_cheers_in_baked_frames() {
        for shape in 0..CULTIST_SHAPES {
            let rest = cultist(shape, [0.3, 0.4, 0.6]);
            let frames: Vec<Builder> = (0..BOT_FRAMES)
                .map(|k| cultist_posed(shape, [0.3, 0.4, 0.6], bot_frame(k)))
                .collect();
            // Every frame the same mesh, posed differently: as cheap as standing still.
            for f in &frames {
                assert_eq!(f.tris(), rest.tris(), "shape {shape}");
            }
            assert!(
                frames[1].d != frames[4].d,
                "shape {shape} moves as it walks"
            );
            assert!(frames[BOT_WALK_FRAMES].d != rest.d, "shape {shape} cheers");
        }
    }
    #[test]
    fn the_tiny_robots_are_cheap_enough_for_thousands() {
        for shape in 0..CULTIST_SHAPES {
            let b = cultist(shape, [0.3, 0.4, 0.6]);
            let n = b.tris();
            assert!((80..=300).contains(&n), "shape {shape}: {n} triangles");
        }
    }
}
