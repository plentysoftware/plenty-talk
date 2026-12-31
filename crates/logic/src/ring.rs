//! TALK-03, Ring a phone and I'm OK (0.25.4; the plan 1.0.0 of 30 December 2026, with Plenty Connect 0.36.1's side as
//! built). Someone in the household makes another person's phone ring loudly to find it or reach them, or asks "Are
//! you OK?" for a one-tap answer. The rules, from the decision:
//!
//! - Ring a phone is off until the phone's owner allows it: nobody may ring it to start, the owner chooses who may
//!   (any role), sees every ring (who and when, kept 30 days on this phone), and can turn it off at any time.
//! - I'm OK is answered only with the phone unlocked and Talk in front; a report is only "answered" or "not
//!   answered", never when the phone was last unlocked.
//!
//! The messages travel through Plenty Connect 0.36.1 (`household-messages` in hello's features): the server sets each
//! message's id, sender and time, keeps the allow list too (so both sides refuse a ring from someone not on it) and
//! limits rings to 3 in 10 minutes and questions to 1 an hour from one person to another. The household's ids and
//! names come from `GET /api/v1/mine/household-messages`. Until hello lists the feature ([`offered`]), none of this
//! is shown. Everything here is kept in its own file of the app's kept state ([`FILE`]).

use serde_json::{json, Value};

use crate::kept::Kept;
use crate::{fill, w};

/// The feature Plenty Connect's hello lists when it carries household messages (0.36.1).
pub const FEATURE: &str = "household-messages";

/// The kept file for all of it, apart from the rest of the settings.
pub const FILE: &str = "Household";

/// Plenty Connect's paths.
pub mod path {
    /// Your choices and the household: `GET` and `PUT`.
    pub const MINE: &str = "/api/v1/mine/household-messages";
    /// Send one (`POST`), or fetch what waits for this phone (`GET`, which makes it a phone that listens).
    pub const MESSAGES: &str = "/api/v1/household-messages";
    /// The fetch, saying what this phone understands (Plenty Connect 0.36.4): a ring from one of the person's own
    /// phones and "hasn't answered their I'm OK check"; [`fetch`] adds `ok-check` while Talk can show the daily
    /// check's notices.
    pub const FETCH: &str = "/api/v1/household-messages?can=ring-self,ok-missed";

    /// The fetch for every round. With `ok_check` (Talk's notifications and exact alarms are on, Plenty Connect
    /// 0.36.6) it says `ok-check` too, and the Plenty Connect app on the same phone leaves the daily check's prompts
    /// to Talk. Without it, Connect reads Talk as not asking, and asks itself, so someone always does.
    pub fn fetch(ok_check: bool) -> String {
        if ok_check {
            format!("{FETCH},ok-check")
        } else {
            FETCH.to_string()
        }
    }
    /// This phone has them (`POST { ids }`).
    pub const ACK: &str = "/api/v1/household-messages/ack";
    /// The live channel, which answers at once with `messages` for a phone that listens.
    pub const LIVE: &str = "/api/v1/live";
}

const OFFERED: &str = "offered";
const ME: &str = "me";
const PEOPLE: &str = "people";
const RING: &str = "ring";
const OK_ASKS: &str = "ok_asks";
const DIRTY: &str = "dirty";
const RING_LOG: &str = "ring_log";
const ASKS: &str = "asks";
const ASKED: &str = "asked";
const RANG: &str = "rang";
const SEEN: &str = "seen";
const HELLO_AT: &str = "hello_at";

/// How long the ring list keeps a ring.
pub const LOG_DAYS: i64 = 30;

/// How long a ring rings, in seconds.
pub const RING_SECS: u64 = 30;

/// After this long without an answer, the asker sees "hasn't answered" (ms).
pub const NOT_ANSWERED_MS: i64 = 3_600_000;

/// How long a question can be answered, as the server keeps it (ms).
pub const ASK_FOR_MS: i64 = 86_400_000;

/// The most people the settings show (the server's ring list takes up to 20).
pub const MOST_PEOPLE: usize = 20;

/// How often a joined phone that hasn't heard of household messages asks the server again (its hello): a server
/// updated after the phone joined is found within this, not only at the next opening round.
pub const HELLO_EVERY_MS: i64 = 6 * 3_600_000;

/// The message ids kept so one isn't taken twice (the live channel and the fetch can both offer it).
const SEEN_MOST: usize = 200;

/// The switch for each person on Who can ring this phone, in the order of [`people`].
pub const RING_ROWS: [&str; MOST_PEOPLE] = [
    "talk_hm_ring_0",
    "talk_hm_ring_1",
    "talk_hm_ring_2",
    "talk_hm_ring_3",
    "talk_hm_ring_4",
    "talk_hm_ring_5",
    "talk_hm_ring_6",
    "talk_hm_ring_7",
    "talk_hm_ring_8",
    "talk_hm_ring_9",
    "talk_hm_ring_10",
    "talk_hm_ring_11",
    "talk_hm_ring_12",
    "talk_hm_ring_13",
    "talk_hm_ring_14",
    "talk_hm_ring_15",
    "talk_hm_ring_16",
    "talk_hm_ring_17",
    "talk_hm_ring_18",
    "talk_hm_ring_19",
];

