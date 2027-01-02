//! Talk's menus (0.24.0): every ⋮ and hold opens Plenty Core's one centred menu (Standard 4.7.0 §6.6), titled with
//! the person or thing it's for, with plain rows and deletes in red. Each row carries an act string; the list acts
//! (`call:`, `text:`, `block:`, `scam:`…) are `lists::act`'s, and the few that belong to a page are here.

use std::cell::RefCell;

use slint::{ComponentHandle, Model, SharedString};
use talk_logic::rows::PhoneContact;
use talk_logic::w;

use crate::{screen, AppPhone, MenuItem, TalkWindow, Ui};

/// One row of a menu: its words, what it does, and whether it deletes (red).
pub(crate) struct MenuChoice {
    title: String,
    line: String,
    act: String,
    danger: bool,
}

impl MenuChoice {
    /// A row.
    pub(crate) fn new(title: &str, act: &str, danger: bool) -> MenuChoice {
        MenuChoice {
            title: title.to_string(),
            line: String::new(),
            act: act.to_string(),
            danger,
        }
    }
    /// A row with a line under it.
    pub(crate) fn with_line(title: &str, line: &str, act: &str) -> MenuChoice {
        MenuChoice {
            line: line.to_string(),
            ..MenuChoice::new(title, act, false)
        }
    }
}

thread_local! {
    /// What the contact page's Call, Text and Email do (`call:<number>`, `text:<number>`, `email:<address>`).
    static PERSON_ACTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// What the conversation's ⋮ rows do, in order.
    static CONV_ACTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Opens the one centred menu with these rows; the row picked is carried out (nothing on Cancel) once the menu has
/// finished answering: a row that opens another menu (Their look's colours, SIM for texts) would otherwise set Core's
/// menu callback while it's running, which Slint stops with an abort. Held rows' menus do the same.
pub(crate) fn menu(win: &TalkWindow, title: &str, rows: Vec<MenuChoice>) {
    let items: Vec<MenuItem> = rows
        .iter()
        .map(|r| MenuItem {
            title: r.title.clone().into(),
            line: r.line.clone().into(),
            ticked: false,
            danger: r.danger,
        })
        .collect();
    let acts: Vec<String> = rows.into_iter().map(|r| r.act).collect();
    crate::open_centred(win, title, items, move |picked| {
        let Some(act) = picked.and_then(|i| acts.get(i).cloned()) else {
            return;
        };
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            crate::more::with_app(|w, p, s| run(w, p, s, &act));
        });
    });
}

