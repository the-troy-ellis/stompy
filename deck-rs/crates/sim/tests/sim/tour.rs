//! The demo (docs/specs/23-demo.md): it can be played from start to end with the sticks and
//! buttons, it says what's next wherever you are, and losing your demigod never stops it.
use super::*;
use stompy_sim::tour::{self, Goal, Tip, RIVAL, YOURS};

fn demo(k: usize) -> Game {
    let mut g = Game::new(1);
    tour::start(&mut g, false);
    tour::jump(&mut g, k);
    g
}
fn goal(g: &Game) -> Goal {
    g.tour.as_ref().unwrap().goal
}
fn said_now(g: &Game) -> Tip {
    tour::tip(g).unwrap().0
}
/// What somebody doing what the line says does with the sticks and buttons this frame.
fn play(g: &Game) -> Input {
    let mut i = input();
    let Some((tip, at)) = tour::tip(g) else {
        return i;
    };
    let press = g.frame.is_multiple_of(40);
    match (tip, at) {
        (Tip::GoUp | Tip::Digger | Tip::Big | Tip::StepIn, _) => i.up = press,
        (Tip::Dig, Some(at)) => {
            // Curled, the buckets out, rolled at it.
            let d = g.digger.as_ref().unwrap();
            i.target = !d.ball && press;
            let to = at - d.pos;
            let off = wrap(to.x.atan2(to.z) - d.cam_yaw);
            (i.thr, i.turn) = (off.cos(), off.sin());
            i.energy = hypot2(to.x, to.z) < 14.;
            i.pitch = clamp(to.y * 0.4, -1., 1.);
        }
        (_, Some(at)) if g.seat == Seat::Mech => {
            let p = g.p();
            let e = g.eye;
            let foe = matches!(tip, Tip::Shoot | Tip::Punch | Tip::Guards);
            let up = if foe { 5. } else { 9. };
            let far = hypot2(at.x - p.x, at.z - p.z);
            i.twist_by = wrap((at.x - e.x).atan2(at.z - e.z) - p.view_yaw()) * 0.15;
            i.pitch_by = ((at.y + up - e.y).atan2(far) - p.pitch) * 0.15;
            i.jets = p.down.is_some() && (g.frame / 5).is_multiple_of(2);
            let near = match tip {
                Tip::Punch => 12.,
                Tip::Shoot | Tip::Guards => 70.,
                _ => 17.,
            };
            i.thr = if far > near { 1. } else { 0. };
            if foe {
                i.energy = g.time % 2. < 1.7 && p.heat < 75.;
                i.ballistic = far < 250. && p.heat < 80.;
                i.punch = g.punch_ready && g.frame.is_multiple_of(10);
            }
        }
        _ => {}
    }
    i
}
/// Plays on until goal `to`, or fails after `secs`. How long it took.
fn until(g: &mut Game, to: Goal, secs: usize) -> f32 {
    let t0 = g.time;
    for _ in 0..secs * 60 {
        if goal(g) >= to {
            return g.time - t0;
        }
        let i = play(g);
        update(g, &i, DT);
    }
    let (at, p) = (tour::tip(g), g.p().pos());
    let flame = g.cities[RIVAL].flame.heat;
    panic!(
        "stuck at {:?}: {at:?}, you {p:?} {:?}, their flame {flame}",
        goal(g),
        g.seat
    );
}

#[test]
fn the_demo_plays_from_start_to_end_with_the_sticks_and_buttons() {
    let mut g = demo(0);
    let mut took = vec![];
    for k in 1..Goal::ALL.len() {
        took.push(until(&mut g, Goal::ALL[k], 240));
        g.events.clear();
    }
    println!("each goal took {took:.0?} s");
    assert!(g.won && g.state == State::Over);
    assert_eq!(g.cities[RIVAL].team, 0);
    let all: f32 = took.iter().sum();
    assert!(
        all < 600.,
        "somebody quick is through it in ten minutes: {all}"
    );
    steps(&mut g, &input(), 60 * 9);
    assert!(g.state == State::Debrief, "and it ends");
}
#[test]
fn the_temple_waits_till_you_go_for_the_digger_and_finishes_once_the_ore_is_bare() {
    let mut g = demo(0);
    steps(&mut g, &input(), 60 * 60);
    assert!(g.cities[YOURS].made.is_empty(), "nothing yet");
    let mut g = demo(2);
    steps(&mut g, &input(), 60 * 120);
    assert!(g.cities[YOURS].made.is_empty(), "part of the way");
    let t = stompy_sim::print::temple(&g, YOURS).unwrap();
    assert!(g.cities[YOURS].buildings[t].making > 10.);
    assert_eq!(
        g.mechs.iter().filter(|m| m.team == 1).count(),
        2,
        "nor theirs"
    );
}
#[test]
fn it_says_how_to_get_back_from_the_wrong_body() {
    let mut g = demo(4);
    assert_eq!(said_now(&g), Tip::Ember);
    g.seat = Seat::Digger;
    assert_eq!(said_now(&g), Tip::GoUp);
    g.seat = Seat::Surgeon(YOURS);
    assert_eq!(said_now(&g), Tip::StepIn);
    let mut g = demo(2);
    assert_eq!(said_now(&g), Tip::GoUp);
    g.seat = Seat::Surgeon(YOURS);
    assert_eq!(said_now(&g), Tip::Digger);
}
#[test]
fn losing_every_demigod_at_any_goal_gets_you_another() {
    for k in [0, 1, 4, 5] {
        let mut g = demo(k);
        steps(&mut g, &input(), 30);
        for id in 0..g.mechs.len() {
            if g.mechs[id].team == 0 {
                stompy_sim::combat::destroy(&mut g, id, None);
            }
        }
        // Up at the surgeon, waiting, then into the new one.
        let mut waited = false;
        for _ in 0..60 * 150 {
            waited |= said_now(&g) == Tip::Wait && g.surgeon().is_some();
            let i = play(&g);
            update(&mut g, &i, DT);
            if g.seat == Seat::Mech && g.p().alive {
                break;
            }
        }
        assert!(waited, "goal {k}: it says to wait");
        assert!(g.seat == Seat::Mech && g.p().alive, "goal {k}: another one");
        assert!(g.state == State::Play);
    }
}
#[test]
fn the_guards_stand_till_youre_near_and_no_raid_comes() {
    let mut g = demo(0);
    steps(&mut g, &input(), 60 * 20);
    let guards = g.cities[RIVAL].made.clone();
    assert!(guards.iter().all(|&id| g.mechs[id].ai.still));
    assert!(g.raid_next.is_infinite());
    let mut g = demo(5);
    let i = Input { thr: 1., ..input() };
    steps(&mut g, &i, 60 * 3);
    let guards = g.cities[RIVAL].made.clone();
    assert!(guards.iter().all(|&id| !g.mechs[id].ai.still));
}
