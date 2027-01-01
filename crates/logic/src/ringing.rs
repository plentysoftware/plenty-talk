//! While a call rings (0.25.7, on Plenty Core 0.35.3; both off by default, the redesign's pages 75 and 79):
//! - Announce who's calling (T14): "Call from Ava" read over the ringtone, on the ring's own stream (so it follows the
//!   ring's volume and silent mode), once a call, with headphones only (to start) or always. Android's own voice, on
//!   the phone.
//! - Flip to silence and pocket mode (T15): turning a ringing phone face down stops the ring (the caller keeps
//!   ringing until it goes to voicemail); in a pocket or bag the ring gets louder where the phone allows it. The
//!   sensors are listened to only while a call rings. Flip to silence pauses for 24 hours after a call to an
//!   emergency number (TALK-08), so a call back always rings.

use plenty_ui::settings::{Row, Section, Value as SettingValue};
use serde_json::json;
use talk::settings::MAIN;

use crate::kept::Kept;
use crate::{fill, w};

/// Announce who's calling (T14).
pub const ANNOUNCE: &str = "talk_announce";
/// When: [`HEADPHONES`] (to start) or [`ALWAYS`].
pub const ANNOUNCE_WHEN: &str = "talk_announce_when";
/// Only while headphones (wired or Bluetooth) are connected.
pub const HEADPHONES: &str = "headphones";
/// Out loud too.
pub const ALWAYS: &str = "always";
/// Flip to silence (T15).
pub const FLIP: &str = "talk_flip_silence";
/// Pocket mode (T15).
pub const POCKET: &str = "talk_pocket_ring";

/// The ring's routes that are headphones (Plenty Core's `CallsNow::routes`).
const HEADPHONE_ROUTES: [&str; 2] = ["bluetooth", "headset"];

/// What the phone's moves do while a call rings: (flip to silence, pocket mode), for `telecom::ringing_moves`. Flip
/// to silence waits while the emergency day lasts (`emergency_day`: a call to an emergency number in the last 24
/// hours), so nothing silences a call back.
pub fn moves(k: &Kept, emergency_day: bool) -> (bool, bool) {
    (k.on(FLIP) && !emergency_day, k.on(POCKET))
}

/// Whether a ringing call is announced now: the switch is on, and with headphones only, a headset or Bluetooth is
/// connected (`routes`). Never for a call that was silenced or blocked.
pub fn announces(k: &Kept, routes: &[String], silenced: bool) -> bool {
    if !k.on(ANNOUNCE) || silenced {
        return false;
    }
    k.text(ANNOUNCE_WHEN) == ALWAYS
        || routes
            .iter()
            .any(|r| HEADPHONE_ROUTES.contains(&r.as_str()))
}

/// What's read: "Call from Ava Nguyen"; a number that isn't a contact, or a hidden one, isn't read out.
pub fn announce_words(name: Option<&str>, hidden: bool) -> String {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) if !hidden => fill("talk_announce_from", &[n]),
        _ if hidden => w("talk_announce_hidden"),
        _ => w("talk_announce_unknown"),
    }
}

/// The Calls page's two sections: When a call comes in, and While the phone rings.
pub fn sections(k: &Kept) -> Vec<Section> {
    vec![announce_section(k), moves_section(k)]
}

/// When a call comes in: Announce who's calling, and when.
pub fn announce_section(k: &Kept) -> Section {
    let mut announce = vec![Row::Toggle {
        title: w("talk_announce"),
        info: Some(w("talk_announce_info")),
        key: ANNOUNCE,
        on: k.on(ANNOUNCE),
        summary: Some(w("talk_off_by_default")),
    }];
    if k.on(ANNOUNCE) {
        announce.push(Row::Choice {
            title: w("talk_announce_when"),
            info: None,
            key: ANNOUNCE_WHEN,
            options: vec![
                (
                    SettingValue::Text(HEADPHONES.into()),
                    w("talk_announce_headphones"),
                ),
                (SettingValue::Text(ALWAYS.into()), w("talk_announce_always")),
            ],
            chosen: SettingValue::Text(k.text(ANNOUNCE_WHEN)),
        });
    }
    Section {
        label: Some(w("talk_when_call_comes")),
        rows: announce,
    }
}

