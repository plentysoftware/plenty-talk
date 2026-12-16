//! Words in texts, by 0.20.4's rules (`MessageExtras.codeIn`, `Reactions.kt`), written out by hand (no regular
//! expression crate): one-time codes, and reactions from iPhones and Google Messages ("Loved “See you at 6”").

use std::collections::{BTreeMap, BTreeSet};

const CODE_WORDS: [&[&str]; 18] = [
    &["code"],
    &["otp"],
    &["one", "time"],
    &["onetime"],
    &["passcode"],
    &["pass", "code"],
    &["pin"],
    &["verification"],
    &["verify"],
    &["security"],
    &["login"],
    &["log", "in"],
    &["sign", "in"],
    &["2fa"],
    &["two", "factor"],
    &["authenticat*"],
    &["confirm*"],
    &["signin"],
];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Words and what's between them: (word, the separator after it).
fn words(s: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut w = String::new();
    let mut sep = String::new();
    for c in s.chars() {
        if is_word(c) {
            if !sep.is_empty() {
                if let Some(last) = out.last_mut() {
                    last.1 = std::mem::take(&mut sep);
                } else {
                    sep.clear();
                }
            }
            w.push(c);
        } else {
            if !w.is_empty() {
                out.push((std::mem::take(&mut w), String::new()));
            }
            sep.push(c);
        }
    }
    if !w.is_empty() {
        out.push((w, String::new()));
    }
    if !sep.is_empty() {
        if let Some(last) = out.last_mut() {
            last.1 = sep;
        }
    }
    out
}

/// Whether a text talks about a code (`CODE_WORDS`, any case; "one-time", "one time", "sign-in" all count).
fn mentions_code(body: &str) -> bool {
    let lower = body.to_lowercase();
    let ws = words(&lower);
    for (i, (w, _)) in ws.iter().enumerate() {
        for pattern in CODE_WORDS {
            let Some(first) = pattern.first() else {
                continue;
            };
            let ok_first = match first.strip_suffix('*') {
                Some(stem) => w.starts_with(stem),
                None => w == first,
            };
            if !ok_first {
                continue;
            }
            if pattern.len() == 1 {
                return true;
            }
            // two words with a hyphen or a space between
            if let (Some((_, between)), Some((next, _)), Some(second)) =
                (ws.get(i), ws.get(i + 1), pattern.get(1))
            {
                if (between == " " || between == "-") && next == second {
                    return true;
                }
            }
        }
    }
    false
}

/// The digit runs that look like a code (`DIGITS`): "123-456", "123 456", or 4 to 8 digits, not part of a number,
/// date, time, amount or percentage.
fn digit_codes(body: &str) -> Vec<String> {
    let cs: Vec<char> = body.chars().collect();
    let behind_bad = |c: char| c.is_ascii_digit() || "-/.:,$£€".contains(c);
    let ahead_bad = |c: char| c.is_ascii_digit() || "-/.:,%".contains(c);
    let digit_at = |i: usize| cs.get(i).is_some_and(char::is_ascii_digit);
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if !digit_at(i) || i > 0 && cs.get(i - 1).copied().is_some_and(behind_bad) {
            i += 1;
            continue;
        }
        // 123-456 or 123 456
        let alt1 = (0..3).all(|k| digit_at(i + k))
            && cs.get(i + 3).is_some_and(|c| *c == '-' || *c == ' ')
            && (4..7).all(|k| digit_at(i + k))
            && !cs.get(i + 7).copied().is_some_and(ahead_bad);
        if alt1 {
            out.push(
                cs.get(i..i + 7)
                    .map(|s| s.iter().collect())
                    .unwrap_or_default(),
            );
            i += 7;
            continue;
        }
        let mut run = 0;
        while digit_at(i + run) {
            run += 1;
        }
        if (4..=8).contains(&run) && !cs.get(i + run).copied().is_some_and(ahead_bad) {
            out.push(
                cs.get(i..i + run)
                    .map(|s| s.iter().collect())
                    .unwrap_or_default(),
            );
            i += run;
            continue;
        }
        i += 1;
    }
    out
}

/// A 6 to 8 character run of capitals and digits with both in it (`MIXED`).
fn mixed_code(body: &str) -> Option<String> {
    words(body).into_iter().map(|(w, _)| w).find(|w| {
        (6..=8).contains(&w.len())
            && w.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && w.chars().any(|c| c.is_ascii_digit())
            && w.chars().any(|c| c.is_ascii_uppercase())
    })
}

