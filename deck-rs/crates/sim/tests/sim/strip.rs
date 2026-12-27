//! The surgeon's jobs in a strip (docs/specs/27-the-factory-city.md, *The strip*): gone through,
//! moved along, put elsewhere and cancelled, with the pad's own buttons.
use super::*;
use crate::works::factory;
use stompy_sim::layouts::{at, pipe};
use stompy_sim::print::{self, Kind};
use stompy_sim::strip::{tiles, Tile};
use stompy_sim::track::{self as tr, Job, Point};

fn jobs(g: &Game) -> Vec<Job> {
    g.cities[0].works.as_ref().unwrap().queue.clone()
}
/// A city with shops and a post waiting to be printed, and no metal, so nothing's begun.
fn line() -> (Game, Vec<Job>) {
    let mut g = factory(5);
    pipe(&mut g, &[(39., 16.), (26., 32.), (26., 60.)]);
    let w = g.cities[0].works.as_mut().unwrap();
    for k in 0..w.nodes.len() {
        w.nodes[k].laid = w.len_of(k);
    }
    w.queue.clear();
    for (kind, x, z) in [
        (Kind::Legs, 31., 38.),
        (Kind::Body, 31., 48.),
        (Kind::Guns, 21., 44.),
    ] {
        let p = print::plan(&g, 0, kind, at(&g, x, z)).unwrap();
        print::place(&mut g, 0, p);
    }
    g.cities[0].furnace.metal = 0.;
    let all = jobs(&g);
    assert_eq!(all.len(), 3);
    (g, all)
}
fn flick(g: &mut Game, by: i32) {
    let i = Input {
        flick: by,
        ..input()
    };
    steps(g, &i, 1);
    steps(g, &input(), 1);
}
/// A (or B) down for `n` frames, and let go.
fn button(g: &mut Game, b: bool, n: usize) {
    let i = |press: bool| Input {
        place: press && !b,
        place_held: !b,
        next_city: press && b,
        drop_held: b,
        ..input()
    };
    steps(g, &i(true), 1);
    steps(g, &i(false), n);
    steps(g, &input(), 1);
}
fn push_stick(g: &mut Game, n: usize) {
    let i = Input { thr: 1., ..input() };
    steps(g, &i, n);
}
fn picked(g: &Game) -> Option<Tile> {
    g.cities[0].surgeon.strip.map(|s| s.at)
}

#[test]
fn the_bumpers_go_along_it_and_the_cursor_goes_to_each() {
    let (mut g, all) = line();
    let stay = at(&g, 48., 13.);
    g.cities[0].works.as_mut().unwrap().stay = Some(stay);
    push_stick(&mut g, 60); // (off to nothing in particular)
    flick(&mut g, 1);
    for (k, &j) in all.iter().enumerate() {
        assert_eq!(picked(&g), Some(Tile::Job(j)), "{k}");
        steps(&mut g, &input(), 60);
        let (c, p) = (g.cities[0].surgeon.cursor, tr::job_at(&g, 0, j));
        assert!(hypot2(c.x - p.x, c.z - p.z) < 1., "the cursor's on it");
        assert_eq!(
            stompy_sim::city::on(&g, 0).map(|p| p.0),
            Some(tr::point_of(j))
        );
        flick(&mut g, 1);
    }
    assert_eq!(picked(&g), Some(Tile::Stay), "where it stays, last");
    flick(&mut g, 1);
    assert_eq!(picked(&g), Some(Tile::Stay), "and no further");
    assert_eq!(jobs(&g), all, "looking changes nothing");
    // B, and the stick, are out of it again.
    button(&mut g, true, 2);
    assert_eq!(picked(&g), None);
    flick(&mut g, -1);
    assert!(picked(&g).is_some());
    push_stick(&mut g, 2);
    assert_eq!(picked(&g), None);
}

#[test]
fn a_job_picked_up_moves_along_and_a_held_puts_it_first() {
    let (mut g, all) = line();
    push_stick(&mut g, 60);
    flick(&mut g, 1);
    button(&mut g, false, 2);
    assert!(g.cities[0].surgeon.strip.unwrap().held);
    flick(&mut g, 1);
    assert_eq!(jobs(&g), [all[1], all[0], all[2]]);
    flick(&mut g, 1);
    flick(&mut g, 1);
    assert_eq!(jobs(&g), [all[1], all[2], all[0]], "to the end");
    button(&mut g, false, 2); // put down
    flick(&mut g, -1);
    assert_eq!(picked(&g), Some(Tile::Job(all[2])));
    assert_eq!(jobs(&g), [all[1], all[2], all[0]], "going along only");
    button(&mut g, false, 40);
    assert_eq!(jobs(&g), [all[2], all[1], all[0]]);
    assert_eq!(picked(&g), Some(Tile::Job(all[2])), "still on it");
}

