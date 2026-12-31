//! Block by prefix and country (T28, 0.25.6): nothing blocked until the person adds a rule. Each rule is the start
//! of a number ("1900" matches 1900… and +61 1900…; "+882" only numbers from that code), for calls, texts or both,
//! blocked or silenced (a silenced call rings silently and stays in Recents). Calls from other countries: allow
//! all (the default), silence or block. Contacts always get through, and an emergency number is never matched, nor
//! can a rule be the start of one (TALK-08).

use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::lists::{Item, ListPage, MenuRow};
use crate::{fill, w};

/// Where the rules are kept (by id; a removed one stays as gone, so another copy never brings it back).
pub const FILE: &str = "talk_block_rules";
/// Calls from other countries: "allow" (the default), "silence" or "block".
pub const COUNTRIES: &str = "talk_block_countries";
/// The list page's kind.
pub const KIND: &str = "block_rules";
/// The most rules kept.
pub const MOST: usize = 100;

/// What a rule does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Never rings (still in Recents, marked Blocked); a text is dropped.
    Block,
    /// Rings silently; a text comes in without a notice.
    Silence,
}

/// One rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Its id.
    pub id: String,
    /// The start of a number: digits, with a `+` for an international code.
    pub starts: String,
    /// For calls.
    pub calls: bool,
    /// For texts.
    pub texts: bool,
    /// Silence instead of block.
    pub silence: bool,
}

impl Rule {
    fn from_value(id: &str, v: &Value) -> Option<Rule> {
        if v.get("gone").and_then(Value::as_bool) == Some(true) {
            return None;
        }
        Some(Rule {
            id: id.to_string(),
            starts: v.get("starts")?.as_str()?.to_string(),
            calls: v.get("calls").and_then(Value::as_bool).unwrap_or(true),
            texts: v.get("texts").and_then(Value::as_bool).unwrap_or(true),
            silence: v.get("silence").and_then(Value::as_bool).unwrap_or(false),
        })
    }

    fn to_value(&self) -> Value {
        json!({ "starts": self.starts, "calls": self.calls, "texts": self.texts, "silence": self.silence })
    }

    /// Whether `number` starts with this rule's start (`country_code`: the SIM's, "61").
    pub fn matches(&self, number: &str, country_code: &str) -> bool {
        let start: String = self.starts.chars().filter(char::is_ascii_digit).collect();
        if start.is_empty() {
            return false;
        }
        let full = talk::scam::full(number, country_code);
        if self.starts.starts_with('+') {
            return full.is_some_and(|f| f.trim_start_matches('+').starts_with(&start));
        }
        let typed: String = number.chars().filter(char::is_ascii_digit).collect();
        let national = full
            .as_deref()
            .and_then(|f| f.strip_prefix(&format!("+{country_code}")))
            .map(str::to_string);
        (!number.trim().starts_with('+') && typed.starts_with(&start))
            || national
                .as_deref()
                .is_some_and(|n| n.starts_with(&start) || format!("0{n}").starts_with(&start))
    }
}

/// A start of a number as typed, made plain ("1900", "+882"); `Err` with the words key when it can't be a rule:
/// too short or long, not a number, or the start of an emergency number.
pub fn clean(typed: &str) -> Result<String, &'static str> {
    let t: String = typed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    let (plus, digits) = match t.strip_prefix('+') {
        Some(d) => (true, d),
        None => (false, t.as_str()),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err("talk_rule_not_number");
    }
    if !(2..=15).contains(&digits.len()) {
        return Err("talk_rule_length");
    }
    if !plus
        && crate::emergency::NUMBERS
            .iter()
            .any(|e| e.starts_with(digits) || digits.starts_with(e))
    {
        return Err("talk_rule_emergency");
    }
    Ok(if plus {
        format!("+{digits}")
    } else {
        digits.to_string()
    })
}

fn raw(k: &Kept) -> Map<String, Value> {
    k.files.get(FILE).cloned().unwrap_or_default()
}

