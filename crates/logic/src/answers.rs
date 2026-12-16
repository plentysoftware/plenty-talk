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
pub fn scam_verdict(
    k: &Kept,
    list: &scam::List,
    country_code: &str,
    number: &str,
    known: bool,
) -> Verdict {
    if !k.on(talk::settings::SCAM_CHECK) {
        return Verdict::Clear;
    }
    scam::check_number(number, country_code, list, &k.scam_own(), known, &[])
}

/// The answer to a call before it rings (the call-screening service).
pub fn screen(
    k: &Kept,
    number: &str,
    hidden: bool,
    known: bool,
    verdict: &Verdict,
) -> ScreenAnswer {
    let hidden = hidden || talk::numbers::hidden(number);
    if hidden && k.on("block_hidden_numbers") {
        return ScreenAnswer {
            block: true,
            silence: false,
        };
    }
    if !known && !hidden && k.on("block_unknown_numbers") {
        return ScreenAnswer {
            block: true,
            silence: false,
        };
    }
    if scam::block(verdict, k.on(talk::settings::SCAM_BLOCK)) {
        return ScreenAnswer {
            block: true,
            silence: false,
        };
    }
    if !known && k.on("plenty_silence_unknown") {
        return ScreenAnswer {
            block: false,
            silence: true,
        };
    }
    ScreenAnswer::default()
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
    let live: Vec<&LiveCall> = now.calls.iter().filter(|c| c.state != "ended").collect();
    let Some(main) = live
        .iter()
        .find(|c| c.state == "ringing")
        .or_else(|| live.iter().find(|c| c.state == "active"))
        .or_else(|| live.first())
    else {
        return CallAnswer::default();
    };
    let ringing = main.state == "ringing";
    let title = title_of(main, names);
    let mut text = match main.state.as_str() {
        "ringing" => w("talk_incoming_call"),
        "holding" => w("talk_on_hold"),
        "active" => w("talk_channel_call"),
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
        open: ringing && k.on("always_show_fullscreen"),
        ear: main.state == "active"
            && !k.on("disable_proximity_sensor")
            && (now.route.is_empty() || now.route == "earpiece"),
    }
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
pub fn text_in(
    k: &Kept,
    t: &SmsIn,
    known: bool,
    muted: bool,
    list: &scam::List,
    country_code: &str,
) -> TextIn {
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
        scam::check_text(
            &t.address,
            &t.body,
            country_code,
            list,
            &k.scam_own(),
            known,
            &[],
        )
    } else {
        Verdict::Clear
    };
    let hidden = talk::numbers::hidden(&t.address);
    let blocked = words.iter().any(|w| lower.contains(w.as_str()))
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
        notify: !blocked && !muted,
        code,
        verdict,
    }
}

/// A notification's title, words and buttons (id, words).
pub type NoteParts = (String, String, Vec<(String, String)>);

/// The missed-call notification's number (one for all missed calls, as Android's own).
pub const MISSED_NOTE: i32 = 0x7A1C01;

/// The missed-call notification (Declan's answer, 16 December 2026: once the app is the default phone app, it shows
/// what Android showed before): `None` when there's nothing missed (take it away). Otherwise its title, words and
/// buttons (Call back and Text for one number; `texts` says whether this app texts or hands over to the texting app).
pub fn missed(count: i64, number: &str, name: Option<&str>) -> Option<NoteParts> {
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
        actions.push((format!("text:{number}"), w("talk_text")));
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
            screen(&k, "0400", false, false, &clear),
            ScreenAnswer::default()
        );
        k.set(MAIN, "plenty_silence_unknown", json!(true));
        assert_eq!(
            screen(&k, "0400", false, false, &clear),
            ScreenAnswer {
                block: false,
                silence: true
            }
        );
        assert_eq!(
            screen(&k, "0400", false, true, &clear),
            ScreenAnswer::default()
        );
        k.set(MAIN, "block_hidden_numbers", json!(true));
        assert!(screen(&k, "", true, false, &clear).block);
        let scam = Verdict::Scam(scam::Why::List);
        assert!(!screen(&k, "0400", false, true, &scam).block);
        k.set(MAIN, talk::settings::SCAM_BLOCK, json!(true));
        assert!(screen(&k, "0400", false, true, &scam).block);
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
        let list = scam::List::default();
        let a = text_in(&k, &t, true, false, &list, "61");
        assert!(a.keep && a.notify);
        assert_eq!(a.code.as_deref(), Some("482913"));
        assert!(!text_in(&k, &t, true, true, &list, "61").notify);
        k.set(MAIN, "blocked_keywords", json!(["Verification"]));
        assert!(!text_in(&k, &t, true, false, &list, "61").keep);
        let scammy = SmsIn {
            address: "0400 555 000".into(),
            body: "Linkt: unpaid toll, pay at https://linkt-au.top/pay".into(),
            ..SmsIn::default()
        };
        let a = text_in(&k, &scammy, false, false, &list, "61");
        assert_eq!(a.verdict, Verdict::Suspicious(scam::Why::TextPattern));
        assert!(a.keep);
        assert_eq!(verdict_words(&a.verdict), "Suspicious number");
    }

    #[test]
    fn missed_call_notes() {
        assert!(missed(0, "0412345678", None).is_none());
        let (title, who, actions) = missed(1, "0412345678", Some("Jess")).unwrap();
        assert_eq!(title, "Missed call");
        assert_eq!(who, "Jess");
        assert_eq!(actions[0].0, "callback:0412345678");
        assert_eq!(actions[1].0, "text:0412345678");
        let (title, _, actions) = missed(3, "", None).unwrap();
        assert_eq!(title, "3 missed calls");
        assert!(actions.is_empty());
    }
}
