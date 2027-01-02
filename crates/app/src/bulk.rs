//! Deleting thousands at once (0.24.8; Declan, 25 Dec 2026: Talk closed when he selected all 2,500 contacts and
//! deleted them; it deleted them in stages after that). The work goes to a thread of its own with a store of its own,
//! never the screen's. Android's stores are written at most [`talk_logic::bulk::CHUNK`] rows at a time; a batch
//! Android refuses is tried one by one, so it loses none of the rest. The screen says "Deleting 400 of 2,500…" as it
//! goes, and then how many went.
//!
//! From 0.24.9 the three deletes (Contacts, Calls and Messages) go through Plenty Core 0.34.7's `run_bulk`
//! (`bulk_glue!`), which changes the message at most every 150 ms and says the count once it's done. Talk keeps its
//! own removes beside it: the bin, private contacts and one-by-one after a refused batch are Talk's own, and Core's
//! `plenty_shell::bulk` removes have none of them.

use slint::SharedString;
use talk::records::Contact;
use talk_logic::bin;
use talk_logic::bulk::{adding, batches, deleted, deleting, joined, CHUNK};
use talk_logic::kept::Kept;

use crate::{AppPhone, Job, TalkWindow, Ui};

/// A delete's work on its thread: with the phone and a store of its own, telling how far it's got as it goes; gives
/// back how many went and how many couldn't.
type Work = Box<dyn FnOnce(&dyn AppPhone, &Kept, Tell<'_>) -> (usize, usize) + Send>;

/// How far it's got: (done, of).
type Tell<'a> = &'a mut dyn FnMut(usize, usize);

/// What a delete does once it's done, on the screen's thread: how many went and how many couldn't.
type Then = Box<dyn FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui, usize, usize) + Send>;

/// Runs a delete through Plenty Core's `run_bulk` on the phone's own thread for it, or here with the app's store
/// where there's none (a computer), then `then` with the app.
fn delete_in_bulk(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    of: usize,
    work: Work,
    then: Then,
) {
    bulk_with(win, phone, u, of, deleting, work, then);
}

/// [`delete_in_bulk`], saying how far it's got in `say`'s words ("Bringing back 400 of 3,000…").
fn bulk_with(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    of: usize,
    say: fn(usize, usize) -> String,
    work: Work,
    then: Then,
) {
    let progress = move |win: &TalkWindow, done: usize, of: usize| {
        win.set_undo_label(SharedString::new());
        win.set_message(say(done, of).into());
    };
    progress(win, 0, of);
    let Some(on) = phone.anywhere() else {
        let (done, failed) = work(phone, &u.k, &mut |n: usize, m: usize| progress(win, n, m));
        let _ = slint::invoke_from_event_loop(move || {
            crate::more::with_app(|w, p, s| then(w, p, s, done, failed));
        });
        return;
    };
    let mut work = Some(work);
    let job = move |tell: &mut dyn FnMut(usize, usize)| {
        let mut out = (0, 0);
        on(&mut |p: &dyn AppPhone, k: &Kept| {
            if let Some(work) = work.take() {
                out = work(p, k, &mut *tell);
            }
        });
        out
    };
    let finished = move |_w: &TalkWindow, done: usize, failed: usize| {
        crate::more::with_app(|w, p, s| then(w, p, s, done, failed));
    };
    crate::run_bulk(win, job, progress, finished);
}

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
pub(crate) fn delete_contacts(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, rows: &[usize]) {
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
    let batch = bin::new_batch(bin::kind::CONTACT, phone.now());
    let in_work = batch.clone();
    // the lookup keys of those gone, for their colours once it's done
    let gone = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept_gone = std::sync::Arc::clone(&gone);
    let work: Work = Box::new(move |phone, k, tell| {
        let these = contacts_gone(phone, k, &list, use_bin, &in_work, tell);
        let n = these.len();
        if let Ok(mut g) = kept_gone.lock() {
            *g = these;
        }
        (n, of - n)
    });
    let then: Then = Box::new(move |win, phone, u, done, _failed| {
        // their colours go with them
        let gone = gone.lock().map(|g| g.clone()).unwrap_or_default();
        for lookup in &gone {
            if u.colours.contains_key(lookup) {
                let _ = u.k.set_colour(lookup, None, phone.now());
            }
        }
        crate::load_contacts(phone, u);
        crate::show_tab(win, phone, u);
        offer_undo(win, phone, u, use_bin && done > 0, batch);
        win.set_message(deleted(done, of).into());
        phone.log(&format!("bulk: {done} of {of} contacts deleted"));
    });
    delete_in_bulk(win, phone, u, of, work, then);
}

