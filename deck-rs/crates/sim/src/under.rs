//! The ground under a building (docs/specs/17-breaking-buildings.md, part 5): dug, blasted or
//! slid out from under it, it comes down. A home drops straight into the hole and what it falls
//! costs it storeys from the bottom; a temple cracks; a shack breaks. `dig.rs` says where the
//! ground moved (`Game::moved`); nothing else is looked at.
use crate::data::Feel;
use crate::feel::feel;
use crate::game::*;
use crate::homes;
use crate::math::*;
use crate::print::{Kind, HOME_W, TEMPLE_R};
use crate::wreck;

/// A place under a building has gone when the ground there is this far below its foot (m); with
/// more than half of them gone, it comes down.
pub const GONE: f32 = 1.;
/// It falls this fast (m/s/s): heavier than it should be, as the stacks do.
const FALL: f32 = 26.;
/// A home loses a storey for the first `CRACK` m it falls, and one more for each of these.
pub const CRACK: f32 = 1.5;
pub const PER_STOREY: f32 = 2.5;
/// What each metre costs a temple (of `print::TEMPLE_HP`). A starting value, as the rest are.
pub const TEMPLE_M: f32 = 40.;

/// Ground that moved this frame: where, how far across, and whether your digger did it.
#[derive(Clone, Copy, Debug)]
pub struct Moved {
    pub at: V3,
    pub r: f32,
    pub yours: bool,
}
/// A building coming down: how fast, from how high, and whether your digger did it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Falling {
    pub v: f32,
    pub from: f32,
    pub yours: bool,
}

/// How far the ground lies below a building's foot at nine places under it, the nearest first.
fn drops(g: &Game, pos: V3, yaw: f32, half: f32) -> [f32; 9] {
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    let mut d: [f32; 9] = std::array::from_fn(|k| {
        let (x, z) = ((k % 3) as f32 - 1., (k / 3) as f32 - 1.);
        let p = pos + l * (x * half) + f * (z * half);
        pos.y - g.ter.height(p.x, p.z)
    });
    d.sort_by(f32::total_cmp);
    d
}
/// How far it would fall: to where most of what's under it holds it, or nothing if it stands.
fn falls(g: &Game, pos: V3, yaw: f32, half: f32) -> Option<f32> {
    // (the middle one of nine: five of them are at least this far down)
    let d = drops(g, pos, yaw, half)[4];
    (d > GONE).then_some(d)
}
fn half_of(k: Kind) -> f32 {
    match k {
        Kind::Home => HOME_W * 0.38,
        Kind::Temple => TEMPLE_R * 0.6,
    }
}

pub fn step(g: &mut Game, dt: f32) {
    let moved = std::mem::take(&mut g.moved);
    for c in 0..g.cities.len() {
        for m in &moved {
            let o = g.cities[c].pos;
            if hypot2(m.at.x - o.x, m.at.z - o.z) < crate::sprawl::SPRAWL_MAX + 20. + m.r {
                loosened(g, c, m);
            }
        }
        for b in 0..g.cities[c].buildings.len() {
            if g.cities[c].buildings[b].falling.is_some() {
                fall(g, c, b, dt);
            }
        }
    }
}
/// Whatever of city `c` stood on ground `m`: what has nothing under it now starts to fall.
fn loosened(g: &mut Game, c: usize, m: &Moved) {
    let near = |p: V3, w: f32| hypot2(p.x - m.at.x, p.z - m.at.z) < m.r + w;
    for b in 0..g.cities[c].buildings.len() {
        let bd = &g.cities[c].buildings[b];
        let half = half_of(bd.kind);
        if !near(bd.pos, half * 1.5) || bd.falling.is_some() {
            continue;
        }
        let Some(d) = falls(g, bd.pos, bd.yaw, half) else {
            continue;
        };
        let (pos, up) = (bd.pos, bd.standing() > 0);
        let bd = &mut g.cities[c].buildings[b];
        if up {
            bd.falling = Some(Falling {
                v: 0.,
                from: pos.y,
                yours: m.yours,
            });
            g.sfx(Sfx::Collapse, Some(pos));
        } else {
            bd.pos.y -= d; // a ruin, or one not begun: its plot is down there now
        }
    }
    let mut s = 0;
    while s < g.cities[c].shacks.len() {
        let sh = &g.cities[c].shacks[s];
        let (pos, yaw, w) = (sh.pos, sh.yaw, sh.w.min(sh.d) * 0.4);
        if near(pos, w * 1.5) && falls(g, pos, yaw, w).is_some() {
            wreck::break_shack(g, c, s, None);
            if m.yours {
                crate::mood::wrecked(g, c, g.player);
            }
        } else {
            s += 1;
        }
    }
}
/// Building `b` falling for a frame; landed, what it costs.
fn fall(g: &mut Game, c: usize, b: usize, dt: f32) {
    let bd = &g.cities[c].buildings[b];
    let (kind, pos, yaw) = (bd.kind, bd.pos, bd.yaw);
    let mut f = bd.falling.unwrap();
    f.v += FALL * dt;
    let left = drops(g, pos, yaw, half_of(kind))[4].max(0.);
    let bd = &mut g.cities[c].buildings[b];
    if f.v * dt < left {
        bd.pos.y -= f.v * dt;
        bd.falling = Some(f);
        return;
    }
    bd.pos.y -= left;
    bd.falling = None;
    let (deep, at) = (f.from - bd.pos.y, bd.pos);
    // The stack squashes onto its foot and wobbles, as a pancake's does.
    (bd.drop_t, bd.dropped) = (0., (deep / 3.).clamp(0.5, 1.5));
    let k = clamp(1. - (at - crate::digger::here(g)).len() / 140., 0., 1.);
    let hard = (0.4 + deep * 0.12).min(1.4);
    feel(g, Feel::StoreyDown, None, hard * k, 0., None, Some(at));
    g.sfx(Sfx::Crunch(hard.min(1.)), Some(at));
    let lost = match kind {
        Kind::Temple => {
            let from = at + homes::world_dir(&g.cities[c].buildings[b], v3(0., 0., 1.)) * 20.;
            crate::bite::temple(g, c, b, deep * TEMPLE_M, from);
            1
        }
        Kind::Home => {
            let up = g.cities[c].buildings[b].standing();
            let n = if deep < CRACK {
                0
            } else {
                1 + ((deep - CRACK) / PER_STOREY) as usize
            };
            if n >= up && n > 0 {
                wreck::crumple(g, c, b);
            } else {
                for _ in 0..n {
                    wreck::give_way(g, c, b, 0, None);
                }
            }
            n.min(up)
        }
    };
    if f.yours {
        for _ in 0..lost {
            crate::mood::wrecked(g, c, g.player);
        }
    }
}
