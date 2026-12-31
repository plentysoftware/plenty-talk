//! The answers to the phone's events (handover §8.3): a call to screen before it rings, the call notification's
//! words and what to do, the call bar, and a text that arrived. Plain Rust over the engine and what's kept, so it's
//! tested here; the app hands the answers to the shell.

use plenty_shell::telecom::{Button, CallAnswer, CallsNow, LiveCall, ScreenAnswer, SmsIn};
use talk::callbar;
use talk::flavour::Flavour;
use talk::scam::{self, Verdict};

use crate::kept::Kept;
use crate::{fill, w};

/// What the app knows about a number: the contact's name, if it's one.
pub trait Names {
    /// The contact's name for a number, if any.
    fn name_of(&self, number: &str) -> Option<String>;
}

impl<F: Fn(&str) -> Option<String>> Names for F {
    fn name_of(&self, number: &str) -> Option<String> {
        self(number)
    }
}

/// The scam check for a number, by the settings (`Clear` when the checks are off).
pub fn scam_verdict(k: &Kept, country_code: &str, number: &str, known: bool) -> Verdict {
    if !k.on(talk::settings::SCAM_CHECK) {
        return Verdict::Clear;
    }
    scam::check_number(number, country_code, &k.scam_own(), known, &[])
}

/// The scam check made once for a whole list (0.23.1, TF-02): what's kept is read once, not again for every row.
#[derive(Debug, Clone)]
pub struct ScamCheck {
    on: bool,
    own: scam::Own,
}

impl ScamCheck {
    /// The check as the settings and the reports kept say now.
    pub fn new(k: &Kept) -> ScamCheck {
        let on = k.on(talk::settings::SCAM_CHECK);
        ScamCheck {
            on,
            own: if on {
                k.scam_own()
            } else {
                scam::Own::default()
            },
        }
    }

    /// The same answer [`scam_verdict`] gives.
    pub fn verdict(&self, country_code: &str, number: &str, known: bool) -> Verdict {
        if !self.on {
            return Verdict::Clear;
        }
        scam::check_number(number, country_code, &self.own, known, &[])
    }
}

/// The answer to a call before it rings (the call-screening service). `let_ring`: the call must ring whatever the
/// settings say (TALK-08: it's from an emergency number, or a call to one was made in the last 24 hours;
/// [`crate::emergency::let_ring`]). A rejected call always goes in the call log, so a call back is never lost.
pub fn screen(
    k: &Kept,
    number: &str,
    hidden: bool,
    known: bool,
    verdict: &Verdict,
    let_ring: bool,
) -> ScreenAnswer {
    if let_ring {
        return ScreenAnswer::default();
    }
    let hidden = hidden || talk::numbers::hidden(number);
    // a rejected call always goes in the call log (Plenty Core 0.35.0, TALK-08): nothing more to say
    let rejected = ScreenAnswer {
        block: true,
        ..ScreenAnswer::default()
    };
    if hidden && k.on("block_hidden_numbers") {
        return rejected;
    }
    if !known && !hidden && k.on("block_unknown_numbers") {
        return rejected;
    }
    if scam::block(verdict, k.on(talk::settings::SCAM_BLOCK)) {
        return rejected;
    }
    if !known && k.on("plenty_silence_unknown") {
        return ScreenAnswer {
            silence: true,
            ..ScreenAnswer::default()
        };
    }
    ScreenAnswer::default()
}

/// The setting that says Declan was told once where a text back goes (TALK-05).
pub const TEXT_BACK_TOLD: &str = "talk_text_back_told";

/// Whether a number is from another country than the SIM's (`country_code`, "61" in Australia).
pub fn international(number: &str, country_code: &str) -> bool {
    scam::full(number, country_code).is_some_and(|f| !f.starts_with(&format!("+{country_code}")))
}

/// Whether a call's number may be texted back from the call (TALK-05): never a hidden number, one from another
/// country, or one the scam check flags, because the text goes to the number shown, which may not be who rang.
pub fn can_text_back(number: &str, country_code: &str, verdict: &Verdict) -> bool {
    !talk::numbers::hidden(number)
        && !international(number, country_code)
        && matches!(verdict, Verdict::Clear)
}

