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
    pub(super) fn draw_digger(&mut self, gl: &mut Gl, d: &stompy_sim::digger::Digger, blur: f32) {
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
        // Its shell as the sim turns it: rolling any way as a free ball, a wheel on the gyro,
        // upright standing.
        let [x, y, z] = d.shell;
        // (squashed along the world's up, not the shell's, so a rolling ball doesn't wobble)
        let base = M4::t(d.pos.x, d.pos.y, d.pos.z)
            * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5)
            * M4::basis(x, y, z);
        // How far through its transformation (0 standing, 1 a ball), and each part's share.
        let p = curl_pose(1. - d.open);
        // Walking, its body bobs and sways over its planted feet (`anim::digger_body`).
        let (walk, unwalk) = crate::anim::body_m(&crate::anim::digger_body(d));
        let body_at = base * walk;
        // Where the shields' grips are standing, and the shoulders.
        let grip = |side: f32| v3(side * 1.95, 0.25, 0.15);
        let shoulder = |side: f32| v3(side * 0.65, 0.6, -0.05);
        // The shields: standing, flat discs out on its arms; the arms swing them in and they
        // clap shut round it as the ball's two sides (a snap just past shut), which roll.
        for (k, side) in [-1f32, 1.].into_iter().enumerate() {
            let at = grip(side) * (1. - p.shut);
            let sm = body_at
                * M4::t(at.x, at.y, at.z)
                * M4::s(
                    lerp(0.32, 1., p.shields),
                    lerp(0.8, 1., p.shields),
                    lerp(0.8, 1., p.shields),
                );
            gl.draw(&m.shield[k], &sm, one, 0.);
        }
        // The bucket wheel: its body standing, swelling to the band round the ball; it spins as
        // it digs. Curled, it sits on the axle, dead centre, so the ball rolls true (the owner,
        // 2026-12-05: "I don't like the way the gyro section is off center so it wobbles when
        // you roll. I don't want the center section to raise and lower as you dig either").
        let body = body_at
            * M4::t(0., lerp(0.1, 0., p.wheel), 0.)
            * M4::s1(lerp(0.72, 1., p.wheel))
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
        if p.standing {
            // The frame round the wheel folds in behind it.
            gl.draw(
                &m.frame,
                &(body_at * M4::t(0., 0.1 * (1. - p.frame), 0.) * M4::s1(lerp(0.85, 0.7, p.frame))),
                one,
                0.,
            );
            // The head ducks: it tips forward, face down, and sinks into the frame between the
            // shields, a pill bug tucking in (its size kept until it's inside).
            let hm = body_at
                * M4::t(0., lerp(1.75, 0.5, p.head), lerp(0.4, 0.3, p.head))
                * M4::rx(lerp(0.12, 1.3, p.head))
                * M4::s1(lerp(1., 0.8, p.inside));
            gl.draw(&m.head, &hm, one, 0.);
            // Its two teal pupils, the demigods' signature (they go out as it tucks in).
            if p.head < 0.85 {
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
            }
            // The arms, out to the shields' grips; as the shields close they fold back into
            // their shoulders.
            let arm_k = 1. - p.arms;
            if arm_k > 0.02 {
                for (k, side) in [-1f32, 1.].into_iter().enumerate() {
                    let (a, b) = (shoulder(side), grip(side) * (1. - p.shut));
                    let b = a + (b - a) * arm_k;
                    gl.draw(
                        &m.arm[k],
                        &(body_at * along_x(a, b, DIG_ARM, side, arm_k.max(0.3))),
                        one,
                        0.,
                    );
                }
            }
            // The legs: standing, reaching down to its planted feet (they stay where they
            // landed, whatever the body does: two-bone legs, the knees forward). Curling, they
            // fold up: the feet drawn up under the front of the wheel, the knees up to its chest.
            let (c, sn) = (d.heading.cos(), d.heading.sin());
            let local = |q: V3| {
                let q = q - d.pos;
                unwalk.apply(v3(q.x * c - q.z * sn, q.y, q.x * sn + q.z * c))
            };
            for (k, side) in [(0, 1f32), (1, -1.)] {
                let stand_hip = v3(side * 0.75, -0.55, 0.);
                let stand_ankle = if d.feet_ok {
                    local(d.feet[k].pos) + v3(0., 0.35, 0.)
                } else {
                    v3(side * 0.85, -1.85, -0.1)
                };
                let hip = stand_hip.mix(v3(side * 0.6, -0.35, 0.), p.legs);
                let ankle = stand_ankle.mix(v3(side * 0.55, -0.7, 0.75), p.legs);
                let knee = stompy_sim::gait::solve_knee(
                    hip,
                    ankle,
                    v3(side * 0.2, 0.3 * p.legs, 1.),
                    DIG_THIGH,
                    DIG_SHIN,
                );
                let lk = lerp(1., 0.8, p.inside);
                gl.draw(&m.thigh, &(body_at * limb(hip, knee, lk)), one, 0.);
                gl.draw(&m.shin, &(body_at * limb(knee, ankle, lk)), one, 0.);
                // The foot: flat on the ground standing; folded, its sole turned out and back.
                let fm =
                    body_at * M4::t(ankle.x, ankle.y, ankle.z) * M4::rx(-1.4 * p.legs) * M4::s1(lk);
                gl.draw(&m.foot, &fm, one, 0.);
            }
        }
        // Past its top (`blur`, 0 to 1 flat out on the gyro), smeared: curled, the ball drawn
        // again behind itself, stretched along the way it's going and dithered thin, twice.
        let sp = d.vel.len();
        if blur > 0.02 && !p.standing && sp > 1. {
            let u = d.vel * (1. / sp);
            let shell = M4::basis(x, y, z);
            for (back, stretch, cov) in SMEAR {
                let at = d.pos - u * (back * blur);
                let m0 =
                    M4::t(at.x, at.y, at.z) * stretch_along(u, 1. + (stretch - 1.) * blur) * shell;
                gl.dither(cov * blur);
                gl.draw(&m.shield[0], &m0, one, 0.);
                gl.draw(&m.shield[1], &m0, one, 0.);
                gl.draw(&m.wheel, &(m0 * M4::rx(-d.wheel)), one, 0.);
            }
            gl.dither(1.);
        }
        self.digger = Some(meshes);
    }

    /// Past its top speed (`blur`), streaks: thin glowing slivers that appear in front of the
    /// camera, out toward the screen's edges and corners, each stretched back along the way it's
    /// going, left where they appear (so it rushes past them and they stream off the edges) and
    /// dithered away over their short life, or as they near the screen's middle. The faster, the
    /// more and the longer.
    pub(super) fn draw_streaks(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        d: &stompy_sim::digger::Digger,
        blur: f32,
        vp: &M4,
    ) {
        let dt = clamp(g.time - self.streaks_t, 0., 0.1);
        self.streaks_t = g.time;
        for s in &mut self.streaks {
            s.life -= dt;
        }
        self.streaks.retain(|s| s.life > 0.);
        let sp = d.vel.len();
        if blur > 0.02 && sp > 1. {
            let u = d.vel * (1. / sp);
            let (eye, look, right, up) = (self.eye, self.look, self.right, self.up);
            let (ty, tx) = (self.tan_y, self.tan_y * self.aspect);
            let mut n = STREAK_RATE * blur * dt + self.streak_carry;
            while n >= 1. {
                n -= 1.;
                let mut rnd = || {
                    self.streak_rng ^= self.streak_rng << 13;
                    self.streak_rng ^= self.streak_rng >> 17;
                    self.streak_rng ^= self.streak_rng << 5;
                    (self.streak_rng >> 8) as f32 / (1u32 << 24) as f32
                };
                // In front of the camera, out toward the screen's edges and corners (the owner,
                // 2026-12-05: "The streaks should be on the edges of the screen, not the middle"),
                // left there in the world, so it rushes past them and they stream off the edges.
                let a = rnd() * TAU;
                let out = lerp(STREAK_CLEAR, 1.1, rnd());
                let deep = lerp(STREAK_NEAR, STREAK_FAR, rnd());
                let at = eye
                    + look * deep
                    + right * (a.cos() * out * tx * deep)
                    + up * (a.sin() * out * ty * deep);
                let life = lerp(0.18, 0.32, rnd());
                self.streaks.push(Streak {
                    at,
                    back: u * (sp * STREAK_LEN * lerp(0.6, 1., blur)),
                    w: deep * STREAK_W,
                    life,
                    life0: life,
                });
            }
            self.streak_carry = n;
        }
        if self.streaks.len() > STREAKS_MAX {
            let extra = self.streaks.len() - STREAKS_MAX;
            self.streaks.drain(..extra);
        }
        // (whatever was queued before, drawn as usual)
        self.flush(gl);
        for s in &self.streaks {
            // (dithered away as it nears the screen's middle)
            let k = s.life / s.life0
                * smooth(clamp(
                    (edge(vp, s.at) - STREAK_FADE) / (STREAK_CLEAR - STREAK_FADE),
                    0.,
                    1.,
                ));
            if k <= 0.01 {
                continue;
            }
            self.batch.fx(
                Fx::Beam,
                true,
                &beam_mat(s.at - s.back, s.at, s.w),
                STREAK_COL,
                dissolve(1., k * 0.85),
            );
        }
        // Over the picture, like speed lines: a tunnel's walls or the ground near the camera
        // don't hide them, nor does the fog (they're far enough out to be lost in a tunnel's);
        // flat, their own colour.
        let l = &mut self.batch.fx[fx_index(Fx::Beam) * 2 + 1];
        gl.depth(false, false);
        gl.mode(Mode::Hud);
        gl.draw_inst(&self.fx[fx_index(Fx::Beam)], l);
        l.clear();
        gl.mode(Mode::Lit);
        gl.depth(true, true);
    }
}

