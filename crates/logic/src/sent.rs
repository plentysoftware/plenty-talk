//! Whether a text went, what to say under it, and why a picture message didn't come (0.25.0; Declan, 27 Dec: "Not
//! sent" came up for texts the other person got, and a picture message that didn't come looked like a text from
//! them).
//!
//! - **A text went** when Android's answer for each of its parts is `Activity.RESULT_OK` (-1) or
//!   `SmsManager.RESULT_ERROR_NONE` (0, "no error", which some phones and carriers give for SMS over IMS). Only the
//!   error codes (1 and up) are a failure. A long text is sent in parts: it went only when every part did, and the
//!   answer is known when its last part's comes ([`Parts`]). A delivery report that says it arrived puts right any
//!   "not sent" before it.
//! - **Under the newest text sent, and under any that failed:** "Sending…", "Sent", "Delivered" (only when a
//!   delivery report really came) or, in red, "Not sent · Tap to try again" ([`status`], [`line`]).
//! - **A picture message that didn't come:** what Android's answer means, in words ([`mms_reason`]).

use std::collections::HashSet;

/// The kept file of picture messages that couldn't be downloaded: each one's transaction id → why ([`mms_reason`]'s
/// word key), so its row in the conversation says so until it's downloaded.
pub const MMS_FAILED: &str = "mms-failed";

/// What a sent text's line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Not answered yet (the outbox, or queued).
    Sending,
    /// Sent.
    Sent,
    /// A delivery report said it arrived.
    Delivered,
    /// It didn't go.
    Failed,
}

/// Android's SMS boxes (`Telephony.TextBasedSmsColumns.MESSAGE_TYPE_*`).
pub mod sms_box {
    /// Received.
    pub const INBOX: i64 = 1;
    /// Sent.
    pub const SENT: i64 = 2;
    /// Being sent.
    pub const OUTBOX: i64 = 4;
    /// Didn't go.
    pub const FAILED: i64 = 5;
    /// Waiting to be sent.
    pub const QUEUED: i64 = 6;
}

/// A delivery report's "arrived" (`Telephony.TextBasedSmsColumns.STATUS_COMPLETE`).
pub const STATUS_COMPLETE: i64 = 0;

/// Whether Android's answer for one part of a sent text means it went.
pub fn sent_ok(code: i64) -> bool {
    code == -1 || code == 0
}

/// A text's line from its box and its delivery status; `None` for a text that came in.
pub fn status(in_box: i64, delivery: i64) -> Option<Status> {
    match in_box {
        sms_box::OUTBOX | sms_box::QUEUED => Some(Status::Sending),
        sms_box::FAILED => Some(Status::Failed),
        sms_box::SENT if delivery == STATUS_COMPLETE => Some(Status::Delivered),
        sms_box::SENT => Some(Status::Sent),
        _ => None,
    }
}

/// The word key for a line, and whether it's a failure (red, with the alert icon, tap to try again).
pub fn line(s: Status) -> (&'static str, bool) {
    match s {
        Status::Sending => ("talk_status_sending", false),
        Status::Sent => ("talk_status_sent", false),
        Status::Delivered => ("talk_status_delivered", false),
        Status::Failed => ("talk_status_failed", true),
    }
}

/// Which of a conversation's texts show a line, oldest first: `statuses` each text's line (`None` for one that came
/// in). The newest sent text shows its line, and every failed one does, wherever it is.
pub fn shown_lines(statuses: &[Option<Status>]) -> Vec<Option<Status>> {
    let newest = statuses.iter().rposition(Option::is_some);
    statuses
        .iter()
        .enumerate()
        .map(|(i, s)| match s {
            Some(Status::Failed) => Some(Status::Failed),
            Some(s) if Some(i) == newest => Some(*s),
            _ => None,
        })
        .collect()
}

/// The answers for long texts' parts until each text's last part's comes: a text failed if any part did.
#[derive(Debug, Default)]
pub struct Parts {
    failed: HashSet<String>,
}

impl Parts {
    /// One part's answer (`code`) for the text `id`; `last` for its last part. `Some(went)` once the last part's
    /// answer is in, `None` before.
    pub fn part(&mut self, id: &str, last: bool, code: i64) -> Option<bool> {
        let failed = !sent_ok(code) || self.failed.contains(id);
        if !last {
            if failed {
                self.failed.insert(id.to_string());
            }
            return None;
        }
        self.failed.remove(id);
        Some(!failed)
    }
}

/// The word key for why a picture message couldn't be downloaded, from Android's answer
/// (`SmsManager.MMS_ERROR_*`); `None`: no answer came (the download couldn't be started).
pub fn mms_reason(code: Option<i64>) -> &'static str {
    match code {
        None => "talk_mms_why_start",
        // MMS_ERROR_NO_DATA_NETWORK, MMS_ERROR_DATA_DISABLED (11)
        Some(8 | 11) => "talk_mms_why_data",
        // MMS_ERROR_UNABLE_CONNECT_MMS, MMS_ERROR_HTTP_FAILURE, MMS_ERROR_MMS_DISABLED_BY_CARRIER
        Some(3 | 4 | 12) => "talk_mms_why_carrier",
        // MMS_ERROR_CONFIGURATION_ERROR, MMS_ERROR_INVALID_APN
        Some(7 | 2) => "talk_mms_why_settings",
        // MMS_ERROR_INVALID_SUBSCRIPTION_ID, MMS_ERROR_INACTIVE_SUBSCRIPTION
        Some(9 | 10) => "talk_mms_why_sim",
        _ => "talk_mms_why_other",
    }
}

