//! The recycle bin (handover §5.15, family answer 36): deleted contacts (as a vCard, with photo and colour), calls
//! and texts wait in Plenty Core's store for 30 days. Delete goes straight to the bin, with Undo; Bring it back puts
//! the thing back in Android's own store. The bin isn't one of the synced collections, but it goes in backups
//! (`bin.json`; Declan, 17 December 2026: restoring a backup brings back what was binned in the last 30 days).

use plenty_store::Stored;
use serde_json::{json, Map, Value};

use crate::kept::Kept;

/// The store's collection for the bin.
pub const COLL: &str = "talk_bin";

/// The store's collection for what an emptied bin still has to forget on Plenty Connect (0.25.5): each a synced
/// record's collection and id, sent with `POST /api/v1/mine/deleted/forget` once the server says `delete-forget`.
pub const FORGET_COLL: &str = "talk_forget";

/// Plenty Connect's hello lists this when it can forget deleted things for good (0.36.2).
pub const FORGET_FEATURE: &str = "delete-forget";

/// Where they're sent.
pub const FORGET_PATH: &str = "/api/v1/mine/deleted/forget";

/// How long a thing waits to be forgotten on the server before it's let go (the server keeps versions 30 days).
pub const FORGET_FOR_MS: i64 = 30 * 86_400_000;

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
    put_in(k, what, id, title, data, now, None)
}

