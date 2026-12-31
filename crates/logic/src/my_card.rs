//! My card (T24, Talk 0.25.6): the person's own card, the first row of Contacts while Settings › Contacts › My card
//! is on (it's on to start). It's kept in Talk's own store on this phone, sealed with the rest while Lock the data on
//! this phone is on, never in Android's contacts. The other Plenty apps on the phone read it through the family door
//! (Plenty Core 0.35.2's `my-card`) instead of keeping their own.
//!
//! **Sharing my card (X7, Plenty Connect 0.36.3's `my-card`):** a copy for everyone at home in the server's own
//! `mycard` collection, under `mycard-<person>`, read only for them. Only what's switched on goes: the name always,
//! and the numbers, emails, addresses, work and birthday each off until turned on (the photo waits on sending files
//! with it). Off for the household: the copy is deleted. The family's own cards come down the same way and show on
//! their contact's page.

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

/// The server's collection for the household's copies (Plenty Connect 0.36.3, X7).
pub const SHARED: &str = "mycard";
/// Share with my household (on to start).
pub const HOUSEHOLD: &str = "talk_my_card_household";
/// The fields that can be shared, each off to start: the server's name for it, its switch and its words.
pub const FIELDS: [(&str, &str, &str); 5] = [
    ("phones", "talk_my_card_show_phones", "talk_phone_numbers"),
    ("emails", "talk_my_card_show_emails", "talk_emails"),
    ("addresses", "talk_my_card_show_addresses", "talk_addresses"),
    ("org", "talk_my_card_show_org", "talk_my_card_work"),
    (
        "birthday",
        "talk_my_card_show_birthday",
        "talk_my_card_birthday",
    ),
];

/// Where the last round noted what the server has (Talk's sync file).
pub const SERVER_FILE: &str = "talk_sync";
/// The server keeps My cards (`mycard` in hello's collections and `my-card` in its features).
pub const SERVER_CARDS: &str = "server_my_card";
/// The server makes card links (`card-links`).
pub const SERVER_LINKS: &str = "server_card_links";

/// Whether the last round's hello said the server keeps `what` ([`SERVER_CARDS`] or [`SERVER_LINKS`]).
pub fn server_said(k: &crate::kept::Kept, what: &str) -> bool {
    k.get(SERVER_FILE, what).and_then(|v| v.as_bool()) == Some(true)
}

/// Card links (K16, Plenty Connect 0.36.3's `card-links`): the server's address for a contact's link (`contacts`)
/// or the person's own card's (`mycard`).
pub fn link_path(collection: &str, id: &str) -> String {
    let safe: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    format!("/api/v1/public-links/{collection}/{safe}")
}

/// What a card link asks for: a one-off copy, read only, for 7 days.
/// With `photo`, the card's photo goes into the copy too (only when the server has it).
pub fn link_body(photo: bool) -> Value {
    json!({ "on": true, "mode": "read", "expiresDays": 7, "renew": true, "photo": photo })
}

/// The photo on the household copy (on to start, as the name).
pub const SHOW_PHOTO: &str = "talk_my_card_show_photo";
/// The hash of My card's photo as last sent to the server (Talk's sync file).
pub const PHOTO_SENT: &str = "my_card_photo_sent";
/// The biggest photo a card carries (Plenty Connect: 1 MB).
pub const PHOTO_MOST: usize = 1_000_000;

/// A card photo's type, for the server (JPEG, PNG or WebP only).
pub fn photo_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("image/webp")
    } else {
        None
    }
}

/// My card's photo to send with the household copy: its bytes, type and hash (the name Plenty Connect gives the
/// file), when the switch is on and it's a JPEG, PNG or WebP of 1 MB at most.
pub fn photo_to_send(
    c: &Contact,
    k: &crate::kept::Kept,
) -> Option<(Vec<u8>, &'static str, String)> {
    if !k.on(SHOW_PHOTO) {
        return None;
    }
    let bytes = c
        .photo
        .clone()
        .filter(|b| !b.is_empty() && b.len() <= PHOTO_MOST)?;
    let kind = photo_type(&bytes)?;
    let hash = plenty_sync::files::sha256_of(&mut bytes.as_slice()).ok()?;
    Some((bytes, kind, hash))
}

