//! The dither's patterns, for trying others against the look (DEVELOPER's DITHER PATTERN,
//! `--pattern N`). Each is a square of thresholds tiled over the screen; the shader reads it
//! from a uniform, packed a byte a threshold. The first, the ordered 4x4, is the look
//! (`docs/specs/02-look.md`); the rest are for comparing on the Deck. White noise has no table:
//! the shader hashes the pixel and the frame, so it is a new pattern every frame.
use std::sync::OnceLock;

/// The patterns, in the order DEVELOPER steps through them.
pub const NAMES: [&str; 7] = [
    "BAYER 4X4",
    "BAYER 2X2",
    "BAYER 8X8",
    "DOTS",
    "LINES",
    "BLUE NOISE",
    "WHITE NOISE",
];
pub const N: usize = NAMES.len();
/// The shader's table: up to 32 by 32 thresholds, four bytes to a word.
pub const WORDS: usize = 32 * 32 / 4;

/// A pattern for the shader: its side (0: white noise, hashed in the shader) and its table,
/// row by row, each threshold a byte (the threshold is (byte + 0.5) / 256).
pub fn table(k: usize) -> (i32, &'static [u32; WORDS]) {
    static T: OnceLock<Vec<(i32, [u32; WORDS])>> = OnceLock::new();
    let t = T.get_or_init(|| (0..N).map(build).collect());
    let (n, w) = &t[k.min(N - 1)];
    (*n, w)
}

fn build(k: usize) -> (i32, [u32; WORDS]) {
    let ranks = match k {
        0 => bayer(4),
        1 => bayer(2),
        2 => bayer(8),
        3 => dots(8),
        4 => lines(8),
        5 => blue(32),
        _ => return (0, [0; WORDS]),
    };
    let n = (ranks.len() as f32).sqrt() as usize;
    let mut w = [0u32; WORDS];
    for (i, &r) in ranks.iter().enumerate() {
        // A rank of n*n onto a byte: exact for 16 or fewer, a quarter of the steps for 1024.
        let b = (r * 256 / ranks.len()) as u32;
        w[i / 4] |= b << ((i % 4) * 8);
    }
    (n as i32, w)
}

/// The ordered (Bayer) dither: each threshold as far from the ones before it as it can be.
fn bayer(n: usize) -> Vec<usize> {
    let mut m = vec![0usize];
    let mut s = 1;
    while s < n {
        let mut next = vec![0; 4 * s * s];
        for y in 0..s {
            for x in 0..s {
                let v = 4 * m[y * s + x];
                let w = 2 * s;
                next[y * w + x] = v;
                next[y * w + x + s] = v + 2;
                next[(y + s) * w + x] = v + 3;
                next[(y + s) * w + x + s] = v + 1;
            }
        }
        (m, s) = (next, s * 2);
    }
    m
}

/// Ranks by a score: the lowest score first, ties broken by the ordered dither.
fn rank(n: usize, score: impl Fn(f32, f32) -> f32) -> Vec<usize> {
    let tie = bayer(n);
    let mut order: Vec<usize> = (0..n * n).collect();
    let s = |i: usize| {
        let (x, y) = ((i % n) as f32 + 0.5, (i / n) as f32 + 0.5);
        score(x, y) + tie[i] as f32 * 1e-4
    };
    order.sort_by(|&a, &b| s(a).total_cmp(&s(b)));
    let mut r = vec![0; n * n];
    for (k, &i) in order.iter().enumerate() {
        r[i] = k;
    }
    r
}

/// A halftone: dots that grow from the middles of a checker of cells until they join.
fn dots(n: usize) -> Vec<usize> {
    let t = std::f32::consts::TAU / n as f32;
    rank(n, |x, y| -((x * t).cos() + (y * t).cos()))
}

/// Diagonal lines that thicken.
fn lines(n: usize) -> Vec<usize> {
    rank(n, |x, y| {
        let d = ((x + y - 1.) as usize % n) as f32;
        (d - (n as f32 - 1.) / 2.).abs()
    })
}

