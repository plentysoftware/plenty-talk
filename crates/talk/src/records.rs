//! Plenty Connect's records for the four apps, exactly as 0.20.4 sends them (`TalkSync.contact`, `calls`, `texts`,
//! `TalkRecords`) and reads them back (`TalkRestore`). Collections: `contacts` (contacts, and contact groups as
//! `{"kind": "group"}` records), `calls`, `messages`. The one new field is a contact's `colour` (`"#RRGGBB"` or
//! `null`), which the Kotlin apps and the server leave alone.

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::numbers;

/// The collection of contacts and contact groups.
pub const CONTACTS: &str = "contacts";
/// The collection of calls.
pub const CALLS: &str = "calls";
/// The collection of texts.
pub const MESSAGES: &str = "messages";

/// Android's kinds of phone number (`ContactsContract.CommonDataKinds.Phone.TYPE_*`).
pub mod phone_type {
    /// Your own label.
    pub const CUSTOM: i64 = 0;
    /// Home.
    pub const HOME: i64 = 1;
    /// Mobile.
    pub const MOBILE: i64 = 2;
    /// Work.
    pub const WORK: i64 = 3;
    /// Work fax.
    pub const FAX_WORK: i64 = 4;
    /// Home fax.
    pub const FAX_HOME: i64 = 5;
    /// Pager.
    pub const PAGER: i64 = 6;
    /// Other.
    pub const OTHER: i64 = 7;
    /// Main.
    pub const MAIN: i64 = 12;
    /// Work mobile.
    pub const WORK_MOBILE: i64 = 17;
}

/// Android's kinds of call (`CallLog.Calls.*_TYPE`).
pub mod call_type {
    /// Incoming.
    pub const INCOMING: i64 = 1;
    /// Outgoing.
    pub const OUTGOING: i64 = 2;
    /// Missed.
    pub const MISSED: i64 = 3;
    /// Voicemail.
    pub const VOICEMAIL: i64 = 4;
    /// Rejected.
    pub const REJECTED: i64 = 5;
    /// Blocked.
    pub const BLOCKED: i64 = 6;
    /// Answered on another device.
    pub const ANSWERED_EXTERNALLY: i64 = 7;
}

/// Android's kinds of contact date (`Event.TYPE_*`).
pub mod event_type {
    /// Anniversary.
    pub const ANNIVERSARY: i64 = 1;
    /// Other.
    pub const OTHER: i64 = 2;
    /// Birthday.
    pub const BIRTHDAY: i64 = 3;
}

/// A number, email or messaging account with its kind (Android's type and own label).
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Labelled {
    /// The number, address or account.
    pub value: String,
    /// Android's type.
    pub kind: i64,
    /// Your own label (with type 0).
    pub label: String,
}

/// A postal address.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Address {
    /// The whole address as one text (what the phone shows when the parts are empty).
    pub value: String,
    /// Android's type (1 home, 2 work, 3 other, 0 own label).
    pub kind: i64,
    /// Own label.
    pub label: String,
    /// Street.
    pub street: String,
    /// Post office box.
    pub pobox: String,
    /// Neighbourhood.
    pub neighborhood: String,
    /// City or town.
    pub city: String,
    /// State.
    pub region: String,
    /// Postcode.
    pub postcode: String,
    /// Country.
    pub country: String,
}

/// A date (birthday, anniversary, other).
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Date {
    /// As the contact has it (`1986-12-14`, `--12-14`).
    pub value: String,
    /// Android's type ([`event_type`]).
    pub kind: i64,
    /// Own label (other dates).
    pub label: String,
}

