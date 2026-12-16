//! Backups and Your data (handover §9.3, family answer 20): the same .zip as 0.20.4 (`contacts.vcf`, `calls.json`,
//! `texts.json`), one a day when turned on, the newest 7 kept; and bringing one back in (every import checked,
//! nothing already here added twice). Picture messages travel in backups as their parts are kept by Android; this
//! first Rust build writes texts (SMS) and reads both.

use std::io::{Cursor, Read, Write};

use talk::backup::{self, Backed, RecentCall};
use talk::records::Contact;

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
            _ => {}
        }
    }
    if out.contacts.is_empty() && out.calls.is_empty() && out.texts.is_empty() {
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
        };
        let z = write(&p).unwrap();
        let back = read(&z).unwrap();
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
}
