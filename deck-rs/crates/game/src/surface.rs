//! Drawing the diggable ground (docs/specs/09-ground.md): surface nets over a chunk's corners. One
//! vertex inside each cell the surface crosses, at the average of where it crosses the cell's
//! edges; one quad round each edge it crosses, flat-shaded. Faceted and chunky, not cubes, not
//! smooth. CPU only (no GL), so it runs on a worker thread and in the measurements.
use stompy_sim::data::PalDef;
use stompy_sim::ground::{band, tint, Grid, Mat, MeshJob, CH};
use stompy_sim::math::*;

/// A chunk's drawn surface: 9 floats a vertex (position, normal, colour), three vertices a
/// triangle, as `mesh::Builder` makes.
#[derive(Default)]
pub struct Surface {
    pub data: Vec<f32>,
    /// Where the surface cuts an ore seam: a point on each face of ore and its normal, for the
    /// glints.
    pub glints: Vec<[f32; 6]>,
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
/// material is told by how light or dark it is, and a cut face shows bands.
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
    /// it is made of (`ground::tint`) and the stratum it is in, `band`.
    pub fn face(&self, mat: Mat, at: V3, n: V3, band: i32) -> [f32; 3] {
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
        tint(mat, top, self.rock, self.mid, band).map(|v| clamp(v * grain, 0., 1.))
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
        out.glints.clear();
        let n = CH + 3; // corners gathered a side, from one before the chunk
        let nc = CH + 1; // cells with a vertex a side: the chunk's and one before it
        let at = |x: usize, y: usize, z: usize| (y * n + z) * n + x;
        let (cell, dens) = (job.cell, &job.d);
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
                    // (from the grid's own first corner and this cell's index in the grid, not
                    // the chunk's: the same vertex drawn by the chunk next door lands on the
                    // same point exactly, no hairline crack between them)
                    let [fx, fy, fz] = job.first;
                    let gi = v3(
                        (fx + x as i32) as f32,
                        (fy + y as i32) as f32,
                        (fz + z as i32) as f32,
                    );
                    let p = job.origin + (gi + sum * (1. / k)) * cell;
                    self.vert[(y * nc + z) * nc + x] = self.pos.len() as i32;
                    self.pos.push(p);
                }
            }
        }
        // A quad round each crossed edge the chunk owns: edges from its own corners.
        let vid = |x: usize, y: usize, z: usize| self.vert[(y * nc + z) * nc + x];
        let quad =
            |q: [i32; 4], solid_first: bool, axis: V3, laid: Option<Mat>, surf: &mut Surface| {
                // Round an x or a z edge the cells' order turns about +axis; round a y edge,
                // about -y. Facing out means turning about `out`.
                let wound_out = solid_first == (axis.y == 0.);
                if q.iter().any(|&v| v < 0) {
                    return;
                }
                let p = q.map(|v| self.pos[v as usize]);
                let out = if solid_first { axis } else { axis * -1. };
                // The natural ground's layer just inside the face, so a layer thinner than a cell
                // still reads.
                let centre = (p[0] + p[1] + p[2] + p[3]) * 0.25;
                let inside = centre - out * (cell * 0.15);
                let (natural, depth) = job.layer_at(inside);
                // What was laid over the natural layers (fallen sand) shows instead.
                let mat = laid.unwrap_or(natural);
                let fnorm = (p[2] - p[0]).cross(p[3] - p[1]);
                let fnorm = if fnorm.dot(out) < 0. {
                    fnorm * -1.
                } else {
                    fnorm
                }
                .norm();
                let col = paint.face(mat, centre, fnorm, band(depth, inside, job.seed));
                if mat == Mat::Ore {
                    let g = centre + fnorm * 0.08;
                    surf.glints.push([g.x, g.y, g.z, fnorm.x, fnorm.y, fnorm.z]);
                }
                // Wound from the four cells' order round the edge, so it faces out the same
                // way as its neighbours (bug 14: each triangle was turned to face `out` on its
                // own, so where the surface folds inside a quad one of its two turned to face
                // in, and with backs culled it was a see-through hole). Split on the diagonal
                // that folds it least.
                let p = if wound_out {
                    p
                } else {
                    [p[0], p[3], p[2], p[1]]
                };
                let tn = |a: V3, b: V3, c: V3| (b - a).cross(c - a).norm();
                let fold = |t: [[V3; 3]; 2]| {
                    tn(t[0][0], t[0][1], t[0][2]).dot(tn(t[1][0], t[1][1], t[1][2]))
                };
                let a = [[p[0], p[1], p[2]], [p[0], p[2], p[3]]];
                let b = [[p[1], p[2], p[3]], [p[1], p[3], p[0]]];
                let tris = if fold(b) > fold(a) { b } else { a };
                let data = &mut surf.data;
                for [a, b, c] in tris {
                    let nn = tn(a, b, c);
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
                        let laid = if d0 > 0 {
                            job.laid(x, y, z)
                        } else {
                            job.laid(x + dx, y + dy, z + dz)
                        };
                        quad(q, d0 > 0, axis, laid, out);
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
    fn a_cut_through_an_ore_seam_glints_and_one_through_earth_does_not() {
        let mut g = Grid::from_terrain(&Terrain::new(3, false), 2., 192., 30.);
        // Find a seam a little way down, and one spot with none.
        let (mut ore, mut none) = (None, None);
        for k in (8..88).step_by(3) {
            for i in (8..88).step_by(3) {
                let p = g.pos(i, 0, k);
                let at = v3(p.x, g.height(p.x, p.z) - 12., p.z);
                let near = (0..12).any(|d| {
                    let a = d as f32 * TAU / 12.;
                    g.material_near(at + v3(a.cos() * 3., 0., a.sin() * 3.)) == Mat::Ore
                });
                if near && ore.is_none() {
                    ore = Some(at);
                } else if !near && g.material_near(at) == Mat::Earth && none.is_none() {
                    none = Some(at);
                }
            }
        }
        let glints = |g: &mut Grid, at: V3| {
            g.take_dirty(V3::ZERO);
            g.carve(at, at, 4.);
            let (mut m, mut s) = (Mesher::default(), Surface::default());
            let mut n = 0;
            for id in g.take_dirty(V3::ZERO) {
                m.mesh(g, id, &mut s);
                n += s.glints.len();
            }
            n
        };
        assert!(glints(&mut g, ore.expect("a seam")) > 0);
        assert_eq!(glints(&mut g, none.expect("plain earth")), 0);
    }
    #[test]
    fn a_cut_face_shows_bands() {
        let p = Paint::of(&stompy_sim::data::PALS[0]);
        let (at, n) = (v3(0., 10., 0.), v3(1., 0., 0.));
        let (a, b) = (p.face(Mat::Rock, at, n, 0), p.face(Mat::Rock, at, n, 1));
        assert!((a[0] - b[0]).abs() > 0.05, "{a:?} {b:?}");
        // Loose ground has none, and each layer down is darker.
        assert_eq!(p.face(Mat::Sand, at, n, 0), p.face(Mat::Sand, at, n, 1));
        let lum = |c: [f32; 3]| c[0] + c[1] + c[2];
        assert!(lum(p.face(Mat::Sand, at, n, 0)) > lum(p.face(Mat::Earth, at, n, 0)));
        assert!(lum(p.face(Mat::Earth, at, n, 0)) > lum(p.face(Mat::Bedrock, at, n, 0)));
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
#[cfg(test)]
mod stale {
    use super::*;
    use stompy_sim::terrain::Terrain;
    /// Digging bit by bit and redrawing only the chunks the grid marks leaves every chunk drawn
    /// as a fresh drawing of the whole would (nothing left over from before: no cracks).
    #[test]
    fn redrawing_only_marked_chunks_matches_drawing_everything() {
        let mut g = Grid::from_terrain(&Terrain::new(3, false), 2., 192., 30.);
        let (mut m, mut s) = (Mesher::default(), Surface::default());
        let mut drawn: Vec<Vec<f32>> = vec![vec![]; g.chunks()];
        for id in 0..g.chunks() {
            if g.is_mixed(id) {
                m.mesh(&g, id, &mut s);
                drawn[id] = s.data.clone();
            }
        }
        g.take_dirty(V3::ZERO);
        let top = g.height(0., 0.);
        // A winding bore through chunk corners, some craters, and the settling after.
        let mut prev = v3(-70., top - 10., -3.);
        for k in 0..80 {
            let t = k as f32 * 1.7;
            let p = v3(
                -70. + t,
                top - 10. + (t * 0.08).sin() * 6.,
                (t * 0.05).sin() * 20.,
            );
            g.carve(prev, p, 3.);
            prev = p;
            if k % 20 == 0 {
                let c = v3(p.x + 5., g.height(p.x + 5., p.z), p.z);
                g.carve(c, c, 5.);
            }
            // Small bites right on chunk edges and corners (chunks are 32 m at 2 m).
            let e = 32. * (k % 5) as f32 - 64.;
            let b = v3(
                e + (k % 3) as f32 - 1.,
                top - 4. - (k % 7) as f32 * 2.,
                e * 0.5 - 0.5 * (k % 2) as f32,
            );
            g.carve(b, b, 1.3 + (k % 4) as f32 * 0.3);
            for _ in 0..3 {
                g.settle();
            }
            for id in g.take_dirty(V3::ZERO) {
                m.mesh(&g, id, &mut s);
                drawn[id] = s.data.clone();
            }
        }
        let mut stale = vec![];
        for id in 0..g.chunks() {
            let fresh = if g.is_mixed(id) {
                m.mesh(&g, id, &mut s);
                s.data.clone()
            } else {
                vec![]
            };
            if fresh != drawn[id] {
                stale.push(id);
            }
        }
        assert!(
            stale.is_empty(),
            "{} chunks left stale: {:?}",
            stale.len(),
            &stale[..stale.len().min(8)]
        );
    }
    /// Bug 14 (the owner, 2026-12-05: "The missing triangle bug in the tunnels / terrain is
    /// still there"): the ground is drawn with its backs culled, so a triangle wound the wrong
    /// way is a see-through hole. Every edge two triangles share must run one way in one and the
    /// other way in the other (one surface, all facing out), through tunnels, craters and the
    /// natural ground, at both cell sizes.
    #[test]
    fn every_triangle_faces_out_the_same_way_as_its_neighbours() {
        use std::collections::HashMap;
        // (exactly, to the bit: a vertex two chunks draw is one point, no hairline between them)
        type Corner = (u32, u32, u32);
        let key = |v: &[f32]| -> Corner { (v[0].to_bits(), v[1].to_bits(), v[2].to_bits()) };
        for cell in [2., 4.] {
            let mut g = Grid::from_terrain(&Terrain::new(3, false), cell, 192., 30.);
            let top = g.height(0., 0.);
            // Tunnels that cross, bend, climb and dive; craters; a bore just under the surface.
            let mut prev = v3(-80., top - 12., -20.);
            for k in 0..120 {
                let t = k as f32 * 1.4;
                let p = v3(
                    -80. + t,
                    top - 12. + (t * 0.11).sin() * 7.,
                    -20. + (t * 0.07).sin() * 30.,
                );
                g.carve(prev, p, 3. + (k % 3) as f32 * 0.7);
                prev = p;
            }
            g.carve(v3(0., top - 30., -60.), v3(0., top - 6., 60.), 4.);
            g.carve(v3(-60., top - 3., 30.), v3(60., top - 2., 35.), 3.);
            for k in 0..6 {
                let c = v3(-50. + k as f32 * 20., 0., 10. - k as f32 * 6.);
                let c = v3(c.x, g.height(c.x, c.z), c.z);
                g.carve(c, c, 4. + k as f32);
            }
            let (mut m, mut s) = (Mesher::default(), Surface::default());
            let mut way: HashMap<(Corner, Corner), i32> = HashMap::new();
            for id in 0..g.chunks() {
                if !g.is_mixed(id) {
                    continue;
                }
                m.mesh(&g, id, &mut s);
                for tri in s.data.chunks(27) {
                    let p = [key(&tri[0..3]), key(&tri[9..12]), key(&tri[18..21])];
                    for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                        // +1 one way, -1 the other: a matched pair sums to 0. (A triangle with
                        // two corners at one point is no hole.)
                        if a == b {
                            continue;
                        }
                        let (e, d) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
                        *way.entry(e).or_default() += d;
                    }
                }
            }
            let inside = |v: Corner| {
                let (x, z) = (f32::from_bits(v.0), f32::from_bits(v.2));
                x.abs() < 192. / 2. - 8. && z.abs() < 192. / 2. - 8.
            };
            let bad: Vec<_> = way
                .iter()
                .filter(|(e, n)| **n != 0 && inside(e.0) && inside(e.1))
                .collect();
            assert!(
                bad.is_empty(),
                "cell {cell}: {} edges whose triangles face different ways, e.g. {:?}",
                bad.len(),
                bad.first()
            );
        }
    }
}