/// The ball's smear past its top: each copy this far back (m, flat out), this much longer along
/// the way it's going, and this much of it drawn (flat out).
const SMEAR: [(f32, f32, f32); 2] = [(1.4, 1.35, 0.5), (3., 1.7, 0.25)];
/// The streaks past its top: this many a second flat out, at most this many at once, as long
/// as this many seconds of its speed (6 m at 212 km/h), this wide for each metre from the camera
/// (about 4 pixels on the Deck), this pale.
const STREAK_RATE: f32 = 140.;
const STREAKS_MAX: usize = 96;
const STREAK_LEN: f32 = 0.1;
const STREAK_W: f32 = 0.006;
const STREAK_COL: [f32; 3] = [0.85, 0.82, 0.74];
/// The streaks keep to the screen's edges (the owner, 2026-12-05: "The streaks should be on the
/// edges of the screen, not the middle"): they appear from this far out from the middle (0 the
/// middle, 1 the edge, `edge`) to just past the edge, and fade out nearer in than `STREAK_FADE`.
const STREAK_CLEAR: f32 = 0.6;
const STREAK_FADE: f32 = 0.45;
/// How far in front of the camera they appear (m): far enough that, flat out, they take their
/// short life to stream off the edges, not a few frames.
const STREAK_NEAR: f32 = 18.;
const STREAK_FAR: f32 = 50.;

