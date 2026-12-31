//! Backups and Your data (handover §9.3, family answer 20): the same .zip as 0.20.4 (`contacts.vcf`, `calls.json`,
//! `texts.json`), one a day when turned on, the newest 7 kept; and bringing one back in (every import checked,
//! nothing already here added twice). Picture messages travel in backups as their parts are kept by Android; this
//! first Rust build writes texts (SMS) and reads both.

use std::io::{Cursor, Read, Write};

use talk::backup::{self, Backed, RecentCall};
use talk::records::Contact;

use plenty_backup::schedule;
pub use plenty_backup::schedule::Every;
use std::collections::BTreeMap;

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
    /// It's been a while, for each person with one (`checkins.json`, 0.24.7; older backups have none).
    pub checkins: Vec<crate::checkin::CheckIn>,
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
        (crate::checkin::FILE, crate::checkin::to_json(&p.checkins)),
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
            crate::checkin::FILE => out.checkins = crate::checkin::from_json(&text),
            // Google Takeout's zip: its contact files, wherever they are in it (T19, 0.25.6)
            n if n.to_lowercase().ends_with(".vcf") => {
                out.contacts.extend(talk::vcard::read(&text))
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

/// A backup's texts as rows for Android's SMS store (0.24.6: bringing a backup in left them out, 24 Dec): the SMS
/// that came in, were sent or didn't go (never a draft, or one still waiting to send), each once. Picture messages
/// stay in the backup.
pub fn sms_rows(texts: &[Backed]) -> Vec<serde_json::Map<String, Value>> {
    let mut out = Vec::new();
    for t in texts {
        let Backed::Sms {
            sub_id,
            address,
            body,
            date,
            date_sent,
            read,
            kind,
            ..
        } = t
        else {
            continue;
        };
        if address.is_empty() || ![1, 2, 5].contains(kind) {
            continue;
        }
        let mut m = serde_json::Map::new();
        m.insert("address".into(), json!(address));
        m.insert("body".into(), json!(body.clone().unwrap_or_default()));
        m.insert("date".into(), json!(date));
        m.insert("date_sent".into(), json!(date_sent));
        m.insert("type".into(), json!(kind));
        m.insert("read".into(), json!(i64::from(*read != 0)));
        m.insert("seen".into(), json!(1));
        if *sub_id >= 0 {
            m.insert("sub_id".into(), json!(sub_id));
        }
        out.push(m);
    }
    out
}

/// What makes a text the same text, wherever it was kept: the number's last nine digits, its box, the second it was
/// sent or got, and its words (as Plenty Connect matches them).
fn text_key(address: &str, kind: i64, date: i64, body: &str) -> String {
    format!(
        "{}|{kind}|{}|{body}",
        talk::numbers::digits(address),
        date.div_euclid(1000)
    )
}

/// The rows ([`sms_rows`]) not already in Android's store (`here`), each once: bringing the same backup in twice,
/// or one with texts this phone already has, adds nothing twice.
pub fn new_sms_rows(
    rows: Vec<serde_json::Map<String, Value>>,
    here: &[talk::records::Text],
) -> Vec<serde_json::Map<String, Value>> {
    let mut have: std::collections::HashSet<String> = here
        .iter()
        .map(|t| text_key(&t.address, t.kind, t.date, &t.body))
        .collect();
    let s = |m: &serde_json::Map<String, Value>, key: &str| {
        m.get(key).and_then(Value::as_str).unwrap_or("").to_string()
    };
    let n = |m: &serde_json::Map<String, Value>, key: &str| {
        m.get(key).and_then(Value::as_i64).unwrap_or(0)
    };
    rows.into_iter()
        .filter(|m| {
            have.insert(text_key(
                &s(m, "address"),
                n(m, "type"),
                n(m, "date"),
                &s(m, "body"),
            ))
        })
        .collect()
}

/// "Choose what to export" and "Choose what to import" (Declan, 24 Dec; Plenty Core 0.34.6's page): the kinds' ids.
pub mod kinds {
    /// The contacts.
    pub const CONTACTS: &str = "contacts";
    /// The conversations (each one's texts together).
    pub const TEXTS: &str = "texts";
    /// The call history.
    pub const CALLS: &str = "calls";
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Which conversation a backed-up text is in: its other numbers' digits (a number with no digits, as "MyBank", as
/// written).
fn conversation_of(t: &Backed) -> String {
    let key = |a: &str| {
        let d = talk::numbers::digits(a);
        if d.is_empty() {
            a.to_lowercase()
        } else {
            d
        }
    };
    match t {
        Backed::Sms { address, .. } => key(address),
        Backed::Mms(m) => {
            let mut all: Vec<String> = m
                .addresses
                .iter()
                .filter(|a| !a.address.is_empty() && a.address != "insert-address-token")
                .map(|a| key(&a.address))
                .collect();
            all.sort();
            all.dedup();
            all.join(",")
        }
    }
}

/// A backup's contacts, conversations and calls for the choose page: every one ticked to start. Ids are places in
/// this backup (contacts and calls) or the conversation's numbers, so the [`Choice`](plenty_ui::choose::Choice) is
/// read back by [`keep_chosen`] on the same `Parts`. `offset`: the phone's offset from UTC (ms) at a moment, for
/// the calls' months and days.
pub fn choose_lists(
    parts: &Parts,
    kinds_here: &[&str],
    surname_first: bool,
    offset: impl Fn(i64) -> i64,
) -> plenty_ui::choose::Lists {
    use plenty_ui::choose::{Item, Kind, Lists};
    // the names the backup knows, for its texts' and calls' numbers
    let mut names: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for c in &parts.contacts {
        let name = c.display(surname_first);
        for ph in &c.phones {
            let d = talk::numbers::digits(&ph.value);
            if !d.is_empty() && !name.is_empty() {
                names.entry(d).or_insert_with(|| name.clone());
            }
        }
    }
    let name_of = |number: &str| {
        names
            .get(&talk::numbers::digits(number))
            .cloned()
            .unwrap_or_else(|| talk::numbers::format_au(number))
    };
    let mut lists = Lists::new();
    // a kind with nothing in it isn't listed: "All 0" opened onto nothing (Screens, 25 Dec)
    if kinds_here.contains(&kinds::CONTACTS) && !parts.contacts.is_empty() {
        let mut items: Vec<(String, Item)> = parts
            .contacts
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let name = c.display(surname_first);
                let title = if name.is_empty() {
                    c.phones
                        .first()
                        .map(|p| talk::numbers::format_au(&p.value))
                        .unwrap_or_default()
                } else {
                    name
                };
                let line = c
                    .phones
                    .first()
                    .map(|p| talk::numbers::format_au(&p.value))
                    .unwrap_or_default();
                let letter = title
                    .chars()
                    .next()
                    .filter(|c| c.is_alphabetic())
                    .map_or_else(|| "#".to_string(), |c| c.to_uppercase().to_string());
                let item = Item::new(&i.to_string(), &title).line(&line).group(&letter);
                (title.to_lowercase(), item)
            })
            .collect();
        items.sort_by(|a, b| a.0.cmp(&b.0));
        lists = lists.kind(
            Kind::new(kinds::CONTACTS, &crate::w("talk_contacts"), "people"),
            items.into_iter().map(|(_, i)| i).collect(),
        );
    }
    // a kind with nothing in it isn't listed: "All 0" opened onto nothing (Screens, 25 Dec)
    if kinds_here.contains(&kinds::TEXTS) && !parts.texts.is_empty() {
        // each conversation once, the newest first, with how many texts it has
        let mut convs: BTreeMap<String, (i64, usize, String)> = BTreeMap::new();
        for t in &parts.texts {
            let key = conversation_of(t);
            let (date, title) = match t {
                Backed::Sms { address, date, .. } => (*date, name_of(address)),
                Backed::Mms(m) => (
                    m.date * 1000,
                    m.addresses
                        .iter()
                        .filter(|a| !a.address.is_empty() && a.address != "insert-address-token")
                        .map(|a| name_of(&a.address))
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
            };
            let e = convs.entry(key).or_insert((date, 0, title));
            e.0 = e.0.max(date);
            e.1 += 1;
        }
        let mut items: Vec<(i64, Item)> = convs
            .into_iter()
            .map(|(key, (date, n, title))| {
                // "1 text", "2 texts" (it said "1 texts" on the Pixel 3a, 25 Dec)
                let line = if n == 1 {
                    crate::w("talk_choose_text_one")
                } else {
                    crate::fill("talk_choose_texts_count", &[&n.to_string()])
                };
                (date, Item::new(&key, &title).line(&line))
            })
            .collect();
        items.sort_by_key(|x| std::cmp::Reverse(x.0));
        lists = lists.kind(
            Kind::new(kinds::TEXTS, &crate::w("talk_texts_kind"), "message"),
            items.into_iter().map(|(_, i)| i).collect(),
        );
    }
    // a kind with nothing in it isn't listed: "All 0" opened onto nothing (Screens, 25 Dec)
    if kinds_here.contains(&kinds::CALLS) && !parts.calls.is_empty() {
        let mut calls: Vec<(usize, &RecentCall)> = parts.calls.iter().enumerate().collect();
        calls.sort_by_key(|c| std::cmp::Reverse(c.1.start));
        let items = calls
            .into_iter()
            .map(|(i, c)| {
                let ((y, m, d), (h, mi)) = crate::scheduled::parts(c.start, offset(c.start));
                let month = MONTHS
                    .get((m as usize).saturating_sub(1))
                    .copied()
                    .unwrap_or("");
                let title = name_of(&c.phone_number);
                let line = format!(
                    "{d} {} · {}:{mi:02} {}",
                    month.get(..3).unwrap_or(month),
                    if h % 12 == 0 { 12 } else { h % 12 },
                    if h < 12 { "am" } else { "pm" }
                );
                Item::new(&i.to_string(), &title)
                    .line(&line)
                    .group(&format!("{month} {y}"))
            })
            .collect();
        lists = lists.kind(
            Kind::new(kinds::CALLS, &crate::w("talk_call_history"), "call"),
            items,
        );
    }
    lists
}

/// What's left of a backup once the person chose ([`choose_lists`]'s ids, on the same `Parts`): a kind not ticked
/// goes, and in a kind part-ticked only the ticked contacts, conversations and calls stay. The bin goes along only
/// with everything; It's been a while goes with the contacts it's for.
pub fn keep_chosen(parts: Parts, choice: &plenty_ui::choose::Choice) -> Parts {
    let everything = choice.is_everything();
    let contacts: Vec<Contact> = parts
        .contacts
        .into_iter()
        .enumerate()
        .filter(|(i, _)| choice.includes(kinds::CONTACTS, &i.to_string()))
        .map(|(_, c)| c)
        .collect();
    Parts {
        checkins: crate::checkin::of_contacts(parts.checkins, &contacts),
        contacts,
        calls: parts
            .calls
            .into_iter()
            .enumerate()
            .filter(|(i, _)| choice.includes(kinds::CALLS, &i.to_string()))
            .map(|(_, c)| c)
            .collect(),
        texts: parts
            .texts
            .into_iter()
            .filter(|t| choice.includes(kinds::TEXTS, &conversation_of(t)))
            .collect(),
        bin: if everything { parts.bin } else { Vec::new() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_what_goes_kind_by_kind_and_item_by_item() {
        use plenty_ui::choose::{Choice, Source};
        let sms = |address: &str, body: &str, date: i64| Backed::Sms {
            sub_id: 1,
            address: address.into(),
            body: Some(body.into()),
            date,
            date_sent: date,
            locked: 0,
            protocol: None,
            read: 1,
            status: -1,
            kind: 1,
            service_center: None,
        };
        let parts = Parts {
            contacts: vec![
                Contact {
                    given: "Mum".into(),
                    phones: vec![talk::records::Labelled {
                        value: "0412345678".into(),
                        ..talk::records::Labelled::default()
                    }],
                    ..Contact::default()
                },
                Contact {
                    given: "Bob".into(),
                    ..Contact::default()
                },
            ],
            calls: vec![
                RecentCall {
                    phone_number: "+61412345678".into(),
                    start: 1_700_000_000_000,
                    ..RecentCall::default()
                },
                RecentCall {
                    phone_number: "0400000000".into(),
                    start: 1_702_000_000_000,
                    ..RecentCall::default()
                },
            ],
            texts: vec![
                sms("0412345678", "Hi", 1_700_000_000_000),
                sms("+61 412 345 678", "Hi again", 1_700_000_100_000),
                sms("0400000000", "Hello", 1_690_000_000_000),
            ],
            bin: Vec::new(),
            checkins: Vec::new(),
        };
        let lists = choose_lists(
            &parts,
            &[kinds::CONTACTS, kinds::TEXTS, kinds::CALLS],
            false,
            |_| 0,
        );
        let kinds: Vec<(String, usize)> =
            lists.kinds().into_iter().map(|k| (k.id, k.count)).collect();
        assert_eq!(
            kinds,
            [
                ("contacts".to_string(), 2),
                ("texts".to_string(), 2),
                ("calls".to_string(), 2)
            ]
        );
        let contacts = lists.items(kinds::CONTACTS, "", 0, 10);
        assert_eq!(contacts[0].title, "Bob", "by name");
        assert_eq!(contacts[1].group, "M");
        let texts = lists.items(kinds::TEXTS, "", 0, 10);
        assert_eq!(
            texts[0].title, "Mum",
            "one conversation for both forms of the number, by the backup's names"
        );
        assert_eq!(texts[0].line, "2 texts");
        assert_eq!(texts[1].line, "1 text", "one is said as one");
        let calls = lists.items(kinds::CALLS, "", 0, 10);
        assert_eq!(
            calls[0].group, "December 2023",
            "the newest first, by month"
        );
        assert_eq!(calls[1].title, "Mum");
        // everything ticked: everything goes
        let all = Choice::new(&lists.kinds());
        assert_eq!(keep_chosen(parts.clone(), &all), parts);
        // no calls, Bob left out, Mum's texts only
        let mut some = all.clone();
        some.none(kinds::CALLS);
        some.tick_item(kinds::CONTACTS, &contacts[0].id);
        some.tick_item(kinds::TEXTS, &texts[1].id);
        let kept = keep_chosen(parts.clone(), &some);
        assert!(kept.calls.is_empty());
        assert_eq!(kept.contacts.len(), 1);
        assert_eq!(kept.contacts[0].given, "Mum");
        assert_eq!(kept.texts.len(), 2);
        // an app without calls doesn't list them
        let no_calls = choose_lists(&parts, &[kinds::CONTACTS, kinds::TEXTS], false, |_| 0);
        assert_eq!(no_calls.kinds().len(), 2);
        // a kind with nothing in it isn't listed
        let no_texts = Parts {
            texts: Vec::new(),
            ..parts.clone()
        };
        let lists = choose_lists(
            &no_texts,
            &[kinds::CONTACTS, kinds::TEXTS, kinds::CALLS],
            false,
            |_| 0,
        );
        let ids: Vec<String> = lists.kinds().into_iter().map(|k| k.id).collect();
        assert_eq!(ids, ["contacts", "calls"]);
    }

    #[test]
    fn a_backups_texts_go_in_once() {
        let sms = |address: &str, kind: i64, body: &str, date: i64| Backed::Sms {
            sub_id: 1,
            address: address.into(),
            body: Some(body.into()),
            date,
            date_sent: date,
            locked: 0,
            protocol: None,
            read: 1,
            status: -1,
            kind,
            service_center: None,
        };
        let texts = vec![
            sms("0412345678", 1, "Hi", 1_700_000_000_100),
            sms("0412345678", 2, "Hello", 1_700_000_001_000),
            sms("0412345678", 3, "a draft", 1_700_000_002_000),
            sms("", 1, "no number", 1_700_000_003_000),
            sms("0412345678", 1, "Hi", 1_700_000_000_100),
            sms("0400000000", 5, "didn't go", 1_700_000_004_000),
        ];
        let rows = sms_rows(&texts);
        assert_eq!(rows.len(), 4, "no draft, nothing without a number");
        assert_eq!(rows[0]["type"], 1);
        assert_eq!(rows[0]["sub_id"], 1);
        assert_eq!(rows[0]["read"], 1);
        // one already here (the same number in another form, the same second): left
        let here = vec![talk::records::Text {
            id: 9,
            thread: 3,
            address: "+61412345678".into(),
            kind: 2,
            body: "Hello".into(),
            date: 1_700_000_001_900,
            read: true,
            sim: 1,
        }];
        let new = new_sms_rows(rows, &here);
        assert_eq!(new.len(), 2, "the repeat and the one here are left");
        assert_eq!(new[0]["body"], "Hi");
        assert_eq!(new[1]["body"], "didn't go");
    }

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
            checkins: Vec::new(),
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
