//! Android's own stores as the engine's contacts, calls and texts (facts only: Android's column names and
//! mimetypes). Contacts, the call log and texts stay where Android keeps them (handover §9.1); this reads and writes
//! them through `plenty_shell::rows`, and is tested here with rows in Android's shapes.

use std::collections::BTreeMap;

use plenty_shell::rows::{Op, Query, Row};
use serde_json::{json, Map, Value};
use talk::records::{event_type, Address, Contact, Date, Labelled, Text};

/// The contacts' authority (for batches).
pub const CONTACTS_AUTHORITY: &str = "com.android.contacts";
/// Every contact's data rows.
pub const DATA: &str = "content://com.android.contacts/data";
/// Raw contacts.
pub const RAW: &str = "content://com.android.contacts/raw_contacts";
/// [`RAW`] as a sync adapter: a delete takes the row away for good instead of marking it deleted (0.25.1).
pub const RAW_AS_SYNC: &str =
    "content://com.android.contacts/raw_contacts?caller_is_syncadapter=true";
/// Contact groups.
pub const GROUPS: &str = "content://com.android.contacts/groups";
/// Contacts.
pub const CONTACTS: &str = "content://com.android.contacts/contacts";

/// The mimetypes read and written.
pub mod mime {
    /// The name.
    pub const NAME: &str = "vnd.android.cursor.item/name";
    /// A phone number.
    pub const PHONE: &str = "vnd.android.cursor.item/phone_v2";
    /// An email.
    pub const EMAIL: &str = "vnd.android.cursor.item/email_v2";
    /// A postal address.
    pub const ADDRESS: &str = "vnd.android.cursor.item/postal-address_v2";
    /// A date.
    pub const EVENT: &str = "vnd.android.cursor.item/contact_event";
    /// Company and job.
    pub const ORG: &str = "vnd.android.cursor.item/organization";
    /// A website.
    pub const WEBSITE: &str = "vnd.android.cursor.item/website";
    /// Notes.
    pub const NOTE: &str = "vnd.android.cursor.item/note";
    /// A nickname.
    pub const NICKNAME: &str = "vnd.android.cursor.item/nickname";
    /// A group it's in.
    pub const GROUP: &str = "vnd.android.cursor.item/group_membership";
    /// A relationship.
    pub const RELATION: &str = "vnd.android.cursor.item/relation";
    /// A messaging account.
    pub const IM: &str = "vnd.android.cursor.item/im";
    /// The photo.
    pub const PHOTO: &str = "vnd.android.cursor.item/photo";
    /// Plenty's mark on a raw contact Talk made or writes (0.25.0): `data1` is the contact's id on Plenty Connect,
    /// so it's found again wherever Android moves it (joined, split, or synced by an account) and never made twice.
    /// Not in [`WRITTEN`], so a change keeps it; other apps and accounts' syncs leave a kind they don't know alone.
    pub const MARK: &str = "vnd.android.cursor.item/vnd.org.plentysoftware.talk.link";

    /// Every kind this app writes (an edit replaces these, and leaves any other kind untouched).
    pub const WRITTEN: [&str; 12] = [
        NAME, PHONE, EMAIL, ADDRESS, EVENT, ORG, WEBSITE, NOTE, NICKNAME, GROUP, RELATION, IM,
    ];
}

/// The query for every contact's data rows.
pub fn contacts_query() -> Query {
    Query::new(DATA)
        .columns(&[
            "contact_id",
            "raw_contact_id",
            "lookup",
            "mimetype",
            "starred",
            "account_name",
            "account_type",
            "custom_ringtone",
            "data1",
            "data2",
            "data3",
            "data4",
            "data5",
            "data6",
            "data7",
            "data8",
            "data9",
            "data10",
        ])
        .max(200_000)
}

/// The query for each contact's id and when it last changed (Android's `contact_last_updated_timestamp`): a load
/// reads again only the contacts that changed since the last one (0.24.2: Declan's 5,237 contacts read whole each
/// start took most of a 5.7 s load).
pub fn contact_stamps_query() -> Query {
    Query::new(CONTACTS)
        .columns(&["_id", "contact_last_updated_timestamp"])
        .max(200_000)
}

/// [`contacts_query`] for these contacts only.
pub fn contacts_query_for(ids: &[String]) -> Query {
    let marks = vec!["?"; ids.len()].join(",");
    let args: Vec<&str> = ids.iter().map(String::as_str).collect();
    contacts_query().filter(&format!("contact_id IN ({marks})"), &args)
}

/// [`contact_stamps_query`]'s rows: each contact's id and when it last changed.
pub fn stamps_from_rows(rows: &[Row]) -> BTreeMap<String, i64> {
    rows.iter()
        .map(|r| (s(r, "_id"), n(r, "contact_last_updated_timestamp")))
        .filter(|(id, _)| !id.is_empty())
        .collect()
}

/// Android's lookup of a number's contact (its own matching: any form of the number).
pub const PHONE_LOOKUP: &str = "content://com.android.contacts/phone_lookup";

/// The query for the contact a number belongs to, as Android matches it ([`name_from_lookup`] reads its rows).
pub fn phone_lookup_query(number: &str) -> Query {
    let mut encoded = String::new();
    for b in number.trim().bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            encoded.push(char::from(b));
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    Query::new(&format!("{PHONE_LOOKUP}/{encoded}"))
        .columns(&["display_name", "lookup", "_id", "starred"])
        .max(1)
}

/// The contact [`phone_lookup_query`] found, as a message or call notice's person (Plenty Core 0.34.5): their name,
/// their lookup address (`content://com.android.contacts/contacts/lookup/<key>/<id>`), the number and whether
/// they're starred (Talk's Pinned). One query gives the name and the person (Fossify reference, rule 10). `None`
/// when the number is no contact's.
pub fn person_from_lookup(
    rows: &[Row],
    number: &str,
) -> Option<plenty_shell::conversation::Person> {
    let r = rows.first()?;
    let name = s(r, "display_name");
    if name.trim().is_empty() {
        return None;
    }
    let (key, id) = (s(r, "lookup"), s(r, "_id"));
    let lookup = if key.trim().is_empty() || id.trim().is_empty() {
        String::new()
    } else {
        let mut k = String::new();
        for b in key.trim().bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                k.push(char::from(b));
            } else {
                k.push_str(&format!("%{b:02X}"));
            }
        }
        format!(
            "content://com.android.contacts/contacts/lookup/{k}/{}",
            id.trim()
        )
    };
    let starred = match r.get("starred") {
        Some(Value::Bool(b)) => *b,
        Some(v) => matches!(s(r, "starred").trim(), "1" | "true") || v.as_i64() == Some(1),
        None => false,
    };
    Some(plenty_shell::conversation::Person {
        name,
        lookup,
        number: number.trim().to_string(),
        starred,
    })
}

