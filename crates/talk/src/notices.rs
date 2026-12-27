//! The carrier's notices that come as texts (Declan, 25 Dec 2026: his carrier has no visual voicemail, and says "You
//! have a new voicemail from <number>. Message was left on <date> at <time>. Call 101 to listen." in a text, or "You
//! missed a call from <number> … No message was left."): which texts are notices, who they're about, when, and the
//! number to call to hear it. The wordings are data ([`WORDINGS`]): a carrier's own is one line more, with its test.
//!
//! A wording's blanks: `{caller}` and `{listen}` are phone numbers (digits, spaces, `+`, `-`, brackets; at least three
//! digits), `{count}` is digits, `{date}` and `{time}` are whatever comes before the words after them, and `{rest}`
//! is anything to the end. Words match whatever their case, with runs of spaces and new lines read as one space.

/// What a notice says happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A voicemail was left.
    Voicemail,
    /// A call was missed and no message was left.
    Missed,
}

/// One carrier wording: what kind of notice it is, and its words with blanks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wording {
    /// What it says happened.
    pub kind: Kind,
    /// The words, with `{caller}`, `{listen}`, `{count}`, `{date}`, `{time}` and `{rest}` blanks.
    pub words: &'static str,
}

/// The wordings known, the most exact first (the first that matches is taken).
pub const WORDINGS: &[Wording] = &[
    Wording {
        kind: Kind::Voicemail,
        words: "You have a new voicemail from {caller}. Message was left on {date} at {time}. Call {listen} to listen.",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "You have a new voicemail from {caller}.{rest}",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "You have a new voice message from {caller}.{rest}",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "New voicemail from {caller}{rest}",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "{caller} left you a voicemail{rest}",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "You have {count} new voicemail{rest}",
    },
    Wording {
        kind: Kind::Voicemail,
        words: "You have {count} new voice message{rest}",
    },
    Wording {
        kind: Kind::Missed,
        words: "You missed a call from {caller} on {date} at {time}. No message was left.",
    },
    Wording {
        kind: Kind::Missed,
        words: "You missed a call from {caller}{rest}",
    },
    Wording {
        kind: Kind::Missed,
        words: "Missed call from {caller}{rest}",
    },
];

/// Words every notice has one of (any case): what the phone's texts are first narrowed to, before
/// [`read`] looks at each.
pub const HINTS: &[&str] = &["voicemail", "voice message", "missed a call", "missed call"];

/// What a notice says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Voicemail or a missed call.
    pub kind: Kind,
    /// Who called, as the carrier wrote it ("" when it doesn't say).
    pub caller: String,
    /// The day, as the carrier wrote it ("" when it doesn't say).
    pub date: String,
    /// The time, as the carrier wrote it ("" when it doesn't say).
    pub time: String,
    /// The number to call to hear it ("" when it doesn't say).
    pub listen: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Words(String),
    Blank(Blank),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Blank {
    Caller,
    Listen,
    Count,
    Date,
    Time,
    Rest,
}

fn blank(name: &str) -> Option<Blank> {
    Some(match name {
        "caller" => Blank::Caller,
        "listen" => Blank::Listen,
        "count" => Blank::Count,
        "date" => Blank::Date,
        "time" => Blank::Time,
        "rest" => Blank::Rest,
        _ => return None,
    })
}

