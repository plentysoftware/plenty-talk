//! Shortcuts while typing (0.25.8; Declan, 2 Jan 2027): `@` and a few letters suggests people to send as a contact
//! card, `:` and a word suggests emoji (`:smile`), and `/` at the start suggests the person's snippets (Settings ›
//! Messages › Snippets). Each is on to start, with its own switch. They only start after a space or at the start of
//! the message, so an email address (`sam@example.com`), a time (`7:30`) or a link (`https://…`) never sets one off,
//! and what was typed stays as typed when nothing is picked (a real `@handle` still goes as written).

/// Settings › Messages' switches (the main settings file; synced with the person's other settings).
pub const AT_ON: &str = "talk_shortcut_at";
/// `:` for emoji.
pub const EMOJI_ON: &str = "talk_shortcut_emoji";
/// `/` for snippets.
pub const SNIPPETS_ON: &str = "talk_shortcut_snippets";
/// The snippets, a JSON list of texts (synced as a setting).
pub const SNIPPETS: &str = "talk_snippets";
/// The emoji picked lately, newest first (this phone only).
pub const EMOJI_RECENT: &str = "talk_emoji_recent";

/// The most suggestions shown at once.
pub const MOST: usize = 6;
/// The most snippets a person keeps.
pub const MOST_SNIPPETS: usize = 30;
/// The emoji remembered as recent.
pub const MOST_RECENT: usize = 12;

/// The snippets a new install starts with: made up, for the person to change or delete.
pub const EXAMPLE_SNIPPETS: [&str; 3] = [
    "Running about 10 minutes late, sorry!",
    "I'm driving, I'll call you back soon",
    "Our address is 1 Example Street, Sampletown",
];

/// What's being typed at the end of the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typing {
    /// `@` and letters: people.
    At(String),
    /// `:` and letters: emoji.
    Emoji(String),
    /// `/` at the start: snippets.
    Snippet(String),
}

/// The shortcut being typed at the end of `draft`, and where its words start (bytes), or none.
pub fn typing(draft: &str) -> Option<(usize, Typing)> {
    // the last word, after the last space or line
    let start = draft.rfind(char::is_whitespace).map_or(0, |i| {
        i + draft
            .get(i..)
            .and_then(|s| s.chars().next())
            .map_or(1, char::len_utf8)
    });
    let word = draft.get(start..)?;
    let mut chars = word.chars();
    let first = chars.next()?;
    let rest: String = chars.collect();
    let letters = |s: &str| {
        s.chars()
            .all(|c| c.is_alphabetic() || c == '\'' || c == '-')
    };
    match first {
        '@' if !rest.is_empty() && rest.chars().count() <= 30 && letters(&rest) => {
            Some((start, Typing::At(rest)))
        }
        ':' if rest.chars().count() >= 2
            && rest.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            && !rest.ends_with(':') =>
        {
            Some((start, Typing::Emoji(rest)))
        }
        '/' if start == 0 && rest.chars().count() <= 30 && letters(&rest) => {
            Some((start, Typing::Snippet(rest)))
        }
        _ => None,
    }
}

/// The message with the shortcut (from `start` to the end) swapped for `with`.
pub fn swap(draft: &str, start: usize, with: &str) -> String {
    format!("{}{with}", draft.get(..start).unwrap_or(draft))
}

/// Whether `query` starts one of the words of `name` (any case), or the whole name.
fn starts_a_word(name: &str, query: &str) -> bool {
    let q = query.to_lowercase();
    let n = name.to_lowercase();
    n.starts_with(&q)
        || n.split(|c: char| c.is_whitespace() || c == '-')
            .any(|w| w.starts_with(&q))
}

/// The people for `@query`: each name that has a word starting with it, the conversation's own people first, then
/// in the order given; at most [`MOST`]. `people` is each person's name and whether they're in this conversation.
pub fn people(query: &str, people: &[(String, bool)]) -> Vec<usize> {
    let mut hits: Vec<(bool, usize)> = people
        .iter()
        .enumerate()
        .filter(|(_, (n, _))| starts_a_word(n, query))
        .map(|(i, (_, here))| (!here, i))
        .collect();
    hits.sort();
    hits.into_iter().map(|(_, i)| i).take(MOST).collect()
}

