//! Contact cleanup suggestions (T16, 0.25.6, on, never automatic): Tidy up lists what looks doubled up, numbers
//! without the country code, numbers with no name, numbers that can't be real and empty contacts. Suggestions only:
//! nothing changes until the person says so (a merge, an edit, a delete, each by hand). "Not the same" is kept, so
//! those two are never suggested again. The banner on Contacts comes back every so often (30 days after it was last
//! seen).

use serde_json::json;

use crate::kept::Kept;
use crate::lists::{Item, ListPage, MenuRow};
use crate::rows::PhoneContact;
use crate::{fill, w};

/// Suggest at the top of Contacts (on).
pub const SUGGEST: &str = "talk_tidy_suggest";
/// When the banner was last seen or put away (ms).
pub const SEEN: &str = "talk_tidy_seen";
/// Pairs said not to be the same person: "<lookup>|<lookup>" (sorted) → true.
pub const NOT_SAME: &str = "talk_not_same";
/// The Tidy up page's kind.
pub const KIND: &str = "tidy";
/// One kind's people.
pub const KIND_LIST: &str = "tidy_list";
/// The banner comes back after this.
pub const AGAIN_MS: i64 = 30 * 86_400_000;

/// The kinds, in the page's order (doubled up opens Find duplicates).
pub const KINDS: [&str; 5] = ["doubled", "no_code", "no_name", "bad", "empty"];

fn pair(a: &str, b: &str) -> String {
    if a <= b {
        format!("{a}|{b}")
    } else {
        format!("{b}|{a}")
    }
}

/// Keeps "these aren't the same person" for every pair in a group.
pub fn not_same(k: &mut Kept, lookups: &[String]) {
    for (i, a) in lookups.iter().enumerate() {
        for b in lookups.iter().skip(i + 1) {
            k.set(NOT_SAME, &pair(a, b), json!(true));
        }
    }
}

/// The duplicate groups left once the pairs said not to be the same are taken out: a group stays while any two in
/// it haven't been told apart.
pub fn still_doubled(
    k: &Kept,
    contacts: &[PhoneContact],
    groups: Vec<Vec<usize>>,
) -> Vec<Vec<usize>> {
    let apart = k.files.get(NOT_SAME).cloned().unwrap_or_default();
    groups
        .into_iter()
        .filter(|g| {
            let looks: Vec<&str> = g
                .iter()
                .filter_map(|i| contacts.get(*i).map(|c| c.lookup.as_str()))
                .collect();
            looks.iter().enumerate().any(|(i, a)| {
                looks
                    .iter()
                    .skip(i + 1)
                    .any(|b| apart.get(&pair(a, b)).and_then(|v| v.as_bool()) != Some(true))
            })
        })
        .collect()
}

/// Every digit in a number (`talk::numbers::digits` keeps only the last nine).
fn all_digits(number: &str) -> String {
    number.chars().filter(char::is_ascii_digit).collect()
}

/// Whether a contact is one of a kind (`country_code`: the SIM's, "61").
pub fn is(kind: &str, c: &PhoneContact, country_code: &str) -> bool {
    let p = &c.contact;
    match kind {
        "no_code" => p.phones.iter().any(|n| {
            let t = n.value.trim();
            let d = all_digits(t);
            !t.starts_with('+')
                && d.starts_with('0')
                && !d.starts_with("00")
                && d.len() >= 9
                && country_code != "1"
        }),
        "no_name" => {
            [&p.given, &p.family, &p.middle, &p.nickname, &p.company]
                .iter()
                .all(|s| s.trim().is_empty())
                && !p.phones.is_empty()
        }
        "bad" => p.phones.iter().any(|n| {
            let d = all_digits(&n.value);
            d.len() < 3 || d.len() > 15
        }),
        "empty" => p.phones.is_empty() && p.emails.is_empty() && p.addresses.is_empty(),
        _ => false,
    }
}

/// Each kind's count (`doubled`: the duplicate groups left).
pub fn counts(
    contacts: &[PhoneContact],
    doubled: usize,
    country_code: &str,
) -> Vec<(&'static str, usize)> {
    KINDS
        .iter()
        .map(|k| {
            (
                *k,
                if *k == "doubled" {
                    doubled
                } else {
                    contacts.iter().filter(|c| is(k, c, country_code)).count()
                },
            )
        })
        .collect()
}