/// Every rule, in the order added.
pub fn all(k: &Kept) -> Vec<Rule> {
    let mut v: Vec<(i64, Rule)> = raw(k)
        .iter()
        .filter_map(|(id, v)| {
            let at = v.get("added").and_then(Value::as_i64).unwrap_or(0);
            Rule::from_value(id, v).map(|r| (at, r))
        })
        .collect();
    v.sort_by_key(|(at, r)| (*at, r.id.clone()));
    v.into_iter().map(|(_, r)| r).collect()
}

/// Adds a rule for calls and texts, blocked: its id, or the words key saying why not.
pub fn add(k: &mut Kept, typed: &str, now: i64) -> Result<String, &'static str> {
    let starts = clean(typed)?;
    let rules = all(k);
    if let Some(r) = rules.iter().find(|r| r.starts == starts) {
        return Ok(r.id.clone());
    }
    if rules.len() >= MOST {
        return Err("talk_rule_full");
    }
    let id = format!("r{now}");
    let r = Rule {
        id: id.clone(),
        starts,
        calls: true,
        texts: true,
        silence: false,
    };
    let mut v = r.to_value();
    if let Some(m) = v.as_object_mut() {
        m.insert("added".into(), json!(now));
    }
    k.set(FILE, &id, v);
    Ok(id)
}

/// Changes a rule (`what`: "silence", "block", "calls", "texts", "both").
pub fn change(k: &mut Kept, id: &str, what: &str) -> bool {
    let Some(mut r) = all(k).into_iter().find(|r| r.id == id) else {
        return false;
    };
    match what {
        "silence" => r.silence = true,
        "block" => r.silence = false,
        "calls" => (r.calls, r.texts) = (true, false),
        "texts" => (r.calls, r.texts) = (false, true),
        "both" => (r.calls, r.texts) = (true, true),
        _ => return false,
    }
    let added = raw(k).get(id).and_then(|v| v.get("added").cloned());
    let mut v = r.to_value();
    if let (Some(m), Some(a)) = (v.as_object_mut(), added) {
        m.insert("added".into(), a);
    }
    k.set(FILE, id, v)
}

/// Takes a rule away.
pub fn remove(k: &mut Kept, id: &str, now: i64) -> bool {
    if !raw(k).contains_key(id) {
        return false;
    }
    k.set(FILE, id, json!({ "gone": true, "changed": now }))
}

/// What happens to a call from `number`, if a rule or the countries choice says: never for a contact or an
/// emergency number.
pub fn for_call(k: &Kept, number: &str, country_code: &str, known: bool) -> Option<Act> {
    if known || crate::emergency::is_emergency(number, &[]) || talk::numbers::hidden(number) {
        return None;
    }
    let by_rule = all(k)
        .into_iter()
        .filter(|r| r.calls && r.matches(number, country_code))
        .map(|r| if r.silence { Act::Silence } else { Act::Block })
        .min_by_key(|a| *a != Act::Block);
    if by_rule.is_some() {
        return by_rule;
    }
    if crate::answers::international(number, country_code) {
        return match k.text(COUNTRIES).as_str() {
            "block" => Some(Act::Block),
            "silence" => Some(Act::Silence),
            _ => None,
        };
    }
    None
}

/// What happens to a text from `number`, if a rule says (the countries choice is for calls).
pub fn for_text(k: &Kept, number: &str, country_code: &str, known: bool) -> Option<Act> {
    if known || crate::emergency::is_emergency(number, &[]) {
        return None;
    }
    all(k)
        .into_iter()
        .filter(|r| r.texts && r.matches(number, country_code))
        .map(|r| if r.silence { Act::Silence } else { Act::Block })
        .min_by_key(|a| *a != Act::Block)
}

/// A rule in words: "Calls and texts · blocked".
fn line(r: &Rule) -> String {
    let what = match (r.calls, r.texts) {
        (true, true) => w("talk_rule_both"),
        (true, false) => w("talk_rule_calls"),
        _ => w("talk_rule_texts"),
    };
    let act = w(if r.silence {
        "talk_rule_silenced"
    } else {
        "talk_rule_blocked"
    });
    format!("{what} · {act}")
}

