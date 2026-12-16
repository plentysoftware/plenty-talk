//! Find duplicates (Contacts settings, a contact's ⋮): contacts that are the same person, by today's rule for
//! contacts coming back (`TalkRestore.key`: the name and the numbers, or the emails), and a merge that keeps
//! everything (the rest go to the bin).

use std::collections::BTreeMap;

use crate::records::Contact;

/// Groups of contacts (their places in the list) that are the same person; only groups of two or more.
pub fn find(contacts: &[Contact]) -> Vec<Vec<usize>> {
    let mut by_key: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, c) in contacts.iter().enumerate() {
        let k = c.match_key();
        // nothing to tell them apart by: never put together
        if k.starts_with('\u{0}') || k.ends_with('\u{0}') {
            continue;
        }
        by_key.entry(k).or_default().push(i);
    }
    by_key.into_values().filter(|v| v.len() > 1).collect()
}

fn add_unique<T: PartialEq + Clone>(to: &mut Vec<T>, from: &[T]) {
    for x in from {
        if !to.contains(x) {
            to.push(x.clone());
        }
    }
}

/// Merges `others` into `kept`: every number, email, address, date, website, group and messaging account once;
/// empty name parts, notes, company and photo filled from the others; starred if any was; the kept one's colour
/// wins (handover §6.1), else the first other's.
pub fn merge(kept: &Contact, others: &[&Contact]) -> Contact {
    let mut m = kept.clone();
    for o in others {
        let fill = |a: &mut String, b: &String| {
            if a.trim().is_empty() {
                *a = b.clone();
            }
        };
        fill(&mut m.prefix, &o.prefix);
        fill(&mut m.given, &o.given);
        fill(&mut m.middle, &o.middle);
        fill(&mut m.family, &o.family);
        fill(&mut m.suffix, &o.suffix);
        fill(&mut m.nickname, &o.nickname);
        fill(&mut m.company, &o.company);
        fill(&mut m.job, &o.job);
        fill(&mut m.relation, &o.relation);
        if m.notes.trim().is_empty() {
            m.notes = o.notes.clone();
        } else if !o.notes.trim().is_empty() && !m.notes.contains(o.notes.trim()) {
            m.notes = format!("{}\n{}", m.notes, o.notes);
        }
        for p in &o.phones {
            if !m
                .phones
                .iter()
                .any(|x| crate::numbers::same(&x.value, &p.value))
            {
                m.phones.push(p.clone());
            }
        }
        for e in &o.emails {
            if !m
                .emails
                .iter()
                .any(|x| x.value.trim().eq_ignore_ascii_case(e.value.trim()))
            {
                m.emails.push(e.clone());
            }
        }
        add_unique(&mut m.addresses, &o.addresses);
        add_unique(&mut m.dates, &o.dates);
        add_unique(&mut m.websites, &o.websites);
        add_unique(&mut m.ims, &o.ims);
        add_unique(&mut m.groups, &o.groups);
        add_unique(&mut m.unknown, &o.unknown);
        m.starred |= o.starred;
        if m.photo.is_none() {
            m.photo = o.photo.clone();
        }
        if m.colour.is_none() {
            m.colour = o.colour.clone();
        }
        if m.ringtone.is_none() {
            m.ringtone = o.ringtone.clone();
        }
    }
    m
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::records::Labelled;

    fn c(given: &str, number: &str) -> Contact {
        Contact {
            given: given.into(),
            phones: vec![Labelled {
                value: number.into(),
                kind: 2,
                label: String::new(),
            }],
            ..Contact::default()
        }
    }

    #[test]
    fn same_person_found() {
        let list = vec![
            c("Sam", "0400 111 222"),
            c("Jo", "0400 333 444"),
            c("sam", "+61 400 111 222"),
            Contact::default(),
            Contact::default(),
        ];
        assert_eq!(find(&list), vec![vec![0, 2]]);
    }

    #[test]
    fn merging_keeps_everything() {
        let mut a = c("Sam", "0400 111 222");
        a.colour = Some("#E8735A".into());
        let mut b = c("Sam", "+61400111222");
        b.family = "Smith".into();
        b.phones.push(Labelled {
            value: "07 4700 1234".into(),
            kind: 1,
            label: String::new(),
        });
        b.starred = true;
        b.colour = Some("#000000".into());
        let m = merge(&a, &[&b]);
        assert_eq!(m.family, "Smith");
        assert_eq!(m.phones.len(), 2);
        assert!(m.starred);
        assert_eq!(m.colour.as_deref(), Some("#E8735A"));
    }
}
