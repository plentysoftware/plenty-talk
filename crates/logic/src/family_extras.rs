//! TALK-05: each contact's colour and each call's note, the same in Talk, Phone, Messages and Contacts on one phone.
//!
//! The four apps read the same contacts and call log from Android, but each kept its own colours and notes, so a
//! colour set in Contacts or a note written in Phone stayed in that app, and only the app that syncs Android's stores
//! sent its own. Plenty Core 0.34.3's family store is one shared place for them, held by the home app and reached by
//! the others through the family door. Collection [`COLLECTION`], newest change wins, a taken-away one kept as
//! `null` so the removal travels too:
//!
//! - `colour:<lookup key>` → `{"colour": "#RRGGBB"}`
//! - `note:<call id>:<start ms>` → `{"text": "…", "n": "<last nine digits>"}`
//!
//! Lookup keys and call ids are the phone's own (Android's contacts and call log, the same for all four apps), so
//! these stay on the phone: colours and notes reach other devices as they always have, in the contacts and calls
//! records the syncing app sends ([`crate::sync`]), and it reads them from here first.
//!
//! Each app keeps its own copy as before (its screens read it at once, never across apps), and an exchange keeps
//! the two in step: [`to_send`] what's newer here goes into the family store, [`take`] what's newer there comes here.
//! The first exchange moves everything an app had into the family store (the migration); nothing is deleted.

use serde_json::{json, Value};

use crate::kept::Kept;

/// The family store's collection for Talk's extras.
pub const COLLECTION: &str = "talk-extras";
/// The start of the key for the newest change this app has handed to the family store, one per app holding it (ms;
/// this phone's own, never synced or backed up). A new holder (the one before was removed) gets everything again.
pub const SENT_MARK: &str = "talk_extras_sent";

/// The key of [`SENT_MARK`] for the app holding the family store.
pub fn sent_mark(host: &str) -> String {
    format!("{SENT_MARK}:{host}")
}

/// One extra as the family store keeps it: its key, its value (`null` once taken away) and when it changed (ms).
/// The same shape as Plenty Core 0.34.3's `plenty_model::extras::Extra`.
#[derive(Debug, Clone, PartialEq)]
pub struct Extra {
    /// `colour:…` or `note:…`.
    pub key: String,
    /// The value; `null` once taken away.
    pub value: Value,
    /// When it last changed (ms).
    pub changed: i64,
}

/// The family store as Talk uses it (Plenty Core 0.34.3's `FamilyStore`: the home app's own store, or another app's
/// through the family door).
pub trait ExtrasStore {
    /// One extra.
    fn get(&self, coll: &str, key: &str) -> Option<Extra>;
    /// Puts one; false, and nothing changes, when the copy there is as new or newer.
    fn put(&self, coll: &str, key: &str, value: Value, changed: i64) -> bool;
    /// Every extra in a collection, taken-away ones included.
    fn all(&self, coll: &str) -> Vec<Extra>;
}

/// A contact's colour's key.
pub fn colour_key(lookup: &str) -> String {
    format!("colour:{lookup}")
}

/// A call's note's key.
pub fn note_key(id: &str, start: i64) -> String {
    format!("note:{id}:{start}")
}

/// What one key is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A contact's colour, by lookup key.
    Colour(String),
    /// A call's note, by the call's id and start.
    Note(String, i64),
}

/// Reads a key; `None` for one Talk doesn't know (a later version's: left alone).
pub fn key(text: &str) -> Option<Key> {
    if let Some(lookup) = text.strip_prefix("colour:") {
        return (!lookup.is_empty()).then(|| Key::Colour(lookup.to_string()));
    }
    let rest = text.strip_prefix("note:")?;
    let (id, start) = rest.rsplit_once(':')?;
    let start = start.parse().ok()?;
    (!id.is_empty()).then(|| Key::Note(id.to_string(), start))
}

