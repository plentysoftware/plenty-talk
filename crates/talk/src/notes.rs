//! Call notes, as 0.20.4 keeps them (`CallExtras.kt`): one entry per call in the settings file
//! `plenty_call_extras`, key `note_<call id>`, value a JSON object `{"at": the call's start (ms), "text": the note,
//! "changed": when it last changed (ms), "n": the call's number's last nine digits}`. An empty `text` remembers that
//! the note was taken away, so the removal travels too. Before 0.20.0 every note was in one entry, `call_notes`.
//!
//! A call's id is the phone's own, so on another phone the same call has another id. [`plan`] puts each note on
//! the call with the same time (and number, when the note knows it), only when that's certain.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{json, Map, Value};

use crate::numbers::digits;

/// The key's start.
pub const PREFIX: &str = "note_";
/// The old one-entry notes (before 0.20.0).
pub const OLD_NOTES: &str = "call_notes";
/// The old place of Silence unknown callers (moved to `plenty_silence_unknown` in `Prefs.xml`).
pub const OLD_SILENCE_UNKNOWN: &str = "silence_unknown";
/// The most notes kept (the oldest calls' notes go first).
pub const MAX_NOTES: usize = 2000;
/// The server's limit for a note, in characters.
pub const MAX_LENGTH: usize = 1000;

/// One call's note entry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    /// The call's start (ms).
    pub at: i64,
    /// The note ("" once taken away).
    pub text: String,
    /// When it last changed (ms; 0 when not known).
    pub changed: i64,
    /// The call's number's last nine digits ("" when not known).
    pub n: String,
}

impl Entry {
    /// From the entry's JSON (as `JSONObject.optLong`/`optString`: missing parts are 0 or "").
    pub fn parse(text: &str) -> Option<Entry> {
        let v: Value = serde_json::from_str(text).ok()?;
        let o = v.as_object()?;
        let long = |k: &str| {
            o.get(k)
                .and_then(|x| {
                    x.as_i64()
                        .or_else(|| x.as_f64().map(|f| f as i64))
                        .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0)
        };
        let string = |k: &str| match o.get(k) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(other) => other.to_string(),
        };
        Some(Entry {
            at: long("at"),
            text: string("text"),
            changed: long("changed"),
            n: string("n"),
        })
    }

    /// The entry's JSON, in the Kotlin's order (`at`, `text`, `changed`, then `n` when known).
    pub fn to_json(&self) -> String {
        let mut m = Map::new();
        m.insert("at".into(), json!(self.at));
        m.insert("text".into(), json!(self.text));
        m.insert("changed".into(), json!(self.changed));
        if !self.n.is_empty() {
            m.insert("n".into(), json!(self.n));
        }
        Value::Object(m).to_string()
    }
}

/// Every call's note, by call id.
pub type Notes = BTreeMap<String, Entry>;

/// The notes from the settings file's entries (`note_<id>` → JSON). Entries that aren't notes are left out.
pub fn read(entries: &BTreeMap<String, String>) -> Notes {
    let mut out = Notes::new();
    for (k, v) in entries {
        if let Some(id) = k.strip_prefix(PREFIX) {
            if let Some(e) = Entry::parse(v) {
                out.insert(id.to_string(), e);
            }
        }
    }
    // the old one-entry notes become one per call (a newer entry wins)
    if let Some(old) = entries.get(OLD_NOTES) {
        for (id, e) in migrate(old) {
            out.entry(id).or_insert(e);
        }
    }
    out
}

/// The entries to keep (`note_<id>` → JSON).
pub fn write(notes: &Notes) -> BTreeMap<String, String> {
    notes
        .iter()
        .map(|(id, e)| (format!("{PREFIX}{id}"), e.to_json()))
        .collect()
}

