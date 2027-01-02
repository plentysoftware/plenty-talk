//! Choosing several rows at once in the Calls, Messages and Contacts tabs (0.24.6, Declan 24 Dec; Fossify's way, on
//! Plenty Core 0.34.6's `Selection`, `SelectBar` and `PeopleRow`'s tick): a hold starts with that row, a tap adds
//! or takes one away, Back or the bar's ✕ ends it. The bar shows how many, Select all or Select none, and the
//! actions every row chosen can take ([`talk_logic::select::actions`]); with one row chosen its own menu is there
//! too. Rows are kept by their own key (a call line's first call, a conversation's thread, a contact's lookup), so a
//! list read again or searched keeps what was chosen.

use slint::{Image, SharedString};
use talk_logic::select::{actions, asks_first, Facts, List};
use talk_logic::{fill, w};

use crate::{model, screen, AppPhone, MenuItem, TalkWindow, TopAction, Ui};

/// The tabs, as the window numbers them.
const CALLS: i32 = 0;
const MESSAGES: i32 = 1;
const CONTACTS: i32 = 2;

fn list_of(tab: i32) -> List {
    match tab {
        CALLS => List::Calls,
        MESSAGES => List::Messages,
        _ => List::Contacts,
    }
}

/// The rows the tab shows now (its search and chip), as places in the app's lists.
fn shown(u: &Ui, win: &TalkWindow, tab: i32) -> Vec<usize> {
    match tab {
        CALLS => crate::call_indexes(u, win),
        MESSAGES => crate::conv_indexes(u, win),
        _ => crate::contact_indexes(u, win),
    }
}

/// A row's key, from its place in the app's list.
fn key_at(u: &Ui, tab: i32, at: usize) -> Option<String> {
    match tab {
        CALLS => u
            .lines
            .get(at)
            .and_then(|g| g.first())
            .map(|c| c.id.clone()),
        MESSAGES => u.convs.get(at).map(|c| c.thread.to_string()),
        _ => u.contacts.get(at).map(|c| c.lookup.clone()),
    }
}

/// Whether a row (by its place in the app's list) is chosen now.
pub(crate) fn is_chosen(u: &Ui, tab: i32, at: usize) -> bool {
    u.sel.active() && u.sel_tab == tab && key_at(u, tab, at).is_some_and(|k| u.sel.has(&k))
}

/// The chosen rows among those shown, as places in the app's list.
fn chosen(u: &Ui, win: &TalkWindow) -> Vec<usize> {
    shown(u, win, u.sel_tab)
        .into_iter()
        .filter(|at| is_chosen(u, u.sel_tab, *at))
        .collect()
}

/// A hold on row `i` of the tab shown: choosing starts with it (or, already on, it's added or taken away).
pub(crate) fn held(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, tab: i32, i: usize) {
    let Some(key) = shown(u, win, tab).get(i).and_then(|at| key_at(u, tab, *at)) else {
        return;
    };
    if u.sel_tab != tab {
        u.sel.end();
        u.sel_tab = tab;
    }
    u.sel.start(&key);
    if chosen(u, win).is_empty() {
        u.sel.end();
    }
    redraw(win, phone, u);
}

/// A tap on row `i` while choosing: added or taken away (the last one taken away ends it). False when not
/// choosing, so the tap opens the row as ever.
pub(crate) fn tapped(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    tab: i32,
    i: usize,
) -> bool {
    if !u.sel.active() || u.sel_tab != tab {
        return false;
    }
    if let Some(key) = shown(u, win, tab).get(i).and_then(|at| key_at(u, tab, *at)) {
        u.sel.toggle(&key);
    }
    if chosen(u, win).is_empty() {
        u.sel.end();
    }
    redraw(win, phone, u);
    true
}

/// Select all (every row the tab shows), or Select none.
pub(crate) fn all(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, on: bool) {
    if on {
        u.sel.all();
    } else {
        u.sel.none();
    }
    redraw(win, phone, u);
}

/// Back, the bar's ✕, or a tab changed: choosing ends.
pub(crate) fn close(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    if !u.sel.active() {
        win.set_selecting(false);
        return;
    }
    u.sel.end();
    redraw(win, phone, u);
}