/// The one-time code in a text, or `None` (`MessageExtras.codeIn`). Only texts that talk about a code count; years
/// (1900 to 2100) aren't codes.
pub fn code_in(body: &str) -> Option<String> {
    if body.trim().is_empty() || body.chars().count() > 600 || !mentions_code(body) {
        return None;
    }
    let pick = digit_codes(body)
        .into_iter()
        .find(|c| {
            let plain: String = c.chars().filter(char::is_ascii_digit).collect();
            !(plain.len() == 4
                && plain
                    .parse::<u32>()
                    .is_ok_and(|y| (1900..=2100).contains(&y)))
        })
        .or_else(|| mixed_code(body))?;
    Some(pick.chars().filter(|c| c.is_alphanumeric()).collect())
}

const QUOTES: &str = "\"“”„«»'‘’";

fn is_quote(c: char) -> bool {
    QUOTES.contains(c)
}

/// A reaction: its emoji (`None`: one taken away) and the start of the text it's about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reaction {
    /// The emoji.
    pub emoji: Option<String>,
    /// The words it's about.
    pub about: String,
}

fn clean(about: &str) -> String {
    let t = about.trim().trim_end_matches('…');
    let t = t.strip_suffix("...").unwrap_or(t);
    t.trim().to_string()
}

/// After `\s+` and a quote: the quoted words, without an end quote and trailing space.
fn quoted(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let mut it = rest.chars();
    let q = it.next()?;
    if !is_quote(q) {
        return None;
    }
    let inner = it.as_str().trim_end();
    let inner = match inner.chars().last() {
        Some(c) if is_quote(c) => inner.get(..inner.len() - c.len_utf8()).unwrap_or(""),
        _ => inner,
    };
    if inner.is_empty() {
        return None;
    }
    Some(clean(inner))
}

fn starts_ws(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_whitespace)
}

/// Reads a reaction text, or `None` when it isn't one (`Reactions.parse`).
pub fn reaction(body: &str) -> Option<Reaction> {
    let b = body.trim();
    if b.chars().count() > 1200 {
        return None;
    }
    let tapbacks = [
        ("Loved", "❤️"),
        ("Liked", "👍"),
        ("Disliked", "👎"),
        ("Laughed at", "😂"),
        ("Emphasized", "‼️"),
        ("Emphasised", "‼️"),
        ("Questioned", "❓"),
    ];
    for (word, emoji) in tapbacks {
        if let Some(rest) = b.strip_prefix(word) {
            if starts_ws(rest) {
                if let Some(about) = quoted(rest) {
                    return Some(Reaction {
                        emoji: Some(emoji.to_string()),
                        about,
                    });
                }
            }
        }
    }
    if let Some(rest) = b.strip_prefix("Reacted") {
        if starts_ws(rest) {
            let rest = rest.trim_start();
            let emoji: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
            let n = emoji.chars().count();
            let after = rest.get(emoji.len()..).unwrap_or("");
            if (1..=16).contains(&n) && starts_ws(after) {
                if let Some(to) = after.trim_start().strip_prefix("to") {
                    if starts_ws(to) {
                        if let Some(about) = quoted(to) {
                            return Some(Reaction {
                                emoji: Some(emoji),
                                about,
                            });
                        }
                    }
                }
            }
        }
    }
    for start in ["Removed an ", "Removed a "] {
        if let Some(rest) = b.strip_prefix(start) {
            // the shortest 1 to 40 characters before " from"
            let idx: Vec<usize> = rest
                .char_indices()
                .map(|(i, _)| i)
                .chain([rest.len()])
                .collect();
            for k in 1..=40 {
                let Some(&at) = idx.get(k) else {
                    break;
                };
                let tail = rest.get(at..).unwrap_or("");
                if let Some(from) = tail.strip_prefix(" from") {
                    if starts_ws(from) {
                        if let Some(about) = quoted(from) {
                            return Some(Reaction { emoji: None, about });
                        }
                    }
                }
            }
        }
    }
    None
}

fn norm(s: &str) -> String {
    let no_q: String = s.chars().filter(|c| !is_quote(*c)).collect();
    no_q.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn matches(body: &str, about: &str) -> bool {
    let b = norm(body);
    let a = norm(about);
    !a.is_empty() && (b == a || (a.chars().count() >= 8 && b.starts_with(&a)))
}

/// What [`collect`] found: the emojis on each message, and the reaction texts to leave out of the conversation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Found {
    /// Message id → its emojis.
    pub on_message: BTreeMap<i64, Vec<String>>,
    /// Reaction texts shown on their message instead.
    pub hidden: BTreeSet<i64>,
}