/// The words for a verdict ("" when clear).
pub fn verdict_words(v: &Verdict) -> String {
    match v {
        Verdict::Clear => String::new(),
        Verdict::Suspicious(_) => w("talk_suspicious_number"),
        Verdict::Scam(_) => w("talk_potential_scam"),
    }
}

fn title_of(c: &LiveCall, names: &dyn Names) -> String {
    if talk::numbers::hidden(&c.number) {
        return w("talk_hidden_number");
    }
    names.name_of(&c.number).unwrap_or_else(|| c.number.clone())
}

/// The calls as the engine's call bar sees them.
pub fn bar_calls(now: &CallsNow, names: &dyn Names) -> Vec<callbar::Call> {
    now.calls
        .iter()
        .map(|c| callbar::Call {
            id: c.id.clone(),
            number: c.number.clone(),
            name: names.name_of(&c.number),
            state: match c.state.as_str() {
                "ringing" => callbar::State::Ringing,
                "active" => callbar::State::Active,
                "holding" => callbar::State::Holding,
                "ended" => callbar::State::Ended,
                _ => callbar::State::Dialling,
            },
            connected_at: (c.connected > 0).then_some(c.connected),
        })
        .collect()
}

/// The answer to any change in the calls: the notification's words and buttons, whether to open the call screen
/// now (only for a ringing call with "Incoming calls full screen" on; otherwise Android's full-screen intent shows
/// it when the phone isn't in use), and whether to turn the screen off at the ear.
pub fn calls(f: Flavour, k: &Kept, now: &CallsNow, names: &dyn Names, warning: &str) -> CallAnswer {
    let _ = f;
    let Some(main) = main_call(now) else {
        return CallAnswer::default();
    };
    let ringing = main.state == "ringing";
    // waiting for its SIM ("ask every time" with two SIMs, Plenty Core 0.34.5): the call screen opens with the SIMs
    let choosing = main.state == "choose_sim";
    let title = title_of(main, names);
    let mut text = match main.state.as_str() {
        "ringing" => w("talk_incoming_call"),
        "holding" => w("talk_on_hold"),
        "active" => w("talk_channel_call"),
        "choose_sim" => w("talk_choose_sim"),
        _ => w("talk_calling"),
    };
    if !warning.is_empty() {
        text = format!("{text} · {warning}");
    }
    let buttons = if ringing {
        vec![
            Button {
                label: w("talk_decline"),
                action: "decline".into(),
            },
            Button {
                label: w("talk_answer"),
                action: "answer".into(),
            },
        ]
    } else {
        vec![
            Button {
                label: w("talk_mute"),
                action: "mute".into(),
            },
            Button {
                label: w("talk_speaker"),
                action: "speaker".into(),
            },
            Button {
                label: w("talk_end_call"),
                action: "end".into(),
            },
        ]
    };
    CallAnswer {
        channel: if ringing {
            "simple_dialer_call_high_priority".into()
        } else {
            "simple_dialer_call".into()
        },
        channel_name: if ringing {
            w("talk_channel_ringing")
        } else {
            w("talk_channel_call")
        },
        title,
        text,
        ringing,
        buttons,
        open: (ringing && k.on("always_show_fullscreen")) || choosing,
        // at the ear while it's dialling too, as Fossify's (the screen goes dark once the phone is held up)
        ear: matches!(main.state.as_str(), "active" | "dialling")
            && !k.on("disable_proximity_sensor")
            && (now.route.is_empty() || now.route == "earpiece"),
        // the caller as the notice's person is the app's (it knows the contact): see `person`
        person: String::new(),
    }
}

/// The call the notice and the screen are about: the ringing one, else the active one, else the first not ended.
pub fn main_call(now: &CallsNow) -> Option<&LiveCall> {
    let live: Vec<&LiveCall> = now.calls.iter().filter(|c| c.state != "ended").collect();
    live.iter()
        .find(|c| c.state == "ringing")
        .or_else(|| live.iter().find(|c| c.state == "active"))
        .or_else(|| live.first())
        .copied()
}

/// Whether the call screen opens again (Fossify's way): the call it was about (`before`, its id) has ended or gone
/// and another call is still there (the other of two, on hold), so the person never loses it.
pub fn reopen(before: &str, now: &CallsNow) -> bool {
    if before.is_empty() {
        return false;
    }
    let still = now
        .calls
        .iter()
        .any(|c| c.id == before && c.state != "ended");
    !still && main_call(now).is_some()
}

