//! 0.20.4's things read once and moved in (handover §9.1). The old files are only read, never changed:
//!
//! - `shared_prefs/Prefs.xml` and the apps' own files (`plenty_call_extras`, `plenty_message_extras`,
//!   `plenty_contact_groups`, `plenty_talk_backup`, `plenty_voicemail`): every key as it was, through Plenty Core's
//!   reader; call notes into one entry per call (the pre-0.20.0 `call_notes` too); the old `silence_unknown`;
//! - `databases/conversations.db` (Messages' Room 11): archived conversations, scheduled texts, the bin, drafts;
//! - `databases/local_contacts.db` (the family's private contacts, Room 3): each contact with its photo and groups,
//!   into Plenty Core's store;
//! - `files/plenty_recycle_bin.json`: kept with its kinds, so old entries can still be brought back.
//!
//! Each database is copied with its write-ahead log to a scratch folder first, so one left mid-write still reads
//! whole.

use std::fs;
use std::path::Path;

use base64::Engine as _;
use plenty_store::takeover::{read_left, Pref};
use serde_json::{json, Map, Value};
use talk::settings::{self, MAIN};
use talk::takeover::Row;

use crate::kept::{coll, Kept};

/// What came across, in counts (nothing personal).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Settings.
    pub settings: usize,
    /// Call notes.
    pub notes: usize,
    /// Private contacts.
    pub private: usize,
    /// Archived conversations.
    pub archived: usize,
    /// Scheduled texts.
    pub scheduled: usize,
    /// Entries in the old bin.
    pub bin: usize,
    /// Files or rows that couldn't be read.
    pub skipped: usize,
}

/// The kept file of what Messages' database held.
pub const TEXTS_FILE: &str = "talk_texts";

fn rows(db: &rusqlite::Connection, table: &str) -> Vec<Row> {
    let Ok(mut st) = db.prepare(&format!("SELECT * FROM `{table}`")) else {
        return Vec::new();
    };
    let names: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
    let Ok(mut q) = st.query([]) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while let Ok(Some(r)) = q.next() {
        let mut m = Map::new();
        for (i, n) in names.iter().enumerate() {
            let v = match r.get_ref(i) {
                Ok(rusqlite::types::ValueRef::Integer(x)) => json!(x),
                Ok(rusqlite::types::ValueRef::Real(f)) => json!(f),
                Ok(rusqlite::types::ValueRef::Text(t)) => json!(String::from_utf8_lossy(t)),
                Ok(rusqlite::types::ValueRef::Blob(b)) => {
                    json!({ "blob": base64::engine::general_purpose::STANDARD.encode(b) })
                }
                _ => Value::Null,
            };
            m.insert(n.clone(), v);
        }
        out.push(m);
    }
    out
}

/// Opens a copy of an old database (with its log), or `None` when there isn't one.
fn open_copy(db_file: &Path, scratch: &Path) -> Option<rusqlite::Connection> {
    if !db_file.exists() {
        return None;
    }
    fs::create_dir_all(scratch).ok()?;
    let name = db_file.file_name()?.to_string_lossy().to_string();
    for suffix in ["", "-wal", "-shm"] {
        let from = db_file.with_file_name(format!("{name}{suffix}"));
        if from.exists() {
            fs::copy(&from, scratch.join(format!("{name}{suffix}"))).ok()?;
        }
    }
    rusqlite::Connection::open(scratch.join(&name)).ok()
}

fn pref_value(p: &Pref) -> Value {
    p.plain()
}

