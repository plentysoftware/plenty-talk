//! The chips under the newest text that came in (X11, rebuilt in 0.25.8; Declan, 2 Jan 2027: a missed call offered
//! Add to calendar, and Copy sometimes took a card's digits). Found on this phone only, never sent anywhere.
//!
//! - **Copy a code:** [`talk::codes`]'s scoring: one chip for one clear winner, a chip for each likely code when
//!   it's unclear (never joined), never a card's last digits.
//! - **Copy a link:** one chip for each link inside the words ([`talk::links`]); none when the text is only a link.
//! - **Add to calendar:** only when [`talk::events`] is fairly sure, with its title, day, times and place filled in;
//!   never on a text with a code.
//! - **Open in Maps, Add to To Do, Save to Notes:** Plenty Core's finder, as before (its day chip is replaced by
//!   the one above).

use plenty_ui::suggest::{self as core, Kind};
use talk::events::Event;

use crate::{fill, w};

/// What a chip does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Puts these words on the clipboard (a code or a link).
    Copy(String),
    /// Offers the event to the phone's calendar apps.
    Calendar(Event),
    /// Opens the place in Maps.
    Maps(String),
    /// Hands the words to To Do.
    Todo(String),
    /// Hands the whole text to Notes.
    Notes(String),
}

/// A chip: what the app gets back when it's tapped, its words, and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// `code:0`, `link:0`, `calendar`, `maps`, `todo`, `notes`.
    pub id: String,
    /// "Copy 2123", "Copy example.com/…", "Add to calendar · Sat 9 Jan, 7pm".
    pub label: String,
    /// What tapping it does.
    pub action: Action,
}

/// Who a text is from, and when it's read: the name Talk shows (a contact's, or a business's), whether it's a
/// business's (a short code or a name, not a saved contact), the phone's clock (ms since 1970) and how far it is
/// ahead of UTC (ms).
#[derive(Debug, Clone, Copy)]
pub struct From<'a> {
    /// The name shown, or "" (a group: who said it isn't known here).
    pub name: &'a str,
    /// A business's text.
    pub business: bool,
    /// Now, ms since 1970.
    pub now_ms: i64,
    /// The phone's offset from UTC, ms.
    pub offset_ms: i64,
}

/// Whether a text's sender is a business: not a saved contact, and a name ("CommBank") or a short number.
pub fn business(address: &str, saved: bool) -> bool {
    !saved
        && (address.chars().any(char::is_alphabetic) || talk::numbers::digits(address).len() <= 8)
}

/// The chips for a text. `codes_on` is Settings › Messages' Copy button for codes.
pub fn offers(text: &str, from: From<'_>, codes_on: bool) -> Vec<Offer> {
    let mut out = Vec::new();
    if text.trim().is_empty() {
        return out;
    }
    let codes = if codes_on && text.chars().count() <= 600 {
        talk::codes::codes(text)
    } else {
        Vec::new()
    };
    for (i, c) in codes.iter().enumerate() {
        out.push(Offer {
            id: format!("code:{i}"),
            label: fill("talk_copy_code", &[c]),
            action: Action::Copy(c.clone()),
        });
    }
    if codes.is_empty() {
        if let Some(e) = event_in(text, from) {
            out.push(Offer {
                id: "calendar".into(),
                label: fill("talk_add_event", &[&talk::events::when_words(&e)]),
                action: Action::Calendar(e),
            });
        }
    }
    for (i, l) in talk::links::links(text).into_iter().enumerate() {
        out.push(Offer {
            id: format!("link:{i}"),
            label: fill("talk_copy_link", &[&l.short]),
            action: Action::Copy(l.link),
        });
    }
    let found = core::find(text);
    let first = |k: Kind| found.iter().find(|f| f.kind == k).map(|f| f.words.clone());
    if codes.is_empty() {
        if let Some(p) = first(Kind::Place) {
            out.push(Offer {
                id: "maps".into(),
                label: w("talk_open_in_maps"),
                action: Action::Maps(p),
            });
        }
        if let Some(t) = first(Kind::Task) {
            out.push(Offer {
                id: "todo".into(),
                label: w("talk_add_to_todo"),
                action: Action::Todo(t),
            });
        }
        if first(Kind::Note).is_some() {
            out.push(Offer {
                id: "notes".into(),
                label: w("talk_save_to_notes"),
                action: Action::Notes(text.to_string()),
            });
        }
    }
    out
}

