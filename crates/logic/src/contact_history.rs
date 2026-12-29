//! One contact's change history (0.25.4, the undo proposal's item 4): a contact's ⋮ › Change history lists the
//! earlier versions the sync's mirror keeps in Plenty Core's store (`plenty_store::history`), newest first, each
//! with what changed after it and where the change came from. Bring back writes that version into Android's
//! contacts (or the private contact), so the next sync sends it like any other edit. A phone that has never synced
//! has no mirror, so its contacts have no earlier versions.

use plenty_store::history::Origin;
use serde_json::Value;
use talk::records::{self, Contact};

use crate::kept::Kept;
use crate::lists::{Item, ListPage};
use crate::sync::Ids;
use crate::w;

/// The list screen's kind for a contact's Change history.
pub const KIND: &str = "contact_history";

/// At most this many earlier versions are listed.
pub const MOST: usize = 30;

/// An earlier version of a contact.
#[derive(Debug, Clone, PartialEq)]
pub struct Earlier {
    /// The contact as it was.
    pub contact: Contact,
    /// When it changed from this (ms).
    pub at: i64,
    /// Whether that change came from another phone or Plenty Connect.
    pub synced: bool,
    /// What changed after it, in the app's words ("mobile number", "email").
    pub changed: Vec<String>,
}

/// The mirror's id of a contact here: a private contact's own id, else the sync's shared id for it.
fn mirror_id(k: &Kept, contact_id: &str) -> String {
    let local = crate::shared::private_id(contact_id).unwrap_or(contact_id);
    Ids::load(k).shared(records::CONTACTS, local)
}

/// A record field in the app's words; None for what only says where the contact sits (its source, group ids).
fn field_words(field: &str) -> Option<String> {
    let key = match field {
        "name" => "talk_field_name",
        "phones" => "talk_field_phones",
        "emails" => "talk_field_emails",
        "addresses" => "talk_field_addresses",
        "org" => "talk_field_org",
        "birthday" => "talk_field_birthday",
        "notes" => "talk_field_notes",
        "groups" => "talk_field_groups",
        "starred" => "talk_field_starred",
        "colour" => "talk_field_colour",
        _ => return None,
    };
    Some(w(key))
}

/// The contact's earlier versions, newest first: only those that differ in something a person can see from what
/// came after them, at most [`MOST`].
pub fn versions(k: &Kept, contact_id: &str) -> Vec<Earlier> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let id = mirror_id(k, contact_id);
    let all = st.history(records::CONTACTS, &id).unwrap_or_default();
    // what each version changed into: the record now, then each later version in turn
    let mut after: Option<Value> = st
        .get(records::CONTACTS, &id)
        .ok()
        .flatten()
        .filter(|r| !r.deleted)
        .map(|r| r.data);
    let mut out = Vec::new();
    for v in all {
        let Some(data) = v.data.filter(|_| !v.deleted) else {
            after = None;
            continue;
        };
        let fields = plenty_store::history::what_changed(Some(&data), after.as_ref());
        let changed: Vec<String> = fields.iter().filter_map(|f| field_words(f)).collect();
        after = Some(data.clone());
        if changed.is_empty() {
            continue;
        }
        out.push(Earlier {
            contact: records::contact_from_record(contact_id, &data),
            at: v.at,
            synced: v.from == Origin::Synced,
            changed,
        });
        if out.len() >= MOST {
            break;
        }
    }
    out
}

/// The Change history list for a contact called `name`: each earlier version with when and where it changed,
/// what changed after it, and Bring back. `when` says a moment ("Today 9:12 am").
pub fn page(name: &str, versions: &[Earlier], when: &dyn Fn(i64) -> String) -> ListPage {
    let items = versions
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let fields: Vec<&str> = v.changed.iter().map(String::as_str).collect();
            let back = (
                w("plenty_core_history_bring_back"),
                format!("history_back:{i}"),
            );
            Item {
                title: plenty_ui::history::version_line(&when(v.at), v.synced),
                line: plenty_ui::history::changed_line(&fields),
                note: v.contact.display(false),
                actions: vec![back],
                ..Item::default()
            }
        })
        .collect();
    ListPage {
        kind: KIND.into(),
        title: w("plenty_core_history_title"),
        header: crate::fill("talk_contact_history_header", &[name]),
        empty: w("talk_contact_history_none"),
        items,
        ..ListPage::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_contacts_earlier_versions_say_what_changed_and_bring_back_offers_each() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let st = k.store.as_ref().unwrap();
        let id = mirror_id(&k, "41");
        let cal = |number: &str, source: &str| {
            json!({"name": {"display": "Cal Ford", "given": "Cal", "family": "Ford"},
                "phones": [{"type": "mobile", "number": number}], "source": source})
        };
        st.put(records::CONTACTS, &id, cal("0491570110", "a"), 1_000)
            .unwrap();
        // where it sits only: not a change a person sees
        st.put(records::CONTACTS, &id, cal("0491570110", "b"), 2_000)
            .unwrap();
        st.put(records::CONTACTS, &id, cal("0491570156", "b"), 3_000)
            .unwrap();
        let v = versions(&k, "41");
        assert_eq!(v.len(), 1, "{v:?}");
        assert_eq!(v[0].changed, ["phone numbers"]);
        assert_eq!(v[0].contact.phones[0].value, "0491570110");
        assert!(!v[0].synced);
        let p = page("Cal Ford", &v, &|_| "Today 9:12 am".to_string());
        assert_eq!(p.items[0].title, "Today 9:12 am · on this phone");
        assert_eq!(p.items[0].line, "Changed: phone numbers");
        assert_eq!(p.items[0].actions[0].1, "history_back:0");
        assert!(versions(&k, "42").is_empty(), "another contact has none");
    }
}