/// What the call bar's spoken words say.
pub fn bar_spoken(title: &str, time: &str) -> String {
    fill("talk_call_bar_spoken", &[title, time])
}

/// What to do with a text that arrived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextIn {
    /// Keep it in Android's inbox (false: blocked, dropped as 0.20.4 dropped blocked texts).
    pub keep: bool,
    /// Show a notification.
    pub notify: bool,
    /// The one-time code in it, for Copy on the notification.
    pub code: Option<String>,
    /// The scam check's verdict.
    pub verdict: Verdict,
}

/// Decides about a text that arrived: blocked words (`blocked_keywords`), numbers not in contacts or hidden when
/// those are blocked, scam numbers when they're sent away; muted conversations keep it but stay quiet.
pub fn text_in(k: &Kept, t: &SmsIn, known: bool, muted: bool, country_code: &str) -> TextIn {
    let lower = t.body.to_lowercase();
    let words: Vec<String> = k
        .get(talk::settings::MAIN, "blocked_keywords")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_str().map(|s| s.trim().to_lowercase()))
        .filter(|s| !s.is_empty())
        .collect();
    let verdict = if k.on(talk::settings::SCAM_CHECK) {
        scam::check_text(&t.address, &t.body, country_code, &k.scam_own(), known, &[])
    } else {
        Verdict::Clear
    };
    let hidden = talk::numbers::hidden(&t.address);
    // Block by prefix (T28, 0.25.6): a silenced text comes in without a notice
    let rule = crate::block_rules::for_text(k, &t.address, country_code, known);
    let blocked = words.iter().any(|w| lower.contains(w.as_str()))
        || rule == Some(crate::block_rules::Act::Block)
        || (hidden && k.on("block_hidden_numbers"))
        || (!known && !hidden && k.on("block_unknown_numbers"))
        || scam::block(&verdict, k.on(talk::settings::SCAM_BLOCK));
    let code = if k.on_in(talk::settings::MESSAGE_EXTRAS, "copy_codes") {
        talk::texts::code_in(&t.body)
    } else {
        None
    };
    TextIn {
        keep: !blocked,
        notify: !blocked && !muted && rule.is_none(),
        code,
        verdict,
    }
}

/// A picture message that arrived, as a text for [`text_in`] and its notification (0.24.4: a picture message is
/// blocked, muted, scam-checked and shown with Reply exactly as a text is): from its sender, its words joined (or
/// `picture`, "Picture", when it has none), sent when it says (milliseconds; 0 when it doesn't say).
pub fn mms_as_text(m: &talk::mms::Pdu, picture: &str) -> SmsIn {
    let words: Vec<String> = m.parts.iter().filter_map(talk::mms::Part::text).collect();
    let at = m.date.max(0).saturating_mul(1000);
    SmsIn {
        address: m.from.clone(),
        body: if words.is_empty() {
            picture.to_string()
        } else {
            words.join(" ")
        },
        date: at,
        sent: at,
        ..SmsIn::default()
    }
}

/// One button on the call screen, as 0.20.4's call screen had them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallButton {
    /// What it does: `mute`, `keypad`, `speaker`, `hold`, `add`, `swap`, `merge` or `manage`.
    pub id: &'static str,
    /// Its words' key.
    pub word: &'static str,
    /// Its icon.
    pub icon: &'static str,
    /// Shown as on (muted, on the speaker, on hold).
    pub on: bool,
    /// Can be pressed now.
    pub enabled: bool,
}

