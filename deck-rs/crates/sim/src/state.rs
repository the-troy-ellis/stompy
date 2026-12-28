//! Starting a match: the ground, the palette, the player and the foes.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::rng::Rng;
use crate::spring::Spring;
use crate::terrain::Terrain;
use crate::{feel, gait};

impl Game {
    pub fn new(seed: u32) -> Game {
        Game {
            player: PLAYER,
            state: State::Brief,
            paused: false,
            won: false,
            end_t: 0.,
            mechs: Vec::with_capacity(MAX_MECHS),
            shots: Vec::with_capacity(MAX_SHOTS),
            parts: Vec::with_capacity(MAX_PARTS),
            debris: vec![],
            wrecks: vec![],
            pulses: vec![],
            cbeams: vec![],
            lances: vec![],
            glows: vec![],
            msgs: vec![],
            scorch: vec![],
            scorch_at: 0,
            eye: V3::ZERO,
            view: v3(0., 0., 1.),
            aim: V3::ZERO,
            aim_mech: None,
            target: None,
            lock: false,
            lock_on: false,
            flash: 0.,
            shake: 0.,
            kick: 0.,
            white_flash: 0.,
            hit_mark: 0.,
            hit_stop: 0.,
            twist_rate: 0.,
            last_twist: 0.,
            beam_on_at: None,
            bob: Spring::new(BOB_K, BOB_ZETA),
            bob_in: Spring::new(BOB_K, BOB_ZETA),
            zoom: false,
            reduced_motion: false,
            grid_ground: false,
            grid_fine: false,
            dig_opts: Default::default(),
            build: Default::default(),
            no_dash: false,
            stroll: Default::default(),
            tour: None,
            stress: false,
            stress_t: 0.,
            crackle_t: 0.,
            haul_t: 0.,
            moved: vec![],
            raids: vec![],
            raid_next: crate::raid::FIRST,
            raid_look: 0.,
            stress_side: [V3::ZERO; 2],
            stress_bots: 0,
            seat: Seat::Mech,
            digger: None,
            tubes: Default::default(),
            crowd: Default::default(),
            cities: vec![],
            chunks: vec![],
            rubble: vec![],
            print_seq: 0,
            wreck_seq: 0,
            up_in: None,
            guide: None,
            m_down: false,
            m_at: 0.,
            m_vid: 0,
            volley_seq: 0,
            last_volley: 0,
            time: 0.,
            frame: 0,
            ter: Terrain::new(seed, true),
            biome: Biome::Dusk,
            time_of_day: TimeOfDay::Dusk,
            weather: Weather::Clear,
            pal: PALS[0].day,
            ramp: None,
            ramp_tod: None,
            rng: Rng::new(seed),
            events: vec![],
            input: Input::default(),
            diff: Diff::Normal,
            mission: None,
            stats: Stats::default(),
            farthest_shove: 0.,
            fell: 0,
            odds: Default::default(),
            punch_ready: false,
            death: DeathInfo::default(),
            last_kill: None,
            deeds: vec![],
            moment: None,
            last_felt: None,
            voice: VoiceBook::default(),
        }
    }
}
/// A biome's light at a time of day ('day' and 'dusk' are the biome's own).
pub fn pal_at(b: Biome, t: TimeOfDay) -> Light {
    let p = &PALS[b.i()];
    match t {
        TimeOfDay::Night => p.night,
        TimeOfDay::Dawn => p.dawn,
        _ => p.day,
    }
}
fn norm3(l: [f32; 3]) -> [f32; 3] {
    let v = v3(l[0], l[1], l[2]).norm();
    [v.x, v.y, v.z]
}
pub fn blend_pal(a: &Light, b: &Light, t: f32) -> Light {
    let m = |x: [f32; 3], y: [f32; 3]| {
        [
            lerp(x[0], y[0], t),
            lerp(x[1], y[1], t),
            lerp(x[2], y[2], t),
        ]
    };
    Light {
        zen: m(a.zen, b.zen),
        hor: m(a.hor, b.hor),
        fog: [lerp(a.fog[0], b.fog[0], t), lerp(a.fog[1], b.fog[1], t)],
        light: norm3(m(a.light, b.light)),
        shade: m(a.shade, b.shade),
    }
}
/// How dark it is: 0 (day, dusk, dawn) to 1 (night).
pub fn darkness(p: &Light) -> f32 {
    clamp(
        (0.8 - (p.shade[0] + p.shade[1] + p.shade[2]) / 3.) / 0.35,
        0.,
        1.,
    )
}
/// The fog's near and far after the weather.
pub fn fog_of(g: &Game) -> [f32; 2] {
    let f = WEATHER[g.weather.i()].fog;
    [g.pal.fog[0] * f, g.pal.fog[1] * f]
}

