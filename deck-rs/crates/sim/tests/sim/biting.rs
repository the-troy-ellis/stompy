//! Breaking buildings, part 2 (docs/specs/17-breaking-buildings.md): every weapon bites a home
//! where it lands; plates go in, then out; a hole lets shots and sight through; fire costs the
//! storey it burns and stays put; robots tumble out; the temple and the wall can be shot down.
use super::breaking::*;
use super::*;
use stompy_sim::bite::{self, Struck};
use stompy_sim::crowd::Job;
use stompy_sim::geom::{blocked, ray_hit};
use stompy_sim::homes;
use stompy_sim::print::{self, Kind, STOREY_HP, TEMPLE_HP};

/// Home `b`, its storey `k`'s box, and a point `back` m out from the middle plate of its front
/// (the way it faces), level with it, with the way in.
fn facing(g: &Game, c: usize, b: usize, k: usize, back: f32) -> (V3, V3) {
    let bd = &g.cities[c].buildings[b];
    let seed = homes::home_seed(c, bd.ring, bd.gap, bd.slot);
    let s = homes::storey(seed, bd.floors[k].id as usize, k);
    let (l, n, _) = homes::panel(&s, 1);
    let out = homes::world_dir(bd, n);
    (homes::world(bd, l) + out * back, out * -1.)
}
/// A round of `dmg` from `p` going `d`.
fn shoot(g: &mut Game, wpn: Wpn, kind: WKind, p: V3, d: V3, dmg: f32) {
    let owner = g.player;
    g.shots.push(Shot {
        kind,
        wpn,
        p,
        v: d * 200.,
        owner,
        target: None,
        dmg,
        life: 3.,
        smoke: 1e3,
        age: 0.,
        vid: 0,
        guided: false,
    });
}
fn floor(g: &Game, c: usize, b: usize, k: usize) -> &print::Floor {
    &g.cities[c].buildings[b].floors[k]
}
/// A home standing by itself: the rest of the city's gone, so nothing else is in the way.
fn alone(seed: u32) -> (Game, usize, usize) {
    let (mut g, c) = town(seed);
    let b = home_on(&g, c, 1);
    let keep = g.cities[c].buildings[b].clone();
    g.cities[c].buildings = vec![keep];
    g.cities[c].furnace.metal = 0.; // (nor is it mended)
    (g, c, 0)
}

#[test]
fn a_home_stops_a_shot_and_a_look_until_its_plates_are_out() {
    let (mut g, c, b) = alone(1);
    let (p, d) = facing(&g, c, b, 1, 20.);
    let h = ray_hit(&g, p, d, 100., None).unwrap();
    assert!((h.t - 20.).abs() < 0.1, "at its wall: {}", h.t);
    assert_eq!(h.built, Some(Struck::Storey { c, b, k: 1, p: 1 }));
    assert!(blocked(&g, p, p + d * 40.));
    // The near plate out: it goes into the room, and hits the far wall from inside.
    g.cities[c].buildings[b].floors[1].holes = 1 << 1;
    let h = ray_hit(&g, p, d, 100., None).unwrap();
    assert!(h.t > 22., "the far wall: {}", h.t);
    let Some(Struck::Storey { p: far, .. }) = h.built else {
        panic!("not the storey: {:?}", h.built);
    };
    assert_eq!(far / 3, 2, "the back");
    // That out too: clean through.
    g.cities[c].buildings[b].floors[1].holes |= 1 << far;
    assert!(ray_hit(&g, p, d, 40., None).is_none());
    assert!(!blocked(&g, p, p + d * 40.));
}

