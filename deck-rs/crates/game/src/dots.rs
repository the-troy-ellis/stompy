//! A page printed in dots (docs/specs/28-printed-in-dots.md): one grid of 256 by 160 for the
//! words and the pictures, four sizes of dot, a few flat inks on a dark page. A page is worked
//! out once into flat polygons, and printing it is only how much of them is drawn.
use crate::gl::{Gl, Mesh, Mode};
use crate::hud::{glyph, Col};
use crate::scene::Shot;
use stompy_sim::math::*;

pub const W: usize = 256;
pub const H: usize = 160;
/// The print head's height: a line of print is this many dots deep.
pub const HEAD: usize = 8;
pub const LINES: usize = H / HEAD;

pub const PAPER: Col = [0.11, 0.106, 0.149];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// You, and what's picked.
    Yellow,
    /// The other side.
    Orange,
    /// The facts, and the robots' eyes.
    White,
    /// A frightened city's.
    Red,
    /// A long way off.
    Grey,
}
impl Ink {
    fn col(self) -> Col {
        match self {
            Ink::Yellow => [0.914, 0.812, 0.2],
            Ink::Orange => [0.878, 0.439, 0.235],
            Ink::White => [0.91, 0.91, 0.878],
            Ink::Red => [0.753, 0.188, 0.122],
            Ink::Grey => [0.56, 0.54, 0.5],
        }
    }
}
/// A dot's size, 1 to 4, for how much ink (0 to 1); none under the least.
fn size(t: f32) -> u8 {
    match t {
        t if t <= 0.05 => 0,
        t if t < 0.3 => 1,
        t if t < 0.55 => 2,
        t if t < 0.8 => 3,
        _ => 4,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    None,
    Body,
    /// Where one part of it stands in front of another: left bare, so the parts read.
    Edge,
    Eye,
}
/// A figure cut out of a small drawing of a model: how much ink each dot takes, and what it is.
pub struct Fig {
    pub w: usize,
    pub h: usize,
    ink: Vec<f32>,
    part: Vec<Part>,
    /// It runs on off its edges, which are no outline of it.
    on: bool,
}
/// What's in a drawing: from x, to x, from y, to y.
pub type Bounds = (usize, usize, usize, usize);
pub fn bounds(shots: &[&Shot]) -> Option<Bounds> {
    let (sw, sh) = (shots[0].w, shots[0].h);
    let (mut x0, mut x1, mut y0, mut y1) = (sw, 0, sh, 0);
    for y in 0..sh {
        for x in 0..sw {
            if shots.iter().any(|s| s.far[y * sw + x] < FAR) {
                (x0, x1) = (x0.min(x), x1.max(x + 1));
                (y0, y1) = (y0.min(y), y1.max(y + 1));
            }
        }
    }
    (x1 > x0 && y1 > y0).then_some((x0, x1, y0, y1))
}
impl Shot {
    /// Whether it's there at pixel `i`, and nothing of `front` before it.
    fn shows(&self, front: Option<&Shot>, i: usize) -> bool {
        self.far[i] < FAR && front.is_none_or(|f| self.far[i] <= f.far[i])
    }
    /// (a demigod's pupils and a robot's are teal light, and nothing else is)
    pub fn eye(&self, i: usize) -> bool {
        let c = [0, 1, 2].map(|c| self.rgb[i * 3 + c] as f32);
        c[1] > 150. && c[2] > 125. && c[0] < c[1] * 0.75
    }
}
/// How many pixels of one of two there are, how many show, and how many of those are its eye.
#[derive(Clone, Copy, Debug, Default)]
pub struct Share {
    pub all: usize,
    pub seen: usize,
    pub eye: usize,
}
/// Two seen from one place: the crop that holds them, and each one's share of it.
pub struct Shares {
    pub w: usize,
    pub h: usize,
    /// How far to one side of each other their middles are, of the crop's width.
    pub aside: f32,
    pub each: [Share; 2],
}
impl Shares {
    pub fn of(a: &Shot, b: &Shot) -> Shares {
        let (x0, x1, y0, y1) = bounds(&[a, b]).unwrap_or_default();
        let share = |s: &Shot, front: &Shot| {
            let mut n = Share::default();
            for i in (0..s.far.len()).filter(|&i| s.far[i] < FAR) {
                let shows = s.shows(Some(front), i);
                n.all += 1;
                n.seen += shows as usize;
                n.eye += (shows && s.eye(i)) as usize;
            }
            n
        };
        let mid = |s: &Shot| {
            let on = (0..s.far.len()).filter(|&i| s.far[i] < FAR);
            on.clone().map(|i| (i % s.w) as f32).sum::<f32>() / on.count().max(1) as f32
        };
        Shares {
            aside: (mid(a) - mid(b)).abs() / (x1 - x0).max(1) as f32,
            w: x1 - x0,
            h: y1 - y0,
            each: [share(a, b), share(b, a)],
        }
    }
}
/// How much of a dot a figure must cover to print there.
const COVER: f32 = 0.42;
impl Fig {
    /// `shot` cropped to what's in it and brought to `h` dots tall, or `wide` across if that
    /// comes first. `step`: how far (m) one part must stand behind another to be a line.
    pub fn of(shot: &Shot, h: usize, wide: usize, step: f32) -> Option<Fig> {
        Some(Fig::crop(shot, bounds(&[shot])?, h, wide, step, None))
    }
    /// Two in one picture, each cut where the other's in front: both on the crop that holds them,
    /// and whether the first is the nearer.
    pub fn pair(a: &Shot, b: &Shot, h: usize, wide: usize, step: f32) -> Option<(Fig, Fig, bool)> {
        let all = bounds(&[a, b])?;
        let far = |s: &Shot| {
            let on = s.far.iter().filter(|&&f| f < FAR);
            on.clone().sum::<f32>() / on.count().max(1) as f32
        };
        Some((
            Fig::crop(a, all, h, wide, step, Some(b)),
            Fig::crop(b, all, h, wide, step, Some(a)),
            far(a) <= far(b),
        ))
    }
    fn crop(
        shot: &Shot,
        (x0, x1, y0, y1): Bounds,
        h: usize,
        wide: usize,
        step: f32,
        front: Option<&Shot>,
    ) -> Fig {
        let sw = shot.w;
        let on = |x: usize, y: usize| shot.shows(front, y * sw + x);
        let (bw, bh) = ((x1 - x0) as f32, (y1 - y0) as f32);
        let k = (h as f32 / bh).min(wide as f32 / bw);
        let w = ((bw * k).round() as usize).max(1);
        let h = ((bh * k).round() as usize).max(1);
        let n = w * h;
        let (mut lum, mut far) = (vec![0f32; n], vec![FAR; n]);
        let mut part = vec![Part::None; n];
        // Each dot takes the middle of what's under it.
        let span = |i: usize, n: usize, a: usize, b: usize| {
            let p = a + i * (b - a) / n;
            p..(a + (i + 1) * (b - a) / n).max(p + 1).min(b.max(p + 1))
        };
        for y in 0..h {
            for x in 0..w {
                let (mut all, mut hit, mut eye) = (0f32, 0f32, 0f32);
                let (mut l, mut d) = (0f32, 0f32);
                for sy in span(y, h, y0, y1) {
                    for sx in span(x, w, x0, x1) {
                        all += 1.;
                        if !on(sx, sy) {
                            continue;
                        }
                        let i = sy * sw + sx;
                        let c = [0, 1, 2].map(|c| shot.rgb[i * 3 + c] as f32);
                        hit += 1.;
                        l += 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
                        d += shot.far[i];
                        eye += shot.eye(i) as u8 as f32;
                    }
                }
                if hit < all * COVER {
                    continue;
                }
                let i = y * w + x;
                (lum[i], far[i]) = (l / hit / 255., d / hit);
                part[i] = if eye > hit * 0.3 {
                    Part::Eye
                } else {
                    Part::Body
                };
            }
        }
        // The lines between its parts, on the one behind.
        let deep = far.clone();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if part[i] != Part::Body {
                    continue;
                }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                    let (a, b) = (x as i32 + dx, y as i32 + dy);
                    let inside = a >= 0 && b >= 0 && a < w as i32 && b < h as i32;
                    inside && deep[i] - deep[b as usize * w + a as usize] > step
                });
                if near {
                    part[i] = Part::Edge;
                }
            }
        }
        // From its own darkest to its own lightest, whatever its paint.
        let mut all: Vec<f32> = (0..n)
            .filter(|&i| part[i] != Part::None)
            .map(|i| lum[i])
            .collect();
        all.sort_by(f32::total_cmp);
        let at = |q: f32| all[((all.len() - 1) as f32 * q) as usize];
        let (lo, hi) = if all.is_empty() {
            (0., 1.)
        } else {
            (at(0.04), at(0.97))
        };
        let ink = lum
            .iter()
            .map(|l| ((l - lo) / (hi - lo + 1e-4)).clamp(0., 1.))
            .collect();
        Fig {
            w,
            h,
            ink,
            part,
            on: false,
        }
    }
    /// A window of a drawing (from x, to x, from y, to y), whatever's cut off by its edges.
    pub fn framed(shot: &Shot, all: Bounds, h: usize, wide: usize, step: f32) -> Fig {
        Fig {
            on: true,
            ..Fig::crop(shot, all, h, wide, step, None)
        }
    }
    /// Turned a quarter: laid on its back.
    pub fn laid(self) -> Fig {
        let (w, h) = (self.h, self.w);
        let at = |x: usize, y: usize| x * self.w + (self.w - 1 - y);
        let each = || (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)));
        Fig {
            w,
            h,
            on: self.on,
            ink: each().map(|(x, y)| self.ink[at(x, y)]).collect(),
            part: each().map(|(x, y)| self.part[at(x, y)]).collect(),
        }
    }
    /// Upside down.
    pub fn over(mut self) -> Fig {
        self.ink.reverse();
        self.part.reverse();
        self
    }
    /// A solid block (tests, where there's nothing to draw with).
    /// Where it is on its crop: from x, to x, from y, to y.
    pub fn span(&self) -> [i32; 4] {
        let mut b = [self.w, 0, self.h, 0];
        for (i, _) in self.part.iter().enumerate().filter(|p| *p.1 != Part::None) {
            let (x, y) = (i % self.w, i / self.w);
            b = [b[0].min(x), b[1].max(x + 1), b[2].min(y), b[3].max(y + 1)];
        }
        b.map(|v| v as i32)
    }
    #[cfg(test)]
    pub fn block(w: usize, h: usize) -> Fig {
        Fig {
            w,
            h,
            on: false,
            ink: vec![1.; w * h],
            part: vec![Part::Body; w * h],
        }
    }
}
/// Past this (m) there's nothing: the page behind the model.
pub const FAR: f32 = 1500.;

