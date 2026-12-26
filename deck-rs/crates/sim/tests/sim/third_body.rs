//! The digger as a third body in a city game, and the cities' ore
//! (docs/specs/19-ore-and-the-third-body.md, parts 2 and 3).
use super::cities::{city_game, press};
use super::digging::dg;
use super::*;
use stompy_sim::city::{self, Body};
use stompy_sim::crowd::{self, Job};
use stompy_sim::digger::{Phase, ROLL_R};
use stompy_sim::ore::Size;
use stompy_sim::print::Kind;

/// A city game on real ground, which can be dug (the other tests' map is flat and hard).
pub(crate) fn dug_city(seed: u32) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    city_mode(&mut g);
    g.events.clear();
    g
}
/// The same with you in the digger, standing by your first city.
fn in_digger(seed: u32) -> Game {
    let mut g = dug_city(seed);
    steps(&mut g, &input(), 60);
    assert!(city::enter(&mut g, Body::Digger));
    g.events.clear();
    g
}
/// The digger put at `at` (its middle `up` over the ground), a ball rolling along `v`.
fn rolled(g: &mut Game, at: V3, v: V3) {
    let y = g.ter.height(at.x, at.z) + ROLL_R;
    let d = g.digger.as_mut().unwrap();
    d.pos = v3(at.x, y, at.z);
    (d.vel, d.heading) = (v, v.x.atan2(v.z));
    (d.ball, d.open, d.phase) = (true, 0., Phase::Rolling);
    d.rolling(v3(0., 1., 0.));
}
/// A home of your first city's with its storeys printed: its number.
fn a_home(g: &Game) -> usize {
    g.cities[0]
        .buildings
        .iter()
        .position(|b| b.kind == Kind::Home && b.standing() > 0)
        .unwrap()
}
fn off(g: &Game, c: usize, at: V3) -> f32 {
    let o = g.cities[c].pos;
    hypot2(at.x - o.x, at.z - o.z)
}

#[test]
fn the_digger_starts_by_your_first_city_and_waits() {
    let mut g = city_game(3);
    assert_eq!(g.seat, Seat::Surgeon(0));
    assert!(off(&g, 0, dg(&g).pos) < city::REACH, "in the arms' reach");
    steps(&mut g, &input(), 60);
    let at = dg(&g).pos;
    assert_eq!(dg(&g).phase, Phase::Rolling, "standing on the ground");
    g.events.clear();
    steps(&mut g, &input(), 60 * 10);
    assert_eq!(dg(&g).pos, at, "it does nothing by itself");
    assert_eq!(sfx_count(&g, "ping"), 0, "nor pings for ore");
}

#[test]
fn up_steps_into_the_body_nearest_the_cursor_and_back_out_of_it() {
    let mut g = city_game(5);
    steps(&mut g, &input(), 60);
    g.cities[0].surgeon.cursor = dg(&g).pos;
    assert_eq!(city::nearest_body(&g), Some(Body::Digger));
    update(&mut g, &press(|i| i.up = true), DT);
    assert_eq!(g.seat, Seat::Digger);
    assert_eq!(sfx_count(&g, "stepdig"), 1);
    // Your controls drive it.
    let from = dg(&g).pos;
    steps(&mut g, &press(|i| i.thr = 1.), 90);
    assert!((dg(&g).pos - from).len() > 2., "it walks");
    update(&mut g, &press(|i| i.up = true), DT);
    assert_eq!(g.seat, Seat::Surgeon(0), "back up at the nearest surgeon");
    // The cursor by a demigod, it's that you step into.
    let id = city::in_range(&g)[0];
    g.cities[0].surgeon.cursor = g.mechs[id].pos();
    assert_eq!(city::nearest_body(&g), Some(Body::Mech(id)));
    // Too far from the surgeon, it's nobody's to step into.
    let o = g.cities[0].pos;
    g.digger.as_mut().unwrap().pos = o + v3(city::RANGE + 20., 5., 0.);
    assert!(!city::enter(&mut g, Body::Digger));
    assert_eq!(g.seat, Seat::Surgeon(0));
}

#[test]
fn left_boring_it_stops_in_its_tunnel_and_bores_on_when_you_are_back() {
    let mut g = in_digger(7);
    let bore = press(|i| (i.energy, i.thr, i.pitch) = (true, 1., -0.5));
    steps(&mut g, &bore, 60 * 4);
    assert_eq!(dg(&g).phase, Phase::Under);
    update(&mut g, &press(|i| i.up = true), DT);
    assert!(g.surgeon().is_some());
    let at = dg(&g).pos;
    steps(&mut g, &input(), 60 * 5);
    assert_eq!((dg(&g).pos, dg(&g).phase), (at, Phase::Under));
    assert!(city::enter(&mut g, Body::Digger));
    steps(&mut g, &bore, 60 * 2);
    assert!((dg(&g).pos - at).len() > 3., "on it goes");
}

