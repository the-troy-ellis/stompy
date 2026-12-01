//! The headless sim tests: the invariants and the acceptance criteria of
//! docs/specs/00-core.md and 01-thunk.md.
#![allow(clippy::needless_range_loop)]
mod common;
use common::*;
use stompy_sim::beams::MELT_T;
use stompy_sim::combat::damage;
use stompy_sim::geom::{center_of, torso_frame};
use stompy_sim::melee::{knock, melee_of, melee_press, punch_arm};
use stompy_sim::spring::Spring;

#[test]
fn data_merges_body_plans() {
    let p = geo_for(Ch::Puncher);
    assert_eq!((p.hip, p.l1, p.girth, p.n_legs), (5.0, 2.6, 1.35, 2));
    assert!(
        (p.leg_top - 4.8).abs() < 1e-4 && (p.torso_y - 5.4).abs() < 1e-4,
        "a hip of 5.0 lifts leg_top and torso_y by 0.4"
    );
    let s = geo_for(Ch::Sniper1);
    assert!(s.n_legs == 2 && s.legs()[0].hx == 0.7 && (s.height - 8.7).abs() < 1e-4);
    assert_eq!(geo_for(Ch::Warden).n_legs, 4);
    assert_eq!(geo_for(Ch::Jackal).knee, Knee::Back);
    assert_eq!(
        geo_for(Ch::Light1).height,
        7.6,
        "an explicit height is not shifted by the hip"
    );
    assert!(weapon(Wpn::Fusion).overload == 140. && weapon(Wpn::Laser).hps == 12.);
    assert_eq!(chassis_name(Ch::Kestrel), "BARRY");
    assert_eq!(weapon_name(Wpn::Fusion), "OOPS BUTTON");
}
#[test]
fn every_stock_loadout_fits_its_tonnage() {
    for c in &CHASSIS {
        let t = c.frame
            + c.sinks as f32
            + c.armour as f32 * 2.
            + c.jets as f32 * 1.5
            + c.hard.iter().map(|h| weapon(h.stock).tons).sum::<f32>();
        assert!(t <= c.tons, "{:?}: {} > {}", c.key, t, c.tons);
        for h in c.hard {
            assert_eq!(
                weapon(h.stock).cat,
                h.cat,
                "{:?}'s {} is locked to its category",
                c.key,
                h.id
            );
        }
    }
}

/// Feet never slide: a planted foot's world position is fixed until it lifts.
#[test]
fn feet_never_slide_on_any_chassis() {
    for &ch in Ch::ALL {
        let mut g = flat_game(ch, 3);
        let mut i = input();
        i.thr = 1.;
        let n = g.p().geo.n_legs;
        let mut was: Vec<(V3, bool)> = (0..n)
            .map(|k| (g.p().feet[k].pos, g.p().feet[k].lifted))
            .collect();
        let (mut slide, mut lift, mut downs) = (0f32, 0f32, 0);
        for _ in 0..60 * 12 {
            update(&mut g, &i, DT);
            let p = g.p();
            for k in 0..n {
                let f = p.feet[k];
                if !f.lifted && !was[k].1 {
                    slide = slide.max(hypot2(f.pos.x - was[k].0.x, f.pos.z - was[k].0.z));
                }
                if f.lifted {
                    lift = lift.max(f.pos.y - g.ter.height(f.pos.x, f.pos.z));
                }
                if !f.lifted && was[k].1 {
                    downs += 1;
                }
                was[k] = (f.pos, f.lifted);
            }
        }
        let p = g.p();
        assert!(slide < 1e-3, "{ch:?}: a planted foot slid {slide} m");
        assert!(p.z > p.ch.speed * 12. * 0.7, "{ch:?} walked only {} m", p.z);
        assert!(downs > 10, "{ch:?} took {downs} steps");
        assert!(lift > 0.2, "{ch:?}'s feet never lifted");
        assert_eq!(
            sfx_count(&g, "step"),
            downs,
            "{ch:?}: a step sound per footfall"
        );
        for k in 0..n {
            let d = (p.feet[k].pos - v3(p.x, p.y + p.geo.hip * p.ch.scale, p.z)).len();
            assert!(
                d < (p.geo.l1 + p.geo.l2) * p.ch.scale * 1.2,
                "{ch:?} leg {k} overstretched"
            );
        }
    }
}
#[test]
fn the_gait_clock_is_distance_not_time() {
    let mut g = flat_game(Ch::Kestrel, 3);
    let mut i = input();
    steps(&mut g, &i, 120);
    assert_eq!(sfx_count(&g, "step"), 0);
    assert_eq!(g.p().z, 0.);
    i.thr = 1.;
    steps(&mut g, &i, 240);
    let (n, bass, _) = thumps(&g);
    assert!(n > 5 && bass > 0., "a step is felt: the bass");
    assert!(g.bob.x != 0. || g.bob_in.x != 0., "and the camera's bob");
}

/// Heat 100 shuts the reactor down; 45 restarts it. Shutdown halts movement and firing.
#[test]
fn heat_shuts_down_at_100_and_restarts_at_45() {
    let mut g = flat_game(Ch::Kestrel, 5);
    let mut i = input();
    i.energy = true;
    i.thr = 1.;
    let (mut shut_at, mut back_at, mut peak) = (None, None, 0f32);
    for f in 0..60 * 40 {
        update(&mut g, &i, DT);
        let p = g.p();
        peak = peak.max(p.heat);
        if p.shutdown && shut_at.is_none() {
            shut_at = Some(f);
        }
        if p.shutdown {
            assert!(!p.beaming);
        }
        if shut_at.is_some() && !p.shutdown && back_at.is_none() {
            back_at = Some(f);
            assert!(p.heat < 45.5, "restarted at {}", p.heat);
            assert!(p.speed < 0.5, "it stopped while shut down");
            break;
        }
    }
    assert!(shut_at.is_some() && back_at > shut_at, "peak {peak}");
    assert!((100. ..101.).contains(&peak), "peak {peak}");
    assert!(
        said(&g, "Reactor shutdown") && said(&g, "Reactor online") && said(&g, "Heat critical")
    );
    assert_eq!(
        (sfx_count(&g, "powerdown"), sfx_count(&g, "powerup")),
        (1, 1)
    );
}

/// Melt belongs to the target: shared by every beam on it; the shooter does not melt.
#[test]
fn beams_melt_the_target_not_the_shooter() {
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Warden, 0., 60., PI);
    let mut i = input();
    i.energy = true;
    let hp0 = total_hp(&g.mechs[e]);
    steps(&mut g, &i, 60 * 3 + 5);
    assert!(g.mechs[e].melt >= MELT_T - 0.01, "melt {}", g.mechs[e].melt);
    assert_eq!(g.p().melt, 0.);
    assert_eq!(g.p().beam_mech, Some(e));
    let dealt = hp0 - total_hp(&g.mechs[e]);
    assert!(
        dealt > 2. * 3.5 * 3. * 1.3 && dealt < 2. * 3.5 * 3. * 3.5,
        "dealt {dealt} over 3 s: between cold and full melt"
    );
    i.energy = false;
    steps(&mut g, &i, 60 * 3);
    assert_eq!(g.mechs[e].melt, 0., "full to cold in 2 s");
}
#[test]
fn sections_come_off_and_both_legs_sit_it_down() {
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Kestrel, 0., 40., PI);
    let d0 = g.debris.len();
    let arm = torso_frame(&g.mechs[e]).apply(v3(g.mechs[e].geo.arm_x, g.mechs[e].geo.arm_y, 0.5));
    damage(&mut g, e, arm, 40., Some(PLAYER), false, false);
    let m = &g.mechs[e];
    assert!(m.hp[Sec::LA.i()] == 0. && m.alive);
    assert!(
        m.w[0].mount == Sec::LA && m.w[0].dead,
        "the arm's weapon dies with it"
    );
    assert!(g.debris.len() > d0, "the arm comes off");
    assert!(
        m.hp[Sec::T.i()] < m.max[Sec::T.i()],
        "the overflow goes to the torso"
    );
    g.mechs[e].hp[Sec::T.i()] = g.mechs[e].max[Sec::T.i()];
    let ey = g.mechs[e].y;
    damage(
        &mut g,
        e,
        v3(-1., ey + 1., 40.),
        50.,
        Some(PLAYER),
        false,
        false,
    );
    damage(
        &mut g,
        e,
        v3(1., ey + 1., 40.),
        50.,
        Some(PLAYER),
        false,
        false,
    );
    assert!(
        g.mechs[e].hp[Sec::LL.i()] == 0. && g.mechs[e].hp[Sec::RL.i()] == 0. && g.mechs[e].alive
    );
    g.mechs[e].throttle = 1.;
    steps(&mut g, &input(), 60);
    assert!(g.mechs[e].speed.abs() < 0.01, "sat down: a turret");
}
#[test]
fn death_has_its_beat_then_a_wreck_and_the_win() {
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Kestrel, 0., 40., PI);
    let c = center_of(&g.mechs[e]);
    damage(&mut g, e, c, 500., Some(PLAYER), false, false);
    assert!(!g.mechs[e].alive && g.mechs[e].dying.is_some() && g.stats.kills == 1);
    let boom0 = sfx_count(&g, "boom");
    steps(&mut g, &input(), 10);
    assert_eq!(
        sfx_count(&g, "boom"),
        boom0,
        "a quarter second of silence first"
    );
    steps(&mut g, &input(), 10);
    assert!(sfx_count(&g, "boom") > boom0, "then the torso blows");
    steps(&mut g, &input(), 120);
    assert!(g.mechs[e].gone && g.wrecks.len() == 1);
    assert!(g.state == State::Over && g.won);
    assert!(said(&g, "Mission complete"));
}
#[test]
fn the_players_death_ends_the_match() {
    let mut g = flat_game(Ch::Jackal, 7);
    let c = center_of(g.p());
    damage(&mut g, PLAYER, c, 1000., None, false, false);
    assert!(!g.p().alive && g.state == State::Over && !g.won);
    steps(&mut g, &input(), 60 * 4);
    assert_eq!(g.state, State::Debrief);
    assert_eq!(g.verdict(), Verdict::Lost);
}
#[test]
fn the_autocannon_hits_for_its_damage_uses_ammo_and_kicks() {
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Warden, 0., 80., PI);
    ready(&mut g, PLAYER);
    let mut i = input();
    i.ballistic = true;
    let hp0 = total_hp(&g.mechs[e]);
    update(&mut g, &i, DT);
    assert!(g.p().w[2].key == Wpn::Ac && g.p().w[2].ammo == 29 && g.kick > 0.);
    steps(&mut g, &input(), 60);
    let dealt = hp0 - total_hp(&g.mechs[e]);
    assert!((dealt - 11.).abs() < 0.01, "dealt {dealt}");
    assert_eq!((sfx_count(&g, "cannon"), sfx_count(&g, "clang")), (1, 0));
}

#[test]
fn a_punch_moves_light_mechs_far_and_heavy_ones_little() {
    let mut g = flat_game(Ch::Puncher, 9);
    let j = foe(&mut g, Ch::Jackal, 0., 12., PI);
    // Sturdy enough to take the blow and fly, rather than fall.
    g.mechs[j].hp[Sec::T.i()] = 500.;
    let mut i = input();
    i.punch = true;
    update(&mut g, &i, DT);
    assert!(g.p().melee.is_some());
    let jz = g.mechs[j].z;
    steps(&mut g, &input(), 90);
    let light = g.mechs[j].z - jz;
    assert!(light >= 6., "a SKEDADDLE moved {light} m");
    assert!(g.p().z < 0., "the puncher recoils");
    assert!(g.farthest_shove > 0. && sfx_count(&g, "punch") == 1);
    let mut g = flat_game(Ch::Puncher, 9);
    let w = foe(&mut g, Ch::Warden, 0., 14., PI);
    update(&mut g, &i, DT);
    let wz = g.mechs[w].z;
    steps(&mut g, &input(), 90);
    let heavy = g.mechs[w].z - wz;
    assert!(
        heavy > 0. && heavy < light * 0.5,
        "a SLOWPOKE moved {heavy} m, a SKEDADDLE {light}"
    );
}
#[test]
fn no_punch_while_shut_down_or_mid_swing() {
    let mut g = flat_game(Ch::Puncher, 9);
    g.pm().shutdown = true;
    assert!(!melee_press(&mut g, PLAYER));
    g.pm().shutdown = false;
    assert!(melee_press(&mut g, PLAYER));
    assert!(!melee_press(&mut g, PLAYER), "not during the wind-up");
    steps(&mut g, &input(), 30);
    assert!(
        g.p().melee.is_some() && !melee_press(&mut g, PLAYER),
        "not during the recovery"
    );
    steps(&mut g, &input(), 150);
    assert!(
        g.p().melee.is_none() && g.p().flail.is_none() && sfx_count(&g, "chain") >= 1,
        "a whiff: out to the chain's end and home"
    );
}
#[test]
fn purple_puncher_punches_with_whichever_fist_it_has() {
    let mut g = flat_game(Ch::Puncher, 9);
    assert!(std::ptr::eq(melee_of(g.p()), &FIST_MELEE));
    g.pm().hp[Sec::LA.i()] = 0.;
    assert!(std::ptr::eq(melee_of(g.p()), &FIST_MELEE) && punch_arm(g.p()) == Some(Sec::RA));
    g.pm().hp[Sec::RA.i()] = 0.;
    assert!(
        std::ptr::eq(melee_of(g.p()), &DEFAULT_MELEE) && !melee_press(&mut g, PLAYER),
        "no fists, no punch"
    );
}
#[test]
fn only_purple_puncher_punches() {
    for ch in [Ch::Kestrel, Ch::Jackal, Ch::Warden, Ch::Light1, Ch::Sniper1] {
        let mut g = flat_game(ch, 9);
        let j = foe(&mut g, Ch::Jackal, 0., 8., PI);
        let mut i = input();
        i.punch = true;
        update(&mut g, &i, DT);
        assert!(!g.punch_ready, "{ch:?}: no PUNCH on the HUD");
        assert!(g.p().melee.is_none(), "{ch:?} doesn't punch");
        let jz = g.mechs[j].z;
        steps(&mut g, &input(), 60);
        assert!((g.mechs[j].z - jz).abs() < 0.5, "{ch:?} doesn't shove");
        assert_eq!(sfx_count(&g, "punch"), 0);
    }
    let mut g = flat_game(Ch::Puncher, 9);
    foe(&mut g, Ch::Jackal, 0., 12., PI);
    update(&mut g, &input(), DT);
    assert!(g.punch_ready, "PURPLE PUNCHER: PUNCH on the HUD");
}
#[test]
fn a_fall_onto_a_mech_stomps_it_and_a_hop_does_not() {
    let mut g = flat_game(Ch::Kestrel, 9);
    let j = foe(&mut g, Ch::Jackal, 0., 0.5, 0.);
    let top = g.mechs[j].top();
    let p = g.pm();
    (p.y, p.air, p.vy) = (top + 12., true, 0.);
    let t0 = g.mechs[j].hp[Sec::T.i()];
    steps(&mut g, &input(), 120);
    assert!(
        t0 - g.mechs[j].hp[Sec::T.i()] >= DEFAULT_MELEE.stomp_dmg - 0.01,
        "stomp dealt {}",
        t0 - g.mechs[j].hp[Sec::T.i()]
    );
    let mut g = flat_game(Ch::Kestrel, 9);
    let j = foe(&mut g, Ch::Jackal, 0., 0.5, 0.);
    let top = g.mechs[j].top();
    let p = g.pm();
    (p.y, p.air, p.vy, p.air_t) = (top + 1., true, 0., 0.);
    let t0 = g.mechs[j].hp[Sec::T.i()];
    steps(&mut g, &input(), 60);
    assert_eq!(g.mechs[j].hp[Sec::T.i()], t0);
}

