//! Drawing the cities: furnaces, surgeons, buildings mid-print, tubes, boulders; up at a surgeon,
//! its gaze, BUILD's plan and the rings round your demigods in range
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use stompy_sim::city::{City, FURNACE_R};
use stompy_sim::print::{self, Building, Kind};

/// The molten colours: the furnace's pool and the tubes, dim to bright.
const MOLTEN: [f32; 3] = [1., 0.42, 0.08];
const HOT: [f32; 3] = [1., 0.86, 0.42];
/// How fast the pulses run down the tubes (m/s).
const PULSE: f32 = 9.;

fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

impl Scene {
    pub(super) fn draw_cities(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        use stompy_sim::city;
        if g.cities.is_empty() {
            return;
        }
        let cm = self
            .cities
            .take()
            .unwrap_or_else(|| crate::citygfx::build(gl));
        for (c, city) in g.cities.iter().enumerate() {
            if hypot2(city.pos.x - eye.x, city.pos.z - eye.z) > fog_far + 120. {
                continue;
            }
            self.draw_city(gl, g, &cm, c, city, eye);
        }
        // Ore boulders.
        let rock = PALS[g.biome.i()].rock;
        let ore = [0, 1, 2].map(|k| (rock[k] * 1.4 + 0.12).min(1.));
        for (k, b) in g.boulders.iter().enumerate() {
            let n = city::ore_in(g, k);
            if n == 0 {
                continue;
            }
            let r = b.r(n);
            let m = M4::t(b.pos.x, b.pos.y, b.pos.z)
                * M4::ry(k as f32 * 1.7)
                * M4::s(r * 2.2, r * 1.7, r * 2.);
            self.batch.fx(Fx::Rock, false, &m, ore, 0.);
        }
        // Up at a surgeon: its gaze; BUILD's plan; rings round your demigods in range.
        if let Some(c) = g.surgeon() {
            self.draw_up(gl, g, &cm, c);
        }
        self.cities = Some(cm);
    }

    fn draw_city(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &crate::citygfx::CityMeshes,
        c: usize,
        city: &City,
        eye: V3,
    ) {
        use crate::citygfx::{along, elbow, head_pupils, NOZZLE};
        let t = city.team.min(1) as usize;
        let one = [1., 1., 1.];
        let o = city.pos;
        gl.draw(&cm.furnace[t], &M4::t(o.x, o.y, o.z), one, 0.);
        // The mouth: brighter the more metal in it, flaring when something goes in.
        let full = (city.furnace.metal / 80.).clamp(0., 1.);
        let fl = city.furnace.flare * city.furnace.flare_k;
        let pool = mixc(mixc([0.5, 0.15, 0.04], MOLTEN, full), HOT, fl);
        gl.draw(&cm.mouth, &M4::t(o.x, o.y, o.z), pool, 1.);
        // The flame: a few tongues in the city's colour, flickering, taller in a flare.
        let paint = crate::look::paint(city.team);
        let flame = mixc(paint, HOT, 0.35);
        for k in 0..5 {
            let a = k as f32 * 1.26 + c as f32;
            let w = g.time * (5. + k as f32 * 0.7) + a * 3.;
            let h = 3. + 1.5 * w.sin() + 4. * fl + 2. * full;
            let r = if k == 0 { 0. } else { 2.4 };
            let at = o + v3(a.sin() * r, stompy_sim::city::FURNACE_H + 0.7, a.cos() * r);
            let m = M4::t(at.x, at.y, at.z) * M4::ry(w * 0.3) * M4::s(1.6, h, 1.6);
            gl.draw(&cm.flame, &m, flame, 1.);
        }
        // The column, and the head turned to look at the gaze.
        let s = &city.surgeon;
        gl.draw(&cm.column[t], &M4::t(o.x, o.y, o.z), one, 0.);
        let top = s.top() + v3(0., 2.5, 0.);
        let to = s.gaze - top;
        let yaw = to.x.atan2(to.z);
        let pitch = (-to.y).atan2(hypot2(to.x, to.z)).clamp(0., 1.2) - 0.35;
        let hm = M4::t(top.x, top.y, top.z) * M4::ry(yaw) * M4::rx(pitch.max(0.));
        gl.draw(&cm.head[t], &hm, one, 0.);
        for p in head_pupils() {
            self.batch.fx(Fx::Disc, true, &(hm * p), PUPIL, 1.);
        }
        // The arms, each bent to its tip.
        for (k, a) in s.arms.iter().enumerate() {
            let sh = print::shoulder(o, k);
            let wrist = a.tip + v3(0., NOZZLE, 0.);
            let el = elbow(sh, wrist);
            let out = v3(wrist.x - sh.x, 0., wrist.z - sh.z);
            let side = if out.len() > 1e-3 {
                v3(out.z, 0., -out.x).norm()
            } else {
                v3(1., 0., 0.)
            };
            gl.draw(&cm.upper[t], &along(sh, (el - sh).norm(), side), one, 0.);
            gl.draw(&cm.lower[t], &along(el, (wrist - el).norm(), side), one, 0.);
            let ny = out.x.atan2(out.z);
            gl.draw(
                &cm.nozzle[t],
                &(M4::t(a.tip.x, a.tip.y, a.tip.z) * M4::ry(ny)),
                one,
                0.,
            );
            // Printing: a molten bead at the nozzle.
            if a.job.is_some() && !a.dry {
                let m = M4::t(a.tip.x, a.tip.y - 0.3, a.tip.z) * M4::s1(0.7);
                self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
            }
        }
        // The buildings.
        let drawing = self.draw_tubes(gl, g, cm, city);
        for (b, bd) in city.buildings.iter().enumerate() {
            self.draw_building(gl, cm, t, bd, drawing.contains(&b), eye);
        }
    }

