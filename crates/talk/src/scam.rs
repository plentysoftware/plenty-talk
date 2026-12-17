//! Scam call and scam text checks (Declan, 16 December 2026, answer 12), done on the phone so numbers never leave
//! it:
//!
//! - **No downloaded list** (Declan, 17 December 2026): only the person's own reports and the patterns. No free list
//!   covers Australian numbers, so nothing is fetched.
//! - **The person's own reports** ("This is a scam"), synced through Plenty Connect, and **Not a scam** per number
//!   (this phone's own), matched by today's rule (the last nine digits).
//! - **Patterns:** numbers on the international networks scammers use for one-ring calls, and texts with a link and
//!   the wording scam texts use. These say "Suspicious number"; a reported number says "Potential scam".

use crate::numbers;

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing known.
    Clear,
    /// "Suspicious number": a pattern scammers use.
    Suspicious(Why),
    /// "Potential scam": reported by the person.
    Scam(Why),
}

/// Why (for the words under the label).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// You reported it.
    Reported,
    /// An international network used for one-ring scams.
    Network,
    /// The number looks like your own (spoofed).
    LooksLikeYours,
    /// A text with a link and scam wording.
    TextPattern,
}

/// A number in full: `+` and digits. A national number takes the phone's country
/// code (`61` in Australia: "0412 345 678" → "+61412345678"; `1` in the US and Canada: "202-555-0123" →
/// "+12025550123").
pub fn full(number: &str, country_code: &str) -> Option<String> {
    let t = number.trim();
    let d: String = t.chars().filter(char::is_ascii_digit).collect();
    if d.len() < 6 {
        return None;
    }
    if t.starts_with('+') {
        return Some(format!("+{d}"));
    }
    if let Some(intl) = d.strip_prefix("0011") {
        return Some(format!("+{intl}"));
    }
    if let Some(intl) = d.strip_prefix("00") {
        return Some(format!("+{intl}"));
    }
    match country_code {
        "1" => {
            if d.len() == 11 && d.starts_with('1') {
                Some(format!("+{d}"))
            } else if d.len() == 10 {
                Some(format!("+1{d}"))
            } else {
                None
            }
        }
        cc => {
            let national = d.strip_prefix('0').unwrap_or(&d);
            Some(format!("+{cc}{national}"))
        }
    }
}

/// International networks scammers call from for one-ring calls (satellite and global networks, and the island
/// codes most reported for it).
pub const ONE_RING_CODES: [&str; 9] = [
    "881", "882", "883", "269", "222", "675", "677", "678", "686",
];

/// What the person said about numbers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Own {
    /// "This is a scam" (last nine digits), synced.
    pub reported: Vec<String>,
    /// "Not a scam" (last nine digits), this phone's own.
    pub not_scam: Vec<String>,
}

/// Checks a calling or texting number. `known`: it's one of the person's contacts (contacts are never flagged by a
/// pattern, only by a report). `mine`: this phone's own numbers.
pub fn check_number(
    number: &str,
    country_code: &str,
    own: &Own,
    known: bool,
    mine: &[String],
) -> Verdict {
    let d = numbers::digits(number);
    if d.is_empty() || own.not_scam.contains(&d) {
        return Verdict::Clear;
    }
    if own.reported.contains(&d) {
        return Verdict::Scam(Why::Reported);
    }
    if let Some(f) = full(number, country_code) {
        if !known {
            if let Some(rest) = f.strip_prefix('+') {
                if !rest.starts_with(country_code)
                    && ONE_RING_CODES.iter().any(|c| rest.starts_with(c))
                {
                    return Verdict::Suspicious(Why::Network);
                }
            }
        }
    }
    if !known && mine.iter().any(|m| numbers::same(m, number)) {
        return Verdict::Suspicious(Why::LooksLikeYours);
    }
    Verdict::Clear
}

const SCAM_WORDS: [&str; 22] = [
    "unpaid toll",
    "toll notice",
    "outstanding toll",
    "parcel",
    "delivery failed",
    "redelivery",
    "could not be delivered",
    "account suspended",
    "account has been suspended",
    "account locked",
    "verify your account",
    "update your details",
    "confirm your details",
    "unusual activity",
    "suspicious activity",
    "hi mum",
    "hi mom",
    "hi dad",
    "refund",
    "you have won",
    "claim your",
    "final notice",
];

const SHORTENERS: [&str; 8] = [
    "bit.ly",
    "tinyurl.",
    "t.co/",
    "is.gd",
    "cutt.ly",
    "rb.gy",
    "shorturl.",
    "tiny.cc",
];

fn any_link(lower: &str) -> bool {
    lower.contains("http://")
        || lower.contains("https://")
        || lower.contains("www.")
        || risky_link(lower)
}

