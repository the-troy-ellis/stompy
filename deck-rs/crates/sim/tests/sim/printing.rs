//! Placing buildings and printing them; homes making robots and the temple making demigods
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use crate::cities::{city_game, press, surgeon};
use stompy_sim::factory::{self, DEMIGODS};
use stompy_sim::print::{self, Build, Kind, Plan, MOST, STOREY_METAL, STOREY_T};
use stompy_sim::wheel;

/// A city game with BUILDING PLACE: nothing is built unless you place it.
fn place_game(seed: u32) -> Game {
    let mut g = city_game(seed);
    g.build = Build::Place;
    g
}

/// City `c`'s temple at its cap, so it draws no metal (its demigods far off, standing).
fn cap_temple(g: &mut Game, c: usize) {
    let (kind, team, o) = (g.cities[c].kind, g.cities[c].team, g.cities[c].pos);
    for k in 0..DEMIGODS {
        let id = new_mech(g, kind, team, o.x + 400. + 40. * k as f32, o.z + 400., 0.).unwrap();
        g.mechs[id].ai.still = true;
        g.cities[c].made.push(id);
    }
}

/// Y held, the left stick at slice `k` of the wheel, then let go: what it points at is in hand.
pub(crate) fn take(g: &mut Game, k: usize) {
    let a = k as f32 * std::f32::consts::TAU / wheel::SLICES.len() as f32;
    update(g, &press(|i| i.wheel = true), DT);
    update(
        g,
        &press(|i| (i.wheel, i.px, i.py) = (true, a.sin(), a.cos())),
        DT,
    );
    update(g, &input(), DT);
}

/// HOME in hand from the wheel, the cursor at `at`, A pressed.
fn place_at(g: &mut Game, at: V3) {
    if !surgeon(g).build {
        take(g, 0);
    }
    let c = g.surgeon().unwrap();
    g.cities[c].surgeon.cursor = at;
    g.cities[c].surgeon.cv = V3::ZERO;
    update(g, &press(|i| i.place = true), DT);
}

#[test]
fn placing_snaps_to_the_nearest_free_plot_or_a_storey_on_a_home() {
    let mut g = place_game(41);
    let n = g.cities[0].buildings.len();
    let want = print::plot_pos(&g, 0, 1, 5, 1);
    place_at(&mut g, want + v3(2., 0., -1.5));
    assert_eq!(g.cities[0].buildings.len(), n + 1);
    let b = g.cities[0].buildings.last().unwrap();
    assert_eq!(
        (b.kind, b.ring, b.gap, b.slot),
        (Kind::Home, 1, 5, 1),
        "snapped"
    );
    assert!(b.waiting() && b.printed == 0.);
    assert_eq!(sfx_count(&g, "place"), 1);
    // On a home with room: a storey on it, not a new one.
    let first = print::plot_pos(&g, 0, 0, 0, 0);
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
    // B drops what's in hand rather than going to the next city.
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert_eq!((g.seat, surgeon(&g).build), (Seat::Surgeon(0), false));
}

#[test]
fn the_temple_is_offered_only_where_there_is_none() {
    let g = place_game(43);
    assert_eq!(print::offered(&g, 0), vec![Kind::Home]);
    assert!(print::plan(&g, 0, Kind::Temple, g.cities[0].pos).is_none());
}