/// How far out from the screen's middle a world point lands: 0 in the middle, 1 at the nearest
/// side's edge (more past it); 0 behind the camera.
fn edge(vp: &M4, p: V3) -> f32 {
    let m = &vp.0;
    let (cx, cy, cw) = (
        m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
        m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
        m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15],
    );
    if cw <= 0.01 {
        return 0.;
    }
    hypot2(cx / cw, cy / cw)
}
/// One streak: where its head is, back along it to its tail, and how long it has left.
pub(super) struct Streak {
    at: V3,
    back: V3,
    /// Its width (m): wider the further from the camera it appears, so about as thick on screen.
    w: f32,
    life: f32,
    life0: f32,
}
/// A stretch by `k` along the unit `u`, nothing across it.
fn stretch_along(u: V3, k: f32) -> M4 {
    let c = |e: V3, ue: f32| e + u * ((k - 1.) * ue);
    M4::basis(
        c(v3(1., 0., 0.), u.x),
        c(v3(0., 1., 0.), u.y),
        c(v3(0., 0., 1.), u.z),
    )
}

/// How far each part is through the digger's transformation at `t` (0 standing, 1 a ball), each
/// 0 to 1 (the owner, 2026-12-03: "more of a transformation instead of the head shrinking into
/// the center"). In order, curling: the legs fold up (the first half), the head ducks and sinks
/// in, the wheel swells to its band, the arms swing the shields in and they clap shut round it
/// (the last two thirds, a snap just past shut). Standing up it plays backward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CurlPose {
    pub legs: f32,
    pub head: f32,
    pub frame: f32,
    pub wheel: f32,
    pub arms: f32,
    /// The shields' thickness, flat discs to the ball's sides, and how far in they've come (a
    /// little past 1 at the snap).
    pub shields: f32,
    pub shut: f32,
    /// The last of it, all but shut: what's tucked in eases a little smaller to stay inside.
    pub inside: f32,
    /// Whether anything but the ball shows (once shut, the rest is inside it).
    pub standing: bool,
}
pub(super) fn curl_pose(t: f32) -> CurlPose {
    let t = clamp(t, 0., 1.);
    let stage = |a: f32, b: f32| smooth((t - a) / (b - a));
    let s = clamp((t - 0.45) / 0.55, 0., 1.);
    // Eased in, then a snap: past shut a hair and back.
    let snap = smooth(s) + 0.1 * (PI * clamp((s - 0.7) / 0.3, 0., 1.)).sin();
    CurlPose {
        legs: stage(0., 0.45),
        head: stage(0.15, 0.6),
        frame: stage(0.3, 0.8),
        wheel: stage(0.3, 0.9),
        arms: stage(0.5, 0.85),
        shields: smooth(s),
        shut: snap,
        inside: stage(0.6, 0.95),
        standing: t < 0.97,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_transforms_in_order_and_nothing_shrinks_away_while_it_shows() {
        // Standing: as it stands; a ball: shut, the rest inside.
        let p = curl_pose(0.);
        assert_eq!((p.legs, p.head, p.shut, p.inside), (0., 0., 0., 0.));
        assert!(p.standing);
        let p = curl_pose(1.);
        assert!((p.shut - 1.).abs() < 1e-4 && !p.standing);
        // The legs fold first, the head ducks in next, the shields close last, past shut a hair.
        let at = |t: f32| curl_pose(t);
        assert!(at(0.3).legs > 0.6 && at(0.3).shut < 0.01);
        assert!(at(0.5).legs > 0.99 && at(0.5).head > 0.5 && at(0.5).shut < 0.05);
        let most = (0..=100)
            .map(|k| at(k as f32 / 100.).shut)
            .fold(0f32, f32::max);
        assert!(most > 1.01 && most < 1.1, "the snap: {most}");
        // The head and legs keep their size until it's nearly shut.
        assert!(at(0.6).inside < 0.01);
    }
}
