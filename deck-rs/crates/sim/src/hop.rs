//! Hopping (docs/specs/32-oride.md). The owner, 2026-12-31: "Go ahead and build oride so i can test
//! it". One body plan (`Legs::Hop`) walks when it's asked gently and bounds when it's asked hard.
//!
//! A hop is ground, then air. Landing, the hull sinks onto its springs as fast as it was falling,
//! slowing to a stop at the bottom; the springs throw it up again until it's going at `HOP_V`, and
//! then it falls like anything else. So the hull (and the eye in it) never jumps, and its speed
//! never changes all at once. Its feet are planted for all of the ground part; in the air they're
//! left behind, tuck, and swing through to where it's going to come down.
use crate::data::*;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::gait::rest_foot;
use crate::game::*;
use crate::math::*;
use crate::spring::Spring;
use crate::terrain::Terrain;

/// Asked for more than this share of its top speed it hops; it goes on hopping till it's asked for
/// less than the second.
pub const START: f32 = 0.6;
pub const KEEP: f32 = 0.45;
/// Walking, it goes no faster than this (m/s).
pub const WALK_V: f32 = 5.;
/// How fast it leaves the ground (m/s) at full speed, and the share of it setting off.
pub const HOP_V: f32 = 8.;
const SMALL: f32 = 0.8;
/// How far the hull stands over where it rests as its feet leave the ground, and how far it sinks
/// under it at the bottom of a hop (m, at its own scale).
pub const LONG: f32 = 1.;
pub const DEEP: f32 = 0.6;
/// It rests low, slung between its knees; the faster it goes, the more it stands up out of them (the
/// owner, 2026-12-31: "as it increases in speed the head would raise up to allow for a better gait
/// and would bob and sway"): this far over where it rests at a walk's top speed, and at a hop's (m,
/// at its own scale), and how quickly it gets there.
pub const TALL_WALK: f32 = 2.;
pub const TALL_HOP: f32 = 3.4;
const TALL_K: f32 = 8.;
/// Walking, it rises over the foot that's down and dips between steps (m); it swings over that foot,
/// and hopping, over to one side and then the other (m), leaning with it (rad).
const VAULT: f32 = 0.24;
const SWAY: f32 = 0.5;
const LEAN: f32 = 0.085;
/// The springs' shape: over 1, stiffest at the bottom.
const CURVE: f32 = 1.6;
/// Setting off, it squats this long (s).
const CROUCH: f32 = 0.14;
/// How hard it pushes itself along and stops itself while its feet are down, and how much of its
/// speed it can lose in the air (m/s²).
const PUSH: f32 = 20.;
const BRAKE: f32 = 22.;
const DRAG: f32 = 2.;
/// In the air its feet come up this far (m, at its own scale).
const TUCK: f32 = 1.5;
/// Off its springs, how deep it squats holding JUMP, and how it shivers.
const WOUND: f32 = 0.9;
const SHIVER: f32 = 0.03;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// Walking or standing: `gait.rs`'s.
    #[default]
    Walk,
    /// Squatting, to set off.
    Crouch,
    /// Landed, sinking.
    Down,
    /// Springing up.
    Up,
    Air,
}
#[derive(Clone, Copy, Debug)]
pub struct Hop {
    pub phase: Phase,
    /// Since the phase began (s).
    pub t: f32,
    /// How fast the hull was going into it (m/s), how deep it's going (m), and where the hull was.
    v: f32,
    deep: f32,
    from: f32,
    /// In the air, how far through it (0 to 1), and its feet as it left, from its middle, in its own
    /// frame.
    pub u: f32,
    feet: [V3; 2],
    /// How much of it is walking (1) and not hopping, eased.
    pub walk: f32,
    /// Since it touched the ground, as it lands (s).
    pub past: f32,
    /// How far it stands up (m).
    pub tall: Spring,
    /// How far it's swung over to its +x side (-1 to 1), and the side its next hop goes to.
    pub over: Spring,
    side: f32,
    /// Just done hopping: the walk takes the hull from where it is.
    fresh: bool,
}
impl Default for Hop {
    fn default() -> Hop {
        Hop {
            phase: Phase::Walk,
            t: 0.,
            v: 0.,
            deep: 0.,
            from: 0.,
            u: 0.,
            feet: [V3::ZERO; 2],
            walk: 1.,
            past: 0.,
            tall: Spring::new(TALL_K, 1.),
            over: Spring::new(70., 0.8),
            side: 1.,
            fresh: false,
        }
    }
}
impl Hop {
    fn to(&mut self, phase: Phase, from: f32) {
        (self.phase, self.t, self.from) = (phase, 0., from);
    }
}

