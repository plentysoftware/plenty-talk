//! What's new (0.25.2; Plenty Core 0.35.0's `whats_new`, the Standard 5.0.1 §8.13): the notes Talk carries
//! (`whats-new.json`, every version's changes in plain words) and what to show at the start. Core keeps the
//! bookkeeping; the version last seen is this phone's own, under [`SEEN_KEY`].

use plenty_ui::whats_new::{self, Show, Version};
use talk::settings::MAIN;

use crate::kept::Kept;

/// Talk's notes, newest first.
pub const NOTES: &str = include_str!("../whats-new.json");

/// Where the version last seen is kept (Core's key).
pub const SEEN_KEY: &str = whats_new::SEEN_KEY;

/// The notes, read.
pub fn notes() -> Vec<Version> {
    whats_new::parse(NOTES)
}

/// What to do at the start for this version ([`crate::VERSION`]).
pub fn at_start(k: &Kept) -> Show {
    whats_new::show(&notes(), &k.text(SEEN_KEY), crate::VERSION)
}

/// Keeps `version` as the one last seen.
pub fn seen(k: &mut Kept, version: &str) {
    k.set(MAIN, SEEN_KEY, serde_json::json!(version));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn every_release_says_whats_new_with_core_icons() {
        let notes = notes();
        // a release without its notes fails here: write them in whats-new.json
        assert!(
            whats_new::this_version(&notes, crate::VERSION).is_some(),
            "whats-new.json has no entry for {}",
            crate::VERSION
        );
        let icons: Vec<&str> = plenty_ui::icons::names().collect();
        for v in &notes {
            assert!(!v.items.is_empty(), "{} has no changes", v.version);
            for i in &v.items {
                assert!(icons.contains(&i.icon.as_str()), "no icon {}", i.icon);
                assert!(!i.line.ends_with('.'), "no full stop: {}", i.line);
            }
        }
    }

    #[test]
    fn shown_once_after_an_update_never_on_a_new_install() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        // a new install: nothing, this version kept as seen
        assert!(matches!(at_start(&k), Show::Nothing { .. }));
        seen(&mut k, "0.24.9");
        assert!(matches!(at_start(&k), Show::After { .. }));
        seen(&mut k, crate::VERSION);
        assert_eq!(at_start(&k), Show::Seen);
    }
}
