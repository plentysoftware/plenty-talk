//! The family's private contacts for Kotlin 0.20.4 members (Declan's answer, 16 December 2026): while the four apps
//! update one at a time, a Kotlin Talk, Phone, Messages or Contacts still reaches the private contacts at
//! `content://<package>.family` (`PlentyFamily.kt`). The shell's `PlentyTalkHome` hands each call here; the answers
//! are in the Kotlin's own Gson shapes (`LocalContact`, `Group`), so nothing changes for the Kotlin app.

use serde_json::{json, Map, Value};
use talk::records::Contact;

use crate::kept::{coll, Kept};

fn group_id(name: &str) -> i64 {
    i64::from(talk::colour::java_hash(name) & 0x7fff_ffff).max(1)
}

/// A private contact as Kotlin's `LocalContact` (Gson's names; the photo as Gson writes a byte array).
pub fn local_json(c: &Contact) -> Value {
    let id: i64 = c.id.parse().unwrap_or(0);
    let photo = c
        .photo
        .as_ref()
        .map(|p| Value::Array(p.iter().map(|b| json!(*b as i8)).collect()));
    let mut events: Vec<Value> = Vec::new();
    for d in &c.dates {
        events.push(json!({"value": d.value, "type": d.kind}));
    }
    json!({
        "id": id,
        "prefix": c.prefix,
        "firstName": c.given,
        "middleName": c.middle,
        "surname": c.family,
        "suffix": c.suffix,
        "nickname": c.nickname,
        "photo": photo,
        "photoUri": "",
        "phoneNumbers": c.phones.iter().map(|p| json!({
            "value": p.value, "type": p.kind, "label": p.label,
            "normalizedNumber": talk::numbers::dialable(&p.value), "isPrimary": false
        })).collect::<Vec<_>>(),
        "emails": c.emails.iter().map(|e| json!({"value": e.value, "type": e.kind, "label": e.label})).collect::<Vec<_>>(),
        "events": events,
        "starred": i64::from(c.starred),
        "addresses": c.addresses.iter().map(|a| json!({
            "value": a.value, "type": a.kind, "label": a.label, "country": a.country, "region": a.region,
            "city": a.city, "postcode": a.postcode, "pobox": a.pobox, "street": a.street, "neighborhood": a.neighborhood
        })).collect::<Vec<_>>(),
        "notes": c.notes,
        "groups": c.groups.iter().map(|g| group_id(g)).collect::<Vec<_>>(),
        "company": c.company,
        "jobPosition": c.job,
        "websites": c.websites,
        "IMs": c.ims.iter().map(|i| json!({"value": i.value, "type": i.kind, "label": i.label})).collect::<Vec<_>>(),
        "ringtone": c.ringtone,
    })
}

/// A Kotlin `LocalContact` (Gson) read back as a contact; `groups` names the group ids.
pub fn from_local(v: &Value, groups: &[talk::takeover::Group]) -> Contact {
    let mut row = Map::new();
    for (from, to) in [
        ("id", "id"),
        ("prefix", "prefix"),
        ("firstName", "first_name"),
        ("middleName", "middle_name"),
        ("surname", "surname"),
        ("suffix", "suffix"),
        ("nickname", "nickname"),
        ("phoneNumbers", "phone_numbers"),
        ("emails", "emails"),
        ("events", "events"),
        ("starred", "starred"),
        ("addresses", "addresses"),
        ("notes", "notes"),
        ("groups", "groups"),
        ("company", "company"),
        ("jobPosition", "job_position"),
        ("websites", "websites"),
        ("IMs", "ims"),
        ("ringtone", "ringtone"),
    ] {
        if let Some(x) = v.get(from) {
            row.insert(to.into(), x.clone());
        }
    }
    let photo: Option<Vec<u8>> = v.get("photo").and_then(Value::as_array).map(|a| {
        a.iter()
            .filter_map(Value::as_i64)
            .map(|b| b as u8)
            .collect()
    });
    talk::takeover::private_contact(&row, groups, photo.filter(|p| !p.is_empty()))
}

/// Every private contact kept here.
pub fn private_contacts(k: &Kept) -> Vec<Contact> {
    match &k.store {
        Some(st) => private_contacts_in(st),
        None => Vec::new(),
    }
}

/// Every private contact in the store.
pub fn private_contacts_in(st: &plenty_store::Store) -> Vec<Contact> {
    st.list(coll::PRIVATE)
        .unwrap_or_default()
        .into_iter()
        .filter(|r| !r.deleted)
        .map(|r| {
            let mut c = talk::records::contact_from_record(&r.id, &r.data);
            c.photo = r
                .data
                .get("photo")
                .and_then(Value::as_str)
                .and_then(crate::rows::unbase64);
            c
        })
        .collect()
}

fn groups_of(contacts: &[Contact]) -> Vec<talk::takeover::Group> {
    let mut names: Vec<String> = contacts.iter().flat_map(|c| c.groups.clone()).collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|t| talk::takeover::Group {
            id: group_id(&t),
            title: t,
        })
        .collect()
}

fn keep(k: &Kept, c: &Contact, now: i64) -> bool {
    let Some(st) = &k.store else {
        return false;
    };
    let mut data = talk::records::contact_record(c, false, &[]);
    if let Some(p) = &c.photo {
        crate::put(&mut data, "photo", json!(crate::rows::base64_of(p)));
    }
    st.put(coll::PRIVATE, &c.id, data, now).is_ok()
}