#[test]
fn the_oops_button_kills_and_the_reactor_pays() {
    let mut g = flat_game(Ch::Kestrel, 11);
    let e = foe(&mut g, Ch::Warden, 0., 120., PI);
    let mut i = input();
    i.fusion = true;
    steps(&mut g, &i, 60 * 3 + 40);
    let p = g.p();
    assert!(!g.mechs[e].alive);
    assert!(p.heat >= 120. && p.shutdown, "heat {}", p.heat);
    assert!(
        (p.hp[Sec::T.i()] - p.max[Sec::T.i()] * 0.65).abs() < 1.,
        "torso {}",
        p.hp[Sec::T.i()]
    );
    assert_eq!(sfx_count(&g, "fusioncrack"), 1);
    let f = p.w.last().unwrap();
    assert!(f.def.kind == WKind::Fusion && f.cd > 20.);
}
#[test]
fn a_short_slip_pauses_the_scan() {
    let mut g = flat_game(Ch::Kestrel, 11);
    let e = foe(&mut g, Ch::Warden, 0., 120., PI);
    let mut i = input();
    i.fusion = true;
    steps(&mut g, &i, 60);
    assert!(g.p().fusion.mech == Some(e) && g.p().fusion.t > 0.8);
    let t = g.p().fusion.t;
    g.pm().twist = 1.5;
    steps(&mut g, &i, 12);
    let f = g.p().fusion;
    assert!(f.mech == Some(e) && f.slipping && (f.t - t).abs() < 0.01);
    steps(&mut g, &i, 30);
    let f = g.p().fusion;
    assert!(f.mech.is_none() || f.t < t);
}

#[test]
fn jets_charge_blast_off_and_land_hard() {
    let mut g = flat_game(Ch::Kestrel, 13);
    let mut i = input();
    i.jets = true;
    steps(&mut g, &i, 30);
    assert!(g.p().jet.charge > 0.4 && !g.p().air);
    i.jets = false;
    update(&mut g, &i, DT);
    let p = g.p();
    assert!(p.air && p.vy > 10. && p.fuel < 0.1 && p.heat > 3. && sfx_count(&g, "blastoff") == 1);
    let (mut top, mut landed) = (0f32, false);
    for _ in 0..60 * 8 {
        update(&mut g, &i, DT);
        top = top.max(g.p().y);
        if !g.p().air {
            landed = true;
            break;
        }
    }
    assert!(landed && top > 8., "top {top}");
    assert!(sfx_count(&g, "land") == 1 && g.kick > 0.);
    let p = g.pm();
    (p.shutdown, p.heat) = (true, 100.);
    i.jets = true;
    steps(&mut g, &i, 60);
    assert!(
        g.p().jet.charge == 0. && !g.p().air,
        "no jets with the reactor down"
    );
}

#[test]
fn missiles_need_a_lock_to_home() {
    let mut g = flat_game(Ch::Kestrel, 15);
    let e = foe(&mut g, Ch::Warden, 0., 300., PI);
    g.target = Some(e);
    ready(&mut g, PLAYER);
    let mut i = input();
    update(&mut g, &i, DT);
    assert!(g.lock && g.lock_on && sfx_count(&g, "lock") == 1);
    i.missile_tap = true;
    update(&mut g, &i, DT);
    assert!(g.shots.len() == 10 && g.shots[0].target == Some(e));
    let hp0 = total_hp(&g.mechs[e]);
    steps(&mut g, &input(), 60 * 6);
    assert!(hp0 - total_hp(&g.mechs[e]) > 5., "missiles dealt little");
    assert!(sfx_count(&g, "missile") == 1 && sfx_count(&g, "boom") >= 5);
}
#[test]
fn hold_to_guide_and_let_go_to_detonate() {
    let mut g = flat_game(Ch::Kestrel, 15);
    ready(&mut g, PLAYER);
    let mut i = input();
    i.missile = true;
    steps(&mut g, &i, 20);
    assert!(g.guide.is_some_and(|gd| gd.n == 10));
    i.missile = false;
    update(&mut g, &i, DT);
    assert!(g.guide.is_none() && g.shots.is_empty());
}
#[test]
fn firecrackers_fly_without_a_lock() {
    let mut g = flat_game(Ch::Puncher, 15);
    ready(&mut g, PLAYER);
    let mut i = input();
    i.missile_tap = true;
    update(&mut g, &i, DT);
    assert!(g.shots.len() == 6 && g.shots[0].target.is_none());
}

#[test]
fn springs_converge() {
    let mut s = Spring::new(WOBBLE_K, WOBBLE_ZETA);
    s.kick(3.);
    let mut peak = 0f32;
    for _ in 0..120 {
        s.step(DT, 0.);
        peak = peak.max(s.x.abs());
    }
    assert!(s.x.is_finite() && s.x.abs() < 0.01 && peak > 0.05);
}
#[test]
fn every_feel_row_is_wired() {
    let mut g = flat_game(Ch::Kestrel, 17);
    let chest = v3(g.p().x, g.p().y + 5.5, g.p().z + 1.);
    damage(&mut g, PLAYER, chest, 10., None, false, false);
    let r = feel_row(Feel::Hit);
    assert!(
        (g.kick - r.kick).abs() < 1e-5
            && (g.shake - r.shake).abs() < 1e-5
            && (g.flash - r.flash).abs() < 1e-5
            && g.p().wob_p.v > 0.
    );
    assert_eq!(sfx_count(&g, "clang"), 1);
    assert_eq!(thumps(&g).2, r.haptic);
}
#[test]
fn reduced_motion_cuts_the_camera_and_the_rumble() {
    let mut g = flat_game(Ch::Kestrel, 17);
    g.reduced_motion = true;
    let chest = v3(g.p().x, g.p().y + 5.5, g.p().z + 1.);
    damage(&mut g, PLAYER, chest, 10., None, false, false);
    assert!((g.kick - feel_row(Feel::Hit).kick * 0.3).abs() < 1e-5);
    assert_eq!(thumps(&g).2, 0.);
    assert!(g.p().wob_p.v > 0., "the mech still wobbles");
}
#[test]
fn knockback_jolts_the_aim() {
    let mut g = flat_game(Ch::Kestrel, 17);
    knock(&mut g, PLAYER, None, 10., [0., 1.], false);
    assert!(g.p().twist.abs() > 0.2 && g.p().pitch > 0.05 && g.p().push[1] == 10.);
}
#[test]
fn shutdown_sags_and_the_restart_overshoots() {
    let mut g = flat_game(Ch::Kestrel, 17);
    g.pm().heat = 101.;
    steps(&mut g, &input(), 60);
    assert!(g.p().shutdown && g.p().sag.x > 0.3);
    g.pm().heat = 44.;
    update(&mut g, &input(), DT);
    assert!(!g.p().shutdown && g.p().sag.v < 0.);
}

#[test]
fn the_ai_keeps_under_its_heat_cap_and_hits_back() {
    for &d in Diff::ALL {
        let mut g = Game::new(21);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            4,
            21,
            Ch::Kestrel,
            d,
            true,
        );
        for m in g.mechs.iter_mut().skip(1) {
            m.ai.aware = true;
            m.x *= 0.4;
            m.z *= 0.4;
        }
        g.pm().hp[Sec::T.i()] = 1e6;
        g.pm().max[Sec::T.i()] = 1e6;
        let mut worst = 0f32;
        for _ in 0..60 * 60 {
            update(&mut g, &input(), DT);
            for m in g.mechs.iter().skip(1) {
                if m.alive && !m.fusion.on {
                    worst = worst.max(m.heat - DIFFS[d.i()].heat_cap);
                }
            }
        }
        assert!(worst < 5., "{d:?}: over the cap by {worst}");
        assert!(
            g.stats.taken > 0.,
            "{d:?}: the enemies never hit the player"
        );
    }
}
#[test]
fn the_ai_cannot_see_through_a_hill() {
    let mut g = flat_game(Ch::Kestrel, 23);
    let e = new_mech(&mut g, Ch::Jackal, 1, 0., 200., PI).unwrap();
    g.mechs[e].ai.aware = true;
    // A ridge between them: raise a band of cells at z 80 to 130.
    for j in 0..=g.ter.nz {
        let z = -g.ter.hz + j as f32 * stompy_sim::terrain::CELL;
        if z > 80. && z < 130. {
            for i in 0..=g.ter.nx {
                g.ter.set(i, j, 60.);
            }
        }
    }
    steps(&mut g, &input(), 30);
    assert!(!g.mechs[e].ai.seen);
    g.pm().x = 150.;
    steps(&mut g, &input(), 60);
    let b = g.mechs[e].ai.belief.map_or(0., |b| b.0.x);
    assert!(
        b.abs() < 1.,
        "belief x {b}: it stays where it last saw them"
    );
}
#[test]
fn heavies_hold_the_line_and_harassers_flip_when_hit() {
    let mut g = flat_game(Ch::Kestrel, 25);
    let w = new_mech(&mut g, Ch::Warden, 1, 0., 400., PI).unwrap();
    let k = new_mech(&mut g, Ch::Kestrel, 1, 30., 400., PI).unwrap();
    g.mechs[k].ai.profile = Profile::Line;
    g.mechs[w].ai.aware = true;
    g.mechs[k].ai.aware = true;
    steps(&mut g, &input(), 120);
    assert!(
        g.mechs[k].speed <= g.mechs[w].max_speed + 0.5,
        "a BARRY in the line walks at a SLOWPOKE's pace"
    );
    let mut g = flat_game(Ch::Kestrel, 27);
    let j = new_mech(&mut g, Ch::Jackal, 1, 0., 170., PI).unwrap();
    g.mechs[j].ai.aware = true;
    steps(&mut g, &input(), 60);
    let s0 = g.mechs[j].ai.strafe;
    let c = center_of(&g.mechs[j]);
    damage(&mut g, j, c, 1., Some(PLAYER), false, false);
    steps(&mut g, &input(), 2);
    assert_eq!(g.mechs[j].ai.strafe, -s0);
}
#[test]
fn an_adjacent_purple_puncher_punches_on_hard_and_nothing_else_does() {
    let mut g = Game::new(29);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        29,
        Ch::Kestrel,
        Diff::Hard,
        true,
    );
    let j = new_mech(&mut g, Ch::Puncher, 1, 0., 10., PI).unwrap();
    g.mechs[j].ai.aware = true;
    let mut punched = false;
    for _ in 0..180 {
        update(&mut g, &input(), DT);
        punched |= g.mechs[j].melee.is_some();
    }
    assert!(punched);
    // Nothing else does, however close.
    for ch in [Ch::Kestrel, Ch::Jackal, Ch::Warden, Ch::Light1, Ch::Sniper1] {
        let mut g = Game::new(29);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            0,
            29,
            Ch::Kestrel,
            Diff::Hard,
            true,
        );
        let j = new_mech(&mut g, ch, 1, 0., 7., PI).unwrap();
        g.mechs[j].ai.aware = true;
        for _ in 0..180 {
            update(&mut g, &input(), DT);
            assert!(g.mechs[j].melee.is_none(), "{ch:?} punched");
        }
    }
}
#[test]
fn punchers_only_is_all_purple_punchers_with_only_their_fists() {
    for (allies, foes) in [(0, 4), (8, 16)] {
        let mut g = Game::new(5);
        start_punchers_only(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            allies,
            foes,
            5,
            Diff::Hard,
            true,
        );
        assert_eq!(g.mechs.len(), 1 + allies + foes);
        assert!(g.mechs.iter().all(|m| m.key() == Ch::Puncher));
        assert!(g.mechs.iter().all(|m| m.w.is_empty()), "no guns, no fusion");
        assert!(g.mechs.iter().all(stompy_sim::melee::punches));
        // Firing every trigger does nothing; punching still throws a fist.
        let fire = Input {
            energy: true,
            ballistic: true,
            missile: true,
            fusion: true,
            ..input()
        };
        steps(&mut g, &fire, 30);
        assert!(g.shots.is_empty() && g.cbeams.is_empty(), "nothing fired");
        let punch = Input {
            punch: true,
            ..input()
        };
        update(&mut g, &punch, DT);
        steps(&mut g, &input(), 5);
        assert!(
            g.p().flail.is_some() || g.p().melee.is_some(),
            "a fist goes out"
        );
    }
    // The AI, with nothing to shoot, closes in and throws its fists.
    let mut g = Game::new(6);
    start_punchers_only(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        8,
        8,
        6,
        Diff::Hard,
        true,
    );
    let mut thrown = 0;
    for _ in 0..60 * 60 {
        update(&mut g, &input(), DT);
        thrown += g.mechs[1..]
            .iter()
            .filter(|m| m.flail.is_some_and(|f| f.out < 0.05))
            .count();
    }
    assert!(thrown > 0, "the armies punch each other");
}
/// A game on the diggable ground (docs/specs/09-ground.md), hilly, the player in BARRY.
fn grid_game(seed: u32) -> Game {
    let mut g = Game::new(seed);
    g.grid_ground = true;
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    g
}
#[test]
fn on_the_diggable_ground_feet_stand_on_it_and_never_slide() {
    let mut g = grid_game(8);
    assert!(g.ter.grid.is_some(), "kept across the start");
    let walk = Input {
        thr: 1.,
        turn: 0.3,
        ..input()
    };
    let mut planted: Vec<Option<V3>> = vec![None; 2];
    for _ in 0..60 * 8 {
        update(&mut g, &walk, DT);
        let p = g.p();
        for (i, f) in p.feet.iter().take(2).enumerate() {
            if f.lifted {
                planted[i] = None;
                continue;
            }
            // A planted foot is on the ground, and stays put.
            let h = g.ter.height(f.pos.x, f.pos.z);
            assert!(
                (f.pos.y - h).abs() < 0.6,
                "foot {i} at {} over {h}",
                f.pos.y
            );
            if let Some(was) = planted[i] {
                assert!((f.pos - was).len() < 1e-3, "foot {i} slid");
            }
            planted[i] = Some(f.pos);
        }
    }
    assert!(hypot2(g.p().x, g.p().z) > 40., "it walked");
}
#[test]
fn the_fine_ground_is_2_m_and_digs_rounder() {
    let mut g = Game::new(8);
    g.grid_ground = true;
    g.grid_fine = true;
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        8,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    assert_eq!(g.ter.grid.as_ref().unwrap().cell, 2.);
    let walk = Input { thr: 1., ..input() };
    for _ in 0..60 * 4 {
        update(&mut g, &walk, DT);
        for f in g.p().feet.iter().take(2).filter(|f| !f.lifted) {
            assert!((f.pos.y - g.ter.height(f.pos.x, f.pos.z)).abs() < 0.4);
        }
    }
    // A crater's middle is deep, its rim near the old surface.
    let at = v3(70., 0., 70.);
    let top = g.ter.height(at.x, at.z);
    stompy_sim::dig::crater(&mut g, v3(at.x, top, at.z), 6.);
    assert!(top - g.ter.height(at.x, at.z) > 4.5);
    assert!((top - g.ter.height(at.x + 7.5, at.z)).abs() < 1.5);
}
#[test]
fn only_the_big_guns_dig() {
    use stompy_sim::dig::dig_radius;
    for w in [Wpn::Fusion, Wpn::Ppc, Wpn::Gauss] {
        assert!(dig_radius(w).is_some(), "{w:?} digs");
    }
    for w in [
        Wpn::Laser,
        Wpn::Mlaser,
        Wpn::Ac,
        Wpn::Lrm,
        Wpn::Srm,
        Wpn::Mg,
        Wpn::Flamer,
        Wpn::Plaser,
    ] {
        assert!(dig_radius(w).is_none(), "{w:?} scorches");
    }
    // A slug into the ground leaves a hole; a cannon shell doesn't.
    let shoot = |w: Wpn| {
        let mut g = grid_game(9);
        let at = v3(60., 0., 60.);
        let top = g.ter.height(at.x, at.z);
        g.shots.push(Shot {
            kind: WKind::Shell,
            wpn: w,
            p: v3(at.x, top + 30., at.z),
            v: v3(0., -400., 0.),
            owner: PLAYER,
            target: None,
            dmg: 1.,
            life: 2.,
            smoke: 0.,
            age: 0.,
            vid: 0,
            guided: false,
        });
        steps(&mut g, &input(), 20);
        top - g.ter.height(at.x, at.z)
    };
    assert!(shoot(Wpn::Gauss) > 2., "a crater");
    assert!(shoot(Wpn::Ac).abs() < 0.01, "a scorch");
}
#[test]
fn a_mech_over_a_new_crater_falls_in() {
    let mut g = grid_game(10);
    let j = new_mech(&mut g, Ch::Kestrel, 1, 80., 80., 0.).unwrap();
    g.mechs[j].ai.still = true;
    steps(&mut g, &input(), 30);
    let y0 = g.mechs[j].y;
    stompy_sim::dig::crater(&mut g, v3(80., y0, 80.), 7.);
    let mut low: f32 = y0;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        low = low.min(g.mechs[j].y);
    }
    assert!(low < y0 - 4., "it fell in: {y0} to {low}");
    let m = &g.mechs[j];
    assert!(!m.air, "and landed");
    assert!((m.y - g.ter.height(m.x, m.z)).abs() < 0.3);
    // On the old ground nothing digs.
    let mut old = flat_game(Ch::Kestrel, 10);
    let h = old.ter.height(5., 5.);
    stompy_sim::dig::crater(&mut old, v3(5., h, 5.), 7.);
    assert_eq!(old.ter.height(5., 5.), h);
}
fn bites(g: &Game) -> Vec<stompy_sim::ground::Bite> {
    g.events
        .iter()
        .filter_map(|e| match e {
            Event::Sfx {
                sfx: Sfx::Bite(b), ..
            } => Some(*b),
            _ => None,
        })
        .collect()
}
#[test]
fn a_crater_sounds_and_feels_like_what_it_bit() {
    use stompy_sim::ground::Bite;
    let mut g = grid_game(10);
    g.events.clear();
    let (x, z) = (g.p().x + 30., g.p().z);
    let top = g.ter.height(x, z);
    stompy_sim::dig::crater(&mut g, v3(x, top, z), 4.);
    assert_eq!(bites(&g), vec![Bite::Loose], "the desert's sand hisses");
    assert!(g.shake > 0., "felt from 30 m");
    // Deep down it's rock (or a seam in it).
    g.events.clear();
    stompy_sim::dig::crater(&mut g, v3(x, top - 36., z), 4.);
    assert!(matches!(bites(&g)[..], [Bite::Rock | Bite::Ore]));
    // Far off, heard but not felt.
    let mut g = grid_game(10);
    g.shake = 0.;
    let (fx, fz) = (g.p().x + 400., g.p().z);
    let ftop = g.ter.height(fx, fz);
    stompy_sim::dig::crater(&mut g, v3(fx, ftop, fz), 4.);
    assert_eq!(bites(&g).len(), 1);
    assert_eq!(g.shake, 0.);
}
#[test]
fn each_place_digs_its_own_layers() {
    use stompy_sim::ground::{Bite, Mat};
    for (place, top, under) in [
        (Biome::Ice, Mat::Snow, Mat::Ice),
        (Biome::Volcanic, Mat::Ash, Mat::Basalt),
        (Biome::Forest, Mat::Earth, Mat::Earth),
    ] {
        let mut g = Game::new(4);
        g.grid_ground = true;
        start_free_play(
            &mut g,
            place,
            TimeOfDay::Day,
            Weather::Clear,
            0,
            4,
            Ch::Kestrel,
            Diff::Normal,
            false,
        );
        let (x, z) = (g.p().x + 30., g.p().z);
        let h = g.ter.height(x, z);
        assert_eq!(g.ter.material(v3(x, h - 0.6, z)), top, "{place:?}");
        assert_eq!(g.ter.material(v3(x, h - 4.5, z)), under, "{place:?}");
        g.events.clear();
        stompy_sim::dig::crater(&mut g, v3(x, h, z), 4.);
        let loose = top.loose();
        assert_eq!(bites(&g) == vec![Bite::Loose], loose, "{place:?}");
    }
}
#[test]
fn sand_slumps_into_a_crater_and_feet_on_it_follow_it_down() {
    // On the fine ground (the game's own), where the sand is a cell or two deep.
    let mut g = Game::new(10);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        10,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    let j = new_mech(&mut g, Ch::Kestrel, 1, 80., 80., 0.).unwrap();
    g.mechs[j].ai.still = true;
    steps(&mut g, &input(), 30);
    // A crater beside it, its rim under the mech's feet.
    let (mx, mz) = (g.mechs[j].x, g.mechs[j].z);
    let at = v3(mx + 6.5, g.ter.height(mx + 6.5, mz), mz);
    stompy_sim::dig::crater(&mut g, at, 5.);
    let grid = |g: &Game| g.ter.grid.as_deref().unwrap().settling();
    assert!(grid(&g) > 0, "the sand starts to slide");
    g.events.clear();
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        for f in g.mechs[j].feet.iter().filter(|f| !f.lifted) {
            let h = g.ter.height(f.pos.x, f.pos.z);
            assert!(
                (f.pos.y - h).abs() < 0.05,
                "a planted foot on the ground: {} {h}",
                f.pos.y
            );
        }
    }
    assert!(sfx_count(&g, "settle") > 0, "it hissed");
    assert_eq!(grid(&g), 0, "and settled");
}
#[test]
fn missions_start_with_their_foes() {
    for (k, m) in MISSIONS.iter().enumerate().filter(|(_, m)| m.playable) {
        let mut g = Game::new(1);
        start_mission(&mut g, k, Ch::Kestrel, Diff::Normal, false);
        assert_eq!(g.enemies_left(), m.foes.len());
        assert_eq!(g.state, State::Play);
    }
}

