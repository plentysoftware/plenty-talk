//! Contacts shared with you (0.20.4's `FamilyContacts`), kept as private contacts: the household's in "Family", the
//! groups people share with you as "Footy · Sarah". Plenty Core's `plenty_sync::shared_contacts` does the syncing;
//! this is the private contacts' side of it ([`Book`]), in Plenty Core's store where 0.20.4's private contacts were
//! moved with their ids, so 0.20.4's map of them still fits.

use plenty_store::Store;
use plenty_sync::shared_contacts::{Card, ContactBook};
use serde_json::{json, Map, Value};
use talk::records::{self, Contact};

use crate::kept::coll;

/// The private contacts in Plenty Core's store, as the shared contacts' sync sees them.
pub struct Book<'a> {
    /// The store.
    pub store: &'a Store,
    /// Now (ms).
    pub now: i64,
}

fn text(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).unwrap_or("").to_string()
}

fn strings(data: &Value, key: &str, field: &str) -> Vec<String> {
    data.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|e| text(e.get(field)))
                .filter(|s| !s.trim().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// A private contact's record as a card.
pub fn card_of(data: &Value) -> Card {
    let name = data.get("name");
    Card {
        given: text(name.and_then(|n| n.get("given"))),
        family: text(name.and_then(|n| n.get("family"))),
        phones: strings(data, "phones", "number"),
        emails: strings(data, "emails", "address"),
        notes: text(data.get("notes")),
        groups: data
            .get("groups")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// A card written over a private contact's record: only the name, numbers, emails, notes and groups change; a
/// number or email already there keeps its kind; everything else (photo, addresses, birthday) is left.
pub fn apply_card(data: &mut Map<String, Value>, c: &Card) {
    let mut name = data
        .get("name")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    name.insert("given".into(), json!(c.given));
    name.insert("family".into(), json!(c.family));
    let display: Vec<&str> = [c.given.as_str(), c.family.as_str()]
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect();
    name.insert("display".into(), json!(display.join(" ")));
    data.insert("name".into(), Value::Object(name));
    let kinds = |key: &str, field: &str, values: &[String], kind: &str| -> Value {
        let old: Vec<Value> = data
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Value::Array(
            values
                .iter()
                .map(|v| {
                    let was = old
                        .iter()
                        .find(|o| text(o.get(field)) == *v)
                        .and_then(|o| o.get("type").cloned())
                        .unwrap_or_else(|| json!(kind));
                    json!({"type": was, field: v})
                })
                .collect(),
        )
    };
    let phones = kinds("phones", "number", &c.phones, "mobile");
    let emails = kinds("emails", "address", &c.emails, "home");
    data.insert("phones".into(), phones);
    data.insert("emails".into(), emails);
    data.insert("notes".into(), json!(c.notes));
    data.insert("groups".into(), json!(c.groups));
}

impl ContactBook for Book<'_> {
    fn get(&self, local: &str) -> Option<Card> {
        self.store
            .get(coll::PRIVATE, local)
            .ok()
            .flatten()
            .filter(|r| !r.deleted)
            .map(|r| card_of(&r.data))
    }

    fn all(&self) -> Vec<(String, Card)> {
        self.store
            .list(coll::PRIVATE)
            .unwrap_or_default()
            .into_iter()
            .filter(|r| !r.deleted)
            .map(|r| (r.id.clone(), card_of(&r.data)))
            .collect()
    }

    fn put(&self, local: Option<&str>, card: &Card) -> Option<String> {
        let existing = local.and_then(|l| {
            self.store
                .get(coll::PRIVATE, l)
                .ok()
                .flatten()
                .filter(|r| !r.deleted)
        });
        let (id, mut data) = match existing {
            Some(r) => (r.id, r.data.as_object().cloned().unwrap_or_default()),
            None => {
                let next = next_id(self.store);
                let c = Contact {
                    source: talk::takeover::PRIVATE_SOURCE.into(),
                    ..Contact::default()
                };
                let fresh = records::contact_record(&c, false, &[]);
                (next, fresh.as_object().cloned().unwrap_or_default())
            }
        };
        apply_card(&mut data, card);
        self.store
            .put(coll::PRIVATE, &id, Value::Object(data), self.now)
            .ok()
            .map(|_| id)
    }

    fn delete(&self, local: &str) {
        let _ = self.store.delete(coll::PRIVATE, local, self.now);
    }

    fn rename_group(&self, from: &str, to: &str) {
        for r in self.store.list(coll::PRIVATE).unwrap_or_default() {
            if r.deleted {
                continue;
            }
            let mut c = card_of(&r.data);
            if !c.groups.iter().any(|g| g == from) {
                continue;
            }
            for g in &mut c.groups {
                if g == from {
                    *g = to.to_string();
                }
            }
            let mut data = r.data.as_object().cloned().unwrap_or_default();
            data.insert("groups".into(), json!(c.groups));
            let _ = self
                .store
                .put(coll::PRIVATE, &r.id, Value::Object(data), self.now);
        }
    }
}

/// The first private contact's id (0.20.4's `FIRST_CONTACT_ID`), so a private contact's id is never one of
/// Android's.
pub const FIRST_ID: i64 = 1_000_000;

/// The id for a new private contact: one past the highest, never under [`FIRST_ID`].
pub fn next_id(st: &Store) -> String {
    let top = st
        .list(coll::PRIVATE)
        .unwrap_or_default()
        .iter()
        .filter_map(|r| r.id.parse::<i64>().ok())
        .max()
        .unwrap_or(0);
    (top + 1).max(FIRST_ID).to_string()
}

/// How a private contact's id starts in the lists, so it's never taken for one of Android's.
pub const PREFIX: &str = "private:";

/// The private contact's own id, if this is one.
pub fn private_id(contact_id: &str) -> Option<&str> {
    contact_id.strip_prefix(PREFIX)
}

/// The private contacts for the lists (0.20.4 showed them with the phone's, under "Show private contacts").
pub fn phone_contacts(st: &Store) -> Vec<crate::rows::PhoneContact> {
    crate::family::private_contacts_in(st)
        .into_iter()
        .map(|mut c| {
            let id = format!("{PREFIX}{}", c.id);
            c.id = id.clone();
            c.source = talk::takeover::PRIVATE_SOURCE.into();
            crate::rows::PhoneContact {
                contact: c,
                lookup: id,
                raw: Vec::new(),
                account_type: talk::takeover::PRIVATE_SOURCE.into(),
            }
        })
        .collect()
}

/// Saves an edited private contact over its record: what Edit contact shows is replaced, anything else the record
/// has is kept.
pub fn save(st: &Store, id: &str, c: &Contact, now: i64) -> bool {
    let mut data = st
        .get(coll::PRIVATE, id)
        .ok()
        .flatten()
        .and_then(|r| r.data.as_object().cloned())
        .unwrap_or_default();
    let mut c = c.clone();
    c.source = talk::takeover::PRIVATE_SOURCE.into();
    if let Value::Object(fresh) = records::contact_record(&c, false, &[]) {
        data.extend(fresh);
    }
    match &c.photo {
        Some(p) => {
            data.insert("photo".into(), json!(crate::rows::base64_of(p)));
        }
        None => {
            data.remove("photo");
        }
    }
    st.put(coll::PRIVATE, id, Value::Object(data), now).is_ok()
}

/// Deletes a private contact (a shared one goes for everyone who can edit it, at the next sync).
pub fn delete(st: &Store, id: &str, now: i64) -> bool {
    st.delete(coll::PRIVATE, id, now).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_contact_lands_in_family_and_keeps_its_photo() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(dir.path()).unwrap();
        st.put(
            coll::PRIVATE,
            "4",
            json!({"name": {"given": "Nan", "family": "Smith", "display": "Nan Smith"}, "phones": [{"type": "home", "number": "02 9999 0000"}],
                   "emails": [], "notes": "", "groups": ["Family"], "photo": "AAEC", "source": "smt_private"}),
            1,
        )
        .unwrap();
        let book = Book { store: &st, now: 2 };
        let mut c = book.get("4").unwrap();
        assert_eq!(c.phones, vec!["02 9999 0000".to_string()]);
        c.phones.push("0400 111 222".into());
        assert_eq!(book.put(Some("4"), &c).as_deref(), Some("4"));
        let r = st.get(coll::PRIVATE, "4").unwrap().unwrap();
        assert_eq!(r.data["photo"], "AAEC");
        assert_eq!(r.data["phones"][0]["type"], "home");
        assert_eq!(r.data["phones"][1]["type"], "mobile");
        // a new one takes the next id, and shows as a private contact in Family
        let id = book
            .put(
                None,
                &Card {
                    given: "Bob".into(),
                    groups: vec!["Family".into()],
                    ..Card::default()
                },
            )
            .unwrap();
        assert_eq!(id, "1000000");
        let all = crate::family::private_contacts_in(&st);
        let bob = all.iter().find(|c| c.id == "1000000").unwrap();
        assert_eq!(bob.groups, vec!["Family".to_string()]);
        assert_eq!(bob.source, "smt_private");
        book.rename_group("Family", "Footy · Sarah");
        assert_eq!(
            book.get("1000000").unwrap().groups,
            vec!["Footy · Sarah".to_string()]
        );
        book.delete("1000000");
        assert!(book.get("1000000").is_none());
        // in the lists, never taken for one of Android's; an edit keeps what Edit contact doesn't show
        let listed = phone_contacts(&st);
        assert_eq!(listed[0].lookup, "private:4");
        let mut nan = listed[0].contact.clone();
        assert_eq!(nan.photo.as_deref(), Some(&[0u8, 1, 2][..]));
        nan.notes = "Tuesdays".into();
        assert!(save(&st, "4", &nan, 3));
        let r = st.get(coll::PRIVATE, "4").unwrap().unwrap();
        assert_eq!(r.data["notes"], "Tuesdays");
        assert_eq!(r.data["photo"], "AAEC");
        assert_eq!(card_of(&r.data).groups, vec!["Footy · Sarah".to_string()]);
    }
}
