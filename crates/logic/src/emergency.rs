//! Emergency calls (TALK-08): an emergency number can never be blocked, and for 24 hours after any call to one,
//! nothing is blocked, rejected or silenced, hidden numbers included, because emergency services often ring back from
//! a withheld number. When the last emergency call was is this phone's own (a small file beside the state file),
//! never synced or backed up.

use std::fs;
use std::path::Path;

/// The emergency numbers known everywhere: Australia's 000 and 106 (the text relay), 112 (any mobile, anywhere) and
/// 911 (passed on to the local service by most mobiles). The SIM's own list is added to these.
pub const NUMBERS: [&str; 4] = ["000", "112", "106", "911"];

/// How long after a call to an emergency number nothing is blocked: 24 hours.
pub const QUIET_MS: i64 = 24 * 60 * 60 * 1000;

/// The file beside the state file that keeps when the last emergency call was (ms since 1970).
pub const FILE: &str = "emergency-call";

fn digits(number: &str) -> String {
    number.chars().filter(char::is_ascii_digit).collect()
}

/// Whether a number is an emergency number: one of [`NUMBERS`] or the SIM's own list (`sim`), by its digits only,
/// so "000", "0 0 0" and "+000" all count.
pub fn is_emergency(number: &str, sim: &[String]) -> bool {
    let d = digits(number);
    if d.is_empty() {
        return false;
    }
    NUMBERS.contains(&d.as_str()) || sim.iter().any(|s| digits(s) == d)
}

/// Whether the 24 hours after an emergency call (`last`: when, ms) are still running at `now`. A time ahead of the
/// clock (the clock was put back) counts as running too, up to a day ahead: safe beats quiet.
pub fn quiet(last: Option<i64>, now: i64) -> bool {
    let Some(t) = last else {
        return false;
    };
    now.saturating_sub(t) < QUIET_MS && t.saturating_sub(now) < QUIET_MS
}

/// Whether a call about to ring must ring whatever the settings say: it's from an emergency number, or the 24 hours
/// after an emergency call are running.
pub fn let_ring(number: &str, sim: &[String], last: Option<i64>, now: i64) -> bool {
    is_emergency(number, sim) || quiet(last, now)
}

/// When the last emergency call was, from the file in `dir` (`None` when there wasn't one).
pub fn last(dir: &Path) -> Option<i64> {
    fs::read_to_string(dir.join(FILE))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Keeps `at` as when the last emergency call was (only ever later than what's kept). False when it couldn't be
/// written.
pub fn called(dir: &Path, at: i64) -> bool {
    if last(dir).is_some_and(|t| t >= at) {
        return true;
    }
    fs::create_dir_all(dir).is_ok() && fs::write(dir.join(FILE), at.to_string()).is_ok()
}

/// The newest call to or from an emergency number in the call log's rows (`PlentyTelecom.callLog`'s JSON): a call
/// made from another app, such as the lock screen's emergency dialler, that this app never saw.
pub fn newest_in_log(json_text: &str, sim: &[String]) -> Option<i64> {
    crate::rows::calls_from_log(json_text, |_| 0)
        .into_iter()
        .filter(|c| is_emergency(&c.number, sim))
        .map(|c| c.start)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 60 * 60 * 1000;

    #[test]
    fn emergency_numbers_are_known_by_their_digits() {
        for n in ["000", "0 0 0", "+000", "112", "106", "911"] {
            assert!(is_emergency(n, &[]), "{n}");
        }
        for n in ["", "Private", "0000", "1000", "0491 570 006", "13 11 14"] {
            assert!(!is_emergency(n, &[]), "{n}");
        }
        // the SIM's own list counts too
        assert!(is_emergency("999", &["999".to_string()]));
        assert!(!is_emergency("999", &[]));
    }

    #[test]
    fn for_a_day_after_an_emergency_call_everything_rings() {
        let at = 1_000 * HOUR;
        assert!(!quiet(None, at));
        assert!(quiet(Some(at), at));
        assert!(quiet(Some(at), at + 23 * HOUR));
        assert!(!quiet(Some(at), at + 24 * HOUR));
        // the clock put back an hour: still running
        assert!(quiet(Some(at), at - HOUR));
        // a hidden number from anyone rings in the day after; an emergency number always rings
        assert!(let_ring("", &[], Some(at), at + HOUR));
        assert!(!let_ring("", &[], Some(at), at + 25 * HOUR));
        assert!(let_ring("000", &[], None, at));
    }

    #[test]
    fn the_last_emergency_call_is_kept_and_only_moves_later() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(last(d.path()), None);
        assert!(called(d.path(), 500));
        assert!(called(d.path(), 400));
        assert_eq!(last(d.path()), Some(500));
        assert!(called(d.path(), 900));
        assert_eq!(last(d.path()), Some(900));
    }

    #[test]
    fn an_emergency_call_made_elsewhere_is_found_in_the_call_log() {
        let log = r#"[{"id":"1","number":"0491 570 006","type":2,"start":100,"duration":5},
            {"id":"2","number":"000","type":2,"start":300,"duration":60},
            {"id":"3","number":"112","type":2,"start":200,"duration":0}]"#;
        assert_eq!(newest_in_log(log, &[]), Some(300));
        assert_eq!(newest_in_log("[]", &[]), None);
    }
}
