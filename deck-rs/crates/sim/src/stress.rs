//! The stress test (docs/specs/04-big-battles.md, "The stress test"; the owner, 2026-12-10: "For
//! the worst case city test can you have a scenario with a full city on max fire with max number
//! of units fighting and cultists maxed as well, i want to always have a perf stress test
//! scenario"). The worst the game can show, kept that way for as long as it runs:
//!
//! - CITY TEST's city (`state::city_test`): walled, tall, its sprawl of shacks, every bed in it
//!   full of cultists;
//! - every storey of every home shot up and burning, for good;
//! - as many demigods as the game holds (`MAX_MECHS`), two armies meeting in the city: one comes
//!   in from your side, one from the far side;
//! - you watching (`state::spectate`), so the fight never ends for you.
//!
//! Each `TOP_UP` s it tops itself up: a demigod that has fallen and lies as a wreck comes back at
//! its side's edge, the furnace gets its metal back (so what's knocked down is printed again),
//! the robots are brought back to as many as it started with (every bed full: the shacks broken
//! in the fight don't come back, but their robots do), and a storey printed since is shot up and
//! set burning too.
use crate::data::*;
use crate::game::*;
use crate::homes::{self, Dice};
use crate::math::*;
use crate::print::Kind;
use crate::state::{city_test, new_mech, spectate, start_battle, FREE_POOL};

/// Allies and enemies: everyone the game holds, you among the allies.
pub const ALLIES: usize = MAX_MECHS / 2 - 1;
pub const ENEMIES: usize = MAX_MECHS / 2;
/// How often it tops itself up (s).
pub const TOP_UP: f32 = 1.;
/// The armies' blocks: this far out from the furnace their first rows stand, this many abreast,
/// this far apart.
pub const FRONT: f32 = 70.;
pub const ABREAST: usize = 16;
pub const GAP: f32 = 16.;

/// Starts the stress test.
pub fn start(g: &mut Game, biome: Biome, time: TimeOfDay, seed: u32, ch: Ch, diff: Diff) {
    start_battle(g, biome, time, ALLIES, ENEMIES, seed, ch, diff, false);
    city_test(g);
    // Your side comes from where you stand, theirs from the far side.
    let o = g.cities[0].pos;
    let p = g.p().pos();
    let toward = v3(p.x - o.x, 0., p.z - o.z).norm();
    g.stress_side = [toward, toward * -1.];
    for id in 0..g.mechs.len() {
        if id != g.player {
            let team = g.mechs[id].team;
            let k = g.mechs[..id]
                .iter()
                .enumerate()
                .filter(|(j, m)| *j != g.player && m.team == team)
                .count();
            let at = spot(g, team, k);
            place(g, id, at);
        }
    }
    // The shacks where a demigod stands are cleared, so nothing starts inside one.
    let feet: Vec<V3> = g.mechs.iter().map(|m| m.pos()).collect();
    g.cities[0].shacks.retain(|s| {
        feet.iter()
            .all(|f| hypot2(s.pos.x - f.x, s.pos.z - f.z) > 8.)
    });
    burn_all(g);
    spectate(g);
    g.stress = true;
    g.stress_bots = g.crowd.bots.len();
}

/// Where the `k`th of side `team` stands: in its block, the front row nearest the city, a little
/// off true.
fn spot(g: &mut Game, team: u8, k: usize) -> V3 {
    let out = g.stress_side[team.min(1) as usize];
    let across = v3(out.z, 0., -out.x);
    let (row, col) = (
        (k / ABREAST) as f32,
        (k % ABREAST) as f32 - (ABREAST as f32 - 1.) / 2.,
    );
    let o = g.cities[0].pos;
    let at = o
        + out * (FRONT + row * GAP + g.rng.range(-3., 3.))
        + across * (col * GAP + g.rng.range(-3., 3.));
    crate::wreck::clear_spot(g, at, 6.)
}

/// Demigod `id` stood at `at`, facing the city, aware of the fight.
fn place(g: &mut Game, id: MechId, at: V3) {
    let o = g.cities[0].pos;
    let y = g.ter.height(at.x, at.z);
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z) = (at.x, y, at.z);
    m.yaw = (o.x - at.x).atan2(o.z - at.z);
    m.ai.aware = true;
    crate::gait::init_feet(&g.ter, &mut g.mechs[id]);
}

/// Every standing storey of every home with no holes yet: shot up (two to four plates out, more
/// pushed in) and burning for good.
fn burn_all(g: &mut Game) {
    for (c, city) in g.cities.iter_mut().enumerate() {
        for bd in city.buildings.iter_mut().filter(|b| b.kind == Kind::Home) {
            let seed = homes::home_seed(c, bd.ring, bd.gap, bd.slot);
            for f in bd.floors.iter_mut().filter(|f| f.holes == 0) {
                let mut d = Dice::new(seed, 3000 + f.id as u32);
                for _ in 0..2 + d.pick(3) {
                    f.holes |= 1 << d.pick(homes::PANELS);
                }
                for _ in 0..3 {
                    f.dents |= 1 << d.pick(homes::PANELS);
                }
                f.dents &= !f.holes;
                f.burn = f32::INFINITY;
            }
        }
    }
}

/// The stress test kept at its worst (`TOP_UP`).
pub fn step(g: &mut Game, dt: f32) {
    if !g.stress {
        return;
    }
    g.stress_t -= dt;
    if g.stress_t > 0. {
        return;
    }
    g.stress_t = TOP_UP;
    // The fallen, back at their side's edge, fresh.
    let fallen: Vec<MechId> = (0..g.mechs.len())
        .filter(|&id| id != g.player && g.mechs[id].gone)
        .collect();
    for id in fallen {
        let team = g.mechs[id].team;
        let ch = FREE_POOL[g.rng.int(FREE_POOL.len())];
        let k = g.rng.int(ABREAST * 2);
        let at = spot(g, team, k);
        revive(g, id, ch, team, at);
    }
    // Metal in the furnace, so what's knocked down is printed again; as many robots as it
    // started with, however many beds are left.
    g.cities[0].furnace.metal = g.cities[0].furnace.metal.max(crate::state::TEST_METAL);
    let want = g.stress_bots;
    fill_robots(g, want);
    burn_all(g);
}

/// Demigod slot `id` (fallen) made a new demigod of `ch` for side `team`, at `at`: the same slot,
/// so every list of demigods stays as it was.
pub(crate) fn revive(g: &mut Game, id: MechId, ch: Ch, team: u8, at: V3) {
    let Some(last) = g.mechs.pop() else {
        return;
    };
    let n = g.mechs.len();
    if let Some(new) = new_mech(g, ch, team, at.x, at.z, 0.) {
        if id == n {
            // The fallen one was the last: the new one takes its place.
            debug_assert_eq!(new, n);
        } else {
            g.mechs.swap(id, new);
            g.mechs[new] = last;
        }
        place(g, id, at);
    } else {
        g.mechs.push(last);
    }
}

/// The city's robots back to `want`: a cultist born at a home for each one short.
pub fn fill_robots(g: &mut Game, want: usize) {
    let c = 0;
    let people = crate::factory::people(g, c);
    let camp = g.cities[c].camp;
    let homes: Vec<V3> = g.cities[c]
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Home)
        .map(|b| b.pos)
        .collect();
    if homes.is_empty() {
        return;
    }
    for k in 0..want.saturating_sub(people) {
        crate::crowd::born(g, camp, homes[k % homes.len()]);
    }
}
