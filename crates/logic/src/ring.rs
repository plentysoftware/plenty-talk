//! TALK-03, Ring a phone and I'm OK (0.25.4, the Talk parts; the plan 1.0.0 of 30 December 2026). Someone in the
//! household makes another person's phone ring loudly to find it or reach them, or asks "Are you OK?" for a one-tap
//! answer. The rules, from the decision:
//!
//! - Ring a phone is off until the phone's owner allows it: nobody may ring it to start, the owner chooses who may,
//!   sees every ring (who and when, kept 30 days), and can turn it off at any time.
//! - I'm OK is answered only with the phone unlocked and Talk in front; a report is only "answered" or "not
//!   answered", never when the phone was last unlocked.
//!
//! The messages travel through Plenty Connect 0.36.1 (the ring, the question and the answer, to every device of the
//! person; the server keeps the allow list too and limits rings to 3 in 10 minutes and questions to 1 an hour from
//! each person). Until the server says it carries them ([`offered`]), none of this is shown.

use serde_json::{json, Value};
use talk::settings::MAIN;

use crate::kept::Kept;
use crate::{fill, w};

/// The server's hello lists this when it carries household messages (Plenty Connect 0.36.1).
pub const SERVER_KIND: &str = "household-messages";

/// Who may ring this phone: the household people's ids (none to start).
pub const WHO_CAN_RING: &str = "talk_who_can_ring";

/// Every ring of this phone (who, when), kept [`LOG_DAYS`] days.
pub const RING_LOG: &str = "talk_ring_log";

/// I'm OK questions (on until turned off).
pub const IM_OK: &str = "talk_im_ok_questions";

/// How long the ring list keeps a ring.
pub const LOG_DAYS: i64 = 30;

/// How long a ring rings, in seconds.
pub const RING_SECS: u32 = 30;

/// After this long without an answer, the asker sees "hasn't answered" (ms).
pub const NOT_ANSWERED_MS: i64 = 3_600_000;

/// Whether the server carries household messages, so Ring a phone and I'm OK can be shown.
pub fn offered(hello: Option<&Value>) -> bool {
    crate::sync::server_has(hello, SERVER_KIND)
}

/// The people who may ring this phone.
pub fn allowed(k: &Kept) -> Vec<String> {
    k.get(MAIN, WHO_CAN_RING)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// Allows a person to ring this phone, or stops them.
pub fn allow(k: &mut Kept, person: &str, on: bool) {
    let mut all = allowed(k);
    all.retain(|p| p != person);
    if on {
        all.push(person.to_string());
    }
    k.set(MAIN, WHO_CAN_RING, json!(all));
}

/// Stops everyone ringing this phone (Who can ring this phone › Nobody).
pub fn allow_nobody(k: &mut Kept) {
    k.set(MAIN, WHO_CAN_RING, json!([]));
}

/// Whether I'm OK questions are on.
pub fn im_ok_on(k: &Kept) -> bool {
    k.get(MAIN, IM_OK).and_then(|v| v.as_bool()).unwrap_or(true)
}

/// A message between household phones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// Ring this phone.
    Ring {
        /// Who rang (their household id).
        from: String,
        /// When (ms).
        at: i64,
    },
    /// Are you OK?
    OkAsk {
        /// Who asks.
        from: String,
        /// The question's id, for its answer.
        id: String,
        /// When (ms).
        at: i64,
    },
    /// I'm OK: the answer to a question, and nothing else.
    OkAnswer {
        /// Who answers.
        from: String,
        /// The question's id.
        id: String,
        /// When (ms).
        at: i64,
    },
}

impl Message {
    /// As Plenty Connect carries it: `{"kind": "ring" | "ok-ask" | "ok-answer", "from", "id", "at"}`.
    pub fn to_json(&self) -> Value {
        match self {
            Message::Ring { from, at } => json!({ "kind": "ring", "from": from, "at": at }),
            Message::OkAsk { from, id, at } => {
                json!({ "kind": "ok-ask", "from": from, "id": id, "at": at })
            }
            Message::OkAnswer { from, id, at } => {
                json!({ "kind": "ok-answer", "from": from, "id": id, "at": at })
            }
        }
    }

