//! Birthdays that help (X12, 0.25.6, on): a reminder a week before ("Ava's birthday is next Sunday") and one on the
//! day ("It's Ava's birthday today", with Call and Text), at 9:00 am unless changed, for favourites and family (or
//! everyone). Birthdays and anniversaries, read from the contacts; planned on this phone only, nothing sent.

use crate::kept::Kept;
use crate::rows::PhoneContact;
use crate::scheduled::{moment, parts};
use crate::{fill, w};
use talk::records::event_type;

/// Remind me about important dates (on).
pub const ON: &str = "talk_birthday_reminders";
/// A week before, with gift ideas (on).
pub const WEEK: &str = "talk_birthday_week_before";
/// On the day, with Call and Text (on).
pub const DAY: &str = "talk_birthday_on_day";
/// At (a time, "09:00").
pub const AT: &str = "talk_birthday_at";
/// Remind me for: "family" (favourites and family, the default) or "everyone".
pub const WHO: &str = "talk_birthday_who";
/// The reminders' ids start with this.
pub const PREFIX: &str = "birthday:";
/// At most this many planned at once (the soonest).
pub const MOST: usize = 120;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// One reminder to plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upcoming {
    /// The reminder's id.
    pub id: String,
    /// When it shows (ms).
    pub at: i64,
    /// The contact's lookup key (a tap opens their card).
    pub lookup: String,
    /// Their first number, for Call and Text on the day.
    pub number: Option<String>,
    /// Its title.
    pub title: String,
    /// Its line.
    pub line: String,
    /// On the day (Call and Text), else a week before.
    pub on_day: bool,
    /// The first name, for "Happy birthday, Ava!".
    pub first: String,
    /// A birthday (else an anniversary).
    pub birthday: bool,
}

/// A contact date's (year, month, day), from vCard's forms (`--MM-DD`, `--MMDD`, `YYYY-MM-DD`, `YYYYMMDD`).
pub fn date_of(value: &str) -> Option<(Option<i32>, u32, u32)> {
    let v = value.trim();
    let day_part = v.split('T').next().unwrap_or(v);
    let digits: String = day_part.chars().filter(|c| *c != '-').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (y, md) = match (day_part.starts_with("--"), digits.len()) {
        (true, 4) => (None, digits.as_str()),
        (false, 8) => (
            digits.get(..4).and_then(|y| y.parse().ok()),
            digits.get(4..).unwrap_or(""),
        ),
        _ => return None,
    };
    let m: u32 = md.get(..2).and_then(|m| m.parse().ok())?;
    let d: u32 = md.get(2..).and_then(|d| d.parse().ok())?;
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((y.filter(|y| *y > 1800), m, d))
}

