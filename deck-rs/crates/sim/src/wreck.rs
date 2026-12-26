//! Homes breaking, a storey at a time (docs/specs/17-breaking-buildings.md, part 1). The owner,
//! 2026-12-09: "1 yes 2 storey ... 4 no" (crushed, by the storey, nothing tips over), and "if they
//! are carefully moving it should step around, but move too fast and it crushes".
//!
//! - **Careful** (slower than `CAREFUL` of its walking top speed): a demigod breaks nothing. Its
//!   body is eased round a home as round a soft wall, and its feet land clear of the pads
//!   (`pads`, used by the gait). Where homes stand closer than it fits, it comes to a stop.
//! - **Fast**: its body pushes through the storeys it meets, each taking a blow by its mass and
//!   speed (`WADE`); a storey that gives way costs it a hitch in its stride (`HITCH`).
//! - **From the air**: a demigod coming down onto a home flattens it whole (`crumple`).
//! - A storey that gives way with storeys over it drops them onto what's left (a pancake); the top
//!   one falls off round the home. Each leaves rubble (`RUBBLE`), lying where it falls.
//! - The sprawl's shacks break the same way, as one-storey homes with less in them.
//!
//! The digger, curled up and fast, does as a demigod wading does, as hard as a dash (`ball`).
//!
//! The temple and the wall are solid to a demigod (`city::solid`): only weapons hurt them
//! (`bite.rs`), and they fall here (`temple_down`, `break_wall`).
use crate::data::*;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::game::*;
use crate::homes::{self, circle_box};
use crate::math::*;
use crate::print::{Kind, HOME_W, PAD_W, STOREY_HP};

/// How long a storey burns once a plate is knocked out of it (s). A starting value.
pub const BURN: f32 = 25.;
/// Past this far from the eye, a burning home sends nothing up: too far to see.
pub const SMOKE_FAR: f32 = 240.;

/// Under this share of its walking top speed a demigod is careful: it steps round homes.
pub const CAREFUL: f32 = 0.5;
/// A storey's blow from a body wading through it: this much a second for each tonne and m/s.
/// A light demigod walking breaks a storey in a step or two. Balance-relevant: a starting value.
pub const WADE: f32 = 0.3;
/// The digger's weight as a ball, for its blows. A starting value.
pub const BALL_TONS: f32 = 45.;
/// A storey broken wading costs the demigod this share of its speed, for this long.
pub const HITCH: f32 = 1. / 3.;
pub const HITCH_T: f32 = 0.25;
/// How quickly a careful body is eased out of a home (a share a second).
pub const SOFT: f32 = 10.;
/// Feet land this far clear of a pad's edge.
pub const FOOT_CLEAR: f32 = 0.5;
/// Pieces of rubble a storey leaves, and a shack; a shack's hit points; the most rubble lying at
/// once (the oldest goes).
pub const RUBBLE: usize = 4;
pub const SHACK_RUBBLE: usize = 2;
pub const SHACK_HP: f32 = STOREY_HP / 2.;
pub const RUBBLE_MAX: usize = 800;
/// Falling faster than this (m/s) onto a home flattens it.
pub const CRUMPLE_VY: f32 = 3.;
/// A shack's body, and its second storey, high.
pub const SHACK_H: f32 = 3.;
pub const SHACK_UP_H: f32 = 2.6;

/// A piece of rubble: where it is and how it's moving (until it lands), which way it's turned,
/// how big, and whose it was (the home's seed and the storey's number, for its colours; a
/// shack's seed and `SHACK`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rubble {
    pub pos: V3,
    pub v: V3,
    pub yaw: f32,
    pub tilt: f32,
    pub size: f32,
    pub seed: u32,
    pub id: u8,
    pub rest: bool,
    /// What it's worth in the furnace (`haul.rs`).
    pub metal: f32,
}
/// The storey number rubble from a shack carries, and a piece cut off a fallen demigod (its seed
/// is its side).
pub const SHACK: u8 = 255;
pub const PART: u8 = 254;
/// What a piece of rubble is worth (docs/specs/13-furnace-and-surgeon.md), a shack's, and a plate
/// shot off a home.
pub const RUBBLE_METAL: f32 = 2.;
pub const SHACK_METAL: f32 = 1.;
pub const PLATE_METAL: f32 = 0.5;

/// A pad a careful foot keeps off: its middle, which way it's turned, and half its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub pos: V3,
    pub yaw: f32,
    pub hw: f32,
    pub hd: f32,
}

