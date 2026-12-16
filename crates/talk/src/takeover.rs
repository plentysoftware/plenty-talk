//! Reading the rows 0.20.4 left in its own databases (the app logic opens the files; this reads the rows, so it's
//! tested without a phone). Settings files and the bin go through Plenty Core's `plenty_store::takeover`.
//!
//! - **Private contacts** (`databases/local_contacts.db`, Room 3, in the family's home app): table `contacts`
//!   (`id`, `prefix`, `first_name`, `middle_name`, `surname`, `suffix`, `nickname`, `photo` blob, `photo_uri`,
//!   `phone_numbers`, `emails`, `events`, `starred`, `addresses`, `notes`, `groups`, `company`, `job_position`,
//!   `websites`, `ims`, `ringtone`), the lists written by Gson; table `groups` (`id`, `title`, `contacts_count`).
//!   Very old rows have Gson's obfuscated phone numbers (`{"a","b","c","d","e"}`), read as the Kotlin does.
//! - **Messages' own database** (`databases/conversations.db`, Room 11): `conversations.archived`, scheduled texts
//!   (`messages` rows with `is_scheduled = 1`), the bin (`recycle_bin_messages`: `id`, `deleted_ts`), `drafts`.

use serde_json::{Map, Value};

use crate::records::{Address, Contact, Date, Labelled};

/// Where 0.20.4 marked a contact as private (`SMT_PRIVATE`).
pub const PRIVATE_SOURCE: &str = "smt_private";

/// A database row: column → value (text, number or null; blobs are read apart).
pub type Row = Map<String, Value>;

