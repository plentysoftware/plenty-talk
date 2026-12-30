//! A look for each person (N1, approved off by default; Plenty Core 0.35.1's `person_look`): chosen on a contact's
//! card, under "Their look": their bubbles' colour (their contact colour unless chosen), yours (the app's unless
//! chosen), a soft glow of their colour behind their conversation and card, and the icons' colour. It's used only in
//! that person's messages, card and call screen; the app's own colours stay everywhere else. Kept on this phone with
//! the person's contact (by its lookup key), in the encrypted store.

use plenty_ui::person_look::{PersonLook, COLOURS};
use serde_json::Value;

use crate::kept::Kept;
use crate::w;

/// The file the looks are kept in.
pub const FILE: &str = "talk_looks";

/// Which colour of a look: their bubbles, yours, the icons.
pub const PARTS: [&str; 3] = ["theirs", "mine", "icon"];

/// A person's look (off when none was chosen).
pub fn of(k: &Kept, lookup: &str) -> PersonLook {
    if lookup.is_empty() {
        return PersonLook::default();
    }
    k.get(FILE, lookup)
        .map(|v| PersonLook::from_json(&v))
        .unwrap_or_default()
}

/// Keeps a person's look (back to none when it's the default).
pub fn set(k: &mut Kept, lookup: &str, look: &PersonLook) {
    if lookup.is_empty() {
        return;
    }
    let v = if *look == PersonLook::default() {
        Value::Null
    } else {
        look.to_json()
    };
    k.set(FILE, lookup, v);
}

/// One of a look's colours (`part` one of [`PARTS`]).
pub fn colour(look: &PersonLook, part: &str) -> Option<u32> {
    match part {
        "theirs" => look.theirs,
        "mine" => look.mine,
        "icon" => look.icon,
        _ => None,
    }
}

/// Sets one of a look's colours (none: the usual one).
pub fn set_colour(look: &mut PersonLook, part: &str, c: Option<u32>) {
    let c = c.map(|c| c & 0xFF_FFFF);
    match part {
        "theirs" => look.theirs = c,
        "mine" => look.mine = c,
        "icon" => look.icon = c,
        _ => {}
    }
}

/// What a part shows when none is chosen: their contact colour, the app's, or their bubbles'.
pub fn usual_words(part: &str) -> String {
    w(match part {
        "mine" => "talk_look_app_colour",
        "icon" => "talk_look_same_as_theirs",
        _ => "talk_look_contact_colour",
    })
}

/// A colour's name: one of the picker's ten, else "#RRGGBB"; none is the usual one.
pub fn colour_words(c: Option<u32>, part: &str) -> String {
    match c {
        None => usual_words(part),
        Some(c) => {
            let c = c & 0xFF_FFFF;
            match COLOURS.iter().find(|(x, _)| *x == c) {
                Some((_, name)) => (*name).to_string(),
                None => format!("#{c:06X}"),
            }
        }
    }
}

/// A colour from a choice's act ("none", or six hex digits with or without '#').
pub fn parse_colour(s: &str) -> Option<u32> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// A part's title on the look's menu ("Their bubbles", "Your bubbles", "Icons").
pub fn part_title(part: &str) -> String {
    w(match part {
        "mine" => "talk_look_mine",
        "icon" => "talk_look_icon",
        _ => "talk_look_theirs",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_for_one_person_is_off_until_chosen_and_kept_with_their_contact() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(of(&k, "lk1"), PersonLook::default());
        let mut look = of(&k, "lk1");
        look.on = true;
        set_colour(&mut look, "theirs", Some(COLOURS[0].0));
        set_colour(&mut look, "mine", parse_colour("#2FBF71"));
        look.glow = true;
        set(&mut k, "lk1", &look);
        assert_eq!(of(&k, "lk1"), look);
        assert_eq!(of(&k, "someone else"), PersonLook::default());
        assert_eq!(colour_words(colour(&look, "theirs"), "theirs"), "Sky blue");
        assert_eq!(colour_words(Some(0x123456), "mine"), "#123456");
        assert_eq!(colour_words(None, "mine"), w("talk_look_app_colour"));
        assert_eq!(colour_words(None, "icon"), w("talk_look_same_as_theirs"));
        assert_eq!(parse_colour("none"), None);
        assert_eq!(parse_colour("6EC6FF"), Some(0x6EC6FF));
        assert_eq!(part_title("icon"), w("talk_look_icon"));
        // the colours chosen read on their bubbles
        let shown = look.shown(0x4C8DF6, 0x2FBF71).unwrap_or_default();
        assert!(plenty_ui::theme::contrast(shown.theirs, shown.theirs_words) >= 4.5);
        // back to the default: nothing kept
        set(&mut k, "lk1", &PersonLook::default());
        assert_eq!(of(&k, "lk1"), PersonLook::default());
    }
}