    /// One read from Plenty Connect; None for anything else (a kind it doesn't know, no sender).
    pub fn from_json(v: &Value) -> Option<Message> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let from = s("from").filter(|f| !f.is_empty())?;
        let at = v.get("at").and_then(Value::as_i64)?;
        match v.get("kind").and_then(Value::as_str)? {
            "ring" => Some(Message::Ring { from, at }),
            "ok-ask" => Some(Message::OkAsk {
                from,
                id: s("id")?,
                at,
            }),
            "ok-answer" => Some(Message::OkAnswer {
                from,
                id: s("id")?,
                at,
            }),
            _ => None,
        }
    }
}

/// What this phone does with a ring that came in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RingDoes {
    /// Ring for [`RING_SECS`] with these words ("Alex rang your phone").
    Ring(String),
    /// Not now: a call is on (an emergency call always wins). It's in the ring list.
    HeldForCall,
    /// Refused: the owner hasn't allowed this person. Nothing rings and nothing is kept.
    Refused,
}

/// A ring from `from` (called `name`): refused unless the owner allowed them; held off while a call is on; kept in
/// the ring list when allowed.
pub fn ring_came(k: &mut Kept, from: &str, name: &str, in_call: bool, now: i64) -> RingDoes {
    if !allowed(k).iter().any(|p| p == from) {
        return RingDoes::Refused;
    }
    log_ring(k, name, now);
    if in_call {
        RingDoes::HeldForCall
    } else {
        RingDoes::Ring(fill("talk_ring_rang", &[name]))
    }
}

/// Keeps a ring in the ring list (who and when), dropping those older than [`LOG_DAYS`].
pub fn log_ring(k: &mut Kept, name: &str, at: i64) {
    let mut log = ring_log(k, at);
    log.insert(0, (name.to_string(), at));
    let v: Vec<Value> = log
        .iter()
        .map(|(who, at)| json!({ "who": who, "at": at }))
        .collect();
    k.set(MAIN, RING_LOG, json!(v));
}

/// The ring list, newest first: (who, when), the last [`LOG_DAYS`] days.
pub fn ring_log(k: &Kept, now: i64) -> Vec<(String, i64)> {
    let since = now - LOG_DAYS * 86_400_000;
    k.get(MAIN, RING_LOG)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| {
            let who = x.get("who").and_then(Value::as_str)?;
            let at = x.get("at").and_then(Value::as_i64)?;
            (at > since).then(|| (who.to_string(), at))
        })
        .collect()
}

/// I'm OK, answered: only with the phone unlocked and Talk in front, and only while questions are on. The answer
/// carries who and the question, and nothing about the phone.
pub fn answer(
    k: &Kept,
    me: &str,
    ask: &Message,
    unlocked: bool,
    in_front: bool,
    now: i64,
) -> Option<Message> {
    let Message::OkAsk { id, .. } = ask else {
        return None;
    };
    (unlocked && in_front && im_ok_on(k)).then(|| Message::OkAnswer {
        from: me.to_string(),
        id: id.clone(),
        at: now,
    })
}

/// What the asker sees of a question to `name` asked at `asked`: "Sam is OK (9:16 pm)", or after an hour without
/// an answer "Sam hasn't answered", or before that "Asked Sam". `when` says a moment. Never when their phone was
/// last unlocked: an answer is all there is.
pub fn asker_line(
    name: &str,
    asked: i64,
    answered: Option<i64>,
    now: i64,
    when: &dyn Fn(i64) -> String,
) -> String {
    match answered {
        Some(at) => fill("talk_ok_answered", &[name, &when(at)]),
        None if now - asked >= NOT_ANSWERED_MS => fill("talk_ok_not_answered", &[name]),
        None => fill("talk_ok_asked", &[name]),
    }
}

/// What the person who rang sees: "Rang Sam's phone at 9:14 pm". Nothing more.
pub fn rang_line(name: &str, at: &str) -> String {
    fill("talk_ring_sent", &[name, at])
}