fn text(row: &Row, k: &str) -> String {
    match row.get(k) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn int(row: &Row, k: &str) -> i64 {
    match row.get(k) {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(0),
        Some(Value::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}

fn list(row: &Row, k: &str) -> Vec<Value> {
    match row.get(k) {
        Some(Value::String(s)) => match serde_json::from_str::<Value>(s) {
            Ok(Value::Array(a)) => a,
            _ => Vec::new(),
        },
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

fn field(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn field_int(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

/// A private contact's group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Its id in the old database.
    pub id: i64,
    /// Its name.
    pub title: String,
}

/// The groups from the `groups` table.
pub fn groups(rows: &[Row]) -> Vec<Group> {
    rows.iter()
        .map(|r| Group {
            id: int(r, "id"),
            title: text(r, "title"),
        })
        .filter(|g| !g.title.trim().is_empty())
        .collect()
}

/// A private contact from its `contacts` row (the photo, a blob, is read apart and passed in).
pub fn private_contact(row: &Row, groups: &[Group], photo: Option<Vec<u8>>) -> Contact {
    let phones = list(row, "phone_numbers")
        .iter()
        .filter_map(|p| {
            // Gson's own names, or the obfuscated ones of very old rows (a value, b type, c label)
            let value = if p.get("value").is_some() {
                field(p, "value")
            } else {
                field(p, "a")
            };
            if value.trim().is_empty() {
                return None;
            }
            let (kind, label) = if p.get("value").is_some() {
                (field_int(p, "type"), field(p, "label"))
            } else {
                (field_int(p, "b"), field(p, "c"))
            };
            Some(Labelled { value, kind, label })
        })
        .collect();
    let labelled = |k: &str| -> Vec<Labelled> {
        list(row, k)
            .iter()
            .filter(|e| !field(e, "value").trim().is_empty())
            .map(|e| Labelled {
                value: field(e, "value"),
                kind: field_int(e, "type"),
                label: field(e, "label"),
            })
            .collect()
    };
    let addresses = list(row, "addresses")
        .iter()
        .map(|a| Address {
            value: field(a, "value"),
            kind: field_int(a, "type"),
            label: field(a, "label"),
            street: field(a, "street"),
            pobox: field(a, "pobox"),
            neighborhood: field(a, "neighborhood"),
            city: field(a, "city"),
            region: field(a, "region"),
            postcode: field(a, "postcode"),
            country: field(a, "country"),
        })
        .filter(|a| {
            !(a.value.is_empty()
                && a.street.is_empty()
                && a.city.is_empty()
                && a.country.is_empty())
        })
        .collect();
    let dates = list(row, "events")
        .iter()
        .filter(|e| !field(e, "value").trim().is_empty())
        .map(|e| Date {
            value: field(e, "value"),
            kind: field_int(e, "type"),
            label: String::new(),
        })
        .collect();
    let group_names = list(row, "groups")
        .iter()
        .filter_map(Value::as_i64)
        .filter_map(|id| groups.iter().find(|g| g.id == id).map(|g| g.title.clone()))
        .collect();
    let ringtone = text(row, "ringtone");
    Contact {
        id: text(row, "id"),
        prefix: text(row, "prefix"),
        given: text(row, "first_name"),
        middle: text(row, "middle_name"),
        family: text(row, "surname"),
        suffix: text(row, "suffix"),
        nickname: text(row, "nickname"),
        phones,
        emails: labelled("emails"),
        addresses,
        dates,
        company: text(row, "company"),
        job: text(row, "job_position"),
        websites: list(row, "websites")
            .iter()
            .filter_map(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .collect(),
        ims: labelled("ims"),
        notes: text(row, "notes"),
        groups: group_names,
        starred: int(row, "starred") == 1,
        source: PRIVATE_SOURCE.into(),
        photo,
        ringtone: (!ringtone.is_empty()).then_some(ringtone),
        ..Contact::default()
    }
}

/// A scheduled text waiting to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheduled {
    /// Its id in the old database (Fossify's scheduled ids are negative or large; kept to find it again).
    pub id: i64,
    /// The conversation.
    pub thread: i64,
    /// The words.
    pub body: String,
    /// When it sends (ms).
    pub at: i64,
    /// The SIM's subscription id.
    pub sim: i64,
    /// Who it goes to.
    pub numbers: Vec<String>,
    /// Picture message.
    pub mms: bool,
}

/// What Messages' own database held.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessagesDb {
    /// Archived conversations (thread ids).
    pub archived: Vec<i64>,
    /// Scheduled texts.
    pub scheduled: Vec<Scheduled>,
    /// Texts in the bin: (message id, when deleted ms).
    pub binned: Vec<(i64, i64)>,
    /// Drafts: (thread, words, when).
    pub drafts: Vec<(i64, String, i64)>,
}

/// The numbers in a message's `participants` (Gson's `SimpleContact` list, each with `phoneNumbers`).
pub fn participant_numbers(participants: &str) -> Vec<String> {
    let Ok(Value::Array(a)) = serde_json::from_str::<Value>(participants) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for p in &a {
        let nums = p
            .get("phoneNumbers")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for n in nums {
            let v = if n.get("value").is_some() {
                field(&n, "value")
            } else {
                field(&n, "a")
            };
            if !v.trim().is_empty() && !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

/// Reads Messages' rows: `conversations`, `messages`, `recycle_bin_messages`, `drafts`.
pub fn messages_db(
    conversations: &[Row],
    messages: &[Row],
    bin: &[Row],
    drafts: &[Row],
) -> MessagesDb {
    let archived = conversations
        .iter()
        .filter(|r| int(r, "archived") == 1)
        .map(|r| int(r, "thread_id"))
        .collect();
    let scheduled = messages
        .iter()
        .filter(|r| int(r, "is_scheduled") == 1)
        .map(|r| Scheduled {
            id: int(r, "id"),
            thread: int(r, "thread_id"),
            body: text(r, "body"),
            at: int(r, "date"),
            sim: int(r, "subscription_id"),
            numbers: participant_numbers(&text(r, "participants")),
            mms: int(r, "is_mms") == 1,
        })
        .collect();
    let binned = bin
        .iter()
        .map(|r| (int(r, "id"), int(r, "deleted_ts")))
        .collect();
    let drafts = drafts
        .iter()
        .map(|r| (int(r, "thread_id"), text(r, "body"), int(r, "date")))
        .filter(|(_, b, _)| !b.trim().is_empty())
        .collect();
    MessagesDb {
        archived,
        scheduled,
        binned,
        drafts,
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(v: Value) -> Row {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn a_private_contact_row_as_room_and_gson_wrote_it() {
        // the columns of local_contacts.db version 3, the lists as Gson writes them
        let r = row(json!({
            "id": 4, "prefix": "", "first_name": "Jess", "middle_name": "", "surname": "Lee", "suffix": "",
            "nickname": "Jessie", "photo": null, "photo_uri": "",
            "phone_numbers": "[{\"value\":\"0400 111 222\",\"type\":2,\"label\":\"\",\"normalizedNumber\":\"0400111222\",\"isPrimary\":false}]",
            "emails": "[{\"value\":\"jess@example.com\",\"type\":1,\"label\":\"\"}]",
            "events": "[{\"value\":\"1990-03-02\",\"type\":3}]",
            "starred": 1,
            "addresses": "[{\"value\":\"1 Beach Rd\",\"type\":1,\"label\":\"\",\"country\":\"Australia\",\"region\":\"QLD\",\"city\":\"Townsville\",\"postcode\":\"4810\",\"pobox\":\"\",\"street\":\"1 Beach Rd\",\"neighborhood\":\"\"}]",
            "notes": "Netball Tuesdays", "groups": "[1,9]", "company": "", "job_position": "",
            "websites": "[\"https://example.com\"]", "ims": "[]", "ringtone": null
        }));
        let g = groups(&[row(
            json!({"id": 1, "title": "Family", "contacts_count": 1}),
        )]);
        let c = private_contact(&r, &g, Some(vec![1, 2, 3]));
        assert_eq!(c.id, "4");
        assert_eq!(c.display(false), "Jess Lee");
        assert_eq!(c.phones[0].value, "0400 111 222");
        assert_eq!(c.phones[0].kind, 2);
        assert_eq!(c.emails[0].kind, 1);
        assert_eq!(c.birthday(), Some("1990-03-02"));
        assert_eq!(c.addresses[0].city, "Townsville");
        // group 9 is gone: left out
        assert_eq!(c.groups, vec!["Family".to_string()]);
        assert!(c.starred);
        assert_eq!(c.source, PRIVATE_SOURCE);
        assert_eq!(c.websites.len(), 1);
        assert_eq!(c.photo.as_deref(), Some(&[1u8, 2, 3][..]));
        assert_eq!(c.ringtone, None);
    }

    #[test]
    fn very_old_obfuscated_numbers() {
        let r = row(
            json!({"id": 1, "first_name": "Old", "phone_numbers": "[{\"a\":\"678910\",\"b\":2,\"c\":\"\",\"d\":\"678910\",\"e\":false}]"}),
        );
        let c = private_contact(&r, &[], None);
        assert_eq!(c.phones[0].value, "678910");
        assert_eq!(c.phones[0].kind, 2);
        // bad lists are empty, never a crash
        let r = row(json!({"id": 2, "phone_numbers": "not json", "emails": 5}));
        assert!(private_contact(&r, &[], None).phones.is_empty());
    }

    #[test]
    fn messages_own_database() {
        let conv = [
            row(json!({"thread_id": 3, "archived": 1})),
            row(json!({"thread_id": 4, "archived": 0})),
        ];
        let msgs = [
            row(
                json!({"id": -5, "body": "Happy birthday!", "type": 2, "thread_id": 4, "date": 1765000000000i64,
                "is_mms": 0, "subscription_id": 1, "is_scheduled": 1,
                "participants": "[{\"rawId\":7,\"contactId\":7,\"name\":\"Jess\",\"photoUri\":\"\",\"phoneNumbers\":[{\"value\":\"0400 111 222\",\"type\":2,\"label\":\"\",\"normalizedNumber\":\"0400111222\",\"isPrimary\":false}],\"birthdays\":[],\"anniversaries\":[]}]"}),
            ),
            row(json!({"id": 6, "body": "x", "thread_id": 4, "is_scheduled": 0})),
        ];
        let bin = [row(json!({"id": 77, "deleted_ts": 1765000000001i64}))];
        let drafts = [
            row(json!({"thread_id": 3, "body": "half", "date": 9})),
            row(json!({"thread_id": 5, "body": " ", "date": 9})),
        ];
        let db = messages_db(&conv, &msgs, &bin, &drafts);
        assert_eq!(db.archived, vec![3]);
        assert_eq!(db.scheduled.len(), 1);
        assert_eq!(db.scheduled[0].numbers, vec!["0400 111 222".to_string()]);
        assert_eq!(db.scheduled[0].at, 1765000000000);
        assert_eq!(db.binned, vec![(77, 1765000000001)]);
        assert_eq!(db.drafts.len(), 1);
    }
}