/// Each contact into the bin (when it's on), then out of Android's store in batches: the lookup keys of those gone.
fn contacts_gone(
    phone: &dyn AppPhone,
    k: &Kept,
    list: &[GoneContact],
    use_bin: bool,
    batch: &str,
    tell: &mut dyn FnMut(usize, usize),
) -> Vec<String> {
    let mut gone = Vec::new();
    let now = phone.now();
    // the private ones (only in the Plenty apps) are in the app's own store
    let private: Vec<&GoneContact> = list.iter().filter(|c| c.private.is_some()).collect();
    let shared: Vec<&GoneContact> = list.iter().filter(|c| c.private.is_none()).collect();
    for c in private {
        let binned = to_bin(phone, k, c, use_bin, now, batch);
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
            .map(|c| to_bin(phone, k, c, use_bin, now, batch))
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
        tell(gone.len(), of);
    }
    tell(gone.len(), of);
    gone
}

/// A contact into the bin as a card with its photo and colour, when the bin is on: its id in the bin.
fn to_bin(
    phone: &dyn AppPhone,
    k: &Kept,
    c: &GoneContact,
    use_bin: bool,
    now: i64,
    batch: &str,
) -> Option<String> {
    if !use_bin {
        return None;
    }
    let mut card = c.contact.clone();
    if c.private.is_none() {
        card.photo = crate::more::photo_of(phone, &card.id);
    }
    let vcard = talk::vcard::write(std::slice::from_ref(&card), false);
    bin::put_in(
        k,
        bin::kind::CONTACT,
        &card.id,
        &c.title,
        serde_json::json!({ "vcard": vcard }),
        now,
        Some(batch),
    )
}

/// Deletes these conversations, off the screen's thread (each one's texts into the bin first when it's on); then
/// reads the conversations again and says how many went.
pub(crate) fn delete_conversations(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    threads: Vec<i64>,
) {
    let use_bin = u.k.on("use_recycle_bin");
    let of = threads.len();
    let batch = bin::new_batch(bin::kind::TEXT, phone.now());
    let in_work = batch.clone();
    let work: Work = Box::new(move |phone, k, tell| {
        let mut gone = 0;
        let b = Some(in_work.as_str());
        for part in batches(&[1].repeat(threads.len()), CHUNK) {
            let these = threads.get(part).unwrap_or_default();
            gone += these
                .iter()
                .filter(|t| crate::more::delete_conversation_batch(phone, k, use_bin, **t, b))
                .count();
            tell(gone, of);
        }
        (gone, of - gone)
    });
    let then: Then = Box::new(move |win, phone, u, gone, _failed| {
        crate::load_conversations(phone, u);
        crate::show_tab(win, phone, u);
        offer_undo(win, phone, u, use_bin && gone > 0, batch);
        win.set_message(deleted(gone, of).into());
        phone.log(&format!("bulk: {gone} of {of} conversations deleted"));
    });
    delete_in_bulk(win, phone, u, of, work, then);
}

/// Adds contacts (a .vcf's Add all), off the screen's thread: several to a write, at most [`CHUNK`] rows (a refused
/// write tried one by one, in every place that takes new contacts); then the contacts read once and the colours set.
/// 0.24.8: Add all of 2,100 read all 6,600 contacts again after each one, on the screen's thread (the 3a showed
/// "isn't responding" in 8 s).
/// With `keep_here` (0.25.8, "Add to this phone only"), each one added is marked to stay off Plenty Connect.
pub(crate) fn add_contacts_kept(phone: &dyn AppPhone, u: &Ui, list: Vec<Contact>, keep_here: bool) {
    let places = crate::more::add_places(u);
    let of = list.len();
    // who's there already, so Undo takes away only what this added (0.25.4)
    let before: std::collections::BTreeSet<String> =
        u.contacts.iter().map(|c| c.lookup.clone()).collect();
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
                    let new: Vec<String> = talk_logic::bulk::imported(&before, &u.contacts)
                        .into_iter()
                        .filter_map(|i| u.contacts.get(i).map(|c| c.lookup.clone()))
                        .collect();
                    if keep_here {
                        keep_off_connect(u, &new);
                        crate::save(phone, u);
                    }
                    u.more.undo = None;
                    u.more.undo_batch = None;
                    let label = if added.is_empty() || new.is_empty() {
                        u.more.undo_import = None;
                        String::new()
                    } else {
                        u.more.undo_import = Some(new);
                        undo_stays(win, phone);
                        talk_logic::w("talk_undo")
                    };
                    win.set_undo_label(label.into());
                    let n = talk_logic::bulk::count(added.len());
                    win.set_message(talk_logic::fill("talk_added", &[&n]).into());
                    phone.log(&format!("bulk: {} of {of} contacts added", added.len()));
                });
            });
        }),
    );
}

