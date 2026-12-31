//! Drawing the cities: furnaces, surgeons, plots' pads, buildings mid-print, tubes; up at a
//! surgeon, the cursor, BUILD's plan and the rings round the bodies in range
//! (docs/specs/13-furnace-and-surgeon.md).
use super::*;
use crate::citygfx::Hurt;
use stompy_sim::city::City;
use stompy_sim::print::{self, Building, Kind};

/// The molten colours: the furnace's pool and the tubes, dim to bright.
pub(super) const MOLTEN: [f32; 3] = [1., 0.42, 0.08];
/// A statue's gilding (drawn in `Mode::Metal`: its shading kept, its colours gold).
const GILT: [f32; 3] = [0.85, 0.66, 0.3];
pub(super) const HOT: [f32; 3] = [1., 0.86, 0.42];
/// How fast the pulses run down the tubes (m/s).
const PULSE: f32 = 9.;
/// How high the tubes run over the ground: over a home of three storeys and its head, so the
/// robots walk under (the owner: "The tubes run over the center of the building's in its
/// segment. This gives space for the cultists to walk under the pipes").
const TUBE_H: f32 = 11.5;
/// How many homes' meshes may be built in a frame.
const HOME_BUILDS: usize = 6;
/// The tubes' posts.
const POST: [f32; 3] = [0.3, 0.29, 0.31];

/// A home's look's seed: its city and its plot (`citygfx::home_seed`).
fn seed_of(c: usize, bd: &Building) -> u32 {
    crate::citygfx::home_seed(c, bd.ring, bd.gap, bd.slot)
}
/// Whose looks a building has: a home's, by where it stands; a shop's or a post's.
fn class_of(kind: Kind, rich: bool, ring: usize) -> crate::citygfx::Class {
    use crate::citygfx::Class;
    match kind {
        Kind::Post => Class::Post,
        Kind::Legs | Kind::Body | Kind::Guns => Class::Shop,
        _ => Class::of(rich, ring),
    }
}
/// How many storeys of a home are drawn: as far as it's printed, at least one.
/// The numbers of a home's storeys shown, from the ground up: those printed, or the first while
/// it's begun; none once it's flattened (`docs/specs/17-breaking-buildings.md`).
fn shown(bd: &Building) -> Vec<u8> {
    let n = (bd.printed.ceil() as usize).max(1).min(bd.floors.len());
    bd.floors[..n].iter().map(|f| f.id).collect()
}
/// Each shown storey's panels knocked out and pushed in (`print::Floor`), from the ground up.
fn hurt(bd: &Building) -> Vec<Hurt> {
    let n = (bd.printed.ceil() as usize).max(1).min(bd.floors.len());
    bd.floors[..n]
        .iter()
        .map(|f| Hurt {
            holes: f.holes,
            dents: f.dents,
            // Only a dent's place shows.
            mark: std::array::from_fn(|p| {
                if f.dents & (1 << p) != 0 {
                    f.mark[p]
                } else {
                    0
                }
            }),
        })
        .collect()
}
/// A home's storeys' numbers and what's knocked out of them, as a key.
fn ids_key(ids: &[u8], hurt: &[Hurt]) -> u64 {
    let k = ids.iter().fold(0u64, |k, &id| {
        k.wrapping_mul(17).wrapping_add(id as u64 + 1)
    });
    let mix = |k: u64, v: u64| (k ^ v).wrapping_mul(0x100_0000_01B3);
    hurt.iter().fold(k, |k, h| {
        let k = mix(k, (h.holes as u64) << 16 | h.dents as u64);
        h.mark.iter().fold(k, |k, &m| mix(k, m as u64))
    })
}

/// The bay being printed: its lamp blinking.
fn blink(t: f32) -> bool {
    (t * 3.).fract() < 0.5
}

pub(super) fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// A side's flame, its tongues and their cores: burning blue for yours, gold for theirs.
fn flame_cols(team: u8) -> ([f32; 3], [f32; 3]) {
    if team == 0 {
        ([0.16, 0.45, 1.], [0.72, 0.92, 1.])
    } else {
        ([1., 0.62, 0.06], [1., 0.93, 0.55])
    }
}

