//! The surgeon's wheel and the city at a glance (docs/specs/16-city-menus.md).
use super::*;
use crate::cities::{city_game, press, surgeon};
use crate::printing::take;
use stompy_sim::city;
use stompy_sim::print::{self, Build, Kind, Plan};
use stompy_sim::report::{self, Doing};
use stompy_sim::wheel::{self, Slice, SLICES};

fn slice_of(s: Slice) -> usize {
    SLICES.iter().position(|&k| k == s).unwrap()
}

#[test]
fn the_wheel_points_where_the_stick_leans_clockwise_from_the_top() {
    let n = SLICES.len();
    assert_eq!(wheel::slice_at(0., 1.), Some(0), "up: the first");
    assert_eq!(wheel::slice_at(0., 0.3), None, "not leaned enough");
    for k in 0..n {
        let a = k as f32 * std::f32::consts::TAU / n as f32;
        assert_eq!(wheel::slice_at(a.sin(), a.cos()), Some(k));
        // Off its middle by a little less than half a slice, still it.
        let b = a + 0.45 * std::f32::consts::TAU / n as f32;
        assert_eq!(wheel::slice_at(b.sin(), b.cos()), Some(k));
    }
}

#[test]
fn holding_the_wheel_the_left_stick_picks_and_nothing_else_moves() {
    let mut g = city_game(61);
    let look = surgeon(&g).look;
    let k = slice_of(Slice::Temple);
    let a = k as f32 * std::f32::consts::TAU / SLICES.len() as f32;
    let held = press(|i| {
        (i.wheel, i.px, i.py) = (true, a.sin(), a.cos());
        (i.turn, i.thr, i.twist) = (-a.sin(), a.cos(), -a.sin());
    });
    steps(&mut g, &press(|i| i.wheel = true), 60);
    let at = surgeon(&g).cursor;
    steps(&mut g, &held, 30);
    assert_eq!(surgeon(&g).cursor, at, "the cursor stayed put");
    assert!(surgeon(&g).wheel);
    assert_eq!(surgeon(&g).slice, k);
    assert_eq!(surgeon(&g).look, look, "the view stayed put");
    // Let go of the stick and it stays picked.
    steps(&mut g, &press(|i| i.wheel = true), 10);
    assert_eq!(surgeon(&g).slice, k);
    update(&mut g, &input(), DT);
    assert!(!surgeon(&g).wheel);
}

#[test]
fn letting_go_of_the_wheel_the_stick_moves_nothing_till_its_let_go() {
    let mut g = city_game(61);
    let lean = |wheel: bool| {
        press(|i| {
            (i.wheel, i.px, i.py) = (wheel, 0., 0.9); // HOME
            i.thr = 0.9;
        })
    };
    steps(&mut g, &press(|i| i.wheel = true), 60);
    steps(&mut g, &lean(true), 10);
    // (what it put in hand settles on its plot)
    steps(&mut g, &lean(false), 60);
    let s = surgeon(&g);
    assert!(!s.wheel && s.build);
    let at = s.cursor;
    let off = |g: &Game| {
        let p = surgeon(g).cursor;
        hypot2(p.x - at.x, p.z - at.z)
    };
    steps(&mut g, &lean(false), 60);
    assert!(off(&g) < 0.1, "still");
    steps(&mut g, &input(), 1);
    steps(&mut g, &lean(false), 30);
    assert!(off(&g) > 3., "now it goes: {}", off(&g));
}

#[test]
fn opened_on_the_move_the_wheel_waits_for_the_stick_to_point() {
    let mut g = city_game(61);
    let to = |px: f32, py: f32| {
        press(|i| (i.wheel, i.px, i.py, i.turn, i.thr) = (true, px, py, -px, py))
    };
    let was = surgeon(&g).slice;
    let down = wheel::slice_at(0., -1.).unwrap();
    assert_ne!(was, down);
    steps(&mut g, &to(0., -1.), 20);
    assert_eq!(surgeon(&g).slice, was, "as it was going: not pointing");
    steps(&mut g, &to(1., 0.), 2);
    assert_eq!(surgeon(&g).slice, wheel::slice_at(1., 0.).unwrap());
    steps(&mut g, &to(0., -1.), 2);
    assert_eq!(surgeon(&g).slice, down, "and back that way counts now");
}

