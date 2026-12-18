//! Texts' extras as 0.20.4 keeps them in `plenty_message_extras` (`MessageExtras.kt`):
//!
//! - `muted`: a JSON object, conversation (thread id) → muted until (ms; `Long.MAX_VALUE` for until unmuted);
//! - `sounds`: a JSON object, `p:<last nine digits>` or `g:<group name>` → `{"label", "uri"}` (`uri` "" is silent);
//! - `quick_replies`: a JSON list of words (empty: the app's five defaults);
//! - `temporarily_pending_code_deletes` (and the older `pending_code_deletes`): a JSON list of `{"id", "at"}`, texts
//!   with a one-time code to tidy away after a day;
//! - `copy_codes`, `delete_codes`, `mms_carrier_max`: switches.
//!
//! `muted`, `sounds` and the pending deletes are this phone's own.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

/// Muted until unmuted.
pub const FOREVER: i64 = i64::MAX;
/// How long a code is kept before it's tidied away (a day).
pub const CODE_KEEP_MS: i64 = 24 * 60 * 60 * 1000;

/// Muted conversations: thread → until (ms). Ones already over are left out.
pub fn muted(json_text: &str, now: i64) -> BTreeMap<i64, i64> {
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(json_text) else {
        return BTreeMap::new();
    };
    o.iter()
        .filter_map(|(k, v)| {
            let thread = k.parse::<i64>().ok()?;
            let until = v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))?;
            (until > now).then_some((thread, until))
        })
        .collect()
}

/// Mutes (until a time, or [`FOREVER`]) or unmutes (`until` 0) a conversation; ones already over are dropped.
pub fn set_muted(json_text: &str, thread: i64, until: i64, now: i64) -> String {
    let mut all = muted(json_text, now);
    if until > now {
        all.insert(thread, until);
    } else {
        all.remove(&thread);
    }
    let m: Map<String, Value> = all
        .into_iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    Value::Object(m).to_string()
}

/// A sound for a person or a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    /// `p:<digits>` or `g:<name>`.
    pub key: String,
    /// What it's called.
    pub label: String,
    /// The sound's address; `None` is silent.
    pub uri: Option<String>,
}

/// The sounds, groups first, then by label (`MessageExtras.sounds`).
pub fn sounds(json_text: &str) -> Vec<Sound> {
    let Ok(Value::Object(o)) = serde_json::from_str::<Value>(json_text) else {
        return Vec::new();
    };
    let mut out: Vec<Sound> = o
        .iter()
        .filter_map(|(k, v)| {
            let v = v.as_object()?;
            let label = v
                .get("label")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| k.chars().skip(2).collect());
            let uri = v
                .get("uri")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Some(Sound {
                key: k.clone(),
                label,
                uri,
            })
        })
        .collect();
    out.sort_by_key(|s| (!s.key.starts_with("g:"), s.label.to_lowercase()));
    out
}

/// Sets (`Some(uri)`, "" for silent) or removes (`None`) a sound.
pub fn set_sound(json_text: &str, key: &str, label: &str, uri: Option<&str>) -> String {
    let mut o = match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(o)) => o,
        _ => Map::new(),
    };
    match uri {
        None => {
            o.remove(key);
        }
        Some(u) => {
            o.insert(key.to_string(), json!({ "label": label, "uri": u }));
        }
    }
    Value::Object(o).to_string()
}

/// A person's sound key (`MessageExtras.personKey`): `p:` and the number's digits and `+`, the last nine.
pub fn person_key(number: &str) -> String {
    let kept: Vec<char> = number
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    let skip = kept.len().saturating_sub(9);
    format!("p:{}", kept.into_iter().skip(skip).collect::<String>())
}

/// A group's sound key (`MessageExtras.groupKey`).
pub fn group_key(name: &str) -> String {
    format!("g:{}", name.trim())
}

/// The sound for a text from `number` (`MessageExtras.soundFor`): the person's own, else the first of the contact
/// groups they're in (`groups`, by name) that has one, else `None` (the usual sound).
pub fn sound_for(json_text: &str, number: &str, groups: &[String]) -> Option<Sound> {
    let all = sounds(json_text);
    let me = person_key(number);
    if let Some(s) = all.iter().find(|s| s.key == me) {
        return Some(s.clone());
    }
    all.into_iter().find(|s| {
        s.key
            .strip_prefix("g:")
            .is_some_and(|g| groups.iter().any(|n| n.trim() == g))
    })
}

/// A notification channel's id for a sound (0.20.4 made one channel per sound: Android keeps a channel's sound as
/// first made, so a new sound is a new channel).
pub fn sound_channel(sound: &Sound) -> String {
    let uri = sound.uri.as_deref().unwrap_or("");
    let mut h: u32 = 0;
    for b in uri.bytes() {
        h = h.wrapping_mul(31).wrapping_add(u32::from(b));
    }
    format!("plenty_sound_{h:08x}")
}

/// The quick replies: the kept list, or `None` for the app's five defaults (an empty or unreadable list).
pub fn quick_replies(json_text: &str) -> Option<Vec<String>> {
    let Ok(Value::Array(a)) = serde_json::from_str::<Value>(json_text) else {
        return None;
    };
    let list: Vec<String> = a
        .iter()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    (!list.is_empty()).then_some(list)
}