/// A new mech with its stock loadout, its AI, its feet and its springs. Returns its index.
pub fn new_mech(g: &mut Game, ch: Ch, team: u8, x: f32, z: f32, yaw: f32) -> Option<MechId> {
    if g.mechs.len() >= MAX_MECHS {
        return None;
    }
    let c = chassis(ch);
    let geo = geo_for(ch);
    let y = g.ter.height(x, z);
    // The stock loadout: every hardpoint's stock weapon, then the fusion cannon. Cooldowns staggered.
    let mut w = Vec::with_capacity(c.hard.len() + 1);
    let mut sides = [0; Cat::N];
    for h in c.hard {
        let def = weapon(h.stock);
        w.push(Weapon {
            key: h.stock,
            def,
            mount: h.loc,
            cd: g.rng.range(0., def.cd * 0.5),
            ammo: def.ammo,
            dead: false,
            side: sides[def.cat.i()],
            burst_left: 0,
            burst_t: 0.,
            burst_aim: V3::ZERO,
        });
        sides[def.cat.i()] += 1;
    }
    w.push(Weapon {
        key: Wpn::Fusion,
        def: weapon(Wpn::Fusion),
        mount: Sec::T,
        cd: 0.,
        ammo: 0,
        dead: false,
        side: 0,
        burst_left: 0,
        burst_t: 0.,
        burst_aim: V3::ZERO,
    });
    let armour = 1. + ARMOUR_HP * c.armour as f32;
    let hp = c.hp.map(|h| h * armour);
    let ai = Ai {
        aware: false,
        seen: false,
        state: AiState::Fight,
        profile: c.profile,
        still: false,
        strafe: g.rng.sign(),
        strafe_t: g.rng.range(2., 5.),
        jitter: g.rng.range(0.2, 0.8),
        cool_t: 0.,
        hit_at: None,
        lock_t: 0.,
        aim_phase: None,
        hot: false,
        wp: None,
        beam_aim: V3::ZERO,
        belief: None,
        last_seen: -1e9,
        look_t: 0.,
        react_at: None,
        shout_at: None,
        jump: None,
        jump_cd: 0.,
        cover: None,
        cover_look_t: 0.,
        cover_cd: 0.,
        ridge: None,
        ridge_look_t: 0.,
        move_off: None,
        flipped_at: None,
        flip_t: -1e9,
        shots: 0,
        shots_at: 0,
        target: None,
        order: None,
    };
    let mut m = Mech {
        ch: c,
        geo,
        team,
        alive: true,
        ember: false,
        ember_t: 0.,
        mending: false,
        gone: false,
        x,
        y,
        z,
        vy: 0.,
        yaw,
        twist: 0.,
        pitch: 0.,
        speed: 0.,
        throttle: 0.,
        ask: 0.,
        drv: Default::default(),
        drv_wait: 0.,
        drive_lean: Spring::default(),
        heat: 0.,
        fuel: 1.,
        jetting: false,
        air: false,
        shutdown: false,
        was_air: false,
        centring: false,
        air_t: 0.,
        hp,
        max: hp,
        sink_rate: c.sink + SINK_PER_LEVEL * c.sinks as f32,
        max_speed: c.speed * (1. - ARMOUR_SPEED * c.armour as f32),
        jets: c.jets,
        w,
        feet: [Foot::default(); 4],
        cyc: 0.,
        bob: 0.,
        lean: 0.,
        sway: 0.,
        hip_yaw: 0.,
        surge: 0.,
        last_yaw: yaw,
        walk: 0.,
        dash: None,
        run_k: 0.,
        run_lean: 0.,
        step_at: -9.,
        dig: 0.,
        slide: 0.,
        p_walk: 0.,
        p_drop: 0.,
        p_mean: 0.,
        p_vault: None,
        p_ahead: 0.,
        torso_drop: 0.,
        torso_nod: 0.,
        hull: None,
        torso: None,
        melt: 0.,
        melt_at: -1.,
        melt_rate: 0.,
        melt_frame: 0,
        beam_on: false,
        beaming: false,
        beam_mech: None,
        charge: 0.,
        charge_grain: 0.,
        lanced: (0, 0.),
        hot: vec![],
        fusion: FusionScan::default(),
        melee: None,
        melee_cd: 0.,
        flail: None,
        stagger: 0.,
        careful: false,
        hitch: 0.,
        thrown: false,
        skid: 0.,
        last_arm: Sec::RA,
        last_hit: None,
        kill_t: -1e6,
        jet: JetState::default(),
        push: [0., 0.],
        squash: Spring::default(),
        wob_p: Spring::default(),
        wob_r: Spring::default(),
        sag: Spring::default(),
        tilt_p: Spring::default(),
        tilt_r: Spring::default(),
        tilt_was: None,
        scramble: 0.,
        flash: Flash::default(),
        dying: None,
        down: None,
        fallen: None,
        ai,
    };
    feel::init_feel(&mut m);
    gait::init_feet(&g.ter, &mut m);
    g.mechs.push(m);
    Some(g.mechs.len() - 1)
}

