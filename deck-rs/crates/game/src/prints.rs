//! What each page printed at the end of a battle looks like (docs/specs/28-printed-in-dots.md):
//! your biggest deed, as the city printing it feels about you. `plan` is the layout, worked out
//! with nothing drawn (so it's tested); `Making` poses the models, reads them back and inks them.
use crate::dots::*;
use crate::gl::Gl;
use crate::models::{BOT_CHEER, CULTIST_SHAPES};
use crate::scene::{Cam, Scene};
use stompy_sim::data::names::{print_line, PRINT_SEEN};
use stompy_sim::data::*;
use stompy_sim::deeds::{Deed, Feeling};
use stompy_sim::math::*;
use stompy_sim::state::*;
use stompy_sim::update::update;
use stompy_sim::*;

/// What to print.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub deed: Deed,
    pub feeling: Feeling,
    pub you: Ch,
    pub foe: Option<Ch>,
}

/// How a demigod stands, and from where it's seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    /// Mid stride, coming, from low down.
    Stride,
    /// Right over you.
    Loom,
    /// Side on, facing right (you) or left (a foe), its face a little our way.
    Side,
    /// Side on, its punch landing.
    Punch,
    /// Side on, thrown back off its feet.
    Reel,
    /// On its back.
    Laid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BotPose {
    Cheer,
    Look,
    Cower,
    Away,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    You(Pose),
    Foe(Pose),
    Bot(usize, BotPose),
}
/// A figure in the picture: its box is `x0` to `x1`, `h` dots up from row `foot`. It's no taller
/// and no wider, and stands in the middle; `over`: too big for the page, off its top and right.
#[derive(Clone, Copy, Debug)]
struct Put {
    who: Who,
    x0: i32,
    x1: i32,
    foot: i32,
    h: i32,
    over: bool,
    take: Take,
    ink: Ink,
    eye: Ink,
}
#[derive(Clone, Debug)]
struct Line {
    x: i32,
    y: i32,
    k: i32,
    ink: Ink,
    text: String,
}
struct Plan {
    /// The big light: its middle and how far out it goes.
    light: Option<(i32, i32, i32)>,
    puts: Vec<Put>,
    /// Shots on their way: from, to.
    shots: Vec<[i32; 4]>,
    lines: Vec<Line>,
    /// A worn ribbon, giving up on the picture at this row.
    worn: Option<usize>,
}
/// Where the words stop and the picture starts.
const PICTURE: i32 = 144;
/// How many characters of the big letters fit before it (and a full stop, which is narrow).
const WIDE: usize = 11;