impl Scene {
    pub(super) fn draw_cities(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        if g.cities.is_empty() {
            return;
        }
        let cm = self
            .cities
            .take()
            .unwrap_or_else(|| crate::citygfx::build(gl));
        self.home_builds = 0;
        for (c, city) in g.cities.iter().enumerate() {
            // A walled city's sprawl reaches further out than its plots.
            let reach = if city.wall {
                stompy_sim::sprawl::SPRAWL_MAX + 10.
            } else {
                120.
            };
            if hypot2(city.pos.x - eye.x, city.pos.z - eye.z) > fog_far + reach {
                continue;
            }
            self.draw_city(gl, g, &cm, c, city, eye, fog_far);
        }
        // Rubble from broken homes and shacks (docs/specs/17-breaking-buildings.md): lumps of
        // their plate, lying where they fell.
        for (k, p) in g.rubble.iter().enumerate() {
            if hypot2(p.pos.x - eye.x, p.pos.z - eye.z) > fog_far {
                continue;
            }
            let col = crate::citygfx::rubble_col(p.seed, p.id);
            let col = if k % 3 == 0 {
                crate::citygfx::shade(col, 0.7)
            } else {
                col
            };
            let m = M4::t(p.pos.x, p.pos.y, p.pos.z)
                * M4::ry(p.yaw)
                * M4::rx(p.tilt)
                * M4::s(p.size, p.size * 0.5, p.size * 0.8);
            self.batch.fx(Fx::Chunk, false, &m, col, 0.);
        }
        // Embers, burning on the backs of those that carry them (`raid.rs`).
        for m in g.mechs.iter().filter(|m| m.alive && m.ember) {
            let (sc, back) = (m.ch.scale, v3(m.yaw.sin(), 0., m.yaw.cos()) * -1.4);
            let at = v3(m.x, m.top() - 1.5 * sc, m.z) + back * sc;
            let (flame, core) = flame_cols(m.team);
            for k in 0..3 {
                let w = g.time * (6. + k as f32) + k as f32 * 2.1;
                let side = v3(w.sin(), 0., (w * 0.8).cos()) * (0.35 * sc);
                let h = (2.6 + 0.8 * (w * 1.7).sin()) * sc;
                let f = M4::t(at.x + side.x, at.y, at.z + side.z)
                    * M4::ry(w * 0.3)
                    * M4::s(0.7 * sc, h, 0.7 * sc);
                gl.draw(&cm.flame, &f, if k == 0 { core } else { flame }, 1.);
            }
        }
        // Up at a surgeon: the cursor; BUILD's plan; rings round your demigods in range.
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
        fog_far: f32,
    ) {
        use crate::citygfx::{along, elbow, head_pupils, NOZZLE};
        let t = city.team.min(1) as usize;
        let one = [1., 1., 1.];
        let o = city.pos;
        self.glow(gl, g, Thing::Furnace(c));
        gl.draw(&cm.furnace[t], &M4::t(o.x, o.y, o.z), one, 0.);
        self.no_glow(gl);
        // The mouth: brighter the more metal in it, flaring when something goes in.
        let full = (city.furnace.metal / 80.).clamp(0., 1.);
        let fl = city.furnace.flare * city.furnace.flare_k;
        let pool = mixc(mixc([0.5, 0.15, 0.04], MOLTEN, full), HOT, fl);
        // (gone cold with its flame out, `raid.rs`: a dark crust)
        let heat = city.flame.heat;
        let pool = mixc(
            [0.09, 0.06, 0.06],
            pool,
            0.3 * heat.min(1.) + 0.7 * (heat * 8.).min(1.),
        );
        gl.draw(&cm.mouth, &M4::t(o.x, o.y, o.z), pool, 1.);
        // The flame: a few tongues in the city's colour, flickering, taller in a flare; as tall
        // as there is of it, and none when it's out.
        // (a ring of them round the column's foot, each a bright core in a tongue of colour)
        let (flame, core) = flame_cols(city.team);
        // (a third taller in a devoted city)
        let devoted = stompy_sim::mood::heart(g, c) == stompy_sim::mood::Heart::Devoted;
        let proud = if devoted { 1.35 } else { 1. };
        for k in 0..if heat > 0. { 9 } else { 0 } {
            let a = k as f32 / 9. * TAU + c as f32;
            let w = g.time * (5. + (k % 4) as f32 * 0.9) + a * 3.;
            let tall = if k % 2 == 0 { 8. } else { 5.5 };
            let h = proud * (tall + 1.6 * w.sin() + 4. * fl + full) * (0.15 + 0.85 * heat);
            let (wide, r) = (1.1 + 1.5 * heat, 3.3 + 0.2 * (w * 0.6).cos());
            let at = o + v3(a.sin() * r, stompy_sim::city::FURNACE_H + 0.7, a.cos() * r);
            let turn = M4::t(at.x, at.y, at.z) * M4::ry(w * 0.3);
            gl.draw(&cm.flame, &(turn * M4::s(wide, h, wide)), flame, 1.);
            let out = v3(a.sin(), 0., a.cos()) * (0.55 * wide);
            let turn = M4::t(at.x + out.x, at.y, at.z + out.z) * M4::ry(w * 0.3);
            let inner = M4::s(wide * 0.6, h * 0.55, wide * 0.6);
            gl.draw(&cm.flame, &(turn * inner), core, 1.);
        }
        // The column, and the head, turned the way it looks.
        let s = &city.surgeon;
        // (a factory city's is a smaller one, on a carriage on its track: drawn about its own
        // foot, `put`, and what it reaches for brought into that)
        let (o, put) = match city.works {
            Some(_) => (V3::ZERO, self.draw_carriage(g, city)),
            None => (o, M4::t(0., 0., 0.)),
        };
        let own = |p: V3| match city.works {
            Some(_) => super::works::own(s.base, p),
            None => p,
        };
        self.glow(gl, g, Thing::Surgeon(c));
        gl.draw(&cm.column[t], &(put * M4::t(o.x, o.y, o.z)), one, 0.);
        let top = o + v3(0., stompy_sim::city::MAST_H + 2.5, 0.);
        let to = own(s.gaze) - top;
        let yaw = to.x.atan2(to.z);
        let pitch = (-to.y).atan2(hypot2(to.x, to.z)).clamp(0., 1.2) - 0.35;
        let hm = put * M4::t(top.x, top.y, top.z) * M4::ry(yaw) * M4::rx(pitch.max(0.));
        gl.draw(&cm.head[t], &hm, one, 0.);
        for p in head_pupils() {
            self.batch.fx(Fx::Disc, true, &(hm * p), PUPIL, 1.);
        }
        // The arms, each bent to its tip.
        for (k, a) in s.arms.iter().enumerate() {
            let sh = print::shoulder(o, k);
            let tip = own(a.tip);
            let wrist = tip + v3(0., NOZZLE, 0.);
            let el = elbow(sh, wrist);
            let out = v3(wrist.x - sh.x, 0., wrist.z - sh.z);
            let side = if out.len() > 1e-3 {
                v3(out.z, 0., -out.x).norm()
            } else {
                v3(1., 0., 0.)
            };
            gl.draw(
                &cm.upper[t],
                &(put * along(sh, (el - sh).norm(), side)),
                one,
                0.,
            );
            gl.draw(
                &cm.lower[t],
                &(put * along(el, (wrist - el).norm(), side)),
                one,
                0.,
            );
            let ny = out.x.atan2(out.z);
            gl.draw(
                &cm.nozzle[t],
                &(put * M4::t(tip.x, tip.y, tip.z) * M4::ry(ny)),
                one,
                0.,
            );
            // Printing: a molten bead at the nozzle.
            if (a.job.is_some() || a.side.is_some() || a.on.is_some()) && !a.dry {
                let m = M4::t(a.tip.x, a.tip.y - 0.3, a.tip.z) * M4::s1(0.7);
                self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
            }
        }
        self.no_glow(gl);
        // The pads, then the buildings.
        let drawing = if city.works.is_some() {
            self.draw_works(gl, g, cm, c)
        } else {
            self.draw_pads(gl, g, cm, c);
            self.draw_tubes(gl, g, cm, c, city)
        };
        for (b, bd) in city.buildings.iter().enumerate() {
            self.glow(gl, g, Thing::Building(c, b));
            self.draw_building(gl, g, cm, c, t, b, eye);
            if bd.kind.plated() && bd.kind != Kind::Home {
                self.draw_sign(gl, g, cm, c, b);
            }
            self.no_glow(gl);
            if bd.kind == Kind::Temple && !bd.waiting() && bd.printed > 0. {
                self.draw_temple(gl, city, bd, drawing.contains(&b), cm);
            }
        }
        self.draw_sprawl(gl, c, city, eye, fog_far, g.time);
    }

