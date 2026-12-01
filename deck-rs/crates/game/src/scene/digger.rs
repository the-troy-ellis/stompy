//! Drawing the digger (docs/specs/09-ground.md, part 4).
use super::*;

impl Scene {
    /// The digger (the owner's look, 2026-11-30, after the rolling robot in their photo; its
    /// parts in `models::digger`, as detailed as the other demigods', in its side's paint): a
    /// robot that curls up into a ball. Standing, it's upright on two crouched legs with big flat
    /// feet, a domed head with lit eyes, its body the bucket wheel held in a frame, and its arms
    /// out to the sides holding two big round shields. Curled, the shields close in as the ball's
    /// two sides (they roll), the bucket wheel is the band round its middle with scoops that pop
    /// up, spin and dig (RT), and the head, frame, arms and legs tuck away.
    pub(super) fn draw_digger(&mut self, gl: &mut Gl, d: &stompy_sim::digger::Digger) {
        use crate::models::{DIG_ARM, DIG_EYES};
        // Its thigh and shin, metres (the standing pose's crouch).
        const DIG_THIGH: f32 = 0.9;
        const DIG_SHIN: f32 = 0.9;
        let meshes = self.digger.take().unwrap_or_else(|| {
            let mut p = crate::models::digger(self.detail.max(1), crate::look::paint(0));
            let up = |b: &mut Builder| b.upload(gl);
            let mut eye = Builder::default();
            eye.cube1(M4::s(0.4, 0.28, 0.08), [1., 1., 1.]);
            DiggerMeshes {
                shield: [up(&mut p.shield[0]), up(&mut p.shield[1])],
                wheel: up(&mut p.wheel),
                scoop: up(&mut p.scoop),
                frame: up(&mut p.frame),
                head: up(&mut p.head),
                arm: [up(&mut p.arm[0]), up(&mut p.arm[1])],
                thigh: up(&mut p.thigh),
                shin: up(&mut p.shin),
                foot: up(&mut p.foot),
                eye: up(&mut eye),
            }
        });
        let m = &meshes;
        let one = [1., 1., 1.];
        let sq = d.squash.x * 0.04;
        // Swung up a tube's wall, it leans in toward the tube's middle.
        let base = M4::t(d.pos.x, d.pos.y, d.pos.z)
            * M4::ry(d.heading)
            * M4::rz(d.bank - d.lean)
            * M4::rx(d.tumble[0] + d.wobble[0])
            * M4::rz(d.tumble[1] + d.wobble[1])
            * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5);
        // How curled: 1 a ball, 0 standing; and how much it stands.
        let c = smooth(1. - d.open);
        let w = 1. - c;
        // Where the shields' grips are standing, and the shoulders.
        let grip = |side: f32| v3(side * 1.95, 0.25, 0.15);
        let shoulder = |side: f32| v3(side * 0.65, 0.6, -0.05);
        // The shields: the ball's sides, rolling; standing, out on its arms, flattened to discs.
        let roll = wrap(d.spin) * c;
        for (k, side) in [-1f32, 1.].into_iter().enumerate() {
            let at = grip(side) * w;
            let sm = base
                * M4::t(at.x, at.y, at.z)
                * M4::rx(roll)
                * M4::s(lerp(0.32, 1., c), lerp(0.8, 1., c), lerp(0.8, 1., c));
            gl.draw(&m.shield[k], &sm, one, 0.);
        }
        // The bucket wheel: the band round the ball, or its body standing; it spins as it digs,
        // and the arms lower it to dig down and raise it to dig up.
        let body = base
            * M4::t(0., lerp(0.1, d.lift.x * 0.55, c), 0.)
            * M4::s1(lerp(0.72, 1., c))
            * M4::rx(-d.wheel);
        gl.draw(&m.wheel, &body, one, 0.);
        let out = smooth(d.buckets);
        for k in 0..8 {
            let a = k as f32 / 8. * TAU;
            let sm = body
                * M4::rx(a)
                * M4::t(0., lerp(1.75, 2.45, out), 0.)
                * M4::s(1., lerp(0.5, 1., out), 1.);
            gl.draw(&m.scoop, &sm, one, 0.);
        }
        if w > 0.02 {
            // The frame round the wheel, the head on its neck, its eyes lit.
            gl.draw(
                &m.frame,
                &(base * M4::t(0., 0.1, 0.) * M4::s1(w * 0.85)),
                one,
                0.,
            );
            let hm = base * M4::t(0., 1.75 * w, 0.4 * w) * M4::rx(0.12) * M4::s1(w);
            gl.draw(&m.head, &hm, one, 0.);
            // Its two teal pupils, the demigods' signature.
            gl.mode(Mode::Emissive);
            for x in [-DIG_EYES[0], DIG_EYES[0]] {
                gl.draw(
                    &m.eye,
                    &(hm * M4::t(x, DIG_EYES[1], DIG_EYES[2])),
                    PUPIL,
                    1.,
                );
            }
            gl.mode(Mode::Lit);
            // The arms, out to the shields' grips.
            for (k, side) in [-1f32, 1.].into_iter().enumerate() {
                let (a, b) = (shoulder(side) * w, grip(side) * w);
                gl.draw(
                    &m.arm[k],
                    &(base * along_x(a, b, DIG_ARM, side, w)),
                    one,
                    0.,
                );
            }
            // The legs: standing on the ground, reaching down to its planted feet (they stay
            // where they landed: two-bone legs, the knees forward); in the air or folding, tucked.
            let (c, sn) = (d.heading.cos(), d.heading.sin());
            let local = |p: V3| {
                let q = p - d.pos;
                v3(q.x * c - q.z * sn, q.y, q.x * sn + q.z * c)
            };
            for (k, side) in [(0, 1f32), (1, -1.)] {
                let hip = v3(side * 0.75, -0.55, 0.);
                let ankle = if d.feet_ok {
                    local(d.feet[k].pos) + v3(0., 0.35, 0.)
                } else {
                    v3(side * 0.85, -1.85, -0.1)
                };
                let knee = stompy_sim::gait::solve_knee(
                    hip,
                    ankle,
                    v3(side * 0.2, 0., 1.),
                    DIG_THIGH,
                    DIG_SHIN,
                );
                let (hip, knee, ankle) = (hip * w, knee * w, ankle * w);
                gl.draw(&m.thigh, &(base * limb(hip, knee, w)), one, 0.);
                gl.draw(&m.shin, &(base * limb(knee, ankle, w)), one, 0.);
                let fm = base * M4::t(ankle.x, ankle.y, ankle.z) * M4::s1(w);
                gl.draw(&m.foot, &fm, one, 0.);
            }
        }
        self.digger = Some(meshes);
    }
}