/// The name [`phone_lookup_query`] found, if any.
pub fn name_from_lookup(rows: &[Row]) -> Option<String> {
    rows.first()
        .map(|r| s(r, "display_name"))
        .filter(|n| !n.trim().is_empty())
}

/// The contacts [`contacts_query`]'s rows are about (their `contact_id`s).
pub fn contact_ids(rows: &[Row]) -> std::collections::BTreeSet<String> {
    rows.iter()
        .map(|r| s(r, "contact_id"))
        .filter(|id| !id.is_empty())
        .collect()
}

/// The query for the groups.
pub fn groups_query() -> Query {
    Query::new(GROUPS)
        .columns(&["_id", "title", "account_name", "deleted"])
        .max(5000)
}

fn s(r: &Row, k: &str) -> String {
    match r.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn n(r: &Row, k: &str) -> i64 {
    match r.get(k) {
        Some(Value::Number(x)) => x.as_i64().unwrap_or(0),
        Some(Value::String(x)) => x.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// A contact read from Android, with what else this app needs about it.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PhoneContact {
    /// The contact.
    pub contact: Contact,
    /// Android's lookup key (each contact's colour is kept against it, handover §6.1).
    pub lookup: String,
    /// Its raw contacts (for edits).
    pub raw: Vec<String>,
    /// The account's type (`com.google`, DAVx⁵'s…), "" for this phone.
    pub account_type: String,
}

/// Every contact from the data rows (each contact once, in the order met). `groups`: group row id → its name.
pub fn contacts_from_rows(rows: &[Row], groups: &BTreeMap<i64, String>) -> Vec<PhoneContact> {
    let mut order: Vec<String> = Vec::new();
    let mut all: BTreeMap<String, PhoneContact> = BTreeMap::new();
    for r in rows {
        let id = s(r, "contact_id");
        if id.is_empty() {
            continue;
        }
        let pc = all.entry(id.clone()).or_insert_with(|| {
            order.push(id.clone());
            PhoneContact {
                contact: Contact {
                    id: id.clone(),
                    source: s(r, "account_name"),
                    ..Contact::default()
                },
                lookup: s(r, "lookup"),
                raw: Vec::new(),
                account_type: s(r, "account_type"),
            }
        });
        let raw = s(r, "raw_contact_id");
        if !raw.is_empty() && !pc.raw.contains(&raw) {
            pc.raw.push(raw);
        }
        let c = &mut pc.contact;
        c.starred |= n(r, "starred") == 1;
        let ring = s(r, "custom_ringtone");
        if !ring.is_empty() {
            c.ringtone = Some(ring);
        }
        let d = |i: u8| s(r, &format!("data{i}"));
        match s(r, "mimetype").as_str() {
            mime::NAME => {
                c.given = d(2);
                c.family = d(3);
                c.prefix = d(4);
                c.middle = d(5);
                c.suffix = d(6);
                if c.given.is_empty() && c.family.is_empty() && !d(1).is_empty() {
                    c.given = d(1);
                }
            }
            // a number or address kept twice (a contact joined from two accounts, or saved twice in one) shows once
            mime::PHONE
                if !d(1).trim().is_empty()
                    && !c
                        .phones
                        .iter()
                        .any(|p| talk::numbers::same(&p.value, &d(1))) =>
            {
                c.phones.push(Labelled {
                    value: d(1),
                    kind: n(r, "data2"),
                    label: d(3),
                })
            }
            mime::EMAIL
                if !d(1).trim().is_empty()
                    && !c
                        .emails
                        .iter()
                        .any(|e| e.value.trim().eq_ignore_ascii_case(d(1).trim())) =>
            {
                c.emails.push(Labelled {
                    value: d(1),
                    kind: n(r, "data2"),
                    label: d(3),
                })
            }
            mime::ADDRESS => c.addresses.push(Address {
                value: d(1),
                kind: n(r, "data2"),
                label: d(3),
                street: d(4),
                pobox: d(5),
                neighborhood: d(6),
                city: d(7),
                region: d(8),
                postcode: d(9),
                country: d(10),
            }),
            mime::EVENT if !d(1).trim().is_empty() => c.dates.push(Date {
                value: d(1),
                kind: n(r, "data2"),
                label: d(3),
            }),
            mime::ORG => {
                c.company = d(1);
                c.job = d(4);
            }
            mime::WEBSITE if !d(1).trim().is_empty() => c.websites.push(d(1)),
            mime::NOTE => c.notes = d(1),
            mime::NICKNAME => c.nickname = d(1),
            mime::RELATION => c.relation = d(1),
            mime::IM if !d(1).trim().is_empty() => c.ims.push(Labelled {
                value: d(1),
                kind: n(r, "data5"),
                label: d(6),
            }),
            mime::GROUP => {
                if let Some(g) = groups.get(&n(r, "data1")) {
                    if !c.groups.contains(g) {
                        c.groups.push(g.clone());
                    }
                }
            }
            _ => {}
        }
    }
    order.into_iter().filter_map(|id| all.remove(&id)).collect()
}

/// The groups by row id (deleted ones left out).
pub fn groups_from_rows(rows: &[Row]) -> BTreeMap<i64, String> {
    rows.iter()
        .filter(|r| n(r, "deleted") == 0)
        .map(|r| (n(r, "_id"), s(r, "title")))
        .filter(|(_, t)| !t.trim().is_empty())
        .collect()
}

fn data_values(mimetype: &str, fields: &[(&str, Value)]) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("mimetype".into(), json!(mimetype));
    for (k, v) in fields {
        m.insert((*k).into(), v.clone());
    }
    m
}

/// A contact's data rows as Android keeps them (without the raw contact's id: the caller adds it, or a back
/// reference). `groups`: group name → its row id (groups not there are left out).
pub fn data_rows(c: &Contact, groups: &BTreeMap<String, i64>) -> Vec<Map<String, Value>> {
    let mut out = vec![data_values(
        mime::NAME,
        &[
            ("data2", json!(c.given)),
            ("data3", json!(c.family)),
            ("data4", json!(c.prefix)),
            ("data5", json!(c.middle)),
            ("data6", json!(c.suffix)),
        ],
    )];
    for p in &c.phones {
        out.push(data_values(
            mime::PHONE,
            &[
                ("data1", json!(p.value)),
                ("data2", json!(p.kind)),
                ("data3", json!(p.label)),
            ],
        ));
    }
    for e in &c.emails {
        out.push(data_values(
            mime::EMAIL,
            &[
                ("data1", json!(e.value)),
                ("data2", json!(e.kind)),
                ("data3", json!(e.label)),
            ],
        ));
    }
    for a in &c.addresses {
        out.push(data_values(
            mime::ADDRESS,
            &[
                ("data2", json!(a.kind)),
                ("data3", json!(a.label)),
                (
                    "data4",
                    json!(if a.street.is_empty() {
                        &a.value
                    } else {
                        &a.street
                    }),
                ),
                ("data5", json!(a.pobox)),
                ("data6", json!(a.neighborhood)),
                ("data7", json!(a.city)),
                ("data8", json!(a.region)),
                ("data9", json!(a.postcode)),
                ("data10", json!(a.country)),
            ],
        ));
    }
    for d in &c.dates {
        out.push(data_values(
            mime::EVENT,
            &[
                ("data1", json!(d.value)),
                ("data2", json!(d.kind)),
                ("data3", json!(d.label)),
            ],
        ));
    }
    if !c.company.is_empty() || !c.job.is_empty() {
        out.push(data_values(
            mime::ORG,
            &[("data1", json!(c.company)), ("data4", json!(c.job))],
        ));
    }
    for w in &c.websites {
        out.push(data_values(mime::WEBSITE, &[("data1", json!(w))]));
    }
    if !c.notes.is_empty() {
        out.push(data_values(mime::NOTE, &[("data1", json!(c.notes))]));
    }
    if !c.nickname.is_empty() {
        out.push(data_values(mime::NICKNAME, &[("data1", json!(c.nickname))]));
    }
    if !c.relation.is_empty() {
        out.push(data_values(mime::RELATION, &[("data1", json!(c.relation))]));
    }
    for im in &c.ims {
        out.push(data_values(
            mime::IM,
            &[
                ("data1", json!(im.value)),
                ("data5", json!(im.kind)),
                ("data6", json!(im.label)),
            ],
        ));
    }
    for g in &c.groups {
        if let Some(id) = groups.get(g) {
            out.push(data_values(mime::GROUP, &[("data1", json!(id))]));
        }
    }
    // the same row twice is never wanted, and a contact doubled over many syncs could carry hundreds (0.25.1)
    let mut once: Vec<Map<String, Value>> = Vec::with_capacity(out.len());
    for v in out {
        if !once.contains(&v) {
            once.push(v);
        }
    }
    once
}

/// The most operations Talk gives Android in one batch. Android takes at most 500 between yield points, and Plenty
/// Core 0.34.9's batch sets none, so a contact with many rows is written in parts (0.25.1, Declan's 9a: "Too many
/// content provider operations between yield points").
pub const OPS_MAX: usize = 100;

/// A contact's later parts, once its first part has made the raw contact `raw_id`: each row that pointed back at
/// the batch's new raw contact gets its id instead.
pub fn rebased(ops: &[Op], raw_id: &str) -> Vec<Op> {
    let id = raw_id.parse::<i64>().unwrap_or(0);
    ops.iter()
        .map(|o| {
            let mut o = o.clone();
            let back = |(col, at): &(String, usize)| col == "raw_contact_id" && *at == 0;
            if o.back.iter().any(back) {
                o.back.retain(|x| !back(x));
                o.values.insert("raw_contact_id".into(), json!(id));
            }
            o
        })
        .collect()
}

/// The batch that adds a new contact on this phone (no account: Android's own "this phone").
pub fn insert_ops(c: &Contact, groups: &BTreeMap<String, i64>) -> Vec<Op> {
    insert_ops_in(c, groups, ("", ""))
}

/// The batch that adds a new contact in an account (`(name, type)`; both "" for Android's own "this phone").
pub fn insert_ops_in(
    c: &Contact,
    groups: &BTreeMap<String, i64>,
    account: (&str, &str),
) -> Vec<Op> {
    let none = |x: &str| {
        if x.is_empty() {
            Value::Null
        } else {
            json!(x)
        }
    };
    let mut raw = Map::new();
    raw.insert("account_name".into(), none(account.0));
    raw.insert("account_type".into(), none(account.1));
    raw.insert("starred".into(), json!(i64::from(c.starred)));
    let mut ops = vec![Op {
        op: "insert".into(),
        uri: RAW.into(),
        values: raw,
        ..Op::default()
    }];
    for v in data_rows(c, groups) {
        ops.push(Op {
            op: "insert".into(),
            uri: DATA.into(),
            values: v,
            back: vec![("raw_contact_id".into(), 0)],
            ..Op::default()
        });
    }
    ops
}

/// [`insert_ops_in`] with Plenty's mark ([`mime::MARK`]) for the record's id on Plenty Connect (0.25.0).
pub fn insert_ops_marked(
    c: &Contact,
    groups: &BTreeMap<String, i64>,
    account: (&str, &str),
    shared: &str,
) -> Vec<Op> {
    let mut ops = insert_ops_in(c, groups, account);
    // right after the raw contact, so a contact written in parts is found by its mark if a later part fails
    ops.insert(1.min(ops.len()), mark_op(None, shared));
    ops
}

/// The op that puts Plenty's mark on a raw contact: one already there (`raw`), or the batch's new one.
pub fn mark_op(raw: Option<&str>, shared: &str) -> Op {
    let mut v = Map::new();
    v.insert("mimetype".into(), json!(mime::MARK));
    v.insert("data1".into(), json!(shared));
    let back = match raw {
        Some(raw) => {
            v.insert(
                "raw_contact_id".into(),
                json!(raw.parse::<i64>().unwrap_or(0)),
            );
            Vec::new()
        }
        None => vec![("raw_contact_id".into(), 0)],
    };
    Op {
        op: "insert".into(),
        uri: DATA.into(),
        values: v,
        back,
        ..Op::default()
    }
}

/// The query for the raw contacts with Plenty's mark for this record.
pub fn marked_query(shared: &str) -> Query {
    Query::new(DATA)
        .columns(&["raw_contact_id", "contact_id"])
        .filter("mimetype = ? AND data1 = ?", &[mime::MARK, shared])
}

/// The query for every raw contact with Plenty's mark.
pub fn marks_query() -> Query {
    Query::new(DATA)
        .columns(&["raw_contact_id", "contact_id", "data1"])
        .filter("mimetype = ?", &[mime::MARK])
        .max(200_000)
}

/// Pins or unpins a contact (Android's `starred`, on each of its raw contacts).
pub fn star_ops(raws: &[String], on: bool) -> Vec<Op> {
    raws.iter()
        .map(|raw| {
            let mut v = Map::new();
            v.insert("starred".into(), json!(i64::from(on)));
            Op {
                op: "update".into(),
                uri: RAW.into(),
                values: v,
                filter: Some(("_id = ?".into(), vec![raw.clone()])),
                ..Op::default()
            }
        })
        .collect()
}

/// The query for one contact's photo (the full-size one where Android has it, else the small one in the row).
pub fn photo_query(contact_id: &str) -> Query {
    Query::new(DATA)
        .columns(&["data15"])
        .filter(
            "contact_id = ? AND mimetype = ?",
            &[contact_id, mime::PHOTO],
        )
        .max(1)
}

/// The photo's bytes from [`photo_query`]'s rows.
pub fn photo_from_rows(rows: &[Row]) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let text = rows.first()?.get("data15")?.as_str()?;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .ok()
        .filter(|b| !b.is_empty())
}

