//! Deleting thousands at once (0.24.8; Declan, 25 Dec 2026: Talk closed when he selected all 2,500 contacts and
//! deleted them; it deleted them in stages after that). The work goes to a thread of its own with a store of its own
//! ([`AppPhone::work_later`]), never the screen's. Android's stores are written at most
//! [`talk_logic::bulk::CHUNK`] rows at a time; a batch Android refuses is tried one by one, so it loses none of the
//! rest. The screen says "Deleting 400 of 2,500…" as it goes, and then how many went. Plenty Core 0.34.7's
//! `bulk_glue!` takes this over.

use slint::SharedString;
use talk::records::Contact;
use talk_logic::bin;
use talk_logic::bulk::{adding, batches, deleted, deleting, joined, CHUNK};
use talk_logic::kept::Kept;

use crate::{AppPhone, Job, Ui};

/// A contact to delete: what the bin keeps of it and what takes it out of Android's store.
#[derive(Clone)]
pub(crate) struct GoneContact {
    contact: Contact,
    lookup: String,
    raw: Vec<String>,
    private: Option<String>,
    title: String,
}

/// Runs `job` on the phone's own thread for it, or here, with the app's store, where there's none.
fn run(phone: &dyn AppPhone, u: &Ui, job: Job) {
    if let Some(job) = phone.work_later(job) {
        job(phone, &u.k);
    }
}

/// Words on the screen, from any thread.
fn say(words: String) {
    let _ = slint::invoke_from_event_loop(move || {
        crate::more::with_app(|win, _phone, _u| {
            win.set_undo_label(SharedString::new());
            win.set_message(words.into());
        });
    });
}

/// Deletes the contacts at these places in the list, off the screen's thread; then reads the contacts again and says
/// how many went.
pub(crate) fn delete_contacts(phone: &dyn AppPhone, u: &Ui, rows: &[usize]) {
    let surname_first = u.k.on("start_name_with_surname");
    let list: Vec<GoneContact> = rows
        .iter()
        .filter_map(|at| u.contacts.get(*at))
        .map(|pc| {
            let mut contact = pc.contact.clone();
            contact.colour = u.colours.get(&pc.lookup).cloned();
            let id = &pc.contact.id;
            GoneContact {
                title: contact.display(surname_first),
                private: talk_logic::shared::private_id(id).map(str::to_string),
                contact,
                lookup: pc.lookup.clone(),
                raw: pc.raw.clone(),
            }
        })
        .collect();
    let use_bin = u.k.on("use_recycle_bin");
    let of = list.len();
    say(deleting(0, of));
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, k: &Kept| {
            let gone = contacts_gone(phone, k, &list, use_bin);
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    // their colours go with them
                    for lookup in &gone {
                        if u.colours.contains_key(lookup) {
                            let _ = u.k.set_colour(lookup, None, phone.now());
                        }
                    }
                    crate::load_contacts(phone, u);
                    crate::show_tab(win, phone, u);
                    win.set_undo_label(SharedString::new());
                    win.set_message(deleted(gone.len(), of).into());
                    phone.log(&format!("bulk: {} of {of} contacts deleted", gone.len()));
                });
            });
        }),
    );
}

/// Each contact into the bin (when it's on), then out of Android's store in batches: the lookup keys of those gone.
fn contacts_gone(
    phone: &dyn AppPhone,
    k: &Kept,
    list: &[GoneContact],
    use_bin: bool,
) -> Vec<String> {
    let mut gone = Vec::new();
    let now = phone.now();
    // the private ones (only in the Plenty apps) are in the app's own store
    let private: Vec<&GoneContact> = list.iter().filter(|c| c.private.is_some()).collect();
    let shared: Vec<&GoneContact> = list.iter().filter(|c| c.private.is_none()).collect();
    for c in private {
        let binned = to_bin(phone, k, c, use_bin, now);
        let id = c.private.as_deref().unwrap_or_default();
        let ok = match k.store.as_ref() {
            Some(st) => talk_logic::shared::delete(st, id, now),
            None => false,
        };
        if ok {
            gone.push(c.lookup.clone());
        } else if let Some(b) = binned {
            let _ = bin::forget(k, &b);
        }
    }
    let sizes: Vec<usize> = shared.iter().map(|c| c.raw.len().max(1)).collect();
    let of = list.len();
    for part in batches(&sizes, CHUNK) {
        let Some(these) = shared.get(part) else {
            continue;
        };
        let binned: Vec<Option<String>> = these
            .iter()
            .map(|c| to_bin(phone, k, c, use_bin, now))
            .collect();
        let ops: Vec<plenty_shell::rows::Op> = these
            .iter()
            .flat_map(|c| talk_logic::rows::delete_ops(&c.raw))
            .collect();
        if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
            gone.extend(these.iter().map(|c| c.lookup.clone()));
        } else {
            // one by one, so a refused one loses none of the rest
            for (c, b) in these.iter().zip(binned) {
                let ops = talk_logic::rows::delete_ops(&c.raw);
                if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &ops) {
                    gone.push(c.lookup.clone());
                } else if let Some(b) = b {
                    let _ = bin::forget(k, &b);
                }
            }
        }
        say(deleting(gone.len(), of));
    }
    gone
}