/// 0.20.4's five quick replies, offered until the person changes the list (`plenty_default_quick_replies`).
pub const DEFAULT_REPLIES: [&str; 5] = [
    "On my way",
    "Running late, be there soon",
    "Can't talk now, I'll call you back",
    "Sounds good",
    "Thanks!",
];

/// The person's quick replies, as 0.20.4 read them: the five defaults while nothing is kept (`None`), else the list
/// kept (an emptied list stays empty).
pub fn replies(kept: Option<&str>) -> Vec<String> {
    match kept {
        None => DEFAULT_REPLIES.iter().map(|s| (*s).to_string()).collect(),
        Some(t) => quick_replies(t).unwrap_or_default(),
    }
}

/// A text waiting to be tidied away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    /// The text's id in the SMS store.
    pub id: i64,
    /// When it goes (ms).
    pub at: i64,
}

/// The codes waiting to be tidied away, from both the current and the older key.
pub fn pending(current: Option<&str>, older: Option<&str>) -> Vec<Pending> {
    let mut out: Vec<Pending> = Vec::new();
    for text in [current, older].into_iter().flatten() {
        let Ok(Value::Array(a)) = serde_json::from_str::<Value>(text) else {
            continue;
        };
        for o in a {
            let id = o.get("id").and_then(Value::as_i64);
            let at = o.get("at").and_then(Value::as_i64);
            if let (Some(id), Some(at)) = (id, at) {
                if !out.iter().any(|p| p.id == id) {
                    out.push(Pending { id, at });
                }
            }
        }
    }
    out
}

/// Splits the waiting codes into (due now, still waiting).
pub fn due(list: &[Pending], now: i64) -> (Vec<i64>, Vec<Pending>) {
    let mut due = Vec::new();
    let mut keep = Vec::new();
    for p in list {
        if p.at <= now {
            due.push(p.id);
        } else {
            keep.push(*p);
        }
    }
    (due, keep)
}

/// The waiting list as kept.
pub fn pending_json(list: &[Pending]) -> String {
    Value::Array(
        list.iter()
            .map(|p| json!({ "id": p.id, "at": p.at }))
            .collect(),
    )
    .to_string()
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn muting() {
        let kept = r#"{"12":9223372036854775807,"13":500,"x":5}"#;
        let m = muted(kept, 1000);
        assert_eq!(m.get(&12), Some(&FOREVER));
        assert!(!m.contains_key(&13));
        let s = set_muted(kept, 14, 5000, 1000);
        assert_eq!(s, r#"{"12":9223372036854775807,"14":5000}"#);
        let s = set_muted(&s, 12, 0, 1000);
        assert_eq!(s, r#"{"14":5000}"#);
        assert!(muted("junk", 0).is_empty());
    }

    #[test]
    fn the_sound_for_a_text() {
        let j = set_sound(
            "{}",
            &person_key("0400 111 222"),
            "Jess",
            Some("content://jess"),
        );
        let j = set_sound(&j, &group_key("Family"), "Family", Some("content://family"));
        let s = sound_for(&j, "+61400111222", &[]).unwrap();
        assert_eq!(s.uri.as_deref(), Some("content://jess"));
        let s = sound_for(&j, "0400 999 888", &["Family ".into()]).unwrap();
        assert_eq!(s.label, "Family");
        assert!(sound_for(&j, "0400 999 888", &["Work".into()]).is_none());
        assert_ne!(
            sound_channel(&s),
            sound_channel(&sound_for(&j, "0400111222", &[]).unwrap())
        );
    }

    #[test]
    fn sounds_for_people_and_groups() {
        let kept = r#"{"p:400111222":{"label":"Sam","uri":"content://a"},"g:Family":{"label":"Family","uri":""},"p:1":{"uri":"x"}}"#;
        let s = sounds(kept);
        assert_eq!(s[0].key, "g:Family");
        assert_eq!(s[0].uri, None);
        assert_eq!(s[1].label, "1");
        assert_eq!(s[2].uri.as_deref(), Some("content://a"));
        let back = set_sound(kept, "g:Family", "Family", None);
        assert!(!back.contains("g:Family"));
        assert_eq!(person_key("+61 400 111 222"), "p:400111222");
        assert_eq!(person_key("0400 111 222"), "p:400111222");
        assert_eq!(person_key("123"), "p:123");
        assert_eq!(group_key(" Family "), "g:Family");
    }

    #[test]
    fn quick_replies_and_codes() {
        assert_eq!(quick_replies("[]"), None);
        assert_eq!(
            quick_replies(r#"["On my way", " ", "Call you soon"]"#),
            Some(vec!["On my way".to_string(), "Call you soon".to_string()])
        );
        assert_eq!(replies(None).len(), 5);
        assert_eq!(replies(None)[0], "On my way");
        assert!(replies(Some("[]")).is_empty());
        assert_eq!(replies(Some(r#"["Yes"]"#)), vec!["Yes".to_string()]);
        let p = pending(
            Some(r#"[{"id":1,"at":100},{"id":2,"at":900}]"#),
            Some(r#"[{"id":1,"at":5},{"id":3,"at":50}]"#),
        );
        assert_eq!(p.len(), 3);
        let (now, later) = due(&p, 500);
        assert_eq!(now, vec![1, 3]);
        assert_eq!(pending_json(&later), r#"[{"id":2,"at":900}]"#);
    }
}
