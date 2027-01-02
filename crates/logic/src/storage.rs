//! Where each contact is kept (0.25.8; Declan, 2 Jan 2027): the Storage section at the bottom of a contact's page,
//! its Move button, moving many at once, where an import goes and the question after joining Plenty Connect later.
//!
//! What's true today, and so what the page says: while Plenty Connect is joined, every contact syncs (Talk is the one
//! of the four that sends Android's stores) unless it's in a group kept on this phone, contacts are turned off under
//! What this app sends, or it's marked to stay on this phone ([`PHONE_ONLY`], new here). Contacts that came from
//! Plenty Connect sit in the phone's list under the Plenty account, so the phone's account list shows them apart
//! ("Plenty 39", "This phone 120") although the others sync too.
//!
//! Moving to Plenty Connect keeps the phone's own copy for now ([`LEAVES_PHONE_LIST`] false), so car kits, watches
//! and other apps still show the names while Plenty's read-only copy for them (the 0.25.1 store plan) isn't built.

use serde_json::{json, Value};

use crate::kept::Kept;
use crate::{fill, w};

/// The contacts kept off Plenty Connect, by their lookup key (their own file, so a sync round never writes over it).
pub const PHONE_ONLY: &str = "talk_phone_only";
/// The last move, for Undo (7 days).
pub const LAST_MOVE: &str = "talk_last_move";
/// How long a move can be undone.
pub const UNDO_FOR_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// Whether the question after joining has been asked (Settings' main file).
pub const ASKED_AFTER_JOIN: &str = "talk_asked_move_after_join";
/// Whether a move to Plenty Connect also takes the contact out of the phone's own list (into Talk's encrypted store
/// only). Off until the read-only copy for other apps is built and Declan says so.
pub const LEAVES_PHONE_LIST: bool = false;

/// Where a contact is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// It syncs with Plenty Connect.
    Connect,
    /// It's on this phone only.
    Phone,
}

/// What's known about one contact, for its Storage section.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// Plenty Connect is joined.
    pub joined: bool,
    /// Contacts are on under What this app sends.
    pub sends: bool,
    /// It's in Talk's own store (a private contact), not the phone's list.
    pub private: bool,
    /// It's in a group kept on this phone.
    pub local_group: bool,
    /// It's marked to stay on this phone.
    pub phone_only: bool,
    /// The phone account it's in, as the account list names it ("This phone", "Google · jess@example.com"); empty for
    /// a private contact.
    pub account: String,
    /// It's in the Plenty account (it came from Plenty Connect).
    pub plenty_account: bool,
}

/// Where it's kept.
pub fn place(f: &Facts) -> Place {
    if f.joined && f.sends && !f.local_group && (f.private || !f.phone_only) {
        Place::Connect
    } else {
        Place::Phone
    }
}

/// Which way a move goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    /// To Plenty Connect.
    Connect,
    /// To this phone only.
    Phone,
}

impl To {
    /// How it's kept in [`LAST_MOVE`].
    pub fn key(self) -> &'static str {
        match self {
            To::Connect => "connect",
            To::Phone => "phone",
        }
    }
    /// The other way.
    pub fn back(self) -> To {
        match self {
            To::Connect => To::Phone,
            To::Phone => To::Connect,
        }
    }
}

/// The Storage section: its title, the line under it, the button and whether it can be used now (with why not).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// "On Plenty Connect" or "On this phone".
    pub title: String,
    /// Where exactly, and why.
    pub line: String,
    /// The button's words.
    pub button: String,
    /// Which way it moves.
    pub to: To,
    /// Whether it can move now.
    pub can: bool,
    /// Why it can't ("" when it can).
    pub why: String,
}

/// The phone's list and which account of it, in words ("your phone's contacts (Google · jess@example.com)").
fn where_in_phone(f: &Facts) -> String {
    if f.account.is_empty() || f.plenty_account {
        w("talk_storage_phone_list")
    } else if f.account == w("talk_sim_card") {
        w("talk_storage_on_sim")
    } else {
        fill("talk_storage_phone_list_in", &[&f.account])
    }
}

/// What the Storage section shows for this contact.
pub fn shown(f: &Facts) -> Shown {
    match place(f) {
        Place::Connect => Shown {
            title: w("talk_storage_on_connect"),
            line: if f.private {
                w("talk_storage_in_talk")
            } else {
                fill("talk_storage_also", &[&where_in_phone(f)])
            },
            button: w("talk_move_to_phone"),
            to: To::Phone,
            can: true,
            why: String::new(),
        },
        Place::Phone => {
            let here = if f.private {
                w("talk_storage_talk_only")
            } else {
                fill("talk_storage_in", &[&where_in_phone(f)])
            };
            let (reason, why) = if !f.joined {
                ("talk_storage_not_joined", "talk_storage_join_first")
            } else if !f.sends {
                ("talk_storage_sends_off", "talk_storage_sends_off")
            } else if f.local_group {
                ("talk_storage_local_group", "talk_storage_local_group")
            } else {
                ("talk_storage_kept_off", "")
            };
            Shown {
                title: w("talk_storage_on_phone"),
                line: format!("{here}. {}", w(reason)),
                button: w("talk_move_to_connect"),
                to: To::Connect,
                can: why.is_empty(),
                why: if why.is_empty() {
                    String::new()
                } else {
                    w(why)
                },
            }
        }
    }
}