/// A contact, as much as the four apps read, show, send and keep.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Contact {
    /// The phone's id for it (Android's contact id, or a private contact's id).
    pub id: String,
    /// Title before the name.
    pub prefix: String,
    /// First name.
    pub given: String,
    /// Middle name.
    pub middle: String,
    /// Surname.
    pub family: String,
    /// After the name.
    pub suffix: String,
    /// Nickname.
    pub nickname: String,
    /// Phone numbers.
    pub phones: Vec<Labelled>,
    /// Email addresses.
    pub emails: Vec<Labelled>,
    /// Postal addresses.
    pub addresses: Vec<Address>,
    /// Dates.
    pub dates: Vec<Date>,
    /// Company.
    pub company: String,
    /// Job title.
    pub job: String,
    /// Websites.
    pub websites: Vec<String>,
    /// Messaging accounts.
    pub ims: Vec<Labelled>,
    /// Relationship (spouse, child…), as one line.
    pub relation: String,
    /// Notes.
    pub notes: String,
    /// The groups it's in, by name.
    pub groups: Vec<String>,
    /// Pinned (Android's starred).
    pub starred: bool,
    /// Where it's kept (the account's name, or `smt_private` for private contacts as 0.20.4).
    pub source: String,
    /// Its own colour (`#RRGGBB`), or `None` for automatic.
    pub colour: Option<String>,
    /// The photo (JPEG or PNG bytes), if it has one.
    pub photo: Option<Vec<u8>>,
    /// Its own ringtone (a sound's address), if set.
    pub ringtone: Option<String>,
    /// Lines of a vCard this app doesn't understand, kept untouched (handover §6.2 item 8).
    pub unknown: Vec<String>,
}

impl Contact {
    /// The name to show, as the shared `Contact.getNameToDisplay` builds it: the name's parts (surname first when
    /// "Start names with surname" is on), else the nickname, the company, the first email, the first number.
    pub fn display(&self, surname_first: bool) -> String {
        let parts: Vec<&str> = if surname_first {
            vec![
                &self.prefix,
                &self.family,
                &self.given,
                &self.middle,
                &self.suffix,
            ]
        } else {
            vec![
                &self.prefix,
                &self.given,
                &self.middle,
                &self.family,
                &self.suffix,
            ]
        }
        .into_iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
        if !parts.is_empty() {
            let joined =
                if surname_first && !self.family.trim().is_empty() && !self.given.trim().is_empty()
                {
                    // "Smith, Sam" as the Kotlin shows surname-first names
                    let first: Vec<&str> = [&self.given, &self.middle, &self.suffix]
                        .into_iter()
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let pre = if self.prefix.trim().is_empty() {
                        String::new()
                    } else {
                        format!("{} ", self.prefix.trim())
                    };
                    format!("{pre}{}, {}", self.family.trim(), first.join(" "))
                } else {
                    parts.join(" ")
                };
            return joined;
        }
        for alt in [&self.nickname, &self.company] {
            if !alt.trim().is_empty() {
                return alt.trim().to_string();
            }
        }
        if let Some(e) = self.emails.iter().find(|e| !e.value.trim().is_empty()) {
            return e.value.trim().to_string();
        }
        self.phones
            .iter()
            .find(|p| !p.value.trim().is_empty())
            .map(|p| p.value.trim().to_string())
            .unwrap_or_default()
    }

    /// The birthday, if it has one.
    pub fn birthday(&self) -> Option<&str> {
        self.dates
            .iter()
            .find(|d| d.kind == event_type::BIRTHDAY)
            .map(|d| d.value.as_str())
    }

    /// What makes two contacts the same one (`TalkRestore.key`).
    pub fn match_key(&self) -> String {
        let nums: Vec<String> = self.phones.iter().map(|p| p.value.clone()).collect();
        let mails: Vec<String> = self.emails.iter().map(|e| e.value.clone()).collect();
        key(&self.given, &self.family, &nums, &mails)
    }
}

/// A number's kind as sent (`TalkRecords.phoneType`).
pub fn phone_type(kind: i64, label: &str) -> String {
    match kind {
        phone_type::MOBILE => "mobile".into(),
        phone_type::HOME => "home".into(),
        phone_type::WORK | phone_type::WORK_MOBILE => "work".into(),
        phone_type::MAIN => "main".into(),
        phone_type::CUSTOM => {
            if label.is_empty() {
                "other".into()
            } else {
                label.into()
            }
        }
        _ => "other".into(),
    }
}