#[test]
fn a_shell_bites_where_it_lands() {
    let (mut g, c, b) = alone(2);
    let (p, d) = facing(&g, c, b, 1, 20.);
    // A small round only marks it; a few push the plate in.
    shoot(&mut g, Wpn::Mg, WKind::Shell, p, d, 0.8);
    steps(&mut g, &input(), 12);
    let f = floor(&g, c, b, 1);
    assert!(f.holes == 0 && f.dents == 0 && f.hp < STOREY_HP);
    shoot(&mut g, Wpn::Mg, WKind::Shell, p, d, 0.8);
    steps(&mut g, &input(), 12);
    let f = floor(&g, c, b, 1);
    assert_eq!(f.dents, 1 << 1, "pushed in where it's hit");
    let (x, y) = homes::marked(f.mark[1]).unwrap();
    assert!(x.abs() < 0.1 && y.abs() < 0.1, "in its middle: {x} {y}");
    // A big one knocks that plate out and more beside it.
    shoot(&mut g, Wpn::Ac, WKind::Shell, p, d, 11.);
    g.events.clear();
    steps(&mut g, &input(), 12);
    let f = floor(&g, c, b, 1);
    assert!(f.holes & (1 << 1) != 0 && f.holes.count_ones() >= 2);
    assert!(f.burn > 0., "it catches fire");
    assert_eq!(sfx_count(&g, "plate"), 1);
    assert_eq!(sfx_count(&g, "catch"), 1);
    assert!(!g.rubble.is_empty(), "the plates fly off");
    for k in [0, 2] {
        assert_eq!(floor(&g, c, b, k).hp, STOREY_HP, "the others are whole");
    }
}

#[test]
fn enough_of_it_and_the_storey_gives_way() {
    let (mut g, c, b) = alone(3);
    let n = g.cities[c].buildings[b].floors.len();
    let (p, d) = facing(&g, c, b, 1, 20.);
    let mut rounds = 0i32;
    let across = v3(d.z, 0., -d.x) * 2.2;
    while g.cities[c].buildings[b].floors.len() == n {
        // Swept along the wall: the last hole lets the next one through.
        let p = p + across * (rounds % 3 - 1) as f32;
        shoot(&mut g, Wpn::Ac, WKind::Shell, p, d, 11.);
        steps(&mut g, &input(), 15);
        rounds += 1;
        assert!(rounds < 6, "it never fell");
    }
    assert!(rounds >= 2, "not in one: {rounds}");
    assert!(
        ids(&g, c, b).iter().all(|&i| i != 1),
        "the one that was hit"
    );
}

#[test]
fn a_missile_hurts_the_homes_beside_the_one_it_hits() {
    let (mut g, c, b) = alone(4);
    let (p, d) = facing(&g, c, b, 1, 20.);
    shoot(&mut g, Wpn::Srm, WKind::Missile, p, d, 8.);
    steps(&mut g, &input(), 15);
    let hp = |k| floor(&g, c, b, k).hp;
    assert!(hp(1) < hp(0) && hp(0) < STOREY_HP, "{} {}", hp(1), hp(0));
    assert!(hp(2) < STOREY_HP);
}

#[test]
fn every_weapon_hurts_a_home() {
    // Held at a home in front of you, each kind of gun.
    for (what, set) in [("lasers", 0), ("guns", 1), ("missiles", 2), ("a fist", 3)] {
        let mut hurt = false;
        for ch in [Ch::Kestrel, Ch::Warden, Ch::Puncher] {
            let mut g = flat_game(ch, 6);
            let (at, team) = (g.p().pos() + v3(0., 0., 200.), g.p().team);
            let c = stompy_sim::city::found(&mut g, at, team, Ch::Kestrel);
            print::fill(&mut g, c);
            g.cities[c].furnace.metal = 0.;
            let b = home_on(&g, c, 2);
            let back = if set == 3 { 22. } else { 40. };
            before(&mut g, c, b, back);
            let all: f32 = total(&g, c);
            let mut i = input();
            for t in 0..360 {
                let on = t % 150 < 140;
                (i.energy, i.ballistic, i.missile) =
                    (set == 0 && on, set == 1 && on, set == 2 && on);
                i.punch = set == 3 && t % 90 == 30;
                // (at it: its roof is lower than your eye, and shots go where you look)
                g.pm().pitch = if set == 3 { -0.3 } else { -0.1 };
                steps(&mut g, &i, 1);
            }
            hurt |= total(&g, c) < all;
        }
        assert!(hurt, "{what} did nothing");
    }
}
fn total(g: &Game, c: usize) -> f32 {
    let all = g.cities[c].buildings.iter();
    all.flat_map(|b| b.floors.iter()).map(|f| f.hp).sum()
}

