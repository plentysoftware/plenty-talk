//! "Who's calling?" text (T20, 0.25.6, off by default): a number that isn't in the contacts doesn't ring; it goes to
//! voicemail and gets a text asking who's calling. A second call from it within 5 minutes rings. Never for a hidden
//! number, one that can't safely be texted back (another country, a likely scam: TALK-05), or during the 24 hours
//! after an emergency call (TALK-08).

use serde_json::json;

use crate::kept::Kept;
use crate::w;

/// The switch (off).
pub const ON: &str = "talk_whos_calling";
/// When each number was last sent to voicemail with the text (ms, by its digits).
pub const FILE: &str = "talk_whos_calling_seen";
/// A second call within this rings.
pub const AGAIN_MS: i64 = 5 * 60_000;

/// The text.
pub fn words() -> String {
    w("talk_whos_calling_words")
}

/// Whether this call goes to voicemail with the text.
pub fn decide(
    k: &Kept,
    number: &str,
    known: bool,
    can_text: bool,
    let_ring: bool,
    now: i64,
) -> bool {
    if !k.on(ON) || known || !can_text || let_ring || talk::numbers::hidden(number) {
        return false;
    }
    if crate::emergency::is_emergency(number, &[]) {
        return false;
    }
    let d = talk::numbers::digits(number);
    let last = k.get(FILE, &d).and_then(|v| v.as_i64());
    last.is_none_or(|t| now - t > AGAIN_MS || t > now)
}

/// Notes that the number was sent to voicemail now, so a second call soon rings.
pub fn note(k: &mut Kept, number: &str, now: i64) {
    k.set(FILE, &talk::numbers::digits(number), json!(now));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_until_turned_on_and_a_second_call_rings() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert!(!decide(&k, "0491 570 156", false, true, false, 1_000));
        assert!(k.set(talk::settings::MAIN, ON, json!(true)));
        assert!(decide(&k, "0491 570 156", false, true, false, 1_000));
        assert!(
            !decide(&k, "0491 570 156", true, true, false, 1_000),
            "a contact rings"
        );
        assert!(
            !decide(&k, "0491 570 156", false, false, false, 1_000),
            "not one to text back"
        );
        assert!(
            !decide(&k, "0491 570 156", false, true, true, 1_000),
            "the emergency day"
        );
        assert!(!decide(&k, "000", false, true, false, 1_000));
        note(&mut k, "0491 570 156", 1_000);
        assert!(!decide(
            &k,
            "0491570156",
            false,
            true,
            false,
            1_000 + 60_000
        ));
        assert!(decide(
            &k,
            "0491570156",
            false,
            true,
            false,
            1_000 + AGAIN_MS + 1
        ));
        assert!(words().contains("Who's calling?"));
    }
}
