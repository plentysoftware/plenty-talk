//! The shortcuts while typing (0.25.8, [`talk_logic::shortcuts`]): as the message changes, `@` and letters offers
//! people (this conversation's first) to send as contact cards, `:` and a word offers emoji (the recent first), `/` at
//! the start offers the snippets. A chip picked swaps what was typed for it; nothing picked leaves it as typed.

use std::cell::RefCell;

use slint::SharedString;
use talk_logic::shortcuts::{self as sc, Typing};

use crate::{model, AppPhone, SuggestionChip, TalkWindow, Ui};

/// What a chip puts in.
#[derive(Clone)]
enum Pick {
    /// A person's card (their lookup key).
    Person(String),
    /// An emoji.
    Emoji(&'static str),
    /// A snippet's words.
    Snippet(String),
}

thread_local! {
    /// The chips shown, by id, and where the shortcut starts in the message (bytes).
    static OFFERED: RefCell<(usize, Vec<Pick>)> = const { RefCell::new((0, Vec::new())) };
}

/// The message changed: the chips for the shortcut at its end, or none.
pub(crate) fn edited(win: &TalkWindow, u: &Ui, draft: &str) {
    let (start, picks, labels): (usize, Vec<Pick>, Vec<String>) = match sc::typing(draft) {
        Some((start, Typing::At(q))) if u.k.on(sc::AT_ON) => {
            let surname = u.k.on("start_name_with_surname");
            let here: Vec<String> = u
                .thread
                .as_ref()
                .map(|t| t.numbers.clone())
                .unwrap_or_default();
            let people: Vec<(String, bool)> = u
                .contacts
                .iter()
                .map(|c| {
                    let in_it = c
                        .contact
                        .phones
                        .iter()
                        .any(|p| here.iter().any(|n| talk::numbers::same(n, &p.value)));
                    (c.contact.display(surname), in_it)
                })
                .collect();
            let hits = sc::people(&q, &people);
            let picks = hits
                .iter()
                .filter_map(|i| u.contacts.get(*i))
                .map(|c| Pick::Person(c.lookup.clone()))
                .collect();
            let labels = hits
                .iter()
                .filter_map(|i| people.get(*i))
                .map(|(n, _)| format!("@{n}"))
                .collect();
            (start, picks, labels)
        }
        Some((start, Typing::Emoji(q))) if u.k.on(sc::EMOJI_ON) => {
            let recent: Vec<String> =
                u.k.get(talk::settings::MAIN, sc::EMOJI_RECENT)
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
            let hits = sc::emoji(&q, &recent);
            let picks = hits.iter().map(|&(_, e)| Pick::Emoji(e)).collect();
            let labels = hits.iter().map(|(n, e)| format!("{e} :{n}")).collect();
            (start, picks, labels)
        }
        Some((start, Typing::Snippet(q))) if u.k.on(sc::SNIPPETS_ON) => {
            let list = crate::lists::snippets(u);
            let hits = sc::snippets(&q, &list);
            let picks = hits
                .iter()
                .filter_map(|i| list.get(*i))
                .map(|s| Pick::Snippet(s.clone()))
                .collect();
            let labels = hits
                .iter()
                .filter_map(|i| list.get(*i))
                .map(|s| short(s.as_str()))
                .collect();
            (start, picks, labels)
        }
        _ => (0, Vec::new(), Vec::new()),
    };
    let chips: Vec<SuggestionChip> = labels
        .into_iter()
        .enumerate()
        .map(|(i, label): (usize, String)| SuggestionChip {
            id: i.to_string().into(),
            label: label.into(),
        })
        .collect();
    OFFERED.with(|o| *o.borrow_mut() = (start, picks));
    win.set_typing_chips(model(chips));
}

/// A snippet on its chip: its first 40 letters.
fn short(s: &str) -> String {
    if s.chars().count() <= 40 {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(39).collect::<String>().trim_end())
    }
}

/// A chip picked: what was typed is swapped for it.
pub(crate) fn picked(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) {
    let (start, pick) = OFFERED.with(|o| {
        let o = o.borrow();
        (
            o.0,
            id.parse::<usize>().ok().and_then(|i| o.1.get(i).cloned()),
        )
    });
    let Some(pick) = pick else {
        return;
    };
    let draft = win.get_draft().to_string();
    win.set_typing_chips(model(Vec::new()));
    OFFERED.with(|o| *o.borrow_mut() = (0, Vec::new()));
    match pick {
        Pick::Person(lookup) => {
            win.set_draft(SharedString::from(sc::swap(&draft, start, "").as_str()));
            crate::card_send::add(win, phone, u, &lookup);
        }
        Pick::Emoji(e) => {
            win.set_draft(SharedString::from(
                sc::swap(&draft, start, &format!("{e} ")).as_str(),
            ));
            let recent: Vec<String> =
                u.k.get(talk::settings::MAIN, sc::EMOJI_RECENT)
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
            u.k.set(
                talk::settings::MAIN,
                sc::EMOJI_RECENT,
                serde_json::json!(sc::recent_with(&recent, e)),
            );
            crate::save(phone, u);
        }
        Pick::Snippet(s) => {
            win.set_draft(SharedString::from(sc::swap(&draft, start, &s).as_str()));
        }
    }
}