/// The ops that change a contact's photo: the old one taken away, and the new one (a JPEG) put in when there is
/// one. `raw_id` is the raw contact; `None` for a contact being added in the same batch (its raw contact is op 0).
pub fn photo_ops(raw_id: Option<&str>, photo: Option<&[u8]>) -> Vec<Op> {
    use base64::Engine as _;
    let mut ops = Vec::new();
    if let Some(raw) = raw_id {
        ops.push(Op {
            op: "delete".into(),
            uri: DATA.into(),
            filter: Some((
                "raw_contact_id = ? AND mimetype = ?".into(),
                vec![raw.to_string(), mime::PHOTO.to_string()],
            )),
            ..Op::default()
        });
    }
    if let Some(bytes) = photo {
        let mut v = Map::new();
        v.insert("mimetype".into(), json!(mime::PHOTO));
        v.insert(
            "data15".into(),
            json!({ "base64": base64::engine::general_purpose::STANDARD.encode(bytes) }),
        );
        let mut op = Op {
            op: "insert".into(),
            uri: DATA.into(),
            ..Op::default()
        };
        match raw_id {
            Some(raw) => {
                v.insert(
                    "raw_contact_id".into(),
                    json!(raw.parse::<i64>().unwrap_or(0)),
                );
            }
            None => op.back = vec![("raw_contact_id".into(), 0)],
        }
        op.values = v;
        ops.push(op);
    }
    ops
}