#[test]
fn the_mouse_points_the_wheel_too() {
    let mut g = city_game(62);
    // The mouse to the right (twist_by goes negative that way): the slice right of the top.
    steps(
        &mut g,
        &press(|i| (i.wheel, i.twist_by) = (true, -0.05)),
        10,
    );
    let want = wheel::slice_at(1., 0.).unwrap();
    assert_eq!(surgeon(&g).slice, want);
}

#[test]
fn letting_go_puts_it_in_hand_a_places_and_b_drops_it() {
    let mut g = city_game(63);
    g.build = Build::Place;
    g.cities[0].furnace.metal = 100.;
    take(&mut g, slice_of(Slice::Home));
    assert!(surgeon(&g).build);
    assert_eq!(surgeon(&g).choice, Kind::Home);
    let n = g.cities[0].buildings.iter().map(|b| b.storeys).sum::<u8>();
    update(&mut g, &press(|i| i.place = true), DT);
    update(&mut g, &press(|i| i.place = true), DT);
    let m = g.cities[0].buildings.iter().map(|b| b.storeys).sum::<u8>();
    assert_eq!(m, n + 2, "it stays in hand: two placed");
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert!(!surgeon(&g).build);
    assert_eq!(
        g.seat,
        Seat::Surgeon(0),
        "B dropped it, didn't go to the next city"
    );
}

#[test]
fn a_slice_that_isnt_there_yet_does_nothing() {
    let mut g = city_game(64);
    g.build = Build::Place;
    let n = g.cities[0].buildings.len();
    for s in [Slice::Orders, Slice::Ember, Slice::Temple] {
        // (The city has its temple: no second one.)
        assert!(!s.live(&g, 0));
        take(&mut g, slice_of(s));
        assert!(!surgeon(&g).build);
    }
    assert_eq!(g.cities[0].buildings.len(), n);
}

#[test]
fn step_in_on_the_wheel_steps_into_the_demigod_nearest_the_cursor() {
    let mut g = city_game(65);
    let near = city::in_range(&g)[0];
    take(&mut g, slice_of(Slice::StepIn));
    assert_eq!((g.seat, g.player), (Seat::Mech, near));
}

#[test]
fn the_city_at_a_glance_says_what_each_building_is_doing_and_why_its_stuck() {
    let mut g = city_game(66);
    g.build = Build::Place;
    g.cities[0].furnace.metal = 100.;
    let at = print::plot_pos(&g, 0, 2, 2, 2);
    let p = print::plan(&g, 0, Kind::Home, at).unwrap();
    print::place(&mut g, 0, p);
    let b = g.cities[0].buildings.len() - 1;
    let doing = |g: &Game| {
        report::rows(g, 0)
            .into_iter()
            .find(|r| r.b == b)
            .map(|r| r.doing)
    };
    // Queued until an arm takes it (the same frame it's placed, nobody has), then printing.
    assert_eq!(doing(&g), Some(Doing::Queued));
    steps(&mut g, &input(), 60 * 4);
    assert!(
        matches!(doing(&g), Some(Doing::Printing(_))),
        "{:?}",
        doing(&g)
    );
    // With no metal, stuck, and first in the list.
    g.cities[0].furnace.metal = 0.;
    steps(&mut g, &input(), 30);
    assert_eq!(doing(&g), Some(Doing::NeedsMetal));
    assert!(doing(&g).unwrap().stuck());
    assert_eq!(report::rows(&g, 0)[0].doing, Doing::NeedsMetal);
    // A storey more on a finished home with metal: printing again.
    g.cities[0].furnace.metal = 100.;
    steps(&mut g, &input(), 60 * 12);
    print::place(&mut g, 0, Plan::Storey { b });
    steps(&mut g, &input(), 60 * 3);
    assert!(matches!(doing(&g), Some(Doing::Printing(_))));
}

#[test]
fn the_robots_by_job_add_up_to_the_city() {
    let mut g = city_game(67);
    steps(&mut g, &input(), 60 * 20);
    let j = report::jobs(&g, 0);
    let all = j.digging + j.carrying + j.tipping + j.idle;
    assert_eq!(all, stompy_sim::factory::people(&g, 0));
}

#[test]
fn the_furnace_counts_its_metal_a_minute() {
    let mut g = city_game(68);
    // A piece of 2 every second for two minutes: about 120 a minute.
    for k in 0..60 * 120 {
        if k % 60 == 0 {
            city::smelt(&mut g, 0, 2.);
        }
        city::step(&mut g, DT);
    }
    let r = g.cities[0].furnace.rate;
    assert!((r - 120.).abs() < 20., "{r}");
}