#[test]
fn two_armies_fight_each_other_not_just_the_player() {
    use stompy_sim::state::start_battle;
    let mut g = Game::new(3);
    start_battle(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        15,
        16,
        3,
        Ch::Kestrel,
        Diff::Normal,
        true,
    );
    assert_eq!(g.mechs.iter().filter(|m| m.team == 0).count(), 16);
    assert_eq!(g.mechs.iter().filter(|m| m.team == 1).count(), 16);
    let i = Input::default(); // the player stands at the back of their own block
    for _ in 0..60 * 120 {
        update(&mut g, &i, 1. / 60.);
        g.events.clear();
    }
    let lost = |team: u8| {
        g.mechs
            .iter()
            .enumerate()
            .filter(|(id, m)| m.team == team && *id != PLAYER && !m.alive)
            .count()
    };
    // Both sides lose mechs that the player never fought: allies and foes fight each other.
    assert!(lost(0) >= 3, "allies lost {}", lost(0));
    assert!(lost(1) >= 3, "foes lost {}", lost(1));
    // An AI on the player's side has a foe as its target, and a foe can have an ally as its.
    let foe_of_ally = g
        .mechs
        .iter()
        .skip(1)
        .filter(|m| m.team == 0)
        .filter_map(|m| m.ai.target);
    assert!(foe_of_ally.clone().all(|t| g.mechs[t].team == 1));
}

#[test]
fn in_a_battle_the_cockpit_reports_only_the_players_kills() {
    use stompy_sim::combat::destroy;
    use stompy_sim::state::start_battle;
    let mut g = Game::new(3);
    start_battle(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        2,
        3,
        3,
        Ch::Kestrel,
        Diff::Normal,
        true,
    );
    let (ally, foe) = (1, 4);
    assert_eq!((g.mechs[ally].team, g.mechs[foe].team), (0, 1));
    g.events.clear();
    destroy(&mut g, foe, Some(ally)); // an ally's kill: no line
    destroy(&mut g, ally, Some(foe)); // an ally lost: no line
    let says = |g: &Game| {
        g.events
            .iter()
            .filter(|e| matches!(e, Event::Say { .. }))
            .count()
    };
    assert_eq!(says(&g), 0);
    destroy(&mut g, 5, Some(PLAYER)); // yours: the line
    assert_eq!(says(&g), 1);
}

#[test]
fn watching_a_battle_nobody_targets_you_and_it_ends_when_a_side_is_gone() {
    use stompy_sim::state::{spectate, start_battle};
    let mut g = Game::new(5);
    start_battle(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        8,
        8,
        5,
        Ch::Kestrel,
        Diff::Hard,
        true,
    );
    spectate(&mut g);
    let i = Input::default();
    let mut t = 0.;
    while g.state == State::Play && t < 600. {
        update(&mut g, &i, 1. / 60.);
        g.events.clear();
        t += 1. / 60.;
        assert!(
            g.mechs.iter().all(|m| m.ai.target != Some(PLAYER)),
            "someone targets the spectator"
        );
    }
    assert!(g.p().alive, "the parked mech is never hurt");
    assert_eq!(g.state, State::Over, "the battle ended ({t} s)");
    assert!(g.allies_left() == 0 || g.enemies_left() == 0);
    assert_eq!(g.won, g.enemies_left() == 0);
}

#[test]
fn the_throttle_follows_the_stick_and_drops_to_zero_when_let_go() {
    let mut g = flat_game(Ch::Kestrel, 21);
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 120);
    assert_eq!(g.p().throttle, 1.);
    let fast = g.p().speed;
    assert!(fast > 5., "walking: {fast}");
    i.thr = 0.5;
    steps(&mut g, &i, 1);
    assert_eq!(g.p().throttle, 0.5, "half the stick, half the throttle");
    i.thr = 0.;
    steps(&mut g, &i, 1);
    assert_eq!(g.p().throttle, 0., "let go, and it drops to zero");
    let coasting = g.p().speed;
    assert!(coasting > 0., "the legs ease out, not stop dead");
    steps(&mut g, &i, 120);
    assert!(g.p().speed.abs() < 0.01, "then stand");
    i.thr = -1.;
    steps(&mut g, &i, 1);
    assert_eq!(g.p().throttle, -stompy_sim::update::REVERSE, "back is slow");
}
#[test]
fn walking_forward_recentres_the_torso_when_it_is_left_alone() {
    let mut g = flat_game(Ch::Kestrel, 22);
    let mut i = input();
    g.pm().twist = 1.2;
    // Standing still, the torso stays where it was put.
    steps(&mut g, &i, 120);
    assert_eq!(g.p().twist, 1.2);
    // Walking and aiming, it stays where it is aimed.
    i.thr = 1.;
    i.twist = 0.3;
    steps(&mut g, &i, 60);
    let aimed = g.p().twist;
    assert!(aimed > 1.2);
    // Let go of the aim: a moment's grace, then it swings back over the legs.
    i.twist = 0.;
    steps(&mut g, &i, 20);
    assert_eq!(g.p().twist, aimed, "not at once");
    steps(&mut g, &i, 180);
    assert!(
        g.p().twist.abs() < 0.05,
        "back over the legs: {}",
        g.p().twist
    );
    // The gyro's tremor isn't aiming; a real turn of the wrist is.
    g.pm().twist = 0.8;
    i.twist_by = 0.0005;
    steps(&mut g, &i, 120);
    assert!(g.p().twist < 0.4, "a tremor doesn't hold it");
    g.pm().twist = 0.8;
    i.twist_by = 0.01;
    steps(&mut g, &i, 60);
    assert!(g.p().twist > 0.8, "aiming holds it");
}

fn wreck_setup(dist: f32) -> (Game, MechId) {
    let mut g = flat_game(Ch::Puncher, 9);
    let j = foe(&mut g, Ch::Jackal, 0., dist, PI);
    g.mechs[j].hp[Sec::T.i()] = 500.;
    (g, j)
}
#[test]
fn a_wrecking_ball_reaches_far_hits_staggers_and_comes_home() {
    // 35 m: three times the old punch's reach.
    let (mut g, j) = wreck_setup(35.);
    let mut i = input();
    i.punch = true;
    update(&mut g, &i, DT);
    assert!(g.p().melee.is_some());
    let total = |g: &Game| g.mechs[j].hp.iter().sum::<f32>();
    let (t0, mut hit_at, mut out) = (total(&g), None, 0f32);
    for k in 0..300 {
        update(&mut g, &input(), DT);
        if let Some(f) = g.p().flail {
            out = out.max(f.out);
        }
        if hit_at.is_none() && total(&g) < t0 {
            hit_at = Some(k);
            assert!(g.mechs[j].stagger > 0.9, "it staggers");
            assert_eq!(sfx_count(&g, "wreck"), 1);
        }
    }
    let k = hit_at.expect("the ball lands");
    // The wind-up, then a flight you could dodge: not instant.
    assert!(k > 30 && k < 60, "landed at frame {k}");
    assert!(out > 25., "out {out} m on its chain");
    assert!(g.p().flail.is_none() && g.p().melee.is_none(), "home again");
    assert!(
        t0 - total(&g) >= FIST_MELEE.dmg - 0.01,
        "the punch's damage"
    );
}
#[test]
fn a_wrecking_ball_aimed_away_misses_and_reels_in() {
    let (mut g, j) = wreck_setup(30.);
    g.pm().twist = 1.2;
    let t0 = g.mechs[j].hp[Sec::T.i()];
    let mut i = input();
    i.punch = true;
    update(&mut g, &i, DT);
    let mut out = 0f32;
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        if let Some(f) = g.p().flail {
            out = out.max(f.out);
        }
    }
    assert_eq!(g.mechs[j].hp[Sec::T.i()], t0, "a miss");
    assert_eq!(sfx_count(&g, "wreck"), 0);
    assert!(out > 0. && g.p().flail.is_none(), "out and home");
}
#[test]
fn a_staggered_mech_cannot_walk_and_its_legs_buckle() {
    let mut g = flat_game(Ch::Kestrel, 9);
    g.pm().stagger = FIST_CHAIN.stagger;
    let mut i = input();
    i.thr = 1.;
    i.turn = 1.;
    let yaw0 = g.p().yaw;
    steps(&mut g, &i, 30);
    assert!(g.p().speed.abs() < 0.01, "no walking");
    assert!(g.p().sag.x > 0.2, "the legs buckle: {}", g.p().sag.x);
    let turned = (g.p().yaw - yaw0).abs();
    assert!(
        turned < g.p().ch.turn * 0.5 * STAGGER_TURN * 1.5,
        "a slow turn: {turned}"
    );
    steps(&mut g, &i, 60);
    assert!(
        g.p().stagger == 0. && g.p().speed > 0.5,
        "then it walks again"
    );
}
#[test]
fn a_wrecking_ball_on_you_is_the_hardest_feel_there_is() {
    let mut g = flat_game(Ch::Kestrel, 9);
    let e = foe(&mut g, Ch::Puncher, 0., 30., PI);
    g.mechs[e].ai.target = Some(PLAYER);
    g.mechs[e].hp[Sec::T.i()] = 500.;
    assert!(stompy_sim::melee::melee_press(&mut g, e));
    let mut thump = 0f32;
    let mut rang = false;
    for _ in 0..120 {
        g.events.clear();
        update(&mut g, &input(), DT);
        for ev in &g.events {
            if let Event::Thump { haptic, .. } = ev {
                thump = thump.max(*haptic);
            }
        }
        rang |= sfx_count(&g, "ring") > 0;
        if rang {
            break;
        }
    }
    assert!(rang, "your head rings");
    assert!(thump >= 300., "the longest rumble: {thump} ms");
    assert!(g.p().stagger > 0.9 && g.shake > 0.8, "staggered and shaken");
    // Nothing else in the table hits as hard.
    let w = stompy_sim::data::feel_row(Feel::Wrecked);
    for row in stompy_sim::data::FEEL.iter() {
        assert!(row.haptic <= w.haptic && row.kick <= w.kick && row.bass <= w.bass);
    }
}

