//! The call list, by 0.20.4's rules: grouping calls one after another from the same person (Fossify's
//! `groupSubsequentCalls`, on by default), and Needs you (`NeedsYou.build`: missed calls in the last two days not
//! returned since, newest call per number, and unread texts, newest first, three shown).

use std::collections::HashSet;

use crate::numbers;
use crate::records::call_type;

/// One call in the list.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Row {
    /// The call log's id.
    pub id: String,
    /// The number.
    pub number: String,
    /// The name shown (the number itself when not a contact).
    pub name: String,
    /// Android's call type.
    pub kind: i64,
    /// Start (ms).
    pub start: i64,
    /// How long it lasted (s; 0 for a call no one answered).
    pub duration: i64,
    /// The local day (any number that's the same for the same day, such as days since 1970 in local time).
    pub day: i64,
    /// The SIM.
    pub sim: String,
    /// Not a contact.
    pub unknown: bool,
}

/// A line in Calls: the newest call and the ones grouped under it (itself first), newest first.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Group {
    /// Every call in the line.
    pub calls: Vec<Row>,
}

impl Group {
    /// The newest call.
    pub fn first(&self) -> Option<&Row> {
        self.calls.first()
    }

    /// How many calls.
    pub fn count(&self) -> usize {
        self.calls.len()
    }
}

fn should_group(a: &Row, b: &Row) -> bool {
    if a.sim != b.sim || a.day != b.day {
        return false;
    }
    let both_real_and_different = a.name != b.name && a.name != a.number && b.name != b.number;
    if both_real_and_different {
        return false;
    }
    numbers::same(&a.number, &b.number) || (numbers::hidden(&a.number) && a.number == b.number)
}

/// Groups calls (newest first) one after another from the same number, on the same day and SIM. With `group` off,
/// each call is its own line.
pub fn group(calls: &[Row], group: bool) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for c in calls {
        if group {
            if let Some(last) = out.last_mut() {
                if last.first().is_some_and(|f| should_group(f, c)) {
                    last.calls.push(c.clone());
                    continue;
                }
            }
        }
        out.push(Group {
            calls: vec![c.clone()],
        });
    }
    out
}

/// A text conversation's newest message, for Needs you.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRow {
    /// The conversation.
    pub thread: i64,
    /// Read.
    pub read: bool,
    /// When (ms).
    pub at: i64,
}

/// Something that needs you.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Need {
    /// A missed call not returned: the line, and how many missed calls it stands for.
    Call(Group, usize),
    /// An unread conversation.
    Text(TextRow),
}

impl Need {
    fn at(&self) -> i64 {
        match self {
            Need::Call(g, _) => g.first().map(|c| c.start).unwrap_or(0),
            Need::Text(t) => t.at,
        }
    }
}

/// Missed calls stay in Needs you for two days.
pub const WINDOW: i64 = 2 * 24 * 60 * 60 * 1000;
/// How many show.
pub const MAX: usize = 3;