/// What this app holds that changed after `since` (ms; -1 the first time: everything, the migration), for the family
/// store. Colours from before 0.24.2 have no time (0), so a newer one anywhere wins over them.
pub fn to_send(k: &Kept, since: i64) -> Vec<Extra> {
    let mut out = Vec::new();
    for (lookup, (colour, changed)) in k.colour_entries() {
        if changed > since {
            out.push(Extra {
                key: colour_key(&lookup),
                value: colour.map_or(Value::Null, |c| json!({ "colour": c })),
                changed,
            });
        }
    }
    for (id, e) in &k.notes {
        if e.changed > since {
            out.push(Extra {
                key: note_key(id, e.at),
                value: if e.text.is_empty() {
                    Value::Null
                } else {
                    json!({ "text": e.text, "n": e.n })
                },
                changed: e.changed,
            });
        }
    }
    out
}

/// The newest change among `sent` (for [`sent_mark`]), or `since` when there's none.
pub fn mark_after(sent: &[Extra], since: i64) -> i64 {
    sent.iter().map(|e| e.changed).fold(since, i64::max)
}

/// Takes what the family store holds that's newer than this app's copy; how many changed here. The caller saves.
pub fn take(k: &mut Kept, from_family: &[Extra]) -> usize {
    let colours = k.colour_entries();
    let mut changed = 0;
    for e in from_family {
        match key(&e.key) {
            Some(Key::Colour(lookup)) => {
                let here = colours.get(&lookup);
                if here.is_some_and(|(_, at)| *at >= e.changed) {
                    continue;
                }
                let colour = e
                    .value
                    .get("colour")
                    .and_then(Value::as_str)
                    .and_then(talk::colour::parse_hex)
                    .map(talk::colour::hex);
                // nothing here and taken away there: nothing to do
                if here.is_none() && colour.is_none() {
                    continue;
                }
                if here.is_some_and(|(c, _)| *c == colour) {
                    continue;
                }
                if k.set_colour(&lookup, colour.as_deref(), e.changed) {
                    changed += 1;
                }
            }
            Some(Key::Note(id, start)) => {
                let here = k.notes.get(&id).filter(|n| n.at == start);
                if here.is_some_and(|n| n.changed >= e.changed) {
                    continue;
                }
                let text = e.value.get("text").and_then(Value::as_str).unwrap_or("");
                let n = e
                    .value
                    .get("n")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or_else(|| here.map(|h| h.n.clone()))
                    .unwrap_or_default();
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
                        n,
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

/// One whole exchange with the family store, held by the app `host` (off the screen's thread when it's another
/// app): what's newer here goes there, then what's newer there comes here. Returns (sent, taken). The caller saves
/// `k`.
pub fn exchange(k: &mut Kept, family: &dyn ExtrasStore, host: &str) -> (usize, usize) {
    let mark_key = sent_mark(host);
    let since = k
        .get(talk::settings::MAIN, &mark_key)
        .and_then(|v| v.as_i64())
        .unwrap_or(-1);
    let out = to_send(k, since);
    let mut sent = 0;
    for e in &out {
        if family.put(COLLECTION, &e.key, e.value.clone(), e.changed) {
            sent += 1;
        }
    }
    let mark = mark_after(&out, since);
    k.set(talk::settings::MAIN, &mark_key, json!(mark));
    let all = family.all(COLLECTION);
    let taken = take(k, &all);
    (sent, taken)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::*;

    const HOST: &str = "org.plentysoftware.talk";

    /// The family store as Plenty Core keeps it: newest change wins.
    #[derive(Default)]
    struct Family(RefCell<BTreeMap<String, Extra>>);

    impl ExtrasStore for Family {
        fn get(&self, _coll: &str, key: &str) -> Option<Extra> {
            self.0.borrow().get(key).cloned()
        }
        fn put(&self, _coll: &str, key: &str, value: Value, changed: i64) -> bool {
            let mut m = self.0.borrow_mut();
            if m.get(key).is_some_and(|e| e.changed >= changed) {
                return false;
            }
            m.insert(
                key.to_string(),
                Extra {
                    key: key.to_string(),
                    value,
                    changed,
                },
            );
            true
        }
        fn all(&self, _coll: &str) -> Vec<Extra> {
            self.0.borrow().values().cloned().collect()
        }
    }

    #[test]
    fn keys_read_back() {
        assert_eq!(
            key(&colour_key("0r4-ABC")),
            Some(Key::Colour("0r4-ABC".into()))
        );
        assert_eq!(
            key(&note_key("12", 1000)),
            Some(Key::Note("12".into(), 1000))
        );
        assert_eq!(key("note:12"), None);
        // a later version's key is left alone
        assert_eq!(key("sound:12"), None);
    }

    #[test]
    fn a_colour_set_in_contacts_shows_in_phone() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (mut contacts, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let family = Family::default();
        assert!(contacts.set_colour("0r4-ABC", Some("#e8735a"), 10));
        assert_eq!(exchange(&mut contacts, &family, HOST), (1, 0));
        assert_eq!(exchange(&mut phone, &family, HOST), (0, 1));
        assert_eq!(
            phone.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
        // taken away in Phone later: gone in Contacts too, and an older colour doesn't come back
        assert!(phone.set_colour("0r4-ABC", None, 20));
        exchange(&mut phone, &family, HOST);
        exchange(&mut contacts, &family, HOST);
        assert!(contacts.colours().is_empty());
        let older = json!({"colour": "#000000"});
        assert!(!family.put(COLLECTION, &colour_key("0r4-ABC"), older, 15));
    }

    #[test]
    fn an_edit_that_leaves_the_colour_alone_changes_nothing() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (mut contacts, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let family = Family::default();
        assert!(contacts.set_colour("0r4-ABC", Some("#e8735a"), 10));
        exchange(&mut contacts, &family, HOST);
        // Phone saves the contact later without knowing the colour (automatic): nothing to hand over
        assert!(phone.set_colour("0r4-ABC", None, 20));
        assert_eq!(exchange(&mut phone, &family, HOST), (0, 1));
        assert_eq!(
            phone.colours().get("0r4-ABC").map(String::as_str),
            Some("#E8735A")
        );
    }

    #[test]
    fn notes_travel_both_ways_and_the_newest_wins() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (mut talk, mut phone) = (Kept::load(a.path()), Kept::load(b.path()));
        let family = Family::default();
        talk::notes::set(&mut phone.notes, "12", 1000, Some("Ring back"), 5);
        exchange(&mut phone, &family, HOST);
        exchange(&mut talk, &family, HOST);
        assert_eq!(
            talk::notes::note(&talk.notes, "12", 1000).as_deref(),
            Some("Ring back")
        );
        // changed in Talk, then an older change from Phone loses
        talk::notes::set(&mut talk.notes, "12", 1000, Some("Plumber"), 9);
        exchange(&mut talk, &family, HOST);
        let older = json!({"text": "old"});
        assert!(!family.put(COLLECTION, &note_key("12", 1000), older, 7));
        exchange(&mut phone, &family, HOST);
        assert_eq!(
            talk::notes::note(&phone.notes, "12", 1000).as_deref(),
            Some("Plumber")
        );
        // taken away: empty in both
        talk::notes::set(&mut phone.notes, "12", 1000, None, 12);
        exchange(&mut phone, &family, HOST);
        exchange(&mut talk, &family, HOST);
        assert_eq!(talk::notes::note(&talk.notes, "12", 1000), None);
    }

    #[test]
    fn the_first_exchange_moves_everything_then_only_whats_new() {
        let a = tempfile::tempdir().unwrap();
        let mut k = Kept::load(a.path());
        let family = Family::default();
        // a colour from before 0.24.2 (no time) and a note
        let old = json!({"colour": "#4A90D9"});
        let st = k.store.as_ref().unwrap();
        st.put(crate::kept::coll::COLOUR, "0r4-OLD", old, 1)
            .unwrap();
        talk::notes::set(&mut k.notes, "3", 500, Some("Dentist"), 4);
        assert_eq!(exchange(&mut k, &family, HOST).0, 2);
        // nothing new to send
        assert_eq!(to_send(&k, 4), Vec::new());
        assert!(k.set_colour("0r4-NEW", Some("#7BC47F"), 30));
        assert_eq!(exchange(&mut k, &family, HOST).0, 1);
        assert_eq!(family.all(COLLECTION).len(), 3);
        // a new holder (the one before was removed) gets everything again
        let fresh = Family::default();
        assert_eq!(exchange(&mut k, &fresh, "org.plentysoftware.phone").0, 3);
    }
}
