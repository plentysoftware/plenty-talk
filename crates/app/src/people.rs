//! What 0.20.4 did beyond the main screens, on the window: scheduled texts (made, changed, cancelled, sent now), a
//! contact's extras on their page (each number's SIM for calls, their ringtone, their message sound, emergency
//! contact, share by QR code), Find duplicates and merging, emergency contacts, Birthdays in Plenty Calendar, sounds
//! for people and groups, muting for 1 to 24 hours, App lock and Hide from screenshots. The rules are in
//! `talk_logic` (`scheduled`, `people`, `lists`, `pages`); this carries them out.

use std::cell::RefCell;

use slint::SharedString;
use talk_logic::lists::kind;
use talk_logic::people;
use talk_logic::scheduled;
use talk_logic::{fill, w};

use crate::more::with_app;
use crate::{AppPhone, DetailLine, TalkWindow, Ui};

/// What the scheduled texts' box is doing now.
#[derive(Default)]
struct Draft {
    /// Changing this one's words (else the box writes a new one).
    words_of: Option<i64>,
}

thread_local! {
    static DRAFT: RefCell<Draft> = RefCell::new(Draft::default());
    /// Find duplicates' groups as shown (places in the contact list).
    static DUPS: RefCell<Vec<Vec<usize>>> = const { RefCell::new(Vec::new()) };
    // how many look doubled up, worked out once each time the contacts are read (T16)
    static DOUBLED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Later, on the screen's thread (the pickers answer on Android's main thread).
pub(crate) fn later(f: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_app(f));
}

// ---------------------------------------------------------------- start