/// Matches each reaction in a conversation (oldest first: id and words) to the latest earlier message it quotes
/// (`Reactions.collect`).
pub fn collect(messages: &[(i64, String)]) -> Found {
    let mut found = Found::default();
    for (i, (id, body)) in messages.iter().enumerate() {
        let Some(r) = reaction(body) else {
            continue;
        };
        if r.about.chars().count() < 2 {
            continue;
        }
        let target = messages.iter().take(i).rev().find(|(oid, ob)| {
            !found.hidden.contains(oid) && reaction(ob).is_none() && matches(ob, &r.about)
        });
        let Some((tid, _)) = target else {
            continue;
        };
        let list = found.on_message.entry(*tid).or_default();
        match r.emoji {
            None => list.clear(),
            Some(e) => list.push(e),
        }
        found.hidden.insert(*id);
    }
    found.on_message.retain(|_, v| !v.is_empty());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes() {
        assert_eq!(
            code_in("Your verification code is 482913"),
            Some("482913".into())
        );
        assert_eq!(
            code_in("Your code: 482-913 (don't share it)"),
            Some("482913".into())
        );
        assert_eq!(code_in("Use 123 456 to sign in"), Some("123456".into()));
        // as 0.20.4: digits right after "-" aren't taken (a date or range), so Google's "G-123456" gives none
        assert_eq!(code_in("G-123456 is your Google verification code"), None);
        assert_eq!(code_in("Your one-time PIN is 7731"), Some("7731".into()));
        assert_eq!(code_in("Login code AB12CD"), Some("AB12CD".into()));
        // as 0.20.4: a code straight before a full stop isn't taken
        assert_eq!(code_in("Your code: 482-913. Don't share it."), None);
        // not codes
        assert_eq!(code_in("See you at 6, bring $2500"), None);
        assert_eq!(code_in("Meet at 1234 Main St"), None);
        assert_eq!(code_in("Your code arrives in 2026"), None);
        // as 0.20.4: the first 4 to 8 digit run wins, even in a phone number
        assert_eq!(code_in("Code: call 0400 111 222"), Some("0400".into()));
        assert_eq!(code_in("Your security code is 12.5% off"), None);
        assert_eq!(code_in(""), None);
        assert_eq!(code_in(&"code 1234 ".repeat(70)), None);
        // a word that only starts like one doesn't count
        assert_eq!(code_in("Your codes are 4821"), None);
        assert_eq!(code_in("Please confirming 4821"), Some("4821".into()));
    }

    #[test]
    fn reactions_are_read() {
        let r = reaction("Loved “See you at 6”").unwrap_or(Reaction {
            emoji: None,
            about: String::new(),
        });
        assert_eq!(r.emoji.as_deref(), Some("❤️"));
        assert_eq!(r.about, "See you at 6");
        let r = reaction("Laughed at \"that was so funny…\"");
        assert_eq!(r.map(|r| r.about), Some("that was so funny".into()));
        let r = reaction("Reacted 🎉 to \"We got the house!\"");
        assert_eq!(r.and_then(|r| r.emoji), Some("🎉".into()));
        let r = reaction("Removed a heart from “See you at 6”");
        assert_eq!(
            r,
            Some(Reaction {
                emoji: None,
                about: "See you at 6".into()
            })
        );
        assert_eq!(reaction("Loved it"), None);
        assert_eq!(reaction("loved “x”"), None);
        assert_eq!(reaction("hello"), None);
    }

    #[test]
    fn reactions_land_on_the_right_message() {
        let msgs = vec![
            (1, "See you at 6".to_string()),
            (2, "Running late, see you at 7 instead".to_string()),
            (3, "Loved “See you at 6”".to_string()),
            (4, "Liked “Running late, see you at…”".to_string()),
            (
                5,
                "Removed a like from “Running late, see you at…”".to_string(),
            ),
        ];
        let f = collect(&msgs);
        assert_eq!(f.on_message.get(&1), Some(&vec!["❤️".to_string()]));
        assert_eq!(f.on_message.get(&2), None);
        assert_eq!(f.hidden.len(), 3);
    }
}
