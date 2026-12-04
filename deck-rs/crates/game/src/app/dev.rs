//! The DEVELOPER screen: developer mode's switches, in pages by what they change. The first
//! screen lists the pages, each with how many of its switches differ from how the game ships;
//! a page lists its switches, the changed ones in amber, and under them what the picked one does
//! and when it takes.
use super::*;
use stompy_sim::digger::TUNNEL_SIZES;

/// One of the DEVELOPER switches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Dev {
    Readout,
    Detail,
    Camera,
    Face,
    Dither,
    Autopilot,
    Foe,
    FoeAt,
    Seed,
    Drive,
    Sticks,
    Dash,
    Ball,
    BallSteer,
    GyroClimb,
    TunnelSize,
    GentleBore,
    TunnelPush,
    Ground,
    GroundDetail,
    GroundTest,
    Building,
}
use Dev::*;

/// The pages, in order, and their switches.
pub(super) const PAGES: [(&str, &[Dev]); 6] = [
    ("VIEW", &[Readout, Detail, Camera, Face, Dither]),
    ("TESTING", &[Autopilot, Foe, FoeAt, Seed]),
    ("MECHS", &[Drive, Sticks, Dash]),
    (
        "DIGGER",
        &[
            Ball, BallSteer, GyroClimb, TunnelSize, GentleBore, TunnelPush,
        ],
    ),
    ("GROUND", &[Ground, GroundDetail, GroundTest]),
    ("CITY", &[Building]),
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
            Detail => "DETAIL",
            Camera => "CAMERA",
            Face => "COCKPIT FACE",
            Dither => "DITHER PATTERN",
            Autopilot => "AUTOPILOT",
            Foe => "TEST FOE",
            FoeAt => "TEST FOE AT",
            Seed => "SEED",
            Drive => "MECH DRIVE",
            Sticks => "MECH STICKS",
            Dash => "DASH",
            Ball => "BALL",
            BallSteer => "BALL STEER",
            GyroClimb => "GYRO CLIMB",
            TunnelSize => "TUNNEL SIZE",
            GentleBore => "GENTLE BORE",
            TunnelPush => "TUNNEL PUSH",
            Ground => "GROUND",
            GroundDetail => "GROUND DETAIL",
            GroundTest => "GROUND TEST",
            Building => "BUILDING",
        }
    }
    pub(super) fn value(self, p: &Prefs) -> String {
        let on = |b: bool| if b { "ON" } else { "OFF" };
        let pick = |b: bool, yes: &'static str, no: &'static str| if b { yes } else { no };
        match self {
            Readout => on(p.dev_readout).into(),
            Detail => ["BOXES", "MEDIUM", "FULL"][p.dev_detail as usize].into(),
            Camera => DEV_CAMERAS[p.dev_camera].0.into(),
            Face => p
                .dev_pose
                .map_or("AS IT IS", |n| POSE_NAMES[n as usize])
                .into(),
            Dither => crate::dither::NAMES[p.dev_pattern].into(),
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
            Drive => pick(p.dev_old_drive, "OLD (SMOOTH)", "NEW (THE STEPS PUSH)").into(),
            Sticks => pick(
                p.dev_old_sticks,
                "OLD (LEGS AND TORSO)",
                "NEW (AIM AND WALK)",
            )
            .into(),
            Dash => on(!p.dev_no_dash).into(),
            Ball => pick(p.dev_old_ball, "AS IT WAS", "AGILE").into(),
            BallSteer => pick(p.dev_facing, "FACING", "FREE").into(),
            GyroClimb => on(!p.dev_no_climb).into(),
            TunnelSize => format!("{} M", TUNNEL_SIZES[p.dev_tunnel] as i32 * 2),
            GentleBore => on(p.dev_gentle).into(),
            TunnelPush => on(p.dev_push).into(),
            Ground => pick(p.dev_old_ground, "OLD (NOTHING DIGS)", "NEW (DIGGABLE)").into(),
            GroundDetail => pick(p.dev_fine_ground, "2 M", "4 M").into(),
            GroundTest => "PRESS A".into(),
            Building => pick(p.dev_place, "PLACE (YOU PICK)", "AUTO (IT BUILDS ITSELF)").into(),
        }
    }
    /// Left (-1) or right (1): the next setting that way.
    pub(super) fn change(self, p: &mut Prefs, di: i32) {
        let wrap = |i: i32, n: usize| i.rem_euclid(n as i32) as usize;
        match self {
            Readout => p.dev_readout = !p.dev_readout,
            Detail => p.dev_detail = wrap(p.dev_detail as i32 + di, 3) as u8,
            Camera => p.dev_camera = wrap(p.dev_camera as i32 + di, DEV_CAMERAS.len()),
            Face => {
                // As it is, then each pose in turn.
                let i = wrap(p.dev_pose.map_or(0, |n| n as i32 + 1) + di, POSES + 1);
                p.dev_pose = (i > 0).then(|| (i - 1) as u8);
            }
            Dither => p.dev_pattern = wrap(p.dev_pattern as i32 + di, crate::dither::N),
            Autopilot => p.dev_demo = !p.dev_demo,
            Foe => {
                let i = wrap(p.dev_foe.map_or(0, |k| k as i32 + 1) + di, Ch::N + 1);
                p.dev_foe = (i > 0).then(|| i - 1);
            }
            FoeAt => p.dev_foe_dist = clamp(p.dev_foe_dist + di as f32 * 10., 20., 300.),
            Seed => p.dev_seed = (p.dev_seed as i32 + di).clamp(0, 999) as u32,
            Drive => p.dev_old_drive = !p.dev_old_drive,
            Sticks => p.dev_old_sticks = !p.dev_old_sticks,
            Dash => p.dev_no_dash = !p.dev_no_dash,
            Ball => p.dev_old_ball = !p.dev_old_ball,
            BallSteer => p.dev_facing = !p.dev_facing,
            GyroClimb => p.dev_no_climb = !p.dev_no_climb,
            TunnelSize => p.dev_tunnel = wrap(p.dev_tunnel as i32 + di, TUNNEL_SIZES.len()),
            GentleBore => p.dev_gentle = !p.dev_gentle,
            TunnelPush => p.dev_push = !p.dev_push,
            Ground => p.dev_old_ground = !p.dev_old_ground,
            GroundDetail => p.dev_fine_ground = !p.dev_fine_ground,
            GroundTest => {}
            Building => p.dev_place = !p.dev_place,
        }
    }
    /// What it does, in a line.
    pub(super) fn help(self) -> &'static str {
        match self {
            Readout => "NUMBERS ON THE SCREEN. VIEW AND Y, OR F3, ANY TIME.",
            Detail => "HOW MUCH OF EACH MODEL IS DRAWN.",
            Camera => "WHERE YOU WATCH YOUR MECH FROM.",
            Face => "THE COCKPIT FACE HELD ON ONE LOOK.",
            Dither => "THE DITHER. THE FIRST ONE IS THE LOOK.",
            Autopilot => "YOUR MECH DRIVES ITSELF.",
            Foe => "A FOE STANDS IN FRONT OF YOU.",
            FoeAt => "HOW FAR AWAY THE TEST FOE STANDS.",
            Seed => "THE SAME WORLD EACH TIME, OR A NEW ONE.",
            Drive => "NEW, EACH STEP PUSHES THE MECH ON. OLD, IT GLIDES.",
            Sticks => "NEW, LEFT WALKS AND RIGHT AIMS. OLD, LEGS AND TORSO APART.",
            Dash => "A HOP ON THE JETS, ON THE LEFT STICK'S CLICK.",
            Ball => "AGILE, THE BALL GETS GOING QUICK AND CARVES ROUND.",
            BallSteer => "FREE, THE STICK PUSHES THE BALL. FACING, IT DRIVES WHERE IT FACES.",
            GyroClimb => "ON THE GYRO, THE BALL CLIMBS WALLS AND HANGS ON.",
            TunnelSize => "HOW WIDE THE DIGGER BORES ITS TUNNELS.",
            GentleBore => "THE BORE EASES ROUND BENDS AND SLOPES.",
            TunnelPush => "A PUSH ALONG A TUNNEL, THE WAY THE BALL WENT IN.",
            Ground => "NEW GROUND DIGS. OLD GROUND DOES NOT.",
            GroundDetail => "HOW FINE THE DIGGABLE GROUND IS.",
            GroundTest => "MEASURES THE DIGGABLE GROUND. THE LINES SHOW BELOW.",
            Building => "AUTO, A CITY BUILDS WHAT IT NEEDS. PLACE, YOU PICK.",
        }
    }
    pub(super) fn takes(self) -> Takes {
        match self {
            Readout | Detail | Camera | Face | Dither | Autopilot | Drive | Sticks | Dash
            | Ball | BallSteer | GyroClimb | Building => Takes::Now,
            Foe | FoeAt | Seed | TunnelSize | GentleBore | TunnelPush | Ground | GroundDetail => {
                Takes::NextStart
            }
            GroundTest => Takes::Press,
        }
    }
    /// Not as the game ships.
    pub(super) fn changed(self, p: &Prefs) -> bool {
        self.value(p) != self.value(&Prefs::default())
    }
}