/// Whether this contact can move that way now.
pub fn can_move(f: &Facts, to: To) -> bool {
    match (to, place(f)) {
        (To::Connect, Place::Phone) => shown(f).can,
        (To::Phone, Place::Connect) => true,
        _ => false,
    }
}

/// Which way Move goes for several chosen: to Plenty Connect while any of them isn't there (and can go), otherwise to
/// this phone; none when nothing chosen can move.
pub fn move_for_many(all: &[Facts]) -> Option<To> {
    if all.iter().any(|f| can_move(f, To::Connect)) {
        Some(To::Connect)
    } else if all.iter().any(|f| can_move(f, To::Phone)) {
        Some(To::Phone)
    } else {
        None
    }
}

/// Whether a contact (by lookup key) is kept off Plenty Connect.
pub fn phone_only(k: &Kept, lookup: &str) -> bool {
    !lookup.is_empty() && k.get(PHONE_ONLY, lookup).is_some_and(|v| !v.is_null())
}

/// Marks a contact to stay on this phone (with the id Plenty Connect knows it by, so its delete there isn't taken
/// for one made in another app and put in the bin), or takes the mark away (`shared` None).
pub fn set_phone_only(k: &mut Kept, lookup: &str, shared: Option<&str>) {
    if lookup.is_empty() {
        return;
    }
    k.set(
        PHONE_ONLY,
        lookup,
        match shared {
            Some(s) => json!({ "shared": s }),
            None => Value::Null,
        },
    );
}

