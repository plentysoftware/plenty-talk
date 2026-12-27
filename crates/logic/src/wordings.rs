//! The carrier's voicemail and missed-call wordings that aren't built in (0.25.1, TALK-06): Plenty's list online
//! (`data/voicemail-wordings.json` in Talk's repository), checked once a week so a new carrier's wording needs no
//! app release, and the ones taught on this phone with a text's "This is a voicemail notice". Kept in the local
//! file `voicemail-wordings` (`taught`, `online`, `checked`), never synced.

use serde_json::{json, Value};
use talk::notices::{self, Kind, More};

use crate::kept::Kept;

/// The kept file.
pub const FILE: &str = "voicemail-wordings";
/// Plenty's list online.
pub const URL: &str =
    "https://raw.githubusercontent.com/plentysoftware/plenty-talk/main/data/voicemail-wordings.json";
/// How often the list is checked: once a week.
pub const EVERY_MS: i64 = 7 * 86_400_000;
/// The most the list may be (a list bigger than this isn't Plenty's).
pub const MAX_BYTES: u64 = 256 * 1024;

fn kept_list(k: &Kept, key: &str) -> Vec<More> {
    k.get(FILE, key)
        .map(|v| notices::from_list(&json!({ "wordings": v })))
        .unwrap_or_default()
}

fn as_json(list: &[More]) -> Value {
    let all: Vec<Value> = list
        .iter()
        .map(|m| {
            let kind = match m.kind {
                Kind::Voicemail => "voicemail",
                Kind::Missed => "missed",
            };
            json!({ "kind": kind, "words": m.words })
        })
        .collect();
    Value::Array(all)
}

/// Every wording that isn't built in: the taught ones first, then the list online's.
pub fn more(k: &Kept) -> Vec<More> {
    let mut all = kept_list(k, "taught");
    all.extend(kept_list(k, "online"));
    all
}

/// Whether the list online is due a check (never checked, a week since the last, or the clock went back).
pub fn due(k: &Kept, now: i64) -> bool {
    let Some(at) = k.get(FILE, "checked").and_then(|v| v.as_i64()) else {
        return true;
    };
    now - at >= EVERY_MS || now < at
}

/// The list online was checked: what came (`None` when it couldn't be fetched). How many wordings it gave. A list
/// that can't be read, or gives none, leaves the last one kept.
pub fn checked(k: &mut Kept, body: Option<&[u8]>, now: i64) -> usize {
    k.set(FILE, "checked", json!(now));
    let Some(doc) = body.and_then(|b| serde_json::from_slice::<Value>(b).ok()) else {
        return 0;
    };
    let got = notices::from_list(&doc);
    if !got.is_empty() {
        k.set(FILE, "online", as_json(&got));
    }
    got.len()
}

/// "This is a voicemail notice" on a text: its wording is kept, so texts like it show in Voicemail. False when the
/// text has too little to know it by.
pub fn teach(k: &mut Kept, body: &str) -> bool {
    let Some(words) = notices::teach(body) else {
        return false;
    };
    let mut taught = kept_list(k, "taught");
    if !taught.iter().any(|m| m.words == words) {
        taught.push(More {
            kind: Kind::Voicemail,
            words,
        });
        k.set(FILE, "taught", as_json(&taught));
    }
    true
}

/// The words each wording starts with (its first words before or after a blank, lower case), for the query that
/// narrows the phone's texts to the ones that may be notices.
pub fn hints(more: &[More]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in more {
        let words = m.words.split(['{', '}']).enumerate();
        // the pieces outside the braces are the even ones
        let first = words
            .filter(|(i, w)| i.is_multiple_of(2) && w.trim().chars().count() >= 3)
            .map(|(_, w)| w.trim().to_lowercase())
            .next();
        if let Some(h) = first.filter(|h| !out.contains(h)) {
            out.push(h);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taught_and_online_wordings_are_kept_and_read() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(more(&k).is_empty());
        assert!(due(&k, 1_000));
        let body = "Telco: 0491 570 006 rang and left a message. Dial 101.";
        assert!(teach(&mut k, body));
        assert!(teach(&mut k, body), "taught twice is kept once");
        assert!(!teach(&mut k, "Hi"));
        assert_eq!(more(&k).len(), 1);
        let n = notices::read_with(body, &more(&k)).unwrap();
        assert_eq!(n.caller, "0491 570 006");
        // the list online
        let list = br#"{"wordings": [{"kind": "missed", "words": "Telco missed {caller}{rest}"}]}"#;
        assert_eq!(checked(&mut k, Some(list), 2_000), 1);
        assert_eq!(more(&k).len(), 2);
        assert!(!due(&k, 2_000 + EVERY_MS - 1));
        assert!(due(&k, 2_000 + EVERY_MS));
        assert!(due(&k, 1_000), "the clock went back");
        // a broken list, or none, keeps the last one
        assert_eq!(checked(&mut k, Some(b"not a list"), 3_000), 0);
        assert_eq!(checked(&mut k, None, 3_000), 0);
        assert_eq!(more(&k).len(), 2);
        assert_eq!(hints(&more(&k)), vec!["telco:", "telco missed"]);
    }

    #[test]
    fn a_wording_starting_with_a_blank_is_known_by_the_words_after_it() {
        let m = More {
            kind: Kind::Voicemail,
            words: "{caller} rang you, no message{rest}".into(),
        };
        assert_eq!(hints(&[m]), vec!["rang you, no message"]);
    }
}