/// The link from the server's answer.
pub fn link_of(answer: &Value) -> Option<String> {
    answer
        .get("link")
        .and_then(|l| l.as_str().or_else(|| l.get("url").and_then(Value::as_str)))
        .filter(|l| l.starts_with("https://") || l.starts_with("http://"))
        .map(str::to_string)
}

/// The household copy's id for `person`.
pub fn shared_id(person: &str) -> String {
    format!("mycard-{person}")
}

fn kind_word(kind: i64) -> &'static str {
    match kind {
        1 => "home",
        2 => "mobile",
        3 => "work",
        _ => "other",
    }
}

/// The household copy of `c`: only the fields switched on in `k` (the name always).
/// `photo` is the hash of the photo already sent, if one goes with it.
pub fn shared_record(c: &Contact, k: &crate::kept::Kept, photo: Option<&str>) -> Value {
    let mut show = Map::new();
    let mut m = Map::new();
    m.insert("kind".into(), json!("mycard"));
    m.insert("name".into(), json!(c.display(false)));
    // the photo (sent first, as a file) by its hash; said to be off without one
    show.insert("photo".into(), json!(photo.is_some()));
    if let Some(h) = photo {
        m.insert("photo".into(), json!(h));
    }
    for (field, key, _) in FIELDS {
        let wanted = k.on(key);
        let value = match field {
            "phones" => json!(c
                .phones
                .iter()
                .map(|p| json!({"number": p.value, "type": kind_word(p.kind)}))
                .collect::<Vec<_>>()),
            "emails" => json!(c
                .emails
                .iter()
                .map(|e| json!({"address": e.value, "type": kind_word(e.kind)}))
                .collect::<Vec<_>>()),
            "addresses" => json!(c
                .addresses
                .iter()
                .map(
                    |a| json!({"street": a.street, "city": a.city, "region": a.region,
                    "postcode": a.postcode, "country": a.country, "type": kind_word(a.kind)})
                )
                .collect::<Vec<_>>()),
            "org" => json!(c.company),
            _ => c
                .dates
                .iter()
                .find(|d| d.kind == talk::records::event_type::BIRTHDAY)
                .map_or(Value::Null, |d| json!(d.value)),
        };
        let has = match &value {
            Value::Array(a) => !a.is_empty(),
            Value::String(t) => !t.trim().is_empty(),
            _ => false,
        };
        show.insert(field.into(), json!(wanted && has));
        if wanted && has {
            m.insert(field.into(), value);
        }
    }
    m.insert("show".into(), Value::Object(show));
    Value::Object(m)
}

/// Puts the household copy in the store for the next round (or deletes it when sharing is off or there's no card):
/// true when it changed.
pub fn publish(
    st: &Store,
    k: &crate::kept::Kept,
    person: &str,
    photo: Option<&str>,
    now: i64,
) -> bool {
    if person.is_empty() {
        return false;
    }
    let id = shared_id(person);
    let kept = st.get(SHARED, &id).ok().flatten().filter(|r| !r.deleted);
    let want = get(st)
        .filter(|c| k.on(SHOWN) && k.on(HOUSEHOLD) && !c.display(false).trim().is_empty())
        .map(|c| shared_record(&c, k, photo));
    match (kept, want) {
        (Some(r), Some(w)) if r.data == w => false,
        (_, Some(w)) => st.put(SHARED, &id, w, now).is_ok(),
        (Some(_), None) => st.delete(SHARED, &id, now).is_ok(),
        (None, None) => false,
    }
}

/// A family member's own card, as it came from them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FamilyCard {
    /// Their name.
    pub name: String,
    /// The numbers they shared.
    pub phones: Vec<String>,
    /// The emails they shared.
    pub emails: Vec<String>,
    /// Their photo's file on the server, when they share one.
    pub photo: Option<plenty_model::source::FileHash>,
}

