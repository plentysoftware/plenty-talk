//! The list screens (Voicemail, handover §5.12, and the §5.16 screens) on the window's one list screen: what's in
//! them comes from `talk_logic::lists`; this shows them and carries out what their buttons say (`call:<number>`,
//! `vm_play:<id>`…).

use slint::SharedString;
use talk::records::Contact;
use talk_logic::lists::{self, kind, ListPage};
use talk_logic::rows::Conversation;
use talk_logic::{fill, w as tw};

use crate::{
    model, screen, AppPhone, HeaderShortcut, HistoryDay, HistoryItem, ItemLine, TalkWindow, Ui,
};

/// The list on screen and what it was opened for.
#[derive(Default)]
pub(crate) struct Listing {
    page: ListPage,
    back_to: i32,
    /// The thread, group name or call line it's about.
    pub(crate) about: String,
    /// The contacts of a .vcf being viewed.
    pub vcard: Vec<Contact>,
    /// The call a note is being written for: (call id, start).
    note_for: Option<(String, i64)>,
    /// Select calls: the call lines picked (places in the call list).
    picked: Vec<usize>,
    /// A call's page: each day's rows as places in the page's items (0.24.9, Plenty Core's HistoryList).
    history_at: Vec<Vec<usize>>,
}

impl Listing {
    /// The kind of list on screen.
    pub fn kind(&self) -> String {
        self.page.kind.clone()
    }
}

fn when(phone: &dyn AppPhone) -> impl Fn(i64) -> String + '_ {
    move |at: i64| {
        let now = phone.now();
        let off = phone.offset(at);
        format!(
            "{} {}",
            crate::day_label(at, now, off),
            crate::time_label(at, off)
        )
    }
}

/// A moment as the lists say it ("Today 6:00 pm").
pub(crate) fn when_words(phone: &dyn AppPhone, at: i64) -> String {
    when(phone)(at)
}

fn show(win: &TalkWindow, u: &mut Ui, page: ListPage) {
    // each heading starts a card of rows, which ends before the next heading (0.24.8)
    let heads: Vec<bool> = page.items.iter().map(|it| !it.head.is_empty()).collect();
    let items: Vec<ItemLine> = page
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let (initial, colour, ink) = crate::person_line(u, &it.number, &it.person);
            let a = |i: usize| -> SharedString {
                it.actions
                    .get(i)
                    .map(|x| x.0.clone())
                    .unwrap_or_default()
                    .into()
            };
            ItemLine {
                title: it.title.clone().into(),
                line: it.line.clone().into(),
                note: it.note.clone().into(),
                initial: initial.into(),
                colour,
                ink,
                person: !it.person.is_empty(),
                head: it.head.clone().into(),
                unread: it.unread,
                a1: a(0),
                a2: a(1),
                a3: a(2),
                a4: a(3),
                danger_last: it.danger_last,
                danger: it.danger,
                first: i == 0 || heads.get(i).copied().unwrap_or(false),
                last: heads.get(i + 1).copied().unwrap_or(true),
            }
        })
        .collect();
    win.set_list_title(page.title.clone().into());
    win.set_list_search_hint(page.search_hint.clone().into());
    win.set_list_header(page.header.clone().into());
    win.set_list_header_action(
        page.header_action
            .as_ref()
            .map(|a| plenty_ui::words::no_lone_word(&a.0))
            .unwrap_or_default()
            .into(),
    );
    win.set_list_add_hint(page.add_hint.clone().into());
    win.set_list_add_label(page.add_label.clone().into());
    win.set_list_note(page.note.clone().into());
    win.set_list_empty(plenty_ui::words::no_lone_word(&page.empty).into());
    // a call's page: its calls in Plenty Core's HistoryList, by day (0.24.9, handover page 72)
    let days = history_days(u, &page);
    u.more.list.history_at = days.iter().map(|(_, _, at)| at.clone()).collect();
    let items = if days.is_empty() { items } else { Vec::new() };
    win.set_list_items(model(items));
    let mut history = Vec::new();
    for (label, rows, _) in days {
        history.push(HistoryDay {
            label: label.into(),
            rows: model(rows),
        });
    }
    win.set_list_history(model(history));
    // a call's page (TD-01): its header card and its ⋮
    match &page.card {
        Some(card) => {
            let (initial, colour, ink) = crate::person_line(u, &card.number, &card.person);
            win.set_list_card_name(card.name.clone().into());
            win.set_list_card_line(card.line.clone().into());
            win.set_list_card_initial(initial.into());
            win.set_list_card_colour(colour);
            win.set_list_card_ink(ink);
            win.set_list_shortcuts(model(
                card.shortcuts
                    .iter()
                    .map(|s| HeaderShortcut {
                        icon: crate::icon(&s.icon),
                        label: s.label.clone().into(),
                    })
                    .collect(),
            ));
            win.set_list_card_shown(true);
        }
        None => {
            win.set_list_card_shown(false);
            win.set_list_shortcuts(model(Vec::new()));
        }
    }
    win.set_list_has_menu(!page.menu.is_empty());
    u.more.list.page = page;
    crate::mark_beside(win);
    win.set_screen(screen::LIST);
}

/// Opens a list (remembering where Back goes).
pub(crate) fn open(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, which: &str, about: &str) {
    // Back's trail (0.24.7): a list already on it is gone back to
    crate::arrive(win, u, &crate::nav::Step::List(which.into(), about.into()));
    let here = win.get_screen();
    if here != screen::LIST {
        u.more.list.back_to = here;
    }
    u.more.list.about = about.to_string();
    if which == kind::SELECT_CALLS {
        u.more.list.picked.clear();
    }
    win.set_list_search(SharedString::new());
    win.set_list_add_text(SharedString::new());
    refresh(win, phone, u, which);
}

/// The list in front, as Back's trail keeps it.
pub(crate) fn here(u: &Ui) -> crate::nav::Step {
    crate::nav::Step::List(u.more.list.page.kind.clone(), u.more.list.about.clone())
}