/// Marks these contacts (by lookup key) to stay off Plenty Connect, each with the id it would go up by.
fn keep_off_connect(u: &mut Ui, lookups: &[String]) {
    let ids = talk_logic::sync::Ids::load(&u.k);
    let pairs: Vec<(String, String)> = u
        .contacts
        .iter()
        .filter(|c| lookups.contains(&c.lookup))
        .map(|c| {
            (
                c.lookup.clone(),
                ids.shared(talk::records::CONTACTS, &c.contact.id),
            )
        })
        .collect();
    for (lookup, shared) in pairs {
        talk_logic::storage::set_phone_only(&mut u.k, &lookup, Some(&shared));
    }
}

/// Moves contacts kept only in Talk's store into the phone's own list, off the screen's thread, saying how far it's
/// got (0.25.8, Move to this phone): each written first, then marked to stay off Plenty Connect and taken out of
/// Talk's store, so none is lost if a write is refused. `moved`: the lookup keys already moved the quick way.
pub(crate) fn move_to_phone(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    list: Vec<(Contact, String, String)>,
    moved: Vec<String>,
) {
    let places: Vec<(String, String)> = crate::more::add_places(u)
        .into_iter()
        .filter(|p| p.1 != talk::takeover::PRIVATE_SOURCE)
        .collect();
    let before: std::collections::BTreeSet<String> =
        u.contacts.iter().map(|c| c.lookup.clone()).collect();
    let of = list.len();
    let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = std::sync::Arc::clone(&written);
    let work: Work = Box::new(move |phone, k, tell| {
        let groups = crate::more::group_ids(phone);
        let mut ok = Vec::new();
        for (n, (c, id, shared)) in list.into_iter().enumerate() {
            // the photo comes with it (a private contact carries its own)
            let _ = k;
            if crate::more::add_rows(phone, &places, &groups, &c) {
                ok.push((c, id, shared));
            }
            tell(n + 1, of);
        }
        let n = ok.len();
        if let Ok(mut w) = kept.lock() {
            *w = ok;
        }
        (n, of - n)
    });
    let then: Then = Box::new(move |win, phone, u, _done, _failed| {
        let ok = written.lock().map(|w| w.clone()).unwrap_or_default();
        crate::load_contacts(phone, u);
        let new: Vec<usize> = talk_logic::bulk::imported(&before, &u.contacts);
        let mut moved = moved;
        let now = phone.now();
        for (card, id, shared) in &ok {
            // the one just written for it: the same name and first number
            let same = new.iter().copied().find(|i| {
                u.contacts.get(*i).is_some_and(|c| {
                    c.contact.display(false) == card.display(false)
                        && c.contact.phones.first().map(|p| &p.value)
                            == card.phones.first().map(|p| &p.value)
                })
            });
            let Some(lookup) = same
                .and_then(|i| u.contacts.get(i))
                .map(|c| c.lookup.clone())
            else {
                continue;
            };
            talk_logic::storage::set_phone_only(&mut u.k, &lookup, Some(shared));
            if let Some(colour) = &card.colour {
                let _ = u.k.set_colour(&lookup, Some(colour.as_str()), now);
            }
            if let Some(st) = u.k.store.as_ref() {
                let _ = talk_logic::shared::delete(st, id, now);
            }
            moved.push(lookup);
        }
        crate::load_contacts(phone, u);
        crate::storage::done(win, phone, u, talk_logic::storage::To::Phone, moved);
    });
    bulk_with(win, phone, u, of, talk_logic::storage::moving, work, then);
}