/// A PURPLE PUNCHER 30 m from the player, its ball thrown at it, run until it lands.
fn wrecked_player(ch: Ch) -> Game {
    let mut g = flat_game(ch, 9);
    let e = foe(&mut g, Ch::Puncher, 0., 30., PI);
    g.mechs[e].ai.target = Some(PLAYER);
    g.mechs[e].ai.still = true; // it throws once and stands
    g.mechs[e].hp[Sec::T.i()] = 500.;
    g.pm().hp[Sec::T.i()] = 500.;
    assert!(stompy_sim::melee::melee_press(&mut g, e));
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        if g.p().stagger > 0. {
            break;
        }
    }
    assert!(g.p().stagger > 0., "the ball lands");
    g
}
#[test]
fn a_wrecking_ball_knocks_two_legs_down_and_slowpoke_stands() {
    let mut g = wrecked_player(Ch::Kestrel);
    assert!(g.p().down.is_some(), "BARRY goes over");
    steps(&mut g, &input(), 60);
    let d = g.p().down.unwrap();
    assert_eq!(d.phase, DownPhase::Lying, "on the ground");
    assert!(stompy_sim::down::lie(g.p()) > 0.9 && g.p().top() < g.p().y + 6.);
    let g = wrecked_player(Ch::Warden);
    assert!(
        g.p().down.is_none() && g.p().stagger > 0.9,
        "SLOWPOKE: staggered, standing"
    );
}
#[test]
fn down_you_are_disabled_and_stay_down_without_mashing() {
    let mut g = wrecked_player(Ch::Kestrel);
    // Thrown, landed, slid to a stop.
    steps(&mut g, &input(), 150);
    let (x, z, yaw) = (g.p().x, g.p().z, g.p().yaw);
    let mut i = input();
    (i.thr, i.turn, i.energy, i.ballistic, i.missile) = (1., 1., true, true, true);
    g.events.clear();
    steps(&mut g, &i, 300);
    let p = g.p();
    assert!(p.down.is_some(), "five seconds and still down");
    assert!((p.yaw - yaw).abs() < 1e-4, "no turning");
    // The knockback's slide settles; five seconds of a full stick would be 50 m and more.
    assert!(hypot2(p.x - x, p.z - z) < 3., "no walking");
    for k in ["laser", "cannon", "missile"] {
        assert_eq!(sfx_count(&g, k), 0, "no {k}");
    }
}
#[test]
fn a_steady_mash_gets_you_up_and_a_slow_one_does_not() {
    let mash = |every: usize, frames: usize| {
        let mut g = wrecked_player(Ch::Kestrel);
        // Mashing too early does nothing: the body is still tumbling.
        let mut i = input();
        for f in 0..30 {
            i.jets = f % 10 < 5;
            update(&mut g, &i, DT);
        }
        assert_eq!(
            g.p().down.unwrap().up,
            0.,
            "presses before it lands and settles don't count"
        );
        while !stompy_sim::down::can_mash(&g.p().down.unwrap()) {
            update(&mut g, &input(), DT);
        }
        for f in 0..frames {
            let mut i = input();
            i.jets = f % every < every / 2;
            update(&mut g, &i, DT);
            if g.p().down.is_none() {
                return Some(f);
            }
        }
        None
    };
    // Six presses a second: up in a couple of seconds.
    let fast = mash(10, 300).expect("a steady mash gets up");
    assert!(fast < 180, "up after {fast} frames");
    // One press a second: three seconds of it, and still down.
    assert!(mash(60, 180).is_none(), "a slow mash barely does");
    // Holding A is one press.
    let mut g = wrecked_player(Ch::Kestrel);
    steps(&mut g, &input(), 60);
    let mut i = input();
    i.jets = true;
    steps(&mut g, &i, 120);
    assert!(g.p().down.unwrap().up <= 1. / MASH_PRESSES + 1e-4);
}
#[test]
fn up_again_the_feet_plant_where_it_stands_and_it_walks() {
    let mut g = wrecked_player(Ch::Kestrel);
    steps(&mut g, &input(), 60);
    for f in 0..300 {
        let mut i = input();
        i.jets = f % 8 < 4;
        update(&mut g, &i, DT);
        if g.p().down.is_none() {
            break;
        }
    }
    assert!(g.p().down.is_none(), "up");
    let p = g.p();
    for (k, f) in p.feet.iter().enumerate().take(p.geo.n_legs) {
        assert!(
            !f.lifted && hypot2(f.pos.x - p.x, f.pos.z - p.z) < 4. * p.ch.scale,
            "foot {k}"
        );
    }
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 90);
    assert!(g.p().speed > 1., "walking again");
}
#[test]
fn a_knocked_down_ai_mashes_itself_up() {
    let mut g = flat_game(Ch::Puncher, 9);
    let j = foe(&mut g, Ch::Kestrel, 0., 30., PI);
    g.mechs[j].hp[Sec::T.i()] = 500.;
    g.mechs[j].ai.aware = true;
    stompy_sim::down::knock_down(&mut g, j, [0., 1.]);
    let mut up = None;
    for f in 0..600 {
        update(&mut g, &input(), DT);
        if g.mechs[j].down.is_none() {
            up = Some(f);
            break;
        }
    }
    assert!(up.is_some(), "it gets itself up");
}
#[test]
fn a_wrecking_ball_throws_you_off_the_ground_and_you_land_and_slide() {
    let mut g = wrecked_player(Ch::Kestrel);
    let (ground, x0, z0) = (g.p().y, g.p().x, g.p().z);
    let (mut peak, mut landed_at, mut slammed_in_air) = (0f32, None, false);
    for f in 0..240 {
        update(&mut g, &input(), DT);
        let p = g.p();
        peak = peak.max(p.y - ground);
        if p.air && p.down.is_some_and(|d| d.phase == DownPhase::Lying) {
            slammed_in_air = true;
        }
        if landed_at.is_none() && !p.air && f > 2 {
            landed_at = Some((f, p.x, p.z));
        }
    }
    assert!(peak > 1., "lifted off the ground: {peak} m");
    assert!(!slammed_in_air, "the slam waits for the ground");
    let (f, lx, lz) = landed_at.expect("it lands");
    assert!(f > 20, "a flight, not a hop: landed at frame {f}");
    assert!(hypot2(lx - x0, lz - z0) > 2., "thrown back");
    let p = g.p();
    assert!(hypot2(p.x - lx, p.z - lz) > 1., "and slides on");
    assert!(!p.thrown && p.skid <= 0. && p.down.is_some());
}
#[test]
fn slowpoke_is_lifted_less_lands_on_its_feet_and_its_feet_slide_with_it() {
    let barry_peak = {
        let mut g = wrecked_player(Ch::Kestrel);
        let ground = g.p().y;
        let mut peak = 0f32;
        for _ in 0..120 {
            update(&mut g, &input(), DT);
            peak = peak.max(g.p().y - ground);
        }
        peak
    };
    let mut g = wrecked_player(Ch::Warden);
    let ground = g.p().y;
    let mut peak = 0f32;
    let mut skidding = None;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        let p = g.p();
        peak = peak.max(p.y - ground);
        if p.skid > 0. && skidding.is_none() {
            skidding = Some((p.x, p.z, p.feet[0].pos));
        }
    }
    assert!(
        peak > 0.3 && peak < barry_peak,
        "a hop: {peak} m to BARRY's {barry_peak}"
    );
    assert!(g.p().down.is_none(), "on its feet");
    let (x, z, f) = skidding.expect("it skids on landing");
    // The skid carried the feet as far as the body.
    let p = g.p();
    let (body, foot) = (
        hypot2(p.x - x, p.z - z),
        hypot2(p.feet[0].pos.x - f.x, p.feet[0].pos.z - f.z),
    );
    assert!(body > 0.5, "it slid: {body} m");
    assert!(
        foot > body * 0.5,
        "its feet slid with it: {foot} m to {body} m"
    );
}

// --- the digger (docs/specs/09-ground.md, part 4) ---------------------------------------------
use stompy_sim::digger::{depth_at, Did, Phase, PITCH_MAX};

/// Free play on the fine ground, playing the digger.
fn dig_game(seed: u32) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    dig_mode(&mut g);
    steps(&mut g, &input(), 30); // dropped onto the ground
    g
}
fn dg(g: &Game) -> &stompy_sim::digger::Digger {
    g.digger.as_ref().unwrap()
}
/// One press and release of a button, then `rest` frames of `hold`.
fn tap(g: &mut Game, set: fn(&mut Input), hold: &Input, rest: usize) -> Vec<Did> {
    let mut i = *hold;
    set(&mut i);
    let mut did = vec![];
    update(g, &i, DT);
    did.extend(dg(g).last);
    for _ in 0..rest {
        update(g, hold, DT);
        did.extend(dg(g).last);
    }
    did
}
fn a(i: &mut Input) {
    i.jets = true;
}
fn b(i: &mut Input) {
    i.centre = true;
}
/// X: curl up, or stand up.
fn x(i: &mut Input) {
    i.target = true;
}
/// Curled up in a ball (X), and settled.
fn curled(g: &mut Game) {
    if !dg(g).ball {
        tap(g, x, &input(), 20);
    }
}
/// A scoop: a punch button (R4, L4, the right stick's click).
fn scoop(i: &mut Input) {
    i.punch = true;
}

#[test]
fn the_digger_rolls_on_the_surface_and_hops() {
    let mut g = dig_game(5);
    assert_eq!(dg(&g).phase, Phase::Rolling);
    let did = tap(&mut g, x, &input(), 20);
    assert!(did.contains(&Did::Curl) && dg(&g).ball && dg(&g).open < 0.1);
    let go = Input { thr: 1., ..input() };
    steps(&mut g, &go, 180);
    let d = dg(&g);
    assert!(d.speed() > 10., "it gets rolling: {}", d.speed());
    let h = g.ter.height(d.pos.x, d.pos.z);
    assert!(
        (d.pos.y - stompy_sim::digger::ROLL_R - h).abs() < 0.6,
        "on the ground"
    );
    // A hops it, and it comes down again.
    let did = tap(&mut g, a, &go, 120);
    assert!(did.contains(&Did::Hop));
    assert_eq!(dg(&g).phase, Phase::Rolling);
    // Let go and it rolls to a stop; X and it stands up.
    steps(&mut g, &input(), 400);
    assert!(dg(&g).speed() < 1.5 && dg(&g).open < 0.1);
    let did = tap(&mut g, x, &input(), 40);
    assert!(did.contains(&Did::Uncurl) && dg(&g).open > 0.9);
    // Nobody can target your parked mech, and the sandbox doesn't end.
    assert!(!g.targetable(PLAYER));
    assert_eq!(g.state, State::Play);
}

/// The right stick tilted up (+) or down (-), with the stick full ahead and the buckets out.
fn bore(pitch: f32) -> Input {
    Input {
        thr: 1.,
        energy: true,
        pitch,
        ..input()
    }
}

#[test]
fn the_right_stick_tilts_its_digging_and_centred_it_holds_its_depth() {
    let mut g = dig_game(6);
    let depth = |g: &Game| depth_at(g, dg(g).pos);
    // B with the buckets out dives it in.
    let did = tap(&mut g, b, &bore(0.), 30);
    assert!(did.contains(&Did::Dive));
    assert_eq!(dg(&g).phase, Phase::Under);
    // Tilted down, it digs down.
    let d0 = depth(&g);
    steps(&mut g, &bore(-0.5), 90);
    let d1 = depth(&g);
    assert!(d1 > d0 + 3., "down: {d0} to {d1}");
    // Centred, level: it holds its depth while it bores on.
    steps(&mut g, &bore(0.), 30);
    let d2 = depth(&g);
    steps(&mut g, &bore(0.), 120);
    assert!(
        (depth(&g) - d2).abs() < 0.6,
        "holds its depth: {d2} to {}",
        depth(&g)
    );
    // Full down: as steep as it goes, and a little at a time the way the stick goes (finer
    // than a layer a tap).
    let mut was = dg(&g).pitch;
    for _ in 0..40 {
        update(&mut g, &bore(-1.), DT);
        let p = dg(&g).pitch;
        assert!(p <= was && was - p < 0.06, "eases: {was} to {p}");
        was = p;
    }
    assert!((dg(&g).pitch + PITCH_MAX).abs() < 0.01);
    steps(&mut g, &bore(-1.), 60);
    assert!(depth(&g) > d2 + 6.);
    // It bored a tunnel behind it, under a roof.
    let back = dg(&g).trail[dg(&g).trail.len() - 6];
    assert!(!g.ter.grid.as_deref().unwrap().solid(back));
    assert!(
        g.ter.height(back.x, back.z) > back.y + 4.,
        "under the ground"
    );
    // Tilted up, it digs up and comes out through the surface, and rolls on.
    let mut did = vec![];
    for _ in 0..900 {
        update(&mut g, &bore(1.), DT);
        did.extend(dg(&g).last);
        if did.contains(&Did::Out) {
            break;
        }
    }
    assert!(did.contains(&Did::Out), "out through the top: {did:?}");
    assert!(!did.contains(&Did::Burst));
    steps(&mut g, &Input { thr: 1., ..input() }, 120);
    assert_eq!(dg(&g).phase, Phase::Rolling);
    assert!(!dg(&g).roofed(&g));
    // Back in, deep; A bursts it straight up and out from any depth.
    tap(&mut g, b, &bore(0.), 10);
    steps(&mut g, &bore(-1.), 150);
    assert!(depth(&g) > 12., "{}", depth(&g));
    let mut did = tap(&mut g, a, &bore(0.), 0);
    for _ in 0..300 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
    }
    assert!(did.contains(&Did::Burst), "{did:?}");
    assert!(
        did.contains(&Did::Pop),
        "lands with the biggest thunk: {did:?}"
    );
    assert!(sfx_count(&g, "pop") > 0 && sfx_count(&g, "bore") > 0);
    assert_eq!(dg(&g).phase, Phase::Rolling);
}

#[test]
fn rolling_into_a_bank_with_the_buckets_out_digs_in_and_up_and_out_on_top() {
    let mut g = dig_game(7);
    // A trench across its way, 8 m deep with steep sides: it drops in, rolls across and meets
    // the far side, a bank.
    let d = dg(&g).clone();
    let side = v3(d.fwd().z, 0., -d.fwd().x);
    let y = d.pos.y - stompy_sim::digger::ROLL_R;
    for k in 0..8 {
        for w in -6..=6 {
            let p = d.pos + d.fwd() * (24. + k as f32 * 2.) + side * (w as f32 * 2.);
            g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
        }
    }
    // Full ahead with the buckets out (RT held), the stick tilted up a little.
    let go = bore(0.5);
    let (mut dived, mut out) = (false, false);
    for _ in 0..900 {
        update(&mut g, &go, DT);
        dived |= dg(&g).last == Some(Did::Dive);
        out |= dived && dg(&g).last == Some(Did::Out);
        if out {
            break;
        }
    }
    assert!(dived, "it went in at the far bank");
    assert!(out, "and dug up it and out on top");
}

#[test]
fn scoops_chain_in_rhythm_and_a_pit_under_a_demigod_knocks_it_down() {
    let mut g = dig_game(8);
    let d = dg(&g).clone();
    let at = d.pos + d.fwd() * 2.;
    let f = foe(&mut g, Ch::Kestrel, at.x, at.z, 0.);
    steps(&mut g, &input(), 30);
    assert!(g.mechs[f].down.is_none());
    // Four scoops in rhythm, straight down where it stands: a chain.
    let mut chain = vec![];
    for _ in 0..4 {
        chain.extend(tap(&mut g, scoop, &input(), 20));
    }
    let n: Vec<u32> = chain
        .iter()
        .filter_map(|d| match d {
            Did::Scoop(n) => Some(*n),
            _ => None,
        })
        .collect();
    assert_eq!(n, vec![1, 2, 3, 4]);
    let mut down = false;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        down |= g.mechs[f].down.is_some();
    }
    assert!(down, "the ground gave way under it");
    // Too slow and the chain starts again.
    tap(&mut g, scoop, &input(), 80);
    assert_eq!(dg(&g).chain, 1);
}

#[test]
fn the_bucket_wheel_spins_as_it_digs_and_the_arms_lower_it_to_dig_down_and_raise_it_to_dig_up() {
    let mut g = dig_game(9);
    let go = Input { thr: 1., ..input() };
    steps(&mut g, &go, 30);
    assert!(dg(&g).wheel_v < 0.5, "riding: the wheel is still");
    assert!(dg(&g).lift.x > 0., "and held up off the ground");
    // A scoop kicks it round and drops it into the bite.
    tap(&mut g, scoop, &input(), 6);
    assert!(dg(&g).wheel_v > 5.);
    assert!(dg(&g).lift.x < 0., "lowered to bite");
    steps(&mut g, &input(), 60);
    // Diving and digging down with the buckets out: lowered, spinning.
    let dig = Input { energy: true, ..go };
    tap(&mut g, b, &dig, 10);
    let hold = bore(-1.);
    let mut low: f32 = 0.;
    for _ in 0..40 {
        update(&mut g, &hold, DT);
        low = low.min(dg(&g).lift.x);
    }
    assert!(low < -0.4, "lowered to dig down: {low}");
    assert!(dg(&g).wheel_v > 3., "spinning as it bores");
    steps(&mut g, &dig, 60);
    // Digging up: raised.
    let up = bore(1.);
    let mut high: f32 = -1.;
    for _ in 0..40 {
        update(&mut g, &up, DT);
        high = high.max(dg(&g).lift.x);
    }
    assert!(high > 0.3, "raised to dig up: {high}");
}

