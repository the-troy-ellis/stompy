//! The surgeon on its track (docs/specs/27-the-factory-city.md): it rolls to what you queue, in
//! your order, mends nothing else, and gets there whatever is broken.
use super::*;
use crate::works::factory;
use stompy_sim::layouts::{at, city, pipe, track};
use stompy_sim::print::Kind;
use stompy_sim::track::{self as tr, At, Job, Point, Spot};
use stompy_sim::works::Works;

fn w(g: &Game) -> &Works {
    g.cities[0].works.as_ref().unwrap()
}
fn wm(g: &mut Game) -> &mut Works {
    g.cities[0].works.as_mut().unwrap()
}
/// Run `k` of pipe broken `t` along it.
fn leak(g: &mut Game, k: usize, t: f32) -> Job {
    let now = g.time;
    let n = &mut wm(g).nodes[k];
    (n.broken, n.broke_at, n.mend) = (Some(t), now, 0.);
    Job::MendPipe(k)
}
fn tear(g: &mut Game, k: usize, t: f32) -> Job {
    let now = g.time;
    let r = &mut wm(g).track.runs[k];
    (r.broken, r.broke_at, r.mend) = (Some(t), now, 0.);
    Job::MendTrack(k)
}
/// Pipe broken where it's nearest (`x`, `z`).
fn leak_at(g: &mut Game, x: f32, z: f32) -> Job {
    let (k, t, _) = w(g).pipe_near(at(g, x, z), 30.).unwrap();
    leak(g, k, t)
}
/// Runs it till the queue's empty: how long that took (s).
fn clear(g: &mut Game, most: f32) -> f32 {
    let from = g.time;
    while !w(g).queue.is_empty() && g.time - from < most {
        update(g, &input(), DT);
        g.events.clear();
    }
    g.time - from
}
fn queue(g: &mut Game, all: &[Job]) {
    for &j in all {
        tr::push(wm(g), j);
    }
}

#[test]
fn it_rolls_to_a_job_and_no_further_than_it_must() {
    let mut g = factory(5);
    track(&mut g, &[(86., -13.)]);
    pipe(&mut g, &[(105., -35.)]);
    let was = g.cities[0].surgeon.base;
    let j = leak_at(&mut g, 95., -30.);
    queue(&mut g, &[j]);
    steps(&mut g, &input(), 60);
    assert_eq!(tr::doing(&g, 0), At::Rolling);
    let now = g.cities[0].surgeon.base;
    let v = hypot2(now.x - was.x, now.z - was.z);
    assert!((v - tr::ROLL).abs() < 0.3, "{v}");
    assert!(clear(&mut g, 60.) < 50.);
    let b = g.cities[0].surgeon.base;
    let off = hypot2(b.x - tr::job_at(&g, 0, j).x, b.z);
    assert!(off < tr::REACH + 60., "{off}");
    assert!(tr::broken(&g, 0).iter().all(|b| *b != j));
    steps(&mut g, &input(), 30);
    assert_eq!(tr::doing(&g, 0), At::Idle);
}

#[test]
fn nothing_is_mended_that_wasnt_queued() {
    let mut g = factory(5);
    city(&mut g, [1, 1, 1], 1, 1, false);
    leak(&mut g, 1, 20.);
    tear(&mut g, 0, 25.);
    let b = g.cities[0].buildings.len() - 1;
    stompy_sim::wreck::hurt(&mut g, 0, b, 0, 1e3, None);
    assert!(g.cities[0].buildings[b].lost > 0);
    steps(&mut g, &input(), 60 * 60);
    assert_eq!(tr::broken(&g, 0).len(), 3);
    queue(&mut g, &[Job::Build(b)]);
    clear(&mut g, 200.);
    assert_eq!(g.cities[0].buildings[b].lost, 0, "its storey is back");
    // (the track was in its way or it wasn't; the pipe never is)
    assert!(w(&g).nodes[1].broken.is_some());
}

