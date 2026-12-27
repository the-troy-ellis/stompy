//! What each page printed at the end of a battle looks like (docs/specs/28-printed-in-dots.md):
//! your biggest deed, as the city printing it feels about you. `plan` is the layout, worked out
//! with nothing drawn (so it's tested); `Making` poses the models, reads them back and inks them.
use crate::dots::*;
use crate::gl::Gl;
use crate::legend::{Found, Room, Search};
use crate::models::{bot_frame, BotPose as Baked, BOT_CHEER, CULTIST_SHAPES};
use crate::scene::{Cam, Scene};
use stompy_sim::data::names::{print_line, PRINT_ARMS, PRINT_SEEN};
use stompy_sim::data::*;
use stompy_sim::deeds::{Deed, Feeling, Moment};
use stompy_sim::math::*;
use stompy_sim::records::{Feat, Odd, Odds, Record};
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
    /// How many of them, that way.
    pub n: usize,
    /// Arms you'd lost by then.
    pub arms: usize,
}

/// How a demigod stands, and from where it's seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    /// Mid stride, coming, from low down.
    Stride,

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
    /// Its arms up to its face with something to eat, turned this way (tenths of a radian).
    Munch(i32),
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
    /// What's being eaten: its middle and how big.
    lunch: Vec<(i32, i32, i32)>,
}
/// Where the words stop and the picture starts.
const PICTURE: i32 = 144;
/// How many characters of the big letters fit before it (and a full stop, which is narrow).
const WIDE: usize = 11;