/// Each person's row on the page (a tap offers Ring their phone and Ask if they're OK).
pub const PERSON_ROWS: [&str; MOST_PEOPLE] = [
    "talk_hm_person_0",
    "talk_hm_person_1",
    "talk_hm_person_2",
    "talk_hm_person_3",
    "talk_hm_person_4",
    "talk_hm_person_5",
    "talk_hm_person_6",
    "talk_hm_person_7",
    "talk_hm_person_8",
    "talk_hm_person_9",
    "talk_hm_person_10",
    "talk_hm_person_11",
    "talk_hm_person_12",
    "talk_hm_person_13",
    "talk_hm_person_14",
    "talk_hm_person_15",
    "talk_hm_person_16",
    "talk_hm_person_17",
    "talk_hm_person_18",
    "talk_hm_person_19",
];

/// Each question waiting for your answer, on the page.
pub const ASK_ROWS: [&str; MOST_PEOPLE] = [
    "talk_hm_ask_0",
    "talk_hm_ask_1",
    "talk_hm_ask_2",
    "talk_hm_ask_3",
    "talk_hm_ask_4",
    "talk_hm_ask_5",
    "talk_hm_ask_6",
    "talk_hm_ask_7",
    "talk_hm_ask_8",
    "talk_hm_ask_9",
    "talk_hm_ask_10",
    "talk_hm_ask_11",
    "talk_hm_ask_12",
    "talk_hm_ask_13",
    "talk_hm_ask_14",
    "talk_hm_ask_15",
    "talk_hm_ask_16",
    "talk_hm_ask_17",
    "talk_hm_ask_18",
    "talk_hm_ask_19",
];

/// The I'm OK questions switch.
pub const IM_OK_ROW: &str = "talk_hm_ok_asks";

/// The Settings page.
pub const PAGE: &str = "talk_household_messages";

/// The place a question's notification opens Talk at, with the question's id after it.
pub const OPEN_ASK: &str = "im_ok:";

/// Whether a server's hello lists household messages.
pub fn offered_by(hello: Option<&Value>) -> bool {
    hello
        .and_then(|h| h.get("features"))
        .and_then(Value::as_array)
        .is_some_and(|f| f.iter().any(|x| x == FEATURE))
}

/// Whether the server carries household messages, as last heard, so Ring a phone and I'm OK can be shown.
pub fn offered(k: &Kept) -> bool {
    k.get(FILE, OFFERED)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Whether it's time to ask the server again whether it carries household messages: not while they're offered, and
/// at most every [`HELLO_EVERY_MS`].
pub fn hello_due(k: &Kept, now: i64) -> bool {
    // never asked: due at once
    let last = k.get(FILE, HELLO_AT).and_then(|v| v.as_i64());
    !offered(k) && last.is_none_or(|at| now - at >= HELLO_EVERY_MS)
}

/// Keeps when the server was last asked (see [`hello_due`]).
pub fn hello_asked(k: &mut Kept, now: i64) {
    let _ = k.set(FILE, HELLO_AT, json!(now));
}

/// Keeps whether the server carries them (each round's hello); true when it changed.
pub fn set_offered(k: &mut Kept, on: bool) -> bool {
    if offered(k) == on {
        return false;
    }
    k.set(FILE, OFFERED, json!(on))
}

/// Someone else in the household, as Plenty Connect lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Their household id.
    pub id: String,
    /// Their name.
    pub name: String,
    /// Their role on the server.
    pub role: String,
    /// They let you ring their phone.
    pub can_ring: bool,
    /// They take I'm OK questions.
    pub can_ask: bool,
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect()
}

fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn person_of(v: &Value) -> Option<Person> {
    let id = text(v, "id");
    if id.is_empty() {
        return None;
    }
    Some(Person {
        name: text(v, "name"),
        role: text(v, "role"),
        can_ring: flag(v, "canRing"),
        can_ask: flag(v, "canAsk"),
        id,
    })
}

/// Everyone else in the household, as last fetched (at most [`MOST_PEOPLE`]).
pub fn people(k: &Kept) -> Vec<Person> {
    k.get(FILE, PEOPLE)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(person_of)
        .take(MOST_PEOPLE)
        .collect()
}

/// One of them by id.
pub fn person(k: &Kept, id: &str) -> Option<Person> {
    people(k).into_iter().find(|p| p.id == id)
}