/// A list on Back's trail opened again as it was (where its own Back goes is kept).
pub(crate) fn open_again(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    which: &str,
    about: &str,
) {
    u.more.list.about = about.to_string();
    win.set_list_search(SharedString::new());
    refresh(win, phone, u, which);
}

/// The list last shown, shown again (Back from a contact or a conversation opened from it).
pub(crate) fn show_again(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let which = u.more.list.page.kind.clone();
    refresh(win, phone, u, &which);
}

/// Whether a conversation is archived.
pub(crate) fn is_archived(u: &Ui, thread: i64) -> bool {
    archived(u).contains(&thread)
}

/// One of the texts' extras kept as text (`muted`, `sounds`).
pub(crate) fn extras(u: &Ui, key: &str) -> String {
    extras_text(u, key)
}

fn archived(u: &Ui) -> Vec<i64> {
    u.k.get(talk_logic::takeover::TEXTS_FILE, "archived")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn extras_text(u: &Ui, key: &str) -> String {
    match u.k.get(talk::settings::MESSAGE_EXTRAS, key) {
        Some(serde_json::Value::String(s)) => s,
        Some(v) => v.to_string(),
        None => String::new(),
    }
}

/// Blocked words, as 0.20.4 kept them (`blocked_keywords` in `Prefs`).
fn blocked_words(u: &Ui) -> Vec<String> {
    u.k.get(talk::settings::MAIN, "blocked_keywords")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// The snippets (0.25.8): the made-up examples until the person changes the list.
pub(crate) fn snippets(u: &Ui) -> Vec<String> {
    let kept = u.k.text(talk_logic::shortcuts::SNIPPETS);
    talk_logic::shortcuts::snippets_from(Some(&kept))
}

fn keep_snippets(phone: &dyn AppPhone, u: &mut Ui, list: &[String]) {
    u.k.set(
        talk::settings::MAIN,
        talk_logic::shortcuts::SNIPPETS,
        serde_json::Value::String(talk_logic::shortcuts::snippets_text(list)),
    );
    crate::save(phone, u);
}

fn keep_blocked_words(phone: &dyn AppPhone, u: &mut Ui, words: &[String]) {
    u.k.set(
        talk::settings::MAIN,
        "blocked_keywords",
        serde_json::json!(words),
    );
    crate::save(phone, u);
}

/// Deletes call lines (every call in each) from the call log; the next sync takes them from the other devices.
pub(crate) fn delete_lines(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    lines: &[usize],
) -> bool {
    let ids: Vec<String> = lines
        .iter()
        .filter_map(|i| u.lines.get(*i))
        .flat_map(|g| g.calls.iter().map(|c| c.id.clone()))
        .collect();
    if ids.is_empty() {
        return false;
    }
    // thousands (Clear call history, Select all): off the screen's thread, in batches, saying how far it's got (0.24.8)
    if ids.len() > 50 {
        let calls: Vec<crate::bulk::GoneCall> = lines
            .iter()
            .filter_map(|i| u.lines.get(*i))
            .flat_map(|g| g.calls.iter())
            .map(|c| {
                let title = u
                    .name_for(&c.number)
                    .unwrap_or_else(|| talk::numbers::format_au(&c.number));
                crate::bulk::GoneCall::of(c, title)
            })
            .collect();
        crate::bulk::delete_calls(win, phone, u, calls);
        return true;
    }
    // to the bin first when it's on (0.20.4: deleted calls wait 30 days)
    let mut binned = Vec::new();
    if u.k.on("use_recycle_bin") {
        for c in lines
            .iter()
            .filter_map(|i| u.lines.get(*i))
            .flat_map(|g| g.calls.iter())
        {
            let title = u
                .name_for(&c.number)
                .unwrap_or_else(|| talk::numbers::format_au(&c.number));
            binned.extend(talk_logic::bin::put(
                &u.k,
                talk_logic::bin::kind::CALL,
                &c.id,
                &title,
                serde_json::json!({
                    "uri": "content://call_log/calls",
                    "values": { "number": c.number, "type": c.kind, "date": c.start, "duration": c.duration, "new": 0 }
                }),
                phone.now(),
            ));
        }
    }
    if !phone.delete_calls(&ids) {
        for b in &binned {
            let _ = talk_logic::bin::forget(&u.k, b);
        }
        done(win, "talk_calls_not_deleted");
        return false;
    }
    crate::load_calls(phone, u);
    win.set_undo_label(SharedString::new());
    win.set_message(talk_logic::bulk::calls_deleted(ids.len()).into());
    true
}

/// Clears the whole call history (Settings › Calls and dialpad › Clear call history, after the question).
pub(crate) fn clear_calls(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let all: Vec<usize> = (0..u.lines.len()).collect();
    delete_lines(win, phone, u, &all);
}

/// The quick replies: 0.20.4's five until the person changes the list.
pub(crate) fn replies(u: &Ui) -> Vec<String> {
    u.k.quick_replies()
}

fn conversation(u: &Ui, thread: &str) -> Option<Conversation> {
    let t: i64 = thread.parse().ok()?;
    u.convs.iter().find(|c| c.thread == t).cloned()
}

/// Shows list `which` again from what's there now.
pub(crate) fn refresh(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, which: &str) {
    // an act from a menu on another screen (a conversation's or a contact's ⋮): no list to show again
    if which.is_empty() {
        return;
    }
    let about = u.more.list.about.clone();
    let query = win.get_list_search().to_string();
    // scheduled texts may have gone in the background
    u.k.reread(talk_logic::scheduled::FILE);
    u.k.reread(talk_logic::wordings::FILE);
    let names = |n: &str| u.name_for(n);
    // a conversation's photos, links and files (T2) draw their grid above the list; no other list has one
    if which != kind::MEDIA {
        crate::media::clear(win);
    }
    if which != talk_logic::stats::KIND {
        crate::stats::clear(win);
    }
    let page = match which {
        talk_logic::stats::KIND => crate::stats::page(win, phone, u),
        kind::MEDIA => {
            let thread = about.parse::<i64>().unwrap_or(0);
            let (links, files) = crate::media::gather(win, phone, thread);
            lists::media(&links, &files, &when(phone))
        }
        kind::VOICEMAIL => {
            let msgs = phone
                .query(&lists::voicemail_query())
                .map(|r| lists::voicemails_from_rows(&r))
                .unwrap_or_default();
            let kept = |id: &str| {
                u.k.get("plenty_voicemail", id)
                    .and_then(|v| v.as_str().map(str::to_string))
            };
            // the carrier's voicemail and missed-call texts (0.24.8), where there's no visual voicemail
            let offset = |at: i64| phone.offset(at);
            // and the wordings that aren't built in (TALK-06): taught here, or from Plenty's list online
            let more = talk_logic::wordings::more(&u.k);
            let hints = talk_logic::wordings::hints(&more);
            let notices = phone
                .query(&lists::notices_query(&hints))
                .map(|r| lists::notices_from_rows(&r, &offset, &more))
                .unwrap_or_default();
            lists::voicemail(
                &phone.voicemail(),
                &phone.carrier(),
                &msgs,
                &notices,
                &kept,
                &names,
                &when(phone),
                &query,
            )
        }
        kind::CALL_DETAILS => {
            let Some(g) = about.parse::<usize>().ok().and_then(|i| u.lines.get(i)) else {
                return;
            };
            let number = g.first().map(|c| c.number.clone()).unwrap_or_default();
            let title = if talk::numbers::hidden(&number) {
                tw("talk_hidden_number")
            } else {
                u.name_for(&number)
                    .unwrap_or_else(|| talk::numbers::format_au(&number))
            };
            let note = |id: &str, start: i64| talk::notes::note(&u.k.notes, id, start);
            let blocked = phone.blocked().unwrap_or_default();
            let digits = talk::numbers::digits(&number);
            let known = u.contacts.iter().find(|c| {
                c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::same(&p.value, &number))
            });
            let cc = phone.country_code();
            let v = talk_logic::answers::scam_verdict(&u.k, &cc, &number, known.is_some());
            let can = lists::DetailsCan {
                contact: known.map(|c| c.lookup.clone()),
                blocked: blocked.iter().any(|b| talk::numbers::same(b, &number)),
                reported: !digits.is_empty() && u.k.scam_own().reported.contains(&digits),
                verdict: talk_logic::answers::verdict_words(&v),
                line: about.parse().unwrap_or(0),
                calls: u.f.calls(),
                // TALK-05: no Text for a hidden, international or flagged number
                texts: u.f.texting() && talk_logic::answers::can_text_back(&number, &cc, &v),
            };
            lists::call_details(g, &title, &note, &when(phone), &can)
        }
        kind::SELECT_CALLS => {
            let picked = u.more.list.picked.clone();
            let title_of = |n: &str| u.name_for(n).unwrap_or_else(|| talk::numbers::format_au(n));
            lists::select_calls(&u.lines, &picked, &title_of, &when(phone))
        }
        kind::BLOCKED_WORDS => lists::blocked_words(&blocked_words(u)),
        kind::SNIPPETS => lists::snippets(&snippets(u)),
        talk_logic::block_rules::KIND => talk_logic::block_rules::page(&u.k, u.f.texting()),
        talk_logic::phone_menus::KIND => {
            let names = |n: &str| u.name_for(n);
            talk_logic::phone_menus::page(&u.k, &names)
        }
        talk_logic::gifts::KIND => {
            let about = u.more.list.about.clone();
            let name = u
                .contacts
                .iter()
                .find(|c| c.lookup == about)
                .map(|c| c.contact.display(false))
                .unwrap_or_default();
            talk_logic::gifts::page(&u.k, &about, &name, &when(phone))
        }
        kind::PIN_PICK => crate::people::pin_pick(u, &query),
        kind::CARD_PICK => crate::people::card_pick(u, &query),
        kind::SPEED_PICK => crate::people::speed_pick(u, &query, &about),
        kind::ADD_TO => crate::people::add_to_pick(u, &query, &about),
        kind::CONFERENCE => {
            let now = phone.calls_now();
            let members: Vec<lists::Member> = now
                .calls
                .iter()
                .filter(|c| !c.parent.is_empty() && c.state != "ended")
                .map(|c| lists::Member {
                    id: c.id.clone(),
                    title: u
                        .name_for(&c.number)
                        .unwrap_or_else(|| talk::numbers::format_au(&c.number)),
                    number: c.number.clone(),
                    can_split: true,
                })
                .collect();
            lists::conference(&members)
        }
        kind::ARCHIVED => lists::archived(&u.convs, &archived(u), &names, &when(phone)),
        kind::CONVERSATION => {
            let Some(c) = conversation(u, &about).or_else(|| u.thread.clone()) else {
                return;
            };
            let muted = talk::extras::muted(&extras_text(u, "muted"), phone.now())
                .get(&c.thread)
                .copied();
            let blocked = phone.blocked().unwrap_or_default();
            let is_blocked = |n: &str| blocked.iter().any(|b| talk::numbers::same(b, n));
            let waiting = talk_logic::scheduled::for_conversation(&u.k, c.thread, &c.numbers).len();
            // This is a scam and Contact for someone texting on their own
            let (reported, contact) = match c.numbers.as_slice() {
                [n] => {
                    let d = talk::numbers::digits(n);
                    let reported = !d.is_empty() && u.k.scam_own().reported.contains(&d);
                    (reported, u.contact_for(n).map(|pc| pc.lookup.clone()))
                }
                _ => (false, None),
            };
            let can = lists::ConversationCan {
                muted_until: muted,
                archived: archived(u).contains(&c.thread),
                // 0.20.4's pin to the top of Messages
                pinned: talk_logic::pages::pinned_conversations(&u.k).contains(&c.thread),
                reported,
                calls: u.f.calls(),
                scheduled: waiting,
                contact,
            };
            lists::conversation_details(&c, &names, &is_blocked, &when(phone), &can)
        }
        kind::NEW_CONVERSATION => {
            lists::new_conversation(&u.contacts, &query, u.k.on("start_name_with_surname"))
        }
        kind::GROUP => {
            let mut page = lists::group(
                &about,
                &u.contacts,
                u.k.on("start_name_with_surname"),
                u.f.texting(),
            );
            // the group's own message sound (0.20.4's Sounds for people and groups)
            if u.f.texting() {
                let sounds = extras_text(u, "sounds");
                let key = talk::extras::group_key(&about);
                let has = talk::extras::sounds(&sounds).iter().any(|s| s.key == key);
                page.items.push(talk_logic::lists::Item {
                    title: tw("talk_message_sound"),
                    line: tw(if has {
                        "talk_sound_group_own"
                    } else {
                        "talk_usual_sound"
                    }),
                    tap: format!("sound_group:{about}"),
                    ..talk_logic::lists::Item::default()
                });
            }
            page
        }
        kind::BLOCKED => {
            let b = phone.blocked();
            lists::blocked(b.as_deref().unwrap_or(&[]), b.is_some())
        }
        kind::TIMELINE => {
            let Some(c) = u.person.and_then(|i| u.contacts.get(i)).cloned() else {
                return;
            };
            let mut moments = Vec::new();
            for g in &u.lines {
                for call in &g.calls {
                    if c.contact
                        .phones
                        .iter()
                        .any(|p| talk::numbers::same(&p.value, &call.number))
                    {
                        moments.push(lists::Moment::Call(
                            call.id.clone(),
                            call.start,
                            call.kind,
                            talk::notes::note(&u.k.notes, &call.id, call.start),
                        ));
                    }
                }
            }
            for conv in &u.convs {
                if conv.numbers.len() == 1
                    && c.contact.phones.iter().any(|p| {
                        conv.numbers
                            .iter()
                            .any(|n| talk::numbers::same(&p.value, n))
                    })
                {
                    let texts = phone
                        .query(&talk_logic::rows::thread_texts_query(conv.thread))
                        .map(|r| talk_logic::rows::texts_from_rows(&r))
                        .unwrap_or_default();
                    for t in texts {
                        moments.push(lists::Moment::Text(t.date, t.kind != 1, t.body));
                    }
                }
            }
            let name = c.contact.display(u.k.on("start_name_with_surname"));
            lists::timeline(&name, &moments, &when(phone))
        }
        kind::VCARD => lists::vcard(&u.more.list.vcard),
        kind::SPEED_DIAL => lists::speed_dial(&u.k.text("speed_dial")),
        kind::QUICK_REPLIES => lists::quick_replies(&replies(u)),
        // a contact's Change history (0.25.4): the mirror's earlier versions, each with Bring back
        talk_logic::contact_history::KIND => {
            let Some(c) = u.contacts.iter().find(|c| c.lookup == about) else {
                return;
            };
            let versions = talk_logic::contact_history::versions(&u.k, &c.contact.id);
            let name = c.contact.display(u.k.on("start_name_with_surname"));
            talk_logic::contact_history::page(&name, &versions, &when(phone))
        }
        other => {
            let at = when(phone);
            match crate::people::page(phone, u, other, &about, &at) {
                Some(p) => p,
                None => return,
            }
        }
    };
    show(win, u, page);
}

fn done(win: &TalkWindow, key: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(tw(key).into());
}

/// Opens the conversation with `numbers` (a new one when there isn't one yet).
pub(crate) fn text_numbers(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    numbers: Vec<String>,
) {
    let found = u
        .convs
        .iter()
        .find(|c| {
            c.numbers.len() == numbers.len()
                && numbers
                    .iter()
                    .all(|n| c.numbers.iter().any(|x| talk::numbers::same(x, n)))
        })
        .cloned();
    let c = found.unwrap_or(Conversation {
        thread: 0,
        numbers,
        ..Conversation::default()
    });
    crate::open_conversation(win, phone, u, c);
}

pub(crate) fn set_archived(phone: &dyn AppPhone, u: &mut Ui, thread: i64, on: bool) {
    set_archived_many(phone, u, &[thread], on);
}

/// Archives or brings back several conversations, kept once.
pub(crate) fn set_archived_many(phone: &dyn AppPhone, u: &mut Ui, threads: &[i64], on: bool) {
    let mut a = archived(u);
    a.retain(|t| !threads.contains(t));
    if on {
        a.extend_from_slice(threads);
    }
    u.k.set(
        talk_logic::takeover::TEXTS_FILE,
        "archived",
        serde_json::json!(a),
    );
    crate::save(phone, u);
}

/// Voicemail's Turn into words: on the phone, with the speech model (downloaded once, when the person says yes).
fn words(win: &TalkWindow, phone: &dyn AppPhone, id: &str) {
    if !phone.can_transcribe() {
        done(win, "talk_words_cant");
        return;
    }
    let id = id.to_string();
    if phone.has_words_model() {
        write_down(win, phone, id);
        return;
    }
    crate::shared_rows::ask(
        win,
        &tw("talk_words_model_title"),
        &fill(
            "talk_words_model_body",
            &[&talk_logic::speech::megabytes(
                talk_logic::speech::MODEL.bytes,
            )],
        ),
        &tw("talk_words_download"),
        &tw("talk_not_now"),
        move |win, phone, _u| {
            done(win, "talk_words_downloading");
            phone.fetch_words_model(Box::new(move |r| {
                let _ = slint::invoke_from_event_loop(move || {
                    crate::more::with_app(|win, phone, _u| match r {
                        Ok(()) => write_down(win, phone, id),
                        Err(e) => {
                            win.set_undo_label(SharedString::new());
                            win.set_message(e.into());
                        }
                    });
                });
            }));
        },
    );
}

/// The message written down now; its words are kept with it, as 0.20.4 kept them.
fn write_down(win: &TalkWindow, phone: &dyn AppPhone, id: String) {
    done(win, "talk_words_working");
    let uri = format!("{}/{id}", lists::VOICEMAIL_URI);
    phone.words_of(
        &uri,
        Box::new(move |r| {
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    let said = match r {
                        Ok(words) => {
                            u.k.set(
                                talk_logic::speech::WORDS_FILE,
                                &id,
                                serde_json::json!(words),
                            );
                            crate::save(phone, u);
                            tw("talk_words_done")
                        }
                        Err(e) => e,
                    };
                    if win.get_screen() == screen::LIST && u.more.list.page.kind == kind::VOICEMAIL
                    {
                        refresh(win, phone, u, kind::VOICEMAIL);
                    }
                    win.set_undo_label(SharedString::new());
                    win.set_message(said.into());
                });
            });
        }),
    );
}

