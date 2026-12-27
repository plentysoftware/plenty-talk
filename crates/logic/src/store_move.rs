//! Contacts into Plenty's encrypted store (0.25.1, TALK-01; plan: the inbox's "Talk 0.25.1 contacts store move plan
//! 1.0.0"): the one-time bring-in's plan, worked out before anything is written. Every contact in Android's list
//! that Plenty didn't make comes in once, linked to the one it came from; the copies Plenty made before (its own
//! account's) go; a person's own contacts, and Google's or any other account's, are never deleted.
//!
//! The two choices: "Let other apps see your contacts" ([`OTHERS_SEE`], on: a read-only copy in Android's list) and
//! "Let other apps change your contacts" ([`OTHERS_CHANGE`], off: changes made elsewhere are put back).
//!
//! Declan's answers (27 Dec): editing a contact in Plenty never touches the person's own copy in Android's list
//! (Plenty's read-only copy shows the change); contacts added later in another app are brought in only when
//! "Bring in contacts from other apps" ([`AUTO`], off by default) is on for that app or account, or for all.

use std::collections::{BTreeSet, HashSet};

use crate::kept::Kept;
use crate::rows::PhoneContact;

/// "Let other apps see your contacts" (on by default).
pub const OTHERS_SEE: &str = "contacts_others_see";
/// "Let other apps change your contacts" (off by default).
pub const OTHERS_CHANGE: &str = "contacts_others_change";
/// The kept file: `brought` (Android's contact ids already brought in), `moved` (the one-time bring-in is done).
pub const FILE: &str = "contacts-store";
/// "Bring in contacts from other apps" (off by default): `{"all": bool, "accounts": [account types]}`, the phone's
/// own contacts app being the account "". With `all` off, `accounts` are the ones on; with it on, the ones off.
pub const AUTO: &str = "contacts_bring_in_from";

/// What the bring-in will do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Android's contacts to bring in (each one's contact id), in the list's order.
    pub bring: Vec<String>,
    /// The raw contacts Plenty made before (its own account's), to remove from Android's list.
    pub remove: Vec<String>,
    /// Contacts left as they are: already brought in.
    pub already: usize,
}

/// Whether a contact is one Plenty made (its own account's, `plenty_shell::accounts::TYPE`).
pub fn plenty_made(c: &PhoneContact) -> bool {
    c.account_type == plenty_shell::accounts::TYPE
}

/// The bring-in's plan for Android's `contacts`, with `brought` the contact ids brought in before. Nothing but the
/// copies Plenty made is ever in [`Plan::remove`].
pub fn plan(contacts: &[PhoneContact], brought: &BTreeSet<String>) -> Plan {
    let mut out = Plan::default();
    for c in contacts {
        if plenty_made(c) {
            out.remove.extend(c.raw.iter().cloned());
        } else if brought.contains(&c.contact.id) {
            out.already += 1;
        } else {
            out.bring.push(c.contact.id.clone());
        }
    }
    out
}

