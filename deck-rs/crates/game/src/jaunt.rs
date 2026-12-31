//! The body of a demigod walking at home (docs/specs/31-the-walk-at-home.md), on top of what the
//! sim moves (`stompy_sim::jaunt`: its legs, and what it's looking at). Its whole top half is its
//! head: it's left behind setting off, tips over its toes stopping, and goes on one side to look
//! at things. Drawn only: where it is, where its feet are and how quickly it answers never change.
use crate::anim::pace;
use stompy_sim::gait::swing_now;
use stompy_sim::jaunt::{of, Eye, Jaunt};
use stompy_sim::math::*;
use stompy_sim::spring::Spring;
use stompy_sim::{Game, Mech};

/// Full swing by this share of its top speed (it ambles at `stroll::AMBLE`), and this much of it
/// left at a run.
const FULL: f32 = 0.3;
const RUN: f32 = 0.6;
/// The furthest setting off or stopping throws it (rad), and how far it dips with it (m for each
/// m/s², and at most).
const THROW: f32 = 0.42;
const DIP: f32 = 0.022;
const DIP_MAX: f32 = 0.45;
/// Its head rocks after its hips on a spring this stiff and this damped, and a bit further.
const LATE_K: f32 = 110.;
const LATE_ZETA: f32 = 0.45;
const LATE_MORE: f32 = 1.25;
/// Bending down to a robot, its knees bend this much too (m).
const SQUAT: f32 = 0.55;
/// Its knees are never quite straight: this share of its legs.
const STRAIGHT: f32 = 0.975;
/// The furthest its hips are pulled down to its feet (m).
const DOWN: f32 = 0.8;
/// Stood still: how far its weight shifts, and its breath lets it down (m).
const SHIFT: f32 = 0.22;
const BREATH: f32 = 0.09;
/// On tiptoe: its arms out this far and up this far (rad).
const TIP_OUT: f32 = 0.5;
const TIP_UP: f32 = 0.35;

/// How it's carried this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Its hips: up and across (m), and over (rad, about z).
    pub bob: f32,
    pub sway: f32,
    pub hip: f32,
    /// Its top half: over (rad, about z) and forward (rad).
    pub roll: f32,
    pub nod: f32,
    /// Its arms, left (x > 0) then right: up from hanging, out from its sides, and in across its
    /// front (rad).
    pub arms: [[f32; 3]; 2],
}

/// What it carries from frame to frame.
#[derive(Default)]
pub struct Carry {
    t: f32,
    speed: f32,
    /// Its hips' lean and its head's after it; thrown fore and aft; on one side to look; bent to
    /// look; knees bent.
    late: Spring,
    throw: Spring,
    tilt: Spring,
    nod: Spring,
    dip: Spring,
    /// Each arm up, and both in.
    up: [Spring; 2],
    across: Spring,
    pub pose: Pose,
}
impl Carry {
    /// On by the sim's time since last frame. `m` is the one you're outside of.
    pub fn tick(&mut self, g: &Game, m: &Mech) {
        let dt = g.time - self.t;
        self.t = g.time;
        if m.jaunt <= 0. || !(0.0..0.1).contains(&dt) {
            *self = Carry {
                t: g.time,
                speed: m.speed,
                ..Default::default()
            };
            return;
        }
        if dt == 0. {
            return;
        }
        let j = of(m.key());
        let mut step = step_of(&j, m);
        step.bob += j.rise;
        // Thrown by its own starts and stops.
        let acc = (m.speed - self.speed) / dt;
        self.speed = m.speed;
        let fwd = m.walk.cos();
        self.throw.tune(55., j.slack);
        self.throw
            .step(dt, clamp(-acc * j.give * fwd, -THROW, THROW));
        let (tilt, nod, squat, up, across) = eyed(g, m, &j);
        self.dip.tune(90., 0.5);
        self.dip
            .step(dt, -(acc.abs() * DIP).min(DIP_MAX) - squat * SQUAT);
        self.late.tune(LATE_K, LATE_ZETA);
        self.late.step(dt, step.lean * LATE_MORE);
        self.tilt.tune(j.quick, 0.5);
        self.tilt.step(dt, tilt);
        self.nod.tune(j.quick, 0.6);
        self.nod.step(dt, nod);
        for (s, to) in self.up.iter_mut().zip(up) {
            s.tune(j.quick.min(70.), 0.55);
            s.step(dt, to);
        }
        self.across.tune(j.quick.min(70.), 0.7);
        self.across.step(dt, across);
        let (k, tip) = (m.jaunt, m.tiptoe);
        // Stood still it breathes, and its weight goes slowly from foot to foot.
        let still = 1. - smooth(pace(m) / FULL);
        let breath = (g.time * 1.7).sin();
        let shift = (g.time * 0.8).sin() * still;
        step.sway += SHIFT * shift;
        step.lean -= SHIFT * 0.12 * shift;
        step.bob -= BREATH * (0.5 + 0.5 * breath) * still;
        let arm = |i: usize| {
            [
                step.arms[i] + self.up[i].x - self.throw.x * 0.9 + tip * TIP_UP + breath * 0.03,
                tip * TIP_OUT + self.throw.x.abs() * 0.5 + 0.06,
                self.across.x,
            ]
            .map(|a| a * k)
        };
        // (never higher than its legs reach)
        let bob = (step.bob + self.dip.x) * k;
        self.pose = Pose {
            bob: bob.min(room(m, step.sway * k, step.lean * k).max(-DOWN)),
            sway: step.sway * k,
            hip: step.lean * k,
            // (its head late after its hips, so the roll it's drawn with is the difference)
            roll: (self.late.x - step.lean + self.tilt.x) * k,
            nod: (self.throw.x + self.nod.x + 0.018 * breath * still) * k,
            arms: [arm(0), arm(1)],
        };
    }
}

