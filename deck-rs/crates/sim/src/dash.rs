//! The dash (docs/specs/15-dash.md): a quick burst on the jets the way the left stick points,
//! as the view faces. The owner, 2026-12-03: "I think titanfall is the feel im aiming for"; of
//! the spec's questions: "1 hop 2 sure 3 it should spend jump jet fuel 4 move its punch to r4 5
//! shove since we already have that mechanic with the digger 6 no heat cost 7 do recommended 8
//! no dash".
//!
//! A press, and it hops a hand's breadth off the ground on its jets (so its feet are up the whole
//! way and nothing slides) and is thrown along, every demigod alike; its speed bleeds off and it
//! comes down about 12 m on, walking on at the speed it lands with. A dash spends half the jets'
//! fuel, no heat. A demigod without jump jets has a tank for dashing alone. Into an enemy, it
//! shoves and staggers it (the digger's ram); into a friend, it stops. Not in the air.
use crate::data::*;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// A dash under way (`t` > 0: its time left) or coming down from one: its velocity over the
/// ground, and the way it was going (world yaw).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    pub t: f32,
    pub v: [f32; 2],
    pub way: f32,
}

/// The share of the jets' fuel a dash spends (two from full; a jump needs it all).
pub const DASH_FUEL: f32 = 0.5;
/// Thrown along this fast (m/s, on top of what it was walking that way), its speed bleeding
/// off to `DASH_END` over `DASH_T` s; then it comes down. About 12 m in all.
pub const DASH_V: f32 = 54.;
pub const DASH_END: f32 = 22.;
pub const DASH_T: f32 = 0.3;
/// The hop: up this far at once, and this fast (m/s), so it's a hand's breadth up at the top and
/// coming down when the time's up.
const DASH_LIFT: f32 = 0.2;
const DASH_VY: f32 = 2.7;
/// A demigod without jump jets fills its dashing tank in this long (s), as the jets do.
pub const DASH_RECHARGE: f32 = 3.;
/// Into an enemy at full speed, the shove (m/s, by weight, as a punch's) and the stagger (s).
pub const DASH_SHOVE: f32 = 10.;
const DASH_STAGGER: f32 = 0.5;
/// Coming down: the landing's force (light).
const DASH_LAND: f32 = 0.25;

/// Why demigod `id` can't dash now, if it can't.
pub fn can_dash(g: &Game, id: MechId) -> bool {
    let m = &g.mechs[id];
    let legs = m.hp[Sec::LL.i()] > 0. || m.hp[Sec::RL.i()] > 0.;
    !g.no_dash
        && m.alive
        && !m.shutdown
        && !m.air
        && !m.thrown
        && m.down.is_none()
        && m.stagger <= 0.
        && m.melee.is_none()
        && m.jet.charge == 0.
        && m.dash.is_none()
        && legs
        && m.fuel >= DASH_FUEL
}

/// The way a dash goes (world yaw) from the left stick (`across` left positive, `along` ahead)
/// round `face` (the aim, or on the old sticks the legs): the way it points, or with it let
/// go, straight back.
pub fn way_of(face: f32, across: f32, along: f32) -> f32 {
    if hypot2(across, along) < crate::sticks::STILL {
        wrap(face + PI)
    } else {
        wrap(face + across.atan2(along))
    }
}

/// Dash demigod `id` the way `way` (world yaw). Returns whether it went; a press it can't
/// answer is a flat tick (the player's only).
pub fn dash(g: &mut Game, id: MechId, way: f32) -> bool {
    if g.no_dash {
        return false;
    }
    if !can_dash(g, id) {
        if id == g.player {
            g.sfx(Sfx::Dash(false), None);
        }
        return false;
    }
    let m = &mut g.mechs[id];
    let (dx, dz) = (way.sin(), way.cos());
    // What it was walking that way it keeps, on top.
    let w = m.yaw + m.walk;
    let carry = (w.sin() * dx + w.cos() * dz) * m.speed;
    let v = DASH_V + carry.max(0.);
    m.dash = Some(Dash {
        t: DASH_T,
        v: [dx * v, dz * v],
        way,
    });
    m.speed = 0.;
    m.walk = wrap(way - m.yaw);
    m.vy = DASH_VY;
    m.y += DASH_LIFT;
    m.air = true;
    m.air_t = 0.;
    m.fuel -= DASH_FUEL;
    // The torso rolls away from the way it goes, the hull's weight left behind.
    let roll = -wrap(way - m.yaw - m.twist).sin();
    let at = m.pos();
    feel(
        g,
        Feel::Dash,
        Some(id),
        1.,
        roll,
        None,
        if id == g.player { None } else { Some(at) },
    );
    g.sfx_by(id, Sfx::Dash(true), at);
    puff(g, id, 6);
    true
}