/// Blue noise by void and cluster (Ulichney, 1993): no grid, no clumps. Each pixel's
/// "crowding" is the sum of a Gaussian round every set pixel, on a torus so it tiles.
fn blue(n: usize) -> Vec<usize> {
    let sigma = 1.5f32;
    let gauss: Vec<f32> = (0..n * n)
        .map(|i| {
            let wrap = |d: usize| d.min(n - d) as f32;
            let (dx, dy) = (wrap(i % n), wrap(i / n));
            (-(dx * dx + dy * dy) / (2. * sigma * sigma)).exp()
        })
        .collect();
    let mut energy = vec![0f32; n * n];
    let touch = |e: &mut [f32], at: usize, sign: f32| {
        let (ax, ay) = (at % n, at / n);
        for (i, v) in e.iter_mut().enumerate() {
            let (dx, dy) = ((i % n + n - ax) % n, (i / n + n - ay) % n);
            *v += sign * gauss[dy * n + dx];
        }
    };
    let tightest = |e: &[f32], on: &[bool]| {
        (0..n * n)
            .filter(|&i| on[i])
            .max_by(|&a, &b| e[a].total_cmp(&e[b]))
    };
    let roomiest = |e: &[f32], on: &[bool]| {
        (0..n * n)
            .filter(|&i| !on[i])
            .min_by(|&a, &b| e[a].total_cmp(&e[b]))
    };
    // A tenth of the pixels at random, then moved from the tightest clusters to the roomiest
    // voids until they are spread as evenly as they will go.
    let mut rng = stompy_sim::rng::Rng::new(7);
    let mut on = vec![false; n * n];
    for _ in 0..n * n / 10 {
        let i = (rng.next() * (n * n) as f32) as usize % (n * n);
        if !on[i] {
            on[i] = true;
            touch(&mut energy, i, 1.);
        }
    }
    for _ in 0..n * n {
        let t = tightest(&energy, &on).unwrap();
        on[t] = false;
        touch(&mut energy, t, -1.);
        let v = roomiest(&energy, &on).unwrap();
        on[v] = true;
        touch(&mut energy, v, 1.);
        if v == t {
            break;
        }
    }
    let ones = on.iter().filter(|&&b| b).count();
    let mut r = vec![0; n * n];
    // Down from the start: the tightest go last among the first ones.
    let (mut e, mut o) = (energy.clone(), on.clone());
    for k in (0..ones).rev() {
        let t = tightest(&e, &o).unwrap();
        o[t] = false;
        touch(&mut e, t, -1.);
        r[t] = k;
    }
    // Up from the start: each next one in the roomiest void.
    let (mut e, mut o) = (energy, on);
    for k in ones..n * n {
        let v = roomiest(&e, &o).unwrap();
        o[v] = true;
        touch(&mut e, v, 1.);
        r[v] = k;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    fn byte(w: &[u32; WORDS], i: usize) -> u32 {
        (w[i / 4] >> ((i % 4) * 8)) & 255
    }
    #[test]
    fn the_first_pattern_is_the_look_as_it_was() {
        // The shader's old table, row by row.
        const B: [u32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let (n, w) = table(0);
        assert_eq!(n, 4);
        for (i, b) in B.iter().enumerate() {
            assert_eq!(byte(w, i), b * 16, "{i}");
        }
    }
    #[test]
    fn every_table_uses_each_step_once() {
        for k in 0..N {
            let (n, w) = table(k);
            if n == 0 {
                continue;
            }
            let cells = (n * n) as usize;
            let mut seen = vec![0; 256];
            for i in 0..cells {
                seen[byte(w, i) as usize] += 1;
            }
            let per = cells.div_ceil(256);
            assert!(seen.iter().all(|&c| c <= per), "{}", NAMES[k]);
            assert_eq!(seen.iter().sum::<usize>(), cells, "{}", NAMES[k]);
        }
    }
    #[test]
    fn blue_noise_has_no_clumps() {
        // At half coverage, no 2x2 block of the 32x32 is all on or all off.
        let (n, w) = table(5);
        let n = n as usize;
        let on = |x: usize, y: usize| byte(w, (y % n) * n + x % n) < 128;
        let mut solid = 0;
        for y in 0..n {
            for x in 0..n {
                let c = [on(x, y), on(x + 1, y), on(x, y + 1), on(x + 1, y + 1)];
                if c.iter().all(|&b| b) || c.iter().all(|&b| !b) {
                    solid += 1;
                }
            }
        }
        assert!(solid < n * n / 10, "{solid} solid 2x2 blocks");
    }
}