/// Needs you (`NeedsYou.build`): only the newest line per number counts, so a call back (or an answered call)
/// since takes a missed call away. Only an incoming call no one answered is ever missed: an outgoing call hung up
/// while it rang, or not picked up, is never in Needs you, and it takes an older missed call away too, whatever form
/// the number is in and whether or not Android has put the person's name on it yet (0.25.0, Declan's 9a: a call to
/// the wrong person, hung up at once, left the older missed call from them showing).
pub fn needs_you(lines: &[Group], texts: &[TextRow], now: i64) -> Vec<Need> {
    let mut out: Vec<Need> = Vec::new();
    // each number once, by its last nine digits (`numbers::same`), or as written when it has none: a set, so 2,000
    // calls take a moment, not half a second (0.25.0's Screens timing: Calls took 412 ms to show, 5 ms before)
    let mut seen: HashSet<String> = HashSet::new();
    let mut sorted: Vec<&Group> = lines.iter().collect();
    sorted.sort_by_key(|g| std::cmp::Reverse(g.first().map(|c| c.start).unwrap_or(0)));
    for g in sorted {
        let Some(c) = g.first() else {
            continue;
        };
        // newest first: once a call is older than the window, no older one can be in Needs you
        if now - c.start >= WINDOW {
            break;
        }
        // the newest call with this number decides, saved or not
        let digits = numbers::digits(&c.number);
        let key = if digits.is_empty() {
            format!("as written:{}", c.number)
        } else {
            digits
        };
        if !seen.insert(key) {
            continue;
        }
        if c.unknown {
            continue;
        }
        if c.kind == call_type::MISSED {
            let n = g
                .calls
                .iter()
                .filter(|x| x.kind == call_type::MISSED)
                .count()
                .max(1);
            out.push(Need::Call(g.clone(), n));
        }
    }
    out.extend(texts.iter().filter(|t| !t.read).cloned().map(Need::Text));
    out.sort_by_key(|n| std::cmp::Reverse(n.at()));
    out
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn r(id: &str, number: &str, name: &str, kind: i64, start: i64, day: i64) -> Row {
        Row {
            id: id.into(),
            number: number.into(),
            name: name.into(),
            kind,
            start,
            duration: 0,
            day,
            sim: "1".into(),
            unknown: false,
        }
    }

    #[test]
    fn calls_one_after_another_are_grouped() {
        let calls = vec![
            r("5", "0400 111 222", "Sam", 3, 500, 1),
            r("4", "+61400111222", "Sam", 3, 400, 1),
            r("3", "0400 333 444", "Jo", 2, 300, 1),
            r("2", "0400 111 222", "Sam", 1, 200, 1),
            r("1", "0400 111 222", "Sam", 1, 100, 0),
        ];
        let g = group(&calls, true);
        assert_eq!(
            g.iter().map(Group::count).collect::<Vec<_>>(),
            vec![2, 1, 1, 1]
        );
        assert_eq!(group(&calls, false).len(), 5);
        // two real names on one number aren't grouped
        let two = vec![
            r("2", "0400", "Mum", 1, 2, 1),
            r("1", "0400", "Dad", 1, 1, 1),
        ];
        assert_eq!(group(&two, true).len(), 2);
    }

    #[test]
    fn needs_you_is_missed_and_unread_newest_first() {
        let now = 10 * 24 * 3600 * 1000;
        let lines = group(
            &[
                r("4", "0400 111 222", "Sam", call_type::MISSED, now - 1000, 9),
                r("3", "0400 111 222", "Sam", call_type::MISSED, now - 2000, 9),
                r(
                    "2",
                    "0400 333 444",
                    "Jo",
                    call_type::OUTGOING,
                    now - 3000,
                    9,
                ),
                r("1", "0400 333 444", "Jo", call_type::MISSED, now - 4000, 9),
                r(
                    "0",
                    "0400 555 666",
                    "Al",
                    call_type::MISSED,
                    now - WINDOW - 1,
                    7,
                ),
            ],
            true,
        );
        let texts = vec![
            TextRow {
                thread: 1,
                read: false,
                at: now - 1500,
            },
            TextRow {
                thread: 2,
                read: true,
                at: now - 10,
            },
        ];
        let n = needs_you(&lines, &texts, now);
        assert_eq!(n.len(), 2);
        match &n[0] {
            Need::Call(g, count) => {
                assert_eq!(g.first().map(|c| c.id.as_str()), Some("4"));
                assert_eq!(*count, 2);
            }
            Need::Text(_) => unreachable!(),
        }
        assert!(matches!(n[1], Need::Text(TextRow { thread: 1, .. })));
    }

    /// Needs you for one number's calls, newest first.
    fn needs(calls: &[Row]) -> usize {
        let now = 10 * 24 * 3600 * 1000;
        needs_you(&group(calls, true), &[], now).len()
    }

    #[test]
    fn an_outgoing_call_not_answered_is_never_missed() {
        let now = 10 * 24 * 3600 * 1000;
        let out = |id: &str, number: &str, at: i64| Row {
            duration: 0,
            ..r(id, number, "Sam", call_type::OUTGOING, now - at, 9)
        };
        // hung up while it rang out, or not picked up (Android logs both as outgoing, 0 s): nothing needs you
        assert_eq!(needs(&[out("1", "0400 111 222", 1000)]), 0);
        // declined by the other side: the same
        let two = [
            out("2", "0400 111 222", 1000),
            out("1", "0400 111 222", 5000),
        ];
        assert_eq!(needs(&two), 0);
        // the missed call the day before: a line of its own
        let missed = r("1", "0400 111 222", "Sam", call_type::MISSED, now - 9000, 8);
        // an older missed call is taken away by the outgoing call since, answered or not
        assert_eq!(needs(&[out("2", "0400 111 222", 1000), missed.clone()]), 0);
        // the number in another form (+61), or the newest call without Android's name on it yet
        assert_eq!(needs(&[out("2", "+61400111222", 1000), missed.clone()]), 0);
        let nameless = Row {
            unknown: true,
            name: "0400 111 222".into(),
            ..out("2", "0400 111 222", 1000)
        };
        assert_eq!(needs(&[nameless, missed.clone()]), 0);
        // on the other SIM (a line of its own): still the newest call with that number
        let other_sim = Row {
            sim: "2".into(),
            ..out("2", "0400 111 222", 1000)
        };
        assert_eq!(needs(&[other_sim, missed.clone()]), 0);
        // and a missed call after it still needs you
        let later = r("3", "0400 111 222", "Sam", call_type::MISSED, now - 500, 9);
        assert_eq!(needs(&[later, out("2", "0400 111 222", 1000), missed]), 1);
    }

    #[test]
    fn needs_you_over_thousands_of_calls_is_quick() {
        let now = 10 * 24 * 3600 * 1000;
        // 3,000 different numbers called in the last day, then a missed call from the first
        let mut calls: Vec<Row> = (0..3000)
            .map(|i| {
                let number = format!("0491 {i:06}");
                let at = now - 1000 - i;
                r(&i.to_string(), &number, "Sam", call_type::OUTGOING, at, 9)
            })
            .collect();
        let missed_at = now - 5000;
        calls.push(r("m", "0491 000000", "Sam", call_type::MISSED, missed_at, 9));
        let lines = group(&calls, false);
        let started = std::time::Instant::now();
        // the outgoing call since takes the missed call away
        assert!(needs_you(&lines, &[], now).is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        // a missed call outside the two days is never there
        let gone = now - WINDOW - 1;
        let old = r("o", "0491 570 006", "Sam", call_type::MISSED, gone, 7);
        assert!(needs_you(&group(&[old], false), &[], now).is_empty());
    }
}
