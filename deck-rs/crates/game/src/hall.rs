//! What the Hall of Legends keeps (docs/specs/29-legends.md): every legend as it was printed, one
//! small text file each in `legends/` beside the settings, which hangs in each place, and the
//! records. A file that can't be read is skipped. `app/hall.rs` is the hall itself.
use crate::app::{idx, pick};
use crate::dots::Page;
use std::path::{Path, PathBuf};
use stompy_sim::data::*;
use stompy_sim::deeds::{Deed, Feeling};
use stompy_sim::records::{Odd, Odds, Record};

/// Where a legend hangs: a foe and how it was brought down, or by the door (you fell).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Foe(Ch, Deed),
    Door,
}
/// The four ways to bring one down that have a place.
pub const WAYS: [Deed; 4] = [Deed::Stomp, Deed::Light, Deed::Punch, Deed::Shot];
/// How many a place keeps.
pub const KEEP: usize = 10;
impl Place {
    pub fn of(deed: Deed, foe: Option<Ch>) -> Option<Place> {
        match (deed, foe) {
            (Deed::Lost, _) => Some(Place::Door),
            (d, Some(foe)) if WAYS.contains(&d) => Some(Place::Foe(foe, d)),
            _ => None,
        }
    }
    /// Its name in the hall's own file.
    fn key(self) -> String {
        match self {
            Place::Foe(ch, d) => format!("{}.{}", ch.i(), idx(&WAYS, d)),
            Place::Door => "door".into(),
        }
    }
    fn parse(s: &str) -> Option<Place> {
        if s == "door" {
            return Some(Place::Door);
        }
        let (ch, way) = s.split_once('.')?;
        let ch = Ch::ALL.get(ch.parse::<usize>().ok()?)?;
        Some(Place::Foe(*ch, *WAYS.get(way.parse::<usize>().ok()?)?))
    }
}
/// One, as it was printed.
#[derive(Clone, Debug, PartialEq)]
pub struct Legend {
    /// Its file's name: when it was (s since 1970), so by name is by age.
    pub name: String,
    pub deed: Deed,
    pub feeling: Feeling,
    pub you: Ch,
    pub foe: Option<Ch>,
    pub page: Page,
}
const HEAD: &str = "STOMPY LEGEND 1";
impl Legend {
    pub fn place(&self) -> Option<Place> {
        Place::of(self.deed, self.foe)
    }
    fn text(&self) -> String {
        let foe = self.foe.map_or(-1, |f| f.i() as i32);
        format!(
            "{HEAD}\ndeed={}\nfeeling={}\nyou={}\nfoe={foe}\n\n{}",
            idx(&Deed::ALL, self.deed),
            idx(&Feeling::ALL, self.feeling),
            self.you.i(),
            self.page.text_of()
        )
    }
    fn parse(name: &str, s: &str) -> Option<Legend> {
        let (head, page) = s.split_once("\n\n")?;
        let mut lines = head.lines();
        if lines.next()? != HEAD {
            return None;
        }
        let of = |k: &str| {
            let l = head.lines().find_map(|l| l.strip_prefix(k))?;
            l.strip_prefix('=')?.parse::<i32>().ok()
        };
        let foe = of("foe")?;
        Some(Legend {
            name: name.into(),
            deed: *Deed::ALL.get(of("deed")? as usize)?,
            feeling: *Feeling::ALL.get(of("feeling")? as usize)?,
            you: *Ch::ALL.get(of("you")? as usize)?,
            foe: (foe >= 0).then(|| pick(Ch::ALL, foe as f32)),
            page: Page::parse(page)?,
        })
    }
}
/// All of it: the legends oldest first, which was hung where by hand, the records.
#[derive(Default)]
pub struct Hall {
    dir: PathBuf,
    pub legends: Vec<Legend>,
    hung: Vec<(Place, String)>,
    pub records: [Record; 6],
    pub odds: Odds,
}
const OWN: &str = "hall.txt";
impl Hall {
    pub fn load(dir: &Path) -> Hall {
        let mut h = Hall {
            dir: dir.into(),
            ..Default::default()
        };
        let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
        for f in files {
            let name = f.file_name().to_string_lossy().into_owned();
            let Ok(s) = std::fs::read_to_string(f.path()) else {
                continue;
            };
            if name == OWN {
                h.own(&s);
            } else if let Some(l) = Legend::parse(&name, &s) {
                h.legends.push(l);
            }
        }
        h.legends.sort_by(|a, b| a.name.cmp(&b.name));
        h
    }
    /// The hall's own file: what's hung, and the records.
    fn own(&mut self, s: &str) {
        for (k, v) in s.lines().filter_map(|l| l.split_once('=')) {
            if let Some(p) = k.strip_prefix("hung.").and_then(Place::parse) {
                self.hung.push((p, v.into()));
            } else if let Some(k) = k.strip_prefix("odd.") {
                let o = Odd::ALL.into_iter().find(|o| o.key() == k);
                // (never less than none, nor more than there could be)
                let v = v.parse().ok().filter(|v| (0. ..1e12).contains(v));
                if let (Some(o), Some(v)) = (o, v) {
                    self.odds.0[o.i()] = v;
                }
            } else if let Some(k) = k.strip_prefix("record.") {
                let (Ok(k), Some((best, who))) = (k.parse::<usize>(), v.split_once(' ')) else {
                    continue;
                };
                if let Some(r) = self.records.get_mut(k) {
                    r.best = best.parse().ok();
                    let who = who.parse::<usize>().ok();
                    r.who = who.and_then(|k| Ch::ALL.get(k).copied());
                }
            }
        }
    }
    pub fn save_own(&self) {
        let mut s = String::new();
        for (p, name) in &self.hung {
            s += &format!("hung.{}={name}\n", p.key());
        }
        for (k, r) in self.records.iter().enumerate() {
            if let Some(best) = r.best {
                s += &format!("record.{k}={best} {}\n", r.who.map_or(0, |c| c.i()));
            }
        }
        for o in Odd::ALL.into_iter().filter(|&o| self.odds.get(o) > 0.) {
            s += &format!("odd.{}={}\n", o.key(), self.odds.get(o));
        }
        let _ = std::fs::create_dir_all(&self.dir);
        let _ = std::fs::write(self.dir.join(OWN), s);
    }
    /// Those of one place, oldest first (indices into `legends`).
    pub fn at(&self, p: Place) -> Vec<usize> {
        let mine = |k: &usize| self.legends[*k].place() == Some(p);
        (0..self.legends.len()).filter(mine).collect()
    }
    /// The one on show there: the one you hung, or the newest.
    pub fn shown(&self, p: Place) -> Option<usize> {
        let all = self.at(p);
        let hung = self.hung.iter().find(|h| h.0 == p);
        let hung = hung.and_then(|h| all.iter().find(|&&k| self.legends[k].name == h.1));
        hung.or(all.last()).copied()
    }
    pub fn hang(&mut self, k: usize) {
        let l = &self.legends[k];
        let Some(p) = l.place() else { return };
        let name = l.name.clone();
        self.hung.retain(|h| h.0 != p);
        self.hung.push((p, name));
        self.save_own();
    }
    /// A new one, kept (if it's of anything that has a place), and the oldest of too many there
    /// thrown out: never the one you hung, nor this one.
    pub fn keep(&mut self, mut l: Legend) {
        let Some(p) = l.place() else { return };
        while self.legends.iter().any(|o| o.name == l.name) {
            l.name.insert(l.name.len() - 4, '+');
        }
        let _ = std::fs::create_dir_all(&self.dir);
        let _ = std::fs::write(self.dir.join(&l.name), l.text());
        self.legends.push(l);
        self.legends.sort_by(|a, b| a.name.cmp(&b.name));
        loop {
            let all = self.at(p);
            if all.len() <= KEEP {
                break;
            }
            let hung = self.hung.iter().find(|h| h.0 == p).map(|h| h.1.as_str());
            let old = all
                .into_iter()
                .find(|&k| Some(self.legends[k].name.as_str()) != hung)
                .unwrap();
            let gone = self.legends.remove(old);
            let _ = std::fs::remove_file(self.dir.join(&gone.name));
        }
    }
}
/// The name of one made now.
pub fn name_now() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    format!("{:012}.txt", t.map_or(0, |t| t.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dots::Ink;
    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("stompy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    fn legend(k: u64, deed: Deed, foe: Option<Ch>) -> Legend {
        let mut page = Page::default();
        page.text(4, 4, 2, "IT WAS YOU.", 1., Ink::Yellow);
        page.dot(k as i32 % 200, 100, 0.4, Ink::Red);
        page.dot(200, 101, 0.1, Ink::Grey);
        Legend {
            name: format!("{k:012}.txt"),
            deed,
            feeling: Feeling::Afraid,
            you: Ch::Puncher,
            foe,
            page,
        }
    }
    #[test]
    fn a_legend_comes_back_dot_for_dot_and_a_broken_one_is_skipped() {
        let d = dir("same");
        let mut h = Hall::load(&d);
        assert!(h.legends.is_empty(), "nowhere yet is an empty hall");
        let l = legend(7, Deed::Stomp, Some(Ch::Jackal));
        h.keep(l.clone());
        h.keep(legend(8, Deed::Lost, None));
        h.keep(legend(9, Deed::Walk, None));
        h.records[3] = Record {
            best: Some(61.),
            who: Some(Ch::Warden),
        };
        h.odds.note(Odd::Steps, 40_000_001.);
        h.odds.note(Odd::Lie, 6.25);
        h.save_own();
        for (name, s) in [
            ("a.txt", "nonsense"),
            ("b.txt", "STOMPY LEGEND 1\ndeed=99\n\n"),
        ] {
            std::fs::write(d.join(name), s).unwrap();
        }
        std::fs::write(d.join("c.txt"), [0xffu8, 0xfe, 0]).unwrap();
        let h = Hall::load(&d);
        assert_eq!(h.legends.len(), 2, "a walk hangs nowhere");
        assert_eq!(h.legends[0].page, l.page);
        assert_eq!(h.legends[0], l);
        assert_eq!(h.shown(Place::Door), Some(1));
        assert_eq!(h.records[3].best, Some(61.));
        assert_eq!(h.records[3].who, Some(Ch::Warden));
        assert_eq!(h.odds.get(Odd::Steps), 40_000_001.);
        assert_eq!((h.odds.get(Odd::Lie), h.odds.get(Odd::Naps)), (6.25, 0.));
        let size = std::fs::metadata(d.join(&l.name)).unwrap().len();
        assert!(size < 45_000, "{size}");
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn a_place_keeps_ten_and_never_throws_out_the_one_you_hung() {
        let d = dir("ten");
        let mut h = Hall::load(&d);
        let p = Place::Foe(Ch::Jackal, Deed::Punch);
        for k in 0..KEEP as u64 {
            h.keep(legend(k, Deed::Punch, Some(Ch::Jackal)));
        }
        h.keep(legend(3, Deed::Punch, Some(Ch::Warden)));
        assert_eq!(
            h.shown(p).map(|k| h.legends[k].name.clone()).unwrap(),
            "000000000009.txt",
            "the newest, till you pick"
        );
        h.hang(h.at(p)[0]);
        for k in 20..35 {
            h.keep(legend(k, Deed::Punch, Some(Ch::Jackal)));
        }
        // Two in the same second are two.
        h.keep(legend(34, Deed::Punch, Some(Ch::Jackal)));
        let h = Hall::load(&d);
        let all = h.at(p);
        assert_eq!(all.len(), KEEP);
        assert_eq!(h.legends[h.shown(p).unwrap()].name, "000000000000.txt");
        assert_eq!(h.legends[all[1]].name, "000000000027.txt");
        assert_eq!(h.at(Place::Foe(Ch::Warden, Deed::Punch)).len(), 1);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
