//! The ground under a building (docs/specs/17-breaking-buildings.md, part 5): dug away, a home
//! drops into the hole and loses storeys, and a shallow crater beside it does nothing.
use super::*;
use crate::third_body::dug_city;
use stompy_sim::dig;
use stompy_sim::print::{self, Kind, TEMPLE_HP};

/// Real ground, your first city built out, nothing built or mended since, and nobody about.
fn town(seed: u32) -> Game {
    let mut g = dug_city(seed);
    print::fill(&mut g, 0);
    g.build = print::Build::Place;
    g.raid_next = f32::INFINITY;
    for id in 0..g.mechs.len() {
        if id != g.player {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    for c in &mut g.cities {
        c.furnace.metal = 0.;
    }
    g.crowd.bots.clear();
    steps(&mut g, &input(), 30);
    g.events.clear();
    g
}
fn home(g: &Game, ring: usize) -> usize {
    let is = |b: &print::Building| b.kind == Kind::Home && b.ring == ring && b.gap == 1;
    g.cities[0].buildings.iter().position(is).unwrap()
}

#[test]
fn a_home_with_its_ground_gone_drops_into_the_hole_and_loses_storeys() {
    let mut g = town(1);
    let b = home(&g, 1);
    let (at, n) = {
        let bd = &g.cities[0].buildings[b];
        (bd.pos, bd.floors.len())
    };
    dig::crater(&mut g, at, 5.);
    assert_eq!(g.cities[0].buildings[b].floors.len(), n, "not yet");
    update(&mut g, &input(), DT);
    assert!(g.cities[0].buildings[b].falling.is_some(), "it's falling");
    steps(&mut g, &input(), 120);
    let bd = &g.cities[0].buildings[b];
    assert!(bd.falling.is_none() && bd.pos.y < at.y - 1.5, "in it");
    assert!(bd.floors.len() < n, "{} of {n}", bd.floors.len());
    assert!(bd.lost as usize == n - bd.floors.len());
    // It stands on the ground that's there.
    let h = g.ter.height(at.x, at.z);
    assert!((bd.pos.y - h).abs() < 3., "{} on {h}", bd.pos.y);
    assert!(sfx_count(&g, "crunch") >= 1);
    // The homes round it stand.
    let up = |b: &&print::Building| b.kind == Kind::Home && b.lost > 0;
    assert_eq!(g.cities[0].buildings.iter().filter(up).count(), 1);
}

#[test]
fn a_crater_beside_a_home_leaves_it_be() {
    let mut g = town(2);
    let b = home(&g, 2);
    let (at, yaw) = (g.cities[0].buildings[b].pos, g.cities[0].buildings[b].yaw);
    let out = v3(yaw.sin(), 0., yaw.cos());
    dig::crater(&mut g, at + out * 9., 4.);
    steps(&mut g, &input(), 60);
    let bd = &g.cities[0].buildings[b];
    assert_eq!((bd.pos.y, bd.lost), (at.y, 0));
}

#[test]
fn a_temple_cracks_as_it_drops() {
    let mut g = town(3);
    let b = print::temple(&g, 0).unwrap();
    let at = g.cities[0].buildings[b].pos;
    for (x, z) in [(0., 0.), (9., 0.), (-9., 0.), (0., 9.), (0., -9.)] {
        dig::crater(&mut g, at + v3(x, 0., z), 7.);
    }
    steps(&mut g, &input(), 120);
    let bd = &g.cities[0].buildings[b];
    assert!(bd.pos.y < at.y - 1.);
    assert!(bd.floors.is_empty() || bd.floors[0].hp < TEMPLE_HP);
}

#[test]
fn undermining_your_own_homes_with_the_digger_scares_your_city() {
    let mut g = town(4);
    g.seat = Seat::Digger;
    let camp = g.cities[0].camp;
    for gap in [0, 1, 2] {
        let is = |b: &print::Building| b.kind == Kind::Home && b.ring == 2 && b.gap == gap;
        let b = g.cities[0].buildings.iter().position(is).unwrap();
        let at = g.cities[0].buildings[b].pos;
        dig::crater_by(&mut g, at, 6., true);
        steps(&mut g, &input(), 90);
    }
    assert!(g.crowd.camps[camp].mood.afraid);
}
