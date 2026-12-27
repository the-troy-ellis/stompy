//! A legend: the page printed of what really happened (docs/specs/29-legends.md). From the two of
//! you as you stood when you did it (`deeds::Moment`): cameras all round are tried, small, a few
//! a frame, each scored on how well it reads in dots, and the best is drawn for the page. None
//! good enough, and it's the posed page of `prints.rs` instead.
use crate::dots::{Fig, Shares};
use crate::gl::Gl;
use crate::scene::{Cam, Scene, Shot};
use stompy_sim::data::*;
use stompy_sim::deeds::{Deed, Feeling, Moment};
use stompy_sim::math::*;
use stompy_sim::state::start_free_play;
use stompy_sim::*;

/// Where on the page the picture may go: across, and down to its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub x0: i32,
    pub x1: i32,
    pub y0: i32,
    pub foot: i32,
}
impl Room {
    fn size(&self) -> (usize, usize) {
        ((self.x1 - self.x0) as usize, (self.foot - self.y0) as usize)
    }
}
/// The picture found: you and the foe on the same crop, which of the rooms it's for, and whether
/// you're the nearer one.
pub struct Found {
    pub room: usize,
    pub you: Fig,
    pub foe: Option<Fig>,
    pub near: bool,
}
/// How many cameras round, at each of these heights (rad up).
const ROUND: usize = 16;
const UP: [f32; 2] = [0.03, 0.3];
/// Tried a frame, and how big.
const A_FRAME: usize = 2;
const SMALL: (i32, i32) = (200, 150);
const BIG: (i32, i32) = (640, 480);
const FOV: f32 = 0.5;
/// How much ground is left between you and one you shot (m, for one of size 1).
const BETWEEN: f32 = 8.;

/// The same from under you: square, and wide.
const LOOM: i32 = 240;
const LOOM_FOV: f32 = 1.7;
/// Less than this and it's posed instead.
const GOOD: f32 = 1.;
/// From under you, more than this and the real thing's used over you just coming.
const REAL_ENOUGH: f32 = 0.85;