#[test]
fn staying_it_mends_what_breaks_round_there_and_comes_back_to_it() {
    let mut g = factory(5);
    city(&mut g, [1, 1, 1], 1, 1, false);
    let stay = at(&g, 45., 50.);
    let (_, p, _) = w(&g).track.near(stay).unwrap();
    wm(&mut g).stay = Some(p);
    let near = leak_at(&mut g, 26., 55.); // up by the shops
    let far = leak_at(&mut g, 100., -32.); // out at the ore
    steps(&mut g, &input(), 60 * 50);
    let hurt = |g: &Game, j: Job| tr::broken(g, 0).contains(&j);
    assert!(!hurt(&g, near));
    assert!(hurt(&g, far), "out of its ring");
    assert_eq!(tr::doing(&g, 0), At::Staying);
    let home = |g: &Game| {
        let b = g.cities[0].surgeon.base;
        hypot2(b.x - p.x, b.z - p.z)
    };
    assert!(home(&g) < 1.);
    queue(&mut g, &[far]);
    clear(&mut g, 120.);
    assert!(!hurt(&g, far) && home(&g) > 5.);
    steps(&mut g, &input(), 60 * 50);
    assert!(home(&g) < 1., "back by itself");
}

#[test]
fn whatever_track_is_broken_it_gets_to_its_job() {
    // A loop, and a spur off it.
    let looped = || {
        let mut g = factory(5);
        track(&mut g, &[(86., -13.), (88., 30.), (46., 34.), (48., 13.)]);
        pipe(&mut g, &[(105., -35.)]);
        g
    };
    let runs: Vec<usize> = w(&looped()).track.runs().map(|r| r.0).collect();
    assert!(runs.len() >= 5);
    std::thread::scope(|s| {
        for &k in &runs {
            let (looped, w) = (&looped, &w);
            s.spawn(move || {
                let mut g = looped();
                let half = w(&g).track.len_of(k) / 2.;
                tear(&mut g, k, half);
                let j = leak_at(&mut g, 100., -32.);
                queue(&mut g, &[j]);
                clear(&mut g, 90.);
                assert!(tr::broken(&g, 0).iter().all(|b| *b != j), "run {k} broken");
            });
        }
        // And all of them.
        s.spawn(|| {
            let mut g = looped();
            for k in w(&g).track.runs().map(|r| r.0).collect::<Vec<_>>() {
                let half = w(&g).track.len_of(k) / 2.;
                tear(&mut g, k, half);
            }
            let j = leak_at(&mut g, 100., -32.);
            queue(&mut g, &[j]);
            clear(&mut g, 120.);
            assert!(tr::broken(&g, 0).iter().all(|b| *b != j), "all broken");
        });
    });
}

#[test]
fn it_goes_the_short_way_round_a_loop() {
    let mut g = factory(5);
    track(&mut g, &[(86., -13.), (88., 30.), (46., 34.), (48., 13.)]);
    let t = &w(&g).track;
    let to = t.near(at(&g, 60., 32.)).unwrap().0;
    let from = Spot { run: 0, t: 38. };
    let way = t.way(from, to).unwrap();
    assert!(way.far < 45., "{}", way.far);
    // Broken there, a gap counts for more, and the way is still the shorter of the two.
    let k = way.legs[1].0;
    tear(&mut g, k, 5.);
    let way = w(&g).track.way(from, to).unwrap();
    assert!(way.far > 45. && way.far < 70., "{}", way.far);
}

/// The same breaks (three pipes) in a city close round its track and in one spread out.
#[test]
fn a_compact_city_and_a_good_order_are_mended_sooner() {
    // By the first pipe, half way out, and at the far end.
    let shut = |breaks: &[(f32, f32)]| {
        let mut g = factory(5);
        track(&mut g, &[(46., 34.), (44., 114.)]);
        pipe(&mut g, &[(39., 16.), (26., 32.), (26., 84.), (26., 135.)]);
        let jobs: Vec<Job> = breaks.iter().map(|&(x, z)| leak_at(&mut g, x, z)).collect();
        queue(&mut g, &jobs);
        clear(&mut g, 300.)
    };
    let close = shut(&[(20., 0.), (32., 0.), (39., 8.)]);
    let spread = shut(&[(20., 0.), (26., 70.), (26., 130.)]);
    let bad = shut(&[(26., 130.), (20., 0.), (26., 70.)]);
    assert!(close + 10. < spread, "{close} {spread}");
    assert!(spread + 10. < bad, "{spread} {bad}");
}