    /// The tubes: along each spoke with a building by it, from the furnace out to the last one,
    /// a branch to each; pulses running out along them to the buildings drawing metal. Returns
    /// the buildings drawing.
    fn draw_tubes(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &crate::citygfx::CityMeshes,
        city: &City,
    ) -> Vec<usize> {
        use crate::citygfx::{rod_m, FLANGE};
        let o = city.pos;
        let lift = 0.8;
        let full = (city.furnace.metal / 80.).clamp(0., 1.);
        let glow = mixc([0.35, 0.3, 0.26], MOLTEN, 0.25 + 0.5 * full);
        let drawing: Vec<usize> = (0..city.buildings.len())
            .filter(|&b| {
                let bd = &city.buildings[b];
                let printing = city.surgeon.arms.iter().any(|a| a.job == Some(b) && !a.dry);
                printing || bd.making > 0.
            })
            .collect();
        for spoke in 0..print::SPOKES {
            // The buildings fed from this spoke: those on the gap after it, and the temple on it.
            let fed: Vec<usize> = (0..city.buildings.len())
                .filter(|&b| {
                    let bd = &city.buildings[b];
                    match bd.kind {
                        Kind::Home => bd.gap == spoke,
                        Kind::Temple => spoke == print::TEMPLE_GAP + 1,
                    }
                })
                .collect();
            if fed.is_empty() {
                continue;
            }
            let a = {
                let d = stompy_sim::city::yard_dir();
                d.x.atan2(d.z) + spoke as f32 * TAU / print::SPOKES as f32
            };
            let dir = v3(a.sin(), 0., a.cos());
            let far = fed
                .iter()
                .map(|&b| {
                    let p = city.buildings[b].pos;
                    hypot2(p.x - o.x, p.z - o.z)
                })
                .fold(0f32, f32::max);
            let ground = |p: V3| v3(p.x, g.ter.height(p.x, p.z) + lift, p.z);
            let from = ground(o + dir * (FURNACE_R + 0.3));
            let to = ground(o + dir * far);
            gl.draw(&cm.pipe, &rod_m(from, to, 0.7), glow, 0.25);
            // A flange where a pipe starts, branches or ends.
            let flange = |gl: &mut Gl, p: V3, along: V3, d: f32| {
                let k = along.norm() * 0.18;
                gl.draw(&cm.flange, &rod_m(p - k, p + k, d), FLANGE, 0.);
            };
            flange(gl, to, to - from, 1.15);
            for &b in &fed {
                let bd = &city.buildings[b];
                let r = hypot2(bd.pos.x - o.x, bd.pos.z - o.z);
                let at = ground(o + dir * r);
                let end = ground(bd.pos + (at - bd.pos).norm() * 3.);
                gl.draw(&cm.pipe, &rod_m(at, end, 0.5), glow, 0.25);
                flange(gl, at, to - from, 1.15);
                flange(gl, end, end - at, 0.9);
                // A pulse running out to it while it draws.
                if drawing.contains(&b) {
                    let len = (at - from).len() + (end - at).len();
                    let k = (g.time * PULSE) % len.max(1.);
                    let p = if k < (at - from).len() {
                        from + (at - from).norm() * k
                    } else {
                        at + (end - at).norm() * (k - (at - from).len())
                    };
                    self.batch.fx(
                        Fx::Cube,
                        true,
                        &(M4::t(p.x, p.y, p.z) * M4::s1(0.95)),
                        HOT,
                        1.,
                    );
                }
            }
        }
        drawing
    }