/// A picture message in a conversation (Android's `content://mms` row).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MmsRow {
    /// Its id.
    pub id: i64,
    /// When (ms; Android keeps seconds).
    pub date: i64,
    /// Sent from this phone.
    pub mine: bool,
    /// Read.
    pub read: bool,
    /// Not fetched yet (its notice, `m_type` 130, kept before the download; Plenty Core 0.34.5): the carrier's
    /// address and the transaction id, for "Tap to download".
    pub waiting: Option<(String, String)>,
}

/// A picture message as Android keeps it (`content://mms/part`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MmsPartRow {
    /// Its id (its bytes are at `content://mms/part/<id>`).
    pub id: i64,
    /// Its type.
    pub content_type: String,
    /// A text part's words.
    pub text: String,
    /// Its file name, as the sender's phone gave it ("" when none).
    pub name: String,
}

/// The query for a conversation's picture messages.
pub fn mms_thread_query(thread: i64) -> Query {
    let t = thread.to_string();
    Query::new(plenty_shell::texting::address::MMS)
        .columns(&["_id", "date", "msg_box", "read", "m_type", "ct_l", "tr_id"])
        .filter("thread_id = ?", &[t.as_str()])
        .order("date ASC")
        .max(5000)
}

/// The texts whose words have `words` in them, or a link when `words` is empty (Search and the Links chip, T1,
/// 0.25.1): their conversations, through [`threads_from_rows`].
pub fn texts_with_query(words: &str) -> Query {
    let q = if words.trim().is_empty() {
        Query::new(plenty_shell::texting::address::SMS).filter(
            "body LIKE ? OR body LIKE ? OR body LIKE ?",
            &["%http://%", "%https://%", "%www.%"],
        )
    } else {
        let like = format!("%{}%", words.trim());
        Query::new(plenty_shell::texting::address::SMS).filter("body LIKE ?", &[like.as_str()])
    };
    q.columns(&["thread_id"]).max(20_000)
}

/// The texts sent or that came from `from` up to `to` (milliseconds, `to` not included; the Dates chip, T1, 0.25.1):
/// their conversations, through [`threads_from_rows`].
pub fn texts_between_query(from: i64, to: i64) -> Query {
    let (a, b) = (from.to_string(), to.to_string());
    Query::new(plenty_shell::texting::address::SMS)
        .filter("date >= ? AND date < ?", &[a.as_str(), b.as_str()])
        .columns(&["thread_id"])
        .max(20_000)
}

/// The picture messages in the same days as [`texts_between_query`] (Android keeps their dates in seconds).
pub fn mms_between_query(from: i64, to: i64) -> Query {
    let a = (from / 1000).to_string();
    let b = to.saturating_add(999).div_euclid(1000).to_string();
    Query::new(plenty_shell::texting::address::MMS)
        .filter("date >= ? AND date < ?", &[a.as_str(), b.as_str()])
        .columns(&["thread_id"])
        .max(20_000)
}

/// Every conversation with a picture message in it (the Pictures chip, T1, 0.25.1).
pub fn mms_threads_query() -> Query {
    Query::new(plenty_shell::texting::address::MMS)
        .columns(&["thread_id"])
        .max(20_000)
}

/// The conversations in [`texts_with_query`]'s or [`mms_threads_query`]'s rows.
pub fn threads_from_rows(rows: &[Row]) -> std::collections::BTreeSet<i64> {
    rows.iter()
        .map(|r| n(r, "thread_id"))
        .filter(|t| *t > 0)
        .collect()
}

/// Picture messages from [`mms_thread_query`]'s rows.
pub fn mms_from_rows(rows: &[Row]) -> Vec<MmsRow> {
    rows.iter()
        .map(|r| MmsRow {
            id: n(r, "_id"),
            date: n(r, "date").saturating_mul(1000),
            mine: n(r, "msg_box") != 1,
            read: n(r, "read") != 0,
            waiting: (n(r, "m_type") == 130 && !s(r, "ct_l").is_empty())
                .then(|| (s(r, "ct_l"), s(r, "tr_id"))),
        })
        .collect()
}

/// The query for a picture message's parts.
pub fn mms_parts_query(mms_id: i64) -> Query {
    let m = mms_id.to_string();
    Query::new(plenty_shell::texting::address::MMS_PARTS)
        .columns(&["_id", "ct", "text", "cl"])
        .filter("mid = ?", &[m.as_str()])
        .max(50)
}

/// Parts from [`mms_parts_query`]'s rows.
pub fn mms_parts_from_rows(rows: &[Row]) -> Vec<MmsPartRow> {
    rows.iter()
        .map(|r| MmsPartRow {
            id: n(r, "_id"),
            content_type: s(r, "ct"),
            text: s(r, "text"),
            name: s(r, "cl"),
        })
        .collect()
}

/// A picture message's own row, for Android's store: `mailbox` 1 inbox, 2 sent, 4 outbox.
pub fn mms_values(
    thread: i64,
    date_ms: i64,
    mailbox: i64,
    read: bool,
    transaction: &str,
) -> Map<String, Value> {
    let mut v = Map::new();
    v.insert("thread_id".into(), json!(thread));
    v.insert("date".into(), json!(date_ms / 1000));
    v.insert("date_sent".into(), json!(date_ms / 1000));
    v.insert("msg_box".into(), json!(mailbox));
    v.insert("read".into(), json!(i64::from(read)));
    v.insert("seen".into(), json!(1));
    // m-send-req (128) for ours, m-retrieve-conf (132) for theirs
    v.insert("m_type".into(), json!(if mailbox == 1 { 132 } else { 128 }));
    v.insert("v".into(), json!(18));
    v.insert(
        "ct_t".into(),
        json!("application/vnd.wap.multipart.related"),
    );
    v.insert("tr_id".into(), json!(transaction));
    v.insert("text_only".into(), json!(0));
    v
}

