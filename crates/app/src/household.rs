//! TALK-03, Ring a phone and I'm OK (0.25.4): the screens' side. Talk only, joined to a Plenty Connect that lists
//! `household-messages` in its hello; until then nothing here shows. A contact who is a household person gets Ring
//! their phone (once they've let you) and Ask if they're OK on their ⋮; Settings › Ring a phone and I'm OK has the
//! same for everyone in the household, the questions waiting for you, who can ring this phone, every ring of it and
//! the I'm OK switch. The rules are `talk_logic::ring`'s; the phone's side (sending, the live channel, the ring and
//! the notifications) is the `AppPhone`'s.

use slint::SharedString;
use talk::flavour::Flavour;
use talk_logic::ok_check;
use talk_logic::ring::{self, Kind};
use talk_logic::{fill, w};

use crate::menus::MenuChoice;
use crate::{screen, AppPhone, TalkWindow, Ui};

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Whether Ring a phone and I'm OK are shown: Talk, joined to a server that carries them.
pub(crate) fn shown(u: &Ui) -> bool {
    u.f == Flavour::Talk && u.phone.joined() && ring::offered(&u.k)
}

/// The page drawn again if it's open (something came, or was sent).
fn refresh_page(win: &TalkWindow, u: &mut Ui) {
    let on_page = u.settings_stack.last().map(String::as_str) == Some(ring::PAGE);
    if win.get_screen() == screen::SETTINGS && on_page {
        crate::show_settings(win, u);
    }
}

/// What can be done for a household person, as menu rows: Ring their phone once they've let you, and Ask if they're
/// OK while they take questions.
fn rows_for(p: &ring::Person) -> Vec<MenuChoice> {
    let mut rows = Vec::new();
    if p.can_ring {
        let act = format!("hm_ring:{}", p.id);
        rows.push(MenuChoice::new(&w("talk_ring_their_phone"), &act, false));
    }
    if p.can_ask {
        let act = format!("hm_ask:{}", p.id);
        rows.push(MenuChoice::new(&w("talk_ask_if_ok"), &act, false));
    }
    rows
}

/// A contact's ⋮ rows when the contact is a household person (by name: `whole`, else `first`).
pub(crate) fn menu_rows(u: &Ui, whole: &str, first: &str) -> Vec<MenuChoice> {
    if !shown(u) {
        return Vec::new();
    }
    ring::person_for(&u.k, whole, first)
        .map(|p| rows_for(&p))
        .unwrap_or_default()
}

/// A person's row on the page tapped: their menu, or why there's nothing to do.
pub(crate) fn person_row(win: &TalkWindow, u: &mut Ui, i: usize) {
    let Some(p) = ring::people(&u.k).into_iter().nth(i) else {
        return;
    };
    let rows = rows_for(&p);
    if rows.is_empty() {
        say(win, &w("talk_hm_asks_off"));
        return;
    }
    crate::menus::menu(win, &p.name, rows);
}

/// Ring their phone (asked first, as it's loud) or Ask if they're OK.
pub(crate) fn start(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, kind: Kind, to: &str) {
    let Some(p) = ring::person(&u.k, to) else {
        return;
    };
    if kind != Kind::Ring {
        send(phone, kind, &p.id, &p.name);
        return;
    }
    let (id, name) = (p.id.clone(), p.name.clone());
    let cancel = plenty_ui::words::word("cancel");
    crate::open_confirm(
        win,
        &fill("talk_ring_q", &[&p.name]),
        &w("talk_ring_q_body"),
        &w("talk_ring"),
        cancel,
        false,
        move |ok| {
            if ok {
                crate::more::with_app(|_, phone, _| send(phone, Kind::Ring, &id, &name));
            }
        },
    );
}

/// Sends a ring or a question through Plenty Connect; the answer comes back to the screen.
fn send(phone: &dyn AppPhone, kind: Kind, to: &str, name: &str) {
    let (to, name) = (to.to_string(), name.to_string());
    phone.household_send(
        ring::send_body(kind, &to),
        Box::new(move |r| {
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| sent(win, phone, u, kind, &to, &name, r));
            });
        }),
    );
}

fn sent(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    kind: Kind,
    to: &str,
    name: &str,
    r: crate::HouseholdAnswer,
) {
    let reply = match r {
        Ok(reply) => reply,
        Err((code, words)) => {
            say(win, &ring::refused_words(&code, &words));
            return;
        }
    };
    let now = phone.now();
    u.k.reread(ring::FILE);
    ring::sent(&mut u.k, kind, to, name, &reply, now);
    crate::save(phone, u);
    let line = if kind == Kind::Ring {
        ring::rang_line(name, &crate::time_label(now, phone.offset(now)))
    } else {
        fill("talk_ok_asked", &[name])
    };
    say(win, &line);
    refresh_page(win, u);
}

