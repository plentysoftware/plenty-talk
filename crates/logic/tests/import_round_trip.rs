//! A backup out and back in (0.24.6, the fresh-install restore check's import half): contacts with a pin, calls and
//! texts all come back, through a locked backup and "Choose what to import" with everything ticked; texts already
//! here are never added twice, and bringing the same backup in again adds nothing. It's been a while comes back too.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use plenty_ui::choose::{Choice, Source};
use talk::backup::{Backed, RecentCall};
use talk::records::{Contact, Labelled, Text};
use talk_logic::backups::{self, kinds, Parts};
use talk_logic::checkin::{CheckIn, Every};

fn sms(address: &str, kind: i64, body: &str, date: i64) -> Backed {
    Backed::Sms {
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
    }
}

fn person(given: &str, number: &str, starred: bool) -> Contact {
    Contact {
        given: given.into(),
        family: "Testperson".into(),
        phones: vec![Labelled {
            value: number.into(),
            ..Labelled::default()
        }],
        starred,
        ..Contact::default()
    }
}

fn a_backup() -> Parts {
    Parts {
        contacts: vec![
            person("Mum", "0400700100", true),
            person("Bob", "0400700101", false),
        ],
        calls: vec![
            RecentCall {
                phone_number: "0400700100".into(),
                start: 1_766_000_000_000,
                duration: 61,
                kind: 1,
                ..RecentCall::default()
            },
            RecentCall {
                phone_number: "0400700101".into(),
                start: 1_766_100_000_000,
                kind: 3,
                ..RecentCall::default()
            },
        ],
        texts: vec![
            sms(
                "0400700100",
                1,
                "Are you coming for tea?",
                1_766_000_100_000,
            ),
            sms("0400700100", 2, "Yes, at six", 1_766_000_200_000),
            sms("0400700101", 1, "Bring the ladder back", 1_766_000_300_000),
        ],
        bin: Vec::new(),
        // It's been a while, weekly for Mum (0.24.7)
        checkins: vec![CheckIn {
            digits: "400700100".into(),
            every: Every::Days(7),
            since: 1_766_000_000_000,
            snooze: 0,
            later_at: 0,
            by: "dev_a.".into(),
            name: "Mum".into(),
            changed: 1_766_000_000_000,
        }],
    }
}

#[test]
fn a_backup_with_texts_and_pins_comes_back_whole() {
    let out = a_backup();
    let zip = backups::write(&out).unwrap();
    let locked = backups::lock(&zip, Some("kettle reef")).unwrap();
    assert!(backups::is_locked(&locked));
    assert!(backups::read_locked(&locked, "wrong").is_err());
    let back = backups::read_locked(&locked, "kettle reef").unwrap();

    // Choose what to import, with everything ticked as it starts
    let lists = backups::choose_lists(
        &back,
        &[kinds::CONTACTS, kinds::TEXTS, kinds::CALLS],
        false,
        |_| 0,
    );
    let all = Choice::new(&lists.kinds());
    let chosen = backups::keep_chosen(back, &all);

    assert_eq!(chosen.contacts.len(), 2);
    let mum = chosen.contacts.iter().find(|c| c.given == "Mum").unwrap();
    let bob = chosen.contacts.iter().find(|c| c.given == "Bob").unwrap();
    assert!(mum.starred, "the pin comes back");
    assert!(!bob.starred, "and only where it was");
    assert_eq!(mum.phones[0].value, "0400700100");
    assert_eq!(
        chosen.checkins,
        a_backup().checkins,
        "It's been a while comes back"
    );

    // a backup's calls read back newest first
    assert_eq!(chosen.calls.len(), 2);
    let mums = chosen
        .calls
        .iter()
        .find(|c| c.phone_number == "0400700100")
        .unwrap();
    let bobs = chosen
        .calls
        .iter()
        .find(|c| c.phone_number == "0400700101")
        .unwrap();
    assert_eq!(mums.duration, 61);
    assert_eq!(mums.kind, 1);
    assert_eq!(bobs.kind, 3);

    let rows = backups::sms_rows(&chosen.texts);
    assert_eq!(rows.len(), 3, "every text comes back");
    let sent = rows.iter().find(|m| m["body"] == "Yes, at six").unwrap();
    assert_eq!(sent["type"], 2, "a sent text stays sent");
    assert!(rows.iter().any(|m| m["body"] == "Bring the ladder back"));

    // a fresh phone: all three go in
    let fresh = backups::new_sms_rows(rows.clone(), &[]);
    assert_eq!(fresh.len(), 3);
    // the same backup brought in again: nothing twice
    let here: Vec<Text> = fresh
        .iter()
        .enumerate()
        .map(|(i, m)| Text {
            id: i as i64 + 1,
            thread: 1,
            address: m["address"].as_str().unwrap().into(),
            kind: m["type"].as_i64().unwrap(),
            body: m["body"].as_str().unwrap().into(),
            date: m["date"].as_i64().unwrap(),
            read: true,
            sim: 1,
        })
        .collect();
    assert!(
        backups::new_sms_rows(rows, &here).is_empty(),
        "nothing added twice"
    );
}

#[test]
fn a_backup_without_a_password_comes_back_with_its_pins() {
    let zip = backups::write(&a_backup()).unwrap();
    assert!(!backups::is_locked(&zip));
    let back = backups::read(&zip).unwrap();
    assert_eq!(back.contacts.iter().filter(|c| c.starred).count(), 1);
    assert_eq!(back.texts.len(), 3);
    assert_eq!(back.calls.len(), 2);
    assert_eq!(back.checkins.len(), 1);
}
