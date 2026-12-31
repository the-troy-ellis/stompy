//! Everything that makes a noise, synthesised in SDL's audio callback:
//! oscillator and filtered-noise voices for the one-shots, one sub-bass thump
//! voice through a soft clipper, and the continuous loops (reactor hum, jets,
//! servo, beam, the melt sizzle, the fusion scan) on a bus that ducks under
//! impacts. Positioned sounds pan by bearing and fade with distance.
//! No samples yet: they layer under this synthesis later (docs/issues.md, item 19).
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use stompy_sim::beams::{beam_mult, charge_frac, melt_frac, MELT_MAX};
use stompy_sim::data::*;
use stompy_sim::ground::Bite;
use stompy_sim::math::*;
use stompy_sim::*;

const RATE: i32 = 48000;
#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Sine,
    Saw,
    Square,
    Tri,
}
#[derive(Clone, Copy, PartialEq)]
enum Filt {
    Low,
    Band,
    High,
}
#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}
impl Biquad {
    fn set(&mut self, f: Filt, freq: f32, q: f32) {
        let w = TAU * clamp(freq, 20., RATE as f32 * 0.45) / RATE as f32;
        let (s, c) = w.sin_cos();
        let al = s / (2. * q);
        let a0 = 1. + al;
        (self.b0, self.b1, self.b2) = match f {
            Filt::Low => ((1. - c) / 2. / a0, (1. - c) / a0, (1. - c) / 2. / a0),
            Filt::High => ((1. + c) / 2. / a0, -(1. + c) / a0, (1. + c) / 2. / a0),
            Filt::Band => (al / a0, 0., -al / a0),
        };
        self.a1 = -2. * c / a0;
        self.a2 = (1. - al) / a0;
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        (self.x2, self.x1, self.y2, self.y1) = (self.x1, x, self.y1, y);
        y
    }
}
fn wave(w: Wave, ph: f32) -> f32 {
    let ph = ph - ph.floor();
    match w {
        Wave::Saw => 2. * ph - 1.,
        Wave::Square => {
            if ph < 0.5 {
                1.
            } else {
                -1.
            }
        }
        Wave::Tri => 4. * (ph - 0.5).abs() - 1.,
        Wave::Sine => (ph * TAU).sin(),
    }
}
#[derive(Clone, Copy)]
struct Osc {
    w: Wave,
    f0: f32,
    f1: f32,
    dur: f32,
    t: f32,
    vol: f32,
    pan: f32,
    delay: f32,
    ph: f32,
}
#[derive(Clone, Copy)]
struct Noise {
    f: Filt,
    f0: f32,
    f1: f32,
    dur: f32,
    t: f32,
    vol: f32,
    pan: f32,
    delay: f32,
    q: Biquad,
}
/// The loops' levels and rates: what the game asks for, eased toward in the callback.
#[derive(Clone, Copy, Default)]
struct Loops {
    hum: f32,
    hum_rate: f32,
    jet: f32,
    jet_rate: f32,
    servo: f32,
    servo_rate: f32,
    beam: f32,
    beam_k: f32,
    /// Your lasers charging (docs/specs/18-lasers.md): how loud, and how full.
    charge: f32,
    charge_k: f32,
    sizzle: f32,
    sizzle_k: f32,
    fusion: f32,
    fusion_p: f32,
    bed: f32,
    /// The digger rolling (`Digger::roll_sound`): how loud, its share of its top speed, and how
    /// much it's in a tunnel (0 out, 1 in: eased, so going in and out blends).
    roll: f32,
    roll_k: f32,
    roll_tube: f32,
    /// The digger boring (`Digger::bore_sound`): how loud, how often a bucket bites (a second),
    /// and how hard what it cuts is (0 loose to 1 bedrock).
    bore: f32,
    bore_rate: f32,
    bore_hard: f32,
}
impl Loops {
    fn ease(&mut self, to: &Loops, k: f32) {
        macro_rules! e { ($($f:ident),*) => { $(self.$f += (to.$f - self.$f) * k;)* } }
        e!(
            hum, hum_rate, jet, jet_rate, servo, servo_rate, beam, beam_k, charge, charge_k,
            sizzle, sizzle_k, fusion, fusion_p, bed, roll, roll_k, roll_tube, bore, bore_rate,
            bore_hard
        );
    }
}
pub struct Synth {
    vol: f32,
    oscs: Vec<Osc>,
    noises: Vec<Noise>,
    thump: (f32, f32, f32, f32, f32), // freq, level wanted, env, decay, phase
    duck: (f32, f32),                 // level, time since
    want: Loops,
    lp: Loops,
    ph: [f32; 12],
    jet: Biquad,
    siz: Biquad,
    beam: Biquad,
    charge: Biquad,
    bed: Biquad,
    roll: Biquad,
    bore: Biquad,
    seed: u32,
}
impl Synth {
    fn rnd(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 8_388_608. - 1.
    }
    fn duck_gain(&self) -> f32 {
        let (lvl, t) = self.duck;
        if lvl >= 1. || t < 0.25 {
            return lvl.min(1.);
        }
        let u = (t - 0.25) / 0.4;
        if u >= 1. {
            1.
        } else {
            lerp(lvl, 1., u)
        }
    }
}
impl AudioCallback for Synth {
    type Channel = f32;
    fn callback(&mut self, out: &mut [f32]) {
        let dt = 1. / RATE as f32;
        let mut n = 0usize;
        while n + 1 < out.len() {
            let (mut l, mut r, mut loops) = (0f32, 0f32, 0f32);
            self.oscs.retain_mut(|o| {
                if o.delay > 0. {
                    o.delay -= dt;
                    return true;
                }
                let u = o.t / o.dur;
                let f = o.f0 * (o.f1 / o.f0).powf(u);
                o.ph += f * dt;
                let s = wave(o.w, o.ph) * 0.0001f32.powf(u) * o.vol;
                l += s * (1. - o.pan.max(0.));
                r += s * (1. + o.pan.min(0.));
                o.t += dt;
                o.t < o.dur
            });
            let mut seed = self.seed;
            let mut rnd = || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / 8_388_608. - 1.
            };
            let tick = n.is_multiple_of(64);
            self.noises.retain_mut(|q| {
                if q.delay > 0. {
                    q.delay -= dt;
                    return true;
                }
                let u = q.t / q.dur;
                if tick {
                    q.q.set(
                        q.f,
                        q.f0 * (q.f1 / q.f0).powf(u),
                        if q.f == Filt::Band { 1.5 } else { 0.8 },
                    );
                }
                let s = q.q.run(rnd())
                    * 0.0001f32.powf(u)
                    * q.vol
                    * if q.f == Filt::Band { 2.5 } else { 1. };
                l += s * (1. - q.pan.max(0.));
                r += s * (1. + q.pan.min(0.));
                q.t += dt;
                q.t < q.dur
            });
            self.seed = seed;
            // The sub-bass thump: a sine with a 10 ms attack and its decay, through a soft clipper.
            let (freq, want, env, decay, ph) = &mut self.thump;
            if *env > 0.0002 || *want > 0. {
                if *want > 0. {
                    *env = (*env + dt / 0.01 * *want).min(*want);
                    if *env >= *want {
                        *want = 0.;
                    }
                } else {
                    *env *= 0.0001f32.powf(dt / *decay);
                }
                *ph += *freq * dt;
                let s = (2.2 * (*ph * TAU).sin() * *env).tanh() / 2.2f32.tanh();
                l += s;
                r += s;
            }
            // The loops, through the duckable bus.
            let lp = self.lp;
            self.ph[0] += 55. * lp.hum_rate * dt;
            self.ph[1] += 110.4 * lp.hum_rate * dt;
            loops +=
                (wave(Wave::Sine, self.ph[0]) * 0.7 + wave(Wave::Saw, self.ph[1]) * 0.12) * lp.hum;
            if lp.jet > 0.001 {
                if tick {
                    self.jet.set(Filt::Low, 500. + 900. * lp.jet_rate, 0.8);
                }
                let x = self.rnd();
                loops += self.jet.run(x) * lp.jet * 1.6;
            }
            if lp.servo > 0.001 {
                self.ph[2] += 70. * lp.servo_rate * dt;
                loops += wave(Wave::Tri, self.ph[2]) * lp.servo * 0.5;
            }
            if lp.beam > 0.001 {
                // The beam's bite: saw and square through a resonant lowpass, climbing with the melt.
                let base = 150. + 170. * lp.beam_k;
                self.ph[3] += base * dt;
                self.ph[4] += base * 1.505 * dt;
                if tick {
                    self.beam.set(Filt::Low, 700. + 2200. * lp.beam_k, 4.);
                }
                let x = wave(Wave::Saw, self.ph[3]) + wave(Wave::Square, self.ph[4]);
                loops += self.beam.run(x) * lp.beam * 0.5;
            }
            if lp.charge > 0.001 {
                // The charge: a saw and a sine a fifth up, rising as it fills, through a lowpass
                // that opens with it; a steady note when full.
                let base = 110. + 330. * lp.charge_k;
                self.ph[10] += base * dt;
                self.ph[11] += base * 1.5 * dt;
                if tick {
                    self.charge.set(Filt::Low, 500. + 2500. * lp.charge_k, 3.);
                }
                let x = wave(Wave::Saw, self.ph[10]) + wave(Wave::Sine, self.ph[11]);
                loops += self.charge.run(x) * lp.charge * 0.5;
            }
            if lp.sizzle > 0.001 {
                // Being melted: gritty filtered noise over a low saw.
                if tick {
                    self.siz.set(Filt::Band, 420. + 1300. * lp.sizzle_k, 1.6);
                }
                self.ph[5] += (55. + 45. * lp.sizzle_k) * dt;
                let x = self.rnd();
                loops += (self.siz.run(x) * 2. + wave(Wave::Saw, self.ph[5]) * 0.3) * lp.sizzle;
            }
            if lp.fusion > 0.001 {
                // The scan: a triangle rising with it, chopped by a square that speeds up.
                self.ph[6] += (320. + 1100. * lp.fusion_p * lp.fusion_p) * dt;
                self.ph[2] += (6. + 22. * lp.fusion_p) * dt;
                loops += wave(Wave::Tri, self.ph[6])
                    * (1. + 0.75 * wave(Wave::Square, self.ph[2]))
                    * lp.fusion;
            }
            if lp.bed > 0.001 {
                if n.is_multiple_of(128) {
                    self.bed.set(Filt::Low, 320., 0.7);
                }
                let x = self.rnd();
                loops += self.bed.run(x) * lp.bed;
            }
            if lp.roll > 0.001 {
                // The digger rolling: one smooth rumble (no ticks), deeper and darker slow,
                // higher and brighter fast; in a tunnel, airier, the walls close round it.
                if tick {
                    let (k, t) = (lp.roll_k, lp.roll_tube);
                    let f = (110. + 240. * k) * (1. - t) + (380. + 1300. * k) * t;
                    self.roll.set(Filt::Low, f, 0.8 + 0.6 * t);
                }
                self.ph[7] += (36. + 34. * lp.roll_k) * dt;
                let x = self.rnd();
                loops += (self.roll.run(x) * 1.5 + wave(Wave::Sine, self.ph[7]) * 0.45) * lp.roll;
            }
            if lp.bore > 0.001 {
                // The digger boring: a deep rumble of earth giving way, chugging as each bucket
                // comes round and bites; darker in loose ground, grittier in rock; and a sub-bass
                // growl under it. No ticks: the bites' thuds land on top (`Sfx::Bore`).
                if tick {
                    self.bore.set(Filt::Low, 120. + 260. * lp.bore_hard, 0.9);
                }
                self.ph[8] += lp.bore_rate * dt;
                self.ph[9] += (38. + 12. * lp.bore_hard) * dt;
                let c = 0.5 + 0.5 * wave(Wave::Sine, self.ph[8]);
                let chug = 0.45 + 0.55 * c * c;
                let x = self.rnd();
                loops +=
                    (self.bore.run(x) * 2.2 + wave(Wave::Sine, self.ph[9]) * 0.5) * chug * lp.bore;
            }
            let dg = self.duck_gain();
            self.duck.1 += dt;
            out[n] = ((l + loops * dg) * self.vol).tanh();
            out[n + 1] = ((r + loops * dg) * self.vol).tanh();
            n += 2;
        }
        let want = self.want;
        self.lp.ease(&want, 0.02);
    }
}