/// The notes in the old one entry (`{"<call id>": {"at", "text"}}`), one per call.
pub fn migrate(old: &str) -> Vec<(String, Entry)> {
    let Ok(Value::Object(all)) = serde_json::from_str::<Value>(old) else {
        return Vec::new();
    };
    all.iter()
        .filter(|(_, v)| v.is_object())
        .filter_map(|(id, v)| Entry::parse(&v.to_string()).map(|e| (id.clone(), e)))
        .collect()
}

/// The note on a call, by its id and start (so a reused id never shows someone else's note).
pub fn note(notes: &Notes, id: &str, start: i64) -> Option<String> {
    notes
        .get(id)
        .filter(|e| e.at == start && !e.text.is_empty())
        .map(|e| e.text.clone())
}

/// Whether this call ever had a note on this phone (one now, or one taken away).
pub fn has_entry(notes: &Notes, id: &str, start: i64) -> bool {
    notes.get(id).is_some_and(|e| e.at == start)
}

/// Sets, changes or takes away a call's note (`CallExtras.setNote`). Returns whether anything changed.
pub fn set(notes: &mut Notes, id: &str, start: i64, text: Option<&str>, now: i64) -> bool {
    let words: String = text.unwrap_or("").trim().chars().take(MAX_LENGTH).collect();
    let had = notes.get(id).filter(|e| e.at == start).cloned();
    if words.is_empty() && had.is_none() {
        return false;
    }
    if let Some(h) = &had {
        if h.text == words {
            return false;
        }
    }
    let n = had.map(|h| h.n).unwrap_or_default();
    notes.insert(
        id.to_string(),
        Entry {
            at: start,
            text: words,
            changed: now,
            n,
        },
    );
    trim(notes);
    true
}

/// The oldest calls' notes go once there are more than [`MAX_NOTES`].
pub fn trim(notes: &mut Notes) {
    if notes.len() <= MAX_NOTES {
        return;
    }
    let mut by_age: Vec<(i64, String)> = notes.iter().map(|(k, e)| (e.at, k.clone())).collect();
    by_age.sort();
    let extra = notes.len() - MAX_NOTES;
    for (_, k) in by_age.into_iter().take(extra) {
        notes.remove(&k);
    }
}

/// A call in the call log, as much as matching needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRef {
    /// The call log's id.
    pub id: String,
    /// The start (ms).
    pub at: i64,
    /// The number.
    pub number: String,
}

/// A note's entry: which call it was made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteRef {
    /// The entry's call id.
    pub key: String,
    /// The call's start.
    pub at: i64,
    /// The number's last nine digits ("" when not known).
    pub n: String,
}

/// What [`plan`] decided: notes to move (entry id → call id) and notes to give a number (id → digits). Ordered as
/// the Kotlin's `LinkedHashMap`s.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Entry id → the call id it belongs on.
    pub moves: Vec<(String, String)>,
    /// Call id → the number's digits.
    pub numbers: Vec<(String, String)>,
}

fn put(list: &mut Vec<(String, String)>, k: String, v: String) {
    if let Some(slot) = list.iter_mut().find(|(a, _)| *a == k) {
        slot.1 = v;
    } else {
        list.push((k, v));
    }
}

