//! Backups and Your data (handover §9.3, family answer 20): the same .zip as 0.20.4 (`contacts.vcf`, `calls.json`,
//! `texts.json`), one a day when turned on, the newest 7 kept; and bringing one back in (every import checked,
//! nothing already here added twice). Picture messages travel in backups as their parts are kept by Android; this
//! first Rust build writes texts (SMS) and reads both.

use std::io::{Cursor, Read, Write};

use talk::backup::{self, Backed, RecentCall};
use talk::records::Contact;

use plenty_backup::schedule;
pub use plenty_backup::schedule::Every;
use serde_json::{json, Value};

use crate::kept::Kept;
use crate::w;

/// What goes in a backup.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parts {
    /// The contacts.
    pub contacts: Vec<Contact>,
    /// The call history.
    pub calls: Vec<RecentCall>,
    /// The texts.
    pub texts: Vec<Backed>,
    /// The recycle bin (`bin.json`; older backups have none).
    pub bin: Vec<crate::bin::Entry>,
}

/// The .zip's bytes.
pub fn write(p: &Parts) -> Result<Vec<u8>, String> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let files = [
        (
            backup::CONTACTS_FILE,
            talk::vcard::write(&p.contacts, false),
        ),
        (backup::CALLS_FILE, backup::write_calls(&p.calls)),
        (backup::TEXTS_FILE, backup::write_texts(&p.texts)),
        (crate::bin::FILE, crate::bin::to_json(&p.bin).to_string()),
    ];
    for (name, text) in files {
        z.start_file(name, opts)
            .map_err(|_| w("talk_backup_failed"))?;
        z.write_all(text.as_bytes())
            .map_err(|_| w("talk_backup_failed"))?;
    }
    z.finish()
        .map(|c| c.into_inner())
        .map_err(|_| w("talk_backup_failed"))
}

/// A backup .zip read back (0.20.4's or this app's). A broken file is a problem in plain words.
pub fn read(bytes: &[u8]) -> Result<Parts, String> {
    let mut z =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| w("talk_backup_unreadable"))?;
    let mut out = Parts::default();
    for i in 0..z.len() {
        let Ok(mut f) = z.by_index(i) else {
            continue;
        };
        if f.size() > backup::MAX_PART {
            return Err(w("talk_backup_unreadable"));
        }
        let name = f.name().map(|n| n.to_string()).unwrap_or_default();
        let mut text = String::new();
        if f.by_ref()
            .take(backup::MAX_PART)
            .read_to_string(&mut text)
            .is_err()
        {
            continue;
        }
        match name.as_str() {
            backup::CONTACTS_FILE => out.contacts = talk::vcard::read(&text),
            backup::CALLS_FILE => out.calls = backup::read_calls(&text).unwrap_or_default(),
            backup::TEXTS_FILE => out.texts = backup::read_texts(&text).unwrap_or_default(),
            crate::bin::FILE => {
                out.bin = crate::bin::from_json(&serde_json::from_str(&text).unwrap_or_default())
            }
            _ => {}
        }
    }
    if out.contacts.is_empty() && out.calls.is_empty() && out.texts.is_empty() && out.bin.is_empty()
    {
        return Err(w("talk_backup_empty"));
    }
    Ok(out)
}

/// A backup is due (one a day).
pub fn due(last: i64, now: i64) -> bool {
    now - last >= 24 * 60 * 60 * 1000 - 5 * 60 * 1000
}

/// The backups to remove so the newest `keep` stay (names sort by their date).
pub fn to_remove(mut names: Vec<String>, app: &str, keep: usize) -> Vec<String> {
    let prefix = format!("plenty-{app}-");
    names.retain(|n| n.starts_with(&prefix) && (n.ends_with(".zip") || n.ends_with(".zip.locked")));
    names.sort();
    let n = names.len().saturating_sub(keep);
    names.into_iter().take(n).collect()
}

/// 0.20.4's backup settings file (`plenty_talk_backup.xml`), taken over as it is.
pub const FILE: &str = "plenty_talk_backup";

/// A locked backup's file name ends with this (after `.zip`).
pub const LOCKED: &str = schedule::LOCKED;

/// How often backups go into the folder: the person's choice (`every`: `OFF`, `DAILY`, `WEEKLY`), else 0.20.4's
/// `daily` switch.
pub fn every(k: &Kept) -> Every {
    match k.get(FILE, "every").as_ref().and_then(Value::as_str) {
        Some(name) => Every::from_name(name),
        None if k.on_in(FILE, "daily") => Every::Daily,
        None => Every::Off,
    }
}

/// How many backups stay in the folder: the person's choice, else 7 for daily and 4 for weekly.
pub fn keep(k: &Kept) -> usize {
    let chosen = k
        .get(FILE, "keep")
        .and_then(|v| v.as_u64())
        .and_then(|n| usize::try_from(n).ok());
    schedule::default_keep(every(k), chosen)
}

/// A backup is due: how often it's set, and when the last was.
pub fn due_now(k: &Kept, now: i64) -> bool {
    let last = k
        .get(FILE, "last_backup")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    schedule::due(every(k), last, now)
}

