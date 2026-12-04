//! Tubes (docs/specs/09-ground.md, part 5, begun early for the digger's movement): the path of
//! every tunnel the digger bores, recorded as a line of points down its middle. The digger
//! doesn't ride it (the owner, 2026-12-01: no invisible tracks): it rolls on the ground as it was
//! really dug (docs/specs/11-digger-engine.md). The line helps at a mouth and a fork
//! (`digger.rs`), and the tiny robots walk it.
use crate::math::*;

/// How far apart a tube's points are.
pub const STEP: f32 = 2.;

/// Every tunnel's path, and which one is being bored now.
#[derive(Clone, Debug, Default)]
pub struct Tubes {
    pub list: Vec<Vec<V3>>,
    /// The tube the digger is boring, if it is.
    pub open: Option<usize>,
    /// Each tube's box (its lowest and highest corners), and the points it was worked out from
    /// (how many, and the first), so `near` skips tubes nowhere near (the tunnels' review,
    /// 2026-12-04: 6 km of tunnels cost 0.5 ms a frame, looked through point by point). Kept by
    /// `bore` and `close`; a tube added any other way, or changed, has none that fits and is
    /// looked through as before.
    bounds: Vec<Bound>,
}
#[derive(Clone, Copy, Debug)]
struct Bound {
    lo: V3,
    hi: V3,
    n: usize,
    first: V3,
}
impl Bound {
    fn of(pts: &[V3]) -> Bound {
        let (mut lo, mut hi) = (pts[0], pts[0]);
        for p in pts {
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        Bound {
            lo,
            hi,
            n: pts.len(),
            first: pts[0],
        }
    }
    fn fits(&self, pts: &[V3]) -> bool {
        pts.len() == self.n && pts.first() == Some(&self.first)
    }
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
        self.rebound();
        match self.open {
            Some(t) => {
                let pts = &mut self.list[t];
                if pts.last().is_none_or(|l| (p - *l).len() >= STEP) {
                    pts.push(p);
                    self.bounds[t] = Bound::of(pts);
                }
            }
            None => {
                self.list.push(vec![p]);
                self.open = Some(self.list.len() - 1);
                self.bounds.push(Bound::of(&[p]));
            }
        }
    }
    /// Every tube's box worked out afresh where it no longer fits (one added or changed some
    /// other way: call it after pushing a tube onto `list`).
    pub fn rebound(&mut self) {
        self.bounds.truncate(self.list.len());
        for (t, pts) in self.list.iter().enumerate() {
            if pts.is_empty() {
                continue;
            }
            match self.bounds.get(t) {
                Some(b) if b.fits(pts) => {}
                Some(_) => self.bounds[t] = Bound::of(pts),
                None => self.bounds.push(Bound::of(pts)),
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
            self.bounds.clear();
            self.rebound();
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
            if let Some(b) = self.bounds.get(t).filter(|b| b.fits(pts)) {
                let r = v3(reach, reach, reach);
                let (lo, hi) = (b.lo - r, b.hi + r);
                if p.x < lo.x || p.y < lo.y || p.z < lo.z || p.x > hi.x || p.y > hi.y || p.z > hi.z
                {
                    continue;
                }
            }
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
        // Its box skips it from far away, and finds the same places near it as looking through
        // every segment does.
        let mut far = t.clone();
        far.bounds.clear();
        for p in [
            v3(5., 1., 0.),
            v3(0., 0., 3.),
            v3(40., 0., 0.),
            v3(10.4, 2., 0.5),
        ] {
            for reach in [0.5, 3., 20.] {
                assert_eq!(t.near(p, reach), far.near(p, reach), "{p:?} {reach}");
            }
        }
        assert!(t.bounds.len() == 1 && t.near(v3(40., 0., 0.), 3.).is_empty());
        // A single point isn't a tube.
        t.bore(v3(40., 0., 0.));
        t.close(v3(40., 0., 0.));
        assert_eq!(t.list.len(), 1);
    }
}
