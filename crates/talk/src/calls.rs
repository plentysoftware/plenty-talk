//! The call list, by 0.20.4's rules: grouping calls one after another from the same person (Fossify's
//! `groupSubsequentCalls`, on by default), and Needs you (`NeedsYou.build`: missed calls in the last two days not
//! returned since, newest call per number, and unread texts, newest first, three shown).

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
/// since takes a missed call away.
pub fn needs_you(lines: &[Group], texts: &[TextRow], now: i64) -> Vec<Need> {
    let mut out: Vec<Need> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut sorted: Vec<&Group> = lines.iter().collect();
    sorted.sort_by_key(|g| std::cmp::Reverse(g.first().map(|c| c.start).unwrap_or(0)));
    for g in sorted {
        let Some(c) = g.first() else {
            continue;
        };
        if c.unknown || seen.contains(&c.number) {
            continue;
        }
        seen.push(c.number.clone());
        if c.kind == call_type::MISSED && now - c.start < WINDOW {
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
}