pub fn hops(m: &Mech) -> bool {
    m.ch.legs == Legs::Hop
}
/// Whether it's asking to hop now, and can.
pub fn wants(m: &Mech) -> bool {
    let need = if m.hop.phase == Phase::Walk {
        START
    } else {
        KEEP
    };
    hops(m)
        && m.alive
        && !m.shutdown
        && m.down.is_none()
        && m.stagger <= 0.
        && m.dash.is_none()
        && !m.jetting
        && m.jet.charge == 0.
        && m.hp[Sec::LL.i()] > 0.
        && m.hp[Sec::RL.i()] > 0.
        && m.throttle.abs() > need
}
/// The speed it's asked for: a walk's, unless it's hopping.
pub fn ask(m: &Mech, target: f32) -> f32 {
    if !hops(m) || m.hop.phase != Phase::Walk || m.air || wants(m) {
        target
    } else {
        clamp(target, -WALK_V, WALK_V)
    }
}
/// Its speed while it hops: pushed from the ground, kept in the air. Whether it had it in hand.
pub fn speed(m: &mut Mech, target: f32, dt: f32) -> bool {
    if !hops(m) || (m.hop.phase == Phase::Walk && !m.air) {
        return false;
    }
    m.ask = target;
    m.drv = Default::default();
    m.drv_wait = 0.;
    let more = target.abs() > m.speed.abs();
    let by = match (m.air, more) {
        (true, true) => 0.,
        (true, false) => DRAG,
        (false, true) => PUSH,
        (false, false) => BRAKE,
    };
    m.speed += clamp(target - m.speed, -by * dt, by * dt);
    true
}
/// How far ahead of it its feet come down: as far as it'll go while its hull sinks over them.
fn lead(m: &Mech, v: f32) -> f32 {
    let s = m.ch.scale;
    let t = CURVE * (LONG + DEEP) * s / v.max(4.);
    let across = 1. - 0.5 * m.walk.sin().abs();
    clamp(m.speed * t, -4.5 * s, 4.5 * s) * across
}
/// Where it is off its middle, in its own frame (its heading's), and back.
fn into(m: &Mech, p: V3) -> V3 {
    let (s, c) = m.yaw.sin_cos();
    let (dx, dz) = (p.x - m.x, p.z - m.z);
    v3(dx * c - dz * s, p.y - m.y, dx * s + dz * c)
}
fn out(m: &Mech, p: V3) -> V3 {
    let (s, c) = m.yaw.sin_cos();
    v3(m.x + p.x * c + p.z * s, m.y + p.y, m.z - p.x * s + p.z * c)
}