/// Runs of spaces and new lines as one space, trimmed.
fn one_space(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A wording's parts, its words lower case; `None` for a wording with an unknown blank or one left open.
fn parts(words: &str) -> Option<Vec<Part>> {
    let mut out = Vec::new();
    let mut rest = words;
    while let Some(open) = rest.find('{') {
        let (before, after) = rest.split_at(open);
        if !before.is_empty() {
            out.push(Part::Words(before.to_ascii_lowercase()));
        }
        let close = after.find('}')?;
        let name = after.get(1..close)?;
        out.push(Part::Blank(blank(name)?));
        rest = after.get(close + 1..)?;
    }
    if !rest.is_empty() {
        out.push(Part::Words(rest.to_ascii_lowercase()));
    }
    Some(out)
}

/// Whether `c` can be in a `{caller}` or `{listen}` (a phone number) or a `{count}` (digits).
fn fits_blank(b: Blank, c: char) -> bool {
    match b {
        Blank::Count => c.is_ascii_digit(),
        _ => c.is_ascii_digit() || matches!(c, '+' | '-' | '(' | ')' | ' '),
    }
}

/// The blanks filled so far.
#[derive(Default)]
struct Filled {
    caller: String,
    listen: String,
    date: String,
    time: String,
}

impl Filled {
    fn put(&mut self, b: Blank, taken: &str) {
        let taken = taken.trim().to_string();
        match b {
            Blank::Caller => self.caller = taken,
            Blank::Listen => self.listen = taken,
            Blank::Date => self.date = taken,
            Blank::Time => self.time = taken,
            Blank::Count | Blank::Rest => {}
        }
    }
}

/// Whether `parts` match `text` (`low` is its lower-case copy) from `at` to the end, filling `got`.
fn fits(parts: &[Part], text: &str, low: &str, at: usize, got: &mut Filled) -> bool {
    let Some((first, more)) = parts.split_first() else {
        return at == text.len();
    };
    let Some(left) = low.get(at..) else {
        return false;
    };
    let b = match first {
        Part::Words(w) => {
            return left.starts_with(w.as_str()) && fits(more, text, low, at + w.len(), got);
        }
        Part::Blank(b) => *b,
    };
    let ends: Vec<usize> = match b {
        Blank::Rest => return more.is_empty(),
        // a number: the longest first, giving back what the words after it need (a space before "on")
        Blank::Caller | Blank::Listen | Blank::Count => {
            let run = left.chars().take_while(|c| fits_blank(b, *c)).count();
            (1..=run).rev().collect()
        }
        // a day or a time: the shortest that lets the rest fit, at most 40 letters
        Blank::Date | Blank::Time => left
            .char_indices()
            .map(|(i, _)| i)
            .skip(1)
            .chain([left.len()])
            .filter(|end| *end <= 40)
            .collect(),
    };
    let need = if b == Blank::Count { 1 } else { 3 };
    for end in ends {
        let Some(taken) = text.get(at..at + end) else {
            continue;
        };
        let numbers = matches!(b, Blank::Caller | Blank::Listen | Blank::Count);
        if numbers && taken.chars().filter(char::is_ascii_digit).count() < need {
            continue;
        }
        if fits(more, text, low, at + end, got) {
            got.put(b, taken);
            return true;
        }
    }
    false
}

/// What a text says, when it's one of the carrier's notices ([`WORDINGS`]); `None` for any other text.
pub fn read(body: &str) -> Option<Notice> {
    read_with(body, &[])
}

/// A wording that isn't built in (0.25.1, TALK-06): one from Plenty's list online, which updates without an app
/// release, or one taught on this phone with "This is a voicemail notice".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct More {
    /// What it says happened.
    pub kind: Kind,
    /// The words, with the same blanks as [`Wording::words`].
    pub words: String,
}

/// [`read`], with `more` wordings tried after the built-in ones. The built-in ones need one of [`HINTS`]; the others
/// don't (a carrier's own wording may say neither).
pub fn read_with(body: &str, more: &[More]) -> Option<Notice> {
    let text = one_space(body);
    let low = text.to_ascii_lowercase();
    let hinted = HINTS.iter().any(|h| low.contains(h));
    let built_in = WORDINGS
        .iter()
        .filter(|_| hinted)
        .map(|w| (w.kind, w.words));
    let others = more.iter().map(|m| (m.kind, m.words.as_str()));
    built_in.chain(others).find_map(|(kind, words)| {
        let ps = parts(words)?;
        let mut got = Filled::default();
        if !fits(&ps, &text, &low, 0, &mut got) {
            return None;
        }
        Some(Notice {
            kind,
            caller: got.caller,
            date: got.date,
            time: got.time,
            listen: got.listen,
        })
    })
}

/// Whether a wording can be used: its blanks are known and closed, and it has words enough of its own (at least 5
/// letters) that it can't match any text at all.
pub fn usable(words: &str) -> bool {
    let Some(ps) = parts(words) else {
        return false;
    };
    let letters: usize = ps
        .iter()
        .filter_map(|p| match p {
            Part::Words(w) => Some(w.chars().filter(|c| c.is_alphabetic()).count()),
            Part::Blank(_) => None,
        })
        .sum();
    letters >= 5
}

/// A wording made from one notice the person points to (0.25.1, TALK-06, "This is a voicemail notice"): its words
/// up to the first phone number (six digits or more), the number as `{caller}`, then `{rest}`. A notice that starts
/// with the number keeps the four words after it; one with no number, its first five words. `None` when that leaves
/// too little to know it by ([`usable`]).
pub fn teach(body: &str) -> Option<String> {
    let text: String = one_space(body)
        .chars()
        .filter(|c| !matches!(*c, '{' | '}'))
        .collect();
    let words = match number_at(&text) {
        Some((start, end)) => {
            let before = text.get(..start).unwrap_or("");
            if before.trim().is_empty() {
                let after: Vec<&str> = text.get(end..).unwrap_or("").split(' ').take(5).collect();
                format!("{{caller}}{}{{rest}}", after.join(" "))
            } else {
                format!("{before}{{caller}}{{rest}}")
            }
        }
        None => {
            let first: Vec<&str> = text.split(' ').take(5).collect();
            format!("{}{{rest}}", first.join(" "))
        }
    };
    usable(&words).then_some(words)
}