/// A question's notification opened Talk, or its row was tapped: "Sam asks: are you OK?" with I'm OK and Not now.
pub(crate) fn ask(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) {
    u.k.reread(ring::FILE);
    let Some(a) = ring::asks(&u.k, phone.now())
        .into_iter()
        .find(|a| a.id == id)
    else {
        return;
    };
    let (id, name) = (a.id.clone(), a.name.clone());
    crate::open_confirm(
        win,
        &fill("talk_ok_asks_you", &[&a.name]),
        "",
        &w("talk_im_ok"),
        &w("talk_not_now"),
        false,
        move |ok| {
            if ok {
                crate::more::with_app(|w, p, s| answer(w, p, s, &id, &name));
            }
        },
    );
}

/// I'm OK, sent only with the phone unlocked and Talk in front.
fn answer(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str, name: &str) {
    let Some(body) = ring::answer(&u.k, id, phone.unlocked_in_front(), phone.now()) else {
        say(win, &w("talk_ok_unlock_first"));
        return;
    };
    let (id, name) = (id.to_string(), name.to_string());
    phone.household_send(
        body,
        Box::new(move |r| {
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| answered(win, phone, u, &id, &name, r));
            });
        }),
    );
}

fn answered(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    id: &str,
    name: &str,
    r: crate::HouseholdAnswer,
) {
    u.k.reread(ring::FILE);
    let words = match r {
        Ok(_) => fill("talk_ok_sent", &[name]),
        // the question isn't waiting any more (answered on another phone, or too late)
        Err((code, words)) if code == "re" => ring::refused_words(&code, &words),
        Err((code, words)) => {
            say(win, &ring::refused_words(&code, &words));
            return;
        }
    };
    ring::drop_ask(&mut u.k, id, phone.now());
    crate::save(phone, u);
    say(win, &words);
    refresh_page(win, u);
}

/// A switch on the page changed: the server hears it, and the page shows what it then says.
pub(crate) fn settings_changed(phone: &dyn AppPhone) {
    phone.household_refresh(Box::new(|| {
        let _ = slint::invoke_from_event_loop(|| {
            crate::more::with_app(|win, _, u| {
                u.k.reread(ring::FILE);
                refresh_page(win, u);
            });
        });
    }));
}

/// The app came to the front: what came meanwhile is read again, and the live channel listens while it's open.
pub(crate) fn resumed(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    if u.f != Flavour::Talk {
        return;
    }
    u.k.reread(ring::FILE);
    // only once a sync round has found household messages on the server (kept in `ring::offered`): a phone that isn't
    // joined, or a server without them, starts no TALK-03 work (no client, no key, no thread) at the start
    // (not heard of yet: each sync round's `household_round` asks the server's hello again, at most every six hours,
    // so nothing opens the client here before the first frame)
    if ring::offered(&u.k) {
        phone.household_listen();
    }
    // the "I'm OK" check (X13): opening Talk unlocked answers today's, when using the phone counts
    if ok_check::using_answers(&u.k) && phone.unlocked_in_front() {
        send_ok(phone, false);
    }
    refresh_page(win, u);
}

/// I'm OK for today's check (its reminder's button, or the row): only with the phone unlocked and Talk in front.
pub(crate) fn ok_now(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    u.k.reread(ring::FILE);
    if !ok_check::offered(&u.k) || !ok_check::check(&u.k).on {
        return;
    }
    if !phone.unlocked_in_front() {
        say(win, &w("talk_ok_unlock_first"));
        return;
    }
    send_ok(phone, true);
}

fn send_ok(phone: &dyn AppPhone, tell: bool) {
    phone.ok_check_answer(Box::new(move |done| {
        let _ = slint::invoke_from_event_loop(move || {
            crate::more::with_app(|win, _, u| {
                u.k.reread(ring::FILE);
                if tell {
                    say(
                        win,
                        &w(if done {
                            "talk_okc_thanks"
                        } else {
                            "talk_okc_failed"
                        }),
                    );
                }
                refresh_page(win, u);
            });
        });
    }));
}

/// A switch of the check's: kept and sent (with the phone's zone), or, turning it on with nobody to tell, why not.
pub(crate) fn ok_check_toggled(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    key: &str,
    on: bool,
) -> bool {
    match ok_check::toggled(&mut u.k, key, on) {
        ok_check::Toggled::NotMine => false,
        ok_check::Toggled::PickFirst => {
            say(win, &w("talk_okc_pick_first"));
            refresh_page(win, u);
            true
        }
        ok_check::Toggled::Kept => {
            crate::save(phone, u);
            settings_changed(phone);
            refresh_page(win, u);
            true
        }
    }
}

/// The check-by time picked: kept and sent.
pub(crate) fn ok_check_chosen(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    key: &str,
    v: &plenty_ui::settings::Value,
) -> bool {
    if !ok_check::chosen(&mut u.k, key, v) {
        return false;
    }
    crate::save(phone, u);
    settings_changed(phone);
    refresh_page(win, u);
    true
}
