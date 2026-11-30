//! Drawing the diggable ground (docs/specs/09-ground.md): surface nets over a chunk's corners. One
//! vertex inside each cell the surface crosses, at the average of where it crosses the cell's
//! edges; one quad round each edge it crosses, flat-shaded. Faceted and chunky, not cubes, not
//! smooth. CPU only (no GL), so it runs on a worker thread and in the measurements.
use stompy_sim::data::PalDef;
use stompy_sim::ground::{Grid, Mat, MeshJob, CH};
use stompy_sim::math::*;

/// A chunk's drawn surface: 9 floats a vertex (position, normal, colour), three vertices a
/// triangle, as `mesh::Builder` makes.
#[derive(Default)]
pub struct Surface {
    pub data: Vec<f32>,
}
impl Surface {
    pub fn tris(&self) -> usize {
        self.data.len() / 27
    }
}
/// Scratch space reused between chunks, so meshing allocates nothing once warm.
#[derive(Default)]
pub struct Mesher {
    vert: Vec<i32>,
    pos: Vec<V3>,
}
/// The place's ground colours, as the old ground used them: low, middle and high ground, and rock
/// on the slopes. The world shader puts them onto the place's ramp by how bright they are, so a
/// material is told by how light or dark it is (its own bands come with part 3).
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub low: [f32; 3],
    pub mid: [f32; 3],
    pub high: [f32; 3],
    pub rock: [f32; 3],
}
impl Paint {
    pub fn of(p: &PalDef) -> Paint {
        Paint {
            low: p.low,
            mid: p.mid,
            high: p.high,
            rock: p.rock,
        }
    }
    /// A face's colour: the old ground's by height and slope, with a little grain, then by what
    /// it is made of: the sand on top as the old ground was, earth darker, rock and bedrock darker
    /// still, ore a little brighter than rock, paving light.
    pub fn face(&self, mat: Mat, at: V3, n: V3) -> [f32; 3] {
        let u = clamp(at.y / 230., 0., 1.);
        let slope = 1. - n.y.abs();
        let h = (at.x * 12.9898 + at.z * 78.233 + at.y * 3.7).sin() * 43758.547;
        let grain = 1. + (h - h.floor()) * 0.08 - 0.04;
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| lerp(a[k], b[k], t));
        let base = if u < 0.5 {
            mix(self.low, self.mid, u * 2.)
        } else {
            mix(self.mid, self.high, (u - 0.5) * 2.)
        };
        let top = mix(base, self.rock, smooth((slope - 0.25) / 0.3));
        let c = match mat {
            Mat::Sand | Mat::Air => top,
            Mat::Earth => mix(top, self.rock, 0.3).map(|v| v * 0.72),
            Mat::Rock => self.rock.map(|v| v * 0.8),
            Mat::Ore => self.rock.map(|v| v * 1.15),
            Mat::Bedrock => self.rock.map(|v| v * 0.4),
            Mat::Paving => self.mid.map(|v| v * 1.08),
        };
        c.map(|v| clamp(v * grain, 0., 1.))
    }
}
impl Mesher {
    /// The surface of chunk `id` straight from the grid, in the desert's colours (the tools).
    pub fn mesh(&mut self, g: &Grid, id: usize, out: &mut Surface) {
        let paint = Paint::of(&stompy_sim::data::PALS[0]);
        self.mesh_job(&g.job(id), &paint, out);
    }
    /// A chunk's surface from its copied-out corners, into `out`: on any thread.
    pub fn mesh_job(&mut self, job: &MeshJob, paint: &Paint, out: &mut Surface) {
        out.data.clear();
        let n = CH + 3; // corners gathered a side, from one before the chunk
        let nc = CH + 1; // cells with a vertex a side: the chunk's and one before it
        let at = |x: usize, y: usize, z: usize| (y * n + z) * n + x;
        let (base, cell, dens) = (job.base, job.cell, &job.d);
        self.vert.clear();
        self.vert.resize(nc * nc * nc, -1);
        self.pos.clear();
        // The cells' vertices.
        const EDGES: [(usize, usize); 12] = [
            (0, 1),
            (2, 3),
            (4, 5),
            (6, 7),
            (0, 2),
            (1, 3),
            (4, 6),
            (5, 7),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for y in 0..nc {
            for z in 0..nc {
                for x in 0..nc {
                    let mut c = [0f32; 8];
                    let (mut pos, mut neg) = (false, false);
                    for (b, v) in c.iter_mut().enumerate() {
                        let d = dens[at(x + (b & 1), y + ((b >> 2) & 1), z + ((b >> 1) & 1))];
                        *v = d as f32;
                        pos |= d > 0;
                        neg |= d <= 0;
                    }
                    if !(pos && neg) {
                        continue;
                    }
                    let corner =
                        |b: usize| v3((b & 1) as f32, ((b >> 2) & 1) as f32, ((b >> 1) & 1) as f32);
                    let (mut sum, mut k) = (V3::ZERO, 0.);
                    for (a, b) in EDGES {
                        if (c[a] > 0.) != (c[b] > 0.) {
                            let t = c[a] / (c[a] - c[b]);
                            sum = sum + corner(a) + (corner(b) - corner(a)) * t;
                            k += 1.;
                        }
                    }
                    let p = base + (v3(x as f32, y as f32, z as f32) + sum * (1. / k)) * cell;
                    self.vert[(y * nc + z) * nc + x] = self.pos.len() as i32;
                    self.pos.push(p);
                }
            }
        }
        // A quad round each crossed edge the chunk owns: edges from its own corners.
        let vid = |x: usize, y: usize, z: usize| self.vert[(y * nc + z) * nc + x];
        let quad = |q: [i32; 4], solid_first: bool, axis: V3, data: &mut Vec<f32>| {
            if q.iter().any(|&v| v < 0) {
                return;
            }
            let p = q.map(|v| self.pos[v as usize]);
            let out = if solid_first { axis } else { axis * -1. };
            // The natural ground's layer just inside the face, so a layer thinner than a cell
            // still reads.
            let centre = (p[0] + p[1] + p[2] + p[3]) * 0.25;
            let mat = job.layer_at(centre - out * (cell * 0.15));
            let fnorm = (p[2] - p[0]).cross(p[3] - p[1]);
            let fnorm = if fnorm.dot(out) < 0. {
                fnorm * -1.
            } else {
                fnorm
            }
            .norm();
            let col = paint.face(mat, centre, fnorm);
            for tri in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                let nrm = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                let (a, b, c) = if nrm.dot(out) >= 0. {
                    (tri[0], tri[1], tri[2])
                } else {
                    (tri[0], tri[2], tri[1])
                };
                let nn = (b - a).cross(c - a).norm();
                for v in [a, b, c] {
                    data.extend_from_slice(&[
                        v.x, v.y, v.z, nn.x, nn.y, nn.z, col[0], col[1], col[2],
                    ]);
                }
            }
        };
        for y in 1..=CH {
            for z in 1..=CH {
                for x in 1..=CH {
                    let d0 = dens[at(x, y, z)];
                    for (dx, dy, dz) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                        let d1 = dens[at(x + dx, y + dy, z + dz)];
                        if (d0 > 0) == (d1 > 0) {
                            continue;
                        }
                        // The four cells round the edge (cell (a, b, c) spans corners a..a+1).
                        let q = if dx == 1 {
                            [
                                vid(x, y - 1, z - 1),
                                vid(x, y, z - 1),
                                vid(x, y, z),
                                vid(x, y - 1, z),
                            ]
                        } else if dy == 1 {
                            [
                                vid(x - 1, y, z - 1),
                                vid(x, y, z - 1),
                                vid(x, y, z),
                                vid(x - 1, y, z),
                            ]
                        } else {
                            [
                                vid(x - 1, y - 1, z),
                                vid(x, y - 1, z),
                                vid(x, y, z),
                                vid(x - 1, y, z),
                            ]
                        };
                        let axis = v3(dx as f32, dy as f32, dz as f32);
                        quad(q, d0 > 0, axis, &mut out.data);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stompy_sim::terrain::Terrain;
    fn grid() -> Grid {
        Grid::from_terrain(&Terrain::new(3, false), 4., 192., 30.)
    }
    #[test]
    fn the_surface_is_drawn_where_the_ground_is_and_faces_up() {
        let g = grid();
        let (mut m, mut s) = (Mesher::default(), Surface::default());
        let mut tris = 0;
        for id in 0..g.chunks() {
            if !g.is_mixed(id) {
                continue;
            }
            m.mesh(&g, id, &mut s);
            tris += s.tris();
            for v in s.data.chunks(9) {
                assert!(v.iter().all(|f| f.is_finite()));
                // Undug ground: every vertex is on the surface, and faces point up out of it.
                assert!((v[1] - g.height(v[0], v[2])).abs() < g.cell * 1.5);
                assert!(v[4] > -0.2, "a face pointing down: {:?}", &v[3..6]);
            }
        }
        // Two triangles a cell, near enough, over the area.
        let cells = (192. / 4.) * (192. / 4.);
        assert!(
            tris as f32 > cells * 1.5 && (tris as f32) < cells * 3.5,
            "{tris}"
        );
    }
    #[test]
    fn dug_ground_is_watertight_across_chunks() {
        use std::collections::HashMap;
        let mut g = grid();
        // A crater and a tunnel right across chunk corners (chunks are 64 m).
        let top = g.height(0., 0.);
        g.carve(v3(0., top, 0.), v3(0., top, 0.), 9.);
        g.carve(v3(-60., top - 12., 0.5), v3(60., top - 8., 0.5), 3.);
        let (mut m, mut s) = (Mesher::default(), Surface::default());
        let key = |v: &[f32]| {
            (
                (v[0] * 1000.).round() as i64,
                (v[1] * 1000.).round() as i64,
                (v[2] * 1000.).round() as i64,
            )
        };
        type Corner = (i64, i64, i64);
        let mut edges: HashMap<(Corner, Corner), u32> = HashMap::new();
        for id in 0..g.chunks() {
            if !g.is_mixed(id) {
                continue;
            }
            m.mesh(&g, id, &mut s);
            for tri in s.data.chunks(27) {
                let p = [key(&tri[0..3]), key(&tri[9..12]), key(&tri[18..21])];
                for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                    *edges
                        .entry(if a < b { (a, b) } else { (b, a) })
                        .or_default() += 1;
                }
            }
        }
        // No edge away from the grid's own border is left open (used by one triangle only): no
        // holes. (Surface nets can share an edge between four triangles where two sheets of the
        // surface pinch together; that's no hole.)
        let lim = ((192. / 2. - 8.) * 1000.) as i64;
        let inside = |v: (i64, i64, i64)| v.0.abs() < lim && v.2.abs() < lim;
        let open: Vec<_> = edges
            .iter()
            .filter(|(e, n)| **n % 2 == 1 && inside(e.0) && inside(e.1))
            .collect();
        assert!(
            open.is_empty(),
            "{} open edges, e.g. {:?}",
            open.len(),
            open.first()
        );
    }
    #[test]
    fn a_dug_hole_shows_walls_and_a_floor() {
        let mut g = grid();
        let top = g.height(0., 0.);
        // A shaft straight down: steep walls, a floor at the bottom.
        g.carve(v3(0., top + 4., 0.), v3(0., top - 20., 0.), 7.);
        let (mut m, mut s) = (Mesher::default(), Surface::default());
        let mut down = 0;
        let mut sideways = 0;
        for id in g.take_dirty(V3::ZERO) {
            m.mesh(&g, id, &mut s);
            for v in s.data.chunks(9) {
                if v[4] > 0.7 && v[1] < top - 16. {
                    down += 1; // the floor of the hole
                }
                if v[4].abs() < 0.5 {
                    sideways += 1; // its walls
                }
            }
        }
        assert!(down > 0 && sideways > 0, "{down} {sideways}");
    }
}