/// Carries out an act (a button, a tap).
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, what: &str) {
    // the list shown again after an act only when it's the list on screen (a menu elsewhere uses these acts too)
    let which = if win.get_screen() == screen::LIST {
        u.more.list.page.kind.clone()
    } else {
        String::new()
    };
    let (verb, arg) = what.split_once(':').unwrap_or((what, ""));
    match verb {
        "call" => crate::call(win, phone, u, arg),
        "text" => text_numbers(win, phone, u, vec![arg.to_string()]),
        "text_back" => crate::text_back(win, phone, u, arg),
        "text_all" => text_numbers(win, phone, u, arg.split(',').map(str::to_string).collect()),
        "email_all" => phone.open_link(&format!("mailto:{arg}")),
        "thread" => {
            if let Some(c) = conversation(u, arg) {
                crate::open_conversation(win, phone, u, c);
            }
        }
        "contact" => {
            if let Some(i) = u.contacts.iter().position(|c| c.lookup == arg) {
                crate::open_person(win, phone, u, i);
            }
        }
        "media" => open(win, phone, u, kind::MEDIA, arg),
        // statistics (T26): another period, or off (Settings › Calls turns them back on)
        "stats_period" => {
            u.k.set(
                talk::settings::MAIN,
                talk_logic::stats::PERIOD,
                serde_json::json!(arg),
            );
            crate::save(phone, u);
        }
        "stats_off" => {
            u.k.set(
                talk::settings::MAIN,
                talk_logic::stats::SHOWN,
                serde_json::json!(false),
            );
            crate::save(phone, u);
            back(win, phone, u);
            win.set_undo_label(SharedString::new());
            win.set_message(tw("talk_stats_off_done").into());
        }
        "open_link" => crate::media::link_tapped(win, phone, u, arg),
        "open_part" => crate::media::file_tapped(win, phone, arg),
        "vm_play" => {
            let uri = format!("{}/{arg}", lists::VOICEMAIL_URI);
            match phone.read_bytes(&uri, 32 * 1024 * 1024) {
                Some(bytes) if !bytes.is_empty() => {
                    let mut read = serde_json::Map::new();
                    read.insert("is_read".into(), serde_json::json!(1));
                    phone.update(&uri, &read);
                    if !phone.play_audio(
                        &format!("voicemail-{arg}.audio"),
                        &bytes,
                        &tw("talk_voicemail"),
                    ) {
                        done(win, "talk_voicemail_cant_play");
                    }
                    refresh(win, phone, u, &which);
                }
                // not on the phone yet: the carrier's voicemail app is asked for it (as 0.20.4)
                _ => {
                    phone.fetch_voicemail(&uri);
                    done(win, "talk_voicemail_fetching");
                }
            }
        }
        "vm_words" => words(win, phone, arg),
        "vm_delete" => {
            // marked deleted, so the carrier's copy goes too the next time Android syncs it (as 0.20.4)
            let mut v = serde_json::Map::new();
            v.insert("deleted".into(), serde_json::json!(1));
            phone.update(&format!("{}/{arg}", lists::VOICEMAIL_URI), &v);
            refresh(win, phone, u, &which);
        }
        "note" => {
            let mut parts = arg.splitn(2, ':');
            let id = parts.next().unwrap_or("").to_string();
            let start: i64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            win.set_note_title(tw("talk_note_for_call").into());
            win.set_note_hint(tw("talk_note_hint").into());
            win.set_note_text(
                talk::notes::note(&u.k.notes, &id, start)
                    .unwrap_or_default()
                    .into(),
            );
            u.more.list.note_for = Some((id, start));
            u.more.text_for = None;
            win.set_dialog(3);
        }
        "split" | "hangup" => {
            phone.act(arg, if verb == "split" { "split" } else { "end" }, "");
            refresh(win, phone, u, &which);
        }
        "archive" | "unarchive" => {
            if let Ok(t) = arg.parse() {
                set_archived(phone, u, t, verb == "archive");
            }
            refresh(win, phone, u, &which);
        }
        "block" => {
            done(win, crate::block_key(phone, &[arg]));
            refresh(win, phone, u, &which);
        }
        "unblock" => {
            let ok = phone.block(arg, false);
            done(
                win,
                if ok {
                    "talk_unblocked_done"
                } else {
                    "talk_blocked_needs_default"
                },
            );
            refresh(win, phone, u, &which);
        }
        "add_contact" => {
            crate::more::open_edit(win, phone, u, None);
            crate::more::prefill_number(win, u, arg);
        }
        "copy" => {
            phone.copy_text(&tw("talk_this_number"), arg);
            done(win, "talk_copied");
        }
        "scam" => {
            if u.k.report_scam(arg, phone.now()) {
                // a report takes back an earlier Not a scam
                let d = talk::numbers::digits(arg);
                u.k.not_scam.retain(|x| *x != d);
                crate::save(phone, u);
                done(win, "talk_scam_reported");
            } else {
                done(win, "talk_not_saved");
            }
            refresh(win, phone, u, &which);
        }
        "not_scam" => {
            u.k.mark_not_scam(arg, phone.now());
            crate::save(phone, u);
            done(win, "talk_scam_cleared");
            refresh(win, phone, u, &which);
        }
        "delete_calls" => {
            let line: usize = arg.parse().unwrap_or(usize::MAX);
            if delete_lines(win, phone, u, &[line]) {
                crate::show_tab(win, phone, u);
                win.set_screen(screen::TABS);
            }
        }
        "pick_call" => {
            if let Ok(i) = arg.parse::<usize>() {
                let picked = &mut u.more.list.picked;
                if picked.contains(&i) {
                    picked.retain(|x| *x != i);
                } else {
                    picked.push(i);
                }
            }
            refresh(win, phone, u, &which);
        }
        "delete_picked" => {
            let picked = std::mem::take(&mut u.more.list.picked);
            delete_lines(win, phone, u, &picked);
            refresh(win, phone, u, &which);
        }
        "reply_edit" => {
            if let Some(r) = arg
                .parse::<usize>()
                .ok()
                .and_then(|i| replies(u).get(i).cloned())
            {
                u.more.text_for = Some(format!("reply:{arg}"));
                win.set_note_title(tw("talk_change_reply").into());
                win.set_note_hint(tw("talk_new_reply").into());
                win.set_note_text(r.into());
                win.set_dialog(3);
            }
        }
        "add_to" => {
            open(win, phone, u, kind::ADD_TO, arg);
        }
        "add_number" => {
            let (lookup, number) = arg.split_once('|').unwrap_or((arg, ""));
            if let Some(i) = u.contacts.iter().position(|c| c.lookup == lookup) {
                u.person = Some(i);
                crate::more::open_edit(win, phone, u, Some(i));
                crate::more::add_number_to_edit(win, u, number);
            }
        }
        "speed_pick" => {
            open(win, phone, u, kind::SPEED_PICK, arg);
        }
        "speed_set" => {
            let mut parts = arg.splitn(2, ':');
            let key = parts.next().unwrap_or("");
            let number = parts.next().unwrap_or("");
            let names = |n: &str| u.name_for(n);
            if let Some(t) =
                lists::set_speed_dial(&u.k.text("speed_dial"), &format!("{key} {number}"), &names)
            {
                u.k.set(
                    talk::settings::MAIN,
                    "speed_dial",
                    serde_json::Value::String(t),
                );
                crate::save(phone, u);
            }
            open(win, phone, u, kind::SPEED_DIAL, "");
        }
        "delete_conv" => {
            crate::more::ask_confirm(
                win,
                format!("delete_conv:{arg}"),
                &tw("talk_delete_conversation"),
                &tw("talk_delete_conversation_body"),
                &tw("talk_delete"),
            );
        }
        "pin_conv" | "unpin_conv" => {
            if let Ok(t) = arg.parse::<i64>() {
                talk_logic::pages::pin_conversation(&mut u.k, t, verb == "pin_conv");
                crate::save(phone, u);
            }
            refresh(win, phone, u, &which);
        }
        // Block by prefix and country (T28)
        "rule_set" => {
            let (id, what) = arg.split_once('|').unwrap_or((arg, ""));
            if talk_logic::block_rules::change(&mut u.k, id, what) {
                crate::save(phone, u);
            }
            refresh(win, phone, u, &which);
        }
        "gift_tick" | "gift_untick" => {
            let about = u.more.list.about.clone();
            let occasion = (verb == "gift_tick").then(|| {
                let now = phone.now();
                let ((y, m, _), _) = talk_logic::scheduled::parts(now, phone.offset(now));
                let bday = u
                    .contacts
                    .iter()
                    .find(|c| c.lookup == about)
                    .and_then(|c| {
                        c.contact
                            .dates
                            .iter()
                            .find(|x| x.kind == talk::records::event_type::BIRTHDAY)
                    })
                    .and_then(|x| talk_logic::birthdays::date_of(&x.value))
                    .map(|(_, bm, _)| bm);
                talk_logic::gifts::occasion(bday, y, m)
            });
            if talk_logic::gifts::given(&mut u.k, &about, arg, occasion.as_deref()) {
                crate::save(phone, u);
            }
            refresh(win, phone, u, &which);
        }
        "gift_remove" => {
            let about = u.more.list.about.clone();
            if talk_logic::gifts::remove(&mut u.k, &about, arg, phone.now()) {
                crate::save(phone, u);
                done(win, "talk_gift_removed");
            }
            refresh(win, phone, u, &which);
        }
        "menu_remove" => {
            if talk_logic::phone_menus::remove(&mut u.k, arg, phone.now()) {
                crate::save(phone, u);
            }
            refresh(win, phone, u, &which);
        }
        "rule_remove" => {
            if talk_logic::block_rules::remove(&mut u.k, arg, phone.now()) {
                crate::save(phone, u);
                done(win, "talk_rule_removed");
            }
            refresh(win, phone, u, &which);
        }
        "rule_countries" => {
            u.k.set(
                talk::settings::MAIN,
                talk_logic::block_rules::COUNTRIES,
                serde_json::json!(arg),
            );
            crate::save(phone, u);
            refresh(win, phone, u, &which);
        }
        "snippet_copy" => {
            let list = snippets(u);
            if let Some(words) = arg.parse::<usize>().ok().and_then(|i| list.get(i)) {
                phone.copy_text(&talk_logic::w("talk_snippets"), words);
                win.set_message(talk_logic::w("talk_copied").into());
            }
        }
        "snippet_remove" => {
            let mut list = snippets(u);
            if let Ok(i) = arg.parse::<usize>() {
                if i < list.len() {
                    list.remove(i);
                }
            }
            keep_snippets(phone, u, &list);
            refresh(win, phone, u, &which);
        }
        "word_remove" => {
            let mut words = blocked_words(u);
            if let Ok(i) = arg.parse::<usize>() {
                if i < words.len() {
                    words.remove(i);
                }
            }
            keep_blocked_words(phone, u, &words);
            refresh(win, phone, u, &which);
        }
        "pin" => {
            crate::people::pin(win, phone, u, arg);
        }
        // a contact picked to send as a card: back to the conversation, then the look before it goes (0.25.8)
        "send_card" => {
            back(win, phone, u);
            crate::card_send::add(win, phone, u, arg);
        }
        "mute" => {
            let mut p = arg.split(':');
            let thread: i64 = p.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let hours: i64 = p.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let now = phone.now();
            let until = match hours {
                0 => 0,
                h if h < 0 => talk::extras::FOREVER,
                h => now + h * 3_600_000,
            };
            let text = talk::extras::set_muted(&extras_text(u, "muted"), thread, until, now);
            u.k.set(
                talk::settings::MESSAGE_EXTRAS,
                "muted",
                serde_json::Value::String(text),
            );
            crate::save(phone, u);
            refresh(win, phone, u, &which);
        }
        "blocked_files" => {
            let list = phone.blocked().unwrap_or_default();
            if !phone.share_file(
                "blocked-numbers.txt",
                "text/plain",
                lists::blocked_export(&list).as_bytes(),
            ) {
                done(win, "talk_not_saved");
            }
        }
        // a contact's Change history › Bring back (0.25.4): one version, so one tap
        "history_back" => {
            let about = u.more.list.about.clone();
            crate::more::bring_back_version(win, phone, u, &about, arg);
            refresh(win, phone, u, &which);
        }
        // Add all: off the screen's thread, several to a write, the contacts read once at the end (0.24.8)
        // where they go first (0.25.8): Plenty Connect, or this phone only
        "vcard_add_all" => crate::storage::ask_import(win, phone),
        "vcard_add" => {
            let pick = arg
                .parse::<usize>()
                .ok()
                .and_then(|i| u.more.list.vcard.get(i).cloned());
            let added = pick.is_some_and(|c| crate::more::add_contact(phone, u, &c));
            win.set_undo_label(SharedString::new());
            win.set_message(fill("talk_added", &[if added { "1" } else { "0" }]).into());
        }
        "speed_clear" => {
            let k: i64 = arg.parse().unwrap_or(0);
            let t = lists::clear_speed_dial(&u.k.text("speed_dial"), k);
            u.k.set(
                talk::settings::MAIN,
                "speed_dial",
                serde_json::Value::String(t),
            );
            crate::save(phone, u);
            refresh(win, phone, u, &which);
        }
        "reply_up" | "reply_down" => {
            if let Ok(i) = arg.parse::<usize>() {
                let r = lists::move_reply(&replies(u), i, verb == "reply_up");
                u.k.set(
                    talk::settings::MESSAGE_EXTRAS,
                    "quick_replies",
                    serde_json::Value::String(lists::quick_replies_text(&r)),
                );
                crate::save(phone, u);
            }
            refresh(win, phone, u, &which);
        }
        "reply_remove" => {
            let mut r = replies(u);
            if let Ok(i) = arg.parse::<usize>() {
                if i < r.len() {
                    r.remove(i);
                }
            }
            u.k.set(
                talk::settings::MESSAGE_EXTRAS,
                "quick_replies",
                serde_json::Value::String(lists::quick_replies_text(&r)),
            );
            crate::save(phone, u);
            refresh(win, phone, u, &which);
        }
        _ => {
            crate::people::list_act(win, phone, u, verb, arg);
        }
    }
}

