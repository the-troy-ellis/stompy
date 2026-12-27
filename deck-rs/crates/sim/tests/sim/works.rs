//! The factory city (docs/specs/27-the-factory-city.md): pipes, shops, crews, posts, and how fast
//! demigods come out of three layouts.
use super::*;
use stompy_sim::layouts::{at, city, pipe, put, track};
use stompy_sim::print::{self, Kind};
use stompy_sim::track::{self as tr, Job, Point};
use stompy_sim::works::{self, Doing, Gone};

pub(crate) fn factory(seed: u32) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    let (b, t, w) = (Biome::Dusk, TimeOfDay::Dusk, Weather::Clear);
    start_free_play(&mut g, b, t, w, 0, seed, Ch::Kestrel, Diff::Normal, false);
    stompy_sim::state::factory_test(&mut g);
    // (nobody comes to break anything, but in the tests about that)
    g.cities[0].works.as_mut().unwrap().raid_next = f32::INFINITY;
    g
}
/// Runs it for `mins`, and says how often a demigod came out over the last half (s).
fn run(g: &mut Game, mins: f32) -> f32 {
    let from = g.time;
    while g.time - from < mins * 60. {
        update(g, &input(), DT);
        g.events.clear();
    }
    let t = &g.cities[0].works.as_ref().unwrap().made_at;
    let half: Vec<f32> = t
        .iter()
        .copied()
        .filter(|x| x - from > mins * 30.)
        .collect();
    if half.len() < 2 {
        return f32::INFINITY;
    }
    (half[half.len() - 1] - half[0]) / (half.len() - 1) as f32
}

fn plumbing(g: &Game) -> &works::Works {
    g.cities[0].works.as_ref().unwrap()
}

/// The sums in the spec, each within 15%, with nobody playing.
fn timed(shops: [usize; 3], homes: usize, posts: usize, far: bool) -> f32 {
    let mut g = factory(5);
    city(&mut g, shops, homes, posts, far);
    run(&mut g, 14.)
}
#[test]
fn one_shop_of_each_makes_a_demigod_every_two_minutes() {
    let t = timed([1, 1, 1], 1, 1, false);
    assert!((t - 120.).abs() < 18., "{t}");
}
#[test]
fn a_second_weapon_shop_halves_it() {
    let t = timed([1, 1, 2], 2, 2, false);
    assert!((t - 60.).abs() < 9., "{t}");
}
#[test]
fn eight_shops_make_one_every_half_minute_and_the_temple_goes_no_faster() {
    let near = timed([2, 2, 4], 4, 3, false);
    assert!((near - 30.).abs() < 4.5, "{near}");
}
#[test]
fn shops_further_from_the_temple_make_the_city_slower() {
    // With no robots to spare, how far they carry things is what counts: demigods made in all, as
    // few come out of any one run.
    let made = |far: bool| {
        std::thread::scope(|t| {
            let runs: Vec<_> = (5..8)
                .map(|seed| {
                    t.spawn(move || {
                        let mut g = factory(seed);
                        city(&mut g, [2, 2, 3], 0, 3, far);
                        run(&mut g, 14.);
                        plumbing(&g).made_at.len()
                    })
                })
                .collect();
            runs.into_iter().map(|r| r.join().unwrap()).sum::<usize>()
        })
    };
    let (near, far) = (made(false), made(true));
    assert!(far * 100 < near * 90, "{near} {far}");
}

#[test]
fn it_starts_with_robots_a_temple_and_a_pipe_with_homes_on_it() {
    let mut g = factory(3);
    steps(&mut g, &input(), 60);
    let n = |k: Kind| g.cities[0].buildings.iter().filter(|b| b.kind == k).count();
    assert_eq!((n(Kind::Temple), n(Kind::Home)), (1, 4));
    assert_eq!(stompy_sim::factory::people(&g, 0), 16);
    assert!(g.surgeon().is_some() && g.digger.is_some());
    for (b, bd) in g.cities[0].buildings.iter().enumerate() {
        if bd.kind == Kind::Home {
            assert!(plumbing(&g).feed[b].is_some(), "home {b} is on the pipe");
        }
    }
}

#[test]
fn short_of_metal_the_nearest_along_the_pipe_gets_it_first() {
    let mut g = factory(5);
    track(&mut g, &[(46., 34.), (44., 60.)]);
    pipe(&mut g, &[(39., 16.), (26., 32.), (26., 84.)]);
    let near = put(&mut g, Kind::Guns, 32., 46.);
    let far = put(&mut g, Kind::Guns, 32., 78.);
    g.cities[0].furnace.metal = 9.;
    steps(&mut g, &input(), 60 * 40);
    let made = |b: usize| {
        let bd = &g.cities[0].buildings[b];
        bd.out.len() as f32 + bd.making / 30.
    };
    let out = plumbing(&g).stock.iter().sum::<u32>() + plumbing(&g).hauls.len() as u32;
    assert!(
        made(near) + out as f32 >= 1.,
        "the near one made its weapon"
    );
    assert!(made(far) < 0.2, "{}", made(far));
}