/// An address row for a picture message: `from` (137) or `to` (151).
pub fn mms_addr_values(number: &str, from: bool) -> Map<String, Value> {
    let mut v = Map::new();
    v.insert("address".into(), json!(number));
    v.insert("type".into(), json!(if from { 137 } else { 151 }));
    v.insert("charset".into(), json!(106));
    v
}

/// A part's row (its bytes are written after, to the address the insert gives).
pub fn mms_part_values(p: &talk::mms::Part, seq: usize) -> Map<String, Value> {
    let mut v = Map::new();
    v.insert("seq".into(), json!(seq));
    v.insert("ct".into(), json!(p.content_type));
    let name = if p.name.is_empty() {
        format!("part{seq}")
    } else {
        p.name.clone()
    };
    v.insert("name".into(), json!(name));
    v.insert("cl".into(), json!(name));
    if let Some(t) = p.text() {
        v.insert("chset".into(), json!(106));
        v.insert("text".into(), json!(t));
    }
    v
}

/// Bytes as the shell's base64 (a stream to write).
pub fn base64_of(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Bytes from the shell's base64 (a stream read, a blob).
pub fn unbase64(text: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .ok()
}

/// The ops that delete a contact from Android (each of its raw contacts; Android tells the accounts).
pub fn delete_ops(raw: &[String]) -> Vec<Op> {
    raw.iter()
        .map(|r| Op {
            op: "delete".into(),
            uri: RAW.into(),
            filter: Some(("_id = ?".into(), vec![r.clone()])),
            ..Op::default()
        })
        .collect()
}

/// The batch that saves an edited contact in its raw contact: the kinds this app writes are replaced, every other
/// kind (anything an account holds that isn't listed) is left untouched (handover §6.2 item 8).
pub fn update_ops(raw_id: &str, c: &Contact, groups: &BTreeMap<String, i64>) -> Vec<Op> {
    let marks: Vec<String> = mime::WRITTEN.iter().map(|_| "?".to_string()).collect();
    let mut args = vec![raw_id.to_string()];
    args.extend(mime::WRITTEN.iter().map(|m| (*m).to_string()));
    let mut star = Map::new();
    star.insert("starred".into(), json!(i64::from(c.starred)));
    let mut ops = vec![
        Op {
            op: "delete".into(),
            uri: DATA.into(),
            filter: Some((
                format!("raw_contact_id = ? AND mimetype IN ({})", marks.join(",")),
                args,
            )),
            ..Op::default()
        },
        Op {
            op: "update".into(),
            uri: RAW.into(),
            values: star,
            filter: Some(("_id = ?".into(), vec![raw_id.to_string()])),
            ..Op::default()
        },
    ];
    for mut v in data_rows(c, groups) {
        v.insert(
            "raw_contact_id".into(),
            json!(raw_id.parse::<i64>().unwrap_or(0)),
        );
        ops.push(Op {
            op: "insert".into(),
            uri: DATA.into(),
            values: v,
            ..Op::default()
        });
    }
    ops
}

/// The call log's rows (`PlentyTelecom.callLog`'s JSON) as calls for the list.
pub fn calls_from_log(json_text: &str, day_of: impl Fn(i64) -> i64) -> Vec<talk::calls::Row> {
    let rows = plenty_shell::rows::parse_rows(json_text);
    rows.iter()
        .map(|r| talk::calls::Row {
            id: s(r, "id"),
            number: s(r, "number"),
            name: {
                let name = s(r, "name");
                if name.trim().is_empty() {
                    s(r, "number")
                } else {
                    name
                }
            },
            kind: n(r, "type"),
            start: n(r, "start"),
            duration: n(r, "duration").max(0),
            day: day_of(n(r, "start")),
            sim: s(r, "sim"),
            unknown: s(r, "name").trim().is_empty(),
        })
        .collect()
}

/// The query for a conversation list (Android's simple conversations view).
pub fn conversations_query() -> Query {
    Query::new(plenty_shell::texting::address::CONVERSATIONS)
        .columns(&[
            "_id",
            "date",
            "message_count",
            "recipient_ids",
            "snippet",
            "read",
        ])
        .order("date DESC")
        .max(5000)
}

/// The query for the numbers behind recipient ids.
pub fn canonical_query() -> Query {
    Query::new(plenty_shell::texting::address::CANONICAL)
        .columns(&["_id", "address"])
        .max(20_000)
}

/// A conversation in Messages.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Conversation {
    /// Android's thread id.
    pub thread: i64,
    /// Who it's with.
    pub numbers: Vec<String>,
    /// The last words.
    pub snippet: String,
    /// When (ms).
    pub date: i64,
    /// Read.
    pub read: bool,
    /// How many of its texts haven't been read (0 when unknown): the unread badge (Plenty Core 0.34.1).
    pub unread: usize,
}

/// The conversations, with their numbers from the canonical addresses.
pub fn conversations_from_rows(rows: &[Row], canonical: &[Row]) -> Vec<Conversation> {
    let addr: BTreeMap<String, String> = canonical
        .iter()
        .map(|r| (s(r, "_id"), s(r, "address")))
        .collect();
    rows.iter()
        // a conversation whose texts are all gone (Android keeps the empty thread) isn't listed: it showed blank and
        // opened empty
        .filter(|r| match r.get("message_count") {
            Some(Value::Number(_) | Value::String(_)) => n(r, "message_count") > 0,
            _ => true,
        })
        .map(|r| Conversation {
            thread: n(r, "_id"),
            numbers: s(r, "recipient_ids")
                .split_whitespace()
                .filter_map(|id| addr.get(id).cloned())
                .collect(),
            snippet: s(r, "snippet"),
            date: n(r, "date"),
            read: n(r, "read") == 1,
            unread: 0,
        })
        .collect()
}

/// The query for the texts not read yet (only their conversation): each conversation's unread count.
pub fn unread_query() -> Query {
    Query::new(plenty_shell::texting::address::SMS)
        .columns(&["thread_id"])
        .filter("read = ?", &["0"])
        .max(20_000)
}

/// Counts each conversation's unread texts from [`unread_query`]'s rows.
pub fn count_unread(convs: &mut [Conversation], rows: &[Row]) {
    let mut by: BTreeMap<i64, usize> = BTreeMap::new();
    for r in rows {
        *by.entry(n(r, "thread_id")).or_default() += 1;
    }
    for c in convs.iter_mut() {
        c.unread = by.get(&c.thread).copied().unwrap_or(0);
    }
}

