//! The city wall and the sprawl outside it: proposed, shown only in CITY TEST (the owner,
//! 2026-12-07: "there is a city wall at the edge of the surgeons reach. The buildings inside house
//! the upper class cultists, (temple priests, wealthy robots). Outside of the walls are the lower
//! class miners / laborers the houses look much more hand built. This allows the population to
//! sprawl out more and makes the lore more interesting"; `docs/specs/08-buildings.md`, "The wall
//! and the sprawl").
//!
//! The wall stands at the edge of the site, as far as the surgeon prints: a gate on each spoke
//! for the robots, and a great one on the temple's spoke for the demigods it makes. Outside it,
//! the robots' own shacks, built by hand where the arms can't reach, in loose rows that thin out
//! away from the wall, leaving the roads out of the gates clear. The wall stops demigods, its
//! gates open (`wall_push`; the owner, 2026-12-09: "it should be able to be shot down but not
//! walked through"); the shacks break like one-storey homes (`wreck.rs`). Nothing builds the
//! shacks in play (no city has any but CITY TEST's).
use crate::game::Game;
use crate::math::*;
use crate::print::{spoke_a, SITE_R, SPOKES};

/// The wall's middle, from the furnace's middle: on the site's level ground, just inside its
/// edge, past the outer ring's pads. Its thickness and height (a demigod looks over it).
pub const WALL_R: f32 = SITE_R - 1.;
pub const WALL_T: f32 = 1.6;
pub const WALL_H: f32 = 7.;
/// A gate's opening: the robots', and the great one on the temple's spoke.
pub const GATE_W: f32 = 6.;
pub const GREAT_GATE_W: f32 = 16.;
/// Where the shacks go: from a little past the wall out to this far, the most a city can sprawl
/// (the owner, 2026-12-08: "can we make the sprawl cover even more ground? I want to see what the
/// max sized city would look like"): half the 320 m between CITY's two cities of yours, so two
/// cities that size would just meet. The rows are this far apart.
pub const SPRAWL_IN: f32 = WALL_R + 6.;
pub const SPRAWL_MAX: f32 = 160.;
pub const ROW: f32 = 7.5;
/// How many robots a shack sleeps.
pub const SHACK_BEDS: usize = 2;
/// The road out of each gate, kept clear of shacks: this much either side of the opening.
pub const ROAD: f32 = 2.5;
/// Ground steeper than this across a shack (m, corner to corner) gets none.
const STEEP: f32 = 2.5;

/// A shack: its floor's middle (on posts, so its floor is level with the highest of the ground
/// under its corners), the lowest ground under it, which way its door faces (out), its size, a
/// second storey or not, the seed its looks come from, and what it can still take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shack {
    pub pos: V3,
    pub low: f32,
    pub yaw: f32,
    pub w: f32,
    pub d: f32,
    pub up: bool,
    pub seed: u32,
    /// What it can still take before it breaks (`wreck.rs`).
    pub hp: f32,
}

/// Spoke `s`'s gate opening, across.
pub fn gate_w(s: usize) -> f32 {
    if s == SPOKES / 2 {
        GREAT_GATE_W
    } else {
        GATE_W
    }
}
/// Whether a point `r` out from the furnace at angle `a` (as `spoke_a` measures it) is on a road
/// out of a gate.
pub fn on_road(r: f32, a: f32) -> bool {
    let step = TAU / SPOKES as f32;
    let rel = a - spoke_a(0.);
    let s = (rel / step).round();
    let off = rel - s * step;
    let spoke = (s as i32).rem_euclid(SPOKES as i32) as usize;
    (r * off.sin()).abs() < gate_w(spoke) / 2. + ROAD
}

