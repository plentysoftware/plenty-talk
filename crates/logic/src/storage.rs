//! Where each contact is kept (0.25.8; Declan, 2 Jan 2027): the Storage section at the bottom of a contact's page,
//! its Move button, moving many at once, where an import goes and the question after joining Plenty Connect later.
//!
//! Declan's model (2 Jan 2027): a contact on Plenty Connect lives in Talk's own store (encrypted with the app's
//! data) and on the server, not in the phone's contacts list. "Also keep them in your phone's contacts list"
//! ([`ALSO_PHONE_LIST`], off to start) adds a copy of each to the phone's list for car kits, watches and other apps:
//! [`MIRRORS`] keeps which rows are those copies, so they're never sent, never shown twice, and taken away when the
//! switch goes off. Each copy's note says where to change it. A contact in the phone's list is "On this phone" (named
//! by its account: Google, the SIM…).
//!
//! Nothing moves by itself on the update: contacts already in the phone's list stay there (and those that synced
//! still do) until the person moves them, one by one, many at once, or all after joining. New ones from Plenty
//! Connect come into Talk's store. Moving to Plenty Connect makes the contact in Talk's store under the same id on
//! Plenty Connect (nothing is deleted there) and takes the phone's row away; moving to this phone writes it to the
//! phone's list, marks it to stay off Plenty Connect ([`PHONE_ONLY`]; deleted there at the next round) and takes it
//! out of Talk's store.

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
/// Settings › Contacts' "Also keep them in your phone's contacts list" (off to start; main settings file).
pub const ALSO_PHONE_LIST: &str = "talk_contacts_also_phone_list";
/// The phone's rows that are copies of Talk's contacts (by lookup key: `{"private": id, "hash": card's hash}`).
pub const MIRRORS: &str = "talk_phone_mirrors";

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
    /// "Also keep them in your phone's contacts list" is on.
    pub also_phone: bool,
}

