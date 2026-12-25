//! TALK-05: each contact's colour and each call's note, the same in Talk, Phone, Messages and Contacts, and on every
//! device through Plenty Connect.
//!
//! The four apps read the same contacts and call log from Android, but each kept its own colours and notes, so a
//! colour set in Contacts or a note written in Phone stayed in that app. Plenty Core 0.34.3's family store is one
//! shared place for them, held by the first of the four on the phone and reached by the others through the family
//! door; the app holding it syncs it as `talk-extras` (newest change wins, both ways). A taken-away one is kept as
//! `null`, so the removal travels too. The keys say the same thing on every phone:
//!
//! - `colour:p:<last nine digits>` → `{"colour": "#RRGGBB"}`, once for each of the contact's numbers (a contact
//!   with no number: `colour:n:<name, lower case>`);
//! - `note:<last nine digits>:<the call's start, ms>` → `{"text": "…"}` (a hidden number: no digits).
//!
//! Each app keeps its own copy as before (its screens read it at once, never across apps), and an exchange keeps the
//! two in step: [`to_send`] what's newer here goes into the family store, [`take`] what's newer there comes here, put
//! on this phone's contacts and calls through a [`Book`]. The first exchange with a holder moves everything the app
//! had (the migration); nothing is deleted.

use std::collections::BTreeMap;

pub use plenty_model::extras::{Extra, FamilyStore};
use serde_json::{json, Value};

use crate::kept::Kept;

/// The family store's collection for Talk's extras (synced as itself).
pub const COLLECTION: &str = "talk-extras";
/// The start of the key for the newest change this app has handed to the family store, one per app holding it (ms;
/// this phone's own, never synced or backed up). A new holder (the one before was removed) gets everything again.
pub const SENT_MARK: &str = "talk_extras_sent";

/// The key of [`SENT_MARK`] for the app holding the family store.
pub fn sent_mark(host: &str) -> String {
    format!("{SENT_MARK}:{host}")
}

/// What the keys need of this phone's own lists: each contact's numbers, each call's number and start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Book {
    /// Each contact's lookup key → its colour keys' parts (`p:<digits>` for each number, else `n:<name>`).
    pub contacts: BTreeMap<String, Vec<String>>,
    /// Each call in the log: its id, its number's last nine digits, its start (ms).
    pub calls: Vec<(String, String, i64)>,
}

impl Book {
    /// A contact: its lookup key, its numbers and its name.
    pub fn add_contact(&mut self, lookup: &str, numbers: &[String], name: &str) {
        let mut parts: Vec<String> = numbers
            .iter()
            .map(|n| talk::numbers::digits(n))
            .filter(|d| !d.is_empty())
            .map(|d| format!("p:{d}"))
            .collect();
        parts.dedup();
        if parts.is_empty() {
            let name = name.trim().to_lowercase();
            if name.is_empty() {
                return;
            }
            parts.push(format!("n:{name}"));
        }
        self.contacts.insert(lookup.to_string(), parts);
    }

    /// A call in the log.
    pub fn add_call(&mut self, id: &str, number: &str, start: i64) {
        let digits = talk::numbers::digits(number);
        self.calls.push((id.to_string(), digits, start));
    }

    fn digits_of_call(&self, id: &str) -> Option<String> {
        self.calls
            .iter()
            .find(|(c, _, _)| c == id)
            .map(|(_, d, _)| d.clone())
    }

    /// The one call here with this number and start, if there's exactly one.
    fn call_for(&self, digits: &str, start: i64) -> Option<String> {
        let mut found = self
            .calls
            .iter()
            .filter(|(_, d, s)| *s == start && d == digits);
        let first = found.next()?;
        found.next().is_none().then(|| first.0.clone())
    }

    /// Every contact a colour key's part belongs to.
    fn contacts_for(&self, part: &str) -> Vec<String> {
        self.contacts
            .iter()
            .filter(|(_, parts)| parts.iter().any(|p| p == part))
            .map(|(lookup, _)| lookup.clone())
            .collect()
    }
}