/// The snippets for `/query`: all of them for `/` alone, else each with a word starting with the query, or that
/// has it anywhere; at most [`MOST`].
pub fn snippets(query: &str, snippets: &[String]) -> Vec<usize> {
    let q = query.to_lowercase();
    let mut first: Vec<usize> = Vec::new();
    let mut then: Vec<usize> = Vec::new();
    for (i, s) in snippets.iter().enumerate() {
        if q.is_empty() || starts_a_word(s, &q) {
            first.push(i);
        } else if s.to_lowercase().contains(&q) {
            then.push(i);
        }
    }
    first.into_iter().chain(then).take(MOST).collect()
}

/// The snippets kept (the examples when none have been kept yet).
pub fn snippets_from(kept: Option<&str>) -> Vec<String> {
    match kept.filter(|t| !t.trim().is_empty()) {
        None => EXAMPLE_SNIPPETS.iter().map(|s| (*s).to_string()).collect(),
        Some(t) => serde_json::from_str::<Vec<String>>(t).unwrap_or_default(),
    }
}

/// The snippets as they're kept.
pub fn snippets_text(list: &[String]) -> String {
    serde_json::Value::Array(
        list.iter()
            .map(|s| serde_json::Value::String(s.clone()))
            .collect(),
    )
    .to_string()
}

/// The emoji for `:query`: the recent ones that fit first, then each whose name starts with it, then each whose name
/// has it; at most [`MOST`]. Each as (its name, the emoji).
pub fn emoji(query: &str, recent: &[String]) -> Vec<(&'static str, &'static str)> {
    let q = query.to_lowercase();
    let fits = |name: &str| name.split('_').any(|w| w.starts_with(&q)) || name.starts_with(&q);
    let mut out: Vec<(&'static str, &'static str)> = Vec::new();
    let add = |e: (&'static str, &'static str), out: &mut Vec<(&'static str, &'static str)>| {
        if !out.iter().any(|x| x.1 == e.1) {
            out.push(e);
        }
    };
    for r in recent {
        if let Some(e) = EMOJI.iter().find(|(n, e)| *e == r.as_str() && fits(n)) {
            add(*e, &mut out);
        }
    }
    for e in EMOJI.iter().filter(|(n, _)| n.starts_with(&q)) {
        add(*e, &mut out);
    }
    for e in EMOJI.iter().filter(|(n, _)| fits(n) || n.contains(&q)) {
        add(*e, &mut out);
    }
    out.truncate(MOST);
    out
}

/// The recent emoji with `picked` put first.
pub fn recent_with(recent: &[String], picked: &str) -> Vec<String> {
    let mut out = vec![picked.to_string()];
    out.extend(recent.iter().filter(|r| r.as_str() != picked).cloned());
    out.truncate(MOST_RECENT);
    out
}

