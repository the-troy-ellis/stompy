//! The demigods' drive (docs/specs/12-mech-drive.md): the steps push it. Each footfall is a push
//! toward the speed the stick asks for, a share of the gap (`GRAB` speeding up, `BRAKE` slowing),
//! given over a moment (`PUSH_TAU`); between footfalls the body keeps what it has. The gait's
//! clock runs on the ask as well as the distance (`gait.rs`), so a step starts as soon as the
//! stick moves. The legs still face the way it goes (the owner, 2026-12-02: "lets try
//! snapping"). DEVELOPER's MECH DRIVE switches back to the old smooth ramp (`Drive::Old`).
use crate::data::*;
use crate::game::*;
use crate::math::*;

/// Which drive the demigods walk with (DEVELOPER's MECH DRIVE). NEW is the default (the owner,
/// 2026-12-02: "1 yes"), for every demigod, the AI's too ("4 yes").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drive {
    /// Speed eased toward the ask at a flat `OLD_UP` / `OLD_DOWN` m/s², the feet following.
    Old,
    /// The steps push it.
    #[default]
    New,
}

/// A footfall's push in progress: the speed it gives in all, what it has given, and how long
/// since the foot came down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Push {
    pub dv: f32,
    pub given: f32,
    pub t: f32,
}

/// The old drive's ease, m/s² up and down (the browser version's numbers). NEW falls back on it
/// when no foot can come down, and for the last little bit of a gap (`EASE_GAP`).
pub const OLD_UP: f32 = 7.;
pub const OLD_DOWN: f32 = 11.;
/// The share of the gap to the asked speed a footfall closes, speeding up and slowing down,
/// for the lightest (25 t) and the heaviest (90 t), between by tons.
pub const GRAB: [f32; 2] = [0.65, 0.6];
pub const BRAKE: [f32; 2] = [0.95, 0.7];
/// A push's shape: given as a gamma curve with this time constant (s), quickest at `PUSH_TAU`
/// after the foot comes down, nine tenths given by about 0.23 s.
pub const PUSH_TAU: f32 = 0.06;
/// With a gap to close, the step clock runs at least this many times the cadence of the pace
/// asked (or the pace it's at, if more).
pub const START_CAD: f32 = 1.5;
/// A gap this small (m/s) is eased away, not stepped; and nothing's asked of the legs.
pub const EASE_GAP: f32 = 0.3;
/// A gap open this long (s) with no footfall: the old ease carries it (nothing gets stuck).
pub const WAIT: f32 = 0.4;
/// How much harder a pushing footfall thumps: the step's strength times 1 plus this times the
/// push (a share of top speed).
pub const DIG_IN: f32 = 1.5;
/// The hull leans into the ask, up to this (rad) light and heavy, on a spring.
pub const DRIVE_LEAN: [f32; 2] = [0.06, 0.035];
const LEAN_K: f32 = 60.;
const LEAN_ZETA: f32 = 0.7;

/// How heavy it is, 0 the lightest (25 t) to 1 the heaviest (90 t).
fn heft(m: &Mech) -> f32 {
    clamp((m.ch.tons - 25.) / 65., 0., 1.)
}

/// Whether its legs can step: on the ground, alive, standing, with a leg.
fn can_step(m: &Mech) -> bool {
    !m.air && m.alive && m.down.is_none() && (m.hp[Sec::LL.i()] > 0. || m.hp[Sec::RL.i()] > 0.)
}

/// Whether the legs have a gap to close (`gait.rs` runs the step clock on it).
pub fn asking(m: &Mech) -> bool {
    can_step(m) && (m.ask - m.speed - (m.drv.dv - m.drv.given)).abs() > EASE_GAP
}

/// One frame of its speed, NEW: the push in progress given, the old ease for the last bit of a
/// gap and when no foot can come down; and the hull's lean into the ask.
pub fn speed(m: &mut Mech, target: f32, dt: f32) {
    m.ask = target;
    // The push in progress.
    if m.drv.dv != 0. {
        m.drv.t += dt;
        let x = m.drv.t / PUSH_TAU;
        let share = if x > 8. {
            1.
        } else {
            1. - (1. + x) * (-x).exp()
        };
        let give = m.drv.dv * share - m.drv.given;
        m.speed += give;
        m.drv.given += give;
        if share >= 1. {
            m.drv = Push::default();
        }
    }
    let gap = target - m.speed;
    let left = m.drv.dv - m.drv.given;
    if (gap - left).abs() <= EASE_GAP {
        m.drv_wait = 0.;
    } else {
        m.drv_wait += dt;
    }
    if !can_step(m) || m.drv_wait > WAIT || (gap - left).abs() <= EASE_GAP {
        // The old ease: the last bit of a gap, or no foot to push with.
        m.speed += clamp(gap - left, -OLD_DOWN * dt, OLD_UP * dt);
    }
    // The hull leans into the ask: forward to speed up, back to slow down (as much as it walks
    // ahead: backpedalling, the other way; strafing, not at all).
    let want = if can_step(m) && m.max_speed > 0. {
        let k = clamp((target - m.speed) / m.max_speed, -1., 1.);
        k * lerp(DRIVE_LEAN[0], DRIVE_LEAN[1], heft(m)) * m.walk.cos()
    } else {
        0.
    };
    m.drive_lean.tune(LEAN_K, LEAN_ZETA);
    m.drive_lean.step(dt, want);
}