#[test]
fn holding_b_cancels_one_a_hold() {
    let (mut g, all) = line();
    let there = g.cities[0].buildings.iter();
    let there = there.filter(|b| b.storeys > 0).count();
    push_stick(&mut g, 60);
    flick(&mut g, 1);
    flick(&mut g, 1);
    button(&mut g, true, 100);
    assert_eq!(jobs(&g), [all[0], all[2]]);
    assert_eq!(picked(&g), Some(Tile::Job(all[2])), "on to the next");
    button(&mut g, true, 100);
    button(&mut g, true, 100);
    assert!(jobs(&g).is_empty() && picked(&g).is_none());
    // Nothing that was already standing went with them.
    steps(&mut g, &input(), 30);
    let now = g.cities[0].buildings.iter();
    assert_eq!(now.filter(|b| b.storeys > 0).count(), there - 3);
}

#[test]
fn one_not_begun_can_be_put_elsewhere_and_keeps_its_place() {
    let (mut g, all) = line();
    push_stick(&mut g, 60);
    let take = |g: &mut Game| {
        flick(g, 1);
        button(g, false, 2);
        steps(g, &input(), 60);
        push_stick(g, 2);
    };
    let was = tr::job_at(&g, 0, all[0]);
    take(&mut g);
    let s = &g.cities[0].surgeon;
    assert!(s.build && s.choice == Kind::Legs && s.strip.is_none());
    assert_eq!(jobs(&g), [all[1], all[2]]);
    // Put down over the way: first in the line still.
    let spot = |x: f32, z: f32| {
        let p = print::plan(&g, 0, Kind::Legs, at(&g, x, z))?;
        let p = print::plan_pos(&g, 0, p);
        (hypot2(p.x - was.x, p.z - was.z) > 5.).then_some(p)
    };
    let mut near =
        (0..60).filter_map(|k| spot(10. + (k % 6) as f32 * 6., 10. + (k / 6) as f32 * 5.));
    let to = near.next().expect("somewhere else");
    g.cities[0].surgeon.cursor = to;
    button(&mut g, false, 2);
    let now = jobs(&g);
    assert_eq!(now[1..], all[1..]);
    let Job::Build(b) = now[0] else { panic!() };
    let p = g.cities[0].buildings[b].pos;
    assert!(hypot2(p.x - to.x, p.z - to.z) < 0.5, "it's there");
    assert_eq!(picked(&g), Some(Tile::Job(now[0])));
    assert!(!g.cities[0].surgeon.build);
    // Taken up again and dropped: back where it was.
    button(&mut g, false, 2);
    push_stick(&mut g, 30);
    assert_eq!(jobs(&g).len(), 2);
    button(&mut g, true, 100);
    let back = jobs(&g);
    let Job::Build(b) = back[0] else { panic!() };
    let bd = &g.cities[0].buildings[b];
    assert!(back.len() == 3 && bd.kind == Kind::Legs);
    assert!(hypot2(bd.pos.x - p.x, bd.pos.z - p.z) < 0.1);
}

#[test]
fn the_picked_job_done_the_next_is_picked() {
    let (mut g, all) = line();
    push_stick(&mut g, 60);
    flick(&mut g, 1);
    g.cities[0].furnace.metal = 500.;
    let mut was = 0.;
    for _ in 0..60 * 90 {
        if jobs(&g).first() != Some(&all[0]) {
            break;
        }
        let k = tr::progress(&g, 0, all[0]);
        assert!(k >= was - 1e-4 && k <= 1., "it only grows: {was} {k}");
        was = k;
        steps(&mut g, &input(), 1);
    }
    assert!(was > 0.9, "done: {was}");
    steps(&mut g, &input(), 1);
    let first = tiles(g.cities[0].works.as_ref().unwrap())[0];
    assert_eq!(picked(&g), Some(first));
    assert!(matches!(
        stompy_sim::city::on(&g, 0),
        Some((Point::Building(_), _))
    ));
}