/// Takes the phone's rows of contacts just moved into Talk's store out of the phone's list, off the screen's thread,
/// saying how far it's got (0.25.8, Move to Plenty Connect); each stays marked as a copy (never sent, never shown)
/// until it's gone. Then the move is done as any other.
pub(crate) fn take_rows_out(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    rows: Vec<(String, Vec<String>)>,
    to: talk_logic::storage::To,
    moved: Vec<String>,
) {
    let of = rows.len();
    let gone = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = std::sync::Arc::clone(&gone);
    let work: Work = Box::new(move |phone, _k, tell| {
        let mut ok = Vec::new();
        for (n, (lookup, raw)) in rows.into_iter().enumerate() {
            if raw.is_empty()
                || phone.batch(
                    talk_logic::rows::CONTACTS_AUTHORITY,
                    &talk_logic::rows::delete_ops(&raw),
                )
            {
                ok.push(lookup);
            }
            tell(n + 1, of);
        }
        let n = ok.len();
        if let Ok(mut g) = kept.lock() {
            *g = ok;
        }
        (n, of - n)
    });
    let then: Then = Box::new(move |win, phone, u, _done, failed| {
        let ok = gone.lock().map(|g| g.clone()).unwrap_or_default();
        for lookup in &ok {
            talk_logic::storage::set_mirror(&mut u.k, lookup, None);
        }
        if failed > 0 {
            phone.log(&format!(
                "storage: {failed} phone rows couldn't be taken out (kept as copies)"
            ));
        }
        crate::load_contacts(phone, u);
        crate::storage::done(win, phone, u, to, moved);
    });
    bulk_with(win, phone, u, of, talk_logic::storage::moving, work, then);
}

/// Whether the copies for other apps are being written now.
static COPYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The copies of Talk's contacts for other apps (0.25.8, "Also keep them in your phone's contacts list"), off the
/// screen's thread: `out` (lookup key, raw contacts) taken out of the phone's list, `add` (Talk's id, the card's
/// hash, the card) written into Plenty's account with a note saying where to change it. `before`: every lookup key
/// in the phone's list now, so the new rows are found.
pub(crate) fn keep_copies(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &Ui,
    add: Vec<(String, String, Contact)>,
    out: Vec<(String, Vec<String>)>,
    before: Vec<String>,
) {
    // one at a time: a list read while the copies are being written would make them again
    if COPYING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let of = add.len() + out.len();
    let result = std::sync::Arc::new(std::sync::Mutex::new((Vec::new(), Vec::new())));
    let kept = std::sync::Arc::clone(&result);
    let place = vec![(
        plenty_shell::accounts::NAME.to_string(),
        plenty_shell::accounts::TYPE.to_string(),
    )];
    let work: Work = Box::new(move |phone, _k, tell| {
        let mut gone = Vec::new();
        let mut made = Vec::new();
        for (lookup, raw) in out {
            if raw.is_empty()
                || phone.batch(
                    talk_logic::rows::CONTACTS_AUTHORITY,
                    &talk_logic::rows::delete_ops(&raw),
                )
            {
                gone.push(lookup);
            }
            tell(gone.len() + made.len(), of);
        }
        let groups = crate::more::group_ids(phone);
        for (id, hash, card) in add {
            let copy = talk_logic::storage::mirror_card(&card);
            if crate::more::add_rows(phone, &place, &groups, &copy) {
                made.push((id, hash, card));
            }
            tell(gone.len() + made.len(), of);
        }
        let n = gone.len() + made.len();
        if let Ok(mut r) = kept.lock() {
            *r = (gone, made);
        }
        (n, of - n)
    });
    let then: Then = Box::new(move |_win, phone, u, _done, _failed| {
        let (gone, made): (Vec<String>, Vec<(String, String, Contact)>) =
            result.lock().map(|r| r.clone()).unwrap_or_default();
        for lookup in &gone {
            talk_logic::storage::set_mirror(&mut u.k, lookup, None);
        }
        // each new copy: the new row with its name and first number
        let groups = phone
            .query(&talk_logic::rows::groups_query())
            .map(|r| talk_logic::rows::groups_from_rows(&r))
            .unwrap_or_default();
        let now_rows = phone
            .query(&talk_logic::rows::contacts_query())
            .map(|r| talk_logic::rows::contacts_from_rows(&r, &groups))
            .unwrap_or_default();
        let mut taken: Vec<String> = Vec::new();
        for (id, hash, card) in &made {
            let found = now_rows.iter().find(|c| {
                !before.contains(&c.lookup)
                    && !taken.contains(&c.lookup)
                    && c.contact.display(false) == card.display(false)
                    && c.contact.phones.first().map(|p| &p.value)
                        == card.phones.first().map(|p| &p.value)
            });
            if let Some(c) = found {
                talk_logic::storage::set_mirror(
                    &mut u.k,
                    &c.lookup,
                    Some((id.as_str(), hash.as_str())),
                );
                taken.push(c.lookup.clone());
            }
        }
        crate::save(phone, u);
        COPYING.store(false, std::sync::atomic::Ordering::SeqCst);
        phone.log(&format!(
            "storage: copies for other apps: {} made, {} taken out",
            taken.len(),
            gone.len()
        ));
        crate::load_contacts(phone, u);
        u.forget_built();
    });
    bulk_with(win, phone, u, of, talk_logic::storage::moving, work, then);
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
            say(talk_logic::w(crate::block_key(phone, &numbers)));
        }),
    );
}

