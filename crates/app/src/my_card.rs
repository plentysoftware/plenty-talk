//! My card (T24, 0.25.6): the first row of Contacts (Settings › Contacts › My card, on to start). A tap with no card
//! yet opens Edit contact for it; with one, its three jobs: Share, Share by QR code and Edit. It's kept in Talk's own
//! store (`talk_logic::my_card`), and the other Plenty apps on the phone read it through the family door.

use slint::SharedString;
use talk_logic::{fill, w};

use crate::menus::{menu, MenuChoice};
use crate::{col, AppPhone, TalkWindow, Ui};

/// My card, when the person has made one.
pub(crate) fn card(u: &Ui) -> Option<talk::records::Contact> {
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
    // its photo and Share right on the row (0.25.8), once there's a card
    let photo = c
        .as_ref()
        .and_then(|c| c.photo.as_deref())
        .and_then(|b| crate::more::image_of(b, 144));
    win.set_my_card_has_photo(photo.is_some());
    win.set_my_card_photo(photo.unwrap_or_default());
    win.set_my_card_share_label(if c.is_some() {
        fill("talk_share_person", &[name.as_str()]).into()
    } else {
        SharedString::new()
    });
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
                &fill("talk_share_person", &[c.display(false).as_str()]),
                "my_card_share",
                false,
            ),
            MenuChoice::new(&w("talk_share_qr"), "my_card_qr", false),
            MenuChoice::new(&w("talk_edit"), "my_card_edit", false),
        ]
        .into_iter()
        .chain(links_on(u).then(|| MenuChoice::new(&w("talk_card_link"), "my_card_link", false)))
        .collect(),
    );
}

/// A family member's photo from their own card (X7), for a contact with none of its own.
pub(crate) fn family_photo(u: &Ui, c: &talk::records::Contact) -> Option<Vec<u8>> {
    use std::io::Read;
    let st = u.k.store.as_ref()?;
    let cards = talk_logic::my_card::family_cards(st, &talk_logic::sync::person(&u.k));
    let hash = talk_logic::my_card::card_for(&cards, c)?.photo.clone()?;
    let mut r = plenty_model::source::SyncSource::open_file(st, &hash).ok()?;
    let mut bytes = Vec::new();
    r.read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Card links can be made (K16): the server makes them, and keeps My cards with the household copy on.
fn links_on(u: &Ui) -> bool {
    use talk_logic::my_card as m;
    m::server_said(&u.k, m::SERVER_LINKS)
        && m::server_said(&u.k, m::SERVER_CARDS)
        && u.k.on(m::HOUSEHOLD)
        && !talk_logic::sync::person(&u.k).is_empty()
}

/// Asks first, then makes a card link at `path` and hands it to Android's share sheet (K16): a one-off copy, read
/// only, that stops working in 7 days.
pub(crate) fn share_link(win: &TalkWindow, name: &str, path: String, photo: bool) {
    let title = fill("talk_card_link_title", &[name]);
    let share_title = fill("talk_share_person", &[name]);
    crate::open_confirm(
        win,
        &title,
        &w("talk_card_link_body"),
        &w("talk_card_link_make"),
        &w("cancel"),
        false,
        move |yes| {
            if !yes {
                return;
            }
            crate::more::with_app(move |_w, p, _u| {
                p.card_link(
                    path,
                    photo,
                    Box::new(move |got| {
                        crate::people::later(move |w, p, _u| match got {
                            Ok(link) => p.share_words(&share_title, &link),
                            Err(why) => say(w, &why),
                        });
                    }),
                );
            });
        },
    );
}

/// My card's menu rows (`my_card_share`, `my_card_qr`, `my_card_edit`): false when it isn't one of them.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, verb: &str) -> bool {
    match verb {
        "my_card_edit" => crate::more::open_my_card_edit(win, u),
        "my_card_link" => {
            let person = talk_logic::sync::person(&u.k);
            let name = card(u).map(|c| c.display(false)).unwrap_or_default();
            let path = talk_logic::my_card::link_path(
                talk_logic::my_card::SHARED,
                &talk_logic::my_card::shared_id(&person),
            );
            // the photo goes into the copy when the household copy carries one
            let photo =
                u.k.get(
                    talk_logic::my_card::SERVER_FILE,
                    talk_logic::my_card::PHOTO_SENT,
                )
                .is_some_and(|v| v.is_string());
            share_link(win, &name, path, photo);
        }
        // a contact's card link (K16): their record on the server, by the id this phone sends it under
        "card_link" => {
            if let Some(pc) = u.person.and_then(|i| u.contacts.get(i)) {
                let id = talk_logic::sync::Ids::load(&u.k)
                    .shared(talk::records::CONTACTS, &pc.contact.id);
                let name = pc.contact.display(false);
                share_link(
                    win,
                    &name,
                    talk_logic::my_card::link_path("contacts", &id),
                    false,
                );
            }
        }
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
