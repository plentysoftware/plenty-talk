//! Plenty Talk's app logic, with no screens, for Talk, Phone, Messages and Contacts: what the Slint app
//! (`crates/app`) and the shell's hooks use, testable on a computer.
//!
//! - [`words`]: the apps' own words (0.20.4's and the rewrite's), else Plenty Core's.
//! - [`rows`]: Android's own stores (contacts, the call log, texts) read and written as the engine's contacts, calls
//!   and texts, through `plenty_shell::rows`.
//! - [`kept`]: what the apps keep beside Android's stores: the settings (0.20.4's keys), call notes, texts' extras,
//!   group sharing, each contact's colour, scam reports and Not a scam.
//! - [`family_extras`]: colours and call notes handed between Talk, Phone, Messages and Contacts on one phone through
//!   Plenty Core's family store (TALK-05).
//! - [`takeover`]: 0.20.4's settings files and databases read once and moved in; the old files are only read.
//! - [`answers`]: the answers to the phone's events: a call to screen, the call notification's words, a text that
//!   arrived, the call bar.
//! - [`pages`]: Settings: the shared main page in the family order, and the apps' own pages.
//! - [`shared`]: contacts shared with you (the household's, in "Family", and groups shared with you), kept as
//!   private contacts; Plenty Core's `shared_contacts` syncs them.
//! - [`speech`]: voicemail's Turn into words, on the phone (Plenty Core's transcription, FUTO's English-74).
//! - [`sent`]: whether a text went, the line under it, and why a picture message didn't come.
//! - [`store_move`]: contacts into Plenty's encrypted store: the one-time bring-in's plan and the two choices.
//! - [`wordings`]: the carrier's voicemail wordings that aren't built in: Plenty's list online and the taught ones.
//! - [`texting`]: reactions, Reply to this, big emoji, the counter, drafts, stars, reminders, group names, the
//!   list's order and a text's details (0.25.1, the texting features check).
//! - [`emergency`]: emergency numbers are never blocked, and nothing is blocked for a day after an emergency call.
//! - [`bulk`]: thousands deleted at once in batches, with the words for how far it's got (0.24.8).
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod answers;
pub mod backups;
pub mod bin;
pub mod birthdays;
pub mod block_rules;
pub mod bring_in;
pub mod bulk;
pub mod call_later;
pub mod card_scan;
pub mod card_share;
pub mod checkin;
pub mod contact_history;
pub mod edit;
pub mod emergency;
pub mod family;
pub mod family_extras;
pub mod gifts;
pub mod kept;
pub mod lists;
pub mod looks;
pub mod my_card;
pub mod news;
pub mod ok_check;
pub mod pages;
pub mod people;
pub mod phone_menus;
pub mod reach;
pub mod ring;
pub mod ringing;
pub mod rows;
pub mod scheduled;
pub mod select;
pub mod send_settings;
pub mod sent;
pub mod shared;
pub mod shortcuts;
pub mod speech;
pub mod stats;
pub mod storage;
pub mod store_move;
pub mod suggest;
pub mod sync;
pub mod takeover;
pub mod texting;
pub mod tidy;
pub mod voice;
pub mod whos_calling;
pub mod widget;
pub mod wordings;
pub mod words;

pub use talk::flavour::Flavour;

/// The version (all four apps), read from the build (`Cargo.toml`'s workspace version), never typed (TALK-16).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A word: the apps' own, else Plenty Core's.
pub fn w(key: &str) -> String {
    words::w(key)
}

/// A word with its blanks filled (`%1$s`, `%2$s`, `%s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    words::fill_text(&w(key), args)
}

/// Sets a field of a JSON object (nothing when it isn't one).
pub(crate) fn put(v: &mut serde_json::Value, key: &str, x: serde_json::Value) {
    if let Some(o) = v.as_object_mut() {
        o.insert(key.to_string(), x);
    }
}
