//! A factory city's jobs along the bottom of the screen (docs/specs/27-the-factory-city.md, *The
//! strip*; the rules are `strip.rs`): a tile each, in the surgeon's order, with a picture of the
//! thing, the number it has over it in the city, and how far along it is. STAY HERE is last.
use crate::cityhud::{card, point_lines, PLATE};
use crate::gl::Gl;
use crate::hud::*;
use stompy_sim::math::*;
use stompy_sim::print::Kind;
use stompy_sim::strip::{self, Strip, Tile};
use stompy_sim::track::{self, Job};
use stompy_sim::{city, Game};

const W: f32 = 66.;
const H: f32 = 62.;
const GAP: f32 = 7.;
/// The foot of the strip over the foot of the screen (the line of controls is under it).
const FOOT: f32 = 42.;
/// At most this many at once: with more, it moves along with the one picked.
const MOST: usize = 14;
const WHITE: Col = [0.92, 1., 0.9];
const QUIET: Col = [0.3, 0.75, 0.3];

/// How much of the screen's foot it and the controls take up.
pub fn tall(g: &Game, c: usize, s: f32) -> f32 {
    let w = g.cities[c].works.as_ref();
    if w.is_some_and(|w| strip::tiles(w).is_empty()) {
        44. * s
    } else {
        (FOOT + H + 22.) * s
    }
}
/// Which of `n` tiles show, with `at` picked: from, and how many.
fn window(n: usize, at: usize) -> (usize, usize) {
    if n <= MOST {
        return (0, n);
    }
    (at.saturating_sub(MOST / 2).min(n - MOST), MOST)
}
pub fn draw(h: &mut Hud, gl: &mut Gl, g: &Game, c: usize, s: f32) {
    let city = &g.cities[c];
    let Some(w) = &city.works else { return };
    let all = strip::tiles(w);
    if all.is_empty() {
        return;
    }
    let picked = city.surgeon.strip;
    // (with the cursor on one of them in the city, its tile's marked too)
    let on = city::on(g, c).map(|p| p.0);
    let (from, n) = window(all.len(), picked.map_or(0, |p| p.i));
    let step = (W + GAP) * s;
    let x0 = (h.w - (n as f32 * step - GAP * s)) / 2.;
    let y0 = h.h - (FOOT + H) * s;
    let left = |k: usize| x0 + (k - from) as f32 * step;
    let lift = |t: &Tile| match picked {
        Some(p) if p.at == *t && p.held => 16. * s,
        Some(p) if p.at == *t => 6. * s,
        _ => 0.,
    };
    // (the picked one last, over the ones beside it)
    let mut show: Vec<(usize, &Tile)> = all.iter().enumerate().skip(from).take(n).collect();
    show.sort_by_key(|(_, t)| picked.is_some_and(|p| p.at == **t));
    for (k, t) in show {
        let (x, y) = (left(k), y0 - lift(t));
        let mine = picked.is_some_and(|p| p.at == *t);
        h.rect(x, y, W * s, H * s, PLATE);
        let arm = city.surgeon.arms.iter();
        let arm = arm.clone().find(|a| match t {
            Tile::Job(j) => a.on == Some(*j),
            Tile::Stay => false,
        });
        let stuck = matches!(t, Tile::Job(j) if track::stuck(g, c, *j));
        let col = if stuck {
            RED
        } else if arm.is_some() {
            AMBER
        } else {
            QUIET
        };
        let (mx, my) = (x + W * s / 2., y + 29. * s);
        match t {
            Tile::Job(j) => {
                picture(h, g, c, *j, mx + 4. * s, my, s, col);
                h.text(x + 6. * s, y + 6. * s, 1.8 * s, &format!("{}", k + 1), col);
                // How far along it is.
                let (bx, by, bw) = (x + 6. * s, y + (H - 11.) * s, (W - 12.) * s);
                h.rect(bx, by, bw, 5. * s, [0.05, 0.2, 0.1]);
                let done = track::progress(g, c, *j);
                h.rect(bx, by, bw * done, 5. * s, col);
                // Waiting for metal: it's at it, and nothing's coming.
                if stuck || arm.is_some_and(|a| a.dry) {
                    let (ex, ey) = (x + (W - 12.) * s, y + 6. * s);
                    h.rect(ex, ey, 4. * s, 8. * s, RED);
                    h.rect(ex, ey + 11. * s, 4. * s, 4. * s, RED);
                }
            }
            Tile::Stay => {
                h.arc(mx, my + 3. * s, 17. * s, 0., TAU, 3. * s, col);
                h.arc(mx, my + 3. * s, 6. * s, 0., TAU, 6. * s, col);
            }
        }
        let hot = mine || (picked.is_none() && on == strip::point(g, c, *t).map(|p| p.0));
        let (edge, thick) = match (mine, hot) {
            (true, _) => (WHITE, 4. * s),
            (_, true) => (WHITE, 2. * s),
            _ => (col, 2. * s),
        };
        frame(h, x, y, W * s, H * s, thick, edge);
        if mine && picked.is_some_and(|p| p.held) {
            // Picked up: which ways it goes.
            for d in [-1., 1.] {
                let (ax, ay) = (mx + d * (W / 2. + 11.) * s, y + H * s / 2.);
                let arrow = |k: f32, col: Col, h: &mut Hud| {
                    let (tip, back, up) = (d * 9. * k * s, d * 6. * k * s, 12. * k * s);
                    let p = [ax + tip, ay, ax - back, ay - up, ax - back, ay + up];
                    h.poly(&p, col);
                };
                arrow(1.6, PLATE, h);
                arrow(1., WHITE, h);
            }
        }
    }
    // More off either end.
    let y = y0 + (H / 2. - 7.) * s;
    if from > 0 {
        let t = format!("{}", from);
        h.text(x0 - 34. * s, y, 2. * s, &t, QUIET);
    }
    let after = all.len() - from - n;
    if after > 0 {
        h.text(left(from + n), y, 2. * s, &format!("+{after}"), QUIET);
    }
    // The picked one, in words.
    let Some(p) = picked.filter(|p| (from..from + n).contains(&p.i)) else {
        return;
    };
    if let Some((pt, _)) = strip::point(g, c, p.at) {
        let (name, line, bad) = point_lines(g, c, pt);
        let line = if matches!(p.at, Tile::Job(j) if track::stuck(g, c, j)) {
            ("NO TRACK NEAR IT.".to_string(), true)
        } else {
            (line, bad)
        };
        let all = [
            (name, 2.4, WHITE),
            (line.0, 2., if line.1 { AMBER } else { GREEN }),
        ];
        let x = left(p.i) + W * s / 2.;
        card(h, gl, x, y0 - lift(&p.at) - 8. * s, &all, s);
    }
}
fn frame(h: &mut Hud, x: f32, y: f32, w: f32, ht: f32, t: f32, col: Col) {
    h.rect(x, y, w, t, col);
    h.rect(x, y + ht - t, w, t, col);
    h.rect(x, y, t, ht, col);
    h.rect(x + w - t, y, t, ht, col);
}
/// What A, B and the bumpers do in the strip.
pub fn keys(g: &Game, c: usize, t: Strip, pad: bool) -> String {
    let (a, b, along, stick) = if pad {
        ("A", "B", "LB RB", "LEFT STICK")
    } else {
        ("SPACE", "TAB", "F R", "WASD")
    };
    let job = matches!(t.at, Tile::Job(_));
    let mut all = vec![];
    if t.held {
        all.push(format!("{along} MOVE IT"));
        if strip::carries(g, c, t.at).is_some() {
            all.push(format!("{stick} PUT IT ELSEWHERE"));
        }
        all.push(format!("{a} DONE"));
    } else {
        all.push(format!("{along} NEXT"));
        if job {
            all.push(format!("{a} PICK IT UP"));
            all.push(format!("HOLD {a} DO IT FIRST"));
        }
        all.push(format!("HOLD {b} CANCEL IT"));
        all.push(format!("{b} BACK"));
    }
    all.join("   ")
}
/// Job `j` in a few shapes, about 34 across, its middle at (`x`, `y`).
#[allow(clippy::too_many_arguments)]
fn picture(h: &mut Hud, g: &Game, c: usize, j: Job, x: f32, y: f32, s: f32, col: Col) {
    let dark = [0.01, 0.05, 0.03];
    let r = |h: &mut Hud, a: f32, b: f32, w: f32, t: f32, col: Col| {
        h.rect(x + a * s, y + b * s, w * s, t * s, col);
    };
    let l = |h: &mut Hud, p: [f32; 4], t: f32| {
        let [a, b, c, d] = p.map(|v| v * s);
        h.line(x + a, y + b, x + c, y + d, t * s, col);
    };
    let poly = |h: &mut Hud, p: &[f32]| {
        let at = |(i, v): (usize, &f32)| v * s + if i % 2 == 0 { x } else { y };
        let xy: Vec<f32> = p.iter().enumerate().map(at).collect();
        h.poly(&xy, col);
    };
    let mut mend = false;
    match j {
        Job::Build(b) => {
            let bd = &g.cities[c].buildings[b];
            mend = !bd.waiting() || bd.lost > 0;
            match bd.kind {
                Kind::Home => {
                    poly(h, &[0., -17., 17., -3., -17., -3.]);
                    r(h, -12., -3., 24., 17., col);
                    r(h, -4., 3., 8., 11., dark);
                }
                // A leg, bent at the knee.
                Kind::Legs => {
                    l(h, [-6., -16., 6., -2.], 8.);
                    l(h, [6., -2., -4., 11.], 6.);
                    r(h, -9., 9., 20., 5., col);
                }
                // A body, with its eye.
                Kind::Body => {
                    poly(h, &[-17., -13., 17., -13., 10., 13., -10., 13.]);
                    r(h, -7., -7., 14., 6., dark);
                }
                // A gun.
                Kind::Guns => {
                    r(h, -17., -8., 18., 15., col);
                    r(h, 1., -5., 17., 6., col);
                    r(h, -11., 7., 7., 7., col);
                }
                // A lump of ore, with a glint.
                Kind::Post => {
                    poly(
                        h,
                        &[-15., 4., -7., -12., 7., -14., 16., 0., 8., 13., -9., 13.],
                    );
                    poly_dark(h, x, y, s, &[-3., -7., 5., -8., 1., 0.]);
                }
                Kind::Temple => {
                    r(h, -17., 6., 34., 8., col);
                    r(h, -11., -3., 22., 9., col);
                    r(h, -5., -14., 10., 11., col);
                }
            }
        }
        Job::Pipe(_) | Job::MendPipe(_) => {
            r(h, -18., -4., 36., 8., col);
            r(h, -11., -8., 5., 16., col);
            r(h, 6., -8., 5., 16., col);
            mend = matches!(j, Job::MendPipe(_));
        }
        // A beam, up on a leg.
        Job::Track(_) | Job::MendTrack(_) => {
            r(h, -18., -12., 36., 7., col);
            l(h, [0., -5., 7., 4.], 6.);
            l(h, [7., 4., 0., 13.], 5.);
            r(h, -6., 11., 12., 3., col);
            mend = matches!(j, Job::MendTrack(_));
        }
        // A fallen one, and the saw over it.
        Job::Cut(_) => {
            r(h, -16., 5., 32., 8., col);
            h.arc(x, y - 5. * s, 9. * s, 0., TAU, 4. * s, col);
            for k in 0..8 {
                let a = k as f32 / 8. * TAU;
                let (u, v) = (a.sin(), a.cos());
                l(h, [u * 9., v * 9. - 5., u * 13., v * 13. - 5.], 3.);
            }
        }
    }
    if mend {
        // A plate over the break, with its bolts.
        r(h, 5., -1., 17., 15., dark);
        r(h, 7., 1., 13., 11., WHITE);
        for (a, b) in [(9., 3.), (16., 3.), (9., 8.), (16., 8.)] {
            r(h, a, b, 2., 2., dark);
        }
    }
}
fn poly_dark(h: &mut Hud, x: f32, y: f32, s: f32, p: &[f32]) {
    let at = |(i, v): (usize, &f32)| v * s + if i % 2 == 0 { x } else { y };
    let xy: Vec<f32> = p.iter().enumerate().map(at).collect();
    h.poly(&xy, [0.01, 0.05, 0.03]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_picked_one_always_shows() {
        for n in 1..40 {
            for at in 0..n {
                let (from, many) = window(n, at);
                assert!((from..from + many).contains(&at) && from + many <= n);
                assert!(many == n || many == MOST);
            }
        }
    }
}
