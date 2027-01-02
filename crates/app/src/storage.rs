//! Where each contact is kept (0.25.8, [`talk_logic::storage`]): the Storage section at the bottom of a contact's
//! page and its Move button, Move for several chosen, where an import goes, the question after joining Plenty
//! Connect later, and Undo for 7 days.
//!
//! A move to this phone marks the contact so it stays off Plenty Connect (its record there is deleted at the next
//! round, as any contact gone from here is); one kept only in Talk's store is written into the phone's list first, in
//! the background, then taken out of Talk's store. A move to Plenty Connect takes the mark away, so it syncs again
//! under the same id, and keeps the phone's copy ([`talk_logic::storage::LEAVES_PHONE_LIST`]).

use slint::SharedString;
use talk::records::Contact;
use talk_logic::storage::{self as place, Facts, To};
use talk_logic::{fill, w};

use crate::{AppPhone, DetailLine, TalkWindow, Ui};

/// What's known of the contact at `i` for its Storage section.
pub(crate) fn facts(phone: &dyn AppPhone, u: &Ui, i: usize) -> Option<Facts> {
    let c = u.contacts.get(i)?;
    Some(facts_of(phone.joined(), u, c))
}

fn facts_of(joined: bool, u: &Ui, c: &talk_logic::rows::PhoneContact) -> Facts {
    let private = talk_logic::shared::private_id(&c.contact.id).is_some();
    let account = if private || c.account_type.is_empty() {
        String::new()
    } else {
        talk_logic::pages::Account {
            name: c.contact.source.clone(),
            kind: c.account_type.clone(),
            count: 0,
        }
        .title()
    };
    Facts {
        joined,
        sends: talk_logic::sync::sends(&u.k, talk::records::CONTACTS),
        private,
        local_group: c.contact.groups.iter().any(|g| u.k.groups.is_local(g)),
        phone_only: place::phone_only(&u.k, &c.lookup),
        account,
        plenty_account: c.account_type == plenty_shell::accounts::TYPE,
    }
}

/// The Storage section's rows: where it's kept and why, then the Move button (with why not, when it can't now).
pub(crate) fn rows(phone: &dyn AppPhone, u: &Ui, i: usize) -> Vec<DetailLine> {
    let Some(f) = facts(phone, u, i) else {
        return Vec::new();
    };
    let s = place::shown(&f);
    let mut out = vec![
        crate::detail_group("talk_storage"),
        DetailLine {
            value: s.title.into(),
            kind: s.line.into(),
            ..crate::detail_row()
        },
    ];
    let mut undo = None;
    if let Some((to, _, lookups)) = place::last_move(&u.k, phone.now()) {
        if u.contacts
            .get(i)
            .is_some_and(|c| lookups.contains(&c.lookup))
        {
            undo = Some(to);
        }
    }
    out.push(DetailLine {
        value: s.button.into(),
        kind: s.why.into(),
        action: if s.can {
            format!("storage_move:{}", s.to.key()).into()
        } else {
            "storage_cant".into()
        },
        ..crate::detail_row()
    });
    if undo.is_some() {
        out.push(DetailLine {
            value: w("talk_undo_move").into(),
            action: "storage_undo".into(),
            ..crate::detail_row()
        });
    }
    out
}

/// A Storage row's tap; whether it was one.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, a: &str) -> bool {
    match a {
        "storage_cant" => {
            if let Some(f) = u.person.and_then(|i| facts(phone, u, i)) {
                say(win, &place::shown(&f).why);
            }
        }
        "storage_undo" => undo(win, phone, u),
        _ => {
            let Some(to) = a.strip_prefix("storage_move:") else {
                return false;
            };
            let Some(i) = u.person else {
                return true;
            };
            let to = if to == "phone" {
                To::Phone
            } else {
                To::Connect
            };
            if to == To::Phone {
                // it comes off Plenty Connect, so the other devices lose it: asked first, as a delete there is
                let name = u
                    .contacts
                    .get(i)
                    .map(|c| c.contact.display(false))
                    .unwrap_or_default();
                crate::open_confirm(
                    win,
                    &format!("{}?", w("talk_move_to_phone")),
                    &format!("{name}. {}", w("talk_move_to_phone_body")),
                    &w("talk_move_to_phone"),
                    &w("cancel"),
                    false,
                    move |yes| {
                        if yes {
                            crate::more::with_app(|w, p, s| move_rows(w, p, s, &[i], To::Phone));
                        }
                    },
                );
            } else {
                move_rows(win, phone, u, &[i], To::Connect);
            }
        }
    }
    true
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Moves the contacts at these places in the list that can go that way, keeps the move for Undo and says how many.
pub(crate) fn move_rows(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    rows: &[usize],
    to: To,
) {
    let joined = phone.joined();
    let these: Vec<usize> = rows
        .iter()
        .copied()
        .filter(|at| {
            u.contacts
                .get(*at)
                .is_some_and(|c| place::can_move(&facts_of(joined, u, c), to))
        })
        .collect();
    let ids = talk_logic::sync::Ids::load(&u.k);
    let mut moved: Vec<String> = Vec::new();
    let mut to_write: Vec<(Contact, String, String)> = Vec::new();
    for at in these {
        let Some(c) = u.contacts.get(at) else {
            continue;
        };
        let private = talk_logic::shared::private_id(&c.contact.id).map(str::to_string);
        match (to, private) {
            (To::Connect, _) => {
                place::set_phone_only(&mut u.k, &c.lookup, None);
                moved.push(c.lookup.clone());
            }
            (To::Phone, None) => {
                let shared = ids.shared(talk::records::CONTACTS, &c.contact.id);
                let lookup = c.lookup.clone();
                place::set_phone_only(&mut u.k, &lookup, Some(&shared));
                moved.push(lookup);
            }
            // only in Talk's store: into the phone's list first, in the background
            (To::Phone, Some(id)) => {
                let mut card = c.contact.clone();
                card.colour = u.colours.get(&c.lookup).cloned();
                let shared = ids.shared(talk::records::CONTACTS, &id);
                to_write.push((card, id, shared));
            }
        }
    }
    if to_write.is_empty() {
        done(win, phone, u, to, moved);
        return;
    }
    crate::bulk::move_to_phone(win, phone, u, to_write, moved);
}