/// Reads what 0.20.4 left in the app's folder (`app_dir`, `/data/data/<package>`) into `k`. Runs once.
pub fn run(app_dir: &Path, k: &mut Kept, now: i64) -> Report {
    let mut rep = Report::default();
    if k.took_over {
        return rep;
    }
    let names = [
        MAIN,
        settings::CALL_EXTRAS,
        settings::MESSAGE_EXTRAS,
        settings::CONTACT_GROUPS,
        settings::BACKUP,
        settings::VOICEMAIL,
    ];
    let left = read_left(app_dir, &names);
    rep.skipped += left.unreadable.len();
    for (file, prefs) in &left.prefs {
        if file == settings::CALL_EXTRAS {
            let entries: std::collections::BTreeMap<String, String> = prefs
                .iter()
                .filter_map(|(key, v)| match v {
                    Pref::Text(t) => Some((key.clone(), t.clone())),
                    _ => None,
                })
                .collect();
            let notes = talk::notes::read(&entries);
            rep.notes = notes.len();
            for (id, e) in notes {
                k.notes.entry(id).or_insert(e);
            }
            // Silence unknown callers' old place (CallExtras.migrate)
            if let Some(Pref::Bool(on)) = prefs.get(talk::notes::OLD_SILENCE_UNKNOWN) {
                let has_new = left
                    .prefs
                    .get(MAIN)
                    .is_some_and(|m| m.contains_key("plenty_silence_unknown"));
                if !has_new {
                    k.set(MAIN, "plenty_silence_unknown", json!(on));
                }
            }
            continue;
        }
        if file == settings::CONTACT_GROUPS {
            if let Some(Pref::Text(sh)) = prefs.get("shares") {
                let local = match prefs.get("local") {
                    Some(Pref::Texts(v)) => v.clone(),
                    _ => Vec::new(),
                };
                k.groups = talk::groups::Groups::read(Some(sh), &local);
            }
            continue;
        }
        let into = k.files.entry(file.clone()).or_default();
        for (key, v) in prefs {
            into.entry(key.clone()).or_insert_with(|| pref_value(v));
            rep.settings += 1;
        }
    }
    let scratch = app_dir.join("cache").join("plenty-takeover");
    // Messages' own database
    if let Some(db) = open_copy(
        &app_dir.join("databases").join("conversations.db"),
        &scratch,
    ) {
        let m = talk::takeover::messages_db(
            &rows(&db, "conversations"),
            &rows(&db, "messages"),
            &rows(&db, "recycle_bin_messages"),
            &rows(&db, "drafts"),
        );
        rep.archived = m.archived.len();
        rep.scheduled = m.scheduled.len();
        // scheduled texts in a file of their own (crate::scheduled), set again by the app
        k.files.entry(crate::scheduled::FILE.into()).or_default().insert(
            "texts".into(),
            Value::Array(
                m.scheduled
                    .iter()
                    .map(|s| json!({"id": s.id, "thread": s.thread, "body": s.body, "at": s.at, "sim": s.sim, "numbers": s.numbers, "mms": s.mms}))
                    .collect(),
            ),
        );
        let f = k.files.entry(TEXTS_FILE.into()).or_default();
        f.insert("archived".into(), json!(m.archived));
        f.insert(
            "binned".into(),
            Value::Array(
                m.binned
                    .iter()
                    .map(|(id, at)| json!({"id": id, "at": at}))
                    .collect(),
            ),
        );
        f.insert(
            "drafts".into(),
            Value::Array(
                m.drafts
                    .iter()
                    .map(|(t, b, d)| json!({"thread": t, "body": b, "date": d}))
                    .collect(),
            ),
        );
    }
    // the family's private contacts
    if let Some(db) = open_copy(
        &app_dir.join("databases").join("local_contacts.db"),
        &scratch,
    ) {
        let groups = talk::takeover::groups(&rows(&db, "groups"));
        for r in rows(&db, "contacts") {
            let photo = r
                .get("photo")
                .and_then(|p| p.get("blob"))
                .and_then(Value::as_str)
                .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok());
            let mut plain = r.clone();
            plain.remove("photo");
            let c = talk::takeover::private_contact(&plain, &groups, photo);
            let mut data = talk::records::contact_record(&c, false, &[]);
            if let Some(p) = &c.photo {
                crate::put(
                    &mut data,
                    "photo",
                    json!(base64::engine::general_purpose::STANDARD.encode(p)),
                );
            }
            if let Some(st) = &k.store {
                if st.put(coll::PRIVATE, &c.id, data, now).is_ok() {
                    rep.private += 1;
                } else {
                    rep.skipped += 1;
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    // the old bin, kept with its kinds
    if let Some(Ok(entries)) = &left.bin {
        rep.bin = entries.len();
        let f = k.files.entry(TEXTS_FILE.into()).or_default();
        f.insert(
            "old_bin".into(),
            Value::Array(
                entries
                    .iter()
                    .map(|e| json!({"id": e.id, "kind": e.kind, "title": e.title, "detail": e.detail, "at": e.at, "data": e.data}))
                    .collect(),
            ),
        );
    } else if let Some(Err(_)) = &left.bin {
        rep.skipped += 1;
    }
    k.took_over = true;
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_notes_groups_and_databases_come_across() {
        let app = tempfile::tempdir().unwrap();
        let prefs = app.path().join("shared_prefs");
        fs::create_dir_all(&prefs).unwrap();
        fs::write(
            prefs.join("Prefs.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name="hide_dialpad_numbers" value="true" />
    <string name="talk_start_tab">CONTACTS</string>
    <string name="remember_sim_0400111222">sim1</string>
</map>"#,
        )
        .unwrap();
        fs::write(
            prefs.join("plenty_call_extras.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="note_12">{&quot;at&quot;:1765000000000,&quot;text&quot;:&quot;Ring back&quot;,&quot;changed&quot;:1765000500000,&quot;n&quot;:&quot;400111222&quot;}</string>
    <boolean name="silence_unknown" value="true" />
</map>"#,
        )
        .unwrap();
        fs::write(
            prefs.join("plenty_contact_groups.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="shares">{&quot;Family&quot;:&quot;household&quot;}</string>
    <set name="local">
        <string>Mine</string>
    </set>
</map>"#,
        )
        .unwrap();
        // Messages' database, as Room 11 made it (only the columns read)
        let dbs = app.path().join("databases");
        fs::create_dir_all(&dbs).unwrap();
        let db = rusqlite::Connection::open(dbs.join("conversations.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE conversations (thread_id INTEGER PRIMARY KEY NOT NULL, archived INTEGER NOT NULL DEFAULT 0);
             INSERT INTO conversations VALUES (3, 1), (4, 0);
             CREATE TABLE messages (id INTEGER PRIMARY KEY NOT NULL, body TEXT NOT NULL, thread_id INTEGER NOT NULL, date INTEGER NOT NULL, is_mms INTEGER NOT NULL, subscription_id INTEGER NOT NULL, participants TEXT NOT NULL, is_scheduled INTEGER NOT NULL DEFAULT 0);
             INSERT INTO messages VALUES (-5, 'Happy birthday!', 4, 1765000000000, 0, 1, '[{\"phoneNumbers\":[{\"value\":\"0400 111 222\"}]}]', 1);
             CREATE TABLE recycle_bin_messages (id INTEGER NOT NULL PRIMARY KEY, deleted_ts INTEGER NOT NULL);
             CREATE TABLE drafts (thread_id INTEGER NOT NULL PRIMARY KEY, body TEXT NOT NULL, date INTEGER NOT NULL);",
        )
        .unwrap();
        drop(db);
        let db = rusqlite::Connection::open(dbs.join("local_contacts.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE contacts (id INTEGER PRIMARY KEY AUTOINCREMENT, prefix TEXT NOT NULL, first_name TEXT NOT NULL, middle_name TEXT NOT NULL, surname TEXT NOT NULL, suffix TEXT NOT NULL, nickname TEXT NOT NULL, photo BLOB, photo_uri TEXT NOT NULL, phone_numbers TEXT NOT NULL, emails TEXT NOT NULL, events TEXT NOT NULL, starred INTEGER NOT NULL, addresses TEXT NOT NULL, notes TEXT NOT NULL, groups TEXT NOT NULL, company TEXT NOT NULL, job_position TEXT NOT NULL, websites TEXT NOT NULL, ims TEXT NOT NULL, ringtone TEXT);
             CREATE TABLE groups (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, contacts_count INTEGER NOT NULL);
             INSERT INTO groups VALUES (1, 'Family', 1);
             INSERT INTO contacts VALUES (4, '', 'Jess', '', 'Lee', '', '', X'FFD8FFE0', '', '[{\"value\":\"0400 111 222\",\"type\":2,\"label\":\"\",\"normalizedNumber\":\"0400111222\",\"isPrimary\":false}]', '[]', '[]', 1, '[]', '', '[1]', '', '', '[]', '[]', NULL);",
        )
        .unwrap();
        drop(db);
        let data = tempfile::tempdir().unwrap();
        let mut k = Kept::load(data.path());
        let rep = run(app.path(), &mut k, 1);
        assert!(k.on("hide_dialpad_numbers"));
        assert_eq!(k.text("talk_start_tab"), "CONTACTS");
        assert!(k.on("plenty_silence_unknown"));
        assert_eq!(rep.notes, 1);
        assert_eq!(
            talk::notes::note(&k.notes, "12", 1765000000000).as_deref(),
            Some("Ring back")
        );
        assert_eq!(k.groups.share_of("Family"), "household");
        assert!(k.groups.is_local("Mine"));
        assert_eq!((rep.archived, rep.scheduled), (1, 1));
        // the scheduled one is there to set again
        assert_eq!(crate::scheduled::all(&k).len(), 1);
        assert_eq!(rep.private, 1);
        let kept = k
            .store
            .as_ref()
            .unwrap()
            .get(coll::PRIVATE, "4")
            .unwrap()
            .unwrap();
        assert_eq!(kept.data["name"]["display"], "Jess Lee");
        assert_eq!(kept.data["photo"], "/9j/4A==");
        // the old files are left as they were, and it runs once
        assert!(prefs.join("Prefs.xml").exists());
        assert_eq!(run(app.path(), &mut k, 2), Report::default());
    }
}