/// The add box's button.
pub(crate) fn add(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let typed = win.get_list_add_text().to_string();
    if typed.trim().is_empty() {
        // the button did nothing with the box empty: say what goes in it
        let hint = win.get_list_add_hint().to_string();
        if !hint.is_empty() {
            win.set_undo_label(SharedString::new());
            win.set_message(fill("talk_type_first", &[&hint]).into());
        }
        return;
    }
    let which = u.more.list.page.kind.clone();
    match which.as_str() {
        kind::SCHEDULED => crate::people::add(win, phone, u, &typed),
        kind::BLOCKED => done(win, crate::block_key(phone, &[typed.trim()])),
        kind::SPEED_DIAL => {
            let names = |n: &str| u.name_for(n);
            match lists::set_speed_dial(&u.k.text("speed_dial"), &typed, &names) {
                Some(t) => {
                    u.k.set(
                        talk::settings::MAIN,
                        "speed_dial",
                        serde_json::Value::String(t),
                    );
                    crate::save(phone, u);
                }
                None => done(win, "talk_speed_dial_hint"),
            }
        }
        // Gift ideas (T25)
        talk_logic::gifts::KIND => {
            let about = u.more.list.about.clone();
            if talk_logic::gifts::add(&mut u.k, &about, &typed, phone.now()) {
                crate::save(phone, u);
            }
        }
        // Saved phone menus (T13): the number and its keys
        talk_logic::phone_menus::KIND => {
            match talk_logic::phone_menus::add(&mut u.k, &typed, phone.now()) {
                Ok(_) => crate::save(phone, u),
                Err(why) => {
                    done(win, why);
                    return;
                }
            }
        }
        // Block by prefix (T28): a rule from what's typed, or why it can't be one
        talk_logic::block_rules::KIND => {
            match talk_logic::block_rules::add(&mut u.k, &typed, phone.now()) {
                Ok(_) => crate::save(phone, u),
                Err(why) => {
                    done(win, why);
                    return;
                }
            }
        }
        kind::BLOCKED_WORDS => {
            let mut words = blocked_words(u);
            let t = typed.trim().to_string();
            if !words.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                words.push(t);
            }
            keep_blocked_words(phone, u, &words);
        }
        kind::SNIPPETS => {
            let mut list = snippets(u);
            if list.len() >= talk_logic::shortcuts::MOST_SNIPPETS {
                done(win, "talk_snippets_full");
                return;
            }
            list.push(typed.trim().to_string());
            keep_snippets(phone, u, &list);
        }
        kind::QUICK_REPLIES => {
            let mut r = replies(u);
            // up to ten (DA-04)
            if r.len() >= lists::MOST_REPLIES {
                done(win, "talk_quick_replies_full");
                return;
            }
            r.push(typed.trim().to_string());
            u.k.set(
                talk::settings::MESSAGE_EXTRAS,
                "quick_replies",
                serde_json::Value::String(lists::quick_replies_text(&r)),
            );
            crate::save(phone, u);
        }
        _ => {}
    }
    win.set_list_add_text(SharedString::new());
    refresh(win, phone, u, &which);
}

