//! At home, you're outside your demigod (docs/specs/30-outside-at-home.md). The owner,
//! 2026-12-27: "First person for combat third person for city life". Walking into one of your own
//! cities the view comes out of the eye and hangs behind you; walking out of it, or pulling a
//! trigger, it goes back in. Out here the left stick walks it the way you look, turning it round
//! to go, its arms hanging; it goes carefully, stepping round homes, unless you hold the dash to
//! run; and the right stick swings the view round it.
//!
//! Its first play (2026-12-29): "The controls and movement feels very wonky". So it sets off the
//! way it's asked at once and comes round in a curve, the weight in its steps, its sway and its
//! lean, not in a delay; the view goes where you put it; and once you're in you stay in.
//!
//! The sim says whether you're out, which way you look and how it walks. The camera is the game's
//! (`homecam.rs`).
use crate::data::Feel;
use crate::game::*;
use crate::jaunt::{self, Eye};
use crate::math::*;
use crate::sticks::{STILL, TWIST_MAX, WALK_TURN};

/// At home this near its middle past its last building (m); and not till you're this much
/// further is it left, so standing at its edge doesn't flip the view back and forth.
const PAST: f32 = 12.;
const LEAVE: f32 = 14.;
/// Coming home, a foe this near (m), a trigger pulled or a hit taken keeps you in; and after any of
/// them, this long (s).
pub const FOE_R: f32 = 130.;
pub const QUIET: f32 = 5.;
/// Going in takes this long (s): the triggers wait for it.
pub const IN_T: f32 = 0.35;
/// The right stick swings the view this fast (rad/s), and up and down, between these: a little
/// up at it, and nearly straight down.
const SWING: f32 = 2.6;
const TILT: f32 = 1.5;
pub const TILTS: [f32; 2] = [-0.12, 1.15];
/// Where it hangs to start with, looking down this much.
pub const TILT0: f32 = 0.24;
/// Left alone this long (s), the view drifts round after the way it walks, if that's ahead and to
/// a side: at most half this fast (rad/s). Walking across the view or toward it, it stays put.
const ALONE: f32 = 1.5;
const AFTER: f32 = 0.4;
/// Walking, the most of its top speed without running: under `wreck::CAREFUL`, so it steps round
/// homes (the AI's own, `ai::HOME_THR`).
pub const AMBLE: f32 = 0.45;
/// How fast it looks round to where it's going, its legs swing round to it (`sticks::LEG_RATE`'s),
/// and the way it's going comes round, in a curve (rad/s). From standing, or near it (m/s), it goes
/// the new way at once.
const LOOK: f32 = 5.;
const LEGS: f32 = 4.;
const CURVE: f32 = 3.4;
const SNAP: f32 = 1.;
/// It leans into the curve, this much at the tightest (rad), easing in and out (a share a second).
const BANK: f32 = 0.11;
const BANK_EASE: f32 = 5.;
/// Standing, how fast its torso turns to look at something (rad/s; and more, the quicker it is),
/// and how far round; and walking, how far its head goes round to it from where it's going.
const PEER: f32 = 0.9;
const PEER_MAX: f32 = 1.1;
const GLANCE: f32 = 0.8;
/// Its arms, hanging (the pitch they're held at).
const HANG: f32 = -0.72;

#[derive(Clone, Debug)]
pub struct Stroll {
    /// Coming out at all (the game's; DEVELOPER's HOME VIEW). Kept through a reset.
    pub allow: bool,
    /// You're outside it.
    pub on: bool,
    /// The way you look, and how far down.
    pub yaw: f32,
    pub tilt: f32,
    /// Since the view last came out or went in (s).
    pub t: f32,
    /// Since there was last any trouble (s).
    pub quiet: f32,
    /// You've been in since you came out: in you stay, till you ask or leave.
    pub kept_in: bool,
    /// How far it leans into a curve, left positive (rad).
    pub bank: f32,
    /// At one of your cities (which).
    pub home: Option<usize>,
    /// Out from the start: you stepped into it at home, so there was no eye to come out of.
    pub cut: bool,
    fresh: bool,
    /// Since you last swung the view (s).
    alone: f32,
    /// Standing still for this long (s); what it's looking at (`jaunt.rs`), for how long now, and
    /// until it looks at something else; and whether you've come round to its front, so it's
    /// looking at you.
    still: f32,
    pub eye: Option<Eye>,
    pub eye_for: f32,
    eye_t: f32,
    pub you: bool,
    /// Its hit points last frame, all told.
    hp: f32,
}
impl Default for Stroll {
    fn default() -> Stroll {
        Stroll {
            allow: false,
            on: false,
            yaw: 0.,
            tilt: TILT0,
            t: 99.,
            quiet: 99.,
            kept_in: false,
            bank: 0.,
            home: None,
            cut: false,
            fresh: true,
            alone: 0.,
            still: 0.,
            eye: None,
            eye_for: 0.,
            eye_t: 1.,
            you: false,
            hp: 0.,
        }
    }
}
impl Stroll {
    /// Whether the triggers work: not outside, nor on the way in.
    pub fn armed(&self) -> bool {
        !self.on && self.t >= IN_T
    }
}

