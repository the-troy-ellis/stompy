//! Tubes (docs/specs/09-ground.md, part 5, begun early for the digger's movement): the path of
//! every tunnel the digger bores, recorded as a line of points down its middle. The digger
//! doesn't ride it (the owner, 2026-12-01: no invisible tracks): rolling against a tunnel's
//! walls where they're really there, it meets the smooth round wall the tunnel was bored as
//! (the line rounded off, `near_smooth`, so the wall has no creases at its corners) rather than
//! the faceted ground, so the tunnels are the quick way about; and the line helps
//! at a mouth and a fork (`digger.rs`).
use crate::math::*;

/// How far apart a tube's points are.
pub const STEP: f32 = 2.;

/// Every tunnel's path, and which one is being bored now.
#[derive(Clone, Debug, Default)]
pub struct Tubes {
    pub list: Vec<Vec<V3>>,
    /// The tube the digger is boring, if it is.
    pub open: Option<usize>,
}

/// Where on a tube: which, the segment from point `seg` to the next, and how far along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub tube: usize,
    pub seg: usize,
    pub u: f32,
}

impl Tubes {
    /// Boring at `p`: starts a tube there if none is open, else adds a point every `STEP`.
    pub fn bore(&mut self, p: V3) {
        match self.open {
            Some(t) => {
                let pts = &mut self.list[t];
                if pts.last().is_none_or(|l| (p - *l).len() >= STEP) {
                    pts.push(p);
                }
            }
            None => {
                self.list.push(vec![p]);
                self.open = Some(self.list.len() - 1);
            }
        }
    }
    /// Done boring (at `p`): the open tube ends there. One with a single point is dropped.
    pub fn close(&mut self, p: V3) {
        if let Some(t) = self.open.take() {
            let pts = &mut self.list[t];
            if pts.last().is_some_and(|l| (p - *l).len() > 0.3) {
                pts.push(p);
            }
            if pts.len() < 2 {
                self.list.remove(t);
            }
        }
    }
    pub fn point(&self, a: At) -> V3 {
        let pts = &self.list[a.tube];
        lerp3(pts[a.seg], pts[a.seg + 1], a.u)
    }
    /// The way along the tube there (from its start to its end), unit length.
    pub fn along(&self, a: At) -> V3 {
        let pts = &self.list[a.tube];
        (pts[a.seg + 1] - pts[a.seg]).norm()
    }
    fn seg_len(&self, tube: usize, seg: usize) -> f32 {
        let pts = &self.list[tube];
        (pts[seg + 1] - pts[seg]).len().max(1e-3)
    }
    /// The places on any tube within `reach` of `p` (the nearest on each segment), closed
    /// tubes and the open one alike, with how far each is.
    pub fn near(&self, p: V3, reach: f32) -> Vec<(At, f32)> {
        let mut out = vec![];
        for (t, pts) in self.list.iter().enumerate() {
            for s in 0..pts.len().saturating_sub(1) {
                let (a, b) = (pts[s], pts[s + 1]);
                let ab = b - a;
                let u = clamp((p - a).dot(ab) / ab.dot(ab).max(1e-6), 0., 1.);
                let d = (p - (a + ab * u)).len();
                if d <= reach {
                    out.push((At { tube: t, seg: s, u }, d));
                }
            }
        }
        out
    }
    /// Moves `dist` metres along the tube from `a` (back if negative). Returns where it got to,
    /// and whether it ran off an end (it stops at the end).
    pub fn advance(&self, mut a: At, mut dist: f32) -> (At, bool) {
        let last = self.list[a.tube].len() - 2;
        loop {
            let len = self.seg_len(a.tube, a.seg);
            let u = a.u + dist / len;
            if u > 1. {
                if a.seg == last {
                    return (At { u: 1., ..a }, true);
                }
                dist = (u - 1.) * len;
                a = At {
                    seg: a.seg + 1,
                    u: 0.,
                    ..a
                };
            } else if u < 0. {
                if a.seg == 0 {
                    return (At { u: 0., ..a }, true);
                }
                dist = u * len;
                a = At {
                    seg: a.seg - 1,
                    u: 1.,
                    ..a
                };
            } else {
                return (At { u, ..a }, false);
            }
        }
    }
    /// The end of the tube `a` is heading for, going `sign` (+1 to its end, -1 to its start).
    pub fn end(&self, a: At, sign: f32) -> V3 {
        let pts = &self.list[a.tube];
        if sign > 0. {
            *pts.last().unwrap()
        } else {
            pts[0]
        }
    }
}