/// The file in the app's own folder with the last [`LOG_LINES`] things said about sending texts and downloading
/// picture messages (codes, SIM, reasons; never a number or words), added to Send feedback's details when they're
/// ticked, so Declan can share why something didn't go.
pub const LOG_FILE: &str = "texts-log.txt";

/// How many lines the texts' log keeps.
pub const LOG_LINES: usize = 60;

/// The texts' log with `line` added at `at_ms` (the phone's zone `offset_ms` ahead of UTC), the oldest lines dropped.
pub fn log_with(old: &str, line: &str, at_ms: i64, offset_ms: i64) -> String {
    let new = format!("{} {line}", stamp(at_ms.saturating_add(offset_ms)));
    let mut lines: Vec<&str> = old.lines().filter(|l| !l.trim().is_empty()).collect();
    lines.push(&new);
    let from = lines.len().saturating_sub(LOG_LINES);
    let kept: Vec<&str> = lines.into_iter().skip(from).collect();
    kept.join("\n") + "\n"
}

/// A time as "2026-12-27 19:55:02" (UTC of the time given).
fn stamp(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // days since 1970 to a date (Howard Hinnant's civil_from_days)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (h, m, s) = (rest / 3600, rest % 3600 / 60, rest % 60);
    format!("{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_error_code_is_a_failure() {
        assert!(sent_ok(-1), "Activity.RESULT_OK");
        assert!(sent_ok(0), "SmsManager.RESULT_ERROR_NONE");
        for code in [1, 2, 3, 4, 5, 6, 7, 8, 100] {
            assert!(!sent_ok(code), "{code}");
        }
    }

    #[test]
    fn a_long_text_went_only_when_every_part_did() {
        let mut p = Parts::default();
        assert_eq!(p.part("content://sms/1", true, -1), Some(true));
        assert_eq!(p.part("content://sms/1", true, 0), Some(true));
        // three parts, the middle one failed
        assert_eq!(p.part("content://sms/2", false, -1), None);
        assert_eq!(p.part("content://sms/2", false, 1), None);
        assert_eq!(p.part("content://sms/2", true, -1), Some(false));
        // two quick texts in a row, their answers mixed: each its own
        assert_eq!(p.part("content://sms/3", false, -1), None);
        assert_eq!(p.part("content://sms/4", false, 4), None);
        assert_eq!(p.part("content://sms/3", true, -1), Some(true));
        assert_eq!(p.part("content://sms/4", true, -1), Some(false));
        // and nothing left over for a text sent again under the same id
        assert_eq!(p.part("content://sms/4", true, -1), Some(true));
    }

    #[test]
    fn the_newest_sent_text_and_every_failed_one_show_a_line() {
        assert_eq!(status(sms_box::INBOX, -1), None);
        assert_eq!(status(sms_box::OUTBOX, -1), Some(Status::Sending));
        assert_eq!(status(sms_box::QUEUED, -1), Some(Status::Sending));
        assert_eq!(status(sms_box::SENT, -1), Some(Status::Sent));
        // a report still pending isn't delivered
        assert_eq!(status(sms_box::SENT, 32), Some(Status::Sent));
        let done = status(sms_box::SENT, STATUS_COMPLETE);
        assert_eq!(done, Some(Status::Delivered));
        assert_eq!(status(sms_box::FAILED, -1), Some(Status::Failed));
        let all = [
            Some(Status::Failed),
            Some(Status::Sent),
            None,
            Some(Status::Delivered),
            None,
        ];
        let want = [
            Some(Status::Failed),
            None,
            None,
            Some(Status::Delivered),
            None,
        ];
        assert_eq!(shown_lines(&all), want);
        assert_eq!(line(Status::Failed), ("talk_status_failed", true));
        assert!(!line(Status::Sent).1);
    }

    #[test]
    fn the_texts_log_keeps_the_last_lines_with_their_time() {
        // 27 Dec 2026, 09:55:02 UTC; Brisbane is 10 hours ahead
        let at = 1_798_365_302_000;
        let one = log_with("", "mms: asked", at, 36_000_000);
        assert_eq!(one, "2026-12-27 19:55:02 mms: asked\n");
        assert_eq!(stamp(0), "1970-01-01 00:00:00");
        assert_eq!(stamp(951_782_400_000), "2000-02-29 00:00:00");
        let mut log = String::new();
        for i in 0..100 {
            log = log_with(&log, &format!("line {i}"), at, 0);
        }
        assert_eq!(log.lines().count(), LOG_LINES);
        assert!(log.ends_with("line 99\n"));
        assert!(log.starts_with("2026-12-27 09:55:02 line 40"));
    }

    #[test]
    fn a_picture_message_that_didnt_come_says_why() {
        assert_eq!(mms_reason(None), "talk_mms_why_start");
        assert_eq!(mms_reason(Some(8)), "talk_mms_why_data");
        assert_eq!(mms_reason(Some(4)), "talk_mms_why_carrier");
        assert_eq!(mms_reason(Some(7)), "talk_mms_why_settings");
        assert_eq!(mms_reason(Some(9)), "talk_mms_why_sim");
        assert_eq!(mms_reason(Some(1)), "talk_mms_why_other");
        for key in [
            "talk_mms_why_start",
            "talk_mms_why_data",
            "talk_mms_why_carrier",
            "talk_mms_why_settings",
            "talk_mms_why_sim",
            "talk_mms_why_other",
            "talk_status_sending",
            "talk_status_sent",
            "talk_status_delivered",
            "talk_status_failed",
        ] {
            assert!(crate::words::has(key), "{key}");
        }
    }
}
