//! Call back later (T9, 0.25.6, on): from the missed-call notice's Later, a call's hold menu or Call details' ⋮.
//! One menu, "Call Leo back later": In 15 minutes, In 1 hour, This evening (or Tomorrow morning once it's evening).
//! One tap sets the reminder; when it comes due, a notice (Call · Snooze) and a Call back card at the top of Calls
//! until it's done or taken away. Each one is kept by the number's digits, on this phone only.

use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::scheduled::{moment, parts};
use crate::{fill, w};

/// Call back later reminders: "Later" on missed-call notices (on).
pub const SHOWN: &str = "talk_call_later";
/// Where they're kept (Talk's own file, never synced or sent).
pub const FILE: &str = "talk_call_later";
/// The reminders' ids start with this.
pub const PREFIX: &str = "call_later:";
/// The menu's acts: `call_later_at:<at>`, after `call_later:<number>` opened it.
pub const AT: &str = "call_later_at";
/// Snooze: this much later.
pub const SNOOZE_MS: i64 = 15 * 60_000;

/// One call to make later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Later {
    /// The number as it came.
    pub number: String,
    /// Who it is, when known ("" for a number).
    pub name: String,
    /// When the call was missed (ms; 0 when it wasn't a missed call).
    pub missed: i64,
    /// When to call back (ms).
    pub at: i64,
}

impl Later {
    fn to_value(&self) -> Value {
        json!({ "number": self.number, "name": self.name, "missed": self.missed, "at": self.at })
    }

    fn from_value(v: &Value) -> Option<Later> {
        if v.get("gone").and_then(Value::as_bool) == Some(true) {
            return None;
        }
        Some(Later {
            number: v.get("number")?.as_str()?.to_string(),
            name: v
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            missed: v.get("missed").and_then(Value::as_i64).unwrap_or(0),
            at: v.get("at").and_then(Value::as_i64)?,
        })
    }

    /// The name, else the number as it's written.
    pub fn who(&self) -> String {
        if self.name.trim().is_empty() {
            talk::numbers::format_au(&self.number)
        } else {
            self.name.clone()
        }
    }

    /// Its reminder's id.
    pub fn reminder_id(&self) -> String {
        format!("{PREFIX}{}", talk::numbers::digits(&self.number))
    }
}

fn raw(k: &Kept) -> Map<String, Value> {
    k.files.get(FILE).cloned().unwrap_or_default()
}

/// Every call back still to make, soonest first.
pub fn all(k: &Kept) -> Vec<Later> {
    let mut v: Vec<Later> = raw(k).values().filter_map(Later::from_value).collect();
    v.sort_by_key(|l| l.at);
    v
}

/// The ones due now (the Call back cards).
pub fn due(k: &Kept, now: i64) -> Vec<Later> {
    all(k).into_iter().filter(|l| l.at <= now).collect()
}

/// The call back for this number, if one is set.
pub fn of(k: &Kept, number: &str) -> Option<Later> {
    let d = talk::numbers::digits(number);
    raw(k).get(&d).and_then(Later::from_value)
}

/// Sets (or moves) the call back for `l.number`: false for a number that can't be called back.
pub fn set(k: &mut Kept, l: &Later) -> bool {
    let d = talk::numbers::digits(&l.number);
    if d.is_empty() || talk::numbers::hidden(&l.number) {
        return false;
    }
    k.set(FILE, &d, l.to_value())
}

/// Done or taken away: kept as gone, so another copy of the file never brings it back.
pub fn done(k: &mut Kept, number: &str, now: i64) -> bool {
    let d = talk::numbers::digits(number);
    if of(k, number).is_none() {
        return false;
    }
    k.set(FILE, &d, json!({ "gone": true, "changed": now }))
}

/// Snooze: the same call back, [`SNOOZE_MS`] from now.
pub fn snooze(k: &mut Kept, number: &str, now: i64) -> bool {
    match of(k, number) {
        Some(mut l) => {
            l.at = now + SNOOZE_MS;
            set(k, &l)
        }
        None => false,
    }
}

