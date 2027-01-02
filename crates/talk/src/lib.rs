//! Plenty Talk's engine, shared by Plenty Talk, Plenty Phone, Plenty Messages and Plenty Contacts: everything the four
//! apps know that isn't the phone or the screens, so it's all tested on a computer.
//!
//! The truth it follows is 0.20.4 (the Kotlin, `main` 21a8160): its settings keys and defaults, its files, its
//! records on Plenty Connect and between devices, and its rules for call notes. Rust that disagrees with a vector
//! made from 0.20.4 is wrong.
//!
//! Nothing here logs, and nothing panics on outside input: a file or record that isn't in the right shape gives an
//! error or is left out.

/// Which of the four apps this is, its tabs, roles and colours.
pub mod flavour;

/// Phone numbers: today's matching rule (the last nine digits) and the way numbers are shown.
pub mod numbers;

/// Every setting the four apps keep, with 0.20.4's key and default, and what stays on this phone.
pub mod settings;

/// Plenty Connect's records: contacts, groups, calls (with notes) and texts, as `TalkSync` sends and `TalkRestore`
/// reads them.
pub mod records;

/// Call notes: one entry per call in `plenty_call_extras`, and putting notes on the right call after a move.
pub mod notes;

/// Texts' extras: muted conversations, sounds for people and groups, quick replies, codes waiting to be tidied.
pub mod extras;

/// Contact groups: how each is shared on Plenty Connect, and a contact's share from its groups.
pub mod groups;

/// Reading what 0.20.4 left: its private contacts' rows and Messages' own database rows.
pub mod takeover;

/// The backup's `calls.json` and `texts.json`, both ways.
pub mod backup;

/// vCard: 2.1, 3.0 and 4.0 in, 4.0 out, with each contact's colour as `X-PLENTY-COLOUR`.
pub mod vcard;

/// One-time codes and reactions in texts.
pub mod texts;

/// One-time codes in a text, scored by the words around each number (0.25.8).
pub mod codes;

/// Links inside a text's words, to copy (0.25.8).
pub mod links;

/// Events in a text, for Add to calendar (0.25.8).
pub mod events;

/// Each contact's colour: automatic from the name, contrast, the bubble tint, a photo's main colour.
pub mod colour;

/// The call list: grouping calls from the same person, and Needs you.
pub mod calls;

/// Contacts that are the same person.
pub mod duplicates;

/// While a call is on: what a call shortcut does, and what the call bar shows.
pub mod callbar;

/// Scam call and text checks: the list, the person's own reports and Not a scam, and the patterns.
pub mod scam;

/// Picture messages' bytes: the carrier's notice, a fetched message and its parts, a message to send.
pub mod mms;

/// The carrier's voicemail and missed-call notices that come as texts (0.24.8).
pub mod notices;