#[test]
fn a_break_stops_whats_past_it_and_nothing_else_till_its_mended() {
    let mut g = factory(5);
    track(&mut g, &[(46., 34.), (44., 60.)]);
    pipe(&mut g, &[(39., 16.), (26., 32.), (26., 84.)]);
    let near = put(&mut g, Kind::Legs, 32., 46.);
    let far = put(&mut g, Kind::Legs, 32., 78.);
    steps(&mut g, &input(), 2);
    let fed = |g: &Game, b: usize| plumbing(g).feed[b].is_some();
    assert!(fed(&g, near) && fed(&g, far));
    // You run across it between them.
    let (x, z) = (g.cities[0].pos.x + 26., g.cities[0].pos.z + 62.);
    g.seat = Seat::Mech;
    let id = g.player;
    let y = g.ter.height(x, z);
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z) = (x, y, z);
    m.speed = m.max_speed;
    for f in m.feet.iter_mut() {
        (f.pos, f.lifted) = (v3(x, y, z), false);
    }
    stompy_sim::works::step(&mut g, 0, DT);
    assert!(fed(&g, near), "before the break");
    assert!(!fed(&g, far), "past it");
    assert_eq!(works::state_of(&g, 0, far), Doing::NoPipe);
    g.mechs[id].x += 150.;
    g.mechs[id].speed = 0.;
    for f in g.mechs[id].feet.iter_mut() {
        f.pos.x += 150.;
    }
    steps(&mut g, &input(), 60 * 30);
    assert!(!fed(&g, far), "it doesn't mend itself");
    let k = plumbing(&g).nodes.iter().position(|n| n.broken.is_some());
    tr::push(
        g.cities[0].works.as_mut().unwrap(),
        Job::MendPipe(k.unwrap()),
    );
    steps(&mut g, &input(), 60 * 40);
    assert!(fed(&g, far), "the surgeon came and mended it");
}

#[test]
fn careful_feet_dont_break_pipe() {
    let mut g = factory(5);
    let o = g.cities[0].pos;
    let id = g.player;
    let y = g.ter.height(o.x + 34., o.z);
    let m = &mut g.mechs[id];
    m.speed = m.max_speed * 0.3;
    for f in m.feet.iter_mut() {
        (f.pos, f.lifted) = (v3(o.x + 34., y, o.z), false);
    }
    stompy_sim::works::step(&mut g, 0, DT);
    assert!(plumbing(&g).nodes.iter().all(|n| n.broken.is_none()));
}

#[test]
fn pipe_is_laid_corner_by_corner_from_the_wheel_and_a_shop_snaps_to_it() {
    let mut g = factory(5);
    track(&mut g, &[(46., 34.), (44., 60.)]);
    let pick = |g: &mut Game, slice: usize| {
        let a = slice as f32 * std::f32::consts::TAU / wheel::WORKS.len() as f32;
        let i = Input {
            wheel: true,
            px: a.sin(),
            py: a.cos(),
            ..input()
        };
        let open = Input {
            wheel: true,
            ..input()
        };
        steps(g, &open, 1);
        steps(g, &i, 2);
        steps(g, &input(), 1);
    };
    use stompy_sim::wheel;
    let a = Input {
        place: true,
        ..input()
    };
    let point = |g: &mut Game, x: f32, z: f32| {
        let p = at(g, x, z);
        g.cities[0].surgeon.cursor = p;
    };
    pick(&mut g, 0);
    assert_eq!(g.cities[0].surgeon.tool, works::Tool::Pipe);
    let was = plumbing(&g).nodes.len();
    point(&mut g, 41., 1.);
    steps(&mut g, &a, 1);
    assert!(g.cities[0].surgeon.from.is_some(), "started");
    for (x, z) in [(39., 18.), (26., 34.), (26., 80.)] {
        point(&mut g, x, z);
        steps(&mut g, &a, 1);
    }
    assert_eq!(plumbing(&g).nodes.len(), was + 3);
    let back = Input {
        next_city: true,
        ..input()
    };
    steps(&mut g, &back, 1);
    assert!(g.cities[0].surgeon.build, "B stops the pipe there first");
    steps(&mut g, &back, 1);
    assert!(!g.cities[0].surgeon.build, "and then puts it away");
    // It runs out from its start, for its metal.
    let metal = g.cities[0].furnace.metal;
    steps(&mut g, &input(), 60 * 40);
    let k = plumbing(&g).nodes.len() - 1;
    assert!(plumbing(&g).reach(k).is_some(), "laid");
    assert!(g.cities[0].furnace.metal < metal - 5.);
    // A leg shop, beside it wherever along it you point.
    pick(&mut g, 3);
    assert_eq!(g.cities[0].surgeon.choice, Kind::Legs);
    let flick = Input {
        flick: 1,
        ..input()
    };
    steps(&mut g, &flick, 1);
    assert_eq!(g.cities[0].surgeon.choice, Kind::Body, "the bumpers flick");
    let flick = Input {
        flick: -1,
        ..input()
    };
    steps(&mut g, &flick, 1);
    point(&mut g, 34., 55.);
    steps(&mut g, &a, 1);
    let b = g.cities[0].buildings.last().unwrap();
    assert_eq!(b.kind, Kind::Legs);
    let off = b.pos.x - g.cities[0].pos.x - 26.;
    assert!((off - works::OFF).abs() < 0.2, "beside it: {off}");
    steps(&mut g, &input(), 60 * 40);
    let b = g.cities[0].buildings.last().unwrap();
    assert!(!b.waiting(), "printed, out where the arms reach");
}

