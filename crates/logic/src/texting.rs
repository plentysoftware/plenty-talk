//! Texting features in Talk 0.25.1 (the texting features check, 28 Dec 2026: on by default, as far as SMS and MMS
//! allow): reactions sent as the words iPhones and Google Messages show as a reaction, Reply to this as a quote
//! line, big emoji, the character counter, drafts and stars kept in Plenty Core's encrypted store, a group's name
//! on this phone, Remind me about this, the list's order and a text's details.
//!
//! Drafts, stars, reminders and group names are this phone's own: they're in the store, never in the plain
//! settings file, and they don't sync.

use serde_json::{json, Value};

use crate::kept::Kept;
use crate::scheduled::moment;

/// The store's collections for these (this phone's own; not in [`crate::sync::COLLECTIONS`]).
pub mod coll {
    /// A conversation's draft, by [`super::draft_key`]: `{"text"}`.
    pub const DRAFT: &str = "text_draft";
    /// A starred text, by its id: `{"thread", "body", "date"}`.
    pub const STAR: &str = "text_star";
    /// A reminder about a text, by its id: `{"thread", "number", "body", "at"}`.
    pub const REMIND: &str = "text_remind";
    /// A group conversation's name on this phone, by thread: `{"name", "noted"}`.
    pub const GROUP: &str = "group_name";
}

/// A reminder's id starts with this (Plenty Core's `remind::plan_kind`, beside scheduled texts and check-ins).
pub const REMIND_PREFIX: &str = "talk-remind-";

/// The reactions offered on a text's menu: the word shown, and the verb sent. The verbs are the ones iPhones and
/// Google Messages send and fold into a reaction; any other phone sees the words.
pub const REACTIONS: [(&str, &str); 6] = [
    ("talk_react_love", "Loved"),
    ("talk_react_like", "Liked"),
    ("talk_react_dislike", "Disliked"),
    ("talk_react_laugh", "Laughed at"),
    ("talk_react_emphasise", "Emphasized"),
    ("talk_react_question", "Questioned"),
];

/// The most of a text quoted in a reaction or a reply before it's cut with "…".
const QUOTE_MAX: usize = 60;

/// The start of a quote line (Reply to this).
pub const QUOTE_MARK: &str = "↪ ";

/// `body`'s words for quoting: on one line, cut at [`QUOTE_MAX`] characters with "…".
fn quoted(body: &str) -> String {
    let one: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() > QUOTE_MAX {
        let cut: String = one.chars().take(QUOTE_MAX).collect();
        format!("{}…", cut.trim_end())
    } else {
        one
    }
}

/// The text a reaction sends: `Loved “See you at 6”`.
pub fn reaction_text(verb: &str, body: &str) -> String {
    format!("{verb} “{}”", quoted(body))
}

/// The text a reaction chosen as an emoji sends (T30, Plenty Core 0.35.1's strip and sheet): the tapback verbs for
/// ❤️ 👍 👎 😂 ‼️ ❓ (iPhones fold those), else Google Messages' `Reacted 🎉 to “…”`. Both fold into a reaction on
/// those phones and in Talk; any other phone sees the words.
pub fn reaction_for(emoji: &str, body: &str) -> String {
    let verb = match emoji.trim_end_matches('\u{fe0f}') {
        "❤" => Some("Loved"),
        "👍" => Some("Liked"),
        "👎" => Some("Disliked"),
        "😂" => Some("Laughed at"),
        "‼" => Some("Emphasized"),
        "❓" => Some("Questioned"),
        _ => None,
    };
    match verb {
        Some(v) => reaction_text(v, body),
        None => format!("Reacted {emoji} to “{}”", quoted(body)),
    }
}

const EMOJI_FILE: &str = "talk_texting";
const EMOJI_RECENT: &str = "emoji_recent";

/// The any-emoji sheet's Used lately (kept on this phone).
pub fn recent_emoji(k: &Kept) -> plenty_ui::emoji::Recent {
    let line = k
        .get(EMOJI_FILE, EMOJI_RECENT)
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    plenty_ui::emoji::Recent::from_line(&line)
}

/// An emoji was used for a reaction: it goes first in Used lately.
pub fn used_emoji(k: &mut Kept, emoji: &str) {
    let mut r = recent_emoji(k);
    r.used(emoji);
    let _ = k.set(EMOJI_FILE, EMOJI_RECENT, json!(r.to_line()));
}