/// The nearest place on a tube to a point, on the tube's path rounded off: the recorded path is
/// straight pieces 2 m long with a corner at every point, and a wall built round it would have a
/// crease at every corner on the inside of a bend (or where it levels out) for a ball rolling
/// along it to catch on. Rounded (corners cut, twice over, round the piece it's nearest), the path
/// bends smoothly, so the wall does.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    /// The recorded piece it's by (for what's ahead and behind), the point on the rounded path,
    /// the path's way there (unit, from start to end) and how far the point is.
    pub at: At,
    pub p: V3,
    pub t: V3,
    pub dist: f32,
}
impl Tubes {
    /// The nearest place on any tube's rounded path within `reach` of `p`.
    pub fn near_smooth(&self, p: V3, reach: f32) -> Option<Near> {
        let mut best: Option<Near> = None;
        // The nearest recorded piece of each tube near enough (its rounded path is never more
        // than a little off it).
        let mut each: Vec<(At, f32)> = vec![];
        for (a, d) in self.near(p, reach + 1.) {
            match each.iter_mut().find(|e| e.0.tube == a.tube) {
                Some(e) if d < e.1 => *e = (a, d),
                Some(_) => {}
                None => each.push((a, d)),
            }
        }
        for (a, _) in each {
            let pts = &self.list[a.tube];
            let (lo, hi) = (a.seg.saturating_sub(2), (a.seg + 3).min(pts.len() - 1));
            let mut w: Vec<V3> = pts[lo..=hi].to_vec();
            for _ in 0..2 {
                w = chaikin(&w);
            }
            for k in 0..w.len().saturating_sub(1) {
                let (q0, q1) = (w[k], w[k + 1]);
                let ab = q1 - q0;
                let len2 = ab.dot(ab).max(1e-6);
                let u = clamp((p - q0).dot(ab) / len2, 0., 1.);
                let q = q0 + ab * u;
                let d = (p - q).len();
                if d > reach || best.is_some_and(|b| d >= b.dist) {
                    continue;
                }
                // The way, eased from the piece before to the piece after across this one, so it
                // turns smoothly too.
                let here = ab.norm();
                let before = if k > 0 {
                    (w[k] - w[k - 1]).norm()
                } else {
                    here
                };
                let after = if k + 2 < w.len() {
                    (w[k + 2] - w[k + 1]).norm()
                } else {
                    here
                };
                let t = if u < 0.5 {
                    lerp3(before, here, 0.5 + u)
                } else {
                    lerp3(here, after, u - 0.5)
                }
                .norm();
                best = Some(Near {
                    at: a,
                    p: q,
                    t,
                    dist: d,
                });
            }
        }
        best
    }
}
/// Corners cut: each piece's quarter and three-quarter points, the ends kept.
fn chaikin(w: &[V3]) -> Vec<V3> {
    if w.len() < 3 {
        return w.to_vec();
    }
    let mut out = vec![w[0]];
    for k in 0..w.len() - 1 {
        let (a, b) = (w[k], w[k + 1]);
        if k > 0 {
            out.push(lerp3(a, b, 0.25));
        }
        if k + 2 < w.len() {
            out.push(lerp3(a, b, 0.75));
        }
    }
    out.push(w[w.len() - 1]);
    out
}

fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tube_records_its_path_and_is_ridden_along_it() {
        let mut t = Tubes::default();
        for k in 0..=10 {
            t.bore(v3(k as f32, 0., (k as f32 * 0.3).sin() * 2.));
        }
        t.close(v3(10.5, 0., 0.));
        assert_eq!(t.list.len(), 1);
        assert!(t.open.is_none());
        let n = t.list[0].len();
        assert!((4..=8).contains(&n), "a point every 2 m: {n}");
        // Near its middle, and along it to the end.
        let (a, d) = t.near(v3(5., 1., 0.), 3.)[0];
        assert!(d < 3.);
        let (b, off) = t.advance(a, 2.);
        assert!(!off && (t.point(b) - t.point(a)).len() > 1.5);
        let (c, off) = t.advance(a, 50.);
        assert!(off && (t.point(c) - v3(10.5, 0., 0.)).len() < 0.01);
        let (_, off) = t.advance(a, -50.);
        assert!(off);
        // Rounded, the path near a corner is a little inside it, and its way turns smoothly.
        let mut r = Tubes::default();
        r.list.push(vec![
            v3(0., 0., 0.),
            v3(0., 0., 2.),
            v3(2., 0., 2.),
            v3(4., 0., 2.),
        ]);
        let n = r.near_smooth(v3(0., 0., 2.), 3.).unwrap();
        assert!(n.dist > 0.1, "the corner is cut: {}", n.dist);
        let n1 = r.near_smooth(v3(0.6, 0., 1.6), 3.).unwrap();
        let n2 = r.near_smooth(v3(0.8, 0., 1.8), 3.).unwrap();
        assert!(n1.t.dot(n2.t) > 0.95, "no sudden turn");
        // A single point isn't a tube.
        t.bore(v3(40., 0., 0.));
        t.close(v3(40., 0., 0.));
        assert_eq!(t.list.len(), 1);
    }
}
