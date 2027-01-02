//! Where each contact is kept (0.25.8, [`talk_logic::storage`]): the Storage section at the bottom of a contact's
//! page and its Move button, Move for several chosen, where an import goes, the question after joining Plenty
//! Connect later, and Undo for 7 days.
//!
//! A move to Plenty Connect makes the contact in Talk's store (every field, the photo, its colour and pin), linked to
//! the id Plenty Connect already knows it by, then takes its row out of the phone's list in the background (or keeps
//! it as the copy for other apps while "Also keep them in your phone's contacts list" is on). A move to this phone
//! writes it into the phone's list first, then marks it to stay off Plenty Connect (its record there is deleted at
//! the next round) and takes it out of Talk's store. [`keep_mirrors`] keeps the copies for other apps in step.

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
        also_phone: u.k.on(place::ALSO_PHONE_LIST),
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
    let mut to_talk: Vec<usize> = Vec::new();
    for at in these {
        let Some(c) = u.contacts.get(at) else {
            continue;
        };
        let private = talk_logic::shared::private_id(&c.contact.id).map(str::to_string);
        match (to, private) {
            (To::Connect, Some(_)) => {
                moved.push(c.lookup.clone());
            }
            (To::Connect, None) => {
                to_talk.push(at);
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
    if !to_talk.is_empty() {
        let (made, rows_out) = into_talk(phone, u, &to_talk);
        moved.extend(made);
        crate::save(phone, u);
        if !rows_out.is_empty() {
            crate::bulk::take_rows_out(win, phone, u, rows_out, to, moved);
            return;
        }
    }
    if to_write.is_empty() {
        done(win, phone, u, to, moved);
        return;
    }
    crate::bulk::move_to_phone(win, phone, u, to_write, moved);
}

/// A contact just made in Talk's store from the phone's row.
struct Made {
    /// Its id in Talk's store.
    id: String,
    /// Its lookup key in the lists (`private:<id>`).
    lookup: String,
    /// Its card's hash, for the copy.
    hash: String,
    /// The phone row's lookup key.
    old: String,
    /// Its colour.
    colour: Option<String>,
    /// The phone row's raw contacts.
    raw: Vec<String>,
}

/// The phone's contacts at these places, made in Talk's store: each with every field, its photo, colour and pin,
/// linked to the id Plenty Connect knows it by (so nothing is deleted there), its phone row marked as a copy at once
/// (never sent again, never shown twice). Gives the new contacts' lookup keys, and the phone rows to take out (none
/// while the switch keeps them as the copies for other apps).
fn into_talk(
    phone: &dyn AppPhone,
    u: &mut Ui,
    at: &[usize],
) -> (Vec<String>, Vec<(String, Vec<String>)>) {
    let Some(st) = u.k.store.as_ref() else {
        return (Vec::new(), Vec::new());
    };
    let now = phone.now();
    let keep_rows = u.k.on(place::ALSO_PHONE_LIST);
    let mut ids = talk_logic::sync::Ids::load(&u.k);
    let mut next: i64 = talk_logic::shared::next_id(st)
        .parse()
        .unwrap_or(talk_logic::shared::FIRST_ID);
    let mut made: Vec<Made> = Vec::new();
    for i in at {
        let Some(c) = u.contacts.get(*i) else {
            continue;
        };
        let mut card = c.contact.clone();
        if card.photo.is_none() {
            card.photo = crate::more::photo_of(phone, &c.contact.id);
        }
        let colour = u.colours.get(&c.lookup).cloned();
        card.colour = colour.clone();
        let id = next.to_string();
        if !talk_logic::shared::save(st, &id, &card, now) {
            continue;
        }
        next += 1;
        let shared = ids.shared(talk::records::CONTACTS, &c.contact.id);
        ids.relink(talk::records::CONTACTS, Some(&c.contact.id), &id, &shared);
        made.push(Made {
            lookup: format!("{}{id}", talk_logic::shared::PREFIX),
            hash: talk_logic::storage::card_hash(&card),
            id,
            old: c.lookup.clone(),
            colour,
            raw: c.raw.clone(),
        });
    }
    ids.save(&mut u.k);
    let mut lookups = Vec::new();
    let mut rows_out = Vec::new();
    for m in made {
        if let Some(colour) = &m.colour {
            let _ = u.k.set_colour(&m.lookup, Some(colour.as_str()), now);
        }
        place::set_phone_only(&mut u.k, &m.old, None);
        // the phone's row is a copy from now on, while it's being taken out; with the switch on it's made again
        // as a proper copy (in Plenty's account, with the note saying where to change it), so no hash matches it
        let hash = if keep_rows { "" } else { m.hash.as_str() };
        place::set_mirror(&mut u.k, &m.old, Some((m.id.as_str(), hash)));
        if !keep_rows {
            rows_out.push((m.old, m.raw));
        }
        lookups.push(m.lookup);
    }
    phone.log(&format!("storage: {} made in Talk's store", lookups.len()));
    (lookups, rows_out)
}

/// Keeps the copies of Talk's contacts in the phone's list in step with "Also keep them in your phone's contacts
/// list": made for each while it's on (in Plenty's account, each with a note saying where to change it), made again
/// when the contact changed, and taken out when it's off or the contact is gone. Talk's own copy always stays.
pub(crate) fn keep_mirrors(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let on = u.k.on(place::ALSO_PHONE_LIST);
    let mirrors = place::mirrors(&u.k);
    if !on && mirrors.is_empty() {
        return;
    }
    let talk: Vec<(String, String, Contact)> = u
        .contacts
        .iter()
        .filter_map(|c| {
            let id = talk_logic::shared::private_id(&c.contact.id)?;
            let mut card = c.contact.clone();
            card.colour = u.colours.get(&c.lookup).cloned();
            Some((id.to_string(), talk_logic::storage::card_hash(&card), card))
        })
        .collect();
    let pairs: Vec<(String, String)> = talk
        .iter()
        .map(|(i, h, _)| (i.clone(), h.clone()))
        .collect();
    let plan = place::mirror_plan(on, &pairs, &mirrors);
    if plan.add.is_empty() && plan.remove.is_empty() {
        return;
    }
    // the copies' rows, read from the phone's list (they're never in Talk's own list)
    let groups = phone
        .query(&talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default();
    let all = phone
        .query(&talk_logic::rows::contacts_query())
        .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
        .unwrap_or_default();
    let out: Vec<(String, Vec<String>)> = plan
        .remove
        .iter()
        .map(|l| {
            let raw = all
                .iter()
                .find(|c| &c.lookup == l)
                .map(|c| c.raw.clone())
                .unwrap_or_default();
            (l.clone(), raw)
        })
        .collect();
    let add: Vec<(String, String, Contact)> = talk
        .into_iter()
        .filter(|(id, _, _)| plan.add.contains(id))
        .collect();
    phone.log(&format!(
        "storage: copies for other apps: {} to make, {} to take out",
        add.len(),
        out.len()
    ));
    crate::bulk::keep_copies(
        win,
        phone,
        u,
        add,
        out,
        all.into_iter().map(|c| c.lookup).collect(),
    );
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
        // 0.25.8: Plenty Connect's contacts live in Talk's store (the copies for other apps follow the switch)
        _ => {
            let list = u.more.list.vcard.clone();
            import_to_talk(win, phone, u, list);
        }
    }
    true
}

/// Imported contacts put in Talk's store, to sync to Plenty Connect at the next round; Undo takes them away again.
fn import_to_talk(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, list: Vec<Contact>) {
    let Some(st) = u.k.store.as_ref() else {
        crate::bulk::add_contacts_kept(phone, u, list, false);
        return;
    };
    let now = phone.now();
    let mut next: i64 = talk_logic::shared::next_id(st)
        .parse()
        .unwrap_or(talk_logic::shared::FIRST_ID);
    let mut added: Vec<(String, Option<String>)> = Vec::new();
    for c in &list {
        let id = next.to_string();
        if talk_logic::shared::save(st, &id, c, now) {
            added.push((
                format!("{}{id}", talk_logic::shared::PREFIX),
                c.colour.clone(),
            ));
            next += 1;
        }
    }
    for (lookup, colour) in &added {
        if let Some(colour) = colour {
            let _ = u.k.set_colour(lookup, Some(colour.as_str()), now);
        }
    }
    crate::save(phone, u);
    crate::load_contacts(phone, u);
    u.forget_built();
    u.more.undo = None;
    u.more.undo_batch = None;
    let n = talk_logic::bulk::count(added.len());
    let label = if added.is_empty() {
        u.more.undo_import = None;
        String::new()
    } else {
        u.more.undo_import = Some(added.into_iter().map(|(l, _)| l).collect());
        w("talk_undo")
    };
    win.set_undo_label(label.into());
    win.set_message(fill("talk_added", &[&n]).into());
    phone.log(&format!(
        "storage: {} of {} imported into Talk's store",
        n,
        list.len()
    ));
}
