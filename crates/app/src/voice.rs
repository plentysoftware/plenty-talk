//! Voice messages in a conversation (T11, Plenty Core 0.35.1's VoiceMessage): a picture message's sound, in their
//! bubble with its waveform (read off the screen's thread the first time it shows), played here through the
//! speaker, moved through by a tap or drag (a screen reader nudges it 5 seconds), and turned into words on this phone
//! with Voicemail's speech model: the first time, "Tap to turn into words" asks to download it; once it's on the
//! phone, each voice message that comes in is written down by itself, one at a time (on by default, as approved).
//! Voice messages you send aren't turned into words.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use slint::{Model, ModelRc, SharedString, VecModel};
use talk_logic::voice;
use talk_logic::{fill, w};

use crate::{AppPhone, Bubble, TalkWindow, Ui};

/// What's playing, or was paused part way.
#[derive(Clone, Copy)]
struct Now {
    key: i32,
    part: i64,
    at_ms: i64,
    playing: bool,
}

thread_local! {
    /// The conversation's voice messages: bubble key to the part.
    static PARTS: RefCell<HashMap<i32, i64>> = RefCell::new(HashMap::new());
    /// Each part's bars and length, once read.
    static READ: RefCell<HashMap<i64, (Vec<f32>, i64)>> = RefCell::new(HashMap::new());
    /// Parts being read, or that couldn't be.
    static READING: RefCell<HashSet<i64>> = RefCell::new(HashSet::new());
    /// Parts written down, being written down, or that couldn't be (each tried once by itself).
    static WRITING: RefCell<HashSet<i64>> = RefCell::new(HashSet::new());
    static NOW: RefCell<Option<Now>> = const { RefCell::new(None) };
}

/// A conversation is about to be shown again: its voice messages are noted afresh.
pub(crate) fn forget_parts() {
    PARTS.with(|p| p.borrow_mut().clear());
}

/// A picture message's sound shown as bubble `key`.
pub(crate) fn note(key: i32, part: i64) {
    PARTS.with(|p| p.borrow_mut().insert(key, part));
}

fn part_of(key: i32) -> Option<i64> {
    PARTS.with(|p| p.borrow().get(&key).copied())
}

