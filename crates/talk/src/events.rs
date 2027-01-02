//! Events in a text, for Add to calendar (0.25.8; Declan, 2 Jan 2027: a missed call offered Add to calendar). Found on
//! the phone only. A chip shows only when the words really describe something coming up: a day and a time, a plan or
//! an invite, a booking or an appointment, scored as the inbox's Talk 0.25.8 calendar research sets out; never on a
//! code, a missed call or voicemail, a bank transaction, parcel tracking, a quoted line, the past, a cancellation or a
//! habit. What's filled in: a title ("Dinner with Sam", "Appointment – Northside Dental"), the day, the start and end
//! (a default length by kind when none is said), all day when there's no time, and the place after "at".
//!
//! Australian first: day/month order, arvo, tomoz, "Sat week", "half 7", AEST/AEDT, and the national days.

/// A time on the phone's clock: minutes since 1 January 1970 there.
pub type Minutes = i64;

/// An event found in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// "Dinner with Sam", "Appointment – Northside Dental".
    pub title: String,
    /// When it starts (the day's start when all day).
    pub start: Minutes,
    /// When it ends (the next day's start when all day).
    pub end: Minutes,
    /// No time was said.
    pub all_day: bool,
    /// The time is a guess from words like arvo or dinner.
    pub guessed: bool,
    /// Where, when the words say ("the pub", "Sam's place"); "" when they don't.
    pub place: String,
}

const DAY: i64 = 24 * 60;

/// Days since 1 January 1970 for a date (the proleptic Gregorian calendar).
pub fn days_from(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date for days since 1 January 1970: (year, month, day).
pub fn date_of(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// The day of the week, 0 Monday to 6 Sunday.
pub fn weekday_of(z: i64) -> i64 {
    (z + 3).rem_euclid(7)
}

fn days_in(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
    }
}

const WEEKDAYS: [&[&str]; 7] = [
    &["monday", "mon", "mondays"],
    &["tuesday", "tue", "tues", "tuesdays"],
    &["wednesday", "wed", "weds", "wednesdays"],
    &["thursday", "thu", "thur", "thurs", "thursdays"],
    &["friday", "fri", "fridays"],
    &["saturday", "sat", "saturdays"],
    &["sunday", "sun", "sundays"],
];
const MONTHS: [&[&str]; 12] = [
    &["january", "jan"],
    &["february", "feb"],
    &["march", "mar"],
    &["april", "apr"],
    &["may"],
    &["june", "jun"],
    &["july", "jul"],
    &["august", "aug"],
    &["september", "sep", "sept"],
    &["october", "oct"],
    &["november", "nov"],
    &["december", "dec"],
];
const WEEKDAY_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A thing people arrange: its words, the title's word for it, how long it goes for by default (minutes; 0 all day),
/// and whether it's a business's.
type Noun = (&'static str, &'static str, i64, bool);

/// The things people arrange.
const NOUNS: &[Noun] = &[
    // (words, title, length, a business's)
    ("appointment", "Appointment", 30, true),
    ("appt", "Appointment", 30, true),
    ("consult", "Consult", 30, true),
    ("telehealth consult", "Telehealth consult", 30, true),
    ("check-up", "Check-up", 30, true),
    ("checkup", "Check-up", 30, true),
    ("vaccinations", "Vaccinations", 30, true),
    ("booking", "Booking", 60, true),
    ("booked in", "Booking", 60, true),
    ("booked", "Booking", 60, true),
    ("reservation", "Reservation", 120, true),
    ("flight", "Flight", 60, true),
    ("tickets", "Tickets", 120, true),
    ("excursion", "Excursion", 60, true),
    ("inspection", "Inspection", 60, true),
    ("delivery", "Delivery", 60, true),
    ("session", "Session", 60, false),
    ("class", "Class", 60, false),
    ("lesson", "Lesson", 60, false),
    ("training", "Training", 60, false),
    ("game", "Game", 120, false),
    ("match", "Match", 120, false),
    ("footy", "Footy", 180, false),
    ("party", "Party", 180, false),
    ("bbq", "BBQ", 120, false),
    ("barbie", "BBQ", 120, false),
    ("dinner", "Dinner", 120, false),
    ("lunch", "Lunch", 60, false),
    ("brekkie", "Breakfast", 60, false),
    ("breakfast", "Breakfast", 60, false),
    ("coffee", "Coffee", 60, false),
    ("drinks", "Drinks", 120, false),
    ("catch up", "Catch up", 60, false),
    ("catch-up", "Catch up", 60, false),
    ("meeting", "Meeting", 60, false),
    ("interview", "Interview", 60, false),
    ("assembly", "Assembly", 60, false),
    ("concert", "Concert", 180, false),
    ("gig", "Gig", 180, false),
    ("show", "Show", 120, false),
    ("movie", "Movie", 120, false),
    ("movies", "Movie", 120, false),
    ("wedding", "Wedding", 0, false),
    ("funeral", "Funeral", 120, false),
    ("service", "Service", 60, false),
    ("camping", "Camping", 0, false),
    ("pick up", "Pick up", 60, false),
    ("pick you up", "Pick up", 60, false),
    ("drop off", "Drop off", 60, false),
];

/// Words that plan or invite.
const PLANS: &[&str] = &[
    "meet",
    "see you",
    "c u",
    "let's",
    "lets",
    "wanna",
    "come over",
    "come round",
    "join us",
    "invite",
    "rsvp",
    "reminder",
    "confirmed",
    "is scheduled",
    "will arrive",
    "how about",
    "same again",
];

/// Words that ask someone along outright (count for more than a plan).
const INVITES: &[&str] = &[
    "are we still on",
    "save the date",
    "you free",
    "can you make",
    "keen",
];

/// Words that say it's gone by.
const PAST: &[&str] = &[
    "was",
    "were",
    "had",
    "went",
    "did",
    "yesterday",
    "last night",
    "last week",
    "ago",
    "last friday",
    "last saturday",
    "last sunday",
    "last monday",
    "last tuesday",
    "last wednesday",
    "last thursday",
];

/// Words that call it off.
const NOT_ON: &[&str] = &[
    "can't",
    "cant",
    "cannot",
    "can not",
    "cancelled",
    "canceled",
    "postponed",
    "not this",
    "won't",
    "wont",
    "no longer",
];

/// Words that say it's a habit, not one thing.
const HABITS: &[&str] = &["every", "always", "each week", "weekly"];

/// Texts that never get a chip: codes, calls, money, tracking, offers.
const NEVER: &[&str] = &[
    "missed call",
    "missed a call",
    "missed calls",
    "tried to call",
    "called you",
    "voicemail",
    "left a message",
    "spent",
    "purchase",
    "debited",
    "card ending",
    "transaction",
    "out for delivery",
    "in transit",
    "has been delivered",
    "was delivered",
    "track at",
    "tracking",
    "sale ends",
    "offer ends",
    "expires",
    "forwarded message",
    "verification code",
    "security code",
    "one-time",
    "passcode",
    "otp",
];

/// Words that make a bare hour the morning, and the evening.
const MORNING: &[&str] = &[
    "brekkie",
    "breakfast",
    "coffee",
    "morning",
    "drop off",
    "appointment",
    "appt",
    "flight",
    "dawn",
    "be ready by",
    "departs",
    "consult",
];
const EVENING: &[&str] = &[
    "dinner",
    "drinks",
    "tonight",
    "party",
    "bbq",
    "pub",
    "movie",
    "after work",
    "starts",
    "gig",
    "show",
    "doors",
    "footy",
    "tea",
];

/// The time zones a text may name, and how far ahead of UTC they are (minutes).
const ZONES: &[(&str, i64)] = &[
    ("aest", 600),
    ("aedt", 660),
    ("acst", 570),
    ("acdt", 630),
    ("awst", 480),
    ("nzdt", 780),
    ("nzst", 720),
];

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Word,
    Num,
    Mark,
}