/// The query for one conversation's texts, oldest first.
pub fn thread_texts_query(thread: i64) -> Query {
    let t = thread.to_string();
    Query::new(plenty_shell::texting::address::SMS)
        .columns(&[
            "_id",
            "thread_id",
            "address",
            "type",
            "body",
            "date",
            "read",
            "sub_id",
            "status",
        ])
        .filter("thread_id = ?", &[t.as_str()])
        .order("date ASC")
        .max(20_000)
}

/// A `tel:`, `sms:`, `smsto:`, `mms:` or `mmsto:` link's number (or numbers, with commas) and the words in its
/// `body`, as another app hands them (`smsto:0412%20345%20678?body=On%20my%20way`), both decoded.
pub fn link_parts(link: &str) -> (String, String) {
    let rest = link.split_once(':').map_or(link, |(_, r)| r);
    let rest = rest.trim_start_matches("//");
    let (number, query) = rest.split_once('?').unwrap_or((rest, ""));
    let body = query
        .split('&')
        .find_map(|kv| kv.strip_prefix("body="))
        .map(decode)
        .unwrap_or_default();
    (decode(number).replace(';', ",").trim().to_string(), body)
}

/// Percent decoding (`%20` is a space; a `+` is kept, as a number's country start).
fn decode(s: &str) -> String {
    let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        if c == b'%' {
            if let (Some(h), Some(l)) = (
                b.get(i + 1).copied().and_then(hex),
                b.get(i + 2).copied().and_then(hex),
            ) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Texts from SMS rows.
pub fn texts_from_rows(rows: &[Row]) -> Vec<Text> {
    rows.iter()
        .map(|r| Text {
            id: n(r, "_id"),
            thread: n(r, "thread_id"),
            address: s(r, "address"),
            kind: n(r, "type"),
            body: s(r, "body"),
            date: n(r, "date"),
            read: n(r, "read") == 1,
            sim: n(r, "sub_id"),
        })
        .collect()
}

/// Each text's delivery status by its id (`status`: -1 none, 0 arrived, 32 pending, 64 failed), from
/// [`thread_texts_query`]'s rows; -1 where the row doesn't say (0.25.0, the line under a sent text).
pub fn text_delivery(rows: &[Row]) -> std::collections::HashMap<i64, i64> {
    rows.iter()
        .map(|r| {
            let status = match r.get("status") {
                Some(Value::Number(x)) => x.as_i64(),
                Some(Value::String(x)) => x.parse().ok(),
                _ => None,
            };
            (n(r, "_id"), status.unwrap_or(-1))
        })
        .collect()
}

/// The row a text that arrived is kept as, in Android's inbox (the default texting app keeps it itself).
pub fn inbox_values(t: &plenty_shell::telecom::SmsIn) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("address".into(), json!(t.address));
    m.insert("body".into(), json!(t.body));
    m.insert("date".into(), json!(t.date));
    m.insert("date_sent".into(), json!(t.sent));
    m.insert("read".into(), json!(0));
    m.insert("seen".into(), json!(0));
    m.insert("type".into(), json!(plenty_shell::texting::sms_box::INBOX));
    if t.sub >= 0 {
        m.insert("sub_id".into(), json!(t.sub));
    }
    m
}

/// The row a text being sent is kept as (the outbox until Android says it went).
pub fn outbox_values(
    address: &str,
    body: &str,
    now: i64,
    sub: i64,
    thread: i64,
) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("address".into(), json!(address));
    m.insert("body".into(), json!(body));
    m.insert("date".into(), json!(now));
    m.insert("read".into(), json!(1));
    m.insert("seen".into(), json!(1));
    m.insert("type".into(), json!(plenty_shell::texting::sms_box::OUTBOX));
    if thread > 0 {
        m.insert("thread_id".into(), json!(thread));
    }
    if sub >= 0 {
        m.insert("sub_id".into(), json!(sub));
    }
    m
}

/// A new contact group in an account (0.20.4 made "Emergency contacts" in the contact's own account).
pub fn group_values(title: &str, account_name: &str, account_type: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("title".into(), json!(title));
    let none = |s: &str| if s.is_empty() { Value::Null } else { json!(s) };
    m.insert("account_name".into(), none(account_name));
    m.insert("account_type".into(), none(account_type));
    m.insert("group_visible".into(), json!(1));
    m
}

/// Puts a contact in a group (in its first raw contact), or takes it out of it (in every raw contact).
pub fn membership_ops(raw: &[String], group: i64, on: bool) -> Vec<Op> {
    if on {
        let Some(first) = raw.first() else {
            return Vec::new();
        };
        let mut v = data_values(mime::GROUP, &[("data1", json!(group))]);
        v.insert(
            "raw_contact_id".into(),
            json!(first.parse::<i64>().unwrap_or(0)),
        );
        return vec![Op {
            op: "insert".into(),
            uri: DATA.into(),
            values: v,
            ..Op::default()
        }];
    }
    raw.iter()
        .map(|r| Op {
            op: "delete".into(),
            uri: DATA.into(),
            filter: Some((
                "raw_contact_id = ? AND mimetype = ? AND data1 = ?".into(),
                vec![r.clone(), mime::GROUP.into(), group.to_string()],
            )),
            ..Op::default()
        })
        .collect()
}

/// A contact's own ringtone (Android's `custom_ringtone`, which Android's call ringing plays), or the phone's again.
pub fn ringtone_values(uri: Option<&str>) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(
        "custom_ringtone".into(),
        uri.map_or(Value::Null, |u| json!(u)),
    );
    m
}

/// Birthdays of these contacts (for Plenty Calendar's birthdays).
pub fn birthdays(contacts: &[PhoneContact]) -> Vec<(String, String)> {
    contacts
        .iter()
        .filter_map(|c| {
            c.contact
                .dates
                .iter()
                .find(|d| d.kind == event_type::BIRTHDAY)
                .map(|d| (c.contact.display(false), d.value.clone()))
        })
        .collect()
}

/// Android's touch exploration (TalkBack and other screen readers), from its secure settings (0.25.4: a message
/// with Undo stays up until it's used while one is on).
pub fn screen_reader_query() -> Query {
    Query::new("content://settings/secure")
        .columns(&["name", "value"])
        .filter("name=?", &["touch_exploration_enabled"])
        .max(1)
}

