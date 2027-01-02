//! The screens beyond the main ones: Edit contact and New contact with each contact's colour (handover §6.2, §6.3)
//! and the recycle bin (§5.15). Every handler tries its one borrow; anything that answers later (Android's photo
//! picker) comes back through the event loop to [`with_app`].

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, Model, SharedString};
use talk::records::Contact;
use talk_logic::edit::{self, Kind};
use talk_logic::{bin, fill, w as tw};

use crate::{col, model, screen, AppPhone, BinItem, EditLine, Shared, TalkWindow, Ui};

/// What the extra screens keep.
#[derive(Default)]
pub(crate) struct More {
    /// The contact being edited.
    pub editing: Option<Editing>,
    /// The bin as shown.
    pub bin: Vec<bin::Entry>,
    /// What's chosen in the bin (Plenty Core 0.34.9's select mode).
    pub bin_sel: plenty_ui::select::Selection,
    /// What Undo brings back (a bin id).
    pub undo: Option<String>,
    /// What Undo brings back after a bulk delete (its batch in the bin, 0.25.4).
    pub undo_batch: Option<String>,
    /// What Undo takes away after a .vcf import: the lookup keys of the contacts it added (0.25.4).
    pub undo_import: Option<Vec<String>>,
    /// Undo moves the last moved contacts back (0.25.8, [`crate::storage`]).
    pub undo_move: bool,
    /// The list screen.
    pub list: crate::lists::Listing,
    /// What the text dialog is for besides a call's note: `reply:<place>` (changing a quick reply).
    pub text_for: Option<String>,
    /// Settings was opened from first open (Join Plenty Connect, Bring in a backup): Back goes back there.
    pub from_first: bool,
    /// Join Plenty Connect from first open waits for the default-app step (0.24.6, so what comes down can be written
    /// at once): 1 at the step, 2 the phone role asked, 3 the texting role asked; the join opens after.
    pub join_after_roles: u8,
    /// The first-open default-app step without a join (25 Dec, Pixel 3a: only the phone role was asked; the texting
    /// role never came): 2 the phone role asked, 3 the texting role asked, each as the app comes back.
    pub roles_asking: u8,
    /// A text being forwarded: it goes in the box of the conversation chosen next.
    pub forward: Option<String>,
    /// A picture shared to the app: offered to send in the conversation chosen next.
    pub forward_picture: Option<Vec<u8>>,
}

impl More {
    /// The kind of list on screen.
    pub fn list_kind(&self) -> String {
        self.list.kind()
    }
}

/// A contact being edited or added.
pub(crate) struct Editing {
    before: Contact,
    now: Contact,
    lookup: String,
    raw: Vec<String>,
    back_to: i32,
    lines: Vec<edit::Line>,
}