fn words_of(u: &Ui, part: i64) -> String {
    u.k.get(talk_logic::speech::WORDS_FILE, &voice::words_key(part))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Bubble `b` (key `b.key`) as a voice message, when it is one: its bars, its length, its words, and whether it can
/// be turned into words; its sound is read the first time (and the bubble filled in when it has been).
pub(crate) fn fill_bubble(phone: &dyn AppPhone, u: &Ui, b: &mut Bubble) {
    let Some(part) = part_of(b.key) else {
        return;
    };
    b.voice = true;
    let read = READ.with(|r| r.borrow().get(&part).cloned());
    let (bars, len) = read.clone().unwrap_or_else(|| (voice::quiet_bars(), 0));
    b.voice_bars = ModelRc::new(VecModel::from(bars));
    b.voice_length = if read.is_some() {
        voice::clock(len).into()
    } else {
        SharedString::new()
    };
    b.voice_spoken = w("talk_voice_message").into();
    let words = words_of(u, part);
    b.voice_can_turn = words.is_empty() && !b.mine && phone.can_transcribe();
    b.voice_words = words.into();
    if read.is_none() && READING.with(|r| r.borrow_mut().insert(part)) {
        let key = b.key;
        phone.voice_read(
            part,
            Box::new(move |got| {
                let Some(got) = got else {
                    return;
                };
                let _ = slint::invoke_from_event_loop(move || {
                    READ.with(|r| r.borrow_mut().insert(part, got));
                    crate::more::with_app(|win, phone, u| update(win, phone, u, key));
                });
            }),
        );
    }
    // with the speech model on the phone, one that came in is written down by itself
    if b.voice_can_turn && phone.has_words_model() && !b.mine {
        write_down(phone, part, b.key, false);
    }
}

/// Bubble `key` filled in again where it's shown (its sound read, its words made).
fn update(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, key: i32) {
    let bubbles = win.get_bubbles();
    for i in 0..bubbles.row_count() {
        if let Some(mut b) = bubbles.row_data(i).filter(|b| b.key == key && b.voice) {
            fill_bubble(phone, u, &mut b);
            bubbles.set_row_data(i, b);
        }
    }
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

fn show_now(win: &TalkWindow) {
    let now = NOW.with(|n| *n.borrow());
    let Some(n) = now else {
        win.set_voice_key(0);
        win.set_voice_playing(false);
        return;
    };
    let len = READ.with(|r| r.borrow().get(&n.part).map(|x| x.1).unwrap_or(0));
    win.set_voice_key(n.key);
    win.set_voice_playing(n.playing);
    win.set_voice_pos(voice::position(n.at_ms, len));
    win.set_voice_time(voice::time_words(n.at_ms, len, true).into());
}

/// Play on bubble `key`: from where it was paused, else from the start (another one playing stops).
pub(crate) fn play(win: &TalkWindow, phone: &dyn AppPhone, key: i32) {
    let Some(part) = part_of(key) else {
        return;
    };
    let len = READ.with(|r| r.borrow().get(&part).map(|x| x.1).unwrap_or(0));
    let from = NOW
        .with(|n| *n.borrow())
        .filter(|n| n.key == key && n.at_ms < len)
        .map_or(0, |n| n.at_ms);
    start(win, phone, key, part, from);
}

fn start(win: &TalkWindow, phone: &dyn AppPhone, key: i32, part: i64, from: i64) {
    phone.voice_stop();
    NOW.with(|n| {
        *n.borrow_mut() = Some(Now {
            key,
            part,
            at_ms: from,
            playing: true,
        });
    });
    let tick = Box::new(move |at: i64, ended: bool| {
        let _ = slint::invoke_from_event_loop(move || ticked(key, at, ended));
    });
    if !phone.voice_play(part, from, tick) {
        NOW.with(|n| *n.borrow_mut() = None);
        say(win, &w("talk_voicemail_cant_play"));
    }
    show_now(win);
}

/// Where the sound is (`at` < 0: it couldn't be played).
fn ticked(key: i32, at: i64, ended: bool) {
    let mine = NOW.with(|n| n.borrow().is_some_and(|n| n.key == key && n.playing));
    if !mine {
        return;
    }
    crate::more::with_app(|win, phone, _u| {
        // the conversation was left: it stops
        if win.get_screen() != crate::screen::CONVERSATION {
            stop(win, phone);
            return;
        }
        if at < 0 {
            NOW.with(|n| *n.borrow_mut() = None);
            say(win, &w("talk_voicemail_cant_play"));
        } else {
            NOW.with(|n| {
                if let Some(n) = n.borrow_mut().as_mut() {
                    n.at_ms = at;
                    // the end: back to the start, ready to play again
                    if ended {
                        n.playing = false;
                        n.at_ms = 0;
                    }
                }
            });
        }
        show_now(win);
    });
}

/// Pause.
pub(crate) fn pause(win: &TalkWindow, phone: &dyn AppPhone) {
    phone.voice_stop();
    NOW.with(|n| {
        if let Some(n) = n.borrow_mut().as_mut() {
            n.playing = false;
        }
    });
    show_now(win);
}

/// Stops whatever is playing (leaving the conversation).
pub(crate) fn stop(win: &TalkWindow, phone: &dyn AppPhone) {
    if NOW.with(|n| n.borrow_mut().take()).is_some() {
        phone.voice_stop();
        show_now(win);
    }
}

/// Moves to `at` ms on bubble `key`: playing on from there if it was playing.
fn move_to(win: &TalkWindow, phone: &dyn AppPhone, key: i32, at: i64) {
    let Some(part) = part_of(key) else {
        return;
    };
    let was = NOW.with(|n| *n.borrow()).filter(|n| n.key == key);
    if was.is_some_and(|n| n.playing) {
        start(win, phone, key, part, at);
        return;
    }
    if was.is_none() {
        phone.voice_stop();
    }
    NOW.with(|n| {
        *n.borrow_mut() = Some(Now {
            key,
            part,
            at_ms: at,
            playing: false,
        });
    });
    show_now(win);
}

/// A tap or drag on the waveform.
pub(crate) fn seek(win: &TalkWindow, phone: &dyn AppPhone, key: i32, fraction: f32) {
    let len = part_of(key)
        .and_then(|p| READ.with(|r| r.borrow().get(&p).map(|x| x.1)))
        .unwrap_or(0);
    move_to(win, phone, key, voice::seek_ms(fraction, len));
}

/// A screen reader's swipe on the waveform: 5 seconds on or back.
pub(crate) fn nudge(win: &TalkWindow, phone: &dyn AppPhone, key: i32, by: i32) {
    let Some(part) = part_of(key) else {
        return;
    };
    let len = READ.with(|r| r.borrow().get(&part).map(|x| x.1).unwrap_or(0));
    let at = NOW
        .with(|n| *n.borrow())
        .filter(|n| n.key == key)
        .map_or(0, |n| n.at_ms);
    move_to(win, phone, key, voice::nudged(at, by, len));
}

/// "Tap to turn into words": with the speech model, now; without it, asks once to download it first.
pub(crate) fn turn(win: &TalkWindow, phone: &dyn AppPhone, key: i32) {
    let Some(part) = part_of(key) else {
        return;
    };
    if !phone.can_transcribe() {
        say(win, &w("talk_words_cant_voice"));
        return;
    }
    if phone.has_words_model() {
        say(win, &w("talk_words_working"));
        WRITING.with(|x| x.borrow_mut().remove(&part));
        write_down(phone, part, key, true);
        return;
    }
    crate::shared_rows::ask(
        win,
        &w("talk_words_model_title"),
        &fill(
            "talk_words_model_body_voice",
            &[&talk_logic::speech::megabytes(
                talk_logic::speech::MODEL.bytes,
            )],
        ),
        &w("talk_words_download"),
        &w("talk_not_now"),
        move |win, phone, _u| {
            say(win, &w("talk_words_downloading"));
            phone.fetch_words_model(Box::new(move |r| {
                let _ = slint::invoke_from_event_loop(move || {
                    crate::more::with_app(|win, phone, _u| match r {
                        Ok(()) => {
                            say(win, &w("talk_words_working"));
                            WRITING.with(|x| x.borrow_mut().remove(&part));
                            write_down(phone, part, key, true);
                        }
                        Err(e) => say(win, &e),
                    });
                });
            }));
        },
    );
}

/// Writes part `part` down (once a session by itself; `asked` when the person tapped, so the outcome is said).
fn write_down(phone: &dyn AppPhone, part: i64, key: i32, asked: bool) {
    if !WRITING.with(|x| x.borrow_mut().insert(part)) {
        return;
    }
    phone.words_of(
        &voice::part_uri(part),
        Box::new(move |r| {
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    match r {
                        Ok(words) => {
                            u.k.set(
                                talk_logic::speech::WORDS_FILE,
                                &voice::words_key(part),
                                serde_json::json!(words),
                            );
                            crate::save(phone, u);
                            if asked {
                                say(win, &w("talk_words_done"));
                            }
                        }
                        Err(e) if asked => say(win, &e),
                        Err(_) => {}
                    }
                    update(win, phone, u, key);
                });
            });
        }),
    );
}