    /// The city's wall and the shacks outside it (CITY TEST's; `sprawlgfx`): built the first time
    /// they're seen, each square of shacks near or far by how far off it is (and none past the
    /// fog), their windows lit only near.
    fn draw_sprawl(
        &mut self,
        gl: &mut Gl,
        c: usize,
        city: &City,
        eye: V3,
        fog_far: f32,
        g_time: f32,
    ) {
        if !city.wall && city.shacks.is_empty() {
            return;
        }
        if self.sprawl.len() <= c {
            self.sprawl.resize_with(c + 1, || None);
        }
        if self.sprawl[c]
            .as_ref()
            .is_none_or(|s| s.n != crate::sprawlgfx::standing(city))
        {
            let paint = crate::look::paint(city.team);
            self.sprawl[c] = Some(crate::sprawlgfx::sprawl_meshes(gl, city, paint));
        }
        let Some(sp) = self.sprawl[c].as_ref() else {
            return;
        };
        let (o, one, lamp) = (city.pos, [1., 1., 1.], [1., 0.8, 0.45]);
        let m = M4::t(o.x, o.y, o.z);
        // The shacks' few windows, dimmer than the city's.
        let dim = [0.7, 0.42, 0.2];
        if let Some((w, l)) = &sp.wall {
            gl.draw(w, &m, one, 0.);
            gl.draw(l, &m, lamp, 1.);
        }
        // Inside, wealth: the lamps and plazas, the basins' molten pools stirring, and a gilded
        // statue of the city's demigod on each plinth.
        if let Some((f, l, p)) = &sp.finery {
            gl.draw(f, &m, one, 0.);
            gl.draw(l, &m, lamp, 1.);
            let k = 0.85 + 0.15 * (g_time * 2.3).sin();
            gl.draw(p, &m, mixc(MOLTEN, HOT, 0.3 * k), 1.);
        }
        let statues = sp.finery.is_some();
        for k in 0..sp.near.len() {
            // None past the fog, where the ground under them has gone.
            let d = (o + sp.mid[k] - eye).len();
            if d > fog_far {
                continue;
            }
            let near = d < crate::citygfx::HOME_NEAR + 20.;
            if near {
                gl.draw(&sp.near[k], &m, one, 0.);
                gl.draw(&sp.lit[k], &m, dim, 1.);
            } else {
                gl.draw(&sp.far[k], &m, one, 0.);
            }
        }
        if statues {
            gl.mode(Mode::Metal);
            for (at, yaw) in crate::sprawlgfx::plazas() {
                let top = o + at + v3(0., crate::sprawlgfx::PLINTH_H, 0.);
                self.draw_figure(gl, city.kind, city.team, top, yaw, GILT);
            }
            gl.mode(Mode::Lit);
        }
    }

