//! Drawing the Hall of Legends (docs/specs/29-legends.md, part 3): the hall itself, the pages on
//! its walls, the great eye, your demigod, and the tiny robots, you among them.
use super::*;
use crate::dots::{Page, H as PH, W as PW};
use crate::hallway::*;
use crate::models::{bot_frame, cultist_posed, BOT_FRAMES as F, CULTIST_SHAPES as N};

/// One page on a wall, and its meshes: dot by dot, then in cells of 1, 2 and 4 dots.
struct Hung {
    page: Page,
    lods: [Option<Mesh>; 4],
}
const CELLS: [usize; 4] = [0, 1, 2, 4];
/// Which of them, from this far off (m).
fn lod(d: f32) -> usize {
    match d {
        d if d < 13. => 0,
        d if d < 27. => 1,
        d if d < 58. => 2,
        _ => 3,
    }
}
/// At most this many made a frame.
const A_FRAME: usize = 2;
#[derive(Default)]
pub struct HallGfx {
    room: Option<[Mesh; 2]>,
    hung: Vec<Option<Hung>>,
}
/// A tiny robot to draw: where, in which shape and frame.
pub struct BotAt {
    pub m: M4,
    pub shape: usize,
    pub frame: usize,
}
pub struct HallView<'a> {
    /// Your demigod's own game: the hall's put round where it stands.
    pub g: &'a Game,
    pub eye: V3,
    pub dir: V3,
    pub panels: &'a [Panel],
    /// The one looked at, lit round its edge.
    pub lit: Option<usize>,
    pub bots: Vec<BotAt>,
    /// Where the great eye looks, and how far open it is.
    pub gaze: V3,
    pub open: f32,
}
const FOV: f32 = 1.05;
const DUSK: [f32; 3] = [0.1, 0.07, 0.15];
const WARM: [f32; 3] = [0.95, 0.72, 0.36];

