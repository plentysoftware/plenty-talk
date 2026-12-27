//! Contacts into Plenty's encrypted store (0.25.1, TALK-01; plan: the inbox's "Talk 0.25.1 contacts store move plan
//! 1.0.0"): the one-time bring-in's plan, worked out before anything is written. Every contact in Android's list
//! that Plenty didn't make comes in once, linked to the one it came from; the copies Plenty made before (its own
//! account's) go; a person's own contacts, and Google's or any other account's, are never deleted.
//!
//! The two choices: "Let other apps see your contacts" ([`OTHERS_SEE`], on: a read-only copy in Android's list) and
//! "Let other apps change your contacts" ([`OTHERS_CHANGE`], off: changes made elsewhere are put back).
//!
//! Not run on a phone yet: the bring-in waits for Declan's two answers in the plan.

use std::collections::BTreeSet;

use crate::kept::Kept;
use crate::rows::PhoneContact;

/// "Let other apps see your contacts" (on by default).
pub const OTHERS_SEE: &str = "contacts_others_see";
/// "Let other apps change your contacts" (off by default).
pub const OTHERS_CHANGE: &str = "contacts_others_change";
/// The kept file: `brought` (Android's contact ids already brought in), `asked` (when the question was answered).
pub const FILE: &str = "contacts-store";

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
}
