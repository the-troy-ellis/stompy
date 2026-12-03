//! Placing buildings and printing them; homes making robots and the temple making demigods
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use crate::cities::{city_game, press, surgeon};
use stompy_sim::factory::{self, DEMIGODS};
use stompy_sim::print::{self, Kind, Plan, MOST, STOREY_METAL, STOREY_T};

/// City `c`'s temple at its cap, so it draws no metal (its demigods far off, standing).
fn cap_temple(g: &mut Game, c: usize) {
    let (kind, team, o) = (g.cities[c].kind, g.cities[c].team, g.cities[c].pos);
    for k in 0..DEMIGODS {
        let id = new_mech(g, kind, team, o.x + 400. + 40. * k as f32, o.z + 400., 0.).unwrap();
        g.mechs[id].ai.still = true;
        g.cities[c].made.push(id);
    }
}

/// BUILD on, the gaze at `at`, A pressed.
fn place_at(g: &mut Game, at: V3) {
    if !surgeon(g).build {
        update(g, &press(|i| i.build = true), DT);
    }
    let c = g.surgeon().unwrap();
    g.cities[c].surgeon.gaze = at;
    g.cities[c].surgeon.gv = V3::ZERO;
    update(g, &press(|i| i.place = true), DT);
}

#[test]
fn placing_snaps_to_the_nearest_free_plot_or_a_storey_on_a_home() {
    let mut g = city_game(41);
    let n = g.cities[0].buildings.len();
    let want = print::plot_pos(&g, 0, 1, 5);
    place_at(&mut g, want + v3(2., 0., -1.5));
    assert_eq!(g.cities[0].buildings.len(), n + 1);
    let b = g.cities[0].buildings.last().unwrap();
    assert_eq!((b.kind, b.ring, b.gap), (Kind::Home, 1, 5), "snapped");
    assert!(b.waiting() && b.printed == 0.);
    assert_eq!(sfx_count(&g, "place"), 1);
    // On a home with room: a storey on it, not a new one.
    let first = print::plot_pos(&g, 0, 0, 0);
    let home = g.cities[0]
        .buildings
        .iter()
        .position(|b| b.ring == 0 && b.gap == 0)
        .unwrap();
    place_at(&mut g, first);
    assert_eq!(g.cities[0].buildings.len(), n + 1);
    assert_eq!(g.cities[0].buildings[home].storeys, 2);
    // Full, the next press goes to the nearest plot that has room.
    place_at(&mut g, first);
    assert_eq!(g.cities[0].buildings[home].storeys, MOST[0]);
    let storeys = |g: &Game| {
        g.cities[0]
            .buildings
            .iter()
            .map(|b| b.storeys as usize)
            .sum::<usize>()
    };
    let before = storeys(&g);
    place_at(&mut g, first);
    assert_eq!(g.cities[0].buildings[home].storeys, MOST[0]);
    assert_eq!(storeys(&g), before + 1, "it went elsewhere");
    // B leaves BUILD rather than going to the next city.
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert_eq!((g.seat, surgeon(&g).build), (Seat::Surgeon(0), false));
}

#[test]
fn the_temple_is_offered_only_where_there_is_none() {
    let g = city_game(43);
    assert_eq!(print::offered(&g, 0), vec![Kind::Home]);
    assert!(print::plan(&g, 0, Kind::Temple, g.cities[0].pos).is_none());
}

#[test]
fn printing_takes_its_time_and_its_metal_and_waits_for_metal() {
    let mut g = city_game(45);
    cap_temple(&mut g, 0);
    g.cities[0].furnace.metal = 100.;
    let people = factory::people(&g, 0);
    let at = print::plot_pos(&g, 0, 2, 3);
    place_at(&mut g, at);
    let b = g.cities[0].buildings.len() - 1;
    // An arm swings out to it, then prints over STOREY_T.
    steps(&mut g, &input(), 60 * 3);
    let arm = g.cities[0].surgeon.arms.iter().find(|a| a.job == Some(b));
    let tip = arm.expect("an arm took it").tip;
    assert!(hypot2(tip.x - at.x, tip.z - at.z) < 8., "over the plot");
    steps(&mut g, &input(), (STOREY_T * 60.) as usize + 60 * 4);
    let bd = &g.cities[0].buildings[b];
    assert!(!bd.waiting(), "printed: {}", bd.printed);
    // A storey's metal, and the robots its new room let the homes make.
    let born = (factory::people(&g, 0) - people) as f32;
    let spent = 100. - g.cities[0].furnace.metal - born * factory::CULTIST_METAL;
    assert!(
        (spent - STOREY_METAL).abs() < 0.5,
        "it took a storey's metal: {spent}"
    );
    assert!(sfx_count(&g, "print") >= 4 && sfx_count(&g, "raise") >= 1);
    // With no metal, a storey more waits, half done, then goes on when there is some.
    g.cities[0].furnace.metal = 2.;
    print::place(&mut g, 0, Plan::Storey { b });
    steps(&mut g, &input(), 60 * 20);
    let bd = &g.cities[0].buildings[b];
    assert!(bd.waiting() && bd.printed > 1., "half done: {}", bd.printed);
    assert!(g.cities[0]
        .surgeon
        .arms
        .iter()
        .any(|a| a.job == Some(b) && a.dry));
    g.cities[0].furnace.metal = 50.;
    steps(&mut g, &input(), 60 * 10);
    assert!(!g.cities[0].buildings[b].waiting());
}