pub struct Search {
    games: Vec<Game>,
    /// Each of which of the games.
    cams: Vec<(usize, Cam)>,
    /// The room the words leave: beside them, or under them.
    rooms: Vec<Room>,
    next: usize,
    over: bool,
    /// Only you go on the page, seen from under you, and too big for it.
    alone: bool,
    /// A long way off: its picture's picked as if it were a proper size.
    tiny: bool,
    /// What of the best of those goes on the page (from x, to x, from y, to y; of its side).
    window: [f32; 4],
    /// Score, camera, room.
    best: Option<(f32, usize, usize)>,
}
/// The two of you as you stood, on their own.
fn stood(m: &Moment) -> Game {
    let mut g = Game::new(7);
    let (day, sky) = (TimeOfDay::Dusk, Weather::Clear);
    let ch = m.you.key();
    start_free_play(&mut g, Biome::Dusk, day, sky, 0, 7, ch, Diff::Normal, true);
    g.mechs = vec![m.you.clone(), m.foe.clone()];
    (g.player, g.time, g.frame) = (0, m.did.at, m.frame);
    for m in &mut g.mechs {
        m.flash.frame = 0; // (a muzzle's flash is a star on the page)
    }
    // (shut down by then, as the OOPS BUTTON will do, its eye's as it was when it let go)
    let you = &mut g.mechs[0];
    (you.shutdown, you.heat) = (false, 0.);
    if matches!(m.did.deed, Deed::Shot | Deed::Light) {
        closer(&mut g);
    }
    g
}
/// A shot can go a long way, and the two of you would be specks: the ground between you is left
/// out of the picture. You stand and face just as you did.
fn closer(g: &mut Game) {
    let (you, foe) = (&g.mechs[0], &g.mechs[1]);
    let apart = hypot2(foe.x - you.x, foe.z - you.z);
    let want = you.radius() + foe.radius() + BETWEEN * you.ch.scale.max(foe.ch.scale);
    if apart <= want {
        return;
    }
    let by = (you.pos() - foe.pos()) * (1. - want / apart);
    let foe = &mut g.mechs[1];
    (foe.x, foe.y, foe.z) = (foe.x + by.x, foe.y + by.y, foe.z + by.z);
    for f in &mut foe.feet {
        (f.pos, f.from) = (f.pos + by, f.from + by);
    }
    foe.flail = None; // (its ball's where it was)
}
impl Search {
    pub fn new(m: &Moment, rooms: Vec<Room>, feeling: Feeling) -> Search {
        let g = stood(m);
        Search {
            cams: cams(&g, m.did.deed).into_iter().map(|c| (0, c)).collect(),
            games: vec![g],
            rooms,
            next: 0,
            over: m.did.deed == Deed::Stomp,
            alone: false,
            tiny: feeling == Feeling::Apathetic,
            window: [0.; 4],
            best: None,
        }
    }
    /// You over somebody afraid of you: as you stood, or `coming` for them if that's no good.
    pub fn under(m: Option<&Moment>, coming: Game, room: Room) -> Search {
        let games: Vec<Game> = m.map(stood).into_iter().chain([coming]).collect();
        let each = games.iter().enumerate();
        let cams = each.flat_map(|(k, g)| from_under(g).into_iter().map(move |c| (k, c)));
        Search {
            cams: cams.collect(),
            games,
            rooms: vec![room],
            next: 0,
            over: false,
            alone: true,
            tiny: false,
            window: [0.; 4],
            best: None,
        }
    }
    /// Tries the next few; done, what it found (or that nothing would do).
    pub fn step(
        &mut self,
        scene: &mut Scene,
        gl: &mut Gl,
        w: i32,
        h: i32,
    ) -> Option<Option<Found>> {
        let few = if self.alone { 2 * A_FRAME } else { A_FRAME };
        for _ in 0..few {
            let Some((k, cam)) = self.cams.get(self.next) else {
                self.next += 1;
                return Some(self.found(scene, gl, w, h));
            };
            if self.alone {
                let side = w.min(h).min(LOOM);
                let shot = scene.shoot(gl, &self.games[*k], 0, cam, side, side);
                let (v, window) = looms(&shot, self.rooms[0].size());
                // (what really happened, if it's any good at all)
                let real = *k + 1 < self.games.len() && v > REAL_ENOUGH;
                let v = v + real as u8 as f32;
                if self.best.is_none_or(|b| v > b.0) {
                    self.best = Some((v, self.next, 0));
                    self.window = window.map(|x| x as f32 / side as f32);
                }
                self.next += 1;
                continue;
            }
            let (w, h) = (w.min(SMALL.0), h.min(SMALL.1));
            let [a, b] = [0, 1].map(|id| scene.shoot(gl, &self.games[*k], id, cam, w, h));
            let s = Shares::of(&a, &b);
            for (r, room) in self.rooms.iter().enumerate() {
                let size = if self.tiny { (110, 150) } else { room.size() };
                let v = score(&s, self.over, size);
                if self.best.is_none_or(|b| v > b.0) {
                    self.best = Some((v, self.next, r));
                }
            }
            self.next += 1;
        }
        None
    }
    pub fn done(&self) -> bool {
        self.next > self.cams.len()
    }
    /// How good the best was, and whether that's good enough.
    pub fn score(&self) -> (f32, bool) {
        let v = self.best.map_or(0., |b| b.0);
        (v, v >= self.enough())
    }
    fn enough(&self) -> f32 {
        if self.alone {
            0.1
        } else {
            GOOD
        }
    }
    fn found(&self, scene: &mut Scene, gl: &mut Gl, w: i32, h: i32) -> Option<Found> {
        let (_, at, room) = self.best.filter(|b| b.0 >= self.enough())?;
        let (g, cam) = (&self.games[self.cams[at].0], &self.cams[at].1);
        if self.alone {
            let (rw, rh) = self.rooms[0].size();
            let side = w.min(h).min(3 * LOOM);
            let shot = scene.shoot(gl, g, 0, cam, side, side);
            let [x0, x1, y0, y1] = self.window.map(|x| (x * side as f32) as usize);
            let step = 0.75 * g.mechs[0].ch.scale;
            let you = Fig::framed(&shot, (x0, x1, y0, y1), rh, rw, step);
            return Some(Found {
                room,
                you,
                foe: None,
                near: true,
            });
        }
        let (w, h) = (w.min(BIG.0), h.min(BIG.1));
        let [a, b] = [0, 1].map(|id| scene.shoot(gl, g, id, cam, w, h));
        let (wide, tall) = self.rooms[room].size();
        let step = 0.75 * g.mechs[0].ch.scale;
        let (you, foe, near) = Fig::pair(&a, &b, tall, wide, step)?;
        Some(Found {
            room,
            you,
            foe: Some(foe),
            near,
        })
    }
}
/// The cameras worth trying: all round the two of you, but for those behind your back.
fn cams(g: &Game, deed: Deed) -> Vec<Cam> {
    let (you, foe) = (&g.mechs[0], &g.mechs[1]);
    let tall = |m: &Mech| m.geo.height * m.ch.scale * 1.35; // (racks and all)
    let low = you.soles().min(foe.y);
    let high = (you.y + tall(you)).max(foe.y + tall(foe));
    let apart = hypot2(you.x - foe.x, you.z - foe.z);
    let across = apart + you.radius() + foe.radius();
    let at = v3(
        (you.x + foe.x) / 2.,
        (low + high) / 2.,
        (you.z + foe.z) / 2.,
    );
    let r = hypot2(across, high - low) / 2. * 1.1;
    let face = dir_of(you.view_yaw(), 0.);
    // All but a stomp are seen from the side, or a chain's a dot and the foe's in the way.
    let along = v3(foe.x - you.x, 0., foe.z - you.z).norm();
    let from_side = deed != Deed::Stomp;
    let mut out = vec![];
    for up in UP {
        for k in 0..ROUND {
            let a = k as f32 / ROUND as f32 * TAU;
            let to = v3(a.sin() * up.cos(), up.sin(), a.cos() * up.cos());
            let side = !from_side || (up == UP[0] && to.dot(along).abs() < 0.9);
            if side && to.dot(face) > -0.35 {
                out.push(Cam {
                    eye: at + to * (r / (FOV / 2.).sin()),
                    at,
                    fov: FOV,
                    roll: 0.,
                });
            }
        }
    }
    out
}
/// Where a tiny robot would see you from: by your feet, round your front, looking up.
fn from_under(g: &Game) -> Vec<Cam> {
    let you = &g.mechs[0];
    let tall = you.geo.height * you.ch.scale * 1.35;
    // (one that's wide and low is walked round at its width, not under its belly)
    let r = tall.max(you.radius() * 2.2);
    let feet = v3(you.x, you.soles(), you.z);
    let mut out = vec![];
    for k in -2..=2 {
        let a = you.view_yaw() + k as f32 * 0.4;
        for far in [0.5, 0.75] {
            // Coming down, it's seen from under its soles; and from a wall, if its chin's in the
            // way of its eye from the ground.
            for low in if you.air {
                [-0.3, 0., 0.3]
            } else {
                [0.05, 0.25, 0.5]
            } {
                out.push(Cam {
                    eye: feet + v3(a.sin() * far * r, low * tall, a.cos() * far * r),
                    at: feet + v3(0., 0.5 * tall, 0.),
                    fov: LOOM_FOV,
                    roll: 0.,
                });
            }
        }
    }
    out
}
/// How much a view from under you looms, and the window of it to print, the shape of a room
/// `wide` by `tall`: your head's at the top of it, and the rest of you runs off it.
fn looms(s: &Shot, (wide, tall): (usize, usize)) -> (f32, [usize; 4]) {
    let on = |i: usize| s.far[i] < crate::dots::FAR;
    let none = (0., [0; 4]);
    let Some((x0, x1, y0, y1)) = crate::dots::bounds(&[s]) else {
        return none;
    };
    let shape = wide as f32 / tall as f32;
    let (bw, bh) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let h = (bh * 0.8).max(bw * 0.8 / shape);
    let (h, w) = (h.min(s.h as f32 - 1.), h * shape);
    let top = y0 as f32 - h * 0.05;
    if w >= s.w as f32 || top < 0. || top + h > s.h as f32 {
        return none;
    }
    let eyes = (0..s.far.len()).filter(|&i| on(i) && s.eye(i));
    let n = eyes.clone().count() as f32;
    if n == 0. {
        return none;
    }
    let ex = eyes.clone().map(|i| (i % s.w) as f32).sum::<f32>() / n;
    let ey = eyes.map(|i| (i / s.w) as f32).sum::<f32>() / n;
    let mid = (ex + (x0 + x1) as f32 / 2.) / 2.;
    let left = (mid - w / 2.).clamp(0., s.w as f32 - w);
    let (a, b) = (left as usize, (left + w) as usize);
    let (c, d) = (top as usize, (top + h) as usize);
    let body = (c..d)
        .flat_map(|y| (a..b).map(move |x| y * s.w + x))
        .filter(|&i| on(i))
        .count() as f32;
    let full = body / (w * h);
    let k = tall as f32 / h;
    let v = 1. - (full - 0.7).abs() * 1.5
        + 0.5 * (1. - (ey - top) / h)
        + 0.4 * (n * k * k / 50.).min(1.);
    (v, [a, b, c, d])
}
/// How well a picture reads, at the size it would print in a room `wide` by `tall`: how big each
/// of you is, how much of each shows, and whether your eye does; `over`: you're coming down on it,
/// and should look it. `GOOD` or better will do.
fn score(s: &Shares, over: bool, (wide, tall): (usize, usize)) -> f32 {
    if s.w == 0 || s.h == 0 {
        return 0.;
    }
    let k = (wide as f32 / s.w as f32).min(tall as f32 / s.h as f32);
    let dots = |n: usize| n as f32 * k * k;
    let [you, foe] = s.each;
    if you.all == 0 || foe.all == 0 {
        return 0.;
    }
    let shown = |p: &crate::dots::Share| p.seen as f32 / p.all as f32;
    if shown(&you) < 0.6 || shown(&foe) < 0.5 || dots(you.eye) < 1. {
        return 0.;
    }
    let size = |n: usize, enough: f32| (dots(n) / enough).min(1.);
    // (a punch has a chain's length between you: a wide picture, with less of each in it)
    let (a, b) = if over { (2600., 1700.) } else { (2200., 1000.) };
    size(you.seen, a) * shown(&you)
        + size(foe.seen, b) * 0.8 * shown(&foe)
        + 0.2 * (dots(you.eye) / 12.).min(1.)
        + 0.15 * (dots(foe.eye) / 8.).min(1.)
        - if over { 0.6 * s.aside } else { 0. }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dots::Share;
    fn shares(you: Share, foe: Share) -> Shares {
        Shares {
            w: 100,
            h: 100,
            aside: 0.,
            each: [you, foe],
        }
    }
    fn share(all: usize, seen: usize, eye: usize) -> Share {
        Share { all, seen, eye }
    }
    #[test]
    fn a_picture_needs_your_eye_and_most_of_you_both() {
        let room = (110, 150);
        let good = score(
            &shares(share(3000, 3000, 20), share(2000, 1800, 10)),
            true,
            room,
        );
        assert!(good >= GOOD, "{good}");
        for bad in [
            shares(share(3000, 3000, 0), share(2000, 1800, 10)),
            shares(share(3000, 1200, 20), share(2000, 2000, 10)),
            shares(share(3000, 3000, 20), share(2000, 500, 10)),
            shares(share(0, 0, 0), share(2000, 500, 10)),
        ] {
            assert_eq!(score(&bad, true, room), 0.);
        }
        // Bigger is better.
        let small = score(
            &shares(share(900, 900, 20), share(600, 600, 10)),
            true,
            room,
        );
        assert!(small < good);
        // Coming down on it, better over it than off to one side.
        let mut off = shares(share(3000, 3000, 20), share(2000, 1800, 10));
        off.aside = 0.5;
        assert!(score(&off, true, room) < good);
    }
    #[test]
    fn a_stomp_is_seen_from_all_round_your_front_and_a_punch_from_the_side() {
        let mut g = Game::new(3);
        let (day, sky) = (TimeOfDay::Dusk, Weather::Clear);
        let you = Ch::Puncher;
        start_free_play(&mut g, Biome::Dusk, day, sky, 1, 3, you, Diff::Normal, true);
        let (x, z) = (g.p().x, g.p().z);
        let yaw = g.p().view_yaw();
        (g.mechs[1].x, g.mechs[1].z) = (x + yaw.sin() * 40., z + yaw.cos() * 40.);
        let (stomp, punch) = (cams(&g, Deed::Stomp), cams(&g, Deed::Punch));
        assert!(stomp.len() > punch.len() && punch.len() >= 6);
        let along = dir_of(yaw, 0.);
        for c in &punch {
            assert!((c.at - c.eye).norm().dot(along).abs() < 0.9);
        }
        for c in stomp.iter().chain(&punch) {
            assert!(c.eye.y > g.p().y, "never under the ground");
        }
    }
    #[test]
    fn one_shot_from_a_long_way_off_is_brought_nearer_as_it_stood() {
        let mut g = Game::new(3);
        let (day, sky) = (TimeOfDay::Dusk, Weather::Clear);
        start_free_play(
            &mut g,
            Biome::Dusk,
            day,
            sky,
            1,
            3,
            Ch::Kestrel,
            Diff::Normal,
            true,
        );
        let mut foe = g.mechs[1].clone();
        let was = foe.feet[0].pos - foe.pos();
        foe.y += 60.;
        for f in &mut foe.feet {
            f.pos.y += 60.;
        }
        let far = (foe.pos() - g.p().pos()).norm();
        let did = stompy_sim::deeds::Did {
            deed: Deed::Shot,
            foe: Some(foe.key()),
            at: 5.,
        };
        let you = g.p().clone();
        let yaw = foe.view_yaw();
        let g = stood(&Moment {
            did,
            you,
            foe,
            frame: 9,
        });
        let foe = &g.mechs[1];
        let to = foe.pos() - g.p().pos();
        assert!(
            hypot2(to.x, to.z) < 40. && to.norm().dot(far) > 0.999,
            "{to:?}"
        );
        assert!((foe.feet[0].pos - foe.pos() - was).len() < 0.01 && foe.view_yaw() == yaw);
        assert!(cams(&g, Deed::Shot).len() >= 6);
    }
    #[test]
    fn a_frightened_citys_picture_has_your_head_at_its_top_and_runs_off_it() {
        // A tall block with an eye near its top, in a drawing of 240 by 240.
        let n = LOOM as usize;
        let mut s = Shot {
            w: n,
            h: n,
            rgb: vec![0; n * n * 3],
            far: vec![crate::dots::FAR + 1.; n * n],
        };
        for y in 60..200 {
            for x in 70..170 {
                s.far[y * n + x] = 10.;
                if (70..76).contains(&y) && (117..123).contains(&x) {
                    let i = (y * n + x) * 3;
                    (s.rgb[i + 1], s.rgb[i + 2]) = (220, 200);
                }
            }
        }
        let (v, [x0, x1, y0, y1]) = looms(&s, (164, 160));
        assert!(v > REAL_ENOUGH, "{v}");
        assert!((50..60).contains(&y0) && y1 < 200, "{y0} to {y1}");
        assert!(x0 < 120 && x1 > 120, "its eye's in it");
        s.rgb.fill(0);
        assert_eq!(looms(&s, (164, 160)).0, 0., "no eye, no good");
    }
}