/// Where it's kept: on Plenty Connect when it's in Talk's store and syncs, else on this phone.
pub fn place(f: &Facts) -> Place {
    if f.private && f.joined && f.sends && !f.local_group {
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
            line: if f.also_phone {
                w("talk_storage_also_phone")
            } else {
                String::new()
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
            } else if f.phone_only && !f.private {
                ("talk_storage_kept_off", "")
            } else {
                ("", "")
            };
            Shown {
                title: w("talk_storage_on_phone"),
                line: if reason.is_empty() {
                    here
                } else {
                    format!("{here}. {}", w(reason))
                },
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

/// The copies of Talk's contacts in the phone's list: lookup key → (the contact's id in Talk's store, its card's hash).
pub fn mirrors(k: &Kept) -> std::collections::BTreeMap<String, (String, String)> {
    k.files
        .get(MIRRORS)
        .map(|f| {
            f.iter()
                .filter_map(|(lookup, v)| {
                    let id = v.get("private").and_then(Value::as_str)?;
                    let hash = v.get("hash").and_then(Value::as_str).unwrap_or("");
                    Some((lookup.clone(), (id.to_string(), hash.to_string())))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Whether a row of the phone's list is a copy of one of Talk's contacts (never sent, never shown twice).
pub fn is_mirror(k: &Kept, lookup: &str) -> bool {
    !lookup.is_empty() && k.get(MIRRORS, lookup).is_some_and(|v| !v.is_null())
}

/// Keeps a row of the phone's list as the copy of Talk's contact (its id and card hash), or forgets it (None).
pub fn set_mirror(k: &mut Kept, lookup: &str, of: Option<(&str, &str)>) {
    if lookup.is_empty() {
        return;
    }
    k.set(
        MIRRORS,
        lookup,
        match of {
            Some((id, hash)) => json!({ "private": id, "hash": hash }),
            None => Value::Null,
        },
    );
}

/// A contact card's hash, so a copy that no longer matches is made again (FNV-1a over its words, without its id or
/// where it's kept).
pub fn card_hash(c: &talk::records::Contact) -> String {
    let mut c = c.clone();
    c.id = String::new();
    c.source = String::new();
    let words = serde_json::to_string(&c).unwrap_or_default();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in words.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The copy of a contact that goes in the phone's list: the card, with a note saying where to change it (the copy
/// is read-only: changes made to it in other apps aren't taken back).
pub fn mirror_card(c: &talk::records::Contact) -> talk::records::Contact {
    let mut m = c.clone();
    m.id = String::new();
    m.notes = w("talk_mirror_note");
    m
}

/// What keeping the copies in step does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MirrorPlan {
    /// Talk's contacts (their ids) to copy into the phone's list.
    pub add: Vec<String>,
    /// The copies (their lookup keys) to take out of the phone's list.
    pub remove: Vec<String>,
}

/// The copies to make and take away: with the switch off, every copy goes; with it on, each of Talk's contacts
/// (`talk`: id and card hash) has one copy that matches it (a changed one is made again, one whose contact is gone
/// goes).
pub fn mirror_plan(
    on: bool,
    talk: &[(String, String)],
    mirrors: &std::collections::BTreeMap<String, (String, String)>,
) -> MirrorPlan {
    let mut plan = MirrorPlan::default();
    if !on {
        plan.remove = mirrors.keys().cloned().collect();
        return plan;
    }
    let mut kept: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (lookup, (id, hash)) in mirrors {
        let current = talk.iter().find(|(t, _)| t == id);
        match current {
            Some((_, h)) if h == hash && !kept.contains(id.as_str()) => {
                kept.insert(id.as_str());
            }
            _ => plan.remove.push(lookup.clone()),
        }
    }
    plan.add = talk
        .iter()
        .filter(|(id, _)| !kept.contains(id.as_str()))
        .map(|(id, _)| id.clone())
        .collect();
    plan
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

    fn in_talk() -> Facts {
        Facts {
            private: true,
            account: String::new(),
            ..joined()
        }
    }

    #[test]
    fn each_contact_says_where_it_really_is_and_why() {
        // in Talk's store and syncing: on Plenty Connect, kept in Talk, encrypted
        let f = in_talk();
        assert_eq!(place(&f), Place::Connect);
        let s = shown(&f);
        assert_eq!(s.title, "On Plenty Connect (kept in Talk, encrypted)");
        assert_eq!(s.line, "");
        assert_eq!(
            (s.button.as_str(), s.to, s.can),
            ("Move to this phone", To::Phone, true)
        );
        let also = Facts {
            also_phone: true,
            ..in_talk()
        };
        assert_eq!(shown(&also).line, "Also in your phone's contacts");

        // in the phone's list: on this phone, by its account, whether or not it synced before
        let f = joined();
        assert_eq!(place(&f), Place::Phone);
        let s = shown(&f);
        assert_eq!(s.title, "On this phone");
        assert_eq!(
            s.line,
            "In your phone's contacts, in Google · jess@example.com"
        );
        assert!(s.can);
        assert_eq!(s.to, To::Connect);
        let from_connect = Facts {
            plenty_account: true,
            ..joined()
        };
        assert_eq!(shown(&from_connect).line, "In your phone's contacts");
        let sim = Facts {
            account: "SIM card".into(),
            ..joined()
        };
        assert_eq!(
            shown(&sim).line,
            "In your phone's contacts, on the SIM card"
        );
        let kept = Facts {
            phone_only: true,
            ..joined()
        };
        let s = shown(&kept);
        assert_eq!(
            s.line,
            "In your phone's contacts, in Google · jess@example.com. Not synced, kept off Plenty Connect"
        );
        assert!(s.can);

        // in Talk's store but not syncing
        let talk_only = Facts {
            joined: false,
            ..in_talk()
        };
        let s = shown(&talk_only);
        assert_eq!(place(&talk_only), Place::Phone);
        assert!(s.line.starts_with("Kept in Talk on this phone only"));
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
        let there = in_talk();
        let here = joined();
        assert_eq!(
            move_for_many(&[there.clone(), here.clone()]),
            Some(To::Connect)
        );
        assert_eq!(move_for_many(std::slice::from_ref(&there)), Some(To::Phone));
        let stuck = Facts {
            joined: false,
            ..joined()
        };
        // not joined: nothing can go to Plenty Connect, and nothing is there to come back
        assert_eq!(move_for_many(std::slice::from_ref(&stuck)), None);
        assert_eq!(after_join_count(&[here.clone(), there, stuck]), 1);
        assert!(ask_after_join(false, 1));
        assert!(!ask_after_join(true, 1));
        assert!(!ask_after_join(false, 0));
    }

    #[test]
    fn the_switch_adds_and_takes_away_the_copies() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let talk = vec![
            ("1000001".to_string(), "aa".to_string()),
            ("1000002".to_string(), "bb".to_string()),
        ];
        // turned on: a copy of each
        let plan = mirror_plan(true, &talk, &mirrors(&k));
        assert_eq!(plan.add, ["1000001", "1000002"]);
        assert!(plan.remove.is_empty());
        set_mirror(&mut k, "0r7-A", Some(("1000001", "aa")));
        set_mirror(&mut k, "0r8-B", Some(("1000002", "old")));
        assert!(is_mirror(&k, "0r7-A") && !is_mirror(&k, "0r9-C") && !is_mirror(&k, ""));
        // kept in step: the changed one made again, the matching one left
        let plan = mirror_plan(true, &talk, &mirrors(&k));
        assert_eq!(plan.add, ["1000002"]);
        assert_eq!(plan.remove, ["0r8-B"]);
        // a contact gone from Talk: its copy goes
        let plan = mirror_plan(true, &talk[..1], &mirrors(&k));
        assert_eq!(plan.remove, ["0r8-B"]);
        assert!(plan.add.is_empty());
        // turned off: every copy goes, Talk's contacts stay
        let plan = mirror_plan(false, &talk, &mirrors(&k));
        assert_eq!(plan.remove, ["0r7-A", "0r8-B"]);
        assert!(plan.add.is_empty());
        set_mirror(&mut k, "0r7-A", None);
        assert!(!is_mirror(&k, "0r7-A"));
        assert_eq!(mirrors(&k).len(), 1);
        // the copy says where to change it, and a changed card has a new hash
        let c = talk::records::Contact {
            id: "private:1000001".into(),
            given: "Mia".into(),
            notes: "Private".into(),
            ..talk::records::Contact::default()
        };
        let m = mirror_card(&c);
        assert_eq!(m.notes, "Kept by Plenty Talk: change it in Talk");
        assert!(m.id.is_empty());
        let mut c2 = c.clone();
        assert_eq!(card_hash(&c), card_hash(&c2));
        c2.given = "Mya".into();
        assert_ne!(card_hash(&c), card_hash(&c2));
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