/// Carries out a menu row's act: the page's own, else a list act.
pub(crate) fn run(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, what: &str) {
    let (verb, arg) = what.split_once(':').unwrap_or((what, ""));
    if crate::my_card::act(win, phone, u, verb)
        || crate::storage::import_act(win, phone, u, verb, arg)
        || crate::call_later::act(win, phone, u, verb, arg)
        || crate::card_scan::act(win, phone, u, verb)
        || crate::widget_look::act(win, phone, u, verb)
    {
        return;
    }
    match verb {
        "email" => phone.open_link(&format!("mailto:{arg}")),
        "pin_person" | "unpin_person" => set_pinned(win, phone, u, arg, verb == "pin_person"),
        "block_all" => {
            let numbers: Vec<&str> = arg.split(',').filter(|n| !n.is_empty()).collect();
            say(win, &w(crate::block_key(phone, &numbers)));
        }
        "contact_history" => {
            crate::lists::open(win, phone, u, talk_logic::contact_history::KIND, arg);
        }
        // Ring their phone and Ask if they're OK (TALK-03)
        "hm_ring" => crate::household::start(win, phone, u, talk_logic::ring::Kind::Ring, arg),
        "hm_ask" => crate::household::start(win, phone, u, talk_logic::ring::Kind::OkAsk, arg),
        "delete_contact" => {
            if let Some(i) = u.person {
                crate::more::delete_contact(win, phone, u, i);
            }
        }
        "text_sim" => text_sim_menu(win, phone, u, arg),
        "text_sim_set" => {
            let (numbers, id) = arg.split_once(':').unwrap_or((arg, ""));
            let numbers: Vec<String> = numbers.split(',').map(str::to_string).collect();
            let chosen = Some(id).filter(|s| !s.is_empty());
            talk_logic::texting::set_text_sim(&mut u.k, &numbers, chosen);
            crate::save(phone, u);
            let name = phone
                .sims()
                .into_iter()
                .find(|(s, _)| s == id)
                .map_or_else(|| w("talk_sim_phone_choice"), |(_, n)| n);
            say(win, &talk_logic::fill("talk_text_sim_set", &[&name]));
            if win.get_screen() == screen::CONVERSATION {
                set_conversation_more(win, phone, u);
            }
        }
        "conv_search" => {
            win.set_conv_search(SharedString::new());
            win.set_conv_searching(true);
            // the keyboard up in the search box once it's drawn
            let weak = win.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(150), move || {
                if let Some(w) = weak.upgrade() {
                    w.set_conv_search_focus(w.get_conv_search_focus() + 1);
                }
            });
        }
        "archive" | "unarchive" => {
            crate::lists::act(win, phone, u, what);
            say(
                win,
                &w(if verb == "archive" {
                    "talk_archived_done"
                } else {
                    "talk_unarchived_done"
                }),
            );
            if verb == "archive" && win.get_screen() == screen::CONVERSATION {
                crate::show_tab(win, phone, u);
                win.set_screen(screen::TABS);
            }
        }
        "pin_conv" | "unpin_conv" => {
            crate::lists::act(win, phone, u, what);
            u.forget_built();
            say(
                win,
                &w(if verb == "pin_conv" {
                    "talk_pinned_done"
                } else {
                    "talk_unpinned_done"
                }),
            );
        }
        "mute" => {
            crate::lists::act(win, phone, u, what);
            say(win, &w("talk_unmuted_done"));
        }
        // a conversation row's hold: read or unread, here and in Android's store
        "conv_read" | "conv_unread" => {
            if let Ok(t) = arg.parse::<i64>() {
                let read = verb == "conv_read";
                let numbers = u
                    .convs
                    .iter()
                    .find(|c| c.thread == t)
                    .map(|c| c.numbers.clone())
                    .unwrap_or_default();
                if read {
                    for n in &numbers {
                        phone.conversation_read(n);
                    }
                } else {
                    phone.conversation_unread(t);
                }
                for c in u.convs.iter_mut().filter(|c| c.thread == t) {
                    c.read = read;
                    c.unread = if read { 0 } else { c.unread.max(1) };
                }
                u.forget_built();
            }
        }
        // a contact row's hold: Share (the share menu, 0.24.9) and Delete are the contact page's, for that person
        "share_qr_of" | "delete_contact_of" => {
            if let Ok(i) = arg.parse::<usize>() {
                u.person = Some(i);
                if verb == "share_qr_of" {
                    crate::people::share(win, u);
                } else {
                    crate::more::delete_contact(win, phone, u, i);
                }
            }
        }
        "photos" => crate::more::attach_photo(phone),
        "camera" => crate::more::attach_camera(win, phone),
        "record" => crate::record::start(win, phone),
        "files" => crate::more::attach_file(phone),
        "contact_card" => {
            crate::lists::open(win, phone, u, talk_logic::lists::kind::CARD_PICK, "");
        }
        // a group's name on this phone (T23, 0.25.1)
        "name_group" => {
            if let Some(c) = u.thread.as_ref() {
                let key = talk_logic::texting::draft_key(c.thread, &c.numbers);
                name_group(win, u, &key);
            }
        }
        "send_later" => crate::people::schedule_draft(win, phone, u),
        // a quick reply from More: into the box, as its chip does
        "reply" => {
            let i: usize = arg.parse().unwrap_or(usize::MAX);
            if let Some(q) = win.get_quick_replies().iter().nth(i) {
                win.set_draft(q);
            }
        }
        _ => crate::lists::act(win, phone, u, what),
    }
    // a hold on a tab's row: the tab drawn again with what changed
    if win.get_screen() == screen::TABS {
        u.forget_built();
        crate::show_tab(win, phone, u);
    }
}

/// The box for a group's name on this phone (T23), from a conversation's ⋮ or Settings › Texts › Group names.
pub(crate) fn name_group(win: &TalkWindow, u: &mut Ui, key: &str) {
    let now = talk_logic::texting::group_name(&u.k, key);
    u.more.text_for = Some(format!("group_name:{key}"));
    win.set_note_title(w("talk_name_group").into());
    win.set_note_hint(w("talk_group_name_hint").into());
    win.set_note_text(now.into());
    win.set_dialog(3);
}

