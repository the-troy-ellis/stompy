//! Factory cities laid out already (docs/specs/27-the-factory-city.md), for the tests that time them
//! and the tools that take pictures of them.
use crate::game::*;
use crate::math::*;
use crate::print::{self, Kind, Plan};
use crate::works;

/// (`x`, `z`) off the city's middle, on the ground.
pub fn at(g: &Game, x: f32, z: f32) -> V3 {
    let o = g.cities[0].pos;
    v3(o.x + x, g.ter.height(o.x + x, o.z + z), o.z + z)
}
/// Pipe from the nearest place on what's there to each of `to` in turn, laid already.
pub fn pipe(g: &mut Game, to: &[(f32, f32)]) {
    let first = at(g, to[0].0, to[0].1);
    let mut start = works::start_at(g, 0, first).unwrap();
    for &(x, z) in to {
        let p = at(g, x, z);
        let end = works::run_to(g, 0, start.2, p).unwrap_or_else(|| panic!("no pipe to {x} {z}"));
        let k = works::lay(g, 0, start, end);
        let w = g.cities[0].works.as_mut().unwrap();
        w.nodes[k].laid = w.len_of(k);
        start = (k, w.len_of(k), end);
    }
}
/// A building of `kind` by the pipe nearest (`x`, `z`), standing already. Which it is.
pub fn put(g: &mut Game, kind: Kind, x: f32, z: f32) -> usize {
    let p = print::plan(g, 0, kind, at(g, x, z)).unwrap_or_else(|| panic!("no place {x} {z}"));
    assert!(matches!(p, Plan::Spot { .. }), "{kind:?} at {x} {z}");
    print::place(g, 0, p);
    let b = g.cities[0].buildings.len() - 1;
    let bd = &mut g.cities[0].buildings[b];
    bd.printed = bd.storeys as f32;
    b
}
/// The city given these shops (leg, body, weapon), `homes` more, a post at each of the first `posts` fields, and
/// all its robots.
pub fn city(g: &mut Game, shops: [usize; 3], homes: usize, posts: usize, far: bool) {
    pipe(g, &[(39., 16.), (26., 32.), (26., 84.)]);
    if far {
        pipe(g, &[(26., 140.)]);
    }
    let kinds = [Kind::Legs, Kind::Body, Kind::Guns];
    let z = if far { 104. } else { 46. };
    let mut k = 0;
    for (kind, n) in kinds.into_iter().zip(shops) {
        for _ in 0..n {
            let side = if k % 2 == 0 { 21. } else { 31. };
            put(g, kind, side, z + 9. * (k / 2) as f32);
            k += 1;
        }
    }
    let fields: [&[(f32, f32)]; 3] = [
        &[(105., -35.)],
        &[(56., -50.), (70., -105.)],
        &[(95., 50.), (105., 85.)],
    ];
    for (i, f) in fields.iter().take(posts).enumerate() {
        pipe(g, f);
        let (x, z) = f[f.len() - 1];
        put(g, Kind::Post, x + 3., z + 3.);
        put(g, Kind::Post, x - 6., z - 6.);
        if i > 0 {
            continue;
        }
        for k in 0..homes {
            // (either side of the way to the first field)
            let x = 50. + 10. * (k / 2) as f32;
            let side = if k % 2 == 0 { -5. } else { 5. };
            put(g, Kind::Home, x, -0.53 * (x - 39.) + side);
        }
    }
    for b in g.cities[0]
        .buildings
        .iter_mut()
        .filter(|b| b.kind == Kind::Home)
    {
        b.set_storeys(3);
        b.printed = 3.;
    }
    let room = crate::factory::room(g, 0);
    let camp = g.cities[0].camp;
    let yard = g.crowd.camps[camp].pos;
    for k in crate::factory::people(g, 0)..room {
        let a = k as f32 * 2.4;
        crate::crowd::settle(
            g,
            camp,
            yard + v3(a.sin(), 0., a.cos()) * (2. + k as f32 * 0.1),
        );
    }
}
