//! ORIDE (docs/specs/32-oride.md): a low tub of a body slung between two great folded legs, its
//! knees up over its deck; a face tipped up, looking where it's going next; its sign, NO RIDERS,
//! worn down to its name.
use super::*;

const WHITE: [f32; 3] = [0.9, 0.87, 0.76];
/// Its body leans back this much on its hips.
const TIP: f32 = -0.1;

/// A tapered core and a plate down its front, hanging `l` from its joint.
fn shank(b: &mut Builder, l: f32, (w, d): (f32, f32), core: [f32; 3], plate: Option<[f32; 3]>) {
    b.bbox(
        t(0., -l / 2., 0.),
        v3(w * 0.8, l, d * 0.75),
        w * 0.1,
        0.92,
        core,
    );
    if let Some(c) = plate {
        let size = v3(w, l * 0.74, d * 0.5);
        b.bbox(t(0., -l * 0.5, d * 0.3), size, w * 0.12, 0.92, c);
    }
}
/// A sign painted on at `m`: the letters of `text` from `from` to `to` whole, those outside worn to
/// flecks, more the further off.
fn sign(b: &mut Builder, m: M4, text: &str, (from, to): (usize, usize), px: f32, whole: bool) {
    let n = text.len() as f32;
    for (i, ch) in text.bytes().enumerate() {
        let left = i >= from && i < to;
        if ch == b' ' || !(left || whole) {
            continue;
        }
        let g = crate::font::FONT[(ch - 32) as usize].as_bytes();
        let far = if i < from {
            from - i
        } else {
            (i + 1).saturating_sub(to)
        };
        let gone = if left { 0. } else { 0.42 + 0.12 * far as f32 };
        for r in 0..7 {
            for c in 0..5 {
                let h = ((i * 97 + r * 31 + c * 57) as f32 * 12.9898).sin() * 43758.547;
                if g[r * 5 + c] != b'#' || h - h.floor() < gone {
                    continue;
                }
                let x = (i as f32 - n / 2.) * 6. + c as f32 + 1.;
                let k = px * 0.51;
                let p = |dx: f32, dy: f32| {
                    m.apply(v3(x * px + dx * k, (3. - r as f32) * px + dy * k, 0.))
                };
                let away = m.apply(v3(0., 0., 1.)) - m.apply(V3::ZERO);
                let mid = p(0., 0.) + away * 9.;
                b.quad(p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.), WHITE, mid);
            }
        }
    }
}
/// Its head, in its torso's frame.
fn head() -> M4 {
    t(0., 2.75 - 2.35, 1.75) * M4::rx(-0.5)
}
/// Where its pupil lies, in its torso's frame, looking straight out of the socket.
pub(super) fn eye() -> M4 {
    head() * t(0., -0.05, 0.45)
}
pub(super) const EYE_R: f32 = 0.55;