/// A contact into the bin as a card with its photo and colour, when the bin is on: its id in the bin.
fn to_bin(
    phone: &dyn AppPhone,
    k: &Kept,
    c: &GoneContact,
    use_bin: bool,
    now: i64,
) -> Option<String> {
    if !use_bin {
        return None;
    }
    let mut card = c.contact.clone();
    if c.private.is_none() {
        card.photo = crate::more::photo_of(phone, &card.id);
    }
    let vcard = talk::vcard::write(std::slice::from_ref(&card), false);
    bin::put(
        k,
        bin::kind::CONTACT,
        &card.id,
        &c.title,
        serde_json::json!({ "vcard": vcard }),
        now,
    )
}

/// Deletes these conversations, off the screen's thread (each one's texts into the bin first when it's on); then
/// reads the conversations again and says how many went.
pub(crate) fn delete_conversations(phone: &dyn AppPhone, u: &Ui, threads: Vec<i64>) {
    let use_bin = u.k.on("use_recycle_bin");
    let of = threads.len();
    say(deleting(0, of));
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, k: &Kept| {
            let mut gone = 0;
            for part in batches(&[1].repeat(threads.len()), CHUNK) {
                let these = threads.get(part).unwrap_or_default();
                gone += these
                    .iter()
                    .filter(|t| crate::more::delete_conversation_in(phone, k, use_bin, **t))
                    .count();
                say(deleting(gone, of));
            }
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    crate::load_conversations(phone, u);
                    crate::show_tab(win, phone, u);
                    win.set_undo_label(SharedString::new());
                    win.set_message(deleted(gone, of).into());
                    phone.log(&format!("bulk: {gone} of {of} conversations deleted"));
                });
            });
        }),
    );
}

/// Adds contacts (a .vcf's Add all), off the screen's thread: several to a write, at most [`CHUNK`] rows (a refused
/// write tried one by one, in every place that takes new contacts); then the contacts read once and the colours set.
/// 0.24.8: Add all of 2,100 read all 6,600 contacts again after each one, on the screen's thread (the 3a showed
/// "isn't responding" in 8 s).
pub(crate) fn add_contacts(phone: &dyn AppPhone, u: &Ui, list: Vec<Contact>) {
    let places = crate::more::add_places(u);
    let of = list.len();
    say(adding(0, of));
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            let groups = crate::more::group_ids(phone);
            let first = places.first().cloned().unwrap_or_default();
            let each: Vec<Vec<plenty_shell::rows::Op>> = list
                .iter()
                .map(|c| crate::more::add_ops(c, &groups, &first))
                .collect();
            // a photo is a big row: it counts for many, so a write stays well under Android's limit
            let sizes: Vec<usize> = list
                .iter()
                .zip(&each)
                .map(|(c, ops)| ops.len() + if c.photo.is_some() { 150 } else { 0 })
                .collect();
            let mut added: Vec<Contact> = Vec::new();
            for part in batches(&sizes, CHUNK) {
                let (Some(these), Some(ops)) = (list.get(part.clone()), each.get(part)) else {
                    continue;
                };
                if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &joined(ops)) {
                    added.extend(these.iter().cloned());
                } else {
                    for c in these {
                        if crate::more::add_rows(phone, &places, &groups, c) {
                            added.push(c.clone());
                        }
                    }
                }
                say(adding(added.len(), of));
            }
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    crate::load_contacts(phone, u);
                    for c in added.iter().filter(|c| c.colour.is_some()) {
                        crate::more::colour_after_add(phone, u, c);
                    }
                    u.forget_built();
                    win.set_undo_label(SharedString::new());
                    let n = talk_logic::bulk::count(added.len());
                    win.set_message(talk_logic::fill("talk_added", &[&n]).into());
                    phone.log(&format!("bulk: {} of {of} contacts added", added.len()));
                });
            });
        }),
    );
}

