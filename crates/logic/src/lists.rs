//! The list screens (handover §5.12 and §5.16), without screens: Voicemail, call details, conference, archived
//! conversations, conversation details, new conversation, group contacts, blocked numbers, a contact's timeline, the
//! vCard viewer, speed dial and quick replies. Each is a [`ListPage`]: a title, an optional search, a header card
//! with one button, an optional box to add one, the items (each with up to three buttons) and a note. What a button
//! does is an act string the app carries out (`call:<number>`, `text:<number>`, `vm_play:<id>`…).

use serde_json::Value;
use talk::calls::Group;
use talk::records::Contact;

use crate::rows::{Conversation, PhoneContact};
use crate::{fill, w};

/// One item.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    /// What tapping it does ("" for nothing).
    pub tap: String,
    /// The first line.
    pub title: String,
    /// The second line.
    pub line: String,
    /// A third line (words, a note), in the accent.
    pub note: String,
    /// The name its picture's initial and colour come from ("" for no picture).
    pub person: String,
    /// The number, for the person's colour.
    pub number: String,
    /// A heading above it.
    pub head: String,
    /// Not seen yet (a dot, bold).
    pub unread: bool,
    /// Up to three buttons: (label, act); the third is red when `danger_last`. A fourth, on a line of its own,
    /// does something more (voicemail's Turn into words); a button with no label isn't shown.
    pub actions: Vec<(String, String)>,
    /// The last button is a delete.
    pub danger_last: bool,
    /// The title in red: a delete, a missed call (0.24.8).
    pub danger: bool,
    /// A call on a call's page (0.24.9, Plenty Core 0.34.8's HistoryList): which way (0 in, 1 out, 2 missed, 3
    /// blocked), when, and how long ("" for none); `None` for any other item.
    pub call: Option<(i32, i64, String)>,
}

/// A list screen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListPage {
    /// Which ([`kind`]).
    pub kind: String,
    /// The top bar's title.
    pub title: String,
    /// The search's hint ("" for no search).
    pub search_hint: String,
    /// The header card's words ("" for none).
    pub header: String,
    /// The header card's button (label, act).
    pub header_action: Option<(String, String)>,
    /// The add box's hint and button ("" for none).
    pub add_hint: String,
    /// The add button's label.
    pub add_label: String,
    /// The note at the foot.
    pub note: String,
    /// What shows with no items.
    pub empty: String,
    /// The items.
    pub items: Vec<Item>,
    /// A header card at the top, before the items (a call's page, TD-01), or `None`.
    pub card: Option<Card>,
    /// The rows of the top bar's ⋮ (none: no ⋮).
    pub menu: Vec<MenuRow>,
}

/// A header card (Standard §0b.3): the person's picture, their name, one line under it, and up to three round
/// shortcuts, the first in the accent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Card {
    /// The name, big.
    pub name: String,
    /// The line under it (the number).
    pub line: String,
    /// The name the picture's initial and colour come from.
    pub person: String,
    /// The number, for the person's colour.
    pub number: String,
    /// The shortcuts.
    pub shortcuts: Vec<Shortcut>,
}

/// A round shortcut on a header card: its word, its icon (Plenty Core's icon file's name) and what it does.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shortcut {
    /// The word under it.
    pub label: String,
    /// The icon's name (`call`, `message`, `person`, `plus`…).
    pub icon: String,
    /// What it does (an act string).
    pub act: String,
}

/// A row of a menu: its words, what it does, and whether it's a delete (red).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuRow {
    /// The words.
    pub title: String,
    /// What it does (an act string).
    pub act: String,
    /// Red: it deletes.
    pub danger: bool,
}

fn shortcut(label: &str, icon: &str, what: &str) -> Shortcut {
    Shortcut {
        label: w(label),
        icon: icon.into(),
        act: what.into(),
    }
}

fn menu_row(title: &str, what: &str, danger: bool) -> MenuRow {
    MenuRow {
        title: w(title),
        act: what.into(),
        danger,
    }
}

/// What a tap on a pinned person does (0.25.8): what the tab is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinTap {
    /// Calls them (the Calls tab).
    Call,
    /// Opens their conversation (the Messages tab).
    Message,
    /// Opens their card (the Contacts tab, or an app that can't call or text).
    Open,
}

/// A pinned person's tap on tab `tab` (0 Calls, 1 Messages, 2 Contacts) of app `f`.
pub fn pinned_tap(tab: i32, f: talk::flavour::Flavour) -> PinTap {
    match tab {
        0 if f.calls() => PinTap::Call,
        1 if f.texting() => PinTap::Message,
        _ => PinTap::Open,
    }
}

/// The words a screen reader hears for a pinned person (filled with their name): "Call %1$s", "Message %1$s" or
/// "Open %1$s".
pub fn pinned_tap_word(tab: i32, f: talk::flavour::Flavour) -> &'static str {
    match pinned_tap(tab, f) {
        PinTap::Call => "talk_pin_tap_call",
        PinTap::Message => "talk_pin_tap_message",
        PinTap::Open => "talk_pin_tap_open",
    }
}

/// The big title on the tabs (Core's TopBar `large`) folds into the bar once the list has scrolled, and unfolds only
/// back near the top (0.25.8): the two points are far enough apart that the bar's own change of height, which moves
/// the list under it, can't fold and unfold it again and again (the title jittered near the top).
pub const FOLD_AT: f32 = 72.0;
/// See [`FOLD_AT`].
pub const UNFOLD_AT: f32 = 4.0;

/// Whether the big title is folded, from how far the list has scrolled (`scrolled`, px) and whether it was.
pub fn title_folded(was: bool, scrolled: f32) -> bool {
    if was {
        scrolled > UNFOLD_AT
    } else {
        scrolled >= FOLD_AT
    }
}

/// The kinds of list.
pub mod kind {
    /// Voicemail.
    pub const VOICEMAIL: &str = "voicemail";
    /// Call details.
    pub const CALL_DETAILS: &str = "call_details";
    /// Manage a group call.
    pub const CONFERENCE: &str = "conference";
    /// Archived conversations.
    pub const ARCHIVED: &str = "archived";
    /// Conversation details.
    pub const CONVERSATION: &str = "conversation";
    /// New conversation.
    pub const NEW_CONVERSATION: &str = "new_conversation";
    /// Group contacts.
    pub const GROUP: &str = "group";
    /// Blocked numbers.
    pub const BLOCKED: &str = "blocked";
    /// A contact's timeline.
    pub const TIMELINE: &str = "timeline";
    /// The vCard viewer.
    pub const VCARD: &str = "vcard";
    /// Speed dial.
    pub const SPEED_DIAL: &str = "speed_dial";
    /// Quick replies.
    pub const QUICK_REPLIES: &str = "quick_replies";
    /// A conversation's scheduled texts.
    pub const SCHEDULED: &str = "scheduled";
    /// Every scheduled text, from Settings › Texts (0.25.3: their home in Settings, so Simple mode can move them).
    pub const SCHEDULED_ALL: &str = "scheduled_all";
    /// Every group conversation and its name on this phone, from Settings › Texts (0.25.3).
    pub const GROUP_NAMES: &str = "group_names";
    /// Find duplicates.
    pub const DUPLICATES: &str = "duplicates";
    /// One group of duplicates: which to keep.
    pub const DUPLICATE_KEEP: &str = "duplicate_keep";
    /// Emergency contacts.
    pub const EMERGENCY: &str = "emergency";
    /// The people with "It's been a while" (0.24.7).
    pub const CHECKINS: &str = "checkins";
    /// Sounds for people and groups.
    pub const SOUNDS: &str = "sounds";
    /// Muted conversations.
    pub const MUTED: &str = "muted";
    /// Select calls (to delete some).
    pub const SELECT_CALLS: &str = "select_calls";
    /// Blocked words.
    pub const BLOCKED_WORDS: &str = "blocked_words";
    /// Pick someone to pin.
    pub const PIN_PICK: &str = "pin_pick";
    /// Pick a contact to send as a card in the open conversation (0.25.1).
    pub const CARD_PICK: &str = "card_pick";
    /// Settings › Messages › Snippets (0.25.8).
    pub const SNIPPETS: &str = "snippets";
    /// Pick someone for a speed dial key.
    pub const SPEED_PICK: &str = "speed_pick";
    /// Pick someone to add a number to.
    pub const ADD_TO: &str = "add_to";
    /// A conversation's photos, links and files (T2, 0.25.5).
    pub const MEDIA: &str = "media";
}

/// A link sent in a conversation (T2).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaLink {
    /// The link as it was written.
    pub link: String,
    /// When it was sent (ms).
    pub date: i64,
}

/// A file sent in a conversation (T2): a picture message's part that isn't a photo, a video or words.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaFile {
    /// The part's id.
    pub part: i64,
    /// Its name ("" when the sender's phone gave none).
    pub name: String,
    /// Its type ("audio/amr", "text/x-vcard"…).
    pub content_type: String,
    /// When it was sent (ms).
    pub date: i64,
}

/// A link's site: "cafe.example" from "https://www.cafe.example/menu" ("" when there's none).
pub fn site_of(link: &str) -> String {
    let rest = link.split_once("://").map_or(link, |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    let lower = host.to_ascii_lowercase();
    lower.strip_prefix("www.").unwrap_or(&lower).to_string()
}

/// What a file is, in words: a voice message, a contact card, a PDF, or a file.
pub fn file_kind(content_type: &str) -> String {
    let ct = content_type.to_ascii_lowercase();
    let key = if ct.starts_with("audio/") {
        "talk_voice_message"
    } else if ct.contains("vcard") {
        "talk_media_contact_card"
    } else if ct.contains("pdf") {
        "talk_media_pdf"
    } else {
        "talk_media_file"
    };
    w(key)
}

/// A conversation's photos, links and files (T2): the photos and videos are drawn above in Plenty Core's MediaGrid
/// (the app's), the links (newest first; a tap opens one, asking first for a stranger's) and the files (a tap opens
/// one in an app that shows it) below.
pub fn media(links: &[MediaLink], files: &[MediaFile], when: &dyn Fn(i64) -> String) -> ListPage {
    let mut items = Vec::new();
    for (i, l) in links.iter().enumerate() {
        let site = site_of(&l.link);
        items.push(Item {
            head: if i == 0 {
                w("talk_media_links")
            } else {
                String::new()
            },
            title: if site.is_empty() {
                l.link.clone()
            } else {
                site
            },
            line: format!("{} · {}", l.link, when(l.date)),
            tap: format!("open_link:{}", l.link),
            ..Item::default()
        });
    }
    for (i, f) in files.iter().enumerate() {
        let kind = file_kind(&f.content_type);
        items.push(Item {
            head: if i == 0 {
                w("talk_media_files")
            } else {
                String::new()
            },
            title: if f.name.is_empty() {
                kind.clone()
            } else {
                f.name.clone()
            },
            line: format!("{kind} · {}", when(f.date)),
            tap: format!("open_part:{}", f.part),
            ..Item::default()
        });
    }
    ListPage {
        kind: kind::MEDIA.into(),
        title: w("talk_media"),
        empty: w("talk_media_empty"),
        items,
        ..ListPage::default()
    }
}

fn act(label: &str, what: &str) -> (String, String) {
    (w(label), what.to_string())
}

/// A visual voicemail message (Android's `VoicemailContract.Voicemails`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Voicemail {
    /// Its id.
    pub id: String,
    /// Who left it.
    pub number: String,
    /// When (ms).
    pub date: i64,
    /// How long (seconds).
    pub duration: i64,
    /// The carrier's words.
    pub transcription: String,
    /// The recording is on the phone.
    pub has_audio: bool,
    /// Listened to.
    pub read: bool,
}