fn leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Days since 1 January 1970 for a date (Howard Hinnant's days-from-civil).
fn days(y: i32, m: u32, d: u32) -> i64 {
    let (y, m, d) = (i64::from(y), i64::from(m), i64::from(d));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The day of the week's name.
fn weekday(y: i32, m: u32, d: u32) -> &'static str {
    let i = usize::try_from((days(y, m, d) + 4).rem_euclid(7)).unwrap_or(0);
    DAYS.get(i).copied().unwrap_or("")
}

/// The next time (month, day) comes round, today counting: (year, month, day). 29 February is 28 February in other
/// years.
fn next(today: (i32, u32, u32), m: u32, d: u32) -> (i32, u32, u32) {
    let fit = |y: i32| if m == 2 && d == 29 && !leap(y) { 28 } else { d };
    let (ty, tm, td) = today;
    if (m, fit(ty)) >= (tm, td) {
        (ty, m, fit(ty))
    } else {
        (ty + 1, m, fit(ty + 1))
    }
}

/// How far off a date is, for the card's Important dates (T25): "in 8 months", "in 3 days", "tomorrow", "today"; an
/// anniversary with its year says how many years ("11 years"). `None` when the date can't be read.
pub fn how_far(value: &str, anniversary: bool, now: i64, offset: i64) -> Option<String> {
    let (year, m, d) = date_of(value)?;
    let (today, _) = parts(now, offset);
    if anniversary {
        if let Some(y) = year {
            let n = today.0 - y - i32::from((m, d) > (today.1, today.2));
            if n > 0 {
                return Some(fill("talk_date_years", &[&n.to_string()]));
            }
        }
    }
    let (ny, nm, nd) = next(today, m, d);
    let gap = days(ny, nm, nd) - days(today.0, today.1, today.2);
    Some(match gap {
        0 => w("talk_date_today"),
        1 => w("talk_date_tomorrow"),
        2..=59 => fill("talk_date_in_days", &[&gap.to_string()]),
        _ => fill("talk_date_in_months", &[&((gap + 15) / 30).to_string()]),
    })
}

/// The time reminders show at, from Settings (9:00 am).
pub fn at_time(k: &Kept) -> (u32, u32) {
    let t = k.text(AT);
    let (h, m) = t.split_once(':').unwrap_or(("9", "0"));
    match (h.trim().parse::<u32>(), m.trim().parse::<u32>()) {
        (Ok(h), Ok(m)) if h < 24 && m < 60 => (h, m),
        _ => (9, 0),
    }
}

/// Whether a contact is one to remind about: everyone, or favourites and family (starred, a relationship, or in
/// Emergency contacts).
fn wanted(k: &Kept, c: &PhoneContact) -> bool {
    k.text(WHO) == "everyone"
        || c.contact.starred
        || !c.contact.relation.trim().is_empty()
        || crate::people::is_emergency(&c.contact)
}

/// Every birthday and anniversary reminder to plan, soonest first (at most [`MOST`]).
pub fn plan(
    k: &Kept,
    contacts: &[PhoneContact],
    now: i64,
    offset: impl Fn(i64) -> i64,
) -> Vec<Upcoming> {
    if !k.on(ON) || !(k.on(WEEK) || k.on(DAY)) {
        return Vec::new();
    }
    let (today, _) = parts(now, offset(now));
    let time = at_time(k);
    let mut out = Vec::new();
    for c in contacts.iter().filter(|c| wanted(k, c)) {
        let name = c.contact.display(false);
        if name.trim().is_empty() {
            continue;
        }
        let first = if c.contact.given.trim().is_empty() {
            name.clone()
        } else {
            c.contact.given.trim().to_string()
        };
        let number = c.contact.phones.first().map(|p| p.value.clone());
        for date in &c.contact.dates {
            let birthday = match date.kind {
                event_type::BIRTHDAY => true,
                event_type::ANNIVERSARY => false,
                _ => continue,
            };
            let Some((year, m, d)) = date_of(&date.value) else {
                continue;
            };
            // the next one, and the one after when this year's has gone by today (so both reminders are planned)
            let (ny, nm, nd) = next(today, m, d);
            let words_month = MONTHS
                .get((nm as usize).saturating_sub(1))
                .copied()
                .unwrap_or("");
            let on = format!("{nd} {words_month}");
            let years = year.map(|y| ny - y).filter(|n| *n > 0);
            let key = format!(
                "{}.{}{}",
                c.lookup,
                if birthday { "b" } else { "a" },
                m * 100 + d
            );
            if k.on(DAY) {
                let at = moment((ny, nm, nd), time, &offset);
                if at >= now {
                    let title = fill(
                        if birthday {
                            "talk_bday_today"
                        } else {
                            "talk_anniv_today"
                        },
                        &[&name],
                    );
                    let line = match years {
                        Some(n) if birthday => fill("talk_bday_today_age", &[&on, &n.to_string()]),
                        Some(n) => fill("talk_anniv_years", &[&on, &n.to_string()]),
                        None => on.clone(),
                    };
                    out.push(Upcoming {
                        id: format!("{PREFIX}{key}.day"),
                        at,
                        lookup: c.lookup.clone(),
                        number: number.clone(),
                        title,
                        line,
                        on_day: true,
                        first: first.clone(),
                        birthday,
                    });
                }
            }
            if k.on(WEEK) {
                let day_ms = 86_400_000;
                let noon = moment((ny, nm, nd), (12, 0), &offset);
                let week = noon - 7 * day_ms;
                let (wd, _) = parts(week, offset(week));
                let at = moment(wd, time, &offset);
                if at >= now {
                    let title = fill(
                        if birthday {
                            "talk_bday_week_title"
                        } else {
                            "talk_anniv_week"
                        },
                        &[&name, weekday(ny, nm, nd)],
                    );
                    out.push(Upcoming {
                        id: format!("{PREFIX}{key}.week"),
                        at,
                        lookup: c.lookup.clone(),
                        number: number.clone(),
                        title,
                        // a gift idea not given yet, from the card (T25)
                        line: match crate::gifts::first_idea(k, &c.lookup).filter(|_| birthday) {
                            Some(g) => fill("talk_bday_week_gift", &[&on, &g]),
                            None => on.clone(),
                        },
                        on_day: false,
                        first: first.clone(),
                        birthday,
                    });
                }
            }
        }
    }
    out.sort_by_key(|u| u.at);
    out.truncate(MOST);
    out
}

/// The day's text, ready to change: "Happy birthday, Ava!".
pub fn greeting(u: &Upcoming) -> String {
    fill(
        if u.birthday {
            "talk_bday_greeting"
        } else {
            "talk_anniv_greeting"
        },
        &[&u.first],
    )
}

/// The words for Settings › Birthday reminders › Remind me for.
pub fn who_words(k: &Kept) -> String {
    w(if k.text(WHO) == "everyone" {
        "talk_bday_who_everyone"
    } else {
        "talk_bday_who_family"
    })
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use serde_json::json;
    use talk::records::{Contact, Date};

    fn person(given: &str, starred: bool, date: &str, kind: i64) -> PhoneContact {
        PhoneContact {
            contact: Contact {
                given: given.into(),
                starred,
                dates: vec![Date {
                    value: date.into(),
                    kind,
                    label: String::new(),
                }],
                ..Contact::default()
            },
            lookup: format!("lk-{given}"),
            ..PhoneContact::default()
        }
    }

    #[test]
    fn favourites_get_a_week_before_and_the_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let aest = |_: i64| 10 * 3_600_000;
        // Saturday 22 August 2026, 10 am
        let now = moment((2026, 8, 22), (10, 0), aest);
        let people = vec![
            person("Ava", true, "1988-08-30", event_type::BIRTHDAY),
            person("Sam", false, "--09-01", event_type::BIRTHDAY),
        ];
        let p = plan(&k, &people, now, aest);
        assert_eq!(p.len(), 2, "Ava's two; Sam isn't a favourite");
        assert_eq!(p[0].title, "Ava's birthday is next Sunday");
        assert_eq!(p[0].line, "30 August");
        assert_eq!(parts(p[0].at, aest(0)), ((2026, 8, 23), (9, 0)));
        assert_eq!(p[1].title, "It's Ava's birthday today");
        assert_eq!(p[1].line, "30 August · 38");
        assert!(p[1].on_day);
        assert_eq!(greeting(&p[1]), "Happy birthday, Ava!");
        assert!(k.set(talk::settings::MAIN, WHO, json!("everyone")));
        assert_eq!(plan(&k, &people, now, aest).len(), 4);
        assert!(k.set(talk::settings::MAIN, ON, json!(false)));
        assert!(plan(&k, &people, now, aest).is_empty());
        assert_eq!(date_of("--02-29"), Some((None, 2, 29)));
        assert_eq!(next((2027, 3, 1), 2, 29), (2028, 2, 29));
        assert_eq!(next((2026, 1, 1), 2, 29), (2026, 2, 28));
        assert_eq!(weekday(2026, 12, 25), "Friday");
        assert!(date_of("someday").is_none());
        let sat = 1_787_400_000_000; // Sat 22 Aug 2026, noon UTC
        assert_eq!(
            how_far("1988-08-30", false, sat, 0).as_deref(),
            Some("in 8 days")
        );
        assert_eq!(
            how_far("--08-23", false, sat, 0).as_deref(),
            Some("tomorrow")
        );
        assert_eq!(
            how_far("2015-03-12", true, sat, 0).as_deref(),
            Some("11 years")
        );
        assert_eq!(
            how_far("--04-22", false, sat, 0).as_deref(),
            Some("in 8 months")
        );
    }
}
