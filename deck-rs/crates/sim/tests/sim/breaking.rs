//! Breaking buildings, part 1 (docs/specs/17-breaking-buildings.md): a storey at a time; careful
//! demigods step round homes, fast ones wade through; a foot from the air flattens one; the
//! temple and the wall stop a demigod.
use super::*;
use stompy_sim::homes;
use stompy_sim::print::{self, Kind, HOME_W, PAD_W, STOREY_H, STOREY_HP};
use stompy_sim::wreck::{self, Pad, RUBBLE};

/// A flat game with a city built out 200 m ahead of you, and the city.
pub(crate) fn town(seed: u32) -> (Game, usize) {
    let mut g = flat_game(Ch::Kestrel, seed);
    let (p, team) = (g.p().pos(), g.p().team);
    let c = stompy_sim::city::found(&mut g, p + v3(0., 0., 200.), team, Ch::Kestrel);
    print::fill(&mut g, c);
    g.events.clear();
    (g, c)
}
/// The first home on ring `ring`.
pub(crate) fn home_on(g: &Game, c: usize, ring: usize) -> usize {
    g.cities[c]
        .buildings
        .iter()
        .position(|b| b.kind == Kind::Home && b.ring == ring)
        .unwrap()
}
/// You, standing `back` m out from home `b` (along the way its door faces), facing it.
pub(crate) fn before(g: &mut Game, c: usize, b: usize, back: f32) {
    let bd = &g.cities[c].buildings[b];
    let out = v3(bd.yaw.sin(), 0., bd.yaw.cos());
    let at = bd.pos + out * back;
    stand(g, at, (-out.x).atan2(-out.z));
}
pub(crate) fn stand(g: &mut Game, at: V3, yaw: f32) {
    let id = g.player;
    let y = g.ter.height(at.x, at.z);
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z, m.yaw, m.vy, m.speed, m.air) = (at.x, y, at.z, yaw, 0., 0., false);
    (m.twist, m.walk) = (0., 0.);
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
}
pub(crate) fn walk(thr: f32) -> Input {
    let mut i = input();
    i.thr = thr;
    i
}
pub(crate) fn storeys(g: &Game, c: usize) -> usize {
    g.cities[c].buildings.iter().map(|b| b.floors.len()).sum()
}
pub(crate) fn ids(g: &Game, c: usize, b: usize) -> Vec<u8> {
    g.cities[c].buildings[b]
        .floors
        .iter()
        .map(|f| f.id)
        .collect()
}

#[test]
fn a_storeys_box_stacks_and_narrows_as_its_look_does() {
    let seed = homes::home_seed(0, 1, 2, 0);
    let s0 = homes::storey(seed, 0, 0);
    assert_eq!((s0.w, s0.y0, s0.y0 + s0.h), (HOME_W, 0.8, STOREY_H));
    for id in 1..10 {
        let s = homes::storey(seed, id, id);
        assert!(
            (s.y0 - id as f32 * STOREY_H).abs() < 1e-4,
            "storey {id} sits on the last"
        );
        assert!(s.w < HOME_W && s.w > HOME_W * 0.6, "narrower up the stack");
        // Its size is its own wherever it stands; only its floor moves.
        let low = homes::storey(seed, id, 0);
        assert_eq!((low.w, low.d, low.dx), (s.w, s.d, s.dx));
        assert_eq!(low.y0, 0.8);
    }
}

#[test]
fn a_new_home_has_a_storey_for_each_it_is_to_have() {
    let (g, c) = town(1);
    for b in &g.cities[c].buildings {
        assert_eq!(b.floors.len(), b.storeys as usize);
        let want: Vec<u8> = (0..b.storeys).collect();
        let got: Vec<u8> = b.floors.iter().map(|f| f.id).collect();
        assert_eq!(got, want, "numbered from the ground");
        let hp = if b.kind == Kind::Home {
            STOREY_HP
        } else {
            print::TEMPLE_HP
        };
        assert!(b.floors.iter().all(|f| f.hp == hp));
    }
}

