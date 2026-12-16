//! Contact groups' sharing, as 0.20.4 keeps it (`ContactGroups.kt`, settings file `plenty_contact_groups`): `shares`
//! is a JSON object, group name → share (`private`, `household`, `household:view;<id>=edit`, `people:<id>=edit,…`;
//! the shared `Sharing` format), and `local` is a set of group names kept on this phone (never sent).

use std::collections::BTreeMap;

use serde_json::{Map, Value};

/// Who can edit.
pub const EDIT: &str = "edit";
/// Who can only see.
pub const VIEW: &str = "view";
/// Only you.
pub const PRIVATE: &str = "private";

/// What kind of share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Only you.
    Private,
    /// The household.
    Household,
    /// Some people.
    People,
}

/// A share, read (`Sharing.Spec`). `rights` keeps the written order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// What kind.
    pub kind: Kind,
    /// Household: what everyone can do.
    pub everyone: String,
    /// Person id → edit or view (household: only the exceptions).
    pub rights: Vec<(String, String)>,
}

impl Spec {
    fn private() -> Spec {
        Spec {
            kind: Kind::Private,
            everyone: VIEW.into(),
            rights: Vec::new(),
        }
    }

    /// Whether it's shared with anyone.
    pub fn is_shared(&self) -> bool {
        self.kind != Kind::Private
    }

    /// What a person can do: edit, view or nothing.
    pub fn right_of(&self, person: Option<&str>) -> Option<String> {
        let own = || {
            person.and_then(|p| {
                self.rights
                    .iter()
                    .find(|(id, _)| id == p)
                    .map(|(_, r)| r.clone())
            })
        };
        match self.kind {
            Kind::Household => own().or_else(|| Some(self.everyone.clone())),
            Kind::People => own(),
            Kind::Private => None,
        }
    }
}

fn parts(s: &str, default: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for p in s.split(',').filter(|p| !p.trim().is_empty()) {
        let (id, r) = p.split_once('=').unwrap_or((p, ""));
        if id.is_empty() {
            continue;
        }
        let right = if r == VIEW || r == EDIT { r } else { default };
        if let Some(slot) = out.iter_mut().find(|(k, _)| k == id) {
            slot.1 = right.to_string();
        } else {
            out.push((id.to_string(), right.to_string()));
        }
    }
    out
}

/// Reads a share (`Sharing.parse`).
pub fn parse(share: Option<&str>) -> Spec {
    let raw = share.unwrap_or(PRIVATE);
    let (base0, extra) = raw.split_once(';').unwrap_or((raw, ""));
    let (base, view) = match base0.strip_suffix(":view") {
        Some(b) => (b, true),
        None => (base0, false),
    };
    let dflt = if view { VIEW } else { EDIT };
    if base == "household" {
        return Spec {
            kind: Kind::Household,
            everyone: dflt.into(),
            rights: parts(extra, dflt),
        };
    }
    if let Some(people) = base.strip_prefix("people:") {
        let m = parts(people, dflt);
        if m.is_empty() {
            return Spec::private();
        }
        return Spec {
            kind: Kind::People,
            everyone: VIEW.into(),
            rights: m,
        };
    }
    Spec::private()
}

/// Writes a share (`Sharing.format`).
pub fn format(s: &Spec) -> String {
    match s.kind {
        Kind::Private => PRIVATE.into(),
        Kind::Household => {
            let ex: Vec<String> = s
                .rights
                .iter()
                .filter(|(_, r)| *r != s.everyone)
                .map(|(k, r)| format!("{k}={r}"))
                .collect();
            let mut out = String::from("household");
            if s.everyone == VIEW {
                out.push_str(":view");
            }
            if !ex.is_empty() {
                out.push(';');
                out.push_str(&ex.join(","));
            }
            out
        }
        Kind::People => {
            if s.rights.is_empty() {
                PRIVATE.into()
            } else {
                let p: Vec<String> = s.rights.iter().map(|(k, r)| format!("{k}={r}")).collect();
                format!("people:{}", p.join(","))
            }
        }
    }
}

/// Where a group is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// On this phone only (never sent).
    Device,
    /// Your account (private on Plenty Connect).
    Account,
    /// Shared with the household or some people.
    Family,
}

/// The groups' sharing, as kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Groups {
    /// Group name → share.
    pub shares: BTreeMap<String, String>,
    /// Groups kept on this phone.
    pub local: Vec<String>,
}

impl Groups {
    /// From the kept `shares` JSON and `local` set (a bad `shares` is none).
    pub fn read(shares: Option<&str>, local: &[String]) -> Groups {
        let shares = match shares.map(serde_json::from_str::<Value>) {
            Some(Ok(Value::Object(o))) => o
                .into_iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                .collect(),
            _ => BTreeMap::new(),
        };
        Groups {
            shares,
            local: local.to_vec(),
        }
    }

    /// `shares` as kept.
    pub fn shares_json(&self) -> String {
        let m: Map<String, Value> = self
            .shares
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        Value::Object(m).to_string()
    }

    /// A group's share.
    pub fn share_of(&self, group: &str) -> String {
        self.shares
            .get(group)
            .cloned()
            .unwrap_or_else(|| PRIVATE.into())
    }

    /// Whether a group is kept on this phone.
    pub fn is_local(&self, group: &str) -> bool {
        self.local.iter().any(|g| g == group)
    }