/// The first line Reply to this puts in the box: `↪ “See you at 6”` and a new line.
pub fn quote_line(body: &str) -> String {
    format!("{QUOTE_MARK}“{}”\n", quoted(body))
}

/// A text that starts with a quote line: the quote's words and the rest; `None` when it doesn't.
pub fn split_quote(body: &str) -> Option<(String, String)> {
    let rest = body.strip_prefix(QUOTE_MARK)?;
    let (first, after) = rest.split_once('\n')?;
    let inner = first
        .trim()
        .trim_start_matches(['“', '"'])
        .trim_end_matches(['”', '"']);
    if inner.is_empty() || after.trim().is_empty() {
        return None;
    }
    Some((inner.to_string(), after.trim().to_string()))
}

/// Whether a character is part of an emoji (the emoji blocks, the joiner, the variation selectors, skin tones and
/// keycaps).
fn emoji_char(c: char) -> bool {
    matches!(
        u32::from(c),
        0x1F000..=0x1FAFF
            | 0x2600..=0x27BF
            | 0x2B00..=0x2BFF
            | 0x2190..=0x21FF
            | 0x2300..=0x23FF
            | 0x200D
            | 0xFE0E
            | 0xFE0F
            | 0x20E3
            | 0xE0020..=0xE007F
            | 0x00A9
            | 0x00AE
            | 0x203C
            | 0x2049
            | 0x2122
    )
}

/// A text of only one to three emoji (and spaces), shown big as other apps do.
pub fn emoji_only(body: &str) -> bool {
    let t = body.trim();
    if t.is_empty() || !t.chars().all(|c| emoji_char(c) || c.is_whitespace()) {
        return false;
    }
    // each emoji: a picture character not joined to the one before it
    let mut count = 0;
    let mut joined = false;
    for c in t.chars() {
        let n = u32::from(c);
        if n == 0x200D {
            joined = true;
            continue;
        }
        let picture = (0x1F000..=0x1FAFF).contains(&n)
            || (0x2190..=0x2BFF).contains(&n)
            || matches!(n, 0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122);
        let skin = (0x1F3FB..=0x1F3FF).contains(&n);
        if picture && !skin && !joined {
            count += 1;
        }
        joined = false;
    }
    (1..=3).contains(&count)
}

/// The GSM 7-bit alphabet's characters (one each; the extension's take two).
const GSM: &str =
    "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                   ÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà";
const GSM_EXTRA: &str = "^{}\\[~]|€\u{c}";

/// How a text goes: how many texts it takes and how many characters are left in the last one.
pub fn segments(body: &str) -> (usize, usize) {
    let gsm = body
        .chars()
        .all(|c| GSM.contains(c) || GSM_EXTRA.contains(c));
    let units: usize = if gsm {
        body.chars()
            .map(|c| if GSM_EXTRA.contains(c) { 2 } else { 1 })
            .sum()
    } else {
        // UCS-2: a character outside the first plane takes two
        body.chars().map(char::len_utf16).sum()
    };
    let (one, many) = if gsm { (160, 153) } else { (70, 67) };
    if units <= one {
        return (1, one - units);
    }
    let parts = units.div_ceil(many);
    (parts, parts * many - units)
}

/// The counter under the box: "12 left" near the end of one text, "12 left · 2 texts" past it; nothing when there's
/// plenty of room (Settings › Texts › Show a character counter, on by default).
pub fn counter_line(body: &str) -> Option<String> {
    if body.is_empty() {
        return None;
    }
    let (parts, left) = segments(body);
    if parts == 1 && left > 20 {
        return None;
    }
    let left_words = crate::fill("talk_counter_left", &[&left.to_string()]);
    if parts == 1 {
        Some(left_words)
    } else {
        Some(format!("{left_words} · {}", texts_words(parts)))
    }
}

/// "1 text", "3 texts".
fn texts_words(parts: usize) -> String {
    if parts == 1 {
        crate::w("talk_counter_one_text")
    } else {
        crate::fill("talk_counter_texts", &[&parts.to_string()])
    }
}

/// A record that's there and not in the bin.
fn live(k: &Kept, collection: &str, id: &str) -> Option<plenty_store::Stored> {
    let st = k.store.as_ref()?;
    st.get(collection, id).ok().flatten().filter(|r| !r.deleted)
}

