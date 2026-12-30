//! Recording a voice message (C-T1, Plenty Core 0.35.1's microphone and AMR-WB encoder): "Voice message" in the
//! conversation's + menu. The microphone is asked for the first time (and if the answer is no, the app says it can't
//! record without it). While it records, the message bar shows the red dot and "Recording 0:12 / 2:00", with Delete
//! recording and Send; at 2 minutes it's sent by itself. It's made into AMR-WB in a 3GPP file on the phone and sent
//! as a picture message with the words typed, like a photo.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use plenty_shell::permission::Need;
use slint::{SharedString, Timer, TimerMode};
use talk_logic::{voice, w};

use crate::{AppPhone, TalkWindow, Ui};

/// The microphone's permission.
const MICROPHONE: &str = "android.permission.RECORD_AUDIO";

thread_local! {
    /// The recording going on: when it started, and the clock under it.
    static NOW: RefCell<Option<(Instant, Timer)>> = const { RefCell::new(None) };
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Whether a voice message is being recorded.
pub(crate) fn recording() -> bool {
    NOW.with(|n| n.borrow().is_some())
}

/// "Voice message" in the + menu: the microphone asked for first when it isn't allowed yet.
pub(crate) fn start(win: &TalkWindow, phone: &dyn AppPhone) {
    if phone.has_permission(MICROPHONE) {
        begin(win, phone);
        return;
    }
    phone.fix_need(
        Need::Microphone,
        Box::new(|_| {
            let _ = slint::invoke_from_event_loop(|| {
                crate::more::with_app(|win, phone, _u| {
                    if phone.has_permission(MICROPHONE) {
                        begin(win, phone);
                    } else {
                        say(win, &w("talk_mic_cant"));
                    }
                });
            });
        }),
    );
}

fn begin(win: &TalkWindow, phone: &dyn AppPhone) {
    if recording() {
        return;
    }
    crate::voice::stop(win, phone);
    if !phone.rec_start() {
        say(win, &w("talk_mic_cant_open"));
        return;
    }
    let started = Instant::now();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(250), move || {
        crate::more::with_app(|win, phone, u| ticked(win, phone, u, started));
    });
    NOW.with(|n| *n.borrow_mut() = Some((started, timer)));
    win.set_rec_time(voice::record_words(0).into());
    win.set_rec_on(true);
}

fn ticked(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, started: Instant) {
    // the conversation was left: the recording goes
    if win.get_screen() != crate::screen::CONVERSATION {
        finish(win, phone, u, false);
        return;
    }
    let ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
    win.set_rec_time(voice::record_words(ms).into());
    if ms >= voice::RECORD_MOST_MS {
        finish(win, phone, u, true);
    }
}

/// Send (`send`) or Delete recording.
pub(crate) fn finish(win: &TalkWindow, phone: &dyn AppPhone, _u: &mut Ui, send: bool) {
    let Some((_, timer)) = NOW.with(|n| n.borrow_mut().take()) else {
        return;
    };
    // the clock stops here, and goes once its own call (this may be it) is over
    timer.stop();
    Timer::single_shot(Duration::ZERO, move || drop(timer));
    win.set_rec_on(false);
    phone.rec_stop(
        send,
        Box::new(move |made| {
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| match made {
                    Some(bytes) => {
                        let part = talk::mms::Part {
                            content_type: voice::SEND_TYPE.into(),
                            name: voice::SEND_NAME.into(),
                            data: bytes,
                        };
                        if !crate::more::send_with_words(win, phone, u, part) {
                            say(win, &w("talk_voice_not_sent"));
                        }
                    }
                    None if send => say(win, &w("talk_voice_not_made")),
                    None => {}
                });
            });
        }),
    );
}