fn wrap(s: &str, wide: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    // (FOR US. stays together)
    let s = s.replace("FOR US.", "FOR_US.");
    for word in s.split(' ') {
        match out.last_mut() {
            Some(l) if l.len() + 1 + word.trim_end_matches('.').len() <= wide => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out.iter().map(|l| l.replace('_', " ")).collect()
}
/// The page's words; `wide`: over the picture, not beside it. And the first row under them.
fn words(o: &Order, wide: bool) -> (Vec<Line>, i32) {
    let mut lines = vec![];
    let mut y = 6;
    let mut say = |k: i32, at: usize, ink: Ink, s: &str| {
        // (a little room between the big words and the small)
        y += if k == 1 && y % 2 == 0 { 3 } else { 0 };
        for text in wrap(s, at) {
            lines.push(Line {
                x: 4,
                y,
                k,
                ink,
                text,
            });
            y += 9 * k;
        }
    };
    let line = print_line(o.deed, o.feeling, o.foe, o.n);
    say(2, if wide { 20 } else { WIDE }, Ink::Yellow, &line);
    if o.arms > 0 {
        say(1, 20, Ink::White, PRINT_ARMS[o.arms.min(2) - 1]);
    }
    if o.feeling == Feeling::Devoted {
        say(1, 20, Ink::White, PRINT_SEEN);
    }
    (lines, y)
}
/// Where you are on an apathetic city's page, whatever you did: a long way off, behind them.
const FAR_OFF: Room = Room {
    x0: 140,
    x1: 186,
    y0: 62,
    foot: 100,
};
/// How far across a picture under the words starts: there's room for three robots beside it.
const UNDER: i32 = 92;
/// Where a picture of the real thing could go, as this city prints: beside the words, or under
/// them.
fn rooms(o: &Order) -> Vec<Room> {
    let room = |x0, x1, y0, foot| Room { x0, x1, y0, foot };
    match o.feeling {
        Feeling::Devoted | Feeling::AtEase => {
            let under = words(o, true).1 + 4;
            vec![room(PICTURE, 254, 5, 159), room(UNDER, 254, under, 159)]
        }
        Feeling::Afraid => vec![room(92, W as i32, 0, H as i32)],
        Feeling::Apathetic => vec![FAR_OFF],
    }
}
/// The page round a picture of the real thing.
fn plan_real(o: &Order, room: usize) -> Plan {
    let mut p = plan(o);
    let under = room == 1;
    p.puts
        .retain(|q| matches!(q.who, Who::Bot(..)) && (!under || q.x1 <= UNDER));
    p.shots.clear();
    p.light = None;
    if matches!(o.feeling, Feeling::Devoted | Feeling::AtEase) {
        p.lines = words(o, under).0;
    }
    p
}
fn plan(o: &Order) -> Plan {
    let mut p = Plan {
        light: None,
        puts: vec![],
        shots: vec![],
        lines: vec![],
        lunch: vec![],
    };
    let line = print_line(o.deed, o.feeling, o.foe, o.n);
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
    };
    match o.feeling {
        Feeling::Devoted => {
            p.lines = words(o, false).0;
            deed(&mut p, o, true);
        }
        Feeling::AtEase => {
            p.lines = words(o, false).0;
            deed(&mut p, o, false);
        }
        Feeling::Afraid => {
            let fell = o.deed == Deed::Lost;
            say(1, if fell { 116 } else { 124 }, 14, Ink::White, &line);
            p.puts.push(Put {
                who: Who::You(if fell { Pose::Laid } else { Pose::Stride }),
                x0: 96,
                x1: 254,
                foot: 158,
                h: if fell { 100 } else { 154 },
                over: false,
                take: Take::Line,
                ink: Ink::Red,
                eye: Ink::Yellow,
            });
        }
        Feeling::Apathetic => {
            say(2, 6, 20, Ink::White, &line);
            let fell = o.deed == Deed::Lost;
            p.puts.push(Put {
                who: Who::You(if fell { Pose::Laid } else { Pose::Stride }),
                x0: FAR_OFF.x0,
                x1: FAR_OFF.x1,
                foot: FAR_OFF.foot,
                h: FAR_OFF.foot - FAR_OFF.y0,
                over: false,
                take: Take::Flat(0.75),
                ink: Ink::Grey,
                eye: Ink::Grey,
            });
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
            // Big, in front, and busy.
            let row = [(2, 0, 76, 92, 3), (5, 80, 58, 96, -4), (0, 186, 84, 86, -4)];
            for (k, x, w, h, yaw) in row {
                let take = Take::Shade(0.5);
                bot(k, BotPose::Munch(yaw), x, w, 172, h, take, Ink::White, y);
            }
            p.lunch = vec![(46, 127, 11), (105, 122, 10), (222, 115, 12)];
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
    if pose == Pose::Stride {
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
    /// The real thing: the two of you as you stood, the look for a camera, and what it found.
    moment: Option<Box<Moment>>,
    search: Option<Search>,
    found: Option<Found>,
}
impl Making {
    pub fn new(o: &Order, moment: Option<Box<Moment>>) -> Making {
        Making {
            order: *o,
            plan: plan(o),
            figs: vec![],
            search: match (o.feeling, moment.as_deref()) {
                (Feeling::Afraid, _) if o.deed == Deed::Lost => None,
                (Feeling::Afraid, m) => {
                    let coming = posed(o.you, 0, Pose::Stride).0;
                    Some(Search::under(m, coming, rooms(o)[0]))
                }
                (_, m) => m.map(|m| Search::new(m, rooms(o), o.feeling)),
            },
            moment,
            found: None,
        }
    }
    /// How good the picture it found was, and whether it's on the page (tools).
    pub fn score(&self) -> Option<(f32, bool)> {
        self.search.as_ref().map(|s| s.score())
    }
    /// Draws its next figure, off a frame about to be cleared `w` by `h`; the page, once it has
    /// them all.
    pub fn step(&mut self, scene: &mut Scene, gl: &mut Gl, w: i32, h: i32) -> Option<Page> {
        if let Some(s) = &mut self.search {
            if !s.done() {
                if let Some(found) = s.step(scene, gl, w, h) {
                    if let Some(f) = &found {
                        self.plan = plan_real(&self.order, f.room);
                    }
                    self.found = found;
                }
                return None;
            }
        }
        if let Some(put) = self.plan.puts.get(self.figs.len()) {
            let m = self.moment.as_deref();
            self.figs.push(figure(scene, gl, &self.order, put, m, w, h));
        }
        (self.figs.len() == self.plan.puts.len()).then(|| {
            let real = self.found.as_ref().map(|f| (f, rooms(&self.order)[f.room]));
            ink(&self.plan, &self.figs, real, &self.order)
        })
    }
}
/// How many pixels a dot is drawn at before it's inked.
const OVER: i32 = 2;
fn figure(
    scene: &mut Scene,
    gl: &mut Gl,
    o: &Order,
    put: &Put,
    moment: Option<&Moment>,
    w: i32,
    h: i32,
) -> Option<Fig> {
    let (tall, wide) = (put.h as usize, (put.x1 - put.x0) as usize);
    // (over the right edge by a little at most, or a wide one's face goes too)
    let wide = if put.over { wide * 21 / 20 } else { wide };
    match put.who {
        Who::You(pose) | Who::Foe(pose) => {
            let (ch, team) = match put.who {
                Who::Foe(_) => (o.foe.unwrap_or(Ch::Jackal), 1),
                _ => (o.you, 0),
            };
            let (mut g, cam) = posed(ch, team, pose);
            // Short of the arms it was short of (without its legs, a pose is a heap).
            if let Some(m) = moment {
                let was = if team == 0 { &m.you } else { &m.foe };
                for arm in [Sec::LA, Sec::RA] {
                    g.pm().hp[arm.i()] = was.hp[arm.i()];
                }
            }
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
                BotPose::Cheer => (bot_frame(BOT_CHEER), M4::ID, 0.35),
                BotPose::Look => (bot_frame(0), M4::ID, 0.9),
                BotPose::Cower => (bot_frame(0), M4::rx(0.35) * M4::s(1.05, 0.66, 1.05), 0.5),
                BotPose::Munch(turn) => (
                    Baked {
                        step: 0.,
                        cheer: 0.72,
                    },
                    M4::ID,
                    turn as f32 * 0.1,
                ),
            };
            let of = (shape % CULTIST_SHAPES, frame);
            let (tall_px, wide_px) = (put.h.max(30) * 2 * OVER, put.h.max(30) * 3 * OVER);
            let (w, h) = (w.min(wide_px), h.min(tall_px));
            let shot = scene.shoot_bot(gl, of, &(m * M4::s1(1.6)), yaw, w, h);
            Fig::of(&shot, tall, wide, 0.12)
        }
    }
}
/// The two of you as you really stood, the nearer one last, in ink for how the city feels.
fn real(p: &mut Page, f: &Found, room: &Room, o: &Order) {
    let x = room.x0 + (room.x1 - room.x0 - f.you.w as i32) / 2;
    let (you, mut foe) = match o.feeling {
        Feeling::Devoted => (
            (Take::Shade(0.45), Ink::Yellow, Ink::White),
            (Take::Shade(0.25), Ink::Orange, Ink::White),
        ),
        Feeling::AtEase => (
            (Take::Shade(0.65), Ink::Yellow, Ink::White),
            (Take::Shade(0.25), Ink::Orange, Ink::White),
        ),
        // Only you, and only the edges of you.
        Feeling::Afraid => {
            let (take, ink, eye) = (Take::Line, Ink::Red, Ink::Yellow);
            p.put(&f.you, x, room.foot, take, ink, eye, 0);
            return;
        }
        Feeling::Apathetic => (
            (Take::Flat(0.75), Ink::Grey, Ink::Grey),
            (Take::Flat(0.35), Ink::Grey, Ink::Grey),
        ),
    };
    let Some(them) = &f.foe else { return };
    let y = room.foot - f.you.h as i32;
    let [x0, x1, y0, y1] = them.span();
    let at = (x + (x0 + x1) / 2, y + (y0 + y1) / 2);
    let bright = o.feeling != Feeling::Apathetic;
    if o.deed == Deed::Light && bright {
        // Dark against the big light.
        let r = (x1 - x0).max(y1 - y0) / 2 + 6;
        disc(p, at, r, Some(room));
        foe.0 = Take::Dark;
    }
    let mut both = [(them, foe), (&f.you, you)];
    if !f.near {
        both.reverse();
    }
    for (fig, (take, ink, eye)) in both {
        let gap = if take == Take::Dark { 0 } else { 1 };
        p.put(fig, x, room.foot, take, ink, eye, gap);
    }
    if o.deed == Deed::Shot && bright {
        // What you hit it with, on its way across what's between you.
        let [a0, a1, b0, b1] = f.you.span();
        let right = at.0 > x + (a0 + a1) / 2;
        let (from, to) = if right { (a1, x0) } else { (a0, x1) };
        let (from, to) = (x + from, x + to);
        let high = y + b0 + (b1 - b0) * 2 / 5;
        if (to - from).abs() >= 10 && (to > from) == right {
            for k in -1..=1 {
                shot(p, [from, high + k * 7, to, at.1 + k * 5]);
            }
        }
    }
}
/// The big light, kept inside `room` if there's one.
fn disc(p: &mut Page, (cx, cy): (i32, i32), r: i32, room: Option<&Room>) {
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let on = room.is_none_or(|m| x >= m.x0 && y >= m.y0 && y <= m.foot);
            if on && hypot2((x - cx) as f32, (y - cy) as f32) < r as f32 {
                p.dot(x, y, 1., Ink::White);
            }
        }
    }
}
fn shot(p: &mut Page, [x0, y0, x1, y1]: [i32; 4]) {
    let n = (x1 - x0).abs().max(1);
    for k in (0..n).filter(|k| k % 6 < 4) {
        p.dot(
            x0 + k * (x1 - x0).signum(),
            y0 + (y1 - y0) * k / n,
            1.,
            Ink::White,
        );
    }
}
fn ink(plan: &Plan, figs: &[Option<Fig>], found: Option<(&Found, Room)>, o: &Order) -> Page {
    let mut p = Page::default();
    if let Some((cx, cy, r)) = plan.light {
        disc(&mut p, (cx, cy), r, None);
    }
    if o.feeling == Feeling::Apathetic {
        // The ground, a long way back.
        for x in (0..W as i32).step_by(3) {
            p.dot(x, FAR_OFF.foot, 0.3, Ink::Grey);
        }
    }
    if let Some((f, room)) = found {
        real(&mut p, f, &room, o);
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
    for &s in &plan.shots {
        shot(&mut p, s);
    }
    for &(x, y, r) in &plan.lunch {
        p.lunch(x, y, r, Ink::Orange);
    }
    for l in &plan.lines {
        p.text(l.x, l.y, l.k, &l.text, 1., l.ink);
    }
    p
}

/// Your demigod as the Hall of Legends has it: standing there, in a game of its own.
pub fn standing(ch: Ch) -> Game {
    posed(ch, 0, Pose::Side).0
}
/// What hangs in a place with no legend yet: the picture with you missing from it, the foe's
/// outline as it would be.
pub fn bare(scene: &mut Scene, gl: &mut Gl, foe: Ch, deed: Deed, w: i32, h: i32) -> Page {
    let o = Order {
        deed,
        feeling: Feeling::AtEase,
        you: Ch::Kestrel,
        foe: Some(foe),
        n: 1,
        arms: 0,
    };
    let plan = plan(&o);
    let mut p = Page::default();
    if let Some((cx, cy, r)) = plan.light {
        for k in 0..r * 7 {
            let a = k as f32 / (r * 7) as f32 * TAU;
            let at = (a.cos() * r as f32, a.sin() * r as f32);
            p.dot(
                cx + at.0.round() as i32,
                cy + at.1.round() as i32,
                0.7,
                Ink::Grey,
            );
        }
    }
    for put in plan.puts.iter().filter(|p| matches!(p.who, Who::Foe(_))) {
        if let Some(f) = figure(scene, gl, &o, put, None, w, h) {
            let x = put.x0 + (put.x1 - put.x0 - f.w as i32) / 2;
            p.put(&f, x, put.foot, Take::Line, Ink::Grey, Ink::Grey, 0);
        }
    }
    p
}
/// Half of the records, for the hall's end: what, how much, and who you were.
pub fn board(records: &[Record], half: usize) -> Page {
    use stompy_sim::data::names::{chassis_name, feat_line, feat_name};
    let mut p = Page::default();
    for (k, f) in Feat::ALL.into_iter().skip(half * 3).take(3).enumerate() {
        let y = 8 + k as i32 * 52;
        let r = records[f.i()];
        p.text(8, y, 1, feat_name(f), 0.7, Ink::White);
        match r.best {
            Some(v) => p.text(8, y + 11, 4, &feat_line(f, v), 1., Ink::Yellow),
            None => p.rect(8, y + 23, 20, 4, 0.7, Ink::Grey),
        }
        // (every fall counts, whoever you were)
        if let Some(who) = r.who.filter(|_| f != Feat::Fell) {
            let who = chassis_name(who);
            p.text(248 - who.len() as i32 * 6, y + 32, 1, who, 1., Ink::Orange);
        }
    }
    p
}

/// One of the odd things the tiny robots count: what, and how many. Big enough to read off the
/// little sign it's on, and set on every fourth dot, which is how that's drawn.
pub fn sign(odds: &Odds, o: Odd) -> Page {
    use stompy_sim::data::names::{odd_line, odd_name};
    let mut p = Page::default();
    for (k, l) in wrap(odd_name(o), 10).iter().enumerate() {
        p.text(8, 8 + k as i32 * 36, 4, l, 1., Ink::White);
    }
    let much = odd_line(o, odds.get(o));
    let k = if much.len() <= 5 { 8 } else { 4 };
    p.text(8, 156 - 7 * k, k, &much, 1., Ink::Yellow);
    p
}

/// The second page: how it went, and what next. `rows` are the choices, `sel` the picked one.
/// `told`: the records it beat, and what they were.
pub fn numbers(g: &Game, rows: &[&str], sel: usize, told: &[(Feat, Record)]) -> Page {
    use stompy_sim::data::names::{feat_line, feat_name, verdict, TOUR_END, WENT_HOME};
    let mut p = Page::default();
    let left = g.state == State::Play;
    let (big, ink) = if g.won {
        ("YOU WON", Ink::Yellow)
    } else if left {
        (WENT_HOME, Ink::White)
    } else {
        ("YOU LOST", Ink::Red)
    };
    p.text(8, 10, if left { 4 } else { 5 }, big, 1., ink);
    if !left {
        p.text(8, 52, 1, verdict(g.verdict()), 1., Ink::White);
    }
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
        let y = 72 + k as i32 * 11;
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
    } else {
        // (the first of anything is no news)
        let news = told.iter().filter_map(|(f, was)| Some((f, was.best?)));
        for (k, (f, was)) in news.take(2).enumerate() {
            let now = f.of(g).unwrap_or(was);
            let l = format!(
                "{} {}  WAS {}",
                feat_name(*f),
                feat_line(*f, now),
                feat_line(*f, was)
            );
            p.text(8, 140 + k as i32 * 9, 1, &l, 1., Ink::Yellow);
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    fn every() -> impl Iterator<Item = Order> {
        let each = |deed| {
            let many = move |f| [(1, 0), (3, 1), (12, 2)].map(|(n, arms)| (deed, f, n, arms));
            Feeling::ALL.into_iter().flat_map(many)
        };
        Deed::ALL
            .into_iter()
            .flat_map(each)
            .flat_map(|(deed, feeling, n, arms)| {
                Ch::ALL.iter().map(move |&foe| Order {
                    deed,
                    feeling,
                    you: Ch::Kestrel,
                    foe: Some(foe),
                    n,
                    arms,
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
                // (the ones having lunch are so near they're cut off)
                let near = matches!(q.who, Who::Bot(_, BotPose::Munch(_)));
                assert!(q.x0 >= 0 && (q.x1 <= W as i32 || near), "{o:?}: {q:?}");
                let whole = q.foot <= H as i32 && q.foot >= q.h;
                assert!(whole || q.over || near, "{o:?}: {q:?}");
                assert!(!q.over || matches!(q.who, Who::You(_)), "only you: {q:?}");
            }
        }
    }
    #[test]
    fn a_picture_of_the_real_thing_is_clear_of_the_words_and_the_robots() {
        for o in every() {
            for (r, room) in rooms(&o).into_iter().enumerate() {
                assert!(room.x0 >= 0 && room.x1 <= W as i32, "{o:?}: {room:?}");
                assert!(room.y0 >= 0 && room.foot <= H as i32, "{o:?}: {room:?}");
                let (wide, tall) = (room.x1 - room.x0, room.foot - room.y0);
                let far_off = o.feeling == Feeling::Apathetic;
                assert!(far_off || wide >= 100 && tall >= 70, "{o:?}: {room:?}");
                let p = plan_real(&o, r);
                let clear = |x0: i32, x1: i32, y0: i32, y1: i32| {
                    x1 <= room.x0 || x0 >= room.x1 || y1 <= room.y0 || y0 >= room.foot
                };
                for l in &p.lines {
                    let c = clear(l.x, l.x + width(l), l.y, l.y + 7 * l.k);
                    assert!(c, "{o:?}: {l:?} over {room:?}");
                    assert!(l.x + width(l) <= W as i32, "{o:?}: {l:?}");
                }
                for q in &p.puts {
                    assert!(matches!(q.who, Who::Bot(..)), "only the robots are posed");
                    assert!(clear(q.x0, q.x1, q.foot - q.h, q.foot), "{o:?}: {q:?}");
                }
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
            let page = ink(&plan, &figs, None, &o);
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
            let p = numbers(&g, &["NEXT MISSION", "REPLAY", "MAIN MENU"], 0, &[]);
            assert!(p.inked() > 500);
        }
        // (the widest choice in its bar, the widest number short of the choices)
        assert!(168 + "NEXT MISSION".len() * 6 <= 164 + 88);
        assert!(104 + "9999 OF".len() * 6 <= 160);
        // (and the longest record)
        for f in Feat::ALL {
            use stompy_sim::data::names::{feat_line, feat_name};
            let n = feat_name(f).len() + 2 * feat_line(f, 9999.).len() + 7;
            assert!(8 + n * 6 <= W, "{f:?}: {n}");
        }
        assert!(8 + stompy_sim::data::names::WENT_HOME.len() * 24 <= W);
    }
}