/// An email's or address's kind as sent (`TalkRecords.kindType`).
pub fn kind_type(kind: i64, label: &str) -> String {
    match kind {
        1 => "home".into(),
        2 => "work".into(),
        0 => {
            if label.is_empty() {
                "other".into()
            } else {
                label.into()
            }
        }
        _ => "other".into(),
    }
}

/// A call's kind as sent (`TalkRecords.callType`).
pub fn call_type(kind: i64) -> &'static str {
    match kind {
        call_type::OUTGOING => "outgoing",
        call_type::MISSED => "missed",
        call_type::REJECTED => "rejected",
        call_type::BLOCKED => "blocked",
        call_type::VOICEMAIL => "voicemail",
        _ => "incoming",
    }
}

/// A sent number kind back as the phone's (`TalkRestore.phoneTypeOf`).
pub fn phone_type_of(sent: &str) -> (i64, String) {
    match sent {
        "mobile" => (phone_type::MOBILE, String::new()),
        "home" => (phone_type::HOME, String::new()),
        "work" => (phone_type::WORK, String::new()),
        "main" => (phone_type::MAIN, String::new()),
        "other" | "" => (phone_type::OTHER, String::new()),
        own => (phone_type::CUSTOM, own.to_string()),
    }
}

/// A sent email or address kind back as the phone's (`TalkRestore.kindTypeOf`).
pub fn kind_type_of(sent: &str) -> (i64, String) {
    match sent {
        "home" => (1, String::new()),
        "work" => (2, String::new()),
        "other" | "" => (3, String::new()),
        own => (0, own.to_string()),
    }
}

/// A sent call kind back as the phone's (`TalkRestore.callTypeOf`).
pub fn call_type_of(sent: &str) -> i64 {
    match sent {
        "outgoing" => call_type::OUTGOING,
        "missed" => call_type::MISSED,
        "rejected" => call_type::REJECTED,
        "blocked" => call_type::BLOCKED,
        "voicemail" => call_type::VOICEMAIL,
        _ => call_type::INCOMING,
    }
}