/// While the phone rings: Flip to silence and Pocket mode.
pub fn moves_section(k: &Kept) -> Section {
    let moves = vec![
        Row::Toggle {
            title: w("talk_flip_silence"),
            info: Some(w("talk_flip_silence_info")),
            key: FLIP,
            on: k.on(FLIP),
            summary: Some(w("talk_off_by_default")),
        },
        Row::Toggle {
            title: w("talk_pocket_ring"),
            info: Some(w("talk_pocket_ring_info")),
            key: POCKET,
            on: k.on(POCKET),
            summary: Some(w("talk_off_by_default")),
        },
        Row::Note {
            text: w("talk_ring_moves_note"),
        },
    ];
    Section {
        label: Some(w("talk_while_ringing")),
        rows: moves,
    }
}

/// The switches (kept in Talk's settings); true when `key` is one of them.
pub fn toggled(k: &mut Kept, key: &str, on: bool) -> bool {
    matches!(key, ANNOUNCE | FLIP | POCKET) && k.set(MAIN, key, json!(on))
}

/// Whether `key` changes what the phone's moves do (the shell is told again).
pub fn changes_moves(key: &str) -> bool {
    matches!(key, FLIP | POCKET)
}

/// When to announce, picked.
pub fn chosen(k: &mut Kept, key: &str, v: &SettingValue) -> bool {
    match (key, v) {
        (ANNOUNCE_WHEN, SettingValue::Text(t)) if t == HEADPHONES || t == ALWAYS => {
            k.set(MAIN, ANNOUNCE_WHEN, json!(t))
        }
        _ => false,
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    #[test]
    fn all_off_to_start_and_flip_waits_out_the_emergency_day() {
        let (_d, mut k) = kept();
        assert_eq!(moves(&k, false), (false, false));
        assert!(!announces(&k, &["headset".into()], false));
        assert!(toggled(&mut k, FLIP, true));
        assert!(toggled(&mut k, POCKET, true));
        assert!(!toggled(&mut k, "talk_something_else", true));
        assert_eq!(moves(&k, false), (true, true));
        assert_eq!(
            moves(&k, true),
            (false, true),
            "never silenced on the emergency day"
        );
        assert!(changes_moves(FLIP) && changes_moves(POCKET) && !changes_moves(ANNOUNCE));
        let s = sections(&k);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].rows.len(), 1, "When only shows once it's on");
    }

    #[test]
    fn announced_with_headphones_only_to_start() {
        let (_d, mut k) = kept();
        toggled(&mut k, ANNOUNCE, true);
        assert_eq!(k.text(ANNOUNCE_WHEN), HEADPHONES);
        let earpiece = vec!["earpiece".to_string(), "speaker".to_string()];
        let buds = vec!["earpiece".to_string(), "bluetooth".to_string()];
        assert!(!announces(&k, &earpiece, false));
        assert!(announces(&k, &buds, false));
        assert!(!announces(&k, &buds, true), "a silenced call stays quiet");
        assert!(chosen(
            &mut k,
            ANNOUNCE_WHEN,
            &SettingValue::Text(ALWAYS.into())
        ));
        assert!(!chosen(
            &mut k,
            ANNOUNCE_WHEN,
            &SettingValue::Text("loud".into())
        ));
        assert!(announces(&k, &earpiece, false));
        assert_eq!(sections(&k)[0].rows.len(), 2);
        assert_eq!(
            announce_words(Some("Ava Nguyen"), false),
            "Call from Ava Nguyen"
        );
        assert_eq!(
            announce_words(None, false),
            "Call from a number not in your contacts"
        );
        assert_eq!(
            announce_words(Some("Ava"), true),
            "Call from a hidden number"
        );
        assert_eq!(
            announce_words(Some(" "), false),
            "Call from a number not in your contacts"
        );
    }
}