#[test]
fn a_storey_giving_way_drops_the_ones_above_and_they_keep_their_looks() {
    let (mut g, c) = town(2);
    let b = home_on(&g, c, 1);
    before(&mut g, c, b, 30.);
    g.eye = g.p().pos() + v3(0., 8., 0.);
    assert_eq!(ids(&g, c, b), vec![0, 1, 2]);
    let h = g.cities[c].buildings[b].height();
    wreck::give_way(&mut g, c, b, 0, None);
    let bd = &g.cities[c].buildings[b];
    assert_eq!(
        ids(&g, c, b),
        vec![1, 2],
        "the two over it dropped, as they were"
    );
    assert_eq!((bd.storeys, bd.printed), (2, 2.));
    assert!(
        (bd.height() - (h - STOREY_H)).abs() < 1e-4,
        "a storey lower"
    );
    assert_eq!(bd.drop_t, 0., "it drops, and settles");
    assert_eq!(g.rubble.len(), RUBBLE, "four pieces of rubble");
    assert!(
        sfx_count(&g, "crunch") == 1 && thumps(&g).0 > 0,
        "felt and heard"
    );
    // Its storeys' boxes: the same sizes, a storey lower.
    let seed = wreck::seed(&g, c, b);
    let (s, _) = wreck::storey_at(&g, c, b, 0);
    let was = homes::storey(seed, 1, 1);
    assert_eq!((s.w, s.d, s.dx), (was.w, was.d, was.dx));
    assert_eq!(s.y0, 0.8);
}

#[test]
fn the_top_storey_falls_off_round_the_home_and_nothing_drops() {
    let (mut g, c) = town(3);
    let b = home_on(&g, c, 1);
    let from = g.cities[c].buildings[b].pos + v3(10., 5., 0.);
    assert!(wreck::hurt(&mut g, c, b, 2, STOREY_HP + 1., Some(from)));
    let bd = &g.cities[c].buildings[b];
    assert_eq!(ids(&g, c, b), vec![0, 1]);
    assert!(bd.drop_t > 1., "nothing above it to drop");
    // Its rubble falls, lands and lies, away from the blow.
    let pos = bd.pos;
    steps(&mut g, &input(), 240);
    assert_eq!(g.rubble.len(), RUBBLE);
    for p in &g.rubble {
        assert!(p.rest, "it lands and lies");
        assert!(
            (p.pos.y - g.ter.height(p.pos.x, p.pos.z)).abs() < 2.,
            "on the ground"
        );
    }
    let mid = g.rubble.iter().map(|p| p.pos.x).sum::<f32>() / g.rubble.len() as f32;
    assert!(mid < pos.x - 2., "away from the blow: {mid}");
}

#[test]
fn a_blow_short_of_its_hit_points_only_hurts_a_storey() {
    let (mut g, c) = town(4);
    let b = home_on(&g, c, 0);
    assert!(!wreck::hurt(&mut g, c, b, 1, STOREY_HP * 0.5, None));
    let bd = &g.cities[c].buildings[b];
    assert_eq!(bd.floors.len(), 3);
    assert_eq!(bd.floors[1].hp, STOREY_HP * 0.5);
    let out = bd.floors[1].holes.count_ones();
    assert_eq!(out as usize, g.rubble.len(), "only its plates");
    assert!(out > 0 && out < stompy_sim::bite::GONE);
}

#[test]
fn a_foot_from_the_air_flattens_a_home_whole() {
    let (mut g, c) = town(5);
    let b = home_on(&g, c, 1);
    let bd = &g.cities[c].buildings[b];
    let (pos, n) = (bd.pos, bd.floors.len());
    stand(&mut g, pos, 0.);
    let id = g.player;
    let m = &mut g.mechs[id];
    (m.y, m.vy, m.air) = (pos.y + 14., 0., true);
    steps(&mut g, &input(), 120);
    let bd = &g.cities[c].buildings[b];
    assert!(bd.floors.is_empty() && bd.printed == 0., "flattened whole");
    assert_eq!(g.rubble.len(), RUBBLE * n, "every storey to rubble");
    assert_eq!(sfx_count(&g, "crumple"), 1);
    assert!(!g.p().air, "it comes down onto the pad");
    // The plot is free for a storey again.
    let p = print::plan(&g, c, Kind::Home, pos).unwrap();
    assert_eq!(p, print::Plan::Storey { b });
}

/// Whether any of your planted feet is on a pad in `pads`.
fn on_a_pad(g: &Game, pads: &[Pad]) -> bool {
    let m = g.p();
    m.feet[..m.geo.n_legs].iter().any(|f| {
        !f.lifted
            && pads
                .iter()
                .any(|p| homes::circle_box(f.pos, 0.01, p.pos, p.yaw, p.hw, p.hd).is_some())
    })
}