/// The seed of building `b` in city `c` (its looks, its storeys' sizes).
pub fn seed(g: &Game, c: usize, b: usize) -> u32 {
    let bd = &g.cities[c].buildings[b];
    homes::home_seed(c, bd.ring, bd.gap, bd.slot)
}
/// Storey `k` (from the ground) of home `b` in city `c`: its box, and its middle in the world.
pub fn storey_at(g: &Game, c: usize, b: usize, k: usize) -> (homes::Storey, V3) {
    let bd = &g.cities[c].buildings[b];
    let s = homes::storey(seed(g, c, b), bd.floors[k].id as usize, k);
    (s, homes::world(bd, v3(s.dx, s.y0 + s.h / 2., 0.)))
}
/// How near the eye something at `at` is, 1 on top of it to 0 this far off.
pub fn near(g: &Game, at: V3, far: f32) -> f32 {
    1. - ((at - g.eye).len() / far).min(1.)
}

/// Storey `k` of home `b` in city `c` takes `dmg` from `from` (or from nowhere in particular), on
/// the plates facing it (`bite::plates`). Whether it gave way.
pub fn hurt(g: &mut Game, c: usize, b: usize, k: usize, dmg: f32, from: Option<V3>) -> bool {
    if k >= g.cities[c].buildings[b].floors.len() {
        return false;
    }
    let (s, _) = storey_at(g, c, b, k);
    let bd = &g.cities[c].buildings[b];
    let p = from.map_or(0, |f| {
        let l = homes::local(bd, f);
        homes::panel_at(&s, v3(l.x, 0., l.z))
    });
    crate::bite::plates(g, c, b, k, p, dmg, from)
}
/// Storey `k` of home `b` in city `c` gives way: rubble where it stood, and the storeys over it
/// drop onto what's left (a pancake), or, the top one, its rubble falls round the home (away from
/// `from`, if given).
pub fn give_way(g: &mut Game, c: usize, b: usize, k: usize, from: Option<V3>) {
    let n = g.cities[c].buildings[b].standing();
    if k >= n {
        return;
    }
    let (s, mid) = storey_at(g, c, b, k);
    let (sd, id) = (seed(g, c, b), g.cities[c].buildings[b].floors[k].id);
    let top = k + 1 == n;
    // Off the top it falls outward, away from the blow; under others it's squeezed out.
    let away = from.map(|f| {
        let d = v3(mid.x - f.x, 0., mid.z - f.z);
        d * (1. / d.len().max(1e-3))
    });
    let fling = if top { 4. } else { 6. };
    rubble(g, mid, v3(s.w, s.h, s.d), RUBBLE, sd, id, away, fling);
    let now = g.time;
    let bd = &mut g.cities[c].buildings[b];
    bd.floors.remove(k);
    bd.storeys -= 1;
    (bd.lost, bd.lost_at) = (bd.lost + 1, now);
    bd.printed = if (k as f32) < bd.printed.floor() {
        bd.printed - 1.
    } else {
        k as f32
    }
    .max(0.);
    if !top {
        bd.drop_t = 0.;
        bd.dropped = 1.;
    }
    let (pos, above) = (bd.pos, (n - k - 1) as f32);
    // The thunk scales with what falls.
    let k_feel = (0.5 + 0.25 * above).min(1.5) * near(g, mid, 120.);
    feel(g, Feel::StoreyDown, None, k_feel, 0., None, Some(mid));
    g.sfx(Sfx::Crunch((0.5 + 0.2 * above).min(1.)), Some(mid));
    puff(g, pos, mid.y - pos.y, s.w.max(s.d), 6 + 2 * above as usize);
    crate::crowd::caught(g, c, pos);
}
/// Home `b` in city `c` flattened whole (a foot from the air): every storey to rubble in a pile
/// on its pad, and a ring of dust.
pub fn crumple(g: &mut Game, c: usize, b: usize) {
    let n = g.cities[c].buildings[b].standing();
    if n == 0 || !g.cities[c].buildings[b].kind.plated() {
        return;
    }
    let sd = seed(g, c, b);
    for k in 0..n {
        let (s, mid) = storey_at(g, c, b, k);
        let id = g.cities[c].buildings[b].floors[k].id;
        // Folded down onto the pad: each storey's rubble lower than it stood.
        let at = v3(mid.x, mid.y - s.y0 * 0.6, mid.z);
        rubble(g, at, v3(s.w, s.h, s.d), RUBBLE, sd, id, None, 3.);
    }
    let now = g.time;
    let bd = &mut g.cities[c].buildings[b];
    bd.floors.clear();
    (bd.storeys, bd.printed) = (0, 0.);
    (bd.lost, bd.lost_at) = (bd.lost + n as u8, now);
    let pos = bd.pos;
    for _ in 0..n {
        crate::crowd::caught(g, c, pos);
    }
    let k = (0.6 + 0.2 * n as f32).min(1.4) * near(g, pos, 140.);
    feel(g, Feel::Crumple, None, k, 0., None, Some(pos));
    g.sfx(Sfx::Crumple((0.5 + 0.2 * n as f32).min(1.)), Some(pos));
    puff(g, pos, 1., HOME_W * 1.3, 10 + 4 * n);
}
/// Shack `s` of city `c` broken: its rubble, and it's gone.
pub fn break_shack(g: &mut Game, c: usize, s: usize, from: Option<V3>) {
    let sh = g.cities[c].shacks.remove(s);
    let h = shack_h(&sh);
    let mid = sh.pos + v3(0., h / 2. - 0.5, 0.);
    let away = from.map(|f| {
        let d = v3(mid.x - f.x, 0., mid.z - f.z);
        d * (1. / d.len().max(1e-3))
    });
    rubble(
        g,
        mid,
        v3(sh.w, h, sh.d),
        SHACK_RUBBLE,
        sh.seed,
        SHACK,
        away,
        4.,
    );
    feel(
        g,
        Feel::StoreyDown,
        None,
        0.4 * near(g, mid, 90.),
        0.,
        None,
        Some(mid),
    );
    g.sfx(Sfx::Crunch(0.35), Some(mid));
    puff(g, sh.pos, h / 2., sh.w.max(sh.d), 5);
}
/// `n` pieces of rubble out of a box `size` round `mid`, flung out up to `fling` m/s (more
/// `away`, if given).
fn rubble(
    g: &mut Game,
    mid: V3,
    size: V3,
    n: usize,
    seed: u32,
    id: u8,
    away: Option<V3>,
    fling: f32,
) {
    for i in 0..n {
        let r = &mut g.rng;
        let a = (i as f32 + r.range(0., 0.8)) * TAU / n as f32;
        let out = v3(a.sin(), 0., a.cos());
        let pos = mid
            + v3(
                out.x * size.x * 0.3,
                r.range(-0.3, 0.3) * size.y,
                out.z * size.z * 0.3,
            );
        let mut v = out * r.range(0.5, 1.) * fling + v3(0., r.range(0.5, 2.5), 0.);
        if let Some(d) = away {
            v += d * fling;
        }
        let piece = Rubble {
            pos,
            v,
            yaw: r.range(0., TAU),
            tilt: r.range(-0.4, 0.4),
            size: r.range(0.9, 1.4) * (size.x * size.z).sqrt() * 0.3,
            seed,
            id,
            rest: false,
            metal: if id == SHACK {
                SHACK_METAL
            } else {
                RUBBLE_METAL
            },
        };
        drop_piece(g, piece);
    }
}
/// One more piece of rubble, the oldest gone if there are too many.
pub fn drop_piece(g: &mut Game, piece: Rubble) {
    if g.rubble.len() >= RUBBLE_MAX {
        g.rubble.remove(0);
    }
    g.rubble.push(piece);
}
/// How high a shack stands.
pub fn shack_h(sh: &crate::sprawl::Shack) -> f32 {
    SHACK_H + if sh.up { SHACK_UP_H } else { 0. }
}
/// Panel `n` of city `c`'s wall shot down: it falls in, away from `from`, and leaves a gap.
pub fn break_wall(g: &mut Game, c: usize, n: usize, from: V3) {
    g.cities[c].wall_hp[n] = 0.;
    let mid = g.cities[c].pos + crate::sprawl::panel_mid(n);
    let d = v3(mid.x - from.x, 0., mid.z - from.z);
    let away = Some(d * (1. / d.len().max(1e-3)));
    let (w, h) = (crate::sprawl::PANEL, crate::sprawl::WALL_H);
    rubble(
        g,
        mid,
        v3(w * 0.7, h, w * 0.7),
        RUBBLE,
        n as u32,
        SHACK,
        away,
        4.,
    );
    let k = 0.9 * near(g, mid, 120.);
    feel(g, Feel::StoreyDown, None, k, 0., None, Some(mid));
    g.sfx(Sfx::Crunch(0.8), Some(mid));
    puff(g, mid - v3(0., h / 2., 0.), h, w, 9);
}
/// City `c`'s temple, building `b`, falls: a great heap, its fires with it. What it was printing is
/// lost, and there's no more till a temple stands again (`print::place`, on its ruin).
pub fn temple_down(g: &mut Game, c: usize, b: usize, from: V3) {
    use crate::print::{TEMPLE_H, TEMPLE_R};
    let bd = &mut g.cities[c].buildings[b];
    bd.set_storeys(0);
    (bd.printed, bd.making) = (0., 0.);
    let (pos, sd) = (bd.pos, homes::home_seed(c, bd.ring, bd.gap, bd.slot));
    let d = v3(pos.x - from.x, 0., pos.z - from.z);
    let away = Some(d * (1. / d.len().max(1e-3)));
    for k in 0..5 {
        let mid = pos + v3(0., TEMPLE_H * (0.1 + 0.16 * k as f32), 0.);
        let w = TEMPLE_R * (1.6 - 0.2 * k as f32);
        rubble(g, mid, v3(w, 4., w), RUBBLE, sd, k, away, 7.);
    }
    for (x, y, z) in [(0., 6., -8.), (6., 4., 6.), (-7., 9., 2.)] {
        crate::effects::explode(g, pos + v3(x, y, z), true);
    }
    let k = near(g, pos, 260.);
    feel(g, Feel::TempleDown, None, k, 0., None, Some(pos));
    g.sfx(Sfx::Crumple(1.), Some(pos));
    puff(g, pos, 6., TEMPLE_R * 2., 26);
    if g.cities[c].team == g.p().team {
        g.say(crate::data::names::TEMPLE_DOWN, true, 0.);
    }
}
/// Dust out of every side of what came down, `w` across, `y` up from `pos`.
fn puff(g: &mut Game, pos: V3, y: f32, w: f32, n: usize) {
    if (pos - g.eye).len() > 260. {
        return;
    }
    let col = dust_col(g, 0.85);
    for i in 0..n {
        let r = &mut g.rng;
        let a = (i as f32 + r.range(0., 1.)) * TAU / n as f32;
        let out = v3(a.sin(), 0., a.cos());
        let (p, v, life, size) = (
            pos + out * (w * 0.5) + v3(0., y.max(0.4) * r.range(0.3, 1.), 0.),
            out * r.range(2., 5.) + v3(0., r.range(0.3, 1.5), 0.),
            r.range(0.9, 1.6),
            r.range(1.2, 2.2),
        );
        particle(g, p, v, life, size, col, PKind::Smoke, 0.);
    }
}