#[test]
fn with_the_buckets_in_it_rolls_along_its_tunnel_without_digging() {
    let mut g = dig_game(10);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    // Without the buckets out, B doesn't dive it in.
    let did = tap(&mut g, b, &input(), 30);
    assert!(!did.contains(&Did::Dive));
    // Buckets out: dive and bore 60 m or so, down a little and then level.
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.5), 40);
    steps(&mut g, &dig, 160);
    assert_eq!(dg(&g).phase, Phase::Under);
    let end = dg(&g).pos;
    let fwd = dg(&g).fwd();
    // Buckets in: it drops onto the tunnel's floor and stops boring.
    let coast = Input { thr: 1., ..input() };
    g.events.clear();
    steps(&mut g, &coast, 180);
    assert_ne!(dg(&g).phase, Phase::Under);
    assert!(dg(&g).roofed(&g), "still in its tunnel");
    assert_eq!(sfx_count(&g, "bore"), 0, "nothing dug");
    assert!(
        (dg(&g).pos - end).dot(fwd) < 1.5,
        "it stops at the tunnel's end: {}",
        (dg(&g).pos - end).dot(fwd)
    );
    // And sits still on the floor, not bouncing between floor and roof.
    let y0 = dg(&g).pos.y;
    for _ in 0..30 {
        update(&mut g, &input(), DT);
        assert!((dg(&g).pos.y - y0).abs() < 0.3, "{} {y0}", dg(&g).pos.y);
    }
    // Back along it (held back it turns round, then ahead): it rolls the length of its
    // tunnel without cutting into the walls.
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 30);
    steps(&mut g, &coast, 90);
    assert!((dg(&g).pos - end).dot(fwd) < -8., "rolled back down it");
    assert!(dg(&g).roofed(&g), "still in it");
    assert_eq!(sfx_count(&g, "bore"), 0);
    // Buckets out again: it bores on from where it is.
    steps(&mut g, &dig, 30);
    assert_eq!(dg(&g).phase, Phase::Under);
    assert!(sfx_count(&g, "bore") > 0);
}
#[test]
fn dug_straight_down_it_digs_its_way_back_up_and_out() {
    use stompy_sim::digger::ROLL_R;
    let mut g = dig_game(11);
    let o = dg(&g).pos;
    // Two chains of scoops straight down where it stands: a pit deeper than it is tall.
    for _ in 0..2 {
        for _ in 0..4 {
            tap(&mut g, scoop, &input(), 20);
        }
        steps(&mut g, &input(), 60);
    }
    let d = dg(&g).clone();
    assert!(d.pos.y < o.y - 6., "down a pit: {} from {}", d.pos.y, o.y);
    assert!(
        hypot2(d.pos.x - o.x, d.pos.z - o.z) < 3.,
        "straight down, not off sideways"
    );
    assert!(!d.roofed(&g), "open to the sky");
    // Rolling alone can't climb out of it.
    let fw = Input { thr: 1., ..input() };
    steps(&mut g, &fw, 120);
    assert!(dg(&g).pos.y < o.y - 4.);
    // Buckets out, pushing on, the right stick tilted up: it digs up the wall and out.
    let dig = bore(1.);
    let mut out = false;
    for _ in 0..600 {
        update(&mut g, &dig, DT);
        let d = dg(&g);
        let h = g.ter.undug(d.pos.x, d.pos.z);
        if d.pos.y > h + ROLL_R - 1. && hypot2(d.pos.x - o.x, d.pos.z - o.z) > 8. {
            out = true;
            break;
        }
    }
    assert!(out, "out on the surface again");
    assert!(sfx_count(&g, "bore") > 0, "it dug its way");
}

#[test]
fn the_digger_is_slowest_digging_quicker_rolling_and_quickest_in_its_tunnels() {
    // Its top speed over five seconds of the stick full ahead.
    let top = |g: &mut Game, i: &Input| {
        let mut best: f32 = 0.;
        for _ in 0..300 {
            update(g, i, DT);
            best = best.max(dg(g).speed());
        }
        best
    };
    let go = Input { thr: 1., ..input() };
    let dig = Input { energy: true, ..go };
    // Rolling on the surface.
    let mut g = dig_game(12);
    curled(&mut g);
    let surface = top(&mut g, &go);
    // Digging: down into the earth, and boring on level.
    let mut g = dig_game(12);
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.6), 40);
    let digging = top(&mut g, &dig);
    // Rolling through a long straight tunnel of its own, 10 m down, buckets in.
    let mut g = dig_game(12);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 10.;
    let a = v3(d.pos.x, y, d.pos.z);
    g.ter.dig(a, a + d.fwd() * 260., 3.);
    g.digger.as_mut().unwrap().pos = a - v3(0., 0.5, 0.);
    curled(&mut g);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).roofed(&g), "in the tunnel");
    let tunnel = top(&mut g, &go);
    assert!(
        digging < surface && surface < tunnel,
        "digging {digging:.1}, surface {surface:.1}, tunnel {tunnel:.1} m/s"
    );
    assert!(tunnel > surface * 1.4, "the tunnels are much the quickest");
}
#[test]
fn it_rides_its_tubes_round_every_bend_at_speed_and_out_of_the_mouth() {
    let mut g = dig_game(13);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    // Dive, down a way, and bore a winding tunnel.
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.5), 30);
    for k in 0..6 {
        let turn = if k % 2 == 0 { 0.6 } else { -0.6 };
        steps(&mut g, &Input { turn, ..dig }, 60);
    }
    assert_eq!(g.tubes.list.len(), 1, "its path, recorded");
    assert!(g.tubes.list[0].len() > 20);
    // Buckets in: it rolls on along its tunnel, against its walls, and comes to rest at the
    // dead end (rocking a moment from the bump).
    steps(&mut g, &input(), 90);
    assert!(dg(&g).in_tube > 0., "in its tube");
    assert!(dg(&g).speed() < 0.5, "stopped at the dead end");
    g.events.clear();
    // Held back: it turns round. Then full ahead, back the way it came.
    steps(
        &mut g,
        &Input {
            thr: -1.,
            ..input()
        },
        30,
    );
    let go = Input { thr: 1., ..input() };
    let (mut top, mut slow_after_1s) = (0f32, f32::MAX);
    let mut out = false;
    for f in 0..400 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        top = top.max(d.vel.len());
        if (60..150).contains(&f) {
            slow_after_1s = slow_after_1s.min(d.vel.len());
        }
        if d.in_tube <= 0. && !d.roofed(&g) {
            out = true;
            break;
        }
    }
    assert!(top > 30., "flat out through the bends: {top}");
    assert!(
        slow_after_1s > 12.,
        "never caught on a wall: {slow_after_1s}"
    );
    assert!(out, "out of the mouth it went in by");
    assert_eq!(sfx_count(&g, "bore"), 0, "the ride digs nothing");
}

#[test]
fn at_a_junction_the_stick_picks_the_way() {
    let ride = |turn: f32| {
        let mut g = dig_game(14);
        let d = dg(&g).clone();
        let y = g.ter.undug(d.pos.x, d.pos.z) - 12.;
        let o = v3(d.pos.x, y, d.pos.z);
        // A stem 40 m straight ahead (+z), then straight on, or off to the left (+x).
        let stem: Vec<V3> = (0..=20).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
        let on: Vec<V3> = (20..=45).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
        let off: Vec<V3> = (0..=20)
            .map(|k| {
                let a = k as f32 / 20. * 1.2;
                o + v3(0., 0., 40.) + v3((1. - a.cos()) * 34., 0., a.sin() * 34.)
            })
            .collect();
        for path in [&stem, &on, &off] {
            for w in path.windows(2) {
                g.ter.dig(w[0], w[1], 3.);
            }
            g.tubes.list.push(path.clone());
        }
        let dd = g.digger.as_mut().unwrap();
        (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
        steps(
            &mut g,
            &Input {
                thr: 1.,
                turn,
                ..input()
            },
            240,
        );
        dg(&g).pos - o
    };
    let straight = ride(0.);
    assert!(
        straight.x.abs() < 3. && straight.z > 60.,
        "straight on: {straight:?}"
    );
    let left = ride(1.);
    assert!(left.x > 10., "off to the side: {left:?}");
}

#[test]
fn a_tube_through_a_dug_out_cavity_lets_it_go_and_it_rolls_free() {
    // The owner, 2026-11-30: "if you dig out an open space underground, then the pipe becomes an
    // invisible road you roll back and forth around in the pattern you dug it out in".
    let mut g = dig_game(15);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 14.;
    let o = v3(d.pos.x, y, d.pos.z);
    // A tunnel 30 m ahead (+z), then a cavity 32 m across, dug out back and forth: one tube
    // the whole way, zigzagging through the cavity.
    let mut path: Vec<V3> = (0..=15).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    path.extend((1..=16).map(|k| o + v3((k as f32 * 0.6).sin() * 10., 0., 30. + k as f32 * 2.)));
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    for x in -8..=8 {
        let x = x as f32 * 2.;
        g.ter.dig(o + v3(x, 0., 30.), o + v3(x, 0., 64.), 3.5);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
    let go = Input { thr: 1., ..input() };
    // No track: the tunnel's walls guide it, and out in the cavity nothing does. It goes on
    // the way it was going, not round the zigzag its tube took.
    let (mut rode, mut guided_in_cavity, mut widest) = (false, false, 0f32);
    for _ in 0..240 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        let z = d.pos.z - o.z;
        if z < 26. {
            rode |= d.in_tube > 0.;
        }
        if z > 36. && z < 60. {
            guided_in_cavity |= d.in_tube > 0.;
            widest = widest.max((d.pos.x - o.x).abs());
        }
        assert_ne!(d.phase, Phase::Under);
    }
    assert!(rode, "it rolls along the tunnel against its walls");
    assert!(!guided_in_cavity, "nothing guides it in the cavity");
    assert!(widest < 3., "straight on, not round the zigzag: {widest}");
}

#[test]
fn rolling_across_an_old_tube_in_a_dug_out_space_nothing_pulls_it() {
    // The owner, 2026-12-01: "it still feels like it can lock onto an invisible track when you
    // don't want it to". A tube bored straight through, then the ground round it dug out into
    // a hall: rolled across the tube's line at an angle, it goes straight over it.
    let mut g = dig_game(24);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 14.;
    let o = v3(d.pos.x, y, d.pos.z);
    let path: Vec<V3> = (0..=30).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    for x in -10..=10 {
        let x = x as f32 * 2.;
        g.ter.dig(o + v3(x, 0., 4.), o + v3(x, 0., 56.), 3.5);
    }
    let dd = g.digger.as_mut().unwrap();
    let way = v3(1., 0., 1.).norm();
    dd.pos = o + v3(-12., -0.8, 12.);
    dd.heading = way.x.atan2(way.z);
    dd.cam_yaw = dd.heading;
    (dd.ball, dd.vel, dd.roll_w) = (true, way * 12., 12.);
    steps(&mut g, &input(), 10);
    let mut pulled = false;
    let mut worst = 0f32;
    for _ in 0..120 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        pulled |= d.in_tube > 0.;
        let h = v3(d.vel.x, 0., d.vel.z);
        // (until it's well over, before it reaches the hall's far wall)
        if h.len() > 2. && d.pos.x - o.x < 10. {
            worst = worst.max(h.norm().dot(way).clamp(-1., 1.).acos());
        }
    }
    assert!(!pulled, "no tube guided it");
    assert!(worst < 0.1, "straight across: off by {worst} radians");
    assert!(dg(&g).pos.x - o.x > 4., "over the tube's line");
}

#[test]
fn a_mouth_funnels_it_in_from_off_to_the_side_and_it_keeps_its_speed() {
    // The owner, 2026-11-30: "It should feel like a pinball machine where the ball smoothly
    // flys through existing tunnels."
    use stompy_sim::digger::{R, ROLL_R};
    let mut g = dig_game(16);
    let d = dg(&g).clone();
    let o = d.pos;
    // A tunnel's mouth 20 m ahead (+z) on the surface, going down into the ground.
    let mouth = o + v3(0., R - ROLL_R, 20.);
    let path: Vec<V3> = (0..=30)
        .map(|k| mouth + v3(0., -0.42, 1.).norm() * (k as f32 * 2.))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    // Rolling at it fast, 2 m off its line and a little across it.
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o + v3(2.2, 0., 0.);
    dd.heading = -0.06;
    dd.vel = dd.fwd() * 16.;
    (dd.ball, dd.roll_w) = (true, 16.);
    let go = Input { thr: 1., ..input() };
    let (mut caught, mut deepest) = (None, f32::MAX);
    for f in 0..180 {
        let (p0, v0) = (dg(&g).pos, dg(&g).vel.len());
        update(&mut g, &go, DT);
        let d = dg(&g);
        assert!(
            (d.pos - p0).len() < 0.8,
            "never snaps: {} at frame {f}",
            (d.pos - p0).len()
        );
        if d.in_tube > 0. {
            deepest = deepest.min(d.pos.y);
        }
        if caught.is_none() && d.in_tube > 0. {
            caught = Some(f);
            assert!(
                d.vel.len() > v0 * 0.8,
                "keeps its speed: {v0} to {}",
                d.vel.len()
            );
        }
    }
    assert!(caught.is_some(), "in it went");
    assert!(deepest < o.y - 3., "in and down it went: {}", deepest - o.y);
}

/// LT held: spinning up.
fn rev_in(i: Input) -> Input {
    Input { missile: true, ..i }
}
/// A trench across its way 24 m ahead, 8 m deep with steep sides, 16 m wide.
fn trench(g: &mut Game) {
    let d = dg(g).clone();
    let side = v3(d.fwd().z, 0., -d.fwd().x);
    let y = d.pos.y - stompy_sim::digger::ROLL_R;
    for k in 0..8 {
        for w in -6..=6 {
            let p = d.pos + d.fwd() * (24. + k as f32 * 2.) + side * (w as f32 * 2.);
            g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
        }
    }
}

#[test]
fn standing_it_walks_on_planted_feet_and_stops_where_its_let_go() {
    use stompy_sim::digger::WALK_MAX;
    // The owner, 2026-12-01: "Lets try out walking as its own thing".
    let mut g = dig_game(17);
    assert!(!dg(&g).ball && dg(&g).open > 0.9, "it starts on its feet");
    let go = Input { thr: 1., ..input() };
    let (mut steps_n, mut top) = (0, 0f32);
    let mut was = dg(&g).clone();
    for _ in 0..240 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        top = top.max(d.speed());
        steps_n += (d.last == Some(Did::Step)) as i32;
        // Feet never slide: a foot planted last frame and this one hasn't moved.
        for k in 0..2 {
            if was.feet_ok && d.feet_ok && !was.feet[k].lifted && !d.feet[k].lifted {
                assert!(
                    (d.feet[k].pos - was.feet[k].pos).len() < 1e-4,
                    "foot {k} slid"
                );
            }
        }
        was = d.clone();
    }
    assert!(
        top > WALK_MAX - 0.5 && top < WALK_MAX + 0.01,
        "walking pace: {top}"
    );
    assert!(steps_n >= 8, "footfalls: {steps_n}");
    assert!(sfx_count(&g, "step") > 0);
    // Let go: it stops at once and stays put.
    steps(&mut g, &input(), 20);
    assert!(dg(&g).speed() < 0.05);
    let at = dg(&g).pos;
    steps(&mut g, &input(), 120);
    assert!((dg(&g).pos - at).len() < 0.05, "stays put");
    // The stick points where to go, relative to the camera: pointed left, it steps round to
    // face that way and walks off that way.
    let c = dg(&g).cam_yaw;
    let left = v3(c.cos(), 0., -c.sin());
    let mut turned_steps = 0;
    for _ in 0..90 {
        update(
            &mut g,
            &Input {
                turn: 1.,
                ..input()
            },
            DT,
        );
        turned_steps += (dg(&g).last == Some(Did::Step)) as i32;
    }
    assert!(turned_steps >= 2, "steps as it turns: {turned_steps}");
    let went = dg(&g).pos - at;
    assert!(went.dot(left) > 2., "off to the left: {went:?}");
    // A hops it, and it lands on its feet.
    let did = tap(&mut g, a, &input(), 90);
    assert!(did.contains(&Did::Hop));
    assert_eq!(dg(&g).phase, Phase::Rolling);
    assert!(dg(&g).feet_ok && !dg(&g).ball);
}

#[test]
fn standing_it_wont_walk_up_a_wall() {
    let mut g = dig_game(7);
    trench(&mut g);
    let y0 = dg(&g).pos.y;
    // It walks off the edge, lands in the trench, and walks into the far side: a wall.
    steps(&mut g, &Input { thr: 1., ..input() }, 900);
    let d = dg(&g);
    assert!(
        d.pos.y < y0 - 4.,
        "still down in the trench: {} from {y0}",
        d.pos.y
    );
    assert!(!d.ball, "on its feet");
}

#[test]
fn x_curls_it_up_and_stands_it_up_braking_first_at_speed() {
    use stompy_sim::digger::WALK_MAX;
    let mut g = dig_game(18);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 240);
    assert!(dg(&g).speed() > 15.);
    // Stand up at speed: it brakes, still a ball, and stands once it's slow.
    let did = tap(&mut g, x, &input(), 0);
    assert!(did.contains(&Did::Uncurl));
    steps(&mut g, &input(), 5);
    assert!(dg(&g).open < 0.5, "still curled while fast");
    steps(&mut g, &input(), 90);
    assert!(dg(&g).speed() <= WALK_MAX + 1.);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).open > 0.9 && dg(&g).feet_ok, "standing");
    assert!(sfx_count(&g, "curl") >= 2);
}

