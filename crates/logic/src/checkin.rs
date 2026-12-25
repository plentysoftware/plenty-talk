//! "It's been a while" (0.24.7, Declan 24 Dec): on a contact's page, how often to be reminded to get in touch
//! (weekly, fortnightly, monthly, every 3 months, or every so many days). The reminder says "It's been a while.
//! Check in on <nickname, else name>" with Call, Message and Later.
//!
//! - **The clock restarts** whenever you call or text them, either way, so it only nudges when you really haven't
//!   been in touch: the next reminder is the period after the newest of the setting, the last call or text, and a
//!   Later.
//! - **One phone reminds:** the one that set it (`by`, this install's id); every phone shows the setting.
//! - **It travels** as Talk's family extras (`checkin:<last nine digits>`, newest change wins), so every phone and
//!   all four apps agree. A contact is known by their first number's last nine digits, the same on every phone.
//! - Reminders come at 10 am on the day they're due (never in the night), on their own channel ("Check-in
//!   reminders"), so Do Not Disturb and the person's channel settings hold as for any notice.
//! - **It goes in backups** (`checkins.json`): with the contacts chosen, and brought in only where this phone has
//!   none, this phone then reminding.
//! - The clock's rules are those of Plenty Core 0.34.7's `plenty_shell::nudge` (the same ids and the same due
//!   day), so Talk can move onto it when it takes that Core: [`Every`] and [`CheckIn::due`] are the parts to swap.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::scheduled::{moment, parts};

/// Where they're kept (in the app's main settings file).
const KEY: &str = "checkins";
/// A day, in ms.
const DAY: i64 = 86_400_000;
/// The hour a reminder comes, on the day it's due.
const HOUR: u32 = 10;
/// The start of a check-in's reminder id.
pub const REMINDER: &str = "checkin:";
/// The start of a check-in's key in the family extras.
pub const EXTRA: &str = "checkin:";
/// The file in a backup.
pub const FILE: &str = "checkins.json";

/// How often.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Every {
    /// Every so many days (7 a week, 14 a fortnight).
    Days(u32),
    /// Every so many months (on the same day of the month, or the month's last).
    Months(u32),
}

impl Every {
    /// The choices on the contact's page, in order: (id, words' key).
    pub const CHOICES: [(&'static str, &'static str); 5] = [
        ("d7", "talk_checkin_weekly"),
        ("d14", "talk_checkin_fortnightly"),
        ("m1", "talk_checkin_monthly"),
        ("m3", "talk_checkin_quarterly"),
        ("custom", "talk_checkin_custom"),
    ];

    /// From its id (`d7`, `m1`…); None for anything else.
    pub fn parse(id: &str) -> Option<Every> {
        let n = |s: &str| s.parse::<u32>().ok().filter(|n| (1..=3650).contains(n));
        if let Some(d) = id.strip_prefix('d') {
            return n(d).map(Every::Days);
        }
        if let Some(m) = id.strip_prefix('m') {
            return n(m).filter(|m| *m <= 120).map(Every::Months);
        }
        None
    }

    /// Its id.
    pub fn id(self) -> String {
        match self {
            Every::Days(d) => format!("d{d}"),
            Every::Months(m) => format!("m{m}"),
        }
    }

    /// Its words' key and number, for "Weekly", "Every 10 days".
    pub fn words(self) -> (&'static str, u32) {
        match self {
            Every::Days(1) => ("talk_checkin_daily", 1),
            Every::Days(7) => ("talk_checkin_weekly", 7),
            Every::Days(14) => ("talk_checkin_fortnightly", 14),
            Every::Months(1) => ("talk_checkin_monthly", 1),
            Every::Months(3) => ("talk_checkin_quarterly", 3),
            Every::Months(12) => ("talk_checkin_yearly", 12),
            Every::Days(d) => ("talk_checkin_every_days", d),
            Every::Months(m) => ("talk_checkin_every_months", m),
        }
    }