#[test]
fn printing_takes_its_time_and_its_metal_and_waits_for_metal() {
    let mut g = place_game(45);
    cap_temple(&mut g, 0);
    g.cities[0].furnace.metal = 100.;
    let people = factory::people(&g, 0);
    let at = print::plot_pos(&g, 0, 2, 2, 2);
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
    let mut g = place_game(47);
    // (no foe about, whose stray shots would want mending)
    for id in 0..g.mechs.len() {
        if g.mechs[id].team != g.p().team {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    cap_temple(&mut g, 0);
    g.cities[0].furnace.metal = 0.;
    let at = print::plot_pos(&g, 0, 1, 1, 0);
    let people = factory::people(&g, 0);
    print::place(
        &mut g,
        0,
        Plan::New {
            kind: Kind::Home,
            ring: 1,
            gap: 1,
            slot: 0,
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
    let mut g = place_game(49);
    // Your demigods well out of town, so none steps on a robot and frees a bed (a cultist would
    // take the metal).
    let o = g.cities[0].pos;
    for id in 0..g.mechs.len() {
        let m = &mut g.mechs[id];
        (m.x, m.z, m.ai.still) = (o.x - 400. - 40. * id as f32, o.z - 400., true);
        m.y = g.ter.height(m.x, m.z);
        stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
    }
    let kind = g.cities[0].kind;
    let team = g.cities[0].team;
    let (cost, time) = factory::demigod_cost(kind);
    g.cities[0].furnace.metal = cost + 1.;
    let n = g.mechs.len();
    // An arm swings over the temple's bed and prints it there: nothing before it's over it.
    update(&mut g, &input(), DT);
    let t = print::temple(&g, 0).unwrap();
    assert_eq!(g.cities[0].buildings[t].making, 0.);
    steps(&mut g, &input(), 60 * 4);
    let arm = g.cities[0].surgeon.arms.iter().find(|a| a.job == Some(t));
    let bed = print::bed(&g.cities[0].buildings[t]);
    let tip = arm.expect("an arm on it").tip;
    assert!(hypot2(tip.x - bed.x, tip.z - bed.z) < 8., "over the bed");
    assert!(g.cities[0].buildings[t].making > 0.);
    steps(&mut g, &input(), (time * 60.) as usize + 10);
    assert_eq!(g.mechs.len(), n + 1, "one walked out");
    let m = g.mechs.last().unwrap();
    assert_eq!((m.key(), m.team, m.alive), (kind, team, true));
    let (door, _) = factory::door(&g, 0, t);
    assert!(
        hypot2(m.x - door.x, m.z - door.z) < 30.,
        "off the bed, out of the gate"
    );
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

/// Ore by the yard of city 0 and no metal; run until its temple makes a demigod. How long it took.
fn whole_loop(g: &mut Game) -> f32 {
    g.cities[0].furnace.metal = 0.;
    g.raid_next = f32::INFINITY; // (nobody comes)
    crate::furnace::ore_by_yard(g, 0, 400);
    let mut t = 0.;
    while g.cities[0].made.is_empty() && t < 2400. {
        update(g, &input(), DT);
        t += DT;
    }
    assert!(!g.cities[0].made.is_empty(), "no demigod after {t} s");
    let m = &g.mechs[g.cities[0].made[0]];
    assert_eq!((m.key(), m.team), (g.cities[0].kind, g.cities[0].team));
    t
}

#[test]
fn the_whole_loop_ore_to_a_demigod() {
    // Ore cut by the digger (here, a face of it by the yard) ends as a demigod walking out of the
    // temple, with nothing but the robots and the furnace between.
    let t = whole_loop(&mut place_game(51));
    eprintln!("ore to a demigod, nothing placed: {t:.0} s");
    let mut g = city_game(51);
    assert_eq!(g.build, Build::Auto, "AUTO is the default");
    let t = whole_loop(&mut g);
    let room = factory::room(&g, 0);
    eprintln!("ore to a demigod, building itself: {t:.0} s, room {room}");
    assert!(room > 16, "the city grew as it went");
}

#[test]
fn on_auto_the_city_builds_what_it_needs_one_job_at_a_time() {
    let mut g = city_game(53);
    cap_temple(&mut g, 0);
    g.cities[0].furnace.metal = 1000.;
    let start = factory::room(&g, 0);
    let mut most = 0;
    for _ in 0..60 * 90 {
        update(&mut g, &input(), DT);
        let waiting = g.cities[0].buildings.iter().filter(|b| b.waiting()).count();
        most = most.max(waiting);
    }
    assert_eq!(most, 1, "one job at a time");
    let (room, people) = (factory::room(&g, 0), factory::people(&g, 0));
    assert!(room >= start + 3 * factory::PER_STOREY, "{start} to {room}");
    // (at most a storey's beds over: one just printed, its robots on their way)
    assert!(
        people + factory::PER_STOREY >= room,
        "it builds only for the robots: {people} of {room}"
    );
    assert!(sfx_count(&g, "place") > 0);
}

#[test]
fn on_auto_a_city_with_no_temple_prints_one_first_and_the_wheel_still_places() {
    let mut g = city_game(55);
    let t = print::temple(&g, 0).unwrap();
    g.cities[0].buildings.remove(t);
    g.cities[0].furnace.metal = 0.;
    update(&mut g, &input(), DT);
    let t = print::temple(&g, 0).expect("the temple queued");
    assert!(g.cities[0].buildings[t].waiting());
    // The wheel places on AUTO too: yours go in the queue after it.
    let storeys = |g: &Game| g.cities[0].buildings.iter().map(|b| b.storeys).sum::<u8>();
    let n = storeys(&g);
    take(&mut g, 0);
    update(&mut g, &press(|i| i.place = true), DT);
    assert!(surgeon(&g).build, "still in hand");
    assert_eq!(storeys(&g), n + 1, "a home or a storey placed");
}

#[test]
fn on_auto_the_rivals_build_too() {
    let mut g = city_game(57);
    let rival = (0..g.cities.len())
        .find(|&c| g.cities[c].team != g.p().team)
        .unwrap();
    cap_temple(&mut g, rival);
    g.cities[rival].furnace.metal = 200.;
    let before = factory::room(&g, rival);
    for _ in 0..60 * 30 {
        update(&mut g, &input(), DT);
    }
    assert!(factory::room(&g, rival) > before);
}

#[test]
fn the_outer_rings_have_more_plots_in_each_gap_none_on_another() {
    use stompy_sim::print::{plots, PAD_W, PER_GAP, RINGS, SPOKES};
    let g = place_game(48);
    assert!(PER_GAP.windows(2).all(|w| w[1] > w[0]), "more further out");
    let all: Vec<(usize, V3)> = plots()
        .map(|(ring, gap, slot)| (ring, print::plot_pos(&g, 0, ring, gap, slot)))
        .collect();
    assert_eq!(all.len(), PER_GAP.iter().sum::<usize>() * (SPOKES - 2));
    let o = g.cities[0].pos;
    for (i, &(ring, p)) in all.iter().enumerate() {
        assert!((hypot2(p.x - o.x, p.z - o.z) - RINGS[ring]).abs() < 0.01);
        // Pads (square, turned to face out) never touch: their middles a pad's diagonal apart.
        for &(_, q) in &all[i + 1..] {
            let d = hypot2(p.x - q.x, p.z - q.z);
            assert!(d > PAD_W * 1.2, "plots {d} m apart");
        }
        // Off the streets: a pad meets its rings' streets at its edges (the homes front onto
        // them), but no more of it is on one.
        let yaw = (p.x - o.x).atan2(p.z - o.z);
        let (f, r) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
        for (a, b) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            let c = p + (f * a + r * b) * (PAD_W * 0.5 - 0.5);
            assert!(!print::street(o, c.x, c.z), "a pad's corner on a street");
        }
    }
}

#[test]
fn the_homes_and_the_temple_share_the_metal_half_each() {
    // Both wanting it all the time, fed slowly.
    let mut g = city_game(31);
    g.raid_next = f32::INFINITY; // (nobody comes)
    let (mut fed, start) = (0., g.cities[0].furnace.metal);
    let storeys = |g: &Game| {
        let b = g.cities[0].buildings.iter();
        b.filter(|b| b.kind == Kind::Home)
            .map(|b| b.printed)
            .sum::<f32>()
    };
    let (robots, had) = (factory::people(&g, 0), storeys(&g));
    let (cost, time) = factory::demigod_cost(g.cities[0].kind);
    for _ in 0..60 * 60 * 6 {
        g.cities[0].furnace.metal += 20. / 3600.;
        fed += 20. / 3600.;
        g.chunks.clear();
        update(&mut g, &input(), DT);
    }
    let t = stompy_sim::print::temple(&g, 0).unwrap();
    let made = g.cities[0].made.len() as f32;
    let temple = made * cost + g.cities[0].buildings[t].making / time * cost;
    let homes = (factory::people(&g, 0) - robots) as f32 * factory::CULTIST_METAL
        + (storeys(&g) - had) * stompy_sim::print::STOREY_METAL;
    let all = start + fed;
    assert!(
        (temple / all - 0.5).abs() < 0.12 && (homes / all - 0.5).abs() < 0.12,
        "of {all}: the temple {temple}, the homes {homes}"
    );
}