type App = (slint::Weak<TalkWindow>, Rc<dyn AppPhone>, Shared);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` with the window, the phone and the state, if they're all there and the state isn't borrowed.
pub(crate) fn with_app(f: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui)) {
    let app = APP.with(|a| a.borrow().clone());
    if let Some((ww, phone, u)) = app {
        if let (Some(win), Ok(mut s)) = (ww.upgrade(), u.try_borrow_mut()) {
            f(&win, phone.as_ref(), &mut s);
        }
    }
}

/// Leave the server, asked as a choice: Leave and delete my data (red, asked again: "Are you sure?"), Leave and
/// keep my data, or Cancel. Back is Cancel.
fn leave_server(win: &TalkWindow, row: usize) {
    let c = talk_logic::pages::leave_choice();
    let cancel = plenty_ui::words::word("cancel");
    let (st, sb, del) = (c.sure_title.clone(), c.sure_body.clone(), c.delete.clone());
    crate::plenty_ask_open(
        win,
        &c.title,
        &c.body,
        &c.delete,
        cancel,
        true,
        None,
        "",
        &c.keep,
        "",
        Box::new(move |delete_it, _, _, keep| {
            if keep {
                with_app(|_w, p, _s| {
                    let _ = p.shared_action("leave_keep", row, settings_done());
                });
            } else if delete_it {
                // asked once the first question has closed: a question opened from inside another's answer stops
                // the app (Slint, 6a on 29 Dec: "Callback Handler set while called")
                let _ = slint::invoke_from_event_loop(move || {
                    with_app(|w, _p, _s| {
                        let cancel = plenty_ui::words::word("cancel");
                        crate::open_confirm(w, &st, &sb, &del, cancel, true, move |yes| {
                            if yes {
                                with_app(|_w, p, _s| {
                                    let _ = p.shared_action("leave_delete", row, settings_done());
                                });
                            }
                        });
                    });
                });
            }
        }),
    );
}

/// A question with one red answer (Delete the conversation, Clear call history, Empty the recycle bin, Delete
/// several, Reset all settings) in Plenty Core's dialog (`open_confirm`), drawn by PlentyWindow over everything with
/// the page under it out of the accessibility tree. Asking again while one is open answers the first as Cancel, and
/// Back closes it (0.24.9: Talk's own dialog stayed reachable under itself, so a second Delete the conversation could
/// leave a confirm behind that Back didn't close; seen on the Pixel 3a with 0.24.8). The red answer carries out
/// `then` ([`confirmed`]).
pub(crate) fn ask_confirm(win: &TalkWindow, then: String, title: &str, body: &str, main: &str) {
    let cancel = plenty_ui::words::word("cancel");
    crate::open_confirm(win, title, body, main, cancel, true, move |yes| {
        if yes {
            with_app(|w, p, s| confirmed(w, p, s, &then));
        }
    });
}

/// The red answer to [`ask_confirm`]'s question.
fn confirmed(w: &TalkWindow, p: &dyn AppPhone, s: &mut Ui, then: &str) {
    match then {
        c if c.starts_with("delete_conv:") => {
            if let Some(t) = c.strip_prefix("delete_conv:").and_then(|t| t.parse().ok()) {
                delete_conversation(w, p, s, t);
            }
        }
        c if c.starts_with("select:") => {
            crate::selecting::act(w, p, s, c.trim_start_matches("select:"), true);
        }
        c if c.starts_with("action:") => {
            let then = c.trim_start_matches("action:").to_string();
            shared_action(w, p, s, &then);
        }
        c if c.starts_with("sync:") => {
            if let Some((row, id)) = c.trim_start_matches("sync:").split_once(':') {
                let _ = p.shared_action(id, row.parse().unwrap_or(0), settings_done());
            }
        }
        "clear_calls" => {
            crate::lists::clear_calls(w, p, s);
            crate::show_settings(w, s);
        }
        _ => {}
    }
}

/// Words from the phone's side (a backup made, a file brought in), shown when they arrive.
fn say_later(said: String) {
    let _ = slint::invoke_from_event_loop(move || {
        with_app(|w, _p, s| {
            // a backup brought in may have brought It's been a while (0.24.7): this copy reads it
            s.k.reread(talk::settings::MAIN);
            if !said.is_empty() {
                w.set_undo_label(SharedString::new());
                w.set_message(said.into());
            }
            if w.get_screen() == screen::SETTINGS {
                crate::show_settings(w, s);
            }
        });
    });
}

/// The kinds this app has, for the choose page.
fn choose_kinds(f: talk::flavour::Flavour) -> Vec<&'static str> {
    use talk_logic::backups::kinds;
    let mut out = vec![kinds::CONTACTS];
    if f.texting() {
        out.push(kinds::TEXTS);
    }
    if f.calls() {
        out.push(kinds::CALLS);
    }
    out
}

/// Choose what to export: everything read off the screen's thread, the kinds and their items on Plenty Core's
/// choose page (all ticked to start), then a backup of only what's ticked to the share sheet.
fn choose_export(phone: &dyn AppPhone, u: &Ui) {
    let kinds = choose_kinds(u.f);
    let surname = u.k.on("start_name_with_surname");
    phone.backup_parts(Box::new(move |parts| {
        let _ = slint::invoke_from_event_loop(move || {
            with_app(|w, p, _s| {
                let Some(parts) = parts else {
                    w.set_message(talk_logic::w("talk_backup_failed").into());
                    return;
                };
                let lists =
                    talk_logic::backups::choose_lists(&parts, &kinds, surname, |x| p.offset(x));
                // nothing of any kind here: said, not an empty page (Screens, 25 Dec)
                if plenty_ui::choose::Source::kinds(&lists).is_empty() {
                    w.set_message(talk_logic::w("talk_export_nothing").into());
                    return;
                }
                crate::open_choose(w, plenty_ui::choose::For::Export, lists, move |chose| {
                    let Some(c) = chose else {
                        return;
                    };
                    let _ = slint::invoke_from_event_loop(move || {
                        with_app(|_w, p, _s| {
                            p.export_parts(
                                talk_logic::backups::keep_chosen(parts, &c),
                                Box::new(say_later),
                            );
                        });
                    });
                });
            });
        });
    }));
}

/// Choose what to import: an opened backup's kinds and items on Plenty Core's choose page (all ticked to start),
/// then only what's ticked brought in.
pub(crate) fn choose_import(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    parts: talk_logic::backups::Parts,
) {
    let kinds = choose_kinds(u.f);
    let surname = u.k.on("start_name_with_surname");
    let lists = talk_logic::backups::choose_lists(&parts, &kinds, surname, |x| phone.offset(x));
    if plenty_ui::choose::Source::kinds(&lists).is_empty() {
        win.set_message(talk_logic::w("talk_import_nothing").into());
        return;
    }
    crate::open_choose(win, plenty_ui::choose::For::Import, lists, move |chose| {
        let Some(c) = chose else {
            return;
        };
        let _ = slint::invoke_from_event_loop(move || {
            with_app(|_w, p, _s| {
                p.bring_in_parts(
                    talk_logic::backups::keep_chosen(parts, &c),
                    Box::new(say_later),
                );
            });
        });
    });
}

/// A picture's bytes as a Slint image (nothing when it can't be read).
pub(crate) fn image_of(bytes: &[u8], side: u32) -> Option<slint::Image> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side: side,
            upright: true,
        },
    )
    .ok()?;
    Some(slint::Image::from_rgba8(slint::SharedPixelBuffer::<
        slint::Rgba8Pixel,
    >::clone_from_slice(
        &p.to_rgba(), p.width, p.height
    )))
}

/// A contact's photo from Android, if it has one.
pub(crate) fn photo_of(phone: &dyn AppPhone, contact_id: &str) -> Option<Vec<u8>> {
    if contact_id.is_empty() {
        return None;
    }
    phone
        .query(&talk_logic::rows::photo_query(contact_id))
        .and_then(|r| talk_logic::rows::photo_from_rows(&r))
}

fn colour_now(e: &Editing) -> u32 {
    talk::colour::of(e.now.colour.as_deref(), &e.now.display(false))
}

/// Opens Edit contact for contact `i`, or New contact with `None`.
pub(crate) fn open_edit(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: Option<usize>) {
    let (mut c, lookup, raw) = match i.and_then(|i| u.contacts.get(i)) {
        Some(pc) => (pc.contact.clone(), pc.lookup.clone(), pc.raw.clone()),
        None => (Contact::default(), String::new(), Vec::new()),
    };
    if !c.id.is_empty() && talk_logic::shared::private_id(&c.id).is_none() {
        c.photo = photo_of(phone, &c.id);
        c.colour = u.colours.get(&lookup).cloned();
    }
    let title = if i.is_some() {
        "talk_edit_contact"
    } else {
        "talk_new_contact"
    };
    start_edit(win, u, c, lookup, raw, title, i.is_some());
}

/// Edit contact for My card (T24, 0.25.6): the same editor, saved into Talk's own store, with no Delete.
pub(crate) fn open_my_card_edit(win: &TalkWindow, u: &mut Ui) {
    let c =
        u.k.store
            .as_ref()
            .and_then(talk_logic::my_card::get)
            .unwrap_or_else(|| Contact {
                id: talk_logic::my_card::EDIT_ID.into(),
                ..Contact::default()
            });
    start_edit(
        win,
        u,
        c,
        String::new(),
        Vec::new(),
        "talk_my_card_edit",
        false,
    );
}

/// Opens Edit contact on `c`, titled `title` (a words key).
fn start_edit(
    win: &TalkWindow,
    u: &mut Ui,
    c: Contact,
    lookup: String,
    raw: Vec<String>,
    title: &str,
    can_delete: bool,
) {
    let back_to = win.get_screen();
    u.more.editing = Some(Editing {
        before: c.clone(),
        now: c,
        lookup,
        raw,
        back_to,
        lines: Vec::new(),
    });
    win.set_edit_title(tw(title).into());
    win.set_edit_can_delete(can_delete);
    win.set_edit_asking(false);
    show_edit(win, u, true);
    win.set_screen(screen::EDIT);
}

/// New contact with what was read on a card or sign (T18), to check before it's saved.
pub(crate) fn open_scanned(win: &TalkWindow, u: &mut Ui, c: Contact) {
    start_edit(
        win,
        u,
        Contact::default(),
        String::new(),
        Vec::new(),
        "talk_scan_check_title",
        false,
    );
    if let Some(e) = u.more.editing.as_mut() {
        e.now = c;
    }
    show_edit(win, u, true);
}

/// New contact with a number already in (Add to contacts from a conversation).
pub(crate) fn prefill_number(win: &TalkWindow, u: &mut Ui, number: &str) {
    if let Some(e) = u.more.editing.as_mut() {
        e.now.phones.push(talk::records::Labelled {
            value: number.to_string(),
            kind: 2,
            label: String::new(),
        });
        e.before = e.now.clone();
    }
    show_edit(win, u, true);
}

/// Adds a number to the contact being edited, as a change still to save (0.20.4's Add to an existing contact).
pub(crate) fn add_number_to_edit(win: &TalkWindow, u: &mut Ui, number: &str) {
    if let Some(e) = u.more.editing.as_mut() {
        if !e
            .now
            .phones
            .iter()
            .any(|p| talk::numbers::same(&p.value, number))
        {
            e.now.phones.push(talk::records::Labelled {
                value: number.to_string(),
                kind: 2,
                label: String::new(),
            });
        }
    }
    show_edit(win, u, true);
}

fn show_edit(win: &TalkWindow, u: &mut Ui, lines_too: bool) {
    let Some(e) = u.more.editing.as_mut() else {
        return;
    };
    let colour = colour_now(e);
    let name = e.now.display(false);
    win.set_edit_initial(plenty_ui::people::initial(&name).into());
    win.set_edit_colour(col(colour));
    win.set_edit_ink(col(plenty_ui::people::ink(colour)));
    let img = e.now.photo.as_deref().and_then(|b| image_of(b, 288));
    win.set_edit_has_photo(img.is_some());
    win.set_edit_photo(img.unwrap_or_default());
    let sw = edit::swatches();
    win.set_edit_swatches(model(sw.iter().map(|c| col(*c)).collect()));
    win.set_edit_swatch_spoken(model(
        (0..sw.len())
            .map(|i| {
                SharedString::from(fill(
                    "talk_swatch_spoken",
                    &[&(i + 1).to_string(), &sw.len().to_string()],
                ))
            })
            .collect(),
    ));
    let chosen = e
        .now
        .colour
        .as_deref()
        .and_then(talk::colour::parse_hex)
        .and_then(|c| sw.iter().position(|x| *x == c))
        .map(|i| i as i32)
        .unwrap_or(-1);
    win.set_edit_swatch(chosen);
    if lines_too {
        e.lines = edit::lines(&e.now);
        // every group the contacts are in, as switches (a private contact's groups are its own)
        let mut groups: Vec<String> = Vec::new();
        for pc in &u.contacts {
            for g in &pc.contact.groups {
                if !groups.contains(g) {
                    groups.push(g.clone());
                }
            }
        }
        e.lines.extend(edit::group_lines(&e.now, &groups));
        win.set_edit_lines(model(
            e.lines
                .iter()
                .map(|l| EditLine {
                    key: l.key.clone().into(),
                    label: l.label.clone().into(),
                    value: l.value.clone().into(),
                    kind: l.kind.name().into(),
                    on: l.on,
                })
                .collect(),
        ));
    }
}

fn leave_edit(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let back = u
        .more
        .editing
        .take()
        .map(|e| e.back_to)
        .unwrap_or(screen::TABS);
    win.set_edit_asking(false);
    if back == screen::CONTACT {
        if let Some(i) = u.person {
            crate::open_person(win, phone, u, i);
            win.set_screen(screen::CONTACT);
            return;
        }
    }
    crate::show_tab(win, phone, u);
    win.set_screen(screen::TABS);
}

pub(crate) fn group_ids(phone: &dyn AppPhone) -> std::collections::BTreeMap<String, i64> {
    phone
        .query(&talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| (name, id))
        .collect()
}

/// Where a new contact goes: the account chosen in Settings › Accounts (the one most contacts are in until one's
/// chosen), then, when that place won't take it (Android 16 on a phone with a Google account turned "this phone"
/// away, Pixel 18 Dec), the other accounts in turn.
pub(crate) fn add_places(u: &Ui) -> Vec<(String, String)> {
    let accounts = talk_logic::pages::accounts_of(&u.contacts);
    let first = talk_logic::pages::new_contacts_to(&u.k, &accounts);
    let mut places = vec![first];
    for a in accounts.iter().filter(|a| a.takes_new()) {
        let p = (a.name.clone(), a.kind.clone());
        if !places.contains(&p) {
            places.push(p);
        }
    }
    places
}

/// A contact's rows (with its photo) for one place.
pub(crate) fn add_ops(
    c: &Contact,
    groups: &std::collections::BTreeMap<String, i64>,
    place: &(String, String),
) -> Vec<plenty_shell::rows::Op> {
    let mut ops = talk_logic::rows::insert_ops_in(c, groups, (place.0.as_str(), place.1.as_str()));
    ops.extend(talk_logic::rows::photo_ops(None, c.photo.as_deref()));
    ops
}

/// A contact into Android's store, in the first of `places` that takes it (any thread; nothing read again).
pub(crate) fn add_rows(
    phone: &dyn AppPhone,
    places: &[(String, String)],
    groups: &std::collections::BTreeMap<String, i64>,
    c: &Contact,
) -> bool {
    places.iter().any(|place| {
        phone.batch(
            talk_logic::rows::CONTACTS_AUTHORITY,
            &add_ops(c, groups, place),
        )
    })
}

/// Adds a contact to Android (with its photo); then its colour once Android has given it a lookup key.
pub(crate) fn add_contact(phone: &dyn AppPhone, u: &mut Ui, c: &Contact) -> bool {
    let places = add_places(u);
    if !add_rows(phone, &places, &group_ids(phone), c) {
        return false;
    }
    crate::load_contacts(phone, u);
    colour_after_add(phone, u, c);
    true
}

/// An added contact's colour, on the one contact here that is it (handover §6.1), once the contacts were read again.
pub(crate) fn colour_after_add(phone: &dyn AppPhone, u: &mut Ui, c: &Contact) {
    if c.colour.is_none() {
        return;
    }
    let key = talk::records::key(
        &c.given,
        &c.family,
        &c.phones.iter().map(|p| p.value.clone()).collect::<Vec<_>>(),
        &c.emails.iter().map(|e| e.value.clone()).collect::<Vec<_>>(),
    );
    let found: Vec<String> = u
        .contacts
        .iter()
        .filter(|p| {
            talk::records::key(
                &p.contact.given,
                &p.contact.family,
                &p.contact
                    .phones
                    .iter()
                    .map(|x| x.value.clone())
                    .collect::<Vec<_>>(),
                &p.contact
                    .emails
                    .iter()
                    .map(|x| x.value.clone())
                    .collect::<Vec<_>>(),
            ) == key
        })
        .map(|p| p.lookup.clone())
        .collect();
    // only when exactly one contact fits (handover §6.1)
    if let [lookup] = found.as_slice() {
        u.k.set_colour(lookup, c.colour.as_deref(), phone.now());
        u.colours = u.k.colours();
    }
}

fn save_edit(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let Some(e) = u.more.editing.as_ref() else {
        return;
    };
    if let Err(problem) = edit::ready(&e.now) {
        win.set_message(problem.into());
        return;
    }
    let c = edit::tidy(&e.now);
    // My card (T24): kept in Talk's own store, never in Android's contacts
    if talk_logic::my_card::is_mine(&e.before.id) {
        let ok =
            u.k.store
                .as_ref()
                .is_some_and(|st| talk_logic::my_card::save(st, &c, phone.now()));
        if !ok {
            win.set_message(tw("talk_not_saved").into());
            return;
        }
        leave_edit(win, phone, u);
        crate::my_card::show(win, u);
        win.set_undo_label(SharedString::new());
        win.set_message(tw("talk_saved").into());
        return;
    }
    let private = talk_logic::shared::private_id(&e.before.id).map(str::to_string);
    let ok = match (private, e.raw.first().cloned()) {
        (Some(id), _) => {
            let ok =
                u.k.store
                    .as_ref()
                    .is_some_and(|st| talk_logic::shared::save(st, &id, &c, phone.now()));
            if ok && c.colour != e.before.colour {
                u.k.set_colour(&e.lookup, c.colour.as_deref(), phone.now());
            }
            if ok {
                crate::load_contacts(phone, u);
            }
            ok
        }
        (None, raw) => match raw {
            Some(raw) => {
                let mut ops = talk_logic::rows::update_ops(&raw, &c, &group_ids(phone));
                if c.photo != e.before.photo {
                    ops.extend(talk_logic::rows::photo_ops(
                        Some(raw.as_str()),
                        c.photo.as_deref(),
                    ));
                }
                let ok = phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops);
                if ok && c.colour != e.before.colour {
                    u.k.set_colour(&e.lookup, c.colour.as_deref(), phone.now());
                }
                if ok {
                    crate::load_contacts(phone, u);
                }
                ok
            }
            None => add_contact(phone, u, &c),
        },
    };
    if !ok {
        // only blamed on the permission when it really isn't given (it said so with contacts allowed)
        if phone.has_permission("android.permission.WRITE_CONTACTS") {
            let accounts = talk_logic::pages::accounts_of(&u.contacts);
            let (name, kind) = talk_logic::pages::new_contacts_to(&u.k, &accounts);
            let place = talk_logic::pages::Account {
                name,
                kind,
                count: 0,
            }
            .title();
            win.set_message(fill("talk_contact_not_saved_in", &[&place]).into());
        } else {
            phone.ask(&["android.permission.WRITE_CONTACTS"]);
            win.set_message(tw("talk_not_saved").into());
        }
        return;
    }
    // the contact's place in the list may have moved
    let name = c.display(false);
    u.person = u
        .contacts
        .iter()
        .position(|p| p.contact.display(false) == name)
        .or(u.person);
    leave_edit(win, phone, u);
    win.set_undo_label(SharedString::new());
    win.set_message(tw("talk_saved").into());
}

/// A contact's Change history › Bring back (0.25.4): the earlier version at place `at` written into Android's
/// contacts (or the private contact), with its colour; its photo stays. The next sync sends it like any edit.
pub(crate) fn bring_back_version(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    lookup: &str,
    at: &str,
) {
    let Some(pc) = u.contacts.iter().find(|c| c.lookup == lookup).cloned() else {
        return;
    };
    let version = at.parse::<usize>().ok().and_then(|i| {
        talk_logic::contact_history::versions(&u.k, &pc.contact.id)
            .into_iter()
            .nth(i)
    });
    let Some(v) = version else {
        return;
    };
    let mut c = v.contact;
    c.id = pc.contact.id.clone();
    c.photo = pc.contact.photo.clone();
    let now = phone.now();
    let ok = match talk_logic::shared::private_id(&pc.contact.id) {
        Some(id) => {
            u.k.store
                .as_ref()
                .is_some_and(|st| talk_logic::shared::save(st, id, &c, now))
        }
        None => pc.raw.first().is_some_and(|raw| {
            let ops = talk_logic::rows::update_ops(raw, &c, &group_ids(phone));
            phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops)
        }),
    };
    win.set_undo_label(SharedString::new());
    if !ok {
        win.set_message(tw("talk_not_saved").into());
        return;
    }
    if u.colours.get(lookup) != c.colour.as_ref() {
        let _ = u.k.set_colour(lookup, c.colour.as_deref(), now);
    }
    crate::load_contacts(phone, u);
    let name = c.display(u.k.on("start_name_with_surname"));
    win.set_message(fill("talk_history_put_back", &[&name]).into());
    phone.log("history: a contact's earlier version brought back");
}

/// Deletes contact `i`: to the bin (as a vCard with its photo and colour), with Undo.
pub(crate) fn delete_contact(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize) {
    let Ok(bin_id) = delete_contact_quiet(phone, u, i) else {
        win.set_message(tw("talk_not_saved").into());
        return;
    };
    u.more.editing = None;
    u.person = None;
    crate::load_contacts(phone, u);
    crate::show_tab(win, phone, u);
    win.set_screen(screen::TABS);
    u.more.undo = bin_id.clone();
    u.more.undo_batch = None;
    u.more.undo_import = None;
    crate::bulk::undo_stays(win, phone);
    win.set_undo_label(
        if bin_id.is_some() {
            tw("talk_undo")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_message(tw("talk_moved_to_bin").into());
}

/// Deletes one contact (to the bin first when it's on), without drawing anything: its bin entry, or Err when
/// Android refused (several chosen at once: each one, then the list drawn once).
pub(crate) fn delete_contact_quiet(
    phone: &dyn AppPhone,
    u: &mut Ui,
    i: usize,
) -> Result<Option<String>, ()> {
    let Some(pc) = u.contacts.get(i).cloned() else {
        return Err(());
    };
    let mut c = pc.contact.clone();
    let private = talk_logic::shared::private_id(&c.id).map(str::to_string);
    if private.is_none() {
        c.photo = photo_of(phone, &c.id);
    }
    c.colour = u.colours.get(&pc.lookup).cloned();
    let title = c.display(u.k.on("start_name_with_surname"));
    let use_bin = u.k.on("use_recycle_bin");
    let card = talk::vcard::write(std::slice::from_ref(&c), false);
    let bin_id = if use_bin {
        bin::put(
            &u.k,
            bin::kind::CONTACT,
            &c.id,
            &title,
            serde_json::json!({ "vcard": card }),
            phone.now(),
        )
    } else {
        None
    };
    let gone = match &private {
        Some(id) => {
            u.k.store
                .as_ref()
                .is_some_and(|st| talk_logic::shared::delete(st, id, phone.now()))
        }
        None => phone.batch(
            talk_logic::rows::CONTACTS_AUTHORITY,
            &talk_logic::rows::delete_ops(&pc.raw),
        ),
    };
    if !gone {
        if let Some(id) = &bin_id {
            bin::forget(&u.k, id);
        }
        return Err(());
    }
    let _ = u.k.set_colour(&pc.lookup, None, phone.now());
    Ok(bin_id)
}

/// A contact came back from the bin as itself ([`talk_logic::sync::bring_back_record`]) and waits for the write
/// back that puts it in Android's contacts ([`write_brought`]).
static BROUGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// After bringing things back: contacts that came back as themselves go into Android's contacts now, in one write
/// on its own thread (0.25.1).
pub(crate) fn write_brought(phone: &dyn AppPhone) {
    if BROUGHT.swap(false, std::sync::atomic::Ordering::SeqCst) {
        let _ = phone.shared_action(talk_logic::pages::CONTACTS_TRY_AGAIN, 0, Box::new(|_| {}));
    }
}

/// Brings a thing back from the bin into Android's store.
pub(crate) fn bring_back(phone: &dyn AppPhone, u: &mut Ui, id: &str) -> bool {
    let Some(e) = bin::take(&u.k, id) else {
        return false;
    };
    // deleted in another app (0.25.1): back under its own Plenty id, written with the mark
    let now = phone.now();
    let itself =
        e.kind == bin::kind::CONTACT && talk_logic::sync::bring_back_record(&mut u.k, &e.data, now);
    let ok = match e.kind.as_str() {
        _ if itself => {
            BROUGHT.store(true, std::sync::atomic::Ordering::SeqCst);
            true
        }
        bin::kind::CONTACT => {
            let card = e.data.get("vcard").and_then(|v| v.as_str()).unwrap_or("");
            let cs = talk::vcard::read(card);
            !cs.is_empty() && cs.iter().all(|c| add_contact(phone, u, c))
        }
        _ => {
            // a call or a text: its row back where Android keeps it
            let uri = e.data.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            match e.data.get("values").and_then(|v| v.as_object()) {
                Some(values) if !uri.is_empty() => phone.insert(uri, values),
                _ => false,
            }
        }
    };
    if !ok {
        // still in the bin
        let _ = bin::put(
            &u.k,
            &e.kind,
            id.split_once('-').map(|x| x.1).unwrap_or(id),
            &e.title,
            e.data,
            e.deleted_at,
        );
    }
    ok
}

pub(crate) fn show_bin(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let now = phone.now();
    u.more.bin = bin::entries(&u.k, now);
    let offset = phone.offset(now) / 60_000;
    let words = plenty_ui::bin::words();
    win.set_bin_title(tw("talk_bin_title").into());
    win.set_bin_explain(tw("talk_bin_explain").into());
    win.set_bin_nothing(tw("talk_bin_nothing").into());
    win.set_bin_empty_label(words.empty.into());
    win.set_bin_restore(words.restore.into());
    win.set_bin_use_label(words.use_label.into());
    win.set_bin_use_info(words.use_info.into());
    win.set_bin_export_label(words.export.into());
    win.set_bin_use(u.k.on("use_recycle_bin"));
    win.set_bin_items(model(
        u.more
            .bin
            .iter()
            .map(|e| BinItem {
                title: format!("{} · {}", bin::kind_word(&e.kind), e.title).into(),
                line: plenty_ui::bin::line(e.deleted_at, now, offset, "d MMMM yyyy", false).into(),
            })
            .collect(),
    ));
    bin_marks(win, u);
    win.set_screen(screen::BIN);
}

/// The bin's ticks, the bar's count and whether all are chosen (Plenty Core 0.34.9's select mode).
pub(crate) fn bin_marks(win: &TalkWindow, u: &Ui) {
    let sel = &u.more.bin_sel;
    let total = u.more.bin.len();
    win.set_bin_selecting(sel.active());
    win.set_bin_picked(model(u.more.bin.iter().map(|e| sel.has(&e.id)).collect()));
    win.set_bin_count_label(sel.words(total).into());
    win.set_bin_all(sel.is_all(total));
}

/// What's chosen in the bin, as ids, newest first.
fn bin_chosen(u: &Ui) -> Vec<String> {
    let sel = &u.more.bin_sel;
    u.more
        .bin
        .iter()
        .filter(|e| sel.has(&e.id))
        .map(|e| e.id.clone())
        .collect()
}

/// Deleting for good asks first with how many ("Delete 12 items for good? You can't bring them back."), then runs
/// off the screen's thread, 400 at a time ([`crate::bulk::bin_job`]).
fn ask_bin_delete(w: &TalkWindow, ids: Vec<String>) {
    if ids.is_empty() {
        return;
    }
    let (title, body, yes, no) = plenty_ui::bin::empty_sure(ids.len());
    crate::open_confirm(w, &title, &body, &yes, &no, true, move |sure| {
        if sure {
            with_app(|w, p, s| crate::bulk::bin_job(w, p, s, ids, false));
        }
    });
}

/// Opens the recycle bin.
pub(crate) fn open_bin(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    u.before_sub = screen::SETTINGS;
    u.more.bin_sel.end();
    show_bin(win, phone, u);
}

/// When a shared sync, backup or data row is done on the phone: the words it says, and Settings drawn again.
pub(crate) fn settings_done() -> Box<dyn FnOnce(String) + Send> {
    Box::new(|said| {
        let _ = slint::invoke_from_event_loop(move || {
            with_app(|w, _p, s| {
                if crate::shared_rows::brought_in(w, &said) {
                    return;
                }
                if !said.is_empty() {
                    w.set_undo_label(SharedString::new());
                    w.set_message(said.into());
                }
                if w.get_screen() == screen::SETTINGS {
                    crate::show_settings(w, s);
                }
            });
        });
    })
}

/// A Settings row that opens one of the apps' screens or files.
pub(crate) fn settings_action(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    id: &str,
    row: usize,
) {
    // Ring a phone and I'm OK (TALK-03): a household person's row, or a question waiting for your answer
    if let Some(i) = talk_logic::ring::PERSON_ROWS.iter().position(|r| *r == id) {
        crate::household::person_row(win, u, i);
        return;
    }
    // the "I'm OK" check's I'm OK (X13)
    if id == talk_logic::ok_check::OK_ROW {
        crate::household::ok_now(win, phone, u);
        return;
    }
    if let Some(i) = talk_logic::ring::ASK_ROWS.iter().position(|r| *r == id) {
        let asks = talk_logic::ring::asks(&u.k, phone.now());
        if let Some(a) = asks.get(i) {
            crate::household::ask(win, phone, u, &a.id);
        }
        return;
    }
    // the shared sync, backup and data rows: done on the phone, the words shown when it's finished
    let done = settings_done();
    // Settings › Plenty Connect's Join Plenty Connect: Plenty Core's one join flow
    if id == plenty_ui::join_start::JOIN_ID {
        crate::open_join(win, phone, u);
        return;
    }
    // Your data › Change history: a bulk delete brought back, asking first when it's more than one (0.25.4)
    if let Some(at) = talk_logic::pages::history_row(id) {
        let batch = talk_logic::bin::batches(&u.k, phone.now())
            .into_iter()
            .nth(at)
            .map(|b| b.id);
        // from Settings search: Change history opens under the question, and stays after it (0.25.4)
        let history = talk_logic::pages::ids::HISTORY;
        if u.settings_stack.last().map(String::as_str) != Some(history) {
            let data = plenty_ui::settings::ids::YOUR_DATA;
            u.settings_stack = vec![data.to_string(), history.to_string()];
            crate::show_settings(win, u);
        }
        if let Some(batch) = batch {
            crate::bulk::undo_batch(win, phone, u, &batch);
        }
        return;
    }
    // About › What's new: every version, in the app (0.25.2; Core's own row opens the releases on GitHub)
    if id == "whats_new" {
        crate::news::open_every(win, u);
        return;
    }
    if crate::shared_rows::action(win, phone, u, id) {
        return;
    }
    if transfer_action(win, phone, u, id, row) {
        return;
    }
    // Your data's Choose what to export (Declan, 24 Dec: it exported everything): Plenty Core's choose page first
    if id == "choose_export" {
        choose_export(phone, u);
        return;
    }
    if crate::people::settings_action(win, phone, u, id) {
        return;
    }
    // Leave the server: keep my data or delete it (Plenty Core 0.35.0), delete asked again
    if id == "leave_all" {
        leave_server(win, row);
        return;
    }
    // Disconnect this app and Leave the server: asked first (Declan, 28 Dec: no one-tap action in Settings that
    // changes everything at once)
    if let Some((title, body, button)) = talk_logic::pages::sure_words(id) {
        ask_confirm(win, format!("sync:{row}:{id}"), &title, &body, &button);
        return;
    }
    if phone.shared_action(id, row, done) {
        return;
    }
    if crate::permission_tapped(u.f, phone, id) {
        return;
    }
    if shared_action(win, phone, u, id) {
        return;
    }
    if crate::reach::tile_tapped(win, phone, u, id) {
        return;
    }
    // Send my settings and Use settings from a file (C14, 0.25.6)
    if id == "send_settings" {
        crate::send_settings::open(win, u);
        return;
    }
    if id == "take_settings" {
        crate::send_settings::pick(phone);
        return;
    }
    use talk_logic::lists::kind;
    let list = match id {
        "open_voicemail" => Some(kind::VOICEMAIL),
        "speed_dial" => Some(kind::SPEED_DIAL),
        "statistics" => Some(talk_logic::stats::KIND),
        "quick_replies" => Some(kind::QUICK_REPLIES),
        "blocked_numbers" => Some(kind::BLOCKED),
        "blocked_words" => Some(kind::BLOCKED_WORDS),
        "snippets" => Some(kind::SNIPPETS),
        "block_rules" => Some(talk_logic::block_rules::KIND),
        "phone_menus" => Some(talk_logic::phone_menus::KIND),
        "select_calls" => Some(kind::SELECT_CALLS),
        "archived" => Some(kind::ARCHIVED),
        _ => None,
    };
    if let Some(k) = list {
        crate::lists::open(win, phone, u, k, "");
        return;
    }
    match id {
        "call_voicemail" => crate::call_voicemail(win, phone, u),
        "clear_calls" => {
            ask_confirm(
                win,
                "clear_calls".into(),
                &tw("talk_clear_calls"),
                &tw("talk_clear_calls_body"),
                &tw("talk_clear_calls"),
            );
        }
        "import_blocked" => phone.pick_file(
            "text/plain",
            Box::new(|got| {
                let Some(bytes) = got else {
                    return;
                };
                let _ = slint::invoke_from_event_loop(move || {
                    // each block is a write to Android: off the screen's thread (0.24.8)
                    with_app(|_w, p, s| {
                        let text = String::from_utf8_lossy(&bytes).to_string();
                        let numbers = talk_logic::lists::blocked_import(&text);
                        crate::bulk::add_blocked(p, s, numbers);
                    });
                });
            }),
        ),
        "scan_card" => crate::card_scan::start(win, phone, u),
        "undo_move" => crate::storage::undo(win, phone, u),
        "import_contacts" => phone.pick_file(
            "*/*",
            Box::new(|got| {
                let Some(bytes) = got else {
                    return;
                };
                let _ = slint::invoke_from_event_loop(move || {
                    with_app(|w, p, s| {
                        open_vcard(w, p, s, &bytes);
                    });
                });
            }),
        ),
        _ => {}
    }
}

/// Other ways to sync's two rows (Plenty Core 0.32.0 gives them as `open_phone` and `open_folder`: this app builds
/// those pages itself, with its pairs and folder), and Transfer between devices' buttons that need the screen (Send
/// to a device nearby, Scan another device's code) and What's stored. Save to a folder, Share and From a file go
/// through the phone's backups. False when it isn't one of these.
fn transfer_action(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    id: &str,
    row: usize,
) -> bool {
    match id {
        // Settings › Accounts: a tap shows or hides that account's contacts
        "account_shown" => {
            let accounts = talk_logic::pages::accounts_of(&u.contacts);
            if let Some(a) = accounts.get(row) {
                talk_logic::pages::toggle_account(&mut u.k, a);
                crate::save(phone, u);
            }
            crate::show_settings(win, u);
        }
        "open_phone" | "open_folder" => {
            u.settings_stack.push(
                if id == "open_phone" {
                    plenty_ui::settings::PHONE
                } else {
                    plenty_ui::settings::FOLDER
                }
                .into(),
            );
            crate::show_settings(win, u);
        }
        "move_nearby" => send_nearby(win, phone),
        "move_scan" => phone.scan_code(
            &talk_logic::w("plenty_move_scan"),
            Box::new(|code| {
                let Some(code) = code else {
                    return;
                };
                let _ = slint::invoke_from_event_loop(move || {
                    with_app(|w, _p, _s| receive_nearby(w, &code));
                });
            }),
        ),
        "whats_stored" => {
            let mut own = Vec::new();
            let bin = talk_logic::bin::entries(&u.k, phone.now()).len();
            if bin > 0 {
                own.push(if bin == 1 {
                    talk_logic::w("talk_stored_bin_one")
                } else {
                    talk_logic::fill("talk_stored_bin", &[&bin.to_string()])
                });
            }
            own.push(talk_logic::w("talk_stored_android"));
            let (title, body) = plenty_ui::transfer::whats_stored(phone.app_dir().as_deref(), &own);
            crate::shared_rows::ask(
                win,
                &title,
                &body,
                plenty_ui::words::word("ok"),
                "",
                |_w, _p, _u| {},
            );
        }
        _ => return false,
    }
    true
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code shown for the other device to scan
/// (Plenty Core's `lan`). The code closes itself once it's been fetched.
fn send_nearby(win: &TalkWindow, phone: &dyn AppPhone) {
    let say = |text: String| {
        win.set_undo_label(SharedString::new());
        win.set_message(text.into());
    };
    let Some((host, package)) = phone.nearby() else {
        say(talk_logic::w("plenty_move_no_wifi"));
        return;
    };
    let Some((_, bytes)) = phone.everything() else {
        say(tw("talk_backup_failed"));
        return;
    };
    let app = talk::flavour::Flavour::from_package(&phone.package()).name();
    match plenty_backup::lan::send(&host, &package, app, bytes) {
        Ok((offer, sender)) => {
            let title = talk_logic::w("plenty_move_nearby");
            win.set_qr_title(crate::together(&title));
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr_code(slint::Image::from_rgba8(buf));
            }
            win.set_qr_hint(talk_logic::fill("plenty_move_nearby_hint", &[app]).into());
            win.set_dialog(4);
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                let _ = slint::invoke_from_event_loop(move || {
                    with_app(|w, _p, _s| {
                        if w.get_dialog() == 4 && w.get_qr_title() == crate::together(&title) {
                            w.set_dialog(0);
                        }
                        if sent {
                            w.set_undo_label(SharedString::new());
                            w.set_message(talk_logic::w("plenty_move_nearby_done").into());
                        }
                    });
                });
            });
        }
        Err(_) => say(talk_logic::w("plenty_move_no_wifi")),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought in as a backup file would be.
fn receive_nearby(win: &TalkWindow, code: &str) {
    let say = |text: String| {
        win.set_undo_label(SharedString::new());
        win.set_message(text.into());
    };
    let Some(offer) = plenty_backup::lan::Offer::parse(code.trim()) else {
        say(talk_logic::w("plenty_move_failed"));
        return;
    };
    say(talk_logic::w("plenty_move_receiving"));
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let ok = plenty_backup::lan::receive(&offer, &mut got).is_ok() && !got.is_empty();
        let _ = slint::invoke_from_event_loop(move || {
            with_app(|w, p, _s| {
                if !ok {
                    w.set_undo_label(SharedString::new());
                    w.set_message(talk_logic::w("plenty_move_failed").into());
                    return;
                }
                p.bring_in(
                    got,
                    Box::new(|said| {
                        let _ = slint::invoke_from_event_loop(move || {
                            with_app(|w, p, s| {
                                if crate::shared_rows::brought_in(w, &said) {
                                    return;
                                }
                                crate::reload(w, p, s);
                                if !said.is_empty() {
                                    w.set_undo_label(SharedString::new());
                                    w.set_message(said.into());
                                }
                            });
                        });
                    }),
                );
            });
        });
    });
}

/// A text's menu: Copy, Forward, Delete; then React, Reply to this, Star, Remind me about this and Details (0.25.1,
/// the texting features check); and for one that came in and isn't read as the carrier's notice, "This is a
/// voicemail notice" (TALK-06), so texts worded like it show in Voicemail. `key`: the SMS id (a picture message's is
/// below 0).
pub(crate) fn message_actions(win: &TalkWindow, u: &mut Ui, key: i32, text: String, came_in: bool) {
    let id = i64::from(key);
    let starred = talk_logic::texting::is_starred(&u.k, id);
    let star_word = if starred {
        "talk_unstar_text"
    } else {
        "talk_star_text"
    };
    let mut options = vec![
        tw("talk_copy_text"),
        tw("talk_forward"),
        tw("talk_delete"),
        tw("talk_react"),
        tw("talk_reply_to_this"),
        tw(star_word),
        tw("talk_remind_me"),
        tw("talk_details"),
    ];
    let more = talk_logic::wordings::more(&u.k);
    let teachable = came_in && talk::notices::read_with(&text, &more).is_none();
    if teachable {
        options.push(tw("talk_voicemail_notice"));
    }
    crate::shared_rows::choose(
        win,
        &tw("talk_message"),
        options,
        move |w, p, s, i| match i {
            0 => {
                p.copy_text(&tw("talk_message"), &text);
                w.set_undo_label(SharedString::new());
                w.set_message(tw("talk_copied").into());
            }
            1 => {
                s.more.forward = Some(text);
                crate::lists::open(w, p, s, talk_logic::lists::kind::NEW_CONVERSATION, "");
            }
            2 => delete_text(w, p, s, id),
            3 => react(w, text),
            4 => {
                let draft = w.get_draft().to_string();
                let line = talk_logic::texting::quote_line(&text);
                w.set_draft(format!("{line}{draft}").into());
            }
            5 => {
                let s_text = talk_logic::texting::Starred {
                    id,
                    thread: s.thread.as_ref().map_or(0, |c| c.thread),
                    body: text,
                    date: text_date(p, s, id),
                };
                let kept = talk_logic::texting::star(&s.k, &s_text, !starred, p.now());
                w.set_undo_label(SharedString::new());
                let said = match (kept, starred) {
                    (false, _) => "talk_not_saved",
                    (true, false) => "talk_starred_done",
                    (true, true) => "talk_unstarred_done",
                };
                w.set_message(tw(said).into());
                if let Some(c) = s.thread.clone() {
                    crate::open_conversation(w, p, s, c);
                }
            }
            6 => remind_ask(w, p, id, text),
            7 => details(w, p, s, id, &text),
            _ => {
                let taught = talk_logic::wordings::teach(&mut s.k, &text);
                if taught {
                    crate::save(p, s);
                }
                w.set_undo_label(SharedString::new());
                let said = if taught {
                    "talk_voicemail_notice_taught"
                } else {
                    "talk_voicemail_notice_not"
                };
                w.set_message(tw(said).into());
            }
        },
    );
}

/// React (T30, Plenty Core 0.35.1): the six quick reactions and + for any emoji, sent as the words iPhones and Google
/// Messages show as a reaction (`texting::reaction_for`); it goes into the box, so it's seen before it's sent.
fn react(win: &TalkWindow, text: String) {
    crate::REACT_TEXT.with(|t| *t.borrow_mut() = text);
    win.set_react_open(true);
}

/// A text in the open conversation by its id (none for a picture message, whose id is below 0).
fn text_of(phone: &dyn AppPhone, u: &Ui, id: i64) -> Option<(talk::records::Text, i64)> {
    let thread = u.thread.as_ref()?.thread;
    if id <= 0 || thread <= 0 {
        return None;
    }
    let rows = phone.query(&talk_logic::rows::thread_texts_query(thread))?;
    let delivery = talk_logic::rows::text_delivery(&rows);
    let t = talk_logic::rows::texts_from_rows(&rows)
        .into_iter()
        .find(|t| t.id == id)?;
    let status = delivery.get(&id).copied().unwrap_or(-1);
    Some((t, status))
}

/// When a text was sent or came (now, when it can't be found).
fn text_date(phone: &dyn AppPhone, u: &Ui, id: i64) -> i64 {
    text_of(phone, u, id).map_or_else(|| phone.now(), |(t, _)| t.date)
}

/// Details: what it is, when it was sent or came, and how many texts it took (0.25.1).
fn details(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, id: i64, text: &str) {
    let found = text_of(phone, u, id);
    let when = found
        .as_ref()
        .map(|(t, _)| crate::lists::when_words(phone, t.date))
        .unwrap_or_default();
    let delivered = match &found {
        Some((t, 0)) if t.kind == 2 => tw("talk_status_delivered"),
        _ => String::new(),
    };
    let mine = found.as_ref().is_some_and(|(t, _)| t.kind != 1);
    let lines = talk_logic::texting::details_lines(&talk_logic::texting::Details {
        mine,
        when: &when,
        delivered: &delivered,
        sim: "",
        picture: id < 0,
        body: text,
    });
    let items: Vec<crate::MenuItem> = lines
        .into_iter()
        .map(|l| crate::MenuItem {
            title: l.into(),
            line: SharedString::new(),
            ticked: false,
            danger: false,
        })
        .collect();
    crate::open_centred(win, &tw("talk_details"), items, |_| {});
}

/// Remind me about this: when (later today, tonight, tomorrow morning, or a date and time), then a notification at
/// that time that opens the conversation (T8, 0.25.1).
fn remind_ask(win: &TalkWindow, phone: &dyn AppPhone, id: i64, text: String) {
    let quick = talk_logic::scheduled::quick_times(phone.now(), |x| phone.offset(x));
    let mut options: Vec<String> = quick
        .iter()
        .map(|(key, at)| fill(key, &[&crate::people::hour_words(phone, *at)]))
        .collect();
    options.push(tw("talk_schedule_pick"));
    let times: Vec<i64> = quick.iter().map(|(_, at)| *at).collect();
    crate::shared_rows::choose(
        win,
        &tw("talk_remind_when"),
        options,
        move |w, p, s, i| match times.get(i).copied() {
            Some(at) => remind_at(w, p, s, id, &text, at),
            None => {
                let start = (p.now() / 3_600_000 + 2) * 3_600_000;
                crate::people::pick_when(p, start, move |w, p, s, at| {
                    remind_at(w, p, s, id, &text, at);
                });
            }
        },
    );
}

/// The reminder kept, and every reminder set again.
fn remind_at(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: i64, text: &str, at: i64) {
    let Some(c) = u.thread.clone() else {
        return;
    };
    let r = talk_logic::texting::Reminder {
        thread: c.thread,
        number: c.numbers.first().cloned().unwrap_or_default(),
        body: text.to_string(),
        at,
        ..talk_logic::texting::Reminder::default()
    };
    win.set_undo_label(SharedString::new());
    if talk_logic::texting::remind(&u.k, id, &r, phone.now()) {
        crate::people::plan(phone, u);
        let when = talk_logic::lists::mid_sentence(&crate::lists::when_words(phone, at));
        win.set_message(fill("talk_remind_done", &[&when]).into());
    } else {
        win.set_message(tw("talk_not_saved").into());
    }
}

/// Deletes one text: to the bin (when it's on) with Undo, then from Android's store.
fn delete_text(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: i64) {
    let Some(c) = u.thread.clone() else {
        return;
    };
    let uri = if id < 0 {
        format!("content://mms/{}", -id)
    } else {
        format!("content://sms/{id}")
    };
    let mut bin_id = None;
    if id > 0 && u.k.on("use_recycle_bin") {
        let texts = phone
            .query(&talk_logic::rows::thread_texts_query(c.thread))
            .map(|r| talk_logic::rows::texts_from_rows(&r))
            .unwrap_or_default();
        if let Some(t) = texts.iter().find(|t| t.id == id) {
            bin_id = bin::put(
                &u.k,
                bin::kind::TEXT,
                &t.id.to_string(),
                &t.body.chars().take(60).collect::<String>(),
                serde_json::json!({
                    "uri": "content://sms",
                    "values": {
                        "address": t.address, "body": t.body, "date": t.date, "type": t.kind,
                        "read": 1, "thread_id": t.thread
                    }
                }),
                phone.now(),
            );
        }
    }
    if !phone.delete_rows(&uri, "", &[]) {
        if let Some(b) = &bin_id {
            bin::forget(&u.k, b);
        }
        win.set_undo_label(SharedString::new());
        win.set_message(tw("talk_not_deleted").into());
        return;
    }
    u.more.undo = bin_id.clone();
    u.more.undo_batch = None;
    u.more.undo_import = None;
    crate::bulk::undo_stays(win, phone);
    win.set_undo_label(
        if bin_id.is_some() {
            tw("talk_undo")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_message(tw("talk_text_deleted").into());
    crate::load_conversations(phone, u);
    crate::open_conversation(win, phone, u, c);
}

/// Deletes a whole conversation (after the question): each text to the bin when it's on, then the conversation.
pub(crate) fn delete_conversation(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, thread: i64) {
    let ok = delete_conversation_quiet(phone, u, thread);
    win.set_undo_label(SharedString::new());
    win.set_message(
        tw(if ok {
            "talk_conversation_deleted"
        } else {
            "talk_not_deleted"
        })
        .into(),
    );
    crate::load_conversations(phone, u);
    crate::show_tab(win, phone, u);
    win.set_screen(screen::TABS);
}

/// Deletes one conversation (each text to the bin first when it's on), without drawing anything: whether it went.
pub(crate) fn delete_conversation_quiet(phone: &dyn AppPhone, u: &mut Ui, thread: i64) -> bool {
    delete_conversation_in(phone, &u.k, u.k.on("use_recycle_bin"), thread)
}

/// Deletes a conversation with `k`'s bin (any thread: the bulk delete's own store, 0.24.8).
pub(crate) fn delete_conversation_in(
    phone: &dyn AppPhone,
    k: &talk_logic::kept::Kept,
    use_bin: bool,
    thread: i64,
) -> bool {
    delete_conversation_batch(phone, k, use_bin, thread, None)
}

/// [`delete_conversation_in`], its texts in the bin as part of a bulk delete's `batch` (0.25.4).
pub(crate) fn delete_conversation_batch(
    phone: &dyn AppPhone,
    k: &talk_logic::kept::Kept,
    use_bin: bool,
    thread: i64,
    batch: Option<&str>,
) -> bool {
    if use_bin {
        let texts = phone
            .query(&talk_logic::rows::thread_texts_query(thread))
            .map(|r| talk_logic::rows::texts_from_rows(&r))
            .unwrap_or_default();
        for t in &texts {
            let _ = bin::put_in(
                k,
                bin::kind::TEXT,
                &t.id.to_string(),
                &t.body.chars().take(60).collect::<String>(),
                serde_json::json!({
                    "uri": "content://sms",
                    "values": {
                        "address": t.address, "body": t.body, "date": t.date, "type": t.kind,
                        "read": 1, "thread_id": t.thread
                    }
                }),
                phone.now(),
                batch,
            );
        }
    }
    phone.delete_rows(&format!("content://sms/conversations/{thread}"), "", &[])
}

/// The shared pages' own actions (Plenty Core's `actions::action`): About's links and version numbers, Help, the
/// Plenty Software row, and Android's own pages. False when it isn't one.
fn shared_action(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) -> bool {
    use plenty_ui::actions::{action, Do, System};
    let app = talk_logic::pages::app(u.f);
    match action(id, &app, "") {
        Some(Do::Open(link)) => phone.open_link(&link),
        Some(Do::Copy(text)) => {
            phone.copy_text(&app.name, &text);
            win.set_undo_label(SharedString::new());
            win.set_message(talk_logic::w("plenty_about_version_copied").into());
        }
        Some(Do::System(System::Accessibility)) => phone.open_system("accessibility"),
        Some(Do::System(System::Notifications)) => phone.open_system("notifications"),
        Some(Do::System(System::AppDetails)) => phone.open_system("app"),
        // Help and Send feedback: the app's own pages (Plenty Core 0.33.0)
        Some(Do::Help) => crate::open_help(win, u),
        Some(Do::Feedback) => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(crate::screen::FEEDBACK);
        }
        // Your data › Reset all settings: asked first, then the look, accessibility and language settings put back
        // as they started (it did nothing)
        Some(Do::Confirm {
            title,
            body,
            button,
            then,
            ..
        }) => {
            ask_confirm(win, format!("action:{then}"), &title, &body, &button);
        }
        Some(Do::ResetSettings) => {
            talk_logic::pages::reset_shared(&mut u.k);
            crate::save(phone, u);
            crate::apply_look(win, u);
            crate::show_settings(win, u);
            win.set_undo_label(SharedString::new());
            win.set_message(talk_logic::w("talk_settings_reset").into());
        }
        None => return false,
    }
    true
}

/// The vCard viewer for a .vcf's bytes.
pub(crate) fn open_vcard(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes).to_string();
    u.more.list.vcard = talk::vcard::read(&text);
    crate::lists::open(win, phone, u, talk_logic::lists::kind::VCARD, "");
}

/// Sends a picture (with the words typed, if any) as a picture message in the conversation on screen.
pub(crate) fn send_picture(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, bytes: &[u8]) {
    send_pictures(win, phone, u, &[bytes.to_vec()]);
}

/// The most pictures one picture message carries (0.25.1: several at once; each is made smaller to share the
/// carrier's limit).
const PICTURES_MAX: usize = 10;

/// Sends one or several pictures (with the words typed, if any) as one picture message in the conversation on
/// screen; each picture is made smaller to its share of the carrier's limit.
pub(crate) fn send_pictures(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    pictures: &[Vec<u8>],
) {
    let carrier_max =
        u.k.get(talk::settings::MESSAGE_EXTRAS, "mms_carrier_max")
            .and_then(|v| v.as_i64());
    let n = pictures.len().clamp(1, PICTURES_MAX);
    let limit = talk::mms::picture_limit(carrier_max) / n;
    let mut parts = words_part(win);
    for (i, bytes) in pictures.iter().take(PICTURES_MAX).enumerate() {
        let jpeg = match edit::picture_for_message(bytes, limit) {
            Ok(j) => j,
            Err(problem) => {
                win.set_message(problem.into());
                return;
            }
        };
        parts.push(talk::mms::Part {
            content_type: "image/jpeg".into(),
            name: format!("image_{i}.jpg"),
            data: jpeg,
        });
    }
    let sent = send_parts(win, phone, u, &parts);
    if !sent {
        win.set_message(tw("talk_picture_not_sent").into());
    } else if pictures.len() > PICTURES_MAX {
        win.set_undo_label(SharedString::new());
        win.set_message(fill("talk_pictures_too_many", &[&PICTURES_MAX.to_string()]).into());
    }
}

/// The words typed, as a picture message's first part (none when the box is empty).
fn words_part(win: &TalkWindow) -> Vec<talk::mms::Part> {
    let words = win.get_draft().to_string();
    if words.trim().is_empty() {
        return Vec::new();
    }
    vec![talk::mms::Part {
        content_type: "text/plain".into(),
        name: "text_0.txt".into(),
        data: words.trim().as_bytes().to_vec(),
    }]
}

/// Contacts' cards (vCards, 0.25.8: each its own part, as [`crate::card_send`] made them) sent as one picture message
/// in the conversation on screen, with the words typed (0.25.1).
pub(crate) fn send_cards(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, cards: &[String]) {
    if cards.is_empty() {
        return;
    }
    let mut parts = words_part(win);
    for (i, card) in cards.iter().enumerate() {
        parts.push(talk::mms::Part {
            content_type: "text/x-vcard".into(),
            name: format!("contact_{i}.vcf"),
            data: card.clone().into_bytes(),
        });
    }
    if !send_parts(win, phone, u, &parts) {
        win.set_undo_label(SharedString::new());
        win.set_message(tw("talk_contact_not_sent").into());
    }
}

/// One part (a voice message, C-T1) sent with the words typed, as one picture message in the conversation on
/// screen. False when it couldn't be handed to Android.
pub(crate) fn send_with_words(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    part: talk::mms::Part,
) -> bool {
    let mut parts = words_part(win);
    parts.push(part);
    send_parts(win, phone, u, &parts)
}

/// A group text as one picture message to everyone in it (group texts as picture messages, on by default since
/// 0.25.1), so everyone sees the replies. False when it couldn't be handed to Android.
pub(crate) fn send_group_text(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) -> bool {
    let parts = words_part(win);
    !parts.is_empty() && send_parts(win, phone, u, &parts)
}

/// Sends `parts` as one picture message to everyone in the conversation on screen: kept in Android's store first
/// (in the outbox), then handed to Android to send. On its way, the box empties and the conversation is drawn
/// again; false when it couldn't be kept or handed on.
pub(crate) fn send_parts(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    parts: &[talk::mms::Part],
) -> bool {
    let Some(c) = u.thread.clone() else {
        return false;
    };
    let now = phone.now();
    let transaction = format!("T{now:x}");
    let thread = if c.thread > 0 {
        Some(c.thread)
    } else {
        phone.thread_for(&c.numbers)
    };
    let row = thread.and_then(|t| {
        phone.insert_uri(
            plenty_shell::texting::address::MMS,
            &talk_logic::rows::mms_values(t, now, 4, true, &transaction),
        )
    });
    let Some(row) = row else {
        return false;
    };
    for n in &c.numbers {
        phone.insert(
            &format!("{row}/addr"),
            &talk_logic::rows::mms_addr_values(n, false),
        );
    }
    for (i, part) in parts.iter().enumerate() {
        if let Some(at) = phone.insert_uri(
            &format!("{row}/part"),
            &talk_logic::rows::mms_part_values(part, i),
        ) {
            if part.text().is_none() {
                phone.write_bytes(&at, &part.data);
            }
        }
    }
    let pdu = talk::mms::send_req(&transaction, &c.numbers, "", parts);
    if !phone.send_mms(&pdu, &row) {
        return false;
    }
    crate::draft_sent(win, phone, u, &c);
    let mut c = c;
    if c.thread <= 0 {
        c.thread = thread.unwrap_or(0);
    }
    crate::open_conversation(win, phone, u, c);
    true
}

/// A picture chosen or taken goes into the conversation on screen as a picture message.
fn picture_then() -> Box<dyn FnOnce(Option<Vec<u8>>) + Send> {
    Box::new(|got| {
        let Some(bytes) = got else {
            return;
        };
        let _ = slint::invoke_from_event_loop(move || {
            with_app(|w, p, s| {
                if edit::is_picture(&bytes) {
                    send_picture(w, p, s, &bytes);
                } else {
                    // DB-06: said plainly, and nothing is sent
                    w.set_undo_label(SharedString::new());
                    w.set_message(tw("talk_cant_send_by_text").into());
                }
            });
        });
    })
}

/// The + menu's Photos: Android's photo picker, several at once (0.25.1), into one picture message.
pub(crate) fn attach_photo(phone: &dyn AppPhone) {
    phone.pick_photos(
        PICTURES_MAX,
        Box::new(|got| {
            let pictures: Vec<Vec<u8>> = got.into_iter().filter(|b| edit::is_picture(b)).collect();
            if pictures.is_empty() {
                return;
            }
            let _ = slint::invoke_from_event_loop(move || {
                with_app(|w, p, s| send_pictures(w, p, s, &pictures));
            });
        }),
    );
}

/// The + menu's Camera: the phone's own camera app. Android lets an app that lists the camera open the camera app
/// only once the camera is allowed, so it's asked for first.
pub(crate) fn attach_camera(win: &TalkWindow, phone: &dyn AppPhone) {
    const CAMERA: &str = "android.permission.CAMERA";
    if !phone.has_permission(CAMERA) {
        phone.ask(&[CAMERA]);
        win.set_undo_label(SharedString::new());
        win.set_message(tw("talk_camera_allow_first").into());
        return;
    }
    phone.take_photo(picture_then());
}

/// The + menu's Files: any file; a picture goes as a picture message, anything else can't be sent by text.
pub(crate) fn attach_file(phone: &dyn AppPhone) {
    phone.pick_file("*/*", picture_then());
}

/// Wires the extra screens.
pub(crate) fn wire(win: &TalkWindow, phone: Rc<dyn AppPhone>, u: Shared) {
    APP.with(|a| *a.borrow_mut() = Some((win.as_weak(), phone.clone(), u.clone())));
    for (set, key) in [
        (
            TalkWindow::set_w_change_photo as fn(&TalkWindow, SharedString),
            "talk_change_photo",
        ),
        (TalkWindow::set_w_add_photo, "talk_add_photo"),
        (TalkWindow::set_w_remove_photo, "talk_remove_photo"),
        (TalkWindow::set_w_colour_wheel, "talk_colour_wheel"),
        (TalkWindow::set_w_automatic, "talk_back_to_automatic"),
        (TalkWindow::set_w_delete_contact, "talk_delete_contact"),
        (TalkWindow::set_w_edit, "talk_edit"),
        (TalkWindow::set_w_pick_from_photo, "talk_pick_from_photo"),
        (TalkWindow::set_w_use, "talk_use"),
        (TalkWindow::set_w_card_save, "talk_card_save"),
        (TalkWindow::set_w_card_copy, "talk_card_copy"),
    ] {
        set(win, tw(key).into());
    }
    // "Save your changes?" · Save / Don't save (the playbook: forms ask on leaving)
    let (title, _, save, dont) = plenty_ui::form::save_changes();
    win.set_w_throw_title(title.into());
    win.set_w_save(save.into());
    win.set_w_throw(dont.into());
    win.set_w_keep(plenty_ui::words::word("cancel").to_string().into());

    let ww = win.as_weak();
    macro_rules! with {
        (|$w:ident, $p:ident, $s:ident $(, $a:ident: $t:ty)*| $body:block) => {{
            let ww = ww.clone();
            let phone = phone.clone();
            let u = u.clone();
            move |$($a: $t),*| {
                let (Some($w), Ok(mut $s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                    return;
                };
                let $p: &dyn AppPhone = phone.as_ref();
                let _ = &$p;
                $body
            }
        }};
    }

    win.on_person_edit(with!(|w, p, s| {
        let i = s.person;
        if i.is_some() {
            open_edit(&w, p, &mut s, i);
        }
    }));
    win.on_new_contact(with!(|w, p, s| {
        open_edit(&w, p, &mut s, None);
    }));
    win.on_edit_typed(with!(|w, p, s, i: i32, t: SharedString| {
        let _ = &w;
        let mut name = false;
        if let Some(e) = s.more.editing.as_mut() {
            if let Some(l) = e.lines.get(i as usize) {
                if l.kind == Kind::Text {
                    let key = l.key.clone();
                    name = ["given", "family", "nickname", "prefix", "middle", "suffix"]
                        .contains(&key.as_str());
                    edit::typed(&mut e.now, &key, t.as_str());
                }
            }
        }
        if name {
            // the name changed: the initial and the automatic colour follow
            show_edit(&w, &mut s, false);
        }
    }));
    win.on_edit_tapped(with!(|w, p, s, i: i32| {
        let mut again = false;
        if let Some(e) = s.more.editing.as_mut() {
            if let Some(key) = e.lines.get(i as usize).map(|l| l.key.clone()) {
                again = edit::tapped(&mut e.now, &key);
            }
        }
        if again {
            show_edit(&w, &mut s, true);
        }
    }));
    win.on_edit_back(with!(|w, p, s| {
        let changed = s
            .more
            .editing
            .as_ref()
            .is_some_and(|e| edit::changed(&e.before, &e.now));
        match plenty_ui::form::leave(changed) {
            plenty_ui::form::Leave::Ask => w.set_edit_asking(true),
            _ => leave_edit(&w, p, &mut s),
        }
    }));
    win.on_edit_throw(with!(|w, p, s| {
        leave_edit(&w, p, &mut s);
    }));
    win.on_edit_save(with!(|w, p, s| {
        save_edit(&w, p, &mut s);
    }));
    win.on_edit_photo_pick(with!(|w, p, s| {
        let _ = (&w, &s);
        p.pick_photo(Box::new(|got| {
            let Some(bytes) = got else {
                return;
            };
            let _ = slint::invoke_from_event_loop(move || {
                with_app(|w, _p, s| match edit::photo(&bytes) {
                    Ok(jpeg) => {
                        if let Some(e) = s.more.editing.as_mut() {
                            e.now.photo = Some(jpeg);
                        }
                        show_edit(w, s, false);
                    }
                    Err(problem) => w.set_message(problem.into()),
                });
            });
        }));
    }));
    win.on_edit_photo_remove(with!(|w, p, s| {
        if let Some(e) = s.more.editing.as_mut() {
            e.now.photo = None;
        }
        show_edit(&w, &mut s, false);
    }));
    win.on_edit_swatch_picked(with!(|w, p, s, i: i32| {
        if let (Some(e), Some(c)) = (
            s.more.editing.as_mut(),
            edit::swatches().get(i as usize).copied(),
        ) {
            e.now.colour = Some(talk::colour::hex(c));
        }
        show_edit(&w, &mut s, false);
    }));
    win.on_edit_automatic(with!(|w, p, s| {
        if let Some(e) = s.more.editing.as_mut() {
            e.now.colour = None;
        }
        show_edit(&w, &mut s, false);
    }));
    win.on_edit_wheel(with!(|w, p, s| {
        if let Some(e) = s.more.editing.as_ref() {
            let name = e.now.display(false);
            let title = if name.trim().is_empty() {
                tw("talk_colour_title_new")
            } else {
                fill("talk_colour_title", &[&name])
            };
            w.set_colour_for_person(true);
            crate::open_colour(
                &w,
                &title,
                "contact",
                &edit::dialog_palette(),
                colour_now(e),
            );
        }
    }));
    win.on_colour_from_photo(with!(|w, p, s| {
        let c = s
            .more
            .editing
            .as_ref()
            .and_then(|e| e.now.photo.as_deref())
            .and_then(edit::photo_colour);
        match c {
            Some(c) => {
                if let Some(e) = s.more.editing.as_mut() {
                    e.now.colour = Some(talk::colour::hex(c));
                }
                w.set_dialog(0);
                show_edit(&w, &mut s, false);
            }
            None => w.set_message(tw("talk_photo_no_colour").into()),
        }
    }));
    {
        let u = u.clone();
        let ww = ww.clone();
        crate::wire_colour(win, move |key, colour| {
            let (Some(w), Ok(mut s)) = (ww.upgrade(), u.try_borrow_mut()) else {
                return;
            };
            // Make it yours' colours
            if key != "contact" {
                if talk_logic::pages::set_shared(
                    &mut s.k,
                    key,
                    &plenty_ui::settings::Value::Int(i64::from(colour)),
                ) {
                    let _ = s.k.save();
                    crate::apply_look(&w, &s);
                }
                crate::show_settings(&w, &mut s);
                return;
            }
            if let Some(e) = s.more.editing.as_mut() {
                e.now.colour = Some(talk::colour::hex(colour));
            }
            show_edit(&w, &mut s, false);
        });
    }
    win.on_edit_delete(with!(|w, p, s| {
        if let Some(i) = s.person {
            delete_contact(&w, p, &mut s, i);
        }
    }));
    win.on_undo(with!(|w, p, s| {
        if let Some(batch) = s.more.undo_batch.take() {
            crate::bulk::undo_batch(&w, p, &mut s, &batch);
            return;
        }
        if let Some(added) = s.more.undo_import.take() {
            crate::bulk::undo_import(&w, p, &mut s, added);
            return;
        }
        if std::mem::take(&mut s.more.undo_move) {
            crate::storage::undo(&w, p, &mut s);
            return;
        }
        if let Some(id) = s.more.undo.take() {
            if bring_back(p, &mut s, &id) {
                write_brought(p);
                crate::reload(&w, p, &mut s);
                w.set_undo_label(SharedString::new());
            }
        }
    }));

    // the + asks first (DB-06): Photos, Camera, Files
    win.on_attach_pressed(with!(|w, p, s| {
        let _ = (p, &s);
        crate::menus::attach(&w);
    }));

    // the list screens
    win.on_list_searched(with!(|w, p, s, _t: SharedString| {
        let k = s.more.list_kind();
        crate::lists::refresh(&w, p, &mut s, &k);
    }));
    win.on_list_tapped(with!(|w, p, s, i: i32| {
        crate::lists::tapped(&w, p, &mut s, i as usize);
    }));
    win.on_list_history_tapped(with!(|w, p, s, d: i32, r: i32| {
        crate::lists::history_tapped(&w, p, &mut s, d as usize, r as usize);
    }));
    win.on_list_act(with!(|w, p, s, i: i32, b: i32| {
        crate::lists::button(&w, p, &mut s, i as usize, b as usize);
    }));
    win.on_list_header_pressed(with!(|w, p, s| {
        crate::lists::header(&w, p, &mut s);
    }));
    win.on_list_add_pressed(with!(|w, p, s| {
        crate::lists::add(&w, p, &mut s);
    }));
    win.on_list_back(with!(|w, p, s| {
        crate::lists::back(&w, p, &mut s);
    }));
    win.on_note_save(with!(|w, p, s| {
        let text = w.get_note_text().to_string();
        match s.more.text_for.take() {
            Some(f) => {
                if let Some(i) = f.strip_prefix("reply:").and_then(|i| i.parse().ok()) {
                    crate::lists::change_reply(&w, p, &mut s, i, &text);
                } else if let Some(key) = f.strip_prefix("group_name:") {
                    // a group's name on this phone (T23, 0.25.1): only you see it
                    if talk_logic::texting::set_group_name(&s.k, key, &text, p.now()) {
                        w.set_undo_label(SharedString::new());
                        w.set_message(tw("talk_group_named").into());
                    }
                    // named from Settings › Texts › Group names: that list again; else the conversation
                    if w.get_screen() == crate::screen::LIST {
                        crate::lists::show_again(&w, p, &mut s);
                    } else if let Some(c) = s.thread.clone() {
                        crate::open_conversation(&w, p, &mut s, c);
                    }
                }
            }
            None => crate::lists::save_note(&w, p, &mut s),
        }
    }));
    // the person in a conversation's top bar (TD-06): their page, when they're a contact; else the conversation's
    // details (a group, or a number no one has)
    win.on_conv_info(with!(|w, p, s| {
        let one = s.thread.as_ref().and_then(|t| match t.numbers.as_slice() {
            [n] => Some(n.clone()),
            _ => None,
        });
        let at = one.and_then(|n| {
            let d = talk::numbers::digits(&n);
            s.by_number.get(&d).copied()
        });
        if let Some(i) = at {
            crate::open_person(&w, p, &mut s, i);
            return;
        }
        let t = s
            .thread
            .as_ref()
            .map(|t| t.thread.to_string())
            .unwrap_or_default();
        crate::lists::open(&w, p, &mut s, talk_logic::lists::kind::CONVERSATION, &t);
    }));
    win.on_person_timeline(with!(|w, p, s| {
        crate::lists::open(&w, p, &mut s, talk_logic::lists::kind::TIMELINE, "");
    }));
    win.on_chip_held(with!(|w, p, s, i: i32| {
        let name = w
            .get_chips()
            .iter()
            .nth(i as usize)
            .map(|c| c.to_string())
            .unwrap_or_default();
        let is_group = s.contacts.iter().any(|c| c.contact.groups.contains(&name));
        if is_group {
            crate::lists::open(&w, p, &mut s, talk_logic::lists::kind::GROUP, &name);
        }
    }));

    // the recycle bin
    win.on_bin_restored(with!(|w, p, s, i: i32| {
        let id = s.more.bin.get(i as usize).map(|e| e.id.clone());
        if let Some(id) = id {
            let ok = bring_back(p, &mut s, &id);
            write_brought(p);
            crate::reload(&w, p, &mut s);
            show_bin(&w, p, &mut s);
            w.set_undo_label(SharedString::new());
            w.set_message(
                tw(if ok {
                    "talk_brought_back"
                } else {
                    "talk_not_saved"
                })
                .into(),
            );
        }
    }));
    // Empty bin, at the top of Core's page (0.25.0: a full bin froze the app; now off the screen's thread)
    win.on_bin_emptied(with!(|w, p, s| {
        let ids: Vec<String> = s.more.bin.iter().map(|e| e.id.clone()).collect();
        ask_bin_delete(&w, ids);
    }));
    win.on_bin_select_start(with!(|w, p, s, i: i32| {
        let id = usize::try_from(i)
            .ok()
            .and_then(|i| s.more.bin.get(i))
            .map(|e| e.id.clone());
        match id {
            Some(id) => s.more.bin_sel.start(&id),
            // ⋮ › Select: selecting, nothing chosen yet
            None => {
                s.more.bin_sel.all();
                s.more.bin_sel.none();
            }
        }
        bin_marks(&w, &s);
    }));
    win.on_bin_toggled(with!(|w, p, s, i: i32| {
        let id = usize::try_from(i)
            .ok()
            .and_then(|i| s.more.bin.get(i))
            .map(|e| e.id.clone());
        if let Some(id) = id {
            s.more.bin_sel.toggle(&id);
        }
        bin_marks(&w, &s);
    }));
    win.on_bin_select_all(with!(|w, p, s| {
        s.more.bin_sel.all();
        bin_marks(&w, &s);
    }));
    win.on_bin_select_none(with!(|w, p, s| {
        s.more.bin_sel.none();
        bin_marks(&w, &s);
    }));
    win.on_bin_select_close(with!(|w, p, s| {
        s.more.bin_sel.end();
        bin_marks(&w, &s);
    }));
    win.on_bin_restore_chosen(with!(|w, p, s| {
        let ids = bin_chosen(&s);
        // more than one asks first (Declan, 28 Dec: "Bring back 214 contacts?")
        if ids.len() < 2 {
            crate::bulk::bin_job(&w, p, &mut s, ids, true);
            return;
        }
        let kinds: Vec<&str> = s
            .more
            .bin
            .iter()
            .filter(|e| ids.contains(&e.id))
            .map(|e| e.kind.as_str())
            .collect();
        let title = talk_logic::pages::restore_sure(&kinds);
        crate::open_confirm(
            &w,
            &title,
            &tw("talk_restore_sure_body"),
            &tw("talk_restore_sure_yes"),
            plenty_ui::words::word("cancel"),
            false,
            move |sure| {
                if sure {
                    with_app(|w, p, s| crate::bulk::bin_job(w, p, s, ids, true));
                }
            },
        );
    }));
    win.on_bin_delete_chosen(with!(|w, p, s| {
        ask_bin_delete(&w, bin_chosen(&s));
    }));
    win.on_bin_use_toggled(with!(|w, p, s, on: bool| {
        let f = s.f;
        if talk_logic::pages::toggled(f, &mut s.k, "talk_use_bin", on) {
            crate::save(p, &mut s);
        }
        show_bin(&w, p, &mut s);
    }));
    win.on_bin_export(with!(|w, p, s| {
        let items: Vec<serde_json::Value> = s
            .more
            .bin
            .iter()
            .map(|e| {
                serde_json::json!({
                    "kind": e.kind, "title": e.title, "deleted": e.deleted_at, "data": e.data
                })
            })
            .collect();
        let text = serde_json::to_string_pretty(&items).unwrap_or_default();
        if !p.share_file("recycle-bin.json", "application/json", text.as_bytes()) {
            w.set_message(tw("talk_not_saved").into());
        }
    }));
}
