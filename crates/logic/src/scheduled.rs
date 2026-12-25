//! Scheduled texts (handover §5.4, §5.5): a text written now that sends itself at a time, as 0.20.4's Messages sent
//! them (Fossify's `ScheduledMessageReceiver`: on the minute, with an exact alarm, with no notification). They're
//! kept in their own file, `talk_scheduled` (`texts`: `[{"id", "thread", "body", "at", "sim", "numbers", "mms"}]`),
//! so a screen's copy of the other settings never undoes one sent in the background. 0.20.4's own (the `messages`
//! rows with `is_scheduled = 1` in `conversations.db`) are moved in by the takeover and set again.
//!
//! The phone sets each as a quiet reminder (`plenty_shell::remind::QUIET`, id `text-<id>`); when one comes due the
//! shell's hook takes it out of the file ([`take`]) and sends it. One that came due while the phone was off is sent
//! when the phone starts again, as 0.20.4 sent it.

use serde_json::{json, Value};

use crate::kept::Kept;

/// The file they're kept in.
pub const FILE: &str = "talk_scheduled";
/// Its one key.
const KEY: &str = "texts";
/// A reminder's id starts with this.
pub const PREFIX: &str = "text-";
/// The soonest a new one may send (a minute from now), so it's never sent before it's seen.
pub const SOONEST_MS: i64 = 60_000;

/// One text waiting to send.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scheduled {
    /// Its id (0.20.4's, for one taken over).
    pub id: i64,
    /// The conversation (0 when it hasn't one yet).
    pub thread: i64,
    /// The words.
    pub body: String,
    /// When it sends (ms since 1970).
    pub at: i64,
    /// The SIM's subscription id (-1: the phone's own choice).
    pub sim: i64,
    /// Who it goes to.
    pub numbers: Vec<String>,
    /// 0.20.4 meant it as a picture message (its pictures weren't taken over: it goes as words).
    pub mms: bool,
}