/// A quick reply changed in its dialog (an empty one is taken away).
pub(crate) fn change_reply(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    i: usize,
    text: &str,
) {
    let mut r = replies(u);
    if i < r.len() {
        if text.trim().is_empty() {
            r.remove(i);
        } else if let Some(x) = r.get_mut(i) {
            *x = text.trim().to_string();
        }
    }
    u.k.set(
        talk::settings::MESSAGE_EXTRAS,
        "quick_replies",
        serde_json::Value::String(lists::quick_replies_text(&r)),
    );
    crate::save(phone, u);
    refresh(win, phone, u, kind::QUICK_REPLIES);
}

/// The note dialog's Save.
pub(crate) fn save_note(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let Some((id, start)) = u.more.list.note_for.take() else {
        return;
    };
    let text = win.get_note_text().to_string();
    let t = text.trim();
    let _ = talk::notes::set(
        &mut u.k.notes,
        &id,
        start,
        if t.is_empty() { None } else { Some(t) },
        phone.now(),
    );
    crate::save(phone, u);
    let which = u.more.list.page.kind.clone();
    refresh(win, phone, u, &which);
}

/// Tapping an item.
/// A call's page's calls by day: (the day's heading, its rows, their places in the page's items).
fn history_days(u: &Ui, page: &ListPage) -> Vec<(String, Vec<HistoryItem>, Vec<usize>)> {
    let mut days: Vec<(String, Vec<HistoryItem>, Vec<usize>)> = Vec::new();
    if page.kind != kind::CALL_DETAILS {
        return days;
    }
    let now = u.phone.now();
    for (i, it) in page.items.iter().enumerate() {
        let Some((way, at, length)) = &it.call else {
            continue;
        };
        let off = u.phone.offset(*at);
        let label = crate::day_label(*at, now, off);
        let row = HistoryItem {
            kind: *way,
            title: it.title.clone().into(),
            time: crate::time_label(*at, off).into(),
            note: it.note.clone().into(),
            duration: length.clone().into(),
            spoken: SharedString::new(),
        };
        match days.last_mut() {
            Some(d) if d.0 == label => {
                d.1.push(row);
                d.2.push(i);
            }
            _ => days.push((label, vec![row], vec![i])),
        }
    }
    days
}