/// Opens a held row's menu (Plenty Core's `open_hold`, titled with the row's name).
fn hold(win: &TalkWindow, title: &str, rows: Vec<MenuChoice>) {
    let items: Vec<MenuItem> = rows
        .iter()
        .map(|r| MenuItem {
            title: r.title.clone().into(),
            line: r.line.clone().into(),
            ticked: false,
            danger: r.danger,
        })
        .collect();
    let acts: Vec<String> = rows.into_iter().map(|r| r.act).collect();
    crate::open_hold(win, title, items, move |picked| {
        let Some(act) = picked.and_then(|i| acts.get(i).cloned()) else {
            return;
        };
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            crate::more::with_app(|w, p, s| run(w, p, s, &act));
        });
    });
}

/// Holding a call row: Call, Text, Copy number, Add to contacts (someone unknown), Block or Unblock, Delete.
pub(crate) fn call_row(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, at: usize, title: &str) {
    let Some(n) = u
        .lines
        .get(at)
        .and_then(|g| g.first())
        .map(|c| c.number.clone())
    else {
        return;
    };
    let mut rows = Vec::new();
    if !talk::numbers::hidden(&n) {
        if u.f.calls() {
            rows.push(MenuChoice::new(
                &w("talk_call"),
                &format!("call:{n}"),
                false,
            ));
        }
        // TALK-05: no Text for an international or flagged number (a hidden one has none already)
        let cc = phone.country_code();
        let v = talk_logic::answers::scam_verdict(&u.k, &cc, &n, u.contact_for(&n).is_some());
        if u.f.texting() && talk_logic::answers::can_text_back(&n, &cc, &v) {
            rows.push(MenuChoice::new(
                &w("talk_text"),
                &format!("text_back:{n}"),
                false,
            ));
        }
        rows.push(MenuChoice::new(
            &w("talk_copy_number_long"),
            &format!("copy:{n}"),
            false,
        ));
        if u.contact_for(&n).is_none() {
            rows.push(MenuChoice::new(
                &w("talk_add_to_contacts"),
                &format!("add_contact:{n}"),
                false,
            ));
        }
        let blocked = phone
            .blocked()
            .unwrap_or_default()
            .iter()
            .any(|b| talk::numbers::same(b, &n));
        rows.push(if blocked {
            MenuChoice::new(&w("talk_unblock"), &format!("unblock:{n}"), false)
        } else {
            MenuChoice::new(&w("talk_block"), &format!("block:{n}"), false)
        });
        // Call back later (T9, 0.25.6)
        rows.extend(crate::call_later::row(u, &n));
    }
    rows.push(MenuChoice::new(
        &w("talk_delete"),
        &format!("delete_calls:{at}"),
        true,
    ));
    hold(win, title, rows);
}

/// Holding a conversation row: Pin, Mark as read or unread, Mute, Archive, Delete.
pub(crate) fn conversation_row(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    at: usize,
    title: &str,
) {
    let Some(c) = u.convs.get(at) else {
        return;
    };
    let t = c.thread;
    if t <= 0 {
        return;
    }
    let pinned = talk_logic::pages::pinned_conversations(&u.k).contains(&t);
    let muted =
        talk::extras::muted(&crate::lists::extras(u, "muted"), phone.now()).contains_key(&t);
    let rows = vec![
        if pinned {
            MenuChoice::new(&w("talk_unpin"), &format!("unpin_conv:{t}"), false)
        } else {
            MenuChoice::new(&w("talk_pin"), &format!("pin_conv:{t}"), false)
        },
        if c.read {
            MenuChoice::new(&w("talk_mark_unread"), &format!("conv_unread:{t}"), false)
        } else {
            MenuChoice::new(&w("talk_mark_read"), &format!("conv_read:{t}"), false)
        },
        if muted {
            MenuChoice::new(&w("talk_unmute"), &format!("mute:{t}:0"), false)
        } else {
            MenuChoice::new(&w("talk_mute"), &format!("mute_ask:{t}"), false)
        },
        MenuChoice::new(&w("talk_archive"), &format!("archive:{t}"), false),
        MenuChoice::new(&w("talk_delete"), &format!("delete_conv:{t}"), true),
    ];
    hold(win, title, rows);
}

