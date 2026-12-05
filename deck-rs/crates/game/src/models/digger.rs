//! The digger (docs/specs/09-ground.md, part 4).
use super::*;

/// The digger's parts (docs/specs/09-ground.md, part 4; the owner's reference: a robot that
/// curls up into a ball), each in its own frame, posed by `scene/digger.rs` between standing and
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

    // A scoop: an excavator's bucket, as wide as the band's seat, with a shark fin's profile (the
    // owner, 2026-12-05: "more like a shark fin than a box", then "the same width and still look
    // like excavator scoops just with the new profile"). Its cheeks are the fin, hooked forward
    // (-z, the way the band turns): the concave edge leads and is the mouth ("Why is the scoop
    // and teeth on the convex side? That makes no sense for scooping"); the convex edge is the
    // curved back, rising steep from the hinge and curving over to the tip. Between them, the
    // curved back and a floor, dark inside. The tip is the blade: a steel lip and three teeth
    // pointing the way it cuts.
    let mut scoop = Builder::default();
    let rungs = if hi { 7 } else { 4 };
    let (outer, inner) = (0.62f32, 0.54f32);
    let inside = mulc(acc, 0.35);
    // Up the fin (t, 0 at the floor to 1 at the tip): its height, its front edge (the mouth,
    // curving in) and its back (curving over to the tip, ahead).
    let rung = |t: f32| {
        let y = -0.45 + 0.95 * t;
        let lead = -0.6 + 0.2 * t + 0.32 * (PI * t).sin() * (1. - 0.4 * t);
        let trail = 0.6 - 1.0 * t * t;
        (y, lead, trail)
    };
    for k in 0..rungs {
        let (y0, l0, t0) = rung(k as f32 / rungs as f32);
        let (y1, l1, t1) = rung((k + 1) as f32 / rungs as f32);
        let mid = v3(0., y0, (l0 + t0) * 0.5);
        for side in [1f32, -1.] {
            let (o, i) = (side * outer, side * inner);
            // The cheek, both faces, and its front (steel, the cutting edge) and back edges.
            scoop.quad(
                v3(o, y0, l0),
                v3(o, y0, t0),
                v3(o, y1, t1),
                v3(o, y1, l1),
                acc,
                mid,
            );
            scoop.quad(
                v3(i, y0, l0),
                v3(i, y0, t0),
                v3(i, y1, t1),
                v3(i, y1, l1),
                acc_dk,
                v3(side * 3., mid.y, mid.z),
            );
            let edge = v3(side * (outer + inner) * 0.5, mid.y, mid.z);
            scoop.quad(
                v3(o, y0, l0),
                v3(i, y0, l0),
                v3(i, y1, l1),
                v3(o, y1, l1),
                STEEL,
                edge,
            );
            scoop.quad(
                v3(o, y0, t0),
                v3(i, y0, t0),
                v3(i, y1, t1),
                v3(o, y1, t1),
                acc,
                edge,
            );
        }
        // The curved back between the cheeks, and its dark inside.
        let x = inner;
        scoop.quad(
            v3(-x, y0, t0),
            v3(x, y0, t0),
            v3(x, y1, t1),
            v3(-x, y1, t1),
            acc,
            mid,
        );
        let (d0, d1) = (t0 - 0.06, t1 - 0.06);
        scoop.quad(
            v3(-x, y0, d0),
            v3(x, y0, d0),
            v3(x, y1, d1),
            v3(-x, y1, d1),
            inside,
            v3(0., mid.y, t0 + 3.),
        );
    }
    // The floor, under and inside.
    let (y, l, tr) = rung(0.);
    let mid = v3(0., y, (l + tr) * 0.5);
    scoop.quad(
        v3(-outer, y, l),
        v3(outer, y, l),
        v3(outer, y, tr),
        v3(-outer, y, tr),
        acc_dk,
        mid + v3(0., 1., 0.),
    );
    scoop.quad(
        v3(-inner, y + 0.06, l),
        v3(inner, y + 0.06, l),
        v3(inner, y + 0.06, tr - 0.06),
        v3(-inner, y + 0.06, tr - 0.06),
        inside,
        mid - v3(0., 1., 0.),
    );
    // The blade's lip and its teeth, out at the tip; and the hinge.
    let (ty, tz, _) = rung(1.);
    scoop.rod(v3(-outer, ty, tz), v3(outer, ty, tz), 0.14, 6, STEEL);
    for x in [-0.4, 0., 0.4] {
        scoop.rod(v3(x, ty, tz), v3(x, ty + 0.12, tz - 0.32), 0.16, 6, STEEL);
    }
    scoop.rod(
        v3(-0.55, y, tr - 0.15),
        v3(0.55, y, tr - 0.15),
        0.22,
        8,
        STEEL,
    );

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