/// This person's household id, as last fetched.
pub fn me(k: &Kept) -> String {
    k.get(FILE, ME)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn same_name(a: &str, b: &str) -> bool {
    !a.trim().is_empty() && a.trim().eq_ignore_ascii_case(b.trim())
}

/// The household person a contact is, by name: their name is the contact's whole name, or failing that its first
/// name, and only one person has it.
pub fn person_for(k: &Kept, whole: &str, first: &str) -> Option<Person> {
    let all = people(k);
    for name in [whole, first] {
        let mut found = all.iter().filter(|p| same_name(&p.name, name));
        if let (Some(p), None) = (found.next(), found.next()) {
            return Some(p.clone());
        }
    }
    None
}

/// The people who may ring this phone (none to start).
pub fn allowed(k: &Kept) -> Vec<String> {
    k.get(FILE, RING)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// Allows a person to ring this phone, or stops them; sent to the server at the next chance.
pub fn allow(k: &mut Kept, person: &str, on: bool) {
    let mut all = allowed(k);
    all.retain(|p| p != person);
    if on {
        all.push(person.to_string());
    }
    k.set(FILE, RING, json!(all));
    k.set(FILE, DIRTY, json!(true));
}

/// Stops everyone ringing this phone.
pub fn allow_nobody(k: &mut Kept) {
    k.set(FILE, RING, json!([]));
    k.set(FILE, DIRTY, json!(true));
}

/// Whether I'm OK questions are on (on until turned off).
pub fn im_ok_on(k: &Kept) -> bool {
    k.get(FILE, OK_ASKS)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Turns I'm OK questions on or off; sent to the server at the next chance.
pub fn set_im_ok(k: &mut Kept, on: bool) {
    k.set(FILE, OK_ASKS, json!(on));
    k.set(FILE, DIRTY, json!(true));
}

/// A switch on the page changed: true when it was one of these.
pub fn toggled(k: &mut Kept, key: &str, on: bool) -> bool {
    if key == IM_OK_ROW {
        set_im_ok(k, on);
        return true;
    }
    let Some(i) = RING_ROWS.iter().position(|r| *r == key) else {
        return false;
    };
    match people(k).get(i) {
        Some(p) => {
            allow(k, &p.id, on);
            true
        }
        None => false,
    }
}

/// What to send to the server (`PUT` [`path::MINE`]) when the choices changed here since it last had them.
pub fn put_body(k: &Kept) -> Option<Value> {
    let dirty = k.get(FILE, DIRTY).and_then(|v| v.as_bool()) == Some(true);
    dirty.then(|| json!({ "ring": allowed(k), "okAsks": im_ok_on(k) }))
}

/// The server has the choices.
pub fn put_done(k: &mut Kept) {
    k.set(FILE, DIRTY, json!(false));
}

/// The server's `GET` [`path::MINE`] taken in: the household, and the choices (unless changed here and not sent yet).
pub fn took_mine(k: &mut Kept, v: &Value, me: &str) {
    let people: Vec<Value> = v
        .get("people")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|p| person_of(p).is_some())
                .take(MOST_PEOPLE)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    k.set(FILE, PEOPLE, json!(people));
    if !me.is_empty() {
        k.set(FILE, ME, json!(me));
    }
    if put_body(k).is_some() {
        return;
    }
    if let Some(ring) = v.get("ring").and_then(Value::as_array) {
        let ids: Vec<String> = ring
            .iter()
            .map(|r| text(r, "id"))
            .filter(|id| !id.is_empty())
            .collect();
        k.set(FILE, RING, json!(ids));
    }
    if let Some(on) = v.get("okAsks").and_then(Value::as_bool) {
        k.set(FILE, OK_ASKS, json!(on));
    }
}

/// What kind of household message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Ring this phone.
    Ring,
    /// Are you OK?
    OkAsk,
    /// I'm OK: the answer to a question, and nothing else.
    OkAnswer,
    /// Someone hasn't answered their daily I'm OK check by its time (Plenty Connect 0.36.4, X13): to each person
    /// they chose to tell.
    OkMissed,
}

impl Kind {
    /// As Plenty Connect names it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Ring => "ring",
            Kind::OkAsk => "ok-ask",
            Kind::OkAnswer => "ok-answer",
            Kind::OkMissed => "ok-missed",
        }
    }

    fn of(name: &str) -> Option<Kind> {
        match name {
            "ring" => Some(Kind::Ring),
            "ok-ask" => Some(Kind::OkAsk),
            "ok-answer" => Some(Kind::OkAnswer),
            "ok-missed" => Some(Kind::OkMissed),
            _ => None,
        }
    }
}

/// One message that came, as the server set it: its id, sender and time are the server's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    /// The server's id (`hm_…`).
    pub id: String,
    /// What it is.
    pub kind: Kind,
    /// Who sent it (their household id).
    pub from: String,
    /// Their name.
    pub from_name: String,
    /// When it was sent (ms).
    pub at: i64,
    /// Until when it counts (ms).
    pub until: i64,
    /// The question an answer is for.
    pub re: Option<String>,
    /// A missed check's time, as the person set it ("09:00").
    pub by: Option<String>,
}

fn incoming_of(v: &Value) -> Option<Incoming> {
    let id = text(v, "id");
    let from = text(v, "from");
    let kind = Kind::of(v.get("kind").and_then(Value::as_str)?)?;
    if id.is_empty() || from.is_empty() {
        return None;
    }
    let re = Some(text(v, "re")).filter(|r| !r.is_empty());
    if kind == Kind::OkAnswer && re.is_none() {
        return None;
    }
    Some(Incoming {
        id,
        kind,
        from_name: text(v, "fromName"),
        at: v.get("at").and_then(Value::as_i64).unwrap_or(0),
        until: v.get("until").and_then(Value::as_i64).unwrap_or(0),
        from,
        re,
        by: Some(text(v, "by")).filter(|b| !b.is_empty()),
    })
}

/// The messages in a server's answer (the fetch, or the live channel's): anything odd is left out.
pub fn incoming(v: &Value) -> Vec<Incoming> {
    v.get("messages")
        .and_then(Value::as_array)
        .map(|a| a.iter().take(100).filter_map(incoming_of).collect())
        .unwrap_or_default()
}

/// The body that sends a ring or a question to a person (`POST` [`path::MESSAGES`]). The server sets the id, the
/// sender and the time.
pub fn send_body(kind: Kind, to: &str) -> Value {
    json!({ "kind": kind.name(), "to": to })
}