    /// The moment one period after `from`, on the phone's clock.
    pub fn after(self, from: i64, offset: &dyn Fn(i64) -> i64) -> i64 {
        match self {
            Every::Days(d) => from + i64::from(d) * DAY,
            Every::Months(m) => {
                let ((y, mo, d), (h, mi)) = parts(from, offset(from));
                let total = i64::from(y) * 12 + i64::from(mo) - 1 + i64::from(m);
                let (ny, nm) = (
                    i32::try_from(total.div_euclid(12)).unwrap_or(y),
                    u32::try_from(total.rem_euclid(12) + 1).unwrap_or(mo),
                );
                moment((ny, nm, d.min(days_in(ny, nm))), (h, mi), offset)
            }
        }
    }
}

fn days_in(y: i32, m: u32) -> u32 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// One person's check-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckIn {
    /// Their first number's last nine digits (the key on every phone).
    pub digits: String,
    /// How often.
    pub every: Every,
    /// When it was set (or changed), ms.
    pub since: i64,
    /// Later: not before this (ms; 0 none).
    pub snooze: i64,
    /// The install that reminds.
    pub by: String,
    /// The name it was set with (the reminder's words when the contact can't be found).
    pub name: String,
    /// When this changed (ms; newest wins between phones).
    pub changed: i64,
}

impl CheckIn {
    fn to_value(&self) -> Value {
        json!({
            "every": self.every.id(),
            "since": self.since,
            "snooze": self.snooze,
            "by": self.by,
            "name": self.name,
            "changed": self.changed,
        })
    }

    fn from_value(digits: &str, v: &Value) -> Option<CheckIn> {
        let o = v.as_object()?;
        let int = |k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
        let text = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Some(CheckIn {
            digits: digits.to_string(),
            every: Every::parse(o.get("every")?.as_str()?)?,
            since: int("since"),
            snooze: int("snooze"),
            by: text("by"),
            name: text("name"),
            changed: int("changed"),
        })
    }

    /// When it's next due: the period after the newest of when it was set and `last_touch` (the newest call or
    /// text with them), at 10 am that day. After Later, a day from when it was pressed, unless they've been in touch
    /// since (Pixel 3a, 25 Dec: Later on a weekly reminder moved it a week, as the reminder had restarted the clock).
    pub fn due(&self, last_touch: i64, offset: &dyn Fn(i64) -> i64) -> i64 {
        if self.snooze > 0 && last_touch < self.snooze - DAY {
            return self.snooze;
        }
        let from = self.since.max(last_touch);
        let at = self.every.after(from, offset);
        let (day, _) = parts(at, offset(at));
        let mut due = moment(day, (HOUR, 0), offset);
        if due < from {
            due = from;
        }
        due
    }
}

/// The key a contact goes by: their first number's last nine digits ("" for none).
pub fn digits_of(numbers: &[String]) -> String {
    numbers
        .iter()
        .map(|n| talk::numbers::digits(n))
        .find(|d| !d.is_empty())
        .unwrap_or_default()
}

/// Every check-in, removed ones (kept so the removal travels) left out.
pub fn all(k: &Kept) -> Vec<CheckIn> {
    raw(k)
        .iter()
        .filter_map(|(d, v)| CheckIn::from_value(d, v))
        .collect()
}