/// The emoji and their shortcodes (the names most apps use; `_` between words).
pub const EMOJI: &[(&str, &str)] = &[
    ("smile", "😄"),
    ("grin", "😁"),
    ("joy", "😂"),
    ("rofl", "🤣"),
    ("smiley", "😃"),
    ("slight_smile", "🙂"),
    ("upside_down", "🙃"),
    ("wink", "😉"),
    ("blush", "😊"),
    ("innocent", "😇"),
    ("heart_eyes", "😍"),
    ("star_struck", "🤩"),
    ("kiss", "😘"),
    ("yum", "😋"),
    ("tongue", "😛"),
    ("crazy", "🤪"),
    ("hug", "🤗"),
    ("thinking", "🤔"),
    ("shush", "🤫"),
    ("neutral", "😐"),
    ("expressionless", "😑"),
    ("no_mouth", "😶"),
    ("smirk", "😏"),
    ("unamused", "😒"),
    ("eye_roll", "🙄"),
    ("grimace", "😬"),
    ("relieved", "😌"),
    ("pensive", "😔"),
    ("sleepy", "😪"),
    ("sleeping", "😴"),
    ("mask", "😷"),
    ("sick", "🤢"),
    ("hot", "🥵"),
    ("cold", "🥶"),
    ("dizzy_face", "😵"),
    ("party", "🥳"),
    ("cool", "😎"),
    ("nerd", "🤓"),
    ("confused", "😕"),
    ("worried", "😟"),
    ("frown", "🙁"),
    ("open_mouth", "😮"),
    ("astonished", "😲"),
    ("flushed", "😳"),
    ("pleading", "🥺"),
    ("cry", "😢"),
    ("sob", "😭"),
    ("scream", "😱"),
    ("angry", "😠"),
    ("rage", "😡"),
    ("skull", "💀"),
    ("poop", "💩"),
    ("clown", "🤡"),
    ("ghost", "👻"),
    ("alien", "👽"),
    ("robot", "🤖"),
    ("heart", "❤️"),
    ("orange_heart", "🧡"),
    ("yellow_heart", "💛"),
    ("green_heart", "💚"),
    ("blue_heart", "💙"),
    ("purple_heart", "💜"),
    ("black_heart", "🖤"),
    ("broken_heart", "💔"),
    ("sparkling_heart", "💖"),
    ("hundred", "💯"),
    ("fire", "🔥"),
    ("sparkles", "✨"),
    ("star", "⭐"),
    ("tada", "🎉"),
    ("balloon", "🎈"),
    ("gift", "🎁"),
    ("cake", "🎂"),
    ("thumbs_up", "👍"),
    ("thumbs_down", "👎"),
    ("ok_hand", "👌"),
    ("clap", "👏"),
    ("wave", "👋"),
    ("pray", "🙏"),
    ("muscle", "💪"),
    ("raised_hands", "🙌"),
    ("fingers_crossed", "🤞"),
    ("point_up", "☝️"),
    ("point_right", "👉"),
    ("eyes", "👀"),
    ("shrug", "🤷"),
    ("facepalm", "🤦"),
    ("see_no_evil", "🙈"),
    ("dog", "🐶"),
    ("cat", "🐱"),
    ("koala", "🐨"),
    ("kangaroo", "🦘"),
    ("bird", "🐦"),
    ("fish", "🐟"),
    ("shark", "🦈"),
    ("spider", "🕷️"),
    ("snake", "🐍"),
    ("sun", "☀️"),
    ("rain", "🌧️"),
    ("rainbow", "🌈"),
    ("snowflake", "❄️"),
    ("zap", "⚡"),
    ("beach", "🏖️"),
    ("coffee", "☕"),
    ("tea", "🍵"),
    ("beer", "🍺"),
    ("beers", "🍻"),
    ("wine", "🍷"),
    ("champagne", "🍾"),
    ("pizza", "🍕"),
    ("burger", "🍔"),
    ("fries", "🍟"),
    ("taco", "🌮"),
    ("sushi", "🍣"),
    ("ice_cream", "🍦"),
    ("doughnut", "🍩"),
    ("cookie", "🍪"),
    ("avocado", "🥑"),
    ("bread", "🍞"),
    ("car", "🚗"),
    ("bus", "🚌"),
    ("train", "🚆"),
    ("plane", "✈️"),
    ("rocket", "🚀"),
    ("house", "🏠"),
    ("phone", "📱"),
    ("computer", "💻"),
    ("camera", "📷"),
    ("money", "💰"),
    ("calendar", "📅"),
    ("clock", "🕒"),
    ("bell", "🔔"),
    ("book", "📖"),
    ("pencil", "✏️"),
    ("lock", "🔒"),
    ("key", "🔑"),
    ("bulb", "💡"),
    ("soccer", "⚽"),
    ("football", "🏈"),
    ("cricket", "🏏"),
    ("trophy", "🏆"),
    ("medal", "🏅"),
    ("music", "🎵"),
    ("check", "✅"),
    ("x", "❌"),
    ("warning", "⚠️"),
    ("question", "❓"),
    ("exclamation", "❗"),
    ("australia", "🇦🇺"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn t(d: &str) -> Option<Typing> {
        typing(d).map(|(_, t)| t)
    }

    #[test]
    fn what_sets_one_off() {
        assert_eq!(t("@dec"), Some(Typing::At("dec".into())));
        assert_eq!(t("here's @Dec"), Some(Typing::At("Dec".into())));
        assert_eq!(t("haha :smi"), Some(Typing::Emoji("smi".into())));
        assert_eq!(t(":thumbs_u"), Some(Typing::Emoji("thumbs_u".into())));
        assert_eq!(t("/"), Some(Typing::Snippet(String::new())));
        assert_eq!(t("/run"), Some(Typing::Snippet("run".into())));
        assert_eq!(typing("see @sam").map(|(s, _)| s), Some(4));
        assert_eq!(typing("you’re @ja").map(|(s, _)| s), Some(9));
    }

    #[test]
    fn what_never_does() {
        // an email address, a handle with other marks, a lone @
        assert_eq!(t("mail sam@example.com"), None);
        assert_eq!(t("sam@exa"), None);
        assert_eq!(t("@declan_p"), None);
        assert_eq!(t("meet @"), None);
        assert_eq!(t("see you @ 7"), None);
        // times and ratios
        assert_eq!(t("7:30"), None);
        assert_eq!(t("at :30"), None);
        assert_eq!(t("score 2:1"), None);
        assert_eq!(t("done :"), None);
        assert_eq!(t(":a"), None);
        assert_eq!(t(":D"), None);
        assert_eq!(t(":smile:"), None);
        // links and paths; / only at the start
        assert_eq!(t("https://example.com"), None);
        assert_eq!(t("go to example.com/run"), None);
        assert_eq!(t("see /run"), None);
        assert_eq!(t("/home/me"), None);
        assert_eq!(t("1/2"), None);
        // typed on: the shortcut ended with a space
        assert_eq!(t("@dec "), None);
        assert_eq!(t(""), None);
    }

    #[test]
    fn swapping() {
        assert_eq!(swap("haha :smi", 5, "😄 "), "haha 😄 ");
        assert_eq!(swap("here's @Dec", 7, ""), "here's ");
        assert_eq!(swap("/run", 0, "Running late"), "Running late");
    }

    #[test]
    fn people_first_in_the_conversation() {
        let list = vec![
            ("Declan Plenty".to_string(), false),
            ("Sam Decker".to_string(), true),
            ("Mia Jones".to_string(), false),
            ("Dee".to_string(), false),
        ];
        assert_eq!(people("dec", &list), [1, 0]);
        assert_eq!(people("De", &list), [1, 0, 3]);
        assert_eq!(people("jo", &list), [2]);
        assert!(people("zz", &list).is_empty());
    }

    #[test]
    fn snippets_found() {
        let list = snippets_from(None);
        assert_eq!(snippets_from(Some("")), list);
        assert_eq!(list.len(), 3);
        assert_eq!(snippets("", &list), [0, 1, 2]);
        assert_eq!(snippets("run", &list), [0]);
        assert_eq!(snippets("call", &list), [1]);
        assert_eq!(snippets("ample", &list), [2]);
        let kept = snippets_text(&["One".to_string()]);
        assert_eq!(snippets_from(Some(&kept)), ["One"]);
        assert!(snippets_from(Some("[]")).is_empty());
    }

    #[test]
    fn emoji_found() {
        assert_eq!(emoji("thumbs", &[]).first(), Some(&("thumbs_up", "👍")));
        assert_eq!(emoji("up", &[]).first(), Some(&("upside_down", "🙃")));
        // the recent first
        let recent = vec!["😁".to_string()];
        assert_eq!(emoji("gr", &recent).first(), Some(&("grin", "😁")));
        assert!(emoji("gr", &[]).iter().any(|e| e.0 == "grimace"));
        assert!(emoji("zzzq", &[]).is_empty());
        assert!(emoji("s", &[]).len() <= MOST);
        assert_eq!(recent_with(&["a".into(), "b".into()], "b"), ["b", "a"]);
        // each emoji and name once
        for (i, (n, e)) in EMOJI.iter().enumerate() {
            assert!(
                !EMOJI.iter().skip(i + 1).any(|(n2, e2)| n2 == n || e2 == e),
                "{n}"
            );
        }
    }
}
