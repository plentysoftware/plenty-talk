//! The four apps from one codebase (design handover §3). The app knows which it is from its package name, so one
//! library serves all four.

/// One of the four apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flavour {
    /// Plenty Talk: calls, texts and contacts.
    Talk,
    /// Plenty Phone: calls and contacts.
    Phone,
    /// Plenty Messages: texts and contacts.
    Messages,
    /// Plenty Contacts: contacts only.
    Contacts,
}

/// A bottom tab. The names are 0.20.4's (`TalkTab`), kept in `talk_start_tab`, `talk_hidden_tabs` and
/// `talk_last_tab`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    /// Calls.
    Calls,
    /// Messages.
    Messages,
    /// Contacts.
    Contacts,
}

impl Tab {
    /// The name 0.20.4 keeps.
    pub fn name(self) -> &'static str {
        match self {
            Tab::Calls => "CALLS",
            Tab::Messages => "MESSAGES",
            Tab::Contacts => "CONTACTS",
        }
    }

    /// From a kept name.
    pub fn from_name(name: &str) -> Option<Tab> {
        match name {
            "CALLS" => Some(Tab::Calls),
            "MESSAGES" => Some(Tab::Messages),
            "CONTACTS" => Some(Tab::Contacts),
            _ => None,
        }
    }
}

/// An `#RRGGBB` colour as a number.
pub type Rgb = u32;

impl Flavour {
    /// All four, in the family's order for the shared private contacts' home (Talk, Contacts, Phone, Messages).
    pub const HOME_ORDER: [Flavour; 4] = [
        Flavour::Talk,
        Flavour::Contacts,
        Flavour::Phone,
        Flavour::Messages,
    ];

    /// From the package name (`org.plentysoftware.talk`, `.phone`, `.messages`, `.contacts`, each perhaps with
    /// `.debug`). Anything else is Talk.
    pub fn from_package(package: &str) -> Flavour {
        let base = package.strip_suffix(".debug").unwrap_or(package);
        match base.rsplit('.').next() {
            Some("phone") => Flavour::Phone,
            Some("messages") => Flavour::Messages,
            Some("contacts") => Flavour::Contacts,
            _ => Flavour::Talk,
        }
    }