/// Blocks a file's numbers (Import blocked numbers) off the screen's thread, and says how many went in.
pub(crate) fn add_blocked(phone: &dyn AppPhone, u: &Ui, numbers: Vec<String>) {
    run(
        phone,
        u,
        Box::new(move |phone: &dyn AppPhone, _k: &Kept| {
            // never an emergency number (TALK-08)
            let sim = phone.emergency_numbers();
            let n = numbers
                .iter()
                .filter(|x| !talk_logic::emergency::is_emergency(x, &sim) && phone.block(x, true))
                .count();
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
pub(crate) fn delete_calls(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui, calls: Vec<GoneCall>) {
    let use_bin = u.k.on("use_recycle_bin");
    let of = calls.len();
    let batch = bin::new_batch(bin::kind::CALL, phone.now());
    let in_work = batch.clone();
    let work: Work = Box::new(move |phone, k, tell| {
        let mut gone = 0;
        let now = phone.now();
        let b = Some(in_work.as_str());
        for part in batches(&[1].repeat(calls.len()), CHUNK) {
            let these = calls.get(part).unwrap_or_default();
            let binned: Vec<String> = these
                .iter()
                .filter(|_| use_bin)
                .filter_map(|c| {
                    bin::put_in(k, bin::kind::CALL, &c.id, &c.title, c.data.clone(), now, b)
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
            tell(gone, of);
        }
        (gone, of - gone)
    });
    let then: Then = Box::new(move |win, phone, u, gone, _failed| {
        crate::load_calls(phone, u);
        crate::show_tab(win, phone, u);
        offer_undo(win, phone, u, use_bin && gone > 0, batch);
        win.set_message(if gone == 0 {
            talk_logic::w("talk_calls_not_deleted").into()
        } else {
            talk_logic::bulk::calls_deleted(gone).into()
        });
        phone.log(&format!("bulk: {gone} of {of} calls deleted"));
    });
    delete_in_bulk(win, phone, u, of, work, then);
}

/// After a bulk delete that went to the bin: Undo on the message brings the lot back (0.25.4).
fn offer_undo(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, binned: bool, batch: String) {
    undo_stays(win, phone);
    u.more.undo = None;
    u.more.undo_import = None;
    u.more.undo_batch = binned.then_some(batch);
    let label = if binned {
        talk_logic::w("talk_undo")
    } else {
        String::new()
    };
    win.set_undo_label(label.into());
}

/// How long the next message with Undo stays (0.25.4): about 10 seconds, and while TalkBack (or another screen
/// reader) is on, until it's used.
pub(crate) fn undo_stays(win: &TalkWindow, phone: &dyn AppPhone) {
    let reader = phone
        .query(&talk_logic::rows::screen_reader_query())
        .is_some_and(|r| talk_logic::rows::screen_reader_on(&r));
    win.set_undo_stays(talk_logic::bulk::undo_ms(reader));
}

/// Undo for a bulk delete, from its message or Change history (0.25.4): more than one thing asks first ("Bring back
/// 2,500 contacts?"; Declan: no one-tap bulk restore in any app), then they come back through the bin's Bring back.
pub(crate) fn undo_batch(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, batch: &str) {
    let now = phone.now();
    let Some(b) = bin::batches(&u.k, now).into_iter().find(|b| b.id == batch) else {
        win.set_undo_label(SharedString::new());
        win.set_message(talk_logic::w("talk_change_history_none").into());
        return;
    };
    let id = b.id.clone();
    let go = move |win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui| {
        u.more.bin = bin::entries(&u.k, phone.now());
        let ids = bin::batch_ids(&u.k, &id);
        bin_job(win, phone, u, ids, true);
    };
    match bin::undo_question(&b) {
        None => go(win, phone, u),
        Some((title, body, yes)) => {
            let no = talk_logic::w("cancel");
            crate::open_confirm(win, &title, &body, &yes, &no, false, move |ok| {
                if ok {
                    crate::more::with_app(go);
                }
            });
        }
    }
}

/// Undo for a .vcf import (0.25.4): the contacts it added go to the bin (or for good, with the bin off), asking
/// first when it's more than one ("Move 340 imported contacts to the bin?").
pub(crate) fn undo_import(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, added: Vec<String>) {
    let rows = move |u: &Ui| -> Vec<usize> {
        u.contacts
            .iter()
            .enumerate()
            .filter(|(_, c)| added.contains(&c.lookup))
            .map(|(i, _)| i)
            .collect()
    };
    let these = rows(&*u);
    if these.is_empty() {
        win.set_undo_label(SharedString::new());
        return;
    }
    let use_bin = u.k.on("use_recycle_bin");
    match talk_logic::bulk::undo_import_question(these.len(), use_bin) {
        None => delete_contacts(win, phone, u, &these),
        Some((title, body, yes, gone)) => {
            let no = talk_logic::w("cancel");
            crate::open_confirm(win, &title, &body, &yes, &no, gone, move |ok| {
                if ok {
                    crate::more::with_app(|w, p, s| {
                        let these = rows(&*s);
                        delete_contacts(w, p, s, &these);
                    });
                }
            });
        }
    }
}

/// The recycle bin's big jobs (0.25.0; Declan: with a lot in the bin, Empty bin froze the app, as every thing was
/// deleted one by one on the screen's thread): Empty bin and Delete for good (`back` false), or Bring back (`back`
/// true), for these bin ids, off the screen's thread in batches of 400 with "Deleting 400 of 3,000…". Calls and texts
/// come back on that thread; contacts come back on the screen's own (their place and groups are the screen's). Closed
/// part-way, what went has gone and the rest is still in the bin, each thing whole: one thing is one row.
pub(crate) fn bin_job(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    ids: Vec<String>,
    back: bool,
) {
    let of = ids.len();
    if of == 0 {
        return;
    }
    win.set_bin_busy(true);
    let people: std::collections::BTreeSet<&str> = u
        .more
        .bin
        .iter()
        .filter(|e| e.kind == bin::kind::CONTACT)
        .map(|e| e.id.as_str())
        .collect();
    let (contacts, rest): (Vec<String>, Vec<String>) = if back {
        ids.into_iter().partition(|id| people.contains(id.as_str()))
    } else {
        (Vec::new(), ids)
    };
    let work: Work = Box::new(move |phone, k, tell| {
        let mut on = |g: usize| tell(g, of);
        let done = if back {
            let put = |uri: &str, values: &serde_json::Map<String, serde_json::Value>| {
                phone.insert(uri, values)
            };
            bin::bring_back_rows(k, &rest, &put, &mut on)
        } else {
            let gone = bin::forget_all(k, &rest, &mut on);
            bin::tidy_history(k, phone.now());
            gone
        };
        (done, rest.len() - done)
    });
    let then: Then = Box::new(move |win, phone, u, done, failed| {
        let (mut done, mut failed) = (done, failed);
        for id in &contacts {
            if crate::more::bring_back(phone, u, id) {
                done += 1;
            } else {
                failed += 1;
            }
        }
        crate::more::write_brought(phone);
        u.more.bin_sel.end();
        if back {
            crate::reload(win, phone, u);
        }
        // Undo from a list or Change history stays there (0.25.4)
        let on = win.get_screen();
        if on == crate::screen::BIN {
            crate::more::show_bin(win, phone, u);
        } else {
            u.more.bin = bin::entries(&u.k, phone.now());
            if on == crate::screen::SETTINGS {
                crate::show_settings(win, u);
            }
        }
        win.set_bin_busy(false);
        win.set_undo_label(SharedString::new());
        let said = if back {
            plenty_ui::bin::restored(done)
        } else {
            deleted(done, of)
        };
        win.set_message(said.into());
        phone.log(&format!("bulk: bin {done} of {of} done, {failed} not"));
    });
    let say: fn(usize, usize) -> String = if back {
        plenty_ui::bin::restoring
    } else {
        deleting
    };
    bulk_with(win, phone, u, of, say, work, then);
}