/// How far from its middle city `c` reaches: its last building, or the shacks outside its wall.
pub fn home_r(city: &crate::city::City) -> f32 {
    if !city.shacks.is_empty() {
        return crate::sprawl::SPRAWL_MAX;
    }
    let far = city
        .buildings
        .iter()
        .map(|b| hypot2(b.pos.x - city.pos.x, b.pos.z - city.pos.z))
        .fold(0., f32::max);
    clamp(far + PAST, 40., crate::sprawl::SPRAWL_MAX)
}
/// The city of yours you're at home in; `was`, the one you were.
fn home(g: &Game, was: Option<usize>) -> Option<usize> {
    let p = g.p();
    (0..g.cities.len()).find(|&c| {
        let city = &g.cities[c];
        let more = if was == Some(c) { LEAVE } else { 0. };
        city.team == p.team && hypot2(p.x - city.pos.x, p.z - city.pos.z) < home_r(city) + more
    })
}
/// A foe near enough to be trouble.
pub fn foe_near(g: &Game) -> bool {
    let p = g.p();
    g.mechs
        .iter()
        .any(|m| m.alive && m.team != p.team && hypot2(m.x - p.x, m.z - p.z) < FOE_R)
}

/// Whether you're outside it this frame, before its controls are read.
pub fn step(g: &mut Game, i: &Input, dt: f32) {
    let seated = g.seat == Seat::Mech && g.city_game();
    if !g.stroll.allow || !seated {
        // (up at the surgeon and back, you're as you were: in, if you were in)
        let s = &g.stroll;
        g.stroll = Stroll {
            allow: s.allow,
            kept_in: s.kept_in,
            home: s.home,
            ..Default::default()
        };
        return;
    }
    let trigger = i.energy || i.ballistic || i.missile || i.missile_tap || i.fusion;
    let hp: f32 = g.p().hp.iter().sum();
    let hurt = hp < g.stroll.hp - 0.01;
    let busy = trigger || hurt || foe_near(g) || g.guide.is_some();
    let home = home(g, g.stroll.home);
    // (nothing to walk about on: it's down, or gone, or off)
    let fit = {
        let p = g.p();
        p.alive && p.down.is_none() && !p.shutdown
    };
    let s = &mut g.stroll;
    let fresh = std::mem::take(&mut s.fresh);
    s.hp = hp;
    s.t += dt;
    s.quiet = if busy { 0. } else { s.quiet + dt };
    if home.is_none() || home != s.home {
        s.kept_in = false;
    }
    s.home = home;
    if s.on {
        // (trouble alone doesn't take you in: only you do, or a fall)
        if trigger || i.view || home.is_none() || !fit {
            s.kept_in = home.is_some();
            go(g, false);
        }
        return;
    }
    let ask = i.view && home.is_some();
    s.kept_in &= !ask;
    if home.is_some() && fit && s.t > IN_T && !s.kept_in && !trigger && (ask || s.quiet > QUIET) {
        go(g, true);
        g.stroll.cut = fresh;
    }
}
/// Out of its eye, or back in.
fn go(g: &mut Game, out: bool) {
    let aim = g.p().view_yaw();
    let s = &mut g.stroll;
    (s.on, s.t, s.cut) = (out, 0., false);
    (s.still, s.eye, s.eye_t, s.bank, s.you) = (0., None, 1.5, 0., false);
    if out {
        (s.yaw, s.tilt, s.alone) = (aim, TILT0, 0.);
    }
    g.zoom = false;
    let me = Some(g.player);
    g.sfx(if out { Sfx::StepOut } else { Sfx::StepIn }, None);
    crate::feel::feel(
        g,
        Feel::StepIn,
        me,
        if out { 0.35 } else { 0.7 },
        0.,
        None,
        None,
    );
}

/// Turn `from` toward `to` by at most `by`.
fn toward(from: f32, to: f32, by: f32) -> f32 {
    wrap(from + clamp(wrap(to - from), -by, by))
}

/// On the way in, it looks round to where you were looking.
pub fn face(g: &mut Game, dt: f32) {
    if g.stroll.on || g.stroll.t > IN_T {
        return;
    }
    let (to, left) = (g.stroll.yaw, (IN_T - g.stroll.t).max(dt));
    let m = g.pm();
    let aim = m.view_yaw();
    crate::sticks::face(m, wrap(aim + wrap(to - aim) * (dt / left).min(1.)));
    m.pitch *= 1. - (dt / left).min(1.);
}

