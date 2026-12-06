//! Drawing the cities: furnaces, surgeons, plots' pads, buildings mid-print, tubes, boulders; up
//! at a surgeon, its gaze, BUILD's plan and the rings round your demigods in range
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use stompy_sim::city::City;
use stompy_sim::print::{self, Building, Kind};

/// The molten colours: the furnace's pool and the tubes, dim to bright.
const MOLTEN: [f32; 3] = [1., 0.42, 0.08];
const HOT: [f32; 3] = [1., 0.86, 0.42];
/// How fast the pulses run down the tubes (m/s).
const PULSE: f32 = 9.;
/// How high the tubes run over the ground: over a home of three storeys and its head, so the
/// robots walk under (the owner: "The tubes run over the center of the building's in its
/// segment. This gives space for the cultists to walk under the pipes").
const TUBE_H: f32 = 11.5;
/// A home's head reaches this far over its top storey (`citygfx::home_head`); a tube's branch
/// stops this far into the temple's top tier from its middle.
const HEAD_TOP: f32 = 1.95;
const TEMPLE_IN: f32 = 4.;
/// The tubes' posts.
const POST: [f32; 3] = [0.3, 0.29, 0.31];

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
        // The pads, then the buildings.
        self.draw_pads(gl, g, cm, c);
        let drawing = self.draw_tubes(gl, g, cm, city);
        for (b, bd) in city.buildings.iter().enumerate() {
            self.draw_building(gl, cm, t, bd, drawing.contains(&b), eye);
        }
    }

    /// The plots' pads: one on each plot of the rings, and the temple's stepped one across its
    /// two, tinted with the ground's colour (the streets are in the ground, `print::street`).
    fn draw_pads(&mut self, gl: &mut Gl, g: &Game, cm: &crate::citygfx::CityMeshes, c: usize) {
        let mid = PALS[g.biome.i()].mid;
        let col = mid.map(|v| (v * 1.15).min(1.));
        for (ring, gap, slot) in print::plots() {
            if ring == 0 && (gap == print::TEMPLE_GAP || gap == print::TEMPLE_GAP + 1) {
                continue;
            }
            let p = print::plot_pos(g, c, ring, gap, slot);
            let yaw = print::plot_a(ring, gap, slot);
            gl.draw(&cm.pad, &(M4::t(p.x, p.y, p.z) * M4::ry(yaw)), col, 0.);
        }
        let p = print::temple_pos(g, c);
        let yaw = print::spoke_a((print::SPOKES / 2) as f32);
        gl.draw(
            &cm.temple_pad,
            &(M4::t(p.x, p.y, p.z) * M4::ry(yaw)),
            col,
            0.,
        );
    }

    /// The tubes: up out of the furnace's top and over the middle of each gap between the spokes
    /// that has a building in it, high on posts so the robots walk under, out to the last one,
    /// with a drop down into each building's roof (the temple: a branch into its side, off the
    /// gap past its spoke); pulses running out along them to the buildings drawing metal. Returns
    /// the buildings drawing.
    fn draw_tubes(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &crate::citygfx::CityMeshes,
        city: &City,
    ) -> Vec<usize> {
        use crate::citygfx::{rod_m, FLANGE, OUTLET_R, PAD_TOP};
        let o = city.pos;
        let full = (city.furnace.metal / 80.).clamp(0., 1.);
        let glow = mixc([0.35, 0.3, 0.26], MOLTEN, 0.25 + 0.5 * full);
        let drawing: Vec<usize> = (0..city.buildings.len())
            .filter(|&b| {
                let bd = &city.buildings[b];
                let printing = city.surgeon.arms.iter().any(|a| a.job == Some(b) && !a.dry);
                printing || bd.making > 0.
            })
            .collect();
        let flange = |gl: &mut Gl, p: V3, along: V3, d: f32| {
            let k = along.norm() * 0.18;
            gl.draw(&cm.flange, &rod_m(p - k, p + k, d), FLANGE, 0.);
        };
        let high = o.y + TUBE_H;
        for gap in 0..print::SPOKES {
            // The buildings fed from this gap's tube, and how far out each is along it.
            let a = print::spoke_a(gap as f32 + 0.5);
            let dir = v3(a.sin(), 0., a.cos());
            let side = v3(dir.z, 0., -dir.x);
            let fed: Vec<(usize, f32)> = (0..city.buildings.len())
                .filter_map(|b| {
                    let bd = &city.buildings[b];
                    let along = (bd.pos - o).dot(dir);
                    match bd.kind {
                        Kind::Home if bd.gap == gap => Some((b, along)),
                        Kind::Temple if gap == print::TEMPLE_GAP + 1 => Some((b, along)),
                        _ => None,
                    }
                })
                .collect();
            let Some(far) = fed.iter().map(|f| f.1).reduce(f32::max) else {
                continue;
            };
            // Up out of the outlet on the furnace's top, then level out over the gap.
            let out = o + dir * OUTLET_R;
            let rise = v3(out.x, o.y + stompy_sim::city::FURNACE_H + 1.4, out.z);
            let knee = v3(out.x, high, out.z);
            let end = v3(o.x, high, o.z) + dir * far;
            gl.draw(
                &cm.pipe,
                &rod_m(rise, knee + v3(0., 0.35, 0.), 0.7),
                glow,
                0.25,
            );
            gl.draw(&cm.pipe, &rod_m(knee, end, 0.7), glow, 0.25);
            flange(gl, knee + dir * 0.5, dir, 1.15);
            flange(gl, end, dir, 1.15);
            // A post at the back of each plot it passes, out to the last.
            for &r in print::RINGS.iter() {
                let along = r - print::PAD_W * 0.5 + 0.45;
                if along > far {
                    break;
                }
                let foot = o + dir * along;
                let gy = g.ter.height(foot.x, foot.z);
                let top = v3(foot.x, high - 0.35, foot.z);
                gl.draw(
                    &cm.flange,
                    &rod_m(v3(foot.x, gy + PAD_TOP, foot.z), top, 0.42),
                    POST,
                    0.,
                );
                // A saddle under the tube.
                gl.draw(
                    &cm.flange,
                    &rod_m(top - side * 0.6, top + side * 0.6, 0.3),
                    POST,
                    0.,
                );
            }
            for &(b, along) in &fed {
                let bd = &city.buildings[b];
                let on = v3(o.x, high, o.z) + dir * along;
                // Over a plot off the gap's middle, a branch across to over it.
                let at = match bd.kind {
                    Kind::Home => v3(bd.pos.x, high, bd.pos.z),
                    Kind::Temple => on,
                };
                if (at - on).len() > 0.3 {
                    gl.draw(&cm.pipe, &rod_m(on, at, 0.55), glow, 0.25);
                    flange(gl, on, at - on, 1.);
                    flange(gl, at, at - on, 0.9);
                }
                // Down into a home's roof (the print, while it's printing); across into the
                // temple's side.
                let to = match bd.kind {
                    Kind::Home => {
                        let roof = if bd.waiting() {
                            bd.height().max(0.6)
                        } else {
                            bd.height() + HEAD_TOP
                        };
                        v3(at.x, bd.pos.y + roof, at.z)
                    }
                    Kind::Temple => {
                        let into = (bd.pos - at).dot(side);
                        at + side * (into - into.signum() * TEMPLE_IN)
                    }
                };
                if (to - at).len() > 0.3 {
                    gl.draw(&cm.pipe, &rod_m(at, to, 0.5), glow, 0.25);
                    flange(gl, at, to - at, 0.95);
                    flange(gl, to, to - at, 0.9);
                }
                // A pulse running out to it while it draws.
                if drawing.contains(&b) {
                    let legs = [(rise, knee), (knee, on), (on, at), (at, to)];
                    let len: f32 = legs.iter().map(|(p, q)| (*q - *p).len()).sum();
                    let mut k = (g.time * PULSE) % len.max(1.);
                    for (p, q) in legs {
                        let l = (q - p).len();
                        if k <= l {
                            let at = p + (q - p).norm() * k;
                            self.batch.fx(
                                Fx::Cube,
                                true,
                                &(M4::t(at.x, at.y, at.z) * M4::s1(0.95)),
                                HOT,
                                1.,
                            );
                            break;
                        }
                        k -= l;
                    }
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
        for (ring_i, gap, slot) in print::plots() {
            let p = print::plot_pos(g, c, ring_i, gap, slot);
            if print::plan(g, c, Kind::Home, p).is_some_and(|pl| print::plan_pos(g, c, pl) == p) {
                ring(gl, self, p, 3., [0.15, 0.35, 0.3]);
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
