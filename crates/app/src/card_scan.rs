//! Scan a business card or sign (T18, 0.25.6): Contacts' + offers it beside New contact, and Settings › Contacts. The first time, the
//! reading models are asked for (about 12 MB, once, from Plenty's own release; on Wi-Fi only unless that's turned
//! off in Settings › Contacts); after that a photo is taken, read on this phone and put into a new contact to
//! check before saving. The photo isn't kept. Without the models nothing else changes: Scan says what it needs.

use slint::SharedString;
use talk_logic::w;

use crate::menus::MenuChoice;
use crate::{AppPhone, TalkWindow, Ui};

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Contacts' + (the round button): New contact, or Scan a business card or sign.
pub(crate) fn add_menu(win: &TalkWindow) {
    crate::menus::menu(
        win,
        &w("talk_add"),
        vec![
            MenuChoice::new(&w("talk_new_contact"), "new_contact", false),
            MenuChoice::new(&w("talk_scan_card"), "scan_card", false),
        ],
    );
}

/// The menu rows' acts. False when it isn't one of these.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, verb: &str) -> bool {
    match verb {
        "new_contact" => crate::more::open_edit(win, phone, u, None),
        "scan_card" => start(win, phone, u),
        _ => return false,
    }
    true
}

/// Scan: with the models, the camera; without them, the ask.
pub(crate) fn start(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    if phone.scan_ready() {
        read(win, phone);
        return;
    }
    let (title, line) = talk_logic::card_scan::ask_words();
    let wifi_only = u.k.on(talk_logic::card_scan::WIFI_ONLY);
    let body = if wifi_only {
        talk_logic::fill("talk_scan_needs_wifi", &[&line])
    } else {
        line
    };
    crate::shared_rows::ask(
        win,
        &title,
        &body,
        &w("talk_words_download"),
        &w("talk_not_now"),
        move |win, phone, _u| {
            say(win, &w("talk_scan_downloading"));
            phone.fetch_scan_models(
                wifi_only,
                Box::new(move |r| {
                    let _ = slint::invoke_from_event_loop(move || {
                        crate::more::with_app(|win, phone, _u| match r {
                            Ok(true) => {
                                say(win, &w("talk_scan_ready"));
                                read(win, phone);
                            }
                            Ok(false) => say(win, &w("talk_scan_waiting_wifi")),
                            Err(e) => say(win, &e),
                        });
                    });
                }),
            );
        },
    );
}

/// Takes the photo, reads it on this phone, and opens a new contact with what was read, to check.
fn read(win: &TalkWindow, phone: &dyn AppPhone) {
    let _ = win;
    phone.read_card(Box::new(move |r| {
        let _ = slint::invoke_from_event_loop(move || {
            crate::more::with_app(|win, _phone, u| match r {
                Ok(text) => match talk_logic::card_scan::contact_from(&text) {
                    Some(c) => {
                        crate::more::open_scanned(win, u, c);
                        say(win, &w("talk_scan_check"));
                    }
                    None => say(win, &w("talk_scan_nothing")),
                },
                Err(e) if e.is_empty() => {}
                Err(e) => say(win, &e),
            });
        });
    }));
}
