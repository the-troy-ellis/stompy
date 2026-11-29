//! Drawing the diggable ground (docs/specs/09-ground.md): surface nets over a chunk's corners. One
//! vertex inside each cell the surface crosses, at the average of where it crosses the cell's
//! edges; one quad round each edge it crosses, flat-shaded. Faceted and chunky, not cubes, not
//! smooth. CPU only (no GL), so it runs on a worker thread and in the measurements.
use stompy_sim::ground::{Grid, Mat, CH};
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
    d: Vec<i8>,
    m: Vec<u8>,
    vert: Vec<i32>,
    pos: Vec<V3>,
}
/// A placeholder colour per material; the ground's ramp bands come with part 3.
fn colour(m: Mat) -> [f32; 3] {
    match m {
        Mat::Sand => [0.85, 0.62, 0.38],
        Mat::Earth => [0.6, 0.38, 0.26],
        Mat::Rock => [0.42, 0.36, 0.38],
        Mat::Ore => [0.95, 0.55, 0.2],
        Mat::Bedrock => [0.22, 0.2, 0.24],
        Mat::Paving => [0.7, 0.68, 0.64],
        Mat::Air => [1., 0., 1.],
    }
}
impl Mesher {
    /// The surface of chunk `id`, into `out`.
    pub fn mesh(&mut self, g: &Grid, id: usize, out: &mut Surface) {
        out.data.clear();
        g.gather(id, &mut self.d, &mut self.m);
        let n = CH + 3; // corners gathered a side, from one before the chunk
        let nc = CH + 1; // cells with a vertex a side: the chunk's and one before it
        let at = |x: usize, y: usize, z: usize| (y * n + z) * n + x;
        let (cx, cy, cz) = g.chunk_of(id);
        let base = g.pos(cx * CH, cy * CH, cz * CH) - v3(1., 1., 1.) * g.cell;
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
                        let d = self.d[at(x + (b & 1), y + ((b >> 2) & 1), z + ((b >> 1) & 1))];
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
                    let p = base + (v3(x as f32, y as f32, z as f32) + sum * (1. / k)) * g.cell;
                    self.vert[(y * nc + z) * nc + x] = self.pos.len() as i32;
                    self.pos.push(p);
                }
            }
        }
        // A quad round each crossed edge the chunk owns: edges from its own corners.
        let vid = |x: usize, y: usize, z: usize| self.vert[(y * nc + z) * nc + x];
        let quad = |q: [i32; 4], solid_first: bool, axis: V3, mat: Mat, data: &mut Vec<f32>| {
            if q.iter().any(|&v| v < 0) {
                return;
            }
            let p = q.map(|v| self.pos[v as usize]);
            let out = if solid_first { axis } else { axis * -1. };
            // The natural ground's layer just inside the face, so a layer thinner than a cell
            // still reads; a material laid down (paving) keeps its own.
            let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25 - out * (g.cell * 0.15);
            let col = colour(match mat {
                Mat::Paving | Mat::Bedrock => mat,
                _ => g.material_at_point(mid),
            });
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
                    let d0 = self.d[at(x, y, z)];
                    let m0 = Mat::from_u8(self.m[at(x, y, z)]);
                    for (dx, dy, dz) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                        let d1 = self.d[at(x + dx, y + dy, z + dz)];
                        if (d0 > 0) == (d1 > 0) {
                            continue;
                        }
                        let mat = if d0 > 0 {
                            m0
                        } else {
                            Mat::from_u8(self.m[at(x + dx, y + dy, z + dz)])
                        };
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
                        quad(q, d0 > 0, axis, mat, &mut out.data);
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