/// "3:25 pm": a moment on the phone's clock.
pub fn clock(at: i64, offset: i64) -> String {
    let (_, (h, m)) = parts(at, offset);
    format!(
        "{}:{m:02} {}",
        if h % 12 == 0 { 12 } else { h % 12 },
        if h < 12 { "am" } else { "pm" }
    )
}

/// The menu's choices, each (its words, when): In 15 minutes, In 1 hour, then This evening at 6 pm while it's before
/// 5 pm, else Tomorrow morning at 9 am.
pub fn choices(now: i64, offset: impl Fn(i64) -> i64) -> Vec<(String, i64)> {
    let at = |x: i64| clock(x, offset(x));
    let soon = now + 15 * 60_000;
    let hour = now + 60 * 60_000;
    let mut out = vec![
        (fill("talk_later_in_15", &[&at(soon)]), soon),
        (fill("talk_later_in_hour", &[&at(hour)]), hour),
    ];
    let (today, (h, _)) = parts(now, offset(now));
    if h < 17 {
        let evening = moment(today, (18, 0), &offset);
        out.push((fill("talk_later_evening", &[&at(evening)]), evening));
    } else {
        let noon = moment(today, (12, 0), &offset);
        let next = noon + 86_400_000;
        let (tomorrow, _) = parts(next, offset(next));
        let morning = moment(tomorrow, (9, 0), &offset);
        out.push((fill("talk_later_morning", &[&at(morning)]), morning));
    }
    out
}

/// The reminder's words: (title, line). "Call Leo back" · "Missed at 3:10 pm".
pub fn words(l: &Later, offset: impl Fn(i64) -> i64) -> (String, String) {
    let title = fill("talk_later_title", &[&l.who()]);
    let line = if l.missed > 0 {
        fill(
            "talk_later_missed_at",
            &[&clock(l.missed, offset(l.missed))],
        )
    } else {
        w("talk_later_line")
    };
    (title, line)
}

/// Every reminder to plan: (id, when, the number).
pub fn plan(k: &Kept) -> Vec<(String, i64, String)> {
    all(k)
        .into_iter()
        .map(|l| (l.reminder_id(), l.at, l.number))
        .collect()
}

/// The number a reminder's id is for (its digits), if it's one of these.
pub fn digits_of_reminder(id: &str) -> Option<&str> {
    id.strip_prefix(PREFIX)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_call_back_is_set_snoozed_due_and_done() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let aest = |_: i64| 10 * 3_600_000;
        // 24 Dec 2026, 3:10 pm in Sydney (no summer time for the test)
        let now = moment((2026, 12, 24), (15, 10), aest);
        let c = choices(now, aest);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].0, "In 15 minutes (3:25 pm)");
        assert_eq!(c[1].0, "In 1 hour (4:10 pm)");
        assert_eq!(c[2].0, "This evening (6:00 pm)");
        let late = moment((2026, 12, 31), (19, 30), aest);
        let c = choices(late, aest);
        assert_eq!(c[2].0, "Tomorrow morning (9:00 am)");
        assert_eq!(parts(c[2].1, aest(0)), ((2027, 1, 1), (9, 0)));
        let l = Later {
            number: "0491 570 110".into(),
            name: "Leo Martin".into(),
            missed: now,
            at: now + 15 * 60_000,
        };
        assert!(set(&mut k, &l));
        assert!(due(&k, now).is_empty());
        assert_eq!(due(&k, l.at).len(), 1);
        assert_eq!(
            words(&l, aest),
            (
                "Call Leo Martin back".to_string(),
                "Missed at 3:10 pm".to_string()
            )
        );
        // reminder ids carry the number's last nine digits (`talk::numbers::digits`)
        assert_eq!(plan(&k)[0].0, "call_later:491570110");
        assert_eq!(
            digits_of_reminder("call_later:0491570110"),
            Some("0491570110")
        );
        assert!(snooze(&mut k, "0491570110", l.at));
        assert_eq!(of(&k, "0491570110").unwrap().at, l.at + SNOOZE_MS);
        assert!(done(&mut k, "0491 570 110", l.at));
        assert!(all(&k).is_empty());
        assert!(!done(&mut k, "0491 570 110", l.at));
        let hidden = Later {
            number: String::new(),
            ..l
        };
        assert!(!set(&mut k, &hidden));
    }
}
