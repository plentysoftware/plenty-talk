//! The "I'm OK" check (X13, 0.25.7; off by default): for someone living alone. Each day, if they haven't tapped
//! I'm OK by the time they chose, the people they picked get one gentle notice: "Sam hasn't answered their I'm OK
//! check by 11:00 am". Nothing else is ever sent: not when the phone was last used, nor anything it did.
//!
//! There's one check per person, kept by Plenty Connect (0.36.4, feature `ok-check`): the Plenty Connect app shows
//! the same check, so a change in either shows in both (they read the same `GET`), and either app's answer counts.
//! Talk says `ok-check` on every fetch of its household messages ([`crate::ring::path::fetch`]) while it can show
//! the notices (notifications and exact alarms on), so on a phone with both apps only Talk reminds; while it can't,
//! it says nothing, plans nothing, and the Plenty Connect app (0.36.6) asks instead.
//!
//! The rules (Declan, 27 December 2026):
//! - Only the person can turn it on, and it needs someone to tell first.
//! - It's answered only with the phone unlocked: the reminder's I'm OK opens Talk (Android asks for the unlock
//!   first), and nothing is answered from over the lock screen or gets in the way of unlocking.
//! - The timing, measured from the check-by time (27 December 2026; Plenty Connect 0.36.6 keeps the same on a phone
//!   without Talk): a prompt 2 hours before, a reminder 1 hour before while it's still unanswered, and the people
//!   chosen are told at the check-by time (by the server). With 11:00 am: 9:00, 10:00 and 11:00. Turned on, or the
//!   phone back, with the check-by time under 2 hours away: the prompt comes straight away.
//! - "Using the phone counts" (on unless turned off): opening Talk unlocked answers today's check.
//! - Every change carries the phone's time zone by name, and so does each answer, so the check-by time and "today"
//!   are the person's own wherever they are (the server keeps the zone the phone last sent).
//!
//! Kept in the household file ([`crate::ring::FILE`]): the server's copy as last fetched, and what changed here but
//! hasn't reached the server yet.

use plenty_ui::settings::{Row, Section, Value as SettingValue};
use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::ring::FILE;
use crate::{fill, w};

/// The feature Plenty Connect's hello lists when it keeps the check (0.36.4).
pub const FEATURE: &str = "ok-check";

/// Plenty Connect's paths.
pub mod path {
    /// The person's check: `GET` and `PUT` (only the person sets their own).
    pub const MINE: &str = "/api/v1/mine/ok-check";
    /// Today's check is answered (`POST { zone }`).
    pub const OK: &str = "/api/v1/mine/ok-check/ok";
}

const OFFERED: &str = "okc_offered";
const STATE: &str = "okc_state";
const PENDING: &str = "okc_pending";
const SENT_ZONE: &str = "okc_sent_zone";

/// The check's switch.
pub const ON_ROW: &str = "talk_okc_on";
/// Check by.
pub const BY_ROW: &str = "talk_okc_by";
/// Using the phone counts.
pub const USING_ROW: &str = "talk_okc_using";
/// I'm OK (answers today's check).
pub const OK_ROW: &str = "talk_okc_ok";

/// The most people who can be told (the server takes up to 20).
pub const MOST_TOLD: usize = 20;

/// The switch for each person on Who's told, in the order of [`Check::people`].
pub const TELL_ROWS: [&str; MOST_TOLD] = [
    "talk_okc_tell_0",
    "talk_okc_tell_1",
    "talk_okc_tell_2",
    "talk_okc_tell_3",
    "talk_okc_tell_4",
    "talk_okc_tell_5",
    "talk_okc_tell_6",
    "talk_okc_tell_7",
    "talk_okc_tell_8",
    "talk_okc_tell_9",
    "talk_okc_tell_10",
    "talk_okc_tell_11",
    "talk_okc_tell_12",
    "talk_okc_tell_13",
    "talk_okc_tell_14",
    "talk_okc_tell_15",
    "talk_okc_tell_16",
    "talk_okc_tell_17",
    "talk_okc_tell_18",
    "talk_okc_tell_19",
];