/// The body that acks messages (`POST` [`path::ACK`]).
pub fn ack_body(ids: &[String]) -> Value {
    json!({ "ids": ids })
}

/// The live channel's body: it needs one known collection, and only its messages are used here.
pub fn live_body(since: i64) -> Value {
    json!({ "since": since, "c": ["contacts"] })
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
///
/// A ring from this phone's own person (K10, Ring one of my phones, Plenty Connect 0.36.4: the server sends it only
/// to the one phone chosen) needs no allow list: it's the person's own phone.
pub fn ring_came(k: &mut Kept, from: &str, name: &str, in_call: bool, now: i64) -> RingDoes {
    let own = !from.is_empty() && from == me(k);
    if !own && !allowed(k).iter().any(|p| p == from) {
        return RingDoes::Refused;
    }
    let words = if own {
        w("talk_ring_rang_self")
    } else {
        fill("talk_ring_rang", &[name])
    };
    let who = if own {
        w("talk_ring_self_who")
    } else {
        name.to_string()
    };
    log_ring(k, &who, now);
    if in_call {
        RingDoes::HeldForCall
    } else {
        RingDoes::Ring(words)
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
    k.set(FILE, RING_LOG, json!(v));
}

/// The ring list, newest first: (who, when), the last [`LOG_DAYS`] days.
pub fn ring_log(k: &Kept, now: i64) -> Vec<(String, i64)> {
    let since = now - LOG_DAYS * 86_400_000;
    k.get(FILE, RING_LOG)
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

/// A question waiting for your answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The question's id, the server's.
    pub id: String,
    /// Who asks.
    pub from: String,
    /// Their name.
    pub name: String,
    /// Until when it can be answered (ms).
    pub until: i64,
}

/// The questions waiting for your answer, oldest first, while they can still be answered.
pub fn asks(k: &Kept, now: i64) -> Vec<Ask> {
    k.get(FILE, ASKS)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| {
            let a = Ask {
                id: text(x, "id"),
                from: text(x, "from"),
                name: text(x, "name"),
                until: x.get("until").and_then(Value::as_i64).unwrap_or(0),
            };
            (!a.id.is_empty() && a.until > now).then_some(a)
        })
        .take(MOST_PEOPLE)
        .collect()
}

fn ask_value(a: &Ask) -> Value {
    json!({ "id": a.id, "from": a.from, "name": a.name, "until": a.until })
}

fn keep_asks(k: &mut Kept, list: &[Ask]) {
    let v: Vec<Value> = list.iter().map(ask_value).collect();
    k.set(FILE, ASKS, json!(v));
}

/// A question taken off the waiting list (answered here, or gone from the server).
pub fn drop_ask(k: &mut Kept, id: &str, now: i64) {
    let mut list = asks(k, now);
    list.retain(|a| a.id != id);
    keep_asks(k, &list);
}

/// I'm OK, answered: only with the phone unlocked and Talk in front, while questions are on and the question still
/// waits. The body (`POST` [`path::MESSAGES`]) carries nothing but which question it answers: the server adds who and
/// when, and nothing about the phone goes with it.
pub fn answer(k: &Kept, ask: &str, unlocked_in_front: bool, now: i64) -> Option<Value> {
    let waiting = asks(k, now).iter().any(|a| a.id == ask);
    let body = json!({ "kind": Kind::OkAnswer.name(), "re": ask });
    (unlocked_in_front && im_ok_on(k) && waiting).then_some(body)
}

/// What came in asks of the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Does {
    /// Ring for [`RING_SECS`] with these words.
    Ring(String),
    /// Say that this question waits (its notification opens Talk to answer).
    Ask(Ask),
    /// Say that `name` answered your question: "Sam is OK (9:16 pm)".
    Answered {
        /// Who answered.
        name: String,
        /// When (ms).
        at: i64,
    },
    /// Say that `name` hasn't answered their I'm OK check by `by`, with Call and Text ([`missed_words`]).
    Missed {
        /// The message's id (one notice each).
        id: String,
        /// Who.
        name: String,
        /// Their check's time, as they set it ("09:00").
        by: String,
    },
}

/// A time of day as the person set it ("HH:MM") said as the phone says times (`clock24`: 24-hour): "9:00 am".
pub fn said_time(hhmm: &str, clock24: bool) -> String {
    hhmm.split_once(':')
        .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)))
        .filter(|(h, m)| *h < 24 && *m < 60)
        .map(|(h, m)| {
            if clock24 {
                format!("{h:02}:{m:02}")
            } else {
                let half = if h < 12 { "am" } else { "pm" };
                let h12 = if h % 12 == 0 { 12 } else { h % 12 };
                format!("{h12}:{m:02} {half}")
            }
        })
        .unwrap_or_else(|| hhmm.to_string())
}

/// "Sam hasn't answered their I'm OK check by 9:00 am".
pub fn missed_words(name: &str, by: &str, clock24: bool) -> String {
    let name = if name.trim().is_empty() {
        w("talk_hm_someone")
    } else {
        name.to_string()
    };
    fill("talk_ok_missed", &[&name, &said_time(by, clock24)])
}

