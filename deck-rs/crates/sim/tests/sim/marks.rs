//! What glows (docs/specs/25-the-glow.md): what you'd step into up at a surgeon, what the demo's
//! line is about, and a furnace filling as you work at it.
use super::*;
use crate::raids::{alone_by, guard};
use stompy_sim::city;
use stompy_sim::mark::{marks, Thing};
use stompy_sim::tour::{self, Goal, Tip, RIVAL, YOURS};

/// How full furnace `c` glows, if it's filling.
fn fill(g: &Game, c: usize) -> Option<f32> {
    let m = marks(g);
    m.iter().find(|m| m.thing == Thing::Furnace(c))?.fill
}
/// Steps until `done`, `most` seconds at most: the fills of furnace `c` on the way.
fn fills(g: &mut Game, c: usize, most: f32, done: impl Fn(&Game) -> bool) -> Vec<f32> {
    let mut all = vec![];
    for _ in 0..(most / DT) as usize {
        if done(g) {
            break;
        }
        steps(g, &input(), 1);
        all.extend(fill(g, c));
    }
    assert!(done(g), "not done in {most} s");
    all
}

#[test]
fn up_at_a_surgeon_the_one_youd_step_into_glows_and_nothing_else() {
    let mut g = crate::cities::city_game(1);
    g.seat = Seat::Surgeon(0);
    for _ in 0..30 {
        steps(&mut g, &input(), 1);
    }
    for body in city::in_range(&g) {
        g.cities[0].surgeon.cursor = g.mechs[body].pos();
        let m = marks(&g);
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].thing, m[0].beat), (Thing::Mech(body), false));
    }
    // Something in hand, or the wheel open: the button does something else.
    g.cities[0].surgeon.build = true;
    assert!(marks(&g).is_empty());
}
#[test]
fn a_furnace_fills_for_an_ember_then_for_the_flame_out_then_for_yours_lit() {
    let mut g = alone_by(1, 0, 18.);
    g.cities[0].furnace.metal = 50.;
    let you = g.player;
    let ember = fills(&mut g, 0, 6., |g| g.mechs[you].ember);
    let climbs = |v: &[f32]| v.windows(2).all(|w| w[1] >= w[0]);
    assert!(climbs(&ember) && ember[0] < 0.1 && *ember.last().unwrap() > 0.9);
    assert_eq!(fill(&g, 0), None, "it has its ember");

    let mut g = alone_by(1, 2, 18.);
    g.mechs[you].ember = true;
    let out = fills(&mut g, 2, 60., |g| g.cities[2].flame.out());
    assert!(climbs(&out) && out[0] < 0.2 && *out.last().unwrap() > 0.8);
    let lit = fills(&mut g, 2, 10., |g| g.cities[2].team == 0);
    let lit = &lit[lit.iter().position(|&k| k < 0.1).unwrap()..];
    assert!(climbs(lit) && *lit.last().unwrap() > 0.9);
    // A defender near, nothing's happening, and it doesn't say so.
    let mut g = alone_by(1, 2, 18.);
    guard(&mut g, 2, 40.);
    steps(&mut g, &input(), 1);
    assert_eq!(fill(&g, 2), None);
}
#[test]
fn in_the_demo_what_the_line_is_about_pulses() {
    for k in 0..Goal::N {
        for seat in [Seat::Mech, Seat::Surgeon(YOURS), Seat::Digger] {
            let mut g = Game::new(1);
            tour::start(&mut g, false);
            tour::jump(&mut g, k);
            g.seat = seat;
            steps(&mut g, &input(), 1);
            let (tip, at) = tour::tip(&g).unwrap();
            let thing = tour::thing(&g).unwrap_or_else(|| panic!("nothing for {tip:?}"));
            let m = marks(&g);
            assert!(m.iter().any(|m| m.thing == thing), "{tip:?}");
            assert!(m.iter().filter(|m| m.beat).count() <= 1);
            // The thing is where the line says it is.
            let pos = match thing {
                Thing::Mech(id) => g.mechs[id].pos(),
                Thing::Digger => g.digger.as_ref().unwrap().pos,
                Thing::Chunk(i) => g.chunks[i].pos,
                Thing::Furnace(c) | Thing::Surgeon(c) => g.cities[c].pos,
                Thing::Building(c, b) => g.cities[c].buildings[b].pos,
            };
            if let Some(at) = at {
                assert!((pos - at).len() < 1., "{tip:?}: {thing:?}");
            }
            if tip == Tip::March {
                assert_eq!(thing, Thing::Surgeon(RIVAL));
            }
        }
    }
}
#[test]
fn nothing_glows_in_a_plain_fight() {
    let mut g = Game::new(1);
    fight(&mut g);
    for _ in 0..120 {
        steps(&mut g, &input(), 1);
        assert!(marks(&g).is_empty());
    }
}
fn fight(g: &mut Game) {
    stompy_sim::state::start_free_play(
        g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        3,
        1,
        Ch::Kestrel,
        Diff::Easy,
        false,
    );
}