impl Scene {
    /// A page in panel `k` of `n`, over whatever hung there.
    pub fn hang(&mut self, gl: &Gl, n: usize, k: usize, page: Page) {
        self.hall.hung.resize_with(n, || None);
        let new = Hung {
            page,
            lods: Default::default(),
        };
        if let Some(old) = self.hall.hung[k].replace(new) {
            old.lods.into_iter().flatten().for_each(|m| gl.free(m));
        }
    }
    /// Out of the hall: everything it had goes.
    pub fn close_hall(&mut self, gl: &Gl) {
        let hall = std::mem::take(&mut self.hall);
        hall.room.into_iter().flatten().for_each(|m| gl.free(m));
        for h in hall.hung.into_iter().flatten() {
            h.lods.into_iter().flatten().for_each(|m| gl.free(m));
        }
    }
    pub fn draw_hall(&mut self, gl: &mut Gl, v: &HallView, w: i32, h: i32) {
        let p = v.g.p();
        let o = v3(p.x, p.soles() - STEP_H, p.z);
        let at = M4::t(o.x, o.y, o.z);
        let eye = v.eye + o;
        let right = v.dir.cross(v3(0., 1., 0.)).norm();
        let up = right.cross(v.dir);
        (self.eye, self.look, self.right, self.up) = (eye, v.dir, right, up);
        (self.tan_y, self.aspect) = ((FOV * 0.5).tan(), w as f32 / h as f32);
        let vp = M4::persp(FOV, self.aspect, 0.2, 400.) * M4::look_at(eye, eye + v.dir, up);
        let (ramp, tone) = crate::look::look_for(v.g);
        gl.inside(false);
        gl.begin(w, h, DUSK);
        gl.camera(&vp, eye);
        let l = v3(0.35, 0.8, 0.5).norm();
        let light = |gl: &Gl, near, far| gl.light([l.x, l.y, l.z], [1.; 3], DUSK, near, far);
        light(gl, 30., 210.);
        gl.look(self.cell, &ramp, tone);
        self.frame = self.frame.wrapping_add(1);
        gl.pattern(self.pattern, self.frame);
        gl.world(false);
        gl.depth(true, true);
        gl.mode(Mode::Lit);
        let room = self.hall.room.take().unwrap_or_else(|| {
            let (mut solid, mut lit) = room(v.panels);
            [solid.upload(gl), lit.upload(gl)]
        });
        gl.draw_plain(&room[0], &at);
        gl.mode(Mode::Emissive);
        gl.draw_plain(&room[1], &at);
        self.hall.room = Some(room);
        self.draw_hung(gl, v, &at);
        // Your demigod, then the robots.
        gl.mode(Mode::Lit);
        self.draw_mech(gl, v.g, v.g.player, false);
        let bots = self.bot_meshes(gl);
        let mut each: Vec<Vec<f32>> = vec![vec![]; bots.len()];
        for b in &v.bots {
            let m = at * b.m;
            for p in crate::models::cultist_pupils(b.shape) {
                self.batch.fx(Fx::Disc, true, &(m * p), PUPIL, 1.);
            }
            super::push(&mut each[(b.shape % N) * F + b.frame], &m, [1.; 3], 0.);
        }
        for (k, l) in each.iter().enumerate() {
            gl.draw_inst(&bots[k], l);
        }
        self.bots = Some(bots);
        self.flush(gl);
        // The great eye's seen from the far end: no dusk in front of it.
        light(gl, 1e4, 2e4);
        let to = (v.gaze - EYE).norm();
        let (gx, gy) = (clamp(to.x * 2.2, -1.7, 1.7), clamp(to.y * 1.6, -1.6, 0.6));
        let r = EYE_R * 0.42;
        let m = at
            * M4::t(EYE.x + gx, EYE.y + gy, EYE.z + 0.1)
            * M4::rx(PI / 2.)
            * M4::s(r, 1., r * v.open.max(0.04));
        self.batch.fx(Fx::Disc, true, &m, PUPIL, 1.);
        self.flush(gl);
    }
    fn draw_hung(&mut self, gl: &mut Gl, v: &HallView, at: &M4) {
        let mut hung = std::mem::take(&mut self.hall.hung);
        let mut left = A_FRAME;
        for (k, (p, h)) in v.panels.iter().zip(&mut hung).enumerate() {
            let Some(h) = h else { continue };
            let to = p.c - v.eye;
            if to.dot(v.dir) < -9. {
                continue;
            }
            // Its own mesh for how far it is, or whichever it has till that's made.
            // (a little sign's drawn for its big letters: flat squares do, however near)
            let small = p.size() < 1.;
            let want = if small { 3 } else { lod(to.len()) };
            if h.lods[want].is_none() && (left > 0 || h.lods.iter().all(|l| l.is_none())) {
                left = left.saturating_sub(1);
                h.lods[want] = Some(gl.upload(&h.page.hung(CELLS[want])));
            }
            // (the big ones go as soon as they're not wanted)
            if want > 1 {
                if let Some(m) = h.lods[0].take() {
                    gl.free(m);
                }
            }
            let mesh = h.lods[want].as_ref().or(h.lods.iter().flatten().last());
            if let Some(mesh) = mesh {
                gl.mode(Mode::Emissive);
                gl.both_sides();
                gl.draw_plain(mesh, &(*at * p.frame(if small { 0.03 } else { 0.12 })));
            }
            if v.lit == Some(k) {
                for m in edge(p, 0.35, 0.2, 0.56) {
                    self.batch.fx(Fx::Cube, true, &(*at * m), WARM, 1.);
                }
            }
        }
        gl.mode(Mode::Lit);
        self.hall.hung = hung;
    }
    /// Every shape of tiny robot in each side's paint in every frame (its walk, its cheer, its
    /// walk with its arms up), baked; taken, to be put back.
    pub(super) fn bot_meshes(&mut self, gl: &Gl) -> Vec<Mesh> {
        self.bots.take().unwrap_or_else(|| {
            (0..2 * N * F)
                .map(|k| {
                    let (team, shape, frame) = (k / (N * F), (k / F) % N, k % F);
                    cultist_posed(shape, crate::look::paint(team as u8), bot_frame(frame))
                        .upload(gl)
                })
                .collect()
        })
    }
}
/// The four bars round a page, `out` m from its edge and `thick`, `off` m off the wall.
fn edge(p: &Panel, out: f32, thick: f32, off: f32) -> [M4; 4] {
    // (a little sign's are a little thicker than they'd be, to see them)
    let k = p.size();
    let (out, thick, off) = (out * k, thick * k.powf(0.8), off * k);
    let (w, h) = (PW as f32 * p.dot / 2. + out, PH as f32 * p.dot / 2. + out);
    let turn = M4::basis(p.right(), p.u, p.n);
    let bar = |x: f32, y: f32, sx: f32, sy: f32| {
        let c = p.c + p.right() * x + p.u * y + p.n * off;
        M4::t(c.x, c.y, c.z) * turn * M4::s(sx, sy, thick * 1.6)
    };
    [
        bar(0., h, 2. * w + thick, thick),
        bar(0., -h, 2. * w + thick, thick),
        bar(w, 0., thick, 2. * h),
        bar(-w, 0., thick, 2. * h),
    ]
}
/// The hall: what the light falls on, and what's lit of itself.
fn room(panels: &[Panel]) -> (Builder, Builder) {
    use crate::citygfx::{DARK, PLATE, STEEL};
    let (mut b, mut lit) = (Builder::default(), Builder::default());
    let shade = |c: [f32; 3], k: f32| c.map(|c| c * k);
    let t = |x: f32, y: f32, z: f32| M4::t(x, y, z);
    let paint = crate::look::paint(0);
    let (len, mid) = (DOOR - BACK, (DOOR + BACK) / 2.);
    // The floor: plates, no two rows alike, and down the middle a strip worn pale by little feet.
    let n = (len / 4.) as i32;
    for k in 0..n {
        let z = BACK + (k as f32 + 0.5) * len / n as f32;
        for i in 0..6 {
            let x = (i as f32 - 2.5) * 2. * HALF / 6.;
            let tone = [0.5, 0.58, 0.54, 0.64][((i * 5 + k * 3) % 4) as usize];
            let col = if i == 2 || i == 3 {
                shade(PLATE, tone + 0.3)
            } else {
                shade(STEEL, tone + 0.2)
            };
            let (w, d) = (2. * HALF / 6. - 0.1, len / n as f32 - 0.1);
            b.cube1(t(x, -0.1, z) * M4::s(w, 0.2, d), col);
        }
    }
    b.cube1(t(0., -0.3, mid) * M4::s(2. * HALF, 0.2, len), DARK);
    // The walls: a dark foot, big plates, a band of paint, and the roof with its pipes.
    for s in [-1., 1.] {
        let x = s * (HALF + 0.5);
        b.cube1(
            t(x, HIGH / 2., mid) * M4::s(1., HIGH, len),
            shade(PLATE, 0.62),
        );
        b.cube1(
            t(s * (HALF - 0.1), 0.6, mid) * M4::s(0.4, 1.2, len),
            shade(STEEL, 0.6),
        );
        b.cube1(
            t(s * (HALF - 0.05), 11.5, mid) * M4::s(0.3, 0.5, len),
            paint,
        );
        for (dx, y, d) in [(1.6, 25.4, 1.3), (3.6, 26.4, 0.9)] {
            let x = s * (HALF - dx);
            b.rod(v3(x, y, BACK), v3(x, y, DOOR), d, 8, shade(STEEL, 0.9));
        }
    }
    b.cube1(
        t(0., HIGH + 0.5, mid) * M4::s(2. * HALF, 1., len),
        shade(PLATE, 0.4),
    );
    // A rib between each bay and the next, over the top and down the other side, with a lamp.
    for z in ribs() {
        for s in [-1., 1.] {
            b.bbox(
                t(s * (HALF - 0.6), 11., z),
                v3(1.5, 22., 1.3),
                0.18,
                1.,
                shade(paint, 0.75),
            );
            b.bbox(
                t(s * (HALF - 0.7), 1.1, z),
                v3(2., 2.2, 1.9),
                0.2,
                0.9,
                shade(STEEL, 0.8),
            );
            // The knee, where it turns in under the roof.
            let (a, c) = (v3(s * (HALF - 0.6), 21.6, z), v3(s * (HALF - 5.6), 27., z));
            b.rod(a, c, 1.5, 6, shade(paint, 0.75));
            b.cyl(
                t(a.x, a.y, a.z) * M4::rx(PI / 2.) * M4::s(2.2, 1.6, 2.2),
                STEEL,
                10,
                1.,
            );
            // (a slit of light up the inside of it)
            lit.cube1(
                t(s * (HALF - 1.38), 8.5, z) * M4::s(0.08, 9., 0.22),
                shade(WARM, 0.9),
            );
        }
        b.bbox(
            t(0., 27.2, z),
            v3(2. * HALF - 11., 1.2, 1.3),
            0.15,
            1.,
            shade(paint, 0.75),
        );
        lit.cube1(t(0., 26.55, z) * M4::s(7., 0.1, 0.5), WARM);
    }
    // Round every page a frame, and what holds the leaning ones off the wall.
    for p in panels {
        for m in edge(p, 0.35, 0.5, 0.14) {
            b.cube1(m, shade(STEEL, 1.05));
        }
        let (w, h) = (PW as f32 * p.dot, PH as f32 * p.dot);
        let (w, h) = (w + 0.7 * p.size(), h + 0.7 * p.size());
        let deep = 0.4 * p.size();
        let back = p.c - p.n * (deep / 2.);
        let turn = M4::basis(p.right(), p.u, p.n);
        b.cube1(t(back.x, back.y, back.z) * turn * M4::s(w, h, deep), DARK);
        if p.u.y < 0.97 {
            for x in [-0.36, 0.36] {
                let a = p.c + p.right() * (x * w) + p.u * (h * 0.42);
                let wall = v3(a.x - p.n.x.signum() * 3.2, a.y + 0.8, a.z);
                b.rod(a, wall, 0.3, 6, STEEL);
            }
        }
    }
    // The end wall and its great eye: a socket of rings, bolted on, a dark ball in it.
    b.cube1(
        t(0., HIGH / 2., BACK - 0.5) * M4::s(2. * HALF, HIGH, 1.),
        shade(PLATE, 0.5),
    );
    let flat = |z: f32, d: f32, deep: f32| t(0., EYE.y, z) * M4::rx(PI / 2.) * M4::s(d, deep, d);
    b.cyl(
        flat(BACK + 0.4, EYE_R * 2.7, 0.9),
        shade(paint, 0.8),
        24,
        0.96,
    );
    b.cyl(
        flat(BACK + 0.9, EYE_R * 2.25, 0.9),
        shade(STEEL, 0.9),
        24,
        0.96,
    );
    b.cyl(flat(BACK + 1.1, EYE_R * 2., 0.9), DARK, 24, 1.);
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12. * TAU;
        let r = EYE_R * 1.24;
        b.cyl(
            t(a.sin() * r, EYE.y + a.cos() * r, BACK + 0.95)
                * M4::rx(PI / 2.)
                * M4::s(0.6, 0.4, 0.6),
            STEEL,
            6,
            1.,
        );
    }
    // Two fat pipes down from it into the step: whatever it is, it's plugged in.
    for s in [-1., 1.] {
        let (a, c) = (
            v3(s * EYE_R * 0.9, EYE.y - EYE_R, BACK + 0.8),
            v3(s * 7.2, 0.4, BACK + 1.6),
        );
        b.rod(a, c, 1.1, 8, shade(STEEL, 0.8));
        b.rod(c, v3(s * 5.4, 0.35, -6.), 1.1, 8, shade(STEEL, 0.8));
    }
    // The step it stands on, lit round its edge.
    b.cyl(
        t(0., STEP_H / 2., 0.) * M4::s(STEP_R * 2., STEP_H, STEP_R * 2.),
        shade(PLATE, 0.8),
        28,
        0.98,
    );
    lit.cyl(
        t(0., 0.14, 0.) * M4::s(STEP_R * 2.03, 0.12, STEP_R * 2.03),
        WARM,
        28,
        1.,
    );
    // The way you came in: small, as you are, and bright outside.
    b.cube1(
        t(0., HIGH / 2., DOOR + 0.5) * M4::s(2. * HALF, HIGH, 1.),
        // (it faces away from the light)
        shade(PLATE, 1.1),
    );
    for s in [-1., 1.] {
        b.bbox(
            t(s * 1.9, 1.6, DOOR - 0.2),
            v3(0.7, 3.2, 0.9),
            0.1,
            1.,
            paint,
        );
    }
    b.bbox(t(0., 3.4, DOOR - 0.2), v3(4.8, 0.7, 1.), 0.1, 1., paint);
    lit.cube1(t(0., 1.5, DOOR - 0.02) * M4::s(3.1, 3., 0.1), WARM);
    (b, lit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_halls_cheap_enough_to_walk_round_in() {
        let (b, lit) = room(&panels());
        assert!(
            b.tris() + lit.tris() < 10_000,
            "{} {}",
            b.tris(),
            lit.tris()
        );
    }
    #[test]
    fn a_page_is_plainer_the_further_off() {
        assert_eq!([2., 20., 40., 90.].map(lod), [0, 1, 2, 3]);
    }
}