fn seen(k: &Kept) -> Vec<String> {
    k.get(FILE, SEEN)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// The messages that came, taken in: what the phone does about each, and the ids to ack (every one that came, so
/// the server lets it go; one taken before isn't done twice).
pub fn take(k: &mut Kept, list: &[Incoming], in_call: bool, now: i64) -> (Vec<Does>, Vec<String>) {
    let mut done = seen(k);
    let mut does = Vec::new();
    let mut acks = Vec::new();
    for m in list {
        acks.push(m.id.clone());
        if done.contains(&m.id) {
            continue;
        }
        done.push(m.id.clone());
        let name = if m.from_name.is_empty() {
            person(k, &m.from).map(|p| p.name).unwrap_or_default()
        } else {
            m.from_name.clone()
        };
        match m.kind {
            Kind::Ring => {
                if let RingDoes::Ring(words) = ring_came(k, &m.from, &name, in_call, now) {
                    does.push(Does::Ring(words));
                }
            }
            Kind::OkAsk if im_ok_on(k) => {
                let until = if m.until > now {
                    m.until
                } else {
                    now + ASK_FOR_MS
                };
                let ask = Ask {
                    id: m.id.clone(),
                    from: m.from.clone(),
                    name,
                    until,
                };
                let mut waiting = asks(k, now);
                waiting.retain(|a| a.from != ask.from);
                waiting.push(ask.clone());
                keep_asks(k, &waiting);
                does.push(Does::Ask(ask));
            }
            Kind::OkAsk => {}
            Kind::OkAnswer => {
                let re = m.re.clone().unwrap_or_default();
                if answered(k, &re, m.at.max(1)) {
                    does.push(Does::Answered { name, at: m.at });
                }
            }
            Kind::OkMissed => does.push(Does::Missed {
                id: m.id.clone(),
                name,
                by: m.by.clone().unwrap_or_default(),
            }),
        }
    }
    let skip = done.len().saturating_sub(SEEN_MOST);
    k.set(FILE, SEEN, json!(done.get(skip..).unwrap_or_default()));
    (does, acks)
}

/// One thing you sent: a ring or a question, to whom and when, and a question's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// What it was.
    pub kind: Kind,
    /// The server's id for it.
    pub id: String,
    /// To whom (their household id).
    pub to: String,
    /// Their name.
    pub name: String,
    /// When (ms).
    pub at: i64,
    /// When a question was answered (ms).
    pub answered: Option<i64>,
}

fn sent_list(k: &Kept, key: &str, kind: Kind) -> Vec<Sent> {
    k.get(FILE, key)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| {
            let s = Sent {
                kind,
                id: text(x, "id"),
                to: text(x, "to"),
                name: text(x, "name"),
                at: x.get("at").and_then(Value::as_i64).unwrap_or(0),
                answered: x.get("answered").and_then(Value::as_i64),
            };
            (!s.to.is_empty()).then_some(s)
        })
        .collect()
}

fn sent_value(s: &Sent) -> Value {
    json!({ "id": s.id, "to": s.to, "name": s.name, "at": s.at, "answered": s.answered })
}

fn keep_sent(k: &mut Kept, key: &str, list: &[Sent]) {
    let v: Vec<Value> = list.iter().map(sent_value).collect();
    k.set(FILE, key, json!(v));
}

fn answered(k: &mut Kept, re: &str, at: i64) -> bool {
    let mut list = sent_list(k, ASKED, Kind::OkAsk);
    let Some(s) = list.iter_mut().find(|s| s.id == re) else {
        return false;
    };
    s.answered = Some(at);
    keep_sent(k, ASKED, &list);
    true
}

/// A ring or a question you sent, kept with the server's answer (`{ message: { id } }`): the newest one to each
/// person (a week of them at most).
pub fn sent(k: &mut Kept, kind: Kind, to: &str, name: &str, reply: &Value, now: i64) {
    let key = if kind == Kind::Ring { RANG } else { ASKED };
    let id = match reply.get("message") {
        Some(Value::String(s)) => s.clone(),
        Some(m) => text(m, "id"),
        None => String::new(),
    };
    let mut list = sent_list(k, key, kind);
    list.retain(|s| s.to != to && now - s.at < 7 * 86_400_000);
    list.push(Sent {
        kind,
        id,
        to: to.to_string(),
        name: name.to_string(),
        at: now,
        answered: None,
    });
    keep_sent(k, key, &list);
}