fn from_value(v: &Value) -> Option<Scheduled> {
    let o = v.as_object()?;
    let int = |k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
    let body = o.get("body").and_then(Value::as_str)?.to_string();
    let numbers: Vec<String> = o
        .get("numbers")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if numbers.is_empty() || int("at") <= 0 {
        return None;
    }
    Some(Scheduled {
        id: int("id"),
        thread: int("thread"),
        body,
        at: int("at"),
        sim: o.get("sim").and_then(Value::as_i64).unwrap_or(-1),
        numbers,
        mms: o.get("mms").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn to_value(s: &Scheduled) -> Value {
    json!({"id": s.id, "thread": s.thread, "body": s.body, "at": s.at, "sim": s.sim, "numbers": s.numbers, "mms": s.mms})
}

/// Every scheduled text, soonest first.
pub fn all(k: &Kept) -> Vec<Scheduled> {
    let mut v: Vec<Scheduled> = k
        .files
        .get(FILE)
        .and_then(|f| f.get(KEY))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(from_value).collect())
        .unwrap_or_default();
    v.sort_by_key(|s| (s.at, s.id));
    v
}

fn put(k: &mut Kept, list: &[Scheduled]) {
    k.files.entry(FILE.into()).or_default().insert(
        KEY.into(),
        Value::Array(list.iter().map(to_value).collect()),
    );
}

/// The ones for a conversation: its thread, or the same people.
pub fn for_conversation(k: &Kept, thread: i64, numbers: &[String]) -> Vec<Scheduled> {
    all(k)
        .into_iter()
        .filter(|s| {
            (thread != 0 && s.thread == thread)
                || (s.numbers.len() == numbers.len()
                    && s.numbers
                        .iter()
                        .all(|n| numbers.iter().any(|x| talk::numbers::same(x, n))))
        })
        .collect()
}

/// Why a text can't be scheduled, in words for the person; `None` when it can.
pub fn problem(body: &str, at: i64, now: i64) -> Option<String> {
    if body.trim().is_empty() {
        return Some(crate::w("talk_scheduled_empty"));
    }
    if at < now + SOONEST_MS {
        return Some(crate::w("talk_scheduled_past"));
    }
    None
}

/// Schedules a text; its id, or the problem in words.
pub fn add(
    k: &mut Kept,
    numbers: &[String],
    thread: i64,
    body: &str,
    at: i64,
    now: i64,
) -> Result<i64, String> {
    if let Some(p) = problem(body, at, now) {
        return Err(p);
    }
    if numbers.is_empty() {
        return Err(crate::w("talk_scheduled_no_one"));
    }
    let mut list = all(k);
    let id = list.iter().map(|s| s.id + 1).fold(now, i64::max);
    list.push(Scheduled {
        id,
        thread,
        body: body.trim().to_string(),
        at,
        sim: -1,
        numbers: numbers.to_vec(),
        mms: false,
    });
    put(k, &list);
    Ok(id)
}

/// Changes one's words or time (`None` leaves it); false when it isn't there or the change can't be.
pub fn change(
    k: &mut Kept,
    id: i64,
    body: Option<&str>,
    at: Option<i64>,
    now: i64,
) -> Result<(), String> {
    let mut list = all(k);
    let Some(s) = list.iter_mut().find(|s| s.id == id) else {
        return Err(crate::w("talk_scheduled_gone"));
    };
    let body = body.map(str::trim).unwrap_or(&s.body).to_string();
    let when = at.unwrap_or(s.at);
    if let Some(p) = problem(&body, when, now) {
        // a time already set may stay as it is while the words change
        if at.is_some() || body.trim().is_empty() {
            return Err(p);
        }
    }
    s.body = body;
    s.at = when;
    put(k, &list);
    Ok(())
}

/// Takes one out (cancelled, sent now, or come due): it, if it was there.
pub fn take(k: &mut Kept, id: i64) -> Option<Scheduled> {
    let mut list = all(k);
    let i = list.iter().position(|s| s.id == id)?;
    let s = list.remove(i);
    put(k, &list);
    Some(s)
}

/// A scheduled text's reminder id.
pub fn reminder_id(id: i64) -> String {
    format!("{PREFIX}{id}")
}

/// The scheduled text a reminder is for.
pub fn id_of(reminder: &str) -> Option<i64> {
    reminder.strip_prefix(PREFIX)?.parse().ok()
}

/// The reminders to set: (reminder id, when).
pub fn plan(k: &Kept) -> Vec<(String, i64)> {
    all(k).iter().map(|s| (reminder_id(s.id), s.at)).collect()
}

/// A moment from the date and time the person picked on the phone's clock (`offset`: the phone's offset from UTC
/// near then, in ms).
pub fn moment(date: (i32, u32, u32), time: (u32, u32), offset: impl Fn(i64) -> i64) -> i64 {
    let (y, m, d) = date;
    let (y, m, d) = (i64::from(y), i64::from(m), i64::from(d));
    // Howard Hinnant's days-from-civil
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let local = days * 86_400_000 + i64::from(time.0) * 3_600_000 + i64::from(time.1) * 60_000;
    let first = local - offset(local);
    local - offset(first)
}

/// The phone's date and time at a moment: ((year, month, day), (hour, minute)).
pub fn parts(at: i64, offset: i64) -> ((i32, u32, u32), (u32, u32)) {
    let local = at + offset;
    let days = local.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    let in_day = local.rem_euclid(86_400_000);
    (
        (y, m, d),
        ((in_day / 3_600_000) as u32, ((in_day / 60_000) % 60) as u32),
    )
}

/// The quick times the schedule sheet offers (0.24.6, Fossify's way): later today at 6 pm while it's before 5 pm,
/// tonight at 8 pm while it's before 7 pm, and tomorrow at 8 am, each as (words' key, moment).
pub fn quick_times(now: i64, offset: impl Fn(i64) -> i64) -> Vec<(&'static str, i64)> {
    let (today, (hour, _)) = parts(now, offset(now));
    let mut out = Vec::new();
    if hour < 17 {
        out.push(("talk_schedule_later_today", moment(today, (18, 0), &offset)));
    }
    if hour < 19 {
        out.push(("talk_schedule_tonight", moment(today, (20, 0), &offset)));
    }
    // tomorrow: the day after today's noon (a day of 23 or 25 hours still lands on the next date)
    let noon = moment(today, (12, 0), &offset);
    let (tomorrow, _) = parts(noon + 86_400_000, offset(noon + 86_400_000));
    out.push((
        "talk_schedule_tomorrow_morning",
        moment(tomorrow, (8, 0), &offset),
    ));
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_quick_times_are_today_tonight_and_tomorrow_morning() {
        let aest = |_: i64| 10 * 3_600_000;
        // 24 Dec 2026, 9:30 am in Sydney (AEST, no summer time here for the test)
        let now = super::moment((2026, 12, 24), (9, 30), aest);
        let t = super::quick_times(now, aest);
        assert_eq!(t.len(), 3);
        assert_eq!(super::parts(t[0].1, aest(0)), ((2026, 12, 24), (18, 0)));
        assert_eq!(super::parts(t[1].1, aest(0)), ((2026, 12, 24), (20, 0)));
        assert_eq!(super::parts(t[2].1, aest(0)), ((2026, 12, 25), (8, 0)));
        // 7:30 pm: only tomorrow morning; 31 Dec rolls to the new year
        let late = super::moment((2026, 12, 31), (19, 30), aest);
        let t = super::quick_times(late, aest);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].0, "talk_schedule_tomorrow_morning");
        assert_eq!(super::parts(t[0].1, aest(0)), ((2027, 1, 1), (8, 0)));
    }

    use super::*;

    fn kept() -> Kept {
        Kept::load(&std::env::temp_dir().join(format!(
            "talk-scheduled-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )))
    }

    const NOW: i64 = 1_797_000_000_000;

    #[test]
    fn make_change_cancel_and_send() {
        let mut k = kept();
        let jess = vec!["0400 111 222".to_string()];
        assert!(add(&mut k, &jess, 4, "  ", NOW + 3_600_000, NOW).is_err());
        assert!(add(&mut k, &jess, 4, "Happy birthday", NOW + 1_000, NOW).is_err());
        let a = add(&mut k, &jess, 4, "Happy birthday", NOW + 7_200_000, NOW).unwrap();
        let b = add(&mut k, &jess, 4, "Running late", NOW + 3_600_000, NOW).unwrap();
        assert_ne!(a, b);
        // soonest first
        let list = all(&k);
        assert_eq!(list[0].body, "Running late");
        assert_eq!(list[1].body, "Happy birthday");
        assert_eq!(plan(&k)[0], (reminder_id(b), NOW + 3_600_000));
        // the words change, the time stays
        change(&mut k, a, Some("Happy birthday, Jess!"), None, NOW).unwrap();
        assert!(change(&mut k, a, None, Some(NOW - 1), NOW).is_err());
        change(&mut k, a, None, Some(NOW + 9_000_000), NOW).unwrap();
        let s = all(&k).into_iter().find(|s| s.id == a).unwrap();
        assert_eq!(
            (s.body.as_str(), s.at),
            ("Happy birthday, Jess!", NOW + 9_000_000)
        );
        // the same people or the thread
        assert_eq!(for_conversation(&k, 0, &["+61400111222".into()]).len(), 2);
        assert_eq!(for_conversation(&k, 9, &["0400 999 888".into()]).len(), 0);
        // cancelled, or come due
        assert_eq!(id_of(&reminder_id(b)), Some(b));
        assert_eq!(take(&mut k, b).unwrap().body, "Running late");
        assert!(take(&mut k, b).is_none());
        assert_eq!(all(&k).len(), 1);
    }

    #[test]
    fn taken_over_ones_read_back() {
        let mut k = kept();
        k.files.entry(FILE.into()).or_default().insert(
            KEY.into(),
            json!([{"id": -5, "thread": 3, "body": "Bin night", "at": NOW, "sim": 1, "numbers": ["0400111222"], "mms": false},
                   {"id": 6, "thread": 3, "body": "no one", "at": NOW, "numbers": []}]),
        );
        let list = all(&k);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id, list[0].sim), (-5, 1));
        assert_eq!(reminder_id(-5), "text--5");
        assert_eq!(id_of("text--5"), Some(-5));
        assert_eq!(id_of("todo-1"), None);
    }

    #[test]
    fn dates_and_times_on_the_phones_clock() {
        // Thursday 17 December 2026, 6:00 pm in Sydney (UTC+11)
        let off = 11 * 3_600_000;
        let at = moment((2026, 12, 17), (18, 0), |_| off);
        assert_eq!(at, 1_797_490_800_000);
        assert_eq!(parts(at, off), ((2026, 12, 17), (18, 0)));
        assert_eq!(parts(at, 0), ((2026, 12, 17), (7, 0)));
        // a leap day, at midnight UTC
        let at = moment((2028, 2, 29), (0, 0), |_| 0);
        assert_eq!(parts(at, 0), ((2028, 2, 29), (0, 0)));
    }
}