/// A contact group's record id (`ContactGroups.idOf`): `G` and the first 12 bytes of the name's SHA-256, in hex.
pub fn group_id(name: &str) -> String {
    let d = Sha256::digest(name.as_bytes());
    let mut out = String::from("G");
    for b in d.iter().take(12) {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// A contact group's record (`{"kind": "group", "name"}`).
pub fn group_record(name: &str) -> Value {
    json!({ "kind": "group", "name": name })
}

/// A contact's record, key for key as `TalkSync.contact` (plus `colour`). `group_ids`: the record ids (with this
/// phone's prefix) of the shared groups it's in; left out when none.
pub fn contact_record(c: &Contact, surname_first: bool, group_ids: &[String]) -> Value {
    let mut m = Map::new();
    m.insert(
        "name".into(),
        json!({
            "given": c.given,
            "family": c.family,
            "middle": c.middle,
            "prefix": c.prefix,
            "suffix": c.suffix,
            "display": c.display(surname_first),
        }),
    );
    m.insert(
        "phones".into(),
        Value::Array(
            c.phones
                .iter()
                .map(|p| json!({ "type": phone_type(p.kind, &p.label), "number": p.value }))
                .collect(),
        ),
    );
    m.insert(
        "emails".into(),
        Value::Array(
            c.emails
                .iter()
                .map(|e| json!({ "type": kind_type(e.kind, &e.label), "address": e.value }))
                .collect(),
        ),
    );
    m.insert(
        "addresses".into(),
        Value::Array(
            c.addresses
                .iter()
                .map(|a| {
                    json!({
                        "type": kind_type(a.kind, &a.label),
                        "street": if a.street.is_empty() { &a.value } else { &a.street },
                        "city": a.city,
                        "region": a.region,
                        "postcode": a.postcode,
                        "country": a.country,
                    })
                })
                .collect(),
        ),
    );
    let org: Vec<&str> = [c.company.as_str(), c.job.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    m.insert("org".into(), json!(org.join(", ")));
    m.insert("birthday".into(), json!(c.birthday().unwrap_or("")));
    m.insert("notes".into(), json!(c.notes));
    m.insert("groups".into(), json!(c.groups));
    m.insert("starred".into(), json!(c.starred));
    m.insert("source".into(), json!(c.source));
    m.insert(
        "colour".into(),
        c.colour.as_ref().map(|s| json!(s)).unwrap_or(Value::Null),
    );
    if !group_ids.is_empty() {
        m.insert("groupIds".into(), json!(group_ids));
    }
    Value::Object(m)
}

/// A call as the call log has it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Call {
    /// The call log's id.
    pub id: String,
    /// The number.
    pub number: String,
    /// The name the phone looked up when the call was made.
    pub name: String,
    /// Android's kind ([`call_type`]).
    pub kind: i64,
    /// When it started (ms since 1970).
    pub start: i64,
    /// How long, in seconds.
    pub duration: i64,
    /// The phone account (SIM) id.
    pub sim: String,
}

/// What a call's record carries about its note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteField {
    /// Leave `note` out (no note entry, or a server without `call-notes`).
    Leave,
    /// The note's words.
    Words(String),
    /// `null`: the note was taken away.
    Removed,
}

/// A call's record (`TalkSync.calls`). `for_phones`: between your devices, without the name and SIM, and a note only
/// when there is one.
pub fn call_record(c: &Call, note: &NoteField, for_phones: bool) -> Value {
    let mut m = Map::new();
    m.insert("number".into(), json!(c.number));
    if !for_phones {
        m.insert("name".into(), json!(c.name));
    }
    m.insert("type".into(), json!(call_type(c.kind)));
    m.insert("start".into(), json!(c.start));
    m.insert("duration".into(), json!(c.duration));
    if !for_phones {
        m.insert("sim".into(), json!(c.sim));
    }
    match note {
        NoteField::Leave => {}
        NoteField::Words(w) => {
            m.insert("note".into(), json!(w));
        }
        NoteField::Removed => {
            if !for_phones {
                m.insert("note".into(), Value::Null);
            }
        }
    }
    Value::Object(m)
}

/// A text as Android's SMS store has it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    /// The SMS store's id.
    pub id: i64,
    /// The conversation.
    pub thread: i64,
    /// The other number.
    pub address: String,
    /// Android's box (1 inbox, 2 sent, 3 draft, 4 outbox, 5 failed, 6 queued).
    pub kind: i64,
    /// The words.
    pub body: String,
    /// When (ms).
    pub date: i64,
    /// Read.
    pub read: bool,
    /// The SIM's subscription id.
    pub sim: i64,
}

/// A text's record id (`sms<id>`).
pub fn text_id(id: i64) -> String {
    format!("sms{id}")
}