/// Where the first phone number in `text` is (six digits or more), start and end.
fn number_at(text: &str) -> Option<(usize, usize)> {
    for (start, first) in text.char_indices() {
        if !(first.is_ascii_digit() || matches!(first, '+' | '(')) {
            continue;
        }
        let left = text.get(start..).unwrap_or("");
        let mut run = 0;
        for (i, c) in left.char_indices() {
            if !fits_blank(Blank::Caller, c) {
                break;
            }
            run = i + c.len_utf8();
        }
        let number = left.get(..run).unwrap_or("");
        let number = number.trim_end_matches([' ', '-', '(']);
        if number.chars().filter(char::is_ascii_digit).count() >= 6 {
            return Some((start, start + number.len()));
        }
    }
    None
}

/// The wordings in Plenty's list online (`data/voicemail-wordings.json`: `{"wordings": [{"kind": "voicemail" or
/// "missed", "words": "…"}]}`), the usable ones only.
pub fn from_list(doc: &serde_json::Value) -> Vec<More> {
    let mut out = Vec::new();
    let all = doc.get("wordings").and_then(serde_json::Value::as_array);
    for w in all.into_iter().flatten() {
        let kind = match w.get("kind").and_then(serde_json::Value::as_str) {
            Some("voicemail") => Kind::Voicemail,
            Some("missed") => Kind::Missed,
            _ => continue,
        };
        let words = w.get("words").and_then(serde_json::Value::as_str);
        let words = words.unwrap_or("");
        if usable(words) {
            out.push(More {
                kind,
                words: words.to_string(),
            });
        }
    }
    out
}

/// A day and a time on the phone's clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// The year (four digits).
    pub year: i64,
    /// The month, 1 to 12.
    pub month: i64,
    /// The day of the month.
    pub day: i64,
    /// The hour, 0 to 23.
    pub hour: i64,
    /// The minute.
    pub minute: i64,
}