#[test]
fn pipe_doesnt_go_through_buildings_or_past_its_reach() {
    let g = factory(5);
    let from = at(&g, 40., 0.);
    assert!(
        works::run_to(&g, 0, from, at(&g, 0., 90.)).is_none(),
        "the temple"
    );
    // Only as far as the surgeon could get to it.
    let far = works::run_to(&g, 0, from, at(&g, 300., 0.)).unwrap();
    let end = at(&g, 48., 13.);
    let off = hypot2(far.x - end.x, far.z - end.z);
    assert!(off <= tr::REACH && off > tr::REACH - 1.5, "{off}");
}

#[test]
fn removing_gives_all_the_metal_back() {
    let mut g = factory(5);
    g.crowd.bots.clear();
    track(&mut g, &[(46., 34.), (44., 60.)]);
    pipe(&mut g, &[(39., 16.), (26., 32.), (26., 84.)]);
    let b = put(&mut g, Kind::Body, 32., 46.);
    g.cities[0].furnace.metal = 100.;
    steps(&mut g, &input(), 60 * 20);
    // (homes with nobody in them make robots: not what's counted here)
    let held = |g: &Game| {
        let homes = g.cities[0]
            .buildings
            .iter()
            .filter(|b| b.kind == Kind::Home);
        g.cities[0].furnace.metal + homes.map(|b| b.tank).sum::<f32>()
    };
    let (was, bd) = (held(&g), &g.cities[0].buildings[b]);
    let due = 20. + bd.tank + 24. * bd.making / 60.;
    let at = bd.pos;
    let what = tr::removable(&g, 0, Point::Building(b)).unwrap();
    assert_eq!(what, Gone::Building(b));
    works::remove(&mut g, 0, what);
    assert!((held(&g) - was - due).abs() < 0.01);
    let end = plumbing(&g).nodes.len() - 1;
    let what = tr::removable(&g, 0, Point::Pipe(end)).unwrap();
    assert_eq!(what, Gone::Pipe(end), "an end of pipe");
    steps(&mut g, &input(), 60);
    assert!(
        print::plan(&g, 0, Kind::Body, at).is_some(),
        "room there again"
    );
}

#[test]
fn robots_walk_round_buildings_and_climb_over_pipe() {
    let mut g = factory(5);
    track(&mut g, &[(46., 34.), (44., 60.)]);
    pipe(&mut g, &[(39., 16.), (26., 32.), (26., 84.)]);
    for z in [46., 55., 64.] {
        put(&mut g, Kind::Guns, 32., z);
    }
    steps(&mut g, &input(), 2);
    let (a, b) = (at(&g, 44., 55.), at(&g, 20., 55.));
    let way = works::path(&g, 0, a, b);
    assert!(way.len() > 1, "round them");
    let p = at(&g, 26., 40.);
    assert!(plumbing(&g).climb(p) > 1. && plumbing(&g).climb(at(&g, 70., 60.)) == 0.);
}