/// The family's own cards in the store (everyone's but `person`'s own).
pub fn family_cards(st: &Store, person: &str) -> Vec<FamilyCard> {
    let mine = shared_id(person);
    let list = |v: &Value, k: &str, f: &str| -> Vec<String> {
        v.get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.get(f).and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    st.list(SHARED)
        .unwrap_or_default()
        .into_iter()
        .filter(|r| !r.deleted && r.id != mine)
        .filter_map(|r| {
            let name = r
                .data
                .get("name")
                .and_then(Value::as_str)?
                .trim()
                .to_string();
            (!name.is_empty()).then(|| FamilyCard {
                phones: list(&r.data, "phones", "number"),
                emails: list(&r.data, "emails", "address"),
                photo: r
                    .data
                    .get("photo")
                    .and_then(Value::as_str)
                    .and_then(plenty_model::source::FileHash::parse),
                name,
            })
        })
        .collect()
}

/// The family card that's this contact's: the same name, or a number in common.
pub fn card_for<'a>(cards: &'a [FamilyCard], c: &Contact) -> Option<&'a FamilyCard> {
    let name = c.display(false).to_lowercase();
    let digits = |n: &str| -> String {
        let d: String = n.chars().filter(char::is_ascii_digit).collect();
        d.chars().rev().take(9).collect()
    };
    let theirs: Vec<String> = c.phones.iter().map(|p| digits(&p.value)).collect();
    cards.iter().find(|f| {
        f.name.to_lowercase() == name
            || f.phones
                .iter()
                .any(|n| digits(n).len() >= 8 && theirs.contains(&digits(n)))
    })
}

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

    #[test]
    fn the_household_copy_carries_only_what_is_switched_on() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = crate::kept::Kept::load(dir.path());
        let mut c = Contact {
            given: "Jordan".into(),
            family: "Lee".into(),
            company: "Plenty".into(),
            ..Contact::default()
        };
        c.phones.push(talk::records::Labelled {
            value: "0491570120".into(),
            kind: 2,
            label: String::new(),
        });
        let rec = shared_record(&c, &k, None);
        assert_eq!(rec["name"], "Jordan Lee");
        assert!(rec.get("phones").is_none());
        assert_eq!(rec["show"]["phones"], false);
        assert!(k.set(
            talk::settings::MAIN,
            "talk_my_card_show_phones",
            json!(true)
        ));
        let rec = shared_record(&c, &k, None);
        assert_eq!(rec["phones"][0]["number"], "0491570120");
        assert_eq!(rec["show"]["phones"], true);
        assert!(rec.get("org").is_none());
        // the photo: by its hash once sent, a JPEG, PNG or WebP of 1 MB at most, on to start
        let with = shared_record(&c, &k, Some("abc"));
        assert_eq!(with["photo"], "abc");
        assert_eq!(with["show"]["photo"], true);
        assert!(photo_to_send(&c, &k).is_none(), "no photo yet");
        c.photo = Some(vec![0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3]);
        let (_, kind, hash) = photo_to_send(&c, &k).unwrap();
        assert_eq!(kind, "image/jpeg");
        assert_eq!(hash.len(), 43);
        assert!(k.set(talk::settings::MAIN, SHOW_PHOTO, json!(false)));
        assert!(photo_to_send(&c, &k).is_none());
        assert!(k.set(talk::settings::MAIN, SHOW_PHOTO, json!(true)));
        c.photo = Some(b"GIF89a".to_vec());
        assert!(
            photo_to_send(&c, &k).is_none(),
            "not a type the server keeps"
        );
        assert_eq!(photo_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        c.photo = None;
        assert_eq!(link_body(true)["photo"], true);
        // into the store, once; off for the household takes it away
        let st = k.store.take().unwrap();
        let st = &st;
        assert!(!publish(st, &k, "per_1", None, 5));
        assert!(save(st, &c, 5));
        assert!(publish(st, &k, "per_1", None, 6));
        assert!(!publish(st, &k, "per_1", None, 7));
        assert!(family_cards(st, "per_1").is_empty());
        assert_eq!(family_cards(st, "per_2").len(), 1);
        let theirs = family_cards(st, "per_2");
        assert!(card_for(&theirs, &c).is_some());
        assert_eq!(
            link_path("mycard", "mycard-per_1"),
            "/api/v1/public-links/mycard/mycard-per_1"
        );
        assert_eq!(
            link_path("contacts", "a/../b"),
            "/api/v1/public-links/contacts/a..b"
        );
        assert_eq!(
            link_of(&json!({"link": "https://home.example/link#abc"})).as_deref(),
            Some("https://home.example/link#abc")
        );
        assert!(link_of(&json!({"link": "javascript:x"})).is_none());
        assert!(k.set(talk::settings::MAIN, HOUSEHOLD, json!(false)));
        assert!(publish(st, &k, "per_1", None, 8));
        assert!(family_cards(st, "per_2").is_empty());
    }
}