/// [`put`], as part of a bulk delete named `batch` ([`new_batch`]), so Undo and Change history can bring back the
/// lot (0.25.4).
pub fn put_in(
    k: &Kept,
    what: &str,
    id: &str,
    title: &str,
    data: Value,
    now: i64,
    batch: Option<&str>,
) -> Option<String> {
    let st = k.store.as_ref()?;
    let bin_id = format!("{what}-{id}");
    let mut kept = json!({ "kind": what, "title": title, "data": data });
    if let (Some(b), Some(o)) = (batch, kept.as_object_mut()) {
        o.insert("batch".into(), json!(b));
    }
    st.put(COLL, &bin_id, kept, now).ok()?;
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

/// After the bin is emptied (Plenty Core 0.35.0): the change history lets go of versions older than Keep changes
/// for (Core's default, 7 days), so what was emptied doesn't stay in it for good. How many versions went.
pub fn tidy_history(k: &Kept, now: i64) -> usize {
    let keep = plenty_store::history::keep_ms(crate::pages::keep_hours(k));
    k.store
        .as_ref()
        .and_then(|st| st.tidy_history(now, keep).ok())
        .unwrap_or(0)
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

/// How many things one batch of [`forget_all`] deletes before it says how far it's got.
pub const BATCH: usize = 400;

/// Deletes these things for good, a batch at a time, telling `tell` how many have gone after each (0.25.0: Empty
/// bin, off the screen's thread). One thing is one row, so a stop part-way leaves each thing either gone or whole in
/// the bin, never half. How many went.
pub fn forget_all(k: &Kept, ids: &[String], tell: &mut dyn FnMut(usize)) -> usize {
    // only what's still in the bin counts (one already gone, by another job or an earlier stop, isn't gone again)
    let here: std::collections::HashMap<String, Stored> = k
        .store
        .as_ref()
        .and_then(|st| st.bin(COLL).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|s| (s.id.clone(), s))
        .collect();
    let mut gone = 0;
    let links = crate::sync::Ids::load(k);
    for part in ids.chunks(BATCH) {
        for id in part {
            if let Some(s) = here.get(id.as_str()) {
                to_forget(k, &links, s);
            }
        }
        gone += part
            .iter()
            .filter(|id| here.contains_key(id.as_str()) && forget(k, id))
            .count();
        tell(gone);
    }
    gone
}

/// The synced record a thing in the bin was: its collection on Plenty Connect and id there. Only one the server
/// had (sent, so it has a revision) and that's deleted here too; never a private contact, which never went.
fn synced_record(k: &Kept, links: &crate::sync::Ids, binned: &Stored) -> Option<(String, String)> {
    let st = k.store.as_ref()?;
    let (what, local) = binned.id.split_once('-')?;
    let coll = match what {
        kind::CONTACT => talk::records::CONTACTS,
        kind::CALL => talk::records::CALLS,
        kind::TEXT => talk::records::MESSAGES,
        _ => return None,
    };
    let shared = binned
        .data
        .get("data")
        .and_then(|d| d.get("shared"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| links.shared(coll, local));
    match st.get(coll, &shared) {
        Ok(Some(r)) if r.deleted && r.rev > 0 => Some((coll.to_string(), shared)),
        _ => None,
    }
}

/// Keeps a thing being deleted for good as one to forget on Plenty Connect too (when it was synced).
fn to_forget(k: &Kept, links: &crate::sync::Ids, binned: &Stored) {
    let (Some(st), Some((coll, id))) = (k.store.as_ref(), synced_record(k, links, binned)) else {
        return;
    };
    let at = binned.deleted_at.unwrap_or(0);
    let what = json!({ "c": coll, "id": id, "at": at });
    let _ = st.put(FORGET_COLL, &format!("{coll}:{id}"), what, at);
}

/// What waits to be forgotten on Plenty Connect, oldest first, at most `most`: each `(key, collection, id)`. One that
/// waited past [`FORGET_FOR_MS`] is let go.
pub fn forget_queue(k: &Kept, now: i64, most: usize) -> Vec<(String, String, String)> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for s in st.list(FORGET_COLL).unwrap_or_default() {
        let get = |f: &str| {
            s.data
                .get(f)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let at = s.data.get("at").and_then(Value::as_i64).unwrap_or(0);
        if at > 0 && now - at > FORGET_FOR_MS {
            let _ = st.forget(FORGET_COLL, &s.id);
            continue;
        }
        let (c, id) = (get("c"), get("id"));
        if c.is_empty() || id.is_empty() {
            let _ = st.forget(FORGET_COLL, &s.id);
            continue;
        }
        out.push((at, s.id.clone(), c, id));
    }
    out.sort();
    out.into_iter()
        .take(most)
        .map(|(_, key, c, id)| (key, c, id))
        .collect()
}

/// These were forgotten on Plenty Connect (or it said they can't be): they don't wait any more.
pub fn forgotten(k: &Kept, keys: &[String]) {
    if let Some(st) = k.store.as_ref() {
        for key in keys {
            let _ = st.forget(FORGET_COLL, key);
        }
    }
}

/// The body of `POST /api/v1/mine/deleted/forget` for these: `{ items: [{ c, id }…] }`.
pub fn forget_body(items: &[(String, String, String)]) -> Value {
    let list: Vec<Value> = items
        .iter()
        .map(|(_, c, id)| json!({ "c": c, "id": id }))
        .collect();
    json!({ "items": list })
}

/// Brings these calls and texts back where Android keeps them (`insert`: the row's address and values), a batch
/// at a time, telling `tell` how many are back after each (0.25.0: Bring back for a big selection, off the screen's
/// thread). One that Android won't take stays in the bin, whole. How many came back.
pub fn bring_back_rows(
    k: &Kept,
    ids: &[String],
    insert: &dyn Fn(&str, &Map<String, Value>) -> bool,
    tell: &mut dyn FnMut(usize),
) -> usize {
    let mut back = 0;
    for part in ids.chunks(BATCH) {
        for id in part {
            let Some(e) = take(k, id) else {
                continue;
            };
            let uri = e.data.get("uri").and_then(Value::as_str).unwrap_or("");
            let ok = match e.data.get("values").and_then(Value::as_object) {
                Some(values) if !uri.is_empty() => insert(uri, values),
                _ => false,
            };
            if ok {
                back += 1;
            } else {
                let own = id.split_once('-').map(|x| x.1).unwrap_or(id);
                let _ = put(k, &e.kind, own, &e.title, e.data, e.deleted_at);
            }
        }
        tell(back);
    }
    back
}

/// The bin's file in a backup.
pub const FILE: &str = "bin.json";

/// The bin as it goes in a backup: each thing's id, kind, title, when it was deleted and what brings it back.
pub fn to_json(entries: &[Entry]) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|e| {
                json!({ "id": e.id, "kind": e.kind, "title": e.title, "deletedAt": e.deleted_at, "data": e.data })
            })
            .collect(),
    )
}