    /// Where a group is kept.
    pub fn place_of(&self, group: &str) -> Place {
        if self.is_local(group) {
            Place::Device
        } else if parse(Some(&self.share_of(group))).is_shared() {
            Place::Family
        } else {
            Place::Account
        }
    }

    /// Sets where a group is kept and how it's shared (`ContactGroups.set`).
    pub fn set(&mut self, group: &str, share: &str, place: Place) {
        self.local.retain(|g| g != group);
        if place == Place::Device {
            self.local.push(group.to_string());
        }
        if place == Place::Family && parse(Some(share)).is_shared() {
            self.shares.insert(group.to_string(), share.to_string());
        } else {
            self.shares.remove(group);
        }
    }

    /// The groups shared with anyone.
    pub fn shared(&self) -> Vec<String> {
        self.shares
            .iter()
            .filter(|(_, v)| parse(Some(v)).is_shared())
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// A contact in these (shared) groups: shared with everyone any of them is, each person's best right
    /// (`ContactGroups.shareFor`). `people`: everyone on the server you can share with.
    pub fn share_for(&self, groups: &[String], people: &[String]) -> String {
        let specs: Vec<Spec> = groups
            .iter()
            .map(|g| parse(Some(&self.share_of(g))))
            .filter(Spec::is_shared)
            .collect();
        match specs.as_slice() {
            [] => return PRIVATE.into(),
            [one] => return format(one),
            _ => {}
        }
        fn best(a: Option<String>, b: Option<String>) -> Option<String> {
            if a.as_deref() == Some(EDIT) || b.as_deref() == Some(EDIT) {
                Some(EDIT.into())
            } else {
                a.or(b)
            }
        }
        let mut everyone_ids: Vec<String> = people.to_vec();
        for s in &specs {
            for (id, _) in &s.rights {
                if !everyone_ids.contains(id) {
                    everyone_ids.push(id.clone());
                }
            }
        }
        let house: Vec<&Spec> = specs.iter().filter(|s| s.kind == Kind::Household).collect();
        if !house.is_empty() {
            let everyone = house
                .iter()
                .map(|s| Some(s.everyone.clone()))
                .reduce(best)
                .flatten()
                .unwrap_or_else(|| VIEW.into());
            let rights: Vec<(String, String)> = everyone_ids
                .iter()
                .map(|p| {
                    let r = specs
                        .iter()
                        .map(|s| s.right_of(Some(p)))
                        .fold(None, best)
                        .unwrap_or_else(|| everyone.clone());
                    (p.clone(), r)
                })
                .filter(|(_, r)| *r != everyone)
                .collect();
            format(&Spec {
                kind: Kind::Household,
                everyone,
                rights,
            })
        } else {
            let rights: Vec<(String, String)> = everyone_ids
                .iter()
                .filter_map(|p| {
                    specs
                        .iter()
                        .map(|s| s.right_of(Some(p)))
                        .fold(None, best)
                        .map(|r| (p.clone(), r))
                })
                .collect();
            format(&Spec {
                kind: Kind::People,
                everyone: VIEW.into(),
                rights,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_read_and_write_as_the_shared_code() {
        for s in [
            "private",
            "household",
            "household:view",
            "household:view;emily=edit",
            "people:emily=edit,dad=view",
        ] {
            assert_eq!(format(&parse(Some(s))), s);
        }
        assert_eq!(format(&parse(Some("people:"))), "private");
        assert_eq!(format(&parse(None)), "private");
        assert_eq!(format(&parse(Some("odd"))), "private");
        assert_eq!(
            parse(Some("household:view;emily=edit")).right_of(Some("dad")),
            Some(VIEW.into())
        );
    }

    #[test]
    fn a_contact_in_two_shared_groups_gets_the_best_of_both() {
        let mut g = Groups::default();
        g.set("Family", "household:view", Place::Family);
        g.set("Emily", "people:emily=edit", Place::Family);
        g.set("Mine", "private", Place::Device);
        assert_eq!(g.place_of("Mine"), Place::Device);
        assert_eq!(g.place_of("Family"), Place::Family);
        assert_eq!(g.place_of("Other"), Place::Account);
        let people = vec!["emily".to_string(), "dad".to_string()];
        assert_eq!(
            g.share_for(&["Family".into(), "Emily".into()], &people),
            "household:view;emily=edit"
        );
        assert_eq!(g.share_for(&["Emily".into()], &people), "people:emily=edit");
        assert_eq!(g.share_for(&[], &people), "private");
        let mut p = Groups::default();
        p.set("A", "people:emily=view", Place::Family);
        p.set("B", "people:dad=edit,emily=edit", Place::Family);
        assert_eq!(
            p.share_for(&["A".into(), "B".into()], &people),
            "people:emily=edit,dad=edit"
        );
        assert_eq!(g.shared(), vec!["Family".to_string(), "Emily".to_string()]);
    }

    #[test]
    fn kept_shares_round_trip() {
        let g = Groups::read(Some(r#"{"Family":"household","Bad":5}"#), &["Mine".into()]);
        assert_eq!(g.shares_json(), r#"{"Family":"household"}"#);
        assert!(g.is_local("Mine"));
        assert!(Groups::read(Some("junk"), &[]).shares.is_empty());
    }
}