/// Everything kept, removed ones as `{"gone": true, "changed": …}`.
fn raw(k: &Kept) -> Map<String, Value> {
    k.get(talk::settings::MAIN, KEY)
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn put(k: &mut Kept, digits: &str, v: Value) {
    let mut m = raw(k);
    m.insert(digits.to_string(), v);
    k.set(talk::settings::MAIN, KEY, Value::Object(m));
}

/// A contact's check-in, if they have one.
pub fn of(k: &Kept, digits: &str) -> Option<CheckIn> {
    raw(k)
        .get(digits)
        .and_then(|v| CheckIn::from_value(digits, v))
}

/// Sets (or changes) how often for a contact, this install reminding. The caller saves.
pub fn set(k: &mut Kept, digits: &str, every: Every, name: &str, by: &str, now: i64) -> bool {
    if digits.is_empty() {
        return false;
    }
    let c = CheckIn {
        digits: digits.to_string(),
        every,
        since: now,
        snooze: 0,
        by: by.to_string(),
        name: name.to_string(),
        changed: now,
    };
    put(k, digits, c.to_value());
    true
}

/// Off for a contact (kept as removed, so it goes on every phone). The caller saves.
pub fn remove(k: &mut Kept, digits: &str, now: i64) {
    if raw(k).contains_key(digits) {
        put(k, digits, json!({"gone": true, "changed": now}));
    }
}

/// Later: reminded again a day from now. The caller saves.
pub fn later(k: &mut Kept, digits: &str, now: i64) -> bool {
    let Some(mut c) = of(k, digits) else {
        return false;
    };
    c.snooze = now + DAY;
    c.changed = now;
    put(k, digits, c.to_value());
    true
}

/// This install's own id for check-ins (made once; this phone's own, never synced).
pub fn me(k: &mut Kept, now: i64) -> String {
    if let Some(id) = k
        .get(ME_FILE, ME_KEY)
        .and_then(|v| v.as_str().map(str::to_string))
        .filter(|s| !s.is_empty())
    {
        return id;
    }
    let id = format!("i{now:x}");
    k.set(ME_FILE, ME_KEY, json!(id));
    let _ = k.save();
    id
}

/// Where [`me`] is kept: the sync's own file, this phone's alone.
const ME_FILE: &str = "talk_sync";
const ME_KEY: &str = "checkin_me";

/// A reminder came: the clock starts again from now (it reminds once a period, never every day). The caller saves.
pub fn reminded(k: &mut Kept, digits: &str, now: i64) -> bool {
    let Some(mut c) = of(k, digits) else {
        return false;
    };
    c.since = now;
    c.snooze = 0;
    c.changed = now;
    put(k, digits, c.to_value());
    true
}

/// Whether it was reminded (or set) in the last minute: a second word of the same reminder (Android's time change
/// sent it twice on the Pixel 3a, 25 Dec) leaves its notice alone.
pub fn just_reminded(c: &CheckIn, now: i64) -> bool {
    now - c.since < 60_000
}

/// Whether it's due now (a reminder that came after a call or text since is taken away again).
pub fn is_due(c: &CheckIn, last_touch: i64, now: i64, offset: &dyn Fn(i64) -> i64) -> bool {
    c.due(last_touch, offset) <= now + 60_000
}

/// The people with a check-in, for Contacts' list: (digits, name, how often), by name.
pub fn people(k: &Kept) -> Vec<(String, String, Every)> {
    let mut v: Vec<(String, String, Every)> = all(k)
        .into_iter()
        .map(|c| (c.digits, c.name, c.every))
        .collect();
    v.sort_by_key(|x| x.1.to_lowercase());
    v
}

/// The reminders this install sets: (reminder id, when, digits), for its own check-ins. `last_touch` gives the
/// newest call or text with someone by their digits (0 for never).
pub fn plan(
    k: &Kept,
    by: &str,
    last_touch: &dyn Fn(&str) -> i64,
    offset: &dyn Fn(i64) -> i64,
) -> Vec<(String, i64, String)> {
    all(k)
        .into_iter()
        .filter(|c| c.by == by)
        .map(|c| {
            let at = c.due(last_touch(&c.digits), offset);
            (format!("{REMINDER}{}", c.digits), at, c.digits)
        })
        .collect()
}

/// A reminder id's digits, if it's a check-in's.
pub fn digits_of_reminder(id: &str) -> Option<&str> {
    id.strip_prefix(REMINDER).filter(|d| !d.is_empty())
}

/// What goes to the family extras: each check-in changed after `since` (removed ones as null), keyed by digits.
pub fn to_send(k: &Kept, since: i64) -> Vec<(String, Value, i64)> {
    raw(k)
        .into_iter()
        .filter_map(|(d, v)| {
            let changed = v.get("changed").and_then(Value::as_i64).unwrap_or(0);
            (changed > since).then(|| {
                let value = if v.get("gone").is_some() {
                    Value::Null
                } else {
                    v.clone()
                };
                (format!("{EXTRA}{d}"), value, changed)
            })
        })
        .collect()
}

/// One from the family extras, taken when it's newer than this phone's: whether it changed anything. The caller
/// saves.
pub fn take(k: &mut Kept, key: &str, value: &Value, changed: i64) -> bool {
    let Some(digits) = key.strip_prefix(EXTRA).filter(|d| !d.is_empty()) else {
        return false;
    };
    let here = raw(k)
        .get(digits)
        .and_then(|v| v.get("changed"))
        .and_then(Value::as_i64);
    if here.is_some_and(|h| h >= changed) {
        return false;
    }
    if value.is_null() {
        if here.is_none() {
            return false;
        }
        put(k, digits, json!({"gone": true, "changed": changed}));
        return true;
    }
    let Some(mut c) = CheckIn::from_value(digits, value) else {
        return false;
    };
    c.changed = changed;
    put(k, digits, c.to_value());
    true
}

/// Every check-in as a backup's `checkins.json`.
pub fn to_json(list: &[CheckIn]) -> String {
    let mut all = Vec::new();
    for c in list {
        let mut v = c.to_value();
        if let Some(o) = v.as_object_mut() {
            o.insert("digits".into(), json!(c.digits));
        }
        all.push(v);
    }
    Value::Array(all).to_string()
}

/// A backup's `checkins.json` read back (anything that can't be read is left out).
pub fn from_json(text: &str) -> Vec<CheckIn> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for v in &all {
        let digits = v.get("digits").and_then(Value::as_str).unwrap_or("");
        if digits.is_empty() {
            continue;
        }
        if let Some(c) = CheckIn::from_value(digits, v) {
            out.push(c);
        }
    }
    out
}