/// A text's record (`TalkSync.texts`), or `None` when it stays on this phone (between devices: drafts and texts
/// still sending or that didn't go).
pub fn text_record(t: &Text, for_phones: bool) -> Option<Value> {
    if for_phones && t.kind != 1 && t.kind != 2 {
        return None;
    }
    let mut m = Map::new();
    if !for_phones {
        m.insert("thread".into(), json!(t.thread.to_string()));
    }
    m.insert("addresses".into(), json!([t.address]));
    m.insert("type".into(), json!(if t.kind == 1 { "in" } else { "out" }));
    m.insert("body".into(), json!(t.body));
    m.insert("date".into(), json!(t.date));
    m.insert("read".into(), json!(t.read));
    if !for_phones {
        m.insert("sim".into(), json!(t.sim.to_string()));
        m.insert("parts".into(), json!([]));
    }
    Some(Value::Object(m))
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

/// A record's name to show for the server's reasons (`TalkSync.nameOf`): a contact's display name, a group's name,
/// a call's name or number, who a text is with.
pub fn name_of(record: Option<&Value>) -> String {
    let Some(r) = record else {
        return String::new();
    };
    let name = r.get("name");
    let display = match name {
        Some(Value::Object(o)) => text_of(o.get("display")),
        other => text_of(other),
    };
    if !display.trim().is_empty() {
        return display;
    }
    let number = text_of(r.get("number"));
    if !number.trim().is_empty() {
        return number;
    }
    r.get("addresses")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .map(|v| text_of(Some(v)))
        .unwrap_or_default()
}

/// A sent contact's first name and surname, whichever way it was sent (`TalkRestore.names`).
pub fn names(record: &Value) -> (String, String) {
    let n = record.get("name");
    let obj = n.and_then(Value::as_object);
    let given = obj.map(|o| text_of(o.get("given"))).unwrap_or_default();
    let family = obj.map(|o| text_of(o.get("family"))).unwrap_or_default();
    if !given.trim().is_empty() || !family.trim().is_empty() {
        return (given, family);
    }
    let display = match obj {
        Some(o) => text_of(o.get("display")),
        None => match n {
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        },
    };
    let display = display.trim();
    if display.is_empty() {
        return (String::new(), String::new());
    }
    match display.rsplit_once(' ') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (display.to_string(), String::new()),
    }
}

/// What makes two contacts the same one (`TalkRestore.key`): the name and the numbers' last nine digits (or the
/// emails, when there are no numbers), in any order.
pub fn key(given: &str, family: &str, numbers: &[String], emails: &[String]) -> String {
    let name = format!("{} {}", given.trim(), family.trim())
        .trim()
        .to_lowercase();
    let mut nums: Vec<String> = numbers
        .iter()
        .map(|n| numbers::digits(n))
        .filter(|d| !d.is_empty())
        .collect();
    nums.sort();
    let ids = if nums.is_empty() {
        let mut e: Vec<String> = emails
            .iter()
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        e.sort();
        e
    } else {
        nums
    };
    format!("{name}\u{0}{}", ids.join(","))
}