/// A gate's towers, across: the robots' gates', and the great one's.
pub const TOWER_W: f32 = 3.4;
pub const GREAT_TOWER_W: f32 = 5.;
/// A wall panel's length (about), the stretch between two posts, and what it takes to knock it in
/// (docs/specs/17-breaking-buildings.md: "it should be able to be shot down but not walked
/// through"). Balance-relevant: a starting value.
pub const PANEL: f32 = 6.;
pub const PANEL_HP: f32 = 60.;
/// The run of wall from spoke `s`'s gate to the next's: the angle it starts at, how many panels it
/// has, and the angle each takes.
pub fn run(s: usize) -> (f32, usize, f32) {
    let half = |s: usize| {
        let tw = if s == SPOKES / 2 {
            GREAT_TOWER_W
        } else {
            TOWER_W
        };
        (gate_w(s) / 2. + tw) / WALL_R
    };
    let a0 = spoke_a(s as f32) + half(s);
    let a1 = spoke_a(s as f32 + 1.) - half((s + 1) % SPOKES);
    let n = ((a1 - a0) * WALL_R / PANEL).ceil().max(1.) as usize;
    (a0, n, (a1 - a0) / n as f32)
}
/// How many panels the wall has, numbered run by run.
pub fn panels() -> usize {
    (0..SPOKES).map(|s| run(s).1).sum()
}
/// The panel at angle `a`: none in a gate or its towers.
pub fn panel_of(a: f32) -> Option<usize> {
    let mut first = 0;
    for s in 0..SPOKES {
        let (a0, n, da) = run(s);
        let k = (a - a0).rem_euclid(TAU) / da;
        if k < n as f32 {
            return Some(first + k as usize);
        }
        first += n;
    }
    None
}
/// Panel `n`'s middle, from the furnace's foot, and the angle it's at.
pub fn panel_a(mut n: usize) -> f32 {
    for s in 0..SPOKES {
        let (a0, m, da) = run(s);
        if n < m {
            return a0 + (n as f32 + 0.5) * da;
        }
        n -= m;
    }
    0.
}
pub fn panel_mid(n: usize) -> V3 {
    let a = panel_a(n);
    v3(a.sin() * WALL_R, WALL_H / 2., a.cos() * WALL_R)
}
/// Where a ray crosses the wall round `o` (at most twice), and which panel: none for a gate's
/// tower. Over the wall and through a gate's opening it doesn't.
pub fn wall_ray(o: V3, from: V3, d: V3, max: f32) -> Vec<(f32, Option<usize>)> {
    let (x, z) = (from.x - o.x, from.z - o.z);
    let a = d.x * d.x + d.z * d.z;
    let b = x * d.x + z * d.z;
    let disc = b * b - a * (x * x + z * z - WALL_R * WALL_R);
    if a < 1e-9 || disc < 0. {
        return vec![];
    }
    let mut out = vec![];
    for t in [(-b - disc.sqrt()) / a, (-b + disc.sqrt()) / a] {
        let y = from.y + d.y * t - o.y;
        if t < 0. || t > max || !(0. ..=WALL_H).contains(&y) {
            continue;
        }
        let at = (x + d.x * t).atan2(z + d.z * t);
        let (along, spoke, _) = gate_at(at, WALL_R);
        if along.abs() < gate_w(spoke) / 2. {
            continue;
        }
        out.push((t, panel_of(at)));
    }
    out
}
/// The nearest spoke to angle `a`: how far round from its middle that is at `r` out, which spoke,
/// and its angle.
fn gate_at(a: f32, r: f32) -> (f32, usize, f32) {
    let step = TAU / SPOKES as f32;
    let rel = a - spoke_a(0.);
    let s = (rel / step).round();
    let along = r * (rel - s * step).sin();
    let spoke = (s as i32).rem_euclid(SPOKES as i32) as usize;
    (along, spoke, spoke_a(s))
}

/// The wall round `o` stops a body `rad` across at (`x`, `z`): pushed back to the side of it it's
/// on, or, in a gate, off the gate's sides; a panel knocked in (`hp`) lets it through. Where it
/// ends up.
pub fn wall_push(o: V3, hp: &[f32], x: f32, z: f32, rad: f32) -> (f32, f32) {
    let (dx, dz) = (x - o.x, z - o.z);
    let r = hypot2(dx, dz);
    let band = WALL_T / 2. + rad;
    if (r - WALL_R).abs() >= band || r < 1e-3 {
        return (x, z);
    }
    let at = dx.atan2(dz);
    if panel_of(at).is_some_and(|n| hp.get(n).is_some_and(|h| *h <= 0.)) {
        return (x, z);
    }
    let (along, spoke, a) = gate_at(at, r);
    let hw = gate_w(spoke) / 2.;
    if along.abs() < hw {
        // In the gate: kept off its sides.
        let over = along.abs() + rad - hw;
        if over <= 0. {
            return (x, z);
        }
        let across = (a.cos(), -a.sin());
        let k = -sign(along) * over;
        return (x + across.0 * k, z + across.1 * k);
    }
    let to = if r < WALL_R {
        WALL_R - band
    } else {
        WALL_R + band
    };
    (o.x + dx / r * to, o.z + dz / r * to)
}

