//! Sending contacts from a conversation (0.25.8): the + menu's Contact (My card first, several allowed) or `@` and a
//! name. Before they go, a look at what's in them with a tick for each part ([`talk_logic::card_share`]); each goes
//! as its own vCard in one picture message, with the words typed. Private notes never go.

use std::cell::RefCell;

use slint::SharedString;
use talk::records::Contact;
use talk_logic::card_share::{self, Parts};
use talk_logic::{fill, w};

use crate::{AppPhone, MenuItem, TalkWindow, Ui};

/// The contacts waiting to go, and the parts ticked.
#[derive(Default)]
struct Pending {
    people: Vec<Contact>,
    parts: Option<Parts>,
}

thread_local! {
    static PENDING: RefCell<Pending> = RefCell::new(Pending::default());
}

/// A contact picked to send (`me` for My card): added to the ones waiting, then the look before sending.
pub(crate) fn add(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, lookup: &str) {
    let person = if lookup == "me" {
        crate::my_card::card(u)
    } else {
        u.contacts
            .iter()
            .find(|c| c.lookup == lookup)
            .map(|pc| pc.contact.clone())
    };
    let Some(mut c) = person else {
        return;
    };
    if c.photo.is_none() {
        c.photo = crate::more::photo_of(phone, &c.id);
    }
    PENDING.with(|p| {
        let mut p = p.borrow_mut();
        if !p
            .people
            .iter()
            .any(|x| x.id == c.id && x.display(false) == c.display(false))
        {
            p.people.push(c);
        }
    });
    preview(win);
}

/// The look before sending: who, a tick for each part they have, Add another contact, and Send.
fn preview(win: &TalkWindow) {
    let (names, found, parts) = PENDING.with(|p| {
        let p = p.borrow();
        let names: Vec<String> = p.people.iter().map(|c| c.display(false)).collect();
        (
            names,
            card_share::found(&p.people),
            p.parts.unwrap_or_default(),
        )
    });
    let Some(first) = names.first() else {
        return;
    };
    let who = if names.len() == 1 {
        first.clone()
    } else {
        fill(
            "talk_card_and_more",
            &[first, &(names.len() - 1).to_string()],
        )
    };
    let mut items: Vec<MenuItem> = Vec::new();
    let mut acts: Vec<String> = Vec::new();
    for (has, on, key, act) in [
        (found.numbers, parts.numbers, "talk_card_numbers", "numbers"),
        (found.emails, parts.emails, "talk_card_emails", "emails"),
        (
            found.addresses,
            parts.addresses,
            "talk_card_addresses",
            "addresses",
        ),
        (
            found.birthday,
            parts.birthday,
            "talk_card_birthday",
            "birthday",
        ),
        (found.photo, parts.photo, "talk_card_photo", "photo"),
    ] {
        if has {
            items.push(MenuItem {
                title: w(key).into(),
                line: SharedString::new(),
                ticked: on,
                danger: false,
            });
            acts.push(format!("tick:{act}"));
        }
    }
    items.push(MenuItem {
        title: w("talk_card_add_another").into(),
        line: SharedString::new(),
        ticked: false,
        danger: false,
    });
    acts.push("more".into());
    items.push(MenuItem {
        title: w("talk_card_send").into(),
        line: w("talk_card_never_notes").into(),
        ticked: false,
        danger: false,
    });
    acts.push("send".into());
    crate::open_centred(
        win,
        &fill("talk_send_contacts_title", &[&who]),
        items,
        move |picked| {
            let Some(act) = picked.and_then(|i| acts.get(i).cloned()) else {
                // closed without sending: nothing waits
                PENDING.with(|p| *p.borrow_mut() = Pending::default());
                return;
            };
            slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                crate::more::with_app(|w, p, s| chosen(w, p, s, &act));
            });
        },
    );
}

fn chosen(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, act: &str) {
    match act.split_once(':') {
        Some(("tick", part)) => {
            PENDING.with(|p| {
                let mut p = p.borrow_mut();
                let mut parts = p.parts.unwrap_or_default();
                match part {
                    "numbers" => parts.numbers = !parts.numbers,
                    "emails" => parts.emails = !parts.emails,
                    "addresses" => parts.addresses = !parts.addresses,
                    "birthday" => parts.birthday = !parts.birthday,
                    _ => parts.photo = !parts.photo,
                }
                p.parts = Some(parts);
            });
            preview(win);
        }
        _ if act == "more" => {
            crate::lists::open(win, phone, u, talk_logic::lists::kind::CARD_PICK, "");
        }
        _ => {
            let (people, parts) = PENDING.with(|p| {
                let p = std::mem::take(&mut *p.borrow_mut());
                (p.people, p.parts.unwrap_or_default())
            });
            let cards = card_share::cards(&people, &parts);
            crate::more::send_cards(win, phone, u, &cards);
        }
    }
}