impl Moment {
    /// Milliseconds since 1970 as if the phone's clock were UTC: take the phone's offset away for the moment itself.
    pub fn as_utc_ms(&self) -> i64 {
        // days from 1 March of year 0 (Howard Hinnant's days_from_civil)
        let y = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (self.month + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146_097 + doe - 719_468;
        ((days * 24 + self.hour) * 60 + self.minute) * 60_000
    }
}

/// The year of a moment on the phone's clock (ms since 1970 with the phone's offset added).
pub fn year_of(local_ms: i64) -> i64 {
    // Howard Hinnant's civil_from_days
    let z = local_ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    yoe + era * 400 + i64::from(mp >= 10)
}

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

fn month_named(word: &str) -> Option<i64> {
    let w = word.trim_end_matches('.').to_ascii_lowercase();
    if w.len() < 3 {
        return None;
    }
    MONTHS
        .iter()
        .position(|m| w.starts_with(m))
        .and_then(|i| i64::try_from(i + 1).ok())
}

/// A notice's day ("25/12/2026", "25/12/26", "25-12-2026", "2026-12-25", "25 Dec 2026", "25 December"; the day first,
/// as Australia writes it) and time ("3:18 PM", "3:18pm", "15:18") as a [`Moment`]. `year`: the year to take when
/// the day has none. `None` when they don't read as a day and a time.
pub fn moment(date: &str, time: &str, year: i64) -> Option<Moment> {
    let (y, m, d) = day_of(date.trim(), year)?;
    let (hour, minute) = time_of(time.trim())?;
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some(Moment {
        year: y,
        month: m,
        day: d,
        hour,
        minute,
    })
}

fn day_of(date: &str, year: i64) -> Option<(i64, i64, i64)> {
    let full = |y: i64| if y < 100 { 2000 + y } else { y };
    let nums: Vec<&str> = date
        .split(['/', '-', '.'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if nums.len() >= 2 && nums.iter().all(|n| n.chars().all(|c| c.is_ascii_digit())) {
        let n: Vec<i64> = nums.iter().filter_map(|s| s.parse().ok()).collect();
        return match n.as_slice() {
            [y, m, d] if *y > 999 => Some((*y, *m, *d)),
            [d, m, y] => Some((full(*y), *m, *d)),
            [d, m] => Some((year, *m, *d)),
            _ => None,
        };
    }
    // "25 Dec 2026", "25 December", "Dec 25 2026" (a weekday before it is left out)
    let words: Vec<&str> = date.split([' ', ',']).filter(|s| !s.is_empty()).collect();
    let mut day = None;
    let mut month = None;
    let mut y = None;
    for w in words {
        let digits: String = w.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            let n: i64 = digits.parse().ok()?;
            if digits.len() == 4 {
                y = Some(n);
            } else if day.is_none() {
                day = Some(n);
            } else {
                y = Some(full(n));
            }
        } else if let Some(m) = month_named(w) {
            month = Some(m);
        }
    }
    Some((y.unwrap_or(year), month?, day?))
}

fn time_of(time: &str) -> Option<(i64, i64)> {
    let low = time.to_ascii_lowercase().replace('.', "");
    let pm = low.ends_with("pm");
    let am = low.ends_with("am");
    let clock = low.trim_end_matches("pm").trim_end_matches("am").trim();
    let (h, m) = clock.split_once(':')?;
    let h: i64 = h.trim().parse().ok()?;
    let m: i64 = m.trim().parse().ok()?;
    let hour = match (am, pm) {
        (true, _) if h == 12 => 0,
        (_, true) if h < 12 => h + 12,
        _ => h,
    };
    ((0..24).contains(&hour) && (0..60).contains(&m)).then_some((hour, m))
}

#[cfg(test)]
mod tests {
    use super::*;

    // made-up numbers only (0491 570 xxx is kept for drama in Australia)

    #[test]
    fn a_voicemail_notice_says_who_when_and_the_number_to_call() {
        let text = [
            "You have a new voicemail from 0491 570 156.",
            " Message was left on 25/12/2026 at 3:18 PM. Call 101 to listen.",
        ]
        .concat();
        let want = Notice {
            kind: Kind::Voicemail,
            caller: "0491 570 156".into(),
            date: "25/12/2026".into(),
            time: "3:18 PM".into(),
            listen: "101".into(),
        };
        assert_eq!(read(&text), Some(want));
    }

    #[test]
    fn a_missed_call_notice_says_who_and_when() {
        let text = [
            "You missed a call from +61491570157",
            " on 24/12/2026 at 11:11 AM. No message was left.",
        ]
        .concat();
        let want = Notice {
            kind: Kind::Missed,
            caller: "+61491570157".into(),
            date: "24/12/2026".into(),
            time: "11:11 AM".into(),
            listen: String::new(),
        };
        assert_eq!(read(&text), Some(want));
    }

    #[test]
    fn case_spaces_and_new_lines_dont_matter() {
        let text = [
            "you have a NEW voicemail from 0491 570 158.\n\n",
            "Message was left on 1/1/2027  at 9:05 am. Call 101 to listen.",
        ]
        .concat();
        let want = Notice {
            kind: Kind::Voicemail,
            caller: "0491 570 158".into(),
            date: "1/1/2027".into(),
            time: "9:05 am".into(),
            listen: "101".into(),
        };
        assert_eq!(read(&text), Some(want));
    }

    #[test]
    fn other_wordings_are_read_too() {
        let v = |s: &str| read(s).map(|n| (n.kind, n.caller));
        let vm = |s: &str| Some((Kind::Voicemail, s.to_string()));
        let missed = |s: &str| Some((Kind::Missed, s.to_string()));
        assert_eq!(
            v("You have a new voicemail from 0491570159. Dial 101."),
            vm("0491570159")
        );
        assert_eq!(
            v("New voicemail from (03) 9555 0123 at 4:00pm"),
            vm("(03) 9555 0123")
        );
        assert_eq!(
            v("0491 570 110 left you a voicemail. Call 101 to listen."),
            vm("0491 570 110")
        );
        assert_eq!(
            v("You have 2 new voicemails. Please call 101 to hear them."),
            vm("")
        );
        assert_eq!(
            v("Missed call from 0491 570 111 at 8:15 AM"),
            missed("0491 570 111")
        );
        assert_eq!(
            v("You missed a call from 0491 570 112."),
            missed("0491 570 112")
        );
    }

    #[test]
    fn ordinary_texts_are_not_notices() {
        for t in [
            "Running late, see you at 6",
            "Did you get my voicemail?",
            "I missed a call from you, what's up",
            "",
            "You have a new voicemail from the school",
        ] {
            assert_eq!(read(t), None, "{t}");
        }
    }

    #[test]
    fn every_wording_reads_and_has_a_hint() {
        for w in WORDINGS {
            assert!(parts(w.words).is_some(), "{}", w.words);
            let low = w.words.to_ascii_lowercase();
            assert!(HINTS.iter().any(|h| low.contains(h)), "{}", w.words);
        }
        assert_eq!(parts("from {who}"), None);
        assert_eq!(parts("from {caller"), None);
    }

    #[test]
    fn the_day_and_time_as_a_moment() {
        let at = |d: &str, t: &str| moment(d, t, 2026).map(|m| m.as_utc_ms());
        // 25 December 2026 at 15:18 on the phone's clock
        let want = Some(1_798_156_800_000 + 15 * 3_600_000 + 18 * 60_000);
        assert_eq!(at("25/12/2026", "3:18 PM"), want);
        assert_eq!(at("25/12/26", "3:18pm"), want);
        assert_eq!(at("2026-12-25", "15:18"), want);
        assert_eq!(at("25 Dec 2026", "3:18 p.m."), want);
        assert_eq!(at("Friday 25 December", "3:18 PM"), want);
        assert_eq!(at("25/12", "3:18 PM"), want);
        let day = 86_400_000;
        assert_eq!(
            at("1/1/2027", "12:05 AM").map(|x| x % day),
            Some(5 * 60_000)
        );
        let noon = Some(12 * 3_600_000 + 5 * 60_000);
        assert_eq!(at("1/1/2027", "12:05 PM").map(|x| x % day), noon);
        assert_eq!(at("yesterday", "3:18 PM"), None);
        assert_eq!(at("25/12/2026", "soon"), None);
        assert_eq!(at("45/13/2026", "3:18 PM"), None);
        assert_eq!(at("1/1/1970", "0:00"), Some(0));
    }

    #[test]
    fn the_year_of_a_moment() {
        assert_eq!(year_of(0), 1970);
        assert_eq!(year_of(1_798_156_800_000), 2026);
        // 31 December 2026 at 23:59, then 1 January 2027
        assert_eq!(year_of(1_798_761_540_000), 2026);
        assert_eq!(year_of(1_798_761_600_000), 2027);
        // 29 February 2028 and 1 March 2028
        assert_eq!(year_of(1_835_395_200_000), 2028);
        assert_eq!(year_of(1_835_481_600_000), 2028);
    }

    #[test]
    fn a_wording_from_the_list_or_taught_here_is_read_too() {
        let body = "Telco: 0491 570 006 rang and left a message. Dial 101.";
        assert_eq!(read(body), None, "no hint word, not built in");
        let taught = teach(body);
        assert_eq!(taught.as_deref(), Some("Telco: {caller}{rest}"));
        let more: Vec<More> = taught
            .into_iter()
            .map(|words| More {
                kind: Kind::Voicemail,
                words,
            })
            .collect();
        let n = read_with(body, &more);
        assert_eq!(n.as_ref().map(|n| n.kind), Some(Kind::Voicemail));
        assert_eq!(n.map(|n| n.caller).as_deref(), Some("0491 570 006"));
        assert_eq!(read_with("Telco: your bill is ready", &more), None);
        // a notice that starts with the number keeps the words after it
        assert_eq!(
            teach("0491 570 110 rang you, no message left").as_deref(),
            Some("{caller} rang you, no message{rest}")
        );
        // too little to know it by
        assert_eq!(teach("Hi"), None);
        assert!(!usable("{caller}{rest}"));
        assert!(!usable("Voicemail {nope}"));
    }

    #[test]
    fn the_list_online_gives_only_usable_wordings() {
        let doc = serde_json::json!({"wordings": [
            {"kind": "voicemail", "words": "Telco voicemail from {caller}{rest}"},
            {"kind": "missed", "words": "Telco missed call {caller}{rest}"},
            {"kind": "voicemail", "words": "{rest}"},
            {"kind": "other", "words": "Something else entirely {rest}"},
            {"words": "No kind given here {rest}"}
        ]});
        let kinds: Vec<Kind> = from_list(&doc).iter().map(|m| m.kind).collect();
        assert_eq!(kinds, [Kind::Voicemail, Kind::Missed]);
        assert!(from_list(&serde_json::json!({})).is_empty());
    }

    #[test]
    fn the_list_in_the_repo_is_every_built_in_wording_and_reads() {
        let text = include_str!("../../../data/voicemail-wordings.json");
        let doc: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let got = from_list(&doc);
        assert_eq!(got.len(), WORDINGS.len());
        for w in WORDINGS {
            assert!(
                got.iter().any(|m| m.words == w.words),
                "{} is in the list",
                w.words
            );
        }
    }
}