#[derive(Debug, Clone)]
struct Tok {
    text: String,
    kind: Kind,
    /// Joined to the one before (no space between: "7pm", "14th", "SA512").
    glued: bool,
}

fn tokens(text: &str) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let cs: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut space = true;
    while i < cs.len() {
        let c = cs.get(i).copied().unwrap_or(' ');
        if c.is_whitespace() {
            space = true;
            i += 1;
            continue;
        }
        let glued = !space;
        space = false;
        if c.is_ascii_digit() {
            let mut j = i;
            while cs.get(j).is_some_and(|c| c.is_ascii_digit())
                || (cs
                    .get(j)
                    .is_some_and(|c| matches!(c, ':' | '.' | '/' | '-'))
                    && cs.get(j + 1).is_some_and(char::is_ascii_digit)
                    && cs.get(j.wrapping_sub(1)).is_some_and(char::is_ascii_digit))
            {
                j += 1;
            }
            out.push(Tok {
                text: cs.get(i..j).map(|s| s.iter().collect()).unwrap_or_default(),
                kind: Kind::Num,
                glued,
            });
            i = j;
        } else if c.is_alphabetic() {
            let mut j = i;
            while cs
                .get(j)
                .is_some_and(|c| c.is_alphabetic() || *c == '\'' || *c == '’')
            {
                j += 1;
            }
            let w: String = cs
                .get(i..j)
                .map(|s| s.iter().collect::<String>())
                .unwrap_or_default()
                .to_lowercase()
                .replace('’', "'");
            let w = w.trim_end_matches('\'').to_string();
            out.push(Tok {
                text: normal(&w).to_string(),
                kind: Kind::Word,
                glued,
            });
            i = j;
        } else {
            out.push(Tok {
                text: c.to_string(),
                kind: Kind::Mark,
                glued,
            });
            i += 1;
        }
    }
    out
}

/// One spelling for each word: tmrw, tomoz and 2moro are tomorrow; arvo is the afternoon.
fn normal(w: &str) -> &str {
    match w {
        "tmrw" | "tmr" | "tomoz" | "tomorow" | "tmw" => "tomorrow",
        "tonite" | "nite" => "tonight",
        "arvo" => "afternoon",
        "wknd" => "weekend",
        "nxt" => "next",
        "midday" => "noon",
        _ => w,
    }
}

fn word(toks: &[Tok], i: usize) -> &str {
    toks.get(i).map_or("", |t| t.text.as_str())
}

fn is_word(toks: &[Tok], i: usize, w: &str) -> bool {
    toks.get(i)
        .is_some_and(|t| t.kind == Kind::Word && t.text == w)
}

fn num(toks: &[Tok], i: usize) -> Option<u32> {
    toks.get(i)
        .filter(|t| t.kind == Kind::Num && t.text.chars().all(|c| c.is_ascii_digit()))
        .and_then(|t| t.text.parse().ok())
}

/// A day found: the day (days since 1970), where its words are, and whether it's a guess against the words
/// ("Tue 13 Jan" when the 13th is a Wednesday).
#[derive(Debug, Clone, Copy)]
struct DayAt {
    day: i64,
    from: usize,
    to: usize,
    mismatch: bool,
    /// Only a part of the day (tonight, this arvo): counts for less.
    part: bool,
    /// Said on its own without a weekday or date (today from "tonight"), or "the Sat" said today and the time is ahead.
    today_if_ahead: bool,
    /// A weekday said in the plural (Mondays): a habit.
    plural: bool,
}

/// A time found: minutes after midnight, whether it was written out (7pm, 9:15am) or bare or a word (7, arvo), an
/// end when it's a range, and where.
#[derive(Debug, Clone, Copy)]
struct TimeAt {
    min: i64,
    end: Option<i64>,
    exact: bool,
    guessed: bool,
    from: usize,
    to: usize,
    zone: Option<i64>,
    /// Said without am or pm (decided by the words around it).
    open: bool,
    till_late: bool,
}

fn weekday_word(w: &str) -> Option<(i64, bool)> {
    WEEKDAYS.iter().position(|ws| ws.contains(&w)).map(|i| {
        (
            i as i64,
            w.ends_with('s')
                && w.len() > 4
                && !w.ends_with("tues")
                && !w.ends_with("thurs")
                && !w.ends_with("weds"),
        )
    })
}

fn month_word(w: &str) -> Option<u32> {
    MONTHS
        .iter()
        .position(|ms| ms.contains(&w))
        .map(|i| i as u32 + 1)
}

/// The next day on or after `from` that's weekday `wd` (0 Monday).
fn next_weekday(from: i64, wd: i64) -> i64 {
    from + (wd - weekday_of(from)).rem_euclid(7)
}

/// A date with no year: this year's if it's still to come (or only just gone by, as a past one), else next year's
/// when it's more than two months gone.
fn with_year(today: i64, m: u32, d: u32) -> Option<i64> {
    let (y, _, _) = date_of(today);
    if d == 0 || d > days_in(y, m) {
        return None;
    }
    let this = days_from(y, m, d);
    if this >= today || today - this <= 62 {
        Some(this)
    } else {
        Some(days_from(y + 1, m, d))
    }
}

fn full_year(y: u32) -> i64 {
    if y < 100 {
        2000 + i64::from(y)
    } else {
        i64::from(y)
    }
}

/// The national days that have one date (Melbourne Cup: the first Tuesday of November).
fn holiday(toks: &[Tok], i: usize, today: i64) -> Option<(i64, usize)> {
    let (y, _, _) = date_of(today);
    let two = format!("{} {}", word(toks, i), word(toks, i + 1));
    let three = format!("{two} {}", word(toks, i + 2));
    let next = |m: u32, d: u32| {
        let this = days_from(y, m, d);
        if this >= today {
            this
        } else {
            days_from(y + 1, m, d)
        }
    };
    let cup = |y: i64| next_weekday(days_from(y, 11, 1), 1);
    match (two.as_str(), three.as_str()) {
        (_, "christmas eve day") => None,
        ("australia day", _) => Some((next(1, 26), 2)),
        ("anzac day", _) => Some((next(4, 25), 2)),
        ("boxing day", _) => Some((next(12, 26), 2)),
        ("christmas day", _) => Some((next(12, 25), 2)),
        ("christmas eve", _) => Some((next(12, 24), 2)),
        ("melbourne cup", _) | ("cup day", _) => {
            let c = cup(y);
            Some((if c >= today { c } else { cup(y + 1) }, 2))
        }
        _ if word(toks, i) == "christmas" => Some((next(12, 25), 1)),
        _ => None,
    }
}