/// Android's visual voicemail store.
pub const VOICEMAIL_URI: &str = "content://com.android.voicemail/voicemail";

/// The query for every voicemail not deleted, newest first.
pub fn voicemail_query() -> plenty_shell::rows::Query {
    plenty_shell::rows::Query::new(VOICEMAIL_URI)
        .columns(&[
            "_id",
            "number",
            "date",
            "duration",
            "transcription",
            "has_content",
            "is_read",
        ])
        .filter("deleted = 0", &[])
        .order("date DESC")
        .max(1000)
}

fn text(r: &plenty_shell::rows::Row, k: &str) -> String {
    match r.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn num(r: &plenty_shell::rows::Row, k: &str) -> i64 {
    match r.get(k) {
        Some(Value::Number(x)) => x.as_i64().unwrap_or(0),
        Some(Value::String(x)) => x.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// Voicemails from [`voicemail_query`]'s rows.
pub fn voicemails_from_rows(rows: &[plenty_shell::rows::Row]) -> Vec<Voicemail> {
    rows.iter()
        .map(|r| Voicemail {
            id: text(r, "_id"),
            number: text(r, "number"),
            date: num(r, "date"),
            duration: num(r, "duration"),
            transcription: text(r, "transcription"),
            has_audio: num(r, "has_content") != 0,
            read: num(r, "is_read") != 0,
        })
        .collect()
}

/// How long something lasted, for people (0.24.8, Declan: "2:18:19" read as a clock): "45 s", "1 min 5 s",
/// "4 min", "2 h 18 min", "1 h".
pub fn length(secs: i64) -> String {
    let s = secs.max(0);
    let (h, m) = (s / 3600, s % 3600 / 60);
    match (h, m, s % 60) {
        (0, 0, x) => format!("{x} s"),
        (0, m, 0) => format!("{m} min"),
        (0, m, x) => format!("{m} min {x} s"),
        (h, 0, _) => format!("{h} h"),
        (h, m, _) => format!("{h} h {m} min"),
    }
}

/// A carrier's notice text ([`talk::notices`]: "You have a new voicemail from …"), as the Voicemail page lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeText {
    /// The text's id in Android's store.
    pub id: i64,
    /// Its conversation.
    pub thread: i64,
    /// When the call was (ms): the notice's own day and time where they read as one, else when the text came.
    pub date: i64,
    /// Read.
    pub read: bool,
    /// What it says.
    pub notice: talk::notices::Notice,
}

/// The query for the texts that came in with any of [`talk::notices::HINTS`] in them, or the first words of a wording
/// that isn't built in (`more`, [`crate::wordings::hints`]), newest first: the ones that may be the carrier's notices.
pub fn notices_query(more: &[String]) -> plenty_shell::rows::Query {
    let likes: Vec<String> = talk::notices::HINTS
        .iter()
        .map(|h| h.to_string())
        .chain(more.iter().cloned())
        .map(|h| format!("%{h}%"))
        .collect();
    let args: Vec<&str> = likes.iter().map(String::as_str).collect();
    let any = vec!["body LIKE ?"; likes.len()].join(" OR ");
    plenty_shell::rows::Query::new(plenty_shell::texting::address::SMS)
        .columns(&["_id", "thread_id", "body", "date", "read"])
        .filter(&format!("type = 1 AND ({any})"), &args)
        .order("date DESC")
        .max(200)
}

/// The carrier's notices among [`notices_query`]'s rows. `offset`: the phone's time zone offset at a moment (ms).
/// `more`: the wordings that aren't built in ([`crate::wordings::more`]).
pub fn notices_from_rows(
    rows: &[plenty_shell::rows::Row],
    offset: &dyn Fn(i64) -> i64,
    more: &[talk::notices::More],
) -> Vec<NoticeText> {
    rows.iter()
        .filter_map(|r| {
            let notice = talk::notices::read_with(&text(r, "body"), more)?;
            let came = num(r, "date");
            let off = offset(came);
            let year = talk::notices::year_of(came + off);
            // the call's own time, when the notice says one from the two days before it came
            let date = talk::notices::moment(&notice.date, &notice.time, year)
                .map(|m| m.as_utc_ms() - off)
                .filter(|at| *at <= came + 600_000 && came - *at < 2 * 86_400_000)
                .unwrap_or(came);
            Some(NoticeText {
                id: num(r, "_id"),
                thread: num(r, "thread_id"),
                date,
                read: num(r, "read") != 0,
                notice,
            })
        })
        .collect()
}

/// The Voicemail screen (handover §5.12). `notices`: the carrier's voicemail and missed-call texts (0.24.8), listed
/// with the messages, newest first. `kept_words`: words made on this phone (0.20.4's and Turn into words), by id;
/// they show here only, never in the conversation (Declan, 25 Dec). `names`: a contact's name for a number. `when`: a
/// date and time in words.
#[allow(clippy::too_many_arguments)]
pub fn voicemail(
    voicemail_number: &str,
    carrier: &str,
    messages: &[Voicemail],
    notices: &[NoticeText],
    kept_words: &dyn Fn(&str) -> Option<String>,
    names: &dyn Fn(&str) -> Option<String>,
    when: &dyn Fn(i64) -> String,
    query: &str,
) -> ListPage {
    let q = query.trim().to_lowercase();
    let found = |who: &str, words: &str, number: &str| {
        q.is_empty()
            || who.to_lowercase().contains(&q)
            || words.to_lowercase().contains(&q)
            || (!talk::numbers::digits(&q).is_empty()
                && talk::numbers::digits(number).contains(&talk::numbers::digits(&q)))
    };
    let mut items: Vec<(i64, Item)> = messages
        .iter()
        .filter_map(|m| {
            let who = if m.number.is_empty() {
                w("talk_voicemail_unknown")
            } else {
                names(&m.number).unwrap_or_else(|| talk::numbers::format_au(&m.number))
            };
            let words = if !m.transcription.trim().is_empty() {
                m.transcription.trim().to_string()
            } else if let Some(t) = kept_words(&m.id) {
                format!("{t} · {}", w("talk_voicemail_words_here"))
            } else {
                String::new()
            };
            if !found(&who, &words, &m.number) {
                return None;
            }
            let mut actions = vec![act("talk_play", &format!("vm_play:{}", m.id))];
            if !m.number.is_empty() {
                actions.push(act("talk_call_back", &format!("call:{}", m.number)));
            }
            actions.push(act("talk_delete", &format!("vm_delete:{}", m.id)));
            // Turn into words, on its own line (the fourth button), while a message has no words yet
            if words.is_empty() && m.has_audio {
                actions.resize(3, (String::new(), String::new()));
                actions.push(act("talk_turn_into_words", &format!("vm_words:{}", m.id)));
            }
            let item = Item {
                tap: format!("vm_play:{}", m.id),
                title: who.clone(),
                line: format!("{} · {}", when(m.date), length(m.duration)),
                note: words,
                person: who,
                number: m.number.clone(),
                unread: !m.read,
                actions,
                danger_last: true,
                ..Item::default()
            };
            Some((m.date, item))
        })
        .collect();
    // the carrier's notices (Declan, 25 Dec: no visual voicemail, only a text): who, when, and Call voicemail
    for n in notices {
        let caller = &n.notice.caller;
        let who = if caller.is_empty() {
            w("talk_voicemail_unknown")
        } else {
            names(caller).unwrap_or_else(|| talk::numbers::format_au(caller))
        };
        if !found(&who, "", caller) {
            continue;
        }
        let listen = if n.notice.listen.is_empty() {
            voicemail_number
        } else {
            n.notice.listen.as_str()
        };
        let mut actions = Vec::new();
        let said = match n.notice.kind {
            talk::notices::Kind::Voicemail => {
                if !listen.is_empty() {
                    actions.push(act("talk_call_voicemail", &format!("call:{listen}")));
                }
                w("talk_notice_voicemail")
            }
            talk::notices::Kind::Missed => w("talk_notice_missed"),
        };
        if !caller.is_empty() {
            actions.push(act("talk_call_back", &format!("call:{caller}")));
        }
        let item = Item {
            tap: format!("thread:{}", n.thread),
            title: who.clone(),
            line: format!("{} · {said}", when(n.date)),
            person: who,
            number: caller.clone(),
            unread: !n.read,
            actions,
            ..Item::default()
        };
        items.push((n.date, item));
    }
    items.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let items = items.into_iter().map(|(_, i)| i).collect();
    let number = talk::numbers::format_au(voicemail_number);
    ListPage {
        kind: kind::VOICEMAIL.into(),
        // named as the row that opens it, not "Voicemail" (the settings page it opens from has that name)
        title: w("talk_voicemail_messages"),
        search_hint: w("talk_search_voicemail"),
        header: if voicemail_number.is_empty() {
            w("talk_voicemail_no_number")
        } else if carrier.is_empty() {
            number
        } else {
            format!("{number} · {carrier}")
        },
        header_action: (!voicemail_number.is_empty())
            .then(|| act("talk_call_voicemail", &format!("call:{voicemail_number}"))),
        note: w("talk_voicemail_note"),
        empty: w("talk_voicemail_none"),
        items,
        ..ListPage::default()
    }
}

/// Call details: every call in a line of Calls (handover §5.16), with its note.
pub fn call_details(
    g: &Group,
    title: &str,
    note: &dyn Fn(&str, i64) -> Option<String>,
    when: &dyn Fn(i64) -> String,
    can: &DetailsCan,
) -> ListPage {
    let number = g.first().map(|c| c.number.clone()).unwrap_or_default();
    let hidden = talk::numbers::hidden(&number);
    // TD-01: a header card with the person and Call, Text, Contact (Add for someone unknown); the rest in the ⋮
    let card = Card {
        name: title.to_string(),
        line: if hidden || title == talk::numbers::format_au(&number) {
            String::new()
        } else {
            talk::numbers::format_au(&number)
        },
        person: title.to_string(),
        number: number.clone(),
        shortcuts: if hidden {
            Vec::new()
        } else {
            let mut s = Vec::new();
            if can.calls {
                s.push(shortcut("talk_call", "call", &format!("call:{number}")));
            }
            if can.texts {
                s.push(shortcut(
                    "talk_text",
                    "message",
                    &format!("text_back:{number}"),
                ));
            }
            s.push(match &can.contact {
                Some(lookup) => shortcut("talk_contact", "person", &format!("contact:{lookup}")),
                None => shortcut("talk_add_contact", "plus", &format!("add_contact:{number}")),
            });
            s
        },
    };
    let mut menu = Vec::new();
    if !hidden {
        menu.push(menu_row(
            "talk_copy_number_long",
            &format!("copy:{number}"),
            false,
        ));
        // 0.20.4's Add to an existing contact
        if can.contact.is_none() {
            menu.push(menu_row(
                "talk_add_to_someone",
                &format!("add_to:{number}"),
                false,
            ));
        }
        menu.push(if can.blocked {
            menu_row("talk_unblock_number", &format!("unblock:{number}"), false)
        } else {
            menu_row("talk_block_number", &format!("block:{number}"), false)
        });
        menu.push(if can.reported {
            menu_row("talk_not_a_scam", &format!("not_scam:{number}"), false)
        } else {
            menu_row("talk_is_a_scam", &format!("scam:{number}"), false)
        });
    }
    menu.push(menu_row(
        "talk_delete_these_calls",
        &format!("delete_calls:{}", can.line),
        true,
    ));
    let items = g
        .calls
        .iter()
        .enumerate()
        .map(|(i, c)| Item {
            head: if i == 0 {
                w("talk_calls")
            } else {
                String::new()
            },
            tap: format!("note:{}:{}", c.id, c.start),
            title: w(call_kind_word(c.kind)),
            line: call_line(&when(c.start), c.duration),
            note: note(&c.id, c.start).unwrap_or_default(),
            // a missed call in red, as on Calls (0.24.8)
            danger: c.kind == 3,
            call: Some((
                history_kind(c.kind),
                c.start,
                if c.duration > 0 {
                    length(c.duration)
                } else {
                    String::new()
                },
            )),
            ..Item::default()
        })
        .collect();
    ListPage {
        kind: kind::CALL_DETAILS.into(),
        title: w("talk_call_details"),
        // the scam check's words, when it has any, where they can't be missed
        header: can.verdict.clone(),
        note: w("talk_call_details_note"),
        items,
        card: Some(card),
        menu,
        ..ListPage::default()
    }
}

/// What call details can do with the number besides calling it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DetailsCan {
    /// The contact it belongs to (their lookup key), if any.
    pub contact: Option<String>,
    /// It's blocked.
    pub blocked: bool,
    /// You said it's a scam.
    pub reported: bool,
    /// The scam check's words ("Suspicious number", "Potential scam"; "" when clear).
    pub verdict: String,
    /// The call line's place in the list (what Delete takes away).
    pub line: usize,
    /// The app makes calls (Call on the card).
    pub calls: bool,
    /// Text on the card: the app sends texts and the number can be texted back
    /// ([`crate::answers::can_text_back`], TALK-05).
    pub texts: bool,
}

/// Select calls: every call line, a tap picks it or puts it back, and the header deletes those picked (0.20.4's
/// select in the call history). `picked`: the lines' places.
pub fn select_calls(
    lines: &[Group],
    picked: &[usize],
    title_of: &dyn Fn(&str) -> String,
    when: &dyn Fn(i64) -> String,
) -> ListPage {
    let items = lines
        .iter()
        .enumerate()
        .filter_map(|(i, g)| {
            let c = g.first()?;
            let on = picked.contains(&i);
            Some(Item {
                tap: format!("pick_call:{i}"),
                title: format!("{}{}", if on { "✓ " } else { "" }, title_of(&c.number)),
                line: format!("{} · {}", w(call_kind_word(c.kind)), when(c.start)),
                unread: on,
                person: title_of(&c.number),
                number: c.number.clone(),
                ..Item::default()
            })
        })
        .collect();
    ListPage {
        kind: kind::SELECT_CALLS.into(),
        title: if picked.is_empty() {
            w("talk_select_calls")
        } else {
            fill("talk_calls_picked", &[&picked.len().to_string()])
        },
        header: w("talk_select_calls_line"),
        header_action: (!picked.is_empty()).then(|| act("talk_delete", "delete_picked")),
        empty: w("talk_calls_empty"),
        items,
        ..ListPage::default()
    }
}

/// Blocked words: a text with any of them is dropped, as 0.20.4's blocked keywords (`blocked_keywords`).
pub fn blocked_words(words: &[String]) -> ListPage {
    ListPage {
        kind: kind::BLOCKED_WORDS.into(),
        title: w("talk_blocked_words"),
        header: w("talk_blocked_words_line"),
        add_hint: w("talk_word_to_block"),
        add_label: w("talk_block"),
        empty: w("talk_blocked_words_none"),
        items: words
            .iter()
            .enumerate()
            .map(|(i, x)| Item {
                title: x.clone(),
                actions: vec![act("talk_remove", &format!("word_remove:{i}"))],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Snippets (0.25.8): each with Remove, and a box to add one (up to [`crate::shortcuts::MOST_SNIPPETS`]). Typing
/// `/` at the start of a message offers them.
pub fn snippets(list: &[String]) -> ListPage {
    let full = list.len() >= crate::shortcuts::MOST_SNIPPETS;
    ListPage {
        kind: kind::SNIPPETS.into(),
        title: w("talk_snippets"),
        header: w("talk_snippets_line"),
        add_hint: if full {
            String::new()
        } else {
            w("talk_new_snippet")
        },
        add_label: if full { String::new() } else { w("talk_add") },
        note: if full {
            w("talk_snippets_full")
        } else {
            String::new()
        },
        empty: w("talk_snippets_none"),
        items: list
            .iter()
            .enumerate()
            .map(|(i, x)| Item {
                // a tap copies it, to paste anywhere
                tap: format!("snippet_copy:{i}"),
                title: x.clone(),
                actions: vec![act("talk_remove", &format!("snippet_remove:{i}"))],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// A call's time on its page, and how long it lasted when it was answered (design 1.0.0 §3; in words since 0.24.8:
/// "Today 3:32 pm · 2 min 5 s", from Android's call log; a call no one answered has no length).
pub fn call_line(when: &str, duration: i64) -> String {
    if duration > 0 {
        format!("{when} · {}", length(duration))
    } else {
        when.to_string()
    }
}

/// What happened on a line in Calls, in words (0.25.0): the title is who, so the line says what kind of call it was,
/// never the number (no phone numbers in public pictures: the Carry list's row 93). Only an incoming call no one
/// answered is missed: an outgoing call hung up while it rang, or not picked up, is "No answer" (Android's call log
/// keeps both as outgoing with no length, so they can't be told apart; Declan's 9a, 26 Dec 2026).
pub fn call_kind_words(kind: i64, duration: i64) -> String {
    use talk::records::call_type as t;
    w(match kind {
        t::OUTGOING if duration > 0 => "talk_kind_outgoing",
        t::OUTGOING => "talk_kind_no_answer",
        t::MISSED => "talk_kind_missed",
        t::REJECTED => "talk_kind_declined",
        t::BLOCKED => "talk_kind_blocked",
        t::VOICEMAIL => "talk_kind_voicemail",
        t::ANSWERED_EXTERNALLY => "talk_kind_elsewhere",
        _ => "talk_kind_incoming",
    })
}

/// A call's type as Plenty Core's HistoryList draws it: 0 incoming (and voicemail, declined), 1 outgoing, 2 missed,
/// 3 blocked.
pub fn history_kind(kind: i64) -> i32 {
    match kind {
        2 => 1,
        3 => 2,
        6 => 3,
        _ => 0,
    }
}

/// The word for a call's type.
pub fn call_kind_word(kind: i64) -> &'static str {
    match kind {
        1 => "talk_call_incoming",
        2 => "talk_call_outgoing",
        3 => "talk_missed_call",
        4 => "talk_voicemail",
        5 => "talk_call_declined",
        6 => "talk_call_blocked",
        _ => "talk_call_other",
    }
}

/// A call in a group call, for Manage.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Member {
    /// The call's id.
    pub id: String,
    /// The name or number.
    pub title: String,
    /// The number.
    pub number: String,
    /// It can be split off.
    pub can_split: bool,
}

/// Manage a group call: each person, split off, hang up one.
pub fn conference(members: &[Member]) -> ListPage {
    ListPage {
        kind: kind::CONFERENCE.into(),
        title: w("talk_manage_call"),
        empty: w("talk_conference_none"),
        items: members
            .iter()
            .map(|m| {
                let mut actions = Vec::new();
                if m.can_split {
                    actions.push(act("talk_split", &format!("split:{}", m.id)));
                }
                actions.push(act("talk_hang_up", &format!("hangup:{}", m.id)));
                Item {
                    title: m.title.clone(),
                    line: talk::numbers::format_au(&m.number),
                    person: m.title.clone(),
                    number: m.number.clone(),
                    actions,
                    danger_last: true,
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

fn conv_item(
    c: &Conversation,
    names: &dyn Fn(&str) -> Option<String>,
    when: &dyn Fn(i64) -> String,
) -> Item {
    let title = c
        .numbers
        .iter()
        .map(|n| names(n).unwrap_or_else(|| talk::numbers::format_au(n)))
        .collect::<Vec<_>>()
        .join(", ");
    Item {
        tap: format!("thread:{}", c.thread),
        title: title.clone(),
        line: c.snippet.clone(),
        note: when(c.date),
        person: title,
        number: c.numbers.first().cloned().unwrap_or_default(),
        unread: !c.read,
        ..Item::default()
    }
}

/// Archived conversations, each with Unarchive.
pub fn archived(
    convs: &[Conversation],
    archived: &[i64],
    names: &dyn Fn(&str) -> Option<String>,
    when: &dyn Fn(i64) -> String,
) -> ListPage {
    ListPage {
        kind: kind::ARCHIVED.into(),
        title: w("talk_archived"),
        empty: w("talk_archived_none"),
        items: convs
            .iter()
            .filter(|c| archived.contains(&c.thread))
            .map(|c| {
                let mut i = conv_item(c, names, when);
                i.actions = vec![act("talk_unarchive", &format!("unarchive:{}", c.thread))];
                i
            })
            .collect(),
        ..ListPage::default()
    }
}

/// What conversation details shows besides the people (0.24.8).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConversationCan {
    /// Muted until (ms; `i64::MAX`: until it's turned back on), or not muted.
    pub muted_until: Option<i64>,
    /// Archived.
    pub archived: bool,
    /// Pinned to the top of Messages.
    pub pinned: bool,
    /// The one number in it was reported as a scam here.
    pub reported: bool,
    /// The app makes calls (Call on the card).
    pub calls: bool,
    /// How many of its texts are scheduled.
    pub scheduled: usize,
    /// The one person's contact (their lookup key), when they're someone's.
    pub contact: Option<String>,
}

/// Conversation details (handover §5.16; 0.24.8, Declan, 25 Dec: "buttons are all over the place"): a card like a
/// contact's (the picture, the name, the number, Call and Contact or Add a contact), then the rows in groups. A group
/// chat lists its people first, each with Call and Block.
pub fn conversation_details(
    c: &Conversation,
    names: &dyn Fn(&str) -> Option<String>,
    blocked: &dyn Fn(&str) -> bool,
    when: &dyn Fn(i64) -> String,
    can: &ConversationCan,
) -> ListPage {
    let shown = |n: &str| names(n).unwrap_or_else(|| talk::numbers::format_au(n));
    let title = c
        .numbers
        .iter()
        .map(|n| shown(n.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    let first = c.numbers.first().cloned().unwrap_or_default();
    let mut items = Vec::new();
    let card = if let [n] = c.numbers.as_slice() {
        let mut shortcuts = Vec::new();
        if can.calls {
            shortcuts.push(shortcut("talk_call", "call", &format!("call:{n}")));
        }
        shortcuts.push(match &can.contact {
            Some(lookup) => shortcut("talk_contact", "person", &format!("contact:{lookup}")),
            None => shortcut("talk_add_contact", "plus", &format!("add_contact:{n}")),
        });
        let mut line = talk::numbers::format_au(n);
        if line == title {
            line.clear();
        }
        Card {
            line,
            shortcuts,
            ..Card::default()
        }
    } else {
        for (i, n) in c.numbers.iter().enumerate() {
            let name = names(n);
            let mut actions = Vec::new();
            if can.calls {
                actions.push(act("talk_call", &format!("call:{n}")));
            }
            if name.is_none() {
                actions.push(act("talk_add_contact", &format!("add_contact:{n}")));
            }
            actions.push(if blocked(n) {
                act("talk_unblock", &format!("unblock:{n}"))
            } else {
                act("talk_block", &format!("block:{n}"))
            });
            let title = name.unwrap_or_else(|| talk::numbers::format_au(n));
            items.push(Item {
                head: if i == 0 {
                    w("talk_people")
                } else {
                    String::new()
                },
                title: title.clone(),
                line: talk::numbers::format_au(n),
                person: title,
                number: n.clone(),
                actions,
                ..Item::default()
            });
        }
        Card {
            line: fill("talk_group_count", &[&c.numbers.len().to_string()]),
            ..Card::default()
        }
    };
    let t = c.thread;
    // one row for notifications, its words saying how they are: a tap turns them back on, or asks for how long
    let (muted, tap) = match can.muted_until {
        Some(at) if at == i64::MAX => (w("talk_muted_until_unmuted"), format!("mute:{t}:0")),
        Some(at) => (
            fill("talk_muted_until", &[&when(at)]),
            format!("mute:{t}:0"),
        ),
        None => (w("talk_notifications_on"), format!("mute_ask:{t}")),
    };
    items.push(Item {
        head: w("talk_this_conversation"),
        title: w("talk_notifications"),
        line: muted,
        tap,
        ..Item::default()
    });
    items.push(Item {
        title: w("talk_scheduled"),
        line: if can.scheduled == 0 {
            w("talk_scheduled_line_none")
        } else {
            fill("talk_scheduled_line", &[&can.scheduled.to_string()])
        },
        tap: format!("scheduled:{t}"),
        ..Item::default()
    });
    // its photos, links and files (T2)
    items.push(Item {
        title: w("talk_media"),
        tap: format!("media:{t}"),
        ..Item::default()
    });
    let (pin, pin_tap) = if can.pinned {
        ("talk_unpin_conversation", "unpin_conv")
    } else {
        ("talk_pin_conversation", "pin_conv")
    };
    items.push(Item {
        title: w(pin),
        tap: format!("{pin_tap}:{t}"),
        ..Item::default()
    });
    let (archive, archive_tap) = if can.archived {
        ("talk_unarchive", "unarchive")
    } else {
        ("talk_archive", "archive")
    };
    items.push(Item {
        title: w(archive),
        tap: format!("{archive_tap}:{t}"),
        ..Item::default()
    });
    // blocking, the scam report and the delete together, the delete in red and last
    let mut last = Vec::new();
    if let [n] = c.numbers.as_slice() {
        last.push(if blocked(n) {
            ("talk_unblock_number", format!("unblock:{n}"))
        } else {
            ("talk_block_number", format!("block:{n}"))
        });
        last.push(if can.reported {
            ("talk_not_a_scam", format!("not_scam:{n}"))
        } else {
            ("talk_is_a_scam", format!("scam:{n}"))
        });
    }
    last.push(("talk_delete_conversation", format!("delete_conv:{t}")));
    let count = last.len();
    for (i, (word, tap)) in last.into_iter().enumerate() {
        items.push(Item {
            head: if i == 0 {
                w("talk_block_or_delete")
            } else {
                String::new()
            },
            title: w(word),
            tap,
            danger: i + 1 == count,
            ..Item::default()
        });
    }
    ListPage {
        kind: kind::CONVERSATION.into(),
        title: w("talk_conversation_details"),
        items,
        card: Some(Card {
            name: title.clone(),
            person: title,
            number: first,
            ..card
        }),
        ..ListPage::default()
    }
}

/// New conversation: search a contact or type a number (handover §5.16).
pub fn new_conversation(contacts: &[PhoneContact], query: &str, surname_first: bool) -> ListPage {
    let q = query.trim().to_lowercase();
    let digits = talk::numbers::digits(&q);
    let mut items = Vec::new();
    if digits.len() >= 3
        && q.chars()
            .all(|ch| ch.is_ascii_digit() || " +-()".contains(ch))
    {
        items.push(Item {
            tap: format!("text:{}", query.trim()),
            title: fill(
                "talk_text_number",
                &[&talk::numbers::format_au(query.trim())],
            ),
            ..Item::default()
        });
    }
    for c in contacts {
        let name = c.contact.display(surname_first);
        let hit = q.is_empty()
            || name.to_lowercase().contains(&q)
            || (!digits.is_empty()
                && c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::digits(&p.value).contains(&digits)));
        if !hit {
            continue;
        }
        for p in &c.contact.phones {
            items.push(Item {
                tap: format!("text:{}", p.value),
                title: name.clone(),
                line: format!(
                    "{} · {}",
                    crate::edit::phone_word(p.kind, &p.label),
                    talk::numbers::format_au(&p.value)
                ),
                person: name.clone(),
                number: p.value.clone(),
                ..Item::default()
            });
        }
        if items.len() > 200 {
            break;
        }
    }
    ListPage {
        kind: kind::NEW_CONVERSATION.into(),
        title: w("talk_new_conversation"),
        search_hint: w("talk_name_or_number"),
        empty: w("talk_nobody_found"),
        items,
        ..ListPage::default()
    }
}

/// Group contacts: one group's members, with Text everyone and Email everyone.
pub fn group(
    name: &str,
    contacts: &[PhoneContact],
    surname_first: bool,
    texting: bool,
) -> ListPage {
    let members: Vec<&PhoneContact> = contacts
        .iter()
        .filter(|c| c.contact.groups.iter().any(|g| g == name))
        .collect();
    let numbers: Vec<String> = members
        .iter()
        .filter_map(|c| c.contact.phones.first().map(|p| p.value.clone()))
        .collect();
    let emails: Vec<String> = members
        .iter()
        .filter_map(|c| c.contact.emails.first().map(|e| e.value.clone()))
        .collect();
    let header_action = if texting && !numbers.is_empty() {
        Some(act(
            "talk_text_everyone",
            &format!("text_all:{}", numbers.join(",")),
        ))
    } else if !emails.is_empty() {
        Some(act(
            "talk_email_everyone",
            &format!("email_all:{}", emails.join(",")),
        ))
    } else {
        None
    };
    ListPage {
        kind: kind::GROUP.into(),
        title: name.to_string(),
        header: if members.len() == 1 {
            crate::w("talk_group_count_one")
        } else {
            fill("talk_group_count", &[&members.len().to_string()])
        },
        header_action,
        empty: w("talk_group_empty"),
        items: members
            .iter()
            .map(|c| {
                let n = c.contact.display(surname_first);
                Item {
                    tap: format!("contact:{}", c.lookup),
                    title: n.clone(),
                    line: c
                        .contact
                        .phones
                        .first()
                        .map(|p| talk::numbers::format_au(&p.value))
                        .unwrap_or_default(),
                    person: n,
                    number: c
                        .contact
                        .phones
                        .first()
                        .map(|p| p.value.clone())
                        .unwrap_or_default(),
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Blocked numbers: the list (each with Unblock), a box to add one, import and export.
pub fn blocked(numbers: &[String], can_read: bool) -> ListPage {
    ListPage {
        kind: kind::BLOCKED.into(),
        title: w("talk_blocked_numbers"),
        header: if can_read {
            w("talk_blocked_line")
        } else {
            w("talk_blocked_needs_default")
        },
        header_action: can_read.then(|| act("talk_import_export", "blocked_files")),
        add_hint: if can_read {
            w("talk_number_to_block")
        } else {
            String::new()
        },
        add_label: w("talk_block"),
        // TALK-08: emergency numbers are never blocked, and nothing is for a day after an emergency call
        note: w("talk_blocked_emergency"),
        empty: w("talk_blocked_none"),
        items: numbers
            .iter()
            .map(|n| Item {
                title: talk::numbers::format_au(n),
                actions: vec![act("talk_unblock", &format!("unblock:{n}"))],
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Today's blocked numbers export: one number a line (as 0.20.4's `blocked-numbers.txt`).
pub fn blocked_export(numbers: &[String]) -> String {
    let mut out = numbers.join("\n");
    out.push('\n');
    out
}

/// Numbers from a blocked numbers file (one a line, or separated by commas), each once, empty lines left out.
pub fn blocked_import(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in text.split(['\n', '\r', ',', ';']) {
        let n = n.trim();
        if talk::numbers::digits(n).is_empty() || n.len() > 40 {
            continue;
        }
        if !out.iter().any(|x| x == n) {
            out.push(n.to_string());
        }
    }
    out
}

/// One call or text with a person, for the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// A call: id, start, Android's type, the note.
    Call(String, i64, i64, Option<String>),
    /// A text: when, mine, the words.
    Text(i64, bool, String),
}

/// A contact's full timeline: every call and text, newest first, with call notes.
pub fn timeline(name: &str, moments: &[Moment], when: &dyn Fn(i64) -> String) -> ListPage {
    let mut m: Vec<&Moment> = moments.iter().collect();
    m.sort_by_key(|x| {
        std::cmp::Reverse(match x {
            Moment::Call(_, at, _, _) => *at,
            Moment::Text(at, _, _) => *at,
        })
    });
    ListPage {
        kind: kind::TIMELINE.into(),
        title: fill("talk_everything_with", &[name]),
        empty: w("talk_timeline_none"),
        items: m
            .into_iter()
            .take(2000)
            .map(|x| match x {
                Moment::Call(id, at, kind, note) => Item {
                    tap: format!("note:{id}:{at}"),
                    title: w(call_kind_word(*kind)),
                    line: when(*at),
                    note: note.clone().unwrap_or_default(),
                    ..Item::default()
                },
                Moment::Text(at, mine, body) => Item {
                    title: w(if *mine {
                        "talk_text_sent"
                    } else {
                        "talk_text_received"
                    }),
                    line: when(*at),
                    note: body.chars().take(300).collect(),
                    ..Item::default()
                },
            })
            .collect(),
        ..ListPage::default()
    }
}

/// The vCard viewer: the contacts in a received .vcf, with Add all.
pub fn vcard(contacts: &[Contact]) -> ListPage {
    ListPage {
        kind: kind::VCARD.into(),
        title: w("talk_contact_file"),
        header: if contacts.len() == 1 {
            w("talk_contact_in_file")
        } else {
            let n = crate::bulk::count(contacts.len());
            fill("talk_contacts_in_file", &[&n])
        },
        header_action: (!contacts.is_empty()).then(|| act("talk_add_all", "vcard_add_all")),
        empty: w("talk_vcard_none"),
        items: contacts
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let n = c.display(false);
                Item {
                    title: n.clone(),
                    line: c
                        .phones
                        .iter()
                        .map(|p| talk::numbers::format_au(&p.value))
                        .chain(c.emails.iter().map(|e| e.value.clone()))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    person: n,
                    number: c
                        .phones
                        .first()
                        .map(|p| p.value.clone())
                        .unwrap_or_default(),
                    actions: vec![act("talk_add", &format!("vcard_add:{i}"))],
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// A speed dial entry (Fossify's `SpeedDial`: `{"id": 1…9, "number", "displayName"}`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpeedDial {
    /// The key (1 is voicemail, so 2 to 9).
    pub id: i64,
    /// The number.
    pub number: String,
    /// The name shown.
    pub name: String,
}

/// The `speed_dial` setting read (a JSON list, or "" for none).
pub fn speed_dials(text: &str) -> Vec<SpeedDial> {
    let v: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let id = x.get("id").and_then(Value::as_i64)?;
                    let number = x
                        .get("number")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let name = x
                        .get("displayName")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    (2..=9)
                        .contains(&id)
                        .then_some(SpeedDial { id, number, name })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The `speed_dial` setting written (every key 1 to 9, as Fossify keeps it).
pub fn speed_dials_text(list: &[SpeedDial]) -> String {
    let all: Vec<Value> = (1..=9)
        .map(|id| {
            let d = list.iter().find(|d| d.id == id);
            serde_json::json!({
                "id": id,
                "number": d.map(|d| d.number.as_str()).unwrap_or(""),
                "displayName": d.map(|d| d.name.as_str()).unwrap_or(""),
            })
        })
        .collect();
    Value::Array(all).to_string()
}

/// The number a held dialpad key calls, if one is set.
pub fn speed_dial_for(text: &str, key: &str) -> Option<String> {
    let id: i64 = key.parse().ok()?;
    speed_dials(text)
        .into_iter()
        .find(|d| d.id == id && !d.number.trim().is_empty())
        .map(|d| d.number)
}

/// Speed dial: keys 2 to 9, each with its number or "Not set"; the add box sets the key chosen.
pub fn speed_dial(text: &str) -> ListPage {
    let list = speed_dials(text);
    ListPage {
        kind: kind::SPEED_DIAL.into(),
        title: w("talk_speed_dial"),
        header: w("talk_speed_dial_line"),
        add_hint: w("talk_speed_dial_hint"),
        add_label: w("talk_set"),
        items: (2..=9)
            .map(|id| {
                let d = list
                    .iter()
                    .find(|d| d.id == id && !d.number.trim().is_empty());
                Item {
                    // a tap picks the contact for this key
                    tap: format!("speed_pick:{id}"),
                    title: id.to_string(),
                    line: d
                        .map(|d| {
                            if d.name.is_empty() {
                                talk::numbers::format_au(&d.number)
                            } else {
                                format!("{} · {}", d.name, talk::numbers::format_au(&d.number))
                            }
                        })
                        .unwrap_or_else(|| w("talk_not_set")),
                    actions: if d.is_some() {
                        vec![act("talk_clear", &format!("speed_clear:{id}"))]
                    } else {
                        Vec::new()
                    },
                    danger_last: true,
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Sets a speed dial from what was typed: "5 0412 345 678" (the key, then the number).
pub fn set_speed_dial(
    text: &str,
    typed: &str,
    name_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let t = typed.trim();
    let mut chars = t.chars();
    let key = chars.next()?.to_digit(10)? as i64;
    if !(2..=9).contains(&key) {
        return None;
    }
    let number = chars.as_str().trim().to_string();
    if talk::numbers::digits(&number).is_empty() {
        return None;
    }
    let mut list = speed_dials(text);
    list.retain(|d| d.id != key);
    list.push(SpeedDial {
        id: key,
        name: name_of(&number).unwrap_or_default(),
        number,
    });
    Some(speed_dials_text(&list))
}

/// Clears a speed dial key.
pub fn clear_speed_dial(text: &str, key: i64) -> String {
    let mut list = speed_dials(text);
    list.retain(|d| d.id != key);
    speed_dials_text(&list)
}

/// The most quick replies a person keeps (DA-04).
pub const MOST_REPLIES: usize = 10;

/// Quick replies (DA-04): each with Move up, Move down and Remove, and a box to add one (up to [`MOST_REPLIES`]).
pub fn quick_replies(replies: &[String]) -> ListPage {
    let last = replies.len().saturating_sub(1);
    let full = replies.len() >= MOST_REPLIES;
    ListPage {
        kind: kind::QUICK_REPLIES.into(),
        title: w("talk_quick_replies"),
        header: w("talk_quick_replies_line"),
        add_hint: if full {
            String::new()
        } else {
            w("talk_new_reply")
        },
        add_label: if full { String::new() } else { w("talk_add") },
        note: if full {
            w("talk_quick_replies_full")
        } else {
            String::new()
        },
        empty: w("talk_quick_replies_none"),
        items: replies
            .iter()
            .enumerate()
            .map(|(i, r)| Item {
                tap: format!("reply_edit:{i}"),
                title: r.clone(),
                actions: vec![
                    if i > 0 {
                        act("talk_move_up", &format!("reply_up:{i}"))
                    } else {
                        (String::new(), String::new())
                    },
                    if i < last {
                        act("talk_move_down", &format!("reply_down:{i}"))
                    } else {
                        (String::new(), String::new())
                    },
                    act("talk_remove", &format!("reply_remove:{i}")),
                ],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// The quick replies with the one at `i` moved one place up (`up`) or down; unchanged at either end.
pub fn move_reply(replies: &[String], i: usize, up: bool) -> Vec<String> {
    let mut out = replies.to_vec();
    let j = if up {
        i.checked_sub(1)
    } else {
        i.checked_add(1)
    };
    if let Some(j) = j.filter(|j| *j < out.len() && i < out.len()) {
        out.swap(i, j);
    }
    out
}

/// The `quick_replies` setting written (a JSON list of words).
pub fn quick_replies_text(replies: &[String]) -> String {
    Value::Array(replies.iter().map(|r| Value::String(r.clone())).collect()).to_string()
}

/// A moment said mid-sentence: "Today 3:00 pm" as "today 3:00 pm", so "Sends today 3:00 pm" (0.24.8, the look audit:
/// a capital T mid-sentence). Dates keep their capitals.
pub fn mid_sentence(when: &str) -> String {
    for key in ["talk_today", "talk_yesterday"] {
        let day = w(key);
        if let Some(rest) = when.strip_prefix(day.as_str()) {
            return format!("{}{rest}", day.to_lowercase());
        }
    }
    when.to_string()
}

/// Every scheduled text, soonest first, from Settings › Texts (0.25.3): who it's to, its words and when it goes, with
/// the same buttons as a conversation's list; a tap opens the conversation. New ones are written in a conversation.
pub fn scheduled_all(
    list: &[crate::scheduled::Scheduled],
    names: &dyn Fn(&str) -> Option<String>,
    when: &dyn Fn(i64) -> String,
) -> ListPage {
    let mut list = list.to_vec();
    list.sort_by_key(|s| s.at);
    let to = |s: &crate::scheduled::Scheduled| {
        s.numbers
            .iter()
            .map(|n| names(n).unwrap_or_else(|| talk::numbers::format_au(n)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    ListPage {
        kind: kind::SCHEDULED_ALL.into(),
        title: w("talk_scheduled"),
        note: w("talk_scheduled_all_note"),
        empty: w("talk_scheduled_none"),
        items: list
            .iter()
            .map(|s| Item {
                tap: if s.thread > 0 {
                    format!("thread:{}", s.thread)
                } else {
                    String::new()
                },
                title: to(s),
                line: format!(
                    "{} · {}",
                    s.body,
                    fill("talk_sends_at", &[&mid_sentence(&when(s.at))])
                ),
                actions: vec![
                    act("talk_change_time", &format!("sched_time:{}", s.id)),
                    act("talk_send_now", &format!("sched_now:{}", s.id)),
                    act("talk_cancel_text", &format!("sched_cancel:{}", s.id)),
                    act("talk_change_words", &format!("sched_words:{}", s.id)),
                ],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Every group conversation, from Settings › Texts (0.25.3): its name on this phone (or who's in it), who's in it,
/// and Name this group; a tap opens the conversation.
pub fn group_names(
    convs: &[crate::rows::Conversation],
    named: &std::collections::BTreeMap<String, String>,
    names: &dyn Fn(&str) -> Option<String>,
) -> ListPage {
    ListPage {
        kind: kind::GROUP_NAMES.into(),
        title: w("talk_group_names"),
        note: w("talk_group_names_note"),
        empty: w("talk_group_names_none"),
        items: convs
            .iter()
            .filter(|c| c.numbers.len() > 1)
            .map(|c| {
                let key = crate::texting::draft_key(c.thread, &c.numbers);
                let people = c
                    .numbers
                    .iter()
                    .map(|n| names(n).unwrap_or_else(|| talk::numbers::format_au(n)))
                    .collect::<Vec<_>>()
                    .join(", ");
                let name = named.get(&key).filter(|n| !n.trim().is_empty());
                Item {
                    tap: format!("thread:{}", c.thread),
                    title: name.cloned().unwrap_or_else(|| people.clone()),
                    line: if name.is_some() {
                        people
                    } else {
                        w("talk_group_no_name")
                    },
                    actions: vec![act("talk_name_group", &format!("group_name:{key}"))],
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Scheduled texts for a conversation (handover §5.5): each with Change the time, Send now, Cancel and Change the
/// words; the box below writes a new one (then the date and time are picked).
pub fn scheduled(list: &[crate::scheduled::Scheduled], when: &dyn Fn(i64) -> String) -> ListPage {
    ListPage {
        kind: kind::SCHEDULED.into(),
        title: w("talk_scheduled"),
        header: w("talk_scheduled_header"),
        add_hint: w("talk_scheduled_hint"),
        add_label: w("talk_schedule"),
        note: w("talk_scheduled_note"),
        empty: w("talk_scheduled_none"),
        items: list
            .iter()
            .map(|s| Item {
                title: s.body.clone(),
                line: fill("talk_sends_at", &[&mid_sentence(&when(s.at))]),
                actions: vec![
                    act("talk_change_time", &format!("sched_time:{}", s.id)),
                    act("talk_send_now", &format!("sched_now:{}", s.id)),
                    act("talk_cancel_text", &format!("sched_cancel:{}", s.id)),
                    act("talk_change_words", &format!("sched_words:{}", s.id)),
                ],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

fn source_word(c: &PhoneContact) -> String {
    if c.contact.source == talk::takeover::PRIVATE_SOURCE {
        w("talk_private_contacts")
    } else if c.contact.source.is_empty() {
        w("talk_this_phone")
    } else {
        c.contact.source.clone()
    }
}

/// Find duplicates (0.20.4's `ContactsExtras.Duplicates`): each group of contacts that are the same person; a tap
/// picks the one to keep.
pub fn duplicates(
    contacts: &[PhoneContact],
    groups: &[Vec<usize>],
    surname_first: bool,
) -> ListPage {
    ListPage {
        kind: kind::DUPLICATES.into(),
        title: w("talk_find_duplicates"),
        header: if groups.is_empty() {
            String::new()
        } else if groups.len() == 1 {
            w("talk_duplicate_found")
        } else {
            fill("talk_duplicates_found", &[&groups.len().to_string()])
        },
        empty: w("talk_duplicates_none"),
        items: groups
            .iter()
            .enumerate()
            .filter_map(|(gi, g)| {
                let first = contacts.get(*g.first()?)?;
                let name = first.contact.display(surname_first);
                let mut sources: Vec<String> = Vec::new();
                for c in g.iter().filter_map(|i| contacts.get(*i)) {
                    let s = source_word(c);
                    if !sources.contains(&s) {
                        sources.push(s);
                    }
                }
                Some(Item {
                    tap: format!("dup:{gi}"),
                    title: format!("{name} ({})", g.len()),
                    line: sources.join(", "),
                    person: name,
                    number: first
                        .contact
                        .phones
                        .first()
                        .map(|p| p.value.clone())
                        .unwrap_or_default(),
                    ..Item::default()
                })
            })
            .collect(),
        ..ListPage::default()
    }
}

/// One group of duplicates: which to keep. Merging keeps that one, copies in everything the others had, and puts
/// the others in the bin (so it can be undone).
pub fn duplicate_keep(
    contacts: &[PhoneContact],
    group: &[usize],
    gi: usize,
    surname_first: bool,
) -> ListPage {
    ListPage {
        kind: kind::DUPLICATE_KEEP.into(),
        title: w("talk_duplicates_keep"),
        header: w("talk_duplicates_keep_info"),
        items: group
            .iter()
            .filter_map(|i| {
                let c = contacts.get(*i)?;
                let name = c.contact.display(surname_first);
                let numbers: Vec<String> = c
                    .contact
                    .phones
                    .iter()
                    .map(|p| talk::numbers::format_au(&p.value))
                    .collect();
                let line = [source_word(c), numbers.join(", ")]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                Some(Item {
                    title: name.clone(),
                    line,
                    person: name,
                    number: c
                        .contact
                        .phones
                        .first()
                        .map(|p| p.value.clone())
                        .unwrap_or_default(),
                    actions: vec![act("talk_keep_this", &format!("keep:{gi}:{i}"))],
                    ..Item::default()
                })
            })
            .collect(),
        // Contact cleanup (T16): these aren't the same person, so never suggested again
        menu: vec![MenuRow {
            title: w("talk_not_the_same"),
            act: format!("not_same:{gi}"),
            danger: false,
        }],
        ..ListPage::default()
    }
}

/// Emergency contacts (0.20.4's `ContactsExtras.Emergency`): each with Call; Android's own emergency information
/// (what the lock screen shows) is a tap away.
pub fn emergency(contacts: &[PhoneContact], surname_first: bool, calls: bool) -> ListPage {
    let people: Vec<&PhoneContact> = contacts
        .iter()
        .filter(|c| crate::people::is_emergency(&c.contact))
        .collect();
    ListPage {
        kind: kind::EMERGENCY.into(),
        title: w("talk_emergency_contacts"),
        header: w(if people.is_empty() {
            "talk_emergency_none"
        } else {
            "talk_emergency_intro"
        }),
        header_action: Some(act("talk_emergency_phone_info", "emergency_info")),
        note: w("talk_emergency_add_note"),
        items: people
            .iter()
            .map(|c| {
                let name = c.contact.display(surname_first);
                let number = c
                    .contact
                    .phones
                    .first()
                    .map(|p| p.value.clone())
                    .unwrap_or_default();
                let mut actions = Vec::new();
                if calls && !number.is_empty() {
                    actions.push(act("talk_call", &format!("call:{number}")));
                }
                actions.push(act(
                    "talk_emergency_take_off",
                    &format!("emergency_off:{}", c.lookup),
                ));
                Item {
                    tap: format!("contact:{}", c.lookup),
                    title: format!("✱ {name}"),
                    line: talk::numbers::format_au(&number),
                    person: name,
                    number,
                    actions,
                    danger_last: true,
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// The people with "It's been a while" (0.24.7): each with how often, a tap opens them, Turn off.
pub fn checkins(contacts: &[PhoneContact], k: &crate::kept::Kept, surname_first: bool) -> ListPage {
    let items = crate::checkin::people(k)
        .into_iter()
        .map(|(digits, name, every)| {
            let found = contacts.iter().find(|c| {
                c.contact
                    .phones
                    .iter()
                    .any(|p| talk::numbers::digits(&p.value) == digits)
            });
            let shown = found.map_or(name, |c| c.contact.display(surname_first));
            let (key, n) = crate::checkin::words(every);
            Item {
                tap: found.map_or(String::new(), |c| format!("contact:{}", c.lookup)),
                title: shown.clone(),
                line: crate::fill(key, &[&n.to_string()]),
                person: shown,
                actions: vec![act(
                    "talk_checkin_turn_off",
                    &format!("checkin_off:{digits}"),
                )],
                danger_last: true,
                ..Item::default()
            }
        })
        .collect();
    ListPage {
        kind: kind::CHECKINS.into(),
        title: w("talk_checkin_people"),
        header: w("talk_checkin_line"),
        empty: w("talk_checkin_people_empty"),
        items,
        ..ListPage::default()
    }
}

/// Sounds for people and groups (0.20.4's Notifications › Sounds for people and groups): each with Change and Remove.
pub fn sounds(list: &[talk::extras::Sound]) -> ListPage {
    ListPage {
        kind: kind::SOUNDS.into(),
        title: w("talk_sounds"),
        header: w("talk_sounds_header"),
        note: w("talk_sounds_note"),
        empty: w("talk_sounds_none"),
        items: list
            .iter()
            .map(|s| Item {
                title: s.label.clone(),
                line: w(match (s.key.starts_with("g:"), s.uri.is_some()) {
                    (true, true) => "talk_sound_group_own",
                    (true, false) => "talk_sound_group_silent",
                    (false, true) => "talk_sound_own",
                    (false, false) => "talk_sound_silent",
                }),
                actions: vec![
                    act("talk_sound_change", &format!("sound_change:{}", s.key)),
                    act("talk_sound_remove", &format!("sound_remove:{}", s.key)),
                ],
                danger_last: true,
                ..Item::default()
            })
            .collect(),
        ..ListPage::default()
    }
}

/// Muted conversations (Notifications › Muted conversations): each until when, with Unmute.
pub fn muted(
    convs: &[Conversation],
    muted: &std::collections::BTreeMap<i64, i64>,
    names: &dyn Fn(&str) -> Option<String>,
    when: &dyn Fn(i64) -> String,
) -> ListPage {
    ListPage {
        kind: kind::MUTED.into(),
        title: w("talk_muted_conversations"),
        empty: w("talk_muted_none"),
        items: muted
            .iter()
            .map(|(thread, until)| {
                let title = convs
                    .iter()
                    .find(|c| c.thread == *thread)
                    .map(|c| {
                        c.numbers
                            .iter()
                            .map(|n| names(n).unwrap_or_else(|| talk::numbers::format_au(n)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_else(|| w("talk_a_conversation"));
                Item {
                    tap: format!("thread:{thread}"),
                    title,
                    line: if *until == i64::MAX {
                        w("talk_muted_until_unmuted")
                    } else {
                        fill("talk_muted_until", &[&when(*until)])
                    },
                    actions: vec![act("talk_unmute", &format!("mute:{thread}:0"))],
                    ..Item::default()
                }
            })
            .collect(),
        ..ListPage::default()
    }
}

/// The quick replies in at most two rows that fit `room` (logical pixels across, inside the margins): each row's
/// replies by their place, and whether some didn't fit (they're under More, the last chip of the second row). Widths
/// are a little generous (9 px a letter, the chip's 28 px of padding, 8 px between), so a chip is never cut by the
/// screen's edge (0.24.8, the look audit).
pub fn reply_rows(replies: &[String], room: f32) -> (Vec<usize>, Vec<usize>, bool) {
    let chip = |s: &str| s.chars().count() as f32 * 9.0 + 28.0;
    let fits = |row: &[usize], extra: f32| {
        let used: f32 = row
            .iter()
            .filter_map(|i| replies.get(*i))
            .map(|r| chip(r) + 8.0)
            .sum();
        used + extra <= room
    };
    let mut one = Vec::new();
    let mut two = Vec::new();
    let mut left = false;
    for (i, r) in replies.iter().enumerate() {
        if two.is_empty() && fits(&one, chip(r)) {
            one.push(i);
        } else if fits(&two, chip(r)) {
            two.push(i);
        } else {
            left = true;
            break;
        }
    }
    if left {
        // room for More at the end of the second row
        let more = chip(&w("talk_more"));
        while !fits(&two, more) && two.pop().is_some() {}
    }
    (one, two, left)
}

#[cfg(test)]
mod fold_tests {
    use super::*;

    /// A slow drag from the top to `to` and back, one pixel a frame, where folding the title makes the bar `bar` px
    /// shorter, so the same content reads as that much less scrolled (the feedback that made it jitter). Each frame
    /// settles for at most 10 rounds; the count is how often the title changed.
    fn drag(rule: &dyn Fn(bool, f32) -> bool, bar: f32, to: i32) -> usize {
        let mut folded = false;
        let mut changes = 0;
        let frame = |finger: f32, folded: &mut bool, changes: &mut usize| {
            for _ in 0..10 {
                let seen = finger - if *folded { bar } else { 0.0 };
                let next = rule(*folded, seen.max(0.0));
                if next == *folded {
                    break;
                }
                *folded = next;
                *changes += 1;
            }
        };
        for f in (0..=to).chain((0..=to).rev()) {
            frame(f as f32, &mut folded, &mut changes);
        }
        changes
    }

    #[test]
    fn the_big_title_folds_once_and_unfolds_once() {
        // Core's own rule (folded from 24px) with a 40px bar: it flips back and forth many times around the point
        let core = |_: bool, s: f32| s >= 24.0;
        assert!(drag(&core, 40.0, 120) > 4, "today's jitter, for the record");
        // ours: once down, once back up, for any bar change up to 60px
        for bar in [0.0, 24.0, 40.0, 60.0] {
            assert_eq!(drag(&title_folded, bar, 200), 2, "bar {bar}");
        }
        // a drag that never gets far enough never folds it
        assert_eq!(drag(&title_folded, 40.0, 60), 0);
    }

    #[test]
    fn a_pinned_tap_does_what_the_tab_is_for() {
        use talk::flavour::Flavour;
        assert_eq!(pinned_tap(0, Flavour::Talk), PinTap::Call);
        assert_eq!(pinned_tap(1, Flavour::Talk), PinTap::Message);
        assert_eq!(pinned_tap(2, Flavour::Talk), PinTap::Open);
        assert_eq!(pinned_tap(0, Flavour::Phone), PinTap::Call);
        assert_eq!(pinned_tap(1, Flavour::Messages), PinTap::Message);
        assert_eq!(pinned_tap(2, Flavour::Contacts), PinTap::Open);
        assert_eq!(pinned_tap(0, Flavour::Contacts), PinTap::Open);
        assert_eq!(
            crate::fill(pinned_tap_word(0, Flavour::Talk), &["Sarah"]),
            "Call Sarah"
        );
        assert_eq!(
            crate::fill(pinned_tap_word(1, Flavour::Talk), &["Sarah"]),
            "Message Sarah"
        );
        assert_eq!(
            crate::fill(pinned_tap_word(2, Flavour::Talk), &["Sarah"]),
            "Open Sarah"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversations_links_and_files_are_listed_with_their_site_and_kind() {
        assert_eq!(site_of("https://www.Cafe.example/menu?x=1"), "cafe.example");
        assert_eq!(site_of("www.plenty.example"), "plenty.example");
        assert_eq!(site_of("http://sam@shop.example:8080/a"), "shop.example");
        assert_eq!(file_kind("audio/amr"), w("talk_voice_message"));
        assert_eq!(file_kind("text/x-vCard"), w("talk_media_contact_card"));
        assert_eq!(file_kind("application/pdf"), w("talk_media_pdf"));
        assert_eq!(file_kind("application/zip"), w("talk_media_file"));
        let links = [MediaLink {
            link: "https://cafe.example/menu".into(),
            date: 5,
        }];
        let files = [MediaFile {
            part: 9,
            name: String::new(),
            content_type: "text/x-vcard".into(),
            date: 6,
        }];
        let page = media(&links, &files, &|_| "Today".into());
        assert_eq!(page.kind, kind::MEDIA);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].head, w("talk_media_links"));
        assert_eq!(page.items[0].title, "cafe.example");
        assert_eq!(page.items[0].tap, "open_link:https://cafe.example/menu");
        assert_eq!(page.items[1].head, w("talk_media_files"));
        assert_eq!(page.items[1].title, w("talk_media_contact_card"));
        assert_eq!(page.items[1].tap, "open_part:9");
        assert!(media(&[], &[], &|_| String::new()).items.is_empty());
    }

    #[test]
    fn a_calls_page_shows_how_long_each_call_lasted() {
        assert_eq!(call_line("Today 3:32 pm", 125), "Today 3:32 pm · 2 min 5 s");
        assert_eq!(
            call_line("Today 3:32 pm", 3725),
            "Today 3:32 pm · 1 h 2 min"
        );
        assert_eq!(call_line("18 Dec 6:40 pm", 0), "18 Dec 6:40 pm");
        use talk::calls::Row as CallRow;
        let g = Group {
            calls: vec![
                CallRow {
                    id: "8".into(),
                    number: "0400111222".into(),
                    kind: 2,
                    start: 2000,
                    duration: 125,
                    ..CallRow::default()
                },
                CallRow {
                    id: "7".into(),
                    number: "0400111222".into(),
                    kind: 3,
                    start: 1000,
                    ..CallRow::default()
                },
            ],
        };
        let none = |_: &str, _: i64| None;
        let when = |_: i64| "Today".to_string();
        let p = call_details(&g, "Sam", &none, &when, &DetailsCan::default());
        let lines: Vec<&str> = p.items.iter().map(|i| i.line.as_str()).collect();
        assert_eq!(lines, ["Today · 2 min 5 s", "Today"]);
        let red: Vec<bool> = p.items.iter().map(|i| i.danger).collect();
        assert_eq!(red, [false, true], "the missed call in red");
        let ways: Vec<i32> = p
            .items
            .iter()
            .filter_map(|i| i.call.as_ref())
            .map(|c| c.0)
            .collect();
        assert_eq!(ways, [1, 2], "out, then missed, as HistoryList draws them");
        assert_eq!(
            p.items[1].call.as_ref().map(|c| c.2.as_str()),
            Some(""),
            "no length"
        );
    }

    #[test]
    fn call_details_texts_adds_copies_blocks_reports_and_deletes() {
        use talk::calls::Row as CallRow;
        let g = Group {
            calls: vec![CallRow {
                id: "7".into(),
                number: "0400111222".into(),
                kind: 3,
                start: 1000,
                ..CallRow::default()
            }],
        };
        let none = |_: &str, _: i64| None;
        let when = |_: i64| "Today".to_string();
        let can = DetailsCan {
            line: 4,
            calls: true,
            texts: true,
            ..DetailsCan::default()
        };
        let p = call_details(&g, "0400 111 222", &none, &when, &can);
        // TD-01: the card's shortcuts are Call, Text and Add (someone unknown); the rest is in the ⋮
        let card = p.card.clone().unwrap_or_default();
        let shortcuts: Vec<&str> = card.shortcuts.iter().map(|s| s.act.as_str()).collect();
        assert_eq!(
            shortcuts,
            [
                "call:0400111222",
                "text_back:0400111222",
                "add_contact:0400111222"
            ]
        );
        assert!(card.line.is_empty(), "the number isn't said twice");
        let acts: Vec<&str> = p.menu.iter().map(|m| m.act.as_str()).collect();
        for want in [
            "copy:0400111222",
            "add_to:0400111222",
            "block:0400111222",
            "scam:0400111222",
            "delete_calls:4",
        ] {
            assert!(acts.contains(&want), "{want}");
        }
        assert!(p.menu.last().is_some_and(|m| m.danger), "Delete is red");
        assert!(
            p.items.iter().all(|i| i.actions.is_empty()),
            "no row of buttons"
        );
        // a contact's number opens them; a reported one says Not a scam
        let can = DetailsCan {
            contact: Some("k4".into()),
            reported: true,
            blocked: true,
            calls: true,
            ..DetailsCan::default()
        };
        let p = call_details(&g, "Sam", &none, &when, &can);
        let card = p.card.clone().unwrap_or_default();
        assert_eq!(card.line, "0400 111 222");
        let shortcuts: Vec<&str> = card.shortcuts.iter().map(|s| s.act.as_str()).collect();
        assert_eq!(shortcuts, ["call:0400111222", "contact:k4"]);
        let acts: Vec<&str> = p.menu.iter().map(|m| m.act.as_str()).collect();
        assert!(acts.contains(&"not_scam:0400111222"));
        assert!(acts.contains(&"unblock:0400111222"));
        assert!(!acts.contains(&"add_to:0400111222"));
        // the calls themselves are still there, each with its note
        assert!(p.items.iter().any(|i| i.tap == "note:7:1000"));
    }

    #[test]
    fn select_calls_and_blocked_words() {
        use talk::calls::Row as CallRow;
        let line = |n: &str| Group {
            calls: vec![CallRow {
                number: n.into(),
                kind: 1,
                ..CallRow::default()
            }],
        };
        let lines = vec![line("0400111222"), line("0400333444")];
        let name = |n: &str| n.to_string();
        let when = |_: i64| String::new();
        let p = select_calls(&lines, &[], &name, &when);
        assert_eq!(p.items.len(), 2);
        assert!(p.header_action.is_none());
        let p = select_calls(&lines, &[1], &name, &when);
        assert!(p.items[1].unread);
        assert_eq!(p.header_action.as_ref().unwrap().1, "delete_picked");
        let b = blocked_words(&["prize".to_string()]);
        assert_eq!(b.items[0].actions[0].1, "word_remove:0");
        assert!(!b.add_hint.is_empty());
    }
    use serde_json::json;

    fn when(at: i64) -> String {
        format!("at {at}")
    }

    #[test]
    fn voicemail_lists_and_searches() {
        let mut r = plenty_shell::rows::Row::new();
        for (k, v) in [
            ("_id", json!(7)),
            ("number", json!("0412345678")),
            ("date", json!(1000)),
            ("duration", json!(65)),
            ("transcription", json!("Call me back")),
            ("has_content", json!(1)),
            ("is_read", json!(0)),
        ] {
            r.insert(k.into(), v);
        }
        let m = voicemails_from_rows(&[r]);
        assert_eq!(m[0].id, "7");
        assert!(m[0].has_audio && !m[0].read);
        let names = |_: &str| Some("Jess".to_string());
        let page = voicemail("101", "Telstra", &m, &[], &|_| None, &names, &when, "");
        assert_eq!(page.header, "101 · Telstra");
        assert_eq!(page.items[0].line, "at 1000 · 1 min 5 s");
        assert_eq!(page.items[0].note, "Call me back");
        assert!(page.items[0].unread);
        assert_eq!(page.items[0].actions[1].1, "call:0412345678");
        assert_eq!(page.items[0].actions.len(), 3, "it has words already");
        // a message without words offers Turn into words; one 0.20.4 turned into words shows them
        let mut bare = m.clone();
        bare[0].transcription.clear();
        let page = voicemail("101", "", &bare, &[], &|_| None, &names, &when, "");
        assert_eq!(page.items[0].actions[3].1, "vm_words:7");
        let kept = |_: &str| Some("Ring me".to_string());
        let page = voicemail("101", "", &bare, &[], &kept, &names, &when, "");
        assert!(page.items[0].note.starts_with("Ring me"));
        assert_eq!(page.items[0].actions.len(), 3);
        assert!(
            voicemail("101", "", &m, &[], &|_| None, &names, &when, "pizza")
                .items
                .is_empty()
        );
        assert_eq!(
            voicemail("101", "", &m, &[], &|_| None, &names, &when, "back")
                .items
                .len(),
            1
        );
    }

    #[test]
    fn quick_replies_fit_two_rows_and_the_rest_go_under_more() {
        let r: Vec<String> = "Yes|No|On my way|Call you later|Running late"
            .split('|')
            .map(String::from)
            .collect();
        // all on one row when there's room
        assert_eq!(reply_rows(&r, 1000.0), (vec![0, 1, 2, 3, 4], vec![], false));
        // "Yes" 55, "No" 46, "On my way" 109, "Call you later" 154, "Running late" 136 (and 8 between)
        let (one, two, more) = reply_rows(&r, 300.0);
        assert_eq!(one, [0, 1, 2]);
        assert_eq!(two, [3, 4]);
        assert!(!more);
        // too narrow for two rows: the second row keeps room for More (64 wide)
        let (one, two, more) = reply_rows(&r, 220.0);
        assert_eq!(one, [0, 1]);
        assert_eq!(two, [2]);
        assert!(more);
        let (one, two, more) = reply_rows(&r, 160.0);
        assert_eq!(one, [0, 1]);
        assert!(two.is_empty());
        assert!(more);
    }

    #[test]
    fn a_moment_mid_sentence_has_no_capital_day() {
        assert_eq!(mid_sentence("Today 3:00 pm"), "today 3:00 pm");
        assert_eq!(mid_sentence("Yesterday 9:15 am"), "yesterday 9:15 am");
        assert_eq!(mid_sentence("Mon 28 Dec 3:00 pm"), "Mon 28 Dec 3:00 pm");
    }

    #[test]
    fn lengths_read_as_words() {
        assert_eq!(length(45), "45 s");
        assert_eq!(length(65), "1 min 5 s");
        assert_eq!(length(240), "4 min");
        assert_eq!(length(2 * 3600 + 18 * 60 + 19), "2 h 18 min");
        assert_eq!(length(3600), "1 h");
        assert_eq!(length(-5), "0 s");
    }

    fn notice_row(id: i64, body: &str, date: i64, read: i64) -> plenty_shell::rows::Row {
        let mut r = plenty_shell::rows::Row::new();
        for (k, v) in [
            ("_id", json!(id)),
            ("thread_id", json!(40 + id)),
            ("body", json!(body)),
            ("date", json!(date)),
            ("read", json!(read)),
        ] {
            r.insert(k.into(), v);
        }
        r
    }

    #[test]
    fn the_carriers_notices_are_listed_with_the_voicemail() {
        // made-up numbers; 25 December 2026 15:20 in Sydney (UTC+11) when the text came
        let came = 1_798_156_800_000 + 4 * 3_600_000 + 20 * 60_000;
        let left = [
            "You have a new voicemail from 0491 570 156.",
            " Message was left on 25/12/2026 at 3:18 PM. Call 101 to listen.",
        ]
        .concat();
        let rows = [
            notice_row(1, &left, came, 0),
            notice_row(2, "See you at 6", came, 0),
            notice_row(3, "You missed a call from 0491 570 157.", came - 60_000, 1),
        ];
        let sydney = |_: i64| 11 * 3_600_000;
        let ns = notices_from_rows(&rows, &sydney, &[]);
        assert_eq!(ns.len(), 2, "an ordinary text isn't a notice");
        // the call's own time from the notice: 3:18 pm Sydney, two minutes before the text came
        assert_eq!(ns[0].date, came - 2 * 60_000);
        assert_eq!(ns[1].date, came - 60_000, "no time: when it came");
        let names = |n: &str| (n == "0491 570 156").then(|| "Alex".to_string());
        let page = voicemail("", "", &[], &ns, &|_| None, &names, &when, "");
        assert_eq!(page.items.len(), 2);
        // the missed call is the newer
        let vm = &page.items[1];
        assert_eq!(vm.title, "Alex");
        assert!(vm.unread);
        assert_eq!(vm.tap, "thread:41");
        let acts: Vec<&str> = vm.actions.iter().map(|a| a.1.as_str()).collect();
        assert_eq!(acts, ["call:101", "call:0491 570 156"]);
        assert!(vm.line.ends_with(&w("talk_notice_voicemail")));
        let missed = &page.items[0];
        assert_eq!(missed.title, "0491 570 157");
        assert!(!missed.unread);
        assert!(missed.line.ends_with(&w("talk_notice_missed")));
        let acts: Vec<&str> = missed.actions.iter().map(|a| a.1.as_str()).collect();
        assert_eq!(acts, ["call:0491 570 157"]);
        // newest first with the phone's own messages, and found by a search for the name
        let m = [Voicemail {
            id: "9".into(),
            number: "0491570158".into(),
            date: came - 30_000,
            has_audio: true,
            ..Voicemail::default()
        }];
        let page = voicemail("101", "", &m, &ns, &|_| None, &names, &when, "");
        let taps: Vec<&str> = page.items.iter().map(|i| i.tap.as_str()).collect();
        assert_eq!(taps, ["vm_play:9", "thread:43", "thread:41"]);
        let page = voicemail("101", "", &m, &ns, &|_| None, &names, &when, "alex");
        assert_eq!(page.items.len(), 1);
        // the query asks only for texts that came in with a notice's words
        let q = notices_query(&[]).to_json();
        assert!(q.contains("type = 1 AND (body LIKE ?"), "{q}");
        assert!(q.contains("%voicemail%"), "{q}");
        // and a taught wording's first words
        let q = notices_query(&["telco:".into()]).to_json();
        assert!(q.contains("%telco:%"), "{q}");
    }

    #[test]
    fn conversation_details_is_a_card_then_its_rows_in_groups() {
        let c = Conversation {
            thread: 12,
            numbers: vec!["0491570156".into()],
            ..Conversation::default()
        };
        let none = |_: &str| None;
        let open = |_: &str| false;
        let can = ConversationCan {
            calls: true,
            scheduled: 2,
            ..ConversationCan::default()
        };
        let p = conversation_details(&c, &none, &open, &when, &can);
        let card = p.card.clone().unwrap_or_default();
        assert_eq!(card.name, "0491 570 156");
        assert!(card.line.is_empty(), "the number isn't said twice");
        let shortcuts: Vec<&str> = card.shortcuts.iter().map(|s| s.act.as_str()).collect();
        assert_eq!(shortcuts, ["call:0491570156", "add_contact:0491570156"]);
        let taps: Vec<&str> = p.items.iter().map(|i| i.tap.as_str()).collect();
        assert_eq!(
            taps,
            [
                "mute_ask:12",
                "scheduled:12",
                "media:12",
                "pin_conv:12",
                "archive:12",
                "block:0491570156",
                "scam:0491570156",
                "delete_conv:12"
            ]
        );
        let heads: Vec<&str> = p.items.iter().map(|i| i.head.as_str()).collect();
        assert_eq!(heads[0], w("talk_this_conversation"));
        assert_eq!(heads[5], w("talk_block_or_delete"));
        assert!(heads.iter().filter(|h| !h.is_empty()).count() == 2);
        assert!(p.items.iter().all(|i| i.actions.is_empty()), "no buttons");
        assert!(p.items.last().is_some_and(|i| i.danger), "Delete is red");
        assert_eq!(p.items.iter().filter(|i| i.danger).count(), 1);
        assert_eq!(p.items[0].line, w("talk_notifications_on"));
        // known, muted, pinned, archived, blocked and reported: each says so and undoes it
        let names = |_: &str| Some("Alex".to_string());
        let shut = |_: &str| true;
        let can = ConversationCan {
            muted_until: Some(i64::MAX),
            archived: true,
            pinned: true,
            reported: true,
            contact: Some("k9".into()),
            ..ConversationCan::default()
        };
        let p = conversation_details(&c, &names, &shut, &when, &can);
        let card = p.card.clone().unwrap_or_default();
        assert_eq!(card.line, "0491 570 156");
        let shortcuts: Vec<&str> = card.shortcuts.iter().map(|s| s.act.as_str()).collect();
        assert_eq!(shortcuts, ["contact:k9"]);
        let taps: Vec<&str> = p.items.iter().map(|i| i.tap.as_str()).collect();
        for want in [
            "mute:12:0",
            "unpin_conv:12",
            "unarchive:12",
            "unblock:0491570156",
            "not_scam:0491570156",
        ] {
            assert!(taps.contains(&want), "{want}");
        }
        // a group chat: its people first, each with its buttons, and no scam row
        let g = Conversation {
            thread: 13,
            numbers: vec!["0491570157".into(), "0491570158".into()],
            ..Conversation::default()
        };
        let p = conversation_details(&g, &none, &open, &when, &ConversationCan::default());
        let card = p.card.clone().unwrap_or_default();
        assert_eq!(card.line, fill("talk_group_count", &["2"]));
        assert_eq!(p.items[0].head, w("talk_people"));
        assert_eq!(p.items[0].actions.len(), 2);
        assert!(!p.items.iter().any(|i| i.tap.starts_with("scam:")));
    }

    #[test]
    fn speed_dial_both_ways() {
        let t = set_speed_dial("", "5 0412 345 678", &|_| Some("Jess".into())).unwrap();
        assert_eq!(speed_dial_for(&t, "5").as_deref(), Some("0412 345 678"));
        assert_eq!(speed_dial_for(&t, "6"), None);
        assert_eq!(speed_dials(&t).len(), 8 + 1 - 1);
        let page = speed_dial(&t);
        assert_eq!(page.items.len(), 8);
        assert!(page.items[3].line.contains("Jess"));
        let cleared = clear_speed_dial(&t, 5);
        assert_eq!(speed_dial_for(&cleared, "5"), None);
        assert!(set_speed_dial("", "1 000", &|_| None).is_none());
        assert!(set_speed_dial("", "x", &|_| None).is_none());
        // Fossify's own shape reads
        let fossify = r#"[{"id":2,"number":"0400000000","displayName":"Sam"}]"#;
        assert_eq!(speed_dials(fossify)[0].name, "Sam");
    }

    #[test]
    fn blocked_files_and_replies() {
        assert_eq!(
            blocked_import("0412 345 678\n\n+61400000000, 0412 345 678\nhello"),
            vec!["0412 345 678".to_string(), "+61400000000".to_string()]
        );
        assert_eq!(blocked_export(&["1".into(), "2".into()]), "1\n2\n");
        assert_eq!(
            quick_replies_text(&["Hi \"you\"".into()]),
            r#"["Hi \"you\""]"#
        );
        assert_eq!(
            quick_replies(&["On my way".into()]).items[0].actions[2].1,
            "reply_remove:0"
        );
        // DA-04: moved up and down, and no more than ten
        let three: Vec<String> = ["a", "b", "c"].iter().map(|x| x.to_string()).collect();
        let p = quick_replies(&three);
        assert!(p.items[0].actions[0].0.is_empty(), "the first can't go up");
        assert_eq!(p.items[1].actions[0].1, "reply_up:1");
        assert_eq!(p.items[1].actions[1].1, "reply_down:1");
        assert!(p.items[2].actions[1].0.is_empty(), "the last can't go down");
        assert_eq!(move_reply(&three, 1, true), ["b", "a", "c"]);
        assert_eq!(move_reply(&three, 1, false), ["a", "c", "b"]);
        assert_eq!(move_reply(&three, 0, true), three);
        assert_eq!(move_reply(&three, 2, false), three);
        let ten: Vec<String> = (0..MOST_REPLIES).map(|i| i.to_string()).collect();
        assert!(quick_replies(&ten).add_hint.is_empty());
        assert!(!quick_replies(&three).add_hint.is_empty());
        assert!(blocked(&[], false).add_hint.is_empty());
        // the Blocked page says plainly what's never blocked (TALK-08)
        assert!(blocked(&[], true).note.contains("000"));
    }

    #[test]
    fn new_conversation_finds_people_and_numbers() {
        let c = PhoneContact {
            contact: Contact {
                given: "Jess".into(),
                phones: vec![talk::records::Labelled {
                    value: "0412 345 678".into(),
                    kind: 2,
                    label: String::new(),
                }],
                ..Contact::default()
            },
            ..PhoneContact::default()
        };
        let page = new_conversation(std::slice::from_ref(&c), "jes", false);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].tap, "text:0412 345 678");
        let typed = new_conversation(&[], "0499 111 222", false);
        assert_eq!(typed.items[0].tap, "text:0499 111 222");
        let by_digits = new_conversation(std::slice::from_ref(&c), "345", false);
        assert_eq!(by_digits.items.len(), 2);
    }

    #[test]
    fn timeline_newest_first() {
        let page = timeline(
            "Jess",
            &[
                Moment::Text(5, true, "Hi".into()),
                Moment::Call("1".into(), 9, 3, Some("Ring back".into())),
            ],
            &when,
        );
        assert_eq!(page.items[0].note, "Ring back");
        assert_eq!(page.items[1].note, "Hi");
        assert_eq!(page.title, "Everything with Jess");
    }

    #[test]
    fn a_line_in_calls_says_the_kind_never_the_number() {
        use talk::records::call_type as t;
        assert_eq!(call_kind_words(t::OUTGOING, 0), "No answer");
        assert_eq!(call_kind_words(t::OUTGOING, 65), "Outgoing");
        assert_eq!(call_kind_words(t::MISSED, 0), "Missed");
        assert_eq!(call_kind_words(t::INCOMING, 30), "Incoming");
        assert_eq!(call_kind_words(t::REJECTED, 0), "Declined");
        for kind in 1..=7 {
            let words = call_kind_words(kind, 0);
            assert!(!words.chars().any(|c| c.is_ascii_digit()), "{words}");
        }
    }
}