/// The book for this phone, from Android's contacts and call log (what the app may read: a list it can't read is
/// left out, and what belongs to it waits).
pub fn book_from(s: &dyn crate::sync::Stores) -> Book {
    let mut book = Book::default();
    let rows = s.query(&crate::rows::contacts_query()).unwrap_or_default();
    for c in crate::rows::contacts_from_rows(&rows, &BTreeMap::new()) {
        let numbers: Vec<String> = c.contact.phones.iter().map(|p| p.value.clone()).collect();
        book.add_contact(&c.lookup, &numbers, &c.contact.display(false));
    }
    for call in crate::rows::calls_from_log(&s.call_log(), |_| 0) {
        book.add_call(&call.id, &call.number, call.start);
    }
    book
}

/// A colour's key.
pub fn colour_key(part: &str) -> String {
    format!("colour:{part}")
}

/// A call's note's key.
pub fn note_key(digits: &str, start: i64) -> String {
    format!("note:{digits}:{start}")
}

/// What one key is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A contact's colour, by a colour key's part (`p:<digits>` or `n:<name>`).
    Colour(String),
    /// A call's note, by its number's last nine digits and its start.
    Note(String, i64),
}

/// Reads a key; `None` for one Talk doesn't know (a later version's: left alone).
pub fn key(text: &str) -> Option<Key> {
    if let Some(part) = text.strip_prefix("colour:") {
        let known = part.starts_with("p:") || part.starts_with("n:");
        return (known && part.len() > 2).then(|| Key::Colour(part.to_string()));
    }
    let rest = text.strip_prefix("note:")?;
    let (digits, start) = rest.rsplit_once(':')?;
    let start = start.parse().ok()?;
    Some(Key::Note(digits.to_string(), start))
}

/// What this app holds that changed after `since` (ms; -1 the first time: everything, the migration), for the family
/// store. Colours from before 0.24.2 have no time (0), so a newer one anywhere wins over them. A colour on a contact
/// or a note on a call that isn't in `book` waits.
pub fn to_send(k: &Kept, book: &Book, since: i64) -> Vec<Extra> {
    let mut out = Vec::new();
    for (lookup, (colour, changed)) in k.colour_entries() {
        if changed <= since {
            continue;
        }
        let value = colour.map_or(Value::Null, |c| json!({ "colour": c }));
        for part in book.contacts.get(&lookup).into_iter().flatten() {
            out.push(Extra {
                key: colour_key(part),
                value: value.clone(),
                changed,
            });
        }
    }
    for (id, e) in &k.notes {
        if e.changed <= since {
            continue;
        }
        let digits = if e.n.is_empty() {
            book.digits_of_call(id)
        } else {
            Some(e.n.clone())
        };
        let Some(digits) = digits else {
            continue;
        };
        out.push(Extra {
            key: note_key(&digits, e.at),
            value: if e.text.is_empty() {
                Value::Null
            } else {
                json!({ "text": e.text })
            },
            changed: e.changed,
        });
    }
    // 0.24.7: each "It's been a while" (by digits, the same on every phone)
    for (key, value, changed) in crate::checkin::to_send(k, since) {
        out.push(Extra {
            key,
            value,
            changed,
        });
    }
    out
}

/// The newest change among `sent` (for [`sent_mark`]), or `since` when there's none.
pub fn mark_after(sent: &[Extra], since: i64) -> i64 {
    sent.iter().map(|e| e.changed).fold(since, i64::max)
}

