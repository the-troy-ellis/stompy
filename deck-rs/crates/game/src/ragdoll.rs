//! A mech thrown or toppled, as a ragdoll: points joined by sticks (Verlet integration and
//! distance constraints), with gravity, the ground and friction. Drawn only: where the mech is,
//! what hits it and the knockdown's timing stay the sim's. The impact drives it, so the struck
//! torso leads and the rest of the body follows, and arms and legs flail and trail by themselves
//! (docs/specs/06-knockdown.md). It is read back as the get-up's pose (`anim::DownPose`), so the
//! drawing, the cockpit's eye and the blend into the get-up are the same as everywhere else.
//! A few microseconds a mech; only falling mechs run one.
use crate::anim::DownPose;
use stompy_sim::data::{Knee, Legs};
use stompy_sim::gait::solve_knee;
use stompy_sim::math::*;
use stompy_sim::{Game, Mech};

/// The points, by name.
const PELVIS: usize = 0;
const CHEST: usize = 1;
const HEAD: usize = 2;
const HIP: [usize; 2] = [3, 4];
const KNEE: [usize; 2] = [5, 6];
const FOOT: [usize; 2] = [7, 8];
const SHOULDER: [usize; 2] = [9, 10];
const HAND: [usize; 2] = [11, 12];
const N: usize = 13;
const GRAVITY: f32 = 18.;
const ITERS: usize = 8;
const SUBSTEPS: usize = 2;
/// How much speed a point on the ground keeps a step (sliding friction), and in the air.
const GRIP: f32 = 0.8;
const AIR: f32 = 0.998;
/// How hard the waist resists folding (0 free, 1 rigid).
const WAIST: f32 = 0.5;
/// How fast a limb's own motion (against the body's) dies away, a second: heavy limbs on a
/// giant move with the body and only a little on their own (the owner, 2026-11-29: too floppy,
/// keep the feeling of inertia).
const LIMB_DRAG: f32 = 3.5;