/// A sent contact back as a [`Contact`] (`TalkRestore`'s reading, plus `colour`).
pub fn contact_from_record(id: &str, r: &Value) -> Contact {
    let (given, family) = names(r);
    let name = r.get("name").and_then(Value::as_object);
    let nm = |k: &str| name.map(|o| text_of(o.get(k))).unwrap_or_default();
    let list = |k: &str| {
        r.get(k)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let phones = list("phones")
        .iter()
        .filter_map(|p| {
            let number = text_of(p.get("number"));
            if number.trim().is_empty() {
                return None;
            }
            let (kind, label) = phone_type_of(&text_of(p.get("type")));
            Some(Labelled {
                value: number,
                kind,
                label,
            })
        })
        .collect();
    let emails = list("emails")
        .iter()
        .filter_map(|e| {
            let address = text_of(e.get("address"));
            if address.trim().is_empty() {
                return None;
            }
            let (kind, label) = kind_type_of(&text_of(e.get("type")));
            Some(Labelled {
                value: address,
                kind,
                label,
            })
        })
        .collect();
    let addresses = list("addresses")
        .iter()
        .map(|a| {
            let (kind, label) = kind_type_of(&text_of(a.get("type")));
            Address {
                value: String::new(),
                kind,
                label,
                street: text_of(a.get("street")),
                city: text_of(a.get("city")),
                region: text_of(a.get("region")),
                postcode: text_of(a.get("postcode")),
                country: text_of(a.get("country")),
                ..Address::default()
            }
        })
        .collect();
    let org = text_of(r.get("org"));
    let (company, job) = match org.split_once(", ") {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (org, String::new()),
    };
    let birthday = text_of(r.get("birthday"));
    let dates = if birthday.trim().is_empty() {
        Vec::new()
    } else {
        vec![Date {
            value: birthday,
            kind: event_type::BIRTHDAY,
            label: String::new(),
        }]
    };
    Contact {
        id: id.to_string(),
        prefix: nm("prefix"),
        given,
        middle: nm("middle"),
        family,
        suffix: nm("suffix"),
        phones,
        emails,
        addresses,
        dates,
        company,
        job,
        notes: text_of(r.get("notes")),
        groups: list("groups").iter().map(|g| text_of(Some(g))).collect(),
        starred: r.get("starred").and_then(Value::as_bool).unwrap_or(false),
        source: text_of(r.get("source")),
        colour: r
            .get("colour")
            .and_then(Value::as_str)
            .and_then(crate::colour::parse_hex)
            .map(crate::colour::hex),
        ..Contact::default()
    }
}

/// The server's reason for not keeping a record, as a word key in the app's words (`TalkSync.refusedWords`), or
/// `None` for no reason given.
pub fn refused_word(code: Option<&str>) -> Option<&'static str> {
    Some(match code? {
        "" => return None,
        "too-big" => "talk_sync_too_big",
        "full" => "talk_sync_full",
        "private-only" => "talk_sync_private_only",
        "taken" | "name-taken" => "talk_sync_taken",
        "too-long" | "note-too-long" => "talk_sync_note_too_long",
        _ => "talk_sync_refused",
    })
}