/// A record's text field.
fn field(r: &plenty_store::Stored, key: &str) -> Option<String> {
    r.data.get(key).and_then(Value::as_str).map(str::to_string)
}

/// A conversation's key for its draft and name: its thread, else its numbers.
pub fn draft_key(thread: i64, numbers: &[String]) -> String {
    if thread > 0 {
        format!("t{thread}")
    } else {
        let mut n: Vec<String> = numbers
            .iter()
            .map(|x| talk::numbers::digits(x.as_str()))
            .collect();
        n.sort();
        format!("n{}", n.join(","))
    }
}

/// A conversation's draft ("" when there's none).
pub fn draft(k: &Kept, key: &str) -> String {
    live(k, coll::DRAFT, key)
        .and_then(|r| field(&r, "text"))
        .unwrap_or_default()
}

/// Keeps a conversation's draft (an empty one is taken away). False when the store couldn't keep it.
pub fn set_draft(k: &Kept, key: &str, text: &str, now: i64) -> bool {
    let Some(st) = k.store.as_ref() else {
        return false;
    };
    if text.trim().is_empty() {
        let had = live(k, coll::DRAFT, key).is_some();
        return !had || st.delete(coll::DRAFT, key, now).is_ok();
    }
    if draft(k, key) == text {
        return true;
    }
    st.put(coll::DRAFT, key, json!({ "text": text }), now)
        .is_ok()
}

/// Every draft, by conversation key (the Messages list's "Draft: …").
pub fn drafts(k: &Kept) -> std::collections::BTreeMap<String, String> {
    named(k, coll::DRAFT, "text")
}

/// Every group conversation's name on this phone, by conversation key.
pub fn group_names(k: &Kept) -> std::collections::BTreeMap<String, String> {
    named(k, coll::GROUP, "name")
}

/// A collection's records' text field `key`, by id (the empty ones left out).
fn named(k: &Kept, collection: &str, key: &str) -> std::collections::BTreeMap<String, String> {
    let Some(st) = k.store.as_ref() else {
        return std::collections::BTreeMap::new();
    };
    st.list(collection)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| {
            let v = field(&r, key)?;
            (!v.trim().is_empty()).then_some((r.id, v))
        })
        .collect()
}

/// A starred text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Starred {
    /// The text's id in Android's store.
    pub id: i64,
    /// Its conversation.
    pub thread: i64,
    /// Its words.
    pub body: String,
    /// When it was sent or came (ms).
    pub date: i64,
}

/// Every starred text, newest first.
pub fn starred(k: &Kept) -> Vec<Starred> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let mut out: Vec<Starred> = st
        .list(coll::STAR)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| {
            let id = r.id.parse::<i64>().ok()?;
            let int = |key: &str| r.data.get(key).and_then(Value::as_i64).unwrap_or(0);
            Some(Starred {
                id,
                thread: int("thread"),
                body: field(&r, "body").unwrap_or_default(),
                date: int("date"),
            })
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.date));
    out
}

/// Whether a text is starred.
pub fn is_starred(k: &Kept, id: i64) -> bool {
    live(k, coll::STAR, &id.to_string()).is_some()
}

/// Stars a text (`on`) or takes its star away. False when the store couldn't keep it.
pub fn star(k: &Kept, s: &Starred, on: bool, now: i64) -> bool {
    let Some(st) = k.store.as_ref() else {
        return false;
    };
    let id = s.id.to_string();
    if on {
        let data = json!({ "thread": s.thread, "body": s.body, "date": s.date });
        st.put(coll::STAR, &id, data, now).is_ok()
    } else {
        st.delete(coll::STAR, &id, now).is_ok()
    }
}

/// The conversations with a starred text (the Starred chip).
pub fn starred_threads(k: &Kept) -> std::collections::BTreeSet<i64> {
    starred(k).into_iter().map(|s| s.thread).collect()
}

/// A reminder about a text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reminder {
    /// The reminder's id ([`REMIND_PREFIX`] and the text's id).
    pub id: String,
    /// The conversation.
    pub thread: i64,
    /// The number the reminder opens a conversation with.
    pub number: String,
    /// The text's words.
    pub body: String,
    /// When it reminds (ms).
    pub at: i64,
}