#[test]
fn careful_it_steps_round_homes_and_breaks_nothing() {
    let (mut g, c) = town(6);
    let b = home_on(&g, c, 2);
    let n = storeys(&g, c);
    before(&mut g, c, b, 16.);
    let pads = wreck::pads(&g, g.p().pos(), 60.);
    let mut was_careful = false;
    for _ in 0..60 * 12 {
        update(&mut g, &walk(0.35), DT);
        was_careful |= g.p().careful;
        assert!(!on_a_pad(&g, &pads), "its feet land clear of the pads");
    }
    assert!(was_careful);
    assert_eq!(storeys(&g, c), n, "nothing broken");
    assert!(g.rubble.is_empty());
    let bd = &g.cities[c].buildings[b];
    let p = g.p().pos();
    assert!(
        homes::circle_box(p, 0.5, bd.pos, bd.yaw, HOME_W / 2., HOME_W / 2.).is_none(),
        "it didn't walk through the home"
    );
    // Head on into it, it slid round and walked on past it.
    let back = v3(bd.yaw.sin(), 0., bd.yaw.cos());
    assert!(
        (p - bd.pos).dot(back) < -2.,
        "past it, not stuck at its face"
    );
}

#[test]
fn careful_across_the_city_it_leaves_it_standing() {
    let (mut g, c) = town(7);
    let n = storeys(&g, c);
    let o = g.cities[c].pos;
    // In along a spoke's street and across, slowly.
    let a = print::spoke_a(1.);
    stand(&mut g, o + v3(a.sin(), 0., a.cos()) * 70., a + PI);
    for _ in 0..60 * 25 {
        update(&mut g, &walk(0.4), DT);
    }
    assert_eq!(storeys(&g, c), n, "nothing broken");
}

#[test]
fn fast_it_wades_through_breaking_storeys_with_a_hitch() {
    let (mut g, c) = town(8);
    let b = home_on(&g, c, 2);
    let n = g.cities[c].buildings[b].floors.len();
    before(&mut g, c, b, 22.);
    let (mut hitched, mut fast) = (false, false);
    for _ in 0..60 * 6 {
        update(&mut g, &walk(1.), DT);
        hitched |= g.p().hitch > 0.;
        fast |= !g.p().careful;
    }
    assert!(fast, "at full speed it isn't careful");
    let left = g.cities[c].buildings[b].floors.len();
    assert!(left < n, "storeys broken: {left} of {n} left");
    assert!(hitched, "each costs a hitch");
    assert!(g.rubble.len() >= RUBBLE * (n - left));
    assert!(sfx_count(&g, "crunch") > 0);
}

#[test]
fn the_same_wade_breaks_the_same_way() {
    let run = || {
        let (mut g, c) = town(9);
        let b = home_on(&g, c, 2);
        before(&mut g, c, b, 22.);
        steps(&mut g, &walk(1.), 60 * 5);
        let f: Vec<_> = g.cities[c]
            .buildings
            .iter()
            .map(|b| (b.floors.clone(), b.printed))
            .collect();
        (f, g.rubble.len(), g.p().pos())
    };
    assert_eq!(run(), run());
}

#[test]
fn the_temple_stops_a_demigod_and_isnt_hurt() {
    let (mut g, c) = town(10);
    let t = print::temple(&g, c).unwrap();
    let bd = &g.cities[c].buildings[t];
    let f = v3(bd.yaw.sin(), 0., bd.yaw.cos());
    let sanctum = bd.pos + f * print::SANCTUM_Z;
    // From behind it, at full speed, into its sanctum.
    stand(&mut g, sanctum - f * 20., f.x.atan2(f.z));
    steps(&mut g, &walk(1.), 60 * 6);
    let p = g.p().pos();
    assert!(
        hypot2(p.x - sanctum.x, p.z - sanctum.z) >= print::SANCTUM_R + g.p().radius() - 0.05,
        "stopped at it"
    );
    assert!(g.cities[c].buildings[t].floors[0].hp == print::TEMPLE_HP);
}

#[test]
fn the_wall_stops_a_demigod_but_its_great_gate_lets_it_through() {
    let (mut g, c) = town(11);
    stompy_sim::sprawl::lay(&mut g, c);
    g.cities[c].shacks.clear();
    let o = g.cities[c].pos;
    let r = stompy_sim::sprawl::WALL_R;
    // Into the wall between two gates.
    let a = print::spoke_a(1.5);
    stand(&mut g, o + v3(a.sin(), 0., a.cos()) * (r + 14.), a + PI);
    steps(&mut g, &walk(1.), 60 * 5);
    let p = g.p().pos();
    assert!(hypot2(p.x - o.x, p.z - o.z) > r, "stopped outside it");
    // In through the great gate, on the temple's spoke.
    let a = print::spoke_a((print::SPOKES / 2) as f32);
    stand(&mut g, o + v3(a.sin(), 0., a.cos()) * (r + 14.), a + PI);
    steps(&mut g, &walk(1.), 60 * 5);
    let p = g.p().pos();
    assert!(hypot2(p.x - o.x, p.z - o.z) < r - 3., "through the gate");
}