/// The ring list's lines for Settings ("Alex · Today 9:14 pm"), or that there's been none.
pub fn ring_log_lines(k: &Kept, now: i64, when: &dyn Fn(i64) -> String) -> Vec<String> {
    let log = ring_log(k, now);
    if log.is_empty() {
        return vec![w("talk_ring_log_none")];
    }
    log.iter()
        .map(|(who, at)| format!("{who} · {}", when(*at)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    #[test]
    fn a_ring_is_refused_until_the_owner_allows_it_and_stops_when_they_turn_it_off() {
        let (_d, mut k) = kept();
        assert!(allowed(&k).is_empty(), "nobody to start");
        assert_eq!(
            ring_came(&mut k, "alex", "Alex", false, 1_000),
            RingDoes::Refused
        );
        assert!(ring_log(&k, 1_000).is_empty(), "a refused ring isn't kept");
        allow(&mut k, "alex", true);
        let rang = ring_came(&mut k, "alex", "Alex", false, 2_000);
        assert_eq!(rang, RingDoes::Ring("Alex rang your phone".into()));
        assert_eq!(
            ring_came(&mut k, "sam", "Sam", false, 3_000),
            RingDoes::Refused
        );
        // never over a call, but still in the list
        let held = ring_came(&mut k, "alex", "Alex", true, 4_000);
        assert_eq!(held, RingDoes::HeldForCall);
        allow(&mut k, "alex", false);
        assert_eq!(
            ring_came(&mut k, "alex", "Alex", false, 5_000),
            RingDoes::Refused
        );
        allow(&mut k, "sam", true);
        allow_nobody(&mut k);
        assert!(allowed(&k).is_empty());
    }

    #[test]
    fn the_ring_list_keeps_who_and_when_for_30_days() {
        let (_d, mut k) = kept();
        allow(&mut k, "alex", true);
        let day = 86_400_000;
        let _ = ring_came(&mut k, "alex", "Alex", false, day);
        let _ = ring_came(&mut k, "alex", "Alex", false, 2 * day);
        let alex = |at: i64| ("Alex".to_string(), at);
        assert_eq!(ring_log(&k, 2 * day), [alex(2 * day), alex(day)]);
        assert_eq!(ring_log(&k, 31 * day + 1), [alex(2 * day)]);
        let lines = ring_log_lines(&k, 2 * day, &|_| "Today 9:14 pm".to_string());
        assert_eq!(lines[0], "Alex · Today 9:14 pm");
        let none = ring_log_lines(&k, 40 * day, &|_| String::new());
        assert_eq!(none, ["No one has rung this phone"]);
    }

    #[test]
    fn im_ok_is_sent_only_from_an_unlocked_open_app() {
        let (_d, mut k) = kept();
        let ask = Message::OkAsk {
            from: "sam".into(),
            id: "q1".into(),
            at: 1_000,
        };
        assert!(
            answer(&k, "me", &ask, false, true, 2_000).is_none(),
            "locked"
        );
        assert!(
            answer(&k, "me", &ask, true, false, 2_000).is_none(),
            "not in front"
        );
        let ok = answer(&k, "me", &ask, true, true, 2_000).unwrap();
        let sent = ok.to_json();
        assert_eq!(
            sent,
            json!({"kind": "ok-answer", "from": "me", "id": "q1", "at": 2000})
        );
        assert_eq!(Message::from_json(&sent), Some(ok));
        let ring = Message::Ring {
            from: "me".into(),
            at: 5,
        };
        assert!(
            answer(&k, "me", &ring, true, true, 2_000).is_none(),
            "only a question"
        );
        k.set(MAIN, IM_OK, json!(false));
        assert!(
            answer(&k, "me", &ask, true, true, 2_000).is_none(),
            "turned off"
        );
        assert!(
            Message::from_json(&json!({"kind": "ring", "at": 1})).is_none(),
            "no sender"
        );
        assert!(Message::from_json(&json!({"kind": "wave", "from": "a", "at": 1})).is_none());
    }

    #[test]
    fn not_answered_says_nothing_of_when_the_phone_was_unlocked() {
        let when = |_: i64| "9:16 pm".to_string();
        let asked = 1_000;
        assert_eq!(
            asker_line("Sam", asked, None, asked + 60_000, &when),
            "Asked Sam"
        );
        let late = asker_line("Sam", asked, None, asked + NOT_ANSWERED_MS, &when);
        assert_eq!(late, "Sam hasn't answered");
        assert!(!late.chars().any(|c| c.is_ascii_digit()), "no time in it");
        let ok = asker_line("Sam", asked, Some(asked + 5), asked + 10, &when);
        assert_eq!(ok, "Sam is OK (9:16 pm)");
        assert_eq!(rang_line("Sam", "9:14 pm"), "Rang Sam's phone at 9:14 pm");
        assert!(!offered(None));
        assert!(offered(Some(
            &json!({"collections": ["contacts", SERVER_KIND]})
        )));
    }
}