impl App {
    pub(super) fn dev_screen(&mut self, m: &MenuPress, d: f32, w: f32, h: f32, s: f32) {
        let (x, top, row) = (80. * s, 120. * s, 24. * s);
        let Some(page) = self.dev_page else {
            // The pages.
            let p = &self.prefs;
            let rows: Vec<(&str, String)> = PAGES
                .iter()
                .map(|(name, sw)| {
                    let n = sw.iter().filter(|k| k.changed(p)).count();
                    let v = match n {
                        0 => "AS IT SHIPS".to_string(),
                        n => format!("{n} CHANGED"),
                    };
                    (*name, v)
                })
                .collect();
            self.hud.text(x, 70. * s, 3. * s, "DEVELOPER", DIM);
            for (i, (name, v)) in rows.iter().enumerate() {
                let yy = top + i as f32 * row;
                let sel = i == self.sel;
                if sel {
                    self.hud.text(x - 20. * s, yy, 2.2 * s, ">", AMBER);
                }
                let c = if sel { WHITE } else { GREEN };
                self.hud.text(x, yy, 2.2 * s, name, c);
                let vc = match (sel, v.as_str()) {
                    (true, _) => WHITE,
                    (_, "AS IT SHIPS") => DIM,
                    _ => AMBER,
                };
                self.hud.text(x + 260. * s, yy, 2.2 * s, v, vc);
            }
            self.hud.text(
                x,
                h - 90. * s,
                1.8 * s,
                "EVERY MECH AND MISSION IS OPEN. TURN THIS OFF IN SETTINGS.",
                DIM,
            );
            self.hud
                .text(x, h - 60. * s, 1.8 * s, "A OPENS A PAGE. B GOES BACK.", DIM);
            self.nav(m, PAGES.len());
            if m.accept || d > 0. {
                self.click();
                (self.dev_page, self.sel) = (Some(self.sel), 0);
            }
            if m.back {
                if !self.tool_run {
                    self.prefs.save();
                }
                (self.screen, self.sel) = (Screen::Main, 3);
            }
            return;
        };
        let (name, switches) = PAGES[page];
        self.hud
            .text(x, 70. * s, 3. * s, &format!("DEVELOPER  {name}"), DIM);
        for (i, k) in switches.iter().enumerate() {
            let yy = top + i as f32 * row;
            let sel = i == self.sel;
            if sel {
                self.hud.text(x - 20. * s, yy, 2.2 * s, ">", AMBER);
            }
            let c = if sel { WHITE } else { GREEN };
            let v = if *k == GroundTest {
                if self.ground_wait > 0 {
                    "RUNNING".into()
                } else if self.ground_lines.is_empty() {
                    "PRESS A".into()
                } else {
                    "PRESS A. LAST RUN BELOW".into()
                }
            } else {
                k.value(&self.prefs)
            };
            let vc = match (sel, k.changed(&self.prefs)) {
                (true, _) => WHITE,
                (_, true) => AMBER,
                _ => GREEN,
            };
            self.hud.text(x, yy, 2.2 * s, k.label(), c);
            self.hud.text(x + 260. * s, yy, 2.2 * s, &v, vc);
        }
        let k = switches[self.sel.min(switches.len() - 1)];
        // The ground test: run a frame after it shows RUNNING; its lines under the rows.
        if self.ground_wait > 0 {
            self.ground_wait -= 1;
            if self.ground_wait == 0 {
                self.ground_lines = crate::groundbench::run_and_save();
            }
        }
        if k == GroundTest && !self.ground_lines.is_empty() {
            let y0 = top + switches.len() as f32 * row + 16. * s;
            let hh = self.ground_lines.len() as f32 * 17. * s + 16. * s;
            self.hud.rect(x - 16. * s, y0, w - 128. * s, hh, BLACK);
            for (i, line) in self.ground_lines.iter().enumerate() {
                self.hud
                    .text(x, y0 + 8. * s + i as f32 * 17. * s, 1.5 * s, line, GREEN);
            }
        }
        self.hud.text(x, h - 90. * s, 1.8 * s, k.help(), GREEN);
        let when = match k.takes() {
            Takes::Now => "TAKES RIGHT AWAY. B GOES BACK.",
            Takes::NextStart => "TAKES AT THE NEXT START. B GOES BACK.",
            Takes::Press => "B GOES BACK.",
        };
        self.hud.text(x, h - 60. * s, 1.8 * s, when, DIM);
        self.nav(m, switches.len());
        if d != 0. && k.takes() != Takes::Press {
            self.click();
            k.change(&mut self.prefs, d as i32);
            self.apply_dev();
        }
        if m.accept && k == GroundTest && self.ground_wait == 0 {
            self.click();
            self.ground_wait = 2;
        }
        if m.back {
            self.click();
            (self.dev_page, self.sel) = (None, page);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Dev; 22] = [
        Readout,
        Detail,
        Camera,
        Face,
        Dither,
        Autopilot,
        Foe,
        FoeAt,
        Seed,
        Drive,
        Sticks,
        Dash,
        Ball,
        BallSteer,
        GyroClimb,
        TunnelSize,
        GentleBore,
        TunnelPush,
        Ground,
        GroundDetail,
        GroundTest,
        Building,
    ];
    #[test]
    fn every_switch_is_on_one_page() {
        for k in ALL {
            let n = PAGES.iter().filter(|(_, sw)| sw.contains(&k)).count();
            assert_eq!(n, 1, "{k:?}");
        }
        let total: usize = PAGES.iter().map(|(_, sw)| sw.len()).sum();
        assert_eq!(total, ALL.len());
        // (each page fits over the notes at the bottom, with room for the ground test's lines)
        assert!(PAGES.iter().all(|(_, sw)| sw.len() <= 8));
    }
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