/// How far its hips can go up, its feet where they are, before a leg is straight (m, at its own
/// scale), its hips this far across and over.
fn room(m: &Mech, sway: f32, hip: f32) -> f32 {
    let (g, s) = (&m.geo, m.ch.scale);
    let full = (g.l1 + g.l2) * s * STRAIGHT;
    let base = M4::t(m.x, m.y + m.bob - m.sag.x, m.z)
        * M4::ry(m.yaw)
        * M4::s1(s)
        * M4::rx(m.tilt_p.x)
        * M4::rz(m.lean + m.tilt_r.x)
        * M4::t(m.sway + sway, 0., m.surge)
        * M4::rz(hip);
    let up = |i: usize| {
        let l = &g.legs()[i];
        let (h, f) = (base.apply(v3(l.hx, g.hip, l.hz)), m.feet[i].pos);
        let (dx, dz) = (f.x - h.x, f.z - h.z);
        let up = (full * full - dx * dx - dz * dz).max(0.).sqrt();
        (f.y + g.ankle * s + up - h.y) / s
    };
    (0..g.n_legs).map(up).fold(f32::INFINITY, f32::min)
}

/// Its hips and arms from where it is in its stride.
struct Step {
    bob: f32,
    sway: f32,
    lean: f32,
    arms: [f32; 2],
}
fn step_of(j: &Jaunt, m: &Mech) -> Step {
    let p = pace(m).min(1.);
    let k = smooth(p / FULL) * lerp(1., RUN, smooth((p - 0.5) / 0.3));
    let legs = m.geo.legs();
    let (ph, side) = (legs[0].ph, legs[0].hx.signum());
    let sw = swing_now(m, pace(m));
    // Steps since its first foot last came down: a footfall at every whole and half.
    let since = m.cyc - ph - sw;
    let over = side * (TAU * (since - (1. - sw) * 0.5)).cos();
    let down = 0.5 + 0.5 * (TAU * 2. * since).cos();
    let swing = |i: usize| {
        let on = if i == 0 { 1. } else { -1. };
        let ph = legs.iter().find(|l| l.hx * on > 0.).map_or(0., |l| l.ph);
        -j.arms * k * (TAU * (m.cyc - ph)).sin()
    };
    Step {
        bob: -j.bounce * k * down * down.sqrt(),
        sway: j.sway * k * over,
        lean: -j.waddle * k * over,
        arms: [swing(0), swing(1)],
    }
}