/// A link that hides where it goes, or on the cheap domains scam texts use.
fn risky_link(lower: &str) -> bool {
    SHORTENERS.iter().any(|s| lower.contains(s))
        || lower.split_whitespace().any(|w| {
            [".top", ".xyz", ".icu", ".cyou", ".sbs", ".click"]
                .iter()
                .any(|tld| w.ends_with(tld) || w.contains(&format!("{tld}/")))
        })
}

const FAMILY_WORDS: [&str; 3] = ["hi mum", "hi mom", "hi dad"];

/// Checks a text: its number first, then its words (scam wording with a link that hides where it goes, or "Hi
/// Mum"-style wording with any link). A contact's texts are only checked by number.
pub fn check_text(
    number: &str,
    body: &str,
    country_code: &str,
    own: &Own,
    known: bool,
    mine: &[String],
) -> Verdict {
    let v = check_number(number, country_code, own, known, mine);
    if v != Verdict::Clear || known || own.not_scam.contains(&numbers::digits(number)) {
        return v;
    }
    let lower = body.to_lowercase();
    let scam_words = SCAM_WORDS.iter().any(|w| lower.contains(w));
    let family = FAMILY_WORDS.iter().any(|w| lower.contains(w));
    if (risky_link(&lower) && scam_words) || (family && any_link(&lower)) {
        return Verdict::Suspicious(Why::TextPattern);
    }
    Verdict::Clear
}

/// Whether a check says to send the call to voicemail (or the text to Blocked) when "Send scam numbers to
/// voicemail" is on: only numbers the person reported, never a pattern.
pub fn block(v: &Verdict, setting_on: bool) -> bool {
    setting_on && matches!(v, Verdict::Scam(_))
}

/// A report's record for Plenty Connect (private, collection `scam-reports`): the last nine digits and when.
pub fn report_record(number: &str, at: i64) -> serde_json::Value {
    serde_json::json!({ "number": numbers::digits(number), "at": at })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_numbers() {
        assert_eq!(full("0412 345 678", "61").as_deref(), Some("+61412345678"));
        assert_eq!(
            full("+61 412 345 678", "61").as_deref(),
            Some("+61412345678")
        );
        assert_eq!(
            full("0011 1 202 555 0123", "61").as_deref(),
            Some("+12025550123")
        );
        assert_eq!(full("202-555-0123", "1").as_deref(), Some("+12025550123"));
        assert_eq!(full("1 202 555 0123", "1").as_deref(), Some("+12025550123"));
        assert_eq!(full("Private", "61"), None);
    }

    #[test]
    fn calls_are_checked() {
        let mut own = Own::default();
        let none: Vec<String> = Vec::new();
        assert_eq!(
            check_number("+882 1234 5678", "61", &own, false, &none),
            Verdict::Suspicious(Why::Network)
        );
        assert_eq!(
            check_number("+882 1234 5678", "61", &own, true, &none),
            Verdict::Clear
        );
        assert_eq!(
            check_number("0400 111 222", "61", &own, false, &["+61400111222".into()]),
            Verdict::Suspicious(Why::LooksLikeYours)
        );
        own.reported.push("400999888".into());
        assert_eq!(
            check_number("0400 999 888", "61", &own, true, &none),
            Verdict::Scam(Why::Reported)
        );
        // Not a scam wins over everything
        own.not_scam.push("400999888".into());
        assert_eq!(
            check_number("0400 999 888", "61", &own, false, &none),
            Verdict::Clear
        );
        assert!(block(&Verdict::Scam(Why::Reported), true));
        assert!(!block(&Verdict::Suspicious(Why::Network), true));
        assert!(!block(&Verdict::Scam(Why::Reported), false));
        assert_eq!(
            check_number("Private", "61", &own, false, &none),
            Verdict::Clear
        );
    }

    #[test]
    fn texts_are_checked() {
        let own = Own::default();
        let none: Vec<String> = Vec::new();
        let t =
            |body: &str, known: bool| check_text("0400 555 000", body, "61", &own, known, &none);
        assert_eq!(
            t(
                "Linkt: you have an unpaid toll. Pay now at https://linkt-au.top/pay",
                false
            ),
            Verdict::Suspicious(Why::TextPattern)
        );
        assert_eq!(
            t("Hi Mum, I broke my phone, msg me here bit.ly/x1", false),
            Verdict::Suspicious(Why::TextPattern)
        );
        // an ordinary link with ordinary wording isn't judged
        assert_eq!(
            t(
                "Your parcel is on the way, track at https://auspost.com.au/track",
                false
            ),
            Verdict::Clear
        );
        assert_eq!(t("See you at 6!", false), Verdict::Clear);
        assert_eq!(t("Hi Mum, home soon", false), Verdict::Clear);
        // a contact's words are never judged
        assert_eq!(t("Hi Mum, new number bit.ly/x1", true), Verdict::Clear);
        assert_eq!(
            report_record("+61 400 999 888", 5).to_string(),
            r#"{"number":"400999888","at":5}"#
        );
    }
}
