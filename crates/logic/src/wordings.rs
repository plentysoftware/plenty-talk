//! The carrier's voicemail and missed-call wordings that aren't built into `talk::notices` (0.25.1, TALK-06): the
//! list shipped inside the app (`data/voicemail-wordings.json` in Talk's repository, updated with each release, so a
//! new wording is one line of data), and the ones taught on this phone with a text's "This is a voicemail notice",
//! kept in the local file `voicemail-wordings` (`taught`), never synced. Nothing is fetched: Plenty apps go online
//! only to the person's own server, or for something they tapped.

use serde_json::{json, Value};
use talk::notices::{self, Kind, More, WORDINGS};

use crate::kept::Kept;

/// The kept file.
pub const FILE: &str = "voicemail-wordings";
/// The list shipped inside the app.
const SHIPPED: &str = include_str!("../../../data/voicemail-wordings.json");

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

/// The shipped list's wordings that aren't built in already.
pub fn shipped() -> Vec<More> {
    let doc: Value = serde_json::from_str(SHIPPED).unwrap_or_default();
    let mut all = notices::from_list(&doc);
    all.retain(|m| !WORDINGS.iter().any(|w| w.words == m.words));
    all
}

/// Every wording that isn't built in: the taught ones first, then the shipped list's.
pub fn more(k: &Kept) -> Vec<More> {
    let mut all = kept_list(k, "taught");
    all.extend(shipped());
    all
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
    fn taught_wordings_are_kept_and_read() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(more(&k), shipped());
        let body = "Telco: 0491 570 006 rang and left a message. Dial 101.";
        assert!(teach(&mut k, body));
        assert!(teach(&mut k, body), "taught twice is kept once");
        assert!(!teach(&mut k, "Hi"));
        assert_eq!(more(&k).len(), shipped().len() + 1);
        let n = notices::read_with(body, &more(&k)).unwrap();
        assert_eq!(n.caller, "0491 570 006");
        assert_eq!(hints(&more(&k)).first().map(String::as_str), Some("telco:"));
    }

    #[test]
    fn the_shipped_list_reads_and_adds_nothing_built_in_twice() {
        let doc: Value = serde_json::from_str(SHIPPED).unwrap();
        assert!(!notices::from_list(&doc).is_empty());
        for m in shipped() {
            let built_in = WORDINGS.iter().any(|w| w.words == m.words);
            assert!(!built_in, "{}", m.words);
        }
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