#[test]
fn lt_spins_it_up_in_place_and_letting_go_launches_it() {
    use stompy_sim::digger::{BOOST, REV_T};
    // Standing, LT held: it curls, stays where it is, and spins up.
    let mut g = dig_game(19);
    let at = dg(&g).pos;
    let h0 = dg(&g).heading;
    let rev = rev_in(Input {
        turn: 0.5,
        ..input()
    });
    steps(&mut g, &rev, (REV_T * 60.) as usize + 10);
    let d = dg(&g).clone();
    assert!(d.ball && d.rev == 1., "spun up all the way: {}", d.rev);
    assert!(hypot2(d.pos.x - at.x, d.pos.z - at.z) < 0.5, "in place");
    assert!(d.roll_w > BOOST, "spinning: {}", d.roll_w);
    assert!(wrap(d.heading - h0).abs() > 0.3, "it aims as it revs");
    assert!(sfx_count(&g, "rev") > 3);
    // Let go: launched, skidding and then gripping away.
    let mut did = vec![];
    let mut skid = false;
    let mut top = 0f32;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        let d = dg(&g);
        did.extend(d.last);
        skid |= d.roll_w > d.vel.dot(d.fwd()) + 5.;
        top = top.max(d.speed());
    }
    assert!(did.contains(&Did::Boost));
    assert!(skid, "it skids before it grips");
    assert!(top > BOOST * 0.85, "away at speed: {top}");
    assert!(sfx_count(&g, "boost") == 1);
    // A blip of LT does nothing; half a spin-up goes slower.
    let mut g = dig_game(19);
    curled(&mut g);
    steps(&mut g, &rev_in(input()), 4);
    let did = tap(&mut g, |_| {}, &input(), 60);
    assert!(!did.contains(&Did::Boost) && dg(&g).speed() < 1.);
    steps(&mut g, &rev_in(input()), (REV_T * 30.) as usize);
    let mut half = 0f32;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        half = half.max(dg(&g).speed());
    }
    assert!(half > 12. && half < top - 5., "half: {half}, full: {top}");
}

#[test]
fn spun_up_in_a_tube_it_shoots_off_like_a_plunger() {
    use stompy_sim::digger::REV_T;
    let mut g = dig_game(14);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 12.;
    let o = v3(d.pos.x, y, d.pos.z);
    let path: Vec<V3> = (0..=40).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).in_tube > 0.);
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    assert!(dg(&g).speed() < 0.5);
    update(&mut g, &input(), DT);
    update(&mut g, &input(), DT);
    let d = dg(&g);
    assert!(
        d.in_tube > 0. && d.vel.len() > 25.,
        "off at once: {}",
        d.vel.len()
    );
}

#[test]
fn launched_at_a_bank_it_never_passes_into_the_ground() {
    use stompy_sim::digger::REV_T;
    let mut g = dig_game(7);
    trench(&mut g);
    curled(&mut g);
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize + 5);
    for f in 0..240 {
        update(&mut g, &input(), DT);
        let d = dg(&g);
        assert!(!g.ter.solid(d.pos), "inside the ground at frame {f}");
    }
}

#[test]
fn the_stick_steers_relative_to_the_camera_and_the_camera_follows() {
    // The owner, 2026-12-01: "Steering". Pulled back from standing still, it turns round and
    // rolls toward the camera rather than backing up.
    let mut g = dig_game(20);
    curled(&mut g);
    let c = dg(&g).cam_yaw;
    let (ahead, left) = (v3(c.sin(), 0., c.cos()), v3(c.cos(), 0., -c.sin()));
    let at = dg(&g).pos;
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 150);
    let d = dg(&g);
    assert!(
        (d.pos - at).dot(ahead) < -5.,
        "rolled back toward the camera"
    );
    assert!(
        d.vel.dot(d.fwd()) > 3.,
        "facing the way it's going, not backing"
    );
    // Rolling fast, pulled back: it brakes before it turns.
    let mut g = dig_game(20);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 180);
    let (h0, v0) = (dg(&g).heading, dg(&g).speed());
    steps(&mut g, &back, 20);
    assert!(dg(&g).speed() < v0 - 3., "brakes");
    assert!(wrap(dg(&g).heading - h0).abs() < 0.3, "before it turns");
    // Pointed left and held, it goes left, and the camera comes round after it, lazily (held,
    // it makes a wide circle).
    let mut g = dig_game(20);
    curled(&mut g);
    let at = dg(&g).pos;
    steps(
        &mut g,
        &Input {
            turn: 1.,
            ..input()
        },
        120,
    );
    let d = dg(&g);
    assert!((d.pos - at).dot(left) > 10., "went left");
    assert!(
        wrap(d.cam_yaw - c) > 0.6 && wrap(d.cam_yaw - c) < 2.,
        "the camera swings round after it: {}",
        d.cam_yaw
    );
    // Swung round with the right stick, the camera holds there; then up on the stick walks it
    // off the way the camera now looks.
    let mut g = dig_game(20);
    let c0 = dg(&g).cam_yaw;
    steps(
        &mut g,
        &Input {
            twist: 1.,
            ..input()
        },
        20,
    );
    let c1 = dg(&g).cam_yaw;
    assert!(wrap(c1 - c0).abs() > 0.5);
    steps(&mut g, &input(), 90);
    assert!((wrap(dg(&g).cam_yaw - c1)).abs() < 0.01, "holds");
    let at = dg(&g).pos;
    steps(&mut g, &Input { thr: 1., ..input() }, 120);
    let went = dg(&g).pos - at;
    assert!(
        wrap(went.x.atan2(went.z) - c1).abs() < 0.3,
        "off the way the camera looks"
    );
}

/// A tube `path` dug out underground, the digger curled on it at the start, going `speed`
/// along it.
fn on_tube(g: &mut Game, path: Vec<V3>, speed: f32) {
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    let t = (path[1] - path[0]).norm();
    let start = path[0] + t * 2.;
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    dd.pos = start - v3(0., 0.8, 0.);
    dd.heading = t.x.atan2(t.z);
    dd.cam_yaw = dd.heading;
    (dd.ball, dd.vel, dd.roll_w) = (true, t * speed, speed);
}
/// Underground, 12 m down, below where the digger is: a straight stem 30 m ahead (+z) and then
/// a bend to its right (toward -x) round a circle `r` across, `turn` radians of it.
fn bend_path(g: &Game, r: f32, turn: f32) -> Vec<V3> {
    let d = dg(g);
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 12., d.pos.z);
    let mut path: Vec<V3> = (0..15).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    let n = (r * turn / 2.).ceil() as usize;
    path.extend((0..=n).map(|k| {
        let a = k as f32 / n as f32 * turn;
        o + v3(-(1. - a.cos()) * r, 0., 30. + a.sin() * r)
    }));
    path
}

#[test]
fn in_a_tube_it_swings_on_the_wall_like_a_half_pipe() {
    // The owner, 2026-12-01, picked the half-pipe for the tunnels.
    let mut g = dig_game(21);
    let path = bend_path(&g, 40., 0.1);
    on_tube(&mut g, path, 0.);
    steps(&mut g, &input(), 20);
    assert!(dg(&g).in_tube > 0.);
    // Leaning left (the stick), it rides up its left wall and holds there.
    steps(
        &mut g,
        &Input {
            turn: 1.,
            ..input()
        },
        150,
    );
    let b = dg(&g).bank;
    assert!(b > 0.5 && b < 1.3, "up the left wall: {b}");
    // Let go, it swings back down and settles at the bottom.
    let mut most = 0f32;
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        most = most.min(dg(&g).bank);
    }
    assert!(most < -0.05, "swings past the bottom: {most}");
    assert!(dg(&g).bank.abs() < 0.1, "and settles: {}", dg(&g).bank);
}

#[test]
fn a_bend_at_speed_flings_it_up_the_outside_wall_and_carving_it_gains() {
    // Through a bend to the right at speed, it rides up the outside (left) wall.
    let ride = |lean: f32| {
        let mut g = dig_game(22);
        let path = bend_path(&g, 30., 1.4);
        let n = path.len();
        on_tube(&mut g, path, 26.);
        // Coasting, so the stick's push doesn't hide what the bend does.
        let i = Input {
            turn: lean,
            ..input()
        };
        let (mut most, mut carved) = (0f32, 0f32);
        for _ in 0..150 {
            update(&mut g, &i, DT);
            most = most.max(dg(&g).bank);
            carved = carved.max(dg(&g).carve);
            // Out of the bend, near the tube's end: how fast now.
            if dg(&g).tube_at.is_none_or(|a| a.seg + 3 >= n) {
                break;
            }
        }
        (most, carved, dg(&g).vel.len())
    };
    let (up, _, free) = ride(0.);
    assert!(up > 0.5, "flung up the outside wall: {up}");
    // Leaning into the outside wall carves the bend and comes out quicker than leaning against
    // it, which scrubs.
    let (_, carved, with) = ride(1.);
    let (_, _, against) = ride(-1.);
    assert!(carved > 0.3, "carving: {carved}");
    assert!(
        with > free && free > against && with > against + 3.,
        "with {with:.1}, free {free:.1}, against {against:.1} m/s"
    );
}

#[test]
fn speed_is_heard_and_felt() {
    let mut g = dig_game(23);
    curled(&mut g);
    g.events.clear();
    steps(&mut g, &Input { thr: 1., ..input() }, 240);
    assert!(sfx_count(&g, "roll") > 10, "the rush of rolling");
    let path = bend_path(&g, 40., 0.5);
    on_tube(&mut g, path, 30.);
    g.events.clear();
    steps(&mut g, &Input { thr: 1., ..input() }, 60);
    assert!(sfx_count(&g, "roll") > 8, "the whoosh in a tube");
}

/// Curled, up in the air `h` m over where it is, going `speed` ahead.
fn airborne(g: &mut Game, h: f32, speed: f32) {
    curled(g);
    let dd = g.digger.as_mut().unwrap();
    dd.pos.y += h;
    dd.vel = dd.fwd() * speed;
    dd.phase = Phase::Air;
}

#[test]
fn the_gyro_spins_up_on_the_move_steers_stiffer_and_dumps_into_speed() {
    use stompy_sim::digger::REV_T;
    // Rolling, LT held: it doesn't brake, its middle spins up.
    let run = |gyro: bool| {
        let mut g = dig_game(25);
        curled(&mut g);
        steps(&mut g, &Input { thr: 1., ..input() }, 150);
        let v0 = dg(&g).speed();
        let i = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        steps(&mut g, &i, (REV_T * 60.) as usize + 5);
        let v1 = dg(&g).speed();
        // Steering hard left for half a second.
        let h0 = dg(&g).heading;
        steps(
            &mut g,
            &Input {
                turn: 1.,
                missile: gyro,
                ..input()
            },
            30,
        );
        let turned = wrap(dg(&g).heading - h0).abs();
        (g, v0, v1, turned)
    };
    let (mut g, v0, v1, turned_gyro) = run(true);
    let (_, _, _, turned_free) = run(false);
    assert!(
        dg(&g).rev == 1. && v1 > v0 * 0.9,
        "spun up on the move: {v0} to {v1}"
    );
    assert!(
        turned_gyro < turned_free * 0.8,
        "stiffer: {turned_gyro} vs {turned_free}"
    );
    // Let go: the spin dumps into speed on top of what it had.
    let before = dg(&g).speed();
    let mut did = vec![];
    let mut top = 0f32;
    for _ in 0..40 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        did.extend(dg(&g).last);
        top = top.max(dg(&g).speed());
    }
    assert!(did.contains(&Did::Boost));
    assert!(top > before + 8., "a burst: {before} to {top}");
}

#[test]
fn in_the_air_it_flips_and_a_clean_landing_gains_speed_a_wipe_loses_it() {
    use std::f32::consts::TAU;
    // Flipped forward one whole turn and let go in time: a clean landing, quicker.
    let flip = |until: f32| {
        let mut g = dig_game(26);
        airborne(&mut g, 25., 14.);
        let mut did = vec![];
        let mut holding = true;
        for _ in 0..240 {
            if holding && dg(&g).tumble[0] >= until {
                holding = false;
            }
            let i = Input {
                thr: if holding { 1. } else { 0. },
                ..input()
            };
            let v = dg(&g).speed();
            update(&mut g, &i, DT);
            let d = dg(&g);
            if let Some(x) = d.last {
                did.push((x, v, d.speed()));
            }
            if d.phase == Phase::Rolling && !did.is_empty() {
                break;
            }
        }
        did
    };
    let clean = flip(TAU - 0.75);
    let (x, v, after) = clean[0];
    assert_eq!(x, Did::Trick(1), "{clean:?}");
    assert!(after > v + 3., "quicker: {v} to {after}");
    // Let go half way round: it comes down wrong, and slower.
    let wipe = flip(TAU * 0.5 - 0.75);
    let (x, v, after) = wipe[0];
    assert_eq!(x, Did::Wipe, "{wipe:?}");
    assert!(after < v * 0.7, "slower: {v} to {after}");
}

#[test]
fn in_the_air_the_gyro_dumps_into_one_dash_and_b_slams_it_down() {
    use stompy_sim::digger::REV_T;
    let mut g = dig_game(27);
    airborne(&mut g, 40., 8.);
    // Spun up in the air, let go with the stick pointed left: a dash that way.
    let c = dg(&g).cam_yaw;
    let left = v3(c.cos(), 0., -c.sin());
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    let v0 = dg(&g).vel;
    let did = tap(&mut g, |i| i.turn = 1., &input(), 0);
    assert!(did.contains(&Did::Dash), "{did:?}");
    assert!((dg(&g).vel - v0).dot(left) > 10., "dashed left");
    // Only once a jump.
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    let did = tap(&mut g, |_| {}, &input(), 0);
    assert!(!did.contains(&Did::Dash));
    // B: slammed down, landing with a thunk.
    let did = tap(&mut g, b, &input(), 0);
    assert!(did.is_empty() && dg(&g).vel.y < -25.);
    let mut did = vec![];
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
    }
    assert!(did.contains(&Did::Slam), "{did:?}");
    assert!(sfx_count(&g, "pop") > 0);
    // With the buckets out, a slam digs it straight in.
    let mut g = dig_game(27);
    airborne(&mut g, 20., 6.);
    let dig = Input {
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dig, 120);
    assert_eq!(dg(&g).phase, Phase::Under, "slammed in, digging");
}

#[test]
fn on_the_gyro_it_rides_a_wall_and_a_kicks_it_off() {
    // A trench 8 m deep and 14 m wide running ahead (+z), with steep sides.
    let ride = |gyro: bool, kick: bool| {
        let mut g = dig_game(28);
        let d = dg(&g).clone();
        let y = d.pos.y - stompy_sim::digger::ROLL_R;
        for k in 0..45 {
            for w in -2..=2 {
                let p = d.pos + v3(w as f32 * 2., 0., k as f32 * 2.);
                g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
            }
        }
        // On the trench floor, rolling fast, angled at its left (+x) wall, LT held.
        let dd = g.digger.as_mut().unwrap();
        dd.pos = d.pos + v3(0., -6., 4.);
        (dd.ball, dd.heading, dd.cam_yaw) = (true, 0.4, 0.4);
        dd.vel = dd.fwd() * 22.;
        dd.roll_w = 22.;
        if gyro {
            dd.rev = 1.;
        }
        steps(
            &mut g,
            &Input {
                missile: gyro,
                ..input()
            },
            10,
        );
        // (down on the trench floor first)
        while dg(&g).phase != Phase::Rolling {
            update(
                &mut g,
                &Input {
                    missile: gyro,
                    ..input()
                },
                DT,
            );
        }
        let floor = dg(&g).pos.y;
        let i = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        let (mut high, mut on_wall) = (0f32, 0);
        let mut kicked = None;
        for _ in 0..150 {
            let v0 = dg(&g).vel;
            let a = kick && on_wall == 6 && dg(&g).wall.is_some();
            let n = dg(&g).wall;
            update(&mut g, &Input { jets: a, ..i }, DT);
            high = high.max(dg(&g).pos.y - floor);
            on_wall += dg(&g).wall.is_some() as i32;
            if a {
                kicked = Some((dg(&g).last, (dg(&g).vel - v0).dot(n.unwrap()), dg(&g).phase));
                break;
            }
        }
        (high, on_wall, kicked)
    };
    let (high_free, wall_free, _) = ride(false, false);
    let (high, on_wall, _) = ride(true, false);
    assert!(on_wall > 5, "rides the wall on the gyro: {on_wall} frames");
    assert!(
        high > 3. && high > high_free + 1.,
        "up the wall: {high} vs {high_free}"
    );
    assert_eq!(wall_free, 0, "not without it");
    // A kicks it off the wall.
    let (_, _, kicked) = ride(true, true);
    let (did, away, phase) = kicked.expect("on the wall");
    assert_eq!(did, Some(Did::WallJump));
    assert!(away > 6. && phase == Phase::Air, "off it: {away}");
}