/// The event in a text, on the phone's clock.
fn event_in(text: &str, from: From<'_>) -> Option<Event> {
    let here = from.offset_ms.div_euclid(60_000);
    let now = (from.now_ms + from.offset_ms).div_euclid(60_000);
    talk::events::find(text, from.name, from.business, now, here)
}

/// An event's start and end as the calendar keeps them (ms since 1970): a timed one in UTC from the phone's clock, an
/// all-day one from midnight UTC on its day to midnight UTC after it (as Android's calendar keeps one).
pub fn event_ms(e: &Event, offset_ms: i64) -> (i64, i64) {
    if e.all_day {
        let day = e.start.div_euclid(24 * 60);
        let start = day * 86_400_000;
        let days = ((e.end - e.start) / (24 * 60)).max(1);
        (start, start + days * 86_400_000)
    } else {
        (e.start * 60_000 - offset_ms, e.end * 60_000 - offset_ms)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // Brisbane: 10 hours ahead of UTC
    const HERE: i64 = 600 * 60_000;

    // Sat 2 Jan 2027, 10:00am in Brisbane
    fn from(name: &str, business: bool) -> From<'_> {
        let now_ms = talk::events::days_from(2027, 1, 2) * 86_400_000 + 10 * 3_600_000 - HERE;
        From {
            name,
            business,
            now_ms,
            offset_ms: HERE,
        }
    }

    fn ids(text: &str, f: From<'_>) -> Vec<(String, String)> {
        offers(text, f, true)
            .into_iter()
            .map(|o| (o.id, o.label))
            .collect()
    }

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.to_string(), b.to_string())
    }

    #[test]
    fn a_missed_call_has_no_calendar() {
        let f = from("", true);
        assert!(ids(
            "You missed a call from Janet Martin at 10:30am. Call back on 0400 000 000",
            f
        )
        .iter()
        .all(|(id, _)| id != "calendar"));
        assert!(ids("Missed call from 0400 000 000 at 10:30 tomorrow", f)
            .iter()
            .all(|(id, _)| id != "calendar"));
    }

    #[test]
    fn a_code_is_the_code() {
        let f = from("Bank", true);
        let t = "Here is the security verification code for your bank card for your online purchase. Bank card ending in 0900. Code: 2123";
        assert_eq!(ids(t, f), [pair("code:0", "Copy 2123")]);
        assert!(offers(t, f, false).is_empty());
        let c = offers(t, f, true);
        assert_eq!(
            c.first().map(|o| &o.action),
            Some(&Action::Copy("2123".into()))
        );
    }

    #[test]
    fn links_inside_words() {
        let f = from("Sam", false);
        assert_eq!(
            ids("go check out https://example.com/cool/thing. It's really cool, you should look at it", f),
            [pair("link:0", "Copy example.com/…")]
        );
        assert!(ids("https://example.com/cool/thing", f).is_empty());
    }

    #[test]
    fn events_are_filled_in() {
        let f = from("Northside Dental", true);
        let c = offers(
            "Reminder: your appointment at Northside Dental is Tue 12 Jan at 9:15am. Reply Y to confirm.",
            f,
            true,
        );
        let cal = c.iter().find(|o| o.id == "calendar").unwrap();
        assert_eq!(cal.label, "Add to calendar · Tue 12 Jan, 9:15am");
        let Action::Calendar(e) = &cal.action else {
            unreachable!()
        };
        assert_eq!(e.title, "Appointment – Northside Dental");
        let (s, en) = event_ms(e, HERE);
        let day = talk::events::days_from(2027, 1, 12) * 86_400_000;
        assert_eq!(
            (s, en - s),
            (day + (9 * 60 + 15) * 60_000 - HERE, 30 * 60_000)
        );
        // all day: midnight UTC to midnight UTC
        let c = offers(
            "BBQ at ours Sunday, come over whenever",
            from("Sam", false),
            true,
        );
        let Some(Action::Calendar(e)) = c
            .iter()
            .find(|o| o.id == "calendar")
            .map(|o| o.action.clone())
        else {
            unreachable!()
        };
        let sun = talk::events::days_from(2027, 1, 3) * 86_400_000;
        assert_eq!(event_ms(&e, HERE), (sun, sun + 86_400_000));
        assert_eq!(e.place, "Sam's place");
        // nothing coming up: no chip
        assert!(ids("we had dinner last Friday at 7", from("Sam", false)).is_empty());
    }

    #[test]
    fn businesses() {
        assert!(business("CommBank", false));
        assert!(business("180000", false));
        assert!(!business("0400 000 000", false));
        assert!(!business("180000", true));
    }
}