#[test]
fn your_own_side_is_careful_at_home_and_a_rival_isnt() {
    let went = |team: u8| {
        let (mut g, c) = town(21);
        let o = g.cities[c].pos;
        // It searches back and forth across the city for something it lost there.
        let id = new_mech(&mut g, Ch::Warden, team, o.x + 90., o.z, -PI / 2.).unwrap();
        g.mechs[id].ai.still = false;
        let was = storeys(&g, c);
        let mut far = 0f32;
        for t in 0..60 * 40 {
            let side = if (t / 1200) % 2 == 0 { -90. } else { 90. };
            g.mechs[id].ai.aware = true;
            g.mechs[id].ai.state = AiState::Search;
            g.mechs[id].ai.wp = Some([o.x + side, o.z + 12.]);
            steps(&mut g, &input(), 1);
            far = far.max(90. - (g.mechs[id].x - o.x));
        }
        (was - storeys(&g, c), far)
    };
    let (lost, far) = went(0);
    assert_eq!(lost, 0, "careful in its own city");
    assert!(far > 60., "and it gets about in it: {far} m in");
    let (lost, _) = went(1);
    assert!(lost > 0, "a rival isn't");
}

#[test]
fn a_foe_on_it_and_it_hurries_even_at_home() {
    let (mut g, c) = town(22);
    let o = g.cities[c].pos;
    let y = stompy_sim::city::yard_dir();
    let at = o + y * 40.;
    let id = new_mech(&mut g, Ch::Warden, 0, at.x, at.z, 0.).unwrap();
    let foe = new_mech(
        &mut g,
        Ch::Kestrel,
        1,
        at.x + y.x * 50.,
        at.z + y.z * 50.,
        0.,
    )
    .unwrap();
    g.mechs[foe].ai.still = true;
    let mut most = 0f32;
    for _ in 0..60 * 5 {
        steps(&mut g, &input(), 1);
        most = most.max(g.mechs[id].throttle);
    }
    assert!(most > 0.7, "it hurries: {most}");
}

#[test]
fn fire_costs_the_storey_it_burns_and_stays_put() {
    let (mut g, c, b) = alone(7);
    let f = &mut g.cities[c].buildings[b].floors[1];
    (f.holes, f.burn) = (1 << 1, stompy_sim::wreck::BURN);
    steps(&mut g, &input(), 60 * 30);
    let f = floor(&g, c, b, 1);
    assert_eq!(f.burn, 0., "burnt out");
    let lost = STOREY_HP - f.hp;
    let want = bite::BURN_DPS * stompy_sim::wreck::BURN;
    assert!((lost - want).abs() < 0.3, "lost {lost}, not {want}");
    for k in [0, 2] {
        let f = floor(&g, c, b, k);
        assert!(f.hp == STOREY_HP && f.burn == 0. && f.holes == 0);
    }
    // Nearly gone already, the fire finishes it.
    let f = &mut g.cities[c].buildings[b].floors[1];
    (f.hp, f.burn) = (2., stompy_sim::wreck::BURN);
    let n = g.cities[c].buildings[b].floors.len();
    steps(&mut g, &input(), 60 * 8);
    assert_eq!(g.cities[c].buildings[b].floors.len(), n - 1);
}