/// How fast a wrecking ball tumbles a mech (radians a second, for a hit at the head or the
/// feet): slower the bigger it is, by scale^1.2 (the owner: full tumbles, slower for the big
/// ones; then: toned down, to keep the feeling of inertia).
pub const TUMBLE: f32 = 8.;
pub fn tumble_rate(scale: f32) -> f32 {
    TUMBLE / scale.powf(1.2)
}
#[derive(Clone, Copy, Debug)]
struct Point {
    p: V3,
    o: V3,
    r: f32,
}
#[derive(Clone, Copy, Debug)]
struct Stick {
    a: usize,
    b: usize,
    len: f32,
    k: f32,
    /// Only keeps them at least this far apart (a leg can't fold up into the hips).
    min_only: bool,
}
#[derive(Clone, Debug)]
pub struct Ragdoll {
    pts: [Point; N],
    sticks: Vec<Stick>,
    t: f32,
    /// Seconds it has lain still.
    still: f32,
    /// How far the get-up has taken over from the ragdoll, moved on smoothly (never a jump).
    pub handoff: f32,
    scale: f32,
}
impl Ragdoll {
    /// The mech as it stands now, as points.
    pub fn of(m: &Mech, time: f32) -> Option<Ragdoll> {
        let g = &m.geo;
        let legs = g.legs();
        if legs.len() != 2 || matches!(m.ch.legs, Legs::Quad | Legs::Hop) {
            return None;
        }
        let sc = m.ch.scale;
        let ground = M4::t(m.x, m.y, m.z) * M4::ry(m.yaw) * M4::s1(sc);
        let torso = ground * M4::t(0., g.torso_y, 0.) * M4::ry(m.twist);
        let at = |f: &M4, x: f32, y: f32, z: f32| f.apply(v3(x, y, z));
        let mut p = [V3::ZERO; N];
        p[PELVIS] = at(&ground, 0., g.hip, 0.);
        p[CHEST] = at(&torso, 0., 1.2, 0.);
        p[HEAD] = at(&torso, 0., 2.8, 0.1);
        let fwd = v3(m.yaw.sin(), 0., m.yaw.cos());
        let pole = match g.knee {
            Knee::Back => fwd * -1.,
            _ => fwd,
        };
        for (i, l) in legs.iter().enumerate() {
            p[HIP[i]] = at(&ground, l.hx, g.hip, l.hz);
            p[FOOT[i]] = m.feet[i].pos + v3(0., g.ankle * sc, 0.);
            p[KNEE[i]] = solve_knee(p[HIP[i]], p[FOOT[i]], pole, g.l1 * sc, g.l2 * sc);
        }
        for (i, s) in [1., -1.].into_iter().enumerate() {
            p[SHOULDER[i]] = at(&torso, s * g.arm_x, g.arm_y, 0.);
            p[HAND[i]] = at(&torso, s * g.arm_x, g.arm_y - 2.4, 0.3);
        }
        let radius = [
            0.9, 1.2, 0.7, 0.5, 0.5, 0.4, 0.4, 0.35, 0.35, 0.6, 0.6, 0.5, 0.5,
        ];
        let pts = std::array::from_fn(|i| Point {
            p: p[i],
            o: p[i],
            r: radius[i] * sc,
        });
        let mut sticks = vec![];
        let mut tie = |a: usize, b: usize, k: f32| {
            sticks.push(Stick {
                a,
                b,
                len: (p[a] - p[b]).len(),
                k,
                min_only: false,
            })
        };
        // Two rigid blocks, the hips and the upper body, hinged at the chest; the waist resists
        // folding a little.
        let lower = [PELVIS, HIP[0], HIP[1], CHEST];
        let upper = [CHEST, HEAD, SHOULDER[0], SHOULDER[1]];
        for block in [lower, upper] {
            for i in 0..4 {
                for j in i + 1..4 {
                    tie(block[i], block[j], 1.);
                }
            }
        }
        tie(PELVIS, HEAD, WAIST);
        tie(HIP[0], SHOULDER[0], WAIST);
        tie(HIP[1], SHOULDER[1], WAIST);
        for i in 0..2 {
            tie(HIP[i], KNEE[i], 1.);
            tie(KNEE[i], FOOT[i], 1.);
            tie(SHOULDER[i], HAND[i], 1.);
        }
        for i in 0..2 {
            sticks.push(Stick {
                a: HIP[i],
                b: FOOT[i],
                len: (p[HIP[i]] - p[FOOT[i]]).len() * 0.55,
                k: 1.,
                min_only: true,
            });
        }
        Some(Ragdoll {
            pts,
            sticks,
            t: time,
            still: 0.,
            handoff: 0.,
            scale: sc,
        })
    }
    /// Everything moving at `v` (m/s): the throw's lift and the shove.
    pub fn carry(&mut self, v: V3) {
        // One integration step's worth (the step's substeps, at 60 a second).
        let dt = 1. / (60. * SUBSTEPS as f32);
        for p in &mut self.pts {
            p.o = p.p - v * dt;
        }
    }
    /// The blow, along `dir`, landing at `at` (a world point): the points nearest it take it
    /// hardest, falling off with distance, so where it lands against the centre of mass decides
    /// the tumble: high, it goes over backward; low, its legs are swept and it pitches onto its
    /// face; to one side, it spins. With no point (a death), the upper body takes it, one
    /// shoulder more than the other. Each knee, foot and hand also gets its own small kick, from
    /// `seed`, so they flail apart. The net push is taken off: the body as a whole goes where the
    /// sim's shove takes it, and only the turning is the blow's.
    pub fn strike(&mut self, dir: V3, k: f32, at: Option<V3>, seed: u32) {
        // One integration step's worth (the step's substeps, at 60 a second).
        let dt = 1. / (60. * SUBSTEPS as f32);
        let mut rng = seed.wrapping_mul(2654435761) | 1;
        let mut rand = || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            (rng % 20001) as f32 / 10000. - 1.
        };
        let mut share = [
            0.0, 0.6, 0.9, -0.1, -0.1, -0.35, -0.35, -0.6, -0.6, 0.6, 0.6, 0.35, 0.35,
        ];
        match at {
            Some(hit) => {
                // Centred on the point it landed, out to about a torso's width.
                let r = 2.4 * self.scale;
                for (s, p) in share.iter_mut().zip(&self.pts) {
                    let d = (p.p - hit).len() / r;
                    *s = 2.2 * (-d * d).exp();
                }
            }
            None => {
                // Off-centre: one side of the body takes more of it.
                let lean = 0.35 + 0.2 * rand();
                let side = if rand() >= 0. { 1. } else { -1. };
                for (pts, s) in [(SHOULDER, side), (HAND, side), (HIP, -side * 0.5)] {
                    share[pts[0]] *= 1. + lean * s;
                    share[pts[1]] *= 1. - lean * s;
                }
            }
        }
        let mean = share.iter().sum::<f32>() / N as f32;
        let up = v3(0., 1., 0.);
        let across = dir.cross(up).norm();
        for (i, (p, s)) in self.pts.iter_mut().zip(share).enumerate() {
            let mut v = dir * (k * (s - mean));
            // Each loose end its own way: up, across and along, a different amount each.
            if KNEE.contains(&i) || FOOT.contains(&i) || HAND.contains(&i) {
                let j = k * 0.15;
                v = v + across * (j * rand()) + up * (j * rand()) + dir * (j * 0.5 * rand());
            }
            p.o = p.o - v * dt;
        }
    }
    /// A tumble: the whole body set spinning about its centre of mass, the way a blow at `at`
    /// along `dir` turns it (hit high, over backward; low, head over heels forward; to one side,
    /// a cartwheel), at `rate` radians a second for a hit at the head or the feet, less nearer
    /// the middle. A pure spin: it adds no push.
    pub fn tumble(&mut self, dir: V3, at: V3, rate: f32) {
        let dt = 1. / (60. * SUBSTEPS as f32);
        let com = self.pts.iter().fold(V3::ZERO, |a, p| a + p.p) * (1. / N as f32);
        let r = at - com;
        let axis = r.cross(dir);
        if axis.len() < 1e-3 {
            return;
        }
        let off = (r.len() / (2. * self.scale)).clamp(0.35, 1.);
        let w = axis.norm() * (rate * off);
        for p in &mut self.pts {
            let v = w.cross(p.p - com);
            p.o = p.o - v * dt;
        }
    }
    pub fn step(&mut self, g: &Game, m: &Mech) {
        let dt = (g.time - self.t).clamp(0., 0.05);
        self.t = g.time;
        if dt <= 0. {
            return;
        }
        let h = dt / SUBSTEPS as f32;
        let mut speed = 0f32; // the points' average, the last substep
        for _ in 0..SUBSTEPS {
            // The body's own motion, and each limb's against it, damped.
            let mean = self.pts.iter().fold(V3::ZERO, |a, p| a + (p.p - p.o)) * (1. / N as f32);
            let drag = (1. - LIMB_DRAG * h).max(0.);
            for (i, p) in self.pts.iter_mut().enumerate() {
                let mut v = (p.p - p.o) * AIR;
                if KNEE.contains(&i) || FOOT.contains(&i) || HAND.contains(&i) {
                    v = mean + (v - mean) * drag;
                }
                p.o = p.p;
                p.p = p.p + v + v3(0., -GRAVITY * h * h, 0.);
            }
            for _ in 0..ITERS {
                for s in &self.sticks {
                    let (a, b) = (self.pts[s.a].p, self.pts[s.b].p);
                    let d = b - a;
                    let len = d.len().max(1e-4);
                    if s.min_only && len >= s.len {
                        continue;
                    }
                    let fix = d * ((len - s.len) / len * 0.5 * s.k);
                    self.pts[s.a].p = a + fix;
                    self.pts[s.b].p = b - fix;
                }
                for p in &mut self.pts {
                    let floor = g.ter.height(p.p.x, p.p.z) + p.r;
                    if p.p.y < floor {
                        p.p.y = floor;
                    }
                }
            }
            // Friction, once a step, on the points touching the ground: they slide and slow.
            for p in &mut self.pts {
                let floor = g.ter.height(p.p.x, p.p.z) + p.r;
                if p.p.y <= floor + 0.01 {
                    p.o.x = p.p.x - (p.p.x - p.o.x) * GRIP;
                    p.o.z = p.p.z - (p.p.z - p.o.z) * GRIP;
                    p.o.y = p.o.y.max(p.p.y - 0.2 * (p.p.y - p.o.y).abs());
                }
            }
            speed = self.pts.iter().map(|p| (p.p - p.o).len() / h).sum::<f32>() / N as f32;
        }
        // Held loosely to where the sim has the mech, so the body stays on its hitbox.
        let pel = self.pts[PELVIS].p;
        let pull = v3(m.x - pel.x, 0., m.z - pel.z) * 0.15;
        for p in &mut self.pts {
            p.p += pull;
            p.o += pull;
        }
        let on_ground = self
            .pts
            .iter()
            .filter(|p| p.p.y <= g.ter.height(p.p.x, p.p.z) + p.r + 0.05)
            .count()
            >= 3;
        if on_ground && speed < 0.8 * self.scale {
            self.still += dt;
        } else {
            self.still = 0.;
        }
    }
    fn left(&self) -> V3 {
        (self.pts[HIP[0]].p - self.pts[HIP[1]].p).norm()
    }
    fn up(&self) -> V3 {
        (self.pts[CHEST].p - self.pts[PELVIS].p).norm()
    }
    /// Seconds it has lain still on the ground.
    pub fn still(&self) -> f32 {
        self.still
    }
    /// The body now, as the get-up's pose, in the mech's ground frame (the sim's place and
    /// heading), so it's drawn exactly where the points are.
    pub fn pose(&self, m: &Mech) -> DownPose {
        let g = &m.geo;
        let sc = m.ch.scale;
        let (s, c) = (m.yaw.sin(), m.yaw.cos());
        // World to the ground frame: back off the place and heading, and the scale.
        let dir = |v: V3| v3(c * v.x - s * v.z, v.y, s * v.x + c * v.z) * (1. / sc);
        let at = |v: V3| dir(v - v3(m.x, m.y, m.z));
        let pel = at(self.pts[PELVIS].p);
        // The body's frame: x its left, y its up. Read as turn (about y), then roll (about z),
        // then back (about x), the order `scene::down_frames` builds it in: that order only
        // locks up with the body on its side, never on its back.
        let x = dir(self.left()).norm();
        let up0 = dir(self.up()).norm();
        let y = (up0 - x * up0.dot(x)).norm();
        let fwd = x.cross(y).norm();
        let roll = x.y.clamp(-1., 1.).asin();
        let turn = (-x.z).atan2(x.x);
        // Undo the turn and the roll from y: what's left is the tilt back.
        let (ts, tc) = (turn.sin(), turn.cos());
        let y1 = v3(tc * y.x - ts * y.z, y.y, ts * y.x + tc * y.z);
        let (rs, rc) = (roll.sin(), roll.cos());
        let y2 = v3(rc * y1.x + rs * y1.y, -rs * y1.x + rc * y1.y, y1.z);
        let back = -(y2.z.atan2(y2.y));
        let up = y;
        let left = x;
        // The upper body against the hips.
        let t = dir(self.pts[HEAD].p - self.pts[CHEST].p).norm();
        let lean = t.dot(fwd).atan2(t.dot(up));
        let tz = left.cross(t).norm();
        let arm = |i: usize| {
            let v = dir(self.pts[HAND[i]].p - self.pts[SHOULDER[i]].p);
            (-v.dot(tz)).atan2(-v.dot(t))
        };
        let foot = |i: usize| {
            let f = at(self.pts[FOOT[i]].p);
            [f.x, f.y - g.ankle, f.z]
        };
        DownPose {
            hip_x: pel.x,
            hip_h: pel.y / g.hip,
            hip_z: pel.z,
            turn,
            back,
            roll,
            lean,
            feet: [foot(0), foot(1)],
            arms: [arm(0), arm(1)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stompy_sim::data::{Biome, Ch, Diff, TimeOfDay, Weather};
    use stompy_sim::state::start_free_play;
    fn game(ch: Ch) -> Game {
        let mut g = Game::new(1);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            0,
            1,
            ch,
            Diff::Normal,
            true,
        );
        g
    }
    fn run(g: &mut Game, r: &mut Ragdoll, secs: f32) {
        for _ in 0..(secs * 60.) as usize {
            g.time += 1. / 60.;
            let m = g.mechs[0].clone();
            r.step(g, &m);
        }
    }
    #[test]
    fn struck_the_head_leads_and_the_feet_lag() {
        let mut g = game(Ch::Kestrel);
        let m = g.mechs[0].clone();
        let mut r = Ragdoll::of(&m, g.time).unwrap();
        let (head0, foot0) = (r.pts[HEAD].p, r.pts[FOOT[0]].p);
        r.strike(v3(0., 0., -1.), 9., None, 7);
        run(&mut g, &mut r, 0.15);
        let (head, foot) = (head0.z - r.pts[HEAD].p.z, foot0.z - r.pts[FOOT[0]].p.z);
        assert!(
            head > 0.5 && head > foot + 0.5,
            "head {head} m, foot {foot} m"
        );
    }
    #[test]
    fn it_comes_to_rest_on_the_ground_in_one_piece() {
        for ch in [Ch::Kestrel, Ch::Jackal, Ch::Puncher] {
            let mut g = game(ch);
            let m = g.mechs[0].clone();
            let mut r = Ragdoll::of(&m, g.time).unwrap();
            r.carry(v3(0., 7., -6.));
            r.strike(v3(0., 0., -1.), 9., None, 7);
            run(&mut g, &mut r, 6.);
            assert!(r.still() > 0.5, "{ch:?}: still after six seconds");
            for (i, p) in r.pts.iter().enumerate() {
                let floor = g.ter.height(p.p.x, p.p.z);
                assert!(p.p.y >= floor - 0.05, "{ch:?}: point {i} underground");
            }
            for s in &r.sticks {
                let len = (r.pts[s.a].p - r.pts[s.b].p).len();
                if s.k >= 1. && !s.min_only {
                    assert!(
                        (len - s.len).abs() < 0.12 * s.len.max(1.),
                        "{ch:?}: a limb stretched"
                    );
                }
            }
            // Down: the hips near the ground, read back where the points are.
            let m = g.mechs[0].clone();
            let pose = r.pose(&m);
            assert!(pose.hip_h < 0.5, "{ch:?}: lying, hips at {}", pose.hip_h);
        }
    }
    #[test]
    fn the_limbs_flail_apart_not_in_step_and_no_two_blows_are_alike() {
        // Mirror the right side onto the left: a symmetric blow would match exactly.
        let skew = |seed: u32| {
            let mut g = game(Ch::Kestrel);
            let m = g.mechs[0].clone();
            let mut r = Ragdoll::of(&m, g.time).unwrap();
            r.carry(v3(0., 7., -6.));
            r.strike(v3(0., 0., -1.), 6., None, seed);
            run(&mut g, &mut r, 0.4);
            let c = r.pts[PELVIS].p;
            let (a, b) = (r.pts[FOOT[0]].p - c, r.pts[FOOT[1]].p - c);
            let (h, j) = (r.pts[HAND[0]].p - c, r.pts[HAND[1]].p - c);
            let mirror = |v: V3| v3(-v.x, v.y, v.z);
            (
                (a - mirror(b)).len() + (h - mirror(j)).len(),
                r.pts[HAND[0]].p,
            )
        };
        let (s1, h1) = skew(7);
        let (_, h2) = skew(8);
        // Toned down for inertia (the owner, 2026-11-29), but still never in step.
        assert!(s1 > 0.3, "out of step: {s1} m off mirrored");
        assert!((h1 - h2).len() > 0.2, "each blow its own");
    }
    #[test]
    fn where_the_blow_lands_decides_the_tumble() {
        // Struck from the front (pushed toward -z), at a point on the body; how it's turned
        // after a moment.
        let tumble = |pick: &dyn Fn(&Ragdoll) -> V3| {
            let mut g = game(Ch::Kestrel);
            let m = g.mechs[0].clone();
            let mut r = Ragdoll::of(&m, g.time).unwrap();
            let at = pick(&r);
            r.carry(v3(0., 7., -6.));
            r.strike(v3(0., 0., -1.), 6., Some(at), 3);
            run(&mut g, &mut r, 0.35);
            let m = g.mechs[0].clone();
            r.pose(&m)
        };
        let high = tumble(&|r| r.pts[HEAD].p);
        let low = tumble(&|r| (r.pts[KNEE[0]].p + r.pts[KNEE[1]].p) * 0.5);
        let side = tumble(&|r| r.pts[SHOULDER[0]].p);
        assert!(
            high.back > 0.4,
            "hit high, it goes over backward: {}",
            high.back
        );
        assert!(
            low.back < -0.2,
            "hit low, the legs go and it pitches forward: {}",
            low.back
        );
        let spun = |p: &DownPose| wrap(p.turn).abs() + p.roll.abs();
        assert!(
            spun(&side) > spun(&high) + 0.15,
            "hit on a shoulder, it spins"
        );
    }
    /// Thrown (the sim's lift for the chassis) and struck at the feet: the total turn (radians)
    /// and the fastest spin, read off the chest-to-pelvis line in the side plane.
    fn tumbled(ch: Ch, lift: f32) -> (f32, f32) {
        let mut g = game(ch);
        let m = g.mechs[0].clone();
        let mut r = Ragdoll::of(&m, g.time).unwrap();
        let at = (r.pts[FOOT[0]].p + r.pts[FOOT[1]].p) * 0.5;
        r.carry(v3(0., lift, -6.));
        r.strike(v3(0., 0., -1.), 6. * m.ch.scale, Some(at), 3);
        r.tumble(v3(0., 0., -1.), at, tumble_rate(m.ch.scale));
        let ang = |r: &Ragdoll| {
            let u = r.pts[CHEST].p - r.pts[PELVIS].p;
            u.z.atan2(u.y)
        };
        let (mut last, mut total, mut fastest) = (ang(&r), 0f32, 0f32);
        for _ in 0..240 {
            g.time += 1. / 60.;
            let m = g.mechs[0].clone();
            r.step(&g, &m);
            let a = ang(&r);
            let d = wrap(a - last);
            (last, total, fastest) = (a, total + d, fastest.max(d.abs() * 60.));
        }
        (total.abs(), fastest)
    }
    #[test]
    fn a_wrecking_ball_tumbles_them_heavily_the_big_ones_slower() {
        let (light, light_fast) = tumbled(Ch::Jackal, 9.);
        let (barry, barry_fast) = tumbled(Ch::Kestrel, 7.);
        let (heavy, heavy_fast) = tumbled(Ch::Puncher, 5.);
        println!(
            "turned: SKEDADDLE {light:.1} BARRY {barry:.1} PURPLE PUNCHER {heavy:.1}; \
             fastest: {light_fast:.1} {barry_fast:.1} {heavy_fast:.1} rad/s"
        );
        // The light one goes right over; the big ones go down hard, and turn slower.
        assert!(light > PI, "SKEDADDLE tumbles over: {light} rad");
        for (n, t) in [("BARRY", barry), ("PURPLE PUNCHER", heavy)] {
            assert!(t > 1.2, "{n} goes over: {t} rad");
        }
        assert!(heavy_fast < light_fast * 0.8, "the big one turns slower");
        // Heavy, not floppy: nothing whirls.
        assert!(
            light_fast < 12.,
            "a heavy tumble, not a spin: {light_fast} rad/s"
        );
    }
    #[test]
    fn quads_have_no_ragdoll() {
        let g = game(Ch::Warden);
        assert!(Ragdoll::of(&g.mechs[0], g.time).is_none());
    }
}
#[cfg(test)]
mod drawn {
    use super::*;
    use stompy_sim::data::{Biome, Ch, Diff, TimeOfDay, Weather};
    use stompy_sim::state::start_free_play;
    #[test]
    fn the_drawn_hips_stay_on_the_ragdoll_through_the_whole_fall() {
        let mut g = Game::new(1);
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
        let m = g.mechs[0].clone();
        let mut r = Ragdoll::of(&m, g.time).unwrap();
        r.carry(v3(0., 7., -6.));
        r.strike(v3(0., 0., -1.), 6., None, 7);
        let mut worst = 0f32;
        for _ in 0..240 {
            g.time += 1. / 60.;
            let m = g.mechs[0].clone();
            r.step(&g, &m);
            let d = r.pose(&m);
            let gg = &m.geo;
            let ground = M4::t(m.x, m.y, m.z) * M4::ry(m.yaw) * M4::s1(m.ch.scale);
            let base = ground
                * M4::t(d.hip_x, d.hip_h * gg.hip, d.hip_z)
                * M4::ry(d.turn)
                * M4::rz(d.roll)
                * M4::rx(-d.back)
                * M4::t(0., -gg.hip, 0.);
            for (i, l) in gg.legs().iter().enumerate() {
                worst = worst.max((base.apply(v3(l.hx, gg.hip, l.hz)) - r.pts[HIP[i]].p).len());
            }
        }
        // Built in the same order as `scene::down_frames`: no flip at lying flat.
        assert!(
            worst < 0.4,
            "the drawn hip strays {worst} m from the ragdoll's"
        );
    }
}
#[cfg(test)]
mod flight {
    use super::*;
    use stompy_sim::data::{Biome, Ch, Diff, TimeOfDay, Weather};
    use stompy_sim::state::start_free_play;
    #[test]
    fn thrown_it_flies_with_the_mech_and_its_legs_hold_together() {
        let mut g = Game::new(1);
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
        {
            let m = &mut g.mechs[0];
            (m.vy, m.air, m.thrown, m.push) = (7., true, true, [0., -20.]);
        }
        let m = g.mechs[0].clone();
        let mut r = Ragdoll::of(&m, g.time).unwrap();
        r.carry(v3(m.push[0], m.vy, m.push[1]));
        r.strike(v3(0., 0., -1.), 6., None, 7);
        let i = stompy_sim::Input::default();
        let (legs, mut apart, mut long) = ((m.geo.l1 + m.geo.l2) * m.ch.scale, 0f32, 0f32);
        for _ in 0..120 {
            stompy_sim::update::update(&mut g, &i, 1. / 60.);
            let m = g.mechs[0].clone();
            r.step(&g, &m);
            let p = r.pts[PELVIS].p;
            apart = apart.max(hypot2(p.x - m.x, p.z - m.z));
            for k in 0..2 {
                long = long.max((r.pts[HIP[k]].p - r.pts[FOOT[k]].p).len());
            }
        }
        assert!(apart < 4., "it keeps with the mech: {apart} m apart");
        assert!(long < legs * 1.03, "the legs hold: {long} m to {legs}");
    }
}
