//! Raids and embers (docs/specs/21-raids.md): putting a flame out, lighting yours, the rival's
//! raids, and who comes to defend.
use super::*;
use crate::cities::city_game;
use stompy_sim::city;
use stompy_sim::raid::{self, Order};

/// The rival's city in the cities' free play.
const FAR: usize = 2;

/// You in your demigod, stood `off` out from city `c`'s furnace, everyone else gone but you.
pub fn alone_by(seed: u32, c: usize, off: f32) -> Game {
    let mut g = city_game(seed);
    let you = g.player;
    for id in 0..g.mechs.len() {
        if id != you {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    g.seat = Seat::Mech;
    g.raid_next = f32::INFINITY;
    by(&mut g, you, c, off);
    g
}
/// Stands demigod `id` `off` out from city `c`'s furnace, on its yard's side.
fn by(g: &mut Game, id: MechId, c: usize, off: f32) {
    let at = g.cities[c].pos + city::yard_dir() * off;
    let y = g.ter.height(at.x, at.z);
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z, m.speed) = (at.x, y, at.z, 0.);
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
}
fn said(g: &Game, what: &str) -> bool {
    let is = |e: &Event| matches!(e, Event::Say { line, .. } if line == what);
    g.events.iter().any(is)
}
/// A demigod of city `c`'s side by its furnace, that stays put.
pub fn guard(g: &mut Game, c: usize, off: f32) -> MechId {
    let (team, o) = (g.cities[c].team, g.cities[c].pos);
    let id = new_mech(g, Ch::Kestrel, team, o.x, o.z - off, 0.).unwrap();
    g.mechs[id].ai.still = true;
    id
}

#[test]
fn standing_by_your_furnace_gets_you_an_ember_for_its_metal() {
    let mut g = alone_by(1, 0, 18.);
    g.cities[0].furnace.metal = 50.;
    g.build = stompy_sim::print::Build::Place;
    assert_eq!(raid::ember_here(&g, g.player), Some(0));
    steps(&mut g, &input(), 60);
    assert!(!g.p().ember, "not at once");
    steps(&mut g, &input(), 80);
    assert!(g.p().ember);
    assert!(said(&g, names::EMBER_TAKEN));
    assert!(sfx_count(&g, "ember") == 1);
    // It goes out with you.
    let you = g.player;
    stompy_sim::combat::destroy(&mut g, you, None);
    steps(&mut g, &input(), 2);
    assert!(!g.p().ember && said(&g, names::EMBER_OUT));
}

#[test]
fn none_without_the_metal_or_on_the_move() {
    let mut g = alone_by(2, 0, 18.);
    g.cities[0].furnace.metal = 0.;
    g.build = stompy_sim::print::Build::Place;
    steps(&mut g, &input(), 60);
    assert!(!g.p().ember);
    let mut g = alone_by(2, FAR, 18.);
    steps(&mut g, &input(), 60 * 3);
    assert!(!g.p().ember, "not at their furnace");
}

#[test]
fn stamping_a_flame_out_and_lighting_yours_takes_the_city() {
    let mut g = alone_by(3, FAR, 18.);
    g.pm().ember = true;
    let stamps = (1. / raid::STAMP).round();
    let near_out = 60. * raid::STAMP_T * (stamps - 1.) + 40.;
    steps(&mut g, &input(), near_out as usize);
    let f = g.cities[FAR].flame;
    assert!(!f.out() && f.heat < 0.15, "nearly: {}", f.heat);
    steps(&mut g, &input(), (60. * raid::STAMP_T) as usize);
    assert!(g.cities[FAR].flame.out());
    assert!(said(&g, names::FLAME_OUT));
    assert_eq!(sfx_count(&g, "douse"), stamps as usize);
    assert_ne!(g.cities[FAR].team, g.p().team, "cold, not yours yet");
    steps(&mut g, &input(), (60. * raid::LIGHT_T) as usize + 5);
    let team = g.p().team;
    let c = &g.cities[FAR];
    assert_eq!(c.team, team);
    assert!(!g.p().ember, "it's in the furnace now");
    assert!((c.flame.heat - raid::TAKEN).abs() < 0.05);
    let camp = c.camp;
    assert_eq!(g.crowd.camps[camp].team, team);
    assert!(g.crowd.camps[camp].mood.afraid, "it starts afraid");
    let theirs = |b: &stompy_sim::crowd::Bot| b.camp == camp && b.team != team;
    assert!(!g.crowd.bots.iter().any(theirs));
    // The last one: every flame is yours, and the game goes on.
    assert!(raid::all_yours(&g) && said(&g, names::ALL_YOURS));
    assert_eq!(g.state, State::Play);
}

#[test]
fn a_defender_keeps_the_flame_safe() {
    let mut g = alone_by(4, FAR, 18.);
    let id = guard(&mut g, FAR, raid::DEFEND_R - 15.);
    for _ in 0..60 * 5 {
        // (neither of them hurt)
        let whole = g.mechs[id].max;
        g.mechs[id].hp = whole;
        steps(&mut g, &input(), 1);
    }
    assert_eq!(g.cities[FAR].flame.heat, 1.);
    assert!(g.cities[FAR].flame.held);
    g.mechs[id].alive = false;
    steps(&mut g, &input(), 60 * 5);
    assert!(g.cities[FAR].flame.heat < 1.);
}

#[test]
fn a_flame_let_be_climbs_back_and_a_cold_one_is_lit_again() {
    let mut g = alone_by(5, FAR, 18.);
    g.cities[FAR].flame.heat = 0.1;
    steps(&mut g, &input(), (60. * raid::STAMP_T) as usize + 5);
    assert!(g.cities[FAR].flame.out());
    // Cold: nothing drawn from it, and it stays cold while you stand there.
    g.cities[FAR].furnace.metal = 100.;
    let c = FAR;
    assert!(!stompy_sim::factory::draw(
        &mut g,
        c,
        stompy_sim::factory::For::Homes,
        1.
    ));
    steps(&mut g, &input(), 60 * 5);
    assert_eq!(g.cities[FAR].flame.t, 0.);
    let you = g.player;
    by(&mut g, you, FAR, 200.);
    steps(&mut g, &input(), (60. * raid::RELIGHT_T) as usize - 60);
    assert!(g.cities[FAR].flame.out());
    steps(&mut g, &input(), 120);
    let f = g.cities[FAR].flame;
    assert!(
        !f.out() && g.cities[FAR].team != g.p().team,
        "only knocked back"
    );
    steps(&mut g, &input(), (60. * raid::RECOVER_T) as usize);
    assert_eq!(g.cities[FAR].flame.heat, 1.);
}

#[test]
fn your_last_flame_gone_is_the_end_unless_an_ember_is_left() {
    for hope in [true, false] {
        let mut g = alone_by(6, FAR, 200.);
        let (you, foe) = (g.p().team, g.cities[FAR].team);
        g.pm().ember = hope;
        raid::capture(&mut g, 0, foe);
        steps(&mut g, &input(), 2);
        assert_eq!(g.state, State::Play);
        g.seat = Seat::Surgeon(1);
        raid::capture(&mut g, 1, foe);
        assert_eq!(g.seat, Seat::Mech, "nowhere to be up at");
        steps(&mut g, &input(), 2);
        assert_eq!(g.state == State::Over, !hope);
        assert!(g.cities.iter().all(|c| c.team != you) && !g.won);
    }
}

#[test]
fn the_rival_raids_with_an_ember_and_takes_an_empty_city() {
    let mut g = city_game(7);
    // Yours all gone; the nearest of your cities is there for the taking.
    let mine = g.p().team;
    for id in 0..g.mechs.len() {
        if g.mechs[id].team == mine {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    g.cities[FAR].furnace.metal = 50.;
    g.raid_next = g.time + 1.;
    steps(&mut g, &input(), 120);
    assert_eq!(g.raids.len(), 1);
    let (to, who) = (g.raids[0].to, g.raids[0].who.clone());
    assert_eq!(who.len(), 2);
    assert_eq!(g.mechs[who[0]].ai.order, Some(Order::Fetch(FAR)));
    let (mut ember, mut alarm) = (false, false);
    for _ in 0..60 * 220 {
        steps(&mut g, &input(), 1);
        ember |= who.iter().any(|&id| g.mechs[id].ember);
        alarm |= said(&g, names::RAID);
        g.events.clear();
        if g.cities[to].team != mine {
            break;
        }
    }
    assert!(ember, "one took an ember");
    assert!(alarm, "you were told");
    assert_ne!(g.cities[to].team, mine, "taken, {:.0} s", g.time);
}

#[test]
fn a_raid_without_an_ember_only_knocks_a_city_back() {
    let mut g = city_game(8);
    let mine = g.p().team;
    let who: Vec<MechId> = (0..g.mechs.len())
        .filter(|&id| g.mechs[id].team != mine)
        .collect();
    for id in 0..g.mechs.len() {
        if g.mechs[id].team == mine {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    for (k, &id) in who.iter().enumerate() {
        by(&mut g, id, 0, 90. + 20. * k as f32);
        g.mechs[id].ai.order = Some(Order::Raid(0));
    }
    g.raid_next = f32::INFINITY;
    g.raids.push(raid::Raid {
        team: g.cities[FAR].team,
        from: FAR,
        to: 0,
        who: who.clone(),
        t: 0.,
        off: true,
    });
    let mut out = false;
    for _ in 0..60 * 90 {
        steps(&mut g, &input(), 1);
        out |= g.cities[0].flame.out();
        if out {
            break;
        }
    }
    assert!(out, "put out");
    steps(&mut g, &input(), 60);
    assert!(g.raids.is_empty());
    assert!(who
        .iter()
        .all(|&id| g.mechs[id].ai.order == Some(Order::Home(FAR))));
    steps(&mut g, &input(), 60 * 80);
    assert!(!g.cities[0].flame.out() && g.cities[0].team == mine);
}

#[test]
fn free_demigods_come_to_a_city_with_a_foe_at_it() {
    let mut g = city_game(9);
    g.raid_next = f32::INFINITY;
    let foe = guard(&mut g, FAR, 0.);
    by(&mut g, foe, 0, 100.);
    steps(&mut g, &input(), 60);
    let going = |g: &Game| {
        let on = |m: &&Mech| m.ai.order == Some(Order::Defend(0));
        g.mechs.iter().filter(on).count()
    };
    assert!(going(&g) >= 1);
    (g.mechs[foe].alive, g.mechs[foe].gone) = (false, true);
    steps(&mut g, &input(), 60);
    assert_eq!(going(&g), 0, "and stand down");
}

#[test]
fn taking_an_ember_calls_yours_that_are_near() {
    let mut g = city_game(10);
    g.raid_next = f32::INFINITY;
    g.seat = Seat::Mech;
    g.cities[0].furnace.metal = 100.;
    let you = g.player;
    by(&mut g, you, 0, 18.);
    let follow = |g: &Game| {
        let on = |m: &&Mech| m.ai.order == Some(Order::Follow);
        g.mechs.iter().filter(on).count()
    };
    steps(&mut g, &input(), 60 * 3);
    assert!(g.p().ember);
    assert!(follow(&g) >= 1);
    city::go_up(&mut g);
    steps(&mut g, &input(), 60);
    assert_eq!(follow(&g), 0, "you've gone back up");
}

/// How a city game goes if you only watch from the surgeon, for tuning:
/// `cargo test --release -p stompy-sim --test sim raid_20 -- --ignored --nocapture`
#[test]
#[ignore]
fn raid_20_minutes() {
    for seed in [31, 32, 33] {
        let mut g = crate::third_body::dug_city(seed);
        println!("seed {seed}");
        let mut t = 0;
        while t < 60 * 60 * 20 && g.state == State::Play {
            update(&mut g, &input(), DT);
            t += 1;
            for e in std::mem::take(&mut g.events) {
                if let Event::Say { line, .. } = e {
                    println!("  {:5.0} s: {line}", g.time);
                }
            }
            if t % (60 * 240) == 0 {
                let up = |team: u8| {
                    let on = |m: &&Mech| m.alive && m.team == team;
                    g.mechs.iter().filter(on).count()
                };
                let c: Vec<_> = (0..3)
                    .map(|c| (g.cities[c].team, stompy_sim::factory::people(&g, c)))
                    .collect();
                println!(
                    "  {:5.0} s: demigods {} to {}, cities {c:?}",
                    g.time,
                    up(0),
                    up(1)
                );
            }
        }
    }
}