#[test]
fn a_robot_tumbles_out_of_a_shot_out_room() {
    let (mut g, c, b) = alone(8);
    let camp = g.cities[c].camp;
    let n = g.crowd.bots.iter().filter(|b| b.camp == camp).count();
    assert!(n > 0);
    // Looking away from the yard, at the home from outside.
    let bd = &g.cities[c].buildings[b];
    let out = v3(bd.yaw.sin(), 0., bd.yaw.cos());
    let hole = bd.pos + v3(0., 4., 0.) + out * 4.;
    g.eye = hole + out * 5.;
    g.view = out;
    stompy_sim::crowd::tumble(&mut g, c, hole, out);
    let falling = |g: &Game| g.crowd.bots.iter().position(|b| b.job == Job::Fall);
    let who = falling(&g).expect("nobody fell out");
    assert!(
        (g.crowd.bots[who].pos - hole).len() < 1.5,
        "out of the hole"
    );
    steps(&mut g, &input(), 90);
    assert!(falling(&g).is_none(), "it lands");
    let bt = &g.crowd.bots[who];
    assert!((bt.pos.y - g.ter.height(bt.pos.x, bt.pos.z)).abs() < 0.3);
    assert_ne!(bt.job, Job::Flat, "one storey up only dazes it");
    // From high up, flattened.
    stompy_sim::crowd::tumble(&mut g, c, hole + v3(0., 12., 0.), out);
    assert!(falling(&g).is_some());
    steps(&mut g, &input(), 150);
    assert!(g.crowd.bots.iter().any(|b| b.job == Job::Flat));
}

#[test]
fn the_temple_falls_to_weapons_and_stands_again_on_its_ruin() {
    let (mut g, c) = town(9);
    let b = print::temple(&g, c).unwrap();
    let at = g.cities[c].buildings[b].pos + v3(0., 5., 0.);
    let what = Struck::Temple { c, b };
    let n = g.cities[c].buildings.len();
    g.cities[c].buildings[b].making = 30.;
    bite::strike(&mut g, what, at, v3(0., 0., 1.), TEMPLE_HP - 1., false, 0);
    assert!(print::temple(&g, c).is_some());
    g.events.clear();
    bite::strike(&mut g, what, at, v3(0., 0., 1.), 2., false, 0);
    assert!(print::temple(&g, c).is_none(), "it fell");
    assert_eq!(
        g.cities[c].buildings[b].making, 0.,
        "what it printed is lost"
    );
    let said = g.events.iter().any(
        |e| matches!(e, Event::Say { line, .. } if line == stompy_sim::data::names::TEMPLE_DOWN),
    );
    assert!(said);
    // Nothing breaks while it's down, and it can be placed again where it was.
    g.build = print::Build::Place;
    steps(&mut g, &input(), 60);
    let pl = print::plan(&g, c, Kind::Temple, at).expect("no room for a temple");
    print::place(&mut g, c, pl);
    assert_eq!(g.cities[c].buildings.len(), n, "on its own ruin");
    assert_eq!(print::temple(&g, c), Some(b));
    assert_eq!(floor(&g, c, b, 0).hp, TEMPLE_HP);
}

#[test]
fn a_panel_of_the_wall_shot_down_lets_you_through() {
    use stompy_sim::sprawl::{lay, panel_a, panel_mid, WALL_R};
    let (mut g, c) = town(10);
    lay(&mut g, c);
    g.cities[c].shacks.clear();
    let o = g.cities[c].pos;
    let n = stompy_sim::sprawl::panel_of(print::spoke_a(1.5)).unwrap();
    let (a, mid) = (panel_a(n), o + panel_mid(n));
    let out = v3(a.sin(), 0., a.cos());
    let h = ray_hit(&g, mid + out * 20., out * -1., 60., None).unwrap();
    assert_eq!(h.built, Some(Struck::Wall { c, n }));
    let go = |g: &mut Game| {
        stand(g, o + out * (WALL_R + 14.), a + PI);
        steps(g, &walk(0.45), 60 * 5);
        let p = g.p().pos();
        hypot2(p.x - o.x, p.z - o.z)
    };
    assert!(go(&mut g) > WALL_R, "stopped by it whole");
    let what = Struck::Wall { c, n };
    bite::strike(&mut g, what, mid, out * -1., 1e3, false, 0);
    assert!(go(&mut g) < WALL_R - 3., "through the gap");
}
