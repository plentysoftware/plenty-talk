//! Widgets, tiles and shortcuts (C6, 0.25.6): the page in Settings › Make it yours, a tap on a tile's row (asked
//! first in plain words, then Android's own question), and the long-press shortcuts set from the favourites.

use slint::SharedString;
use talk_logic::reach;

use crate::{AppPhone, TalkWindow, Ui};

/// The page (`plenty_ui::reach::PAGE`).
pub(crate) fn page(u: &Ui) -> plenty_ui::settings::Page {
    reach::page(u.f, &u.k, plenty_ui::reach::can_ask(u.phone.sdk()))
}

/// A tap on a tile's or the widget's row: false when `id` isn't one.
pub(crate) fn tile_tapped(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) -> bool {
    // the Favourites widget (T29, N2): its own page, with the live preview and Add to home screen
    if id == talk_logic::widget::ROW {
        crate::widget_look::open(win, u);
        return true;
    }
    let Some(t) = reach::tiles(u.f, &u.k).into_iter().find(|t| t.id == id) else {
        return false;
    };
    let asks = plenty_ui::reach::can_ask(phone.sdk()) && reach::askable(u.f, &u.k, id);
    match plenty_ui::reach::tapped(&t, asks) {
        plenty_ui::reach::Tapped::Added(words) | plenty_ui::reach::Tapped::Explain(words) => {
            say(win, &words);
        }
        plenty_ui::reach::Tapped::Ask => {
            let (title, body, ok) = plenty_ui::reach::add_question(&t);
            crate::open_confirm(
                win,
                &title,
                &body,
                &ok,
                &talk_logic::w("cancel"),
                false,
                move |yes| {
                    if yes {
                        crate::more::with_app(move |_w, p, s| {
                            let name = t.name.clone();
                            let class = reach::tile_class(s.f, t.id);
                            p.request_tile(
                                class,
                                &name,
                                Box::new(move |got| {
                                    crate::people::later(move |w, p, u| answered(w, p, u, &t, got));
                                }),
                            );
                        });
                    }
                },
            );
        }
    }
    true
}

/// Android answered: noted, said, and the page drawn again.
fn answered(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    t: &plenty_ui::reach::Tile,
    got: Option<bool>,
) {
    let added = got == Some(true);
    if got.is_some() {
        reach::set_added(&mut u.k, t.id, added);
        crate::save(phone, u);
    }
    say(win, &plenty_ui::reach::after_asking(t, added));
    if u.settings_stack.last().map(String::as_str) == Some(plenty_ui::reach::PAGE) {
        crate::show_settings(win, u);
    }
}

/// Sets the long-press shortcuts: New text, Search contacts and the first favourites.
pub(crate) fn set_shortcuts(phone: &dyn AppPhone, u: &Ui) {
    let favourites: Vec<(String, String, u32)> = u
        .contacts
        .iter()
        .filter(|c| c.contact.starred && !c.lookup.is_empty())
        .map(|c| (c.lookup.clone(), c.contact.display(false), u.colour_of(c)))
        .collect();
    let all = reach::shortcuts(u.f, &favourites);
    // set again only when they change (the contacts are read often)
    let json = plenty_shell::shortcut::list_json(&all);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last != json {
        phone.set_shortcuts(&all);
        // the favourites changed: the widget shows them too (T29)
        phone.refresh_widgets();
        *last = json;
    }
}

/// The shortcuts as last set.
static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}