/// What looking at whatever it's looking at does to it: its head on one side, how far it bends,
/// how far its knees do (0 to 1), its arms up, and in.
fn eyed(g: &Game, m: &Mech, j: &Jaunt) -> (f32, f32, f32, [f32; 2], f32) {
    let s = &g.stroll;
    let walking = pace(m) > 0.05;
    // On one side, and after a while on the other.
    let flip = |t: f32| {
        if (t / (j.gaze * 0.7)) as i32 % 2 == 0 {
            1.
        } else {
            -1.
        }
    };
    if s.you && !walking {
        return (0.8 * j.tilt * flip(g.time), 0., 0.15, [0.; 2], 0.);
    }
    let way = |at: V3| wrap((at.x - m.x).atan2(at.z - m.z) - m.view_yaw());
    match s.eye {
        None => (0., 0., 0., [0.; 2], 0.),
        // (its head goes over toward it)
        Some(e @ (Eye::Bot(at) | Eye::Up(at))) if walking => {
            let lean = if way(at) > 0. { -1. } else { 1. };
            let down = if matches!(e, Eye::Up(_)) { -0.4 } else { 0.4 };
            (0.6 * j.tilt * lean, down * j.stoop, 0., [0.; 2], 0.)
        }
        Some(Eye::Bot(at)) => {
            let d = hypot2(at.x - m.x, at.z - m.z);
            let near = clamp((40. - d) / 20., 0.4, 1.);
            let back = -0.35 * near; // its arms go back as it bends
            (
                j.tilt * flip(s.eye_for),
                j.stoop * near,
                near,
                [back; 2],
                0.,
            )
        }
        Some(Eye::Up(_)) => (
            0.5 * j.tilt * flip(s.eye_for),
            -0.8 * j.stoop,
            0.,
            [0.; 2],
            0.,
        ),
        // One, then the other: up in front of it, and its head over to it.
        Some(Eye::Hands) => {
            let on = flip(s.eye_for);
            let up = if on > 0. { [1.15, 0.55] } else { [0.55, 1.15] };
            (-0.7 * j.tilt * on, 0.5 * j.stoop, 0.2, up, 0.3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stompy_sim::data::*;
    use stompy_sim::state::start_free_play;
    use stompy_sim::update::update;
    use stompy_sim::Input;

    /// At home in `ch`, outside it, with nobody else about.
    fn at_home(ch: Ch) -> Game {
        let mut g = Game::new(3);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            0,
            3,
            ch,
            Diff::Normal,
            true,
        );
        let (team, at) = (g.p().team, g.p().pos());
        let c = stompy_sim::city::found(&mut g, at, team, ch);
        g.cities[c].buildings.clear();
        let (o, id) = (g.cities[c].pos, g.player);
        let p = &mut g.mechs[id];
        (p.x, p.z) = (o.x - 24., o.z - 24.);
        p.y = g.ter.height(p.x, p.z);
        stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
        g.stroll.allow = true;
        g
    }

    /// Walking about at home, stopping, turning and running: no leg is drawn past its reach, its
    /// top half never goes over further than a person would believe, and it's all gone in the eye.
    #[test]
    fn it_carries_itself_and_keeps_its_legs() {
        for &ch in Ch::ALL {
            let mut g = at_home(ch);
            let mut c = Carry::default();
            let (mut reach, mut most, mut moved) = (0f32, 0f32, 0f32);
            let (mut hi, mut lo, mut over) = (f32::MIN, f32::MAX, 0f32);
            for f in 0..60 * 24 {
                let a = (f / 100) as f32 * 1.9;
                let go = if f % 100 < 65 { 1. } else { 0. };
                let i = Input {
                    thr: a.cos() * go,
                    turn: a.sin() * go,
                    run: f % 400 > 300,
                    ..Default::default()
                };
                update(&mut g, &i, 1. / 60.);
                c.tick(&g, g.p());
                let (m, p) = (g.p(), c.pose);
                if m.jaunt < 1. {
                    continue;
                }
                let (geo, sc) = (m.geo, m.ch.scale);
                let base = M4::t(m.x, m.y + m.bob - m.sag.x, m.z)
                    * M4::ry(m.yaw)
                    * M4::s1(sc)
                    * M4::rx(m.tilt_p.x)
                    * M4::rz(m.lean + m.tilt_r.x)
                    * M4::t(m.sway, 0., m.surge)
                    * M4::t(p.sway, p.bob, 0.)
                    * M4::rz(p.hip);
                for (k, l) in geo.legs().iter().enumerate() {
                    let hip = base.apply(v3(l.hx, geo.hip, l.hz));
                    let ankle = m.feet[k].pos + v3(0., geo.ankle * sc, 0.);
                    reach = reach.max((ankle - hip).len() / ((geo.l1 + geo.l2) * sc));
                }
                most = most.max((p.hip + p.roll).abs()).max(p.nod.abs());
                moved = moved.max(p.nod.abs() + p.hip.abs());
                if f % 100 > 25 && f % 100 < 60 && f % 400 < 300 {
                    let y = m.bob - m.sag.x + p.bob * sc;
                    (hi, lo) = (hi.max(y / sc), lo.min(y / sc));
                    over = over.max((p.hip + p.roll).abs());
                }
            }
            assert!(reach < 1.08, "{ch:?}: a leg reaches {reach}");
            assert!(most < 0.9, "{ch:?}: over by {most}");
            assert!(moved > 0.12, "{ch:?}: hardly moved: {moved}");
            assert!(hi - lo > 0.35, "{ch:?}: no spring in it: {}", hi - lo);
            assert!(over > 0.05, "{ch:?}: no waddle: {over}");
            // In: gone by the time the iris opens on the cockpit.
            let shoot = Input {
                ballistic: true,
                ..Default::default()
            };
            for _ in 0..(stompy_sim::stroll::IN_T * 60.) as usize {
                update(&mut g, &shoot, 1. / 60.);
                c.tick(&g, g.p());
            }
            assert_eq!(g.p().jaunt, 0., "{ch:?}");
            assert_eq!(c.pose, Pose::default(), "{ch:?}");
        }
    }
}