/// Where the reminder's I'm OK opens Talk (once the phone is unlocked): today's check is answered there.
pub const OPEN: &str = "ok_check:ok";

/// The prompts' and reminders' ids start so (each has its day: planned again after each round).
pub const KIND: &str = "okcheck:";

/// The prompt comes this long before the check-by time (minutes).
pub const PROMPT_BEFORE_MIN: i64 = 120;

/// The reminder comes this long before the check-by time (minutes), while it's still unanswered.
pub const REMIND_BEFORE_MIN: i64 = 60;

/// The check-by time until the person picks one (Plenty Connect's default).
pub const DEFAULT_BY: &str = "11:00";

/// The last day a prompt was planned for (its local midnight, ms): one prompt a day, never shown twice. Cleared while
/// the check is off, so turning it on under 2 hours away prompts straight away.
const PROMPTED: &str = "okc_prompted";

const DAY_MS: i64 = 86_400_000;
const MIN_MS: i64 = 60_000;

/// The check-by times offered, every half hour from 6:00 am to 10:00 pm (minutes after midnight).
const FIRST_MIN: u32 = 6 * 60;
const LAST_MIN: u32 = 22 * 60;

/// The person's check, as the server last said it with what changed here on top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// It's on.
    pub on: bool,
    /// Check by ("HH:MM", the person's own time).
    pub check_by: String,
    /// The household ids of those told.
    pub tell: Vec<String>,
    /// Using the phone counts as an answer.
    pub using: bool,
    /// The zone the server keeps the check in.
    pub zone: String,
    /// Today's check is answered.
    pub answered_today: bool,
    /// Everyone who can be told: (household id, name).
    pub people: Vec<(String, String)>,
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_default()
}

/// Minutes after midnight for "HH:MM" (none for anything else).
pub fn minutes(hhmm: &str) -> Option<u32> {
    let (h, m) = hhmm.split_once(':')?;
    let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
    (h < 24 && m < 60 && hhmm.len() == 5).then_some(h * 60 + m)
}

