//! The tiny robots (docs/specs/07-crowd.md).
use super::*;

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
/// The walk frames baked for each shape, the cheer after them, and then the walk again with the
/// arms and tools up: passing you at work, or running from you.
pub const BOT_WALK_FRAMES: usize = 6;
pub const BOT_CHEER: usize = BOT_WALK_FRAMES;
pub const BOT_FRAMES: usize = 2 * BOT_WALK_FRAMES + 1;
/// The pose of frame `k`.
pub fn bot_frame(k: usize) -> BotPose {
    if k > BOT_CHEER {
        BotPose {
            step: (k - BOT_CHEER - 1) as f32 / BOT_WALK_FRAMES as f32,
            cheer: 0.85,
        }
    } else if k == BOT_CHEER {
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
            assert!(frames[BOT_CHEER].d != rest.d, "shape {shape} cheers");
            let (a, b) = (&frames[BOT_CHEER + 1], &frames[BOT_CHEER + 4]);
            assert!(a.d != b.d, "shape {shape} runs with its arms up");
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