/// What's true of every row chosen (which way round Pin, Mark as read and Mute go; whether Block can).
fn facts(phone: &dyn AppPhone, u: &Ui, rows: &[usize]) -> Facts {
    match u.sel_tab {
        CALLS => Facts {
            can_block: rows.iter().all(|at| {
                u.lines.get(*at).and_then(|g| g.first()).is_some_and(|c| {
                    !talk::numbers::hidden(&c.number) && !c.number.trim().is_empty()
                })
            }),
            ..Facts::default()
        },
        MESSAGES => {
            let pinned = talk_logic::pages::pinned_conversations(&u.k);
            let muted = talk::extras::muted(&crate::lists::extras(u, "muted"), phone.now());
            let convs: Vec<&talk_logic::rows::Conversation> =
                rows.iter().filter_map(|at| u.convs.get(*at)).collect();
            Facts {
                all_pinned: convs.iter().all(|c| pinned.contains(&c.thread)),
                all_read: convs.iter().all(|c| c.read),
                all_muted: convs.iter().all(|c| muted.contains_key(&c.thread)),
                archived: false,
                can_block: convs.iter().all(|c| !c.numbers.is_empty()),
                ..Facts::default()
            }
        }
        _ => {
            let people: Vec<&talk_logic::rows::PhoneContact> =
                rows.iter().filter_map(|at| u.contacts.get(*at)).collect();
            Facts {
                all_pinned: people.iter().all(|c| c.contact.starred),
                can_block: people.iter().all(|c| !c.contact.phones.is_empty()),
                moves: crate::storage::move_for(phone, u, rows),
                some_on_phone: crate::storage::on_phone(phone, u)
                    .iter()
                    .any(|at| !rows.contains(at)),
                ..Facts::default()
            }
        }
    }
}

/// An action's icon (Plenty Core's).
fn icon(id: &str) -> Image {
    crate::icon(match id {
        "sel_delete" => "bin",
        "sel_archive" | "sel_unarchive" => "archive",
        "sel_read" | "sel_unread" => "check",
        "sel_pin" | "sel_unpin" => "pin",
        "sel_mute" | "sel_unmute" => "mute",
        "sel_block" => "block",
        "sel_share" => "share",
        "sel_move_connect" | "sel_move_phone" => "sync",
        _ => "more",
    })
}

/// The bar and the rows' ticks, drawn again for what's chosen now.
fn redraw(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    draw_bar(win, phone, u);
    u.forget_built();
    if win.get_screen() == screen::TABS {
        crate::show_tab(win, phone, u);
    }
}

/// The select bar: shown while choosing on the tab in front, with how many, Select all or none, and the actions.
pub(crate) fn draw_bar(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) {
    let on = u.sel.active() && u.sel_tab == win.get_tab_kind();
    win.set_selecting(on);
    if !on {
        return;
    }
    let total = shown(u, win, u.sel_tab).len();
    let rows = chosen(u, win);
    let n = talk_logic::bulk::count(rows.len());
    win.set_select_count(fill("talk_selected_count", &[&n]).into());
    win.set_select_all_chosen(total > 0 && rows.len() == total);
    let (icons, more) = split(u, phone, &rows);
    win.set_select_actions(model(icons));
    win.set_select_more(model(
        more.iter()
            .map(|(_, label)| MenuItem {
                title: label.into(),
                ..MenuItem::default()
            })
            .collect(),
    ));
}

/// The ids shown as icons on the select bar: at most two, so the count and Select all always fit on a phone (a bar
/// with six icons ran over its own words on the Pixel 3a, 25 Dec): the list's main one and Delete.
const ICONS: [&str; 5] = [
    "sel_block",
    "sel_archive",
    "sel_unarchive",
    "sel_share",
    "sel_delete",
];

/// The bar's actions for these rows: the icons, and the rest (id, words) behind the ⋮, in the list's order; one row
/// chosen adds its own menu (Call, Text, Copy number…) last.
fn split(u: &Ui, phone: &dyn AppPhone, rows: &[usize]) -> (Vec<TopAction>, Vec<(String, String)>) {
    let all = actions(list_of(u.sel_tab), rows.len(), facts(phone, u, rows));
    let calls = u.sel_tab == CALLS;
    let mut icons = Vec::new();
    let mut more = Vec::new();
    for a in all {
        // Block is the main one only on Calls; on Messages and Contacts it goes behind the ⋮
        let main = ICONS.contains(&a.id) && (a.id != "sel_block" || calls);
        if main {
            icons.push(TopAction {
                id: a.id.into(),
                icon: icon(a.id),
                label: w(a.words).into(),
                kind: crate::BarKind::Own,
                ..TopAction::default()
            });
        } else {
            more.push((a.id.to_string(), w(a.words).to_string()));
        }
    }
    if rows.len() == 1 {
        more.push((
            "sel_row_menu".to_string(),
            w("talk_sel_this_one").to_string(),
        ));
    }
    (icons, more)
}