fn wrap(s: &str, wide: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for word in s.split(' ') {
        match out.last_mut() {
            Some(l) if l.len() + 1 + word.trim_end_matches('.').len() <= wide => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}
fn plan(o: &Order) -> Plan {
    let mut p = Plan {
        light: None,
        puts: vec![],
        shots: vec![],
        lines: vec![],
        worn: None,
    };
    let words = print_line(o.deed, o.feeling, o.foe);
    let mut say = |k: i32, y: i32, wide: usize, ink: Ink, s: &str| {
        let mut y = y;
        for text in wrap(s, wide) {
            p.lines.push(Line {
                x: 4,
                y,
                k,
                ink,
                text,
            });
            y += 9 * k;
        }
        y
    };
    match o.feeling {
        Feeling::Devoted => {
            let y = say(2, 6, WIDE, Ink::Yellow, &words);
            say(1, y + 4, 20, Ink::White, PRINT_SEEN);
            deed(&mut p, o, true);
        }
        Feeling::AtEase => {
            say(2, 6, WIDE, Ink::Yellow, &words);
            deed(&mut p, o, false);
        }
        Feeling::Afraid => {
            let fell = o.deed == Deed::Lost;
            say(1, if fell { 116 } else { 124 }, 14, Ink::White, &words);
            p.puts.push(Put {
                who: Who::You(if fell { Pose::Laid } else { Pose::Loom }),
                x0: if fell { 96 } else { 90 },
                x1: 254,
                foot: if fell { 158 } else { 184 },
                h: if fell { 100 } else { 178 },
                over: !fell,
                take: Take::Line,
                ink: Ink::Red,
                eye: Ink::Yellow,
            });
        }
        Feeling::Apathetic => {
            say(2, 30, WIDE, Ink::Grey, &words);
            let fell = o.deed == Deed::Lost;
            p.puts.push(Put {
                who: Who::You(if fell { Pose::Laid } else { Pose::Stride }),
                x0: PICTURE + 4,
                x1: 250,
                foot: 116,
                h: if fell { 60 } else { 96 },
                over: false,
                take: Take::Shade(1.2),
                ink: Ink::Grey,
                eye: Ink::Grey,
            });
            p.worn = Some(if fell { 104 } else { 88 });
        }
    }
    crowd(&mut p, o);
    p
}
/// You doing it, bright: too big for the page to a devoted city, all of you to one at ease.
fn deed(p: &mut Plan, o: &Order, big: bool) {
    let you = |pose, x0, x1, foot, h, over| Put {
        who: Who::You(pose),
        x0,
        x1,
        foot,
        h,
        over,
        take: Take::Shade(if big { 0.45 } else { 0.65 }),
        ink: Ink::Yellow,
        eye: Ink::White,
    };
    let foe = |pose, x0, x1, foot, h| Put {
        who: Who::Foe(pose),
        x0,
        x1,
        foot,
        h,
        over: false,
        take: Take::Shade(0.25),
        ink: Ink::Orange,
        eye: Ink::White,
    };
    match o.deed {
        Deed::Walk if big => p
            .puts
            .push(you(Pose::Stride, PICTURE - 8, 256, 174, 182, true)),
        Deed::Walk => p
            .puts
            .push(you(Pose::Stride, PICTURE, 254, 156, 150, false)),
        Deed::Stomp => {
            p.puts.push(foe(Pose::Side, PICTURE, 254, 159, 58));
            let h = if big { 106 } else { 94 };
            p.puts.push(you(Pose::Stride, PICTURE, 254, 101, h, big));
        }
        Deed::Punch => {
            let h = if big { 116 } else { 104 };
            p.puts.push(foe(Pose::Reel, 198, 250, 154, 86));
            p.puts.push(you(Pose::Punch, PICTURE, 206, 158, h, false));
        }
        Deed::Shot => {
            let h = if big { 116 } else { 104 };
            p.puts.push(foe(Pose::Reel, 210, 255, 152, 70));
            p.puts.push(you(Pose::Side, PICTURE, 196, 158, h, false));
            for k in 0..3 {
                p.shots.push([192, 94 + k * 9, 216, 97 + k * 9]);
            }
        }
        Deed::Light => {
            p.light = Some((212, 62, if big { 43 } else { 38 }));
            let mut f = foe(Pose::Side, 188, 236, 94, 64);
            f.take = Take::Dark;
            p.puts.push(f);
            let h = if big { 104 } else { 92 };
            p.puts
                .push(you(Pose::Side, PICTURE - 14, 200, 158, h, false));
        }
        Deed::Lost => {
            let h = if big { 100 } else { 80 };
            p.puts
                .push(you(Pose::Laid, PICTURE - 24, 254, 157, h, false));
        }
    }
}
/// The robots, along the bottom, as they feel.
fn crowd(p: &mut Plan, o: &Order) {
    let mut bot = |shape, pose, x0: i32, w: i32, foot, h, take, ink, eye| {
        p.puts.push(Put {
            who: Who::Bot(shape, pose),
            x0,
            x1: x0 + w,
            foot,
            h,
            over: false,
            take,
            ink,
            eye,
        })
    };
    let (y, w, g) = (Ink::Yellow, Ink::White, Ink::Grey);
    match o.feeling {
        Feeling::Devoted => {
            for (k, x, h) in [(0, 4, 27), (1, 32, 26), (3, 60, 28), (4, 92, 30)] {
                bot(k, BotPose::Cheer, x, 27, 158, h, Take::Flat(1.), w, y);
            }
        }
        Feeling::AtEase => {
            for (k, x, h) in [(0, 6, 22), (2, 36, 19), (4, 64, 24)] {
                bot(k, BotPose::Look, x, 24, 156, h, Take::Flat(0.7), w, y);
            }
        }
        Feeling::Afraid => {
            for (k, x, h) in [(0, 3, 17), (3, 22, 16), (4, 41, 17)] {
                bot(k, BotPose::Cower, x, 18, 158, h, Take::Flat(0.6), g, w);
            }
        }
        Feeling::Apathetic => {
            let row = [(0, 8), (1, 48), (2, 90), (3, 130), (4, 172), (5, 214)];
            for (k, x) in row {
                let h = 24 + (k as i32 * 7) % 9;
                bot(k, BotPose::Away, x, 34, 157, h, Take::Flat(0.8), w, w);
            }
        }
    }
}

/// How long a page takes (s), and how much of it is out after `t`.
pub fn seconds(f: Feeling) -> f32 {
    match f {
        Feeling::Devoted => 0.8,
        Feeling::AtEase => 1.2,
        Feeling::Afraid | Feeling::Apathetic => 2.,
    }
}
/// Lines printed `t` seconds in.
pub fn printed(f: Feeling, t: f32) -> f32 {
    let u = (t / seconds(f)).clamp(0., 1.);
    let u = if f == Feeling::Afraid {
        // Four goes at it, a wait after each.
        const GOES: f32 = 4.;
        let k = (u * GOES).floor();
        ((k + ((u * GOES - k) / 0.55).min(1.)) / GOES).min(1.)
    } else {
        u
    };
    u * LINES as f32
}

/// A demigod posed in a game of its own, on level ground, facing +z, and a camera on it.
fn posed(ch: Ch, team: u8, pose: Pose) -> (Game, Cam) {
    let mut g = Game::new(7);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        7,
        ch,
        Diff::Normal,
        true,
    );
    let mut i = Input::default();
    if matches!(pose, Pose::Stride | Pose::Loom) {
        i.thr = 1.;
        // (on till a foot's well up in front)
        for _ in 0..40 {
            update(&mut g, &i, 1. / 60.);
        }
        for _ in 0..90 {
            let p = g.p();
            let up = p.feet.iter().map(|f| f.pos.y - p.y).fold(0., f32::max);
            if up > 0.55 * p.ch.scale {
                break;
            }
            update(&mut g, &i, 1. / 60.);
        }
    }
    g.frame += 100; // (no shot just fired)
    let m = g.pm();
    m.team = team;
    let sc = m.ch.scale;
    match pose {
        Pose::Punch => {
            let def = stompy_sim::melee::melee_of(m);
            m.melee = Some(Swing {
                t: def.windup + 0.05,
                phase: SwingPhase::Recover,
                arm: None,
            });
            m.pitch = 0.7; // (its arms out at what it hit, not on down past it)
        }
        Pose::Reel => {
            m.tilt_p.x = -0.42;
            m.torso_nod = -0.2;
        }
        _ => {}
    }
    let (o, tall) = (v3(m.x, m.y, m.z), m.geo.height * sc);
    let cam = |eye: V3, at: V3, fov: f32| Cam {
        eye: o + eye * tall,
        at: o + at * tall,
        fov,
        roll: 0.,
    };
    // (heights are the hull's: with its racks, a demigod stands about a third taller)
    let c = match pose {
        Pose::Stride => cam(v3(0.95, 0.14, 1.25), v3(0., 0.68, 0.), 1.0),
        Pose::Loom => cam(v3(0.2, 0.1, 0.98), v3(0., 0.9, 0.), 1.3),
        _ => {
            // Turned a little our way, so you see its eye.
            let side = if team == 0 { -1. } else { 1. };
            let round = if pose == Pose::Laid { 0.2f32 } else { 0.75 };
            let at = v3(side * round.cos() * 5., 0.55, round.sin() * 5.);
            cam(at, v3(0., 0.62, 0.), 0.36)
        }
    };
    (g, c)
}
/// A page being made: a figure a frame, so making one never holds a frame up.
pub struct Making {
    order: Order,
    plan: Plan,
    figs: Vec<Option<Fig>>,
}
impl Making {
    pub fn new(o: &Order) -> Making {
        Making {
            order: *o,
            plan: plan(o),
            figs: vec![],
        }
    }
    /// Draws its next figure, off a frame about to be cleared `w` by `h`; the page, once it has
    /// them all.
    pub fn step(&mut self, scene: &mut Scene, gl: &mut Gl, w: i32, h: i32) -> Option<Page> {
        if let Some(put) = self.plan.puts.get(self.figs.len()) {
            self.figs.push(figure(scene, gl, &self.order, put, w, h));
        }
        (self.figs.len() == self.plan.puts.len()).then(|| ink(&self.plan, &self.figs))
    }
}
/// How many pixels a dot is drawn at before it's inked.
const OVER: i32 = 2;
fn figure(scene: &mut Scene, gl: &mut Gl, o: &Order, put: &Put, w: i32, h: i32) -> Option<Fig> {
    let (tall, wide) = (put.h as usize, (put.x1 - put.x0) as usize);
    // (over the right edge by a little at most, or a wide one's face goes too)
    let wide = if put.over { wide * 21 / 20 } else { wide };
    match put.who {
        Who::You(pose) | Who::Foe(pose) => {
            let (ch, team) = match put.who {
                Who::Foe(_) => (o.foe.unwrap_or(Ch::Jackal), 1),
                _ => (o.you, 0),
            };
            let (g, cam) = posed(ch, team, pose);
            let (w, h) = (w.min(320 * OVER), h.min(200 * OVER));
            let shot = scene.shoot(gl, &g, g.player, &cam, w, h);
            let step = 0.75 * g.p().ch.scale;
            match pose {
                // (one on four legs goes right over, its legs in the air)
                Pose::Laid if g.p().geo.n_legs > 2 => {
                    Fig::of(&shot, tall, wide, step).map(Fig::over)
                }
                Pose::Laid => Fig::of(&shot, wide, tall, step).map(Fig::laid),
                _ => Fig::of(&shot, tall, wide, step),
            }
        }
        Who::Bot(shape, pose) => {
            let (frame, m, yaw) = match pose {
                BotPose::Cheer => (BOT_CHEER, M4::ID, 0.35),
                BotPose::Look => (0, M4::ID, 0.9),
                BotPose::Away => (1, M4::ID, PI - 0.3),
                BotPose::Cower => (0, M4::rx(0.35) * M4::s(1.05, 0.66, 1.05), 0.5),
            };
            let of = (shape % CULTIST_SHAPES, frame);
            let (w, h) = (w.min(96 * OVER), h.min(60 * OVER));
            let shot = scene.shoot_bot(gl, of, &(m * M4::s1(1.6)), yaw, w, h);
            Fig::of(&shot, tall, wide, 0.12)
        }
    }
}
fn ink(plan: &Plan, figs: &[Option<Fig>]) -> Page {
    let mut p = Page::default();
    if let Some((cx, cy, r)) = plan.light {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if hypot2((x - cx) as f32, (y - cy) as f32) < r as f32 {
                    p.dot(x, y, 1., Ink::White);
                }
            }
        }
    }
    for (put, f) in plan.puts.iter().zip(figs) {
        let Some(f) = f else { continue };
        let mut x = put.x0 + (put.x1 - put.x0 - f.w as i32) / 2;
        if put.over {
            x = x.max(put.x0);
        }
        // (bare dots round it, but for what's cut out of the light)
        let gap = if put.take == Take::Dark { 0 } else { 2 };
        p.put(f, x, put.foot, put.take, put.ink, put.eye, gap);
    }
    for &[x0, y0, x1, y1] in &plan.shots {
        let n = (x1 - x0).max(1);
        for k in (0..n).filter(|k| k % 6 < 4) {
            p.dot(x0 + k, y0 + (y1 - y0) * k / n, 1., Ink::White);
        }
    }
    if let Some(stop) = plan.worn {
        // (the robots are printed all the same: it's you it gave up on)
        let robots = 122;
        p.rect(
            0,
            stop as i32,
            W as i32,
            robots - stop as i32,
            0.,
            Ink::Grey,
        );
    }
    for l in &plan.lines {
        p.text(l.x, l.y, l.k, &l.text, 1., l.ink);
    }
    if let Some(stop) = plan.worn {
        p.worn(0..stop);
    }
    p
}