/// Whether the server keeps the check (its hello has [`FEATURE`]), as the last round found.
pub fn offered(k: &Kept) -> bool {
    k.get(FILE, OFFERED)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Keeps whether the server has it; true when that changed.
pub fn set_offered(k: &mut Kept, on: bool) -> bool {
    if offered(k) == on {
        return false;
    }
    k.set(FILE, OFFERED, json!(on))
}

fn pending(k: &Kept) -> Map<String, Value> {
    k.get(FILE, PENDING)
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn pend(k: &mut Kept, key: &str, value: Value) {
    let mut p = pending(k);
    p.insert(key.into(), value);
    k.set(FILE, PENDING, Value::Object(p));
}

/// The check as it stands here.
pub fn check(k: &Kept) -> Check {
    let mut v = k.get(FILE, STATE).unwrap_or_else(|| json!({}));
    if let Some(o) = v.as_object_mut() {
        for (key, value) in pending(k) {
            o.insert(key, value);
        }
    }
    let ids = |list: Option<&Value>| -> Vec<(String, String)> {
        list.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|p| {
                        let id = text(p, "id");
                        (!id.is_empty()).then(|| (id, text(p, "name")))
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let tell = match v.get("tell") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|t| match t {
                Value::String(s) => Some(s.clone()),
                o => Some(text(o, "id")).filter(|s| !s.is_empty()),
            })
            .collect(),
        _ => Vec::new(),
    };
    let by = text(&v, "checkBy");
    Check {
        on: v.get("on").and_then(Value::as_bool).unwrap_or(false),
        check_by: if minutes(&by).is_some() {
            by
        } else {
            DEFAULT_BY.into()
        },
        tell,
        using: v.get("usingAnswers") != Some(&Value::Bool(false)),
        zone: text(&v, "zone"),
        answered_today: v
            .get("answeredToday")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        people: ids(v.get("people")).into_iter().take(MOST_TOLD).collect(),
    }
}

/// The server's `GET` [`path::MINE`] taken in (what changed here and hasn't been sent stays on top).
pub fn took(k: &mut Kept, v: &Value) {
    if v.is_object() {
        k.set(FILE, STATE, v.clone());
    }
}

/// What to `PUT` to [`path::MINE`]: what changed here, with the phone's zone (`zone`, "Australia/Melbourne"); or,
/// for a check that's on and kept in another zone than the phone's now (travel), the zone alone, once.
pub fn put_body(k: &Kept, zone: &str) -> Option<Value> {
    let mut p = pending(k);
    if !p.is_empty() {
        p.insert("zone".into(), json!(zone));
        return Some(Value::Object(p));
    }
    let c = check(k);
    let sent = k
        .get(FILE, SENT_ZONE)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    (c.on && !zone.is_empty() && c.zone != zone && sent != zone).then(|| json!({ "zone": zone }))
}

/// The `PUT` reached the server (or was refused: the next `GET` says what's kept).
pub fn put_done(k: &mut Kept, zone: &str) {
    k.set(FILE, PENDING, json!({}));
    k.set(FILE, SENT_ZONE, json!(zone));
}

/// The body that answers today's check (`POST` [`path::OK`]).
pub fn ok_body(zone: &str) -> Value {
    json!({ "zone": zone })
}

/// Today's check was answered here (the server said so).
pub fn answered(k: &mut Kept) {
    let mut v = k.get(FILE, STATE).unwrap_or_else(|| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("answeredToday".into(), json!(true));
        k.set(FILE, STATE, v);
    }
}

/// Whether opening Talk (unlocked, in front) should answer today's check: it's on, using the phone counts, and it
/// isn't answered yet.
pub fn using_answers(k: &Kept) -> bool {
    let c = check(k);
    offered(k) && c.on && c.using && !c.answered_today
}

/// What a switch did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggled {
    /// Not one of the check's switches.
    NotMine,
    /// Kept, to be sent.
    Kept,
    /// Turning it on needs someone to tell first: nothing changed.
    PickFirst,
}

/// A switch on the check's rows.
pub fn toggled(k: &mut Kept, key: &str, on: bool) -> Toggled {
    let c = check(k);
    if key == ON_ROW {
        if on && c.tell.is_empty() {
            return Toggled::PickFirst;
        }
        pend(k, "on", json!(on));
        return Toggled::Kept;
    }
    if key == USING_ROW {
        pend(k, "usingAnswers", json!(on));
        return Toggled::Kept;
    }
    let Some(i) = TELL_ROWS.iter().position(|r| *r == key) else {
        return Toggled::NotMine;
    };
    let Some((id, _)) = c.people.get(i) else {
        return Toggled::NotMine;
    };
    let mut tell: Vec<String> = c.tell.iter().filter(|t| *t != id).cloned().collect();
    if on {
        tell.push(id.clone());
    }
    // nobody left to tell: the check goes off too (the server would have nobody to tell)
    if tell.is_empty() && c.on {
        pend(k, "on", json!(false));
    }
    pend(k, "tell", json!(tell));
    Toggled::Kept
}

/// The check-by time picked.
pub fn chosen(k: &mut Kept, key: &str, v: &SettingValue) -> bool {
    match (key, v) {
        (BY_ROW, SettingValue::Text(t)) if minutes(t).is_some() => {
            pend(k, "checkBy", json!(t));
            true
        }
        _ => false,
    }
}

/// The check's sections, for Settings › Ring a phone and I'm OK (once the server keeps the check).
pub fn sections(k: &Kept) -> Vec<Section> {
    if !offered(k) {
        return Vec::new();
    }
    let c = check(k);
    let label = |hhmm: &str| crate::ring::said_time(hhmm, false);
    let mut times: Vec<(SettingValue, String)> = (FIRST_MIN..=LAST_MIN)
        .step_by(30)
        .map(|m| {
            let t = format!("{:02}:{:02}", m / 60, m % 60);
            (SettingValue::Text(t.clone()), label(&t))
        })
        .collect();
    if !times
        .iter()
        .any(|(t, _)| *t == SettingValue::Text(c.check_by.clone()))
    {
        times.push((SettingValue::Text(c.check_by.clone()), label(&c.check_by)));
    }
    let mut out = vec![Section {
        label: Some(w("talk_okc_title")),
        rows: vec![
            Row::Note {
                text: w("talk_okc_desc"),
            },
            Row::Toggle {
                title: w("talk_okc_title"),
                info: None,
                key: ON_ROW,
                on: c.on,
                summary: Some(w("talk_okc_on_line")),
            },
            Row::Choice {
                title: w("talk_okc_by"),
                info: Some(w("talk_okc_by_info")),
                key: BY_ROW,
                options: times,
                chosen: SettingValue::Text(c.check_by.clone()),
            },
            Row::Toggle {
                title: w("talk_okc_using"),
                info: None,
                key: USING_ROW,
                on: c.using,
                summary: Some(w("talk_okc_using_line")),
            },
        ],
    }];
    let tell: Vec<Row> = if c.people.is_empty() {
        vec![Row::Note {
            text: w("talk_okc_nobody"),
        }]
    } else {
        c.people
            .iter()
            .zip(TELL_ROWS)
            .map(|((id, name), key)| Row::Toggle {
                title: name.clone(),
                info: None,
                key,
                on: c.tell.contains(id),
                summary: None,
            })
            .collect()
    };
    out.push(Section {
        label: Some(w("talk_okc_told")),
        rows: tell,
    });
    let mut last = Vec::new();
    if c.on {
        last.push(
            Row::Action {
                title: w("talk_okc_ok"),
                info: None,
                id: OK_ROW,
                value: c.answered_today.then(|| w("talk_okc_answered")),
                danger: false,
                icon: Some("check"),
            }
            .lined(&w("talk_okc_ok_line")),
        );
    }
    last.push(Row::Note {
        text: w("talk_okc_note"),
    });
    out.push(Section {
        label: None,
        rows: last,
    });
    out
}

/// Which of the day's two notices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nudge {
    /// 2 hours before the check-by time (or straight away, under 2 hours away).
    Prompt,
    /// 1 hour before, while it's still unanswered.
    Reminder,
}