/// Whether the banner shows: on, something doubled up, and not seen in the last 30 days.
pub fn banner(k: &Kept, doubled: usize, now: i64) -> bool {
    if !k.on(SUGGEST) || doubled == 0 {
        return false;
    }
    let seen = k.get(talk::settings::MAIN, SEEN).and_then(|v| v.as_i64());
    seen.is_none_or(|s| now - s >= AGAIN_MS || s > now)
}

/// The banner's line: "3 contacts look doubled up".
pub fn banner_words(doubled: usize) -> (String, String) {
    (
        if doubled == 1 {
            w("talk_tidy_one_doubled")
        } else {
            fill("talk_tidy_doubled_count", &[&doubled.to_string()])
        },
        w("talk_tidy_banner_line"),
    )
}

/// The Tidy up page.
pub fn page(counts: &[(&str, usize)], region: &str) -> ListPage {
    ListPage {
        kind: KIND.into(),
        title: w("talk_tidy_up"),
        header: w("talk_tidy_line"),
        empty: w("talk_tidy_none"),
        items: counts
            .iter()
            .filter(|(_, n)| *n > 0)
            .map(|(kind, n)| Item {
                tap: format!("tidy_open:{kind}"),
                title: w(&format!("talk_tidy_{kind}")),
                line: fill(&format!("talk_tidy_{kind}_line"), &[region]),
                note: n.to_string(),
                ..Item::default()
            })
            .collect(),
        menu: vec![MenuRow {
            title: w("talk_tidy_not_now"),
            act: "tidy_later".into(),
            danger: false,
        }],
        ..ListPage::default()
    }
}

/// One kind's people: tap opens the contact, to change or delete it by hand.
pub fn list(
    kind: &str,
    contacts: &[PhoneContact],
    country_code: &str,
    surname_first: bool,
) -> ListPage {
    ListPage {
        kind: KIND_LIST.into(),
        title: w(&format!("talk_tidy_{kind}")),
        header: w("talk_tidy_list_line"),
        empty: w("talk_tidy_none"),
        items: contacts
            .iter()
            .filter(|c| is(kind, c, country_code))
            .map(|c| {
                let name = c.contact.display(surname_first);
                let number = c
                    .contact
                    .phones
                    .first()
                    .map(|p| p.value.clone())
                    .unwrap_or_default();
                Item {
                    tap: format!("contact:{}", c.lookup),
                    title: if name.trim().is_empty() {
                        talk::numbers::format_au(&number)
                    } else {
                        name.clone()
                    },
                    line: talk::numbers::format_au(&number),
                    person: name,
                    number,
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use talk::records::{Contact, Labelled};

    fn person(lookup: &str, given: &str, number: &str) -> PhoneContact {
        PhoneContact {
            lookup: lookup.into(),
            contact: Contact {
                given: given.into(),
                phones: if number.is_empty() {
                    Vec::new()
                } else {
                    vec![Labelled {
                        value: number.into(),
                        ..Labelled::default()
                    }]
                },
                ..Contact::default()
            },
            ..PhoneContact::default()
        }
    }

    #[test]
    fn suggestions_only_and_not_the_same_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let all = vec![
            person("a", "Sam", "0491 570 113"),
            person("b", "Sam", "+61 491 570 113"),
            person("c", "", "0491 570 156"),
            person("d", "Leo", "12"),
            person("e", "Empty", ""),
        ];
        let c = counts(&all, 1, "61");
        assert_eq!(
            c,
            vec![
                ("doubled", 1),
                ("no_code", 2),
                ("no_name", 1),
                ("bad", 1),
                ("empty", 1)
            ]
        );
        assert_eq!(still_doubled(&k, &all, vec![vec![0, 1]]).len(), 1);
        not_same(&mut k, &["a".into(), "b".into()]);
        assert!(still_doubled(&k, &all, vec![vec![0, 1]]).is_empty());
        assert!(banner(&k, 1, 1_000));
        assert!(k.set(talk::settings::MAIN, SEEN, json!(1_000)));
        assert!(!banner(&k, 1, 2_000));
        assert!(banner(&k, 1, 1_000 + AGAIN_MS));
        assert!(!banner(&k, 0, 1_000 + AGAIN_MS));
        assert_eq!(page(&c, "Australia").items.len(), 5);
        assert_eq!(list("empty", &all, "61", false).items.len(), 1);
    }
}