/// An action from the select bar; `sure`: the person already said yes to deleting several.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str, sure: bool) {
    let rows = chosen(u, win);
    if rows.is_empty() {
        close(win, phone, u);
        return;
    }
    let tab = u.sel_tab;
    // a row of the ⋮: "more:<i>"
    let picked;
    let id = match id
        .strip_prefix("more:")
        .and_then(|i| i.parse::<usize>().ok())
    {
        Some(i) => {
            picked = split(u, phone, &rows)
                .1
                .get(i)
                .map(|(id, _)| id.clone())
                .unwrap_or_default();
            picked.as_str()
        }
        None => id,
    };
    if id.is_empty() {
        return;
    }
    if id == "sel_row_menu" {
        let at = rows.first().copied().unwrap_or(0);
        let title = title_of(u, tab, at);
        u.sel.end();
        redraw(win, phone, u);
        match tab {
            CALLS => crate::menus::call_row(win, phone, u, at, &title),
            MESSAGES => crate::menus::conversation_row(win, phone, u, at, &title),
            _ => crate::menus::contact_row(win, u, at),
        }
        return;
    }
    let found = actions(list_of(tab), rows.len(), facts(phone, u, &rows))
        .into_iter()
        .find(|a| a.id == id);
    if let Some(a) = found.filter(|a| asks_first(a, rows.len()) && !sure) {
        let n = talk_logic::bulk::count(rows.len());
        let body = w(if u.k.on("use_recycle_bin") {
            "talk_delete_several_bin"
        } else {
            "talk_delete_several_body"
        });
        crate::more::ask_confirm(
            win,
            format!("select:{}", a.id),
            &fill("talk_delete_several", &[&n]),
            &body,
            &w("talk_delete"),
        );
        return;
    }
    let said = match (tab, id) {
        // delete_lines says how many went
        (CALLS, "sel_delete") => {
            crate::lists::delete_lines(win, phone, u, &rows);
            None
        }
        // thousands at once (0.24.8, Declan: Talk closed deleting 2,500 contacts): off the screen's thread, in batches,
        // saying how far it's got; the list is read again and the count said when it's done
        (MESSAGES, "sel_delete") => {
            let threads: Vec<i64> = rows
                .iter()
                .filter_map(|at| u.convs.get(*at))
                .map(|c| c.thread)
                .collect();
            crate::bulk::delete_conversations(win, phone, u, threads);
            None
        }
        (CONTACTS, "sel_delete") => {
            crate::bulk::delete_contacts(win, phone, u, &rows);
            None
        }
        (_, "sel_block") => {
            let numbers = numbers_of(u, tab, &rows);
            // each block is a write to Android: more than a few go off the screen's thread (0.24.8)
            if numbers.len() > 20 {
                crate::bulk::block_numbers(phone, u, numbers);
                None
            } else {
                Some(w(crate::block_key(phone, &numbers)))
            }
        }
        (MESSAGES, "sel_pin" | "sel_unpin") => {
            for at in &rows {
                if let Some(t) = u.convs.get(*at).map(|c| c.thread) {
                    talk_logic::pages::pin_conversation(&mut u.k, t, id == "sel_pin");
                }
            }
            crate::save(phone, u);
            Some(w(if id == "sel_pin" {
                "talk_pinned_done"
            } else {
                "talk_unpinned_done"
            }))
        }
        // the list shows it at once; Android's store is written off the screen's thread (0.24.8)
        (MESSAGES, "sel_read" | "sel_unread") => {
            let read = id == "sel_read";
            let mut convs = Vec::new();
            for at in &rows {
                if let Some(x) = u.convs.get_mut(*at) {
                    convs.push((x.thread, x.numbers.clone()));
                    x.read = read;
                    x.unread = if read { 0 } else { x.unread.max(1) };
                }
            }
            crate::bulk::mark_read(phone, u, convs, read);
            None
        }
        (MESSAGES, "sel_mute" | "sel_unmute") => {
            let now = phone.now();
            let until = if id == "sel_mute" {
                talk::extras::FOREVER
            } else {
                0
            };
            let mut text = crate::lists::extras(u, "muted");
            for at in &rows {
                if let Some(t) = u.convs.get(*at).map(|c| c.thread) {
                    text = talk::extras::set_muted(&text, t, until, now);
                }
            }
            u.k.set(
                talk::settings::MESSAGE_EXTRAS,
                "muted",
                serde_json::Value::String(text),
            );
            crate::save(phone, u);
            Some(w(if id == "sel_mute" {
                "talk_muted_done"
            } else {
                "talk_unmuted_done"
            }))
        }
        // kept once for all of them (0.24.8: once each wrote the whole store again)
        (MESSAGES, "sel_archive" | "sel_unarchive") => {
            let threads: Vec<i64> = rows
                .iter()
                .filter_map(|at| u.convs.get(*at))
                .map(|c| c.thread)
                .collect();
            crate::lists::set_archived_many(phone, u, &threads, id == "sel_archive");
            Some(w(if id == "sel_archive" {
                "talk_archived_done"
            } else {
                "talk_unarchived_done"
            }))
        }
        // several to a write, off the screen's thread; the list is read once when it's done (0.24.8)
        (CONTACTS, "sel_pin" | "sel_unpin") => {
            let raws: Vec<Vec<String>> = rows
                .iter()
                .filter_map(|at| u.contacts.get(*at))
                .map(|c| c.raw.clone())
                .collect();
            crate::bulk::star_contacts(phone, u, raws, id == "sel_pin");
            None
        }
        // where they're kept (0.25.8): to Plenty Connect at once; to this phone asks first, as it takes them off
        // the other devices
        (CONTACTS, "sel_move_connect") => {
            u.sel.end();
            crate::storage::move_rows(win, phone, u, &rows, talk_logic::storage::To::Connect);
            redraw(win, phone, u);
            return;
        }
        (CONTACTS, "sel_move_phone") => {
            if !sure {
                let n = talk_logic::bulk::count(rows.len());
                crate::more::ask_confirm(
                    win,
                    "select:sel_move_phone".into(),
                    &format!("{} ({n})?", w("talk_move_to_phone")),
                    &w("talk_move_to_phone_body"),
                    &w("talk_move_to_phone"),
                );
                return;
            }
            u.sel.end();
            crate::storage::move_rows(win, phone, u, &rows, talk_logic::storage::To::Phone);
            redraw(win, phone, u);
            return;
        }
        (CONTACTS, "sel_all_phone") => {
            let keys: Vec<String> = crate::storage::on_phone(phone, u)
                .into_iter()
                .filter_map(|at| key_at(u, CONTACTS, at))
                .collect();
            u.sel.none();
            for k in &keys {
                if !u.sel.has(k) {
                    u.sel.toggle(k);
                }
            }
            redraw(win, phone, u);
            return;
        }
        (CONTACTS, "sel_share") => {
            let people: Vec<talk::records::Contact> = rows
                .iter()
                .filter_map(|at| u.contacts.get(*at))
                .map(|c| c.contact.clone())
                .collect();
            let card = talk::vcard::write(&people, false);
            (!phone.share_file("contacts.vcf", "text/x-vcard", card.as_bytes()))
                .then(|| w("talk_not_saved"))
        }
        _ => None,
    };
    phone.log(&format!("select: {id} on {}", rows.len()));
    u.sel.end();
    if let Some(said) = said {
        win.set_undo_label(SharedString::new());
        win.set_message(said.into());
    }
    redraw(win, phone, u);
}