/// At the start: Hide from screenshots as set, the scheduled texts set again (0.20.4's taken over too), App lock.
pub(crate) fn start(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    phone.secure_screen(talk_logic::pages::hide_screens(&u.k));
    plan(phone, u);
    let lock = talk_logic::pages::lock(&u.k);
    if lock.locks(phone.now()) {
        crate::open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// Sets the scheduled texts' reminders again from what's kept (and with them the "It's been a while" reminders,
/// which the phone works out from its own calls and texts: 0.24.7).
pub(crate) fn plan(phone: &dyn AppPhone, u: &Ui) {
    let texts = if u.f.texting() {
        scheduled::plan(&u.k)
    } else {
        Vec::new()
    };
    phone.plan_texts(&texts);
}

/// A screenshot was tried (Plenty Core 0.34.7 and 0.34.8): while screenshots are blocked, the notice says why, with
/// Keep screenshots blocked (also Back), Allow screenshot once, Turn screenshots on, and Do not show again under them.
/// Allow screenshot once takes that one screenshot and changes nothing else.
pub(crate) fn screenshot_tried(win: &TalkWindow, _phone: &dyn AppPhone, u: &mut Ui) {
    if !talk_logic::pages::screenshot_notice(&u.k) {
        return;
    }
    crate::open_screenshot_notice(win, |a| {
        with_app(move |win, phone, u| {
            if a.once {
                phone.screenshot_once(u.f.name());
                return;
            }
            let hide = talk_logic::pages::keep_screenshot_answer(&mut u.k, a);
            crate::save(phone, u);
            phone.secure_screen(hide);
            if win.get_screen() == crate::screen::SETTINGS {
                crate::show_settings(win, u);
            }
        });
    });
}

// ---------------------------------------------------------------- scheduled texts

fn numbers_now(u: &Ui) -> (i64, Vec<String>) {
    u.thread
        .as_ref()
        .map(|c| (c.thread, c.numbers.clone()))
        .unwrap_or_default()
}

/// The list of a conversation's scheduled texts.
pub(crate) fn list(u: &mut Ui, when: &dyn Fn(i64) -> String) -> talk_logic::lists::ListPage {
    u.k.reread(scheduled::FILE);
    let (thread, numbers) = numbers_now(u);
    talk_logic::lists::scheduled(&scheduled::for_conversation(&u.k, thread, &numbers), when)
}

fn refresh(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    if win.get_screen() == crate::screen::LIST {
        let which = u.more.list_kind();
        crate::lists::refresh(win, phone, u, &which);
    }
    // a scheduled text's bubble changed in the open conversation
    if win.get_screen() == crate::screen::CONVERSATION {
        if let Some(t) = u.thread.clone() {
            crate::open_conversation(win, phone, u, t);
        }
    }
}

fn keep(phone: &dyn AppPhone, u: &mut Ui) {
    crate::save(phone, u);
    plan(phone, u);
}

/// Asks the date, then the time (starting from `at`), then does `then` with the moment.
pub(crate) fn pick_when(
    phone: &dyn AppPhone,
    at: i64,
    then: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui, i64) + Send + 'static,
) {
    let (date, time) = scheduled::parts(at, phone.offset(at));
    phone.pick_date(
        date,
        Box::new(move |d| {
            let Some(d) = d else {
                return;
            };
            later(move |_win, phone, _u| {
                phone.pick_time(
                    time,
                    Box::new(move |t| {
                        let Some(t) = t else {
                            return;
                        };
                        later(move |win, phone, u| {
                            let at = scheduled::moment(d, t, |x| phone.offset(x));
                            then(win, phone, u, at);
                        });
                    }),
                );
            });
        }),
    );
}

/// The box's Schedule: a new text (its date and time asked next), or new words for one.
pub(crate) fn add(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, typed: &str) {
    let body = typed.trim().to_string();
    if let Some(id) = DRAFT.with(|d| d.borrow_mut().words_of.take()) {
        u.k.reread(scheduled::FILE);
        match scheduled::change(&mut u.k, id, Some(&body), None, phone.now()) {
            Ok(()) => {
                keep(phone, u);
                say(win, &w("talk_scheduled_changed"));
            }
            Err(e) => say(win, &e),
        }
        return;
    }
    if body.is_empty() {
        return;
    }
    // an hour from now, on the hour, to start from
    let start = (phone.now() / 3_600_000 + 2) * 3_600_000;
    pick_when(phone, start, move |win, phone, u, at| {
        u.k.reread(scheduled::FILE);
        let (thread, numbers) = numbers_now(u);
        match scheduled::add(&mut u.k, &numbers, thread, &body, at, phone.now()) {
            Ok(_) => {
                keep(phone, u);
                let when = crate::lists::when_words(phone, at);
                say(win, &fill("talk_scheduled_done", &[&when]));
                refresh(win, phone, u);
            }
            Err(e) => say(win, &e),
        }
    });
}

/// A conversation's clock beside Send (0.20.4: hold Send; 0.24.6: always there): the words typed, sent at a quick
/// time (later today, tonight, tomorrow morning) or the day and time picked. Nothing typed yet: it says to type
/// first.
pub(crate) fn schedule_draft(win: &TalkWindow, phone: &dyn AppPhone, _u: &mut Ui) {
    let body = win.get_draft().trim().to_string();
    if body.is_empty() {
        say(win, &w("talk_schedule_type_first"));
        return;
    }
    let quick = scheduled::quick_times(phone.now(), |x| phone.offset(x));
    let mut items: Vec<crate::MenuItem> = quick
        .iter()
        .map(|(key, at)| crate::MenuItem {
            title: fill(key, &[&hour_words(phone, *at)]).into(),
            line: SharedString::new(),
            ticked: false,
            danger: false,
        })
        .collect();
    items.push(crate::MenuItem {
        title: w("talk_schedule_pick").into(),
        line: SharedString::new(),
        ticked: false,
        danger: false,
    });
    let times: Vec<i64> = quick.iter().map(|(_, at)| *at).collect();
    crate::open_centred(win, &w("talk_schedule_when"), items, move |picked| {
        let Some(i) = picked else {
            return;
        };
        match times.get(i).copied() {
            Some(at) => with_app(move |win, phone, u| schedule_at(win, phone, u, body, at)),
            None => with_app(move |_win, phone, _u| {
                let start = (phone.now() / 3_600_000 + 2) * 3_600_000;
                pick_when(phone, start, move |win, phone, u, at| {
                    schedule_at(win, phone, u, body, at);
                });
            }),
        }
    });
}

/// "6 pm", "8:30 am": a quick time's hour.
pub(crate) fn hour_words(phone: &dyn AppPhone, at: i64) -> String {
    let (_, (h, m)) = scheduled::parts(at, phone.offset(at));
    let (twelve, half) = (
        if h % 12 == 0 { 12 } else { h % 12 },
        if h < 12 { "am" } else { "pm" },
    );
    if m == 0 {
        format!("{twelve} {half}")
    } else {
        format!("{twelve}:{m:02} {half}")
    }
}

/// The draft kept to go at `at`; the box emptied.
fn schedule_at(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, body: String, at: i64) {
    u.k.reread(scheduled::FILE);
    let (thread, numbers) = numbers_now(u);
    match scheduled::add(&mut u.k, &numbers, thread, &body, at, phone.now()) {
        Ok(_) => {
            keep(phone, u);
            win.set_draft(SharedString::new());
            let when = crate::lists::when_words(phone, at);
            refresh(win, phone, u);
            say(win, &fill("talk_scheduled_done", &[&when]));
        }
        Err(e) => say(win, &e),
    }
}

// ---------------------------------------------------------------- pinning from the Pin row's +

/// Pick someone to pin: everyone not pinned yet, with a search (the Pin row's +).
pub(crate) fn pin_pick(u: &Ui, query: &str) -> talk_logic::lists::ListPage {
    let surname = u.k.on("start_name_with_surname");
    let q = query.trim().to_lowercase();
    let items = u
        .contacts
        .iter()
        .filter(|c| !c.contact.starred && !c.raw.is_empty())
        .filter(|c| q.is_empty() || c.contact.display(surname).to_lowercase().contains(&q))
        .map(|c| {
            let name = c.contact.display(surname);
            talk_logic::lists::Item {
                tap: format!("pin:{}", c.lookup),
                title: name.clone(),
                line: c
                    .contact
                    .phones
                    .first()
                    .map(|p| talk::numbers::format_au(&p.value))
                    .unwrap_or_default(),
                person: name,
                number: c
                    .contact
                    .phones
                    .first()
                    .map(|p| p.value.clone())
                    .unwrap_or_default(),
                ..talk_logic::lists::Item::default()
            }
        })
        .collect();
    talk_logic::lists::ListPage {
        kind: kind::PIN_PICK.into(),
        title: w("talk_pin_someone"),
        search_hint: w("talk_search_contacts"),
        // TH-03: a search that finds no one says so; "Everyone's pinned already." only when it's true
        empty: if q.is_empty() {
            w("talk_pin_nobody")
        } else {
            fill("talk_no_one_matches", &[query.trim()])
        },
        items,
        ..talk_logic::lists::ListPage::default()
    }
}

/// Pick a contact to send as a card in the open conversation (the + menu's Contact, 0.25.1), with a search.
pub(crate) fn card_pick(u: &Ui, query: &str) -> talk_logic::lists::ListPage {
    let surname = u.k.on("start_name_with_surname");
    let q = query.trim().to_lowercase();
    // My card first (0.25.8), when there is one
    let mine = crate::my_card::card(u)
        .filter(|c| q.is_empty() || c.display(surname).to_lowercase().contains(&q))
        .map(|c| talk_logic::lists::Item {
            tap: "send_card:me".into(),
            title: w("talk_my_card_pick"),
            line: c.display(surname),
            person: c.display(surname),
            ..talk_logic::lists::Item::default()
        });
    let others = u
        .contacts
        .iter()
        .filter(|c| q.is_empty() || c.contact.display(surname).to_lowercase().contains(&q))
        .map(|c| {
            let name = c.contact.display(surname);
            let number = c
                .contact
                .phones
                .first()
                .map(|p| p.value.clone())
                .unwrap_or_default();
            talk_logic::lists::Item {
                tap: format!("send_card:{}", c.lookup),
                title: name.clone(),
                line: talk::numbers::format_au(&number),
                person: name,
                number,
                ..talk_logic::lists::Item::default()
            }
        });
    let items = mine.into_iter().chain(others).collect();
    talk_logic::lists::ListPage {
        kind: kind::CARD_PICK.into(),
        title: w("talk_send_contact"),
        search_hint: w("talk_search_contacts"),
        empty: if q.is_empty() {
            w("talk_contacts_empty")
        } else {
            fill("talk_no_one_matches", &[query.trim()])
        },
        items,
        ..talk_logic::lists::ListPage::default()
    }
}

/// Pick someone for speed dial key `key`: each number of each contact, with a search.
pub(crate) fn speed_pick(u: &Ui, query: &str, key: &str) -> talk_logic::lists::ListPage {
    let surname = u.k.on("start_name_with_surname");
    let q = query.trim().to_lowercase();
    let mut items = Vec::new();
    for c in &u.contacts {
        let name = c.contact.display(surname);
        if !q.is_empty() && !name.to_lowercase().contains(&q) {
            continue;
        }
        for p in &c.contact.phones {
            items.push(talk_logic::lists::Item {
                tap: format!("speed_set:{key}:{}", p.value),
                title: name.clone(),
                line: talk::numbers::format_au(&p.value),
                person: name.clone(),
                number: p.value.clone(),
                ..talk_logic::lists::Item::default()
            });
        }
    }
    talk_logic::lists::ListPage {
        kind: kind::SPEED_PICK.into(),
        title: fill("talk_speed_dial_for", &[key]),
        search_hint: w("talk_search_contacts"),
        empty: w("talk_contacts_empty"),
        items,
        ..talk_logic::lists::ListPage::default()
    }
}

/// Pick someone to add `number` to (their Edit contact opens with it added).
pub(crate) fn add_to_pick(u: &Ui, query: &str, number: &str) -> talk_logic::lists::ListPage {
    let surname = u.k.on("start_name_with_surname");
    let q = query.trim().to_lowercase();
    let items = u
        .contacts
        .iter()
        .filter(|c| q.is_empty() || c.contact.display(surname).to_lowercase().contains(&q))
        .map(|c| {
            let name = c.contact.display(surname);
            talk_logic::lists::Item {
                tap: format!("add_number:{}|{number}", c.lookup),
                title: name.clone(),
                person: name,
                ..talk_logic::lists::Item::default()
            }
        })
        .collect();
    talk_logic::lists::ListPage {
        kind: kind::ADD_TO.into(),
        title: fill("talk_add_to_title", &[&talk::numbers::format_au(number)]),
        search_hint: w("talk_search_contacts"),
        empty: w("talk_contacts_empty"),
        items,
        ..talk_logic::lists::ListPage::default()
    }
}

/// Pins someone (Android's starred, as a person's page does), then back to the tabs.
pub(crate) fn pin(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, lookup: &str) {
    let Some(c) = u.contacts.iter().find(|c| c.lookup == lookup).cloned() else {
        return;
    };
    if !phone.batch(
        talk_logic::rows::CONTACTS_AUTHORITY,
        &talk_logic::rows::star_ops(&c.raw, true),
    ) {
        say(win, &w("talk_not_saved"));
        return;
    }
    // pinned here at once, and the contacts read again off the screen's thread: reading them and every call again
    // on the screen's thread froze it past Android's 5 s, so pinning showed "isn't responding" (TF-01)
    for pc in u.contacts.iter_mut().filter(|pc| pc.lookup == lookup) {
        pc.contact.starred = true;
    }
    crate::show_tab(win, phone, u);
    win.set_screen(crate::screen::TABS);
    crate::load_later(phone, u);
}

/// A scheduled text's buttons (`sched_time:`, `sched_now:`, `sched_cancel:`, `sched_words:`). False when it isn't one.
pub(crate) fn act(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    verb: &str,
    arg: &str,
) -> bool {
    let Ok(id) = arg.parse::<i64>() else {
        return verb.starts_with("sched_");
    };
    match verb {
        "sched_time" => {
            u.k.reread(scheduled::FILE);
            let Some(s) = scheduled::all(&u.k).into_iter().find(|s| s.id == id) else {
                return true;
            };
            pick_when(phone, s.at, move |win, phone, u, at| {
                u.k.reread(scheduled::FILE);
                match scheduled::change(&mut u.k, id, None, Some(at), phone.now()) {
                    Ok(()) => {
                        keep(phone, u);
                        say(win, &w("talk_scheduled_changed"));
                        refresh(win, phone, u);
                    }
                    Err(e) => say(win, &e),
                }
            });
        }
        "sched_now" | "sched_cancel" => {
            u.k.reread(scheduled::FILE);
            if let Some(s) = scheduled::take(&mut u.k, id) {
                keep(phone, u);
                if verb == "sched_now" {
                    let sent = s
                        .numbers
                        .iter()
                        .filter(|n| phone.send_text(n, &s.body))
                        .count();
                    say(
                        win,
                        &w(if sent == s.numbers.len() {
                            "talk_scheduled_sent"
                        } else {
                            "talk_not_sent"
                        }),
                    );
                } else {
                    say(win, &w("talk_scheduled_cancelled"));
                }
            }
            refresh(win, phone, u);
        }
        "sched_words" => {
            u.k.reread(scheduled::FILE);
            if let Some(s) = scheduled::all(&u.k).into_iter().find(|s| s.id == id) {
                DRAFT.with(|d| d.borrow_mut().words_of = Some(id));
                win.set_list_add_text(s.body.into());
                say(win, &w("talk_scheduled_change_words"));
            }
        }
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- a contact's page

/// The extra lines on a contact's page: each number's SIM (with two SIMs), ringtone, message sound, emergency
/// contact, share by QR code.
pub(crate) fn contact_lines(phone: &dyn AppPhone, u: &Ui, i: usize) -> Vec<DetailLine> {
    let Some(pc) = u.contacts.get(i) else {
        return Vec::new();
    };
    let c = &pc.contact;
    // "For this person" (TD 7): each number's SIM, the ringtone, the message sound, Emergency contact
    let line = |label: String, value: String, action: String| DetailLine {
        label: SharedString::new(),
        value: label.into(),
        kind: value.into(),
        action: action.into(),
        group: false,
        first: false,
        last: false,
        text: false,
        switch: false,
        on: false,
        opens: true,
    };
    let mut out = Vec::new();
    if u.f.calls() {
        let sims = phone.sims();
        if sims.len() > 1 {
            for p in &c.phones {
                let now = people::sim_for(&u.k, &p.value);
                let name = now
                    .as_ref()
                    .and_then(|id| sims.iter().find(|(s, _)| s == id))
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| w("talk_sim_phone_choice"));
                out.push(line(
                    fill("talk_sim_for", &[&talk::numbers::format_au(&p.value)]),
                    name,
                    format!("sim:{}", p.value),
                ));
            }
        }
        let ring = c
            .ringtone
            .as_deref()
            .map(|r| phone.sound_title(r).unwrap_or_else(|| w("talk_own_sound")))
            .unwrap_or_else(|| w("talk_phone_ringtone"));
        out.push(line(w("talk_ringtone"), ring, "ringtone".into()));
    }
    if u.f.texting() {
        if let Some(first) = c.phones.first() {
            let key = talk::extras::person_key(&first.value);
            let sound = talk::extras::sounds(&sounds_text(u))
                .into_iter()
                .find(|s| s.key == key);
            let value = match sound {
                None => w("talk_usual_sound"),
                Some(s) => match s.uri {
                    None => w("talk_sound_silent"),
                    Some(uri) => phone
                        .sound_title(&uri)
                        .unwrap_or_else(|| w("talk_own_sound")),
                },
            };
            out.push(line(w("talk_message_sound"), value, "msg_sound".into()));
        }
    }
    // It's been a while (0.24.7): how often to be reminded to get in touch
    let numbers: Vec<String> = c.phones.iter().map(|p| p.value.clone()).collect();
    let digits = talk_logic::checkin::digits_of(&numbers);
    if !digits.is_empty() {
        let value = talk_logic::checkin::of(&u.k, &digits).map_or_else(
            || w("talk_checkin_off"),
            |x| {
                let (key, n) = talk_logic::checkin::words(x.every);
                fill(key, &[&n.to_string()])
            },
        );
        out.push(line(w("talk_checkin"), value, "checkin".into()));
    }
    // A look for each person (N1, off by default): their colours in their messages, card and calls
    let look = talk_logic::looks::of(&u.k, &pc.lookup);
    let look_words = if look.on {
        w("talk_look_on")
    } else {
        w("talk_look_off")
    };
    out.push(line(w("talk_look"), look_words, "look".into()));
    out.push(DetailLine {
        switch: true,
        on: people::is_emergency(c),
        opens: false,
        ..line(w("talk_emergency"), String::new(), "emergency".into())
    });
    out
}

/// It's been a while's choices for the person shown: Off, Weekly, Fortnightly, Monthly, Every 3 months, Something
/// else (`custom`: every 3 or 10 days, every 2 or 6 months, every year).
fn checkin_menu(win: &TalkWindow, u: &Ui, custom: bool) {
    let now = u
        .person
        .and_then(|i| u.contacts.get(i))
        .map(|pc| {
            pc.contact
                .phones
                .iter()
                .map(|p| p.value.clone())
                .collect::<Vec<_>>()
        })
        .map(|n| talk_logic::checkin::digits_of(&n))
        .and_then(|d| talk_logic::checkin::of(&u.k, &d))
        .map(|c| c.every.id());
    let mut rows = Vec::new();
    if custom {
        for id in ["d3", "d10", "m2", "m6", "m12"] {
            if let Some(e) = talk_logic::checkin::Every::parse(id) {
                let (key, n) = talk_logic::checkin::words(e);
                rows.push(crate::menus::MenuChoice::new(
                    &fill(key, &[&n.to_string()]),
                    &format!("checkin_set:{id}"),
                    false,
                ));
            }
        }
    } else {
        rows.push(crate::menus::MenuChoice::new(
            &w("talk_checkin_off"),
            "checkin_set:off",
            false,
        ));
        for (id, key) in talk_logic::checkin::CHOICES {
            let mut title = w(key);
            if now.as_deref() == Some(id) {
                title = format!("✓ {title}");
            }
            rows.push(crate::menus::MenuChoice::new(
                &title,
                &format!("checkin_set:{id}"),
                false,
            ));
        }
    }
    crate::menus::menu(win, &w("talk_checkin"), rows);
}

/// The person shown's look (N1): Use a look, their bubbles, yours, Glow behind and the icons, each with how it is.
fn look_menu(win: &TalkWindow, u: &Ui) {
    let Some(pc) = u.person.and_then(|i| u.contacts.get(i)) else {
        return;
    };
    let look = talk_logic::looks::of(&u.k, &pc.lookup);
    let on_off = |on: bool| w(if on { "talk_look_on" } else { "talk_look_off" });
    let use_words = fill("talk_look_use", &[&pc.contact.display(false)]);
    let first = crate::menus::MenuChoice::new(
        &format!("{use_words} · {}", on_off(look.on)),
        "look_on:",
        false,
    );
    let mut rows = vec![first];
    if look.on {
        for part in talk_logic::looks::PARTS {
            let title = talk_logic::looks::part_title(part);
            let now = talk_logic::looks::colour_words(talk_logic::looks::colour(&look, part), part);
            rows.push(crate::menus::MenuChoice::new(
                &format!("{title} · {now}"),
                &format!("look_part:{part}"),
                false,
            ));
        }
        let glow = format!("{} · {}", w("talk_look_glow"), on_off(look.glow));
        rows.push(crate::menus::MenuChoice::new(&glow, "look_glow:", false));
    }
    crate::menus::menu(win, &w("talk_look"), rows);
}

/// One colour of the look: the usual one, then the ten (the chosen one ticked).
fn look_colours(win: &TalkWindow, u: &Ui, part: &str) {
    let Some(pc) = u.person.and_then(|i| u.contacts.get(i)) else {
        return;
    };
    let now = talk_logic::looks::colour(&talk_logic::looks::of(&u.k, &pc.lookup), part);
    let tick = |c: Option<u32>, words: String| {
        if c == now {
            format!("✓ {words}")
        } else {
            words
        }
    };
    let first = crate::menus::MenuChoice::new(
        &tick(None, talk_logic::looks::usual_words(part)),
        &format!("look_colour:{part}:none"),
        false,
    );
    let mut rows = vec![first];
    for (c, name) in plenty_ui::person_look::COLOURS {
        rows.push(crate::menus::MenuChoice::new(
            &tick(Some(c), name.to_string()),
            &format!("look_colour:{part}:{c:06X}"),
            false,
        ));
    }
    crate::menus::menu(win, &talk_logic::looks::part_title(part), rows);
}

/// A change to the person shown's look; their card shows it, and the look's menu comes back.
fn look_set(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, verb: &str, arg: &str) {
    let Some(lookup) = u
        .person
        .and_then(|i| u.contacts.get(i))
        .map(|pc| pc.lookup.clone())
    else {
        return;
    };
    let mut look = talk_logic::looks::of(&u.k, &lookup);
    match verb {
        "look_on" => look.on = !look.on,
        "look_glow" => look.glow = !look.glow,
        _ => {
            let (part, c) = arg.split_once(':').unwrap_or((arg, ""));
            talk_logic::looks::set_colour(&mut look, part, talk_logic::looks::parse_colour(c));
        }
    }
    talk_logic::looks::set(&mut u.k, &lookup, &look);
    crate::save(phone, u);
    reopen(win, phone, u, &lookup);
    look_menu(win, u);
}

/// It's been a while set for the person shown (`off`, `custom`, or a choice's id).
fn checkin_set(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) {
    if id == "custom" {
        checkin_menu(win, u, true);
        return;
    }
    let Some(pc) = u.person.and_then(|i| u.contacts.get(i)).cloned() else {
        return;
    };
    let numbers: Vec<String> = pc.contact.phones.iter().map(|p| p.value.clone()).collect();
    let digits = talk_logic::checkin::digits_of(&numbers);
    if digits.is_empty() {
        say(win, &w("talk_checkin_no_number"));
        return;
    }
    let now = phone.now();
    if id == "off" {
        talk_logic::checkin::remove(&mut u.k, &digits, now);
    } else if let Some(every) = talk_logic::checkin::Every::parse(id) {
        let name = if pc.contact.nickname.trim().is_empty() {
            short_or_whole(u, &pc)
        } else {
            pc.contact.nickname.trim().to_string()
        };
        let me = talk_logic::checkin::me(&mut u.k, now);
        talk_logic::checkin::set(&mut u.k, &digits, every, &name, &me, now);
    } else {
        return;
    }
    crate::save(phone, u);
    plan(phone, u);
    phone.log(&format!("checkin: {id}"));
    reopen(win, phone, u, &pc.lookup);
    if id != "off" {
        say(win, &w("talk_checkin_set"));
    }
}

/// A person's first name for the reminder ("Check in on Mum"), else their whole name.
fn short_or_whole(u: &Ui, pc: &talk_logic::rows::PhoneContact) -> String {
    let short = crate::short_name(u, pc);
    if short.trim().is_empty() {
        pc.contact.display(false)
    } else {
        short
    }
}

fn sounds_text(u: &Ui) -> String {
    match u.k.get(talk::settings::MESSAGE_EXTRAS, "sounds") {
        Some(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

fn set_sounds(phone: &dyn AppPhone, u: &mut Ui, text: String) {
    u.k.set(
        talk::settings::MESSAGE_EXTRAS,
        "sounds",
        serde_json::Value::String(text),
    );
    crate::save(phone, u);
}

fn person_index(u: &Ui, lookup: &str) -> Option<usize> {
    u.contacts.iter().position(|c| c.lookup == lookup)
}

fn reopen(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, lookup: &str) {
    crate::load_contacts(phone, u);
    if let Some(i) = person_index(u, lookup) {
        let back = u.before_sub;
        crate::open_person(win, phone, u, i);
        u.before_sub = back;
    }
}

/// Share on a contact's card (Plenty Core 0.34.7's share menu): Share with a QR code, or Share somewhere else (the
/// contact as a .vcf through Android's share sheet). Share with a family member waits for family cards (bundle 5,
/// X7 and K16), so it isn't offered yet (Decisions made for Declan, 0.24.9).
pub(crate) fn share(win: &TalkWindow, u: &Ui) {
    let Some(pc) = u.person.and_then(|i| u.contacts.get(i)).cloned() else {
        return;
    };
    let title = fill("talk_share_person", &[&pc.contact.display(false)]);
    crate::open_share(win, &title, false, move |way| {
        with_app(move |win, phone, u| match way {
            plenty_ui::share_menu::Way::Qr => {
                detail(win, phone, u, "qr");
            }
            plenty_ui::share_menu::Way::Elsewhere => {
                let card = talk::vcard::write(std::slice::from_ref(&pc.contact), false);
                let name = plenty_ui::share_menu::file_name(&pc.contact.display(false), "vcf");
                if !phone.share_file(&name, "text/x-vcard", card.as_bytes()) {
                    say(win, &w("talk_not_saved"));
                }
            }
            plenty_ui::share_menu::Way::Family => {}
        });
    });
}

/// A tap on one of those lines. False when it isn't one.
pub(crate) fn detail(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, action: &str) -> bool {
    let Some(pc) = u.person.and_then(|i| u.contacts.get(i)).cloned() else {
        return false;
    };
    let lookup = pc.lookup.clone();
    match action.split_once(':').unwrap_or((action, "")) {
        ("sim", number) => {
            let ids: Vec<String> = phone.sims().into_iter().map(|(id, _)| id).collect();
            let next = people::next_sim(people::sim_for(&u.k, number).as_deref(), &ids);
            let cc = phone.country_code();
            people::set_sim(&mut u.k, number, &cc, next.as_deref());
            crate::save(phone, u);
            reopen(win, phone, u, &lookup);
        }
        ("checkin", _) => checkin_menu(win, u, false),
        ("look", _) => look_menu(win, u),
        ("ringtone", _) => {
            let id = pc.contact.id.clone();
            phone.pick_sound(
                true,
                pc.contact.ringtone.clone(),
                Box::new(move |got| {
                    let Some((uri, _)) = got else {
                        return;
                    };
                    later(move |win, phone, u| {
                        let at = format!("{}/{id}", talk_logic::rows::CONTACTS);
                        if phone.update(&at, &talk_logic::rows::ringtone_values(Some(&uri))) {
                            say(win, &w("talk_saved"));
                        } else {
                            say(win, &w("talk_not_saved"));
                        }
                        reopen(win, phone, u, &lookup);
                    });
                }),
            );
        }
        ("msg_sound", _) => {
            let Some(first) = pc.contact.phones.first() else {
                return true;
            };
            let key = talk::extras::person_key(&first.value);
            let label = pc.contact.display(false);
            pick_message_sound(phone, u, key, label, Some(lookup));
        }
        ("emergency", _) => {
            set_emergency(win, phone, u, &lookup, !people::is_emergency(&pc.contact))
        }
        // Share with a QR code (Plenty Core 0.34.7's QR over everything; Back or Done closes it)
        ("qr", _) => {
            let card = talk::vcard::compact(&pc.contact);
            if !crate::open_qr(win, &pc.contact.display(false), &card, &w("talk_qr_hint")) {
                say(win, &w("talk_qr_too_big"));
            }
        }
        _ => return false,
    }
    true
}

/// Android's sound picker for a person's or group's message sound (`key` `p:…` or `g:…`).
fn pick_message_sound(
    phone: &dyn AppPhone,
    u: &Ui,
    key: String,
    label: String,
    reopen_at: Option<String>,
) {
    let current = talk::extras::sounds(&sounds_text(u))
        .into_iter()
        .find(|s| s.key == key)
        .and_then(|s| s.uri);
    phone.pick_sound(
        false,
        current,
        Box::new(move |got| {
            let Some((uri, _)) = got else {
                return;
            };
            later(move |win, phone, u| {
                let text = talk::extras::set_sound(&sounds_text(u), &key, &label, Some(&uri));
                set_sounds(phone, u, text);
                say(win, &w("talk_saved"));
                match &reopen_at {
                    Some(l) => reopen(win, phone, u, l),
                    None => refresh(win, phone, u),
                }
            });
        }),
    );
}

/// Puts someone in the emergency contacts' group (made in their own account when it isn't there yet, as 0.20.4), or
/// takes them out; after adding, offers the phone's own emergency information too.
pub(crate) fn set_emergency(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    lookup: &str,
    on: bool,
) {
    let Some(pc) = person_index(u, lookup)
        .and_then(|i| u.contacts.get(i))
        .cloned()
    else {
        return;
    };
    let rows = phone
        .query(&talk_logic::rows::groups_query())
        .unwrap_or_default();
    let text = |r: &plenty_shell::rows::Row, k: &str| match r.get(k) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let named: Vec<(i64, String)> = rows
        .iter()
        .filter(|r| text(r, "deleted") != "1")
        .filter(|r| {
            text(r, "title")
                .trim()
                .eq_ignore_ascii_case(people::EMERGENCY)
        })
        .map(|r| (text(r, "_id").parse().unwrap_or(0), text(r, "account_name")))
        .filter(|(id, _)| *id > 0)
        .collect();
    let mut ops = Vec::new();
    if on {
        let gid = match named.iter().find(|(_, a)| *a == pc.contact.source) {
            Some((id, _)) => Some(*id),
            None => phone
                .insert_uri(
                    talk_logic::rows::GROUPS,
                    &talk_logic::rows::group_values(
                        people::EMERGENCY,
                        &pc.contact.source,
                        &pc.account_type,
                    ),
                )
                .and_then(|at| at.rsplit('/').next().and_then(|x| x.parse().ok())),
        };
        let Some(gid) = gid else {
            say(win, &w("talk_not_saved"));
            return;
        };
        ops.extend(talk_logic::rows::membership_ops(&pc.raw, gid, true));
    } else {
        for (id, _) in &named {
            ops.extend(talk_logic::rows::membership_ops(&pc.raw, *id, false));
        }
    }
    if !phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
        phone.ask(&["android.permission.WRITE_CONTACTS"]);
        say(win, &w("talk_not_saved"));
        return;
    }
    if win.get_screen() == crate::screen::CONTACT {
        reopen(win, phone, u, lookup);
    } else {
        crate::load_contacts(phone, u);
        refresh(win, phone, u);
    }
    if on {
        crate::shared_rows::ask(
            win,
            &w("talk_emergency_lock_title"),
            &w("talk_emergency_lock_text"),
            &w("talk_emergency_lock_open"),
            &w("talk_not_now"),
            |_win, phone, _u| phone.open_system("emergency_info"),
        );
    } else {
        say(win, &w("talk_emergency_taken_off"));
    }
}

// ---------------------------------------------------------------- lists

/// The lists this module fills.
pub(crate) fn page(
    phone: &dyn AppPhone,
    u: &mut Ui,
    which: &str,
    about: &str,
    when: &dyn Fn(i64) -> String,
) -> Option<talk_logic::lists::ListPage> {
    let surname = u.k.on("start_name_with_surname");
    Some(match which {
        kind::SCHEDULED => list(u, when),
        kind::SCHEDULED_ALL => {
            u.k.reread(scheduled::FILE);
            let all = scheduled::all(&u.k);
            let names = |n: &str| u.name_for(n);
            talk_logic::lists::scheduled_all(&all, &names, when)
        }
        kind::GROUP_NAMES => {
            let named = talk_logic::texting::group_names(&u.k);
            let names = |n: &str| u.name_for(n);
            talk_logic::lists::group_names(&u.convs, &named, &names)
        }
        kind::DUPLICATES => {
            let groups = doubled_up(u);
            let page = talk_logic::lists::duplicates(&u.contacts, &groups, surname);
            DUPS.with(|d| *d.borrow_mut() = groups);
            page
        }
        // Contact cleanup suggestions (T16)
        talk_logic::tidy::KIND => {
            let n = doubled_up(u).len();
            DOUBLED.with(|d| d.set(n));
            let counts = talk_logic::tidy::counts(&u.contacts, n, &phone.country_code());
            talk_logic::tidy::page(&counts, "")
        }
        talk_logic::tidy::KIND_LIST => {
            talk_logic::tidy::list(about, &u.contacts, &phone.country_code(), surname)
        }
        kind::DUPLICATE_KEEP => {
            let gi: usize = about.parse().ok()?;
            let group = DUPS.with(|d| d.borrow().get(gi).cloned())?;
            talk_logic::lists::duplicate_keep(&u.contacts, &group, gi, surname)
        }
        kind::EMERGENCY => talk_logic::lists::emergency(&u.contacts, surname, u.f.calls()),
        kind::CHECKINS => talk_logic::lists::checkins(&u.contacts, &u.k, surname),
        kind::SOUNDS => talk_logic::lists::sounds(&talk::extras::sounds(&sounds_text(u))),
        kind::MUTED => {
            let text = match u.k.get(talk::settings::MESSAGE_EXTRAS, "muted") {
                Some(serde_json::Value::String(s)) => s,
                _ => String::new(),
            };
            let muted = talk::extras::muted(&text, phone.now());
            let names = |n: &str| u.name_for(n);
            talk_logic::lists::muted(&u.convs, &muted, &names, when)
        }
        _ => return None,
    })
}

/// Buttons on those lists (and Mute's choice). False when it isn't one of theirs.
pub(crate) fn list_act(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    verb: &str,
    arg: &str,
) -> bool {
    if act(win, phone, u, verb, arg) {
        return true;
    }
    match verb {
        "checkin_set" => checkin_set(win, phone, u, arg),
        "look_on" | "look_glow" | "look_colour" => look_set(win, phone, u, verb, arg),
        "look_part" => look_colours(win, u, arg),
        "checkin_off" => {
            talk_logic::checkin::remove(&mut u.k, arg, phone.now());
            crate::save(phone, u);
            plan(phone, u);
            refresh(win, phone, u);
        }
        "scheduled" => crate::lists::open(win, phone, u, kind::SCHEDULED, arg),
        // Settings › Texts › Group names' Name this group (0.25.3): the same box as a conversation's
        "group_name" => crate::menus::name_group(win, u, arg),
        "dup" => crate::lists::open(win, phone, u, kind::DUPLICATE_KEEP, arg),
        // Contact cleanup (T16): not the same person, kept so they're never suggested again
        "not_same" => {
            let looks: Vec<String> = arg
                .parse::<usize>()
                .ok()
                .and_then(|gi| DUPS.with(|d| d.borrow().get(gi).cloned()))
                .unwrap_or_default()
                .iter()
                .filter_map(|i| u.contacts.get(*i).map(|c| c.lookup.clone()))
                .collect();
            if looks.len() >= 2 {
                talk_logic::tidy::not_same(&mut u.k, &looks);
                crate::save(phone, u);
                count_doubled(u);
                say(win, &w("talk_not_same_kept"));
            }
            crate::lists::open(win, phone, u, kind::DUPLICATES, "");
        }
        "tidy_open" if arg == "doubled" => crate::lists::open(win, phone, u, kind::DUPLICATES, ""),
        "tidy_open" => crate::lists::open(win, phone, u, talk_logic::tidy::KIND_LIST, arg),
        "tidy_later" => {
            u.k.set(
                talk::settings::MAIN,
                talk_logic::tidy::SEEN,
                serde_json::json!(phone.now()),
            );
            crate::save(phone, u);
            say(win, &w("talk_tidy_later_done"));
        }
        "keep" => merge(win, phone, u, arg),
        "emergency_info" => phone.open_system("emergency_info"),
        "emergency_off" => set_emergency(win, phone, u, arg, false),
        "sound_change" => {
            let label = talk::extras::sounds(&sounds_text(u))
                .into_iter()
                .find(|s| s.key == arg)
                .map(|s| s.label)
                .unwrap_or_default();
            pick_message_sound(phone, u, arg.to_string(), label, None);
        }
        "sound_remove" => {
            let text = talk::extras::set_sound(&sounds_text(u), arg, "", None);
            set_sounds(phone, u, text);
            refresh(win, phone, u);
        }
        "sound_group" => pick_message_sound(
            phone,
            u,
            talk::extras::group_key(arg),
            arg.to_string(),
            None,
        ),
        "mute_ask" => {
            let thread = arg.to_string();
            let hours = [1, 2, 6, 12, 24];
            let mut options: Vec<String> = hours
                .iter()
                .map(|h| {
                    if *h == 1 {
                        w("talk_mute_hour")
                    } else {
                        fill("talk_mute_hours", &[&h.to_string()])
                    }
                })
                .collect();
            options.push(w("talk_mute_always"));
            crate::shared_rows::choose(win, &w("talk_mute"), options, move |win, phone, u, i| {
                let h = hours.get(i).copied().unwrap_or(-1);
                crate::lists::act(win, phone, u, &format!("mute:{thread}:{h}"));
            });
        }
        _ => return false,
    }
    true
}

/// Merges a group of duplicates into the one kept (`<group>:<place>`): every number, email, address and more copied
/// in, the others to the bin (0.20.4's `Duplicates.merge`).
fn merge(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, arg: &str) {
    let mut parts = arg.split(':');
    let (Some(gi), Some(ki)) = (
        parts.next().and_then(|x| x.parse::<usize>().ok()),
        parts.next().and_then(|x| x.parse::<usize>().ok()),
    ) else {
        return;
    };
    let Some(group) = DUPS.with(|d| d.borrow().get(gi).cloned()) else {
        return;
    };
    let Some(kept) = u.contacts.get(ki).cloned() else {
        return;
    };
    let others: Vec<crate::PhoneContact> = group
        .iter()
        .filter(|i| **i != ki)
        .filter_map(|i| u.contacts.get(*i).cloned())
        .collect();
    let refs: Vec<&talk::records::Contact> = others.iter().map(|c| &c.contact).collect();
    let merged = talk::duplicates::merge(&kept.contact, &refs);
    let Some(raw) = kept.raw.first() else {
        return;
    };
    let groups: std::collections::BTreeMap<String, i64> = phone
        .query(&talk_logic::rows::groups_query())
        .map(|r| talk_logic::rows::groups_from_rows(&r))
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| (name, id))
        .collect();
    let ops = talk_logic::rows::update_ops(raw, &talk_logic::edit::tidy(&merged), &groups);
    if !phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
        phone.ask(&["android.permission.WRITE_CONTACTS"]);
        say(win, &w("talk_not_saved"));
        return;
    }
    crate::load_contacts(phone, u);
    for o in &others {
        if let Some(i) = person_index(u, &o.lookup) {
            crate::more::delete_contact(win, phone, u, i);
        }
    }
    say(win, &w("talk_duplicates_merged"));
    crate::lists::open(win, phone, u, kind::DUPLICATES, "");
}

/// The duplicate groups still to decide (the ones said not to be the same taken out).
fn doubled_up(u: &Ui) -> Vec<Vec<usize>> {
    let all: Vec<talk::records::Contact> = u.contacts.iter().map(|c| c.contact.clone()).collect();
    talk_logic::tidy::still_doubled(&u.k, &u.contacts, talk::duplicates::find(&all))
}

/// Counts what looks doubled up, for the banner (T16): once each time the contacts are read.
pub(crate) fn count_doubled(u: &Ui) {
    let n = if u.k.on(talk_logic::tidy::SUGGEST) {
        doubled_up(u).len()
    } else {
        0
    };
    DOUBLED.with(|d| d.set(n));
}

/// The banner on Contacts (T16): its title and line, when it shows.
pub(crate) fn tidy_banner(phone: &dyn AppPhone, u: &Ui) -> Option<(String, String)> {
    let n = DOUBLED.with(std::cell::Cell::get);
    talk_logic::tidy::banner(&u.k, n, phone.now()).then(|| talk_logic::tidy::banner_words(n))
}

/// Tidy up (T16): seeing it counts as seeing the banner, which comes back in a while.
pub(crate) fn open_tidy(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    u.k.set(
        talk::settings::MAIN,
        talk_logic::tidy::SEEN,
        serde_json::json!(phone.now()),
    );
    crate::save(phone, u);
    crate::lists::open(win, phone, u, talk_logic::tidy::KIND, "");
}

// ---------------------------------------------------------------- Settings rows

/// The apps' own Settings rows that open something here. False when it isn't one.
pub(crate) fn settings_action(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    id: &str,
) -> bool {
    match id {
        "emergency_contacts" => crate::lists::open(win, phone, u, kind::EMERGENCY, ""),
        "checkin_people" => crate::lists::open(win, phone, u, kind::CHECKINS, ""),
        "find_duplicates" => crate::lists::open(win, phone, u, kind::DUPLICATES, ""),
        talk_logic::tidy::KIND => open_tidy(win, phone, u),
        "sounds" => crate::lists::open(win, phone, u, kind::SOUNDS, ""),
        "muted" => crate::lists::open(win, phone, u, kind::MUTED, ""),
        // their homes in Settings (0.25.3), so Simple mode can move them out of a conversation's ⋮
        kind::SCHEDULED_ALL => crate::lists::open(win, phone, u, kind::SCHEDULED_ALL, ""),
        kind::GROUP_NAMES => crate::lists::open(win, phone, u, kind::GROUP_NAMES, ""),
        "android_notifications" => phone.open_system("notifications"),
        "full_screen" => phone.open_full_screen_page(),
        "birthdays" => {
            // Calendar reads birthdays straight from the contacts: there's nothing to copy (0.20.4)
            match people::CALENDARS.iter().find(|p| phone.has_app(p)) {
                Some(app) => {
                    let app = app.to_string();
                    crate::shared_rows::ask(
                        win,
                        &w("talk_birthdays"),
                        &w("talk_birthdays_how"),
                        &w("talk_birthdays_open"),
                        &w("cancel"),
                        move |_w, phone, _u| phone.open_app(&app),
                    );
                }
                None => crate::shared_rows::ask(
                    win,
                    &w("talk_birthdays"),
                    &w("talk_birthdays_get"),
                    &w("talk_birthdays_get_button"),
                    &w("cancel"),
                    |_w, phone, _u| phone.open_link(people::APPS_SITE),
                ),
            }
        }
        "app_lock" => {
            let lock = talk_logic::pages::lock(&u.k);
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            crate::open_lock(win, purpose, &lock);
        }
        _ => return false,
    }
    true
}
