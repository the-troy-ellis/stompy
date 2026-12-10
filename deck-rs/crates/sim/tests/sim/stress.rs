//! The stress test (`stress`; docs/specs/04-big-battles.md, "The stress test"): it starts at the
//! worst the game shows and stays there.
use super::*;
use stompy_sim::print::Kind;
use stompy_sim::stress;

fn burning(g: &Game) -> (usize, usize) {
    let homes = g.cities[0]
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Home && b.standing() > 0);
    let (mut lit, mut all) = (0, 0);
    for b in homes {
        for f in &b.floors[..b.standing()] {
            all += 1;
            lit += (f.holes != 0 && f.burn > 0.) as usize;
        }
    }
    (lit, all)
}

#[test]
fn the_stress_test_starts_full_and_stays_full() {
    let mut g = Game::new(1);
    stress::start(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        7,
        Ch::Kestrel,
        Diff::Hard,
    );
    // Everyone the game holds, both sides, all standing, you watching.
    assert_eq!(g.mechs.len(), MAX_MECHS);
    assert!(g.mechs.iter().all(|m| m.alive));
    assert!(g.watching());
    let side = |g: &Game, t: u8| {
        g.mechs
            .iter()
            .enumerate()
            .filter(|&(i, m)| i != g.player && m.alive && m.team == t)
            .count()
    };
    assert_eq!(side(&g, 0), stress::ALLIES);
    assert_eq!(side(&g, 1), stress::ENEMIES);
    // The city: every bed full (and the robots of the few shacks cleared from under the armies
    // still about), every storey of every home shot up and burning.
    let c = 0;
    let room = stompy_sim::factory::room(&g, c);
    let want = stompy_sim::factory::people(&g, c);
    assert!(
        want >= room && want == g.stress_bots,
        "{want} robots, {room} beds"
    );
    let (lit, all) = burning(&g);
    assert!(all > 100 && lit == all, "{lit} of {all} storeys burning");
    // Both armies start outside the wall, on either side of the city.
    let o = g.cities[c].pos;
    for (i, m) in g.mechs.iter().enumerate().filter(|&(i, _)| i != g.player) {
        let d = hypot2(m.x - o.x, m.z - o.z);
        assert!(d > stress::FRONT - 10., "demigod {i} starts {d} m out");
    }
    // Twelve seconds of fighting: the fallen come back, the robots and the fire stay full.
    let i = Input::default();
    let gone = |g: &Game| g.mechs.iter().filter(|m| m.gone).count();
    let mut back = false;
    for _ in 0..60 * 12 {
        let before = gone(&g);
        update(&mut g, &i, DT);
        back |= gone(&g) < before;
        g.events.clear();
    }
    assert!(back, "a fallen demigod came back");
    assert_eq!(g.mechs.len(), MAX_MECHS);
    let alive = g.mechs.iter().filter(|m| m.alive).count();
    assert!(alive > MAX_MECHS * 9 / 10, "{alive} standing");
    assert!(side(&g, 0) > 0 && side(&g, 1) > 0, "both sides fighting");
    assert!(
        stompy_sim::factory::people(&g, c) >= want - 60,
        "robots kept up: {} of {want}",
        stompy_sim::factory::people(&g, c)
    );
    let (lit, all) = burning(&g);
    assert_eq!(lit, all, "every storey still burning");
    assert!(g.parts.len() > MAX_PARTS / 2, "{} particles", g.parts.len());
    assert!(g.watching(), "you're still watching");
}