/// A backup's bin read back (anything not a list, or an entry without an id, is left out).
pub fn from_json(v: &Value) -> Vec<Entry> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let s = |k: &str| x.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                    let id = s("id");
                    (!id.is_empty()).then(|| Entry {
                        id,
                        kind: s("kind"),
                        title: s("title"),
                        deleted_at: x.get("deletedAt").and_then(Value::as_i64).unwrap_or(0),
                        data: x.get("data").cloned().unwrap_or(Value::Null),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Puts a backup's bin back in the bin, each with the day it was deleted, so its 30 days run on as before. What's
/// in the bin already, or waited 30 days, is left. How many went in.
pub fn bring_in(k: &Kept, entries: &[Entry], now: i64) -> usize {
    let Some(st) = k.store.as_ref() else {
        return 0;
    };
    let here: Vec<String> = st
        .bin(COLL)
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.id)
        .collect();
    let mut added = 0;
    for e in entries {
        if here.contains(&e.id) || now - e.deleted_at >= 30 * 86_400_000 {
            continue;
        }
        let data = json!({ "kind": e.kind, "title": e.title, "data": e.data });
        if st.put(COLL, &e.id, data, e.deleted_at).is_ok()
            && st.delete(COLL, &e.id, e.deleted_at).is_ok()
        {
            added += 1;
        }
    }
    added
}

/// A bulk delete's name (0.25.4), kept on everything it puts in the bin.
pub fn new_batch(what: &str, now: i64) -> String {
    format!("{what}:{now}")
}

/// How long Change history lists a bulk delete (what's in it stays in the bin its 30 days).
pub const HISTORY_DAYS: i64 = 7;

/// A bulk delete still in the bin (Change history, 0.25.4).
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// Its name ([`new_batch`]).
    pub id: String,
    /// What it deleted ([`kind`]).
    pub kind: String,
    /// How many of them are still in the bin.
    pub count: usize,
    /// When it was deleted (ms).
    pub at: i64,
}

/// The bulk deletes of the last [`HISTORY_DAYS`] whose things are still in the bin, newest first.
pub fn batches(k: &Kept, now: i64) -> Vec<Batch> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let _ = st.empty_bin(now, false);
    let mut all: std::collections::BTreeMap<String, Batch> = std::collections::BTreeMap::new();
    for s in st.bin(COLL).unwrap_or_default() {
        let Some(b) = s.data.get("batch").and_then(Value::as_str) else {
            continue;
        };
        let at = s.deleted_at.unwrap_or(0);
        if now - at >= HISTORY_DAYS * 86_400_000 {
            continue;
        }
        let what = s.data.get("kind").and_then(Value::as_str).unwrap_or("");
        let e = all.entry(b.to_string()).or_insert_with(|| Batch {
            id: b.to_string(),
            kind: what.to_string(),
            count: 0,
            at,
        });
        e.count += 1;
        e.at = e.at.max(at);
    }
    let mut v: Vec<Batch> = all.into_values().collect();
    v.sort_by_key(|b| std::cmp::Reverse(b.at));
    v
}

/// The bin ids of everything a bulk delete put there that's still in the bin.
pub fn batch_ids(k: &Kept, batch: &str) -> Vec<String> {
    k.store
        .as_ref()
        .and_then(|st| st.bin(COLL).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s.data.get("batch").and_then(Value::as_str) == Some(batch))
        .map(|s| s.id)
        .collect()
}

/// What a bulk delete is called in Change history ("Deleted 2,500 contacts").
pub fn batch_title(b: &Batch) -> String {
    let n = crate::bulk::count(b.count);
    let (one, many) = match b.kind.as_str() {
        kind::CONTACT => ("talk_history_contact", "talk_history_contacts"),
        kind::CALL => ("talk_history_call", "talk_history_calls"),
        _ => ("talk_history_text", "talk_history_texts"),
    };
    if b.count == 1 {
        crate::w(one)
    } else {
        crate::fill(many, &[&n])
    }
}