/// Which notes belong to which calls (`CallExtras.plan`, exactly). A note whose call (same id and time) is here
/// stays and learns the number; one whose call isn't here under that id moves to the one call with the same time
/// (and number, when the note knows it), only when that's certain: two possible calls, or a call that already has a
/// note, leave it where it is. Notes that match nothing wait.
pub fn plan(notes: &[NoteRef], calls: &[CallRef]) -> Plan {
    let by_id: HashMap<&str, &CallRef> = calls.iter().map(|c| (c.id.as_str(), c)).collect();
    let entry_keys: HashSet<&str> = notes.iter().map(|n| n.key.as_str()).collect();
    let mut claimed: HashSet<String> = HashSet::new();
    let mut out = Plan::default();
    for n in notes {
        let Some(call) = by_id.get(n.key.as_str()) else {
            continue;
        };
        if call.at != n.at {
            continue;
        }
        claimed.insert(call.id.clone());
        let d = digits(&call.number);
        if n.n.is_empty() && !d.is_empty() {
            put(&mut out.numbers, n.key.clone(), d);
        }
    }
    let mut by_time: HashMap<i64, Vec<&CallRef>> = HashMap::new();
    for c in calls {
        by_time.entry(c.at).or_default().push(c);
    }
    for n in notes {
        if by_id.get(n.key.as_str()).is_some_and(|c| c.at == n.at) {
            continue;
        }
        let same: Vec<&CallRef> = by_time
            .get(&n.at)
            .map(|v| {
                v.iter()
                    .copied()
                    .filter(|c| !claimed.contains(&c.id) && !entry_keys.contains(c.id.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        let fits: Vec<&CallRef> = if n.n.is_empty() {
            same
        } else {
            same.into_iter()
                .filter(|c| digits(&c.number) == n.n)
                .collect()
        };
        let [only] = fits.as_slice() else {
            continue;
        };
        if !claimed.insert(only.id.clone()) {
            continue;
        }
        put(&mut out.moves, n.key.clone(), only.id.clone());
        let d = digits(&only.number);
        if n.n.is_empty() && !d.is_empty() {
            put(&mut out.numbers, only.id.clone(), d);
        }
    }
    out
}

/// Puts the notes on their calls (`CallExtras.refresh`'s second half). A note already on the new call is never
/// replaced. Returns whether any note moved (Plenty Connect then hears about it).
pub fn refresh(notes: &mut Notes, calls: &[CallRef]) -> bool {
    let refs: Vec<NoteRef> = notes
        .iter()
        .map(|(k, e)| NoteRef {
            key: k.clone(),
            at: e.at,
            n: e.n.clone(),
        })
        .collect();
    if refs.is_empty() {
        return false;
    }
    let p = plan(&refs, calls);
    for (from, to) in &p.moves {
        if let Some(e) = notes.remove(from) {
            notes.entry(to.clone()).or_insert(e);
        }
    }
    for (id, d) in &p.numbers {
        if let Some(e) = notes.get_mut(id) {
            e.n = d.clone();
        }
    }
    !p.moves.is_empty()
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn n(key: &str, at: i64, d: &str) -> NoteRef {
        NoteRef {
            key: key.into(),
            at,
            n: d.into(),
        }
    }
    fn c(id: &str, at: i64, num: &str) -> CallRef {
        CallRef {
            id: id.into(),
            at,
            number: num.into(),
        }
    }
    fn moves(p: &Plan) -> Vec<(&str, &str)> {
        p.moves
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect()
    }

    // CallNotesMoveTest, case for case
    #[test]
    fn a_note_follows_its_call_to_another_id() {
        let p = plan(
            &[n("7", 1000, "400111222")],
            &[
                c("55", 1000, "+61 400 111 222"),
                c("56", 2000, "0400 999 999"),
            ],
        );
        assert_eq!(moves(&p), vec![("7", "55")]);
    }

    #[test]
    fn a_note_already_on_its_call_stays_and_learns_the_number() {
        let p = plan(&[n("7", 1000, "")], &[c("7", 1000, "0400 111 222")]);
        assert!(p.moves.is_empty());
        assert_eq!(p.numbers, vec![("7".to_string(), "400111222".to_string())]);
    }

    #[test]
    fn two_calls_at_the_same_time_need_the_number() {
        let calls = [c("1", 5000, "0400 111 222"), c("2", 5000, "0400 333 444")];
        assert!(plan(&[n("9", 5000, "")], &calls).moves.is_empty());
        assert_eq!(
            moves(&plan(&[n("9", 5000, "400333444")], &calls)),
            vec![("9", "2")]
        );
    }

    #[test]
    fn a_note_whose_call_isnt_here_yet_waits() {
        let p = plan(
            &[n("7", 1000, "400111222")],
            &[c("55", 3000, "0400 111 222")],
        );
        assert!(p.moves.is_empty());
    }

    #[test]
    fn a_call_that_has_a_note_is_never_given_another() {
        let p = plan(
            &[n("55", 1000, "400111222"), n("7", 1000, "400111222")],
            &[c("55", 1000, "0400 111 222")],
        );
        assert!(p.moves.is_empty());
    }

    #[test]
    fn two_notes_never_take_the_same_call() {
        let p = plan(
            &[n("7", 1000, ""), n("8", 1000, "")],
            &[c("55", 1000, "0400 111 222")],
        );
        assert_eq!(p.moves.len(), 1);
    }

    #[test]
    fn entries_read_and_write_as_the_kotlin() {
        // the JSON 0.20.4's JSONObject writes (insertion order)
        let raw = r#"{"at":1000,"text":"Ring back","changed":1500,"n":"400111222"}"#;
        let e = Entry::parse(raw).unwrap_or_default();
        assert_eq!(e.text, "Ring back");
        assert_eq!(e.to_json(), raw);
        // no number yet: no "n"
        let e = Entry {
            at: 5,
            text: String::new(),
            changed: 6,
            n: String::new(),
        };
        assert_eq!(e.to_json(), r#"{"at":5,"text":"","changed":6}"#);
        assert!(Entry::parse("not json").is_none());
    }

    #[test]
    fn old_one_entry_notes_become_one_per_call() {
        let mut entries = BTreeMap::new();
        entries.insert(
            "call_notes".to_string(),
            r#"{"7":{"at":1000,"text":"old"},"8":{"at":2000,"text":"kept"},"x":5}"#.to_string(),
        );
        entries.insert(
            "note_8".to_string(),
            r#"{"at":2000,"text":"newer","changed":9}"#.to_string(),
        );
        let notes = read(&entries);
        assert_eq!(note(&notes, "7", 1000).as_deref(), Some("old"));
        assert_eq!(note(&notes, "8", 2000).as_deref(), Some("newer"));
        assert_eq!(notes.len(), 2);
        assert!(write(&notes).contains_key("note_7"));
    }

    #[test]
    fn setting_and_taking_away() {
        let mut notes = Notes::new();
        assert!(!set(&mut notes, "1", 100, Some("  "), 5));
        assert!(set(&mut notes, "1", 100, Some(" hi "), 5));
        assert_eq!(note(&notes, "1", 100).as_deref(), Some("hi"));
        // the same words: nothing changes
        assert!(!set(&mut notes, "1", 100, Some("hi"), 6));
        // a reused id with another time never shows the old note
        assert_eq!(note(&notes, "1", 999), None);
        // taken away: an empty entry remembers
        assert!(set(&mut notes, "1", 100, None, 7));
        assert_eq!(note(&notes, "1", 100), None);
        assert!(has_entry(&notes, "1", 100));
        // the server's limit
        let long = "a".repeat(1500);
        set(&mut notes, "2", 1, Some(&long), 1);
        assert_eq!(note(&notes, "2", 1).map(|s| s.len()), Some(MAX_LENGTH));
    }

    #[test]
    fn the_oldest_go_past_the_limit() {
        let mut notes = Notes::new();
        for i in 0..(MAX_NOTES as i64 + 3) {
            notes.insert(
                i.to_string(),
                Entry {
                    at: i,
                    text: "x".into(),
                    ..Entry::default()
                },
            );
        }
        trim(&mut notes);
        assert_eq!(notes.len(), MAX_NOTES);
        assert!(!notes.contains_key("0"));
        assert!(notes.contains_key("2002"));
    }

    #[test]
    fn refresh_moves_and_never_replaces() {
        let mut notes = Notes::new();
        notes.insert(
            "7".into(),
            Entry {
                at: 1000,
                text: "moved".into(),
                n: "400111222".into(),
                ..Entry::default()
            },
        );
        assert!(refresh(&mut notes, &[c("55", 1000, "0400 111 222")]));
        assert_eq!(note(&notes, "55", 1000).as_deref(), Some("moved"));
        assert!(!notes.contains_key("7"));
        assert!(!refresh(&mut Notes::new(), &[]));
    }
}