/// Whether [`screen_reader_query`]'s rows say a screen reader is on ("1").
pub fn screen_reader_on(rows: &[Row]) -> bool {
    rows.iter().any(|r| match r.get("value") {
        Some(Value::String(s)) => s.trim() == "1",
        Some(Value::Number(n)) => n.as_i64() == Some(1),
        _ => false,
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_number_is_looked_up_as_android_takes_it() {
        let q = phone_lookup_query(" +61 400 700 001 ");
        assert_eq!(
            q.uri,
            "content://com.android.contacts/phone_lookup/%2B61%20400%20700%20001"
        );
        assert_eq!(
            q.columns,
            ["display_name", "lookup", "_id", "starred"].map(String::from)
        );
        let mut r = Row::new();
        r.insert("display_name".into(), json!("Sam Testperson1"));
        assert_eq!(
            name_from_lookup(&[r.clone()]).as_deref(),
            Some("Sam Testperson1")
        );
        assert_eq!(name_from_lookup(&[]), None);
        // the person for a notice, from the same row
        let bare = person_from_lookup(&[r.clone()], "0400 700 001").unwrap();
        assert_eq!(bare.lookup, "");
        assert_eq!(bare.uri().as_deref(), Some("tel:0400700001"));
        r.insert("lookup".into(), json!("0r7-ABC 1"));
        r.insert("_id".into(), json!(7));
        r.insert("starred".into(), json!(1));
        let p = person_from_lookup(&[r.clone()], "0400 700 001").unwrap();
        assert_eq!(p.name, "Sam Testperson1");
        assert_eq!(
            p.lookup,
            "content://com.android.contacts/contacts/lookup/0r7-ABC%201/7"
        );
        assert!(p.starred);
        r.insert("starred".into(), json!("0"));
        assert!(!person_from_lookup(&[r], "0400").unwrap().starred);
        assert_eq!(person_from_lookup(&[], "0400"), None);
        let mut ids = Row::new();
        ids.insert("contact_id".into(), json!(7));
        assert!(contact_ids(&[ids]).contains("7"));
    }

    use super::*;

    /// A contact with every kind of row, many of them, and a photo.
    fn big_contact(n: usize) -> Contact {
        let labelled = |value: String| Labelled {
            value,
            kind: 2,
            label: String::new(),
        };
        Contact {
            given: "Sam".into(),
            family: "Testperson".into(),
            phones: (0..n).map(|i| labelled(format!("04915{i:05}"))).collect(),
            emails: (0..n)
                .map(|i| labelled(format!("sam{i}@example.org")))
                .collect(),
            addresses: (0..n / 2)
                .map(|i| Address {
                    street: format!("{i} Example Street"),
                    city: "Exampleton".into(),
                    ..Address::default()
                })
                .collect(),
            photo: Some(vec![0xFF; 200_000]),
            ..Contact::default()
        }
    }

    #[test]
    fn a_big_contact_is_written_in_parts_android_takes() {
        let c = big_contact(250);
        let ops = insert_ops_marked(&c, &BTreeMap::new(), ("", ""), "other-1");
        assert!(ops.len() > 500, "{}", ops.len());
        // the mark goes with the raw contact, in the first part
        assert_eq!(ops[1].values["mimetype"], mime::MARK);
        let parts: Vec<Vec<Op>> = ops
            .get(OPS_MAX..)
            .unwrap()
            .chunks(OPS_MAX)
            .map(|p| rebased(p, "40"))
            .collect();
        assert!(parts.iter().all(|p| p.len() <= OPS_MAX));
        for op in parts.iter().flatten() {
            assert!(op.back.is_empty());
            assert_eq!(op.values["raw_contact_id"], 40);
        }
        // the same number twice is one row
        let mut twice = big_contact(1);
        twice.phones.push(twice.phones[0].clone());
        let rows = data_rows(&twice, &BTreeMap::new());
        let phones = rows.iter().filter(|r| r["mimetype"] == mime::PHONE).count();
        assert_eq!(phones, 1);
    }

    #[test]
    fn links_from_other_apps() {
        assert_eq!(
            link_parts("smsto:0412%20345%20678?body=On%20my%20way"),
            ("0412 345 678".to_string(), "On my way".to_string())
        );
        assert_eq!(
            link_parts("tel:+61412345678"),
            ("+61412345678".to_string(), String::new())
        );
        assert_eq!(
            link_parts("sms:0412345678;0298765432").0,
            "0412345678,0298765432"
        );
        assert_eq!(link_parts("sms://0412345678").0, "0412345678");
        assert_eq!(link_parts("smsto:%E2%9C%93").0, "\u{2713}");
        assert_eq!(link_parts("tel:12%").0, "12%");
    }

    fn row(v: Value) -> Row {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn groups_memberships_and_ringtones() {
        let g = group_values("Emergency contacts", "", "");
        assert_eq!(g["account_name"], Value::Null);
        let on = membership_ops(&["40".into(), "41".into()], 9, true);
        assert_eq!(on.len(), 1);
        assert_eq!(on[0].values["raw_contact_id"], json!(40));
        assert_eq!(on[0].values["data1"], json!(9));
        let off = membership_ops(&["40".into(), "41".into()], 9, false);
        assert_eq!(off.len(), 2);
        assert_eq!(off[1].filter.as_ref().unwrap().1[0], "41");
        assert!(membership_ops(&[], 9, true).is_empty());
        assert_eq!(ringtone_values(None)["custom_ringtone"], Value::Null);
        assert_eq!(
            ringtone_values(Some("content://r"))["custom_ringtone"],
            json!("content://r")
        );
    }

    #[test]
    fn contacts_from_androids_data_rows() {
        let groups: BTreeMap<i64, String> = [(7, "Family".to_string())].into_iter().collect();
        let rows = vec![
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "lookup": "0r4-ABC", "mimetype": mime::NAME, "starred": 1, "account_name": "jess@example.com", "account_type": "com.google", "data1": "Jess Lee", "data2": "Jess", "data3": "Lee"}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::PHONE, "data1": "0400 111 222", "data2": 2, "data3": null}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::EMAIL, "data1": "jess@example.com", "data2": 1}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::EVENT, "data1": "1990-03-02", "data2": 3}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::GROUP, "data1": 7}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::ORG, "data1": "Acme", "data4": "Builder"}),
            ),
            row(
                json!({"contact_id": 9, "raw_contact_id": 90, "lookup": "k9", "mimetype": mime::NAME, "data1": "Bob"}),
            ),
        ];
        let c = contacts_from_rows(&rows, &groups);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].lookup, "0r4-ABC");
        assert_eq!(c[0].contact.display(false), "Jess Lee");
        assert!(c[0].contact.starred);
        assert_eq!(c[0].contact.phones[0].kind, 2);
        assert_eq!(c[0].contact.birthday(), Some("1990-03-02"));
        assert_eq!(c[0].contact.groups, vec!["Family".to_string()]);
        assert_eq!(c[0].contact.company, "Acme");
        assert_eq!(c[0].account_type, "com.google");
        assert_eq!(c[1].contact.given, "Bob");
        assert_eq!(
            birthdays(&c),
            vec![("Jess Lee".to_string(), "1990-03-02".to_string())]
        );
    }

    #[test]
    fn a_number_kept_twice_shows_once_and_new_contacts_go_to_an_account() {
        let rows = vec![
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "lookup": "k4", "mimetype": mime::NAME, "data2": "Sam"}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::PHONE, "data1": "0400 111 222", "data2": 1}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 41, "mimetype": mime::PHONE, "data1": "+61400111222", "data2": 1}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 41, "mimetype": mime::EMAIL, "data1": "sam@example.com"}),
            ),
            row(
                json!({"contact_id": 4, "raw_contact_id": 40, "mimetype": mime::EMAIL, "data1": "Sam@Example.com "}),
            ),
        ];
        let c = contacts_from_rows(&rows, &BTreeMap::new());
        assert_eq!(c[0].contact.phones.len(), 1);
        assert_eq!(c[0].contact.emails.len(), 1);
        assert_eq!(c[0].raw, vec!["40".to_string(), "41".to_string()]);
        let ops = insert_ops_in(
            &c[0].contact,
            &BTreeMap::new(),
            ("sam@example.com", "com.google"),
        );
        assert_eq!(ops[0].values["account_type"], json!("com.google"));
        assert_eq!(ops[0].values["account_name"], json!("sam@example.com"));
        let here = insert_ops(&c[0].contact, &BTreeMap::new());
        assert_eq!(here[0].values["account_type"], Value::Null);
    }

    #[test]
    fn a_contact_back_to_rows_and_batches() {
        let c = Contact {
            given: "Sam".into(),
            phones: vec![Labelled {
                value: "0400".into(),
                kind: 2,
                label: String::new(),
            }],
            groups: vec!["Family".into(), "Gone".into()],
            starred: true,
            ..Contact::default()
        };
        let groups: BTreeMap<String, i64> = [("Family".to_string(), 7)].into_iter().collect();
        let rows = data_rows(&c, &groups);
        assert_eq!(rows.len(), 3);
        let ops = insert_ops(&c, &groups);
        assert_eq!(ops.len(), 4);
        assert_eq!(ops[1].back, vec![("raw_contact_id".to_string(), 0)]);
        let ops = update_ops("40", &c, &groups);
        assert_eq!(ops[0].op, "delete");
        assert_eq!(ops[2].values.get("raw_contact_id"), Some(&json!(40)));
        // only the kinds this app writes are replaced
        assert!(ops[0]
            .filter
            .as_ref()
            .map(|(w, a)| w.contains("mimetype IN") && a.len() == 1 + mime::WRITTEN.len())
            .unwrap_or(false));
    }

    #[test]
    fn calls_and_conversations() {
        let log = r#"[{"id":"5","number":"0400 111 222","name":"","type":3,"start":86400000,"duration":0,"sim":"1","new":true}]"#;
        let c = calls_from_log(log, |ms| ms / 86_400_000);
        assert_eq!(c[0].name, "0400 111 222");
        assert!(c[0].unknown);
        assert_eq!(c[0].day, 1);
        let conv = conversations_from_rows(
            &[row(
                json!({"_id": 3, "recipient_ids": "11 12", "snippet": "hi", "date": 5, "read": 0}),
            )],
            &[
                row(json!({"_id": 11, "address": "0400"})),
                row(json!({"_id": 12, "address": "0411"})),
            ],
        );
        assert_eq!(
            conv[0].numbers,
            vec!["0400".to_string(), "0411".to_string()]
        );
        assert!(!conv[0].read);
        // two unread texts in it, one in another conversation
        let mut counted = conv.clone();
        count_unread(
            &mut counted,
            &[
                row(json!({"thread_id": 3})),
                row(json!({"thread_id": 3})),
                row(json!({"thread_id": 8})),
            ],
        );
        assert_eq!(counted[0].unread, 2);
        // an empty thread Android kept isn't a conversation
        assert!(conversations_from_rows(
            &[row(
                json!({"_id": 4, "recipient_ids": "11", "snippet": "", "date": 6, "read": 1, "message_count": 0})
            )],
            &[row(json!({"_id": 11, "address": "0400"}))],
        )
        .is_empty());
        let t = texts_from_rows(&[row(
            json!({"_id": 9, "thread_id": 3, "address": "0400", "type": 1, "body": "hi", "date": 2, "read": 1, "sub_id": 1}),
        )]);
        assert_eq!(t[0].body, "hi");
        let incoming = plenty_shell::telecom::SmsIn {
            address: "0400".into(),
            body: "hi".into(),
            date: 2,
            sent: 1,
            sub: -1,
            centre: String::new(),
        };
        let v = inbox_values(&incoming);
        assert_eq!(v.get("type"), Some(&json!(1)));
        assert!(v.get("sub_id").is_none());
        assert_eq!(
            outbox_values("0400", "hi", 5, 1, 3).get("type"),
            Some(&json!(4))
        );
    }

    #[test]
    fn photos_and_deletes() {
        let ops = photo_ops(Some("12"), Some(&[1, 2, 3]));
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].op, "delete");
        assert_eq!(ops[1].values["raw_contact_id"], 12);
        assert_eq!(ops[1].values["data15"]["base64"], "AQID");
        let new = photo_ops(None, Some(&[1]));
        assert_eq!(new.len(), 1);
        assert_eq!(new[0].back, vec![("raw_contact_id".to_string(), 0)]);
        assert!(photo_ops(None, None).is_empty());
        let mut r = Row::new();
        r.insert("data15".into(), json!("AQID"));
        assert_eq!(photo_from_rows(&[r]), Some(vec![1, 2, 3]));
        assert_eq!(delete_ops(&["5".into()])[0].uri, RAW);
    }

    #[test]
    fn picture_message_rows() {
        let mut r = Row::new();
        r.insert("_id".into(), json!(4));
        r.insert("date".into(), json!(1_797_377_400));
        r.insert("msg_box".into(), json!(1));
        r.insert("read".into(), json!(0));
        let m = mms_from_rows(&[r.clone()]);
        assert_eq!(m[0].date, 1_797_377_400_000);
        assert!(!m[0].mine && !m[0].read);
        assert_eq!(m[0].waiting, None);
        // a notice kept before its download: "Tap to download"
        r.insert("m_type".into(), json!(130));
        r.insert("ct_l".into(), json!("http://mms.example/1"));
        r.insert("tr_id".into(), json!("T9"));
        assert_eq!(
            mms_from_rows(&[r])[0].waiting,
            Some(("http://mms.example/1".to_string(), "T9".to_string()))
        );
        let v = mms_values(9, 1_797_377_400_123, 4, true, "T1");
        assert_eq!(v["date"], 1_797_377_400);
        assert_eq!(v["m_type"], 128);
        assert_eq!(mms_addr_values("0412", true)["type"], 137);
        let text = talk::mms::Part {
            content_type: "text/plain".into(),
            name: String::new(),
            data: b"Hi".to_vec(),
        };
        let pv = mms_part_values(&text, 0);
        assert_eq!(pv["text"], "Hi");
        assert_eq!(pv["name"], "part0");
    }
}