pub struct Audio {
    dev: Option<AudioDevice<Synth>>,
    ear: V3,
    ear_yaw: f32,
}
impl Audio {
    pub fn new(sdl: &sdl2::Sdl, vol: f32) -> Audio {
        let synth = Synth {
            vol,
            oscs: vec![],
            noises: vec![],
            thump: (55., 0., 0., 0.2, 0.),
            duck: (1., 1.),
            want: Loops::default(),
            lp: Loops::default(),
            ph: [0.; 12],
            jet: Biquad::default(),
            siz: Biquad::default(),
            beam: Biquad::default(),
            charge: Biquad::default(),
            bed: Biquad::default(),
            roll: Biquad::default(),
            bore: Biquad::default(),
            seed: 12345,
        };
        let dev = sdl.audio().and_then(|a| {
            a.open_playback(
                None,
                &AudioSpecDesired {
                    freq: Some(RATE),
                    channels: Some(2),
                    samples: Some(512),
                },
                |_| synth,
            )
        });
        match &dev {
            Ok(d) => d.resume(),
            Err(e) => eprintln!("audio: {e} (silent)"),
        }
        Audio {
            dev: dev.ok(),
            ear: V3::ZERO,
            ear_yaw: 0.,
        }
    }
    fn with(&mut self, f: impl FnOnce(&mut Synth)) {
        if let Some(d) = &mut self.dev {
            f(&mut d.lock());
        }
    }
    pub fn set_volume(&mut self, v: f32) {
        self.with(|s| s.vol = v);
    }
    pub fn listener(&mut self, ear: V3, yaw: f32) {
        self.ear = ear;
        self.ear_yaw = yaw;
    }
    /// Where a sound is, from the cockpit: `reach` is how far it carries at full volume. None: too faint.
    fn spatial(&self, at: Option<V3>, reach: f32) -> Option<(f32, f32)> {
        let Some(at) = at else { return Some((1., 0.)) };
        let d = at - self.ear;
        let dist = d.len();
        let g = if dist <= reach {
            1.
        } else {
            reach / (reach + 1.4 * (dist - reach))
        };
        if g < 0.02 {
            return None;
        }
        let rel = wrap(d.x.atan2(d.z) - self.ear_yaw);
        Some((g, clamp(-rel.sin() * (dist / 10.).min(1.), -1., 1.) * 0.85))
    }
    /// The recipes (the reference's synthesis halves; samples layer on top later).
    pub fn sfx(&mut self, sfx: Sfx, at: Option<V3>) {
        let reach = match sfx {
            Sfx::Boom { big: true } => 90.,
            Sfx::Boom { big: false } => 40.,
            Sfx::Step { .. } => 12.,
            Sfx::Fusion => 120.,
            Sfx::Bonker => 80.,
            Sfx::Wreck => 100.,
            Sfx::Bite(_) | Sfx::Collapse => 140.,
            Sfx::Crunch(_) => 90.,
            Sfx::Crumple(_) => 120.,
            Sfx::FlameOut(_) | Sfx::Lit(_) => 160.,
            Sfx::Douse => 60.,
            Sfx::Settle => 50.,
            Sfx::Shop(_) => 55.,
            _ => 35.,
        };
        let Some((g, pan)) = self.spatial(at, reach) else {
            return;
        };
        use Filt::*;
        use Wave::*;
        let mut os: Vec<(Wave, f32, f32, f32, f32, f32)> = vec![];
        let mut ns: Vec<(f32, f32, f32, f32, Filt, f32)> = vec![];
        match sfx {
            // A lance: a crack (a burst of bright noise and a falling sine) with a sizzle in its tail.
            Sfx::Laser { small } => {
                let k = if small { 0.65 } else { 1. };
                ns.push((0.05, 0.3 * k, 5200., 2500., High, 0.));
                ns.push((0.45 * k, 0.12 * k, 2600., 700., Band, 0.03));
                os.extend([
                    // (a deep thud under the crack: the gun slamming back)
                    (Sine, 120., 34., 0.3 * k, 0.34 * k, 0.),
                    (Sine, 1500. / k, 140., 0.12, 0.22 * k, 0.),
                    (Saw, 900. / k, 90., 0.08, 0.08 * k, 0.),
                ]);
            }
            // Full: two bright pips.
            Sfx::Full => {
                os.push((Square, 1320., 1320., 0.04, 0.05, 0.));
                os.push((Square, 1980., 1980., 0.07, 0.05, 0.05));
            }
            // Let go too soon: a short dull tick.
            Sfx::Fizzle => {
                os.push((Square, 260., 200., 0.03, 0.04, 0.));
                ns.push((0.06, 0.03, 1800., 900., Band, 0.));
            }
            Sfx::Cannon => {
                os.push((Sine, 110., 32., 0.32, 0.3, 0.)); // a thunk first and a bang second
                ns.push((0.35, 0.3, 900., 80., Low, 0.));
            }
            Sfx::Thunderclap => {
                os.extend([
                    (Saw, 1400., 90., 0.4, 0.22, 0.),
                    (Sine, 55., 30., 0.6, 0.35, 0.03),
                ]);
                ns.push((0.14, 0.4, 4200., 900., Band, 0.));
            }
            Sfx::Bonker => {
                os.extend([
                    (Sine, 70., 24., 0.5, 0.45, 0.),
                    (Tri, 920., 860., 0.35, 0.06, 0.),
                ]);
                ns.push((0.45, 0.35, 700., 60., Low, 0.));
            }
            Sfx::Peashooter => ns.push((0.05, 0.12, 2500., 900., Band, 0.)),
            Sfx::Toaster => {
                ns.push((0.5, 0.25, 900., 250., Low, 0.));
                os.push((Square, 180., 90., 0.06, 0.05, 0.));
            }
            Sfx::Missile => ns.push((0.7, 0.12, 3000., 400., Band, 0.)),
            Sfx::Boom { big } => {
                if big {
                    os.push((Sine, 70., 25., 1.2, 0.4, 0.));
                    ns.push((1.6, 0.6, 700., 40., Low, 0.));
                } else {
                    os.push((Sine, 120., 25., 0.4, 0.25, 0.));
                    ns.push((0.6, 0.25, 1200., 40., Low, 0.));
                }
            }
            Sfx::Clang(sec) => {
                // Arms ring high, legs thud, the torso is dull.
                let rate = if sec.is_arm() {
                    1.4
                } else if sec.is_leg() {
                    0.9
                } else {
                    0.75
                };
                os.push((Square, 240. * rate, 120. * rate, 0.12, 0.05, 0.));
                ns.push((0.15, 0.15, 4000., 800., High, 0.));
                if !sec.is_arm() {
                    os.push((
                        Sine,
                        if sec.is_leg() { 70. } else { 55. },
                        30.,
                        0.2,
                        0.12,
                        0.,
                    ));
                }
            }
            Sfx::Step { vol, scale } => {
                // Felt more than heard: a short sub-bass thump, deeper for a bigger mech.
                let v = vol * if at.is_some() { 0.55 } else { 1. };
                os.push((Sine, 72. / scale.max(0.5), 36., 0.16, 0.14 * v, 0.));
                ns.push((0.07, 0.035 * v, 170., 60., Low, 0.));
            }
            Sfx::Land(f) => {
                os.push((Sine, 62., 28., 0.32, 0.22 * f, 0.));
                ns.push((0.14, 0.08 * f, 200., 50., Low, 0.));
            }
            Sfx::Blastoff(c) => {
                os.push((Sine, 70., 20., 0.8, 0.4 * (0.5 + c), 0.));
                ns.push((0.7, 0.25 + 0.2 * c, 1400., 200., Low, 0.));
            }
            // A dash: a short low cough of the jets, brighter than the blastoff's roar, and a
            // rattle of the hull; or nothing to dash with: a flat tick.
            Sfx::Dash(true) => {
                os.push((Sine, 85., 32., 0.28, 0.32, 0.));
                os.push((Square, 150., 110., 0.06, 0.05, 0.02));
                ns.push((0.3, 0.3, 2600., 300., Low, 0.));
            }
            Sfx::Dash(false) => os.push((Square, 210., 200., 0.04, 0.04, 0.)),
            // Fuel enough to dash again: a soft click.
            // A hopper's springs letting go: a deep note bent upward, a rattle of its coils after.
            Sfx::Spring(k) => {
                let k = k.min(2.);
                os.push((Sine, 48., 48. + 62. * k, 0.24, 0.24 * k.sqrt(), 0.));
                os.push((Square, 170., 240., 0.05, 0.025 * k, 0.03));
                os.push((Square, 210., 280., 0.05, 0.018 * k, 0.1));
                ns.push((0.12, 0.09 * k, 500., 160., Low, 0.));
            }
            Sfx::DashBack => os.push((Sine, 1500., 1400., 0.03, 0.035, 0.)),
            Sfx::Punch { hit: true } => {
                os.push((Sine, 90., 30., 0.3, 0.3, 0.));
                ns.push((0.2, 0.3, 600., 100., Low, 0.));
            }
            Sfx::Punch { hit: false } => ns.push((0.25, 0.08, 1200., 300., Band, 0.)),
            // The chain: a rattle of links paying out with a whoosh, or reeling in, slower.
            Sfx::Chain { back } => {
                let (n, gap) = if back { (10, 0.06) } else { (8, 0.035) };
                for k in 0..n {
                    let f = if back { 2600. } else { 3300. };
                    ns.push((0.03, 0.2, f, f * 0.75, Band, k as f32 * gap));
                }
                if !back {
                    ns.push((0.3, 0.12, 1500., 350., Band, 0.));
                }
            }
            // A wrecking ball landing: the deepest thump, a crunch, and the metal ringing.
            Sfx::Wreck => {
                os.push((Sine, 62., 20., 1.1, 0.6, 0.));
                os.push((Square, 170., 80., 0.16, 0.16, 0.));
                ns.push((0.55, 0.6, 2200., 70., Low, 0.));
                ns.push((0.22, 0.32, 5200., 1800., Band, 0.));
                os.push((Sine, 740., 732., 1.0, 0.07, 0.02));
                os.push((Sine, 1133., 1121., 0.8, 0.05, 0.02));
            }
            // Your own head ringing after one: a thin high whine and static, fading.
            Sfx::Ring => {
                os.push((Sine, 2900., 2830., 1.9, 0.06, 0.08));
                ns.push((0.7, 0.07, 6500., 3000., Band, 0.05));
            }
            Sfx::Whine => os.extend([
                (Saw, 320., 1500., 0.26, 0.05, 0.),
                (Sine, 160., 900., 0.26, 0.06, 0.),
            ]),
            Sfx::Powerdown => os.push((Saw, 220., 30., 1.6, 0.05, 0.)),
            Sfx::Powerup => os.push((Sine, 60., 240., 0.8, 0.06, 0.)),
            Sfx::Beep => os.push((Square, 1200., 1190., 0.06, 0.03, 0.)),
            Sfx::Lock => os.extend([
                (Square, 1500., 1500., 0.04, 0.03, 0.),
                (Square, 2200., 2200., 0.05, 0.03, 0.05),
            ]),
            Sfx::FusionCrack => {
                os.extend([
                    (Saw, 2600., 180., 0.35, 0.12, 0.),
                    (Square, 1400., 90., 0.4, 0.05, 0.),
                ]);
                ns.push((0.25, 0.25, 6000., 900., High, 0.));
            }
            Sfx::Fusion => {
                os.extend([
                    (Saw, 2200., 50., 1.3, 0.12, 0.),
                    (Sine, 90., 20., 1.6, 0.5, 0.),
                ]);
                ns.push((1.6, 0.6, 700., 40., Low, 0.));
            }
            // A bite out of the ground (docs/specs/09-ground.md), by what it bit.
            Sfx::Bite(b) => match b {
                // Loose ground: a soft hiss and a spray.
                Bite::Loose => {
                    ns.push((0.45, 0.22, 3800., 1200., High, 0.));
                    ns.push((0.25, 0.12, 500., 120., Low, 0.));
                }
                // Earth: a thud.
                Bite::Earth => {
                    os.push((Sine, 85., 32., 0.28, 0.3, 0.));
                    ns.push((0.3, 0.25, 700., 90., Low, 0.));
                }
                // Rock: a crack, then chips.
                Bite::Rock => {
                    ns.push((0.07, 0.35, 5200., 1800., Band, 0.));
                    os.push((Square, 260., 130., 0.08, 0.06, 0.));
                    os.push((Sine, 70., 30., 0.25, 0.25, 0.));
                    for k in 0..4 {
                        ns.push((0.03, 0.08, 3600., 2400., Band, 0.09 + k as f32 * 0.07));
                    }
                }
                // Bedrock: a dull clank; it doesn't give.
                Bite::Bedrock => {
                    os.push((Square, 150., 135., 0.22, 0.09, 0.));
                    os.push((Sine, 52., 40., 0.4, 0.3, 0.));
                }
                // Old scrap: a clang and a rattle.
                Bite::Scrap => {
                    os.push((Square, 420., 395., 0.2, 0.07, 0.));
                    os.push((Tri, 655., 640., 0.35, 0.05, 0.02));
                    os.push((Sine, 80., 35., 0.25, 0.22, 0.));
                    for k in 0..3 {
                        ns.push((0.04, 0.07, 2800., 1900., Band, 0.12 + k as f32 * 0.09));
                    }
                }
            },
            // The digger boring: each bucket's bite, a low chunk of what it cut, over the
            // boring's rumble (the loop). Thuds, not clicks: long enough and low enough to run
            // together into a churn ("rumbly digging, not clicking").
            Sfx::Bore(b) => match b {
                Bite::Loose => {
                    ns.push((0.22, 0.09, 700., 180., Low, 0.));
                    os.push((Sine, 62., 40., 0.14, 0.08, 0.));
                }
                Bite::Earth => {
                    os.push((Sine, 72., 36., 0.22, 0.16, 0.));
                    ns.push((0.2, 0.11, 420., 90., Low, 0.));
                }
                Bite::Rock | Bite::Bedrock => {
                    os.push((Sine, 82., 38., 0.2, 0.16, 0.));
                    ns.push((0.12, 0.08, 1500., 600., Band, 0.));
                    ns.push((0.22, 0.1, 380., 80., Low, 0.02));
                }
                Bite::Scrap => {
                    os.push((Sine, 76., 38., 0.2, 0.15, 0.));
                    os.push((Square, 190., 170., 0.06, 0.025, 0.));
                    ns.push((0.2, 0.1, 450., 100., Low, 0.));
                }
            },
            // Settling into a new layer: a clunk.
            Sfx::Layer => {
                os.push((Sine, 95., 50., 0.18, 0.22, 0.));
                os.push((Square, 300., 220., 0.05, 0.04, 0.));
            }
            // Up through the roof: a rush of earth rising.
            Sfx::Burst => {
                ns.push((0.5, 0.35, 600., 3000., Band, 0.));
                os.push((Sine, 60., 120., 0.3, 0.25, 0.));
            }
            // Landing after it: the biggest thunk it makes, and its shields clacking open.
            Sfx::Pop => {
                os.push((Sine, 64., 22., 0.7, 0.55, 0.));
                ns.push((0.4, 0.4, 900., 50., Low, 0.));
                os.push((Square, 520., 500., 0.05, 0.05, 0.12));
                os.push((Square, 610., 590., 0.05, 0.05, 0.18));
            }
            // Curling up: the shields' plates clacking shut, down, and a thud as the ball closes.
            Sfx::Curl(true) => {
                os.push((Square, 560., 520., 0.04, 0.05, 0.));
                os.push((Square, 470., 430., 0.04, 0.05, 0.06));
                os.push((Sine, 110., 60., 0.16, 0.2, 0.1));
            }
            // Standing up: the plates clacking open, up.
            Sfx::Curl(false) => {
                os.push((Square, 430., 470., 0.04, 0.05, 0.));
                os.push((Square, 520., 560., 0.04, 0.05, 0.07));
                os.push((Sine, 80., 120., 0.12, 0.12, 0.));
            }
            // Spinning up: a grain of grind, higher and louder the further it's spun.
            Sfx::Rev(k) => {
                let f = 70. + 260. * k;
                os.push((Saw, f, f * 1.08, 0.1, 0.04 + 0.05 * k, 0.));
                ns.push((
                    0.08,
                    0.04 + 0.05 * k,
                    900. + 2600. * k,
                    1200. + 2600. * k,
                    Band,
                    0.,
                ));
            }
            // Let go: a thump and a rising whoosh, bigger the harder it was spun.
            Sfx::Boost(k) => {
                os.push((Sine, 75., 30., 0.35, 0.2 + 0.3 * k, 0.));
                ns.push((0.45, 0.15 + 0.25 * k, 500., 3500., Band, 0.));
                os.push((Saw, 180. + 200. * k, 700. + 400. * k, 0.25, 0.06, 0.));
            }
            // The rush of speed: rolling over the ground, a low rumble of grit; through a tube, a
            // whoosh, higher and louder the faster.
            // Something tipped into a furnace: a deep glug, a bubble, a spit of sparks; bigger
            // for bigger things.
            Sfx::Smelt(k) => {
                os.push((Sine, 120., 55., 0.28, 0.12 + 0.25 * k, 0.));
                os.push((Sine, 280., 520., 0.06, 0.04 + 0.04 * k, 0.12));
                ns.push((0.18, 0.04 + 0.1 * k, 5200., 2600., Band, 0.05));
            }
            // A building placed: a firm clunk; nowhere to place it, a light clack.
            Sfx::Place(true) => {
                os.push((Square, 300., 220., 0.06, 0.1, 0.));
                os.push((Sine, 120., 70., 0.16, 0.18, 0.));
            }
            Sfx::Place(false) => {
                os.push((Square, 520., 430., 0.05, 0.06, 0.));
                ns.push((0.04, 0.06, 3500., 1800., Band, 0.));
            }
            // A layer printed: a hiss of the nozzle and a tick.
            Sfx::Print => {
                ns.push((0.09, 0.035, 4200., 3000., Band, 0.));
                os.push((Square, 1500., 1450., 0.02, 0.025, 0.06));
            }
            // A storey or the temple printed and settling (or a part on a demigod being made):
            // a clank and a soft thump, deeper for bigger.
            Sfx::Raise(k) => {
                os.push((Square, 260., 190., 0.08, 0.06 + 0.05 * k, 0.));
                os.push((Sine, 85., 38., 0.32, 0.15 + 0.3 * k, 0.03));
                ns.push((0.25, 0.04 + 0.08 * k, 500., 120., Low, 0.04));
            }
            // A demigod walking out of its temple: the gantry's clank, a deep thump, and a crowd's
            // chirps.
            Sfx::Birth => {
                os.push((Square, 220., 150., 0.12, 0.1, 0.));
                os.push((Sine, 60., 28., 0.7, 0.55, 0.05));
                for k in 0..3 {
                    let d = 0.35 + k as f32 * 0.11;
                    os.push((Sine, 800. + 90. * k as f32, 1150., 0.08, 0.05, d));
                }
            }
            // A pick in BUILD: a dry tick.
            Sfx::Pick => os.push((Square, 700., 700., 0.03, 0.04, 0.)),
            // The digger's bucket biting into a wall it climbs: a short gritty scrape and a clink.
            Sfx::Climb(k) => {
                ns.push((0.07, 0.06 + 0.05 * k, 2200., 700., Band, 0.));
                os.push((Square, 380. + 120. * k, 300., 0.04, 0.03, 0.));
            }
            // Into a demigod from the surgeon: a rising sweep that drops into a seat-thump.
            Sfx::StepIn => {
                os.push((Sine, 220., 880., 0.22, 0.08, 0.));
                os.push((Sine, 90., 40., 0.3, 0.3, 0.2));
            }
            // Into the digger: the same, an octave down and with more in the seat.
            Sfx::StepDig => {
                os.push((Sine, 110., 440., 0.26, 0.09, 0.));
                os.push((Sine, 62., 30., 0.38, 0.38, 0.22));
            }
            // Back up to the surgeon: a falling sweep and a soft clunk.
            Sfx::StepOut => {
                os.push((Sine, 880., 220., 0.25, 0.07, 0.));
                os.push((Square, 260., 200., 0.06, 0.05, 0.22));
            }
            // At home, bending to look at something: a servo's two short notes, the second going up,
            // lower the bigger it is, with a little gear noise under them.
            Sfx::Nosy(scale) => {
                let f = 330. / scale.max(0.5);
                os.push((Square, f, f * 1.12, 0.11, 0.022, 0.));
                os.push((Square, f * 1.2, f * 1.7, 0.2, 0.026, 0.14));
                ns.push((0.32, 0.02, 1500., 2300., Band, 0.));
            }
            // Ramming a demigod: a deep hollow boom of the ball's shields on its plates, and a
            // rattle.
            Sfx::Ram(k) => {
                os.push((Sine, 90., 38., 0.45, 0.3 + 0.3 * k, 0.));
                os.push((Square, 240., 150., 0.18, 0.08 + 0.06 * k, 0.));
                ns.push((0.3, 0.2 + 0.2 * k, 1400., 300., Band, 0.));
            }
            // The digger hitting a chunk of ore (docs/specs/19-ore-and-the-third-body.md): a clang
            // that rings, over a deep thump. It doesn't give.
            Sfx::Clonk(k) => {
                os.push((Sine, 84., 30., 0.5, 0.25 + 0.3 * k, 0.));
                os.push((Square, 330., 318., 0.25, 0.05 + 0.05 * k, 0.));
                os.push((Tri, 742., 735., 0.7, 0.05 + 0.04 * k, 0.));
                os.push((Sine, 1187., 1180., 0.9, 0.03, 0.01));
                ns.push((0.06, 0.2 + 0.15 * k, 4200., 1500., Band, 0.));
            }
            // A chunk cut free, landing: a deep thud, its ring under it, the ground after.
            Sfx::Drop(k) => {
                os.push((Sine, 62., 20., 0.6 + 0.3 * k, 0.35 + 0.35 * k, 0.));
                os.push((Tri, 290., 284., 0.6, 0.04 + 0.04 * k, 0.02));
                ns.push((0.35 + 0.3 * k, 0.25 + 0.2 * k, 900., 60., Low, 0.));
                for j in 0..4 {
                    ns.push((0.05, 0.08 * k, 1800., 900., Band, 0.18 + j as f32 * 0.09));
                }
            }
            // A chunk dug out enough to work: two bright notes and a shimmer.
            Sfx::Bare => {
                os.push((Sine, 1568., 1568., 0.9, 0.07, 0.));
                os.push((Sine, 2349., 2349., 0.8, 0.05, 0.08));
                ns.push((0.25, 0.03, 6500., 9000., High, 0.));
            }
            // Tiny robots under the digger: a tinny crunch and a squeak, more for more.
            Sfx::Squish(n) => {
                let k = n.min(5) as f32;
                ns.push((0.12, 0.12 + 0.03 * k, 2600., 900., Band, 0.));
                os.push((Square, 900., 300., 0.08, 0.05, 0.));
                os.push((Sine, 1400., 2200., 0.06, 0.03, 0.05));
            }
            // A piece of ore mined: a small tink.
            Sfx::Mined => os.push((Square, 1250., 1180., 0.05, 0.04, 0.)),
            // One more joins a camp: two rising chirps.
            Sfx::Grow => {
                os.push((Sine, 700., 900., 0.07, 0.05, 0.));
                os.push((Sine, 900., 1200., 0.07, 0.05, 0.09));
            }
            // Ore sensed near: a clear chime, higher and louder the nearer.
            // A fork in the tunnel ahead: two bright notes, rising, like a station's chime.
            Sfx::Fork => {
                os.push((Sine, 660., 660., 0.12, 0.08, 0.));
                os.push((Sine, 990., 990., 0.16, 0.07, 0.09));
            }
            Sfx::Ping(k) => {
                os.push((
                    Sine,
                    880. + 440. * k,
                    880. + 440. * k,
                    0.18,
                    0.03 + 0.05 * k,
                    0.,
                ));
                os.push((
                    Sine,
                    1320. + 660. * k,
                    1320. + 660. * k,
                    0.12,
                    0.015 + 0.02 * k,
                    0.03,
                ));
            }
            // Tiny robots cheering: a flurry of little rising beeps, more for more of them.
            Sfx::Chirp(k) => {
                for j in 0..(2. + 3. * k) as usize {
                    let f = 1100. + 180. * j as f32;
                    os.push((Square, f, f * 1.25, 0.05, 0.02 + 0.02 * k, j as f32 * 0.045));
                }
            }
            // A camp cheering you: a chorus of up to six, each its own two notes, rising.
            Sfx::Cheer(k) => {
                let n = 2 + (4. * k).round() as usize;
                for j in 0..n {
                    let f = 760. + 137. * ((j * 5) % 7) as f32;
                    let at = 0.03 * j as f32;
                    os.push((Square, f, f * 1.3, 0.12, 0.025, at));
                    os.push((Square, f * 1.3, f * 1.65, 0.24, 0.028, at + 0.13));
                }
            }
            // It turns afraid: one high squeal, falling away.
            Sfx::Squeal => {
                os.push((Square, 2300., 1500., 0.32, 0.045, stompy_sim::mood::BEAT));
                os.push((Sine, 2450., 1350., 0.36, 0.05, stompy_sim::mood::BEAT));
            }
            // Feet pattering, running from you: a few dry ticks.
            Sfx::Patter(k) => {
                for j in 0..(2. + 4. * k) as usize {
                    let at = j as f32 * 0.035;
                    ns.push((0.018, 0.05 + 0.04 * k, 3200., 1800., Band, at));
                }
            }
            // Loose ground sliding into a hole: a long soft hiss.
            Sfx::Settle => ns.push((0.9, 0.05, 2600., 900., High, 0.)),
            // A shop's thump: a press for legs, a big slow one for bodies, a rap for weapons.
            Sfx::Shop(k) => {
                let (f, len, v) =
                    [(92., 0.16, 0.16), (58., 0.26, 0.24), (150., 0.09, 0.1)][k.min(2) as usize];
                os.push((Sine, f, f * 0.55, len, v, 0.));
                os.push((Square, f * 3.1, f * 2.4, 0.03, 0.02, 0.));
                ns.push((0.12, 0.018, 3800., 2400., Band, 0.05));
            }
            // Ground cut free coming down: a low rumble and a crunch.
            Sfx::Collapse => {
                os.push((Sine, 58., 26., 0.6, 0.35, 0.));
                ns.push((0.6, 0.35, 900., 60., Low, 0.));
            }
            // A storey giving way (docs/specs/17-breaking-buildings.md): a crack of plate, a
            // crunch, then the stack's thud in the sub-bass, deeper for more coming down.
            Sfx::Crunch(k) => {
                os.push((Square, 340., 120., 0.07, 0.08 + 0.05 * k, 0.));
                ns.push((0.22, 0.16 + 0.12 * k, 2400., 300., Low, 0.));
                os.push((Sine, 70., 30., 0.35 + 0.2 * k, 0.25 + 0.3 * k, 0.09));
            }
            // A plate pushed in: a tinny clank. Plates knocked out: a bang, a tear, the plate
            // ringing as it goes.
            Sfx::Dent => {
                os.push((Square, 620., 380., 0.05, 0.05, 0.));
                ns.push((0.04, 0.09, 2600., 1200., Band, 0.));
            }
            Sfx::Plate(k) => {
                ns.push((0.12 + 0.08 * k, 0.16 + 0.1 * k, 3400., 500., Low, 0.));
                os.push((Square, 520., 210., 0.09, 0.07 + 0.03 * k, 0.));
                os.push((Sine, 880., 640., 0.3, 0.06, 0.05));
                os.push((Sine, 90., 45., 0.16, 0.18 + 0.16 * k, 0.));
            }
            // A storey catching: a whoomp, the air going in.
            Sfx::Catch => {
                ns.push((0.5, 0.22, 200., 900., Low, 0.04));
                os.push((Sine, 48., 80., 0.4, 0.26, 0.04));
            }
            // A plate put back: a hiss and a clank. A piece cut off: a grind and a clunk.
            Sfx::Mend => {
                ns.push((0.18, 0.06, 5200., 3600., Band, 0.));
                os.push((Square, 440., 400., 0.05, 0.05, 0.14));
            }
            Sfx::Cut => {
                ns.push((0.35, 0.12, 3800., 1900., Band, 0.));
                os.push((Square, 180., 90., 0.12, 0.09, 0.3));
                os.push((Sine, 70., 40., 0.14, 0.2, 0.3));
            }
            // An ember taken: a warm rising hum. A stamp: a thud and a hiss. A flame out: a long
            // hiss falling away. One catching: a whoomp. The alarm: two flat notes, twice.
            Sfx::Ember => {
                ns.push((0.5, 0.08, 900., 2600., Band, 0.));
                os.push((Sine, 110., 220., 0.5, 0.2, 0.));
                os.push((Tri, 330., 440., 0.35, 0.08, 0.15));
            }
            Sfx::Douse => {
                os.push((Sine, 85., 32., 0.3, 0.45, 0.));
                ns.push((0.12, 0.25, 900., 200., Low, 0.));
                ns.push((0.7, 0.12, 5200., 2200., Band, 0.08));
            }
            Sfx::FlameOut(k) => {
                ns.push((1.8 * k + 0.4, 0.2, 6000., 500., Band, 0.));
                os.push((Sine, 90., 28., 1.6 * k + 0.3, 0.35 * k, 0.05));
            }
            Sfx::Lit(k) => {
                ns.push((1.1 * k + 0.3, 0.35 * k, 300., 2600., Low, 0.));
                os.push((Sine, 42., 95., 0.35, 0.5 * k, 0.));
                os.push((Sine, 95., 36., 0.9, 0.4 * k, 0.3));
            }
            Sfx::Alarm => {
                for j in 0..4 {
                    let f = if j % 2 == 0 { 520. } else { 390. };
                    os.push((Square, f, f, 0.26, 0.1, 0.3 * j as f32));
                }
            }
            // The nearest fire: one crackle.
            Sfx::Crackle => {
                ns.push((0.012, 0.1, 4200., 2200., Band, 0.));
                ns.push((0.16, 0.025, 500., 300., Low, 0.));
            }
            // A home flattened from the air: a long crunch, clanks in it, a deep thump.
            Sfx::Crumple(k) => {
                ns.push((0.7 + 0.3 * k, 0.3 + 0.15 * k, 2000., 120., Low, 0.));
                for j in 0..3 {
                    let d = 0.05 + 0.12 * j as f32;
                    os.push((Square, 300. - 50. * j as f32, 110., 0.06, 0.07, d));
                }
                os.push((Sine, 55., 24., 0.7 + 0.3 * k, 0.4 + 0.25 * k, 0.04));
            }
        }
        self.with(|s| {
            for (w, f0, f1, dur, vol, delay) in os {
                if vol * g > 0.003 && s.oscs.len() < 40 {
                    s.oscs.push(Osc {
                        w,
                        f0,
                        f1,
                        dur,
                        t: 0.,
                        vol: vol * g,
                        pan,
                        delay,
                        ph: 0.,
                    });
                }
            }
            for (dur, vol, f0, f1, f, delay) in ns {
                if vol * g > 0.003 && s.noises.len() < 20 {
                    let mut q = Biquad::default();
                    q.set(f, f0, 1.);
                    s.noises.push(Noise {
                        f,
                        f0,
                        f1,
                        dur,
                        t: 0.,
                        vol: vol * g,
                        pan,
                        delay,
                        q,
                    });
                }
            }
        });
    }
    /// The feel table's bass and duck: heavier is lower, longer, louder; the loops dip under it.
    pub fn thump(&mut self, bass: f32, duck: f32, at: Option<V3>) {
        let sp = self.spatial(at, 40.);
        self.with(|s| {
            if let (true, Some((g, _))) = (bass > 0.03, sp) {
                let b = clamp(bass * g, 0., 1.5);
                s.thump.0 = 60. - 15. * b.min(1.);
                s.thump.3 = 0.15 + 0.25 * b.min(1.);
                s.thump.1 = s.thump.2.max((0.5 * b + 0.15 * b * b).min(1.));
            }
            if duck > 0.02 {
                let lvl = 1. - duck.min(0.95);
                if lvl < s.duck_gain() {
                    s.duck = (lvl, 0.);
                }
            }
        });
    }
    pub fn fusion(&mut self, on: bool, p: f32) {
        self.with(|s| {
            s.want.fusion = if on { 0.04 } else { 0. };
            s.want.fusion_p = p;
        });
    }
    /// The cockpit voice's two-note blip under a line of text (until recorded lines exist).
    pub fn chirp(&mut self) {
        self.with(|s| {
            s.oscs.push(Osc {
                w: Wave::Square,
                f0: 880.,
                f1: 880.,
                dur: 0.05,
                t: 0.,
                vol: 0.02,
                pan: 0.,
                delay: 0.,
                ph: 0.,
            });
            s.oscs.push(Osc {
                w: Wave::Square,
                f0: 660.,
                f1: 660.,
                dur: 0.07,
                t: 0.,
                vol: 0.02,
                pan: 0.,
                delay: 0.06,
                ph: 0.,
            });
        });
    }
    pub fn click(&mut self) {
        self.with(|s| {
            s.oscs.push(Osc {
                w: Wave::Sine,
                f0: 90.,
                f1: 40.,
                dur: 0.12,
                t: 0.,
                vol: 0.2,
                pan: 0.,
                delay: 0.,
                ph: 0.,
            });
            s.oscs.push(Osc {
                w: Wave::Square,
                f0: 700.,
                f1: 500.,
                dur: 0.04,
                t: 0.,
                vol: 0.02,
                pan: 0.,
                delay: 0.,
                ph: 0.,
            });
        });
    }
    /// A tiny robot's own foot (docs/specs/29-legends.md): a tick, one foot a little higher.
    pub fn patter(&mut self, left: bool) {
        let f = if left { 1250. } else { 1040. };
        self.blip(Wave::Sine, f, f * 0.6, 0.028, 0.05, 0.);
    }
    /// A tiny robot's cheer: two notes up, `loud` 0 to 1.
    pub fn cheer(&mut self, loud: f32) {
        self.blip(Wave::Square, 620., 780., 0.09, 0.035 * loud, 0.);
        self.blip(Wave::Square, 830., 1180., 0.16, 0.035 * loud, 0.1);
    }
    fn blip(&mut self, w: Wave, f0: f32, f1: f32, dur: f32, vol: f32, delay: f32) {
        self.with(|s| {
            if s.oscs.len() < 40 {
                s.oscs.push(Osc {
                    w,
                    f0,
                    f1,
                    dur,
                    t: 0.,
                    vol,
                    pan: 0.,
                    delay,
                    ph: 0.,
                })
            }
        });
    }
    /// A page printing (docs/specs/28-printed-in-dots.md): a line's short buzz, and the thunk as
    /// the last one lands.
    pub fn print_line(&mut self, last: bool) {
        self.with(|s| {
            let mut osc = |w, f0, f1, dur, vol| {
                if s.oscs.len() < 40 {
                    s.oscs.push(Osc {
                        w,
                        f0,
                        f1,
                        dur,
                        t: 0.,
                        vol,
                        pan: 0.,
                        delay: 0.,
                        ph: 0.,
                    })
                }
            };
            osc(Wave::Square, 176., 160., 0.035, 0.03);
            if last {
                osc(Wave::Sine, 96., 34., 0.22, 0.45);
                osc(Wave::Square, 240., 90., 0.05, 0.05);
            }
        });
    }
    /// The loops follow the state: the hum with speed and heat, the jets, the servo, your beam, being melted.
    pub fn tick(&mut self, g: Option<&Game>) {
        let mut w = Loops::default();
        if let Some(g) = g {
            let p = g.p();
            let live = p.alive && !p.shutdown;
            let pace = (p.speed.abs() / p.max_speed).min(1.);
            let hot = if p.shutdown { 0. } else { hot_frac(p.heat) };
            w.hum = if !p.alive {
                0.
            } else if p.shutdown {
                0.03
            } else {
                (0.07 + 0.13 * pace) * (1. + HEAT_HUM * hot)
            };
            w.hum_rate = if p.shutdown {
                0.5
            } else {
                (0.72 + 0.4 * pace) * (1. + HEAT_HUM_RATE * hot)
            };
            let charge = if live { p.jet.charge } else { 0. };
            let climb = live && p.jet.blasted && p.vy > 0.;
            (w.jet, w.jet_rate) = if charge > 0. {
                (0.08 + 0.2 * charge, 1.1 + 0.9 * charge)
            } else if climb {
                (0.34, 0.85)
            } else if g.guide.is_some() {
                (0.24, 1.7)
            } else {
                (0., 0.85)
            };
            w.servo = if live {
                (g.twist_rate * 0.07).min(0.13)
            } else {
                0.
            };
            w.servo_rate = 0.75 + (g.twist_rate * 0.25).min(0.6);
            let k = (beam_mult(g, p) - 1.) / (MELT_MAX - 1.);
            (w.beam, w.beam_k) = (if p.beaming { 0.03 + 0.025 * k } else { 0. }, k);
            let ck = if live { charge_frac(p) } else { 0. };
            (w.charge, w.charge_k) = (if ck > 0. { 0.05 + 0.09 * ck } else { 0. }, ck);
            let on_you = p.alive && g.beam_on_at.is_some_and(|t| g.time - t < 0.2);
            (w.sizzle, w.sizzle_k) = (
                if on_you {
                    0.05 + 0.07 * melt_frac(p)
                } else {
                    0.
                },
                melt_frac(p),
            );
            if g.away() {
                // Out of your demigod while it fights on: its cockpit's sounds stay in it.
                w = Loops::default();
            }
            w.bed = 0.035;
            if let Some((k, tube)) = g
                .digging()
                .then_some(())
                .and(g.digger.as_ref())
                .and_then(|d| d.roll_sound())
            {
                (w.roll, w.roll_k, w.roll_tube) = (0.03 + 0.09 * k, k, if tube { 1. } else { 0. });
            }
            if let Some((k, rate, hard)) = g
                .digging()
                .then_some(())
                .and(g.digger.as_ref())
                .and_then(|d| d.bore_sound())
            {
                (w.bore, w.bore_rate, w.bore_hard) = (0.07 + 0.08 * k, rate, hard);
            }
        }
        self.with(|s| {
            (w.fusion, w.fusion_p) = (s.want.fusion, s.want.fusion_p);
            s.want = w;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Renders the digger's roll, out in the open and then in a tunnel, speeding up, to a WAV
    /// to listen to (`cargo test -p stompy roll_rumble -- --ignored`; `ROLL_WAV` the file).
    #[test]
    #[ignore]
    fn roll_rumble_to_wav() {
        let mut s = Synth {
            vol: 0.8,
            oscs: vec![],
            noises: vec![],
            thump: (55., 0., 0., 0.2, 0.),
            duck: (1., 1.),
            want: Loops::default(),
            lp: Loops::default(),
            ph: [0.; 12],
            jet: Biquad::default(),
            siz: Biquad::default(),
            beam: Biquad::default(),
            charge: Biquad::default(),
            bed: Biquad::default(),
            roll: Biquad::default(),
            bore: Biquad::default(),
            seed: 12345,
        };
        let mut pcm: Vec<i16> = vec![];
        let blocks = RATE as usize * 8 / 512;
        for b in 0..blocks {
            let t = b as f32 / blocks as f32;
            let tube = t >= 0.5;
            let k = 0.2 + 0.8 * ((t * 2.) % 1.);
            s.want = Loops {
                roll: 0.03 + 0.09 * k,
                roll_k: k,
                roll_tube: if tube { 1. } else { 0. },
                ..Loops::default()
            };
            let mut out = [0f32; 1024];
            s.callback(&mut out);
            pcm.extend(out.iter().map(|x| (x * 32767.) as i16));
        }
        let path = std::env::var("ROLL_WAV").unwrap_or("roll.wav".into());
        let data: Vec<u8> = pcm.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut w = vec![];
        w.extend(b"RIFF");
        w.extend(&(36 + data.len() as u32).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(&16u32.to_le_bytes());
        w.extend(&1u16.to_le_bytes());
        w.extend(&2u16.to_le_bytes());
        w.extend(&(RATE as u32).to_le_bytes());
        w.extend(&(RATE as u32 * 4).to_le_bytes());
        w.extend(&4u16.to_le_bytes());
        w.extend(&16u16.to_le_bytes());
        w.extend(b"data");
        w.extend(&(data.len() as u32).to_le_bytes());
        w.extend(data);
        std::fs::write(path, w).unwrap();
    }
}