/// Pins or unpins contacts (Android's starred), off the screen's thread, several to a write; then the contacts read
/// once.
pub(crate) fn star_contacts(phone: &dyn AppPhone, u: &Ui, raws: Vec<Vec<String>>, on: bool) {
    let of = raws.len();
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            let each: Vec<Vec<plenty_shell::rows::Op>> = raws
                .iter()
                .map(|raw| talk_logic::rows::star_ops(raw, on))
                .collect();
            let sizes: Vec<usize> = each.iter().map(Vec::len).collect();
            let mut done = 0;
            for part in batches(&sizes, CHUNK) {
                let Some(ops) = each.get(part) else {
                    continue;
                };
                if phone.batch(talk_logic::rows::CONTACTS_AUTHORITY, &joined(ops)) {
                    done += ops.len();
                }
            }
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    crate::load_contacts(phone, u);
                    crate::show_tab(win, phone, u);
                    win.set_undo_label(SharedString::new());
                    let key = match (done == of, on) {
                        (false, _) => "talk_not_saved",
                        (true, true) => "talk_pinned_done",
                        (true, false) => "talk_unpinned_done",
                    };
                    win.set_message(talk_logic::w(key).into());
                });
            });
        }),
    );
}

/// Marks conversations read or unread in Android's store, off the screen's thread (the list already shows it).
pub(crate) fn mark_read(phone: &dyn AppPhone, u: &Ui, convs: Vec<(i64, Vec<String>)>, read: bool) {
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            for (thread, numbers) in &convs {
                if read {
                    for number in numbers {
                        phone.conversation_read(number);
                    }
                } else {
                    phone.conversation_unread(*thread);
                }
            }
        }),
    );
}

/// Blocks numbers off the screen's thread (thousands at once), and says how it went.
pub(crate) fn block_numbers(phone: &dyn AppPhone, u: &Ui, numbers: Vec<String>) {
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            let ok = numbers.iter().all(|n| phone.block(n, true));
            say(talk_logic::w(if ok {
                "talk_blocked_done"
            } else {
                "talk_blocked_needs_default"
            }));
        }),
    );
}

/// Blocks a file's numbers (Import blocked numbers) off the screen's thread, and says how many went in.
pub(crate) fn add_blocked(phone: &dyn AppPhone, u: &Ui, numbers: Vec<String>) {
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            let n = numbers.iter().filter(|x| phone.block(x, true)).count();
            let n = talk_logic::bulk::count(n);
            say(talk_logic::fill("talk_added", &[&n]));
        }),
    );
}

/// A call to delete: its id, and what the bin keeps of it.
#[derive(Clone)]
pub(crate) struct GoneCall {
    id: String,
    title: String,
    data: serde_json::Value,
}

impl GoneCall {
    /// A call as the bin keeps it.
    pub(crate) fn of(c: &talk::calls::Row, title: String) -> GoneCall {
        GoneCall {
            id: c.id.clone(),
            title,
            data: serde_json::json!({
                "uri": "content://call_log/calls",
                "values": {
                    "number": c.number, "type": c.kind, "date": c.start,
                    "duration": c.duration, "new": 0
                }
            }),
        }
    }
}

/// Deletes calls, off the screen's thread, each into the bin first when it's on, at most [`CHUNK`] at a time; then
/// reads the calls again and says how many went.
pub(crate) fn delete_calls(phone: &dyn AppPhone, u: &Ui, calls: Vec<GoneCall>) {
    let use_bin = u.k.on("use_recycle_bin");
    let of = calls.len();
    say(deleting(0, of));
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, k: &Kept| {
            let mut gone = 0;
            let now = phone.now();
            for part in batches(&[1].repeat(calls.len()), CHUNK) {
                let these = calls.get(part).unwrap_or_default();
                let binned: Vec<String> = these
                    .iter()
                    .filter(|_| use_bin)
                    .filter_map(|c| {
                        bin::put(k, bin::kind::CALL, &c.id, &c.title, c.data.clone(), now)
                    })
                    .collect();
                let ids: Vec<String> = these.iter().map(|c| c.id.clone()).collect();
                if phone.delete_calls(&ids) {
                    gone += ids.len();
                } else {
                    for b in &binned {
                        let _ = bin::forget(k, b);
                    }
                }
                say(deleting(gone, of));
            }
            let _ = slint::invoke_from_event_loop(move || {
                crate::more::with_app(|win, phone, u| {
                    crate::load_calls(phone, u);
                    crate::show_tab(win, phone, u);
                    win.set_undo_label(SharedString::new());
                    win.set_message(if gone == 0 {
                        talk_logic::w("talk_calls_not_deleted").into()
                    } else {
                        talk_logic::bulk::calls_deleted(gone).into()
                    });
                    phone.log(&format!("bulk: {gone} of {of} calls deleted"));
                });
            });
        }),
    );
}