#[test]
fn a_tunnels_mouth_flings_it_into_the_air() {
    // A tube coming up out of the ground at 30 degrees, the digger rolling up it fast.
    let mut g = dig_game(29);
    let d = dg(&g).clone();
    let top = g.ter.undug(d.pos.x, d.pos.z + 40.);
    let up = v3(0., 0.5, 0.866);
    let end = v3(d.pos.x, top + 0.8, d.pos.z + 40.);
    let path: Vec<V3> = (0..=20).rev().map(|k| end - up * (k as f32 * 2.)).collect();
    on_tube(&mut g, path, 28.);
    let mut did = vec![];
    let mut most = 0f32;
    for _ in 0..150 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        did.extend(d.last);
        most = most.max(d.pos.y - g.ter.height(d.pos.x, d.pos.z));
    }
    assert!(did.contains(&Did::Kick), "{did:?}");
    assert!(most > 8., "airborne: {most} m up");
}

/// A demigod standing still `ahead` m in front of the digger, on `team` (1 the enemy's).
fn stood(g: &mut Game, ahead: f32, team: u8) -> MechId {
    let d = dg(g).clone();
    let at = d.pos + d.fwd() * ahead;
    let id = new_mech(g, Ch::Kestrel, team, at.x, at.z, 0.).unwrap();
    g.mechs[id].ai.still = true;
    steps(g, &input(), 20);
    id
}
/// The digger curled and rolling straight at what's ahead at `speed`.
fn rolling_at(g: &mut Game, speed: f32) {
    curled(g);
    let dd = g.digger.as_mut().unwrap();
    dd.cam_yaw = dd.heading;
    dd.vel = dd.fwd() * speed;
    dd.roll_w = speed;
}

#[test]
fn rammed_fast_a_demigod_goes_down_slower_it_is_shoved_and_the_digger_bounces_off() {
    // The owner, 2026-12-01: momentum hits, "a natural fit".
    struct Ram {
        did: Vec<Did>,
        down: bool,
        shoved: f32,
        /// How near the ball's middle came to the demigod's, and whether it ended past it.
        near: f32,
        past: bool,
        g: Game,
    }
    let ram = |speed: f32, team: u8, thr: f32| {
        let mut g = dig_game(30);
        let f = stood(&mut g, 16., team);
        rolling_at(&mut g, speed);
        let (mut did, mut down, mut shoved, mut near) = (vec![], false, 0f32, f32::MAX);
        for _ in 0..90 {
            update(&mut g, &Input { thr, ..input() }, DT);
            did.extend(dg(&g).last);
            down |= g.mechs[f].down.is_some();
            let p = g.mechs[f].push;
            shoved = shoved.max(hypot2(p[0], p[1]));
            let (m, d) = (&g.mechs[f], dg(&g));
            near = near.min(hypot2(m.x - d.pos.x, m.z - d.pos.z));
        }
        let (m, d) = (&g.mechs[f], dg(&g));
        let past = (m.pos() - d.pos).dot(d.fwd()) < 0.;
        Ram {
            did,
            down,
            shoved,
            near,
            past,
            g,
        }
    };
    // At a launch's speed: down it goes; the digger bounces off with a boom.
    let r = ram(28., 1, 1.);
    assert!(r.did.contains(&Did::Ram(true)), "{:?}", r.did);
    assert!(r.down, "knocked down");
    assert!(sfx_count(&r.g, "ram") > 0);
    // Slower: shoved and staggered, not down.
    let r = ram(15., 1, 1.);
    assert!(r.did.contains(&Did::Ram(false)), "{:?}", r.did);
    assert!(!r.down && r.shoved > 1., "shoved: {}", r.shoved);
    // A friend: nothing happens to it.
    let r = ram(28., 0, 1.);
    assert!(!r.down && r.shoved < 0.1, "a friend is left alone");
    // Coasting slowly into one: it reaches it, is just stopped, and doesn't pass through.
    let r = ram(9.9, 1, 0.);
    assert!(!r.did.iter().any(|x| matches!(x, Did::Ram(_))) && !r.down);
    assert!(r.near < 6., "it got there: {}", r.near);
    assert!(!r.past, "it doesn't roll through it");
}

#[test]
fn a_slam_beside_a_demigod_digs_a_pit_and_down_it_goes() {
    let mut g = dig_game(31);
    // (4.8 m off: beside it, just clear of it; landing on it is a ram)
    let f = stood(&mut g, 4.8, 1);
    // Up beside it, and slammed down.
    let dd = g.digger.as_mut().unwrap();
    dd.ball = true;
    dd.pos.y += 25.;
    dd.vel = V3::ZERO;
    dd.phase = Phase::Air;
    steps(&mut g, &input(), 10);
    tap(&mut g, b, &input(), 0);
    let (mut did, mut down) = (vec![], false);
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
        down |= g.mechs[f].down.is_some();
    }
    assert!(did.contains(&Did::Slam), "{did:?}");
    assert!(
        !did.iter().any(|x| matches!(x, Did::Ram(_))),
        "not a ram: the pit"
    );
    assert!(down, "the ground gave way under it");
    // Slammed down right onto one: down it goes, from the blow.
    let mut g = dig_game(31);
    let f = stood(&mut g, 1., 1);
    let dd = g.digger.as_mut().unwrap();
    (dd.ball, dd.vel, dd.phase) = (true, V3::ZERO, Phase::Air);
    dd.pos.y += 25.;
    steps(&mut g, &input(), 10);
    let mut did = tap(&mut g, b, &input(), 0);
    let mut down = false;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
        down |= g.mechs[f].down.is_some();
    }
    assert!(did.contains(&Did::Ram(true)) && down, "{did:?}");
}

// --- the ore loop's first slice: tiny robots gather the ore the digger cuts (07-crowd.md) ---

use stompy_sim::crowd::{self, Job};

/// A pit `d` m from the camp along +x, open to the sky, with a face of ore on its floor.
fn ore_pit(g: &mut Game, d: f32) -> V3 {
    let camp = g.crowd.camps[0].pos;
    let at = camp + v3(d, 0., 0.);
    let top = g.ter.height(at.x, at.z);
    g.ter
        .dig(v3(at.x, top + 1., at.z), v3(at.x, top - 3., at.z), 4.);
    let floor = v3(at.x, g.ter.height(at.x, at.z), at.z);
    crowd::reveal(g, floor);
    floor
}
/// A tunnel from a mouth `mouth` m from the camp (along +x) down to 14 m under it and on 20 m
/// level: its path recorded as a tube, dug out. Returns its far end's floor.
fn ore_tunnel(g: &mut Game, mouth: f32, z: f32) -> V3 {
    use stompy_sim::digger::R;
    let camp = g.crowd.camps[0].pos;
    let m = camp + v3(mouth, 0., z);
    let top = v3(m.x, g.ter.height(m.x, m.z) + 3., m.z);
    let mut path: Vec<V3> = (0..=10)
        .map(|k| top + v3(k as f32 * 1.6, -(k as f32) * 1.4, 0.))
        .collect();
    let low = *path.last().unwrap();
    path.extend((1..=10).map(|k| low + v3(k as f32 * 2., 0., 0.)));
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], R);
    }
    let end = *path.last().unwrap() - v3(0., R - 0.1, 0.);
    g.tubes.list.push(path);
    end
}

#[test]
fn tiny_robots_carry_ore_home_from_a_pit_open_to_the_sky() {
    let mut g = dig_game(40);
    assert_eq!(
        g.crowd.bots.len(),
        crowd::START,
        "a camp of them where the digger starts"
    );
    ore_pit(&mut g, 20.);
    steps(&mut g, &input(), 60 * 60);
    let c = &g.crowd.camps[0];
    assert!(c.ore >= 6, "brought home: {}", c.ore);
    let carrying = g.crowd.bots.iter().filter(|b| b.carry).count() as u32;
    assert_eq!(
        c.ore + carrying + g.crowd.spots[0].left,
        crowd::SPOT_ORE,
        "every piece counted"
    );
    assert!(sfx_count(&g, "mined") > 0);
}

#[test]
fn ore_underground_is_reached_only_through_the_diggers_tunnels() {
    // Sealed in the ground, with no tunnel to it: nobody goes.
    let mut g = dig_game(41);
    let camp = g.crowd.camps[0].pos;
    let deep = camp + v3(30., g.ter.height(camp.x + 30., camp.z) - camp.y - 14., 0.);
    crowd::reveal(&mut g, deep);
    steps(&mut g, &input(), 60 * 20);
    assert_eq!(g.crowd.camps[0].ore, 0);
    assert!(
        g.crowd.bots.iter().all(|b| b.job == Job::Idle),
        "nobody can get there"
    );
    // A tunnel to it: they go in by its mouth, along it, and bring the ore home.
    let mut g = dig_game(41);
    let end = ore_tunnel(&mut g, 8., 0.);
    crowd::reveal(&mut g, end);
    let mut went_in = false;
    for _ in 0..60 * 90 {
        update(&mut g, &input(), DT);
        went_in |= g
            .crowd
            .bots
            .iter()
            .any(|b| g.ter.height(b.pos.x, b.pos.z) > b.pos.y + 3.);
    }
    assert!(went_in, "they walk through the tunnel, under the ground");
    assert!(
        g.crowd.camps[0].ore >= 2,
        "brought home: {}",
        g.crowd.camps[0].ore
    );
}

#[test]
fn a_tunnel_with_its_mouth_near_the_camp_is_the_short_way() {
    let mut g = dig_game(42);
    // Two tunnels to the same place: one opens 8 m from the camp, one 70 m off.
    let end = ore_tunnel(&mut g, 8., 0.);
    let camp = g.crowd.camps[0].pos;
    // The far one comes in from the other side to the same end.
    use stompy_sim::digger::R;
    let far_mouth = v3(end.x + 50., g.ter.height(end.x + 50., end.z) + 3., end.z);
    let far_end = end + v3(0., R - 0.1, 0.);
    let n = 20;
    let path: Vec<V3> = (0..=n)
        .map(|k| far_mouth + (far_end - far_mouth) * (k as f32 / n as f32))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], R);
    }
    g.tubes.list.push(path);
    crowd::reveal(&mut g, end);
    let r = crowd::route(&g, camp, end).expect("a way there");
    let first = r[0].at;
    // (near its mouth the tunnel's shallow enough to be open to the sky: they walk in along
    // that trench and go under a little way along it)
    assert!(
        hypot2(first.x - camp.x, first.z - camp.z) < 25.,
        "in by the near tunnel, not the one 70 m off: {first:?}"
    );
    let far_way: f32 = r.windows(2).map(|w| (w[1].at - w[0].at).len()).sum::<f32>()
        + hypot2(first.x - camp.x, first.z - camp.z);
    assert!(far_way < 70., "the short way: {far_way} m");
}

#[test]
fn ore_home_grows_the_camp() {
    let mut g = dig_game(43);
    g.crowd.camps[0].ore = 2 * crowd::GROW;
    steps(&mut g, &input(), 10);
    assert_eq!(g.crowd.bots.len(), crowd::START + 2);
    assert_eq!(sfx_count(&g, "grow"), 2);
}

#[test]
fn the_digger_rolling_fast_flattens_tiny_robots_and_slow_nudges_them_aside() {
    let run = |speed: f32| {
        let mut g = dig_game(44);
        g.crowd.bots.truncate(1);
        rolling_at(&mut g, speed);
        // One stood in its way, 10 m ahead.
        let d = dg(&g).clone();
        let at = d.pos + d.fwd() * 10.;
        let bt = &mut g.crowd.bots[0];
        bt.pos = v3(at.x, g.ter.height(at.x, at.z), at.z);
        bt.think = 99.;
        steps(&mut g, &input(), 90);
        g
    };
    let g = run(16.);
    assert_eq!(g.crowd.bots[0].job, Job::Flat);
    assert_eq!(g.crowd.flattened, 1);
    assert!(sfx_count(&g, "squish") > 0);
    let g = run(4.);
    assert_ne!(g.crowd.bots[0].job, Job::Flat, "slow, nudged aside");
    assert_eq!(g.crowd.flattened, 0);
}

#[test]
fn boring_into_ore_cuts_a_face_the_robots_can_mine() {
    let mut g = dig_game(45);
    // Ore somewhere under the camp's ground, 10 to 30 m down.
    let ore = ore_near_start(&g);
    // Boring at it from 8 m off.
    let dd = g.digger.as_mut().unwrap();
    dd.heading = 0.;
    dd.pos = ore - v3(0., 0., 8.);
    (dd.ball, dd.phase, dd.dig) = (true, Phase::Under, true);
    steps(
        &mut g,
        &Input {
            thr: 1.,
            energy: true,
            ..input()
        },
        90,
    );
    assert!(!g.crowd.spots.is_empty(), "a face of ore, cut");
}

/// Ore somewhere 10 to 30 m down near where the digger starts.
fn ore_near_start(g: &Game) -> V3 {
    let start = dg(g).pos;
    for i in 0..40 {
        for k in 0..40 {
            let (x, z) = (start.x + i as f32 * 4. - 80., start.z + k as f32 * 4. - 80.);
            let top = g.ter.undug(x, z);
            for d in [12., 16., 20., 24., 28.] {
                let p = v3(x, top - d, z);
                if g.ter.material(p) == stompy_sim::ground::Mat::Ore {
                    return p;
                }
            }
        }
    }
    panic!("no ore near the start");
}

#[test]
fn the_digger_senses_ore_near_it_and_pings() {
    // Held still at `at` a few seconds: the pings, and what it sensed.
    let held = |g: &mut Game, at: V3| {
        let dd = g.digger.as_mut().unwrap();
        (dd.pos, dd.phase, dd.vel) = (at, Phase::Air, V3::ZERO);
        g.events.clear();
        for _ in 0..180 {
            update(g, &input(), DT);
            let dd = g.digger.as_mut().unwrap();
            (dd.pos, dd.vel) = (at, V3::ZERO);
        }
        (sfx_count(g, "ping"), dg(g).ore_near)
    };
    let mut g = dig_game(46);
    let ore = ore_near_start(&g);
    let at = ore + v3(0., 0., 5.);
    let (near, sensed) = held(&mut g, at);
    let sensed = sensed.expect("it senses the ore");
    assert!(
        (sensed - at).len() <= 6.,
        "the nearest, {}",
        (sensed - at).len()
    );
    assert!(near >= 5, "pinging quickly: {near} in 3 s");
    // High over the ground, nothing within reach: silence.
    let top = g.ter.height(ore.x, ore.z);
    let (none, sensed) = held(&mut g, v3(ore.x, top + 15., ore.z));
    assert!(
        sensed.is_none() && none == 0,
        "nothing near, nothing sensed"
    );
}

#[test]
fn idle_tiny_robots_cheer_their_demigod_when_it_comes_near() {
    let mut g = dig_game(47);
    // The digger rolled up to the camp.
    let camp = g.crowd.camps[0].pos;
    let dd = g.digger.as_mut().unwrap();
    dd.pos = camp + v3(10., 3., 0.);
    g.events.clear();
    steps(&mut g, &input(), 30);
    let near: Vec<_> = g
        .crowd
        .bots
        .iter()
        .filter(|b| hypot2(b.pos.x - camp.x - 10., b.pos.z - camp.z) < 20.)
        .collect();
    assert!(
        !near.is_empty() && near.iter().all(|b| b.cheer > 0.),
        "cheering"
    );
    let d = dg(&g).pos;
    for b in near {
        let to = (d.x - b.pos.x).atan2(d.z - b.pos.z);
        assert!(wrap(b.heading - to).abs() < 0.1, "facing it");
    }
    assert!(sfx_count(&g, "chirp") > 0);
}