/// The check-ins of the contacts kept (by their numbers), for a backup cut down to what was chosen.
pub fn of_contacts(mut list: Vec<CheckIn>, contacts: &[talk::records::Contact]) -> Vec<CheckIn> {
    let mut kept = Vec::new();
    for c in contacts {
        let numbers: Vec<String> = c.phones.iter().map(|p| p.value.clone()).collect();
        kept.push(digits_of(&numbers));
    }
    list.retain(|c| kept.contains(&c.digits));
    list
}

/// A backup's check-ins brought in: each one this phone has none for (or turned off) goes in, this install then
/// reminding (`me`), its clock kept; one already here is left. How many went in. The caller saves.
pub fn bring_in(k: &mut Kept, list: &[CheckIn], me: &str, now: i64) -> usize {
    let mut added = 0;
    for c in list {
        if c.digits.is_empty() || of(k, &c.digits).is_some() {
            continue;
        }
        let mut c = c.clone();
        c.by = me.to_string();
        c.changed = now;
        put(k, &c.digits, c.to_value());
        added += 1;
    }
    added
}

/// The newest call or text with each number's digits, from (digits, when) pairs.
pub fn last_touches(seen: impl IntoIterator<Item = (String, i64)>) -> BTreeMap<String, i64> {
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for (d, at) in seen {
        if d.is_empty() {
            continue;
        }
        let e = out.entry(d).or_insert(at);
        *e = (*e).max(at);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aest(_: i64) -> i64 {
        10 * 3_600_000
    }

    #[test]
    fn the_choices_read_and_write_back() {
        for (id, _) in Every::CHOICES.iter().filter(|(id, _)| *id != "custom") {
            assert_eq!(Every::parse(id).map(Every::id).as_deref(), Some(*id));
        }
        assert_eq!(Every::parse("d10"), Some(Every::Days(10)));
        assert_eq!(Every::parse("d0"), None);
        assert_eq!(Every::parse("x"), None);
        assert_eq!(Every::Days(10).words(), ("talk_checkin_every_days", 10));
        // never "Every 1 days" or "Every 12 months"
        assert_eq!(Every::Days(1).words().0, "talk_checkin_daily");
        assert_eq!(Every::Months(12).words().0, "talk_checkin_yearly");
    }

    #[test]
    fn its_due_a_period_after_the_last_touch_at_ten() {
        let mut k = Kept::load(tempfile::tempdir().unwrap().path());
        let set_at = moment((2026, 12, 24), (21, 0), aest);
        assert!(set(
            &mut k,
            "412345678",
            Every::Days(7),
            "Mum",
            "dev_a.",
            set_at
        ));
        let c = of(&k, "412345678").unwrap();
        // never in touch since: a week after it was set, at 10 am
        assert_eq!(parts(c.due(0, &aest), aest(0)), ((2026, 12, 31), (10, 0)));
        // a call on the 28th restarts the clock
        let call = moment((2026, 12, 28), (18, 30), aest);
        assert_eq!(parts(c.due(call, &aest), aest(0)), ((2027, 1, 4), (10, 0)));
        // Later: not before a day from then
        let shown = moment((2027, 1, 4), (10, 0), aest);
        assert!(later(&mut k, "412345678", shown));
        let c = of(&k, "412345678").unwrap();
        assert_eq!(parts(c.due(call, &aest), aest(0)), ((2027, 1, 5), (10, 0)));
    }

    #[test]
    fn months_land_on_the_same_day_or_the_months_last() {
        let jan31 = moment((2027, 1, 31), (9, 0), aest);
        assert_eq!(
            parts(Every::Months(1).after(jan31, &aest), aest(0)).0,
            (2027, 2, 28)
        );
        let nov = moment((2026, 11, 15), (9, 0), aest);
        assert_eq!(
            parts(Every::Months(3).after(nov, &aest), aest(0)).0,
            (2027, 2, 15)
        );
    }

    #[test]
    fn only_the_phone_that_set_it_reminds() {
        let mut k = Kept::load(tempfile::tempdir().unwrap().path());
        set(&mut k, "412345678", Every::Days(7), "Mum", "dev_a.", 1000);
        set(&mut k, "400000001", Every::Months(1), "Sam", "dev_b.", 1000);
        let here = plan(&k, "dev_a.", &|_| 0, &aest);
        assert_eq!(here.len(), 1);
        assert_eq!(here[0].0, "checkin:412345678");
        assert_eq!(digits_of_reminder(&here[0].0), Some("412345678"));
    }

    #[test]
    fn it_travels_and_the_newest_change_wins() {
        let mut a = Kept::load(tempfile::tempdir().unwrap().path());
        let mut b = Kept::load(tempfile::tempdir().unwrap().path());
        set(&mut a, "412345678", Every::Days(14), "Mum", "dev_a.", 1000);
        let sent = to_send(&a, -1);
        assert_eq!(sent.len(), 1);
        let (key, value, changed) = &sent[0];
        assert!(take(&mut b, key, value, *changed));
        assert_eq!(of(&b, "412345678").map(|c| c.every), Some(Every::Days(14)));
        // the same again: nothing new
        assert!(!take(&mut b, key, value, *changed));
        // removed on b later: the removal goes to a
        remove(&mut b, "412345678", 2000);
        let back = to_send(&b, 1000);
        assert_eq!(back.len(), 1);
        assert!(back[0].1.is_null());
        assert!(take(&mut a, &back[0].0, &back[0].1, back[0].2));
        assert!(of(&a, "412345678").is_none());
        // an older change doesn't undo it
        assert!(!take(&mut a, key, value, *changed));
    }

    #[test]
    fn a_reminder_restarts_the_clock_and_a_touch_since_means_not_due() {
        let mut k = Kept::load(tempfile::tempdir().unwrap().path());
        let me1 = me(&mut k, 1000);
        assert_eq!(me(&mut k, 2000), me1, "made once");
        let set_at = moment((2026, 12, 24), (9, 0), aest);
        set(&mut k, "412345678", Every::Days(7), "Mum", &me1, set_at);
        let shown = moment((2026, 12, 31), (10, 0), aest);
        let c = of(&k, "412345678").unwrap();
        assert!(is_due(&c, 0, shown, &aest));
        // texted Mum on the 30th: not due on the 31st
        let texted = moment((2026, 12, 30), (12, 0), aest);
        assert!(!is_due(&c, texted, shown, &aest));
        assert!(reminded(&mut k, "412345678", shown));
        let c = of(&k, "412345678").unwrap();
        assert_eq!(parts(c.due(0, &aest), aest(0)), ((2027, 1, 7), (10, 0)));
        assert!(just_reminded(&c, shown + 1_000));
        assert!(!just_reminded(&c, shown + DAY));
        // Later on that reminder: a day from then, not a week (Pixel 3a, 25 Dec)
        assert!(later(&mut k, "412345678", shown));
        let c = of(&k, "412345678").unwrap();
        assert_eq!(c.due(0, &aest), shown + DAY);
        // in touch since Later: a week from then
        let rang = moment((2026, 12, 31), (18, 0), aest);
        assert_eq!(parts(c.due(rang, &aest), aest(0)), ((2027, 1, 7), (10, 0)));
        assert_eq!(people(&k).len(), 1);
    }

    #[test]
    fn a_backup_brings_them_in_once_and_this_phone_reminds() {
        let mut a = Kept::load(tempfile::tempdir().unwrap().path());
        set(&mut a, "412345678", Every::Days(7), "Mum", "dev_a.", 1000);
        later(&mut a, "412345678", 5000);
        set(&mut a, "400000001", Every::Months(3), "Sam", "dev_a.", 1000);
        let text = to_json(&all(&a));
        let back = from_json(&text);
        assert_eq!(back, all(&a), "out and back the same");
        assert!(from_json("not json").is_empty());

        // only the chosen contacts' check-ins stay
        let mum = talk::records::Contact {
            given: "Mum".into(),
            phones: vec![talk::records::Labelled {
                value: "0412 345 678".into(),
                ..talk::records::Labelled::default()
            }],
            ..talk::records::Contact::default()
        };
        let chosen = of_contacts(back.clone(), &[mum]);
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].digits, "412345678");

        // a new phone: in once, its clock kept, this phone reminding; again adds nothing
        let mut b = Kept::load(tempfile::tempdir().unwrap().path());
        set(&mut b, "400000001", Every::Days(14), "Sam", "dev_b.", 9000);
        assert_eq!(bring_in(&mut b, &back, "dev_b.", 10_000), 1);
        let m = of(&b, "412345678").unwrap();
        assert_eq!(m.by, "dev_b.");
        assert_eq!(m.since, 1000);
        assert_eq!(m.snooze, 5000 + DAY);
        assert_eq!(m.changed, 10_000, "it travels from here");
        assert_eq!(
            of(&b, "400000001").map(|c| c.every),
            Some(Every::Days(14)),
            "the one here is left"
        );
        assert_eq!(bring_in(&mut b, &back, "dev_b.", 11_000), 0);
        assert_eq!(plan(&b, "dev_b.", &|_| 0, &aest).len(), 2);
    }

    #[test]
    fn the_last_touch_is_the_newest_either_way() {
        let t = last_touches(vec![
            ("412345678".to_string(), 5),
            ("412345678".to_string(), 9),
            (String::new(), 99),
            ("400000001".to_string(), 1),
        ]);
        assert_eq!(t.get("412345678"), Some(&9));
        assert_eq!(t.len(), 2);
        assert_eq!(digits_of(&["".into(), "0412 345 678".into()]), "412345678");
    }
}