/// One notice planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// Its reminder's id ([`KIND`], the notice and its day).
    pub id: String,
    /// When it shows (ms).
    pub at: i64,
    /// Which.
    pub nudge: Nudge,
}

fn planned(nudge: Nudge, day: i64, at: i64) -> Planned {
    let name = match nudge {
        Nudge::Prompt => "prompt",
        Nudge::Reminder => "remind",
    };
    Planned {
        id: format!("{KIND}{name}:{}", day / DAY_MS),
        at,
        nudge,
    }
}

/// The notices to plan now, for the phone's offset `offset_ms` (none while the check is off or the server doesn't
/// keep it): today's prompt and reminder while they're still to come and it isn't answered; the prompt straight away
/// when the check-by time is under 2 hours away and today's hasn't been planned yet; and tomorrow's two. A notice
/// whose time has passed isn't planned again (it showed, and stays until it's answered).
pub fn plan(k: &mut Kept, now: i64, offset_ms: i64) -> Vec<Planned> {
    let c = check(k);
    let by = minutes(&c.check_by).map(|m| i64::from(m) * MIN_MS);
    let Some(by) = by.filter(|_| offered(k) && c.on) else {
        k.set(FILE, PROMPTED, json!(0));
        return Vec::new();
    };
    let day = (now + offset_ms).div_euclid(DAY_MS) * DAY_MS - offset_ms;
    let prompt = |d: i64| d + (by - PROMPT_BEFORE_MIN * MIN_MS).max(0);
    let remind = |d: i64| d + (by - REMIND_BEFORE_MIN * MIN_MS).max(0);
    let mut out = Vec::new();
    if !c.answered_today && now < day + by {
        let prompted = k
            .get(FILE, PROMPTED)
            .and_then(|v| v.as_i64())
            .is_some_and(|d| d >= day);
        if now < prompt(day) {
            out.push(planned(Nudge::Prompt, day, prompt(day)));
        } else if !prompted {
            // under 2 hours away (just turned on): straight away
            out.push(planned(Nudge::Prompt, day, now + 1_000));
        }
        if now < remind(day) {
            out.push(planned(Nudge::Reminder, day, remind(day)));
        }
    }
    let next = day + DAY_MS;
    k.set(FILE, PROMPTED, json!(next));
    out.push(planned(Nudge::Prompt, next, prompt(next)));
    out.push(planned(Nudge::Reminder, next, remind(next)));
    out
}