/// What to show for what the server didn't keep (`TalkSync.summary`): the first one's name and reason, and how
/// many more. `None` when it kept everything.
pub fn summary(refused: &[(String, String)]) -> Option<(String, String, usize)> {
    let (name, why) = refused.first()?;
    Some((name.trim().to_string(), why.clone(), refused.len() - 1))
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn sam() -> Contact {
        Contact {
            id: "12".into(),
            given: "Sam".into(),
            family: "Smith".into(),
            phones: vec![Labelled {
                value: "0400 111 222".into(),
                kind: phone_type::MOBILE,
                label: String::new(),
            }],
            emails: vec![Labelled {
                value: "sam@example.com".into(),
                kind: 1,
                label: String::new(),
            }],
            addresses: vec![Address {
                value: "1 Main St".into(),
                kind: 0,
                label: "Beach".into(),
                ..Address::default()
            }],
            dates: vec![Date {
                value: "1986-12-14".into(),
                kind: event_type::BIRTHDAY,
                label: String::new(),
            }],
            company: "Acme".into(),
            job: "Builder".into(),
            groups: vec!["Family".into()],
            starred: true,
            source: "smt_private".into(),
            ..Contact::default()
        }
    }

    #[test]
    fn a_contact_is_sent_as_0_20_4_sends_it() {
        let r = contact_record(&sam(), false, &[]);
        let want = r#"{"name":{"given":"Sam","family":"Smith","middle":"","prefix":"","suffix":"","display":"Sam Smith"},"phones":[{"type":"mobile","number":"0400 111 222"}],"emails":[{"type":"home","address":"sam@example.com"}],"addresses":[{"type":"Beach","street":"1 Main St","city":"","region":"","postcode":"","country":""}],"org":"Acme, Builder","birthday":"1986-12-14","notes":"","groups":["Family"],"starred":true,"source":"smt_private","colour":null}"#;
        assert_eq!(r.to_string(), want);
        let mut c = sam();
        c.colour = Some("#E8735A".into());
        let r = contact_record(&c, false, &["dev.Gabc".into()]);
        assert_eq!(r["colour"], json!("#E8735A"));
        assert_eq!(r["groupIds"], json!(["dev.Gabc"]));
    }

    #[test]
    fn a_contact_comes_back_the_same() {
        let c = sam();
        let back = contact_from_record("12", &contact_record(&c, false, &[]));
        assert_eq!(back.given, "Sam");
        assert_eq!(back.phones, c.phones);
        assert_eq!(back.emails, c.emails);
        assert_eq!(back.company, "Acme");
        assert_eq!(back.job, "Builder");
        assert_eq!(back.birthday(), Some("1986-12-14"));
        assert_eq!(back.match_key(), c.match_key());
        // a colour that isn't one is automatic
        let r = json!({"name": {"display": "Jess"}, "colour": "red"});
        assert_eq!(contact_from_record("1", &r).colour, None);
        let r = json!({"name": {"display": "Jess"}, "colour": "#e8735a"});
        assert_eq!(
            contact_from_record("1", &r).colour.as_deref(),
            Some("#E8735A")
        );
    }

    #[test]
    fn calls_and_texts_are_sent_as_0_20_4_sends_them() {
        let c = Call {
            id: "5".into(),
            number: "0400 111 222".into(),
            name: "Sam".into(),
            kind: call_type::MISSED,
            start: 1000,
            duration: 0,
            sim: "1".into(),
        };
        assert_eq!(
            call_record(&c, &NoteField::Leave, false).to_string(),
            r#"{"number":"0400 111 222","name":"Sam","type":"missed","start":1000,"duration":0,"sim":"1"}"#
        );
        assert_eq!(
            call_record(&c, &NoteField::Removed, false).to_string(),
            r#"{"number":"0400 111 222","name":"Sam","type":"missed","start":1000,"duration":0,"sim":"1","note":null}"#
        );
        assert_eq!(
            call_record(&c, &NoteField::Words("Ring back".into()), true).to_string(),
            r#"{"number":"0400 111 222","type":"missed","start":1000,"duration":0,"note":"Ring back"}"#
        );
        // between devices, no note means none: a taken-away note isn't sent
        assert!(call_record(&c, &NoteField::Removed, true)
            .get("note")
            .is_none());
        let t = Text {
            id: 9,
            thread: 3,
            address: "0400 111 222".into(),
            kind: 1,
            body: "hi".into(),
            date: 2000,
            read: true,
            sim: 1,
        };
        assert_eq!(
            text_record(&t, false).map(|v| v.to_string()).as_deref(),
            Some(
                r#"{"thread":"3","addresses":["0400 111 222"],"type":"in","body":"hi","date":2000,"read":true,"sim":"1","parts":[]}"#
            )
        );
        assert_eq!(
            text_record(&t, true).map(|v| v.to_string()).as_deref(),
            Some(
                r#"{"addresses":["0400 111 222"],"type":"in","body":"hi","date":2000,"read":true}"#
            )
        );
        let draft = Text { kind: 3, ..t };
        assert!(text_record(&draft, true).is_none());
        assert_eq!(
            text_record(&draft, false).map(|v| v["type"].clone()),
            Some(json!("out"))
        );
        assert_eq!(text_id(9), "sms9");
    }

    #[test]
    fn kinds_go_both_ways() {
        for t in [
            phone_type::MOBILE,
            phone_type::HOME,
            phone_type::WORK,
            phone_type::MAIN,
        ] {
            assert_eq!(phone_type_of(&phone_type(t, "")).0, t);
        }
        assert_eq!(
            phone_type_of(&phone_type(phone_type::CUSTOM, "Nan's")),
            (phone_type::CUSTOM, "Nan's".to_string())
        );
        assert_eq!(phone_type(phone_type::WORK_MOBILE, ""), "work");
        assert_eq!(phone_type(phone_type::PAGER, ""), "other");
        assert_eq!(phone_type_of("other").0, phone_type::OTHER);
        for t in [1, 2, 3] {
            assert_eq!(kind_type_of(&kind_type(t, "")).0, t);
        }
        assert_eq!(kind_type_of(&kind_type(0, "Uni")), (0, "Uni".to_string()));
        for t in [1, 2, 3, 4, 5, 6] {
            assert_eq!(call_type_of(call_type(t)), t);
        }
        assert_eq!(call_type(call_type::ANSWERED_EXTERNALLY), "incoming");
        assert_eq!(call_type_of("something new"), call_type::INCOMING);
    }

    #[test]
    fn names_and_keys_as_talk_restore() {
        let a = key(
            "Sam",
            "Smith",
            &["0400 111 222".into(), "07 4700 1234".into()],
            &[],
        );
        let b = key(
            "sam ",
            "SMITH",
            &["+61 7 4700 1234".into(), "+61400111222".into()],
            &["sam@example.com".into()],
        );
        assert_eq!(a, b);
        assert_ne!(a, key("Sam", "Smith", &["0400 111 999".into()], &[]));
        assert_eq!(
            key("Sam", "", &[], &["Sam@Example.com".into()]),
            key("Sam", "", &[], &["sam@example.com ".into()])
        );
        assert_eq!(
            names(&json!({"name":{"given":"Sam","family":"Smith","display":"Sam Smith"}})),
            ("Sam".into(), "Smith".into())
        );
        assert_eq!(
            names(&json!({"name":{"display":"Aunty May"}})),
            ("Aunty".into(), "May".into())
        );
        assert_eq!(
            names(&json!({"name":{"display":"From your old phone (contact)"}})),
            ("From your old phone".into(), "(contact)".into())
        );
        assert_eq!(names(&json!({"name":"Sam"})), ("Sam".into(), String::new()));
        assert_eq!(names(&json!({"phones":[]})), (String::new(), String::new()));
    }

    #[test]
    fn names_for_the_servers_reasons() {
        let n = |s: &str| name_of(serde_json::from_str::<Value>(s).ok().as_ref());
        assert_eq!(n(r#"{"name":{"display":"Sam Smith"}}"#), "Sam Smith");
        assert_eq!(n(r#"{"kind":"group","name":"Family"}"#), "Family");
        assert_eq!(n(r#"{"number":"0400 111 222","name":""}"#), "0400 111 222");
        assert_eq!(
            n(r#"{"number":"0400 111 222","name":"Aunty May"}"#),
            "Aunty May"
        );
        assert_eq!(
            n(r#"{"addresses":["0411 000 000"],"body":"hi"}"#),
            "0411 000 000"
        );
        assert_eq!(name_of(None), "");
        assert_eq!(refused_word(Some("too-big")), Some("talk_sync_too_big"));
        assert_eq!(refused_word(Some("name-taken")), Some("talk_sync_taken"));
        assert_eq!(refused_word(Some("odd")), Some("talk_sync_refused"));
        assert_eq!(refused_word(None), None);
        assert_eq!(
            summary(&[("Sam ".into(), "too big".into()), ("Jo".into(), "x".into())]),
            Some(("Sam".into(), "too big".into(), 1))
        );
        assert_eq!(summary(&[]), None);
    }

    #[test]
    fn group_ids_as_contact_groups() {
        // the Kotlin's "G" + the first 12 bytes of SHA-256 in hex
        let id = group_id("Family");
        assert_eq!(id, "Gbd2d677b2ed4381b48bb1d08");
        assert_ne!(id, group_id("family"));
        assert_eq!(
            group_record("Family").to_string(),
            r#"{"kind":"group","name":"Family"}"#
        );
    }

    #[test]
    fn display_names() {
        let c = sam();
        assert_eq!(c.display(false), "Sam Smith");
        assert_eq!(c.display(true), "Smith, Sam");
        let only = Contact {
            phones: c.phones.clone(),
            ..Contact::default()
        };
        assert_eq!(only.display(false), "0400 111 222");
        let nick = Contact {
            nickname: "Nan".into(),
            ..Contact::default()
        };
        assert_eq!(nick.display(false), "Nan");
    }
}