/// Takes what the family store holds that's newer than this app's copy, onto this phone's contacts and calls; how
/// many changed here. The caller saves.
pub fn take(k: &mut Kept, book: &Book, from_family: &[Extra]) -> usize {
    // oldest first, so where a contact's numbers carry different colours the newest is the one left
    let mut extras: Vec<&Extra> = from_family.iter().collect();
    extras.sort_by_key(|e| e.changed);
    let mut changed = 0;
    for e in extras {
        if e.key.starts_with(crate::checkin::EXTRA) {
            changed += usize::from(crate::checkin::take(k, &e.key, &e.value, e.changed));
            continue;
        }
        match key(&e.key) {
            Some(Key::Colour(part)) => {
                let colour = e
                    .value
                    .get("colour")
                    .and_then(Value::as_str)
                    .and_then(talk::colour::parse_hex)
                    .map(talk::colour::hex);
                for lookup in book.contacts_for(&part) {
                    let colours = k.colour_entries();
                    let here = colours.get(&lookup);
                    if here.is_some_and(|(c, at)| *at >= e.changed || *c == colour) {
                        continue;
                    }
                    // nothing here and taken away there: nothing to do
                    if here.is_none() && colour.is_none() {
                        continue;
                    }
                    if k.set_colour(&lookup, colour.as_deref(), e.changed) {
                        changed += 1;
                    }
                }
            }
            Some(Key::Note(digits, start)) => {
                let Some(id) = book.call_for(&digits, start) else {
                    continue;
                };
                let here = k.notes.get(&id).filter(|n| n.at == start);
                if here.is_some_and(|n| n.changed >= e.changed) {
                    continue;
                }
                let text = e.value.get("text").and_then(Value::as_str).unwrap_or("");
                if here.is_none() && text.is_empty() {
                    continue;
                }
                if here.is_some_and(|h| h.text == text) {
                    continue;
                }
                k.notes.insert(
                    id,
                    talk::notes::Entry {
                        at: start,
                        text: text.chars().take(talk::notes::MAX_LENGTH).collect(),
                        changed: e.changed,
                        n: digits,
                    },
                );
                changed += 1;
            }
            None => {}
        }
    }
    if changed > 0 {
        talk::notes::trim(&mut k.notes);
    }
    changed
}

/// The start of the key for the newest change this app has already looked at in the family store, one per holder
/// (this phone's own). A quick exchange takes only what's newer; a full one (each Plenty Connect round) looks at
/// everything again, so a note whose call wasn't in the log yet finds it.
pub const SEEN_MARK: &str = "talk_extras_seen";

/// The key of [`SEEN_MARK`] for the app holding the family store.
pub fn seen_mark(host: &str) -> String {
    format!("{SEEN_MARK}:{host}")
}

/// One whole exchange with the family store, held by the app `host` (off the screen's thread when it's another
/// app): what's newer here goes there, then what's newer there comes here. Returns (sent, taken). The caller saves
/// `k`.
pub fn exchange(k: &mut Kept, book: &Book, family: &dyn FamilyStore, host: &str) -> (usize, usize) {
    exchange_with(k, &mut || book.clone(), family, host, true)
}