/// Undo for a bulk delete asks first when it's more than one thing (Declan: no one-tap bulk restore in any app):
/// the question's title, words and yes ("Bring back 2,500 contacts?"). None for one thing, which comes back at once.
pub fn undo_question(b: &Batch) -> Option<(String, String, String)> {
    if b.count <= 1 {
        return None;
    }
    let n = crate::bulk::count(b.count);
    let key = match b.kind.as_str() {
        kind::CONTACT => "talk_undo_contacts_q",
        kind::CALL => "talk_undo_calls_q",
        _ => "talk_undo_texts_q",
    };
    Some((
        crate::fill(key, &[&n]),
        crate::w("talk_undo_q_body"),
        crate::w("plenty_core_history_bring_back"),
    ))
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
    fn a_bulk_delete_is_one_batch_and_its_undo_asks_first() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let now = 10 * 86_400_000;
        let b = new_batch(kind::CONTACT, now);
        for i in 0..2500 {
            let id = i.to_string();
            let _ = put_in(
                &k,
                kind::CONTACT,
                &id,
                "Testperson",
                json!({}),
                now,
                Some(&b),
            );
        }
        // a single delete isn't a batch
        let _ = put(&k, kind::CALL, "9", "Call", json!({}), now);
        let all = batches(&k, now + 1000);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].count, 2500);
        assert_eq!(batch_title(&all[0]), "Deleted 2,500 contacts");
        assert_eq!(batch_ids(&k, &b).len(), 2500);
        let (title, _, yes) = undo_question(&all[0]).unwrap();
        assert_eq!(title, "Bring back 2,500 contacts?");
        assert_eq!(yes, "Bring back");
        // one thing comes back with one tap
        let one = Batch {
            count: 1,
            ..all[0].clone()
        };
        assert!(undo_question(&one).is_none());
        // after a week it's gone from Change history (still in the bin)
        assert!(batches(&k, now + HISTORY_DAYS * 86_400_000).is_empty());
        assert_eq!(batch_ids(&k, &b).len(), 2500);
    }

    #[test]
    fn a_big_selection_comes_back_in_batches_and_what_android_refuses_stays() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        for i in 0..900 {
            let data =
                json!({"uri": "content://call_log/calls", "values": {"number": "0491570110"}});
            let _ = put(&k, kind::CALL, &i.to_string(), "Call", data, 1000 + i);
        }
        let _ = put(&k, kind::CALL, "x", "Call", json!({}), 999);
        let ids: Vec<String> = entries(&k, 5000).into_iter().map(|e| e.id).collect();
        let added = std::cell::Cell::new(0);
        let insert = |_: &str, _: &Map<String, Value>| {
            added.set(added.get() + 1);
            true
        };
        let mut told = Vec::new();
        let back = bring_back_rows(&k, &ids, &insert, &mut |n| told.push(n));
        assert_eq!(back, 900);
        assert_eq!(added.get(), 900);
        assert_eq!(told, vec![400, 800, 900]);
        // the one with nothing to bring back with stays, whole
        let left = entries(&k, 5000);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, "call-x");
    }

    #[test]
    fn emptying_the_bin_queues_what_the_server_had_to_be_forgotten_there_too() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let st = k.store.as_ref().unwrap();
        // one the server had (sent, then deleted here), one it never had
        let c = talk::records::CONTACTS;
        assert!(st.put(c, "dev_a.1", json!({"n": "Sam"}), 100).is_ok());
        assert!(st.mark_sent(c, "dev_a.1", 7).is_ok());
        assert!(st.delete(c, "dev_a.1", 200).is_ok());
        assert!(st.put(c, "dev_a.2", json!({"n": "Alex"}), 100).is_ok());
        assert!(st.delete(c, "dev_a.2", 200).is_ok());
        let sent = json!({"vcard": "", "shared": "dev_a.1"});
        let never = json!({"vcard": "", "shared": "dev_a.2"});
        let _ = put(&k, kind::CONTACT, "l1", "Sam", sent, 300);
        let _ = put(&k, kind::CONTACT, "l2", "Alex", never, 300);
        let ids: Vec<String> = entries(&k, 400).into_iter().map(|e| e.id).collect();
        assert_eq!(forget_all(&k, &ids, &mut |_| {}), 2);
        let q = forget_queue(&k, 500, 500);
        assert_eq!(q.len(), 1, "only what the server had");
        assert_eq!(q[0].1, "contacts");
        assert_eq!(q[0].2, "dev_a.1");
        assert_eq!(
            forget_body(&q),
            json!({"items": [{"c": "contacts", "id": "dev_a.1"}]})
        );
        let keys: Vec<String> = q.iter().map(|x| x.0.clone()).collect();
        forgotten(&k, &keys);
        assert!(forget_queue(&k, 500, 500).is_empty());
        // one that waited past 30 days is let go
        let _ = put(
            &k,
            kind::CONTACT,
            "l3",
            "Sam",
            json!({"shared": "dev_a.1"}),
            300,
        );
        let ids: Vec<String> = entries(&k, 400).into_iter().map(|e| e.id).collect();
        let _ = forget_all(&k, &ids, &mut |_| {});
        assert_eq!(forget_queue(&k, 400, 500).len(), 1);
        assert!(forget_queue(&k, 300 + FORGET_FOR_MS + 1, 500).is_empty());
    }

    #[test]
    fn a_full_bin_empties_in_batches_in_bounded_time() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let n = 3000;
        for i in 0..n {
            let _ = put(&k, kind::CALL, &i.to_string(), "Call", json!({}), 1000 + i);
        }
        let ids: Vec<String> = entries(&k, 5000).into_iter().map(|e| e.id).collect();
        assert_eq!(ids.len(), 3000);
        let started = std::time::Instant::now();
        let mut told = Vec::new();
        let gone = forget_all(&k, &ids, &mut |g| told.push(g));
        assert_eq!(gone, 3000);
        assert!(entries(&k, 5000).is_empty());
        // told after every batch, so the screen moves on: 400, 800, … 3,000
        assert_eq!(told.len(), 8);
        assert_eq!(told.last(), Some(&3000));
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
        // a stop part-way: what went has gone, the rest is whole, and emptying again takes only the rest
        for i in 0..10 {
            let _ = put(
                &k,
                kind::TEXT,
                &i.to_string(),
                "Text",
                json!({"body": "Hi"}),
                9000 + i,
            );
        }
        let ids: Vec<String> = entries(&k, 9500).into_iter().map(|e| e.id).collect();
        let first = ids.get(..4).unwrap();
        assert_eq!(forget_all(&k, first, &mut |_| {}), 4);
        let left = entries(&k, 9500);
        assert_eq!(left.len(), 6);
        assert!(left.iter().all(|e| e.data == json!({"body": "Hi"})));
        assert_eq!(forget_all(&k, &ids, &mut |_| {}), 6);
        assert!(entries(&k, 9500).is_empty());
    }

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

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        put(
            &k,
            kind::CONTACT,
            "42",
            "Jess",
            json!({"vcard": "BEGIN:VCARD"}),
            1000,
        )
        .unwrap();
        put(&k, kind::CALL, "7", "0412 345 678", json!({}), 2000).unwrap();
        let saved = to_json(&entries(&k, 3000));
        let back = from_json(&serde_json::from_str(&saved.to_string()).unwrap());
        assert_eq!(back.len(), 2);
        // a new phone: both come back to the bin, with the day they were deleted
        let dir2 = tempfile::tempdir().unwrap();
        let k2 = Kept::load(dir2.path());
        assert_eq!(bring_in(&k2, &back, 3000), 2);
        let e = entries(&k2, 3000);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].title, "Jess");
        assert_eq!(e[1].deleted_at, 1000);
        assert_eq!(e[1].data["vcard"], "BEGIN:VCARD");
        // brought in again: nothing twice
        assert_eq!(bring_in(&k2, &back, 3000), 0);
        // what has waited 30 days stays out
        let dir3 = tempfile::tempdir().unwrap();
        let k3 = Kept::load(dir3.path());
        assert_eq!(bring_in(&k3, &back, 1500 + 30 * 86_400_000), 1);
        assert!(from_json(&json!({"not": "a list"})).is_empty());
    }
}
