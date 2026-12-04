//! What's new: the commits a build was made from, shown once after an update on their own
//! screen before the title (the owner, 2026-12-04: "Since the game is only developer mode right
//! now, commit messages with its own screen before the title"). The release builds bake them in
//! (`STOMPY_CHANGES`, from `git log` in `tools/build-release.sh` and the Windows job), one a
//! line: the full commit hash, its date and its subject. A build of your own has none.

/// How many to show the first time (nothing seen yet).
pub const FIRST_TIME: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub hash: String,
    /// YYYY-MM-DD.
    pub date: String,
    pub text: String,
}

/// The changes this build carries, newest first.
pub fn baked() -> Vec<Change> {
    parse(option_env!("STOMPY_CHANGES").unwrap_or(""))
}

/// `hash date subject` lines into changes (a line that isn't one is skipped).
pub fn parse(s: &str) -> Vec<Change> {
    s.lines()
        .filter_map(|l| {
            let mut it = l.trim().splitn(3, ' ');
            let (hash, date, text) = (it.next()?, it.next()?, it.next()?);
            (hash.len() >= 7 && hash.chars().all(|c| c.is_ascii_hexdigit()) && date.len() == 10)
                .then(|| Change {
                    hash: hash.into(),
                    date: date.into(),
                    text: text.trim().into(),
                })
        })
        .collect()
}

/// The ones newer than the last one seen (`seen`, a hash): none if it's the newest, the newest
/// `FIRST_TIME` if nothing was seen yet, and all of them if it's older than the list goes back.
pub fn unseen<'a>(all: &'a [Change], seen: &str) -> &'a [Change] {
    if seen.is_empty() {
        return &all[..all.len().min(FIRST_TIME)];
    }
    match all.iter().position(|c| c.hash == seen) {
        Some(i) => &all[..i],
        None => all,
    }
}

/// Text broken into lines of at most `width` characters, at spaces where it can.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut line = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while word.chars().count() > width {
            // A word longer than a line goes over two.
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            let head: String = word.chars().take(width).collect();
            word = word.chars().skip(width).collect();
            out.push(head);
        }
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() || out.is_empty() {
        out.push(line);
    }
    out
}

/// The screen's lines: each change's date, then its text wrapped under it, `width` wide.
pub fn lines(changes: &[Change], width: usize) -> Vec<(bool, String)> {
    let mut out = vec![];
    for c in changes {
        let date = c.date.get(5..).unwrap_or(&c.date).to_string(); // MM-DD
        let pad = date.len() + 2;
        for (k, l) in wrap(&c.text, width.saturating_sub(pad).max(10))
            .into_iter()
            .enumerate()
        {
            let head = if k == 0 {
                format!("{date}  ")
            } else {
                " ".repeat(pad)
            };
            out.push((k == 0, head + &l.to_uppercase()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: [&str; 3] = [
        "7a457702c3e1b8d9f0a1b2c3d4e5f60718293a4b",
        "78d97a5aa3e1b8d9f0a1b2c3d4e5f60718293a4b",
        "37db673ff3e1b8d9f0a1b2c3d4e5f60718293a4b",
    ];
    fn log() -> String {
        format!(
            "{} 2026-12-04 Deck launcher: a token that fails falls back\n\
             not a change\n\
             {} 2026-12-04 Docs: the Deck needs no key\n\
             {} 2026-12-03 Docs: the repository is public\n",
            H[0], H[1], H[2]
        )
    }
    #[test]
    fn it_reads_the_log_newest_first_skipping_what_isnt_a_change() {
        let c = parse(&log());
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].hash, H[0]);
        assert_eq!(c[0].date, "2026-12-04");
        assert_eq!(c[0].text, "Deck launcher: a token that fails falls back");
        assert!(parse("").is_empty());
    }
    #[test]
    fn it_shows_only_whats_newer_than_the_last_seen() {
        let c = parse(&log());
        assert_eq!(unseen(&c, H[0]).len(), 0, "up to date: nothing");
        assert_eq!(unseen(&c, H[1]), &c[..1]);
        assert_eq!(unseen(&c, H[2]), &c[..2]);
        assert_eq!(
            unseen(&c, "0123456").len(),
            3,
            "older than the list: all of it"
        );
        assert_eq!(unseen(&c, "").len(), 3, "nothing seen yet: the newest few");
        let many: Vec<Change> = (0..30).map(|_| c[0].clone()).collect();
        assert_eq!(unseen(&many, "").len(), FIRST_TIME);
    }
    #[test]
    fn long_lines_wrap_at_spaces_under_their_date() {
        let w = wrap("one two three four five", 9);
        assert_eq!(w, ["one two", "three", "four five"]);
        assert!(wrap(&"x".repeat(25), 10).iter().all(|l| l.len() <= 10));
        let c = parse(&format!("{} 2026-12-04 {}", H[0], "word ".repeat(30)));
        let l = lines(&c, 40);
        assert!(l.len() > 1 && l[0].0 && !l[1].0);
        assert!(l[0].1.starts_with("12-04  WORD"));
        assert!(l[1].1.starts_with("       WORD"), "{:?}", l[1]);
        assert!(l.iter().all(|(_, s)| s.chars().count() <= 40));
    }
}