/// Keeps a reminder about text `text_id`. False when the store couldn't keep it.
pub fn remind(k: &Kept, text_id: i64, r: &Reminder, now: i64) -> bool {
    let Some(st) = k.store.as_ref() else {
        return false;
    };
    let data = json!({ "thread": r.thread, "number": r.number, "body": r.body, "at": r.at });
    st.put(coll::REMIND, &text_id.to_string(), data, now)
        .is_ok()
}

/// Every reminder still to come, soonest first (those more than a day past are let go).
pub fn reminders(k: &Kept, now: i64) -> Vec<Reminder> {
    let Some(st) = k.store.as_ref() else {
        return Vec::new();
    };
    let mut out: Vec<Reminder> = Vec::new();
    for r in st.list(coll::REMIND).unwrap_or_default() {
        let at = r.data.get("at").and_then(Value::as_i64).unwrap_or(0);
        if at < now - 86_400_000 {
            let _ = st.delete(coll::REMIND, &r.id, now);
            continue;
        }
        out.push(Reminder {
            id: format!("{REMIND_PREFIX}{}", r.id),
            thread: r.data.get("thread").and_then(Value::as_i64).unwrap_or(0),
            number: field(&r, "number").unwrap_or_default(),
            body: field(&r, "body").unwrap_or_default(),
            at,
        });
    }
    out.sort_by_key(|r| r.at);
    out
}

/// A reminder's notification number: steady for its id, apart from the apps' others (3 000 000 and up).
pub fn reminder_note(id: &str) -> i32 {
    let mut h: u32 = 2_166_136_261;
    for b in id.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    3_000_000 + i32::try_from(h % 1_000_000).unwrap_or(0)
}

/// A group conversation's name on this phone ("" when it hasn't one).
pub fn group_name(k: &Kept, key: &str) -> String {
    live(k, coll::GROUP, key)
        .and_then(|r| field(&r, "name"))
        .unwrap_or_default()
}

/// Names a group conversation on this phone ("" takes the name away; the note stays seen).
pub fn set_group_name(k: &Kept, key: &str, name: &str, now: i64) -> bool {
    let Some(st) = k.store.as_ref() else {
        return false;
    };
    let name: String = name.trim().chars().take(60).collect();
    st.put(
        coll::GROUP,
        key,
        json!({ "name": name, "noted": true }),
        now,
    )
    .is_ok()
}