/// The call screen's buttons for the calls now (`main`: the call shown): Mute, Keypad, Speaker, Hold and Add call
/// always; with two calls, Swap and Merge; in a group call, Manage (and Swap when the carrier lets the group swap).
pub fn call_buttons(now: &CallsNow, main: &str) -> Vec<CallButton> {
    let b = |id, word, icon, on, enabled| CallButton {
        id,
        word,
        icon,
        on,
        enabled,
    };
    let live: Vec<&LiveCall> = now
        .calls
        .iter()
        .filter(|c| c.state != "ended" && c.parent.is_empty())
        .collect();
    let m = live
        .iter()
        .find(|c| c.id == main)
        .or_else(|| live.iter().find(|c| c.state == "active"))
        .or_else(|| live.first())
        .copied();
    let held = m.is_some_and(|c| c.state == "holding");
    // on (in the accent) whenever the sound isn't on the earpiece: the speaker, Bluetooth or a headset (part 2, 2)
    let speaker = !now.route.is_empty() && now.route != "earpiece";
    let mut out = vec![
        b("mute", "talk_mute", "mute", now.muted, true),
        b("keypad", "talk_keypad", "dialpad", false, true),
        b(
            "speaker",
            if now
                .routes
                .iter()
                .any(|r| r == "bluetooth" || r == "headset")
            {
                "talk_sound"
            } else {
                "talk_speaker"
            },
            "speaker",
            speaker,
            true,
        ),
        b(
            "hold",
            "talk_hold",
            "hold",
            held,
            m.is_some_and(|c| c.can_hold || c.state == "holding"),
        ),
        b("add", "talk_add_call", "add-call", false, true),
    ];
    if live.len() >= 2 {
        out.push(b("swap", "talk_swap", "swap", false, true));
        out.push(b(
            "merge",
            "talk_merge",
            "merge",
            false,
            live.iter().any(|c| c.can_merge),
        ));
    } else if m.is_some_and(|c| c.conference) {
        if m.is_some_and(|c| c.can_swap) {
            out.push(b("swap", "talk_swap", "swap", false, true));
        }
        out.push(b("manage", "talk_manage", "people", false, true));
    }
    out
}

/// The sound's places to choose from (`earpiece`, `speaker`, `bluetooth`, `headset`, as the phone has them) and their
/// words, when there are more than two; `None` when Speaker only switches between the phone and the speaker.
pub fn sound_places(now: &CallsNow) -> Option<Vec<(String, String)>> {
    (now.routes.len() > 2).then(|| {
        now.routes
            .iter()
            .map(|r| {
                let word = match r.as_str() {
                    "speaker" => w("talk_speaker"),
                    "bluetooth" => w("talk_bluetooth"),
                    "headset" => w("talk_headset"),
                    _ => w("talk_earpiece"),
                };
                (r.clone(), word)
            })
            .collect()
    })
}

/// A new text's notification buttons, as 0.20.4's: Reply typed in the notification (the quick replies offered as
/// one tap; not for a sender whose name is letters, such as a bank's, which can't be answered), Copy the code (a
/// one-time code, when Copy button for codes is on), and Mark as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextButtons {
    /// Reply: its id (`reply:<number>`), its words and the ready answers.
    pub reply: Option<(String, String, Vec<String>)>,
    /// The other buttons (id, words): `code:<code>`, `read:<number>`.
    pub actions: Vec<(String, String)>,
}

/// The buttons on a new text's notification from `address` (`code`: the one-time code in it, from [`text_in`]).
pub fn text_buttons(k: &Kept, address: &str, code: Option<&str>, row: Option<&str>) -> TextButtons {
    let answerable = address.chars().any(|c| c.is_ascii_digit())
        && !address.chars().any(char::is_alphabetic)
        && !talk::numbers::hidden(address);
    let reply = answerable.then(|| {
        (
            format!("reply:{address}"),
            w("talk_reply"),
            k.quick_replies(),
        )
    });
    let mut actions = Vec::new();
    if let Some(c) = code.filter(|c| !c.is_empty()) {
        actions.push((format!("code:{c}"), fill("talk_copy_code", &[c])));
    }
    // a sender that can't be answered ("MyBank", Fossify's way): Delete in Reply's place, for that text's row
    if reply.is_none() {
        if let Some(r) = row.filter(|r| r.starts_with("content://")) {
            actions.push((format!("delete:{r}"), w("talk_delete")));
        }
    }
    actions.push((format!("read:{address}"), w("talk_mark_read")));
    TextButtons { reply, actions }
}

/// A notification's title, words and buttons (id, words).
pub type NoteParts = (String, String, Vec<(String, String)>);

/// The missed-call notification's number (one for all missed calls, as Android's own).
pub const MISSED_NOTE: i32 = 0x7A1C01;

