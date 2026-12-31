//! My card (T24, 0.25.6): the first row of Contacts (Settings › Contacts › My card, on to start). A tap with no card
//! yet opens Edit contact for it; with one, its three jobs: Share, Share by QR code and Edit. It's kept in Talk's own
//! store (`talk_logic::my_card`), and the other Plenty apps on the phone read it through the family door.

use slint::SharedString;
use talk_logic::{fill, w};

use crate::menus::{menu, MenuChoice};
use crate::{col, AppPhone, TalkWindow, Ui};

/// My card, when the person has made one.
fn card(u: &Ui) -> Option<talk::records::Contact> {
    u.k.store.as_ref().and_then(talk_logic::my_card::get)
}

/// Draws My card's row (shown while the switch is on and nothing is searched for).
pub(crate) fn show(win: &TalkWindow, u: &Ui) {
    let on = u.k.on(talk_logic::my_card::SHOWN) && win.get_search().is_empty();
    win.set_my_card_shown(on);
    if !on {
        return;
    }
    let c = card(u);
    let name = c
        .as_ref()
        .map(|c| c.display(u.k.on("start_name_with_surname")))
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| w("talk_my_card"));
    let colour = talk::colour::of(None, &name);
    win.set_my_card_name(name.clone().into());
    win.set_my_card_line(talk_logic::my_card::line(c.as_ref()).into());
    win.set_my_card_initial(plenty_ui::people::initial(&name).into());
    win.set_my_card_colour(col(colour));
    win.set_my_card_ink(col(plenty_ui::people::ink(colour)));
}

/// A tap on My card.
pub(crate) fn tapped(win: &TalkWindow, _phone: &dyn AppPhone, u: &mut Ui) {
    let Some(c) = card(u) else {
        crate::more::open_my_card_edit(win, u);
        return;
    };
    menu(
        win,
        &w("talk_my_card"),
        vec![
            MenuChoice::new(
                &fill("talk_share_person", &[&c.display(false)]),
                "my_card_share",
                false,
            ),
            MenuChoice::new(&w("talk_share_qr"), "my_card_qr", false),
            MenuChoice::new(&w("talk_edit"), "my_card_edit", false),
        ],
    );
}

/// My card's menu rows (`my_card_share`, `my_card_qr`, `my_card_edit`): false when it isn't one of them.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, verb: &str) -> bool {
    match verb {
        "my_card_edit" => crate::more::open_my_card_edit(win, u),
        "my_card_share" => {
            if let Some(c) = card(u) {
                let card = talk::vcard::write(std::slice::from_ref(&c), false);
                let name = plenty_ui::share_menu::file_name(&c.display(false), "vcf");
                if !phone.share_file(&name, "text/x-vcard", card.as_bytes()) {
                    say(win, &w("talk_not_saved"));
                }
            }
        }
        "my_card_qr" => {
            if let Some(c) = card(u) {
                let code = talk::vcard::compact(&c);
                if !crate::open_qr(win, &c.display(false), &code, &w("talk_qr_hint")) {
                    say(win, &w("talk_qr_too_big"));
                }
            }
        }
        _ => return false,
    }
    true
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}
