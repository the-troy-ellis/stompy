//! The pages printed in dots at the end of a battle (docs/specs/28-printed-in-dots.md): the
//! picture your nearest city makes of it, then the numbers and what next. And DEVELOPER's
//! PRINTS: every page there is, to look through.
use super::*;
use crate::dots::{Print, LINES, PAPER};
use crate::hall::{name_now, Legend};
use crate::prints::{self, Making, Order};
use stompy_sim::deeds::{self, Deed, Feeling, Moment};
use stompy_sim::records::{Feat, Record};

#[derive(Default)]
pub(super) struct Paper {
    /// What the picture is of; none, straight to the numbers (you only watched).
    order: Option<Order>,
    /// The two of you as you stood, if it was kept (docs/specs/29-legends.md).
    moment: Option<Box<Moment>>,
    /// On the second page.
    numbers: bool,
    /// How long it's been printing, and the lines out so far.
    t: f32,
    lines: usize,
    /// One on its way.
    making: Option<Making>,
    /// The page, and what it was made for: the picked choice, the screen's size.
    print: Option<(Print, (usize, i32, i32))>,
    /// The picture's to be hung in the Hall of Legends once it's made; and it's been made.
    keep: bool,
    made: bool,
    /// The records this battle beat, and what they were.
    beaten: Vec<(Feat, Record)>,
}
/// The numbers come out quick, and never hold up the choice.
const NUMBERS: f32 = 0.35;
/// The page kicks up as the last line lands (s).
const KICK: f32 = 0.05;
fn lost_arms(m: &Mech) -> usize {
    let gone = |s: &&Sec| m.hp[s.i()] <= 0.;
    [Sec::LA, Sec::RA].iter().filter(gone).count()
}
impl Paper {
    pub(super) fn start(&mut self, gl: &Gl, g: &Game) {
        let did = deeds::best(g);
        let order = (!g.watching()).then(|| Order {
            deed: did.deed,
            feeling: deeds::feeling(g),
            you: g.p().key(),
            foe: did.foe,
            n: deeds::times(g, &did),
            arms: deeds::moment(g).map_or(0, |m| lost_arms(&m.you)),
        });
        self.show(gl, order, deeds::moment(g).cloned().map(Box::new));
        self.keep = true;
    }
    fn show(&mut self, gl: &Gl, order: Option<Order>, moment: Option<Box<Moment>>) {
        (self.order, self.numbers) = (order, order.is_none());
        self.moment = moment;
        (self.keep, self.made) = (false, false);
        self.beaten.clear();
        self.again(gl);
    }
    /// The page there is thrown away, and the next printed from its top.
    fn again(&mut self, gl: &Gl) {
        (self.t, self.lines) = (0., 0);
        self.making = None;
        if let Some((p, _)) = self.print.take() {
            p.free(gl);
        }
    }
    /// A on the picture: what's left of it comes out at once; all out, the page turns (true),
    /// but never before it's been made, or there'd be no legend of it.
    fn press(&mut self) -> bool {
        if !self.made {
            return false;
        }
        if self.t < self.secs() {
            self.t = self.secs();
            return false;
        }
        self.numbers = true;
        true
    }
    fn secs(&self) -> f32 {
        match self.order {
            Some(o) if !self.numbers => prints::seconds(o.feeling),
            _ => NUMBERS,
        }
    }
    /// How many lines are out now.
    fn out(&self) -> f32 {
        match self.order {
            Some(o) if !self.numbers => prints::printed(o.feeling, self.t),
            _ => (self.t / NUMBERS).min(1.) * LINES as f32,
        }
    }
}
impl App {
    /// The choices after a battle, and whether the first is the next mission.
    fn after(&self) -> ([&'static str; 3], bool) {
        let g = &self.g;
        let next = g.tour.is_none()
            && g.won
            && self.prefs.mission.is_some_and(|mi| mi + 1 < MISSIONS.len());
        let first = if next { "NEXT MISSION" } else { "AGAIN" };
        ([first, "REPLAY", "MAIN MENU"], next)
    }
    /// Makes the page if it isn't made, moves it on, and draws what's out of it.
    pub(super) fn draw_paper(&mut self, dt: f32, w: i32, h: i32) {
        let numbers = self.paper.numbers || self.paper.order.is_none();
        let key = (if numbers { self.sel } else { 0 }, w, h);
        if self.paper.print.as_ref().is_none_or(|p| p.1 != key) {
            let t = self.plat.now();
            let page = match self.paper.order {
                Some(o) if !numbers => {
                    let p = &mut self.paper;
                    let moment = &p.moment;
                    let m = p
                        .making
                        .get_or_insert_with(|| Making::new(&o, moment.clone()));
                    let page = m.step(&mut self.scene, &mut self.gl, w, h);
                    if let Some((s, real)) = m.score().filter(|_| self.tool_run && page.is_some()) {
                        let how = if real { "as it was" } else { "posed" };
                        println!(
                            "legend: {s:.2} {how}, {} of them, {} arms gone",
                            o.n, o.arms
                        );
                    }
                    page
                }
                _ => {
                    let told = &self.paper.beaten;
                    Some(prints::numbers(&self.g, &self.after().0, self.sel, told))
                }
            };
            if let Some(page) = &page {
                self.paper.making = None;
                if let Some(o) = self.paper.order.filter(|_| !numbers) {
                    self.paper.made = true;
                    if std::mem::take(&mut self.paper.keep) && self.keeps {
                        self.hall.keep(Legend {
                            name: name_now(),
                            deed: o.deed,
                            feeling: o.feeling,
                            you: o.you,
                            foe: o.foe,
                            page: page.clone(),
                        });
                    }
                }
                let new = (Print::new(&self.gl, page), key);
                if let Some((p, _)) = self.paper.print.replace(new) {
                    p.free(&self.gl);
                }
            }
            if self.tool_run {
                println!("page: {:.1} ms", (self.plat.now() - t) * 1e3);
            }
            if page.is_none() && self.paper.print.is_none() {
                // Still being made: a bare page, for a moment.
                self.gl.begin(w, h, PAPER);
                return;
            }
        }
        let p = &mut self.paper;
        p.t += dt.min(0.05);
        let (out, over) = (p.out(), p.t - p.secs());
        // Each line a tick in the hands and a short buzz; the last a thunk.
        if out as usize > p.lines {
            p.lines = out as usize;
            let last = p.lines >= LINES;
            self.audio.print_line(last);
            if self.prefs.rumble && !self.g.reduced_motion {
                let (low, high, ms) = if last {
                    (0.7, 0.2, 90)
                } else {
                    (0.05, 0.28, 22)
                };
                self.plat.rumble(low, high, ms);
            }
        }
        let kick = (0. ..KICK).contains(&over) && !self.g.reduced_motion;
        self.gl.begin(w, h, PAPER);
        if let Some((print, _)) = &self.paper.print {
            print.draw(&mut self.gl, w, h, out, kick as u8 as f32);
        }
    }
    /// A battle's over (or left): its page, its legend, and the records it beat.
    pub(super) fn over(&mut self) {
        (self.screen, self.sel) = (Screen::Debrief, 0);
        self.plat.relative_mouse(false);
        self.paper.start(&self.gl, &self.g);
        self.paper.beaten = stompy_sim::records::enter(&mut self.hall.records, &self.g);
        self.bank();
    }
    /// The odd things you did since last time go in the hall's file, with its records.
    pub(super) fn bank(&mut self) {
        let odds = std::mem::take(&mut self.g.odds);
        if self.keeps && !self.g.watching() {
            self.hall.odds.bank(odds);
            self.hall.save_own();
        }
    }
    /// The end of a battle: A finishes the picture, A again turns to the numbers.
    pub(super) fn debrief(&mut self, m: &MenuPress) {
        if self.paper.order.is_some() && !self.paper.numbers {
            if (m.accept || m.back) && self.paper.press() {
                self.click();
                self.paper.again(&self.gl);
            }
            return;
        }
        let (rows, next) = self.after();
        self.nav(m, rows.len());
        if !m.accept {
            return;
        }
        self.click();
        match self.sel {
            2 => (self.screen, self.sel) = (Screen::Main, 0),
            1 => self.start(),
            _ => {
                if next {
                    let n = self.prefs.mission.unwrap() + 1;
                    self.prefs.mission = Some(n);
                    if !MISSIONS[n].playable {
                        (self.screen, self.sel) = (Screen::Missions, n);
                        return;
                    }
                }
                self.start();
            }
        }
    }
    /// DEVELOPER's PRINTS: the deeds up and down, how the city feels left and right.
    pub(super) fn show_print(&mut self, deed: usize, feeling: usize, foe: Ch) {
        let order = Order {
            deed: Deed::ALL[deed % Deed::ALL.len()],
            feeling: Feeling::ALL[feeling % Feeling::ALL.len()],
            you: self.prefs.chassis,
            foe: Some(foe),
            n: 1,
            arms: 0,
        };
        self.screen = Screen::Prints;
        self.paper.show(&self.gl, Some(order), None);
    }
    /// A legend of a fight just played by the tool (`--legend`), printed as `feeling` would.
    pub(super) fn show_legend(&mut self, feeling: usize) {
        self.screen = Screen::Prints;
        self.paper.start(&self.gl, &self.g);
        if let Some(o) = &mut self.paper.order {
            o.feeling = Feeling::ALL[feeling % Feeling::ALL.len()];
        }
    }
    pub(super) fn prints(&mut self, m: &MenuPress) {
        let Some(o) = self.paper.order else { return };
        if m.back {
            self.click();
            (self.screen, self.sel) = (Screen::Dev, 0);
            return;
        }
        let at = |n: usize, k: usize, fwd: bool, back: bool| {
            (k + fwd as usize + if back { n - 1 } else { 0 }) % n
        };
        let deed = Deed::ALL.iter().position(|&d| d == o.deed).unwrap();
        let feel = Feeling::ALL.iter().position(|&f| f == o.feeling).unwrap();
        let foe = MECH_ORDER.iter().position(|&c| Some(c) == o.foe);
        let (deed, feel, foe) = (
            at(Deed::ALL.len(), deed, m.down, m.up),
            at(Feeling::ALL.len(), feel, m.right, m.left),
            // (A prints it again, to the next kind of foe)
            at(MECH_ORDER.len(), foe.unwrap_or(0), m.accept, false),
        );
        if m.up || m.down || m.left || m.right || m.accept {
            self.show_print(deed, feel, MECH_ORDER[foe]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_finishes_the_picture_and_a_again_turns_the_page() {
        for feeling in Feeling::ALL {
            let mut p = Paper {
                order: Some(Order {
                    deed: Deed::Stomp,
                    feeling,
                    you: Ch::Kestrel,
                    foe: Some(Ch::Jackal),
                    n: 1,
                    arms: 0,
                }),
                t: 0.1,
                ..Default::default()
            };
            assert!(!p.press() && p.t == 0.1, "not before there's a page");
            p.made = true;
            assert!(p.out() < LINES as f32);
            assert!(!p.press() && !p.numbers, "{feeling:?}");
            assert_eq!(p.out(), LINES as f32, "all of it, at once");
            assert!(p.press() && p.numbers, "{feeling:?}");
        }
    }
}
