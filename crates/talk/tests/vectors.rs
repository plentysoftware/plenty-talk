//! 0.20.4's files, read and (where the Rust apps write them for 0.20.4 to read) written back byte for byte.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, missing_docs)]

use std::collections::BTreeMap;

use talk::{backup, notes, vcard};

fn vector(name: &str) -> String {
    let path = format!("{}/tests/vectors/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn calls_json_round_trips_byte_for_byte() {
    let text = vector("calls.json");
    let calls = backup::read_calls(&text).unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls[1].unknown);
    assert_eq!(backup::write_calls(&calls), text);
}

#[test]
fn texts_json_round_trips_byte_for_byte() {
    let text = vector("texts.json");
    let texts = backup::read_texts(&text).unwrap();
    assert_eq!(texts.len(), 3);
    assert_eq!(backup::write_texts(&texts), text);
}

#[test]
fn contacts_vcf_comes_in() {
    let c = vcard::read(&vector("contacts.vcf"));
    assert_eq!(c.len(), 2);
    assert_eq!(c[0].display(false), "Jess Lee");
    assert_eq!(c[0].phones.len(), 2);
    assert_eq!(c[0].addresses[0].postcode, "4810");
    assert_eq!(c[0].birthday(), Some("19900302"));
    assert_eq!(c[0].groups, vec!["Family".to_string()]);
    assert_eq!(c[1].colour.as_deref(), Some("#E8735A"));
    // and what the Rust apps write reads back the same
    let again = vcard::read(&vcard::write(&c, false));
    assert_eq!(again[0].phones, c[0].phones);
    assert_eq!(again[1].colour, c[1].colour);
}

#[test]
fn call_notes_entries_come_in_and_go_out_unchanged() {
    let entries: BTreeMap<String, String> =
        serde_json::from_str(&vector("plenty_call_extras.entries.json")).unwrap();
    let n = notes::read(&entries);
    assert_eq!(
        notes::note(&n, "12", 1765000000000).as_deref(),
        Some("Ring back about Saturday")
    );
    // a taken-away note is remembered, not shown
    assert_eq!(notes::note(&n, "11", 1764990000000), None);
    assert!(notes::has_entry(&n, "11", 1764990000000));
    // the old one-entry note became its own
    assert_eq!(
        notes::note(&n, "9", 1764000000000).as_deref(),
        Some("From before 0.20.0")
    );
    // the entries 0.20.4 wrote are written back exactly
    let out = notes::write(&n);
    assert_eq!(out.get("note_12"), entries.get("note_12"));
    assert_eq!(out.get("note_11"), entries.get("note_11"));
}
