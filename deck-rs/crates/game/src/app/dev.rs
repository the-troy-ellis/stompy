//! The DEVELOPER screen: developer mode's switches, the changed ones in amber, and under them what
//! the picked one does and when it takes. A switch that was there to compare goes once it's
//! settled, and the loser's code with it.
use super::*;

/// One of the DEVELOPER switches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Dev {
    Readout,
    Camera,
    Autopilot,
    Foe,
    FoeAt,
    Seed,
    HomeView,
    Building,
    Prints,
}
use Dev::*;

/// Every one, in the screen's order.
const ALL: [Dev; 9] = [
    Readout, Camera, HomeView, Autopilot, Foe, FoeAt, Seed, Building, Prints,
];

/// When a switch takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Takes {
    Now,
    NextStart,
    /// Not a switch: A runs it.
    Press,
}

impl Dev {
    pub(super) fn label(self) -> &'static str {
        match self {
            Readout => "READOUT",
            Camera => "CAMERA",
            Autopilot => "AUTOPILOT",
            Foe => "TEST FOE",
            FoeAt => "TEST FOE AT",
            Seed => "SEED",
            HomeView => "HOME VIEW",
            Prints => "PRINTS",
            Building => "BUILDING",
        }
    }
    pub(super) fn value(self, p: &Prefs) -> String {
        let on = |b: bool| if b { "ON" } else { "OFF" };
        let pick = |b: bool, yes: &'static str, no: &'static str| if b { yes } else { no };
        match self {
            Readout => on(p.dev_readout).into(),
            Camera => DEV_CAMERAS[p.dev_camera].0.into(),
            Autopilot => on(p.dev_demo).into(),
            Foe => p
                .dev_foe
                .map_or("NONE", |k| chassis_name(MECH_ORDER[k]))
                .into(),
            FoeAt => format!("{} M", p.dev_foe_dist as i32),
            Seed => match p.dev_seed {
                0 => "NEW EACH TIME".into(),
                n => n.to_string(),
            },
            HomeView => pick(p.dev_home_in, "COCKPIT", "OUTSIDE").into(),
            Prints => "PRESS A".into(),
            Building => pick(p.dev_place, "PLACE (YOU PICK)", "AUTO (IT BUILDS ITSELF)").into(),
        }
    }
    /// Left (-1) or right (1): the next setting that way.
    pub(super) fn change(self, p: &mut Prefs, di: i32) {
        let wrap = |i: i32, n: usize| i.rem_euclid(n as i32) as usize;
        match self {
            Readout => p.dev_readout = !p.dev_readout,
            Camera => p.dev_camera = wrap(p.dev_camera as i32 + di, DEV_CAMERAS.len()),
            Autopilot => p.dev_demo = !p.dev_demo,
            Foe => {
                let i = wrap(p.dev_foe.map_or(0, |k| k as i32 + 1) + di, Ch::N + 1);
                p.dev_foe = (i > 0).then(|| i - 1);
            }
            FoeAt => p.dev_foe_dist = clamp(p.dev_foe_dist + di as f32 * 10., 20., 300.),
            Seed => p.dev_seed = (p.dev_seed as i32 + di).clamp(0, 999) as u32,
            HomeView => p.dev_home_in = !p.dev_home_in,
            Prints => {}
            Building => p.dev_place = !p.dev_place,
        }
    }
    /// What it does, in a line.
    pub(super) fn help(self) -> &'static str {
        match self {
            Readout => "NUMBERS ON THE SCREEN. VIEW AND Y, OR F3, ANY TIME.",
            Camera => "WHERE YOU WATCH YOUR MECH FROM.",
            Autopilot => "YOUR MECH DRIVES ITSELF.",
            Foe => "A FOE STANDS IN FRONT OF YOU.",
            FoeAt => "HOW FAR AWAY THE TEST FOE STANDS.",
            Seed => "THE SAME WORLD EACH TIME, OR A NEW ONE.",
            HomeView => "IN YOUR OWN CITY, OUTSIDE YOUR MECH, OR STILL IN IT.",
            Prints => "WHAT A CITY PRINTS. UP, DOWN: WHAT YOU DID. LEFT, RIGHT: ITS MOOD.",
            Building => "AUTO, A CITY BUILDS WHAT IT NEEDS. PLACE, YOU PICK.",
        }
    }
    pub(super) fn takes(self) -> Takes {
        match self {
            Readout | Camera | HomeView | Autopilot | Building => Takes::Now,
            Foe | FoeAt | Seed => Takes::NextStart,
            Prints => Takes::Press,
        }
    }
    /// Not as the game ships.
    pub(super) fn changed(self, p: &Prefs) -> bool {
        self.value(p) != self.value(&Prefs::default())
    }
}

impl App {
    pub(super) fn dev_screen(&mut self, m: &MenuPress, d: f32, h: f32, s: f32) {
        let (x, top, row) = (80. * s, 140. * s, 24. * s);
        self.hud.text(x, 70. * s, 3. * s, "DEVELOPER", DIM);
        for (i, k) in ALL.iter().enumerate() {
            let yy = top + i as f32 * row;
            let sel = i == self.sel;
            if sel {
                self.hud.text(x - 20. * s, yy, 2.2 * s, ">", AMBER);
            }
            let c = if sel { WHITE } else { GREEN };
            let vc = match (sel, k.changed(&self.prefs)) {
                (true, _) => WHITE,
                (_, true) => AMBER,
                _ => GREEN,
            };
            self.hud.text(x, yy, 2.2 * s, k.label(), c);
            let v = k.value(&self.prefs);
            self.hud.text(x + 260. * s, yy, 2.2 * s, &v, vc);
        }
        let k = ALL[self.sel.min(ALL.len() - 1)];
        self.hud.text(x, h - 90. * s, 1.8 * s, k.help(), GREEN);
        let when = match k.takes() {
            Takes::Now => "TAKES RIGHT AWAY. B GOES BACK.",
            Takes::NextStart => "TAKES AT THE NEXT START. B GOES BACK.",
            Takes::Press => "B GOES BACK.",
        };
        self.hud.text(x, h - 60. * s, 1.8 * s, when, DIM);
        self.nav(m, ALL.len());
        if d != 0. && k.takes() != Takes::Press {
            self.click();
            k.change(&mut self.prefs, d as i32);
            self.apply_dev();
        }
        if m.accept && k == Prints {
            self.click();
            self.show_print(0, 0, Ch::Jackal);
            return;
        }
        if m.back {
            if !self.tool_run {
                self.prefs.save();
            }
            (self.screen, self.sel) = (Screen::Main, HALL_ROW + 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn as_it_ships_nothing_is_changed() {
        let p = Prefs::default();
        assert!(ALL.iter().all(|k| !k.changed(&p)));
    }
    #[test]
    fn every_switch_changes_and_is_saved() {
        for k in ALL {
            if k.takes() == Takes::Press {
                continue;
            }
            let mut p = Prefs::default();
            k.change(&mut p, 1);
            assert!(k.changed(&p), "{k:?} changes");
            let q = Prefs::parse(&p.text());
            assert_eq!(k.value(&q), k.value(&p), "{k:?} is saved and read back");
            k.change(&mut p, -1);
            assert!(!k.changed(&p), "{k:?} goes back");
        }
    }
    #[test]
    fn the_notes_are_flat_and_fit() {
        for k in ALL {
            let h = k.help();
            assert!(!h.contains('!') && h.ends_with('.'), "{k:?}: {h}");
            assert_eq!(h, h.to_uppercase(), "the HUD font is capitals");
            assert!(h.len() <= 70, "{k:?}: one line");
        }
    }
}
