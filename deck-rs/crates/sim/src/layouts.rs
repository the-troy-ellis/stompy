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
/// Nothing left for the surgeon to do: what's put here is there already.
fn there(g: &mut Game) {
    if let Some(w) = g.cities[0].works.as_mut() {
        w.queue.clear();
    }
}
/// Track from the nearest place on what's there to each of `to` in turn, laid already.
pub fn track(g: &mut Game, to: &[(f32, f32)]) {
    use crate::track;
    let first = at(g, to[0].0, to[0].1);
    let mut start = track::start_at(g, 0, first).unwrap();
    for &(x, z) in to {
        let p = at(g, x, z);
        let end = track::run_to(g, 0, start.2, p).unwrap_or_else(|| panic!("no track to {x} {z}"));
        let k = track::lay(g, 0, start, end);
        let t = &mut g.cities[0].works.as_mut().unwrap().track;
        t.runs[k].laid = t.len_of(k);
        start = track::start_at(g, 0, end).unwrap();
    }
    there(g);
}
/// A building of `kind` by the pipe nearest (`x`, `z`), standing already. Which it is.
pub fn put(g: &mut Game, kind: Kind, x: f32, z: f32) -> usize {
    let p = print::plan(g, 0, kind, at(g, x, z)).unwrap_or_else(|| panic!("no place {x} {z}"));
    assert!(matches!(p, Plan::Spot { .. }), "{kind:?} at {x} {z}");
    print::place(g, 0, p);
    let b = g.cities[0].buildings.len() - 1;
    let bd = &mut g.cities[0].buildings[b];
    bd.printed = bd.storeys as f32;
    there(g);
    b
}
/// The city given these shops (leg, body, weapon), `homes` more, a post at each of the first `posts` fields, and
/// all its robots.
pub fn city(g: &mut Game, shops: [usize; 3], homes: usize, posts: usize, far: bool) {
    // The surgeon's street up beside the shops, and out by each field.
    track(g, &[(46., 34.), (44., if far { 114. } else { 60. })]);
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
        &[(62., 40.), (105., 85.)],
    ];
    let streets: [&[(f32, f32)]; 3] = [
        &[(86., -13.)],
        &[(41., -14.), (66., -46.), (72., -76.)],
        &[(80., 70.)],
    ];
    for (i, f) in fields.iter().take(posts).enumerate() {
        track(g, streets[i]);
        pipe(g, f);
        let (x, z) = f[f.len() - 1];
        // (either side of the last of it, the second a bit back from the end)
        let (bx, bz) = f.len().checked_sub(2).map_or((39., 0.), |k| f[k]);
        let len = (x - bx).hypot(z - bz);
        let (dx, dz) = ((x - bx) / len, (z - bz) / len);
        put(g, Kind::Post, x - 2. * dx - 5. * dz, z - 2. * dz + 5. * dx);
        put(g, Kind::Post, x - 6. * dx + 5. * dz, z - 6. * dz - 5. * dx);
    }
    // Homes along the pipe out to the fields, wherever there's room.
    let along = |i: usize| {
        let x = 45. + 3. * (i / 2) as f32;
        (
            x,
            -0.53 * (x - 39.) + if i.is_multiple_of(2) { -5. } else { 5. },
        )
    };
    let mut left = homes;
    for (x, z) in (0..46).map(along) {
        let p = at(g, x, z);
        let spot = print::plan(g, 0, Kind::Home, p);
        let near = |s: &Plan| match s {
            Plan::Spot { pos, .. } => hypot2(pos.x - p.x, pos.z - p.z) < 3.,
            _ => false,
        };
        if left > 0 && spot.as_ref().is_some_and(near) {
            put(g, Kind::Home, x, z);
            left -= 1;
        }
    }
    assert_eq!(left, 0, "no room for {left} of {homes} homes");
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