/// How a figure takes the ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Take {
    /// Shaded: thick (0.4) to thin (1.4).
    Shade(f32),
    /// One size of dot all over, but its lines.
    Flat(f32),
    /// Its outline and its eye, its lines faint, and only a glint of the rest of it.
    Line,
    /// Cut out of the light behind it, its lines and eye lit.
    Dark,
}

#[derive(Clone, Debug)]
pub struct Page {
    ink: Vec<f32>,
    col: Vec<Ink>,
}
/// The same dots, whatever ink they were worked out from.
impl PartialEq for Page {
    fn eq(&self, o: &Page) -> bool {
        (0..W * H).all(|i| {
            let (a, b) = (size(self.ink[i]), size(o.ink[i]));
            a == b && (a == 0 || self.col[i] == o.col[i])
        })
    }
}
/// Every ink, in the order a saved page counts them (add at the end).
const INKS: [Ink; 5] = [Ink::Yellow, Ink::Orange, Ink::White, Ink::Red, Ink::Grey];
impl Default for Page {
    fn default() -> Page {
        Page {
            ink: vec![0.; W * H],
            col: vec![Ink::White; W * H],
        }
    }
}
impl Page {
    /// The page as text, a character a dot, a line a row: how a legend is kept (`hall.rs`).
    pub fn text_of(&self) -> String {
        let mut s = String::with_capacity((W + 1) * H);
        for (i, &t) in self.ink.iter().enumerate() {
            let ink = INKS.iter().position(|&c| c == self.col[i]).unwrap() as u8;
            s.push(match size(t) {
                0 => '.',
                n => (b'A' + ink * 4 + n - 1) as char,
            });
            if i % W == W - 1 {
                s.push('\n');
            }
        }
        s
    }
    /// A kept page; none if it isn't one.
    pub fn parse(s: &str) -> Option<Page> {
        let mut p = Page::default();
        let mut rows = 0;
        for (y, row) in s.lines().enumerate() {
            if y >= H || row.len() != W {
                return None;
            }
            rows += 1;
            for (x, c) in row.bytes().enumerate().filter(|c| c.1 != b'.') {
                let k = c.checked_sub(b'A')?;
                let t = [0.2, 0.4, 0.7, 1.][k as usize % 4];
                p.dot(x as i32, y as i32, t, *INKS.get(k as usize / 4)?);
            }
        }
        (rows == H).then_some(p)
    }
    pub fn dot(&mut self, x: i32, y: i32, t: f32, c: Ink) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            let i = y as usize * W + x as usize;
            (self.ink[i], self.col[i]) = (t, c);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, t: f32, c: Ink) {
        for b in y..y + h {
            for a in x..x + w {
                self.dot(a, b, t, c);
            }
        }
    }
    /// Words, `k` dots to a font pixel. `t` 0 cuts them out of what's there.
    pub fn text(&mut self, x: i32, y: i32, k: i32, s: &str, t: f32, c: Ink) {
        for (n, ch) in s.chars().enumerate() {
            let Some(g) = glyph(ch) else { continue };
            for (i, _) in g.iter().enumerate().filter(|(_, &b)| b == b'#') {
                let (q, r) = (i as i32 % 5, i as i32 / 5);
                self.rect(x + (n as i32 * 6 + q) * k, y + r * k, k, k, t, c);
            }
        }
    }
    /// A figure, its left edge at `x`, standing on row `foot`; `gap` bare dots kept round it.
    pub fn put(&mut self, f: &Fig, x: i32, foot: i32, take: Take, c: Ink, eye: Ink, gap: i32) {
        let y = foot - f.h as i32;
        let part = |a: i32, b: i32| {
            if a < 0 || b < 0 || a >= f.w as i32 || b >= f.h as i32 {
                Part::None
            } else {
                f.part[b as usize * f.w + a as usize]
            }
        };
        for b in -gap..f.h as i32 + gap {
            for a in -gap..f.w as i32 + gap {
                let near =
                    || (-gap..=gap).any(|q| (-gap..=gap).any(|p| part(a + p, b + q) != Part::None));
                if part(a, b) == Part::None && gap > 0 && near() {
                    self.dot(x + a, y + b, 0., c);
                }
            }
        }
        for b in 0..f.h as i32 {
            for a in 0..f.w as i32 {
                let p = part(a, b);
                if p == Part::None {
                    continue;
                }
                let rim = || {
                    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(p, q)| {
                        let (a, b) = (a + p, b + q);
                        let off = a < 0 || b < 0 || a >= f.w as i32 || b >= f.h as i32;
                        part(a, b) == Part::None && !(f.on && off)
                    })
                };
                let i = b as usize * f.w + a as usize;
                let (t, c) = match (p, take) {
                    (Part::Eye, _) => (1., eye),
                    (Part::Edge, Take::Shade(_) | Take::Flat(_)) => (0., c),
                    (_, Take::Shade(g)) => (0.12 + 0.88 * f.ink[i].powf(g), c),
                    (_, Take::Flat(t)) => (t, c),
                    (_, Take::Line) if rim() => (1., c),
                    (Part::Edge, _) => (0.35, c),
                    (_, Take::Line) if f.ink[i] > 0.72 => (0.2, c),
                    _ => (0., c),
                };
                self.dot(x + a, y + b, t, c);
            }
        }
    }
    /// A lump of ore with bites out of it, held up to be eaten, and its crumbs.
    pub fn lunch(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        let bite = r as f32 * 0.42;
        let bites = [(0.55, -0.75), (0.05, -1.05)].map(|(a, b)| (a * r as f32, b * r as f32));
        for b in -r - 2..=r + 2 {
            for a in -r - 2..=r + 2 {
                let (p, q) = (a as f32, b as f32);
                // (lumpy: its edge in and out a little)
                let edge = r as f32 + (q.atan2(p) * 5.).sin() * 0.9;
                if hypot2(p, q) > edge + 1.5 {
                    continue;
                }
                let gone = bites.iter().any(|&(u, v)| hypot2(p - u, q - v) < bite);
                let t = if gone || hypot2(p, q) > edge {
                    0.
                } else {
                    0.75 - 0.35 * (p + q) / r as f32
                };
                self.dot(x + a, y + b, t, c);
            }
        }
        for (a, b) in [(-3, 5), (4, 7), (0, 11), (7, 13), (-6, 14)] {
            self.dot(x + a, y + r + b, 0.6, c);
        }
    }
    /// The page as polygons, in the order a print head lays them down: a line of eight rows at a
    /// time, there and back.
    fn tris(&self) -> (Vec<f32>, Vec<i32>) {
        // Each size as rectangles on a dot's five by five cell: x, y, w, h.
        const SHAPE: [&[[f32; 4]]; 5] = [
            &[],
            &[[2., 2., 1., 1.]],
            &[[1., 2., 3., 1.], [2., 1., 1., 3.]],
            &[[1., 1., 3., 3.]],
            &[[0., 1., 5., 3.], [1., 0., 3., 5.]],
        ];
        let (mut v, mut ends) = (vec![], vec![]);
        for line in 0..LINES {
            for q in 0..W {
                let x = if line % 2 == 0 { q } else { W - 1 - q };
                for y in line * HEAD..(line + 1) * HEAD {
                    let i = y * W + x;
                    let c = self.col[i].col();
                    for r in SHAPE[size(self.ink[i]) as usize] {
                        let (x0, y0) = (x as f32 + r[0] / 5., y as f32 + r[1] / 5.);
                        let (x1, y1) = (x0 + r[2] / 5., y0 + r[3] / 5.);
                        for (a, b) in [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)] {
                            v.extend_from_slice(&[a, b, 0., 0., 0., 1., c[0], c[1], c[2]]);
                        }
                    }
                }
            }
            ends.push((v.len() / 9) as i32);
        }
        (v, ends)
    }
    /// The page as it hangs on a wall (docs/specs/29-legends.md), its back and all, in its own
    /// dots, x right and y down. `cell` 0: dot by dot, close to; else in flat cells that many
    /// dots across, for further off, where single dots would crawl.
    pub fn hung(&self, cell: usize) -> Vec<f32> {
        let mut v = vec![];
        let mut rect = |x0: f32, y0: f32, x1: f32, y1: f32, z: f32, c: Col| {
            for (a, b) in [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)] {
                v.extend_from_slice(&[a, b, z, 0., 0., 1., c[0], c[1], c[2]]);
            }
        };
        rect(0., 0., W as f32, H as f32, 0., PAPER);
        if cell == 0 {
            // (a square each: on a wall nobody sees a dot's corners)
            const WIDE: [f32; 5] = [0., 0.24, 0.44, 0.64, 0.92];
            for (i, &t) in self.ink.iter().enumerate().filter(|t| size(*t.1) > 0) {
                let half = WIDE[size(t) as usize] / 2.;
                let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
                let c = self.col[i].col();
                rect(x - half, y - half, x + half, y + half, HUNG, c);
            }
            return v;
        }
        // How much of its cell each size of dot fills, as the eye has it.
        const FILL: [f32; 5] = [0., 0.14, 0.32, 0.5, 0.88];
        let tone = |x: usize, y: usize| {
            let mut c = [0f32; 3];
            for b in y..y + cell {
                for a in x..x + cell {
                    let i = b * W + a;
                    let (k, ink) = (FILL[size(self.ink[i]) as usize], self.col[i].col());
                    for n in 0..3 {
                        c[n] += PAPER[n] + (ink[n] - PAPER[n]) * k;
                    }
                }
            }
            // (in steps, so cells alike run together)
            c.map(|c| (c / (cell * cell) as f32 * 14.).round() as u8)
        };
        let bare = tone_of(PAPER);
        for y in (0..H).step_by(cell) {
            let mut x = 0;
            while x < W {
                let c = tone(x, y);
                let from = x;
                while x < W && tone(x, y) == c {
                    x += cell;
                }
                if c != bare {
                    let at = [from, y, x, y + cell].map(|n| n as f32);
                    rect(at[0], at[1], at[2], at[3], HUNG, c.map(|c| c as f32 / 14.));
                }
            }
        }
        v
    }
    #[cfg(test)]
    pub fn inked(&self) -> usize {
        self.ink.iter().filter(|&&t| size(t) > 0).count()
    }
}