#[test]
fn short_of_metal_it_waits_at_the_job_and_doesnt_skip() {
    let mut g = factory(5);
    g.crowd.bots.clear();
    let a = put_waiting(&mut g, 36., 5.);
    g.cities[0].furnace.metal = 0.;
    // (the homes want metal too, for robots: what's queued comes first)
    let j = leak(&mut g, 1, 20.);
    queue(&mut g, &[j]);
    steps(&mut g, &input(), 60 * 6);
    assert_eq!(tr::doing(&g, 0), At::Dry(Job::Build(a)));
    g.cities[0].furnace.metal = 200.;
    steps(&mut g, &input(), 60 * 30);
    assert!(!g.cities[0].buildings[a].waiting());
}
fn put_waiting(g: &mut Game, x: f32, z: f32) -> usize {
    let p = stompy_sim::print::plan(g, 0, Kind::Post, at(g, x, z)).unwrap();
    stompy_sim::print::place(g, 0, p);
    g.cities[0].buildings.len() - 1
}

#[test]
fn a_queues_takes_off_and_puts_first_and_holding_b_takes_away() {
    let mut g = factory(5);
    pipe(&mut g, &[(39., 16.), (26., 32.)]);
    g.cities[0].furnace.metal = 0.; // (so nothing gets done meanwhile)
    let tap = |g: &mut Game, x: f32, z: f32, hold: usize| {
        let p = at(g, x, z);
        let s = &mut g.cities[0].surgeon;
        (s.cursor, s.on) = (p, None);
        let mut i = Input {
            place: true,
            place_held: true,
            ..input()
        };
        steps(g, &i, 1);
        i.place = false;
        steps(g, &i, hold);
        steps(g, &input(), 2);
    };
    let homes: Vec<usize> = (0..g.cities[0].buildings.len())
        .filter(|&b| g.cities[0].buildings[b].kind == Kind::Home)
        .collect();
    for &b in &homes[..2] {
        g.cities[0].buildings[b].lost = 1;
    }
    let off = |g: &Game, b: usize| {
        let (p, o) = (g.cities[0].buildings[b].pos, g.cities[0].pos);
        (p.x - o.x, p.z - o.z)
    };
    let (p, q) = (off(&g, homes[0]), off(&g, homes[1]));
    tap(&mut g, p.0, p.1, 1);
    tap(&mut g, q.0, q.1, 1);
    let jobs = [Job::Build(homes[0]), Job::Build(homes[1])];
    assert_eq!(w(&g).queue, jobs);
    tap(&mut g, q.0, q.1, 40);
    assert_eq!(w(&g).queue, [jobs[1], jobs[0]], "held: first");
    tap(&mut g, q.0, q.1, 1);
    assert_eq!(w(&g).queue, [jobs[0]], "again: off");
    // B held on a home: gone, for all its metal.
    let b = homes[3];
    let p = off(&g, b);
    let at = at(&g, p.0, p.1);
    let s = &mut g.cities[0].surgeon;
    (s.cursor, s.on) = (at, None);
    let i = Input {
        drop_held: true,
        ..input()
    };
    steps(&mut g, &i, 20);
    assert!(g.cities[0].buildings[b].storeys > 0, "not yet");
    steps(&mut g, &i, 40);
    assert_eq!(g.cities[0].buildings[b].storeys, 0);
}