/// Which notice a planned reminder's id is ([`Planned::id`]), or none for any other.
pub fn nudge_of(id: &str) -> Option<Nudge> {
    let rest = id.strip_prefix(KIND)?;
    if rest.starts_with("prompt:") {
        Some(Nudge::Prompt)
    } else if rest.starts_with("remind:") {
        Some(Nudge::Reminder)
    } else {
        None
    }
}

/// The id a due notice is shown under (its own kind, so planning again never takes it away).
pub const SHOWN: &str = "okshown:today";

/// How long a due notice waits for the server's word before it shows anyway (ms).
pub const ASK_FIRST_MS: u64 = 5_000;

/// A notice came due (planned quietly): it shows unless the server, asked just now, says today's check is already
/// answered (in the Plenty Connect app, or on another phone) or is off. No answer from the server (`None`: it can't be
/// reached in time) shows it: failing safe means reminding.
pub fn still_due(fresh: Option<&Value>) -> bool {
    match fresh {
        Some(v) => {
            let on = v.get("on").and_then(Value::as_bool).unwrap_or(false);
            let done = v
                .get("answeredToday")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            on && !done
        }
        None => true,
    }
}

/// A notice that came due at `at` while the phone was off, seen at `now` (it started again): it still shows while
/// that day's check-by time hasn't come (with the same ask of the server first), so a phone off overnight still asks
/// before the people chosen are told. After the check-by time it isn't shown late.
pub fn late_still_due(k: &Kept, at: i64, now: i64, offset_ms: i64) -> bool {
    let c = check(k);
    let Some(by) = minutes(&c.check_by).map(|m| i64::from(m) * MIN_MS) else {
        return false;
    };
    let day = (at + offset_ms).div_euclid(DAY_MS) * DAY_MS - offset_ms;
    offered(k) && c.on && now < day + by
}

