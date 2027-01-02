//! Sending contacts from a conversation (0.25.8; Declan, 2 Jan 2027): the + menu's Contact, or `@` and a name. Before
//! they go, a look at what's in them, with a tick for each part (numbers, emails, addresses, birthdays, the photo),
//! all ticked to start. Private notes never go, nor the contact's groups, star or where it's kept.

use talk::records::{event_type, Contact};

/// The parts that may go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    /// Phone numbers.
    pub numbers: bool,
    /// Email addresses.
    pub emails: bool,
    /// Postal addresses.
    pub addresses: bool,
    /// Birthdays.
    pub birthday: bool,
    /// The photo.
    pub photo: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Parts {
            numbers: true,
            emails: true,
            addresses: true,
            birthday: true,
            photo: true,
        }
    }
}

/// Which parts any of `people` has (only those get a tick to change).
pub fn found(people: &[Contact]) -> Parts {
    Parts {
        numbers: people.iter().any(|c| !c.phones.is_empty()),
        emails: people.iter().any(|c| !c.emails.is_empty()),
        addresses: people.iter().any(|c| !c.addresses.is_empty()),
        birthday: people
            .iter()
            .any(|c| c.dates.iter().any(|d| d.kind == event_type::BIRTHDAY)),
        photo: people.iter().any(|c| c.photo.is_some()),
    }
}

/// The contact as it goes: only the ticked parts, never its notes, groups, star, source or id.
pub fn for_sharing(c: &Contact, p: &Parts) -> Contact {
    let mut out = c.clone();
    out.id = String::new();
    out.notes = String::new();
    out.groups = Vec::new();
    out.starred = false;
    out.source = String::new();
    out.colour = None;
    if !p.numbers {
        out.phones = Vec::new();
    }
    if !p.emails {
        out.emails = Vec::new();
    }
    if !p.addresses {
        out.addresses = Vec::new();
    }
    if !p.birthday {
        out.dates.retain(|d| d.kind != event_type::BIRTHDAY);
    }
    if !p.photo {
        out.photo = None;
    }
    out
}

/// The cards as they go: one vCard for each person (each its own part of the picture message, so any phone shows
/// each as a contact).
pub fn cards(people: &[Contact], p: &Parts) -> Vec<String> {
    people
        .iter()
        .map(|c| talk::vcard::write(&[for_sharing(c, p)], false))
        .collect()
}

/// Whether a picture message's part is a contact card (`text/x-vcard`, `text/vcard`, or a `.vcf` file).
pub fn is_card(content_type: &str, name: &str) -> bool {
    let t = content_type.to_ascii_lowercase();
    t.contains("vcard") || t == "text/directory" || name.to_ascii_lowercase().ends_with(".vcf")
}

/// What a message's contact bubble shows: the name ("Sam Example", or "Sam Example and 2 more") and a line (the
/// first number, or the others' names); none when no contact could be read.
pub fn shown(people: &[Contact]) -> Option<(String, String)> {
    let first = people.first()?;
    let name = first.display(false);
    if people.len() == 1 {
        let line = first
            .phones
            .first()
            .map(|p| talk::numbers::format_au(&p.value))
            .or_else(|| first.emails.first().map(|e| e.value.clone()))
            .unwrap_or_default();
        return Some((name, line));
    }
    let others: Vec<String> = people.iter().skip(1).map(|c| c.display(false)).collect();
    Some((
        crate::fill("talk_card_and_more", &[&name, &others.len().to_string()]),
        others.join(", "),
    ))
}

/// A contact card's words, to copy: the name, then each number, email and address on its own line.
pub fn as_words(c: &Contact) -> String {
    let mut lines = vec![c.display(false)];
    lines.extend(c.phones.iter().map(|x| x.value.clone()));
    lines.extend(c.emails.iter().map(|x| x.value.clone()));
    lines.extend(
        c.addresses
            .iter()
            .map(|a| a.value.clone())
            .filter(|v| !v.is_empty()),
    );
    lines.retain(|l| !l.trim().is_empty());
    lines.join("\n")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use talk::records::{Date, Labelled};

    fn sam() -> Contact {
        Contact {
            id: "12".into(),
            given: "Sam".into(),
            family: "Example".into(),
            phones: vec![Labelled {
                value: "0491 570 006".into(),
                kind: 2,
                label: String::new(),
            }],
            emails: vec![Labelled {
                value: "sam@example.com".into(),
                kind: 1,
                label: String::new(),
            }],
            dates: vec![Date {
                value: "1990-03-04".into(),
                kind: event_type::BIRTHDAY,
                label: String::new(),
            }],
            notes: "Owes me $20".into(),
            groups: vec!["Family".into()],
            starred: true,
            photo: Some(vec![1, 2, 3]),
            ..Contact::default()
        }
    }

    #[test]
    fn notes_never_go() {
        let all = for_sharing(&sam(), &Parts::default());
        assert_eq!(all.notes, "");
        assert!(all.groups.is_empty() && !all.starred && all.id.is_empty());
        assert_eq!(all.phones.len(), 1);
        assert!(all.photo.is_some());
        let card = cards(&[sam()], &Parts::default()).join("");
        assert!(!card.contains("Owes me"));
        assert!(card.contains("0491 570 006"));
    }

    #[test]
    fn only_the_ticked_parts() {
        let p = Parts {
            emails: false,
            birthday: false,
            photo: false,
            ..Parts::default()
        };
        let c = for_sharing(&sam(), &p);
        assert!(c.emails.is_empty() && c.dates.is_empty() && c.photo.is_none());
        assert_eq!(c.phones.len(), 1);
        let f = found(&[sam()]);
        assert!(f.numbers && f.emails && f.birthday && f.photo && !f.addresses);
        assert_eq!(cards(&[sam(), sam()], &p).len(), 2);
    }

    #[test]
    fn cards_in_messages() {
        assert!(is_card("text/x-vCard", ""));
        assert!(is_card("text/vcard", ""));
        assert!(is_card("application/octet-stream", "Sam.VCF"));
        assert!(!is_card("image/jpeg", "a.jpg"));
        assert_eq!(shown(&[]), None);
        let (name, line) = shown(&[sam()]).unwrap();
        assert_eq!(name, "Sam Example");
        assert!(line.contains("570"));
        let (name, line) = shown(&[sam(), sam()]).unwrap();
        assert_eq!(
            (name.as_str(), line.as_str()),
            ("Sam Example and 1 more", "Sam Example")
        );
    }

    #[test]
    fn words_to_copy() {
        assert_eq!(
            as_words(&sam()),
            "Sam Example\n0491 570 006\nsam@example.com"
        );
    }
}