#[test]
fn what_hadnt_begun_goes_when_its_taken_off_and_whats_laid_stays() {
    let mut g = factory(5);
    let start = tr::start_at(&g, 0, at(&g, 48., 13.)).unwrap();
    let to = tr::run_to(&g, 0, start.2, at(&g, 86., -13.)).unwrap();
    let k = tr::lay(&mut g, 0, start, to);
    // Another on from its end, and a pipe out there.
    let on = tr::start_at(&g, 0, to).unwrap();
    let far = tr::run_to(&g, 0, on.2, at(&g, 78., -30.)).unwrap();
    let k2 = tr::lay(&mut g, 0, on, far);
    assert_eq!(w(&g).queue, [Job::Track(k), Job::Track(k2)]);
    tr::take_off(&mut g, 0, Job::Track(k));
    let t = &w(&g).track;
    assert!(t.runs[k].gone && t.runs[k2].gone && w(&g).queue.is_empty());
    // Part laid: that much stays, and still joins on.
    let k = tr::lay(&mut g, 0, start, to);
    steps(&mut g, &input(), 60 * 4);
    let laid = w(&g).track.runs[k].laid;
    assert!(laid > 5. && laid < 45., "{laid}");
    tr::take_off(&mut g, 0, Job::Track(k));
    let t = &w(&g).track;
    assert!(!t.runs[k].gone && t.done(k));
    let end = Spot { run: k, t: laid };
    assert!(t.way(w(&g).spot, end).is_some());
}

#[test]
fn track_is_taken_up_only_where_the_rest_does_without_it() {
    let mut g = factory(5);
    track(&mut g, &[(86., -13.), (88., 30.)]);
    let gone = |g: &Game, k: usize| tr::removable(g, 0, Point::Track(k)).is_some();
    assert_eq!(
        [gone(&g, 0), gone(&g, 1), gone(&g, 2)],
        [false, false, true],
        "the one it's on, the one between, the end"
    );
    track(&mut g, &[(66., 32.), (48., 13.)]);
    assert!(gone(&g, 1), "a loop does without any one of it");
}

#[test]
fn nothing_goes_further_from_track_than_it_reaches() {
    let g = factory(5);
    let out = at(&g, 105., -35.);
    let short = |g: &Game| {
        let p = stompy_sim::works::run_to(g, 0, at(g, 40., 0.), out).unwrap();
        hypot2(out.x - p.x, out.z - p.z)
    };
    assert!(short(&g) > 20., "pipe past the end of the track");
    let mut g = g;
    let start = tr::start_at(&g, 0, at(&g, 48., 13.)).unwrap();
    let to = tr::run_to(&g, 0, start.2, at(&g, 86., -13.)).unwrap();
    tr::lay(&mut g, 0, start, to);
    assert!(short(&g) < 0.1, "track that's queued counts");
}

/// The player at `p`, going at `pace` of its best.
fn put_me(g: &mut Game, p: V3, pace: f32) {
    let m = &mut g.mechs[g.player];
    (m.x, m.y, m.z, m.air) = (p.x, g.ter.height(p.x, p.z), p.z, false);
    m.speed = m.max_speed * pace;
}
/// The leg nearest `p`: its run, how far along, and where.
fn leg_near(g: &Game, p: V3) -> (usize, f32, V3) {
    let by = |a: &(usize, f32, V3)| hypot2(a.2.x - p.x, a.2.z - p.z);
    let legs = w(g).legs().into_iter();
    legs.min_by(|a, b| by(a).total_cmp(&by(b))).unwrap()
}

#[test]
fn a_leg_knocked_out_by_it_knocks_it_out_for_a_while_and_then_it_goes_on() {
    let mut g = factory(5);
    let j = leak(&mut g, 1, 20.);
    let leg = leg_near(&g, g.cities[0].surgeon.base);
    put_me(&mut g, leg.2 + v3(1., 0., 0.), 1.);
    stompy_sim::works::step(&mut g, 0, DT);
    assert_eq!(w(&g).track.runs[leg.0].broken, Some(leg.1));
    tr::step(&mut g, 0, DT);
    assert!(matches!(tr::doing(&g, 0), At::Out(_)));
    queue(&mut g, &[j]);
    put_me(&mut g, leg.2 + v3(100., 0., 0.), 0.);
    steps(&mut g, &input(), 60 * 20);
    assert!(w(&g).nodes[1].broken.is_some(), "its arms hang");
    steps(&mut g, &input(), 60 * 35);
    assert!(w(&g).nodes[1].broken.is_none());
}