#[test]
fn left_rolling_it_stands_up_and_stops() {
    let mut g = in_digger(9);
    let at = g.cities[0].pos + v3(-110., 0., 0.);
    rolled(&mut g, at, v3(0., 0., -15.));
    update(&mut g, &press(|i| i.up = true), DT);
    assert!(g.surgeon().is_some());
    steps(&mut g, &input(), 60 * 8);
    assert!(!dg(&g).ball && dg(&g).vel.len() < 0.1, "at rest");
}

#[test]
fn the_demigod_you_left_fights_on_and_can_be_hit() {
    // (on the flat map, where they can see each other)
    let mut g = city_game(11);
    steps(&mut g, &input(), 60);
    assert!(city::enter(&mut g, Body::Digger));
    let id = g.player;
    assert!(!g.parked() && g.away());
    // A foe by it, out in the open, neither of them told to stand still.
    let o = g.cities[0].pos + v3(-150., 0., 0.);
    let m = &mut g.mechs[id];
    (m.x, m.z, m.y) = (o.x, o.z, g.ter.height(o.x, o.z));
    let foe = new_mech(&mut g, Ch::Kestrel, 1, o.x - 70., o.z, 0.).unwrap();
    let (mine, theirs) = (total_hp(&g.mechs[id]), total_hp(&g.mechs[foe]));
    // (yours mends again near home, so its worst is what counts)
    let mut worst = mine;
    for _ in 0..60 * 40 {
        steps(&mut g, &input(), 1);
        worst = worst.min(total_hp(&g.mechs[id]));
    }
    assert!(total_hp(&g.mechs[foe]) < theirs, "it shoots");
    assert!(worst < mine, "and is shot at");
    assert_eq!(g.seat, Seat::Digger, "you're still in the digger");
}

#[test]
fn losing_the_demigod_you_left_leaves_you_digging() {
    let mut g = in_digger(13);
    let id = g.player;
    stompy_sim::combat::destroy(&mut g, id, None);
    steps(&mut g, &input(), 60 * 6);
    assert_eq!(g.seat, Seat::Digger);
    assert_eq!(g.state, State::Play);
}

#[test]
fn the_crowd_goes_at_its_usual_pace_while_you_dig() {
    let walked = |dig: bool| {
        let mut g = if dig { in_digger(15) } else { dug_city(15) };
        let mut most = 0f32;
        for _ in 0..60 * 20 {
            let was: Vec<V3> = g.crowd.bots.iter().map(|b| b.pos).collect();
            update(&mut g, &input(), DT);
            if was.len() == g.crowd.bots.len() {
                for (b, w) in g.crowd.bots.iter().zip(&was) {
                    if b.job == Job::Out {
                        most = most.max(hypot2(b.pos.x - w.x, b.pos.z - w.z) / DT);
                    }
                }
            }
        }
        most
    };
    let (up, dug) = (walked(false), walked(true));
    assert!(
        up > 0. && (up - dug).abs() < 0.3 * up,
        "{up} m/s, {dug} digging"
    );
}

#[test]
fn rolled_fast_into_a_home_it_breaks_storeys_and_slowly_it_goes_round() {
    for (v, breaks) in [(24., true), (5., false)] {
        let mut g = in_digger(17);
        let b = a_home(&g);
        let bd = g.cities[0].buildings[b].clone();
        let o = g.cities[0].pos;
        // In from outside the city, a little off its middle.
        let out = v3(bd.pos.x - o.x, 0., bd.pos.z - o.z).norm();
        let side = v3(out.z, 0., -out.x);
        rolled(&mut g, bd.pos + out * 8. + side * 1., out * -v);
        for _ in 0..90 {
            update(&mut g, &input(), DT);
            let d = dg(&g);
            let on = g.cities[0].buildings[b].standing() > 0;
            if !breaks && on {
                let hit = stompy_sim::homes::circle_box(d.pos, ROLL_R, bd.pos, bd.yaw, 3.5, 3.1);
                assert!(hit.is_none_or(|(d, _)| d < 0.3), "stopped by it");
            }
        }
        // (counted by the crunches: on AUTO the city starts printing it again at once)
        assert_eq!(sfx_count(&g, "crunch") > 0, breaks, "at {v} m/s");
    }
}