/// The jets' smoke from the hips, thrown back from the way it goes, and dust off the ground.
fn puff(g: &mut Game, id: MechId, n: usize) {
    let m = &g.mechs[id];
    let Some(d) = m.dash else { return };
    let (s, at) = (m.ch.scale, m.pos());
    let hip = at + v3(0., m.geo.height * s * 0.45, 0.);
    let back = v3(-d.way.sin(), 0., -d.way.cos());
    let col = dust_col(g, 0.85);
    for k in 0..n {
        let r = &mut g.rng;
        let side = v3(r.range(-1., 1.), r.range(-0.3, 0.5), r.range(-1., 1.)) * s;
        let (v, life, size) = (
            back * r.range(6., 12.) + v3(r.range(-2., 2.), r.range(0., 2.), r.range(-2., 2.)),
            r.range(0.5, 1.),
            r.range(0.7, 1.2) * s,
        );
        particle(
            g,
            hip + side,
            v,
            life,
            size,
            [0.4, 0.38, 0.36],
            PKind::Smoke,
            0.,
        );
        if k % 2 == 0 {
            let r = &mut g.rng;
            let foot = at + v3(r.range(-1.5, 1.5) * s, 0.3, r.range(-1.5, 1.5) * s);
            let v = back * r.range(3., 7.) + v3(0., r.range(1., 2.5), 0.);
            let (life, size) = (r.range(0.5, 0.9), r.range(0.6, 1.1) * s);
            particle(g, foot, v, life, size, col, PKind::Smoke, 0.);
        }
    }
    let r = &mut g.rng;
    let fire = hip + v3(r.range(-0.5, 0.5), 0., r.range(-0.5, 0.5)) * s;
    particle(
        g,
        fire,
        back * 8.,
        0.15,
        0.8 * s,
        [1., 0.7, 0.3],
        PKind::Fire,
        0.,
    );
}

/// A dashing tank's fuel for a demigod without jump jets (the jets fill their own).
pub fn refuel(g: &mut Game, id: MechId, dt: f32) {
    let m = &mut g.mechs[id];
    if crate::data::jets_def(m.jets).is_none() {
        m.fuel = (m.fuel + dt / DASH_RECHARGE).min(1.);
    }
}

/// Fuel enough for a dash again (going from `was`): a soft click and a tick in the hands.
pub fn back_in(g: &mut Game, id: MechId, was: f32) {
    let now = g.mechs[id].fuel;
    let crossed = |at: f32| was < at && now >= at;
    if id == g.player && !g.no_dash && (crossed(DASH_FUEL) || crossed(1.)) {
        feel(g, Feel::DashBack, Some(id), 1., 0., None, None);
        g.sfx(Sfx::DashBack, None);
    }
}

/// A dash going on: its speed bleeding off, the way it walks held to it, a streak of smoke, and
/// what it runs into. Knocked down or thrown mid-dash, it's over.
pub fn step(g: &mut Game, id: MechId, dt: f32) {
    let m = &mut g.mechs[id];
    let Some(mut d) = m.dash else { return };
    if !m.alive || m.down.is_some() || m.thrown {
        m.dash = None;
        return;
    }
    if d.t > 0. {
        d.t -= dt;
        let sp = hypot2(d.v[0], d.v[1]);
        if sp > DASH_END {
            let to = (sp - (DASH_V - DASH_END) / DASH_T * dt).max(DASH_END);
            d.v = [d.v[0] * to / sp, d.v[1] * to / sp];
        }
    }
    m.walk = wrap(d.way - m.yaw);
    m.dash = Some(d);
    if d.t > 0. && g.rng.chance(0.5) {
        puff(g, id, 1);
    }
    ram(g, id);
}

/// Coming down from a dash: what it carries the way it went it walks on with (no faster than its
/// top speed). Returns the landing's force.
pub fn land(m: &mut Mech) -> f32 {
    let Some(d) = m.dash.take() else { return 0. };
    let along = d.v[0] * d.way.sin() + d.v[1] * d.way.cos();
    m.speed = clamp(along, 0., m.max_speed);
    m.walk = wrap(d.way - m.yaw);
    DASH_LAND
}

/// Dashing into another demigod: an enemy is shoved and staggered (by weight, as the digger's
/// ram); a friend just stops it. Either way it stops against it and comes down.
fn ram(g: &mut Game, id: MechId) {
    let Some(d) = g.mechs[id].dash else { return };
    let mine = g.mechs[id].team;
    for o in 0..g.mechs.len() {
        let (m, t) = (&g.mechs[id], &g.mechs[o]);
        if o == id || !t.alive || m.y > t.top() - 0.5 || t.y > m.top() - 0.5 {
            continue;
        }
        let (dx, dz) = (t.x - m.x, t.z - m.z);
        let dist = hypot2(dx, dz);
        if dist >= (m.radius() + t.radius()) * 1.05 || dist < 1e-3 {
            continue;
        }
        let dir = [dx / dist, dz / dist];
        let closing = d.v[0] * dir[0] + d.v[1] * dir[1];
        if closing <= 1. {
            continue;
        }
        let k = clamp(closing / DASH_V, 0., 1.);
        let enemy = t.team != mine;
        if enemy {
            crate::melee::knock(g, o, Some(id), DASH_SHOVE * k, dir, false);
            let t = &mut g.mechs[o];
            t.stagger = t.stagger.max(DASH_STAGGER * k);
        }
        let m = &mut g.mechs[id];
        if let Some(d) = m.dash.as_mut() {
            d.v = [d.v[0] - dir[0] * closing, d.v[1] - dir[1] * closing];
            d.t = 0.;
        }
        let at = m.pos() + v3(dir[0], 0., dir[1]) * m.radius() + v3(0., m.top() - m.y, 0.) * 0.5;
        feel(
            g,
            Feel::Punch,
            Some(id),
            0.4 + 0.6 * k,
            0.,
            None,
            if id == g.player { None } else { Some(at) },
        );
        g.sfx(Sfx::Ram(k), Some(at));
        if enemy {
            g.sfx(Sfx::Clang(Sec::T), Some(at));
        }
        return;
    }
}