/// How far a hung page's dots stand off its back (m).
const HUNG: f32 = 0.03;
fn tone_of(c: Col) -> [u8; 3] {
    c.map(|c| (c * 14.).round() as u8)
}
/// A page on its way out of the printer.
pub struct Print {
    mesh: Mesh,
    /// Vertices laid down by the end of each line.
    ends: Vec<i32>,
}
impl Print {
    pub fn new(gl: &Gl, p: &Page) -> Print {
        let (v, ends) = p.tris();
        Print {
            mesh: gl.upload(&v),
            ends,
        }
    }
    /// Draws the first `lines` lines (the last of them part way along), on a cleared page.
    /// `kick`: dots it's jumped up.
    pub fn draw(&self, gl: &mut Gl, w: i32, h: i32, lines: f32, kick: f32) {
        let n = lines.clamp(0., LINES as f32);
        let k = (n as usize).min(LINES - 1);
        let from = if k == 0 { 0 } else { self.ends[k - 1] };
        let part = ((self.ends[k] - from) as f32 * (n - k as f32)) as i32 / 3 * 3;
        let c = cell(w, h);
        let (x, y) = (
            ((w as f32 - W as f32 * c) / 2.).floor(),
            ((h as f32 - H as f32 * c) / 2.).floor(),
        );
        gl.mode(Mode::Hud);
        gl.camera(&M4::ortho(0., w as f32, h as f32, 0., -1., 1.), V3::ZERO);
        let at = M4::t(x, y - kick * c, 0.) * M4::s(c, c, 1.);
        gl.draw_first(&self.mesh, from + part, &at);
    }
    pub fn free(self, gl: &Gl) {
        gl.free(self.mesh);
    }
}
/// A dot's cell in pixels: the biggest whole number of them the page fits at.
pub fn cell(w: i32, h: i32) -> f32 {
    (w / W as i32).min(h / H as i32).max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_deck_gets_five_pixels_a_dot() {
        assert_eq!(cell(1280, 800), 5.);
        assert_eq!(cell(1920, 1080), 6.);
        assert_eq!(cell(200, 100), 1.);
    }
    #[test]
    fn a_hung_page_costs_less_the_further_off_it_is() {
        let mut p = Page::default();
        assert_eq!(p.hung(2).len(), 6 * 9, "a bare one's only its back");
        p.text(4, 4, 3, "IT STOOD ON THREE", 1., Ink::Yellow);
        p.rect(20, 60, 100, 80, 0.6, Ink::Orange);
        let n = [0, 1, 2, 4].map(|c| p.hung(c).len());
        assert!(n.windows(2).all(|w| w[1] < w[0]), "{n:?}");
    }
    #[test]
    fn it_prints_every_dot_a_line_at_a_time() {
        let mut p = Page::default();
        p.rect(0, 0, W as i32, H as i32, 0.5, Ink::Yellow);
        let (v, ends) = p.tris();
        assert_eq!(ends.len(), LINES);
        assert_eq!(v.len() / 9, W * H * 12);
        assert_eq!(*ends.last().unwrap() as usize, v.len() / 9);
        assert!(ends
            .windows(2)
            .all(|e| e[1] - e[0] == (W * HEAD * 12) as i32));
        // Nothing drawn outside the page.
        assert!(v.chunks(9).all(|c| (0. ..=W as f32).contains(&c[0])));
        assert!(v.chunks(9).all(|c| (0. ..=H as f32).contains(&c[1])));
    }
    #[test]
    fn a_figure_is_cropped_and_brought_to_size() {
        // A block of 20 by 40 in a drawing of 100 by 100, its right half behind its left.
        let (w, h) = (100, 100);
        let (mut rgb, mut far) = (vec![0u8; w * h * 3], vec![FAR + 1.; w * h]);
        for y in 30..70 {
            for x in 50..70 {
                far[y * w + x] = if x < 60 { 10. } else { 12. };
                rgb[(y * w + x) * 3] = 200;
            }
        }
        let shot = Shot { w, h, rgb, far };
        let f = Fig::of(&shot, 20, 100, 0.5).unwrap();
        assert_eq!((f.w, f.h), (10, 20));
        assert_eq!(f.part[4], Part::Body);
        assert_eq!(
            f.part[5],
            Part::Edge,
            "a line where a part stands behind another"
        );
        assert_eq!(f.part[6], Part::Body);
        // Too wide: brought to the width instead.
        let f = Fig::of(&shot, 20, 5, 0.5).unwrap();
        assert_eq!((f.w, f.h), (5, 10));
        let f = f.laid();
        assert_eq!((f.w, f.h), (10, 5));
    }
    #[test]
    fn a_gap_is_kept_round_a_figure() {
        let mut p = Page::default();
        p.rect(0, 0, 40, 40, 1., Ink::Orange);
        p.put(
            &Fig::block(10, 10),
            10,
            20,
            Take::Flat(1.),
            Ink::Yellow,
            Ink::White,
            2,
        );
        assert_eq!(p.inked(), 40 * 40 - 14 * 14 + 10 * 10);
    }
}