/// The second page: how it went, and what next. `rows` are the choices, `sel` the picked one.
pub fn numbers(g: &Game, rows: &[&str], sel: usize) -> Page {
    use stompy_sim::data::names::{verdict, TOUR_END};
    let mut p = Page::default();
    let (big, ink) = if g.won {
        ("YOU WON", Ink::Yellow)
    } else {
        ("YOU LOST", Ink::Red)
    };
    p.text(8, 10, 5, big, 1., ink);
    p.text(8, 52, 1, verdict(g.verdict()), 1., Ink::White);
    let t = g.time as i32;
    let mut facts = vec![
        ("TIME", format!("{}:{:02}", t / 60, t % 60)),
        ("BROUGHT DOWN", g.stats.kills.to_string()),
        (
            "HITS",
            format!("{} OF {}", g.stats.hits as i32, g.stats.shots as i32),
        ),
        ("DEALT", (g.stats.dealt as i32).to_string()),
        ("TOOK", (g.stats.taken as i32).to_string()),
    ];
    if g.farthest_shove > 0. {
        let m = (g.farthest_shove / 2.5) as i32;
        facts.push(("FARTHEST SHOVE", format!("{m} M")));
    }
    for (k, (what, much)) in facts.iter().enumerate() {
        let y = 72 + k as i32 * 12;
        p.text(8, y, 1, what, 0.6, Ink::White);
        p.text(104, y, 1, much, 1., Ink::White);
    }
    for (k, row) in rows.iter().enumerate() {
        let y = 72 + k as i32 * 14;
        if k == sel {
            p.rect(164, y - 3, 88, 13, 1., Ink::Yellow);
        }
        let t = if k == sel { 0. } else { 1. };
        p.text(168, y, 1, row, t, Ink::White);
    }
    if g.tour.is_some() && g.won {
        for (k, l) in wrap(TOUR_END, 40).iter().enumerate() {
            p.text(8, 142 + k as i32 * 9, 1, l, 1., Ink::Orange);
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    fn every() -> impl Iterator<Item = Order> {
        let each = |deed| Feeling::ALL.into_iter().map(move |f| (deed, f));
        Deed::ALL
            .into_iter()
            .flat_map(each)
            .flat_map(|(deed, feeling)| {
                Ch::ALL.iter().map(move |&foe| Order {
                    deed,
                    feeling,
                    you: Ch::Kestrel,
                    foe: Some(foe),
                })
            })
    }
    fn width(l: &Line) -> i32 {
        // (a full stop stops a dot short)
        (l.text.len() as i32 * 6 - 1 - l.text.ends_with('.') as i32) * l.k
    }
    #[test]
    fn every_page_keeps_its_words_and_figures_apart_and_on_it() {
        for o in every() {
            let p = plan(&o);
            assert!(!p.lines.is_empty() && !p.puts.is_empty(), "{o:?}");
            for l in &p.lines {
                assert!(l.x >= 0 && l.x + width(l) <= W as i32, "{o:?}: {l:?}");
                assert!(l.y >= 0 && l.y + 7 * l.k <= H as i32, "{o:?}: {l:?}");
                for q in &p.puts {
                    let clear = l.x + width(l) <= q.x0
                        || l.x >= q.x1
                        || l.y + 7 * l.k <= q.foot - q.h
                        || l.y >= q.foot;
                    assert!(clear, "{o:?}: {l:?} over {q:?}");
                }
            }
            for q in &p.puts {
                assert!(q.x0 >= 0 && q.x1 <= W as i32, "{o:?}: {q:?}");
                let whole = q.foot <= H as i32 && q.foot >= q.h;
                assert!(whole || q.over, "{o:?}: {q:?}");
                assert!(!q.over || matches!(q.who, Who::You(_)), "only you: {q:?}");
            }
        }
    }
    #[test]
    fn a_foe_is_side_on_and_clear_of_you() {
        for o in every() {
            for q in plan(&o).puts {
                if let Who::Foe(pose) = q.who {
                    assert!(matches!(pose, Pose::Side | Pose::Reel), "{o:?}");
                }
            }
        }
    }
    #[test]
    fn every_page_prints_something_with_stand_in_figures() {
        for o in every() {
            let plan = plan(&o);
            let stand_in = |q: &Put| Some(Fig::block((q.x1 - q.x0) as usize, q.h as usize));
            let figs: Vec<_> = plan.puts.iter().map(stand_in).collect();
            let page = ink(&plan, &figs);
            assert!(page.inked() > 500, "{o:?}: {}", page.inked());
        }
    }
    #[test]
    fn each_mood_prints_in_its_own_time_and_finishes() {
        for f in Feeling::ALL {
            assert_eq!(printed(f, 0.), 0.);
            assert_eq!(printed(f, seconds(f)), LINES as f32);
            let steps: Vec<f32> = (0..=200)
                .map(|k| printed(f, seconds(f) * k as f32 / 200.))
                .collect();
            assert!(
                steps.windows(2).all(|s| s[1] >= s[0]),
                "{f:?} never goes back"
            );
            let waits = steps.windows(2).filter(|s| s[1] == s[0]).count();
            assert_eq!(waits > 20, f == Feeling::Afraid, "{f:?} waits {waits}");
        }
    }
    #[test]
    fn the_numbers_fit() {
        let mut g = Game::new(1);
        (g.time, g.farthest_shove) = (3599., 400.);
        g.stats.kills = 128;
        for won in [true, false] {
            g.won = won;
            let p = numbers(&g, &["NEXT MISSION", "REPLAY", "MAIN MENU"], 0);
            assert!(p.inked() > 500);
        }
        // (the widest choice in its bar, the widest number short of the choices)
        assert!(168 + "NEXT MISSION".len() * 6 <= 164 + 88);
        assert!(104 + "9999 OF".len() * 6 <= 160);
    }
}