/// Rubble falling: it drops and tumbles until it lands, then lies.
pub fn step(g: &mut Game, dt: f32) {
    let Game { rubble, ter, .. } = g;
    for p in rubble.iter_mut().filter(|p| !p.rest) {
        p.v.y -= 18. * dt;
        p.pos += p.v * dt;
        p.yaw += p.v.x.abs().max(p.v.z.abs()) * 0.2 * dt;
        let floor = ter.height(p.pos.x, p.pos.z) + p.size * 0.3;
        if p.pos.y <= floor {
            p.pos.y = floor;
            p.v.y = -p.v.y * 0.25;
            p.v.x *= 0.5;
            p.v.z *= 0.5;
            if p.v.y < 1. {
                p.rest = true;
            }
        }
    }
}

/// Whether a demigod is careful now: moving slower than `CAREFUL` of its walking top speed, and
/// not dashing.
pub fn careful_at(m: &Mech, v: f32) -> bool {
    m.dash.is_none() && v <= CAREFUL * m.max_speed + 1e-3
}

/// Demigod `id`'s body among the homes and shacks, after it moved from (`x0`, `z0`) this frame:
/// careful, it's eased out of them; fast, it wades through, breaking storeys, each costing a
/// hitch.
pub fn bodies(g: &mut Game, id: MechId, x0: f32, z0: f32, dt: f32) {
    let m = &g.mechs[id];
    if !m.alive || dt <= 0. {
        return;
    }
    // Coming down onto a roof is `from_air`'s.
    let falling = m.air && m.vy < -CRUMPLE_VY;
    let p = m.pos();
    let v = hypot2(m.x - x0, m.z - z0) / dt;
    let careful = careful_at(m, v);
    let (r, foot, top, tons) = (m.radius(), m.y, m.top(), m.ch.tons);
    let blow = WADE * tons * v * dt * if m.dash.is_some() { 2. } else { 1. };
    g.mechs[id].careful = careful;
    let mut broke = 0;
    for c in 0..g.cities.len() {
        let o = g.cities[c].pos;
        let reach = g.cities[c].edge();
        if hypot2(p.x - o.x, p.z - o.z) > reach + r {
            continue;
        }
        for b in 0..g.cities[c].buildings.len() {
            let bd = &g.cities[c].buildings[b];
            if !bd.kind.plated() || bd.standing() == 0 {
                continue;
            }
            // Over its roof, or coming down onto it, it's not in the way.
            if foot > bd.pos.y + bd.height() || falling {
                continue;
            }
            let hw = HOME_W / 2.;
            let Some((depth, out)) = circle_box(p, r, bd.pos, bd.yaw, hw, hw * 0.9) else {
                continue;
            };
            if careful {
                ease(g, id, depth, out, dt);
                continue;
            }
            // Through it: every storey the body reaches, from the top down.
            for k in (0..g.cities[c].buildings[b].standing()).rev() {
                let (s, _) = storey_at(g, c, b, k);
                let y = g.cities[c].buildings[b].pos.y;
                if y + s.y0 + s.h < foot || y + s.y0 > top {
                    continue;
                }
                if hurt(g, c, b, k, blow, Some(p)) {
                    broke += 1;
                    crate::mood::wrecked(g, c, id);
                }
            }
        }
        let mut s = 0;
        while s < g.cities[c].shacks.len() {
            let sh = g.cities[c].shacks[s];
            let roof = sh.pos.y + shack_h(&sh);
            if (sh.pos.x - p.x).abs() > r + 4.
                || (sh.pos.z - p.z).abs() > r + 4.
                || foot > roof
                || falling
            {
                s += 1;
                continue;
            }
            let Some((depth, out)) = circle_box(p, r, sh.pos, sh.yaw, sh.w / 2., sh.d / 2.) else {
                s += 1;
                continue;
            };
            if careful {
                ease(g, id, depth, out, dt);
                s += 1;
                continue;
            }
            let sh = &mut g.cities[c].shacks[s];
            sh.hp -= blow;
            if sh.hp <= 0. {
                break_shack(g, c, s, Some(p));
                broke += 1;
            } else {
                s += 1;
            }
        }
    }
    if broke > 0 {
        let m = &mut g.mechs[id];
        m.hitch = HITCH_T;
        m.speed *= 1. - HITCH;
        let (at, k) = (m.pos(), (0.5 + 0.25 * broke as f32).min(1.));
        let at = if id == g.player { None } else { Some(at) };
        feel(g, Feel::Wade, Some(id), k, 0., None, at);
    }
}
/// The digger among the homes and shacks (docs/specs/19-ore-and-the-third-body.md): curled and
/// fast it goes through, each storey it meets taking a blow as from a dash; slower, or standing,
/// they stop it, and it slides round. Whether it broke one.
pub fn ball(g: &mut Game, d: &mut crate::digger::Digger, dt: f32) -> bool {
    use crate::digger::ROLL_R as R;
    let v = d.vel.len();
    let fast = d.ball && v > crate::crowd::SQUISH_SPEED;
    let blow = WADE * BALL_TONS * v * dt * 2.;
    let mut broke = false;
    // Out of a wall, and what was going into it is lost.
    let stop = |d: &mut crate::digger::Digger, depth: f32, out: V3| {
        d.pos += out * depth;
        d.vel += out * (-d.vel.dot(out)).max(0.);
    };
    for c in 0..g.cities.len() {
        let o = g.cities[c].pos;
        if hypot2(d.pos.x - o.x, d.pos.z - o.z) > crate::sprawl::SPRAWL_MAX + 10. {
            continue;
        }
        let (lo, hi) = (d.pos.y - R, d.pos.y + R);
        for b in 0..g.cities[c].buildings.len() {
            let bd = &g.cities[c].buildings[b];
            if !bd.kind.plated() || hi < bd.pos.y + 0.5 || lo > bd.pos.y + bd.height() {
                continue;
            }
            let (y, n, hw) = (bd.pos.y, bd.standing(), HOME_W / 2.);
            let Some((depth, out)) = circle_box(d.pos, R, bd.pos, bd.yaw, hw, hw * 0.9) else {
                continue;
            };
            if n == 0 {
                continue;
            }
            if !fast {
                stop(d, depth, out);
                continue;
            }
            for k in (0..n).rev() {
                let (s, _) = storey_at(g, c, b, k);
                let met = y + s.y0 + s.h > lo && y + s.y0 < hi;
                if met && hurt(g, c, b, k, blow, Some(d.pos)) {
                    broke = true;
                    crate::mood::wrecked(g, c, g.player);
                }
            }
        }
        let mut s = 0;
        while s < g.cities[c].shacks.len() {
            let sh = g.cities[c].shacks[s];
            let roof = sh.pos.y + shack_h(&sh);
            let near = (sh.pos.x - d.pos.x).abs() < R + 4. && (sh.pos.z - d.pos.z).abs() < R + 4.;
            let hit = (near && lo < roof && hi > sh.pos.y + 0.5)
                .then(|| circle_box(d.pos, R, sh.pos, sh.yaw, sh.w / 2., sh.d / 2.))
                .flatten();
            if let Some((depth, out)) = hit {
                if fast {
                    let sh = &mut g.cities[c].shacks[s];
                    sh.hp -= blow;
                    if sh.hp <= 0. {
                        break_shack(g, c, s, Some(d.pos));
                        broke = true;
                        continue;
                    }
                } else {
                    stop(d, depth, out);
                }
            }
            s += 1;
        }
    }
    if broke {
        d.vel = d.vel * (1. - HITCH);
        d.w = d.w * (1. - HITCH);
        d.squash.kick(5.);
    }
    broke
}
/// A careful body eased `depth` out of something, `out`: a share of the way a frame, as against
/// a soft wall, and what it was walking into it turned along it, so it slides round.
fn ease(g: &mut Game, id: MechId, depth: f32, out: V3, dt: f32) {
    let m = &mut g.mechs[id];
    let k = depth * (SOFT * dt).min(1.);
    m.x += out.x * k;
    m.z += out.z * k;
    let w = m.yaw + m.walk;
    let (wx, wz) = (w.sin() * sign(m.speed), w.cos() * sign(m.speed));
    let into = -(wx * out.x + wz * out.z);
    if into <= 0. {
        return;
    }
    // Along the side it's facing most (head on, the right).
    let along = if wx * out.z - wz * out.x >= 0. {
        v3(out.z, 0., -out.x)
    } else {
        v3(-out.z, 0., out.x)
    };
    let slide = into * m.speed.abs() * dt;
    m.x += along.x * slide;
    m.z += along.z * slide;
}