/// What you see of your newest ring or question to a person: "Rang Sam's phone at 9:14 pm", "Sam is OK (9:16 pm)",
/// "Sam hasn't answered" after an hour, or "Asked Sam". `when` says a moment.
pub fn person_line(k: &Kept, to: &str, now: i64, when: &dyn Fn(i64) -> String) -> Option<String> {
    let rang = sent_list(k, RANG, Kind::Ring)
        .into_iter()
        .find(|s| s.to == to);
    let asked = sent_list(k, ASKED, Kind::OkAsk)
        .into_iter()
        .find(|s| s.to == to);
    let newest = match (rang, asked) {
        (Some(r), Some(a)) => Some(if r.at > a.at { r } else { a }),
        (r, a) => r.or(a),
    }?;
    Some(match newest.kind {
        Kind::Ring => rang_line(&newest.name, &when(newest.at)),
        _ => asker_line(&newest.name, newest.at, newest.answered, now, when),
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

/// A refusal from the server in words: its own ("Sam hasn't let you ring their phone."), else ours.
pub fn refused_words(code: &str, message: &str) -> String {
    match code {
        "too-many" => w("talk_hm_too_many"),
        "ok-asks-off" => w("talk_hm_asks_off"),
        _ if !message.trim().is_empty() => message.trim().to_string(),
        _ => w("talk_hm_failed"),
    }
}

/// Settings › Ring a phone and I'm OK: questions waiting for you, your household (a tap rings or asks), who can ring
/// this phone, every ring of it, and the I'm OK switch.
pub fn page(k: &Kept, now: i64, when: &dyn Fn(i64) -> String) -> plenty_ui::settings::Page {
    use plenty_ui::settings::{Page, Row, Section};
    let all = people(k);
    let mut sections = Vec::new();
    let waiting: Vec<Row> = asks(k, now)
        .iter()
        .zip(ASK_ROWS)
        .map(|(a, id)| {
            // the line shows under the row (a row's info is only its ⓘ)
            Row::Action {
                title: fill("talk_ok_asks_you", &[&a.name]),
                info: None,
                id,
                value: None,
                danger: false,
                icon: Some("check"),
            }
            .lined(&w("talk_ok_tap_to_answer"))
        })
        .collect();
    if !waiting.is_empty() {
        sections.push(Section {
            label: Some(w("talk_ok_waiting")),
            rows: waiting,
        });
    }
    let mut household: Vec<Row> = all
        .iter()
        .zip(PERSON_ROWS)
        .map(|(p, id)| {
            let row = Row::Action {
                title: p.name.clone(),
                info: None,
                id,
                value: None,
                danger: false,
                icon: Some("person"),
            };
            // "Asked Sam", "Sam is OK (9:16 pm)", "Rang Sam's phone at 9:14 pm": under the name, in sight
            match person_line(k, &p.id, now, when) {
                Some(line) => row.lined(&line),
                None => row,
            }
        })
        .collect();
    if household.is_empty() {
        household.push(Row::Note {
            text: w("talk_hm_nobody_else"),
        });
    }
    sections.push(Section {
        label: Some(w("talk_hm_household")),
        rows: household,
    });
    let on = allowed(k);
    let mut ring: Vec<Row> = vec![Row::Note {
        text: w("talk_who_can_ring_note"),
    }];
    ring.extend(all.iter().zip(RING_ROWS).map(|(p, key)| Row::Toggle {
        title: p.name.clone(),
        info: None,
        key,
        on: on.contains(&p.id),
        summary: None,
    }));
    sections.push(Section {
        label: Some(w("talk_who_can_ring")),
        rows: ring,
    });
    let log = ring_log_lines(k, now, when)
        .into_iter()
        .map(|text| Row::Note { text })
        .collect();
    sections.push(Section {
        label: Some(w("talk_ring_list")),
        rows: log,
    });
    // the daily "I'm OK" check (X13, 0.25.7), once the server keeps it
    sections.extend(crate::ok_check::sections(k));
    sections.push(Section {
        label: None,
        rows: vec![Row::Toggle {
            title: w("talk_im_ok_questions"),
            info: Some(w("talk_im_ok_questions_info")),
            key: IM_OK_ROW,
            on: im_ok_on(k),
            summary: None,
        }],
    });
    Page {
        id: PAGE.into(),
        title: w("talk_household_messages"),
        description: String::new(),
        sections,
    }
}

/// The page's row on Talk's main Settings page, beside its own pages, once the server carries household messages.
pub fn add_to_main(page: &mut plenty_ui::settings::Page, talk: bool, k: &Kept) {
    use plenty_ui::settings::Row;
    if !talk || !offered(k) || page.id != plenty_ui::settings::ids::MAIN {
        return;
    }
    let tabs = crate::pages::ids::TABS;
    let own = page.sections.iter_mut().find(|s| {
        s.rows
            .iter()
            .any(|r| matches!(r, Row::Page { page, .. } if page == tabs))
    });
    if let Some(s) = own {
        s.rows.push(Row::Page {
            title: w("talk_household_messages"),
            icon: "family",
            page: PAGE.into(),
            summary: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    fn household(k: &mut Kept) {
        let mine = json!({
            "ring": [],
            "okAsks": true,
            "people": [
                {"id": "alex", "name": "Alex", "role": "adult", "canRing": true, "canAsk": true},
                {"id": "sam", "name": "Sam", "role": "child", "canRing": false, "canAsk": true}
            ]
        });
        took_mine(k, &mine, "me");
    }

    fn came(id: &str, kind: &str, from: &str, at: i64) -> Value {
        json!({"id": id, "kind": kind, "from": from, "fromName": "", "at": at, "until": at + 600_000})
    }

    fn one(m: Value) -> Vec<Incoming> {
        incoming(&json!({ "messages": [m] }))
    }

    #[test]
    fn a_ring_from_my_own_phone_and_a_missed_check() {
        let (_d, mut k) = kept();
        household(&mut k);
        assert!(path::fetch(true).ends_with("?can=ring-self,ok-missed,ok-check"));
        assert!(path::fetch(false).ends_with("?can=ring-self,ok-missed"));
        // from this phone's own person: no allow list needed, kept in the ring list, held over a call
        let (does, _) = take(
            &mut k,
            &one(came("hm_1", "ring", "me", 1_000)),
            false,
            1_000,
        );
        assert_eq!(
            does,
            [Does::Ring(
                "You rang this phone from another of your phones".into()
            )]
        );
        let (does, _) = take(&mut k, &one(came("hm_2", "ring", "me", 2_000)), true, 2_000);
        assert!(does.is_empty());
        assert_eq!(ring_log(&k, 2_000).len(), 2);
        // someone else still needs allowing
        let (does, _) = take(
            &mut k,
            &one(came("hm_3", "ring", "alex", 3_000)),
            false,
            3_000,
        );
        assert!(does.is_empty());
        let mut missed = came("hm_4", "ok-missed", "alex", 4_000);
        missed["by"] = json!("10:00");
        let list = one(missed);
        assert_eq!(list[0].by.as_deref(), Some("10:00"));
        let (does, acks) = take(&mut k, &list, false, 4_000);
        assert_eq!(acks, ["hm_4"]);
        assert_eq!(
            does,
            [Does::Missed {
                id: "hm_4".into(),
                name: "Alex".into(),
                by: "10:00".into()
            }]
        );
        assert_eq!(
            missed_words("", "18:30", false),
            "Someone in your household hasn't answered their I'm OK check by 6:30 pm"
        );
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
        let sent = put_body(&k);
        assert_eq!(sent, Some(json!({"ring": [], "okAsks": true})));
        put_done(&mut k);
        assert_eq!(put_body(&k), None);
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
    fn the_household_and_choices_come_from_the_server_and_changes_here_go_back() {
        let (_d, mut k) = kept();
        assert!(!offered(&k));
        assert!(!offered_by(Some(&json!({"features": ["live"]}))));
        assert!(offered_by(Some(&json!({"features": ["live", FEATURE]}))));
        assert!(set_offered(&mut k, true));
        assert!(!set_offered(&mut k, true));
        household(&mut k);
        assert_eq!(me(&k), "me");
        let names: Vec<String> = people(&k).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Alex", "Sam"]);
        assert!(person(&k, "alex").is_some_and(|p| p.can_ring));
        // Sam's switch is the second; the server hears it, and a fetch meanwhile doesn't undo it
        assert!(toggled(&mut k, RING_ROWS[1], true));
        assert!(!toggled(&mut k, RING_ROWS[5], true), "no one there");
        assert!(!toggled(&mut k, "talk_start_tab", true));
        household(&mut k);
        assert_eq!(allowed(&k), ["sam"]);
        assert!(toggled(&mut k, IM_OK_ROW, false));
        let body = put_body(&k).unwrap();
        assert_eq!(body, json!({"ring": ["sam"], "okAsks": false}));
        put_done(&mut k);
        let mine = json!({"ring": [{"id": "alex", "name": "Alex"}], "okAsks": true, "people": []});
        took_mine(&mut k, &mine, "me");
        assert_eq!(allowed(&k), ["alex"], "the server's, once ours was sent");
        assert!(im_ok_on(&k));
    }

    #[test]
    fn a_contact_is_a_household_person_only_by_one_clear_name() {
        let (_d, mut k) = kept();
        household(&mut k);
        let sam = person_for(&k, "Sam", "Sam").map(|p| p.id);
        assert_eq!(sam, Some("sam".into()));
        let by_first = person_for(&k, "Alex Smith", "alex").map(|p| p.id);
        assert_eq!(by_first, Some("alex".into()));
        assert_eq!(person_for(&k, "Kit Jones", "Kit"), None);
        assert_eq!(person_for(&k, "", ""), None);
    }

    #[test]
    fn messages_are_taken_once_acked_every_time_and_rings_only_from_those_allowed() {
        let (_d, mut k) = kept();
        household(&mut k);
        let v = json!({"messages": [
            came("hm_1", "ring", "sam", 1_000),
            came("hm_2", "ok-ask", "alex", 1_000),
            {"id": "hm_3", "kind": "wave", "from": "alex", "at": 1},
            {"id": "hm_4", "kind": "ok-answer", "from": "alex", "at": 1}
        ]});
        let list = incoming(&v);
        assert_eq!(list.len(), 2, "an unknown kind and an answer to nothing");
        let (does, acks) = take(&mut k, &list, false, 2_000);
        assert_eq!(acks, ["hm_1", "hm_2"]);
        // Sam isn't allowed: nothing rings, nothing is kept
        assert!(ring_log(&k, 2_000).is_empty());
        assert_eq!(does.len(), 1);
        assert!(matches!(&does[0], Does::Ask(a) if a.name == "Alex" && a.id == "hm_2"));
        assert_eq!(asks(&k, 2_000).len(), 1);
        // offered again (the live channel, then the fetch): acked again, done once
        let (again, acks) = take(&mut k, &list, false, 3_000);
        assert!(again.is_empty());
        assert_eq!(acks.len(), 2);
        allow(&mut k, "sam", true);
        let (does, _) = take(
            &mut k,
            &one(came("hm_5", "ring", "sam", 4_000)),
            false,
            4_000,
        );
        assert_eq!(does, [Does::Ring("Sam rang your phone".into())]);
        let (does, _) = take(
            &mut k,
            &one(came("hm_6", "ring", "sam", 5_000)),
            true,
            5_000,
        );
        assert!(does.is_empty(), "never over a call");
        assert_eq!(ring_log(&k, 5_000).len(), 2);
        // questions turned off: one that still comes isn't kept
        set_im_ok(&mut k, false);
        let (does, _) = take(
            &mut k,
            &one(came("hm_7", "ok-ask", "sam", 6_000)),
            false,
            6_000,
        );
        assert!(does.is_empty());
    }

    #[test]
    fn im_ok_is_sent_only_from_an_unlocked_open_app() {
        let (_d, mut k) = kept();
        household(&mut k);
        let _ = take(
            &mut k,
            &one(came("hm_q", "ok-ask", "sam", 1_000)),
            false,
            1_000,
        );
        let locked = answer(&k, "hm_q", false, 2_000);
        assert!(locked.is_none(), "locked or not in front");
        assert!(
            answer(&k, "hm_x", true, 2_000).is_none(),
            "no such question"
        );
        let body = answer(&k, "hm_q", true, 2_000).unwrap();
        assert_eq!(body, json!({"kind": "ok-answer", "re": "hm_q"}));
        let late = answer(&k, "hm_q", true, 1_000 + ASK_FOR_MS + 600_001);
        assert!(late.is_none(), "too late");
        set_im_ok(&mut k, false);
        assert!(answer(&k, "hm_q", true, 2_000).is_none(), "turned off");
        drop_ask(&mut k, "hm_q", 2_000);
        assert!(asks(&k, 2_000).is_empty());
        let ring = send_body(Kind::Ring, "sam");
        assert_eq!(ring, json!({"kind": "ring", "to": "sam"}));
        assert_eq!(ack_body(&["hm_1".into()]), json!({"ids": ["hm_1"]}));
        assert_eq!(live_body(7), json!({"since": 7, "c": ["contacts"]}));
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
        // what was sent, and its answer coming back
        let (_d, mut k) = kept();
        household(&mut k);
        let reply = json!({"ok": true, "message": {"id": "hm_a", "kind": "ok-ask"}, "phones": 1});
        sent(&mut k, Kind::OkAsk, "sam", "Sam", &reply, 1_000);
        assert_eq!(person_line(&k, "sam", 2_000, &when).unwrap(), "Asked Sam");
        let back = json!({"id": "hm_b", "kind": "ok-answer", "from": "sam", "fromName": "Sam", "at": 3_000, "re": "hm_a"});
        let (does, _) = take(&mut k, &one(back), false, 3_000);
        let answered = Does::Answered {
            name: "Sam".into(),
            at: 3_000,
        };
        assert_eq!(does, [answered]);
        let line = person_line(&k, "sam", 4_000, &when).unwrap();
        assert_eq!(line, "Sam is OK (9:16 pm)");
        sent(
            &mut k,
            Kind::Ring,
            "sam",
            "Sam",
            &json!({"ok": true}),
            5_000,
        );
        let rang = person_line(&k, "sam", 6_000, &when).unwrap();
        assert_eq!(rang, "Rang Sam's phone at 9:16 pm");
        assert_eq!(person_line(&k, "alex", 6_000, &when), None);
        let refused = refused_words("ring-not-allowed", "Sam hasn't let you ring their phone.");
        assert_eq!(refused, "Sam hasn't let you ring their phone.");
        assert_eq!(refused_words("too-many", ""), w("talk_hm_too_many"));
    }

    #[test]
    fn the_page_shows_the_household_the_switches_and_the_ring_list() {
        let (_d, mut k) = kept();
        household(&mut k);
        let p = page(&k, 1_000, &|_| String::new());
        assert_eq!(p.id, PAGE);
        assert_eq!(p.sections.len(), 4, "no questions waiting");
        let tabs = plenty_ui::settings::Row::Page {
            title: String::new(),
            icon: "home",
            page: crate::pages::ids::TABS.into(),
            summary: None,
        };
        let mut main = plenty_ui::settings::Page {
            id: plenty_ui::settings::ids::MAIN.into(),
            title: String::new(),
            description: String::new(),
            sections: vec![plenty_ui::settings::Section {
                label: None,
                rows: vec![tabs],
            }],
        };
        add_to_main(&mut main, true, &k);
        assert_eq!(
            main.sections[0].rows.len(),
            1,
            "nothing until hello lists it"
        );
        set_offered(&mut k, true);
        add_to_main(&mut main, false, &k);
        assert_eq!(main.sections[0].rows.len(), 1, "Talk only");
        add_to_main(&mut main, true, &k);
        assert_eq!(main.sections[0].rows.len(), 2);
        // what you sent shows as a line under the person, in sight (a row's info is only its ⓘ; the 6a, 30 Dec)
        let reply = json!({"ok": true, "message": {"id": "hm_z"}});
        sent(&mut k, Kind::OkAsk, "sam", "Sam", &reply, 2_000);
        let p = page(&k, 3_000, &|_| String::new());
        let lines: Vec<String> = p
            .sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .filter_map(|r| match r {
                plenty_ui::settings::Row::Lined { line, .. } => Some(line.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(lines, ["Asked Sam"]);
    }

    #[test]
    fn the_server_is_asked_again_at_most_every_six_hours_until_it_offers_them() {
        let (_d, mut k) = kept();
        assert!(hello_due(&k, 1_000), "never asked");
        hello_asked(&mut k, 1_000);
        assert!(!hello_due(&k, 1_000 + HELLO_EVERY_MS - 1));
        assert!(hello_due(&k, 1_000 + HELLO_EVERY_MS));
        set_offered(&mut k, true);
        assert!(
            !hello_due(&k, 1_000 + 10 * HELLO_EVERY_MS),
            "not once they're offered"
        );
    }
}
