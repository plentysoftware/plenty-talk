//! Gift ideas (T25, 0.25.6, on): ideas for a person, kept on this phone only, never shared or synced to the person.
//! Tick one when it's given (with the occasion: "Birthday 2026"). The week-before birthday reminder names the first
//! idea not given yet.

use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::lists::{Item, ListPage};
use crate::{fill, w};

/// Gift ideas on the card (on).
pub const ON: &str = "talk_gift_ideas";
/// Where they're kept: "<contact>|<id>" → { text, added, given? }.
pub const FILE: &str = "talk_gift_ideas_saved";
/// The list page's kind.
pub const KIND: &str = "gift_ideas";
/// The most ideas for one person.
pub const MOST: usize = 50;

/// One idea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idea {
    /// Its id (the part after the contact).
    pub id: String,
    /// The idea.
    pub text: String,
    /// When it was added (ms).
    pub added: i64,
    /// The occasion it was given for ("Birthday 2026"), once ticked.
    pub given: Option<String>,
}

fn raw(k: &Kept) -> Map<String, Value> {
    k.files.get(FILE).cloned().unwrap_or_default()
}

/// A person's ideas, not given first, each in the order added.
pub fn of(k: &Kept, contact: &str) -> Vec<Idea> {
    let start = format!("{contact}|");
    let mut v: Vec<Idea> = raw(k)
        .iter()
        .filter_map(|(key, v)| {
            let id = key.strip_prefix(&start)?;
            if v.get("gone").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            Some(Idea {
                id: id.to_string(),
                text: v.get("text")?.as_str()?.to_string(),
                added: v.get("added").and_then(Value::as_i64).unwrap_or(0),
                given: v.get("given").and_then(Value::as_str).map(str::to_string),
            })
        })
        .collect();
    v.sort_by_key(|i| (i.given.is_some(), i.added, i.id.clone()));
    v
}

/// The first idea not given yet, for the birthday reminder.
pub fn first_idea(k: &Kept, contact: &str) -> Option<String> {
    if !k.on(ON) {
        return None;
    }
    of(k, contact)
        .into_iter()
        .find(|i| i.given.is_none())
        .map(|i| i.text)
}

/// Adds an idea: false when it's empty or the list is full.
pub fn add(k: &mut Kept, contact: &str, text: &str, now: i64) -> bool {
    let t = text.trim();
    if t.is_empty() || contact.is_empty() || of(k, contact).len() >= MOST {
        return false;
    }
    let t: String = t.chars().take(200).collect();
    k.set(
        FILE,
        &format!("{contact}|i{now}"),
        json!({ "text": t, "added": now }),
    )
}

/// Ticks an idea as given for `occasion`, or unticks it (`None`).
pub fn given(k: &mut Kept, contact: &str, id: &str, occasion: Option<&str>) -> bool {
    let key = format!("{contact}|{id}");
    let Some(mut v) = raw(k).get(&key).cloned() else {
        return false;
    };
    let Some(m) = v.as_object_mut() else {
        return false;
    };
    match occasion {
        Some(o) => m.insert("given".into(), json!(o)),
        None => m.remove("given"),
    };
    k.set(FILE, &key, v)
}

/// Takes an idea away.
pub fn remove(k: &mut Kept, contact: &str, id: &str, now: i64) -> bool {
    let key = format!("{contact}|{id}");
    raw(k).contains_key(&key) && k.set(FILE, &key, json!({ "gone": true, "changed": now }))
}

/// The occasion an idea given today is for: "Birthday 2026" in the birthday's month or the month before, else
/// "Given 2026".
pub fn occasion(birthday_month: Option<u32>, year: i32, month: u32) -> String {
    let near = birthday_month.is_some_and(|b| b == month || b == month % 12 + 1);
    fill(
        if near {
            "talk_gift_for_birthday"
        } else {
            "talk_gift_given_in"
        },
        &[&year.to_string()],
    )
}

/// The page for one person (`when`: an added time in words).
pub fn page(k: &Kept, contact: &str, name: &str, when: &dyn Fn(i64) -> String) -> ListPage {
    let mut last: Option<bool> = None;
    ListPage {
        kind: KIND.into(),
        title: fill("talk_gifts_title", &[name]),
        header: w("talk_gifts_line"),
        add_hint: w("talk_gift_hint"),
        add_label: w("talk_add"),
        empty: w("talk_gifts_none"),
        items: of(k, contact)
            .into_iter()
            .map(|i| {
                let tick = if i.given.is_some() {
                    (w("talk_gift_not_given"), format!("gift_untick:{}", i.id))
                } else {
                    (w("talk_gift_tick"), format!("gift_tick:{}", i.id))
                };
                Item {
                    title: i.text.clone(),
                    line: match &i.given {
                        Some(o) => fill("talk_gift_given_line", &[o]),
                        None => fill("talk_gift_added", &[&when(i.added)]),
                    },
                    // a heading over the first of Ideas and of Given
                    head: if last.replace(i.given.is_some()) == Some(i.given.is_some()) {
                        String::new()
                    } else {
                        w(if i.given.is_some() {
                            "talk_gifts_given"
                        } else {
                            "talk_gifts_ideas"
                        })
                    },
                    actions: vec![tick, (w("talk_delete"), format!("gift_remove:{}", i.id))],
                    danger_last: true,
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn ideas_are_kept_ticked_and_named_in_the_reminder() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(add(&mut k, "ava", "Lemon tree", 1));
        assert!(add(&mut k, "ava", "Gardening gloves", 2));
        assert!(!add(&mut k, "ava", "  ", 3));
        assert_eq!(first_idea(&k, "ava").as_deref(), Some("Lemon tree"));
        assert!(given(&mut k, "ava", "i1", Some("Birthday 2026")));
        assert_eq!(first_idea(&k, "ava").as_deref(), Some("Gardening gloves"));
        let all = of(&k, "ava");
        assert_eq!(
            all[1].given.as_deref(),
            Some("Birthday 2026"),
            "given ones last"
        );
        assert!(of(&k, "leo").is_empty());
        assert_eq!(occasion(Some(8), 2026, 7), "Birthday 2026");
        assert_eq!(occasion(Some(8), 2026, 3), "Given 2026");
        assert!(remove(&mut k, "ava", "i2", 4));
        assert_eq!(first_idea(&k, "ava"), None);
        assert_eq!(page(&k, "ava", "Ava", &|_| String::new()).items.len(), 1);
    }
}