fn reset(g: &mut Game, seed: u32, biome: Biome, time: TimeOfDay, weather: Weather, flat: bool) {
    let (reduced, diff, grid, fine) = (g.reduced_motion, g.diff, g.grid_ground, g.grid_fine);
    let (dig_opts, build) = (g.dig_opts, g.build);
    let (no_dash, outside) = (g.no_dash, g.stroll.allow);
    *g = Game::new(seed);
    (g.dig_opts, g.build) = (dig_opts, build);
    g.no_dash = no_dash;
    g.stroll.allow = outside;
    g.reduced_motion = reduced;
    g.diff = diff;
    g.grid_ground = grid;
    g.grid_fine = fine;
    g.biome = biome;
    g.time_of_day = time;
    g.weather = weather;
    g.pal = pal_at(biome, time);
    g.ter = Terrain::new(seed, flat);
    if grid {
        let cell = if fine { 2. } else { 4. };
        g.ter = std::mem::replace(&mut g.ter, Terrain::new(seed, true)).with_grid(cell, biome);
    }
}
fn polar(bearing: f32, dist: f32) -> (f32, f32) {
    let a = -bearing * PI / 180.;
    (a.sin() * dist, a.cos() * dist)
}
fn place_foe(g: &mut Game, f: &Foe, i: usize, n: usize) {
    let (mut x, mut z) = match f.at {
        Some([b, d]) => polar(b, d),
        None => {
            let a = (i as f32 / n as f32) * TAU + g.rng.range(-0.4, 0.4) + PI * 0.6;
            let d = g.rng.range(520., 760.);
            (a.sin() * d, a.cos() * d)
        }
    };
    x = clamp(x, -g.ter.bx, g.ter.bx);
    z = clamp(z, -g.ter.bz, g.ter.bz);
    let yaw = (-x).atan2(-z) + g.rng.range(-1., 1.);
    let Some(e) = new_mech(g, f.ch, 1, x, z, yaw) else {
        return;
    };
    let aware = match f.aware {
        Some(a) => a,
        None => g.rng.chance(0.3),
    };
    g.mechs[e].ai.aware = aware;
    if let Some(p) = f.profile {
        g.mechs[e].ai.profile = p;
    }
}
fn begin(g: &mut Game, ch: Ch) {
    new_mech(g, ch, 0, 0., 0., 0.);
    g.eye = crate::geom::eye_of(g.p());
    g.view = dir_of(0., 0.);
    g.aim = g.eye + g.view * 100.;
    g.state = State::Play;
}
/// A campaign mission, in `ch`. `flat` gives level ground (tests).
pub fn start_mission(g: &mut Game, mission: usize, ch: Ch, diff: Diff, flat: bool) {
    let def = &MISSIONS[mission];
    g.diff = diff;
    reset(g, def.seed, def.biome, def.time, def.weather, flat);
    g.mission = Some(mission);
    if let Some((a, b, secs)) = def.ramp {
        g.ramp = Some((pal_at(def.biome, a), pal_at(def.biome, b), secs));
        g.ramp_tod = Some((a, b));
        g.pal = pal_at(def.biome, a);
    }
    begin(g, ch);
    for (i, f) in def.foes.iter().enumerate() {
        place_foe(g, f, i, def.foes.len());
    }
}
/// Free Play's mix of foes: lighter ones more often.
pub const FREE_POOL: [Ch; 9] = [
    Ch::Jackal,
    Ch::Jackal,
    Ch::Kestrel,
    Ch::Light1,
    Ch::Jackal,
    Ch::Warden,
    Ch::Sniper1,
    Ch::Kestrel,
    Ch::Puncher,
];
/// Free Play: a mix of foes on a ring, lighter ones more often.
pub fn start_free_play(
    g: &mut Game,
    biome: Biome,
    time: TimeOfDay,
    weather: Weather,
    n_foes: usize,
    seed: u32,
    ch: Ch,
    diff: Diff,
    flat: bool,
) {
    g.diff = diff;
    reset(g, seed, biome, time, weather, flat);
    free_play_foes(g, ch, n_foes, &FREE_POOL);
}
fn free_play_foes(g: &mut Game, ch: Ch, n_foes: usize, pool: &[Ch]) {
    begin(g, ch);
    for i in 0..n_foes.min(MAX_MECHS - 1) {
        let ch = pool[g.rng.int(pool.len())];
        place_foe(
            g,
            &Foe {
                ch,
                at: None,
                aware: None,
                profile: None,
            },
            i,
            n_foes,
        );
    }
}
/// A battle: you and `allies` on one side, `foes` on the other, two blocks 700 m apart facing
/// each other, everyone aware. The mix is Free Play's. For measuring big fights, and for the
/// base builder's raids to grow from.
pub fn start_battle(
    g: &mut Game,
    biome: Biome,
    time: TimeOfDay,
    allies: usize,
    foes: usize,
    seed: u32,
    ch: Ch,
    diff: Diff,
    flat: bool,
) {
    g.diff = diff;
    reset(g, seed, biome, time, Weather::Clear, flat);
    battle_sides(g, ch, allies, foes, &FREE_POOL);
}
fn battle_sides(g: &mut Game, ch: Ch, allies: usize, foes: usize, pool: &[Ch]) {
    begin(g, ch);
    let room = MAX_MECHS - 1;
    let (allies, foes) = (allies.min(room / 2), foes.min(room - allies.min(room / 2)));
    for (team, n, z0, yaw) in [(0u8, allies, -40., 0.), (1u8, foes, 700., PI)] {
        // A block of rows 30 m apart, eight abreast, the first row nearest the enemy.
        for i in 0..n {
            let (row, col) = ((i / 8) as f32, (i % 8) as f32 - 3.5);
            let back = if team == 0 { -row } else { row };
            let (x, z) = (
                col * 30. + g.rng.range(-6., 6.),
                z0 + back * 30. + g.rng.range(-6., 6.),
            );
            let k = pool[g.rng.int(pool.len())];
            if let Some(e) = new_mech(g, k, team, x, z, yaw) {
                g.mechs[e].ai.aware = true;
            }
        }
    }
}
/// Free Play for testing the wrecking ball (the owner, 2026-11-29: "a punchers only mode for
/// freeplay that is only purple punchers with no weapons except their fists"): you and everyone
/// else PURPLE PUNCHERs, every gun and the fusion cannon taken off, so only the fists are left. A
/// ring of foes, or two armies when there are allies or more than eight foes, as Free Play.
pub fn start_punchers_only(
    g: &mut Game,
    biome: Biome,
    time: TimeOfDay,
    allies: usize,
    foes: usize,
    seed: u32,
    diff: Diff,
    flat: bool,
) {
    g.diff = diff;
    if allies > 0 || foes > 8 {
        reset(g, seed, biome, time, Weather::Clear, flat);
        battle_sides(g, Ch::Puncher, allies, foes, &[Ch::Puncher]);
    } else {
        reset(g, seed, biome, time, Weather::Clear, flat);
        free_play_foes(g, Ch::Puncher, foes, &[Ch::Puncher]);
    }
    for m in &mut g.mechs {
        m.w.clear();
    }
}
/// Watching instead of playing (Free Play's WATCH): the player's mech is parked in a far corner,
/// out of the fight and out of everyone's sights, and the match ends when either side is gone.
/// Plays the digger instead of your mech (docs/specs/09-ground.md, part 4): it starts where your
/// mech stood, facing the same way, and your mech is parked off the field.
pub fn dig_mode(g: &mut Game) {
    let (x, z, yaw) = (g.p().x, g.p().z, g.p().yaw);
    let y = g.ter.height(x, z) + crate::digger::R;
    g.digger = Some(crate::digger::Digger::new(v3(x, y, z), yaw));
    g.seat = Seat::Digger;
    // A camp of your tiny robots, 30 m behind where it starts (docs/specs/07-crowd.md).
    let camp = v3(x - yaw.sin() * 30., 0., z - yaw.cos() * 30.);
    let team = g.mechs[g.player].team;
    crate::crowd::found_camp(g, camp, team);
    // Ore in the ground (docs/specs/19-ore-and-the-third-body.md): a field of it ahead and to the
    // right, in sight, and more all over the map.
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    let start = v3(x, 0., z);
    crate::ore::fields(g, start + f * 60. - l * 30., start);
    let (px, pz) = (g.ter.bx - 20., -g.ter.bz + 20.);
    let py = g.ter.height(px, pz);
    let p = g.pm();
    (p.x, p.y, p.z) = (px, py, pz);
    gait::init_feet(&g.ter, &mut g.mechs[g.player]);
}
/// Free Play's CITY (docs/specs/13-furnace-and-surgeon.md): your city where you stand, its
/// furnace, surgeon, temple and first homes, and you up at its surgeon; a second city of yours
/// 320 m to one side; a rival city 650 m ahead; a field of ore by each, the rival's lying bare
/// (nobody digs for it), and two richer ones between you (docs/specs/19-ore-and-the-third-body.md);
/// the digger and two more of your demigods by your first city and one by the second. The free play's foes come
/// as they always do. A sandbox: it never ends.
pub fn city_mode(g: &mut Game) {
    use crate::city::found;
    use crate::ore::{field, Field};
    let p = g.p();
    let (x, z, yaw, team, kind) = (p.x, p.z, p.yaw, p.team, p.key());
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    let here = v3(x, 0., z) + f * 12.;
    let other = MECH_ORDER
        .iter()
        .copied()
        .find(|&c| c != kind)
        .unwrap_or(kind);
    // The rival makes the lightest there is that isn't yours: soonest printed, so its raids keep
    // coming (docs/specs/21-raids.md).
    let rival = MECH_ORDER
        .iter()
        .copied()
        .filter(|&c| c != kind)
        .min_by(|&a, &b| chassis(a).tons.total_cmp(&chassis(b).tons))
        .unwrap_or(kind);
    let cities = [
        (here, team, kind),
        (here + l * 320., team, other),
        (here + f * 650., 1 - team.min(1), rival),
    ];
    for (at, t, k) in cities {
        found(g, at, t, k);
    }
    // Ore, off the game's dice: laying it changes nothing else that's thrown.
    let mut r = g.rng.clone();
    let far = here + f * 650.;
    for (at, kind) in [
        (here + f * 70. - l * 90., Field::Plain),
        (here + l * 320. + f * 70. + l * 90., Field::Plain),
        (far + f * 70. - l * 90., Field::Bare),
        (here + f * 205. + l * 70., Field::Rich),
        (far - f * 205. - l * 70., Field::Rich),
    ] {
        field(g, at, kind, &mut r);
    }
    // The digger, on the way to your first field, facing it.
    let at = crate::wreck::clear_spot(g, here + f * 40. - l * 44., crate::digger::R);
    let to = here + f * 70. - l * 90. - at;
    let (y, face) = (
        g.ter.height(at.x, at.z) + crate::digger::R,
        to.x.atan2(to.z),
    );
    g.digger = Some(crate::digger::Digger::new(v3(at.x, y, at.z), face));
    // Your other demigods.
    for (at, ch) in [
        (here + l * 30. + f * 10., other),
        (here - l * 30. + f * 10., kind),
        (here + l * 320. + f * 20., other),
    ] {
        // Clear of the homes, not in one.
        if let Some(id) = new_mech(g, ch, team, at.x, at.z, yaw) {
            let p = crate::wreck::clear_spot(g, g.mechs[id].pos(), g.mechs[id].radius());
            let m = &mut g.mechs[id];
            (m.x, m.z) = (p.x, p.z);
            m.y = g.ter.height(p.x, p.z);
            crate::gait::init_feet(&g.ter, &mut g.mechs[id]);
        }
    }
    // The rival's guards, at home in front of its furnace (docs/specs/21-raids.md).
    let foe = 1 - team.min(1);
    for k in [-1., 1.] {
        let at = far - f * 34. + l * (14. * k);
        let at = crate::wreck::clear_spot(g, at, 6.);
        if let Some(id) = new_mech(g, rival, foe, at.x, at.z, yaw + PI) {
            g.cities[2].made.push(id);
        }
    }
    g.seat = Seat::Surgeon(0);
}
/// Free Play's FACTORY TEST (docs/specs/27-the-factory-city.md): one BARRY city of yours laid out
/// by pipe, ore lying about it, and no rival: is making them faster fun on its own? You up at its
/// surgeon, a demigod and the digger at its edge.
pub fn factory_test(g: &mut Game) {
    use crate::ore::{field, Field};
    let team = g.p().team;
    let c = crate::city::found_as(g, V3::ZERO, team, Ch::Kestrel, true);
    let o = g.cities[c].pos;
    g.cities[c].furnace.metal = FACTORY_METAL;
    let raid_first = g.time + crate::track::RAID_FIRST;
    if let Some(w) = g.cities[c].works.as_mut() {
        w.raid_next = raid_first;
    }
    let mut r = g.rng.clone();
    for (x, z, kind) in [
        (105., -35., Field::Patch),
        (70., -105., Field::Patch),
        (-95., -75., Field::Patch),
        (-120., 25., Field::Patch),
        (105., 85., Field::Patch),
        (-85., 110., Field::Rich),
    ] {
        let at = o + v3(x, 0., z);
        if kind == Field::Patch {
            crate::works::shelf(g, at);
        }
        field(g, at, kind, &mut r);
    }
    let at = v3(o.x - 60., 0., o.z - 95.);
    let y = g.ter.height(at.x, at.z) + crate::digger::R;
    g.digger = Some(crate::digger::Digger::new(v3(at.x, y, at.z), 0.));
    let (x, z) = (o.x + 30., o.z - 120.);
    let y = g.ter.height(x, z);
    let p = g.pm();
    (p.x, p.y, p.z, p.yaw) = (x, y, z, 0.);
    gait::init_feet(&g.ter, &mut g.mechs[g.player]);
    // The cursor starts by the end of the pipe that's there.
    let at = g.cities[c].pos + v3(46., 0., 4.);
    crate::city::point_at(g, c, at);
    g.seat = Seat::Surgeon(c);
}
/// The metal it starts with: a first pipe, one of each shop and a post, and some over.
pub const FACTORY_METAL: f32 = 200.;
/// Free Play's CITY TEST, for working on the cities (the owner, 2026-12-06: "Lets make a new test
/// map for city work"): one city of yours, built out (`print::fill`), where you'd start in the
/// map's middle (flat), full of its robots, metal in its furnace, and no other city; you in your demigod at its edge,
/// facing it. Taller than play makes it (`tall`), walled, with a sprawl of shacks outside
/// (`sprawl::lay`). The free play's foes come as they always do. A sandbox: it never ends.
pub fn city_test(g: &mut Game) {
    let p = g.p();
    let (x, z, yaw, team, kind) = (p.x, p.z, p.yaw, p.team, p.key());
    let c = crate::city::found(g, v3(x, 0., z), team, kind);
    crate::print::fill(g, c);
    tall(g, c);
    g.cities[c].furnace.metal = TEST_METAL;
    // You, back at its edge, facing it.
    let (px, pz) = (x - yaw.sin() * TEST_CITY, z - yaw.cos() * TEST_CITY);
    // Its wall and the sprawl outside it, none where you stand.
    crate::sprawl::lay(g, c);
    g.cities[c]
        .shacks
        .retain(|s| hypot2(s.pos.x - px, s.pos.z - pz) > TEST_CLEAR);
    let camp = g.cities[c].camp;
    let shacks: Vec<V3> = g.cities[c].shacks.iter().map(|s| s.pos).collect();
    let in_homes = crate::factory::room(g, c) - crate::sprawl::beds(g, c);
    let homes: Vec<V3> = g.cities[c]
        .buildings
        .iter()
        .filter(|b| b.kind == crate::print::Kind::Home)
        .map(|b| b.pos)
        .collect();
    for k in 0..in_homes.saturating_sub(crate::factory::people(g, c)) {
        crate::crowd::born(g, camp, homes[k % homes.len()]);
    }
    for at in shacks {
        for k in 0..crate::sprawl::SHACK_BEDS {
            let a = k as f32 * 2.4 + at.x;
            crate::crowd::settle(g, camp, at + v3(a.sin(), 0., a.cos()) * 3.2);
        }
    }
    let py = g.ter.height(px, pz);
    let p = g.pm();
    (p.x, p.y, p.z) = (px, py, pz);
    gait::init_feet(&g.ter, &mut g.mechs[g.player]);
}
/// The city test, taller than play makes it (the owner, 2026-12-07: "Yes do the mockup"): the
/// middle ring's homes at `TEST_MIDDLE` storeys and two towers of `TEST_TOWER` on the outer ring,
/// each in the middle plot of its gap (`TEST_TOWERS`). A look at a tall city, nothing more: the
/// homes still don't block or break, and play's `MOST` is as it was.
pub fn tall(g: &mut Game, c: usize) {
    use crate::print::Kind;
    for b in g.cities[c]
        .buildings
        .iter_mut()
        .filter(|b| b.kind == Kind::Home)
    {
        let n = if b.ring == 2 && b.slot == 1 && TEST_TOWERS.contains(&b.gap) {
            TEST_TOWER
        } else if b.ring == 1 {
            TEST_MIDDLE
        } else {
            continue;
        };
        b.set_storeys(n);
        b.printed = n as f32;
    }
}
pub const TEST_MIDDLE: u8 = 6;
pub const TEST_TOWER: u8 = 10;
pub const TEST_TOWERS: [usize; 2] = [1, 6];
/// How far from the city test's furnace you start (just past its sprawl), and the metal in its
/// furnace: enough for the temple to make its demigods, so nothing waits for metal.
pub const TEST_CITY: f32 = crate::sprawl::SPRAWL_MAX + 14.;
pub const TEST_METAL: f32 = 200.;
/// No shack this near where you start.
pub const TEST_CLEAR: f32 = 10.;
pub fn spectate(g: &mut Game) {
    g.seat = Seat::Watch;
    let (x, z) = (g.ter.bx - 20., -g.ter.bz + 20.);
    let y = g.ter.height(x, z);
    let p = g.pm();
    (p.x, p.y, p.z) = (x, y, z);
    gait::init_feet(&g.ter, &mut g.mechs[g.player]);
}
