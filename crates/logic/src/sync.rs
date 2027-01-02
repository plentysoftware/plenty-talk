//! Plenty Connect, Sync with another device and sync through a folder (handover §9.2) for records that live in
//! Android's own stores. Contacts, the call log and texts stay where Android keeps them, so the app keeps a mirror of
//! their records in Plenty Core's store, under the ids other phones know them by:
//!
//! 1. [`scan`]: Android's records into the mirror (a change becomes a change to send; one gone, a delete);
//! 2. a round: Plenty Core's engine ([`Source`]) or the phone and folder runner ([`Phones`]) on the mirror;
//! 3. [`write_back`]: whatever the round brought, written into Android's stores (calls and texts only while the app
//!    holds both roles, as 0.20.4).
//!
//! Records are 0.20.4's (`records`); contacts in groups kept on this phone are never sent; the own "This is a scam"
//! numbers travel in `scam-reports`.

use std::collections::BTreeMap;
use std::io::Read;

use plenty_model::record::Change;
/// A record as the server sends it.
pub use plenty_model::record::Record as SyncRecord;
use plenty_model::source::{FileHash, Pending, RestoreApp, SourceError, SyncSource};
use plenty_shell::rows::{Op, Query, Row};
use plenty_store::Store;
use plenty_sync::phone::core::{Records, Store as PhoneStore};
use serde_json::{json, Map, Value};
use talk::records::{self, Call, NoteField};

use crate::kept::{coll, Kept};
use crate::rows;

/// The collections that sync (with paired phones and the folder, all four).
pub const COLLECTIONS: [&str; 4] = [
    records::CONTACTS,
    records::CALLS,
    records::MESSAGES,
    coll::SCAM,
];

/// What every Plenty Connect round syncs: contacts, calls and texts (0.20.4's three).
pub const CONNECT: [&str; 3] = [records::CONTACTS, records::CALLS, records::MESSAGES];

/// Scam reports, in a Plenty Connect round of their own, only once the server keeps them (its hello lists
/// `scam-reports`; Plenty Connect 0.34.0 doesn't). Until then they wait on this phone and the rest syncs, with no
/// problem shown. Their own round leaves the other three's pull mark the same either way.
pub const SCAM_ONLY: [&str; 1] = [coll::SCAM];

/// Whether the server's hello lists this collection (`collections`, as names or `{"name": ...}`); no hello, no.
pub fn server_has(hello: Option<&Value>, collection: &str) -> bool {
    hello
        .and_then(|h| h.get("collections"))
        .and_then(Value::as_array)
        .is_some_and(|a| {
            a.iter().any(|x| {
                x.as_str().or_else(|| x.get("name").and_then(Value::as_str)) == Some(collection)
            })
        })
}

/// Whether the server's hello lists `feature` (Plenty Connect 0.36.3's `my-card` and `card-links`).
pub fn server_feature(hello: Option<&Value>, feature: &str) -> bool {
    hello
        .and_then(|h| h.get("features"))
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(feature)))
}

/// What the person turned off under Settings › Plenty Connect › What this app sends (Standard §8.3: one switch per
/// kind, honoured by Plenty Connect, Sync with another device and the folder alike). Its own file, so a round in the
/// background never writes over a switch just turned.
pub const SENDS_FILE: &str = "talk_sends";

/// Whether this kind (`contacts`, `calls`, `messages`) syncs (on until turned off).
pub fn sends(k: &Kept, collection: &str) -> bool {
    k.get(SENDS_FILE, collection)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Turns a kind's syncing on or off.
pub fn set_sends(k: &mut Kept, collection: &str, on: bool) {
    k.set(SENDS_FILE, collection, json!(on));
}

/// The collections a round carries: these, less the kinds turned off.
pub fn sending<'a>(k: &Kept, collections: &[&'a str]) -> Vec<&'a str> {
    collections
        .iter()
        .copied()
        .filter(|c| sends(k, c))
        .collect()
}

/// The job that runs a Plenty Connect round in the background.
pub const JOB: &str = "talk_sync";
/// The job that syncs with paired devices and the folder.
pub const OTHER_JOB: &str = "other_sync";
/// The app's name for phone-to-phone pairing.
pub const APP: &str = "talk";

const IDS_FILE: &str = "talk_sync";

/// What sync needs of the phone (the shell on Android; a fake in tests).
pub trait Stores {
    /// Now (ms).
    fn now(&self) -> i64;
    /// Reads rows.
    fn query(&self, q: &Query) -> Option<Vec<Row>>;
    /// The call log (`PlentyTelecom.callLog`'s JSON).
    fn call_log(&self) -> String;
    /// Adds a call; its id or "".
    fn add_call(&self, json: &str) -> String;
    /// Deletes calls.
    fn delete_calls(&self, ids: &[String]) -> bool;
    /// Adds a row; its address.
    fn insert(&self, uri: &str, values: &Map<String, Value>) -> Option<String>;
    /// A batch of contact changes; each op's new address.
    fn batch(&self, ops: &[Op]) -> Option<Vec<String>>;
    /// [`Stores::batch`], or why Android refused it (Plenty Core 0.34.9's `rows::batch_why`, its words with every
    /// digit hidden).
    fn batch_why(&self, ops: &[Op]) -> Result<Vec<String>, String> {
        self.batch(ops)
            .ok_or_else(|| "Android refused the change".to_string())
    }
    /// Deletes rows.
    fn delete(&self, uri: &str, filter: &str, args: &[&str]) -> bool;
    /// The conversation for a number.
    fn thread_for(&self, number: &str) -> Option<i64>;
    /// The app is the default phone and texting app (it may write calls and texts).
    fn holds_both(&self) -> bool;
    /// A line for the phone's log (counts only, never a number or a name).
    fn log(&self, _line: &str) {}
    /// Adds many calls at once (Plenty Core 0.34.6's bulk insert, `telecom::add_calls`): each one's id in order
    /// (an existing one's id for a call already there), None for one that isn't a call; None for all when the app
    /// may not write the call log or the phone can't add them together (then each is added on its own).
    fn add_calls(&self, _json: &str) -> Option<Vec<Option<String>>> {
        None
    }
    /// Adds many texts at once (`texting::add_texts`), the same way as [`Stores::add_calls`].
    fn add_texts(&self, _json: &str) -> Option<Vec<Option<String>>> {
        None
    }
    /// The account new contacts go in (name, type), the phone's default (Plenty Core 0.34.6); both "" for the
    /// phone itself. A contact put in no account where the default is Google may be refused or hidden (Android 16).
    fn contact_account(&self) -> (String, String) {
        (String::new(), String::new())
    }
    /// Whether a contact new here from Plenty Connect goes into Talk's own store, not the phone's list (0.25.8: the
    /// app's answer is yes; the tests' stand-ins for Android's lists say no unless they're about it).
    fn contacts_in_talk(&self) -> bool {
        false
    }
}

/// What came from elsewhere (Plenty Connect, another phone, the folder) and isn't in Android's stores yet (0.24.6):
/// counted each time the mirror is written back. Contacts wait while the app may not write contacts (or Android
/// refused them), calls and texts until the app is the default phone and texting app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Waiting {
    /// Contacts not written yet.
    pub contacts: usize,
    /// Calls not written yet.
    pub calls: usize,
    /// Texts not written yet.
    pub texts: usize,
}

impl Waiting {
    /// All of them.
    pub fn total(&self) -> usize {
        self.contacts + self.calls + self.texts
    }
    fn add(&mut self, collection: &str) {
        match collection {
            records::CONTACTS => self.contacts += 1,
            records::CALLS => self.calls += 1,
            records::MESSAGES => self.texts += 1,
            _ => {}
        }
    }
}

/// What the last write back couldn't write (0.24.6's safety net): nothing until a write back has counted.
pub fn waiting(k: &Kept) -> Waiting {
    let n = |key: &str| {
        k.get(IDS_FILE, "waiting")
            .and_then(|v| v.get(key).and_then(Value::as_u64))
            .unwrap_or(0) as usize
    };
    Waiting {
        contacts: n("contacts"),
        calls: n("calls"),
        texts: n("texts"),
    }
}

/// What's waiting, in words for Plenty Connect's pages and the join's Got it page (Plenty Core 0.34.6's
/// `SyncApp::waiting`): "12 contacts, 40 calls and 120 texts from Plenty Connect are waiting." and what brings them
/// in. None when nothing is.
pub fn waiting_words(w: Waiting, app: &str) -> Option<String> {
    waiting_words_for(w, app, false)
}

/// [`waiting_words`], knowing whether the app may write contacts now (0.25.0): with the permission held, contacts
/// that wait were refused by Android, and the words say so and never ask for what's already allowed (Declan's 9a,
/// 26 Dec: "Allow Plenty Talk to change your contacts" with Contacts allowed).
pub fn waiting_words_for(w: Waiting, app: &str, contacts_allowed: bool) -> Option<String> {
    if contacts_allowed && w.contacts > 0 && w.calls + w.texts == 0 {
        let key = if w.contacts == 1 {
            "talk_waiting_refused_one"
        } else {
            "talk_waiting_refused"
        };
        return Some(crate::fill(key, &[&crate::bulk::count(w.contacts)]));
    }
    waiting_words_any(w, app)
}

fn waiting_words_any(w: Waiting, app: &str) -> Option<String> {
    let mut parts = Vec::new();
    for (n, one, many) in [
        (w.contacts, "talk_waiting_contact", "talk_waiting_contacts"),
        (w.calls, "talk_waiting_call", "talk_waiting_calls"),
        (w.texts, "talk_waiting_text", "talk_waiting_texts"),
    ] {
        if n == 1 {
            parts.push(crate::w(one));
        } else if n > 1 {
            parts.push(crate::fill(many, &[&n.to_string()]));
        }
    }
    let list = match parts.as_slice() {
        [] => return None,
        [a] => a.clone(),
        [rest @ .., last] => crate::fill("talk_waiting_and", &[&rest.join(", "), last]),
    };
    let one = w.total() == 1;
    let how = match (w.calls + w.texts > 0, one) {
        (true, _) => crate::fill("talk_waiting_roles", &[app]),
        (false, true) => crate::fill("talk_waiting_allow_one", &[app]),
        (false, false) => crate::fill("talk_waiting_allow", &[app]),
    };
    let line = if one {
        "talk_waiting_line_one"
    } else {
        "talk_waiting_line"
    };
    Some(format!("{} {how}", crate::fill(line, &[&list])))
}

/// Whether the mirror holds things still to be written into Android's stores: set when a write back leaves
/// something out (or by 0.24.6's start, [`migrate_0246`]), cleared only by a write back that leaves nothing out. A
/// round with nothing new still writes while it's set, so a pull made before the permissions and roles were given
/// (Talk 0.24.3's join, 24 Dec) is written once they are.
pub fn pending_write(k: &Kept) -> bool {
    k.get(IDS_FILE, "pending_write")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Talk 0.24.6's first start, once: a phone joined to Plenty Connect writes the whole mirror into Android's stores
/// at the next chance (the restore that 0.24.3 pulled but couldn't write, 24 Dec). What's already here (brought in
/// by hand from a backup) is matched, never made again ([`link_same`]). Whether it was set now.
pub fn migrate_0246(k: &mut Kept, joined: bool) -> bool {
    if k.on_in(IDS_FILE, "migrated_0246") {
        return false;
    }
    k.set(IDS_FILE, "migrated_0246", json!(true));
    if joined {
        k.set(IDS_FILE, "pending_write", json!(true));
    }
    let _ = k.save();
    joined
}

/// What the phone allowed at the last write back (writing contacts, the phone role, the texting role), so a waiting
/// write is tried again as soon as that changes, and otherwise at most once an hour.
pub fn should_write(k: &Kept, allowed: [bool; 3], now: i64) -> bool {
    if !pending_write(k) {
        return false;
    }
    let before: Option<[bool; 3]> = k
        .get(IDS_FILE, "wrote_with")
        .and_then(|v| serde_json::from_value(v).ok());
    let at = k
        .get(IDS_FILE, "wrote_at")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    before != Some(allowed) || now - at >= WRITE_AGAIN_MS
}

/// Notes what the phone allowed for the write back that just ran ([`should_write`]).
pub fn wrote_with(k: &mut Kept, allowed: [bool; 3], now: i64) {
    k.set(IDS_FILE, "wrote_with", json!(allowed));
    k.set(IDS_FILE, "wrote_at", json!(now));
    let _ = k.save();
}

/// How long a waiting write rests when nothing the phone allows has changed.
const WRITE_AGAIN_MS: i64 = 60 * 60 * 1000;

/// Local ids (Android's, or a private contact's) and the ids other phones know the records by. A record made here
/// is known by this install's prefix and its local id (`dev_abcdefgh.123`), as 0.20.4's `ConnectPush` named it, so
/// the records 0.20.4 sent are the same records now; the third value is that prefix ("" before joining).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ids(
    BTreeMap<String, String>,
    std::collections::BTreeSet<String>,
    String,
);

impl Ids {
    /// Loads the map.
    pub fn load(k: &Kept) -> Ids {
        Ids(
            k.get(IDS_FILE, "ids")
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default(),
            k.get(IDS_FILE, "seen")
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default(),
            prefix(k),
        )
    }
    /// Keeps the map.
    pub fn save(&self, k: &mut Kept) {
        k.set(IDS_FILE, "ids", json!(self.0));
        k.set(IDS_FILE, "seen", json!(self.1));
    }
    /// The shared id for a local one (this install's prefix and the local id when not linked, as 0.20.4).
    pub fn shared(&self, collection: &str, local: &str) -> String {
        self.0
            .get(&format!("{collection}:{local}"))
            .cloned()
            .unwrap_or_else(|| format!("{}{}", self.2, take(local, 110)))
    }
    /// The local id for a shared one, if this phone has it.
    pub fn local(
        &self,
        collection: &str,
        shared: &str,
        locals: &BTreeMap<String, Value>,
    ) -> Option<String> {
        let prefix = format!("{collection}:");
        self.0
            .iter()
            .find(|(k, v)| *v == shared && k.starts_with(&prefix))
            .map(|(k, _)| k.trim_start_matches(&prefix).to_string())
            .or_else(|| {
                shared
                    .strip_prefix(self.2.as_str())
                    .filter(|_| !self.2.is_empty())
                    .filter(|l| locals.contains_key(*l))
                    .map(str::to_string)
            })
            .or_else(|| locals.contains_key(shared).then(|| shared.to_string()))
    }
    /// The local id a record had here, from its link or from the id made from it; the shared id itself when
    /// neither says (0.25.1, for the bin).
    pub fn went_from(&self, collection: &str, shared: &str) -> String {
        let prefix = format!("{collection}:");
        self.0
            .iter()
            .find(|(k, v)| *v == shared && k.starts_with(&prefix))
            .map(|(k, _)| k.trim_start_matches(&prefix).to_string())
            .or_else(|| {
                shared
                    .strip_prefix(self.2.as_str())
                    .filter(|_| !self.2.is_empty())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| shared.to_string())
    }
    /// Links a shared id to the local id it moved to (0.25.0): the old link goes, so the record has one.
    pub fn relink(&mut self, collection: &str, old: Option<&str>, local: &str, shared: &str) {
        if let Some(old) = old.filter(|o| *o != local) {
            self.drop_link(collection, old);
        }
        self.link(collection, local, shared);
    }
    /// Takes away a local id's link (a contact Android no longer has under that id, 0.25.0).
    pub fn drop_link(&mut self, collection: &str, local: &str) {
        self.0.remove(&format!("{collection}:{local}"));
    }
    /// Links a local id to a shared one.
    pub fn link(&mut self, collection: &str, local: &str, shared: &str) {
        if local != shared {
            self.0
                .insert(format!("{collection}:{local}"), shared.to_string());
        }
    }
    /// The links of one collection the other way round (shared id to local id), made once for a whole list so
    /// [`Ids::local`] isn't a search of every link for each record (0.24.6: a first pull of thousands took minutes).
    /// Where two local ids link to one shared id, the first (as [`Ids::local`] finds it) is kept.
    pub fn reverse(&self, collection: &str) -> std::collections::HashMap<String, String> {
        let prefix = format!("{collection}:");
        let mut out = std::collections::HashMap::new();
        for (k, v) in self.0.range(prefix.clone()..) {
            let Some(local) = k.strip_prefix(&prefix) else {
                break;
            };
            out.entry(v.clone()).or_insert_with(|| local.to_string());
        }
        out
    }
    /// [`Ids::local`] with the links made once ([`Ids::reverse`]).
    pub fn local_in(
        &self,
        reverse: &std::collections::HashMap<String, String>,
        shared: &str,
        locals: &BTreeMap<String, Value>,
    ) -> Option<String> {
        reverse
            .get(shared)
            .cloned()
            .or_else(|| {
                shared
                    .strip_prefix(self.2.as_str())
                    .filter(|_| !self.2.is_empty())
                    .filter(|l| locals.contains_key(*l))
                    .map(str::to_string)
            })
            .or_else(|| locals.contains_key(shared).then(|| shared.to_string()))
    }
}

fn take(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => s.get(..i).unwrap_or(s),
        None => s,
    }
}