/// The contact ids brought in before.
pub fn brought(k: &Kept) -> BTreeSet<String> {
    k.get(FILE, "brought")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Keeps `ids` as brought in, beside the ones before.
pub fn mark_brought(k: &mut Kept, ids: &[String]) {
    let mut all = brought(k);
    all.extend(ids.iter().cloned());
    k.set(FILE, "brought", serde_json::json!(all));
}

/// Whether other apps may see Plenty's contacts (the read-only copy): on unless turned off.
pub fn others_see(k: &Kept) -> bool {
    k.get(talk::settings::MAIN, OTHERS_SEE)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Whether other apps may change them: off unless turned on.
pub fn others_change(k: &Kept) -> bool {
    k.on(OTHERS_CHANGE)
}

/// Whether the one-time bring-in is done: Plenty's store is the contacts list from then on.
pub fn moved(k: &Kept) -> bool {
    k.on_in(FILE, "moved")
}

/// Brings `ids` of Android's `contacts` into Plenty's store, each as a Plenty contact linked to the one it came
/// from (kept, so never brought in twice). Nothing in Android's list is changed. How many came in.
pub fn bring_in(k: &mut Kept, contacts: &[PhoneContact], ids: &[String], now: i64) -> usize {
    let wanted: HashSet<&String> = ids.iter().collect();
    let mut done = Vec::new();
    if let Some(st) = k.store.as_ref() {
        for c in contacts.iter().filter(|c| wanted.contains(&c.contact.id)) {
            let id = crate::shared::next_id(st);
            if crate::shared::save(st, &id, &c.contact, now) {
                done.push(c.contact.id.clone());
            }
        }
    }
    mark_brought(k, &done);
    done.len()
}

/// The one-time bring-in, once the person said yes: everything not made by Plenty comes in. Returns the plan, so
/// the caller removes [`Plan::remove`] (Plenty's own old copies) from Android's list.
pub fn move_now(k: &mut Kept, contacts: &[PhoneContact], now: i64) -> Plan {
    let p = plan(contacts, &brought(k));
    bring_in(k, contacts, &p.bring, now);
    k.set(FILE, "moved", serde_json::json!(true));
    p
}

/// The contacts Talk's lists show once moved: Plenty's own (added by the caller), never the originals brought in,
/// nor Plenty's read-only copies for other apps. Before the move, everything as before.
pub fn shown(k: &Kept, list: &mut Vec<PhoneContact>) {
    if !moved(k) {
        return;
    }
    let brought = brought(k);
    list.retain(|c| !plenty_made(c) && !brought.contains(&c.contact.id));
}

/// The apps and accounts on the phone that hold contacts, for "Bring in contacts from other apps": each account
/// type with how many contacts it has, the phone's own contacts app first (""), never Plenty's own.
pub fn sources(contacts: &[PhoneContact]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for c in contacts
        .iter()
        .filter(|c| !plenty_made(c) && !is_private(c))
    {
        match out.iter_mut().find(|(a, _)| *a == c.account_type) {
            Some((_, n)) => *n += 1,
            None => out.push((c.account_type.clone(), 1)),
        }
    }
    out.sort_by_key(|(a, _)| (!a.is_empty(), a.clone()));
    out
}

fn is_private(c: &PhoneContact) -> bool {
    c.account_type == talk::takeover::PRIVATE_SOURCE
}

fn auto(k: &Kept) -> (bool, Vec<String>) {
    let v = k.get(talk::settings::MAIN, AUTO).unwrap_or_default();
    let all = v.get("all").and_then(serde_json::Value::as_bool);
    let accounts = v.get("accounts").cloned().unwrap_or_default();
    let accounts: Vec<String> = serde_json::from_value(accounts).unwrap_or_default();
    (all.unwrap_or(false), accounts)
}

/// Whether contacts from `account` come in by themselves (off unless turned on, for it or for all).
pub fn auto_on(k: &Kept, account: &str) -> bool {
    let (all, accounts) = auto(k);
    all != accounts.iter().any(|a| a == account)
}

/// Turns bringing in from `account` on or off; `None`: every app and account at once.
pub fn set_auto(k: &mut Kept, account: Option<&str>, on: bool) {
    let (mut all, mut accounts) = auto(k);
    match account {
        None => {
            all = on;
            accounts.clear();
        }
        Some(a) if auto_on(k, a) != on => {
            if accounts.iter().any(|x| x == a) {
                accounts.retain(|x| x != a);
            } else {
                accounts.push(a.to_string());
            }
        }
        Some(_) => {}
    }
    let v = serde_json::json!({ "all": all, "accounts": accounts });
    k.set(talk::settings::MAIN, AUTO, v);
}

/// At each look once moved: the contacts from the chosen apps and accounts not brought in yet.
pub fn auto_bring(k: &Kept, contacts: &[PhoneContact]) -> Vec<String> {
    if !moved(k) {
        return Vec::new();
    }
    let brought = brought(k);
    contacts
        .iter()
        .filter(|c| !plenty_made(c) && !is_private(c) && !brought.contains(&c.contact.id))
        .filter(|c| auto_on(k, &c.account_type))
        .map(|c| c.contact.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use talk::records::Contact;

    fn contact(id: &str, account: &str, raw: &[&str]) -> PhoneContact {
        PhoneContact {
            contact: Contact {
                id: id.into(),
                ..Contact::default()
            },
            lookup: format!("l{id}"),
            raw: raw.iter().map(|r| r.to_string()).collect(),
            account_type: account.into(),
        }
    }

    #[test]
    fn only_plentys_own_copies_go_and_everything_else_comes_in_once() {
        let list = [
            contact("1", "", &["11"]),
            contact("2", "com.google", &["21", "22"]),
            contact("3", plenty_shell::accounts::TYPE, &["31", "32"]),
            contact("4", "at.bitfire.davdroid", &["41"]),
        ];
        let p = plan(&list, &BTreeSet::new());
        assert_eq!(p.bring, ["1", "2", "4"]);
        assert_eq!(p.remove, ["31", "32"], "only Plenty's own copies");
        // brought in before: never twice
        let before = BTreeSet::from(["2".to_string()]);
        let p = plan(&list, &before);
        assert_eq!(p.bring, ["1", "4"]);
        assert_eq!(p.already, 1);
        // nothing a person made, or another account's, is ever removed
        for c in list.iter().filter(|c| !plenty_made(c)) {
            assert!(c.raw.iter().all(|r| !p.remove.contains(r)));
        }
    }

    #[test]
    fn the_choices_default_to_see_on_and_change_off() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(others_see(&k));
        assert!(!others_change(&k));
        k.set(talk::settings::MAIN, OTHERS_SEE, serde_json::json!(false));
        assert!(!others_see(&k));
        assert!(brought(&k).is_empty());
        mark_brought(&mut k, &["1".into(), "4".into()]);
        mark_brought(&mut k, &["4".into()]);
        assert_eq!(brought(&k).len(), 2);
    }

    #[test]
    fn the_one_time_move_brings_everything_in_and_hides_the_originals() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let mut list = vec![
            contact("1", "", &["11"]),
            contact("2", "com.google", &["21"]),
            contact("3", plenty_shell::accounts::TYPE, &["31"]),
        ];
        let before = list.clone();
        shown(&k, &mut list);
        assert_eq!(list, before, "nothing hidden before the move");
        let p = move_now(&mut k, &list, 10);
        assert_eq!(p.remove, ["31"]);
        assert!(moved(&k));
        let st = k.store.as_ref().unwrap();
        assert_eq!(st.list(crate::kept::coll::PRIVATE).unwrap().len(), 2);
        shown(&k, &mut list);
        assert!(
            list.is_empty(),
            "the originals and Plenty's copies are hidden"
        );
        // a second move brings nothing in twice
        let again = move_now(&mut k, &before, 20);
        assert!(again.bring.is_empty());
    }

    #[test]
    fn other_apps_contacts_come_in_only_from_the_chosen_ones() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let list = vec![
            contact("1", "", &["11"]),
            contact("2", "com.google", &["21"]),
            contact("3", "com.google", &["31"]),
            contact("4", plenty_shell::accounts::TYPE, &["41"]),
        ];
        let got = sources(&list);
        assert_eq!(got, [("".to_string(), 1), ("com.google".to_string(), 2)]);
        move_now(&mut k, &[], 1);
        // added later in another app: not brought in by itself
        assert!(auto_bring(&k, &list).is_empty());
        set_auto(&mut k, Some("com.google"), true);
        assert_eq!(auto_bring(&k, &list), ["2", "3"]);
        set_auto(&mut k, None, true);
        assert_eq!(auto_bring(&k, &list), ["1", "2", "3"]);
        set_auto(&mut k, Some(""), false);
        assert!(!auto_on(&k, ""));
        set_auto(&mut k, None, false);
        assert!(auto_bring(&k, &list).is_empty());
        bring_in(&mut k, &list, &["2".to_string()], 2);
        set_auto(&mut k, Some("com.google"), true);
        assert_eq!(auto_bring(&k, &list), ["3"], "never twice");
    }
}
