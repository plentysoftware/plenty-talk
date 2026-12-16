//! The recycle bin (handover §5.15, family answer 36): deleted contacts (as a vCard, with photo and colour), calls
//! and texts wait in Plenty Core's store for 30 days. Delete goes straight to the bin, with Undo; Bring it back puts
//! the thing back in Android's own store. The bin never leaves the phone (it isn't one of the synced collections).

use plenty_store::Stored;
use serde_json::{json, Value};

use crate::kept::Kept;

/// The store's collection for the bin.
pub const COLL: &str = "talk_bin";

/// What a deleted thing was.
pub mod kind {
    /// A contact (`vcard`).
    pub const CONTACT: &str = "contact";
    /// A call (`call`: the call log row's values).
    pub const CALL: &str = "call";
    /// A text (`text`: the SMS row's values).
    pub const TEXT: &str = "text";
}

/// A thing in the bin.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Its id in the bin.
    pub id: String,
    /// What it was ([`kind`]).
    pub kind: String,
    /// What it's called (a name, a number).
    pub title: String,
    /// When it was deleted (ms).
    pub deleted_at: i64,
    /// What's needed to bring it back.
    pub data: Value,
}

fn entry(s: Stored) -> Entry {
    let get = |k: &str| {
        s.data
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    Entry {
        kind: get("kind"),
        title: get("title"),
        deleted_at: s.deleted_at.unwrap_or(0),
        id: s.id,
        data: s.data.get("data").cloned().unwrap_or(Value::Null),
    }
}

/// Puts something in the bin. Its id is the kind and `id` (a second delete of the same thing replaces the first).
pub fn put(k: &Kept, what: &str, id: &str, title: &str, data: Value, now: i64) -> Option<String> {
    let st = k.store.as_ref()?;
    let bin_id = format!("{what}-{id}");
    st.put(
        COLL,
        &bin_id,
        json!({ "kind": what, "title": title, "data": data }),
        now,
    )
    .ok()?;
    st.delete(COLL, &bin_id, now).ok()?;
    Some(bin_id)
}

/// Everything in the bin, newest first, after dropping what's older than 30 days.
pub fn entries(k: &Kept, now: i64) -> Vec<Entry> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let _ = st.empty_bin(now, false);
    let mut v: Vec<Entry> = st
        .bin(COLL)
        .unwrap_or_default()
        .into_iter()
        .map(entry)
        .collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.deleted_at));
    v
}

/// Takes a thing out of the bin to bring it back (the caller writes it back to Android's store).
pub fn take(k: &Kept, id: &str) -> Option<Entry> {
    let st = k.store.as_ref()?;
    let e = st
        .bin(COLL)
        .ok()?
        .into_iter()
        .find(|s| s.id == id)
        .map(entry)?;
    st.forget(COLL, id).ok()?;
    Some(e)
}

/// Deletes one thing for good.
pub fn forget(k: &Kept, id: &str) -> bool {
    k.store
        .as_ref()
        .is_some_and(|st| st.forget(COLL, id).is_ok())
}

/// Empties the bin; how many went.
pub fn empty(k: &Kept) -> usize {
    let Some(st) = k.store.as_ref() else {
        return 0;
    };
    let ids: Vec<String> = st
        .bin(COLL)
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.id)
        .collect();
    ids.iter().filter(|id| st.forget(COLL, id).is_ok()).count()
}

/// The words for a kind in the bin's list ("Contact", "Call", "Text").
pub fn kind_word(what: &str) -> String {
    crate::w(match what {
        kind::CONTACT => "talk_bin_contact",
        kind::CALL => "talk_bin_call",
        _ => "talk_bin_text",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_the_bin_and_back() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        assert!(k.store.is_some());
        let id = put(
            &k,
            kind::CONTACT,
            "42",
            "Jess",
            json!({"vcard": "BEGIN:VCARD"}),
            1000,
        )
        .unwrap();
        put(
            &k,
            kind::CALL,
            "7",
            "0412 345 678",
            json!({"number": "0412345678"}),
            2000,
        )
        .unwrap();
        let e = entries(&k, 3000);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].kind, kind::CALL);
        assert_eq!(e[1].title, "Jess");
        let back = take(&k, &id).unwrap();
        assert_eq!(back.data["vcard"], "BEGIN:VCARD");
        assert_eq!(entries(&k, 3000).len(), 1);
        // after 30 days it's gone by itself
        assert!(entries(&k, 2000 + 31 * 86_400_000).is_empty());
        put(&k, kind::TEXT, "1", "Sam", json!({}), 5000).unwrap();
        assert_eq!(empty(&k), 1);
    }
}