/// A foot came down (NEW): a push toward the asked speed, a share of the gap left after the push
/// in progress (`GRAB` or `BRAKE`), which it carries on. Returns the new push's size, a share of
/// top speed, for how hard the step thumps.
pub fn footfall(m: &mut Mech) -> f32 {
    if !can_step(m) {
        return 0.;
    }
    let left = m.drv.dv - m.drv.given;
    let heading = m.speed + left;
    let gap = m.ask - heading;
    m.drv_wait = 0.;
    if gap.abs() <= EASE_GAP {
        return 0.;
    }
    let speeding = m.ask.abs() > heading.abs() && m.ask * heading >= 0.;
    let h = heft(m);
    let k = if speeding {
        lerp(GRAB[0], GRAB[1], h)
    } else {
        lerp(BRAKE[0], BRAKE[1], h)
    };
    // The shares are a biped's footfall's; four legs put a foot down twice as often a stride,
    // each pushing less, so a stride pushes the same.
    let k = 1. - (1. - k).powf(2. / m.geo.n_legs.max(1) as f32);
    m.drv = Push {
        dv: left + k * gap,
        given: 0.,
        t: 0.,
    };
    if m.max_speed > 0. {
        (k * gap).abs() / m.max_speed
    } else {
        0.
    }
}

/// How a chassis answers the stick, measured on flat ground at full stick from standing
/// (`measure`; the spec's tables, the tests and the tools' `--drive-measure`). Times in seconds
/// from the stick moving; `None` if it never happened.
#[derive(Clone, Copy, Debug, Default)]
pub struct Measured {
    pub top: f32,
    /// The hull leaning into it, on the frame after the stick (rad).
    pub lean: f32,
    pub lift: Option<f32>,
    pub first_down: Option<f32>,
    pub half: Option<f32>,
    pub most: Option<f32>,
    /// From top speed, let go: under 0.3 m/s.
    pub stop: Option<f32>,
    /// The share of the speed gained from standing to 90% that came within 0.2 s of a footfall.
    pub pulsed: f32,
    /// Footfalls a second at top speed.
    pub steps: f32,
}

/// Measure a chassis's drive (see `Measured`).
pub fn measure(ch: Ch, drive: Drive) -> Measured {
    use crate::state::start_free_play;
    use crate::update::update;
    const DT: f32 = 1. / 60.;
    let mut g = Game::new(3);
    g.drive = drive;
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        3,
        ch,
        Diff::Normal,
        true,
    );
    let mut i = Input::default();
    for _ in 0..60 {
        update(&mut g, &i, DT);
    }
    i.thr = 1.;
    let top = g.p().max_speed;
    let n = g.p().geo.n_legs;
    let mut m = Measured {
        top,
        ..Default::default()
    };
    let mut was: Vec<bool> = (0..n).map(|k| g.p().feet[k].lifted).collect();
    let (mut last_down, mut gained, mut in_pulse, mut downs) = (-1f32, 0f32, 0f32, 0);
    for f in 1..=60 * 6 {
        let before = g.p().speed;
        update(&mut g, &i, DT);
        let t = f as f32 * DT;
        let p = g.p();
        if f == 1 {
            m.lean = p.drive_lean.x;
        }
        for (k, was) in was.iter_mut().enumerate() {
            let lifted = p.feet[k].lifted;
            if lifted && m.lift.is_none() {
                m.lift = Some(t);
            }
            if !lifted && *was {
                m.first_down.get_or_insert(t);
                last_down = t;
                if t > 3. {
                    downs += 1;
                }
            }
            *was = lifted;
        }
        if m.most.is_none() {
            let dv = (p.speed - before).max(0.);
            gained += dv;
            if last_down >= 0. && t - last_down <= 0.2 {
                in_pulse += dv;
            }
        }
        if p.speed >= 0.5 * top {
            m.half.get_or_insert(t);
        }
        if p.speed >= 0.9 * top {
            m.most.get_or_insert(t);
        }
    }
    m.pulsed = if gained > 0. { in_pulse / gained } else { 0. };
    m.steps = downs as f32 / 3.;
    i.thr = 0.;
    for f in 1..=60 * 4 {
        update(&mut g, &i, DT);
        if g.p().speed < 0.3 {
            m.stop.get_or_insert(f as f32 * DT);
        }
    }
    m
}

/// The measurements as lines of text, every chassis, the old drive and the new (the tools'
/// `--drive-measure`).
pub fn table() -> Vec<String> {
    let f = |o: Option<f32>| o.map_or("-".into(), |t| format!("{t:.2} S"));
    let mut out = vec![];
    for d in [Drive::Old, Drive::New] {
        out.push(format!(
            "{} DRIVE: LIFTS, FIRST FOOTFALL, 50%, 90%, STOP, PULSED, STEPS/S AT TOP",
            if d == Drive::Old { "OLD" } else { "NEW" }
        ));
        for &ch in Ch::ALL {
            let m = measure(ch, d);
            out.push(format!(
                "  {:15} {:4.1} M/S  {:7} {:7} {:7} {:7} {:7} {:3.0}% {:.1}",
                crate::data::names::chassis_name(ch),
                m.top,
                f(m.lift),
                f(m.first_down),
                f(m.half),
                f(m.most),
                f(m.stop),
                m.pulsed * 100.,
                m.steps
            ));
        }
    }
    out
}