/// Holding a contact row: Call, Text, Pin or Unpin, Share, Delete.
pub(crate) fn contact_row(win: &TalkWindow, u: &Ui, i: usize) {
    let Some(c) = u.contacts.get(i) else {
        return;
    };
    let mut rows = Vec::new();
    if let Some(n) = first_number(c) {
        if u.f.calls() {
            rows.push(MenuChoice::new(
                &w("talk_call"),
                &format!("call:{n}"),
                false,
            ));
        }
        if u.f.texting() {
            rows.push(MenuChoice::new(
                &w("talk_text"),
                &format!("text:{n}"),
                false,
            ));
        }
    }
    if !c.raw.is_empty() {
        rows.push(if c.contact.starred {
            MenuChoice::new(
                &w("talk_unpin"),
                &format!("unpin_person:{}", c.lookup),
                false,
            )
        } else {
            MenuChoice::new(&w("talk_pin"), &format!("pin_person:{}", c.lookup), false)
        });
    }
    rows.push(MenuChoice::new(
        &w("talk_share"),
        &format!("share_qr_of:{i}"),
        false,
    ));
    rows.push(MenuChoice::new(
        &w("talk_delete"),
        &format!("delete_contact_of:{i}"),
        true,
    ));
    // titled with the whole name: the list shows two Alexes apart by it
    hold(
        win,
        &c.contact.display(u.k.on("start_name_with_surname")),
        rows,
    );
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Pins or unpins someone (Android's starred flag, so the pin follows them to every phone and all four apps:
/// decision 1), there and then, with the contacts read again in the background.
fn set_pinned(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, lookup: &str, on: bool) {
    let Some(c) = u.contacts.iter().find(|c| c.lookup == lookup).cloned() else {
        return;
    };
    if !phone.batch(
        talk_logic::rows::CONTACTS_AUTHORITY,
        &talk_logic::rows::star_ops(&c.raw, on),
    ) {
        say(win, &w("talk_not_saved"));
        return;
    }
    for pc in u.contacts.iter_mut().filter(|pc| pc.lookup == lookup) {
        pc.contact.starred = on;
    }
    u.forget_built();
    say(
        win,
        &w(if on {
            "talk_pinned_done"
        } else {
            "talk_unpinned_done"
        }),
    );
    match win.get_screen() {
        screen::TABS => crate::show_tab(win, phone, u),
        screen::CONTACT => {
            if let Some(i) = u.contacts.iter().position(|c| c.lookup == lookup) {
                crate::open_person(win, phone, u, i);
            }
        }
        _ => {}
    }
    crate::load_later(phone, u);
}

/// The first number of a contact.
fn first_number(c: &PhoneContact) -> Option<String> {
    c.contact.phones.first().map(|p| p.value.clone())
}

/// Holding a pinned person (TH-02): Call, Text, Copy number, Open contact, Unpin.
pub(crate) fn pinned(win: &TalkWindow, u: &Ui, at: usize) {
    let Some(c) = u.contacts.get(at) else {
        return;
    };
    let mut rows = Vec::new();
    if let Some(n) = first_number(c) {
        if u.f.calls() {
            rows.push(MenuChoice::new(
                &w("talk_call"),
                &format!("call:{n}"),
                false,
            ));
        }
        if u.f.texting() {
            rows.push(MenuChoice::new(
                &w("talk_text"),
                &format!("text:{n}"),
                false,
            ));
        }
        rows.push(MenuChoice::new(
            &w("talk_copy_number_long"),
            &format!("copy:{n}"),
            false,
        ));
    }
    rows.push(MenuChoice::new(
        &w("talk_open_contact_long"),
        &format!("contact:{}", c.lookup),
        false,
    ));
    rows.push(MenuChoice::new(
        &w("talk_unpin"),
        &format!("unpin_person:{}", c.lookup),
        false,
    ));
    menu(win, &crate::short_name(u, c), rows);
}

/// Every quick reply in a menu, from More at the end of the chips (0.24.8).
pub(crate) fn all_replies(win: &TalkWindow) {
    let rows = win
        .get_quick_replies()
        .iter()
        .enumerate()
        .map(|(i, q)| MenuChoice::new(&q, &format!("reply:{i}"), false))
        .collect();
    menu(win, &w("talk_quick_replies"), rows);
}

/// A conversation's ⋮ (TD-06), the top bar's own (Plenty Core 0.34.1 opens it as the one centred menu): set again
/// whenever the conversation is shown, so Mute, Pin and Archive say what they'll do now.
pub(crate) fn set_conversation_more(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    let rows = conversation(phone, u);
    win.set_conv_more(crate::model(
        rows.iter()
            .map(|r| MenuItem {
                title: r.title.clone().into(),
                line: r.line.clone().into(),
                ticked: false,
                danger: r.danger,
            })
            .collect(),
    ));
    CONV_ACTS.with(|a| *a.borrow_mut() = rows.into_iter().map(|r| r.act).collect());
}

/// The conversation's ⋮ row picked (the top bar's `more:<i>`).
pub(crate) fn conversation_picked(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) {
    let act = id
        .strip_prefix("more:")
        .and_then(|i| i.parse::<usize>().ok())
        .and_then(|i| CONV_ACTS.with(|a| a.borrow().get(i).cloned()));
    if let Some(act) = act {
        run(win, phone, u, &act);
        if win.get_screen() == screen::CONVERSATION {
            set_conversation_more(win, phone, u);
        }
    }
}

/// SIM for texts' choices (C-T2): the phone's choice, then each SIM, the one in use ticked.
fn text_sim_menu(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, numbers: &str) {
    let one = numbers.split(',').next().unwrap_or_default();
    let now = talk_logic::texting::text_sim(&u.k, one).unwrap_or_default();
    let tick = |on: bool, words: String| if on { format!("✓ {words}") } else { words };
    let first = MenuChoice::new(
        &tick(now.is_empty(), w("talk_sim_phone_choice")),
        &format!("text_sim_set:{numbers}:"),
        false,
    );
    let mut rows = vec![first];
    for (id, name) in phone.sims() {
        rows.push(MenuChoice::new(
            &tick(id == now, name),
            &format!("text_sim_set:{numbers}:{id}"),
            false,
        ));
    }
    menu(win, &w("talk_text_sim"), rows);
}

/// A conversation's ⋮ rows (TD-06): Mute, Pin, Archive, Search in conversation, Scheduled texts, Block, This is a
/// scam, Delete conversation.
fn conversation(phone: &dyn AppPhone, u: &Ui) -> Vec<MenuChoice> {
    let Some(c) = u.thread.clone() else {
        return Vec::new();
    };
    let t = c.thread;
    let mut rows = Vec::new();
    if t > 0 {
        let muted =
            talk::extras::muted(&crate::lists::extras(u, "muted"), phone.now()).contains_key(&t);
        rows.push(if muted {
            MenuChoice::new(&w("talk_unmute"), &format!("mute:{t}:0"), false)
        } else {
            MenuChoice::new(&w("talk_mute"), &format!("mute_ask:{t}"), false)
        });
        let pinned = talk_logic::pages::pinned_conversations(&u.k).contains(&t);
        rows.push(if pinned {
            MenuChoice::new(&w("talk_unpin"), &format!("unpin_conv:{t}"), false)
        } else {
            MenuChoice::new(&w("talk_pin"), &format!("pin_conv:{t}"), false)
        });
        let archived = crate::lists::is_archived(u, t);
        rows.push(if archived {
            MenuChoice::new(&w("talk_unarchive"), &format!("unarchive:{t}"), false)
        } else {
            MenuChoice::new(&w("talk_archive"), &format!("archive:{t}"), false)
        });
    }
    // Simple mode keeps the less-used extras in Settings › Texts only (0.25.3)
    let simple = talk_logic::pages::simple(&u.k);
    if c.numbers.len() > 1 && !simple {
        rows.push(MenuChoice::new(&w("talk_name_group"), "name_group", false));
    }
    rows.push(MenuChoice::new(
        &w("talk_search_in_conversation"),
        "conv_search",
        false,
    ));
    // its photos, links and files (T2)
    if t > 0 {
        rows.push(MenuChoice::new(
            &w("talk_media"),
            &format!("media:{t}"),
            false,
        ));
    }
    // SIM for texts (C-T2), on a phone with more than one
    let sims = phone.sims();
    if sims.len() > 1 && !simple {
        if let Some(first) = c.numbers.first() {
            let now = talk_logic::texting::text_sim(&u.k, first);
            let name = now
                .and_then(|id| sims.iter().find(|(s, _)| *s == id))
                .map_or_else(|| w("talk_sim_phone_choice"), |(_, n)| n.clone());
            let title = format!("{} · {name}", w("talk_text_sim"));
            let act = format!("text_sim:{}", c.numbers.join(","));
            rows.push(MenuChoice::new(&title, &act, false));
        }
    }
    if t > 0 && !simple {
        rows.push(MenuChoice::new(
            &w("talk_scheduled"),
            &format!("scheduled:{t}"),
            false,
        ));
    }
    if let [n] = c.numbers.as_slice() {
        let blocked = phone
            .blocked()
            .unwrap_or_default()
            .iter()
            .any(|b| talk::numbers::same(b, n));
        rows.push(if blocked {
            MenuChoice::new(&w("talk_unblock"), &format!("unblock:{n}"), false)
        } else {
            MenuChoice::new(&w("talk_block"), &format!("block:{n}"), false)
        });
        let d = talk::numbers::digits(n);
        let reported = !d.is_empty() && u.k.scam_own().reported.contains(&d);
        rows.push(if reported {
            MenuChoice::new(&w("talk_not_a_scam"), &format!("not_scam:{n}"), false)
        } else {
            MenuChoice::new(&w("talk_is_a_scam"), &format!("scam:{n}"), false)
        });
    }
    if t > 0 {
        rows.push(MenuChoice::new(
            &w("talk_delete_conversation_short"),
            &format!("delete_conv:{t}"),
            true,
        ));
    }
    rows
}

/// A contact's ⋮ (TD 7): Pin or Unpin, Block, Delete. Share (with the QR code in it) is on the card (0.24.9).
pub(crate) fn person(win: &TalkWindow, u: &Ui) {
    let Some(c) = u.person.and_then(|i| u.contacts.get(i)) else {
        return;
    };
    let mut rows = Vec::new();
    if !c.raw.is_empty() {
        rows.push(if c.contact.starred {
            MenuChoice::new(
                &w("talk_unpin"),
                &format!("unpin_person:{}", c.lookup),
                false,
            )
        } else {
            MenuChoice::new(&w("talk_pin"), &format!("pin_person:{}", c.lookup), false)
        });
    }
    if !c.contact.phones.is_empty() {
        let numbers: Vec<String> = c.contact.phones.iter().map(|p| p.value.clone()).collect();
        rows.push(MenuChoice::new(
            &w("talk_block"),
            &format!("block_all:{}", numbers.join(",")),
            false,
        ));
    }
    // a household person (TALK-03): Ring their phone, once they've let you, and Ask if they're OK
    let whole = c.contact.display(false);
    rows.extend(crate::household::menu_rows(u, &whole, &c.contact.given));
    // a card link for someone without Plenty (K16, 0.25.6): once the server makes them, for a contact it keeps
    if !c.raw.is_empty()
        && talk_logic::my_card::server_said(&u.k, talk_logic::my_card::SERVER_LINKS)
    {
        rows.push(MenuChoice::new(&w("talk_card_link"), "card_link", false));
    }
    // its earlier versions (0.25.4)
    rows.push(MenuChoice::new(
        &w("plenty_core_history_title"),
        &format!("contact_history:{}", c.lookup),
        false,
    ));
    rows.push(MenuChoice::new(&w("talk_delete"), "delete_contact", true));
    menu(win, &win.get_person_title(), rows);
}

/// The contact page's actions are set: what each does.
pub(crate) fn set_person_acts(acts: Vec<String>) {
    PERSON_ACTS.with(|a| *a.borrow_mut() = acts);
}

/// The contact page's Call, Text or Email (`what`: "call", "text", "email").
pub(crate) fn person_act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, what: &str) {
    let start = format!("{what}:");
    let act = PERSON_ACTS.with(|a| a.borrow().iter().find(|x| x.starts_with(&start)).cloned());
    if let Some(a) = act {
        run(win, phone, u, &a);
    }
}

/// The + in a conversation (DB-06): Photos, Camera, Files.
pub(crate) fn attach(win: &TalkWindow) {
    menu(
        win,
        &w("talk_add_to_message"),
        vec![
            MenuChoice::new(&w("talk_photos"), "photos", false),
            MenuChoice::new(&w("talk_camera"), "camera", false),
            MenuChoice::new(&w("talk_files"), "files", false),
            MenuChoice::new(&w("talk_contact_card"), "contact_card", false),
            // a voice message (C-T1), up to 2 minutes
            MenuChoice::new(&w("talk_voice_record"), "record", false),
            // the clock's (0.24.8, the look audit: the message bar keeps only +, the box and Send)
            MenuChoice::new(&w("talk_send_later"), "send_later", false),
        ],
    );
}