#[test]
fn the_furnace_stops_it_rolling_and_boring_under() {
    let mut g = in_digger(19);
    let o = g.cities[0].pos;
    rolled(&mut g, o + v3(14., 0., 0.), v3(-25., 0., 0.));
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        let d = off(&g, 0, dg(&g).pos);
        assert!(d > city::FURNACE_R + ROLL_R - 0.6, "rolling: {d}");
    }
    assert!(sfx_count(&g, "clonk") > 0, "a clang off it");
    // Under it, boring straight at it.
    let d = g.digger.as_mut().unwrap();
    d.pos = o + v3(22., -12., 0.);
    (d.phase, d.ball, d.dig, d.vel) = (Phase::Under, true, true, V3::ZERO);
    (d.heading, d.pitch) = (-std::f32::consts::FRAC_PI_2, 0.);
    for _ in 0..60 * 8 {
        update(&mut g, &press(|i| (i.energy, i.thr) = (true, 1.)), DT);
    }
    assert!(dg(&g).phase == Phase::Under);
    for k in 0..12 {
        let a = k as f32;
        for r in [0., 4., 7.] {
            let p = o + v3(a.sin() * r, -12., a.cos() * r);
            assert!(g.ter.solid(p), "the ground under the furnace is whole");
        }
    }
}

#[test]
fn every_city_has_a_field_and_the_rivals_is_bare() {
    let g = dug_city(21);
    let near = |c: usize, lo: f32, hi: f32| {
        g.chunks
            .iter()
            .filter(|k| (lo..hi).contains(&off(&g, c, k.pos)))
            .cloned()
            .collect::<Vec<_>>()
    };
    for c in 0..3 {
        let f = near(c, 75., 160.);
        assert!(f.len() >= 7, "city {c}: {} chunks", f.len());
        let ore: u32 = f.iter().map(|k| k.left).sum();
        assert!(ore > 200, "city {c}: {ore} ore");
        let bare = f.iter().filter(|k| k.spot.is_some()).count();
        if g.cities[c].team == g.p().team {
            assert!((1..=3).contains(&bare), "one or two show: {bare}");
        } else {
            assert!(bare == f.len(), "all of the rival's: {bare}/{}", f.len());
        }
    }
    // The two between are richer, one in reach of each side.
    for c in [0, 2] {
        let bigs = near(c, 170., 250.)
            .iter()
            .filter(|k| k.size == Size::Big)
            .count();
        assert_eq!(bigs, 2, "city {c}");
    }
    // The same seed lays the same chunks.
    let again = dug_city(21);
    let at = |g: &Game| g.chunks.iter().map(|k| (k.pos, k.size)).collect::<Vec<_>>();
    assert_eq!(at(&g), at(&again));
}

#[test]
fn nobody_goes_too_far_for_ore() {
    let mut g = city_game(23);
    g.crowd.spots.clear();
    g.chunks.clear();
    g.crowd.bots.retain(|b| b.camp == 0);
    let yard = g.crowd.camps[0].pos;
    let at = yard + v3(-(crowd::ORE_FAR + 15.), 0., 0.);
    let spot = loose_ore(&g, at, 50);
    g.crowd.spots.push(spot);
    g.crowd.plan_t = 0.;
    steps(&mut g, &input(), 60 * 5);
    assert!(g.crowd.bots.iter().all(|b| b.job != Job::Out), "too far");
    let near = yard + v3(-(crowd::ORE_FAR - 30.), 0., 0.);
    let spot = loose_ore(&g, near, 50);
    g.crowd.spots.push(spot);
    steps(&mut g, &input(), 60 * 5);
    assert!(
        g.crowd.bots.iter().any(|b| b.job == Job::Out),
        "not too far"
    );
}

/// CITY left to itself for 24 minutes, with (as if you dug) a buried chunk of your first field
/// laid bare every `EVERY` minutes, or none: what each city has every 3 minutes.
/// `cargo test -p stompy-sim --test sim city_24 -- --ignored --nocapture`
#[test]
#[ignore]
fn city_24_minutes() {
    for every in [0, 3] {
        for seed in [31, 32] {
            let mut g = dug_city(seed);
            println!("seed {seed}, a chunk every {every} min");
            for min in 1..=24 {
                if every > 0 && min % every == 1 {
                    let o = g.cities[0].pos;
                    let next = g
                        .chunks
                        .iter()
                        .filter(|k| k.spot.is_none())
                        .min_by(|a, b| (a.pos - o).len().total_cmp(&(b.pos - o).len()))
                        .map(|k| (k.pos, k.r()));
                    if let Some((at, r)) = next {
                        // Down to it, wide enough to stand round it and open to the sky.
                        let top = v3(at.x, g.ter.height(at.x, at.z) + 1., at.z);
                        g.ter.dig(top, at, r + 3.);
                    }
                }
                for _ in 0..3600 {
                    update(&mut g, &input(), DT);
                    g.events.clear();
                }
                if min % 3 == 0 {
                    let c: Vec<String> = (0..3)
                        .map(|c| {
                            format!(
                                "{} robots {:.0} fed {} demigods",
                                stompy_sim::factory::people(&g, c),
                                g.cities[c].furnace.fed,
                                g.cities[c].made.len()
                            )
                        })
                        .collect();
                    println!("  {min} min: {}", c.join(" | "));
                }
            }
        }
    }
}