/// A notice's words: the prompt ("Are you OK today?", "Tap I'm OK by 11:00 am. You'll unlock your phone first"),
/// or the reminder.
pub fn words(k: &Kept, nudge: Nudge) -> (String, String) {
    let by = crate::ring::said_time(&check(k).check_by, false);
    match nudge {
        Nudge::Prompt => (
            w("talk_okc_remind_title"),
            fill("talk_okc_remind_text", &[&by]),
        ),
        Nudge::Reminder => (
            w("talk_okc_again_title"),
            fill("talk_okc_again_text", &[&by]),
        ),
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    fn server() -> Value {
        json!({
            "on": false, "checkBy": "09:30", "tell": [], "usingAnswers": true,
            "zone": "Australia/Melbourne", "answeredToday": false,
            "people": [{"id": "sam", "name": "Sam"}, {"id": "alex", "name": "Alex"}]
        })
    }

    #[test]
    fn off_until_someone_is_told_and_every_change_carries_the_zone() {
        let (_d, mut k) = kept();
        assert!(
            sections(&k).is_empty(),
            "not shown before the server has it"
        );
        set_offered(&mut k, true);
        took(&mut k, &server());
        let c = check(&k);
        assert!(!c.on);
        assert_eq!(c.check_by, "09:30");
        assert_eq!(c.people.len(), 2);
        assert_eq!(put_body(&k, "Australia/Melbourne"), None);
        assert_eq!(toggled(&mut k, ON_ROW, true), Toggled::PickFirst);
        assert!(!check(&k).on);
        assert_eq!(toggled(&mut k, TELL_ROWS[0], true), Toggled::Kept);
        assert_eq!(toggled(&mut k, ON_ROW, true), Toggled::Kept);
        assert!(chosen(&mut k, BY_ROW, &SettingValue::Text("08:00".into())));
        assert!(!chosen(&mut k, BY_ROW, &SettingValue::Text("8am".into())));
        assert_eq!(
            toggled(&mut k, "talk_something_else", true),
            Toggled::NotMine
        );
        let c = check(&k);
        assert!(c.on);
        assert_eq!(c.tell, ["sam"]);
        assert_eq!(c.check_by, "08:00");
        let body = put_body(&k, "Europe/London").unwrap();
        assert_eq!(body["zone"], "Europe/London");
        assert_eq!(body["tell"], json!(["sam"]));
        assert_eq!(body["on"], true);
        assert_eq!(body["checkBy"], "08:00");
        // a fetch before the PUT went keeps what changed here on top
        took(&mut k, &server());
        assert!(check(&k).on);
        put_done(&mut k, "Europe/London");
        let mut on = server();
        on["on"] = json!(true);
        on["tell"] = json!([{"id": "sam", "name": "Sam"}]);
        took(&mut k, &on);
        assert_eq!(check(&k).tell, ["sam"]);
        // kept in Melbourne, the phone in London: the zone alone, once
        assert_eq!(put_body(&k, "Europe/London"), None, "sent already");
        assert_eq!(
            put_body(&k, "Asia/Tokyo"),
            Some(json!({"zone": "Asia/Tokyo"}))
        );
        // the last person untold turns it off too
        assert_eq!(toggled(&mut k, TELL_ROWS[0], false), Toggled::Kept);
        assert!(!check(&k).on);
        assert_eq!(
            ok_body("Australia/Perth"),
            json!({"zone": "Australia/Perth"})
        );
    }

    #[test]
    fn a_prompt_two_hours_before_and_a_reminder_one_hour_before() {
        let (_d, mut k) = kept();
        set_offered(&mut k, true);
        let mut on = server();
        on["on"] = json!(true);
        on["checkBy"] = json!("11:00");
        on["tell"] = json!([{"id": "sam", "name": "Sam"}]);
        took(&mut k, &on);
        assert!(using_answers(&k));
        // 1 Jan 2027 00:00 in Melbourne (+11): 31 Dec 13:00 UTC
        let midnight = 1_798_722_000_000;
        let off = 11 * 3_600_000;
        let hour = 3_600_000;
        let times = |p: &[Planned]| -> Vec<(Nudge, i64)> {
            p.iter().map(|x| (x.nudge, x.at - midnight)).collect()
        };
        // 9:00 and 10:00 today, and tomorrow's
        let p = plan(&mut k, midnight, off);
        assert_eq!(
            times(&p),
            [
                (Nudge::Prompt, 9 * hour),
                (Nudge::Reminder, 10 * hour),
                (Nudge::Prompt, 33 * hour),
                (Nudge::Reminder, 34 * hour)
            ]
        );
        assert!(p[0].id.starts_with(KIND) && p[0].id != p[2].id);
        // 9:30: the prompt showed already, so only the reminder is still to come
        let p = plan(&mut k, midnight + 9 * hour + hour / 2, off);
        assert_eq!(times(&p)[0], (Nudge::Reminder, 10 * hour));
        assert_eq!(p.len(), 3);
        // 10:30: neither again; 11:30: tomorrow's only
        assert_eq!(plan(&mut k, midnight + 10 * hour + hour / 2, off).len(), 2);
        assert_eq!(plan(&mut k, midnight + 11 * hour + hour / 2, off).len(), 2);
        // turned off, then on again at 10:15: the prompt straight away, no reminder (its time has passed)
        took(&mut k, &json!({"on": false}));
        assert!(plan(&mut k, midnight, off).is_empty());
        took(&mut k, &on);
        let at = midnight + 10 * hour + hour / 4;
        let p = plan(&mut k, at, off);
        assert_eq!(p[0].nudge, Nudge::Prompt);
        assert_eq!(p[0].at, at + 1_000);
        assert_eq!(p.len(), 3);
        // the next round doesn't prompt again
        assert_eq!(plan(&mut k, at + 60_000, off).len(), 2);
        // answered: tomorrow's only
        answered(&mut k);
        assert!(!using_answers(&k));
        assert_eq!(
            times(&plan(&mut k, midnight, off)),
            [(Nudge::Prompt, 33 * hour), (Nudge::Reminder, 34 * hour)]
        );
        let (title, text) = words(&k, Nudge::Prompt);
        assert_eq!(title, "Are you OK today?");
        assert!(text.contains("11:00 am"), "{text}");
        let (_, again) = words(&k, Nudge::Reminder);
        assert!(again.contains("11:00 am"), "{again}");
        let s = sections(&k);
        assert_eq!(s.len(), 3);
        assert_eq!(s[1].rows.len(), 2, "Sam and Alex");
        assert!(s[2]
            .rows
            .iter()
            .any(|r| matches!(r.base(), Row::Action { id: OK_ROW, .. })));
        took(&mut k, &json!({"on": false}));
        assert!(plan(&mut k, midnight, off).is_empty());
    }

    #[test]
    fn a_due_notice_asks_the_server_first_and_fails_safe() {
        assert_eq!(nudge_of("okcheck:prompt:20819"), Some(Nudge::Prompt));
        assert_eq!(nudge_of("okcheck:remind:20819"), Some(Nudge::Reminder));
        assert_eq!(nudge_of("okcheck:other"), None);
        assert_eq!(nudge_of(SHOWN), None);
        assert_eq!(nudge_of("checkin:0412"), None);
        assert!(still_due(None), "unreachable: remind anyway");
        assert!(still_due(Some(
            &json!({"on": true, "answeredToday": false})
        )));
        assert!(!still_due(Some(
            &json!({"on": true, "answeredToday": true})
        )));
        assert!(!still_due(Some(&json!({"on": false}))));
        let (_d, mut k) = kept();
        set_offered(&mut k, true);
        took(
            &mut k,
            &json!({"on": true, "checkBy": "11:00", "tell": ["sam"]}),
        );
        let p = plan(&mut k, 1_798_722_000_000, 11 * 3_600_000);
        assert!(p.iter().all(|x| nudge_of(&x.id) == Some(x.nudge)));
    }

    #[test]
    fn one_due_while_the_phone_was_off_shows_until_the_check_by_time() {
        let (_d, mut k) = kept();
        set_offered(&mut k, true);
        took(
            &mut k,
            &json!({"on": true, "checkBy": "11:00", "tell": ["sam"]}),
        );
        let midnight = 1_798_722_000_000;
        let off = 11 * 3_600_000;
        let hour = 3_600_000;
        // the 9:00 prompt came due while the phone was off; it starts at 10:40: shown (after the server's word)
        assert!(late_still_due(
            &k,
            midnight + 9 * hour,
            midnight + 10 * hour + 40 * 60_000,
            off
        ));
        // the 10:00 reminder, the phone on at 10:59: still shown
        assert!(late_still_due(
            &k,
            midnight + 10 * hour,
            midnight + 11 * hour - 60_000,
            off
        ));
        // the phone on at 11:20, after the check-by time: not shown late
        assert!(!late_still_due(
            &k,
            midnight + 9 * hour,
            midnight + 11 * hour + 20 * 60_000,
            off
        ));
        // yesterday's, the phone on this morning before 11:00: that day's time has long passed
        assert!(!late_still_due(
            &k,
            midnight - 15 * hour,
            midnight + 8 * hour,
            off
        ));
        // turned off meanwhile: never
        took(&mut k, &json!({"on": false}));
        assert!(!late_still_due(
            &k,
            midnight + 9 * hour,
            midnight + 10 * hour,
            off
        ));
    }

    #[test]
    fn times_as_the_person_set_them() {
        assert_eq!(minutes("09:30"), Some(570));
        assert_eq!(minutes("24:00"), None);
        assert_eq!(minutes("9:30"), None);
        assert_eq!(crate::ring::said_time("09:30", false), "9:30 am");
        assert_eq!(crate::ring::said_time("00:15", false), "12:15 am");
        assert_eq!(crate::ring::said_time("13:05", true), "13:05");
        assert_eq!(
            crate::ring::missed_words("Sam", "10:00", false),
            "Sam hasn't answered their I'm OK check by 10:00 am"
        );
    }
}