/// Whether the "everyone sees each other's numbers" note was shown for this group; notes it as shown.
pub fn group_noted(k: &Kept, key: &str, now: i64) -> bool {
    let Some(st) = k.store.as_ref() else {
        return true;
    };
    let had = live(k, coll::GROUP, key);
    if had
        .as_ref()
        .and_then(|r| r.data.get("noted"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return true;
    }
    let name = had
        .as_ref()
        .and_then(|r| field(r, "name"))
        .unwrap_or_default();
    let _ = st.put(
        coll::GROUP,
        key,
        json!({ "name": name, "noted": true }),
        now,
    );
    false
}

/// Settings › Texts › Order of conversations.
pub const SORT: &str = "talk_sort";
/// Unread first, then pinned, then newest (TD-03, the default).
pub const SORT_UNREAD: &str = "unread";
/// Pinned first, then newest.
pub const SORT_NEWEST: &str = "newest";
/// People in your contacts first, then the rest; pinned first in each, newest first.
pub const SORT_PEOPLE: &str = "people";

/// A conversation's place in the list's order: sort by it, then by the list's own order (newest first).
pub fn sort_key(sort: &str, unread: bool, pinned: bool, known: bool) -> (bool, bool, bool) {
    match sort {
        SORT_NEWEST => (false, !pinned, false),
        SORT_PEOPLE => (!known, !pinned, false),
        _ => (!unread, !pinned, false),
    }
}

/// The file each number's "SIM for texts" is kept in (C-T2, Plenty Core 0.35.1's subscription ids): a number's
/// texts go from the SIM chosen on its conversation's ⋮, else the phone's choice.
pub const TEXT_SIM_FILE: &str = "talk_text_sims";

/// The SIM chosen for texts to `number` (its phone account id), if one was.
pub fn text_sim(k: &Kept, number: &str) -> Option<String> {
    let f = k.files.get(TEXT_SIM_FILE)?;
    f.iter()
        .find(|(n, _)| talk::numbers::same(n, number))
        .and_then(|(_, v)| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Chooses the SIM for texts to each of `numbers` (none: the phone's choice again).
pub fn set_text_sim(k: &mut Kept, numbers: &[String], sim: Option<&str>) {
    for n in numbers {
        let d = talk::numbers::digits(n);
        if d.is_empty() {
            continue;
        }
        let old: Vec<String> = k
            .files
            .get(TEXT_SIM_FILE)
            .map(|f| {
                f.keys()
                    .filter(|key| talk::numbers::same(key, n))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if let Some(f) = k.files.get_mut(TEXT_SIM_FILE) {
            for key in old {
                f.remove(&key);
            }
        }
        if let Some(id) = sim.filter(|s| !s.is_empty()) {
            k.set(TEXT_SIM_FILE, &d, json!(id));
        }
    }
}

/// The links in a text, in order, each once (T2's Links): words starting http://, https:// or www., without the
/// full stop, comma or bracket after them.
pub fn links_in(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in body.split_whitespace() {
        let lower = word.to_ascii_lowercase();
        let Some(at) = ["https://", "http://", "www."]
            .iter()
            .filter_map(|p| lower.find(p))
            .min()
        else {
            continue;
        };
        let link = word
            .get(at..)
            .unwrap_or_default()
            .trim_end_matches(|c: char| ".,;:!?)]}>\"'”’".contains(c));
        if link.len() > 4 && !out.iter().any(|l| l == link) {
            out.push(link.to_string());
        }
    }
    out
}

/// Whether a text has a link in it (the Links chip).
pub fn has_link(body: &str) -> bool {
    let b = body.to_lowercase();
    b.contains("http://") || b.contains("https://") || b.contains("www.")
}

/// A text's details: each line's words (Message details).
pub struct Details<'a> {
    /// Sent (mine) or came in.
    pub mine: bool,
    /// When it was sent or came, in words.
    pub when: &'a str,
    /// The delivery report's words, if one came ("" when none).
    pub delivered: &'a str,
    /// Its SIM's name ("" when there's one SIM).
    pub sim: &'a str,
    /// A picture message (else a text).
    pub picture: bool,
    /// Its words.
    pub body: &'a str,
}

/// The details' lines: kind, sent or came, delivered, SIM, and how many texts it took.
pub fn details_lines(d: &Details) -> Vec<String> {
    let kind = if d.picture {
        "talk_details_picture"
    } else {
        "talk_details_text"
    };
    let mut out = vec![crate::w(kind)];
    let when_key = if d.mine {
        "talk_details_sent"
    } else {
        "talk_details_came"
    };
    out.push(crate::fill(when_key, &[d.when]));
    if !d.delivered.is_empty() {
        out.push(crate::fill("talk_details_delivered", &[d.delivered]));
    }
    if !d.sim.is_empty() {
        out.push(crate::fill("talk_details_sim", &[d.sim]));
    }
    if !d.picture && !d.body.is_empty() {
        let (parts, _) = segments(d.body);
        let n = d.body.chars().count().to_string();
        out.push(crate::fill("talk_details_size", &[&n, &texts_words(parts)]));
    }
    out
}

/// The Dates chip's choices (T1, 0.25.1), in the order they're shown.
pub const DATE_CHOICES: [&str; 4] = [
    "talk_dates_from",
    "talk_dates_up_to",
    "talk_dates_between",
    "talk_dates_any",
];

/// The Messages tab's Dates chip: from the start of `first` (none: from the start) to the end of `last` (none: up to
/// now), in milliseconds with the end not included. Both days count.
pub fn day_range(
    first: Option<(i32, u32, u32)>,
    last: Option<(i32, u32, u32)>,
    offset: impl Fn(i64) -> i64 + Copy,
) -> (i64, i64) {
    let start = |d: (i32, u32, u32)| moment(d, (0, 0), offset);
    let end = |d: (i32, u32, u32)| moment(d, (23, 59), offset) + 60_000;
    (first.map_or(0, start), last.map_or(i64::MAX, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversations_sim_for_texts_is_kept_for_each_number() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(text_sim(&k, "0412 345 678"), None);
        let both = vec!["0412 345 678".to_string(), "+61 498 765 432".to_string()];
        set_text_sim(&mut k, &both, Some("sim-work"));
        assert_eq!(text_sim(&k, "+61412345678").as_deref(), Some("sim-work"));
        assert_eq!(text_sim(&k, "0498765432").as_deref(), Some("sim-work"));
        set_text_sim(&mut k, &both[..1], None);
        assert_eq!(text_sim(&k, "0412345678"), None);
        assert_eq!(text_sim(&k, "0498765432").as_deref(), Some("sim-work"));
        set_text_sim(&mut k, &both[1..], Some(""));
        assert_eq!(text_sim(&k, "0498765432"), None);
    }

    #[test]
    fn links_are_found_once_each_without_what_follows_them() {
        let body =
            "See https://cafe.example/menu, or WWW.Plenty.example. Also https://cafe.example/menu!";
        assert_eq!(
            links_in(body),
            vec!["https://cafe.example/menu", "WWW.Plenty.example"]
        );
        assert!(links_in("no links here, just www").is_empty());
        assert_eq!(links_in("(http://a.example/x)"), vec!["http://a.example/x"]);
    }

    #[test]
    fn an_emoji_reaction_sends_the_words_phones_fold_and_is_kept_as_used_lately() {
        assert_eq!(reaction_for("❤️", "See you at 6"), "Loved “See you at 6”");
        assert_eq!(reaction_for("👍", "See you at 6"), "Liked “See you at 6”");
        let any = reaction_for("🎉", "We got the house!");
        assert_eq!(any, "Reacted 🎉 to “We got the house!”");
        let r = talk::texts::reaction(&any).unwrap();
        assert_eq!(r.emoji.as_deref(), Some("🎉"));
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(recent_emoji(&k).glyphs().is_empty());
        used_emoji(&mut k, "🎉");
        used_emoji(&mut k, "👍");
        used_emoji(&mut k, "🎉");
        assert_eq!(recent_emoji(&k).glyphs(), vec!["🎉", "👍"]);
    }

    #[test]
    fn reactions_are_the_words_iphones_and_google_fold() {
        let sent = reaction_text("Loved", "See you at 6");
        assert_eq!(sent, "Loved “See you at 6”");
        // Talk's own reader takes it back as a reaction on the message
        let r = talk::texts::reaction(&sent).unwrap();
        assert_eq!(r.emoji.as_deref(), Some("❤️"));
        let long = "word ".repeat(30);
        let sent = reaction_text("Liked", &long);
        assert!(sent.ends_with("…”"));
        let found = talk::texts::collect(&[(1, long.clone()), (2, sent)]);
        assert_eq!(found.on_message.get(&1), Some(&vec!["👍".to_string()]));
        for (_, verb) in REACTIONS {
            assert!(talk::texts::reaction(&reaction_text(verb, "Running late")).is_some());
        }
    }

    #[test]
    fn a_quote_line_comes_back_apart() {
        let body = format!("{}On my way", quote_line("Are we still on for lunch?"));
        let (q, rest) = split_quote(&body).unwrap();
        assert_eq!(q, "Are we still on for lunch?");
        assert_eq!(rest, "On my way");
        assert_eq!(split_quote("Just words"), None);
        assert_eq!(split_quote(&quote_line("Only the quote")), None);
    }

    #[test]
    fn only_a_few_emoji_are_big() {
        assert!(emoji_only("😂"));
        assert!(emoji_only("👍🏽"));
        assert!(emoji_only("👨‍👩‍👧 ❤️"));
        assert!(emoji_only("🎉🎉🎉"));
        assert!(!emoji_only("🎉🎉🎉🎉"));
        assert!(!emoji_only("ok 👍"));
        assert!(!emoji_only(""));
    }

    #[test]
    fn the_counter_shows_near_the_end() {
        assert_eq!(segments("hello"), (1, 155));
        assert_eq!(segments(&"a".repeat(160)), (1, 0));
        assert_eq!(segments(&"a".repeat(161)), (2, 145));
        assert_eq!(segments("€"), (1, 158));
        assert_eq!(segments("é"), (1, 159));
        assert_eq!(segments("ł"), (1, 69));
        assert_eq!(counter_line("hello"), None);
        assert_eq!(counter_line(""), None);
        assert_eq!(counter_line(&"a".repeat(150)).unwrap(), "10 left");
        assert_eq!(
            counter_line(&"a".repeat(161)).unwrap(),
            "145 left · 2 texts"
        );
    }

    #[test]
    fn drafts_stars_reminders_and_names_stay_in_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::load(dir.path());
        let key = draft_key(7, &[]);
        assert_eq!(key, "t7");
        assert_eq!(
            draft_key(0, &["0491 570 110".into(), "0491570006".into()]),
            "n491570006,491570110"
        );
        assert!(set_draft(&k, &key, "Half a thought", 1));
        assert_eq!(draft(&k, &key), "Half a thought");
        assert_eq!(
            drafts(&k).get("t7").map(String::as_str),
            Some("Half a thought")
        );
        assert!(set_draft(&k, &key, " ", 2));
        assert_eq!(draft(&k, &key), "");
        assert!(set_draft(&k, &key, "", 3));

        let s = Starred {
            id: 42,
            thread: 7,
            body: "The code is 1234".into(),
            date: 100,
        };
        assert!(star(&k, &s, true, 4));
        assert!(is_starred(&k, 42));
        assert_eq!(starred(&k), vec![s.clone()]);
        assert!(starred_threads(&k).contains(&7));
        assert!(star(&k, &s, false, 5));
        assert!(!is_starred(&k, 42));

        let r = Reminder {
            thread: 7,
            number: "0491570110".into(),
            body: "Bring the esky".into(),
            at: 10_000_000_000,
            ..Reminder::default()
        };
        assert!(remind(&k, 42, &r, 6));
        let all = reminders(&k, 9_000_000_000);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, "talk-remind-42");
        assert_eq!(all[0].body, "Bring the esky");
        // a day past, it's let go
        assert!(reminders(&k, 10_000_000_000 + 86_400_001).is_empty());
        assert_eq!(
            reminder_note("talk-remind-42"),
            reminder_note("talk-remind-42")
        );
        assert!(reminder_note("talk-remind-42") >= 3_000_000);

        let g = draft_key(9, &[]);
        assert!(!group_noted(&k, &g, 7));
        assert!(group_noted(&k, &g, 8));
        assert!(set_group_name(&k, &g, "Netball mums", 9));
        assert_eq!(group_name(&k, &g), "Netball mums");
        assert_eq!(
            group_names(&k).get("t9").map(String::as_str),
            Some("Netball mums")
        );
        assert!(group_noted(&k, &g, 10));
    }

    #[test]
    fn a_days_range_takes_in_both_days() {
        let utc = |_: i64| 0;
        let day = 86_400_000;
        let third = 1_796_256_000_000;
        assert_eq!(
            day_range(Some((2026, 12, 3)), Some((2026, 12, 3)), utc),
            (third, third + day)
        );
        assert_eq!(day_range(Some((2026, 12, 3)), None, utc), (third, i64::MAX));
        assert_eq!(
            day_range(None, Some((2026, 12, 4)), utc),
            (0, third + 2 * day)
        );
        // Sydney in summer, 11 hours ahead: the day starts 11 hours before UTC's
        let sydney = |_: i64| 11 * 3_600_000;
        assert_eq!(
            day_range(Some((2026, 12, 3)), None, sydney).0,
            third - 11 * 3_600_000
        );
    }

    #[test]
    fn the_order_follows_the_choice() {
        let mut list = [
            (0, false, false, true),
            (1, true, false, false),
            (2, false, true, false),
        ];
        let order = |sort: &str, list: &mut [(usize, bool, bool, bool)]| {
            list.sort_by_key(|(_, u, p, k)| sort_key(sort, *u, *p, *k));
            list.iter().map(|x| x.0).collect::<Vec<_>>()
        };
        assert_eq!(order(SORT_UNREAD, &mut list.clone()), vec![1, 2, 0]);
        assert_eq!(order(SORT_NEWEST, &mut list.clone()), vec![2, 0, 1]);
        assert_eq!(order(SORT_PEOPLE, &mut list), vec![0, 2, 1]);
    }

    #[test]
    fn details_say_what_and_when() {
        let lines = details_lines(&Details {
            mine: true,
            when: "Today, 9:17 pm",
            delivered: "Today, 9:18 pm",
            sim: "",
            picture: false,
            body: "Running late",
        });
        assert_eq!(lines[0], "Text message");
        assert_eq!(lines[1], "Sent Today, 9:17 pm");
        assert_eq!(lines[2], "Delivered Today, 9:18 pm");
        assert_eq!(lines[3], "12 characters, 1 text");
        assert!(has_link("see https://example.com"));
        assert!(!has_link("see you"));
    }
}