/// The ids Plenty Connect knew the contacts moved to this phone by.
pub fn phone_only_shared(k: &Kept) -> std::collections::BTreeSet<String> {
    k.files
        .get(PHONE_ONLY)
        .map(|f| {
            f.values()
                .filter_map(|v| v.get("shared").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Keeps the last move for Undo: which way, and the contacts (their lookup keys as they are after it).
pub fn keep_move(k: &mut Kept, to: To, lookups: &[String], now: i64) {
    k.set(LAST_MOVE, "to", json!(to.key()));
    k.set(LAST_MOVE, "at", json!(now));
    k.set(LAST_MOVE, "lookups", json!(lookups));
}

/// The last move while it can still be undone: which way it went, when, and the contacts.
pub fn last_move(k: &Kept, now: i64) -> Option<(To, i64, Vec<String>)> {
    let at = k.get(LAST_MOVE, "at")?.as_i64()?;
    if now - at > UNDO_FOR_MS || now < at {
        return None;
    }
    let to = match k.get(LAST_MOVE, "to")?.as_str()? {
        "connect" => To::Connect,
        "phone" => To::Phone,
        _ => return None,
    };
    let lookups: Vec<String> = k
        .get(LAST_MOVE, "lookups")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    (!lookups.is_empty()).then_some((to, at, lookups))
}

/// Whether a move is kept (Settings › Contacts shows Undo the last move; past 7 days a tap says it's too late).
pub fn has_move(k: &Kept) -> bool {
    k.get(LAST_MOVE, "at").is_some_and(|v| v.is_i64())
}

/// Forgets the last move (undone, or too old).
pub fn forget_move(k: &mut Kept) {
    k.set(LAST_MOVE, "at", Value::Null);
    k.set(LAST_MOVE, "lookups", Value::Null);
}

/// "Moving 40 of 120…".
pub fn moving(done: usize, of: usize) -> String {
    fill(
        "talk_moving_of",
        &[&crate::bulk::count(done), &crate::bulk::count(of)],
    )
}

/// "Moved 120 to Plenty Connect" or "Moved 3 to this phone".
pub fn moved(n: usize, to: To) -> String {
    fill(
        match to {
            To::Connect => "talk_moved_to_connect",
            To::Phone => "talk_moved_to_phone",
        },
        &[&crate::bulk::count(n)],
    )
}

/// How many would move after joining (those on this phone that can go), for the question.
pub fn after_join_count(all: &[Facts]) -> usize {
    all.iter().filter(|f| can_move(f, To::Connect)).count()
}

/// The question after joining Plenty Connect later: asked once, only when there's something to move.
pub fn ask_after_join(asked: bool, count: usize) -> bool {
    !asked && count > 0
}

/// Where an import goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTo {
    /// Plenty Connect (the default while it's joined).
    Connect,
    /// This phone only.
    Phone,
}

/// The import question's two rows: (words, line under it, act), Plenty Connect first. Not joined: its line says why
/// and picking it only says so.
pub fn import_choices(joined: bool) -> Vec<(String, String, &'static str)> {
    vec![
        (
            w("talk_add_to_connect"),
            if joined {
                w("talk_add_to_connect_line")
            } else {
                w("talk_storage_join_first")
            },
            if joined {
                "import_to:connect"
            } else {
                "import_to:connect_off"
            },
        ),
        (
            w("talk_add_to_phone"),
            w("talk_add_to_phone_line"),
            "import_to:phone",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined() -> Facts {
        Facts {
            joined: true,
            sends: true,
            account: "Google · jess@example.com".into(),
            ..Facts::default()
        }
    }

    #[test]
    fn each_contact_says_where_it_really_is_and_why() {
        let f = joined();
        assert_eq!(place(&f), Place::Connect);
        let s = shown(&f);
        assert_eq!(s.title, "On Plenty Connect");
        assert_eq!(
            s.line,
            "Also in your phone's contacts, in Google · jess@example.com"
        );
        assert_eq!(
            (s.button.as_str(), s.to, s.can),
            ("Move to this phone", To::Phone, true)
        );

        let private = Facts {
            private: true,
            account: String::new(),
            ..joined()
        };
        assert!(shown(&private)
            .line
            .contains("isn't in the phone's own contacts list"));

        let from_connect = Facts {
            plenty_account: true,
            ..joined()
        };
        assert_eq!(shown(&from_connect).line, "Also in your phone's contacts");

        let sim = Facts {
            phone_only: true,
            account: "SIM card".into(),
            ..joined()
        };
        assert_eq!(
            shown(&sim).line,
            "In your phone's contacts, on the SIM card. Not synced, kept off Plenty Connect"
        );

        let kept = Facts {
            phone_only: true,
            ..joined()
        };
        let s = shown(&kept);
        assert_eq!(place(&kept), Place::Phone);
        assert_eq!(s.title, "On this phone");
        assert_eq!(
            s.line,
            "In your phone's contacts, in Google · jess@example.com. Not synced, kept off Plenty Connect"
        );
        assert!(s.can);
        assert_eq!(s.to, To::Connect);

        let not_joined = Facts {
            joined: false,
            ..joined()
        };
        let s = shown(&not_joined);
        assert!(!s.can);
        assert_eq!(s.why, "Join Plenty Connect to move it there");
        assert!(!s.line.ends_with('.'));

        let group = Facts {
            local_group: true,
            ..joined()
        };
        assert!(!shown(&group).can);
        let off = Facts {
            sends: false,
            ..joined()
        };
        assert!(!shown(&off).can);
    }

    #[test]
    fn several_move_the_way_that_makes_sense() {
        let on = joined();
        let kept = Facts {
            phone_only: true,
            ..joined()
        };
        assert_eq!(
            move_for_many(&[on.clone(), kept.clone()]),
            Some(To::Connect)
        );
        assert_eq!(move_for_many(&[on.clone()]), Some(To::Phone));
        let stuck = Facts {
            joined: false,
            ..joined()
        };
        // not joined: nothing can go to Plenty Connect, and nothing is there to come back
        assert_eq!(move_for_many(&[stuck.clone()]), None);
        assert_eq!(after_join_count(&[kept.clone(), on, stuck]), 1);
        assert!(ask_after_join(false, 1));
        assert!(!ask_after_join(true, 1));
        assert!(!ask_after_join(false, 0));
    }

    #[test]
    fn the_mark_and_the_last_move_are_kept_for_seven_days() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(!phone_only(&k, "0r1-A"));
        set_phone_only(&mut k, "0r1-A", Some("dev_x.4"));
        assert!(phone_only(&k, "0r1-A"));
        assert!(phone_only_shared(&k).contains("dev_x.4"));
        set_phone_only(&mut k, "0r1-A", None);
        assert!(!phone_only(&k, "0r1-A"));
        assert!(phone_only_shared(&k).is_empty());
        assert!(!phone_only(&k, ""));

        keep_move(&mut k, To::Phone, &["0r1-A".into(), "0r2-B".into()], 1_000);
        let (to, at, l) = last_move(&k, 1_000 + UNDO_FOR_MS).unwrap();
        assert_eq!((to, at, l.len()), (To::Phone, 1_000, 2));
        assert_eq!(to.back(), To::Connect);
        assert!(last_move(&k, 1_001 + UNDO_FOR_MS).is_none());
        forget_move(&mut k);
        assert!(last_move(&k, 1_000).is_none());
    }

    #[test]
    fn an_import_offers_plenty_connect_first_and_says_why_not() {
        let c = import_choices(true);
        assert_eq!(c[0].2, "import_to:connect");
        assert_eq!(c[1].2, "import_to:phone");
        let c = import_choices(false);
        assert_eq!(c[0].2, "import_to:connect_off");
        assert_eq!(c[0].1, "Join Plenty Connect to move it there");
        assert_eq!(moving(40, 120), "Moving 40 of 120…");
        assert_eq!(moved(1200, To::Connect), "Moved 1,200 to Plenty Connect");
    }
}