/// After a move: kept for Undo, the contacts read again and how many said, with Undo.
pub(crate) fn done(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, to: To, moved: Vec<String>) {
    let n = moved.len();
    if n > 0 {
        place::keep_move(&mut u.k, to, &moved, phone.now());
    }
    crate::save(phone, u);
    phone.log(&format!("storage: {n} moved to {}", to.key()));
    // the contact's page shows where it is now (one moved from Talk's store has a new place in the list)
    if win.get_screen() == crate::screen::CONTACT {
        let open = u
            .person
            .and_then(|i| u.contacts.get(i))
            .map(|c| c.lookup.clone());
        let at = u
            .contacts
            .iter()
            .position(|c| Some(&c.lookup) == open.as_ref())
            .or_else(|| {
                (n == 1)
                    .then(|| moved.first())
                    .flatten()
                    .and_then(|l| u.contacts.iter().position(|c| &c.lookup == l))
            });
        if let Some(i) = at {
            crate::open_person_again(win, phone, u, i);
        }
    }
    crate::reload(win, phone, u);
    win.set_message(place::moved(n, to).into());
    win.set_undo_label(if n > 0 { w("talk_undo") } else { String::new() }.into());
    u.more.undo_move = n > 0;
    if n > 0 {
        crate::bulk::undo_stays(win, phone);
    }
}

/// Undo the last move (from its message, or the contact's Undo row within 7 days): they go back the other way.
pub(crate) fn undo(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let Some((to, _, lookups)) = place::last_move(&u.k, phone.now()) else {
        place::forget_move(&mut u.k);
        crate::save(phone, u);
        say(win, &w("talk_undo_move_late"));
        return;
    };
    place::forget_move(&mut u.k);
    let rows: Vec<usize> = u
        .contacts
        .iter()
        .enumerate()
        .filter(|(_, c)| lookups.contains(&c.lookup))
        .map(|(i, _)| i)
        .collect();
    move_rows(win, phone, u, &rows, to.back());
}

/// The select bar's Move for the rows chosen: which way, if any can go.
pub(crate) fn move_for(phone: &dyn AppPhone, u: &Ui, rows: &[usize]) -> Option<To> {
    let joined = phone.joined();
    let all: Vec<Facts> = rows
        .iter()
        .filter_map(|at| u.contacts.get(*at))
        .map(|c| facts_of(joined, u, c))
        .collect();
    place::move_for_many(&all)
}

/// The rows of the contacts on this phone that can go to Plenty Connect (Select all on this phone).
pub(crate) fn on_phone(phone: &dyn AppPhone, u: &Ui) -> Vec<usize> {
    let joined = phone.joined();
    u.contacts
        .iter()
        .enumerate()
        .filter(|(_, c)| place::can_move(&facts_of(joined, u, c), To::Connect))
        .map(|(i, _)| i)
        .collect()
}

/// After joining Plenty Connect later: "Move all your contacts to Plenty Connect?" once, Yes first, with how many.
pub(crate) fn ask_after_join(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let asked = u.k.on(place::ASKED_AFTER_JOIN);
    let rows = on_phone(phone, u);
    if !place::ask_after_join(asked, rows.len()) {
        return;
    }
    u.k.set(
        talk::settings::MAIN,
        place::ASKED_AFTER_JOIN,
        serde_json::json!(true),
    );
    crate::save(phone, u);
    let n = talk_logic::bulk::count(rows.len());
    crate::open_confirm(
        win,
        &w("talk_move_all_title"),
        &fill("talk_move_all_body", &[&n]),
        &w("talk_move_all_yes"),
        &w("talk_not_now"),
        false,
        move |yes| {
            if yes {
                crate::more::with_app(|w, p, s| {
                    let rows = on_phone(p, s);
                    move_rows(w, p, s, &rows, To::Connect);
                });
            }
        },
    );
}

/// Where an import goes: Plenty Connect first (the default while joined), or this phone only.
pub(crate) fn ask_import(win: &TalkWindow, phone: &dyn AppPhone) {
    let rows = place::import_choices(phone.joined())
        .into_iter()
        .map(|(title, line, act)| crate::menus::MenuChoice::with_line(&title, &line, act))
        .collect();
    crate::menus::menu(win, &w("talk_import_where"), rows);
}

/// The import's answer; whether it was one.
pub(crate) fn import_act(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    verb: &str,
    arg: &str,
) -> bool {
    if verb != "import_to" {
        return false;
    }
    match arg {
        "connect_off" => say(win, &w("talk_storage_join_first")),
        "phone" => crate::bulk::add_contacts_kept(phone, u, u.more.list.vcard.clone(), true),
        _ => crate::bulk::add_contacts_kept(phone, u, u.more.list.vcard.clone(), false),
    }
    true
}
