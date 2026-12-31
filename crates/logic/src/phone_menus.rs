//! Saved phone menus (T13, 0.25.6, off by default): a business's menu keys, saved for its number. On a call to it, a
//! key on the call screen ("Press 3, 0") presses them, with tones you can hear. Nothing is pressed until it's tapped.
//! A comma waits 2 seconds.

use serde_json::{json, Map, Value};

use crate::kept::Kept;
use crate::lists::{Item, ListPage};
use crate::{fill, w};

/// The switch (off).
pub const ON: &str = "talk_phone_menus";
/// Where they're kept (by id; a removed one stays as gone).
pub const FILE: &str = "talk_phone_menus_saved";
/// The list page's kind.
pub const KIND: &str = "phone_menus";
/// A comma's wait.
pub const WAIT_MS: u64 = 2_000;
/// The most kept.
pub const MOST: usize = 50;

/// A saved menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// Its id.
    pub id: String,
    /// The number, as typed.
    pub number: String,
    /// The keys: digits, `*`, `#`, and commas for waits.
    pub keys: String,
}

/// One step: a key to press, or a wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Press this key.
    Key(char),
    /// Wait [`WAIT_MS`].
    Wait,
}

/// The keys as steps ("3, 0" → 3, wait, 0).
pub fn steps(keys: &str) -> Vec<Step> {
    keys.chars()
        .filter_map(|c| match c {
            '0'..='9' | '*' | '#' => Some(Step::Key(c)),
            ',' => Some(Step::Wait),
            _ => None,
        })
        .collect()
}

/// The keys in words: "3, wait, then 0" is "3, 0".
pub fn keys_words(keys: &str) -> String {
    let mut out = String::new();
    for s in steps(keys) {
        match s {
            Step::Key(c) => out.push(c),
            Step::Wait => out.push_str(", "),
        }
    }
    out
}

/// What's typed in the add box ("13 00 00: 3, 0", the number then the keys) made into a number and keys; `Err` with
/// the words key saying why not.
pub fn parse(typed: &str) -> Result<(String, String), &'static str> {
    let (number, keys) = typed
        .split_once(':')
        .or_else(|| typed.split_once('='))
        .ok_or("talk_menu_how")?;
    let number = number.trim();
    if talk::numbers::digits(number).len() < 3 {
        return Err("talk_menu_how");
    }
    if crate::emergency::is_emergency(number, &[]) {
        return Err("talk_menu_emergency");
    }
    let keys: String = keys.chars().filter(|c| !c.is_whitespace()).collect();
    if keys.is_empty() || keys.len() > 40 || !steps(&keys).iter().any(|s| matches!(s, Step::Key(_)))
    {
        return Err("talk_menu_keys");
    }
    if keys
        .chars()
        .any(|c| !(c.is_ascii_digit() || matches!(c, '*' | '#' | ',')))
    {
        return Err("talk_menu_keys");
    }
    Ok((number.to_string(), keys))
}

fn raw(k: &Kept) -> Map<String, Value> {
    k.files.get(FILE).cloned().unwrap_or_default()
}

/// Every saved menu, in the order added.
pub fn all(k: &Kept) -> Vec<Menu> {
    let mut v: Vec<(i64, Menu)> = raw(k)
        .iter()
        .filter(|(_, v)| v.get("gone").and_then(Value::as_bool) != Some(true))
        .filter_map(|(id, v)| {
            Some((
                v.get("added").and_then(Value::as_i64).unwrap_or(0),
                Menu {
                    id: id.clone(),
                    number: v.get("number")?.as_str()?.to_string(),
                    keys: v.get("keys")?.as_str()?.to_string(),
                },
            ))
        })
        .collect();
    v.sort_by_key(|(at, m)| (*at, m.id.clone()));
    v.into_iter().map(|(_, m)| m).collect()
}

/// Saves a menu (one for a number: a second replaces the first): its id, or the words key saying why not.
pub fn add(k: &mut Kept, typed: &str, now: i64) -> Result<String, &'static str> {
    let (number, keys) = parse(typed)?;
    let d = talk::numbers::digits(&number);
    let menus = all(k);
    let id = match menus.iter().find(|m| talk::numbers::digits(&m.number) == d) {
        Some(m) => m.id.clone(),
        None if menus.len() >= MOST => return Err("talk_menu_full"),
        None => format!("m{now}"),
    };
    k.set(
        FILE,
        &id,
        json!({ "number": number, "keys": keys, "added": now }),
    );
    Ok(id)
}

/// Takes a saved menu away.
pub fn remove(k: &mut Kept, id: &str, now: i64) -> bool {
    raw(k).contains_key(id) && k.set(FILE, id, json!({ "gone": true, "changed": now }))
}

/// The saved menu for a call to `number`, when the switch is on.
pub fn for_number(k: &Kept, number: &str) -> Option<Menu> {
    if !k.on(ON) {
        return None;
    }
    let d = talk::numbers::digits(number);
    if d.len() < 3 {
        return None;
    }
    all(k)
        .into_iter()
        .find(|m| talk::numbers::digits(&m.number) == d)
}

/// The key on the call screen: "Press 3, 0".
pub fn key_label(m: &Menu) -> String {
    fill("talk_menu_press", &[&keys_words(&m.keys)])
}

/// The page (`name_of`: a contact's name for a number).
pub fn page(k: &Kept, name_of: &dyn Fn(&str) -> Option<String>) -> ListPage {
    ListPage {
        kind: KIND.into(),
        title: w("talk_phone_menus_title"),
        header: w("talk_phone_menus_line"),
        add_hint: w("talk_menu_hint"),
        add_label: w("talk_save"),
        empty: w("talk_phone_menus_none"),
        items: all(k)
            .into_iter()
            .map(|m| Item {
                title: name_of(&m.number).unwrap_or_else(|| talk::numbers::format_au(&m.number)),
                line: format!(
                    "{} · {}",
                    talk::numbers::format_au(&m.number),
                    key_label(&m)
                ),
                actions: vec![(w("talk_delete"), format!("menu_remove:{}", m.id))],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_menus_wait_for_a_tap_and_stay_off_until_turned_on() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(
            steps("3, 0"),
            vec![Step::Key('3'), Step::Wait, Step::Key('0')]
        );
        assert_eq!(keys_words("3,,0#"), "3, , 0#");
        assert_eq!(
            parse("13 00 00: 3, 0"),
            Ok(("13 00 00".into(), "3,0".into()))
        );
        assert_eq!(parse("13 00 00"), Err("talk_menu_how"));
        assert_eq!(parse("000: 1"), Err("talk_menu_emergency"));
        assert_eq!(parse("13 00 00: abc"), Err("talk_menu_keys"));
        let id = add(&mut k, "13 00 00: 2, 1", 1).unwrap();
        assert_eq!(for_number(&k, "130000"), None, "off by default");
        assert!(k.set(talk::settings::MAIN, ON, json!(true)));
        assert_eq!(for_number(&k, "130000").map(|m| m.keys), Some("2,1".into()));
        assert_eq!(
            add(&mut k, "130000: 4", 2),
            Ok(id.clone()),
            "one for a number"
        );
        assert_eq!(all(&k).len(), 1);
        assert!(remove(&mut k, &id, 3));
        assert_eq!(for_number(&k, "130000"), None);
    }
}
