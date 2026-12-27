//! The tone guide, as tests: briefs in the board-book voice, the voice flat and short.
mod common;
use common::*;
use stompy_sim::voice::voice_line;

fn words(s: &str) -> usize {
    s.split([' ', '.']).filter(|w| !w.is_empty()).count()
}
#[test]
fn briefs_are_board_book() {
    for m in &MISSIONS {
        let b = m.intel;
        assert!(
            !b.contains('!') && !b.contains('?'),
            "{}: no exclamation or question marks",
            m.key
        );
        assert!(
            !b.chars().any(|c| c.is_ascii_digit()),
            "{}: numbers as words",
            m.key
        );
        assert!(b.ends_with('.'));
        let sentences: Vec<&str> = b
            .split('.')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        assert!(
            (1..=4).contains(&sentences.len()),
            "{}: {} sentences",
            m.key,
            sentences.len()
        );
        for s in sentences {
            assert!(words(s) <= 8, "{}: \"{s}\" is over eight words", m.key);
        }
    }
}
#[test]
fn the_voice_is_flat_and_short() {
    for &v in Vo::ALL {
        for l in voice_pool(v) {
            assert!(
                words(l) <= 7 && !l.contains('!') && l.ends_with('.'),
                "voice line: {l}"
            );
        }
    }
    for l in [WARN_HEAT, WARN_DAMAGE] {
        assert!(
            l.starts_with("Warning. ") && words(l) <= 4,
            "warnings stay flat: {l}"
        );
    }
}
#[test]
fn the_demos_lines_are_short_and_flat() {
    for t in stompy_sim::tour::Tip::ALL {
        let l = tip_line(t);
        assert!(words(l) <= 7 && !l.contains(['!', '?']), "{t:?}: {l}");
        assert!(l.ends_with('.') && l.to_uppercase() == l, "{t:?}: {l}");
    }
}
#[test]
fn what_a_city_prints_is_short_and_flat() {
    use stompy_sim::deeds::{Deed, Feeling};
    for d in Deed::ALL {
        for f in Feeling::ALL {
            for (c, n) in Ch::ALL.iter().flat_map(|&c| (1..=11).map(move |n| (c, n))) {
                let l = print_line(d, f, Some(c), n);
                assert!(
                    words(&l) <= 8 && !l.contains(['!', '?']),
                    "{d:?} {f:?}: {l}"
                );
                assert!(
                    l.ends_with('.') && l.to_uppercase() == l,
                    "{d:?} {f:?}: {l}"
                );
            }
        }
    }
}
#[test]
fn the_halls_records_fit_its_board() {
    use stompy_sim::records::Feat;
    for f in Feat::ALL {
        let l = feat_name(f);
        assert!(words(l) <= 5 && l.to_uppercase() == l, "{l}");
        assert!(l.len() <= 24 && feat_line(f, 9999.).len() <= 8, "{l}");
    }
}
#[test]
fn the_halls_odd_ones_fit_their_little_signs() {
    use stompy_sim::records::Odd;
    for o in Odd::ALL {
        let l = odd_name(o);
        let mut lines = vec![0];
        for w in l.split(' ') {
            match lines.last_mut() {
                Some(n) if *n == 0 => *n = w.len(),
                Some(n) if *n + 1 + w.len() <= 10 => *n += 1 + w.len(),
                _ => lines.push(w.len()),
            }
        }
        assert!(lines.len() <= 2 && lines.iter().all(|&n| n <= 10), "{l}");
        assert!(l.to_uppercase() == l && odd_line(o, 99_999_999.).len() <= 10);
    }
}
#[test]
fn role_lines_and_verdicts() {
    for &c in Ch::ALL {
        assert!(!chassis_role(c).contains('!') && words(chassis_role(c)) <= 12);
    }
    for &v in Verdict::ALL {
        assert!(words(verdict(v)) == 1 && verdict(v).ends_with('.'));
    }
}
#[test]
fn never_a_dry_line_twice_and_one_a_minute() {
    let mut g = flat_game(Ch::Kestrel, 31);
    let dry = (0..20)
        .filter(|_| voice_line(&mut g, Vo::Kill, None) != voice_pool(Vo::Kill)[0])
        .count();
    assert!(dry <= 1);
}