/// The numbers of the rows chosen (for Block).
fn numbers_of(u: &Ui, tab: i32, rows: &[usize]) -> Vec<String> {
    let mut out: Vec<String> = match tab {
        CALLS => rows
            .iter()
            .filter_map(|at| u.lines.get(*at).and_then(|g| g.first()))
            .map(|c| c.number.clone())
            .filter(|n| !talk::numbers::hidden(n) && !n.trim().is_empty())
            .collect(),
        MESSAGES => rows
            .iter()
            .filter_map(|at| u.convs.get(*at))
            .flat_map(|c| c.numbers.iter().cloned())
            .collect(),
        _ => rows
            .iter()
            .filter_map(|at| u.contacts.get(*at))
            .flat_map(|c| c.contact.phones.iter().map(|p| p.value.clone()))
            .collect(),
    };
    out.sort();
    out.dedup();
    out
}

/// A row's name, for its own menu's title.
fn title_of(u: &Ui, tab: i32, at: usize) -> String {
    match tab {
        CALLS => u
            .lines
            .get(at)
            .and_then(|g| g.first())
            .map(|c| {
                u.short_for(&c.number)
                    .unwrap_or_else(|| talk::numbers::format_au(&c.number))
            })
            .unwrap_or_default(),
        MESSAGES => u
            .convs
            .get(at)
            .map(|c| {
                c.numbers
                    .iter()
                    .map(|n| {
                        u.short_for(n)
                            .unwrap_or_else(|| talk::numbers::format_au(n))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default(),
        _ => u
            .contacts
            .get(at)
            .map(|c| c.contact.display(u.k.on("start_name_with_surname")))
            .unwrap_or_default(),
    }
}