pub fn oride(level: u8, paint: [f32; 3]) -> Parts {
    let c = chassis(Ch::Hopper);
    let g = geo_for(Ch::Hopper);
    let (dark, deep, acc) = (mulc(paint, 0.5), mulc(paint, 0.32), c.acc);
    let hi = level >= 2;
    let n = if hi { 14 } else { 8 };

    // Its hips: an axle right through.
    let mut hip = Builder::default();
    hip.rod(v3(-1.7, 0., -0.6), v3(1.7, 0., -0.6), 0.7, n, STEEL);

    // The thigh: a drum at each end, a rod between. (Its spring is drawn live: `scene/mechs.rs`.)
    let mut uleg = Builder::default();
    shank(&mut uleg, g.l1, (0.75, 0.8), deep, None);
    uleg.rod(v3(0., 0., 0.), v3(0., -g.l1, 0.), 0.62, n, STEEL_BARE);
    uleg.bbox(
        t(0., -g.l1 * 0.52, 0.72),
        v3(0.95, g.l1 * 0.5, 0.2),
        0.06,
        0.9,
        paint,
    );
    drum(&mut uleg, V3::ZERO, 1.3, 0.9, n, dark, STEEL);
    drum(&mut uleg, v3(0., -g.l1, 0.), 1.35, 1.1, n, dark, STEEL);

    // The shin: a cap over the knee, a sleeve on a rod, the ankle.
    let mut lleg = Builder::default();
    lleg.bbox(t(0., 0.55, 0.), v3(1.2, 0.5, 1.3), 0.12, 0.75, paint);
    shank(&mut lleg, g.l2 - 1.2, (0.8, 0.9), deep, Some(paint));
    lleg.rod(
        v3(0., -g.l2 + 1.6, 0.),
        v3(0., -g.l2, 0.),
        0.46,
        n,
        STEEL_BARE,
    );
    drum(&mut lleg, v3(0., -g.l2, 0.), 0.8, 0.8, n, dark, STEEL);

    // The foot: a long flipper of three toes and a heel, its ankle well back on it.
    let mut foot = Builder::default();
    let (w, l, h, y) = (1.7, 3.6, 0.5, -g.ankle);
    foot.bbox(
        t(0., y + h * 0.55, 0.5),
        v3(w * 0.9, h * 1.1, l * 0.55),
        h * 0.2,
        0.8,
        dark,
    );
    for k in [-1f32, 0., 1.] {
        foot.bbox(
            t(0., 0., 0.5) * M4::ry(k * 0.28) * t(k * w * 0.24, y + h * 0.36, l * 0.42),
            v3(w / 3. * 0.86, h * 0.72, l * 0.5),
            h * 0.16,
            0.82,
            paint,
        );
    }
    foot.bbox(
        t(0., y + h * 0.32, 0.5 - l * 0.36),
        v3(w * 0.45, h * 0.64, l * 0.3),
        h * 0.14,
        0.8,
        paint,
    );

    // The body: a low tub, its deck flat, a rail round it.
    let mut torso = Builder::default();
    let b = &mut torso;
    let y0 = g.torso_y;
    let at = |y: f32, z: f32| t(0., y - y0, z) * M4::rx(TIP);
    b.bbox(at(2.35, 0.), v3(2.9, 1.5, 3.6), 0.45, 0.95, paint);
    b.bbox(at(1.6, -0.1), v3(2.2, 0.6, 2.9), 0.2, 1.1, deep);
    let d = at(3.12, -0.45);
    b.bbox(d, v3(2.6, 0.16, 2.5), 0.04, 1., dark);
    let rail = [
        (-1.2, 1.1),
        (-1.2, -1.15),
        (0., -1.2),
        (1.2, -1.15),
        (1.2, 1.1),
    ];
    let up = |(x, z): (f32, f32)| d.apply(v3(x, 0.75, z));
    for p in rail.windows(2) {
        b.rod(up(p[0]), up(p[1]), 0.1, 6, acc);
    }
    for (x, z) in [
        (-1.2, -1.15),
        (0., -1.2),
        (1.2, -1.15),
        (-1.2, 0.),
        (1.2, 0.),
    ] {
        b.rod(d.apply(v3(x, 0., z)), up((x, z)), 0.1, 6, STEEL_BARE);
    }
    // The face, a brow over it, the eye's socket.
    let f = head();
    b.bbox(f, v3(2.1, 1.5, 0.9), 0.25, 0.9, paint);
    let brow = f * t(0., 0.72, 0.3) * M4::rx(0.15);
    b.bbox(brow, v3(2.2, 0.22, 0.9), 0.06, 0.9, acc);
    let (e, r) = (eye(), EYE_R);
    let k = |z: f32| e.apply(v3(0., 0., z));
    let round = if hi { 18 } else { 10 };
    b.rod(k(-r * 0.5), k(r * 0.12), r * 2.3, round, dark);
    b.rod(k(r * 0.1), k(r * 0.16), r * 1.9, round, TUBE);
    for i in 0..if hi { 9 } else { 0 } {
        let (s, c) = (i as f32 / 9. * TAU).sin_cos();
        let p = |z: f32| e.apply(v3(c * r * 1.05, s * r * 1.05, z));
        b.rod(p(r * 0.1), p(r * 0.2), r * 0.14, 6, STEEL);
    }
    // NO RIDERS, where they climb on.
    b.bbox(at(2.4, -1.95), v3(2.5, 0.62, 0.12), 0.03, 1., deep);
    let words = "NO RIDERS";
    sign(b, at(2.4, -2.03) * M4::ry(PI), words, (1, 7), 0.043, hi);
    for s in [1., -1.] {
        let m = t(s * 1.46, 2.45 - y0, 0.05) * M4::ry(s * PI / 2.);
        sign(b, m, words, (1, 7), 0.04, hi);
    }

    // The arms: small, tucked, a pepperpot on each.
    let mut arm = Builder::default();
    drum(&mut arm, V3::ZERO, 0.7, 0.45, n, dark, STEEL);
    let hand = v3(0., -1.2, 1.15);
    let m = M4::limb(V3::ZERO, hand, v3(0., 0., 1.), 1.);
    let l = hand.len();
    arm.bbox(m * t(0., -l / 2., 0.), v3(0.34, l, 0.3), 0.04, 0.92, deep);
    arm.bbox(
        m * t(0., -l / 2., 0.13),
        v3(0.42, l * 0.74, 0.2),
        0.05,
        0.92,
        paint,
    );
    let mut barrel = Builder::default();
    barrel.rod(v3(0., -1.2, 1.0), v3(0., -1.2, 2.35), 0.42, n, STEEL);
    barrel.rod(v3(0., -1.2, 2.3), v3(0., -1.2, 2.4), 0.3, n, TUBE);

    // A ram down the back of the shin and one at the heel.
    let ram = |from, to, d, fat| Piston { from, to, d, fat };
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
        antenna: None,
        toe1: Builder::default(),
        toe2: Builder::default(),
        toes: &[],
        legs: 2,
        toe_len: 0.,
        knee: ram([0., -3.6, -0.5], [0., -1.4, -0.45], 0.24, 1.),
        ankle: ram([0., -g.l2 + 1.7, -0.42], [0., -0.1, -0.55], 0.2, 0.7),
    }
}