    /// The short id: `talk`, `phone`, `messages`, `contacts` (the backup file names, `plenty-<id>-…zip`).
    pub fn id(self) -> &'static str {
        match self {
            Flavour::Talk => "talk",
            Flavour::Phone => "phone",
            Flavour::Messages => "messages",
            Flavour::Contacts => "contacts",
        }
    }

    /// The package name.
    pub fn package(self, debug: bool) -> String {
        let base = format!("org.plentysoftware.{}", self.id());
        if debug {
            base + ".debug"
        } else {
            base
        }
    }

    /// The full name.
    pub fn name(self) -> &'static str {
        match self {
            Flavour::Talk => "Plenty Talk",
            Flavour::Phone => "Plenty Phone",
            Flavour::Messages => "Plenty Messages",
            Flavour::Contacts => "Plenty Contacts",
        }
    }

    /// The home-screen name (family answer 9: the short name in the Settings header too).
    pub fn short_name(self) -> &'static str {
        match self {
            Flavour::Talk => "Talk",
            Flavour::Phone => "Phone",
            Flavour::Messages => "Messages",
            Flavour::Contacts => "Contacts",
        }
    }

    /// The tabs the app has, in order (Contacts has none: group chips do the switching).
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Flavour::Talk => &[Tab::Calls, Tab::Messages, Tab::Contacts],
            Flavour::Phone => &[Tab::Calls, Tab::Contacts],
            Flavour::Messages => &[Tab::Messages, Tab::Contacts],
            Flavour::Contacts => &[],
        }
    }

    /// Whether the app has calls (the phone role, the call screens, call history).
    pub fn calls(self) -> bool {
        matches!(self, Flavour::Talk | Flavour::Phone)
    }

    /// Whether the app has texts (the texting role, conversations).
    pub fn texting(self) -> bool {
        matches!(self, Flavour::Talk | Flavour::Messages)
    }

    /// The app colour and the accent (handover §3).
    pub fn colours(self) -> (Rgb, Rgb) {
        match self {
            Flavour::Talk => (0x13233F, 0x17A35B),
            Flavour::Phone => (0x0E4A4A, 0xFFD166),
            Flavour::Messages => (0x1E4FB3, 0xFFB703),
            Flavour::Contacts => (0xC0265E, 0xFFC23D),
        }
    }

    /// The tabs shown: the app's own minus the hidden ones, never none (the first stays).
    pub fn shown_tabs(self, hidden: &[Tab]) -> Vec<Tab> {
        let all = self.tabs();
        let shown: Vec<Tab> = all
            .iter()
            .copied()
            .filter(|t| !hidden.contains(t))
            .collect();
        if shown.is_empty() {
            all.iter().copied().take(1).collect()
        } else {
            shown
        }
    }

    /// The tab to open on: `talk_start_tab` (empty or `last_used`: where it was left), as 0.20.4's `TalkConfig`
    /// (a missing setting is the first tab). Only a shown tab.
    pub fn start_tab(self, start: Option<&str>, last: Option<&str>, hidden: &[Tab]) -> Option<Tab> {
        let shown = self.shown_tabs(hidden);
        let first = shown.first().copied();
        let pick = match start {
            None => first,
            Some("") | Some("last_used") => last.and_then(Tab::from_name).or(first),
            Some(name) => Tab::from_name(name).or(first),
        };
        pick.filter(|t| shown.contains(t)).or(first)
    }

    /// The roles the default-app step asks for (handover §8.1): (phone, texting).
    pub fn roles(self) -> (bool, bool) {
        (self.calls(), self.texting())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_itself_from_the_package() {
        assert_eq!(
            Flavour::from_package("org.plentysoftware.talk"),
            Flavour::Talk
        );
        assert_eq!(
            Flavour::from_package("org.plentysoftware.phone.debug"),
            Flavour::Phone
        );
        assert_eq!(
            Flavour::from_package("org.plentysoftware.messages"),
            Flavour::Messages
        );
        assert_eq!(
            Flavour::from_package("org.plentysoftware.contacts.debug"),
            Flavour::Contacts
        );
        assert_eq!(Flavour::from_package("something"), Flavour::Talk);
        assert_eq!(
            Flavour::Phone.package(true),
            "org.plentysoftware.phone.debug"
        );
    }

    #[test]
    fn tabs_and_roles() {
        assert_eq!(Flavour::Talk.tabs().len(), 3);
        assert_eq!(Flavour::Phone.tabs(), &[Tab::Calls, Tab::Contacts]);
        assert!(Flavour::Contacts.tabs().is_empty());
        assert_eq!(Flavour::Contacts.roles(), (false, false));
        assert_eq!(Flavour::Messages.roles(), (false, true));
        // every tab hidden: the first stays
        assert_eq!(
            Flavour::Talk.shown_tabs(&[Tab::Calls, Tab::Messages, Tab::Contacts]),
            vec![Tab::Calls]
        );
    }

    #[test]
    fn opens_on_the_right_tab() {
        let f = Flavour::Talk;
        assert_eq!(f.start_tab(None, None, &[]), Some(Tab::Calls));
        assert_eq!(
            f.start_tab(Some("CONTACTS"), None, &[]),
            Some(Tab::Contacts)
        );
        assert_eq!(
            f.start_tab(Some("last_used"), Some("MESSAGES"), &[]),
            Some(Tab::Messages)
        );
        assert_eq!(
            f.start_tab(Some(""), Some("MESSAGES"), &[]),
            Some(Tab::Messages)
        );
        // a hidden start tab: the first shown
        assert_eq!(
            f.start_tab(Some("CALLS"), None, &[Tab::Calls]),
            Some(Tab::Messages)
        );
        // Phone has no Messages tab
        assert_eq!(
            Flavour::Phone.start_tab(Some("MESSAGES"), None, &[]),
            Some(Tab::Calls)
        );
        assert_eq!(Flavour::Contacts.start_tab(None, None, &[]), None);
    }
}