/// Demigod `id` coming down from the air onto a home flattens it whole, and onto a shack breaks
/// it.
pub fn from_air(g: &mut Game, id: MechId) {
    let m = &g.mechs[id];
    if !m.alive || !m.air || m.vy > -CRUMPLE_VY {
        return;
    }
    let (p, r) = (m.pos(), m.radius() * 0.8);
    for c in 0..g.cities.len() {
        for b in 0..g.cities[c].buildings.len() {
            let bd = &g.cities[c].buildings[b];
            if !bd.kind.plated() || bd.standing() == 0 {
                continue;
            }
            let roof = bd.pos.y + bd.height() + 0.5;
            if p.y > roof || p.y < bd.pos.y - 1. {
                continue;
            }
            let hw = HOME_W / 2.;
            let n = bd.standing();
            if circle_box(p, r, bd.pos, bd.yaw, hw, hw * 0.9).is_some() {
                crumple(g, c, b);
                for _ in 0..n {
                    crate::mood::wrecked(g, c, id);
                }
            }
        }
        let mut s = 0;
        while s < g.cities[c].shacks.len() {
            let sh = g.cities[c].shacks[s];
            let roof = sh.pos.y + shack_h(&sh);
            let near = (sh.pos.x - p.x).abs() < r + 4. && (sh.pos.z - p.z).abs() < r + 4.;
            if near
                && p.y <= roof
                && circle_box(p, r, sh.pos, sh.yaw, sh.w / 2., sh.d / 2.).is_some()
            {
                break_shack(g, c, s, None);
            } else {
                s += 1;
            }
        }
    }
}

