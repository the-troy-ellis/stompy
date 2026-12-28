//! One frame of the whole simulation.
use crate::beams::{beam_tick, cool_armour, laser_glows, laser_tick};
use crate::combat::{step_bursts, step_dying, step_shots, step_wrecks};
use crate::data::names::Vo;
use crate::data::*;
use crate::effects::{step_debris, step_particles};
use crate::feel::step_bob;
use crate::fusion::{fusion_tick, update_pulses};
use crate::game::*;
use crate::geom::{center_of, eye_of, ray_hit};
use crate::jets::{air_steer, jet_lock};
use crate::math::*;
use crate::mech::step_mech;
use crate::melee::{can_punch, melee_press, melee_target, melee_tick};
use crate::missiles::{cycle_target, fire_cat, missile_trigger, steer_volley};
use crate::state::blend_pal;
use crate::voice::voice;

/// Mechs don't walk through each other.
fn apart(g: &mut Game) {
    for i in 0..g.mechs.len() {
        for j in i + 1..g.mechs.len() {
            let (a, b) = (&g.mechs[i], &g.mechs[j]);
            if !a.alive || !b.alive {
                continue;
            }
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let (d, r) = (hypot2(dx, dz), a.radius() + b.radius());
            // Near first: with 256 of them, nearly every pair isn't (their roofs are the slow part).
            if d >= r || d <= 0.01 {
                continue;
            }
            // (unless one is clear above the other)
            if a.soles() <= b.roof() - 1. && b.soles() <= a.roof() - 1. {
                let gap = (r - d) * 0.5;
                let (ox, oz) = (dx / d * gap, dz / d * gap);
                g.mechs[i].x -= ox;
                g.mechs[i].z -= oz;
                g.mechs[j].x += ox;
                g.mechs[j].z += oz;
            }
        }
    }
}
/// ELIMINATE: the match is won when no enemy is left.
fn tick_objectives(g: &mut Game) {
    if g.state != State::Play {
        return;
    }
    if g.digging() || g.city_game() {
        return; // the digger's and the cities' free play are sandboxes: they never end
    }
    if g.watching() {
        // Watching: over when either side is gone; "won" if yours is the one standing.
        let (yours, theirs) = (g.allies_left(), g.enemies_left());
        if yours > 0 && theirs > 0 {
            return;
        }
        g.won = theirs == 0;
        g.state = State::Over;
        g.end_t = 3.2;
        return;
    }
    if g.enemies_left() > 0 {
        return;
    }
    g.won = true;
    g.state = State::Over;
    g.end_t = 3.2;
    voice(g, Vo::Complete, None, true, 400.);
}
/// The player's controls into the mech: aim and walk (docs/specs/14-aim-and-walk.md). The right
/// stick turns it, as fast for every demigod; the left walks it any way, as the view faces.
fn drive(g: &mut Game, i: &Input, dt: f32) {
    let guiding = g.guide.is_some();
    let p = g.pm();
    if !p.alive || p.shutdown {
        p.jetting = false;
        return;
    }
    // Knocked down: nothing but the mash (A) to get back up.
    if p.down.is_some() {
        (p.throttle, p.jetting) = (0., false);
        crate::down::mash_input(g, i.jets);
        return;
    }
    // A dash (docs/specs/15-dash.md): the way the left stick points, as the view faces; let go,
    // straight back.
    if i.dash && !g.stroll.on {
        let face = g.p().view_yaw();
        let way = crate::dash::way_of(face, clamp(i.turn, -1., 1.), clamp(i.thr, -1., 1.));
        crate::dash::dash(g, g.player, way);
    }
    let p = g.pm();
    // Half the turn rate on one leg, punching and staggered.
    let both = p.hp[Sec::LL.i()] > 0. && p.hp[Sec::RL.i()] > 0.;
    let slow = if both { 1. } else { 0.5 }
        * if p.melee.is_some() { 0.5 } else { 1. }
        * if p.stagger > 0. { STAGGER_TURN } else { 1. };
    let (along, across) = if p.dash.is_some() {
        crate::sticks::aim_only(p, i, guiding, slow, dt);
        (0., 0.)
    } else if g.stroll.on {
        crate::stroll::walk(g, i, slow, dt)
    } else {
        crate::sticks::aim_walk(g.pm(), i, guiding, slow, dt)
    };
    crate::stroll::face(g, dt);
    if guiding {
        let gd = g.guide.as_mut().unwrap();
        gd.yaw += i.twist * 1.4 * dt + i.twist_by;
        gd.pitch = clamp(gd.pitch + i.pitch * dt + i.pitch_by, -1.3, 1.3);
    }
    let p = g.pm();
    p.jetting = i.jets;
    if p.air && p.jet.blasted {
        air_steer(g, g.player, along, across, dt);
    }
}
pub fn update(g: &mut Game, i: &Input, dt: f32) {
    g.time += dt;
    if let Some((a, b, secs)) = g.ramp {
        g.pal = blend_pal(&a, &b, (g.time / secs).min(1.)); // dusk into night
    }
    g.cbeams.clear();
    g.glows.clear();
    g.frame += 1;
    g.input = *i;
    crate::stroll::step(g, i, dt);
    match g.seat {
        Seat::Digger => {
            // The controls are the digger's; your mech is parked, or in a city thinks for itself.
            if i.up && g.city_game() {
                crate::city::go_up(g);
            } else {
                crate::digger::step(g, i, dt);
            }
            if !g.city_game() {
                crate::crowd::step(g, dt);
            }
        }
        Seat::Surgeon(_) => crate::city::control(g, i, dt), // the demigod you left thinks for itself
        Seat::Mech | Seat::Watch => {
            if i.up {
                crate::city::go_up(g);
            }
            drive(g, i, dt);
        }
    }
    if !g.digging() {
        crate::digger::wait(g, dt);
    }
    // Only the demigod you drive walks off its heading; every other one (the AI, the one you just
    // left) swings back to walking ahead.
    let aiming = (g.seat == Seat::Mech).then_some(g.player);
    for (id, m) in g.mechs.iter_mut().enumerate() {
        if Some(id) != aiming && m.walk != 0. && m.dash.is_none() {
            let k = crate::sticks::WALK_TURN * dt;
            m.walk = if m.speed.abs() < 1. {
                0.
            } else {
                m.walk - clamp(m.walk, -k, k)
            };
        }
    }
    crate::ore::step(g, dt);
    if g.city_game() {
        crate::city::step(g, dt);
        crate::crowd::step(g, dt);
        crate::tour::step(g, dt);
    }

    let (eye, view) = {
        let p = g.p();
        (eye_of(p), dir_of(p.view_yaw(), p.pitch))
    };
    g.eye = eye;
    g.view = view;
    let hit = ray_hit(g, g.eye, g.view, 1100., Some(g.player));
    g.aim = hit.map_or(g.eye + g.view * 1100., |h| h.point);
    g.aim_mech = hit.and_then(|h| h.mech);
    if let Some(d) = g.digger.as_ref().filter(|_| g.digging()) {
        g.eye = d.pos; // what's near you is near the digger
    }
    if g.target.is_some_and(|t| !g.mechs[t].alive) {
        g.target = None;
    }
    g.lock = g.target.is_some_and(|t| {
        let c = center_of(&g.mechs[t]);
        (c - g.eye).len() < weapon(Wpn::Lrm).range && (c - g.eye).norm().dot(g.view) > 0.3f32.cos()
    });
    // A lock that means something: you carry missiles that can fly. The brackets snap to a diamond.
    let was = g.lock_on;
    g.lock_on = g.lock
        && g.p()
            .w
            .iter()
            .any(|w| w.def.cat == Cat::Missile && !w.dead && w.ammo > 0);
    if g.lock_on && !was && g.p().alive {
        g.sfx(Sfx::Lock, None);
    }
    // Driving the digger or up at a crane, your demigod's own controls are off.
    let digging = matches!(g.seat, Seat::Digger | Seat::Surgeon(_));
    if !g.paused && !digging {
        jet_lock(g, g.player);
    }
    if i.target && g.p().alive && !g.paused && !digging && !g.stroll.on {
        cycle_target(g);
    }
    // (nor at home, outside it, till you're back in)
    let live = g.p().alive && !g.paused && !digging && g.stroll.armed();
    if live && i.punch {
        melee_press(g, g.player);
    }
    g.punch_ready = live
        && can_punch(g, g.player)
        && g.p().melee.is_none()
        && melee_target(g, g.player).is_some();
    // No guns during a swing or its recovery, or while knocked down.
    let armed = live && g.p().melee.is_none() && g.p().down.is_none();
    let guiding = g.guide.is_some();
    g.pm().beam_on = armed && i.energy && !guiding;
    if !g.away() {
        fusion_tick(g, g.player, dt, armed && i.fusion && !guiding);
    }
    if armed && i.energy && !guiding {
        fire_cat(g, Cat::Energy); // bolts; beams skip themselves
    }
    if armed && i.ballistic {
        fire_cat(g, Cat::Ballistic);
    }
    if !g.away() {
        missile_trigger(g, armed && (i.missile || i.missile_tap));
        steer_volley(g, dt);
    }

    for id in 0..g.mechs.len() {
        // A knocked-down AI mashes to get up, at a rate set by difficulty, thinking or not.
        let ai = id != g.player || g.away();
        if ai && g.mechs[id].down.is_some() && g.rng.chance(AI_MASH[g.diff.i()] * dt) {
            crate::down::mash(g, id);
        }
        // Every mech but the player's thinks, on either side.
        if ai && g.mechs[id].alive {
            if g.mechs[id].ai.still {
                g.mechs[id].throttle = 0.;
                g.mechs[id].jetting = false;
            } else {
                crate::ai::think(g, id, dt);
            }
        }
        if g.mechs[id].alive {
            step_mech(g, id, dt);
            melee_tick(g, id, dt);
            crate::down::down_tick(g, id, dt);
        }
        let aim = if !ai { g.aim } else { g.mechs[id].ai.beam_aim };
        if g.mechs[id].alive && g.mechs[id].beam_on {
            beam_tick(g, id, dt, aim);
        } else {
            g.mechs[id].beaming = false;
        }
        let hold = g.mechs[id].beam_on;
        laser_tick(g, id, dt, hold, aim);
        if ai {
            g.mechs[id].beam_on = false;
        }
    }
    cool_armour(g, dt);
    laser_glows(g, dt);
    apart(g);
    crate::city::solid(g);
    tick_objectives(g);
    step_bursts(g, dt);
    step_shots(g, dt);
    step_dying(g, dt);
    update_pulses(g, dt);
    step_particles(g, dt);
    step_debris(g, dt);
    crate::wreck::step(g, dt);
    crate::bite::burn(g, dt);
    crate::wreck::smoulder(g, dt);
    crate::stress::step(g, dt);
    step_wrecks(g, dt);
    crate::dig::settle(g);
    crate::under::step(g, dt);
    g.msgs.retain_mut(|m| {
        m.t -= dt;
        m.t > 0.
    });
    let rm = g.reduced_motion;
    g.flash = (g.flash - dt * if rm { 2.4 } else { 1.2 }).max(0.);
    g.shake = (g.shake - dt * 2.2).max(0.);
    g.kick = (g.kick - dt * 5.).max(0.);
    step_bob(g, dt);
    g.white_flash = (g.white_flash - dt * if rm { 3.2 } else { 1.6 }).max(0.);
    g.hit_mark = (g.hit_mark - dt).max(0.);
    g.hit_stop = (g.hit_stop - dt).max(0.);
    let tw = g.p().twist;
    g.twist_rate = (tw - g.last_twist).abs() / dt.max(1e-3);
    g.last_twist = tw;
    if g.state == State::Over {
        g.end_t -= dt;
        if g.end_t <= 0. {
            g.state = State::Debrief;
        }
    }
}
