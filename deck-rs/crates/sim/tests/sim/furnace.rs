//! The furnace: what the robots bring goes up its ramp and in, as metal
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use crate::cities::city_game;
use stompy_sim::city::{self, FURNACE_H};
use stompy_sim::crowd::{Job, Spot};

/// A face of ore by city `c`'s yard, `n` pieces.
pub(crate) fn ore_by_yard(g: &mut Game, c: usize, n: u32) -> usize {
    let yard = g.crowd.camps[g.cities[c].camp].pos;
    let at = yard + v3(-14., 0., -10.);
    g.crowd.spots.push(Spot {
        pos: v3(at.x, g.ter.height(at.x, at.z), at.z),
        left: n,
    });
    g.crowd.plan_t = 0.;
    g.crowd.spots.len() - 1
}

#[test]
fn ore_carried_home_goes_up_the_ramp_and_into_the_furnace() {
    let mut g = city_game(31);
    ore_by_yard(&mut g, 0, 40);
    let camp = g.cities[0].camp;
    let people = stompy_sim::factory::people(&g, 0);
    let top = g.cities[0].pos.y + FURNACE_H;
    let mut climbed = false;
    for _ in 0..60 * 90 {
        update(&mut g, &input(), DT);
        climbed |= g
            .crowd
            .bots
            .iter()
            .any(|b| b.camp == camp && b.job == Job::Tip && b.pos.y > top - 1.);
    }
    assert!(climbed, "they climb to the mouth");
    let f = &g.cities[0].furnace;
    assert!(f.fed >= 5., "ore went in, as metal: {}", f.fed);
    assert!(sfx_count(&g, "smelt") > 0);
    // In a city, ore doesn't grow the camp: the homes do (and they're full; fewer, if a
    // demigod wandering by stepped on some).
    assert_eq!(g.crowd.camps[camp].grown, 0);
    assert!(stompy_sim::factory::people(&g, 0) <= people);
}

#[test]
fn the_robots_walk_round_the_furnace() {
    let mut g = city_game(33);
    // Ore on the far side of the furnace from the yard.
    let o = g.cities[0].pos;
    let at = o - city::yard_dir() * 30.;
    g.crowd.spots.push(Spot {
        pos: v3(at.x, g.ter.height(at.x, at.z), at.z),
        left: 30,
    });
    g.crowd.plan_t = 0.;
    let camp = g.cities[0].camp;
    for _ in 0..60 * 40 {
        update(&mut g, &input(), DT);
        for b in g.crowd.bots.iter().filter(|b| b.camp == camp) {
            let on_ramp = b.job == Job::Tip || b.pos.y > o.y + 0.6;
            if on_ramp {
                continue;
            }
            let d = hypot2(b.pos.x - o.x, b.pos.z - o.z);
            assert!(d > city::FURNACE_R, "through the furnace: {d}");
        }
    }
}
