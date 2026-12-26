//! The surgeon's cursor (docs/specs/26-the-cursor.md): quick, snapping to what it can pick, and
//! never waiting for the surgeon's head.
use super::*;
use crate::cities::{city_game, press, surgeon};
use stompy_sim::city::{self, Body, CURSOR_TOP, RANGE, REACH, SNAP};
use stompy_sim::print;

fn off(a: V3, b: V3) -> f32 {
    hypot2(a.x - b.x, a.z - b.z)
}
/// At your surgeon with one demigod of yours and no digger, that stays put `at` from the furnace.
fn one_at(seed: u32, at: V3) -> (Game, MechId) {
    let mut g = city_game(seed);
    let you = g.player;
    for id in (0..g.mechs.len()).filter(|&id| id != you) {
        (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
    }
    g.digger = None;
    g.raid_next = f32::INFINITY;
    put(&mut g, you, at);
    g.mechs[you].ai.still = true;
    (g, you)
}
fn put(g: &mut Game, id: MechId, at: V3) {
    let p = g.cities[0].pos + at;
    let y = g.ter.height(p.x, p.z);
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z, m.speed) = (p.x, y, p.z, 0.);
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
}
/// The cursor `at` from the furnace, the view facing +z.
fn aim(g: &mut Game, at: V3) {
    let p = g.cities[0].pos + at;
    city::point_at(g, 0, p);
    g.cities[0].surgeon.look = 0.;
}

#[test]
fn the_cursor_is_quick_and_doesnt_wait_for_the_head() {
    let (mut g, _) = one_at(5, v3(200., 0., 0.));
    aim(&mut g, v3(0., 0., -50.));
    steps(&mut g, &input(), 240);
    assert!(
        off(surgeon(&g).gaze, surgeon(&g).cursor) < 1.,
        "it looks there"
    );
    let top = lerp(CURSOR_TOP[0], CURSOR_TOP[1], surgeon(&g).zoom);
    let fwd = press(|i| i.thr = 1.);
    steps(&mut g, &fwd, 12);
    assert!(
        surgeon(&g).cv.len() > top * 0.9,
        "up to speed in a fifth of a second"
    );
    steps(&mut g, &fwd, 60);
    let s = surgeon(&g);
    assert!(
        s.cursor.z - s.base.z > 10.,
        "right across the city in a second or so"
    );
    assert!(off(s.gaze, s.cursor) > 15., "the head's still coming round");
    // Let go, it stops at once, and the head gets there after.
    let at = s.cursor;
    steps(&mut g, &input(), 15);
    assert!(off(surgeon(&g).cursor, at) < 4. && surgeon(&g).cv.len() < 0.5);
    steps(&mut g, &input(), 240);
    assert!(off(surgeon(&g).gaze, surgeon(&g).cursor) < 1.);
}
#[test]
fn a_light_push_is_slow_and_zoomed_in_is_slower() {
    let (mut g, _) = one_at(5, v3(200., 0., 0.));
    let mut pace = |zoom: f32, thr: f32| {
        aim(&mut g, v3(0., 0., -50.));
        g.cities[0].surgeon.zoom = zoom;
        steps(&mut g, &press(|i| i.thr = thr), 30);
        surgeon(&g).cv.len()
    };
    assert!(pace(1., 0.3) < pace(1., 1.) * 0.2);
    assert!(pace(0., 1.) < pace(1., 1.) * 0.5);
}
#[test]
fn it_snaps_to_a_demigod_and_stays_on_it_as_it_walks() {
    let (mut g, id) = one_at(7, v3(0., 0., -30.));
    // Let go near it, the cursor closes on it.
    aim(&mut g, v3(2., 0., -52.));
    g.cities[0].surgeon.on = None;
    let near = SNAP[0] * 0.8;
    while off(surgeon(&g).cursor, g.mechs[id].pos()) > near {
        steps(&mut g, &press(|i| i.thr = 0.5), 1);
    }
    assert_eq!(surgeon(&g).on, Some(Body::Mech(id)));
    assert!(sfx_count(&g, "pick") >= 1, "with a tick");
    steps(&mut g, &input(), 30);
    assert!(off(surgeon(&g).cursor, g.mechs[id].pos()) < 0.5);
    // It goes where the demigod goes.
    for k in 0..60 {
        put(&mut g, id, v3(k as f32 * 0.2, 0., -30.));
        steps(&mut g, &input(), 1);
    }
    steps(&mut g, &input(), 30);
    assert!(
        off(surgeon(&g).cursor, g.mechs[id].pos()) < 0.5,
        "still on it"
    );
    // A push takes it off again, and then it's free to rest on nothing.
    steps(&mut g, &press(|i| i.turn = 1.), 45);
    assert_eq!(surgeon(&g).on, None);
    let at = surgeon(&g).cursor;
    steps(&mut g, &input(), 60);
    assert!(off(surgeon(&g).cursor, at) < 4.);
    assert_eq!(city::snapped(&g, 0), None);
    // The nearest is still what you'd step into.
    assert_eq!(city::nearest_body(&g), Some(Body::Mech(id)));
}
#[test]
fn one_walking_by_doesnt_take_it() {
    let (mut g, id) = one_at(7, v3(0., 0., -30.));
    let other = new_mech(&mut g, Ch::Kestrel, 0, 0., 0., 0.).unwrap();
    g.mechs[other].ai.still = true;
    put(&mut g, other, v3(40., 0., -30.));
    aim(&mut g, v3(0., 0., -30.));
    assert_eq!(surgeon(&g).on, Some(Body::Mech(id)));
    g.cities[0].surgeon.cursor.x += 4.;
    put(&mut g, other, v3(5., 0., -30.));
    assert_eq!(city::nearest_body(&g), Some(Body::Mech(id)));
    // Gone, it lets go of it.
    (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
    steps(&mut g, &input(), 1);
    assert_eq!(surgeon(&g).on, None);
}
#[test]
fn it_goes_out_to_whatever_you_can_step_into_and_building_only_as_far_as_the_arms() {
    let (mut g, id) = one_at(9, v3(0., 0., RANGE - 10.));
    aim(&mut g, v3(0., 0., 30.));
    steps(&mut g, &press(|i| i.thr = 1.), 60 * 6);
    let base = g.cities[0].pos;
    assert!(off(surgeon(&g).cursor, base) <= RANGE + 0.01);
    assert_eq!(surgeon(&g).on, Some(Body::Mech(id)));
    let c = surgeon(&g).cursor;
    assert!((c.y - g.ter.height(c.x, c.z)).abs() < 0.01, "on the ground");
    g.cities[0].surgeon.build = true;
    steps(&mut g, &press(|i| i.thr = 1.), 30);
    assert!(off(surgeon(&g).cursor, base) <= REACH + 0.01);
    assert_eq!(surgeon(&g).on, None, "it's the plots it snaps to now");
}
#[test]
fn building_it_settles_on_the_plot_it_would_go_on() {
    let (mut g, _) = one_at(11, v3(200., 0., 0.));
    g.cities[0].surgeon.build = true;
    aim(&mut g, v3(0., 0., -20.));
    for push in [(0., 1.), (1., 0.), (-1., 0.4), (0., -1.)] {
        steps(&mut g, &press(|i| (i.turn, i.thr) = push), 25);
        steps(&mut g, &input(), 60);
        let s = surgeon(&g);
        let p = print::plan(&g, 0, s.choice, s.cursor).unwrap();
        let at = print::plan_pos(&g, 0, p);
        assert!(off(s.cursor, at) < 0.5, "on its plot");
        assert_eq!(city::snapped(&g, 0), Some(at));
    }
}