#[test]
fn a_shack_breaks_like_a_one_storey_home() {
    let (mut g, c) = town(12);
    stompy_sim::sprawl::lay(&mut g, c);
    let n = g.cities[c].shacks.len();
    let sh = g.cities[c].shacks[n / 2];
    let out = v3(sh.yaw.sin(), 0., sh.yaw.cos());
    stand(&mut g, sh.pos + out * 18., (-out.x).atan2(-out.z));
    steps(&mut g, &walk(1.), 60 * 5);
    assert!(g.cities[c].shacks.len() < n, "broken wading through");
    assert!(g.cities[c].shacks.iter().all(|s| s.seed != sh.seed));
    assert!(g.rubble.iter().any(|p| p.id == wreck::SHACK));
}

#[test]
fn a_careful_foot_lands_clear_of_a_pad() {
    let pads = [Pad {
        pos: v3(0., 0., 0.),
        yaw: 0.4,
        hw: PAD_W / 2.,
        hd: PAD_W / 2.,
    }];
    for (x, z) in [(0., 0.), (1., 2.), (-3.9, 0.), (3., -3.)] {
        let at = wreck::clear_of(&pads, v3(x, 0., z));
        let p = &pads[0];
        assert!(
            homes::circle_box(at, wreck::FOOT_CLEAR - 0.01, p.pos, p.yaw, p.hw, p.hd).is_none(),
            "({x}, {z}) moved off"
        );
    }
    let far = v3(9., 0., 0.);
    assert_eq!(wreck::clear_of(&pads, far), far, "a foot off it stays put");
}

#[test]
fn a_storey_is_twelve_plates_round_it() {
    use stompy_sim::homes::{home_seed, panel, panel_at, storey, PANELS};
    let s = storey(home_seed(0, 1, 2, 1), 2, 2);
    let mut across = [0.; 4];
    for p in 0..PANELS {
        let (c, out, w) = panel(&s, p);
        // Each plate's middle is its own, out on its side's face.
        assert_eq!(panel_at(&s, c), p, "plate {p}");
        assert_eq!(panel_at(&s, c + out * 0.5), p, "plate {p}, just outside");
        assert!((c.y - (s.y0 + s.h * 0.5)).abs() < 1e-4);
        across[p / 3] += w;
    }
    // Three a side, the whole side between them.
    assert!((across[0] - s.w).abs() < 1e-4 && (across[2] - s.w).abs() < 1e-4);
    assert!((across[1] - s.d).abs() < 1e-4 && (across[3] - s.d).abs() < 1e-4);
}

#[test]
fn a_hole_burns_then_smoulders() {
    use stompy_sim::game::PKind;
    let (mut g, c) = town(41);
    let b = home_on(&g, c, 1);
    let count = |g: &Game, k: PKind| g.parts.iter().filter(|p| p.kind == k).count();
    g.eye = g.cities[c].buildings[b].pos + v3(0., 10., 30.);
    g.parts.clear();
    // Whole, it sends nothing up.
    for _ in 0..120 {
        wreck::smoulder(&mut g, DT);
    }
    assert!(g.parts.is_empty(), "a whole home doesn't burn");
    // A plate knocked out of a burning storey: flames and smoke out of the hole.
    let f = &mut g.cities[c].buildings[b].floors[0];
    (f.holes, f.burn) = (1 << 1, 1.);
    for _ in 0..30 {
        wreck::smoulder(&mut g, DT);
        g.time += DT;
    }
    assert!(count(&g, PKind::Flame) > 0, "flames out of the hole");
    assert!(count(&g, PKind::Smoke) > 0, "smoke out of the hole");
    // Out of the hole: every flame starts near the home.
    let home = g.cities[c].buildings[b].pos;
    for p in &g.parts {
        assert!(
            hypot2(p.p.x - home.x, p.p.z - home.z) < HOME_W + 4.,
            "from the hole"
        );
    }
    // Its fire burns out; then it only smoulders.
    for _ in 0..120 {
        wreck::smoulder(&mut g, DT);
        g.time += DT;
    }
    assert_eq!(g.cities[c].buildings[b].floors[0].burn, 0.);
    g.parts.clear();
    for _ in 0..240 {
        wreck::smoulder(&mut g, DT);
        g.time += DT;
    }
    assert_eq!(count(&g, PKind::Flame), 0, "burnt out");
    assert!(count(&g, PKind::Smoke) > 0, "still smouldering");
    // Too far to see: nothing goes up.
    g.parts.clear();
    g.eye = home + v3(0., 10., wreck::SMOKE_FAR + 50.);
    for _ in 0..240 {
        wreck::smoulder(&mut g, DT);
        g.time += DT;
    }
    assert!(g.parts.is_empty(), "nothing far off");
}