/// The missed-call notification (Declan's answer, 16 December 2026: once the app is the default phone app, it shows
/// what Android showed before): `None` when there's nothing missed (take it away). Otherwise its title, words and
/// buttons (Call back and Text for one number; `texts` says whether this app texts or hands over to the texting app).
/// `text_back`: Text is shown only when [`can_text_back`] says so and Declan was told where it goes (TALK-05).
/// `later`: Call back later's Later button (Settings › Calls, on).
pub fn missed(
    count: i64,
    number: &str,
    name: Option<&str>,
    text_back: bool,
    later: bool,
) -> Option<NoteParts> {
    if count <= 0 {
        return None;
    }
    let who = if number.trim().is_empty() || talk::numbers::hidden(number) {
        w("talk_hidden_number")
    } else {
        name.map(str::to_string)
            .unwrap_or_else(|| talk::numbers::format_au(number))
    };
    let title = if count == 1 {
        w("talk_missed_call")
    } else {
        fill("talk_missed_calls", &[&count.to_string()])
    };
    let mut actions = Vec::new();
    if !number.trim().is_empty() && !talk::numbers::hidden(number) {
        actions.push((format!("callback:{number}"), w("talk_call_back")));
        if text_back {
            actions.push((format!("text:{number}"), w("talk_text")));
        }
        // Call back later (T9, 0.25.6): an hour from now, from the notice (the full menu is in the app)
        if later {
            actions.push((
                format!("{}{number}", crate::call_later::PREFIX),
                w("talk_later"),
            ));
        }
    }
    Some((title, who, actions))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use talk::settings::MAIN;

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    #[test]
    fn the_scam_check_made_once_answers_as_the_one_made_each_time() {
        let (_d, mut k) = kept();
        let numbers = [
            "0400 111 222",
            "+61 400 111 222",
            "+234 803 123 4567",
            "1900 123 456",
            "+44 20 7946 0000",
            "Private",
            "",
        ];
        for on in [true, false] {
            let _ = k.set(MAIN, talk::settings::SCAM_CHECK, json!(on));
            let once = ScamCheck::new(&k);
            for n in numbers {
                for known in [true, false] {
                    assert_eq!(
                        once.verdict("61", n, known),
                        scam_verdict(&k, "61", n, known),
                        "{n}, known {known}, check {on}"
                    );
                }
            }
        }
    }

    fn call(id: &str, number: &str, state: &str) -> LiveCall {
        LiveCall {
            id: id.into(),
            number: number.into(),
            state: state.into(),
            ..LiveCall::default()
        }
    }

    #[test]
    fn screening_by_the_settings() {
        let (_d, mut k) = kept();
        let clear = Verdict::Clear;
        assert_eq!(
            screen(&k, "0400", false, false, &clear, false),
            ScreenAnswer::default()
        );
        k.set(MAIN, "plenty_silence_unknown", json!(true));
        assert_eq!(
            screen(&k, "0400", false, false, &clear, false),
            ScreenAnswer {
                silence: true,
                ..ScreenAnswer::default()
            }
        );
        assert_eq!(
            screen(&k, "0400", false, true, &clear, false),
            ScreenAnswer::default()
        );
        k.set(MAIN, "block_hidden_numbers", json!(true));
        assert!(screen(&k, "", true, false, &clear, false).block);
        // a rejected call always goes in the call log (TALK-08), so a call back is never lost
        assert!(!screen(&k, "", true, false, &clear, false)
            .to_json()
            .contains("skip"));
        let scam = Verdict::Scam(scam::Why::Reported);
        assert!(!screen(&k, "0400", false, true, &scam, false).block);
        k.set(MAIN, talk::settings::SCAM_BLOCK, json!(true));
        assert!(screen(&k, "0400", false, true, &scam, false).block);
        assert!(!screen(&k, "0400", false, true, &scam, false)
            .to_json()
            .contains("skip"));
    }

    #[test]
    fn after_an_emergency_call_nothing_is_blocked_rejected_or_silenced() {
        let (_d, mut k) = kept();
        for key in [
            "block_hidden_numbers",
            "block_unknown_numbers",
            "plenty_silence_unknown",
            talk::settings::SCAM_BLOCK,
        ] {
            k.set(MAIN, key, json!(true));
        }
        let scam = Verdict::Scam(scam::Why::Reported);
        let now = 1_000_000_000;
        let an_hour_ago = Some(now - 60 * 60 * 1000);
        // hidden (emergency services ring back withheld), unknown and scam calls all ring in the day after
        for (number, hidden, verdict) in [
            ("", true, &Verdict::Clear),
            ("0491 570 006", false, &Verdict::Clear),
            ("0491 570 110", false, &scam),
        ] {
            let ring = crate::emergency::let_ring(number, &[], an_hour_ago, now);
            assert_eq!(
                screen(&k, number, hidden, false, verdict, ring),
                ScreenAnswer::default(),
                "{number}"
            );
        }
        // a call from an emergency number always rings, with no emergency call made
        let ring = crate::emergency::let_ring("000", &[], None, now);
        assert_eq!(
            screen(&k, "000", false, false, &Verdict::Clear, ring),
            ScreenAnswer::default()
        );
        // a day later the settings count again
        let ring = crate::emergency::let_ring("", &[], an_hour_ago, now + 24 * 60 * 60 * 1000);
        assert!(screen(&k, "", true, false, &Verdict::Clear, ring).block);
    }

    #[test]
    fn a_text_back_only_goes_to_a_number_that_can_be_trusted() {
        let clear = Verdict::Clear;
        assert!(can_text_back("0491 570 006", "61", &clear));
        assert!(can_text_back("+61 491 570 006", "61", &clear));
        // hidden, from another country, or flagged by the scam check: no Text
        assert!(!can_text_back("", "61", &clear));
        assert!(!can_text_back("Private", "61", &clear));
        assert!(!can_text_back("+44 7700 900123", "61", &clear));
        assert!(!can_text_back("0011 44 7700 900123", "61", &clear));
        let flagged = Verdict::Suspicious(scam::Why::Network);
        assert!(!can_text_back("0491 570 006", "61", &flagged));
        assert!(!can_text_back(
            "0491 570 006",
            "61",
            &Verdict::Scam(scam::Why::Reported)
        ));
    }

    #[test]
    fn the_call_screen_comes_back_for_the_call_left() {
        let two = CallsNow {
            calls: vec![call("a", "0400", "active"), call("b", "0411", "holding")],
            ..CallsNow::default()
        };
        assert_eq!(main_call(&two).map(|c| c.id.as_str()), Some("a"));
        assert!(!reopen("a", &two), "still on it");
        assert!(!reopen("", &two));
        let ended = CallsNow {
            calls: vec![call("a", "0400", "ended"), call("b", "0411", "holding")],
            ..CallsNow::default()
        };
        assert!(reopen("a", &ended));
        let gone = CallsNow {
            calls: vec![call("b", "0411", "holding")],
            ..CallsNow::default()
        };
        assert!(reopen("a", &gone));
        assert!(!reopen("a", &CallsNow::default()), "no call left");
        // a second call ringing while on the first: the first is still there
        let waiting = CallsNow {
            calls: vec![call("a", "0400", "active"), call("c", "0422", "ringing")],
            ..CallsNow::default()
        };
        assert_eq!(main_call(&waiting).map(|c| c.id.as_str()), Some("c"));
        assert!(!reopen("a", &waiting));
    }

    #[test]
    fn the_call_notification() {
        let (_d, mut k) = kept();
        let names = |n: &str| (n == "0400").then(|| "Sam".to_string());
        let ringing = CallsNow {
            calls: vec![call("c1", "0400", "ringing")],
            ..CallsNow::default()
        };
        let a = calls(
            Flavour::Talk,
            &k,
            &ringing,
            &names,
            &w("talk_potential_scam"),
        );
        assert_eq!(a.title, "Sam");
        assert!(a.ringing);
        assert_eq!(a.channel, "simple_dialer_call_high_priority");
        assert_eq!(a.buttons[1].action, "answer");
        assert!(a.text.ends_with("Potential scam"));
        assert!(!a.open);
        k.set(MAIN, "always_show_fullscreen", json!(true));
        assert!(calls(Flavour::Talk, &k, &ringing, &names, "").open);
        let on = CallsNow {
            calls: vec![call("c1", "", "active")],
            route: "earpiece".into(),
            ..CallsNow::default()
        };
        let a = calls(Flavour::Phone, &k, &on, &names, "");
        assert_eq!(a.title, w("talk_hidden_number"));
        assert_eq!(a.buttons.len(), 3);
        assert!(a.ear);
        let speaker = CallsNow {
            route: "speaker".into(),
            ..on.clone()
        };
        assert!(!calls(Flavour::Phone, &k, &speaker, &names, "").ear);
        // dialling: at the ear already (Fossify's); waiting for its SIM: the call screen opens to choose
        let dialling = CallsNow {
            calls: vec![call("c3", "0400", "dialling")],
            route: "earpiece".into(),
            ..CallsNow::default()
        };
        assert!(calls(Flavour::Phone, &k, &dialling, &names, "").ear);
        let sim = CallsNow {
            calls: vec![call("c4", "0400", "choose_sim")],
            ..CallsNow::default()
        };
        let a = calls(Flavour::Phone, &k, &sim, &names, "");
        assert!(a.open && !a.ringing);
        assert_eq!(a.text, w("talk_choose_sim"));
        assert_eq!(
            calls(Flavour::Talk, &k, &CallsNow::default(), &names, ""),
            CallAnswer::default()
        );
        let bar = bar_calls(&on, &names);
        assert_eq!(bar[0].state, callbar::State::Active);
    }

    #[test]
    fn texts_arriving() {
        let (_d, mut k) = kept();
        let t = SmsIn {
            address: "0400".into(),
            body: "Your verification code is 482913".into(),
            ..SmsIn::default()
        };
        let a = text_in(&k, &t, true, false, "61");
        assert!(a.keep && a.notify);
        assert_eq!(a.code.as_deref(), Some("482913"));
        assert!(!text_in(&k, &t, true, true, "61").notify);
        k.set(MAIN, "blocked_keywords", json!(["Verification"]));
        assert!(!text_in(&k, &t, true, false, "61").keep);
        let scammy = SmsIn {
            address: "0400 555 000".into(),
            body: "Linkt: unpaid toll, pay at https://linkt-au.top/pay".into(),
            ..SmsIn::default()
        };
        let a = text_in(&k, &scammy, false, false, "61");
        assert_eq!(a.verdict, Verdict::Suspicious(scam::Why::TextPattern));
        assert!(a.keep);
        assert_eq!(verdict_words(&a.verdict), "Suspicious number");
    }

    #[test]
    fn a_picture_message_goes_the_way_a_text_does() {
        let (_d, mut k) = kept();
        let part = |kind: &str, data: &[u8]| talk::mms::Part {
            content_type: kind.into(),
            data: data.to_vec(),
            ..talk::mms::Part::default()
        };
        let m = talk::mms::Pdu {
            message_type: talk::mms::kind::RETRIEVE_CONF,
            from: "0400 111 222".into(),
            date: 1_700_000_000,
            parts: vec![
                part("application/smil", b"<smil/>"),
                part("image/jpeg", &[0xff, 0xd8]),
                part("text/plain; charset=utf-8", b"Look at this"),
            ],
            ..talk::mms::Pdu::default()
        };
        let t = mms_as_text(&m, "Picture");
        assert_eq!(t.address, "0400 111 222");
        assert_eq!(t.body, "Look at this");
        assert_eq!(t.date, 1_700_000_000_000);
        let a = text_in(&k, &t, true, false, "61");
        assert!(a.keep && a.notify);
        assert!(!text_in(&k, &t, true, true, "61").notify);
        let only = talk::mms::Pdu {
            parts: vec![part("image/jpeg", &[0xff, 0xd8])],
            ..m.clone()
        };
        assert_eq!(mms_as_text(&only, "Picture").body, "Picture");
        assert_eq!(mms_as_text(&talk::mms::Pdu::default(), "Picture").date, 0);
        k.set(MAIN, "blocked_keywords", json!(["look at"]));
        let a = text_in(&k, &t, true, false, "61");
        assert!(!a.keep && !a.notify);
        k.set(MAIN, "blocked_keywords", json!([]));
        k.set(MAIN, "block_unknown_numbers", json!(true));
        assert!(!text_in(&k, &t, false, false, "61").keep);
    }

    #[test]
    fn the_call_screens_buttons() {
        let ids = |b: Vec<CallButton>| b.into_iter().map(|x| x.id).collect::<Vec<_>>();
        let mut one = CallsNow {
            calls: vec![LiveCall {
                can_hold: true,
                ..call("a", "0412345678", "active")
            }],
            routes: vec!["earpiece".into(), "speaker".into()],
            ..CallsNow::default()
        };
        let b = call_buttons(&one, "a");
        assert_eq!(ids(b.clone()), ["mute", "keypad", "speaker", "hold", "add"]);
        assert!(b[3].enabled && !b[3].on);
        assert_eq!(b[2].word, "talk_speaker");
        assert!(sound_places(&one).is_none());
        // two calls: Swap and Merge (Merge only when the carrier lets them join)
        one.calls.push(LiveCall {
            can_merge: true,
            ..call("b", "0298765432", "holding")
        });
        let b = call_buttons(&one, "a");
        assert_eq!(&ids(b.clone())[5..], ["swap", "merge"]);
        assert!(b[6].enabled);
        // a group call: Manage
        let group = CallsNow {
            calls: vec![
                LiveCall {
                    conference: true,
                    ..call("g", "", "active")
                },
                LiveCall {
                    parent: "g".into(),
                    ..call("x", "0412345678", "active")
                },
                LiveCall {
                    parent: "g".into(),
                    ..call("y", "0298765432", "active")
                },
            ],
            ..CallsNow::default()
        };
        assert_eq!(ids(call_buttons(&group, "g")).last(), Some(&"manage"));
        // a Bluetooth headset: Sound, with a choice of where
        one.routes.push("bluetooth".into());
        assert_eq!(call_buttons(&one, "a")[2].word, "talk_sound");
        let places = sound_places(&one).unwrap();
        assert_eq!(places.len(), 3);
        assert_eq!(places[2].1, "Bluetooth");
    }

    #[test]
    fn a_new_texts_buttons() {
        let (_d, mut k) = kept();
        let b = text_buttons(&k, "+61412345678", Some("123456"), Some("content://sms/7"));
        let (id, words, choices) = b.reply.unwrap();
        assert_eq!(id, "reply:+61412345678");
        assert_eq!(words, "Reply");
        assert_eq!(choices.len(), 5, "0.20.4's five until the list is changed");
        assert_eq!(
            b.actions[0],
            ("code:123456".to_string(), "Copy 123456".to_string())
        );
        assert_eq!(b.actions[1].0, "read:+61412345678");
        // a bank's name can't be answered; no code, no Copy
        let b = text_buttons(&k, "MyBank", None, None);
        assert!(b.reply.is_none());
        assert_eq!(b.actions.len(), 1);
        // with its row: Delete in Reply's place
        let b = text_buttons(&k, "MyBank", None, Some("content://sms/9"));
        assert_eq!(
            b.actions[0],
            ("delete:content://sms/9".to_string(), "Delete".to_string())
        );
        assert_eq!(b.actions[1].0, "read:MyBank");
        // one that can be answered gets no Delete
        assert!(
            !text_buttons(&k, "0412345678", None, Some("content://sms/9"))
                .actions
                .iter()
                .any(|a| a.0.starts_with("delete:"))
        );
        k.set(
            talk::settings::MESSAGE_EXTRAS,
            "quick_replies",
            json!(r#"["Yes"]"#),
        );
        assert_eq!(
            text_buttons(&k, "0412345678", None, None).reply.unwrap().2,
            vec!["Yes".to_string()]
        );
    }

    #[test]
    fn missed_call_notes() {
        assert!(missed(0, "0412345678", None, true, true).is_none());
        let (title, who, actions) = missed(1, "0412345678", Some("Jess"), true, true).unwrap();
        assert_eq!(title, "Missed call");
        assert_eq!(who, "Jess");
        assert_eq!(actions[0].0, "callback:0412345678");
        assert_eq!(actions[1].0, "text:0412345678");
        assert_eq!(actions[2].0, "call_later:0412345678");
        let (title, _, actions) = missed(3, "", None, true, true).unwrap();
        assert_eq!(title, "3 missed calls");
        assert!(actions.is_empty());
        // no Text for a number that can't be trusted (TALK-05): Call back only
        let (_, _, actions) = missed(1, "+44 7700 900123", None, false, true).unwrap();
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].0, "callback:+44 7700 900123");
        assert_eq!(actions[1].0, "call_later:+44 7700 900123");
    }
}