#[test]
fn with_eight_about_the_oldest_marches_off_and_the_factory_goes_on() {
    let mut g = factory(5);
    let (team, need) = (g.p().team, works::set_of(Ch::Kestrel));
    assert_eq!(need, [2, 1, 1, 1, 1, 1], "two legs, a body, four weapons");
    let mut most = 0;
    for _ in 0..60 * 60 * 12 {
        // Parts for as many as it can bolt together.
        let w = g.cities[0].works.as_mut().unwrap();
        w.stock = need.iter().map(|n| n * 2).collect();
        update(&mut g, &input(), DT);
        g.events.clear();
        let up = g.mechs.iter().filter(|m| m.alive && m.team == team);
        most = most.max(up.count());
        // (they mind their own city: nothing mends itself)
        assert!(
            tr::broken(&g, 0).is_empty(),
            "broke their own pipe or track"
        );
        assert!(plumbing(&g).knocked <= 0., "ran into the surgeon");
    }
    let made = plumbing(&g).made_at.len();
    assert!(made > 20, "{made}");
    assert!(
        (9..=14).contains(&most),
        "{most}, with yours and those on the way out"
    );
    assert!(
        g.mechs.len() < 16,
        "their places used again: {}",
        g.mechs.len()
    );
    let t = works::every(&g, 0).unwrap();
    assert!((25. ..40.).contains(&t), "{t}");
}

/// From the start, with only the metal it brings in: a player who knows how gets to one a minute
/// within twelve.
#[test]
fn from_the_start_it_gets_to_one_a_minute_in_twelve() {
    enum Do {
        Pipe(&'static [(f32, f32)]),
        Track(&'static [(f32, f32)]),
        Put(Kind, f32, f32),
    }
    use Do::*;
    // What they lay and place, in order, a few ahead of the arms.
    let order = [
        Track(&[(86., -13.)]),
        Pipe(&[(105., -35.)]),
        Put(Kind::Post, 108., -32.),
        Track(&[(46., 34.), (44., 60.)]),
        Pipe(&[(39., 16.), (26., 32.), (26., 84.)]),
        Put(Kind::Legs, 31., 46.),
        Put(Kind::Body, 31., 55.),
        Put(Kind::Guns, 31., 64.),
        Track(&[(41., -14.)]),
        Put(Kind::Home, 50., -11.),
        Put(Kind::Home, 50., -1.),
        Put(Kind::Home, 60., -16.),
        Put(Kind::Post, 99., -41.),
        Put(Kind::Home, 60., -6.),
        Put(Kind::Guns, 31., 73.),
        Put(Kind::Home, 70., -21.),
        Put(Kind::Home, 70., -11.),
        Track(&[(41., -14.), (66., -46.), (72., -76.)]),
        Pipe(&[(56., -50.), (70., -105.)]),
        Put(Kind::Post, 74., -102.),
        Put(Kind::Home, 50., -11.),
        Put(Kind::Home, 50., -1.),
        Put(Kind::Home, 60., -16.),
        Put(Kind::Home, 60., -6.),
    ];
    let mut g = factory(5);
    let mut next = order.iter().peekable();
    let mut then = 0.;
    while g.time < 60. * 16. {
        // (a second or two to point at each)
        if g.time > then {
            // (a couple waiting for the arms at most: metal needn't be there yet)
            let waiting = plumbing(&g).queue.len();
            if waiting < 3 && next.peek().is_some() {
                match next.next().unwrap() {
                    Pipe(to) => {
                        let first = at(&g, to[0].0, to[0].1);
                        let mut start = works::start_at(&g, 0, first).unwrap();
                        for &(x, z) in *to {
                            let p = at(&g, x, z);
                            let end = works::run_to(&g, 0, start.2, p)
                                .unwrap_or_else(|| panic!("no pipe to {x} {z}"));
                            let k = works::lay(&mut g, 0, start, end);
                            start = (k, plumbing(&g).len_of(k), end);
                        }
                    }
                    Track(to) => {
                        let first = at(&g, to[0].0, to[0].1);
                        let mut start = tr::start_at(&g, 0, first).unwrap();
                        for &(x, z) in *to {
                            let p = at(&g, x, z);
                            if hypot2(p.x - start.2.x, p.z - start.2.z) < 1. {
                                continue; // (there already: on from it)
                            }
                            let end = tr::run_to(&g, 0, start.2, p)
                                .unwrap_or_else(|| panic!("no track to {x} {z}"));
                            tr::lay(&mut g, 0, start, end);
                            start = tr::start_at(&g, 0, end).unwrap();
                        }
                    }
                    Put(kind, x, z) => {
                        let p = print::plan(&g, 0, *kind, at(&g, *x, *z))
                            .unwrap_or_else(|| panic!("no place {x} {z}"));
                        print::place(&mut g, 0, p);
                    }
                }
                then = g.time + 4.;
            }
        }
        update(&mut g, &input(), DT);
        g.events.clear();
    }
    assert!(next.peek().is_none(), "all placed");
    let made = &plumbing(&g).made_at;
    let from: Vec<f32> = made.iter().copied().filter(|&t| t > 60. * 12.).collect();
    let every = (from[from.len() - 1] - from[0]) / (from.len() - 1) as f32;
    assert!(every < 66., "one every {every}: {made:?}");
}