/// Every day the text names.
fn days(toks: &[Tok], today: i64) -> Vec<DayAt> {
    let mut out = Vec::new();
    let mut i = 0;
    let mk = |day: i64, from: usize, to: usize| DayAt {
        day,
        from,
        to,
        mismatch: false,
        part: false,
        today_if_ahead: false,
        plural: false,
    };
    while i < toks.len() {
        let w = word(toks, i);
        let t = toks.get(i).map(|t| t.kind.clone());
        // today, tonight, this morning, this arvo, tomorrow (and its part of the day)
        if t == Some(Kind::Word) {
            match w {
                "today" => {
                    out.push(mk(today, i, i + 1));
                    i += 1;
                    continue;
                }
                "tonight" | "2nite" => {
                    out.push(DayAt {
                        part: true,
                        ..mk(today, i, i + 1)
                    });
                    i += 1;
                    continue;
                }
                "this" if matches!(word(toks, i + 1), "morning" | "afternoon" | "evening") => {
                    out.push(DayAt {
                        part: true,
                        ..mk(today, i, i + 2)
                    });
                    i += 2;
                    continue;
                }
                "tomorrow" | "2moro" => {
                    out.push(mk(today + 1, i, i + 1));
                    i += 1;
                    continue;
                }
                "in" | "a"
                    if matches!(word(toks, i + 1), "fortnight")
                        || (w == "in"
                            && word(toks, i + 1) == "a"
                            && word(toks, i + 2) == "fortnight") =>
                {
                    let to = if w == "in" && word(toks, i + 1) == "a" {
                        i + 3
                    } else {
                        i + 2
                    };
                    out.push(mk(today + 14, i, to));
                    i = to;
                    continue;
                }
                "in" if num(toks, i + 1).is_some()
                    && matches!(word(toks, i + 2), "weeks" | "week" | "days" | "day") =>
                {
                    let n = i64::from(num(toks, i + 1).unwrap_or(0));
                    let by = if word(toks, i + 2).starts_with("week") {
                        7
                    } else {
                        1
                    };
                    out.push(mk(today + n * by, i, i + 3));
                    i += 3;
                    continue;
                }
                _ => {}
            }
            if let Some((day, n)) = holiday(toks, i, today) {
                out.push(mk(day, i, i + n));
                i += n;
                continue;
            }
            // [this|next] weekday [week] [the] [12th | 12 Jan | 12/1]
            let (lead, at) = match w {
                "this" | "next" if weekday_word(word(toks, i + 1)).is_some() => (w, i + 1),
                _ => ("", i),
            };
            if let Some((wd, plural)) = weekday_word(word(toks, at)) {
                let mut to = at + 1;
                let mut day = match lead {
                    "next" => {
                        let near = next_weekday(today, wd);
                        // in next week (weeks start on Monday): the nearest; later this week: a week on
                        let next_monday = today + 7 - weekday_of(today);
                        let near = if near == today { today + 7 } else { near };
                        if near >= next_monday {
                            near
                        } else {
                            near + 7
                        }
                    }
                    _ => next_weekday(today, wd),
                };
                let mut ahead = day == today;
                if is_word(toks, to, "week") {
                    day = if day == today { today + 7 } else { day + 7 };
                    ahead = false;
                    to += 1;
                }
                // a date after it: that date is the day (and a weekday that doesn't fit it is noted)
                let skip_the = usize::from(is_word(toks, to, "the"));
                if let Some((d, dto)) = date_at(toks, to + skip_the, today) {
                    let mismatch = weekday_of(d) != wd;
                    out.push(DayAt {
                        mismatch,
                        plural,
                        ..mk(d, i, dto)
                    });
                    i = dto;
                    continue;
                }
                if let Some(n) = num(toks, to + skip_the)
                    .filter(|n| (1..=31).contains(n))
                    .filter(|_| matches!(word(toks, to + skip_the + 1), "th" | "st" | "nd" | "rd"))
                {
                    // "Sat 9th": the next one with that date
                    let mut d = today;
                    for _ in 0..62 {
                        let (_, _, dd) = date_of(d);
                        if dd == n {
                            break;
                        }
                        d += 1;
                    }
                    out.push(DayAt {
                        mismatch: weekday_of(d) != wd,
                        ..mk(d, i, to + skip_the + 2)
                    });
                    i = to + skip_the + 2;
                    continue;
                }
                out.push(DayAt {
                    today_if_ahead: ahead,
                    plural,
                    ..mk(day, i, to)
                });
                i = to;
                continue;
            }
            // the 14th, on the 14th
            if w == "the" {
                if let Some(n) = num(toks, i + 1).filter(|n| (1..=31).contains(n)) {
                    if matches!(word(toks, i + 2), "th" | "st" | "nd" | "rd")
                        && toks.get(i + 2).is_some_and(|t| t.glued)
                    {
                        if let Some((d, dto)) = date_at(toks, i + 1, today) {
                            out.push(mk(d, i, dto));
                            i = dto;
                            continue;
                        }
                        let mut d = today;
                        for _ in 0..62 {
                            if date_of(d).2 == n {
                                break;
                            }
                            d += 1;
                        }
                        out.push(mk(d, i, i + 3));
                        i += 3;
                        continue;
                    }
                }
            }
            // Jan 12 (and its year)
            if let Some(m) = month_word(w) {
                if let Some(d) = num(toks, i + 1).filter(|d| (1..=31).contains(d)) {
                    let mut to = i + 2;
                    if matches!(word(toks, to), "th" | "st" | "nd" | "rd")
                        && toks.get(to).is_some_and(|t| t.glued)
                    {
                        to += 1;
                    }
                    let day = match num(toks, to).filter(|y| (2000..=2100).contains(y)) {
                        Some(y) => {
                            to += 1;
                            (d <= days_in(i64::from(y), m)).then(|| days_from(i64::from(y), m, d))
                        }
                        None => with_year(today, m, d),
                    };
                    if let Some(day) = day {
                        out.push(mk(day, i, to));
                        i = to;
                        continue;
                    }
                }
            }
        }
        if t == Some(Kind::Num) {
            if let Some((d, to)) = date_at(toks, i, today) {
                out.push(mk(d, i, to));
                i = to;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// A date written out at `i`: 12/1, 12/01/27, 12.06.27, 2027-01-12, 12 Jan, 12th of January (and its year).
fn date_at(toks: &[Tok], i: usize, today: i64) -> Option<(i64, usize)> {
    let t = toks.get(i).filter(|t| t.kind == Kind::Num)?;
    let before = toks.get(i.wrapping_sub(1));
    if before.is_some_and(|b| b.glued_to_next_money()) {
        return None;
    }
    let parts: Vec<&str> = t.text.split(['/', '.', '-']).collect();
    let sep = t.text.chars().find(|c| matches!(c, '/' | '.' | '-'));
    let n = |s: Option<&&str>| s.and_then(|s| s.parse::<u32>().ok());
    match (parts.len(), sep) {
        (2, Some('/')) => {
            let (d, m) = (n(parts.first())?, n(parts.get(1))?);
            if !(1..=12).contains(&m) {
                return None;
            }
            Some((with_year(today, m, d)?, i + 1))
        }
        (3, Some(_)) => {
            let (a, b, c) = (n(parts.first())?, n(parts.get(1))?, n(parts.get(2))?);
            let (y, m, d) = if parts.first().is_some_and(|p| p.len() == 4) {
                (full_year(a), b, c)
            } else {
                (full_year(c), b, a)
            };
            if !(1..=12).contains(&m) || d == 0 || d > days_in(y, m) || !(2000..=2100).contains(&y)
            {
                return None;
            }
            Some((days_from(y, m, d), i + 1))
        }
        (1, None) => {
            let d = n(parts.first())?;
            if !(1..=31).contains(&d) {
                return None;
            }
            let mut j = i + 1;
            if matches!(word(toks, j), "th" | "st" | "nd" | "rd")
                && toks.get(j).is_some_and(|t| t.glued)
            {
                j += 1;
            }
            if is_word(toks, j, "of") {
                j += 1;
            }
            let m = month_word(word(toks, j))?;
            j += 1;
            match num(toks, j).filter(|y| (2000..=2100).contains(y)) {
                Some(y) => {
                    let y = full_year(y);
                    (d <= days_in(y, m)).then(|| (days_from(y, m, d), j + 1))
                }
                None => Some((with_year(today, m, d)?, j)),
            }
        }
        _ => None,
    }
}

impl Tok {
    fn glued_to_next_money(&self) -> bool {
        self.kind == Kind::Mark && matches!(self.text.as_str(), "$" | "£" | "€")
    }
}

/// Every time the text names.
fn times(toks: &[Tok]) -> Vec<TimeAt> {
    let mut out: Vec<TimeAt> = Vec::new();
    let mut i = 0;
    let mk = |min: i64, from: usize, to: usize, exact: bool, open: bool| TimeAt {
        min,
        end: None,
        exact,
        guessed: false,
        from,
        to,
        zone: None,
        open,
        till_late: false,
    };
    while i < toks.len() {
        let w = word(toks, i);
        if toks.get(i).is_some_and(|t| t.kind == Kind::Word) {
            let said = match w {
                "noon" => Some((12 * 60, 1, true)),
                "midnight" => Some((23 * 60 + 59, 1, true)),
                "lunchtime" => Some((12 * 60, 1, false)),
                "half" => {
                    let (skip, h) = if is_word(toks, i + 1, "past") {
                        (2, num(toks, i + 2))
                    } else {
                        (1, num(toks, i + 1))
                    };
                    h.filter(|h| (1..=12).contains(h))
                        .map(|h| (i64::from(h) * 60 + 30, skip + 1, true))
                }
                "quarter" if matches!(word(toks, i + 1), "past" | "to") => {
                    num(toks, i + 2).filter(|h| (1..=12).contains(h)).map(|h| {
                        let h = i64::from(h) * 60;
                        (
                            if word(toks, i + 1) == "past" {
                                h + 15
                            } else {
                                h - 15
                            },
                            3,
                            true,
                        )
                    })
                }
                _ => None,
            };
            if let Some((min, n, exact)) = said {
                let open = !matches!(w, "noon" | "midnight" | "lunchtime");
                out.push(TimeAt {
                    guessed: !exact,
                    ..mk(min, i, i + n, exact, open)
                });
                i += n;
                continue;
            }
        }
        if let Some(t) = time_at(toks, i) {
            let mut t = t;
            // a range: 2-4pm, 10am-2pm, 2 to 4pm, 2 till 4, from 6 till late
            let mut j = t.to;
            let dash = toks
                .get(j)
                .is_some_and(|x| x.kind == Kind::Mark && (x.text == "-" || x.text == "–"));
            if dash
                || matches!(word(toks, j), "to" | "till" | "til" | "until")
                || (is_word(toks, j, "and") && is_word(toks, t.from.wrapping_sub(1), "between"))
            {
                j += 1;
                if is_word(toks, j, "late") {
                    t.till_late = true;
                    t.to = j + 1;
                } else if let Some(e) = time_at(toks, j) {
                    // pm on the end goes for the start too ("2-4pm")
                    if t.open && !e.open {
                        let pm = e.min >= 12 * 60;
                        if pm && t.min < 12 * 60 && t.min + 12 * 60 <= e.min {
                            t.min += 12 * 60;
                        }
                        t.open = false;
                    }
                    t.end = Some(e.min);
                    t.to = e.to;
                    t.exact = t.exact || e.exact;
                    if e.zone.is_some() {
                        t.zone = e.zone;
                    }
                }
            }
            i = t.to;
            out.push(t);
            continue;
        }
        // a range glued into one token by the tokeniser: "2-4" then "pm"
        if let Some(tk) = toks.get(i).filter(|t| {
            t.kind == Kind::Num && t.text.contains('-') && t.text.matches('-').count() == 1
        }) {
            let parts: Vec<&str> = tk.text.split('-').collect();
            let (a, b) = (
                parts.first().and_then(|s| s.parse::<i64>().ok()),
                parts.get(1).and_then(|s| s.parse::<i64>().ok()),
            );
            if let (Some(a), Some(b)) = (a, b) {
                let ap = word(toks, i + 1);
                if (1..=12).contains(&a)
                    && (1..=12).contains(&b)
                    && matches!(ap, "am" | "pm")
                    && toks.get(i + 1).is_some_and(|t| t.glued)
                {
                    let add = if ap == "pm" { 12 * 60 } else { 0 };
                    let h = |x: i64| {
                        if x == 12 {
                            if ap == "pm" {
                                12 * 60
                            } else {
                                0
                            }
                        } else {
                            x * 60 + add
                        }
                    };
                    out.push(TimeAt {
                        end: Some(h(b)),
                        ..mk(h(a), i, i + 2, true, false)
                    });
                    i += 2;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// A clock time at `i`: 7pm, 7 pm, 7p, 7.30pm, 7:30, 19:30, 11:00 AM, 1930 (with "at" or "hrs" or a zone), a bare
/// hour after at/from/by/around/about/starts/after or before "ish" or "?".
fn time_at(toks: &[Tok], i: usize) -> Option<TimeAt> {
    let t = toks.get(i).filter(|t| t.kind == Kind::Num)?;
    let before = toks.get(i.wrapping_sub(1));
    if before.is_some_and(|b| b.glued_to_next_money() || (b.kind == Kind::Word && t.glued)) {
        return None;
    }
    let mut to = i + 1;
    let ap_tok = toks
        .get(to)
        .filter(|x| x.kind == Kind::Word)
        .map(|x| x.text.as_str());
    let ap = match ap_tok {
        Some("am" | "a") => Some(false),
        Some("pm" | "p") => Some(true),
        _ => None,
    };
    if ap.is_some() {
        to += 1;
    }
    let (h, m, written) = if let Some((a, b)) = t.text.split_once([':', '.']) {
        if b.len() != 2 || b.contains([':', '.', '/', '-']) {
            return None;
        }
        (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?, true)
    } else if t.text.len() == 4 && t.text.chars().all(|c| c.is_ascii_digit()) {
        let lead = before.is_some_and(|b| matches!(b.text.as_str(), "at" | "from" | "by"));
        let hrs = is_word(toks, i + 1, "hrs") || ZONES.iter().any(|(z, _)| is_word(toks, i + 1, z));
        if !(lead || hrs) {
            return None;
        }
        if is_word(toks, i + 1, "hrs") {
            to += 1;
        }
        let v: i64 = t.text.parse().ok()?;
        (v / 100, v % 100, true)
    } else if t.text.chars().all(|c| c.is_ascii_digit()) && t.text.len() <= 2 {
        let h: i64 = t.text.parse().ok()?;
        if ap.is_none() {
            let lead = before.is_some_and(|b| {
                matches!(
                    b.text.as_str(),
                    "at" | "from"
                        | "by"
                        | "around"
                        | "about"
                        | "approx"
                        | "starts"
                        | "after"
                        | "till"
                        | "til"
                        | "until"
                        | "to"
                        | "and"
                )
            });
            let ish = is_word(toks, i + 1, "ish");
            let asked = toks.get(i + 1).is_some_and(|x| x.text == "?");
            // after "the", a number is a day ("the 14th"); "80th", "5th" aren't times
            let nth = matches!(word(toks, i + 1), "th" | "st" | "nd" | "rd");
            if nth || !(lead || ish || asked) {
                return None;
            }
            if ish {
                to += 1;
            }
        }
        (h, 0, false)
    } else {
        return None;
    };
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
        return None;
    }
    // what comes after: a price, a measurement or a count ("7.5 km", "each", "degrees", "people")
    let next = word(toks, to);
    if matches!(
        next,
        "each"
            | "total"
            | "owing"
            | "km"
            | "kg"
            | "degrees"
            | "people"
            | "min"
            | "mins"
            | "minutes"
            | "hours"
            | "years"
            | "yrs"
            | "percent"
    ) {
        return None;
    }
    let mut min = h * 60 + m;
    let open = ap.is_none() && h <= 12;
    if let Some(pm) = ap {
        if h > 12 || h == 0 {
            return None;
        }
        min = match (pm, h) {
            (true, 12) => 12 * 60 + m,
            (true, _) => (h + 12) * 60 + m,
            (false, 12) => m,
            (false, _) => h * 60 + m,
        };
    }
    let mut zone = None;
    if let Some((_, off)) = ZONES.iter().find(|(z, _)| is_word(toks, to, z)) {
        zone = Some(*off);
        to += 1;
    }
    Some(TimeAt {
        min,
        end: None,
        exact: written || ap.is_some(),
        guessed: false,
        from: i,
        to,
        zone,
        open,
        till_late: false,
    })
}

fn has(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| contains_words(text, w))
}

/// Where `w` first is in `text` on word edges (bytes).
fn first_at(text: &str, w: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = text.get(from..).and_then(|t| t.find(w)) {
        let s = from + at;
        let e = s + w.len();
        let before = text
            .get(..s)
            .and_then(|t| t.chars().last())
            .is_none_or(|c| !c.is_alphanumeric());
        let after = text
            .get(e..)
            .and_then(|t| t.chars().next())
            .is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return Some(s);
        }
        from = e;
    }
    None
}

/// Whether `w` is in `text` on word edges.
fn contains_words(text: &str, w: &str) -> bool {
    let mut from = 0;
    while let Some(at) = text.get(from..).and_then(|t| t.find(w)) {
        let s = from + at;
        let e = s + w.len();
        let before = text
            .get(..s)
            .and_then(|t| t.chars().last())
            .is_none_or(|c| !c.is_alphanumeric());
        let after = text
            .get(e..)
            .and_then(|t| t.chars().next())
            .is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return true;
        }
        from = e;
    }
    false
}

/// The text with what isn't a time blanked: quoted lines ("> …"), links, phone numbers.
fn cleaned(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('>'))
        .collect();
    let mut out: Vec<String> = Vec::new();
    for l in lines {
        let mut words: Vec<String> = Vec::new();
        for w in l.split_whitespace() {
            let lw = w.to_lowercase();
            if lw.contains("://")
                || lw.starts_with("www.")
                || (lw.contains('.') && lw.contains('/') && lw.chars().any(char::is_alphabetic))
                || lw.contains('@') && lw.contains('.')
            {
                words.push("link".into());
            } else {
                words.push(w.to_string());
            }
        }
        out.push(words.join(" "));
    }
    let joined = out.join("\n");
    // phone numbers: 04xx xxx xxx, 0x xxxx xxxx, 13 xx xx, 1300/1800 xxx xxx, +61…
    let cs: Vec<char> = joined.chars().collect();
    let mut keep: Vec<char> = cs.clone();
    let mut i = 0;
    while i < cs.len() {
        let start_ok = i == 0
            || !cs
                .get(i - 1)
                .is_some_and(|c| c.is_alphanumeric() || *c == ':' || *c == '.');
        if start_ok
            && (cs.get(i).is_some_and(char::is_ascii_digit)
                || (cs.get(i) == Some(&'+') && cs.get(i + 1).is_some_and(char::is_ascii_digit)))
        {
            let mut j = i;
            let mut digits = 0;
            let mut groups = 1;
            while j < cs.len() {
                let c = cs.get(j).copied().unwrap_or(' ');
                if c.is_ascii_digit() {
                    digits += 1;
                    j += 1;
                } else if (c == ' ' || c == '-')
                    && cs.get(j + 1).is_some_and(char::is_ascii_digit)
                    && digits > 0
                    && cs.get(j.wrapping_sub(1)).is_some_and(char::is_ascii_digit)
                {
                    groups += 1;
                    j += 1;
                } else if c == '+' && j == i {
                    j += 1;
                } else {
                    break;
                }
            }
            let first: String = cs
                .get(i..j)
                .map(|s| s.iter().filter(|c| c.is_ascii_digit()).collect())
                .unwrap_or_default();
            let phone = (digits >= 8 && groups >= 2)
                || digits >= 9
                || (first.starts_with("13") && digits == 6 && groups >= 2)
                || ((first.starts_with("1300") || first.starts_with("1800")) && digits >= 10);
            if phone {
                for c in keep.iter_mut().take(j).skip(i) {
                    *c = 'x';
                }
            }
            i = j.max(i + 1);
            continue;
        }
        i += 1;
    }
    keep.into_iter().collect()
}

/// The clauses of a text (split at commas, full stops, question marks and the like), each with where it starts and
/// ends in the tokens.
fn clauses(toks: &[Tok]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut s = 0;
    for (i, t) in toks.iter().enumerate() {
        if t.kind == Kind::Mark && matches!(t.text.as_str(), "," | "." | "?" | "!" | ";" | "\n") {
            out.push((s, i));
            s = i + 1;
        }
    }
    out.push((s, toks.len()));
    out
}

fn text_between(toks: &[Tok], a: usize, b: usize) -> String {
    toks.get(a..b.min(toks.len()))
        .map(|ts| {
            ts.iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// The place: the words after "at" or "@" that aren't a time ("the pub", "Suncorp", "the bowls club"), "ours" and
/// "mine" as the sender's place.
fn place(raw_toks: &[Tok], lc: &[Tok], sender: &str, times: &[TimeAt]) -> String {
    let stops = [
        "on", "from", "for", "reply", "at", "with", "till", "until", "and", "to", "tomorrow",
        "today", "tonight", "in", "is", "please", "by", "lol", "starts",
    ];
    for i in 0..lc.len() {
        if !(is_word(lc, i, "at") || lc.get(i).is_some_and(|t| t.text == "@")) {
            continue;
        }
        if times.iter().any(|t| t.from == i + 1)
            || num(lc, i + 1).is_some()
            || lc.get(i + 1).is_some_and(|t| t.kind == Kind::Num)
        {
            continue;
        }
        let first = word(lc, i + 1);
        if matches!(first, "ours" | "mine" | "my" | "our") {
            let who = if sender.trim().is_empty() {
                "Their".to_string()
            } else {
                format!("{sender}'s")
            };
            return format!("{who} place");
        }
        if first == "half"
            || first == "quarter"
            || first == "noon"
            || first == "midnight"
            || first.is_empty()
        {
            continue;
        }
        let mut j = i + 1;
        let mut words = Vec::new();
        while j < lc.len() && words.len() < 6 {
            let Some(t) = lc.get(j) else { break };
            if t.kind == Kind::Mark && t.text != "'" && t.text != "&" {
                break;
            }
            if t.kind == Kind::Word && stops.contains(&t.text.as_str()) {
                break;
            }
            if times.iter().any(|x| x.from == j) || weekday_word(&t.text).is_some() {
                break;
            }
            words.push(raw_toks.get(j).map(|r| r.text.clone()).unwrap_or_default());
            j += 1;
        }
        if !words.is_empty() {
            let mut s = String::new();
            for (k, w) in words.iter().enumerate() {
                let glued = raw_toks.get(i + 1 + k).is_some_and(|t| t.glued);
                if k > 0 && !glued {
                    s.push(' ');
                }
                s.push_str(w);
            }
            return s;
        }
    }
    String::new()
}

/// Words as written (for the place), the same tokens as [`tokens`] without lower case or spelling changes.
fn raw_tokens(text: &str) -> Vec<Tok> {
    let toks = tokens(text);
    let cs: Vec<char> = text.chars().collect();
    // walk again, taking the words as written
    let mut out = Vec::new();
    let mut i = 0;
    let mut k = 0;
    while i < cs.len() && k < toks.len() {
        let c = cs.get(i).copied().unwrap_or(' ');
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let mut j = i;
        if c.is_ascii_digit() {
            while cs.get(j).is_some_and(|c| c.is_ascii_digit())
                || (cs
                    .get(j)
                    .is_some_and(|c| matches!(c, ':' | '.' | '/' | '-'))
                    && cs.get(j + 1).is_some_and(char::is_ascii_digit)
                    && cs.get(j.wrapping_sub(1)).is_some_and(char::is_ascii_digit))
            {
                j += 1;
            }
        } else if c.is_alphabetic() {
            while cs
                .get(j)
                .is_some_and(|c| c.is_alphabetic() || *c == '\'' || *c == '’')
            {
                j += 1;
            }
        } else {
            j = i + 1;
        }
        let mut t = toks.get(k).cloned().unwrap_or(Tok {
            text: String::new(),
            kind: Kind::Mark,
            glued: false,
        });
        t.text = cs
            .get(i..j)
            .map(|s| s.iter().collect::<String>())
            .unwrap_or_default()
            .trim_end_matches(['\'', '’'])
            .to_string();
        out.push(t);
        i = j;
        k += 1;
    }
    out
}

/// The event in a text, if it's fairly sure there's one: `sender` is who it's from as Talk shows them (a contact's
/// name, or a business's), `business` when it's a business's text, `now` the phone's clock when it came and `here` how
/// far the phone's clock is ahead of UTC (minutes).
pub fn find(text: &str, sender: &str, business: bool, now: Minutes, here: i64) -> Option<Event> {
    if text.trim().is_empty() || text.chars().count() > 1000 {
        return None;
    }
    let lower = text.to_lowercase();
    if has(&lower, NEVER) || lower.contains("forwarded") && lower.contains("message") {
        return None;
    }
    let clean = cleaned(text);
    let lc = tokens(&clean);
    let raw = raw_tokens(&clean);
    let low = lc
        .iter()
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let today = now.div_euclid(DAY);
    let clock = now.rem_euclid(DAY);
    let cls = clauses(&lc);
    let clause_of = |i: usize| {
        cls.iter()
            .copied()
            .find(|(a, b)| i >= *a && i <= *b)
            .unwrap_or((0, lc.len()))
    };
    let mut ds = days(&lc, today);
    let ts = times(&lc);
    // the days that are said in the past or called off, or already gone, don't count
    ds.retain(|d| {
        let (a, b) = clause_of(d.from);
        let c = format!(" {} ", text_between(&lc, a, b));
        let clause_words = c.trim();
        let past = has(clause_words, PAST);
        let off = has(clause_words, NOT_ON);
        !past && !off && d.day >= today
    });
    if ds.is_empty() && ts.is_empty() {
        return None;
    }
    // the whole text's past or cancellation (with no day left that isn't)
    let said_past = has(&low, PAST);
    let said_off = has(&low, NOT_ON);
    // the thing arranged, and the plan
    // the first thing named (the longest where two start together: "telehealth consult")
    let mut named: Vec<(usize, &Noun)> = NOUNS
        .iter()
        .filter_map(|n| first_at(&low, n.0).map(|at| (at, n)))
        .collect();
    named.sort_by_key(|(at, n)| (*at, usize::MAX - n.0.len()));
    // "booked in for vaccinations": what it's for says more than the booking
    let booking = |n: &str| matches!(n, "booking" | "booked" | "booked in" | "reservation");
    let noun = match (named.first(), named.iter().find(|(_, n)| !booking(n.0))) {
        (Some((_, f)), Some((_, later))) if booking(f.0) && later.3 => Some(**later),
        (Some((_, f)), _) => Some(**f),
        _ => None,
    };
    let invited = has(&low, INVITES);
    let planned = has(&low, PLANS) || invited;
    let asked = text.contains('?');
    let habit = has(&low, HABITS) || ds.iter().any(|d| d.plural);
    // the day: the first that's left (with a time tied to it, if there's one)
    let day = ds.first().copied();
    // the time: the one nearest the day, or the first
    let time = match day {
        Some(d) => ts
            .iter()
            .min_by_key(|t| {
                (t.from as i64 - d.from as i64)
                    .abs()
                    .min((t.from as i64 - d.to as i64).abs())
            })
            .copied(),
        None => ts.first().copied(),
    };
    // birthdays in passing: only with a plan
    if contains_words(&low, "birthday")
        && noun.is_none_or(|(w, _, _, _)| w == "booking")
        && !planned
    {
        return None;
    }
    let mut score = 0.0f32;
    match day {
        Some(d) if d.part => score += 0.25,
        Some(_) => score += 0.35,
        None => {}
    }
    if let Some(t) = time {
        let at = lc
            .get(t.from.wrapping_sub(1))
            .is_some_and(|b| b.text == "at");
        score += if t.exact || at { 0.30 } else { 0.25 };
        if t.end.is_some() || t.till_late {
            score += 0.10;
        }
        if day.is_none() {
            // a time today, still to come
            score += 0.15;
        }
    }
    if contains_words(&low, "all day") {
        score += 0.10;
    }
    if let Some((_, _, _, biz)) = noun {
        score += if biz { 0.30 } else { 0.20 };
    }
    if planned {
        score += if invited { 0.30 } else { 0.15 };
    }
    // a part of the day with no clock time (tmrw arvo, tonight)
    if time.is_none()
        && has(
            &low,
            &["afternoon", "morning", "evening", "after work", "lunchtime"],
        )
    {
        score += 0.15;
    }
    if asked && day.is_some() {
        score += 0.15;
    }
    let where_ = place(&raw, &lc, sender, &ts);
    if !where_.is_empty() {
        score += 0.10;
    }
    if contains_words(&low, "reply y")
        || contains_words(&low, "please arrive")
        || contains_words(&low, "confirmed")
    {
        score += 0.15;
    }
    if said_past && ds.is_empty() {
        score -= 0.6;
    }
    if said_off && ds.is_empty() {
        score -= 0.5;
    }
    if noun.is_none() && !planned && !asked {
        score -= 0.2;
    }
    if habit {
        score -= 0.3;
    }
    if day.is_some_and(|d| d.mismatch) {
        score -= 0.2;
    }
    if score < 0.65 - 1e-4 {
        return None;
    }
    // the start: the day and the time (am or pm from the words around it when not said)
    let evening = has(&low, EVENING);
    let morning = has(&low, MORNING) || (business && !evening);
    let mut guessed = false;
    let start_min = match time {
        Some(t) => {
            let mut m = t.min;
            if t.open && m < 12 * 60 {
                let h = m / 60;
                let pm = match h {
                    0 => false,
                    1..=6 => !has(&low, &["dawn", "morning", "am"]) || evening,
                    7..=10 => evening || !morning,
                    11 => false,
                    _ => false,
                };
                let pm = if morning && !evening && (7..=11).contains(&h) {
                    false
                } else {
                    pm
                };
                if pm {
                    m += 12 * 60;
                }
            }
            // a time zone said: to the phone's clock
            if let Some(z) = t.zone {
                m += here - z;
            }
            guessed |= t.guessed;
            Some(m)
        }
        None => {
            // the part of the day said, or the thing's usual time
            let part = if has(&low, &["breakfast", "brekkie"]) {
                Some(8 * 60)
            } else if has(&low, &["lunch", "lunchtime"]) {
                Some(12 * 60)
            } else if has(&low, &["afternoon"]) {
                Some(15 * 60)
            } else if contains_words(&low, "after work") {
                Some(17 * 60 + 30)
            } else if has(&low, &["tonight", "dinner"]) {
                Some(19 * 60)
            } else if has(&low, &["evening"]) {
                Some(18 * 60)
            } else if has(&low, &["this morning", "morning"]) {
                Some(9 * 60)
            } else {
                None
            };
            guessed = part.is_some();
            part
        }
    };
    let mut the_day = day.map_or(today, |d| d.day);
    // "this Sat" said on a Saturday: today when the time is still to come, else next week's
    if let (Some(d), Some(m)) = (day, start_min) {
        if d.today_if_ahead && m <= clock {
            the_day += 7;
        }
    }
    if day.is_none() {
        if let Some(m) = start_min {
            if m <= clock {
                return None;
            }
        }
    }
    let mut length = noun.map_or(60, |(_, _, l, _)| l);
    // a table booked for the evening, and a lunch somewhere, go for two hours
    if noun.is_some_and(|n| matches!(n.0, "booking" | "reservation"))
        && start_min.is_some_and(|m| m >= 17 * 60)
    {
        length = 120;
    }
    if noun.is_some_and(|n| n.0 == "lunch") && !where_.is_empty() {
        length = 120;
    }
    // "arrives 8:35am AEDT", "finishes at 9": that's the end
    let ends_at = ts.iter().find(|t| {
        Some(t.from) != time.map(|x| x.from)
            && (matches!(
                word(&lc, t.from.wrapping_sub(1)),
                "arrives" | "arriving" | "ends" | "finishes" | "finish"
            ) || (is_word(&lc, t.from.wrapping_sub(1), "at")
                && matches!(
                    word(&lc, t.from.wrapping_sub(2)),
                    "arrives" | "ends" | "finishes" | "finish"
                )))
    });
    let (start, end, all_day) = match start_min {
        Some(m) => {
            let s = the_day * DAY + m;
            let said_end = ends_at.map(|t| t.min + t.zone.map_or(0, |z| here - z));
            let e = match time.and_then(|t| t.end).or(said_end) {
                Some(e) => {
                    let mut e = e;
                    if let Some(t) = time {
                        if t.open && start_min.is_some_and(|sm| sm >= 12 * 60) && e < 12 * 60 {
                            e += 12 * 60;
                        }
                        if let Some(z) = t.zone {
                            e += here - z;
                        }
                    }
                    the_day * DAY + e
                }
                None if time.is_some_and(|t| t.till_late) => s + 180,
                None => {
                    // "(45 min)" said: that long
                    let said = lc
                        .windows(3)
                        .find_map(|w| match (w.first(), w.get(1), w.get(2)) {
                            (Some(o), Some(a), Some(b))
                                if (o.text == "("
                                    || matches!(o.text.as_str(), "for" | "takes" | "lasts"))
                                    && a.kind == Kind::Num
                                    && matches!(b.text.as_str(), "min" | "mins" | "minutes") =>
                            {
                                a.text.parse::<i64>().ok()
                            }
                            _ => None,
                        });
                    s + said.unwrap_or(if length == 0 { 60 } else { length })
                }
            };
            (s, e.max(s + 15), false)
        }
        None => (the_day * DAY, the_day * DAY + DAY, true),
    };
    // already gone by (more than an hour ago): no chip
    if end < now - 60 && !all_day {
        return None;
    }
    let what = noun.map(|(_, t, _, _)| t);
    let title = match (business, what) {
        (true, Some(w)) => format!("{w} – {sender}"),
        (true, None) => format!("Booking – {sender}"),
        (false, Some(w)) if !sender.is_empty() => format!("{w} with {sender}"),
        (false, Some(w)) => w.to_string(),
        (false, None) if !sender.is_empty() => format!("Catch up with {sender}"),
        _ => "Catch up".to_string(),
    };
    Some(Event {
        title,
        start,
        end,
        all_day,
        guessed,
        place: where_,
    })
}

/// What the chip says: "Tue 12 Jan, 9:15am", "Sun 3 Jan" (all day).
pub fn when_words(e: &Event) -> String {
    let day = e.start.div_euclid(DAY);
    let (_, m, d) = date_of(day);
    let wd = WEEKDAY_SHORT
        .get(weekday_of(day) as usize)
        .copied()
        .unwrap_or("");
    let mon = MONTH_SHORT.get(m as usize - 1).copied().unwrap_or("");
    if e.all_day {
        return format!("{wd} {d} {mon}");
    }
    let t = e.start.rem_euclid(DAY);
    let (h, mi) = (t / 60, t % 60);
    let (h12, ap) = match h {
        0 => (12, "am"),
        1..=11 => (h, "am"),
        12 => (12, "pm"),
        _ => (h - 12, "pm"),
    };
    if mi == 0 {
        format!("{wd} {d} {mon}, {h12}{ap}")
    } else {
        format!("{wd} {d} {mon}, {h12}:{mi:02}{ap}")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A research text: its number, who it's from, a business's, the words, and what's found: the day, and the
    /// start and end minutes or none (all day).
    type Case = (u32, &'static str, bool, &'static str, Want);
    type Want = Option<(i64, u32, u32, Option<(i64, i64)>)>;

    #[test]
    fn research() {
        // the research's made-up texts: the day, and the start and end (minutes into the day) or all day
        // Sat 2 Jan 2027, 10:00am, Brisbane
        let now = days_from(2027, 1, 2) * 1440 + 600;
        let cases: &[Case] = &[
            (1, "Sam", false, "dinner Fri at 7?", Some((2027, 1, 8, Some((1140, 1260))))),
            (2, "Alex", false, "see you tmrw arvo", Some((2027, 1, 3, Some((900, 960))))),
            (3, "Jo", false, "bbq this sat from 12 at ours", Some((2027, 1, 2, Some((720, 840))))),
            (4, "Mia", false, "meet at the pub 6ish", Some((2027, 1, 2, Some((1080, 1140))))),
            (5, "Ben", false, "are we still on for next Tuesday", Some((2027, 1, 5, None))),
            (6, "Kate", false, "drinks after work Thurs?", Some((2027, 1, 7, Some((1050, 1170))))),
            (7, "Tom", false, "keen to catch up on the 14th?", Some((2027, 1, 14, None))),
            (8, "Northside Dental", true, "Hi Alex, reminder of your appointment with Dr Lee on Tue 12 Jan at 9:15am at Northside Dental, 4 Main St Chermside. Reply Y to confirm or N to cancel.", Some((2027, 1, 12, Some((555, 585))))),
            (9, "City Vets", true, "Reminder: Biscuit is booked in for vaccinations Mon 4/1 at 3.30pm. Call 07 3000 0000 to change.", Some((2027, 1, 4, Some((930, 960))))),
            (10, "Studio 9", true, "Your booking at Studio 9 is confirmed for Thursday 14/01 at 2:30pm (45 min).", Some((2027, 1, 14, Some((870, 915))))),
            (11, "Fix-It Plumbing", true, "Our plumber will arrive between 8am and 12pm on Tuesday 5 January.", Some((2027, 1, 5, Some((480, 720))))),
            (12, "Harbour Kitchen", true, "Booking confirmed: 4 people, Sat 9 Jan 7:00pm, Harbour Kitchen, 1 Wharf Rd. Reply C to cancel.", Some((2027, 1, 9, Some((1140, 1260))))),
            (13, "SkyAir", true, "Flight SA512 BNE-SYD departs 6:05am Mon 4 Jan, arrives 8:35am AEDT.", Some((2027, 1, 4, Some((365, 455))))),
            (14, "SkyAir", true, "Your flight SA512 has been booked. Ref ABC123.", None),
            (15, "Bank", true, "$7.50 spent at Corner Cafe on card ending 0900, 02/01/27 09:12", None),
            (16, "Bank", true, "Your security code is 482913. Don't share it. Valid for 10 min.", None),
            (17, "System", true, "Missed call from Janet M at 9:41am", None),
            (18, "ParcelCo", true, "Your parcel is out for delivery today. Track at parcelco.example/t/ZX1", None),
            (19, "ParcelCo", true, "Your delivery is booked for Wed 6 Jan between 7am and 6pm. Someone must be home.", Some((2027, 1, 6, Some((420, 1080))))),
            (20, "Sam", false, "that bbq was great last Friday", None),
            (21, "Mum", false, "it was Nan's birthday on Thursday, did you call her?", None),
            (22, "Mum", false, "Nan's 80th birthday lunch Sun 17 Jan at 12, at the bowls club", Some((2027, 1, 17, Some((720, 840))))),
            (23, "Jo", false, "final score 3-1 to us!", None),
            (24, "Ben", false, "update to v2.3 fixed it", None),
            (25, "Kate", false, "call me on 0412 345 678 after 5", None),
            (26, "Alex", false, "brekkie tomoz 8?", Some((2027, 1, 3, Some((480, 540))))),
            (27, "Tom", false, "footy Sunday arvo at Suncorp", Some((2027, 1, 3, Some((900, 1080))))),
            (28, "Mia", false, "Sat week for the party? starts 7", Some((2027, 1, 9, Some((1140, 1320))))),
            (29, "Ben", false, "lunch Tuesday week?", Some((2027, 1, 12, Some((720, 780))))),
            (30, "Kate", false, "movie tonight 7.30", Some((2027, 1, 2, Some((1170, 1290))))),
            (31, "Jo", false, "coffee at half 9 tomorrow", Some((2027, 1, 3, Some((570, 630))))),
            (32, "Sam", false, "pick you up quarter to 6", Some((2027, 1, 2, Some((1065, 1125))))),
            (33, "Alex", false, "party from 6 till late at mine, Australia Day", Some((2027, 1, 26, Some((1080, 1260))))),
            (35, "Mia", false, "Melbourne Cup lunch at the club, 11:30", Some((2027, 11, 2, Some((690, 810))))),
            (36, "Ben", false, "Anzac Day dawn service 5:30?", Some((2027, 4, 25, Some((330, 390))))),
            (37, "School", true, "Reminder: Year 5 excursion Friday 15 Jan. Bus leaves 8:30am. Bring a hat.", Some((2027, 1, 15, Some((510, 570))))),
            (38, "Council", true, "Green bin collection moves to Wednesday this week.", None),
            (39, "Kate", false, "can't make Fri anymore sorry", None),
            (40, "Kate", false, "can't do Fri, how about Sat 9th at 6?", Some((2027, 1, 9, Some((1080, 1140))))),
            (41, "Autobody", true, "Your car is booked in Mon 4th Jan, please drop off by 8am.", Some((2027, 1, 4, Some((480, 540))))),
            (42, "Sam", false, "the gig is 20/2, doors 6:30, show 7:30", Some((2027, 2, 20, Some((1110, 1290))))),
            (43, "Pat", false, "call on 3/4 at 10am?", Some((2027, 4, 3, Some((600, 660))))),
            (44, "Alex", false, "meeting 2-4pm tmrw at the library", Some((2027, 1, 3, Some((840, 960))))),
            (45, "Alex", false, "it's 2-4 degrees at night here lol", None),
            (46, "Tom", false, "I'm up at 6 every day now", None),
            (47, "Mia", false, "> dinner Fri at 7? \n yep sounds good", None),
            (48, "Ben", false, "reminder your rego is due 14/01", None),
            (49, "Jo", false, "Save the date! Our wedding 12.06.27 at Riverside Gardens", Some((2027, 6, 12, None))),
            (50, "Kate", false, "netball training 5.30 Mondays", None),
            (51, "Physio Plus", true, "Appt confirmed: Fri 08/01/2027 11:00 AM with Chris. Please arrive 10 minutes early.", Some((2027, 1, 8, Some((660, 690))))),
            (52, "Sam", false, "the meeting is at 1930 AEDT on Monday", Some((2027, 1, 4, Some((1110, 1170))))),
            (53, "Alex", false, "noon tomorrow at the markets?", Some((2027, 1, 3, Some((720, 780))))),
            (54, "Tom", false, "see you at midnight for new year lol", None),
            (55, "Mia", false, "we went to the beach yesterday at 7", None),
            (56, "Ben", false, "next Sunday bbq at Mum's 1pm", Some((2027, 1, 10, Some((780, 900))))),
            (57, "Jo", false, "catch up in 2 weeks?", Some((2027, 1, 16, None))),
            (58, "Cinema", true, "Your tickets: Screen 4, 16/01/27 8:15pm. Show this SMS at entry.", Some((2027, 1, 16, Some((1215, 1335))))),
            (59, "Kate", false, "its $19.30 each for the tickets", None),
            (60, "Sam", false, "Sat 30 Dec was awesome, same again Sat 9 Jan 7pm?", Some((2027, 1, 9, Some((1140, 1200))))),
            (61, "Dr Patel's Clinic", true, "Your telehealth consult is on Tuesday 19 January at 10.45am. We'll call you on this number.", Some((2027, 1, 19, Some((645, 675))))),
            (62, "Alex", false, "Tue 13 Jan at 7 for dinner", Some((2027, 1, 13, Some((1140, 1260))))),
            (63, "Tom", false, "1300 123 456 is their number, open 9 till 5", None),
        ];
        let mut bad = 0;
        for (n, s, b, m, want) in cases {
            let got = find(m, s, *b, now, 600);
            let g = got.as_ref().map(|e| {
                let (y, mo, d) = date_of(e.start.div_euclid(1440));
                (
                    y,
                    mo,
                    d,
                    if e.all_day {
                        None
                    } else {
                        Some((
                            e.start.rem_euclid(1440),
                            e.end - e.start.div_euclid(1440) * 1440,
                        ))
                    },
                )
            });
            if g != *want {
                bad += 1;
                println!(
                    "FAIL {n} {m:?}\n  want {want:?}\n  got  {g:?} {:?}",
                    got.as_ref().map(|e| (&e.title, &e.place))
                );
            }
        }
        println!("{} cases, {} bad", cases.len(), bad);
        assert_eq!(bad, 0);
    }

    #[test]
    fn chip_words() {
        let now = days_from(2027, 1, 2) * 1440 + 600;
        let e = find("Reminder: your appointment at Northside Dental is Tue 12 Jan at 9:15am. Reply Y to confirm.", "Northside Dental", true, now, 600).unwrap();
        assert_eq!(when_words(&e), "Tue 12 Jan, 9:15am");
        assert_eq!(e.title, "Appointment – Northside Dental");
        let e = find(
            "BBQ at ours Sunday, come over whenever",
            "Sam",
            false,
            now,
            600,
        )
        .unwrap();
        assert_eq!(
            (when_words(&e).as_str(), e.place.as_str()),
            ("Sun 3 Jan", "Sam's place")
        );
        assert!(find(
            "You missed a call from Janet Martin at 10:30 tomorrow",
            "",
            false,
            now,
            600
        )
        .is_none());
        assert_eq!(date_of(days_from(2028, 2, 29)), (2028, 2, 29));
        assert_eq!(weekday_of(days_from(2027, 1, 2)), 5);
    }
}