    /// A building as far as it's printed: cut at the print's height with the molten band, a stake
    /// before it's begun; settling after a storey with a squash and a wobble; lit windows.
    fn draw_building(
        &mut self,
        gl: &mut Gl,
        cm: &crate::citygfx::CityMeshes,
        t: usize,
        bd: &Building,
        drawing: bool,
        eye: V3,
    ) {
        let one = [1., 1., 1.];
        let p = bd.pos;
        if bd.printed <= 0.01 {
            gl.draw(
                &cm.stake[t],
                &(M4::t(p.x, p.y, p.z) * M4::ry(bd.yaw)),
                one,
                0.,
            );
            return;
        }
        // Settling: down, up past, and still (`docs/specs/08-buildings.md`'s pop-up, its end).
        let st = bd.done_t;
        let sq = if st < 0.9 {
            (st * 14.).sin() * (-st * 5.).exp() * 0.12
        } else {
            0.
        };
        let base =
            M4::t(p.x, p.y, p.z) * M4::ry(bd.yaw) * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5);
        let printing = bd.waiting();
        if printing {
            gl.print_top(Some((p.y + bd.height(), 0.9)));
        }
        let near = (p - eye).len() < crate::citygfx::HOME_NEAR;
        let mesh = match bd.kind {
            Kind::Temple => &cm.temple[t],
            Kind::Home => {
                let n = (bd.printed.ceil() as usize).clamp(1, 3);
                if near {
                    &cm.home[n - 1][t]
                } else {
                    &cm.home_far[n - 1][t]
                }
            }
        };
        gl.draw(mesh, &base, one, 0.);
        if printing {
            gl.print_top(None);
        }
        // Lit portholes on the storeys finished: someone's in.
        if bd.kind == Kind::Home {
            let lit = [1., 0.8, 0.45];
            for k in 0..bd.printed.floor() as usize {
                let w = crate::citygfx::window_at(k);
                gl.draw(&cm.window, &(base * M4::t(w.x, w.y, w.z)), lit, 1.);
            }
        }
        // Finished, its eye opens: the patron's teal pupil.
        if !printing && (near || bd.kind == Kind::Temple) {
            let pupil = match bd.kind {
                Kind::Temple => crate::citygfx::temple_pupil(),
                Kind::Home => crate::citygfx::home_pupil((bd.printed.ceil() as usize).clamp(1, 3)),
            };
            self.batch.fx(Fx::Disc, true, &(base * pupil), PUPIL, 1.);
        }
        let _ = drawing;
    }

    /// Up at surgeon `c`: the gaze's ring on the ground; in BUILD, the plan where it would go and
    /// the free plots; the rings round your demigods in range, the picked one bright.
    fn draw_up(&mut self, gl: &mut Gl, g: &Game, cm: &crate::citygfx::CityMeshes, c: usize) {
        use stompy_sim::city;
        let s = &g.cities[c].surgeon;
        // In hand, or the wheel pointing at it: what would be placed.
        let pointed = stompy_sim::wheel::SLICES[s.slice]
            .kind()
            .filter(|_| s.wheel);
        let (build, choice) = match pointed {
            Some(k) => (true, k),
            None => (s.build && !s.wheel, s.choice),
        };
        gl.mode(Mode::Emissive);
        let gz = s.gaze;
        let ring = |gl: &mut Gl, s: &Scene, at: V3, r: f32, col: [f32; 3]| {
            gl.draw(
                fx_mesh(s, Fx::Ring),
                &(M4::t(at.x, at.y + 0.3, at.z) * M4::s(r, 1., r)),
                col,
                1.,
            );
        };
        ring(gl, self, gz, 2.5, [0.55, 1., 0.85]);
        let list = city::in_range(g);
        let pick = s.pick.or(list.first().copied());
        if !build {
            for id in list {
                let m = &g.mechs[id];
                let r = m.radius() * 1.4;
                let col = if Some(id) == pick {
                    [0.55, 1., 0.85]
                } else {
                    [0.2, 0.45, 0.4]
                };
                ring(gl, self, v3(m.x, m.y, m.z), r, col);
            }
        }
        gl.mode(Mode::Lit);
        if !build {
            return;
        }
        // BUILD: the free plots, dim; the plan, a see-through ghost of what it would print.
        gl.mode(Mode::Emissive);
        let city = &g.cities[c];
        for ring_i in 0..print::RINGS.len() {
            for gap in 0..print::SPOKES {
                let p = print::plot_pos(g, c, ring_i, gap);
                if print::plan(g, c, Kind::Home, p).is_some_and(|pl| print::plan_pos(g, c, pl) == p)
                {
                    ring(gl, self, p, 3., [0.15, 0.35, 0.3]);
                }
            }
        }
        gl.mode(Mode::Lit);
        if let Some(pl) = print::plan(g, c, choice, gz) {
            let t = city.team.min(1) as usize;
            let (mesh, at, yaw, y0) = match pl {
                print::Plan::New { kind, pos, .. } => {
                    let o = city.pos;
                    let yaw = (pos.x - o.x).atan2(pos.z - o.z);
                    let m = match kind {
                        Kind::Temple => &cm.temple[t],
                        Kind::Home => &cm.home[0][t],
                    };
                    (m, pos, yaw, 0.)
                }
                print::Plan::Storey { b } => {
                    let bd = &city.buildings[b];
                    let n = (bd.storeys as usize).min(2);
                    (&cm.home[n][t], bd.pos, bd.yaw, 0.)
                }
            };
            gl.mode(Mode::Emissive);
            gl.dither(0.45);
            let m = M4::t(at.x, at.y + y0, at.z) * M4::ry(yaw);
            gl.draw(mesh, &m, [0.45, 0.95, 0.8], 1.);
            gl.dither(1.);
            gl.mode(Mode::Lit);
        }
    }
}