#[test]
fn demigods_go_under_the_beam_and_only_a_leg_breaks_it() {
    let mut g = factory(5);
    city(&mut g, [2, 2, 4], 4, 3, false);
    let legs = w(&g).legs();
    // Flat out, midway between two legs of a run: nothing.
    let two = legs.windows(2).find(|l| l[0].0 == l[1].0).unwrap();
    let mid = (two[0].2 + two[1].2) * 0.5;
    let (k, at) = (two[0].0, two[0].2);
    put_me(&mut g, mid, 1.);
    stompy_sim::works::step(&mut g, 0, DT);
    assert!(w(&g).track.runs[k].broken.is_none());
    // Carefully, at a leg: it's in the way, and stands.
    put_me(&mut g, at + v3(0.5, 0., 0.), 0.1);
    stompy_sim::works::step(&mut g, 0, DT);
    assert!(w(&g).track.runs[k].broken.is_none());
    assert!(stompy_sim::city::posts(&g, 0)
        .iter()
        .any(|p| (p.0 - at).len() < 0.01));
    // Flat out, at a leg: that's out, and it's not in the way any more.
    put_me(&mut g, at + v3(0.5, 0., 0.), 1.);
    stompy_sim::works::step(&mut g, 0, DT);
    assert!(w(&g).track.runs[k].broken.is_some());
    assert!(!w(&g).legs().iter().any(|l| (l.2 - at).len() < 0.01));
}

#[test]
fn legs_stand_clear_of_pipe_and_the_beam_clear_of_heads() {
    let mut g = factory(5);
    city(&mut g, [2, 2, 4], 4, 3, true);
    for (k, t, p) in w(&g).legs() {
        let near = w(&g).pipe_near(p, 1.5);
        assert!(near.is_none(), "run {k} at {t}: a leg on pipe");
    }
    for (k, ..) in w(&g).track.runs() {
        for i in 0..=w(&g).track.len_of(k) as usize {
            let s = tr::Spot {
                run: k,
                t: i as f32,
            };
            let p = w(&g).track.high(&g.ter, s);
            // (its underside 1.5 m down; BARRY is 7.9 m tall)
            let clear = p.y - 1.5 - g.ter.height(p.x, p.z);
            assert!(clear > 7.9, "run {k} at {i}: {clear}");
        }
    }
}

#[test]
fn raiders_come_break_a_few_things_and_go() {
    let mut g = factory(5);
    city(&mut g, [1, 1, 1], 1, 1, false);
    // (you well out of it)
    let id = g.player;
    let p = at(&g, -200., 200.);
    (g.mechs[id].x, g.mechs[id].z) = (p.x, p.z);
    g.mechs[id].ai.still = true;
    wm(&mut g).raid_next = g.time + 1.;
    let mut most = 0;
    let mut came = false;
    for _ in 0..60 * 100 {
        update(&mut g, &input(), DT);
        g.events.clear();
        came |= !w(&g).raiders.is_empty();
        most = most.max(tr::broken(&g, 0).len());
    }
    assert!(came);
    assert!((2..=8).contains(&most), "{most} broken");
    assert!(w(&g).raiders.is_empty(), "off home, or fallen");
}

#[test]
fn a_fallen_one_is_cut_up_for_its_metal() {
    let mut g = factory(5);
    let p = at(&g, 40., 30.);
    let id = stompy_sim::state::new_mech(&mut g, Ch::Jackal, 1, p.x, p.z, 0.).unwrap();
    g.mechs[id].ai.still = true;
    steps(&mut g, &input(), 5);
    let m = &mut g.mechs[id];
    m.hp[Sec::T.i()] = 0.1;
    let mid = m.pos() + v3(0., 5., 0.);
    for _ in 0..40 {
        stompy_sim::combat::damage(&mut g, id, mid, 50., None, false, false);
    }
    steps(&mut g, &input(), 60 * 12);
    assert_eq!(g.wrecks.len(), 1);
    let (n, was) = (g.wrecks[0].id, g.cities[0].furnace.fed);
    steps(&mut g, &input(), 60 * 5);
    assert_eq!(g.wrecks.len(), 1, "nobody touches it till you say");
    queue(&mut g, &[Job::Cut(n)]);
    steps(&mut g, &input(), 60 * 90);
    assert!(g.wrecks.is_empty());
    assert!(g.cities[0].furnace.fed > was + 8., "carried home");
}