/// A call tapped on a call's page (its day, its row): as the item it is.
pub(crate) fn history_tapped(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    day: usize,
    row: usize,
) {
    let days = &u.more.list.history_at;
    if let Some(i) = days.get(day).and_then(|d| d.get(row)).copied() {
        tapped(win, phone, u, i);
    }
}

pub(crate) fn tapped(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize) {
    let tap = u
        .more
        .list
        .page
        .items
        .get(i)
        .map(|x| x.tap.clone())
        .unwrap_or_default();
    if !tap.is_empty() {
        act(win, phone, u, &tap);
    }
}

/// One of an item's buttons.
pub(crate) fn button(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize, b: usize) {
    let a = u
        .more
        .list
        .page
        .items
        .get(i)
        .and_then(|x| x.actions.get(b))
        .map(|x| x.1.clone())
        .unwrap_or_default();
    act(win, phone, u, &a);
}

/// The header card's button.
pub(crate) fn header(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let a = u
        .more
        .list
        .page
        .header_action
        .as_ref()
        .map(|x| x.1.clone())
        .unwrap_or_default();
    act(win, phone, u, &a);
}

/// The header card's shortcut `i` (a call's page: Call, Text, Contact or Add).
pub(crate) fn shortcut(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: usize) {
    let a = u
        .more
        .list
        .page
        .card
        .as_ref()
        .and_then(|c| c.shortcuts.get(i))
        .map(|s| s.act.clone())
        .unwrap_or_default();
    if !a.is_empty() {
        act(win, phone, u, &a);
    }
}