/// The nearest spot to `p` where a body `r` across stands clear of every home: where to put a
/// demigod down in a city.
pub fn clear_spot(g: &Game, mut p: V3, r: f32) -> V3 {
    let hw = HOME_W / 2.;
    for _ in 0..4 {
        for city in &g.cities {
            for bd in city
                .buildings
                .iter()
                .filter(|b| b.kind.plated() && b.storeys > 0)
            {
                if let Some((depth, out)) = circle_box(p, r, bd.pos, bd.yaw, hw, hw * 0.9) {
                    p += out * (depth + 0.1);
                }
            }
        }
    }
    p
}
/// The pads and shacks near `p` (within `r`) that a careful foot keeps off.
pub fn pads(g: &Game, p: V3, r: f32) -> Vec<Pad> {
    let mut out = vec![];
    for city in &g.cities {
        if hypot2(p.x - city.pos.x, p.z - city.pos.z) > crate::sprawl::SPRAWL_MAX + 10. + r {
            continue;
        }
        for bd in &city.buildings {
            if !bd.kind.plated() || bd.standing() == 0 {
                continue;
            }
            if hypot2(bd.pos.x - p.x, bd.pos.z - p.z) < r + PAD_W {
                out.push(Pad {
                    pos: bd.pos,
                    yaw: bd.yaw,
                    hw: PAD_W / 2.,
                    hd: PAD_W / 2.,
                });
            }
        }
        // Robots carrying a part (`works.rs`), where they'll be as the foot comes down.
        for h in city.works.iter().flat_map(|w| &w.hauls).filter(|h| h.up) {
            let at = h.at + v3(h.yaw.sin(), 0., h.yaw.cos()) * 1.5;
            if hypot2(at.x - p.x, at.z - p.z) < r + 6. {
                out.push(Pad {
                    pos: at,
                    yaw: h.yaw,
                    hw: 2.,
                    hd: 3.5,
                });
            }
        }
        for sh in &city.shacks {
            if hypot2(sh.pos.x - p.x, sh.pos.z - p.z) < r + 6. {
                out.push(Pad {
                    pos: sh.pos,
                    yaw: sh.yaw,
                    hw: sh.w / 2.,
                    hd: sh.d / 2.,
                });
            }
        }
    }
    out
}
/// A foot's spot moved clear of every pad in `pads` (to the nearest edge, and `FOOT_CLEAR`
/// past it), if it was on one.
pub fn clear_of(pads: &[Pad], mut at: V3) -> V3 {
    for _ in 0..2 {
        let mut moved = false;
        for pd in pads {
            if let Some((depth, out)) = circle_box(at, FOOT_CLEAR, pd.pos, pd.yaw, pd.hw, pd.hd) {
                at.x += out.x * depth;
                at.z += out.z * depth;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    at
}

/// A flame or a puff of smoke to come: where, how it moves, its life, size, colour and kind.
type Puff = (V3, V3, f32, f32, [f32; 3], PKind);
/// The temple shows how it's hurt: smoke from its gate and its sanctum's front under two thirds,
/// thicker under a third, with fire.
fn temple_smoke(bd: &crate::print::Building, frame: u32, dt: f32, out: &mut Vec<Puff>) {
    let Some(left) = bd.floors.first().map(|f| f.hp / crate::print::TEMPLE_HP) else {
        return;
    };
    if left > 0.66 || bd.printed < 1. {
        return;
    }
    let bad = left < 0.33;
    for (i, l) in [
        v3(-11., 8., 14.2),
        v3(11., 11., 14.2),
        v3(-7., 7., -2.8),
        v3(6., 12., -4.6),
    ]
    .into_iter()
    .enumerate()
    {
        let mut d = homes::Dice::new(frame ^ 0x7E3, 40 + i as u32);
        if !bad && i % 2 == 1 {
            continue;
        }
        let at = homes::world(bd, l);
        let n = homes::world_dir(bd, v3(0., 0., 1.));
        if d.chance(if bad { 9. } else { 3. } * dt) {
            let v = n * d.range(0.5, 2.) + v3(0., d.range(3., 5.), 0.);
            let (life, size) = (d.range(3.5, 5.), d.range(0.8, 1.4));
            out.push((at, v, life, size, [0.12, 0.1, 0.1], PKind::Smoke));
        }
        if bad && d.chance(24. * dt) {
            let v = n * d.range(1., 2.5) + v3(0., d.range(1.5, 4.), 0.);
            let (life, size) = (d.range(0.5, 0.9), d.range(1., 1.8));
            let at = at + v3(d.range(-1., 1.), d.range(-1., 1.), d.range(-1., 1.));
            out.push((
                at,
                v,
                life,
                size,
                [1., d.range(0.4, 0.85), 0.1],
                PKind::Flame,
            ));
        }
    }
}
/// Fire and smoke out of the holes (docs/specs/17-breaking-buildings.md, "Plate and frame"). A
/// storey that's burning (`print::Floor::burn`) puts flames out of the top of each hole, licking
/// up the wall over it, fire on the room's floor behind, and thick dark smoke pouring out and up;
/// once it's done burning it smoulders, a thin grey thread from each hole. Drawn from the home's
/// own dice, not the game's: what you see of it changes nothing.
pub fn smoulder(g: &mut Game, dt: f32) {
    let frame = (g.time * 60.).round() as u32;
    let eye = g.eye;
    let mut out: Vec<Puff> = Vec::new();
    for (ci, c) in g.cities.iter_mut().enumerate() {
        for (bi, bd) in c.buildings.iter_mut().enumerate() {
            if bd.kind == Kind::Temple && (bd.pos - eye).len() < SMOKE_FAR {
                temple_smoke(bd, frame, dt, &mut out);
            }
            if !bd.kind.plated() || bd.floors.iter().all(|f| f.holes == 0) {
                continue;
            }
            let near = (bd.pos - eye).len() < SMOKE_FAR;
            let seed = homes::home_seed(ci, bd.ring, bd.gap, bd.slot);
            let standing = bd.standing();
            for k in 0..standing {
                let f = bd.floors[k];
                bd.floors[k].burn = (f.burn - dt).max(0.);
                if f.holes == 0 || !near {
                    continue;
                }
                let s = homes::storey(seed, f.id as usize, k);
                let burning = f.burn > 0.;
                for p in (0..homes::PANELS).filter(|p| f.holes & (1 << p) != 0) {
                    let mut d =
                        homes::Dice::new(frame ^ seed, (bi as u32 * 31 + k as u32) * 16 + p as u32);
                    let (mid, n, pw) = homes::panel(&s, p);
                    let along = v3(n.z, 0., -n.x);
                    let top = s.y0 + s.h - 0.5;
                    let at = |x: f32, y: f32, inward: f32| {
                        homes::world(bd, v3(mid.x, y, mid.z) + along * x - n * inward)
                    };
                    let (wn, up) = (homes::world_dir(bd, n), v3(0., 1., 0.));
                    if burning {
                        // Flames out of the top of the hole, curling up the wall.
                        for _ in 0..2 {
                            if d.chance(14. * dt) {
                                let x = d.range(-0.4, 0.4) * pw;
                                let pp = at(x, top - d.range(0., 1.1), 0.2);
                                let v = wn * d.range(1., 2.5) + up * d.range(1.5, 3.);
                                let col = [1., d.range(0.4, 0.85), 0.1];
                                let (life, size) = (d.range(0.45, 0.9), d.range(0.8, 1.4));
                                out.push((pp, v, life, size, col, PKind::Flame));
                            }
                        }
                        // Fire on the room's floor, seen through the hole.
                        if d.chance(8. * dt) {
                            let pp = at(d.range(-0.4, 0.4) * pw, s.y0 + 0.6, d.range(0.6, 1.6));
                            let v = up * d.range(0.8, 1.6);
                            let col = [1., d.range(0.35, 0.6), 0.08];
                            let (life, size) = (d.range(0.4, 0.7), d.range(0.7, 1.2));
                            out.push((pp, v, life, size, col, PKind::Flame));
                        }
                    }
                    // Smoke pouring out of the top of the hole and up: thick and dark while it
                    // burns, a thin grey thread after.
                    let (rate, col, size, life) = if burning {
                        (4., [0.1, 0.09, 0.09], d.range(0.4, 0.7), d.range(3.5, 5.))
                    } else {
                        (1.2, [0.42, 0.4, 0.38], d.range(0.3, 0.5), d.range(1.8, 2.6))
                    };
                    if d.chance(rate * dt) {
                        let pp = at(d.range(-0.3, 0.3) * pw, top + 0.3, -0.4);
                        let v = wn * d.range(1., 2.) + up * d.range(3., 5.);
                        out.push((pp, v, life, size, col, PKind::Smoke));
                    }
                }
            }
        }
    }
    for (p, v, life, size, col, kind) in out {
        particle(g, p, v, life, size, col, kind, 0.);
    }
}