    /// The plots' pads: one on each plot of the rings, and the temple's stepped one in its
    /// precinct, tinted with the ground's colour (the streets are in the ground, `print::street`).
    fn draw_pads(&mut self, gl: &mut Gl, g: &Game, cm: &crate::citygfx::CityMeshes, c: usize) {
        let mid = PALS[g.biome.i()].mid;
        let col = mid.map(|v| (v * 1.15).min(1.));
        for (ring, gap, slot) in print::plots() {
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
    /// that has a home in it, high on posts so the robots walk under, out to the last one, with
    /// a drop down into each home's roof; and from the outlets of the temple's two gaps, one to
    /// each socket on its sanctum. Pulses run out along them to the buildings drawing metal.
    /// Returns the buildings drawing.
    fn draw_tubes(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &crate::citygfx::CityMeshes,
        c: usize,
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
                printing || (bd.kind == Kind::Home && bd.making > 0.)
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
            // A home taller than the tube is fed through its side (its back, on the gap's
            // middle): `into` is how far short of its middle the tube stops.
            let fed: Vec<(usize, f32, Option<f32>)> = (0..city.buildings.len())
                .filter_map(|b| {
                    let bd = &city.buildings[b];
                    let along = (bd.pos - o).dot(dir);
                    (bd.kind == Kind::Home && bd.gap == gap && !bd.floors.is_empty()).then(|| {
                        let (seed, ids) = (seed_of(c, bd), shown(bd));
                        let tall =
                            bd.pos.y + bd.height() + crate::citygfx::home_head_top(seed, &ids)
                                > high - 0.6;
                        let k = ((TUBE_H / print::STOREY_H) as usize).min(ids.len() - 1);
                        let s = crate::citygfx::storey(seed, &ids, k);
                        (b, along, tall.then_some((s.w * 0.5, s.d * 0.5)))
                    })
                })
                .map(|(b, along, half)| {
                    let bd = &city.buildings[b];
                    let centred =
                        (v3(bd.pos.x, 0., bd.pos.z) - (v3(o.x, 0., o.z) + dir * along)).len() < 0.3;
                    let into = half.map(|(w, d)| if centred { d + 0.2 } else { w + 0.2 });
                    (b, along, into)
                })
                .collect();
            let Some(far) = fed
                .iter()
                .map(|f| {
                    let bd = &city.buildings[f.0];
                    let centred = (bd.pos - (o + dir * f.1)).dot(side).abs() < 0.3;
                    f.1 - if centred { f.2.unwrap_or(0.) } else { 0. }
                })
                .reduce(f32::max)
            else {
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
            for &(b, along, into) in &fed {
                let bd = &city.buildings[b];
                let mut on = v3(o.x, high, o.z) + dir * along;
                let mid = v3(bd.pos.x, high, bd.pos.z);
                let centred = (mid - on).len() <= 0.3;
                // Over a plot off the gap's middle, a branch across to over it; to a tall one's
                // side, a socket there.
                let at = match into {
                    Some(r) if centred => {
                        on = mid - dir * r;
                        on
                    }
                    Some(r) => mid - (mid - on).norm() * r,
                    None => mid,
                };
                if (at - on).len() > 0.3 {
                    gl.draw(&cm.pipe, &rod_m(on, at, 0.55), glow, 0.25);
                    flange(gl, on, at - on, 1.);
                    flange(gl, at, at - on, 0.9);
                }
                if into.is_some() {
                    let k = (at - mid).norm() * 0.35;
                    gl.draw(&cm.flange, &rod_m(at - k, at + k, 1.35), FLANGE, 0.);
                }
                // Down into its roof (the print, while it's printing).
                let roof = if bd.waiting() {
                    bd.height().max(0.6)
                } else {
                    bd.height() + crate::citygfx::home_head_top(seed_of(c, bd), &shown(bd))
                };
                let to = if into.is_some() {
                    at
                } else {
                    v3(at.x, bd.pos.y + roof, at.z)
                };
                if (to - at).len() > 0.3 {
                    gl.draw(&cm.pipe, &rod_m(at, to, 0.5), glow, 0.25);
                    flange(gl, at, to - at, 0.95);
                    flange(gl, to, to - at, 0.9);
                }
                // A pulse running out to it while it draws.
                if drawing.contains(&b) {
                    self.pulse(g.time, &[(rise, knee), (knee, on), (on, at), (at, to)]);
                }
            }
        }
        // The temple's: from the outlets of its two gaps, up, across to over its sockets, and
        // down into them.
        if let Some(b) = print::temple_of(city) {
            let bd = &city.buildings[b];
            if bd.printed > 0.01 {
                let m = M4::t(bd.pos.x, bd.pos.y, bd.pos.z) * M4::ry(bd.yaw);
                let ins = crate::citygfx::temple_intakes().map(|i| m.apply(i));
                for gap in [print::TEMPLE_GAP, print::TEMPLE_GAP + 1] {
                    let a = print::spoke_a(gap as f32 + 0.5);
                    let dir = v3(a.sin(), 0., a.cos());
                    let out = o + dir * OUTLET_R;
                    let rise = v3(out.x, o.y + stompy_sim::city::FURNACE_H + 1.4, out.z);
                    let knee = v3(out.x, high, out.z);
                    // The socket nearer the gap's outlet.
                    let into = if (ins[0] - out).len() < (ins[1] - out).len() {
                        ins[0]
                    } else {
                        ins[1]
                    };
                    let over = v3(into.x, high, into.z);
                    // While the temple prints, down into the print only.
                    let up = (bd.printed / bd.storeys as f32).min(1.);
                    let to = v3(into.x, bd.pos.y + (into.y - bd.pos.y) * up, into.z);
                    let span = over - knee;
                    gl.draw(
                        &cm.pipe,
                        &rod_m(rise, knee + v3(0., 0.35, 0.), 0.7),
                        glow,
                        0.25,
                    );
                    gl.draw(&cm.pipe, &rod_m(knee, over, 0.7), glow, 0.25);
                    gl.draw(&cm.pipe, &rod_m(over, to, 0.6), glow, 0.25);
                    flange(gl, knee + span.norm() * 0.5, span, 1.15);
                    flange(gl, over, span, 1.15);
                    // A post under the middle of the run, a saddle on it.
                    let mid = knee + span * 0.5;
                    let gy = g.ter.height(mid.x, mid.z);
                    let top = v3(mid.x, high - 0.35, mid.z);
                    gl.draw(
                        &cm.flange,
                        &rod_m(v3(mid.x, gy + PAD_TOP, mid.z), top, 0.42),
                        POST,
                        0.,
                    );
                    let across = v3(span.z, 0., -span.x).norm();
                    gl.draw(
                        &cm.flange,
                        &rod_m(top - across * 0.6, top + across * 0.6, 0.3),
                        POST,
                        0.,
                    );
                    if drawing.contains(&b) {
                        self.pulse(g.time, &[(rise, knee), (knee, over), (over, to)]);
                    }
                }
            }
        }
        drawing
    }

    /// A bright pulse running along `legs` (each from one point to the next), round and round.
    fn pulse(&mut self, time: f32, legs: &[(V3, V3)]) {
        let len: f32 = legs.iter().map(|(p, q)| (*q - *p).len()).sum();
        let mut k = (time * PULSE) % len.max(1.);
        for &(p, q) in legs {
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

    /// The temple at work (`docs/specs/13-furnace-and-surgeon.md`): its glow (the bed's ring and
    /// the slits in its walls) brighter while it prints; the bay lamps lit one by one as the
    /// demigod's legs, body, core and arms are done; and the demigod on the bed as far as it's
    /// printed, cut at the print's height with the molten band, its eyes still dark.
    fn draw_temple(
        &mut self,
        gl: &mut Gl,
        city: &City,
        bd: &Building,
        drawing: bool,
        cm: &crate::citygfx::CityMeshes,
    ) {
        use stompy_sim::factory;
        let base = M4::t(bd.pos.x, bd.pos.y, bd.pos.z) * M4::ry(bd.yaw);
        let ch = city.kind;
        let (_, time) = factory::demigod_cost(ch);
        let done = (bd.making / time).clamp(0., 1.);
        let busy = if drawing {
            1.
        } else if done > 0. {
            0.25
        } else {
            0.
        };
        let col = mixc([0.3, 0.12, 0.05], MOLTEN, 0.3 + 0.7 * busy);
        gl.draw(&cm.temple_glow, &base, col, 1.);
        let bays = (done * factory::BAYS as f32).floor() as usize;
        for (k, l) in crate::citygfx::temple_lamps().into_iter().enumerate() {
            let lit = k < bays || (k == bays && drawing && blink(bd.making));
            let (c, k) = if lit {
                (HOT, 1.)
            } else {
                ([0.16, 0.1, 0.08], 0.)
            };
            let m = base
                * M4::t(l.x, l.y, l.z)
                * M4::rx(std::f32::consts::FRAC_PI_2)
                * M4::s(0.95, 1., 0.95);
            self.batch.fx(Fx::Disc, lit, &m, c, k);
        }
        if city.works.is_some() {
            self.draw_bolting(gl, cm, city, bd, done);
        } else if bd.making > 0. {
            self.draw_print(gl, ch, city.team, bd, done);
        }
    }

    /// The demigod of kind `ch` standing on temple `bd`'s bed, printed `done` of the way up: its
    /// parts in a plain standing pose, drawn only below the print's height.
    fn draw_print(&mut self, gl: &mut Gl, ch: Ch, team: u8, bd: &Building, done: f32) {
        let (h, _) = stompy_sim::factory::demigod_size(ch);
        let bed = print::bed(bd);
        gl.print_top(Some((bed.y + done * h, 0.9)));
        self.draw_figure(gl, ch, team, bed, bd.yaw, [1., 1., 1.]);
        gl.print_top(None);
    }

    /// A demigod of kind `ch` standing still at `at` facing `yaw`, its colours times `tint`: one
    /// being printed, or a statue.
    fn draw_figure(&mut self, gl: &mut Gl, ch: Ch, team: u8, at: V3, yaw: f32, one: [f32; 3]) {
        let k = self.ensure(gl, ch, team);
        let (geo, sc) = (geo_for(ch), chassis(ch).scale);
        let base = M4::t(at.x, at.y, at.z) * M4::ry(yaw) * M4::s1(sc);
        let p = self.parts[k].as_ref().unwrap();
        gl.draw(&p.hip, &(base * M4::t(0., geo.hip, 0.)), one, 0.);
        let tb = base * M4::t(0., geo.torso_y, 0.);
        gl.draw(&p.torso, &tb, one, 0.);
        if let Some(pods) = &p.pods {
            for m in pods {
                gl.draw(m, &tb, one, 0.);
            }
        }
        for side in [1., -1.] {
            let a = tb * M4::t(side * geo.arm_x, geo.arm_y, 0.);
            gl.draw(&p.arm, &a, one, 0.);
            if let Some(f) = &p.fist {
                gl.draw(f, &a, one, 0.);
            }
            if let Some(b) = &p.barrel {
                gl.draw(b, &a, one, 0.);
            }
        }
        let (c, sn) = (yaw.cos(), yaw.sin());
        for l in geo.legs() {
            let hp = base.apply(v3(l.hx, geo.hip, l.hz));
            let ankle = base.apply(v3(l.fx, geo.ankle, l.fz));
            let pole = match geo.knee {
                Knee::Back => v3(-sn, 0., -c),
                Knee::Out => v3(c * l.hx + sn * l.hz, 0., -sn * l.hx + c * l.hz).norm(),
                Knee::Forward => v3(sn, 0., c),
                Knee::Up => v3(0., 1., 0.),
            };
            let kn = solve_knee(hp, ankle, pole, geo.l1 * sc, geo.l2 * sc);
            gl.draw(&p.uleg, &M4::limb(hp, kn, pole, sc), one, 0.);
            gl.draw(&p.lleg, &M4::limb(kn, ankle, pole, sc), one, 0.);
            let mf = M4::t(ankle.x, ankle.y - (geo.ankle + p.sole) * sc, ankle.z)
                * M4::ry(yaw)
                * M4::s1(sc);
            gl.draw(&p.foot, &mf, one, 0.);
            if let (Some(t1), Some(t2)) = (&p.toe1, &p.toe2) {
                for hh in p.toes {
                    let near = mf * M4::t(hh[0], hh[1], hh[2]) * M4::ry(hh[3]);
                    gl.draw(t1, &near, one, 0.);
                    gl.draw(t2, &(near * M4::t(0., 0., p.toe_len)), one, 0.);
                }
            }
        }
    }

    /// Home `seed` with storeys `ids` (their numbers, from the ground up), on side `t`, for
    /// `class`: its meshes, built the first time they're needed if this frame still has room for
    /// it (`HOME_BUILDS`), else none yet.
    fn home_mesh(
        &mut self,
        gl: &Gl,
        seed: u32,
        ids: &[u8],
        hurt: &[Hurt],
        t: usize,
        class: crate::citygfx::Class,
    ) -> Option<&crate::citygfx::HomeMeshes> {
        let (now, key) = (ids_key(ids, hurt), (seed, t as u8, class));
        let whole = hurt.iter().all(|h| *h == Hurt::default());
        let ready = if whole {
            self.homes.contains_key(&(seed, now, t as u8, class))
        } else {
            self.hurt_homes.get(&key).is_some_and(|(k, _)| *k == now)
        };
        if !ready && self.home_builds < HOME_BUILDS {
            self.home_builds += 1;
            let paint = crate::look::paint(t as u8);
            let m = crate::citygfx::home_meshes(gl, seed, ids, hurt, paint, class);
            // A hurt one is built over each time it's hit, and what it was is let go.
            if whole {
                self.homes.insert((seed, now, t as u8, class), m);
            } else if let Some((_, was)) = self.hurt_homes.insert(key, (now, m)) {
                was.free(gl);
            }
        }
        // Not its turn to be built yet: as it was before the hit, rather than nothing.
        let hurt = self.hurt_homes.get(&key);
        if whole {
            let m = self.homes.get(&(seed, now, t as u8, class));
            m.or(hurt.map(|h| &h.1))
        } else {
            let first = ids_key(ids, &vec![Hurt::default(); ids.len()]);
            let m = hurt.map(|h| &h.1);
            m.or_else(|| self.homes.get(&(seed, first, t as u8, class)))
        }
    }

    /// A building as far as it's printed: cut at the print's height with the molten band, a stake
    /// before it's begun; settling after a storey with a squash and a wobble; lit windows (a rich
    /// home's, inside a wall, from afar too).
    fn draw_building(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &crate::citygfx::CityMeshes,
        c: usize,
        t: usize,
        b: usize,
        eye: V3,
    ) {
        let city = &g.cities[c];
        let (rich, bd) = (city.wall, &city.buildings[b]);
        // A factory city's: lit while it works, dark while it can't.
        let dark = city.works.is_some() && stompy_sim::works::state_of(g, c, b).wrong();
        let one = [1., 1., 1.];
        let p = bd.pos;
        if bd.floors.is_empty() {
            return; // flattened, or fallen: its rubble is all there is
        }
        if bd.printed <= 0.01 {
            gl.draw(
                &cm.stake[t],
                &(M4::t(p.x, p.y, p.z) * M4::ry(bd.yaw)),
                one,
                0.,
            );
            return;
        }
        // Settling: down, up past, and still (`docs/specs/08-buildings.md`'s pop-up, its end);
        // harder when its stack has dropped onto what's left
        // (`docs/specs/17-breaking-buildings.md`).
        let st = bd.done_t;
        let mut sq = if st < 0.9 {
            (st * 14.).sin() * (-st * 5.).exp() * 0.12
        } else {
            0.
        };
        let dt = bd.drop_t;
        if dt < 1.2 {
            sq += (dt * 12.).sin() * (-dt * 4.).exp() * 0.22 * bd.dropped;
        }
        // A shop thumping away.
        if bd.part.is_some() && !dark {
            let t = bd.making % stompy_sim::works::BEAT;
            sq += (t * 16.).sin() * (-t * 6.).exp() * 0.05;
        }
        let base =
            M4::t(p.x, p.y, p.z) * M4::ry(bd.yaw) * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5);
        let printing = bd.waiting();
        let near = (p - eye).len() < crate::citygfx::HOME_NEAR;
        if printing {
            gl.print_top(Some((p.y + bd.height(), 0.9)));
        }
        let pupil = match bd.kind {
            Kind::Temple => {
                gl.draw(&cm.temple[t], &base, one, 0.);
                Some(crate::citygfx::temple_pupil())
            }
            kind => {
                let (seed, ids) = (seed_of(c, bd), shown(bd));
                let class = class_of(kind, rich, bd.ring);
                let Some(h) = self.home_mesh(gl, seed, &ids, &hurt(bd), t, class) else {
                    gl.print_top(None);
                    return;
                };
                gl.draw(if near { &h.near } else { &h.far }, &base, one, 0.);
                // Lit windows on the storeys finished: someone's in.
                let lit = [1., 0.8, 0.45];
                if dark {
                    // (nobody working: not a light on)
                } else if !printing && (near || rich) {
                    gl.draw(&h.lit_all, &base, lit, 1.);
                } else if near {
                    for k in 0..(bd.printed.floor() as usize).min(h.lit.len()) {
                        gl.draw(&h.lit[k], &base, lit, 1.);
                    }
                }
                (!class.works()).then(|| crate::citygfx::home_pupil(seed, &ids))
            }
        };
        if printing {
            gl.print_top(None);
        }
        // Finished, its eye opens: the patron's teal pupil.
        if !printing && (near || bd.kind == Kind::Temple) {
            if let Some(p) = pupil {
                self.batch.fx(Fx::Disc, true, &(base * p), PUPIL, 1.);
            }
        }
    }

    /// Up at surgeon `c`: the cursor's ring on the ground, unless it's snapped to something; in BUILD, the plan where it would go and
    /// the free plots; the rings round your demigods in range, the picked one bright.
    fn draw_up(&mut self, gl: &mut Gl, g: &Game, cm: &crate::citygfx::CityMeshes, c: usize) {
        use stompy_sim::city;
        let s = &g.cities[c].surgeon;
        // In hand, or the wheel pointing at it: what would be placed.
        let on = stompy_sim::wheel::slices(g, c);
        let pointed = on[s.slice.min(on.len() - 1)].kind().filter(|_| s.wheel);
        let (build, choice) = match pointed {
            Some(k) => (true, k),
            None => (s.build && !s.wheel, s.choice),
        };
        gl.mode(Mode::Emissive);
        let gz = s.cursor;
        let ring = |gl: &mut Gl, s: &Scene, at: V3, r: f32, col: [f32; 3]| {
            gl.draw(
                fx_mesh(s, Fx::Ring),
                &(M4::t(at.x, at.y + 0.3, at.z) * M4::s(r, 1., r)),
                col,
                1.,
            );
        };
        let on = city::on(g, c).map(|p| p.0);
        self.draw_on(g, c, on);
        if city::snapped(g, c).is_none() {
            // (over whatever's in front: a cursor is never lost behind a home)
            gl.depth(false, false);
            ring(gl, self, gz, 2.5, GLOW);
            gl.depth(true, true);
        }
        if !build {
            let pick = city::nearest_body(g);
            let col = |b| {
                if Some(b) == pick {
                    GLOW
                } else {
                    [0.2, 0.45, 0.4]
                }
            };
            for id in city::in_range(g) {
                let m = &g.mechs[id];
                let r = m.radius() * 1.4;
                ring(gl, self, m.pos(), r, col(city::Body::Mech(id)));
            }
            if let Some(d) = g.digger.as_ref().filter(|_| city::digger_in_range(g)) {
                // (on the ground over it, when it's down a tunnel)
                let at = v3(d.pos.x, g.ter.height(d.pos.x, d.pos.z), d.pos.z);
                let r = stompy_sim::digger::R * 1.3;
                ring(gl, self, at, r, col(city::Body::Digger));
            }
        }
        gl.mode(Mode::Lit);
        if !build {
            return;
        }
        if g.cities[c].works.is_some() && !s.wheel && s.tool != stompy_sim::works::Tool::Place {
            self.draw_tool(g, c);
            return;
        }
        // BUILD: the free plots, dim; the plan, a see-through ghost of what it would print.
        gl.mode(Mode::Emissive);
        let city = &g.cities[c];
        let plots = print::plots().filter(|_| city.works.is_none());
        for (ring_i, gap, slot) in plots {
            let p = print::plot_pos(g, c, ring_i, gap, slot);
            if print::plan(g, c, Kind::Home, p).is_some_and(|pl| print::plan_pos(g, c, pl) == p) {
                ring(gl, self, p, 3., [0.15, 0.35, 0.3]);
            }
        }
        gl.mode(Mode::Lit);
        if let Some(pl) = print::plan(g, c, choice, gz) {
            let t = city.team.min(1) as usize;
            // What it would print: the temple, or the home as it would look (its own, from
            // its plot), with the storey more.
            let (home, at, yaw) = match pl {
                print::Plan::Spot { pos, yaw, .. } => {
                    let n = city.buildings.len();
                    let ids = (0..choice.storeys()).collect();
                    let seed = crate::citygfx::home_seed(c, 0, n, 0);
                    (Some((seed, ids, 0)), pos, yaw)
                }
                print::Plan::New {
                    kind,
                    ring,
                    gap,
                    slot,
                    pos,
                } => {
                    let o = city.pos;
                    let yaw = (pos.x - o.x).atan2(pos.z - o.z);
                    let home = (kind == Kind::Home)
                        .then(|| (crate::citygfx::home_seed(c, ring, gap, slot), vec![0], ring));
                    (home, pos, yaw)
                }
                print::Plan::Storey { b } => {
                    let bd = &city.buildings[b];
                    let mut ids: Vec<u8> = bd.floors.iter().map(|f| f.id).collect();
                    ids.push(ids.iter().map(|i| i + 1).max().unwrap_or(0));
                    (Some((seed_of(c, bd), ids, bd.ring)), bd.pos, bd.yaw)
                }
            };
            gl.mode(Mode::Emissive);
            // Its pad solid, and what would stand on it see-through, both in the glow's colour
            // (docs/specs/25-the-glow.md).
            let pad = match home {
                None => &cm.temple_pad,
                Some(_) => &cm.pad,
            };
            gl.draw(
                pad,
                &(M4::t(at.x, at.y + 0.12, at.z) * M4::ry(yaw)),
                GLOW,
                1.,
            );
            gl.dither(0.6);
            let m = M4::t(at.x, at.y, at.z) * M4::ry(yaw);
            let ghost = GLOW;
            match home {
                None => gl.draw(&cm.temple[t], &m, ghost, 1.),
                Some((seed, ids, ring)) => {
                    let class = class_of(choice, city.wall, ring);
                    if let Some(h) = self.home_mesh(gl, seed, &ids, &[], t, class) {
                        gl.draw(&h.near, &m, ghost, 1.);
                    }
                }
            }
            gl.dither(1.);
            gl.mode(Mode::Lit);
        }
    }
}