/// The list's ⋮: its rows in the one centred menu, titled with the card's name.
pub(crate) fn menu(win: &TalkWindow, u: &mut Ui) {
    let page = &u.more.list.page;
    if page.menu.is_empty() {
        return;
    }
    let title = page
        .card
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_else(|| page.title.clone());
    let rows: Vec<crate::menus::MenuChoice> = page
        .menu
        .iter()
        .map(|m| crate::menus::MenuChoice::new(&m.title, &m.act, m.danger))
        .collect();
    crate::menus::menu(win, &title, rows);
}

/// Back from a list.
pub(crate) fn back(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    // picking someone for a speed dial key goes back to Speed dial, not past it
    if u.more.list.page.kind == kind::SPEED_PICK {
        open(win, phone, u, kind::SPEED_DIAL, "");
        return;
    }
    // Back pops, never pushes (0.24.7)
    if crate::back_on_trail(win, phone, u) {
        return;
    }
    let to = u.more.list.back_to;
    match to {
        screen::SETTINGS => crate::show_settings(win, u),
        screen::CONVERSATION => {
            if let Some(c) = u.thread.clone() {
                crate::open_conversation(win, phone, u, c);
            } else {
                crate::show_tab(win, phone, u);
                win.set_screen(screen::TABS);
            }
        }
        screen::CONTACT => {
            if let Some(i) = u.person {
                crate::open_person(win, phone, u, i);
            }
        }
        screen::CALL => win.set_screen(screen::CALL),
        _ => {
            crate::show_tab(win, phone, u);
            win.set_screen(screen::TABS);
        }
    }
}
