//! A conversation's photos, links and files (T2, Plenty Core 0.35.1's MediaGrid), from its conversation details and
//! its ⋮: the photos and videos its picture messages carried in a grid (newest first), then its links and files. A
//! tap opens a photo, a video or a file in an app that shows it; a link opens in the browser, asking first when it
//! came from someone who isn't in Contacts. Everything is read from the phone's own message store when the page
//! opens; nothing is copied or kept.

use std::cell::RefCell;

use slint::{Model, SharedString};
use talk_logic::lists::{MediaFile, MediaLink};
use talk_logic::{fill, w};

use crate::{model, AppPhone, MediaItem, TalkWindow, Ui};

/// The most photos and videos drawn, and the newest picture messages read for them.
const MOST_PICTURES: usize = 120;
const MOST_MESSAGES: usize = 400;

/// A photo or video in the grid.
#[derive(Clone)]
struct Picture {
    part: i64,
    content_type: String,
    name: String,
}

thread_local! {
    /// The grid's photos and videos, in its order.
    static SHOWN: RefCell<Vec<Picture>> = const { RefCell::new(Vec::new()) };
    /// The page's files.
    static FILES: RefCell<Vec<MediaFile>> = const { RefCell::new(Vec::new()) };
}

/// Everything in conversation `thread`: the grid filled, the links and files given back for the list.
pub(crate) fn gather(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    thread: i64,
) -> (Vec<MediaLink>, Vec<MediaFile>) {
    let offset = phone.offset(phone.now());
    let mut links: Vec<MediaLink> = Vec::new();
    let mut files = Vec::new();
    let mut pictures = Vec::new();
    let mut items = Vec::new();
    let mms = phone
        .query(&talk_logic::rows::mms_thread_query(thread))
        .map(|r| talk_logic::rows::mms_from_rows(&r))
        .unwrap_or_default();
    let newest = mms.iter().rev().filter(|m| m.waiting.is_none());
    for m in newest.take(MOST_MESSAGES) {
        let parts = phone
            .query(&talk_logic::rows::mms_parts_query(m.id))
            .map(|r| talk_logic::rows::mms_parts_from_rows(&r))
            .unwrap_or_default();
        for p in parts {
            let ct = p.content_type.to_ascii_lowercase();
            if ct.starts_with("text/plain") {
                for link in talk_logic::texting::links_in(&p.text) {
                    links.push(MediaLink { link, date: m.date });
                }
            } else if ct.starts_with("image/") || ct.starts_with("video/") {
                if pictures.len() >= MOST_PICTURES {
                    continue;
                }
                let video = ct.starts_with("video/");
                // a photo's own small picture; a video shows the photo icon with "Video" spoken
                let picture = if video {
                    None
                } else {
                    phone
                        .read_bytes(&talk_logic::voice::part_uri(p.id), 8 * 1024 * 1024)
                        .and_then(|b| crate::more::image_of(&b, 240))
                };
                let when = crate::day_label(m.date, phone.now(), offset);
                let key = if video {
                    "talk_media_video_spoken"
                } else {
                    "talk_media_photo_spoken"
                };
                let spoken = fill(key, &[&when]);
                items.push(MediaItem {
                    has_picture: picture.is_some(),
                    picture: picture.unwrap_or_default(),
                    length: if video {
                        w("talk_media_video").into()
                    } else {
                        SharedString::new()
                    },
                    spoken: spoken.into(),
                    chosen: false,
                });
                pictures.push(Picture {
                    part: p.id,
                    content_type: ct,
                    name: p.name,
                });
            } else if ct != "application/smil" {
                files.push(MediaFile {
                    part: p.id,
                    name: p.name,
                    content_type: ct,
                    date: m.date,
                });
            }
        }
    }
    let texts = phone
        .query(&talk_logic::rows::thread_texts_query(thread))
        .map(|r| talk_logic::rows::texts_from_rows(&r))
        .unwrap_or_default();
    for t in &texts {
        for link in talk_logic::texting::links_in(&t.body) {
            links.push(MediaLink { link, date: t.date });
        }
    }
    // newest first, each link once
    links.sort_by_key(|l| std::cmp::Reverse(l.date));
    let mut seen = std::collections::HashSet::new();
    links.retain(|l| seen.insert(l.link.to_lowercase()));
    win.set_list_media_title(w("talk_media_photos").into());
    win.set_list_media(model(items));
    SHOWN.with(|s| *s.borrow_mut() = pictures);
    FILES.with(|f| f.borrow_mut().clone_from(&files));
    (links, files)
}

/// No grid (any other list).
pub(crate) fn clear(win: &TalkWindow) {
    if win.get_list_media().row_count() > 0 {
        win.set_list_media(model(Vec::new()));
    }
    SHOWN.with(|s| s.borrow_mut().clear());
    FILES.with(|f| f.borrow_mut().clear());
}

/// Opens part `part` (its bytes, its type and a name for it) in an app that shows it.
fn open_part(win: &TalkWindow, phone: &dyn AppPhone, part: i64, content_type: &str, name: &str) {
    let bytes = phone
        .read_bytes(&talk_logic::voice::part_uri(part), 16 * 1024 * 1024)
        .filter(|b| !b.is_empty());
    let name = if name.is_empty() {
        format!("part-{part}")
    } else {
        name.to_string()
    };
    let opened = bytes.is_some_and(|b| phone.open_bytes(&name, content_type, &b));
    if !opened {
        win.set_undo_label(SharedString::new());
        win.set_message(w("talk_media_cant_open").into());
    }
}

/// A tap on the grid's photo or video `i`.
pub(crate) fn picture_tapped(win: &TalkWindow, phone: &dyn AppPhone, i: usize) {
    if let Some(p) = SHOWN.with(|s| s.borrow().get(i).cloned()) {
        open_part(win, phone, p.part, &p.content_type, &p.name);
    }
}

/// A file's tap (`open_part:<part>`).
pub(crate) fn file_tapped(win: &TalkWindow, phone: &dyn AppPhone, part: &str) {
    let Ok(part) = part.parse::<i64>() else {
        return;
    };
    let file = FILES.with(|f| f.borrow().iter().find(|f| f.part == part).cloned());
    if let Some(f) = file {
        open_part(win, phone, f.part, &f.content_type, &f.name);
    }
}

/// Whether everyone with these numbers is in Contacts.
fn all_known(u: &Ui, numbers: &[String]) -> bool {
    numbers.iter().all(|n| u.contact_for(n).is_some())
}

/// A link's tap (`open_link:<link>`): opened, asking first when someone in the conversation isn't in Contacts.
pub(crate) fn link_tapped(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, link: &str) {
    let link = if link.to_ascii_lowercase().starts_with("www.") {
        format!("https://{link}")
    } else {
        link.to_string()
    };
    let about = u.more.list.about.clone();
    let conversation = u.convs.iter().find(|c| c.thread.to_string() == about);
    let known = conversation.is_some_and(|c| all_known(u, &c.numbers));
    if known {
        phone.open_link(&link);
        return;
    }
    let site = talk_logic::lists::site_of(&link);
    crate::shared_rows::ask(
        win,
        &w("talk_open_link_title"),
        &fill("talk_open_link_body", &[&site]),
        &w("talk_open_link"),
        &w("talk_not_now"),
        move |_win, phone, _u| phone.open_link(&link),
    );
}