/// The page: the rules, each with its changes and Remove; the countries choice in ⋮; the field adds a rule.
pub fn page(k: &Kept, texting: bool) -> ListPage {
    let countries = match k.text(COUNTRIES).as_str() {
        "block" => w("talk_countries_block"),
        "silence" => w("talk_countries_silence"),
        _ => w("talk_countries_allow"),
    };
    let items = all(k)
        .into_iter()
        .map(|r| {
            let mut actions = vec![if r.silence {
                (w("talk_rule_to_block"), format!("rule_set:{}|block", r.id))
            } else {
                (
                    w("talk_rule_to_silence"),
                    format!("rule_set:{}|silence", r.id),
                )
            }];
            if texting {
                for (what, key) in [
                    ("both", "talk_rule_both"),
                    ("calls", "talk_rule_calls"),
                    ("texts", "talk_rule_texts"),
                ] {
                    let now = match what {
                        "both" => r.calls && r.texts,
                        "calls" => r.calls && !r.texts,
                        _ => r.texts && !r.calls,
                    };
                    if !now {
                        actions.push((w(key), format!("rule_set:{}|{what}", r.id)));
                    }
                }
            }
            actions.push((w("talk_remove"), format!("rule_remove:{}", r.id)));
            Item {
                title: format!("{}…", r.starts),
                line: if texting {
                    line(&r)
                } else {
                    w(if r.silence {
                        "talk_rule_silenced"
                    } else {
                        "talk_rule_blocked"
                    })
                },
                actions,
                danger_last: true,
                ..Item::default()
            }
        })
        .collect();
    ListPage {
        kind: KIND.into(),
        title: w("talk_block_rules"),
        header: fill("talk_block_rules_line", &[&countries]),
        add_hint: w("talk_rule_hint"),
        add_label: w("talk_block"),
        empty: w("talk_block_rules_none"),
        items,
        menu: ["allow", "silence", "block"]
            .iter()
            .map(|c| MenuRow {
                title: w(&format!("talk_countries_{c}")),
                act: format!("rule_countries:{c}"),
                danger: false,
            })
            .collect(),
        ..ListPage::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_blocked_until_a_rule_and_contacts_and_000_always_ring() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(for_call(&k, "1900 123 456", "61", false), None);
        let id = add(&mut k, "1900", 1).unwrap();
        assert_eq!(for_call(&k, "1900 123 456", "61", false), Some(Act::Block));
        assert_eq!(
            for_call(&k, "+61 1900 123 456", "61", false),
            Some(Act::Block)
        );
        assert_eq!(
            for_call(&k, "1900 123 456", "61", true),
            None,
            "contacts get through"
        );
        assert_eq!(for_call(&k, "0491 570 110", "61", false), None);
        assert!(change(&mut k, &id, "silence"));
        assert_eq!(
            for_call(&k, "1900 123 456", "61", false),
            Some(Act::Silence)
        );
        assert!(change(&mut k, &id, "calls"));
        assert_eq!(for_text(&k, "1900 123 456", "61", false), None);
        assert_eq!(add(&mut k, "+882", 2).map(|_| ()), Ok(()));
        assert_eq!(
            for_call(&k, "+882 1234 5678", "61", false),
            Some(Act::Block)
        );
        assert_eq!(
            for_call(&k, "8821 2345", "61", false),
            None,
            "a + rule is for that country code"
        );
        assert_eq!(clean("00"), Err("talk_rule_emergency"));
        assert_eq!(clean("11"), Err("talk_rule_emergency"));
        assert_eq!(clean("1"), Err("talk_rule_length"));
        assert_eq!(clean("19a"), Err("talk_rule_not_number"));
        assert_eq!(for_call(&k, "000", "61", false), None);
        // other countries: allowed until chosen
        assert_eq!(for_call(&k, "+44 7700 900123", "61", false), None);
        assert!(k.set(talk::settings::MAIN, COUNTRIES, json!("silence")));
        assert_eq!(
            for_call(&k, "+44 7700 900123", "61", false),
            Some(Act::Silence)
        );
        assert!(remove(&mut k, &id, 3));
        assert_eq!(all(&k).len(), 1);
        assert_eq!(page(&k, true).items.len(), 1);
    }
}
