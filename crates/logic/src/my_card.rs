//! My card (T24, Talk 0.25.6): the person's own card, the first row of Contacts while Settings › Contacts › My card
//! is on (it's on to start). It's kept in Talk's own store on this phone, sealed with the rest while Lock the data on
//! this phone is on, never in Android's contacts. The other Plenty apps on the phone read it through the family door
//! (Plenty Core 0.35.2's `my-card`) instead of keeping their own. Sharing it with the household waits on Plenty
//! Connect (X7).

use plenty_store::Store;
use serde_json::{json, Map, Value};
use talk::records::Contact;

/// The store's collection.
pub const COLL: &str = "my-card";
/// The card's one id in it.
const ID: &str = "me";
/// The contact editor's id for My card, so saving it goes here and never into Android's contacts.
pub const EDIT_ID: &str = "mycard:me";
/// Settings › Contacts › My card (on to start).
pub const SHOWN: &str = "talk_my_card";

/// Whether the contact being edited is My card.
pub fn is_mine(contact_id: &str) -> bool {
    contact_id == EDIT_ID
}

/// My card, when the person has made one.
pub fn get(st: &Store) -> Option<Contact> {
    let r = st.get(COLL, ID).ok().flatten()?;
    if r.deleted {
        return None;
    }
    let mut c = talk::records::contact_from_record(EDIT_ID, &r.data);
    c.photo = r
        .data
        .get("photo")
        .and_then(Value::as_str)
        .and_then(crate::rows::unbase64);
    Some(c)
}

/// Saves My card over the one kept.
pub fn save(st: &Store, c: &Contact, now: i64) -> bool {
    let mut c = c.clone();
    c.id = EDIT_ID.into();
    let mut data = match talk::records::contact_record(&c, false, &[]) {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    if let Some(p) = &c.photo {
        data.insert("photo".into(), json!(crate::rows::base64_of(p)));
    }
    st.put(COLL, ID, Value::Object(data), now).is_ok()
}

/// My card as the other Plenty apps on the phone get it: the name, the numbers and the emails on it.
pub fn for_apps(c: &Contact) -> plenty_sync::family::MyCard {
    plenty_sync::family::MyCard {
        name: c.display(false),
        phones: c.phones.iter().map(|p| p.value.clone()).collect(),
        emails: c.emails.iter().map(|e| e.value.clone()).collect(),
    }
}

/// The line under My card's name in the list: the first number, or "Add your name and number" with no card yet.
pub fn line(c: Option<&Contact>) -> String {
    match c.and_then(|c| c.phones.first()) {
        Some(p) => talk::numbers::format_au(&p.value),
        None if c.is_some() => String::new(),
        None => crate::w("talk_my_card_empty"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn my_card_is_kept_in_talks_store_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(dir.path()).unwrap();
        assert!(get(&st).is_none());
        assert_eq!(line(None), crate::w("talk_my_card_empty"));
        let mut c = Contact {
            given: "Jordan".into(),
            family: "Lee".into(),
            ..Contact::default()
        };
        c.phones.push(talk::records::Labelled {
            value: "0491570120".into(),
            kind: 2,
            label: String::new(),
        });
        assert!(save(&st, &c, 10));
        let got = get(&st).unwrap();
        assert!(is_mine(&got.id));
        assert_eq!(got.display(false), "Jordan Lee");
        let apps = for_apps(&got);
        assert_eq!(apps.name, "Jordan Lee");
        assert_eq!(apps.phones, ["0491570120"]);
        assert!(apps.emails.is_empty());
        assert!(!line(Some(&got)).is_empty());
    }
}