/// What a frame of it did.
#[derive(PartialEq, Eq)]
enum Did {
    /// Nothing: `gait.rs` has its legs.
    Walked,
    Hopped,
    Sprang,
}
fn legs(ter: &Terrain, m: &mut Mech, dt: f32) -> Did {
    let s = m.ch.scale;
    let on = m.alive && m.dash.is_none() && m.down.is_none() && m.dying.is_none();
    let whole = m.hp[Sec::LL.i()] > 0. && m.hp[Sec::RL.i()] > 0.;
    if !on || !whole {
        if m.hop.phase != Phase::Walk {
            m.hop = Hop {
                walk: m.hop.walk,
                tall: m.hop.tall,
                over: m.hop.over,
                side: m.hop.side,
                ..Hop::default()
            };
        }
        return Did::Walked;
    }
    let (long, deep) = (LONG * s, DEEP * s);
    if m.air {
        if m.hop.phase != Phase::Air {
            // Off: a hop, a leap, or the ground's gone from under it.
            m.hop.to(Phase::Air, m.bob);
            for i in 0..2 {
                m.hop.feet[i] = into(m, m.feet[i].pos);
            }
        }
        m.hop.t += dt;
        m.hop.v = -m.vy;
        let t = m.hop.t;
        m.bob = lerp(m.hop.from, long, smooth(t / 0.3));
        // How long till it's down, and so how far through it is.
        let fall = (m.y - ter.height(m.x, m.z)).max(0.);
        let left = (m.vy + (m.vy * m.vy + 36. * fall).max(0.).sqrt()) / 18.;
        let u = clamp(t / (t + left).max(1e-3), 0., 1.);
        m.hop.u = u;
        let ahead = lead(m, 18. * left - m.vy);
        let tuck = smooth(u * 2.2) * smooth((1. - u) * 2.2) * TUCK * s;
        for i in 0..2 {
            let was = out(m, m.hop.feet[i]);
            let to = rest_foot(ter, m, i, ahead);
            let k = smooth(u);
            let (x, z) = (lerp(was.x, to.x, k), lerp(was.z, to.z, k));
            // Hung under it, then down to where the ground is there.
            let hung = lerp(was.y, m.y, smooth(u * 3.)) + tuck;
            let y = lerp(hung, to.y, smooth((u - 0.7) / 0.3));
            let f = &mut m.feet[i];
            f.pos = v3(x, y.max(ter.height(x, z)), z);
            f.lifted = true;
            f.yaw += wrap(m.yaw - f.yaw) * (dt * 10.).min(1.);
        }
        m.was_air = false;
        return Did::Hopped;
    }
    let bob = m.bob;
    match m.hop.phase {
        Phase::Walk => {
            if !wants(m) {
                return Did::Walked;
            }
            m.hop.to(Phase::Crouch, bob);
            m.hop.deep = deep;
        }
        Phase::Air => {
            // Down: its feet where they were going, its hull still falling.
            let v = (m.hop.v + climb(ter, m)).max(3.);
            let ahead = lead(m, v);
            for i in 0..2 {
                let pos = rest_foot(ter, m, i, ahead);
                m.feet[i] = Foot {
                    pos,
                    from: pos,
                    lifted: false,
                    yaw: m.feet[i].yaw,
                };
            }
            m.hop.to(Phase::Down, bob);
            (m.hop.v, m.hop.u) = (v, 0.);
            m.hop.deep = deep * clamp(v / HOP_V, 0.6, 1.6);
            m.hop.t = m.hop.past - dt;
        }
        _ => {}
    }
    m.hop.t += dt;
    let t = m.hop.t;
    match m.hop.phase {
        Phase::Walk | Phase::Air => {}
        Phase::Crouch => {
            let k = smooth(t / CROUCH);
            m.bob = lerp(m.hop.from, -m.hop.deep, k);
            // A foot that was up comes down first.
            for f in m.feet.iter_mut().take(2) {
                if f.lifted {
                    f.pos.y = lerp(f.pos.y, ter.height(f.pos.x, f.pos.z), k);
                    f.lifted = k < 1.;
                }
            }
            if t >= CROUCH {
                let bob = m.bob;
                m.hop.to(Phase::Up, bob);
            }
        }
        Phase::Down => {
            let far = m.hop.from + m.hop.deep;
            let whole = CURVE * far / m.hop.v;
            let x = (1. - t / whole).max(0.);
            m.bob = -m.hop.deep + far * x.powf(CURVE);
            if x <= 0. {
                let bob = m.bob;
                if wants(m) {
                    m.hop.to(Phase::Up, bob);
                } else {
                    // Soaked up: it walks on, standing up off its springs.
                    m.hop.to(Phase::Walk, bob);
                    m.hop.fresh = true;
                    m.cyc = 0.45;
                    m.last_yaw = m.yaw;
                }
            }
        }
        Phase::Up => {
            let far = long + m.hop.deep;
            let v = off_at(m);
            let whole = CURVE * far / v;
            m.bob = -m.hop.deep + far * (t / whole).min(1.).powf(CURVE);
            if t >= whole {
                // (what's left of the frame, it's already going up)
                m.y += v * (t - whole);
                (m.vy, m.air, m.air_t) = ((v + climb(ter, m)).max(3.), true, 0.);
                return Did::Sprang;
            }
        }
    }
    Did::Hopped
}
/// How fast the ground rises under it the way it's going (m/s).
fn climb(ter: &Terrain, m: &Mech) -> f32 {
    let (w, d) = (m.yaw + m.walk, m.speed * 0.2);
    let ahead = ter.height(m.x + w.sin() * d, m.z + w.cos() * d);
    clamp((ahead - ter.height(m.x, m.z)) / 0.2, -4., 4.)
}
/// How fast it springs off: less while it's still getting going.
fn off_at(m: &Mech) -> f32 {
    let k = (m.speed.abs() / m.max_speed.max(1.)).min(1.);
    HOP_V * lerp(SMALL, 1., k) * m.ch.scale.sqrt()
}
/// How far it means to stand up at the speed it's going.
fn tall(m: &Mech) -> f32 {
    let whole = m.hp[Sec::LL.i()] > 0. && m.hp[Sec::RL.i()] > 0.;
    if !m.alive || !whole || m.shutdown || m.jet.charge > 0. {
        return 0.;
    }
    let v = m.speed.abs();
    let fast = smooth((v - WALK_V) / (m.max_speed - WALK_V).max(1.));
    // (sideways its legs splay, so it keeps a little lower)
    let low = 1. - 0.2 * m.walk.sin().abs();
    lerp(TALL_WALK * smooth(v / WALK_V), TALL_HOP, fast) * low * m.ch.scale
}
/// Swung over to one side, and leaning that way.
fn swing(m: &mut Mech, to: f32, dt: f32) {
    let x = m.hop.over.step(dt, to);
    m.sway = SWAY * x;
    m.lean -= LEAN * x;
}
/// Walking (`gait.rs` has had its legs): stood up as far as it is, over the foot that's down.
pub fn stand(m: &mut Mech, dt: f32) {
    m.bob += m.hop.tall.x;
    if m.air || m.hop.phase != Phase::Walk {
        return;
    }
    let l = &m.geo.legs()[0];
    let since = m.cyc - l.ph - m.geo.swing;
    let k = smooth(m.speed.abs() / WALK_V) * m.hop.walk;
    m.bob -= VAULT * m.ch.scale * k * (TAU * 2. * since).cos();
    let over = (TAU * (since - (1. - m.geo.swing) * 0.5)).cos();
    swing(m, k * l.hx.signum() * over, dt);
}
/// Its legs for a frame, if it's hopping (or falling). If not, they're `gait.rs`'s.
pub fn step(g: &mut Game, id: MechId, dt: f32) -> bool {
    if !hops(&g.mechs[id]) {
        return false;
    }
    let Game { ter, mechs, .. } = g;
    let m = &mut mechs[id];
    // (its legs work about where it stands; how far up that is goes on after)
    let up = tall(m);
    m.bob -= m.hop.tall.x;
    m.hop.tall.step(dt, up);
    let did = legs(ter, m, dt);
    let walking = (m.hop.phase == Phase::Walk) as u8 as f32;
    m.hop.walk += (walking - m.hop.walk) * (9. * dt).min(1.);
    if did == Did::Walked {
        return false;
    }
    // Its nose: up as it goes, down as it comes.
    let (h, along) = (m.hop, m.walk.cos());
    let nose = match h.phase {
        Phase::Air => lerp(-0.26, 0.12, h.u),
        Phase::Up => lerp(0.14, -0.26, smooth(h.t * 3.)),
        _ => 0.13,
    } * along;
    m.torso_nod += (nose - m.torso_nod) * (11. * dt).min(1.);
    (m.sway, m.hip_yaw, m.surge) = (0., 0., 0.);
    (m.torso, m.torso_drop, m.p_vault, m.p_ahead) = (None, 0., None, 0.);
    (m.run_k, m.run_lean, m.lean) = (0., 0., 0.);
    m.last_yaw = m.yaw;
    m.bob += m.hop.tall.x;
    if did == Did::Sprang {
        m.hop.side = -m.hop.side;
    }
    let k = (m.speed.abs() / m.max_speed.max(1.)).min(1.);
    swing(m, k * m.hop.side, dt);
    if did == Did::Sprang {
        spring_off(g, id);
    }
    true
}
/// The springs letting go: felt, heard, and dirt from under both feet.
fn spring_off(g: &mut Game, id: MechId) {
    let m = &g.mechs[id];
    let k = m.vy / HOP_V;
    let (at, s, feet) = (m.pos(), m.ch.scale, [m.feet[0].pos, m.feet[1].pos]);
    let mine = id == g.player;
    feel(
        g,
        Feel::Spring,
        Some(id),
        k,
        0.,
        None,
        if mine { None } else { Some(at) },
    );
    g.sfx_by(id, Sfx::Spring(k), at);
    let col = dust_col(g, 0.8);
    for p in feet {
        for _ in 0..(3. * feel_row(Feel::Spring).dust) as usize {
            let r = &mut g.rng;
            let (p, v, life, size) = (
                p + v3(r.range(-0.8, 0.8), 0.2, r.range(-1.2, 1.2)) * s,
                v3(r.range(-2.5, 2.5), r.range(0.8, 2.5), r.range(-2.5, 2.5)),
                r.range(0.4, 0.8),
                r.range(0.5, 0.9) * s,
            );
            particle(g, p, v, life, size, col, PKind::Smoke, 0.);
        }
    }
}
/// Its hull walking (`gait.rs` has put its footfalls' dip in `bob`): slung on its springs, and
/// wound down on them, shivering, while JUMP is held.
pub fn slung(m: &mut Mech, time: f32, dt: f32, lame: f32) {
    let s = m.ch.scale;
    let h = m.hull.get_or_insert_with(|| Spring::new(90., 0.5));
    h.tune(90., 0.5);
    if std::mem::take(&mut m.hop.fresh) {
        (h.x, h.v) = (m.hop.from - m.bob, 0.);
    }
    h.step(dt, 0.);
    let c = m.jet.charge;
    let shiver = (time * 95.).sin() * SHIVER * c;
    m.bob = (m.bob + h.x + (shiver - WOUND * smooth(c)) * s).min(lame);
    (m.torso, m.torso_drop, m.p_vault, m.p_ahead) = (None, 0., None, 0.);
    m.torso_nod -= m.torso_nod * (8. * dt).min(1.);
}
/// How long its shin is with its ankle `reach` m from its hip: a sleeve on a rod, that gives as the
/// leg folds right up, so its knee stays over it and isn't shoved out sideways.
pub fn shin(geo: &Geo, reach: f32) -> f32 {
    const OPEN: f32 = 0.5;
    let folded = geo.l1 * geo.l1 + reach * reach + 2. * geo.l1 * reach * OPEN;
    geo.l2.min(folded.sqrt())
}
/// How far a foot of its is tipped (rad, toes down positive): flat on the ground it's on, toes last
/// off it and first down.
pub fn foot_tip(ter: &Terrain, m: &Mech, i: usize) -> f32 {
    let f = &m.feet[i];
    let (sn, c) = f.yaw.sin_cos();
    let h = |d: f32| ter.height(f.pos.x + sn * d, f.pos.z + c * d);
    let lie = -((h(1.4) - h(-0.6)) / 2.).atan();
    if m.hop.phase != Phase::Air {
        return if f.lifted { 0. } else { lie };
    }
    let u = m.hop.u;
    let swing = if u < 0.35 {
        lerp(0.5, 0.75, u / 0.35)
    } else if u < 0.8 {
        lerp(0.75, -0.35, smooth((u - 0.35) / 0.45))
    } else {
        lerp(-0.35, 0., (u - 0.8) / 0.2)
    };
    swing * smooth(u * 8.) + lie * (1. - smooth(u * 6.)).max(smooth((u - 0.7) / 0.3))
}