/// Outside it: the right stick swings the view, the left walks it the way you look, turning it
/// round to go. `slow`, a share, when it's lame. Returns the stick as its legs face (along,
/// across), for steering a jump.
pub fn walk(g: &mut Game, i: &Input, slow: f32, dt: f32) -> (f32, f32) {
    let (across, along) = (clamp(i.turn, -1., 1.), clamp(i.thr, -1., 1.));
    let push = hypot2(across, along).min(1.);
    let going = push >= STILL && !i.stop;
    let s = &mut g.stroll;
    let swing = i.twist * SWING * dt + i.twist_by;
    let tilt = i.pitch * TILT * dt + i.pitch_by;
    s.alone = if swing.abs() + tilt.abs() > 1e-4 {
        0.
    } else {
        s.alone + dt
    };
    s.yaw += swing;
    s.tilt = clamp(s.tilt - tilt, TILTS[0], TILTS[1]);
    let off = across.atan2(along);
    if going && s.alone > ALONE {
        s.yaw += off.sin() * off.cos().max(0.) * push * AFTER * dt;
    }
    s.yaw = wrap(s.yaw);
    let want = wrap(s.yaw + off);
    if !going {
        s.bank -= s.bank * (BANK_EASE * dt).min(1.);
    }
    look_about(g, going, dt);
    let (eye, view) = (g.stroll.eye.and_then(Eye::at), g.stroll.yaw);
    let m = g.pm();
    // Which way what it's looking at is from it.
    let eye = eye.map(|at| (at.x - m.x).atan2(at.z - m.z));
    m.pitch += (HANG - m.pitch) * (3. * dt).min(1.);
    m.centring = false;
    let twists = crate::sticks::twists(m);
    if !going {
        m.throttle = 0.;
        let back = WALK_TURN * dt;
        m.walk -= clamp(m.walk, -back, back);
        if twists {
            // Stood still, it looks at you if you've come round to its front, else at what's
            // caught its eye, else ahead.
            let you = wrap(view + PI - m.yaw);
            let see_you = you.abs() < PEER_MAX;
            let to = if see_you {
                you
            } else {
                eye.map_or(0., |a| clamp(wrap(a - m.yaw), -PEER_MAX, PEER_MAX))
            };
            let by = (PEER + jaunt::of(m.key()).quick / 60.) * dt;
            m.twist += clamp(to - m.twist, -by, by);
            g.stroll.you = see_you;
        }
        return (0., 0.);
    }
    // Off at once: from standing, the way it's asked, its legs swinging round under it as it steps;
    // moving, round in a curve. It looks where it's going first.
    // (and, walking on, round to whatever it's noticed)
    let look = eye.map_or(want, |a| want + clamp(wrap(a - want), -GLANCE, GLANCE));
    let aim = toward(m.view_yaw(), look, LOOK * slow * dt);
    let was = wrap(m.yaw + m.walk);
    let way = if m.speed.abs() < SNAP {
        want
    } else {
        toward(was, want, CURVE * slow * dt)
    };
    let round = if m.speed.abs() < SNAP {
        0.
    } else {
        wrap(way - was) / (CURVE * dt)
    };
    m.yaw = toward(m.yaw, way, LEGS * slow * dt);
    m.walk = wrap(way - m.yaw);
    if twists {
        m.twist = clamp(wrap(aim - m.yaw), -TWIST_MAX, TWIST_MAX);
    }
    let rel = wrap(want - m.yaw);
    let top = if i.run { 1. } else { AMBLE };
    // (while its legs are still coming round, no faster than they carry it that way)
    let share = crate::sticks::walk_share(m, m.walk);
    m.throttle = push * top.min(lerp(top, share, m.walk.sin().abs()));
    let s = &mut g.stroll;
    s.bank += (round * push * BANK - s.bank) * (BANK_EASE * dt).min(1.);
    (push * rel.cos(), push * rel.sin())
}
/// It looks about: at one thing for a while, then ahead for a while, or (standing) straight at
/// another. Setting off or stopping, whatever it was looking at is dropped.
fn look_about(g: &mut Game, going: bool, dt: f32) {
    let gaze = jaunt::of(g.p().key()).gaze;
    let run = g.p().speed.abs() > 0.6 * g.p().max_speed;
    let k = (g.time * 7.3) as usize;
    let s = &mut g.stroll;
    let was = s.still > 0.;
    s.still = if going { 0. } else { s.still + dt };
    s.you &= !going;
    if going == was || run {
        (s.eye, s.eye_t) = (None, if going { 1.2 } else { 0.7 });
        return;
    }
    s.eye_t -= dt;
    s.eye_for += dt;
    if let Some(e) = s.eye {
        g.stroll.eye = Some(jaunt::follow(g, e));
    }
    if g.stroll.eye_t > 0. {
        return;
    }
    let part = 0.75 + (k % 5) as f32 * 0.15;
    let next = if going && g.stroll.eye.is_some() {
        None
    } else {
        jaunt::notice(g, going, k)
    };
    if let (Some(Eye::Bot(_)), false) = (next, going) {
        let scale = g.p().ch.scale;
        g.sfx(Sfx::Nosy(scale), None);
    }
    let s = &mut g.stroll;
    s.eye = next;
    s.eye_for = 0.;
    s.eye_t = part
        * match (next, going) {
            (Some(_), false) => gaze * 1.5,
            (Some(_), true) => gaze * 0.6,
            (None, _) => gaze,
        };
}