#[test]
fn a_home_makes_robots_only_with_room_and_metal() {
    let mut g = city_game(47);
    cap_temple(&mut g, 0);
    g.cities[0].furnace.metal = 0.;
    let at = print::plot_pos(&g, 0, 1, 1);
    let people = factory::people(&g, 0);
    print::place(
        &mut g,
        0,
        Plan::New {
            kind: Kind::Home,
            ring: 1,
            gap: 1,
            pos: at,
        },
    );
    let b = g.cities[0].buildings.len() - 1;
    g.cities[0].buildings[b].printed = 1.;
    // Room for four more, but no metal: none.
    steps(&mut g, &input(), 60 * 20);
    assert_eq!(factory::people(&g, 0), people);
    // Metal: four, and no more (no room).
    g.cities[0].furnace.metal = 100.;
    let fed = g.cities[0].furnace.fed;
    steps(&mut g, &input(), 60 * 60);
    assert_eq!(factory::people(&g, 0), people + factory::PER_STOREY);
    assert_eq!(factory::room(&g, 0), factory::people(&g, 0));
    // Each for its metal (less what the robots brought in meanwhile).
    let f = &g.cities[0].furnace;
    let spent = 100. + (f.fed - fed) - f.metal;
    assert!(
        (spent - 4. * factory::CULTIST_METAL).abs() < 0.01,
        "{spent}"
    );
}

#[test]
fn the_temple_makes_its_citys_kind_of_demigod_on_your_side_up_to_the_cap() {
    let mut g = city_game(49);
    let kind = g.cities[0].kind;
    let team = g.cities[0].team;
    let (cost, time) = factory::demigod_cost(kind);
    g.cities[0].furnace.metal = cost + 1.;
    let n = g.mechs.len();
    steps(&mut g, &input(), (time * 60.) as usize + 10);
    assert_eq!(g.mechs.len(), n + 1, "one walked out");
    let m = g.mechs.last().unwrap();
    assert_eq!((m.key(), m.team, m.alive), (kind, team, true));
    let t = print::temple(&g, 0).unwrap();
    let (door, _) = factory::door(&g, 0, t);
    assert!(hypot2(m.x - door.x, m.z - door.z) < 12., "out of its door");
    assert!(g.cities[0].furnace.metal < 1.5, "for its metal");
    assert_eq!(sfx_count(&g, "birth"), 1);
    // At the cap it makes no more, whatever the metal.
    for k in 0..DEMIGODS - 1 {
        let id = new_mech(
            &mut g,
            kind,
            team,
            door.x + 30. + 30. * k as f32,
            door.z + 30.,
            0.,
        );
        g.cities[0].made.push(id.unwrap());
    }
    g.cities[0].furnace.metal = 1000.;
    let n = g.mechs.len();
    steps(&mut g, &input(), (time * 60.) as usize + 10);
    assert_eq!(g.mechs.len(), n);
    assert_eq!(g.cities[0].furnace.metal, 1000.);
}

#[test]
fn the_whole_loop_ore_to_a_demigod() {
    // Ore cut by the digger (here, a face of it by the yard) ends as a demigod walking out of the
    // temple, with nothing but the robots and the furnace between.
    let mut g = city_game(51);
    g.cities[0].furnace.metal = 0.;
    crate::furnace::ore_by_yard(&mut g, 0, 400);
    let mut t = 0.;
    while g.cities[0].made.is_empty() && t < 900. {
        update(&mut g, &input(), DT);
        t += DT;
    }
    assert!(!g.cities[0].made.is_empty(), "no demigod after {t} s");
    let m = &g.mechs[g.cities[0].made[0]];
    assert_eq!((m.key(), m.team), (g.cities[0].kind, g.cities[0].team));
    eprintln!("ore to a demigod: {t:.0} s");
}