/// A small hash for the shacks' layout and looks, so they come out the same every time and take
/// nothing from the game's dice.
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// How likely a shack is at `r` out, angle `a`: packed by the wall, thinning out the further
/// from it, but strung out along the roads from the gates far out, and in clumps here and there.
pub fn keep(r: f32, a: f32) -> f32 {
    let t = ((r - SPRAWL_IN) / (SPRAWL_MAX - SPRAWL_IN)).clamp(0., 1.);
    let step = TAU / SPOKES as f32;
    let rel = a - spoke_a(0.);
    let off = rel - (rel / step).round() * step;
    let road = 1. - ((r * off.sin()).abs() / 30.).clamp(0., 1.);
    let clump = (a * 5. + 1.3).sin() * (r / 17. + a * 2.).sin();
    (0.88 - 0.72 * t + 0.5 * road * t + 0.22 * clump * t).clamp(0., 0.95)
}

/// City `c` walled, with its sprawl of shacks outside (`keep`): rows round the wall out to
/// `SPRAWL_MAX`, the shacks of a row side by side with a little gap or an alley between, a little
/// off the row and off square; none on a gate's road, on ground too steep, or off the map.
pub fn lay(g: &mut Game, c: usize) {
    let o = g.cities[c].pos;
    let mut d = Dice(0x51ED_270B ^ (c as u32 + 1).wrapping_mul(0x9E37_79B9));
    let mut shacks = vec![];
    let rows = ((SPRAWL_MAX - SPRAWL_IN) / ROW) as usize + 1;
    for row in 0..rows {
        let r0 = SPRAWL_IN + ROW * row as f32;
        let mut a = d.range(0., 0.1);
        while a < TAU {
            let w = d.range(3.4, 5.8);
            let dep = d.range(3.4, 5.2);
            let gap = d.range(0.4, 2.2);
            let ac = a + (w / 2.) / r0;
            a += (w + gap) / r0;
            // An alley now and then.
            if d.next() < 0.1 {
                a += 4. / r0;
            }
            let (r, yaw_off, up, here) = (
                r0 + d.range(-1., 1.),
                d.range(-0.25, 0.25),
                d.next() < 0.22,
                d.next() < keep(r0, ac),
            );
            let seed = (d.next() * 16_777_216.) as u32 | 1;
            if !here || on_road(r + dep / 2., ac) || on_road(r - dep / 2., ac) {
                continue;
            }
            let at = o + v3(ac.sin(), 0., ac.cos()) * r;
            if at.x.abs() > g.ter.bx - 8. || at.z.abs() > g.ter.bz - 8. {
                continue;
            }
            let yaw = ac + yaw_off;
            let (side, out) = (v3(yaw.cos(), 0., -yaw.sin()), v3(yaw.sin(), 0., yaw.cos()));
            let ys: Vec<f32> = [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
                .iter()
                .map(|&(x, z)| {
                    let p = at + side * (x * w / 2.) + out * (z * dep / 2.);
                    g.ter.height(p.x, p.z)
                })
                .collect();
            let hi = ys.iter().copied().fold(f32::MIN, f32::max);
            let low = ys.iter().copied().fold(f32::MAX, f32::min);
            if hi - low > STEEP {
                continue;
            }
            shacks.push(Shack {
                pos: v3(at.x, hi + 0.25, at.z),
                low,
                yaw,
                w,
                d: dep,
                up,
                seed,
                hp: crate::wreck::SHACK_HP,
            });
        }
    }
    let city = &mut g.cities[c];
    city.wall = true;
    city.wall_hp = vec![PANEL_HP; panels()];
    city.shacks = shacks;
}
/// The robots city `c`'s shacks sleep.
pub fn beds(g: &Game, c: usize) -> usize {
    g.cities[c].shacks.len() * SHACK_BEDS
}