#[test]
fn a_demigods_foot_flattens_tiny_robots_its_own_an_honour() {
    let stomp = |team: u8| {
        let mut g = dig_game(48);
        g.crowd.bots.truncate(1);
        let camp = g.crowd.camps[0].pos;
        let m = new_mech(&mut g, Ch::Kestrel, team, camp.x + 30., camp.z, 0.).unwrap();
        g.mechs[m].ai.still = true;
        steps(&mut g, &input(), 5);
        // One stood right under its planted foot.
        let f = g.mechs[m].feet[0].pos;
        let bt = &mut g.crowd.bots[0];
        (bt.pos, bt.think) = (f, 99.);
        steps(&mut g, &input(), 2);
        g
    };
    let g = stomp(1);
    assert_eq!(g.crowd.bots[0].job, Job::Flat);
    assert_eq!((g.crowd.stomped, g.crowd.honoured), (1, 0));
    let g = stomp(0);
    assert_eq!(
        (g.crowd.stomped, g.crowd.honoured),
        (0, 1),
        "its own: an honour"
    );
}

#[test]
fn a_burn_lies_on_the_ground_even_from_a_death_in_the_air() {
    // Bug 4: a mech that exploded jumping left its burn floating in the air.
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Kestrel, 0., 40., PI);
    g.mechs[e].y += 12.;
    g.mechs[e].air = true;
    let c = center_of(&g.mechs[e]);
    damage(&mut g, e, c, 500., Some(PLAYER), false, false);
    steps(&mut g, &input(), 400);
    assert!(!g.scorch.is_empty(), "it left a burn");
    for s in &g.scorch {
        let h = g.ter.height(s.x, s.z);
        assert!((s.y - h).abs() < 0.05, "on the ground: {} over {h}", s.y);
    }
    // And a crater dug under a burn takes the burn with it.
    let mut g = grid_game(3);
    let (x, z) = (g.p().x + 40., g.p().z);
    stompy_sim::effects::scorch(&mut g, x, z, 4.);
    assert_eq!(g.scorch.len(), 1);
    let y = g.ter.height(x, z);
    stompy_sim::dig::crater(&mut g, v3(x, y, z), 6.);
    assert!(g.scorch.is_empty(), "gone with its ground");
}
#[test]
fn back_through_a_winding_rising_and_falling_tunnel_it_never_catches() {
    // The owner, 2026-12-01: "How can we smooth out the movement in the tunnels? It still
    // catches a bit in a way that ruins the momentum". A tunnel bored winding left and right and
    // down, up and level, then ridden back through: its speed never drops by more than 0.6 m/s in
    // a frame (before, it caught 4 times, losing 9.5 m/s in all).
    for gyro in [false, true] {
        let mut g = dig_game(13);
        let dig = Input {
            thr: 1.,
            energy: true,
            ..input()
        };
        tap(&mut g, b, &dig, 30);
        for k in 0..8 {
            let turn = if k % 2 == 0 { 0.7 } else { -0.7 };
            let pitch = [-0.6, 0.5, 0.][k % 3];
            steps(&mut g, &Input { turn, pitch, ..dig }, 50);
        }
        steps(&mut g, &input(), 120);
        // Facing back down it, toward its mouth, and off.
        let pts = g.tubes.list[0].clone();
        let back = pts[pts.len() - 4] - pts[pts.len() - 1];
        let dd = g.digger.as_mut().unwrap();
        dd.heading = back.x.atan2(back.z);
        dd.cam_yaw = dd.heading;
        steps(&mut g, &Input { thr: 1., ..input() }, 40);
        let go = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        let (mut prev, mut top, mut frames) = (dg(&g).vel.len(), 0f32, 0);
        for f in 0..400 {
            update(&mut g, &go, DT);
            let d = dg(&g);
            let v = d.vel.len();
            if !d.roofed(&g) && d.in_tube <= 0. {
                break;
            }
            // (in the tunnel: out at its mouth is the dive's rough crater)
            if d.roofed(&g) {
                assert!(
                    v > prev - 0.6,
                    "caught at frame {f}: {prev} to {v} (gyro {gyro})"
                );
            }
            (prev, top, frames) = (v, top.max(v), frames + 1);
        }
        assert!(
            frames > 100 && top > 20.,
            "rode it: {frames} frames, {top} m/s"
        );
    }
}

#[test]
fn without_the_gyro_it_tumbles_and_on_it_it_stays_upright_and_leans_into_curves() {
    // The owner, 2026-12-01: "the digger rolling and tumbling when the gyro isn't engaged and
    // when it is it rolls upright or banks along curves".
    let hit = |gyro: bool| {
        let mut g = dig_game(7);
        trench(&mut g);
        curled(&mut g);
        // Fast at the trench's far bank: a hard hit.
        let dd = g.digger.as_mut().unwrap();
        dd.vel = dd.fwd() * 22.;
        dd.roll_w = 22.;
        dd.rev = if gyro { 1. } else { 0. };
        let mut most = 0f32;
        for _ in 0..150 {
            update(
                &mut g,
                &Input {
                    missile: gyro,
                    ..input()
                },
                DT,
            );
            let w = dg(&g).wobble;
            most = most.max(w[0].abs().max(w[1].abs()));
        }
        most
    };
    let (free, held) = (hit(false), hit(true));
    assert!(free > 0.1, "a free ball is knocked wobbling: {free}");
    assert!(
        held < free * 0.3,
        "the gyro holds it upright: {held} vs {free}"
    );
    // Rolling fast round a curve on the gyro, it leans into it; without, it doesn't.
    let curve = |gyro: bool| {
        let mut g = dig_game(32);
        curled(&mut g);
        steps(&mut g, &Input { thr: 1., ..input() }, 150);
        let mut lean = 0f32;
        for _ in 0..60 {
            update(
                &mut g,
                &Input {
                    thr: 1.,
                    turn: 0.6,
                    missile: gyro,
                    ..input()
                },
                DT,
            );
            lean = lean.max(dg(&g).lean.abs());
        }
        lean
    };
    assert!(curve(true) > 0.1, "leans into it: {}", curve(true));
    assert!(curve(false) < 0.01);
}

// --- Cities and their cranes (docs/specs/10-city.md) -------------------------------------------
use stompy_sim::city::{self, REACH};

fn city_game(seed: u32) -> Game {
    let mut g = flat_game(Ch::Kestrel, seed);
    city_mode(&mut g);
    g.events.clear();
    g
}
fn press(f: impl Fn(&mut Input)) -> Input {
    let mut i = input();
    f(&mut i);
    i
}
fn crane(g: &Game) -> &city::Crane {
    &g.cities[g.god.unwrap()].crane
}
/// The hook brought down onto boulder `b` and A pressed.
fn hook_onto(g: &mut Game, b: usize) {
    let at = g.boulders[b].pos;
    let r = g.boulders[b].r(city::ore_in(g, b));
    let c = g.god.unwrap();
    let cr = &mut g.cities[c].crane;
    cr.trolley = v3(at.x, cr.top().y, at.z);
    cr.hook = at + v3(0., r + 0.5, 0.);
    (cr.cable, cr.tv, cr.hv) = (cr.trolley.y - cr.hook.y, V3::ZERO, V3::ZERO);
    update(g, &press(|i| i.jets = true), DT);
    update(g, &input(), DT);
}
fn reachable_boulder(g: &Game) -> usize {
    let base = crane(g).base;
    (0..g.boulders.len())
        .find(|&b| {
            let d = hypot2(g.boulders[b].pos.x - base.x, g.boulders[b].pos.z - base.z);
            d < REACH - 2. && d > city::NEAR + 2.
        })
        .expect("a boulder under the jib")
}

#[test]
fn a_city_game_starts_up_at_your_first_crane() {
    let g = city_game(3);
    assert_eq!(g.god, Some(0));
    assert_eq!(g.cities.len(), 3);
    let mine = g.cities.iter().filter(|c| c.team == g.p().team).count();
    assert_eq!(mine, 2, "two of yours and a rival");
    assert_eq!(
        g.cities[0].kind,
        g.p().key(),
        "your first city makes what you picked"
    );
    assert!(g.crowd.camps.len() == 3 && !g.boulders.is_empty());
}

#[test]
fn the_trolley_runs_with_momentum_and_stays_under_the_jib() {
    let mut g = city_game(5);
    let top = crane(&g).top();
    // Full stick for long enough to hit the end stop.
    for _ in 0..600 {
        update(&mut g, &press(|i| i.thr = 1.), DT);
        let t = crane(&g).trolley;
        let d = hypot2(t.x - top.x, t.z - top.z);
        assert!((city::NEAR - 1e-3..=REACH + 1e-3).contains(&d), "{d}");
    }
    // Back the other way, then let go: it coasts on, then stops.
    steps(&mut g, &press(|i| i.thr = -1.), 90);
    let (at, v) = (crane(&g).trolley, crane(&g).tv.len());
    assert!(v > 10., "up to speed: {v}");
    steps(&mut g, &input(), 20);
    assert!((crane(&g).trolley - at).len() > 2., "it coasts");
    steps(&mut g, &input(), 120);
    assert!(crane(&g).tv.len() < 1e-3, "and stops");
}

#[test]
fn the_hook_swings_past_the_trolley_when_it_stops() {
    let mut g = city_game(5);
    steps(&mut g, &input(), 120); // hanging still
    steps(&mut g, &press(|i| i.thr = -1.), 80);
    steps(&mut g, &input(), 60);
    let mut most: f32 = 0.;
    for _ in 0..180 {
        update(&mut g, &input(), DT);
        let (t, h) = (crane(&g).trolley, crane(&g).hook);
        most = most.max(hypot2(h.x - t.x, h.z - t.z));
    }
    assert!(
        most > 1.5,
        "it swings on after the trolley stops: {most} m out"
    );
    let cr = crane(&g);
    assert!(
        (cr.hook - cr.trolley).len() <= cr.cable + 1e-3,
        "never past the cable"
    );
}

#[test]
fn the_crane_lifts_a_boulder_and_drops_it_with_a_thunk() {
    let mut g = city_game(7);
    let b = reachable_boulder(&g);
    let (spot, ore) = (g.boulders[b].spot, city::ore_in(&g, b));
    hook_onto(&mut g, b);
    assert_eq!(crane(&g).load, Some(b));
    assert_eq!(
        g.crowd.spots[spot].left, 0,
        "off the ground its ore goes with it"
    );
    assert_eq!(city::ore_in(&g, b), ore);
    // Up, along, and let go from high.
    steps(&mut g, &press(|i| i.missile = true), 150);
    let lifted = g.boulders[b].pos;
    steps(&mut g, &press(|i| i.thr = 1.), 40);
    steps(&mut g, &input(), 30);
    assert!(g.boulders[b].pos.y > lifted.y - 1. && (g.boulders[b].pos - lifted).len() > 3.);
    g.events.clear();
    update(&mut g, &press(|i| i.jets = true), DT);
    assert_eq!(crane(&g).load, None);
    steps(&mut g, &input(), 240);
    assert!(g.boulders[b].resting, "down");
    assert_eq!(sfx_count(&g, "drop"), 1, "with a thunk");
    assert!(thumps(&g).0 > 0, "felt");
    let s = &g.crowd.spots[spot];
    assert_eq!(s.left, ore, "its ore is a face again where it lies");
    assert!(hypot2(s.pos.x - g.boulders[b].pos.x, s.pos.z - g.boulders[b].pos.z) < 0.1);
}

#[test]
fn a_boulder_dropped_on_tiny_robots_flattens_them() {
    let mut g = city_game(9);
    let b = reachable_boulder(&g);
    hook_onto(&mut g, b);
    steps(&mut g, &press(|i| i.missile = true), 150);
    let at = g.boulders[b].pos;
    let ground = g.ter.height(at.x, at.z);
    let bt = &mut g.crowd.bots[0];
    bt.pos = v3(at.x, ground, at.z);
    bt.job = crowd::Job::Mining;
    bt.t = 100.;
    let honoured = g.crowd.honoured;
    update(&mut g, &press(|i| i.jets = true), DT);
    steps(&mut g, &input(), 240);
    assert_eq!(g.crowd.bots[0].job, crowd::Job::Flat);
    assert!(g.crowd.honoured > honoured, "yours: an honour");
}

#[test]
fn the_robots_mine_a_boulder_set_down_by_the_camp() {
    let mut g = city_game(11);
    let b = reachable_boulder(&g);
    let spot = g.boulders[b].spot;
    let camp = g.cities[0].pos;
    // Carried in right beside the camp, set down gently.
    hook_onto(&mut g, b);
    let c = g.god.unwrap();
    let cr = &mut g.cities[c].crane;
    let near = camp + v3(5., 0., -5.);
    cr.trolley = v3(near.x, cr.top().y, near.z);
    cr.hook = v3(near.x, g.ter.height(near.x, near.z) + 4., near.z);
    cr.hv = V3::ZERO;
    steps(&mut g, &input(), 10);
    update(&mut g, &press(|i| i.jets = true), DT);
    steps(&mut g, &input(), 60);
    let full = g.crowd.spots[spot].left;
    assert!(full > 0);
    steps(&mut g, &input(), 60 * 30);
    assert!(g.crowd.spots[spot].left < full, "they're mining it");
    assert!(g.crowd.camps[0].ore > 0, "and bringing it home");
}

#[test]
fn you_step_into_a_demigod_only_within_range() {
    let mut g = city_game(13);
    let base = crane(&g).base;
    let team = g.p().team;
    let near = new_mech(&mut g, Ch::Jackal, team, base.x + 40., base.z, 0.).unwrap();
    let far = new_mech(
        &mut g,
        Ch::Jackal,
        team,
        base.x + city::RANGE + 30.,
        base.z,
        0.,
    )
    .unwrap();
    let theirs = new_mech(&mut g, Ch::Jackal, 1 - team, base.x - 40., base.z, 0.).unwrap();
    assert!(city::can_step_in(&g, near));
    assert!(!city::can_step_in(&g, far), "out of range");
    assert!(!city::can_step_in(&g, theirs), "not yours");
    assert!(!city::step_in(&mut g, far));
    assert!(city::step_in(&mut g, near));
    assert_eq!((g.god, g.player), (None, near));
    assert_eq!(sfx_count(&g, "stepin"), 1);
    // Your controls drive it now.
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!(g.mechs[near].throttle > 0.5);
}

#[test]
fn going_up_takes_you_to_the_nearest_crane() {
    let mut g = city_game(15);
    // Into the demigod by your second city.
    let second = g.cities[1].crane.base;
    g.god = Some(1);
    let by = city::in_range(&g)[0];
    assert!(hypot2(g.mechs[by].x - second.x, g.mechs[by].z - second.z) < city::RANGE);
    assert!(city::step_in(&mut g, by));
    update(&mut g, &press(|i| i.up = true), DT);
    assert_eq!(g.god, Some(1), "the nearest, not the first");
    assert_eq!(sfx_count(&g, "stepout"), 1);
    // And B hops over to the other one.
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert_eq!(g.god, Some(0));
}

#[test]
fn the_demigod_you_left_thinks_for_itself() {
    let mut g = city_game(17);
    let first = g.player;
    // Holding it still (its AI's choice), your stick moves the trolley, not it.
    g.mechs[first].ai.still = true;
    let t0 = crane(&g).trolley;
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!((crane(&g).trolley - t0).len() > 1.);
    assert_eq!(g.mechs[first].throttle, 0., "the stick isn't its");
    // Stepped back in, the stick is its again.
    g.god = Some(0);
    assert!(city::step_in(&mut g, first));
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!(g.mechs[first].throttle > 0.5);
}

#[test]
fn a_demigod_mends_only_near_home() {
    let mut g = city_game(19);
    let home = g.cities[0].pos;
    let team = g.p().team;
    let near = new_mech(&mut g, Ch::Jackal, team, home.x + 20., home.z, 0.).unwrap();
    let away = new_mech(&mut g, Ch::Jackal, team, home.x + 200., home.z + 200., 0.).unwrap();
    for id in [near, away] {
        g.mechs[id].ai.still = true;
        g.mechs[id].hp[0] *= 0.5;
        g.mechs[id].hp[1] = 0.; // a part lost stays lost
    }
    let (n0, a0) = (g.mechs[near].hp[0], g.mechs[away].hp[0]);
    steps(&mut g, &input(), 120);
    assert!(g.mechs[near].hp[0] > n0 && g.mechs[near].mending);
    assert_eq!(g.mechs[away].hp[0], a0);
    assert!(!g.mechs[away].mending);
    assert_eq!(g.mechs[near].hp[1], 0.);
}

#[test]
fn losing_your_demigod_takes_you_back_up_not_out() {
    let mut g = city_game(21);
    let id = city::in_range(&g)[0];
    assert!(city::step_in(&mut g, id));
    stompy_sim::combat::destroy(&mut g, id, None);
    assert_eq!(g.state, State::Play, "a city game doesn't end");
    steps(&mut g, &input(), (city::UP_AFTER * 60.) as usize + 5);
    assert!(g.god.is_some(), "back up at a crane");
}