/// This install's prefix on Plenty Connect (`dev_abcdefgh.`), "" before joining.
pub fn prefix(k: &Kept) -> String {
    k.get(IDS_FILE, "prefix")
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The person this phone is on Plenty Connect (`per_xxxxxxxx`), kept each round: scam reports go under their id.
pub fn set_person(k: &mut Kept, person: &str) {
    k.set(IDS_FILE, "person", json!(person));
}

/// The person this phone is on Plenty Connect, "" before joining.
pub fn person(k: &Kept) -> String {
    k.get(IDS_FILE, "person")
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Scam reports made before the person was known (their id the digits alone) move to `<person>.scam.<digits>`, the
/// id Plenty Connect keeps them by, before they're first sent; one the person already has there is only dropped.
/// Gives how many moved.
pub fn rekey_scam(st: &Store, person: &str) -> usize {
    if person.is_empty() {
        return 0;
    }
    let all = st.list(coll::SCAM).unwrap_or_default();
    let mut moved = 0;
    for r in all.iter().filter(|r| r.rev == 0 && !r.id.contains('.')) {
        let digits = crate::kept::scam_digits(&r.id, &r.data);
        if digits.is_empty() {
            continue;
        }
        let to = crate::kept::scam_id(person, &digits);
        let there = all.iter().any(|x| x.id == to);
        if (there || st.put(coll::SCAM, &to, r.data.clone(), 0).is_ok())
            && st.forget(coll::SCAM, &r.id).is_ok()
        {
            moved += 1;
        }
    }
    moved
}

/// What a sync round knows of Plenty Connect, kept for the scans: this install's prefix, the people things can be
/// shared with (their ids), and the private contacts that are someone else's shared contacts (never sent as yours).
pub fn set_connect(k: &mut Kept, prefix: &str, people: &[String], theirs: &[String]) {
    k.set(IDS_FILE, "prefix", json!(prefix));
    k.set(IDS_FILE, "people", json!(people));
    k.set(IDS_FILE, "theirs", json!(theirs));
}

fn strings_of(k: &Kept, key: &str) -> Vec<String> {
    k.get(IDS_FILE, key)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Whether a local contact id is one of the private contacts (kept in Plenty Core's store, never in Android's).
pub fn is_private(k: &Kept, local: &str) -> bool {
    k.store.as_ref().is_some_and(|st| {
        st.get(coll::PRIVATE, local)
            .ok()
            .flatten()
            .is_some_and(|r| !r.deleted)
    })
}

/// Each contact's share (`ContactGroups.shareFor`: shared as its shared groups are; a group as itself), by local id.
pub fn shares(k: &Kept, s: &dyn Stores) -> BTreeMap<String, String> {
    let people = strings_of(k, "people");
    let mut out = BTreeMap::new();
    for (local, r) in locals(k, s, records::CONTACTS) {
        if r.get("kind").and_then(Value::as_str) == Some("group") {
            let name = r.get("name").and_then(Value::as_str).unwrap_or("");
            out.insert(local, k.groups.share_of(name));
            continue;
        }
        let groups: Vec<String> = r
            .get("groups")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        out.insert(local, k.groups.share_for(&groups, &people));
    }
    out
}

/// Android's records for one collection, by local id (contacts: the private contacts too).
pub fn locals(k: &Kept, s: &dyn Stores, collection: &str) -> BTreeMap<String, Value> {
    let mut out = BTreeMap::new();
    match collection {
        records::CONTACTS => {
            let groups = s
                .query(&rows::groups_query())
                .map(|r| rows::groups_from_rows(&r))
                .unwrap_or_default();
            let contacts = s
                .query(&rows::contacts_query())
                .map(|r| rows::contacts_from_rows(&r, &groups))
                .unwrap_or_default();
            let colours = k.colours();
            let surname = k.on("start_name_with_surname");
            let pre = prefix(k);
            let mut names: Vec<String> = Vec::new();
            for pc in contacts {
                // contacts in groups kept on this phone are never sent, nor one moved to this phone (0.25.8): it's
                // deleted on Plenty Connect at the next round, as any contact gone from here is
                // nor the copies of Talk's own contacts kept in the phone's list for other apps (0.25.8)
                if pc.contact.groups.iter().any(|g| k.groups.is_local(g))
                    || crate::storage::phone_only(k, &pc.lookup)
                    || crate::storage::is_mirror(k, &pc.lookup)
                {
                    continue;
                }
                let ids: Vec<String> = pc
                    .contact
                    .groups
                    .iter()
                    .map(|g| format!("{pre}{}", records::group_id(g.as_str())))
                    .collect();
                let mut r = records::contact_record(&pc.contact, surname, &ids);
                crate::put(
                    &mut r,
                    "colour",
                    colours
                        .get(&pc.lookup)
                        .map(|c| json!(c))
                        .unwrap_or(Value::Null),
                );
                names.extend(pc.contact.groups.iter().cloned());
                out.insert(pc.contact.id.clone(), r);
            }
            // the private contacts are yours too (0.20.4 sent them), but not the ones shared with you
            let theirs = strings_of(k, "theirs");
            if let Some(st) = &k.store {
                for r in st.list(coll::PRIVATE).unwrap_or_default() {
                    if r.deleted || theirs.contains(&r.id) {
                        continue;
                    }
                    let c = records::contact_from_record(&r.id, &r.data);
                    if c.groups.iter().any(|g| k.groups.is_local(g)) {
                        continue;
                    }
                    let ids: Vec<String> = c
                        .groups
                        .iter()
                        .map(|g| format!("{pre}{}", records::group_id(g.as_str())))
                        .collect();
                    let mut rec = records::contact_record(&c, surname, &ids);
                    let lookup = format!("{}{}", crate::shared::PREFIX, r.id);
                    crate::put(
                        &mut rec,
                        "colour",
                        colours
                            .get(&lookup)
                            .map(|c| json!(c))
                            .unwrap_or(Value::Null),
                    );
                    names.extend(c.groups.iter().cloned());
                    out.insert(r.id.clone(), rec);
                }
            }
            names.sort();
            names.dedup();
            for g in names.iter().filter(|g| !k.groups.is_local(g)) {
                out.insert(records::group_id(g), records::group_record(g));
            }
        }
        records::CALLS => {
            for r in plenty_shell::rows::parse_rows(&s.call_log()) {
                let text = |key: &str| match r.get(key) {
                    Some(Value::String(x)) => x.clone(),
                    Some(Value::Number(n)) => n.to_string(),
                    _ => String::new(),
                };
                let num = |key: &str| r.get(key).and_then(Value::as_i64).unwrap_or(0);
                let c = Call {
                    id: text("id"),
                    number: text("number"),
                    name: text("name"),
                    kind: num("type"),
                    start: num("start"),
                    duration: num("duration"),
                    sim: text("sim"),
                };
                let note = match talk::notes::note(&k.notes, &c.id, c.start) {
                    Some(w) => NoteField::Words(w),
                    None => NoteField::Leave,
                };
                out.insert(c.id.clone(), records::call_record(&c, &note, false));
            }
        }
        records::MESSAGES => {
            let q = Query::new(plenty_shell::texting::address::SMS)
                .columns(&[
                    "_id",
                    "thread_id",
                    "address",
                    "type",
                    "body",
                    "date",
                    "read",
                    "sub_id",
                ])
                .max(100_000);
            for t in s
                .query(&q)
                .map(|r| rows::texts_from_rows(&r))
                .unwrap_or_default()
            {
                if let Some(r) = records::text_record(&t, false) {
                    out.insert(records::text_id(t.id), r);
                }
            }
        }
        _ => {}
    }
    out
}

/// Step 1: Android's records into the mirror. How many changed. Only a record this phone had at the last scan and
/// no longer has is a delete (one that came in and isn't written yet, waiting for the roles, isn't).
pub fn scan(
    st: &Store,
    ids: &mut Ids,
    collection: &str,
    locals: &BTreeMap<String, Value>,
    now: i64,
) -> usize {
    scan_some(
        st,
        ids,
        collection,
        locals,
        now,
        &|_| true,
        &mut std::collections::BTreeSet::new(),
        &mut Vec::new(),
    )
}

/// [`scan`], deleting only the records `may_delete` allows (an app that leaves Android's stores to another of the
/// four never deletes those: it only stops looking at them). A record this phone no longer has is deleted in the
/// mirror, so Plenty Connect and the other devices delete it too (one sync: Declan, 26 Dec 2026; the Standard 5.0.0
/// §6.7). `kept_off` is what a version before 0.25.0 kept off this phone (its "Deletes reach Plenty Connect" switch
/// off): one here again (brought back, made again) isn't kept off any more. Each record deleted in the mirror
/// goes in `went` (its shared id and what it was), for the recycle bin.
#[allow(clippy::too_many_arguments)]
fn scan_some(
    st: &Store,
    ids: &mut Ids,
    collection: &str,
    locals: &BTreeMap<String, Value>,
    now: i64,
    may_delete: &dyn Fn(&Value) -> bool,
    kept_off: &mut std::collections::BTreeSet<String>,
    went: &mut Vec<(String, Value)>,
) -> usize {
    let mut changed = 0;
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (local, data) in locals {
        let shared = ids.shared(collection, local);
        let same = st
            .get(collection, &shared)
            .ok()
            .flatten()
            .is_some_and(|r| !r.deleted && same_here(collection, data, &r.data));
        if !same && st.put(collection, &shared, data.clone(), now).is_ok() {
            changed += 1;
        }
        seen.insert(shared);
    }
    let prefix = format!("{collection}:");
    for r in st.list(collection).unwrap_or_default() {
        let was_here = ids.1.contains(&format!("{prefix}{}", r.id));
        if r.deleted || !was_here || seen.contains(&r.id) || !may_delete(&r.data) {
            continue;
        }
        if st.delete(collection, &r.id, now).is_ok() {
            changed += 1;
            went.push((r.id.clone(), r.data.clone()));
        }
    }
    // a record here again (brought back) isn't kept off any more
    kept_off.retain(|id| !seen.contains(id));
    ids.1.retain(|x| !x.starts_with(&prefix));
    ids.1.extend(seen.iter().map(|x| format!("{prefix}{x}")));
    changed
}

/// Whether Android's record here and the mirror's are the same thing, leaving out what only says where it sits on
/// each phone: a contact's account (`source`, unless one of them is a private contact), a text's conversation number
/// (`thread`) and a call's cached name (`name`). 0.25.0: two phones sent each other every contact, call and text on
/// every round, each phone putting its own account, conversation number or name back.
fn same_here(collection: &str, here: &Value, mirror: &Value) -> bool {
    if here == mirror {
        return true;
    }
    let field = match collection {
        records::CONTACTS if !is_private_record(here) && !is_private_record(mirror) => "source",
        records::CALLS => "name",
        records::MESSAGES => "thread",
        _ => return false,
    };
    let without = |v: &Value| {
        let mut v = v.clone();
        if let Some(m) = v.as_object_mut() {
            m.remove(field);
        }
        v
    };
    without(here) == without(mirror)
}

fn removed_set(k: &Kept, collection: &str) -> std::collections::BTreeSet<String> {
    k.get(IDS_FILE, "removed")
        .and_then(|v| v.get(collection).cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn keep_removed(k: &mut Kept, collection: &str, set: &std::collections::BTreeSet<String>) {
    let mut all = k
        .get(IDS_FILE, "removed")
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    all.insert(collection.to_string(), json!(set));
    k.set(IDS_FILE, "removed", Value::Object(all));
}

/// How many things of a kind a version before 0.25.0 deleted on this phone only (kept on Plenty Connect, never
/// written back here). Since 0.25.0 every delete reaches the household; these stay off this phone until brought back.
pub fn removed_here(k: &Kept, collection: &str) -> usize {
    removed_set(k, collection).len()
}

/// Brings back the things of a kind deleted on this phone only: the next write back puts them in Android's stores
/// again. How many.
pub fn bring_back(k: &mut Kept, collection: &str) -> usize {
    let n = removed_here(k, collection);
    keep_removed(k, collection, &std::collections::BTreeSet::new());
    let _ = k.save();
    n
}

/// What a round brought, for Android's stores.
#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    /// A record to write (`local` is Android's id when this phone has it).
    Write {
        /// Its shared id.
        shared: String,
        /// Android's id, if it's here.
        local: Option<String>,
        /// The record.
        data: Value,
    },
    /// A record deleted elsewhere: Android's id.
    Delete(String),
}

/// Step 3's list: every record in the mirror that differs from Android's, and every one deleted that Android has.
pub fn incoming(
    st: &Store,
    ids: &Ids,
    collection: &str,
    locals: &BTreeMap<String, Value>,
) -> Vec<Incoming> {
    let mut out = Vec::new();
    // the store's list leaves deleted ones out: those deleted elsewhere are in its bin
    let all = st
        .list(collection)
        .unwrap_or_default()
        .into_iter()
        .chain(st.bin(collection).unwrap_or_default());
    let reverse = ids.reverse(collection);
    for r in all {
        let local = ids.local_in(&reverse, &r.id, locals);
        let here = local.as_ref().and_then(|l| locals.get(l));
        if r.deleted {
            if let (Some(l), Some(_)) = (local, here) {
                // never delete what another live record still holds here (this phone's own, or the one it was moved
                // to): only the record the thing goes by now can take it away
                let live = |id: &str| {
                    id != r.id
                        && st
                            .get(collection, id)
                            .ok()
                            .flatten()
                            .is_some_and(|h| !h.deleted)
                };
                let own = format!("{}{l}", ids.2);
                let held = live(&ids.shared(collection, &l)) || (!ids.2.is_empty() && live(&own));
                let delete = Incoming::Delete(l);
                if !held && !out.contains(&delete) {
                    out.push(delete);
                }
            }
        } else if !here.is_some_and(|h| same_here(collection, h, &r.data)) {
            out.push(Incoming::Write {
                shared: r.id.clone(),
                local,
                data: r.data.clone(),
            });
        }
    }
    out
}

/// A text record's first number, if it has one.
fn first_address(data: &Value) -> Option<&str> {
    data.get("addresses")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .filter(|a| !a.is_empty())
}

/// A cell of a row as text, without JSON's quotes; None when it's empty or null.
fn cell(r: &Row, key: &str) -> Option<String> {
    r.get(key)
        .map(|v| v.to_string().trim_matches('"').to_string())
        .filter(|x| !x.is_empty() && x != "null")
}

/// Where Plenty's mark for this record is in Android's contacts now ([`rows::mime::MARK`], 0.25.0): its raw
/// contact and the contact that raw contact is part of.
///
/// 0.25.1 (Declan's 9a): a raw contact Android has as deleted (all contacts deleted in another app, waiting for the
/// sync adapter to take them away) is never written to: it's taken away for good, as the sync adapter, and the
/// contact is made fresh, so it's neither lost nor made twice.
fn find_marked(s: &dyn Stores, shared: &str) -> Option<(String, String)> {
    let rows = s.query(&rows::marked_query(shared))?;
    let mut found = None;
    for r in &rows {
        let (Some(raw), Some(cid)) = (cell(r, "raw_contact_id"), cell(r, "contact_id")) else {
            continue;
        };
        if raw_is_live(s, &raw) {
            found = found.or(Some((raw, cid)));
        } else {
            let gone = s.delete(
                rows::RAW_AS_SYNC,
                "_id = ? AND deleted = 1",
                &[raw.as_str()],
            );
            s.log(&format!(
                "sync: deleted raw contact {raw} taken away: {gone}"
            ));
        }
    }
    found
}

/// The raw contacts [`purge_deleted`] takes away: deleted ones in Plenty's account.
pub const DELETED_IN_OURS: &str = "deleted = 1 AND account_type = ?";

/// Takes away, as the Plenty account's sync adapter, the raw contacts Android keeps as deleted in that account
/// (0.25.2). Android keeps a deleted raw contact until its account's sync adapter has synced the delete and takes
/// it away; Talk never did, so a phone whose contacts were deleted and brought in again (Declan's 9a, the 6a's
/// 7,665) carried every one. Talk notes a delete by the contact's absence from what's here, never by these rows,
/// so taking them away loses nothing. Whether Android took them.
pub fn purge_deleted(s: &dyn Stores) -> bool {
    let gone = s.delete(
        rows::RAW_AS_SYNC,
        DELETED_IN_OURS,
        &[plenty_shell::accounts::TYPE],
    );
    if gone {
        s.log("sync: deleted raw contacts in Plenty's account taken away");
    }
    gone
}

/// Whether Android still has a raw contact, not deleted.
fn raw_is_live(s: &dyn Stores, raw: &str) -> bool {
    s.query(
        &Query::new(rows::RAW)
            .columns(&["_id"])
            .filter("_id = ? AND deleted = 0", &[raw])
            .max(1),
    )
    .is_some_and(|r| !r.is_empty())
}

/// 0.25.0 (Declan's doubles): a contact linked to a contact id Android no longer has (it joined, split or synced it
/// since) is matched again, by what it is ([`link_same`]), where it is now, never made again. Only when the
/// contacts here were read (an empty list is a failed read as often as an empty phone), and never a private one.
pub fn unlink_moved(
    ids: &mut Ids,
    here: &BTreeMap<String, Value>,
    changes: Vec<Incoming>,
    private: &dyn Fn(&str) -> bool,
) -> Vec<Incoming> {
    if here.is_empty() {
        return changes;
    }
    changes
        .into_iter()
        .map(|ch| match ch {
            Incoming::Write {
                shared,
                local: Some(l),
                data,
            } if !here.contains_key(&l) && !private(&l) => {
                ids.drop_link(records::CONTACTS, &l);
                Incoming::Write {
                    shared,
                    local: None,
                    data,
                }
            }
            other => other,
        })
        .collect()
}

/// 0.25.0: a record with Plenty's mark on more than one raw contact (made twice) keeps the one it's linked to (else
/// the first) and the others are taken away. Only raw contacts with Plenty's mark: never one of Declan's own or an
/// account's. How many went.
pub fn tidy_marked(s: &dyn Stores, ids: &Ids) -> usize {
    let Some(rows) = s.query(&rows::marks_query()) else {
        return 0;
    };
    let reverse = ids.reverse(records::CONTACTS);
    let mut by: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for r in &rows {
        if let (Some(raw), Some(cid), Some(id)) = (
            cell(r, "raw_contact_id"),
            cell(r, "contact_id"),
            cell(r, "data1"),
        ) {
            let list = by.entry(id).or_default();
            if !list.iter().any(|(x, _)| *x == raw) {
                list.push((raw, cid));
            }
        }
    }
    let mut gone = 0;
    for (id, list) in by {
        if list.len() < 2 {
            continue;
        }
        let linked = reverse.get(&id);
        let keep = list
            .iter()
            .position(|(_, cid)| Some(cid) == linked)
            .unwrap_or(0);
        for (i, (raw, _)) in list.iter().enumerate() {
            if i != keep && s.delete(rows::RAW, "_id = ?", &[raw.as_str()]) {
                gone += 1;
            }
        }
    }
    if gone > 0 {
        s.log(&format!("sync: {gone} doubles of contacts taken away"));
    }
    gone
}

fn last_id(uri: &str) -> String {
    uri.rsplit('/').next().unwrap_or("").to_string()
}

/// A contact's colour from another device, kept against its lookup key here (only when it differs).
fn set_colour(k: &Kept, s: &dyn Stores, contact_id: &str, colour: Option<&str>) {
    let lookup = s
        .query(
            &Query::new(rows::CONTACTS)
                .columns(&["lookup"])
                .filter("_id = ?", &[contact_id])
                .max(1),
        )
        .and_then(|r| {
            r.first()
                .and_then(|x| x.get("lookup"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .filter(|l| !l.is_empty());
    let Some(lookup) = lookup else {
        return;
    };
    let now = k.colours().get(&lookup).cloned();
    let wanted = colour
        .and_then(talk::colour::parse_hex)
        .map(talk::colour::hex);
    if now != wanted {
        let _ = k.set_colour(&lookup, wanted.as_deref(), s.now());
    }
}

/// A contact record from another device written over a private contact (`local`), or as a new one: what the record
/// says replaces what's there, the photo kept. Its id.
fn write_private(k: &Kept, local: Option<&str>, data: &Value, now: i64) -> Option<String> {
    let st = k.store.as_ref()?;
    let id = match local {
        Some(l) => l.to_string(),
        None => crate::shared::next_id(st),
    };
    let mut c = records::contact_from_record(&id, data);
    c.photo = st
        .get(coll::PRIVATE, &id)
        .ok()
        .flatten()
        .and_then(|r| {
            r.data
                .get("photo")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .and_then(|p| crate::rows::unbase64(&p));
    if !crate::shared::save(st, &id, &c, now) {
        return None;
    }
    let colour = data
        .get("colour")
        .and_then(Value::as_str)
        .and_then(talk::colour::parse_hex)
        .map(talk::colour::hex);
    let lookup = format!("{}{id}", crate::shared::PREFIX);
    if k.colours().get(&lookup).cloned() != colour {
        let _ = k.set_colour(&lookup, colour.as_deref(), now);
    }
    Some(id)
}

/// Step 3: writes what came in to Android's stores. How many were written.
pub fn write_back(
    k: &mut Kept,
    s: &dyn Stores,
    ids: &mut Ids,
    collection: &str,
    changes: &[Incoming],
) -> usize {
    write_back_counting(k, s, ids, collection, changes, &mut Waiting::default())
}

/// [`write_back`], counting in `waiting` each new thing that couldn't be written (no permission or role yet, or
/// Android refused it), so it's never left out quietly.
fn write_back_counting(
    k: &mut Kept,
    s: &dyn Stores,
    ids: &mut Ids,
    collection: &str,
    changes: &[Incoming],
    waiting: &mut Waiting,
) -> usize {
    let mut done = 0;
    let mut refused: Option<String> = None;
    // the contacts Android wouldn't take, by name, for the page's card (0.25.1: never Android's own words)
    let mut refused_names: Vec<String> = Vec::new();
    let both = s.holds_both();
    // the groups (read once for every contact) and each number's conversation (once per number)
    let mut groups: Option<BTreeMap<String, i64>> = None;
    let mut account: Option<(String, String)> = None;
    let mut threads: std::collections::HashMap<String, Option<i64>> =
        std::collections::HashMap::new();
    // new calls and texts go in together (one bulk insert, linked by the ids it gives), each on its own only when
    // the phone can't
    let bulk = if both {
        write_bulk(k, s, ids, collection, changes, waiting)
    } else {
        None
    };
    if let Some((n, _)) = &bulk {
        done += n;
    }
    for ch in changes {
        if let (
            Some((_, handled)),
            Incoming::Write {
                shared,
                local: None,
                ..
            },
        ) = (&bulk, ch)
        {
            if handled.contains(shared.as_str()) {
                continue;
            }
        }
        match (collection, ch) {
            (
                records::CONTACTS,
                Incoming::Write {
                    shared,
                    local,
                    data,
                },
            ) => {
                if data.get("kind").and_then(Value::as_str) == Some("group") {
                    continue;
                }
                // a private contact (here, or made private on another phone) stays one: never in Android's lists
                let private_here = local.as_ref().filter(|l| is_private(k, l)).cloned();
                // 0.25.8 (Declan, 2 Jan 2027): a contact new here from Plenty Connect lives in Talk's store,
                // encrypted with the app's data, not in the phone's list (Settings › Contacts' "Also keep them in
                // your phone's contacts list" adds a copy there). One Plenty made in the phone's list before (found
                // by its mark) keeps being written there, so nothing moves by itself on the update
                let private_new = local.is_none()
                    && (data.get("source").and_then(Value::as_str)
                        == Some(talk::takeover::PRIVATE_SOURCE)
                        || (s.contacts_in_talk()
                            && k.store.is_some()
                            && find_marked(s, shared).is_none()));
                if private_here.is_some() || private_new {
                    if let Some(id) = write_private(k, private_here.as_deref(), data, s.now()) {
                        if private_new {
                            ids.link(collection, &id, shared);
                        }
                        done += 1;
                    }
                    continue;
                }
                // only a pin to copy (link_same's [`starred_copy`]): Android's starred on each raw contact, nothing
                // else touched
                if let (Some(l), true) = (local, data.get(STAR_ONLY).is_some()) {
                    let raws: Vec<String> = s
                        .query(
                            &Query::new(rows::RAW)
                                .columns(&["_id"])
                                .filter("contact_id = ?", &[l.as_str()]),
                        )
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|r| {
                            r.get("_id")
                                .map(|v| v.to_string().trim_matches('"').to_string())
                        })
                        .collect();
                    if !raws.is_empty() && s.batch(&rows::star_ops(&raws, true)).is_some() {
                        done += 1;
                    }
                    continue;
                }
                let c = records::contact_from_record(shared, data);
                let groups = groups.get_or_insert_with(|| {
                    s.query(&rows::groups_query())
                        .map(|r| rows::groups_from_rows(&r))
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(id, name)| (name, id))
                        .collect()
                });
                // 0.25.0 (Declan's doubles): ours by Plenty's mark first, wherever Android has moved it since
                // (joined with another contact, split, or synced by an account); only then the contact it's linked
                // to. Android changes a contact's id when it joins or splits it, and the old link then pointed at
                // nothing, so each change from Plenty Connect made the contact again.
                let marked = find_marked(s, shared);
                if let Some((_, cid)) = &marked {
                    ids.relink(collection, local.as_deref(), cid, shared);
                }
                let (raw, here_now) = match &marked {
                    Some((raw, cid)) => (Some(raw.clone()), Some(cid.clone())),
                    None => (
                        local.as_ref().and_then(|l| {
                            s.query(
                                &Query::new(rows::RAW)
                                    .columns(&["_id"])
                                    .filter("contact_id = ? AND deleted = 0", &[l.as_str()])
                                    .max(1),
                            )
                            .and_then(|r| r.first().and_then(|x| cell(x, "_id")))
                        }),
                        local.clone(),
                    ),
                };
                let ok = match raw {
                    Some(raw) => {
                        let mut ops = rows::update_ops(&raw, &c, groups);
                        // a contact linked before 0.25.0 takes the mark now, so it's found again from here on
                        if marked.is_none() {
                            ops.push(rows::mark_op(Some(raw.as_str()), shared));
                        }
                        let ok = batch_in_parts(s, &ops)
                            .map_err(|e| refused = Some(e))
                            .is_ok();
                        if let (true, Some(l)) = (ok, here_now.as_ref()) {
                            set_colour(k, s, l, c.colour.as_deref());
                        }
                        ok
                    }
                    None => {
                        let a = account.get_or_insert_with(|| s.contact_account());
                        let acct = (a.0.as_str(), a.1.as_str());
                        let ops = rows::insert_ops_marked(&c, groups, acct, shared);
                        let made = batch_in_parts(s, &ops);
                        if let Err(e) = &made {
                            refused = Some(e.clone());
                        }
                        match made.ok() {
                            Some(uris) => {
                                let raw_id = uris
                                    .first()
                                    .map(|u| last_id(u.as_str()))
                                    .unwrap_or_default();
                                let contact = s
                                    .query(
                                        &Query::new(rows::RAW)
                                            .columns(&["contact_id"])
                                            .filter("_id = ?", &[raw_id.as_str()])
                                            .max(1),
                                    )
                                    .and_then(|r| r.first().and_then(|x| cell(x, "contact_id")));
                                if let Some(cid) = contact {
                                    ids.link(collection, &cid, shared);
                                    set_colour(k, s, &cid, c.colour.as_deref());
                                }
                                true
                            }
                            None => false,
                        }
                    }
                };
                if !ok {
                    waiting.add(collection);
                    refused_names.push(c.display(false));
                }
                done += usize::from(ok);
            }
            (records::CONTACTS, Incoming::Delete(local)) if is_private(k, local) => {
                let ok = k
                    .store
                    .as_ref()
                    .is_some_and(|st| crate::shared::delete(st, local, s.now()));
                done += usize::from(ok);
            }
            (records::CONTACTS, Incoming::Delete(local)) => {
                let ok = s.delete(rows::RAW, "contact_id = ?", &[local.as_str()]);
                done += usize::from(ok);
            }
            (
                records::CALLS,
                Incoming::Write {
                    shared,
                    local: None,
                    data,
                },
            ) if both => {
                let start = data.get("start").and_then(Value::as_i64).unwrap_or(0);
                let call = json!({
                    "number": data.get("number").and_then(Value::as_str).unwrap_or(""),
                    "type": records::call_type_of(data.get("type").and_then(Value::as_str).unwrap_or("")),
                    "start": start,
                    "duration": data.get("duration").and_then(Value::as_i64).unwrap_or(0),
                });
                let id = s.add_call(&call.to_string());
                if !id.is_empty() {
                    ids.link(collection, &id, shared);
                    if let Some(note) = data.get("note").and_then(Value::as_str) {
                        let _ = talk::notes::set(&mut k.notes, &id, start, Some(note), s.now());
                    }
                    done += 1;
                } else {
                    waiting.add(collection);
                }
            }
            (
                records::CALLS | records::MESSAGES,
                Incoming::Write {
                    local: None, data, ..
                },
            ) if !both => {
                // until the app is the default phone and texting app: kept in the mirror, counted, written on the
                // grant (a text with no number can never be written, so it isn't waiting)
                if collection == records::CALLS || first_address(data).is_some() {
                    waiting.add(collection);
                }
            }
            (
                records::CALLS,
                Incoming::Write {
                    local: Some(l),
                    data,
                    ..
                },
            ) => {
                // a call already here: only its note changes
                let start = data.get("start").and_then(Value::as_i64).unwrap_or(0);
                let note = data.get("note").and_then(Value::as_str);
                if talk::notes::set(&mut k.notes, l, start, note, s.now()) {
                    done += 1;
                }
            }
            (records::CALLS, Incoming::Delete(local)) if both => {
                done += usize::from(s.delete_calls(std::slice::from_ref(local)));
            }
            (
                records::MESSAGES,
                Incoming::Write {
                    shared,
                    local: None,
                    data,
                },
            ) if both => {
                let address = data
                    .get("addresses")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if address.is_empty() {
                    continue;
                }
                let mut v = Map::new();
                v.insert("address".into(), json!(address));
                v.insert(
                    "body".into(),
                    data.get("body").cloned().unwrap_or(json!("")),
                );
                v.insert("date".into(), data.get("date").cloned().unwrap_or(json!(0)));
                v.insert(
                    "type".into(),
                    json!(if data.get("type").and_then(Value::as_str) == Some("in") {
                        1
                    } else {
                        2
                    }),
                );
                v.insert(
                    "read".into(),
                    json!(i64::from(
                        data.get("read").and_then(Value::as_bool).unwrap_or(true)
                    )),
                );
                let thread = *threads
                    .entry(address.clone())
                    .or_insert_with(|| s.thread_for(&address));
                if let Some(t) = thread {
                    v.insert("thread_id".into(), json!(t));
                }
                if let Some(uri) = s.insert(plenty_shell::texting::address::SMS, &v) {
                    ids.link(collection, &format!("sms{}", last_id(&uri)), shared);
                    done += 1;
                } else {
                    waiting.add(collection);
                }
            }
            (records::MESSAGES, Incoming::Delete(local)) if both => {
                let id = local.trim_start_matches("sms");
                done +=
                    usize::from(s.delete(plenty_shell::texting::address::SMS, "_id = ?", &[id]));
            }
            _ => {}
        }
    }
    // why Android refused the last contact it refused (Plenty Core 0.34.9's `batch_why`), for the page's card; gone
    // once a round leaves none out
    if collection == records::CONTACTS {
        if let Some(why) = &refused {
            s.log(&format!("sync: contacts refused: {why}"));
        }
        k.set(IDS_FILE, "refused_why", json!(refused));
        refused_names.retain(|n| !n.trim().is_empty());
        refused_names.truncate(NAMES_KEPT);
        k.set(IDS_FILE, "refused_names", json!(refused_names));
    }
    done
}

/// How many of the refused contacts' names are kept for the page's card.
const NAMES_KEPT: usize = 3;

/// One contact's operations, in parts Android takes ([`rows::OPS_MAX`] each, never more than one contact): the
/// first part makes or changes the raw contact (with Plenty's mark), and each later part is rebased onto it. Android's
/// words when it refuses, for the log only.
///
/// A part that fails says, for the log only, how big the contact was and which part it was (counts, never a name).
fn batch_in_parts(s: &dyn Stores, ops: &[Op]) -> Result<Vec<String>, String> {
    let parts = ops.len().div_ceil(rows::OPS_MAX).max(1);
    let why = |n: usize, e: String| format!("{e} (part {n} of {parts}, {} changes)", ops.len());
    let (first, rest) = ops.split_at(ops.len().min(rows::OPS_MAX));
    let uris = s.batch_why(first).map_err(|e| why(1, e))?;
    if rest.is_empty() {
        return Ok(uris);
    }
    let raw = uris.first().map(|u| last_id(u)).unwrap_or_default();
    for (i, part) in rows::rebased(rest, &raw).chunks(rows::OPS_MAX).enumerate() {
        s.batch_why(part).map_err(|e| why(i + 2, e))?;
    }
    Ok(uris)
}

/// The names of the contacts Android wouldn't take in the last round (at most three), for the page's card.
pub fn refused_names(k: &Kept) -> Vec<String> {
    k.get(IDS_FILE, "refused_names")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Why Android refused the contacts that wait, in its own words (digits hidden), when it said.
pub fn refused_why(k: &Kept) -> Option<String> {
    k.get(IDS_FILE, "refused_why")
        .and_then(|v| v.as_str().map(str::to_string))
}

/// A call record as Android's call log takes it.
fn call_row(data: &Value) -> Value {
    json!({
        "number": data.get("number").and_then(Value::as_str).unwrap_or(""),
        "type": records::call_type_of(data.get("type").and_then(Value::as_str).unwrap_or("")),
        "start": data.get("start").and_then(Value::as_i64).unwrap_or(0),
        "duration": data.get("duration").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// A text record as Plenty Core's bulk insert takes it (`texting::texts_json`), if it has a number.
fn text_row(data: &Value) -> Option<Value> {
    let address = first_address(data)?;
    Some(json!({
        "address": address,
        "type": if data.get("type").and_then(Value::as_str) == Some("in") { 1 } else { 2 },
        "date": data.get("date").and_then(Value::as_i64).unwrap_or(0),
        "body": data.get("body").and_then(Value::as_str).unwrap_or(""),
        "read": data.get("read").and_then(Value::as_bool).unwrap_or(true),
        "seen": true,
        "sub": -1,
    }))
}

/// The new calls or texts of a write back in one bulk insert, each linked to the id it was given (or the one
/// already there). How many went in and which shared ids were handled; None when the phone can't add them
/// together (each is added on its own then).
fn write_bulk<'a>(
    k: &mut Kept,
    s: &dyn Stores,
    ids: &mut Ids,
    collection: &str,
    changes: &'a [Incoming],
    waiting: &mut Waiting,
) -> Option<(usize, std::collections::HashSet<&'a str>)> {
    let new: Vec<(&'a str, &'a Value, Value)> = changes
        .iter()
        .filter_map(|ch| match ch {
            Incoming::Write {
                shared,
                local: None,
                data,
            } => {
                let row = match collection {
                    records::CALLS => Some(call_row(data)),
                    records::MESSAGES => text_row(data),
                    _ => None,
                }?;
                Some((shared.as_str(), data, row))
            }
            _ => None,
        })
        .collect();
    if new.is_empty() {
        return None;
    }
    let list = Value::Array(new.iter().map(|(_, _, r)| r.clone()).collect()).to_string();
    let got = match collection {
        records::CALLS => s.add_calls(&list),
        _ => s.add_texts(&list),
    }?;
    let mut done = 0;
    let mut handled = std::collections::HashSet::new();
    for (i, (shared, data, _)) in new.iter().enumerate() {
        handled.insert(*shared);
        match got.get(i).cloned().flatten().filter(|id| !id.is_empty()) {
            Some(id) if collection == records::CALLS => {
                ids.link(collection, &id, shared);
                if let Some(note) = data.get("note").and_then(Value::as_str) {
                    let start = data.get("start").and_then(Value::as_i64).unwrap_or(0);
                    let _ = talk::notes::set(&mut k.notes, &id, start, Some(note), s.now());
                }
                done += 1;
            }
            Some(id) => {
                ids.link(collection, &format!("sms{id}"), shared);
                done += 1;
            }
            None => waiting.add(collection),
        }
    }
    s.log(&format!(
        "sync: {collection}: {done} of {} added together",
        new.len()
    ));
    Some((done, handled))
}

/// What makes a record the same thing whatever phone or install sent it (TALK-04): a contact's name (without case or
/// extra spaces) and its numbers (each number's last nine digits); a call's number, kind and start to the second; a
/// text's number, kind, words and time to the second. None for what can't be matched (a group, a contact with no
/// name and no number).
fn same_key(collection: &str, data: &Value) -> Option<(String, Vec<String>)> {
    let text = |v: Option<&Value>| v.and_then(Value::as_str).unwrap_or("").to_string();
    let num = |v: Option<&Value>| v.and_then(Value::as_i64).unwrap_or(0);
    match collection {
        records::CONTACTS => {
            if data.get("kind").and_then(Value::as_str) == Some("group") {
                return None;
            }
            let name = text(data.get("name").and_then(|n| n.get("display")))
                .to_lowercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let mut numbers: Vec<String> = data
                .get("phones")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|p| talk::numbers::digits(&text(p.get("number"))))
                        .filter(|d| !d.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            numbers.sort();
            numbers.dedup();
            (!name.is_empty() || !numbers.is_empty()).then_some((name, numbers))
        }
        records::CALLS => {
            let number = talk::numbers::digits(&text(data.get("number")));
            let key = format!(
                "{number}|{}|{}",
                text(data.get("type")),
                num(data.get("start")) / 1000
            );
            Some((key, Vec::new()))
        }
        records::MESSAGES => {
            let address = data
                .get("addresses")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .map(|a| talk::numbers::digits(a.as_str().unwrap_or("")))
                .unwrap_or_default();
            let key = format!(
                "{address}|{}|{}|{}",
                text(data.get("type")),
                num(data.get("date")) / 1000,
                text(data.get("body"))
            );
            Some((key, Vec::new()))
        }
        _ => None,
    }
}

/// Whether two contacts' numbers say they're the same person: both have none, or they share one.
fn numbers_meet(a: &[String], b: &[String]) -> bool {
    (a.is_empty() && b.is_empty()) || a.iter().any(|x| b.contains(x))
}

/// Before anything new is written into Android's stores (TALK-04): a record from another phone or install that is the
/// same thing as one here ([`same_key`]) is linked to it, not made again, so two phones (or two of the four apps, or a
/// new phone that already holds the contacts) never make doubles. Every phone settles on the same id, the smallest:
/// when the one that came in is smaller, this phone's record takes that id (its own old one is taken away at the next
/// scan, which no phone that linked to the smaller one minds); when this phone's is smaller, the one that came in is
/// left alone, as the phone that sent it links to this one. `skip`: local ids never matched (private contacts, which
/// have their own path). Gives the changes still to write.
pub fn link_same(
    ids: &mut Ids,
    collection: &str,
    locals: &BTreeMap<String, Value>,
    changes: Vec<Incoming>,
    skip: &dyn Fn(&str) -> bool,
) -> Vec<Incoming> {
    let mut here: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for (local, data) in locals {
        if skip(local) {
            continue;
        }
        if let Some((key, numbers)) = same_key(collection, data) {
            here.entry(key).or_default().push((local.clone(), numbers));
        }
    }
    let (mut new, mut out): (Vec<Incoming>, Vec<Incoming>) = changes
        .into_iter()
        .partition(|c| matches!(c, Incoming::Write { local: None, .. }));
    // a thing that moved to a new id on another phone (Android joins two contacts into one, and the contact's id
    // changes) comes as a delete of the old id and the same thing under a new one: that's a move, never a delete here
    let deleting: std::collections::BTreeSet<String> = out
        .iter()
        .filter_map(|c| match c {
            Incoming::Delete(l) => Some(l.clone()),
            Incoming::Write { .. } => None,
        })
        .collect();
    let mut moved: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    // the smallest id first, so a thing sent by several installs settles on the smallest of them
    new.sort_by(|a, b| match (a, b) {
        (Incoming::Write { shared: x, .. }, Incoming::Write { shared: y, .. }) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    });
    // what this round writes, so a second copy of one thing (two installs sent it) isn't written twice (0.24.6)
    let mut coming: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    let mut stars: Vec<Incoming> = Vec::new();
    for ch in new {
        let Incoming::Write { shared, data, .. } = &ch else {
            continue;
        };
        let key = same_key(collection, data);
        let found = key.as_ref().and_then(|(key, numbers)| {
            here.get(key).and_then(|c| {
                c.iter()
                    .find(|(_, n)| numbers_meet(n, numbers))
                    .map(|(l, _)| l.clone())
            })
        });
        // a copy found here: a pin (Android's starred) on the copy that came is kept here too (24 Dec: the 9a's
        // contacts, matched to the 6a's, never took the 6a's pins; the pin wins, as an unpin can't be told from a
        // phone that never had it)
        if let Some(local) = &found {
            if let Some(star) = starred_copy(collection, data, locals.get(local)) {
                stars.push(Incoming::Write {
                    shared: shared.clone(),
                    local: Some(local.clone()),
                    data: star,
                });
            }
        }
        match found {
            Some(local) if deleting.contains(&local) && !moved.contains(&local) => {
                ids.link(collection, &local, shared);
                moved.insert(local);
            }
            Some(local) => {
                if *shared < ids.shared(collection, &local) {
                    ids.link(collection, &local, shared);
                }
            }
            None => {
                // only the first copy (the smallest id) is written; the others are linked to it at the next round,
                // once it's here, as any record that's already here
                if let Some((key, numbers)) = key {
                    let twice = coming
                        .get(&key)
                        .is_some_and(|c| c.iter().any(|n| numbers_meet(n, &numbers)));
                    if twice {
                        continue;
                    }
                    coming.entry(key).or_default().push(numbers);
                }
                out.push(ch);
            }
        }
    }
    out.retain(|c| !matches!(c, Incoming::Delete(l) if moved.contains(l)));
    // each local once (the record it goes by now), after anything else that writes it this round
    for st in stars {
        let Incoming::Write {
            local: Some(l),
            data,
            ..
        } = st
        else {
            continue;
        };
        if out
            .iter()
            .any(|c| matches!(c, Incoming::Write { local: Some(x), .. } if *x == l))
        {
            continue;
        }
        let shared = ids.shared(collection, &l);
        out.push(Incoming::Write {
            shared,
            local: Some(l),
            data,
        });
    }
    out
}

/// A contact here that isn't pinned, matched to a copy that is: the one here, pinned (what's written to Android).
fn starred_copy(collection: &str, came: &Value, here: Option<&Value>) -> Option<Value> {
    if collection != records::CONTACTS {
        return None;
    }
    let here = here?;
    let on = |v: &Value| v.get("starred").and_then(Value::as_bool).unwrap_or(false);
    if !on(came) || on(here) {
        return None;
    }
    let mut star = here.clone();
    let o = star.as_object_mut()?;
    o.insert("starred".into(), json!(true));
    o.insert(STAR_ONLY.into(), json!(true));
    Some(star)
}

/// Marks a write that only pins a contact here ([`starred_copy`]).
const STAR_ONLY: &str = "_star_only";

/// Which of the four apps here sends and writes Android's own stores (contacts, calls, texts): the first of
/// [`talk::flavour::Flavour::HOME_ORDER`] among this app and the others here that are joined (TALK-04, TALK-05). The
/// others still sync their own things (scam reports) but leave Android's stores to it, so nothing goes up twice.
pub fn syncs_android_stores(
    me: talk::flavour::Flavour,
    joined_here: &[talk::flavour::Flavour],
) -> bool {
    talk::flavour::Flavour::HOME_ORDER
        .iter()
        .find(|f| **f == me || joined_here.contains(f))
        .is_none_or(|f| *f == me)
}

/// The collections an app syncs from Android's stores: all three for the one of the four that writes them, only
/// contacts (its own private contacts) for the others.
fn kinds_for(android: bool) -> &'static [&'static str] {
    if android {
        &[records::CONTACTS, records::CALLS, records::MESSAGES]
    } else {
        &[records::CONTACTS]
    }
}

/// Whether a contact record is a private contact (kept in the app's own store, never in Android's).
fn is_private_record(data: &Value) -> bool {
    data.get("source").and_then(Value::as_str) == Some(talk::takeover::PRIVATE_SOURCE)
}

/// What one collection holds here for this app: everything for the app that writes Android's stores; for the others,
/// only what's their own (the private contacts), as Android's contacts, calls and texts go up once, from that app.
fn locals_for(
    k: &Kept,
    s: &dyn Stores,
    collection: &str,
    android: bool,
) -> BTreeMap<String, Value> {
    let mut here = locals(k, s, collection);
    if !android {
        here.retain(|local, _| is_private(k, local));
    }
    here
}

/// Before a scan: a thing here that's new to the mirror and the same thing ([`same_key`]) as one removed here only is
/// linked to that one's id again and isn't removed any more.
fn relink_removed(
    st: &Store,
    ids: &mut Ids,
    collection: &str,
    here: &BTreeMap<String, Value>,
    gone: &mut std::collections::BTreeSet<String>,
) {
    if gone.is_empty() {
        return;
    }
    let mut keys: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for id in gone.iter() {
        if let Some(r) = st.get(collection, id).ok().flatten().filter(|r| !r.deleted) {
            if let Some((key, numbers)) = same_key(collection, &r.data) {
                keys.entry(key).or_default().push((id.clone(), numbers));
            }
        }
    }
    for (local, data) in here {
        let shared = ids.shared(collection, local);
        if gone.contains(&shared) || st.get(collection, &shared).ok().flatten().is_some() {
            continue;
        }
        let Some((key, numbers)) = same_key(collection, data) else {
            continue;
        };
        let found = keys.get_mut(&key).and_then(|c| {
            let at = c.iter().position(|(_, n)| numbers_meet(n, &numbers))?;
            Some(c.remove(at).0)
        });
        if let Some(old) = found {
            ids.link(collection, local, &old);
            gone.remove(&old);
        }
    }
}

/// Contacts deleted outside Talk (in another app) into the recycle bin, each as its card with its Plenty id and
/// record, so Bring back puts it back as itself (0.25.1). Never a private one, and never one Talk binned itself
/// when it deleted it (that one's in the bin already, under its id here). How many went in.
pub fn bin_went(k: &Kept, ids: &Ids, went: &[(String, Value)], now: i64) -> usize {
    let binned: std::collections::HashSet<String> = k
        .store
        .as_ref()
        .and_then(|st| st.bin(crate::bin::COLL).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.id)
        .collect();
    let mut n = 0;
    for (shared, data) in went {
        if is_private_record(data) {
            continue;
        }
        let local = ids.went_from(records::CONTACTS, shared);
        let kind = crate::bin::kind::CONTACT;
        if binned.contains(&format!("{kind}-{local}")) {
            continue;
        }
        let c = records::contact_from_record(&local, data);
        let card = talk::vcard::write(std::slice::from_ref(&c), false);
        let what = json!({ "vcard": card, "shared": shared, "record": data });
        if crate::bin::put(k, kind, &local, &c.display(false), what, now).is_some() {
            n += 1;
        }
    }
    n
}

/// After Keep them (Plenty Core 0.35.0's brake): contacts that came back on this phone are taken out of the
/// recycle bin, where they waited as deleted in another app ([`bin_went`]), so the bin never offers what's
/// already here. How many.
pub fn unbin_kept(k: &Kept) -> usize {
    let Some(st) = &k.store else {
        return 0;
    };
    let live = |id: &str| matches!(st.get(records::CONTACTS, id), Ok(Some(r)) if !r.deleted);
    crate::bin::entries(k, 0)
        .into_iter()
        .filter(|e| e.kind == crate::bin::kind::CONTACT)
        .filter(|e| {
            e.data
                .get("shared")
                .and_then(Value::as_str)
                .is_some_and(live)
        })
        .filter(|e| crate::bin::forget(k, &e.id))
        .count()
}

/// Brings a contact from the bin back as itself (0.25.1): one binned with its Plenty id and record (deleted in
/// another app, [`bin_went`]) goes back in the mirror under its old id, unlinked from the contact it was here, so
/// the next write back puts it in Android's contacts with Plenty's mark and Plenty Connect sees it kept, never a
/// second one. False for one binned only as a card (the caller adds that from the card).
pub fn bring_back_record(k: &mut Kept, data: &Value, now: i64) -> bool {
    let shared = data.get("shared").and_then(Value::as_str);
    let (Some(shared), Some(record)) = (shared, data.get("record")) else {
        return false;
    };
    let Some(st) = &k.store else {
        return false;
    };
    // the mirror's own copy back from its bin when it's there (its server version kept), else the binned one
    let there = matches!(st.get(records::CONTACTS, shared), Ok(Some(_)));
    let back = if there {
        st.put_back(records::CONTACTS, shared)
    } else {
        st.put(records::CONTACTS, shared, record.clone(), now)
    };
    if back.is_err() {
        return false;
    }
    let mut ids = Ids::load(k);
    let local = ids.went_from(records::CONTACTS, shared);
    ids.drop_link(records::CONTACTS, &local);
    ids.save(k);
    let _ = k.save();
    true
}

/// Step 1 for every collection that lives in Android's stores.
pub fn scan_all(k: &mut Kept, s: &dyn Stores) -> usize {
    scan_all_for(k, s, true)
}

/// Step 1 for this app: `android` when it's the one of the four that sends Android's stores
/// ([`syncs_android_stores`]); the others send only their own private contacts (with their colours and groups'
/// sharing), and never delete a record of Android's.
pub fn scan_all_for(k: &mut Kept, s: &dyn Stores, android: bool) -> usize {
    // Lock the data on this phone without its key here (0.25.3): nothing is scanned, so nothing sealed is taken for
    // deleted and nothing is tidied away
    if k.locked_out() {
        s.log("sync: the data is locked and its key isn't here: no scan");
        return 0;
    }
    let mut ids = Ids::load(k);
    let mut changed = 0;
    let may_delete = |data: &Value| android || is_private_record(data);
    for c in kinds_for(android) {
        let here = locals_for(k, s, c, android);
        let mut gone = removed_set(k, c);
        let had = gone.clone();
        if let Some(st) = &k.store {
            // deleted on Plenty Connect meanwhile: nothing left to keep away
            gone.retain(|id| st.get(c, id).ok().flatten().is_some_and(|r| !r.deleted));
            // one sync (Declan, 26 Dec 2026; Plenty Core 0.34.9): a delete here reaches Plenty Connect and every
            // device. What an older version kept off this phone stays off until it's brought back, and one made
            // again here (back from the bin, typed in again) takes its old id back, so Plenty Connect never gets it
            // twice
            relink_removed(st, &mut ids, c, &here, &mut gone);
            let mut went = Vec::new();
            changed += scan_some(
                st,
                &mut ids,
                c,
                &here,
                s.now(),
                &may_delete,
                &mut gone,
                &mut went,
            );
            // Declan, 28 Dec 2026: contacts deleted in another app wait in the recycle bin, never only on a
            // settings button
            if *c == records::CONTACTS && android && k.on("use_recycle_bin") {
                // one moved to this phone (0.25.8) is still here: not deleted, not for the bin
                let kept_here = crate::storage::phone_only_shared(k);
                went.retain(|(id, _)| !kept_here.contains(id));
                bin_went(k, &ids, &went, s.now());
            }
        }
        if gone != had {
            keep_removed(k, c, &gone);
        }
    }
    // the sync adapter's tidy-up (0.25.2): what was deleted in Plenty's account has been noted above (by its
    // absence from what's here), so Android's deleted raw contacts there are taken away for good
    if android {
        purge_deleted(s);
    }
    // each contact shared as its groups are, each group as itself (0.20.4's `shareFor`)
    if let Some(st) = &k.store {
        for (local, share) in shares(k, s) {
            if !android && !is_private(k, &local) {
                continue;
            }
            let id = ids.shared(records::CONTACTS, &local);
            let now = st.get(records::CONTACTS, &id).ok().flatten();
            if now.is_some_and(|r| !r.deleted && r.share != share)
                && st.set_share(records::CONTACTS, &id, &share).is_ok()
            {
                changed += 1;
            }
        }
    }
    ids.save(k);
    let _ = k.save();
    changed
}

/// Step 3 for every collection that lives in Android's stores.
pub fn write_back_all(k: &mut Kept, s: &dyn Stores) -> usize {
    write_back_all_for(k, s, true)
}

/// Step 3 for this app: the one that writes Android's stores writes everything that came in; the others only their
/// private contacts (one made private on another phone included), leaving Android's to it.
pub fn write_back_all_for(k: &mut Kept, s: &dyn Stores, android: bool) -> usize {
    if k.locked_out() {
        s.log("sync: the data is locked and its key isn't here: nothing written back");
        return 0;
    }
    let mut ids = Ids::load(k);
    let before = ids.clone();
    let mut waiting = Waiting::default();
    let mut done = 0;
    let mut held = 0;
    let mut held_lists = Map::new();
    for c in kinds_for(android) {
        let here = locals(k, s, c);
        let changes = match &k.store {
            Some(st) => incoming(st, &ids, c, &here),
            None => Vec::new(),
        };
        let changes: Vec<Incoming> = if android {
            changes
        } else {
            changes
                .into_iter()
                .filter(|ch| match ch {
                    Incoming::Write { local, data, .. } => match local {
                        Some(l) => is_private(k, l),
                        None => is_private_record(data),
                    },
                    Incoming::Delete(l) => is_private(k, l),
                })
                .collect()
        };
        // what was deleted here only stays deleted here
        let gone = removed_set(k, c);
        let changes: Vec<Incoming> = if gone.is_empty() {
            changes
        } else {
            changes
                .into_iter()
                .filter(|ch| !matches!(ch, Incoming::Write { shared, local: None, .. } if gone.contains(shared)))
                .collect()
        };
        let changes = if android && *c == records::CONTACTS {
            let _ = tidy_marked(s, &ids);
            unlink_moved(&mut ids, &here, changes, &|l| is_private(k, l))
        } else {
            changes
        };
        let mut changes = link_same(&mut ids, c, &here, changes, &|l| is_private(k, l));
        // a round that would delete many things at once (another phone, or an old version, lost its permission or
        // its list) deletes none of them: they're held, and the status says so, until the person deletes them here
        let deletes = changes
            .iter()
            .filter(|ch| matches!(ch, Incoming::Delete(_)))
            .count();
        let held_here: Vec<String> = if too_many_deletes(deletes, here.len()) {
            let (gone, rest): (Vec<Incoming>, Vec<Incoming>) = changes
                .into_iter()
                .partition(|ch| matches!(ch, Incoming::Delete(_)));
            changes = rest;
            gone.into_iter()
                .filter_map(|ch| match ch {
                    Incoming::Delete(l) => Some(l),
                    Incoming::Write { .. } => None,
                })
                .collect()
        } else {
            Vec::new()
        };
        held += held_here.len();
        held_lists.insert((*c).to_string(), json!(held_here));
        let writes = changes
            .iter()
            .filter(|ch| matches!(ch, Incoming::Write { .. }))
            .count();
        if !changes.is_empty() {
            s.log(&format!(
                "sync: {c}: {writes} to write, {} to delete, {} held, {} here",
                changes.len() - writes,
                held_here.len(),
                here.len()
            ));
        }
        done += write_back_counting(k, s, &mut ids, c, &changes, &mut waiting);
    }
    let linked = ids != before;
    ids.save(k);
    k.set(IDS_FILE, "held_deletes", json!(held));
    k.set(IDS_FILE, "held", Value::Object(held_lists));
    k.set(
        IDS_FILE,
        "waiting",
        json!({"contacts": waiting.contacts, "calls": waiting.calls, "texts": waiting.texts}),
    );
    k.set(IDS_FILE, "pending_write", json!(waiting.total() > 0));
    let _ = k.save();
    if waiting.total() > 0 {
        s.log(&format!(
            "sync: waiting {} contacts, {} calls, {} texts",
            waiting.contacts, waiting.calls, waiting.texts
        ));
    }
    // what was written reads back as Android has it, so the mirror matches again (nothing written and nothing
    // linked: it already does)
    if done > 0 || linked {
        scan_all_for(k, s, android);
    }
    done
}

/// Whether a round asks to delete too much at once to be trusted: more than 5 things and more than a quarter of what
/// this phone has in that list.
pub fn too_many_deletes(deletes: usize, here: usize) -> bool {
    deletes > 5 && deletes * 4 > here
}

/// The deletes held back, by collection: the local ids another phone removed.
fn held_lists(k: &Kept) -> BTreeMap<String, Vec<String>> {
    k.get(IDS_FILE, "held")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// The question for held deletes, in words ("Another phone removed 40 contacts. Remove them here too?"), one
/// sentence per kind; None when nothing is held.
pub fn held_words(k: &Kept) -> Option<String> {
    let lines: Vec<String> = held_lists(k)
        .into_iter()
        .filter(|(_, l)| !l.is_empty())
        .filter_map(|(c, l)| {
            // "a contact", "40 contacts": a count of one is said as one
            let (one, many) = match c.as_str() {
                records::CONTACTS => ("talk_held_contact", "talk_held_contacts"),
                records::CALLS => ("talk_held_call", "talk_held_calls"),
                records::MESSAGES => ("talk_held_text", "talk_held_texts"),
                _ => return None,
            };
            Some(if l.len() == 1 {
                crate::w(one)
            } else {
                crate::fill(many, &[&l.len().to_string()])
            })
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}

/// Remove: the held deletes are done here too (the person chose it). How many went.
pub fn remove_held(k: &mut Kept, s: &dyn Stores, android: bool) -> usize {
    let mut ids = Ids::load(k);
    let mut done = 0;
    for (c, locals) in held_lists(k) {
        let changes: Vec<Incoming> = locals.into_iter().map(Incoming::Delete).collect();
        done += write_back(k, s, &mut ids, &c, &changes);
    }
    ids.save(k);
    k.set(IDS_FILE, "held", json!({}));
    k.set(IDS_FILE, "held_deletes", json!(0));
    let _ = k.save();
    scan_all_for(k, s, android);
    done
}

/// Keep: the held things stay, and are sent again from this phone under new ids (the old ones stay deleted), so
/// they come back on the other phones too. How many.
pub fn keep_held(k: &mut Kept, now: i64) -> usize {
    let mut ids = Ids::load(k);
    let prefix = prefix(k);
    let mut kept = 0;
    for (c, locals) in held_lists(k) {
        for l in locals {
            ids.link(&c, &l, &format!("{prefix}{}.kept{now}", take(&l, 80)));
            kept += 1;
        }
    }
    ids.save(k);
    k.set(IDS_FILE, "held", json!({}));
    k.set(IDS_FILE, "held_deletes", json!(0));
    let _ = k.save();
    kept
}

/// How many deletes the last round held back ([`too_many_deletes`]); 0 when none.
pub fn held_deletes(k: &Kept) -> usize {
    k.get(IDS_FILE, "held_deletes")
        .and_then(|v| v.as_u64())
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

/// Your own things taken back after a reinstall or on a new phone (Core's restore, at the start of each round).
/// An old install on this same phone had local ids that are still Android's own rows here, so its records keep their
/// local ids and nothing is made twice. An old install on another phone (decision 8: a replaced phone gets its
/// contacts back) had local ids that mean nothing here, and could be another person's row on this phone. So its records come back
/// under ids no row here has (`from_<old device>_<old local id>`), and are written into Android's stores as new ones,
/// matched first with what's here by name and numbers ([`link_same`]).
pub struct Restore<'a> {
    inner: plenty_store::StoreRestore<'a>,
    store: &'a Store,
    prefix: String,
    same_phone: std::collections::BTreeSet<String>,
}

impl<'a> Restore<'a> {
    /// The restore for the mirror `store`: `prefix` is this install's, `collections` the round's, `same_phone` the
    /// old installs on this phone (`Client::restore_sources`' prefixes with `same_phone`).
    pub fn new(
        store: &'a Store,
        prefix: &str,
        collections: &[&str],
        same_phone: impl IntoIterator<Item = String>,
    ) -> Restore<'a> {
        Restore {
            inner: plenty_store::StoreRestore::new(store, prefix, collections),
            store,
            prefix: prefix.to_string(),
            same_phone: same_phone.into_iter().collect(),
        }
    }

    fn is_from_this_phone(&self, id: &str) -> bool {
        id.get(..13).is_some_and(|p| self.same_phone.contains(p))
    }
}

/// The local id a record from an old install on another phone comes back under: never one of this phone's rows.
pub fn from_elsewhere(old_id: &str) -> Option<String> {
    let device = old_id.get(..12)?.trim_start_matches("dev_");
    let local = old_id.get(13..)?;
    Some(format!("from_{device}_{local}"))
}

impl RestoreApp for Restore<'_> {
    fn restore_collections(&self) -> Vec<String> {
        self.inner.restore_collections()
    }
    fn is_here(&self, record: &SyncRecord, local_id: &str) -> bool {
        self.inner.is_here(record, local_id)
    }
    fn restore(&self, record: &SyncRecord) -> Option<String> {
        // the family store's colours and notes are the person's own, the same on every phone (TALK-05)
        let own = plenty_model::extras::is_extras(&record.c);
        if own || self.is_from_this_phone(&record.id) || record.id.starts_with(&self.prefix) {
            return self.inner.restore(record);
        }
        let local = from_elsewhere(&record.id)?;
        let id = format!("{}{local}", self.prefix);
        self.store
            .put(&record.c, &id, record.data.clone(), 0)
            .ok()?;
        self.store.set_share(&record.c, &id, &record.share).ok()?;
        Some(local)
    }
    fn moved(&self, collection: &str, id: &str, rev: i64) {
        self.inner.moved(collection, id, rev);
    }
    fn discard(&self, record: &SyncRecord, local_id: &str) {
        self.inner.discard(record, local_id);
    }
}

/// The store, always syncing the collections given ([`CONNECT`], and [`SCAM_ONLY`] once the server keeps scam
/// reports), so a new phone pulls. The second value says which pulled records are someone else's shared contacts
/// (Plenty Core's `shared_contacts` keeps those as private contacts), so they never come into the mirror, nor go back
/// as the person's own.
pub struct Source<'a>(
    pub &'a Store,
    pub &'a (dyn Fn(&SyncRecord) -> bool + Sync),
    pub &'a [&'a str],
);

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        self.2.iter().map(|c| (*c).to_string()).collect()
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        self.0.pending(collection)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.0.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        if (self.1)(record) {
            return Ok(());
        }
        self.0.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.0.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.0.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.0.stays_here(change)
    }
    fn count(&self, collection: &str) -> Option<usize> {
        self.0.count(collection)
    }
    fn keep_back(&self, collection: &str, id: &str, mark: u64) -> Result<bool, SourceError> {
        self.0.keep_back(collection, id, mark)
    }
    fn write_back(&self, collection: &str, id: &str, data: &Value) -> Result<bool, SourceError> {
        self.0.write_back(collection, id, data)
    }
}

/// The mirror as the phone and folder runner sees it: while the app is on Plenty Connect, the server keeps things in
/// step, so phone sync carries nothing (as the other apps).
pub struct Phones<'a> {
    /// The mirror.
    pub store: &'a Store,
    /// On Plenty Connect.
    pub joined: bool,
}

impl PhoneStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, _collection: &str, _local: &str, _data: &Map<String, Value>) -> bool {
        !self.joined
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<Value>>,
        texts: RefCell<Vec<Map<String, Value>>>,
        both: bool,
        contacts_added: RefCell<usize>,
        /// Android refuses contacts (no permission to write them).
        no_contacts: bool,
        /// Android refuses a batch longer than this (500 between yield points); 0 for no limit.
        ops_max: usize,
        /// The longest batch Android was given.
        longest: RefCell<usize>,
        /// Plenty's mark is on raw contact 40, which Android has as deleted (deleted in another app).
        dead_mark: bool,
        /// What was deleted, by address.
        deleted: RefCell<Vec<String>>,
        /// Each delete's address, filter and arguments.
        deleted_where: RefCell<Vec<(String, String, Vec<String>)>>,
        /// The phone adds calls and texts together (Plenty Core 0.34.6).
        bulk: bool,
        lines: RefCell<Vec<String>>,
    }

    impl Stores for Fake {
        fn now(&self) -> i64 {
            5000
        }
        fn query(&self, q: &Query) -> Option<Vec<Row>> {
            let filter = q.filter.clone().unwrap_or_default();
            let mark = q.args.iter().any(|a| a == rows::mime::MARK);
            if self.dead_mark && q.uri == rows::DATA && mark {
                let mut r = Map::new();
                r.insert("raw_contact_id".into(), json!(40));
                r.insert("contact_id".into(), json!(4));
                return Some(vec![r]);
            }
            if self.dead_mark && q.uri == rows::RAW && filter.contains("deleted = 0") {
                return Some(Vec::new());
            }
            if q.uri == plenty_shell::texting::address::SMS {
                return Some(
                    self.texts
                        .borrow()
                        .iter()
                        .enumerate()
                        .map(|(i, t)| {
                            let mut r = t.clone();
                            r.insert("_id".into(), json!(i + 1));
                            r
                        })
                        .collect(),
                );
            }
            // one contact added by a batch: raw contact 40 of contact 4, lookup key 0r4-ABC
            if *self.contacts_added.borrow() > 0 {
                if q.uri == rows::RAW {
                    let mut r = Map::new();
                    r.insert("contact_id".into(), json!(4));
                    return Some(vec![r]);
                }
                if q.uri == rows::CONTACTS {
                    let mut r = Map::new();
                    r.insert("lookup".into(), json!("0r4-ABC"));
                    return Some(vec![r]);
                }
            }
            Some(Vec::new())
        }
        fn call_log(&self) -> String {
            Value::Array(self.calls.borrow().clone()).to_string()
        }
        fn add_call(&self, json_text: &str) -> String {
            let mut v: Value = serde_json::from_str(json_text).unwrap();
            let id = (self.calls.borrow().len() + 100).to_string();
            v["id"] = json!(id);
            v["name"] = json!("");
            v["sim"] = json!("");
            self.calls.borrow_mut().push(v);
            id
        }
        fn delete_calls(&self, ids: &[String]) -> bool {
            self.calls
                .borrow_mut()
                .retain(|c| !ids.contains(&c["id"].as_str().unwrap().to_string()));
            true
        }
        fn insert(&self, _uri: &str, values: &Map<String, Value>) -> Option<String> {
            self.texts.borrow_mut().push(values.clone());
            Some(format!("content://sms/{}", self.texts.borrow().len()))
        }
        fn batch(&self, ops: &[Op]) -> Option<Vec<String>> {
            if self.no_contacts {
                return None;
            }
            let longest = (*self.longest.borrow()).max(ops.len());
            *self.longest.borrow_mut() = longest;
            if self.ops_max > 0 && ops.len() > self.ops_max {
                return None;
            }
            *self.contacts_added.borrow_mut() += 1;
            Some(vec![format!("{}/40", rows::RAW)])
        }
        fn delete(&self, uri: &str, f: &str, a: &[&str]) -> bool {
            self.deleted.borrow_mut().push(uri.to_string());
            let args = a.iter().map(|x| (*x).to_string()).collect();
            self.deleted_where
                .borrow_mut()
                .push((uri.to_string(), f.to_string(), args));
            false
        }
        fn thread_for(&self, _n: &str) -> Option<i64> {
            Some(3)
        }
        fn holds_both(&self) -> bool {
            self.both
        }
        fn log(&self, line: &str) {
            self.lines.borrow_mut().push(line.to_string());
        }
        fn add_calls(&self, list: &str) -> Option<Vec<Option<String>>> {
            if !self.bulk {
                return None;
            }
            let all: Vec<Value> = serde_json::from_str(list).ok()?;
            Some(
                all.iter()
                    .map(|c| Some(self.add_call(&c.to_string())))
                    .collect(),
            )
        }
        fn add_texts(&self, list: &str) -> Option<Vec<Option<String>>> {
            if !self.bulk {
                return None;
            }
            let all: Vec<Map<String, Value>> = serde_json::from_str(list).ok()?;
            Some(
                all.iter()
                    .map(|t| {
                        let mut row = t.clone();
                        row.insert("thread_id".into(), json!(3));
                        let read = row.get("read").and_then(Value::as_bool).unwrap_or(true);
                        row.insert("read".into(), json!(i64::from(read)));
                        row.remove("seen");
                        row.remove("sub");
                        self.insert(plenty_shell::texting::address::SMS, &row)
                            .map(|uri| last_id(&uri))
                    })
                    .collect(),
            )
        }
    }

    /// A contact, a call and a text from another phone, in the mirror (a first pull).
    fn pulled(k: &Kept) {
        let st = k.store.as_ref().unwrap();
        st.put(
            records::CONTACTS,
            "other-4",
            json!({"name": {"display": "Jess Ng"}, "phones": [{"number": "0411111111"}]}),
            1,
        )
        .unwrap();
        st.put(
            records::CALLS,
            "other-9",
            json!({"number": "0400000000", "type": "outgoing", "start": 2000, "duration": 60}),
            1,
        )
        .unwrap();
        st.put(
            records::MESSAGES,
            "other-sms5",
            json!({"thread": "1", "addresses": ["0400000000"], "type": "in", "body": "Hi", "date": 10, "read": true, "sim": "0", "parts": []}),
            1,
        )
        .unwrap();
    }

    fn call(id: &str, start: i64) -> Value {
        json!({"id": id, "number": "0412345678", "name": "", "type": 3, "start": start, "duration": 0, "sim": ""})
    }

    #[test]
    fn calls_go_out_and_come_in() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        fake.calls.borrow_mut().push(call("7", 1000));
        assert_eq!(scan_all(&mut k, &fake), 1);
        assert_eq!(scan_all(&mut k, &fake), 0, "nothing new the second time");
        let st = k.store.as_ref().unwrap();
        assert_eq!(
            st.get(records::CALLS, "7").unwrap().unwrap().data["type"],
            "missed"
        );
        // a call from another phone arrives in the mirror
        st.put(
            records::CALLS,
            "other-9",
            json!({"number": "0400000000", "name": "", "type": "outgoing", "start": 2000, "duration": 60, "sim": "", "note": "Plumber"}),
            3000,
        )
        .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 1);
        assert_eq!(fake.calls.borrow().len(), 2);
        let ids = Ids::load(&k);
        assert_eq!(ids.shared(records::CALLS, "101"), "other-9");
        assert_eq!(
            talk::notes::note(&k.notes, "101", 2000).as_deref(),
            Some("Plumber")
        );
        // and doesn't come back as a second record
        assert_eq!(scan_all(&mut k, &fake), 0);
        // a call deleted on this phone is a delete to send: every delete reaches the household (one sync)
        fake.calls.borrow_mut().remove(0);
        assert_eq!(scan_all(&mut k, &fake), 1);
        assert!(
            k.store
                .as_ref()
                .unwrap()
                .get(records::CALLS, "7")
                .unwrap()
                .unwrap()
                .deleted
        );
    }

    #[test]
    fn calls_wait_for_the_roles() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake::default();
        let st = k.store.as_ref().unwrap();
        st.put(
            records::CALLS,
            "x",
            json!({"number": "1", "type": "incoming", "start": 1}),
            1,
        )
        .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert!(fake.calls.borrow().is_empty());
    }

    #[test]
    fn texts_come_in() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        k.store
            .as_ref()
            .unwrap()
            .put(
                records::MESSAGES,
                "sms55",
                json!({"thread": "1", "addresses": ["0412345678"], "type": "in", "body": "Hi", "date": 10, "read": true, "sim": "0", "parts": []}),
                1,
            )
            .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 1);
        assert_eq!(fake.texts.borrow()[0]["thread_id"], 3);
        assert_eq!(Ids::load(&k).shared(records::MESSAGES, "sms1"), "sms55");
    }

    #[test]
    fn big_contacts_and_many_go_in_parts_android_takes() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            ops_max: 500,
            ..Fake::default()
        };
        let st = k.store.as_ref().unwrap();
        // one contact with hundreds of numbers, emails and addresses (Declan's 9a: over Android's 500)
        let phones: Vec<Value> = (0..300)
            .map(|i| json!({"number": format!("04915{i:05}"), "type": "mobile"}))
            .collect();
        let emails: Vec<Value> = (0..200)
            .map(|i| json!({"address": format!("sam{i}@example.org"), "type": "home"}))
            .collect();
        let addresses: Vec<Value> = (0..60)
            .map(|i| json!({"street": format!("{i} Example Street"), "city": "Exampleton"}))
            .collect();
        st.put(
            records::CONTACTS,
            "big-1",
            json!({"name": {"given": "Sam", "family": "Testperson"}, "phones": phones, "emails": emails, "addresses": addresses}),
            1,
        )
        .unwrap();
        // and a 300-contact bring-in
        for i in 0..300 {
            st.put(
                records::CONTACTS,
                &format!("other-{i}"),
                json!({"name": {"given": "Alex", "family": format!("Example{i}")}, "phones": [{"number": format!("04911{i:05}")}]}),
                1,
            )
            .unwrap();
        }
        assert_eq!(write_back_all(&mut k, &fake), 301);
        assert!(*fake.longest.borrow() <= rows::OPS_MAX);
        assert!(refused_names(&k).is_empty());
        assert_eq!(waiting(&k).contacts, 0);
    }

    #[test]
    fn contacts_deleted_in_another_app_wait_in_the_bin_and_come_back_as_themselves() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let now = 1_000;
        let jess = json!({"name": {"given": "Jess", "family": "Lee"}, "phones": [{"number": "0491570156", "type": "mobile"}]});
        let sam = json!({"name": {"given": "Sam", "family": "Ng"}, "phones": []});
        let mut ids = Ids::load(&k);
        ids.link(records::CONTACTS, "4", "other-4");
        ids.link(records::CONTACTS, "5", "other-5");
        let here = BTreeMap::from([("4".to_string(), jess), ("5".to_string(), sam)]);
        let mut went = Vec::new();
        let st = k.store.as_ref().unwrap();
        scan_some(
            st,
            &mut ids,
            records::CONTACTS,
            &here,
            now,
            &|_| true,
            &mut Default::default(),
            &mut went,
        );
        assert!(went.is_empty());
        // Talk deleted Sam itself (binned under its id here), then every contact went in another app
        let sam_card = json!({"vcard": ""});
        crate::bin::put(&k, crate::bin::kind::CONTACT, "5", "Sam Ng", sam_card, now);
        scan_some(
            st,
            &mut ids,
            records::CONTACTS,
            &BTreeMap::new(),
            now + 1,
            &|_| true,
            &mut Default::default(),
            &mut went,
        );
        assert_eq!(went.len(), 2);
        assert_eq!(
            bin_went(&k, &ids, &went, now + 1),
            1,
            "Sam isn't binned twice"
        );
        let binned = crate::bin::entries(&k, now + 2);
        let e = binned.iter().find(|e| e.id == "contact-4").unwrap();
        assert_eq!(e.title, "Jess Lee");
        assert_eq!(e.data["shared"], "other-4");
        // brought back: in the mirror again under its own id and unlinked, so it's written fresh with the mark
        ids.save(&mut k);
        let back = crate::bin::take(&k, "contact-4").unwrap();
        assert!(bring_back_record(&mut k, &back.data, now + 3));
        let st = k.store.as_ref().unwrap();
        let back = st.get(records::CONTACTS, "other-4").unwrap();
        assert!(!back.unwrap().deleted);
        let (ids, none) = (Ids::load(&k), BTreeMap::new());
        assert_eq!(ids.local(records::CONTACTS, "other-4", &none), None);
        // one Talk binned as a card comes back from its card, as before
        assert!(!bring_back_record(&mut k, &json!({"vcard": ""}), now + 3));
        // Keep them brought one back on this phone: it leaves the bin, the card Talk binned itself stays
        let st = k.store.as_ref().unwrap();
        st.put(
            records::CONTACTS,
            "other-6",
            json!({"name": {"given": "Ali"}}),
            now,
        )
        .unwrap();
        let ali = json!({"vcard": "", "shared": "other-6", "record": {}});
        crate::bin::put(&k, crate::bin::kind::CONTACT, "6", "Ali", ali, now);
        assert_eq!(unbin_kept(&k), 1);
        let left: Vec<String> = crate::bin::entries(&k, now)
            .into_iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(left, ["contact-5"]);
    }

    #[test]
    fn deleted_raw_contacts_in_plentys_account_are_taken_away_after_a_scan() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake::default();
        scan_all_for(&mut k, &fake, true);
        let purge = (
            rows::RAW_AS_SYNC.to_string(),
            DELETED_IN_OURS.to_string(),
            vec![plenty_shell::accounts::TYPE.to_string()],
        );
        assert!(fake.deleted_where.borrow().contains(&purge));
        // only where this app writes Android's lists (another of the four leaves them to it)
        let other = Fake::default();
        scan_all_for(&mut k, &other, false);
        assert!(other.deleted_where.borrow().is_empty());
    }

    #[test]
    fn a_locked_store_never_reads_as_everything_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let key = plenty_crypto::keys::Key::from_slice(&[7u8; 32]).unwrap();
        {
            let k = Kept::load(dir.path());
            k.store
                .as_ref()
                .unwrap()
                .put(
                    records::CONTACTS,
                    "other-4",
                    json!({"name": {"given": "Jess", "family": "Lee"}, "phones": []}),
                    1,
                )
                .unwrap();
            // Lock the data on this phone: everything sealed under this phone's key
            k.store.as_ref().unwrap().lock_data(key.clone()).unwrap();
        }
        // opened again without the key (the Keystore didn't answer): locked out (the app-wide key is never set in
        // tests, which share it)
        let mut k = Kept::load(dir.path());
        assert!(k.locked_out());
        // Android's lists are empty: an unlocked scan would take every contact for deleted
        let fake = Fake::default();
        assert_eq!(scan_all_for(&mut k, &fake, true), 0);
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert!(
            fake.deleted_where.borrow().is_empty(),
            "nothing tidied away"
        );
        assert!(fake.deleted.borrow().is_empty(), "nothing deleted");
        assert_eq!(
            removed_here(&k, records::CONTACTS),
            0,
            "nothing taken for deleted"
        );
        assert_eq!(held_deletes(&k), 0);
        // with the key, it's the store it was
        let st = k.store.as_ref().unwrap();
        st.set_data_key(Some(key)).unwrap();
        assert!(!k.locked_out());
        let back = st.get(records::CONTACTS, "other-4").unwrap();
        assert!(back.is_some(), "still there, sealed");
    }

    #[test]
    fn a_contact_deleted_behind_talks_back_is_made_fresh_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        // Declan's 9a: every contact deleted in another app, its raw contact waiting to be taken away
        let fake = Fake {
            dead_mark: true,
            ..Fake::default()
        };
        k.store
            .as_ref()
            .unwrap()
            .put(
                records::CONTACTS,
                "other-4",
                json!({"name": {"given": "Jess", "family": "Lee"}, "phones": []}),
                1,
            )
            .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 1);
        // the deleted raw contact is taken away for good, and the contact made once, fresh
        let own: Vec<_> = fake
            .deleted_where
            .borrow()
            .iter()
            .filter(|d| d.1 != DELETED_IN_OURS)
            .cloned()
            .collect();
        assert_eq!(
            own.len(),
            1,
            "its own raw contact, beside the scan's tidy-up"
        );
        assert_eq!(own[0].0, rows::RAW_AS_SYNC);
        assert_eq!(*fake.contacts_added.borrow(), 1);
        assert!(refused_names(&k).is_empty());
    }

    #[test]
    fn refused_contacts_are_named_never_androids_words() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            no_contacts: true,
            ..Fake::default()
        };
        k.store
            .as_ref()
            .unwrap()
            .put(
                records::CONTACTS,
                "other-4",
                json!({"name": {"given": "Jess", "family": "Lee"}, "phones": []}),
                1,
            )
            .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert_eq!(refused_names(&k), ["Jess Lee"]);
        // Android's words go to the log only
        let lines = fake.lines.borrow();
        assert!(lines
            .iter()
            .any(|l| l.starts_with("sync: contacts refused")));
    }

    #[test]
    fn a_contacts_colour_comes_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake::default();
        k.store
            .as_ref()
            .unwrap()
            .put(
                records::CONTACTS,
                "other-4",
                json!({"name": {"given": "Jess", "family": "Lee"}, "phones": [], "colour": "#e8735a"}),
                1,
            )
            .unwrap();
        assert_eq!(write_back_all(&mut k, &fake), 1);
        assert_eq!(*fake.contacts_added.borrow(), 1);
        assert_eq!(
            k.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
    }

    #[test]
    fn a_contact_deleted_elsewhere_goes_from_here_and_shared_ones_stay_out() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(dir.path()).unwrap();
        st.put(records::CONTACTS, "c1", json!({"name": "Jess"}), 1)
            .unwrap();
        let theirs = |r: &SyncRecord| r.owner == "household";
        let src = Source(&st, &theirs, &CONNECT);
        let rec = |id: &str, owner: &str, deleted: bool| -> SyncRecord {
            serde_json::from_value(json!({"c": "contacts", "id": id, "rev": 3, "owner": owner, "share": "private",
                "deleted": deleted, "updated": 5, "data": if deleted { Value::Null } else { json!({"name": "Nan"}) }}))
            .unwrap()
        };
        src.apply(&rec("hh_1", "household", false)).unwrap();
        assert!(st.get(records::CONTACTS, "hh_1").unwrap().is_none());
        st.mark_sent(records::CONTACTS, "c1", 2).unwrap();
        src.apply(&rec("c1", "per_me000001", true)).unwrap();
        let mut here = BTreeMap::new();
        here.insert("c1".to_string(), json!({"name": "Jess"}));
        assert_eq!(
            incoming(&st, &Ids::default(), records::CONTACTS, &here),
            vec![Incoming::Delete("c1".into())]
        );
    }

    #[test]
    fn private_contacts_go_as_yours_under_0_20_4s_ids() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake::default();
        {
            let st = k.store.as_ref().unwrap();
            st.put(
                coll::PRIVATE,
                "1000001",
                json!({"name": {"given": "Jess", "family": "Lee"}, "phones": [{"type": "mobile", "number": "0400 111 222"}],
                       "groups": ["Footy"], "source": "smt_private", "photo": "AAEC"}),
                1,
            )
            .unwrap();
            // someone else's, shared with you: never sent as yours
            st.put(
                coll::PRIVATE,
                "1000002",
                json!({"name": {"given": "Nan"}, "groups": ["Family"]}),
                1,
            )
            .unwrap();
        }
        k.groups
            .set("Footy", "household", talk::groups::Place::Family);
        set_connect(&mut k, "dev_abcdefgh.", &[], &["1000002".to_string()]);
        scan_all(&mut k, &fake);
        let group = format!("dev_abcdefgh.{}", records::group_id("Footy"));
        {
            let st = k.store.as_ref().unwrap();
            let jess = st
                .get(records::CONTACTS, "dev_abcdefgh.1000001")
                .unwrap()
                .unwrap();
            assert_eq!(jess.data["name"]["given"], "Jess");
            assert_eq!(jess.data["source"], "smt_private");
            assert!(jess.data.get("photo").is_none());
            assert_eq!(jess.data["groupIds"], json!([group]));
            assert_eq!(jess.share, "household");
            assert_eq!(
                st.get(records::CONTACTS, &group).unwrap().unwrap().share,
                "household"
            );
            assert!(st
                .get(records::CONTACTS, "dev_abcdefgh.1000002")
                .unwrap()
                .is_none());
            // changed on another phone (the last change wins), and one made private on another phone
            st.mark_sent(records::CONTACTS, "dev_abcdefgh.1000001", 3)
                .unwrap();
            let src = Source(st, &|_: &SyncRecord| false, &CONNECT);
            let rec = |id: &str, deleted: bool, data: Value| -> SyncRecord {
                serde_json::from_value(
                    json!({"c": "contacts", "id": id, "rev": 4, "owner": "per_me000001",
                    "share": "private", "deleted": deleted, "updated": 6, "data": data}),
                )
                .unwrap()
            };
            src.apply(&rec(
                "dev_abcdefgh.1000001",
                false,
                json!({"name": {"given": "Jessica", "family": "Lee"}, "phones": [], "groups": ["Footy"], "source": "smt_private"}),
            ))
            .unwrap();
            src.apply(&rec(
                "dev_otherphon.7",
                false,
                json!({"name": {"given": "Bo"}, "phones": [], "source": "smt_private"}),
            ))
            .unwrap();
        }
        write_back_all(&mut k, &fake);
        assert_eq!(*fake.contacts_added.borrow(), 0);
        let private = crate::family::private_contacts(&k);
        let jess = private.iter().find(|c| c.id == "1000001").unwrap();
        assert_eq!(jess.given, "Jessica");
        assert_eq!(jess.photo.as_deref(), Some(&[0u8, 1, 2][..]));
        assert!(private.iter().any(|c| c.id == "1000003" && c.given == "Bo"));
        // deleted on another phone: gone here too
        {
            let st = k.store.as_ref().unwrap();
            st.mark_sent(records::CONTACTS, "dev_abcdefgh.1000001", 5)
                .unwrap();
            Source(st, &|_: &SyncRecord| false, &CONNECT)
                .apply(
                    &serde_json::from_value(json!({"c": "contacts", "id": "dev_abcdefgh.1000001", "rev": 6,
                        "owner": "per_me000001", "share": "private", "deleted": true, "updated": 7, "data": null}))
                    .unwrap(),
                )
                .unwrap();
        }
        write_back_all(&mut k, &fake);
        assert!(!crate::family::private_contacts(&k)
            .iter()
            .any(|c| c.id == "1000001"));
    }

    #[test]
    fn scam_reports_sync_only_once_the_server_keeps_them() {
        // Plenty Connect 0.34.0's hello: no scam-reports, so they wait here and the other three sync
        let old = json!({"collections": ["contacts", "calls", "messages", "notes"]});
        assert!(!server_has(Some(&old), coll::SCAM));
        assert!(server_has(Some(&old), records::CALLS));
        assert!(server_has(
            Some(&json!({"collections": ["contacts", {"name": "scam-reports"}]})),
            coll::SCAM
        ));
        assert!(!server_has(None, coll::SCAM));
        assert!(!server_has(Some(&json!({})), coll::SCAM));
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(dir.path()).unwrap();
        let none = |_: &SyncRecord| false;
        assert_eq!(
            Source(&st, &none, &CONNECT).collections(),
            vec!["contacts", "calls", "messages"]
        );
        assert_eq!(
            Source(&st, &none, &SCAM_ONLY).collections(),
            vec!["scam-reports"]
        );
        assert!(!CONNECT.contains(&coll::SCAM));
        assert!(COLLECTIONS
            .iter()
            .all(|c| CONNECT.contains(c) || SCAM_ONLY.contains(c)));
    }

    #[test]
    fn scam_reports_made_before_joining_move_to_the_persons_id() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(k.report_scam("0412 345 678", 1));
        assert!(k.report_scam("0298 765 432", 1));
        let st = k.store.as_ref().unwrap();
        // the same number already under the person's id (from another of their phones)
        st.put(
            coll::SCAM,
            "per_aaaaaaaa.scam.298765432",
            json!({"number": "298765432", "at": 0}),
            0,
        )
        .unwrap();
        assert_eq!(rekey_scam(st, ""), 0, "nothing moves before joining");
        assert_eq!(rekey_scam(st, "per_aaaaaaaa"), 2);
        let ids: Vec<String> = st
            .list(coll::SCAM)
            .unwrap()
            .into_iter()
            .map(|r| r.id)
            .collect();
        assert_eq!(
            ids,
            vec!["per_aaaaaaaa.scam.298765432", "per_aaaaaaaa.scam.412345678"]
        );
        assert_eq!(rekey_scam(st, "per_aaaaaaaa"), 0);
        set_person(&mut k, "per_aaaaaaaa");
        assert_eq!(person(&k), "per_aaaaaaaa");
        // Plenty Connect 0.35.0's rule for a new record's id: the person's own, nobody else's
        use plenty_model::ids::{may_make_id, Maker};
        let maker = |person| Maker {
            device_prefix: "dev_aaaaaaaa.",
            person,
            admin: false,
            own_device_prefixes: &[],
        };
        assert!(may_make_id(&ids[1], coll::SCAM, &maker("per_aaaaaaaa")));
        assert!(!may_make_id(&ids[1], coll::SCAM, &maker("per_bbbbbbbb")));
        // its record as Plenty Connect's scam-reports keeps it: the last nine digits and when
        let r = k
            .store
            .as_ref()
            .unwrap()
            .get(coll::SCAM, &ids[1])
            .unwrap()
            .unwrap();
        assert_eq!(r.data["number"], "412345678");
        assert_eq!(r.data["at"], 1);
        assert_eq!(k.scam_own().reported, vec!["298765432", "412345678"]);
    }

    #[test]
    fn ids_map() {
        let mut ids = Ids::default();
        ids.link("calls", "5", "a");
        ids.link("calls", "6", "6");
        assert_eq!(ids.shared("calls", "5"), "a");
        assert_eq!(ids.shared("calls", "6"), "6");
        let mut here = BTreeMap::new();
        here.insert("5".to_string(), json!({}));
        here.insert("6".to_string(), json!({}));
        assert_eq!(ids.local("calls", "a", &here).as_deref(), Some("5"));
        assert_eq!(ids.local("calls", "6", &here).as_deref(), Some("6"));
        assert_eq!(ids.local("calls", "zz", &here), None);
    }

    #[test]
    fn what_this_app_sends_turns_a_kind_off_everywhere() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::load(d.path());
        assert_eq!(sending(&k, &CONNECT), CONNECT.to_vec());
        set_sends(&mut k, records::CALLS, false);
        assert_eq!(
            sending(&k, &CONNECT),
            vec![records::CONTACTS, records::MESSAGES]
        );
        assert!(!sends(&k, records::CALLS));
        set_sends(&mut k, records::CALLS, true);
        assert!(sends(&k, records::CALLS));
    }

    #[test]
    fn a_reinstall_and_a_replaced_phone_take_back_without_writing_over_a_row() {
        let d = tempfile::tempdir().unwrap();
        let st = Store::open(d.path()).unwrap();
        let back = Restore::new(
            &st,
            "dev_newnewne.",
            &CONNECT,
            vec!["dev_oldoldol.".to_string()],
        );
        let rec = |id: &str| SyncRecord {
            c: records::CONTACTS.into(),
            id: id.into(),
            rev: 7,
            owner: "p1".into(),
            share: "private".into(),
            deleted: false,
            updated: None,
            data: json!({"given": "Sam"}),
            gone: None,
            other: Map::new(),
        };
        // an old install on this phone: the same Android row, now under this install's name
        assert_eq!(
            back.restore(&rec("dev_oldoldol.123")),
            Some("123".to_string())
        );
        assert!(st
            .get(records::CONTACTS, "dev_newnewne.123")
            .unwrap()
            .is_some());
        // another phone's old install (decision 8: a replaced phone gets its contacts back): under an id that can't
        // be a row here, so it's written into Android's stores as a new one, never over this phone's row 5
        assert_eq!(
            back.restore(&rec("dev_otherphn.5")),
            Some("from_otherphn_5".to_string())
        );
        assert!(st
            .get(records::CONTACTS, "dev_newnewne.5")
            .unwrap()
            .is_none());
        assert!(st
            .get(records::CONTACTS, "dev_newnewne.from_otherphn_5")
            .unwrap()
            .is_some());
        let mut here = BTreeMap::new();
        here.insert("5".to_string(), json!({"given": "Someone else"}));
        let ids = Ids(BTreeMap::new(), Default::default(), "dev_newnewne.".into());
        assert_eq!(
            ids.local(records::CONTACTS, "dev_newnewne.from_otherphn_5", &here),
            None
        );
        assert_eq!(back.restore_collections().len(), 3);
    }

    fn someone(name: &str, numbers: &[&str]) -> Value {
        json!({
            "name": {"display": name},
            "phones": numbers.iter().map(|n| json!({"type": "mobile", "number": n})).collect::<Vec<_>>(),
        })
    }

    #[test]
    fn the_same_contact_from_another_phone_is_linked_not_made_again() {
        // TALK-04: this phone has Sam (local 7, sent as dev_bbbbbbbb.7); another phone sends its own Sam
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        let mut here = BTreeMap::new();
        here.insert("7".to_string(), someone("Sam  Smith", &["0412 345 678"]));
        here.insert("8".to_string(), someone("Alex", &["0400 000 001"]));
        let theirs = |id: &str, data: Value| Incoming::Write {
            shared: id.into(),
            local: None,
            data,
        };
        let changes = vec![
            // the same person, the number written another way: linked, not written
            theirs("dev_aaaaaaaa.3", someone("sam smith", &["+61 412 345 678"])),
            // the same name, another number: someone else
            theirs("dev_aaaaaaaa.4", someone("Alex", &["0499 999 999"])),
        ];
        let left = link_same(&mut ids, records::CONTACTS, &here, changes, &|_| false);
        assert_eq!(left.len(), 1);
        assert!(matches!(&left[0], Incoming::Write { shared, .. } if shared == "dev_aaaaaaaa.4"));
        // the smaller id wins: this phone's Sam goes by the other phone's id from now on
        assert_eq!(ids.shared(records::CONTACTS, "7"), "dev_aaaaaaaa.3");

        // on the other phone, whose own id is the smaller one, ours is left alone and nothing is made
        let mut theirs_ids = Ids(BTreeMap::new(), Default::default(), "dev_aaaaaaaa.".into());
        let mut there = BTreeMap::new();
        there.insert("3".to_string(), someone("Sam Smith", &["0412345678"]));
        let left = link_same(
            &mut theirs_ids,
            records::CONTACTS,
            &there,
            vec![theirs(
                "dev_bbbbbbbb.7",
                someone("Sam Smith", &["0412 345 678"]),
            )],
            &|_| false,
        );
        assert!(left.is_empty());
        assert_eq!(theirs_ids.shared(records::CONTACTS, "3"), "dev_aaaaaaaa.3");
    }

    #[test]
    fn a_contact_that_moved_to_a_new_id_elsewhere_is_moved_not_deleted() {
        // the other phone's Android joined two contacts and Sam's id changed: the old id is deleted there and Sam comes
        // again under a new one; here Sam (local 7) is linked to the old one
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        ids.link(records::CONTACTS, "7", "dev_aaaaaaaa.1");
        let mut here = BTreeMap::new();
        here.insert("7".to_string(), someone("Sam Smith", &["0412345678"]));
        let changes = vec![
            Incoming::Delete("7".into()),
            Incoming::Write {
                shared: "dev_aaaaaaaa.5".into(),
                local: None,
                data: someone("Sam Smith", &["0412345678"]),
            },
        ];
        let left = link_same(&mut ids, records::CONTACTS, &here, changes, &|_| false);
        assert!(left.is_empty(), "nothing deleted, nothing made");
        assert_eq!(ids.shared(records::CONTACTS, "7"), "dev_aaaaaaaa.5");
    }

    #[test]
    fn a_delete_never_takes_what_this_phones_own_record_still_holds() {
        // a 0.22.0 phone sent Sam as dev_aaaaaaaa.1; this phone (0.23.0) has Sam as local 7 under its own record
        // dev_bbbbbbbb.7, and an older round linked 7 to the 0.22.0 id before this phone's own id was sent again.
        // The 0.22.0 phone then loses its contacts permission and deletes everything it sent: Sam stays here.
        let d = tempfile::tempdir().unwrap();
        let st = Store::open(d.path()).unwrap();
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        let mut here = BTreeMap::new();
        here.insert("7".to_string(), someone("Sam Smith", &["0412345678"]));
        st.put(
            records::CONTACTS,
            "dev_bbbbbbbb.7",
            someone("Sam Smith", &["0412345678"]),
            1,
        )
        .unwrap();
        let gone = |id: &str| plenty_store::TakenIn {
            collection: records::CONTACTS.into(),
            id: id.into(),
            rev: 3,
            deleted: true,
            deleted_at: Some(2),
            waiting: false,
            data: Value::Null,
        };
        st.take_in(&gone("dev_aaaaaaaa.1")).unwrap();
        // linked to the 0.22.0 id, but this phone's own record still holds Sam: no delete
        ids.link(records::CONTACTS, "7", "dev_aaaaaaaa.1");
        assert!(incoming(&st, &ids, records::CONTACTS, &here)
            .iter()
            .all(|c| !matches!(c, Incoming::Delete(_))));
        // linked to the 0.22.0 id and nothing else holds Sam: the person deleted Sam there, so it goes here too
        let mut moved = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        moved.link(records::CONTACTS, "7", "dev_aaaaaaaa.1");
        st.take_in(&gone("dev_bbbbbbbb.7")).unwrap();
        assert_eq!(
            incoming(&st, &moved, records::CONTACTS, &here),
            vec![Incoming::Delete("7".into())]
        );
    }

    /// Eight calls here, sent; then another phone deletes all eight.
    fn eight_calls_deleted_elsewhere() -> (tempfile::TempDir, Kept, Fake) {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        for i in 1..=8 {
            fake.calls.borrow_mut().push(call(&i.to_string(), 1000 * i));
        }
        assert_eq!(scan_all(&mut k, &fake), 8);
        for i in 1..=8 {
            k.store
                .as_ref()
                .unwrap()
                .take_in(&plenty_store::TakenIn {
                    collection: records::CALLS.into(),
                    id: i.to_string(),
                    rev: 2,
                    deleted: true,
                    deleted_at: Some(5),
                    waiting: false,
                    data: Value::Null,
                })
                .unwrap();
        }
        (dir, k, fake)
    }

    #[test]
    fn a_mass_delete_is_held_then_removed_when_the_person_says_so() {
        let (_d, mut k, fake) = eight_calls_deleted_elsewhere();
        write_back_all(&mut k, &fake);
        assert_eq!(fake.calls.borrow().len(), 8, "nothing deleted yet");
        assert_eq!(held_deletes(&k), 8);
        assert_eq!(
            held_words(&k).as_deref(),
            Some("Another phone removed 8 calls. Remove them here too?")
        );
        assert_eq!(remove_held(&mut k, &fake, true), 8);
        assert!(fake.calls.borrow().is_empty());
        assert_eq!(held_deletes(&k), 0);
        assert!(held_words(&k).is_none());
    }

    #[test]
    fn a_mass_delete_is_held_then_kept_and_sent_again() {
        let (_d, mut k, fake) = eight_calls_deleted_elsewhere();
        write_back_all(&mut k, &fake);
        assert_eq!(keep_held(&mut k, 77), 8);
        assert!(held_words(&k).is_none());
        // the next round sends them again under new ids, and nothing is deleted
        scan_all(&mut k, &fake);
        write_back_all(&mut k, &fake);
        assert_eq!(fake.calls.borrow().len(), 8);
        assert_eq!(held_deletes(&k), 0);
        let ids = Ids::load(&k);
        let again = ids.shared(records::CALLS, "3");
        assert_eq!(again, "3.kept77");
        let r = k
            .store
            .as_ref()
            .unwrap()
            .get(records::CALLS, &again)
            .unwrap()
            .unwrap();
        assert!(!r.deleted);
    }

    #[test]
    fn many_deletes_at_once_are_held() {
        assert!(!too_many_deletes(5, 6));
        assert!(!too_many_deletes(6, 100));
        assert!(too_many_deletes(6, 20));
        assert!(too_many_deletes(40, 40));
    }

    #[test]
    fn a_private_contact_and_a_group_are_never_matched() {
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        let mut here = BTreeMap::new();
        here.insert("p1".to_string(), someone("Sam", &["0412345678"]));
        let change = Incoming::Write {
            shared: "dev_aaaaaaaa.3".into(),
            local: None,
            data: someone("Sam", &["0412345678"]),
        };
        let left = link_same(&mut ids, records::CONTACTS, &here, vec![change], &|l| {
            l == "p1"
        });
        assert_eq!(left.len(), 1);
    }

    #[test]
    fn the_same_call_and_text_are_linked() {
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        let mut calls = BTreeMap::new();
        calls.insert(
            "55".to_string(),
            json!({"number": "0412345678", "type": "incoming", "start": 1_700_000_000_123_i64, "duration": 30}),
        );
        let left = link_same(
            &mut ids,
            records::CALLS,
            &calls,
            vec![Incoming::Write {
                shared: "dev_aaaaaaaa.55".into(),
                local: None,
                data: json!({"number": "+61412345678", "type": "incoming", "start": 1_700_000_000_456_i64, "duration": 30}),
            }],
            &|_| false,
        );
        assert!(left.is_empty());
        let mut texts = BTreeMap::new();
        texts.insert(
            "sms9".to_string(),
            json!({"addresses": ["0412345678"], "type": "in", "body": "Hi", "date": 1_700_000_000_000_i64}),
        );
        let left = link_same(
            &mut ids,
            records::MESSAGES,
            &texts,
            vec![Incoming::Write {
                shared: "dev_aaaaaaaa.sms2".into(),
                local: None,
                data: json!({"addresses": ["+61412345678"], "type": "in", "body": "Hi there", "date": 1_700_000_000_000_i64}),
            }],
            &|_| false,
        );
        assert_eq!(left.len(), 1);
    }

    #[test]
    fn one_of_the_four_apps_syncs_androids_stores() {
        use talk::flavour::Flavour::*;
        assert!(syncs_android_stores(Talk, &[]));
        assert!(syncs_android_stores(Contacts, &[Phone, Messages]));
        assert!(!syncs_android_stores(Contacts, &[Talk]));
        assert!(!syncs_android_stores(Messages, &[Phone]));
        assert!(syncs_android_stores(Talk, &[Contacts, Phone, Messages]));
    }

    #[test]
    fn a_pull_without_permission_is_written_once_its_given() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        pulled(&k);
        // joined before the permissions and roles (Talk 0.24.3 on a new phone): nothing can be written yet
        let none = Fake {
            no_contacts: true,
            ..Fake::default()
        };
        assert_eq!(write_back_all(&mut k, &none), 0);
        assert_eq!(
            waiting(&k),
            Waiting {
                contacts: 1,
                calls: 1,
                texts: 1
            }
        );
        assert!(pending_write(&k), "never left quietly");
        assert!(none
            .lines
            .borrow()
            .iter()
            .any(|l| l.contains("waiting 1 contacts")));
        // the round after, nothing new: it's still waiting, and written as soon as the phone allows it
        let k2 = Kept::load(dir.path());
        assert!(pending_write(&k2));
        assert!(should_write(&k2, [false, false, false], 10));
        wrote_with(&mut k, [false, false, false], 10);
        assert!(
            !should_write(&k, [false, false, false], 20),
            "same as before: rests"
        );
        assert!(should_write(&k, [true, true, true], 20), "given: at once");
        assert!(should_write(&k, [false, false, false], 10 + WRITE_AGAIN_MS));
        let all = Fake {
            both: true,
            ..Fake::default()
        };
        assert_eq!(write_back_all(&mut k, &all), 3);
        assert_eq!(*all.contacts_added.borrow(), 1);
        assert_eq!(all.calls.borrow().len(), 1);
        assert_eq!(all.texts.borrow().len(), 1);
        assert_eq!(waiting(&k), Waiting::default());
        assert!(!pending_write(&k));
        assert!(!should_write(&k, [true, true, true], 30 + WRITE_AGAIN_MS));
    }

    #[test]
    fn calls_and_texts_wait_until_both_roles() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        pulled(&k);
        // contacts may be written, but the app isn't the default phone and texting app yet
        let contacts_only = Fake::default();
        assert_eq!(write_back_all(&mut k, &contacts_only), 1);
        assert_eq!(
            waiting(&k),
            Waiting {
                contacts: 0,
                calls: 1,
                texts: 1
            }
        );
        assert!(pending_write(&k));
    }

    #[test]
    fn a_hand_import_then_a_restore_makes_no_doubles() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        // brought in by hand from a backup first (24 Dec: the 6a's export on the 9a)
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        fake.calls.borrow_mut().push(call("55", 1_700_000_000_123));
        let mut row = Map::new();
        for (key, v) in [
            ("address", json!("0412345678")),
            ("type", json!(1)),
            ("body", json!("Hi")),
            ("date", json!(1_700_000_000_000_i64)),
            ("read", json!(1)),
            ("thread_id", json!(3)),
            ("sub_id", json!(0)),
        ] {
            row.insert(key.into(), v);
        }
        fake.texts.borrow_mut().push(row);
        // then the restore's copies of the same things, from the old phone's install
        let st = k.store.as_ref().unwrap();
        st.put(
            records::CALLS,
            "dev_aaaaaaaa.17",
            json!({"number": "+61412345678", "type": "missed", "start": 1_700_000_000_456_i64, "duration": 0}),
            1,
        )
        .unwrap();
        st.put(
            records::MESSAGES,
            "dev_aaaaaaaa.sms4",
            json!({"thread": "8", "addresses": ["+61412345678"], "type": "in", "body": "Hi", "date": 1_700_000_000_400_i64, "read": true, "sim": "0", "parts": []}),
            1,
        )
        .unwrap();
        assert!(migrate_0246(&mut k, true));
        assert!(pending_write(&k));
        assert!(!migrate_0246(&mut k, true), "once");
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert_eq!(fake.calls.borrow().len(), 1, "no double call");
        assert_eq!(fake.texts.borrow().len(), 1, "no double text");
        assert_eq!(waiting(&k), Waiting::default());
        assert!(!pending_write(&k));
    }

    #[test]
    fn two_copies_of_one_thing_in_a_round_are_written_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        let st = k.store.as_ref().unwrap();
        for id in ["dev_aaaaaaaa.3", "dev_bbbbbbbb.8"] {
            st.put(
                records::CALLS,
                id,
                json!({"number": "0400000000", "type": "outgoing", "start": 2000, "duration": 60}),
                1,
            )
            .unwrap();
        }
        assert_eq!(write_back_all(&mut k, &fake), 1);
        assert_eq!(fake.calls.borrow().len(), 1);
        assert_eq!(
            Ids::load(&k).shared(records::CALLS, "100"),
            "dev_aaaaaaaa.3"
        );
        // and the next round leaves the second copy linked to what's here, not written
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert_eq!(fake.calls.borrow().len(), 1);
    }

    #[test]
    fn the_links_the_other_way_round_find_what_the_search_finds() {
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        ids.link(records::CALLS, "5", "x");
        ids.link(records::CALLS, "4", "x");
        ids.link(records::CONTACTS, "9", "x");
        ids.link(records::MESSAGES, "sms1", "y");
        let mut locals = BTreeMap::new();
        locals.insert("7".to_string(), json!({}));
        let rev = ids.reverse(records::CALLS);
        for shared in ["x", "y", "dev_bbbbbbbb.7", "7", "8"] {
            assert_eq!(
                ids.local_in(&rev, shared, &locals),
                ids.local(records::CALLS, shared, &locals),
                "{shared}"
            );
        }
        assert_eq!(ids.local_in(&rev, "x", &locals).as_deref(), Some("4"));
    }

    /// What a version before 0.25.0 left after a delete on this phone with its "Deletes reach Plenty Connect" switch
    /// off: the record kept on Plenty Connect and noted as kept off this phone, no longer one this phone has.
    fn kept_off_by_an_older_version(k: &mut Kept, collection: &str, id: &str) {
        let mut ids = Ids::load(k);
        ids.1.remove(&format!("{collection}:{id}"));
        ids.save(k);
        keep_removed(k, collection, &[id.to_string()].into_iter().collect());
    }

    #[test]
    fn a_delete_here_reaches_the_household_and_what_was_kept_off_stays_off() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        fake.calls.borrow_mut().push(call("7", 1000));
        fake.calls.borrow_mut().push(call("8", 9000));
        assert_eq!(scan_all(&mut k, &fake), 2);
        // deleted in the phone app (or in Talk): the delete goes to Plenty Connect and the other devices
        fake.calls.borrow_mut().remove(0);
        assert_eq!(scan_all(&mut k, &fake), 1, "one delete to send");
        let st = k.store.as_ref().unwrap();
        assert!(st.get(records::CALLS, "7").unwrap().unwrap().deleted);
        assert!(!st.get(records::CALLS, "8").unwrap().unwrap().deleted);
        assert_eq!(removed_here(&k, records::CALLS), 0, "nothing kept off");
        // one an older version kept off this phone stays off: never deleted, never written back
        fake.calls.borrow_mut().push(call("9", 12000));
        assert_eq!(scan_all(&mut k, &fake), 1);
        fake.calls.borrow_mut().retain(|c| c["id"] != "9");
        kept_off_by_an_older_version(&mut k, records::CALLS, "9");
        assert_eq!(scan_all(&mut k, &fake), 0, "nothing to send");
        let r = k
            .store
            .as_ref()
            .unwrap()
            .get(records::CALLS, "9")
            .unwrap()
            .unwrap();
        assert!(!r.deleted, "the server and the other devices keep it");
        assert_eq!(write_back_all(&mut k, &fake), 0);
        assert_eq!(removed_here(&k, records::CALLS), 1);
        // and it comes back when the person asks
        assert_eq!(bring_back(&mut k, records::CALLS), 1);
        assert_eq!(write_back_all(&mut k, &fake), 1);
        assert_eq!(fake.calls.borrow().len(), 2);
        assert_eq!(removed_here(&k, records::CALLS), 0);
    }

    #[test]
    fn a_thing_removed_here_and_made_again_takes_its_old_id() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let fake = Fake {
            both: true,
            ..Fake::default()
        };
        fake.calls.borrow_mut().push(call("7", 1000));
        scan_all(&mut k, &fake);
        fake.calls.borrow_mut().clear();
        kept_off_by_an_older_version(&mut k, records::CALLS, "7");
        scan_all(&mut k, &fake);
        assert_eq!(removed_here(&k, records::CALLS), 1);
        // back from the bin, under a new id
        fake.calls.borrow_mut().push(call("31", 1000));
        assert_eq!(
            scan_all(&mut k, &fake),
            0,
            "the same record, nothing new sent"
        );
        assert_eq!(removed_here(&k, records::CALLS), 0);
        assert_eq!(Ids::load(&k).shared(records::CALLS, "31"), "7");
        assert!(k
            .store
            .as_ref()
            .unwrap()
            .get(records::CALLS, "31")
            .unwrap()
            .is_none());
    }

    #[test]
    fn contacts_refused_with_the_permission_held_never_ask_for_it() {
        let ten = Waiting {
            contacts: 10,
            ..Waiting::default()
        };
        let said = waiting_words_for(ten, "Plenty Talk", true).unwrap();
        assert!(!said.contains("Allow"), "{said}");
        assert!(said.starts_with("10 contacts from Plenty Connect couldn't be saved"));
        let asked = waiting_words_for(ten, "Plenty Talk", false).unwrap();
        assert!(asked.contains("Allow Plenty Talk"), "{asked}");
    }

    #[test]
    fn what_waits_is_said_in_words() {
        assert_eq!(waiting_words(Waiting::default(), "Plenty Talk"), None);
        assert_eq!(
            waiting_words(
                Waiting {
                    contacts: 12,
                    calls: 1,
                    texts: 120
                },
                "Plenty Talk"
            )
            .as_deref(),
            Some("12 contacts, 1 call and 120 texts from Plenty Connect are waiting. Make Plenty Talk your phone and texting app to bring them in.")
        );
        assert_eq!(
            waiting_words(
                Waiting {
                    contacts: 1,
                    ..Waiting::default()
                },
                "Plenty Contacts"
            )
            .as_deref(),
            Some("1 contact from Plenty Connect is waiting. Allow Plenty Contacts to change your contacts to bring it in.")
        );
    }

    #[test]
    fn calls_and_texts_go_in_together_and_are_linked() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        pulled(&k);
        k.store
            .as_ref()
            .unwrap()
            .put(
                records::CALLS,
                "other-10",
                json!({"number": "0400000001", "type": "missed", "start": 3000, "duration": 0, "note": "Dentist"}),
                1,
            )
            .unwrap();
        let fake = Fake {
            both: true,
            bulk: true,
            ..Fake::default()
        };
        // the contact, two calls and a text
        assert_eq!(write_back_all(&mut k, &fake), 4);
        assert_eq!(fake.calls.borrow().len(), 2);
        assert_eq!(fake.texts.borrow().len(), 1);
        let ids = Ids::load(&k);
        let call_ids: Vec<String> = fake
            .calls
            .borrow()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect();
        let shared: Vec<String> = call_ids
            .iter()
            .map(|id| ids.shared(records::CALLS, id))
            .collect();
        assert!(shared.contains(&"other-9".to_string()));
        assert!(shared.contains(&"other-10".to_string()));
        assert_eq!(ids.shared(records::MESSAGES, "sms1"), "other-sms5");
        let noted = fake
            .calls
            .borrow()
            .iter()
            .find(|c| c["number"] == "0400000001")
            .map(|c| c["id"].as_str().unwrap().to_string())
            .unwrap();
        assert_eq!(
            talk::notes::note(&k.notes, &noted, 3000).as_deref(),
            Some("Dentist")
        );
        assert!(fake
            .lines
            .borrow()
            .iter()
            .any(|l| l.contains("calls: 2 of 2 added together")));
        // and nothing goes in twice the round after
        write_back_all(&mut k, &fake);
        assert_eq!(fake.calls.borrow().len(), 2);
        assert_eq!(fake.texts.borrow().len(), 1);
    }

    #[test]
    fn a_pin_on_the_copy_that_came_is_kept_here() {
        // 24 Dec: the 9a's contacts (brought in by hand, no pins) matched to the 6a's pinned ones
        let mut ids = Ids(BTreeMap::new(), Default::default(), "dev_bbbbbbbb.".into());
        let mut here = BTreeMap::new();
        here.insert("7".to_string(), someone("Mum", &["0412 345 678"]));
        here.insert("8".to_string(), someone("Alex", &["0400 000 001"]));
        let mut pinned = someone("Mum", &["0412 345 678"]);
        pinned["starred"] = json!(true);
        let changes = vec![
            Incoming::Write {
                shared: "dev_aaaaaaaa.3".into(),
                local: None,
                data: pinned,
            },
            // not pinned there: nothing to do
            Incoming::Write {
                shared: "dev_aaaaaaaa.4".into(),
                local: None,
                data: someone("Alex", &["0400 000 001"]),
            },
        ];
        let left = link_same(&mut ids, records::CONTACTS, &here, changes, &|_| false);
        assert_eq!(left.len(), 1, "{left:?}");
        assert!(matches!(
            &left[0],
            Incoming::Write { local: Some(l), data, .. }
                if l == "7" && data["starred"] == json!(true) && data.get(STAR_ONLY).is_some()
        ));
        // already pinned here: nothing
        let mut here_pinned = here.clone();
        here_pinned.insert("7".to_string(), {
            let mut m = someone("Mum", &["0412 345 678"]);
            m["starred"] = json!(true);
            m
        });
        let mut again = someone("Mum", &["0412 345 678"]);
        again["starred"] = json!(true);
        let left = link_same(
            &mut ids,
            records::CONTACTS,
            &here_pinned,
            vec![Incoming::Write {
                shared: "dev_aaaaaaaa.9".into(),
                local: None,
                data: again,
            }],
            &|_| false,
        );
        assert!(left.is_empty());
    }

    #[test]
    fn a_pin_goes_up_and_comes_down_as_an_edit() {
        // a contact pinned on one phone is the record with starred; the other phone writes it with Android's starred
        let c = talk::records::Contact {
            given: "Mum".into(),
            starred: true,
            ..talk::records::Contact::default()
        };
        let record = records::contact_record(&c, false, &[]);
        assert_eq!(record["starred"], json!(true));
        let back = records::contact_from_record("dev_aaaaaaaa.3", &record);
        assert!(back.starred);
        let ops = rows::update_ops("40", &back, &BTreeMap::new());
        assert!(ops
            .iter()
            .any(|o| o.values.get("starred") == Some(&json!(1))));
        let ops = rows::insert_ops(&back, &BTreeMap::new());
        assert!(ops
            .iter()
            .any(|o| o.values.get("starred") == Some(&json!(1))));
    }

    /// Android's contacts as raw contacts, each in a contact, with Plenty's marks (0.25.0's doubles).
    #[derive(Default)]
    struct Book {
        /// (raw contact, contact)
        raws: RefCell<Vec<(i64, i64)>>,
        /// (raw contact, record on Plenty Connect): Plenty's marks
        marks: RefCell<Vec<(i64, String)>>,
        /// The raw contacts a batch changed.
        changed: RefCell<Vec<i64>>,
    }

    impl Book {
        /// Android moves a raw contact into another contact (joined, split or synced).
        fn moved(&self, raw: i64, contact: i64) {
            for r in self.raws.borrow_mut().iter_mut().filter(|r| r.0 == raw) {
                r.1 = contact;
            }
        }
    }

    fn row(pairs: &[(&str, Value)]) -> Row {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect()
    }

    impl Stores for Book {
        fn now(&self) -> i64 {
            5000
        }
        fn contacts_in_talk(&self) -> bool {
            true
        }
        fn query(&self, q: &Query) -> Option<Vec<Row>> {
            let raws = self.raws.borrow();
            let filter = q.filter.as_deref().unwrap_or("");
            if q.uri == rows::DATA && filter.starts_with("mimetype") {
                let want = q.args.get(1);
                let found = self
                    .marks
                    .borrow()
                    .iter()
                    .filter(|(_, id)| want.is_none_or(|w| w == id))
                    .filter_map(|(raw, id)| {
                        let (_, cid) = raws.iter().find(|(r, _)| r == raw)?;
                        Some(row(&[
                            ("raw_contact_id", json!(raw)),
                            ("contact_id", json!(cid)),
                            ("data1", json!(id)),
                        ]))
                    })
                    .collect();
                return Some(found);
            }
            if q.uri == rows::RAW {
                let arg: i64 = q.args.first()?.parse().ok()?;
                let by_contact = filter.starts_with("contact_id");
                return Some(
                    raws.iter()
                        .filter(|(r, c)| if by_contact { *c == arg } else { *r == arg })
                        .map(|(r, c)| row(&[("_id", json!(r)), ("contact_id", json!(c))]))
                        .collect(),
                );
            }
            Some(Vec::new())
        }
        fn call_log(&self) -> String {
            "[]".into()
        }
        fn add_call(&self, _json: &str) -> String {
            String::new()
        }
        fn delete_calls(&self, _ids: &[String]) -> bool {
            true
        }
        fn insert(&self, _uri: &str, _values: &Map<String, Value>) -> Option<String> {
            None
        }
        fn batch(&self, ops: &[Op]) -> Option<Vec<String>> {
            let mut out = Vec::new();
            let mut new_raw = None;
            for o in ops {
                if o.op == "insert" && o.uri == rows::RAW {
                    let mut raws = self.raws.borrow_mut();
                    let id = raws.iter().map(|r| r.0).max().unwrap_or(0) + 1;
                    raws.push((id, 100 + id));
                    new_raw = Some(id);
                    out.push(format!("{}/{id}", rows::RAW));
                    continue;
                }
                if let ("update", Some((_, args))) = (o.op.as_str(), &o.filter) {
                    if o.uri == rows::RAW {
                        self.changed.borrow_mut().push(args[0].parse().unwrap());
                    }
                }
                if o.values.get("mimetype") == Some(&json!(rows::mime::MARK)) {
                    let raw = o.values.get("raw_contact_id").and_then(Value::as_i64);
                    let id = o.values["data1"].as_str().unwrap().to_string();
                    self.marks.borrow_mut().push((raw.or(new_raw).unwrap(), id));
                }
                out.push(String::new());
            }
            Some(out)
        }
        fn delete(&self, uri: &str, filter: &str, args: &[&str]) -> bool {
            if uri != rows::RAW || filter != "_id = ?" {
                return false;
            }
            let raw: i64 = args[0].parse().unwrap();
            self.raws.borrow_mut().retain(|r| r.0 != raw);
            self.marks.borrow_mut().retain(|m| m.0 != raw);
            true
        }
        fn thread_for(&self, _n: &str) -> Option<i64> {
            None
        }
        fn holds_both(&self) -> bool {
            false
        }
    }

    fn mia(shared: &str, local: Option<&str>) -> Incoming {
        Incoming::Write {
            shared: shared.into(),
            local: local.map(str::to_string),
            data: json!({"name": {"given": "Mia", "family": "Thompson"}, "emails": ["mia@example.org"]}),
        }
    }

    fn linked(ids: &Ids, shared: &str) -> Option<String> {
        ids.reverse(records::CONTACTS).get(shared).cloned()
    }

    #[test]
    fn a_contact_new_from_plenty_connect_lives_in_talk_never_in_the_phones_list() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let book = Book::default();
        let mut ids = Ids::load(&k);
        let c = records::CONTACTS;
        let n = write_back(&mut k, &book, &mut ids, c, &[mia("conn-9", None)]);
        assert_eq!(n, 1);
        assert!(book.raws.borrow().is_empty(), "nothing in the phone's list");
        let local = linked(&ids, "conn-9").unwrap();
        assert!(is_private(&k, &local));
        // its next change lands on it in Talk's store, still not in the phone's list
        let n = write_back(&mut k, &book, &mut ids, c, &[mia("conn-9", Some(&local))]);
        assert_eq!(n, 1);
        assert!(book.raws.borrow().is_empty());
        // and it's sent as Talk's own (the copy for other apps never is)
        let here = locals(&k, &book, c);
        assert!(here.contains_key(&local));
    }

    #[test]
    fn a_contact_android_joined_is_found_by_its_mark_never_made_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let book = Book::default();
        // made by Plenty in the phone's list before 0.25.8: it stays there and keeps being written there
        book.raws.borrow_mut().push((1, 101));
        book.marks.borrow_mut().push((1, "conn-1".to_string()));
        let mut ids = Ids::load(&k);
        let c = records::CONTACTS;
        let n = write_back(&mut k, &book, &mut ids, c, &[mia("conn-1", None)]);
        assert_eq!(n, 1);
        assert_eq!(*book.raws.borrow(), vec![(1, 101)]);
        assert_eq!(*book.marks.borrow(), vec![(1, "conn-1".to_string())]);
        assert_eq!(linked(&ids, "conn-1").as_deref(), Some("101"));
        // Android joins it with Declan's own Mia (raw contact 9) into contact 555: the old link points at nothing
        book.raws.borrow_mut().push((9, 555));
        book.moved(1, 555);
        let again = [mia("conn-1", Some("101"))];
        let n = write_back(&mut k, &book, &mut ids, c, &again);
        assert_eq!(n, 1);
        assert_eq!(book.raws.borrow().len(), 2, "never made again");
        assert_eq!(*book.changed.borrow(), vec![1, 1], "ours, never Declan's");
        assert_eq!(linked(&ids, "conn-1").as_deref(), Some("555"));
    }

    #[test]
    fn a_contact_linked_before_the_mark_takes_it_and_survives_a_merge_in_contacts() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let book = Book::default();
        book.raws.borrow_mut().push((7, 70));
        let mut ids = Ids::load(&k);
        ids.link(records::CONTACTS, "70", "conn-2");
        let c = records::CONTACTS;
        // linked by 0.24.9, no mark: changed where it is, and marked
        let first = [mia("conn-2", Some("70"))];
        let n = write_back(&mut k, &book, &mut ids, c, &first);
        assert_eq!(n, 1);
        assert_eq!(*book.marks.borrow(), vec![(7, "conn-2".to_string())]);
        // merged with another contact in the Contacts app: contact 71 now
        book.raws.borrow_mut().push((8, 71));
        book.moved(7, 71);
        let n = write_back(&mut k, &book, &mut ids, c, &first);
        assert_eq!(n, 1);
        assert_eq!(book.raws.borrow().len(), 2);
        assert_eq!(*book.changed.borrow(), vec![7, 7]);
        assert_eq!(book.marks.borrow().len(), 1, "marked once");
        assert_eq!(linked(&ids, "conn-2").as_deref(), Some("71"));
    }

    #[test]
    fn doubles_made_by_plenty_go_and_an_accounts_own_contacts_stay() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let book = Book::default();
        // after an account's sync: two of ours for one record, and the account's own copy (no mark)
        *book.raws.borrow_mut() = vec![(1, 101), (2, 102), (3, 103)];
        *book.marks.borrow_mut() = vec![(1, "conn-3".into()), (2, "conn-3".into())];
        let mut ids = Ids::load(&k);
        ids.link(records::CONTACTS, "102", "conn-3");
        assert_eq!(tidy_marked(&book, &ids), 1);
        // the linked one kept, and the account's own
        let left = book.raws.borrow().clone();
        assert_eq!(left, vec![(2, 102), (3, 103)]);
        assert_eq!(tidy_marked(&book, &ids), 0, "nothing more");
    }

    #[test]
    fn a_link_android_moved_is_matched_again_not_made_again() {
        let mut here = BTreeMap::new();
        here.insert("5".to_string(), json!({}));
        let changes = vec![
            mia("conn-4", Some("4")),
            mia("conn-5", Some("5")),
            mia("conn-6", Some("p1")),
        ];
        let mut ids = Ids::default();
        ids.link(records::CONTACTS, "4", "conn-4");
        let out = unlink_moved(&mut ids, &here, changes.clone(), &|l| l == "p1");
        assert_eq!(out[0], mia("conn-4", None), "matched again");
        assert_eq!(out[1], changes[1]);
        assert_eq!(out[2], changes[2], "a private one keeps its link");
        assert!(linked(&ids, "conn-4").is_none(), "the old link goes");
        // nothing read: every link stays
        let kept = unlink_moved(&mut ids, &BTreeMap::new(), changes.clone(), &|_| false);
        assert_eq!(kept, changes);
    }

    #[test]
    fn where_a_thing_sits_on_each_phone_is_never_sent_back_and_forth() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let st = k.store.as_ref().unwrap();
        let mut ids = Ids::default();
        let zara = |s: &str| json!({"name": {"display": "Zara"}, "phones": [], "source": s});
        let text = |t: &str| json!({"thread": t, "addresses": ["0491570737"], "body": "Hi"});
        let call = |n: &str| json!({"number": "0491570737", "name": n, "type": "missed"});
        let cases = [
            (records::CONTACTS, zara("DEVICE"), zara("Plenty")),
            (records::MESSAGES, text("82"), text("1")),
            (records::CALLS, call(""), call("Zara")),
        ];
        for (collection, here, mirror) in cases {
            let shared = ids.shared(collection, "9");
            st.put(collection, &shared, mirror, 1).unwrap();
            let locals = BTreeMap::from([("9".to_string(), here)]);
            assert_eq!(
                scan(st, &mut ids, collection, &locals, 2),
                0,
                "{collection}: nothing to send"
            );
            assert!(
                incoming(st, &ids, collection, &locals).is_empty(),
                "{collection}: nothing to write"
            );
        }
        // a contact made private (or private no longer) is a real change
        let shared = ids.shared(records::CONTACTS, "9");
        let private = zara(talk::takeover::PRIVATE_SOURCE);
        let locals = BTreeMap::from([("9".to_string(), private)]);
        assert_eq!(scan(st, &mut ids, records::CONTACTS, &locals, 3), 1);
        let got = st.get(records::CONTACTS, &shared).unwrap().unwrap();
        assert_eq!(got.data["source"], talk::takeover::PRIVATE_SOURCE);
        // and so is anything else
        let locals = BTreeMap::from([("9".to_string(), text("82"))]);
        let mut changed = text("82");
        changed["body"] = json!("Hello");
        st.put(
            records::MESSAGES,
            &ids.shared(records::MESSAGES, "9"),
            changed,
            4,
        )
        .unwrap();
        assert_eq!(incoming(st, &ids, records::MESSAGES, &locals).len(), 1);
    }
}