/// A choice on the Backups page (`every` or `keep`); false when it isn't one. `daily` follows `every`, so 0.20.4's
/// switch reads the same.
pub fn choose(k: &mut Kept, key: &str, value: &Value) -> bool {
    match (key, value) {
        ("every", Value::String(name)) => {
            let e = Every::from_name(name);
            let name = match e {
                Every::Off => "OFF",
                Every::Daily => "DAILY",
                Every::Weekly => "WEEKLY",
            };
            k.set(FILE, "every", json!(name));
            k.set(FILE, "daily", json!(e != Every::Off));
            true
        }
        ("keep", Value::Number(n)) => {
            let n = n.as_u64().unwrap_or(7).clamp(1, 100);
            k.set(FILE, "keep", json!(n));
            true
        }
        _ => false,
    }
}

/// A backup locked with the backup password (the same locked file as every Plenty app's), or the .zip as it is.
pub fn lock(zip: &[u8], password: Option<&str>) -> Result<Vec<u8>, String> {
    let Some(p) = password else {
        return Ok(zip.to_vec());
    };
    let mut out = Vec::new();
    schedule::lock(p, &mut &zip[..], &mut out).map_err(|_| w("talk_backup_failed"))?;
    Ok(out)
}

/// What a Bring in hands the screens when a locked backup needs its password typed (never shown).
pub const ASK_PASSWORD: &str = "\u{1}password";

/// Whether a file brought in is a locked backup (so its password is asked for).
pub fn is_locked(bytes: &[u8]) -> bool {
    plenty_crypto::locked::is_locked(bytes)
}

/// A locked backup opened with its password, then read. A wrong password is said in plain words.
pub fn read_locked(bytes: &[u8], password: &str) -> Result<Parts, String> {
    let zip = plenty_crypto::locked::unlock(bytes, password)
        .map_err(|_| w("talk_backup_wrong_password"))?;
    read(&zip)
}

/// An SMS row as the backup keeps it.
pub fn sms_of(t: &talk::records::Text) -> Backed {
    Backed::Sms {
        sub_id: t.sim,
        address: t.address.clone(),
        body: Some(t.body.clone()),
        date: t.date,
        date_sent: t.date,
        locked: 0,
        protocol: None,
        read: i64::from(t.read),
        status: -1,
        kind: t.kind,
        service_center: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_both_ways() {
        let p = Parts {
            contacts: vec![Contact {
                given: "Jess".into(),
                colour: Some("#E8735A".into()),
                ..Contact::default()
            }],
            calls: Vec::new(),
            texts: vec![sms_of(&talk::records::Text {
                id: 1,
                address: "0412345678".into(),
                kind: 1,
                body: "Hi".into(),
                date: 10,
                read: true,
                ..talk::records::Text::default()
            })],
            bin: vec![crate::bin::Entry {
                id: "text-9".into(),
                kind: crate::bin::kind::TEXT.into(),
                title: "Sam".into(),
                deleted_at: 5,
                data: json!({"body": "Bye"}),
            }],
        };
        let z = write(&p).unwrap();
        let back = read(&z).unwrap();
        assert_eq!(back.bin, p.bin);
        assert_eq!(back.contacts[0].given, "Jess");
        assert_eq!(back.contacts[0].colour.as_deref(), Some("#E8735A"));
        assert_eq!(back.texts.len(), 1);
        assert!(read(b"not a zip").is_err());
    }

    #[test]
    fn keeping_seven() {
        let names: Vec<String> = (1..=9)
            .map(|d| format!("plenty-talk-2026-12-0{d}-0900.zip"))
            .chain(["notes.txt".to_string()])
            .collect();
        let gone = to_remove(names, "talk", 7);
        assert_eq!(gone.len(), 2);
        assert!(gone[0].contains("12-01"));
        assert!(due(0, 86_400_000));
        assert!(!due(86_400_000, 86_400_000 + 1000));
    }

    #[test]
    fn how_often_and_how_many() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(every(&k), Every::Off);
        // 0.20.4's switch
        k.set(FILE, "daily", json!(true));
        assert_eq!(every(&k), Every::Daily);
        assert_eq!(keep(&k), 7);
        assert!(choose(&mut k, "every", &json!("WEEKLY")));
        assert_eq!(every(&k), Every::Weekly);
        assert_eq!(keep(&k), 4);
        assert!(k.on_in(FILE, "daily"));
        assert!(choose(&mut k, "keep", &json!(10)));
        assert_eq!(keep(&k), 10);
        assert!(choose(&mut k, "every", &json!("OFF")));
        assert!(!k.on_in(FILE, "daily"));
        assert!(!due_now(&k, 10 * 86_400_000));
        assert!(!choose(&mut k, "other", &json!(1)));
    }

    #[test]
    fn a_locked_backup_opens_only_with_its_password() {
        let z = write(&Parts {
            contacts: vec![Contact {
                given: "Jess".into(),
                ..Contact::default()
            }],
            ..Parts::default()
        })
        .unwrap();
        assert_eq!(lock(&z, None).unwrap(), z);
        let locked = lock(&z, Some("bin night kettle reef")).unwrap();
        assert!(is_locked(&locked));
        assert!(!is_locked(&z));
        assert_eq!(
            read_locked(&locked, "bin night kettle reef")
                .unwrap()
                .contacts[0]
                .given,
            "Jess"
        );
        assert!(read_locked(&locked, "wrong").is_err());
    }
}