/// [`exchange`], reading this phone's contacts and call log (`book`) only when something needs them: with nothing
/// new on either side (most openings), nothing is read. `full`: look at everything in the family store, not only
/// what's newer than last time.
pub fn exchange_with(
    k: &mut Kept,
    book: &mut dyn FnMut() -> Book,
    family: &dyn FamilyStore,
    host: &str,
    full: bool,
) -> (usize, usize) {
    let mark_key = sent_mark(host);
    let seen_key = seen_mark(host);
    let mark_of = |k: &Kept, key: &str| {
        k.get(talk::settings::MAIN, key)
            .and_then(|v| v.as_i64())
            .unwrap_or(-1)
    };
    let since = mark_of(k, &mark_key);
    let seen = if full { -1 } else { mark_of(k, &seen_key) };
    let colours_new = k.colour_entries().values().any(|(_, at)| *at > since);
    let notes_new = k.notes.values().any(|e| e.changed > since)
        || !crate::checkin::to_send(k, since).is_empty();
    let all = family.all(COLLECTION);
    let fresh: Vec<Extra> = all.iter().filter(|e| e.changed > seen).cloned().collect();
    if !colours_new && !notes_new && fresh.is_empty() {
        return (0, 0);
    }
    let book = book();
    let out = to_send(k, &book, since);
    let mut sent = 0;
    for e in &out {
        if family.put(COLLECTION, &e.key, e.value.clone(), e.changed) {
            sent += 1;
        }
    }
    let mark = mark_after(&out, since);
    k.set(talk::settings::MAIN, &mark_key, json!(mark));
    let taken = take(k, &book, &fresh);
    // what this app sent itself is seen too (a change made elsewhere meanwhile waits for the next full exchange)
    let newest = mark_after(&all, mark_of(k, &seen_key)).max(mark);
    k.set(talk::settings::MAIN, &seen_key, json!(newest));
    (sent, taken)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn its_been_a_while_goes_through_the_family_store() {
        let mut a = Kept::load(tempfile::tempdir().unwrap().path());
        let mut b = Kept::load(tempfile::tempdir().unwrap().path());
        crate::checkin::set(
            &mut a,
            "412345678",
            crate::checkin::Every::Days(7),
            "Mum",
            "ia",
            1000,
        );
        let out = to_send(&a, &Book::default(), -1);
        assert!(out.iter().any(|e| e.key == "checkin:412345678"));
        assert_eq!(take(&mut b, &Book::default(), &out), 1);
        assert_eq!(
            crate::checkin::of(&b, "412345678").map(|c| c.by),
            Some("ia".to_string())
        );
    }

    const HOST: &str = "org.plentysoftware.talk";

    /// The family store as Plenty Core keeps it: newest change wins.
    #[derive(Default)]
    struct Family(Mutex<BTreeMap<String, Extra>>);

    impl FamilyStore for Family {
        fn get(&self, _coll: &str, key: &str) -> Option<Extra> {
            self.0.lock().unwrap().get(key).cloned()
        }
        fn put(&self, _coll: &str, key: &str, value: Value, changed: i64) -> bool {
            let mut m = self.0.lock().unwrap();
            if m.get(key).is_some_and(|e| e.changed >= changed) {
                return false;
            }
            let e = Extra {
                key: key.to_string(),
                value,
                changed,
            };
            m.insert(key.to_string(), e);
            true
        }
        fn all(&self, _coll: &str) -> Vec<Extra> {
            self.0.lock().unwrap().values().cloned().collect()
        }
    }

    /// Jess (two numbers) and a call from her at 1000, on one phone.
    fn book(lookup: &str, call: &str) -> Book {
        let mut b = Book::default();
        let numbers = ["0412 345 678".to_string(), "07 4700 1234".to_string()];
        b.add_contact(lookup, &numbers, "Jess Lee");
        b.add_contact("0r4-NONE", &[], "Mum");
        b.add_call(call, "+61412345678", 1000);
        b
    }

    #[test]
    fn nothing_new_reads_nothing() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::load(a.path());
        let family = Family::default();
        let mut reads = 0;
        let mut make = || {
            reads += 1;
            book("0r4-ABC", "12")
        };
        let first = exchange_with(&mut k, &mut make, &family, HOST, false);
        assert!(k.set_colour("0r4-ABC", Some("#e8735a"), 10));
        let second = exchange_with(&mut k, &mut make, &family, HOST, false);
        let third = exchange_with(&mut k, &mut make, &family, HOST, false);
        assert_eq!((first, second, third), ((0, 0), (2, 0), (0, 0)));
        assert_eq!(reads, 1);
    }

    #[test]
    fn keys_read_back() {
        assert_eq!(
            key(&colour_key("p:412345678")),
            Some(Key::Colour("p:412345678".into()))
        );
        assert_eq!(
            key(&note_key("412345678", 1000)),
            Some(Key::Note("412345678".into(), 1000))
        );
        assert_eq!(key("note::1000"), Some(Key::Note(String::new(), 1000)));
        assert_eq!(key("note:12"), None);
        // a later version's key is left alone
        assert_eq!(key("sound:12"), None);
        assert_eq!(key("colour:x:12"), None);
    }

    #[test]
    fn a_colour_set_in_contacts_shows_in_phone_and_on_another_phone() {
        let (a, b, c) = (
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
        );
        let (mut contacts, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let here = book("0r4-ABC", "12");
        let family = Family::default();
        assert!(contacts.set_colour("0r4-ABC", Some("#e8735a"), 10));
        // once for each of Jess's numbers
        assert_eq!(exchange(&mut contacts, &here, &family, HOST), (2, 0));
        assert_eq!(exchange(&mut phone, &here, &family, HOST).1, 1);
        assert_eq!(
            phone.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
        // another phone, where Jess has another lookup key: the same colour (the family store synced as itself)
        let mut other = Kept::load(c.path());
        let there = book("0r9-XYZ", "77");
        assert_eq!(exchange(&mut other, &there, &family, HOST).1, 1);
        assert_eq!(
            other.colours().get("0r9-XYZ").map(String::as_str),
            Some("#E8735A")
        );
        // taken away in Phone later: gone in Contacts too, and an older colour doesn't come back
        assert!(phone.set_colour("0r4-ABC", None, 20));
        exchange(&mut phone, &here, &family, HOST);
        exchange(&mut contacts, &here, &family, HOST);
        assert!(contacts.colours().is_empty());
        let older = json!({"colour": "#000000"});
        assert!(!family.put(COLLECTION, &colour_key("p:412345678"), older, 15));
    }

    #[test]
    fn a_contact_with_no_number_goes_by_name() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::load(a.path());
        let family = Family::default();
        assert!(k.set_colour("0r4-NONE", Some("#4A90D9"), 3));
        exchange(&mut k, &book("0r4-ABC", "12"), &family, HOST);
        assert!(family.get(COLLECTION, "colour:n:mum").is_some());
    }

    #[test]
    fn an_edit_that_leaves_the_colour_alone_changes_nothing() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (mut contacts, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let here = book("0r4-ABC", "12");
        let family = Family::default();
        assert!(contacts.set_colour("0r4-ABC", Some("#e8735a"), 10));
        exchange(&mut contacts, &here, &family, HOST);
        // Phone saves the contact later without knowing the colour (automatic): nothing to hand over
        assert!(phone.set_colour("0r4-ABC", None, 20));
        assert_eq!(exchange(&mut phone, &here, &family, HOST), (0, 1));
        assert_eq!(
            phone.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
    }

    #[test]
    fn notes_travel_both_ways_and_the_newest_wins() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (mut talk, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let here = book("0r4-ABC", "12");
        let family = Family::default();
        talk::notes::set(&mut phone.notes, "12", 1000, Some("Ring back"), 5);
        exchange(&mut phone, &here, &family, HOST);
        assert!(family.get(COLLECTION, "note:412345678:1000").is_some());
        exchange(&mut talk, &here, &family, HOST);
        assert_eq!(
            talk::notes::note(&talk.notes, "12", 1000).as_deref(),
            Some("Ring back")
        );
        // changed in Talk, then an older change from Phone loses
        talk::notes::set(&mut talk.notes, "12", 1000, Some("Plumber"), 9);
        exchange(&mut talk, &here, &family, HOST);
        let older = json!({"text": "old"});
        assert!(!family.put(COLLECTION, "note:412345678:1000", older, 7));
        exchange(&mut phone, &here, &family, HOST);
        assert_eq!(
            talk::notes::note(&phone.notes, "12", 1000).as_deref(),
            Some("Plumber")
        );
        // on another phone the same call has another id
        let c = tempfile::tempdir().unwrap();
        let mut other = Kept::load(c.path());
        exchange(&mut other, &book("0r9-XYZ", "77"), &family, HOST);
        assert_eq!(
            talk::notes::note(&other.notes, "77", 1000).as_deref(),
            Some("Plumber")
        );
        // taken away: empty in both
        talk::notes::set(&mut phone.notes, "12", 1000, None, 12);
        exchange(&mut phone, &here, &family, HOST);
        exchange(&mut talk, &here, &family, HOST);
        assert_eq!(talk::notes::note(&talk.notes, "12", 1000), None);
    }

    #[test]
    fn the_first_exchange_moves_everything_then_only_whats_new() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::load(a.path());
        let here = book("0r4-OLD", "3");
        let family = Family::default();
        // a colour from before 0.24.2 (no time) and a note
        let old = json!({"colour": "#4A90D9"});
        let st = k.store.as_ref().unwrap();
        st.put(crate::kept::coll::COLOUR, "0r4-OLD", old, 1)
            .unwrap();
        talk::notes::set(&mut k.notes, "3", 1000, Some("Dentist"), 4);
        assert_eq!(exchange(&mut k, &here, &family, HOST).0, 3);
        // nothing new to send
        assert_eq!(to_send(&k, &here, 4), Vec::new());
        assert!(k.set_colour("0r4-NONE", Some("#7BC47F"), 30));
        assert_eq!(exchange(&mut k, &here, &family, HOST).0, 1);
        assert_eq!(family.all(COLLECTION).len(), 4);
        // a new holder (the one before was removed) gets everything again
        let fresh = Family::default();
        let phone = "org.plentysoftware.phone";
        assert_eq!(exchange(&mut k, &here, &fresh, phone).0, 4);
    }
}