/// The answer to a Kotlin family member's call (`method`, `arg`), as the Kotlin provider gives it: the JSON, or
/// `None` for nothing. Reads (`read:/contacts`, `read:/contacts/starred`, `read:/bin`) and the bin's write
/// (`write:/bin`) come the same way.
pub fn answer(k: &mut Kept, method: &str, arg: Option<&str>, now: i64) -> Option<String> {
    let all = private_contacts(k);
    let to_list =
        |v: Vec<&Contact>| Value::Array(v.into_iter().map(local_json).collect()).to_string();
    match method {
        "contact.get" => {
            let id = arg.unwrap_or("").trim();
            Some(to_list(all.iter().filter(|c| c.id == id).collect()))
        }
        "contact.number" => {
            let n = arg.unwrap_or("");
            Some(to_list(
                all.iter()
                    .filter(|c| c.phones.iter().any(|p| talk::numbers::same(&p.value, n)))
                    .take(1)
                    .collect(),
            ))
        }
        "contact.star" => {
            let mut p = arg.unwrap_or("").split(':');
            let id = p.next().unwrap_or("").to_string();
            let star = p.next() == Some("1");
            if let Some(mut c) = all.into_iter().find(|c| c.id == id) {
                c.starred = star;
                keep(k, &c, now);
            }
            None
        }
        "contact.ringtone" => {
            let v: Vec<String> = serde_json::from_str(arg.unwrap_or("")).unwrap_or_default();
            if let [id, tone] = v.as_slice() {
                if let Some(mut c) = all.into_iter().find(|c| &c.id == id) {
                    c.ringtone = Some(tone.clone()).filter(|t| !t.is_empty());
                    keep(k, &c, now);
                }
            }
            None
        }
        "contact.put" => {
            let v: Value = serde_json::from_str(arg.unwrap_or("")).ok()?;
            let mut c = from_local(&v, &groups_of(&all));
            if c.id.is_empty() || c.id == "0" {
                // one past the highest, never one of Android's ids (0.20.4's FIRST_CONTACT_ID)
                let next = all
                    .iter()
                    .filter_map(|x| x.id.parse::<i64>().ok())
                    .max()
                    .unwrap_or(0)
                    + 1;
                c.id = next.max(crate::shared::FIRST_ID).to_string();
            }
            c.source = "smt_private".into();
            keep(k, &c, now).then(|| c.id.clone())
        }
        "contact.delete" => {
            if let Some(st) = &k.store {
                for id in arg.unwrap_or("").split(',').map(str::trim) {
                    if !id.is_empty() {
                        let _ = st.delete(coll::PRIVATE, id, now);
                    }
                }
            }
            None
        }
        "groups" => {
            let g: Vec<Value> = groups_of(&all)
                .iter()
                .map(|g| {
                    let count = all.iter().filter(|c| c.groups.contains(&g.title)).count();
                    json!({"id": g.id, "title": g.title, "contactsCount": count})
                })
                .collect();
            Some(Value::Array(g).to_string())
        }
        // groups are kept as the names on their contacts: a new one is its id; an empty one has none to delete
        "group.put" => {
            let v: Value = serde_json::from_str(arg.unwrap_or("")).ok()?;
            let title = v.get("title").and_then(Value::as_str)?;
            Some(group_id(title).to_string())
        }
        "group.delete" => None,
        "read:/contacts" | "read:contacts" => Some(to_list(all.iter().collect())),
        "read:/contacts/starred" | "read:contacts/starred" => {
            Some(to_list(all.iter().filter(|c| c.starred).collect()))
        }
        "read:/bin" | "read:bin" => Some(
            k.get(crate::takeover::TEXTS_FILE, "old_bin")
                .unwrap_or(Value::Array(Vec::new()))
                .to_string(),
        ),
        "write:/bin" | "write:bin" => {
            if let Ok(v @ Value::Array(_)) = serde_json::from_str::<Value>(arg.unwrap_or("")) {
                k.set(crate::takeover::TEXTS_FILE, "old_bin", v);
                let _ = k.save();
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kotlin_members_keep_their_private_contacts() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let put = r#"{"id":null,"prefix":"","firstName":"Jess","middleName":"","surname":"Nguyen","suffix":"","nickname":"",
            "photo":[-1,-40,1],"photoUri":"","phoneNumbers":[{"value":"0412 345 678","type":2,"label":"","normalizedNumber":"+61412345678","isPrimary":false}],
            "emails":[],"events":[],"starred":0,"addresses":[],"notes":"","groups":[],"company":"","jobPosition":"","websites":[],"IMs":[],"ringtone":null}"#;
        let id = answer(&mut k, "contact.put", Some(put), 1000).unwrap();
        assert_eq!(id, "1000000");
        let got = answer(&mut k, "contact.number", Some("+61412345678"), 1000).unwrap();
        let v: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(v[0]["firstName"], "Jess");
        assert_eq!(v[0]["photo"], json!([-1, -40, 1]));
        answer(&mut k, "contact.star", Some("1000000:1"), 1000);
        let starred = answer(&mut k, "read:/contacts/starred", None, 1000).unwrap();
        assert!(starred.contains("Nguyen"));
        answer(&mut k, "contact.delete", Some("1000000"), 2000);
        assert_eq!(answer(&mut k, "read:/contacts", None, 2000).unwrap(), "[]");
        assert_eq!(answer(&mut k, "read:/bin", None, 2000).unwrap(), "[]");
        answer(&mut k, "write:/bin", Some(r#"[{"id":"x"}]"#), 2000);
        assert!(answer(&mut k, "read:/bin", None, 2000)
            .unwrap()
            .contains("\"x\""));
        assert!(answer(&mut k, "nothing", None, 0).is_none());
    }
}
