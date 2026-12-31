//! The shared Settings pages' rows that need a dialog (Plenty Core's pages, the family's way, as Little Joey and
//! Recipes): pairing with another device (this device's code in Core's `QrCode`, or the other's scanned, then the six
//! digits checked on both), a choice (Backups' how often and how many kept), and a password (the backup password, or
//! a locked backup's when it's brought in). Every answer from another thread comes back through [`with_app`].

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use slint::SharedString;
use talk_logic::{fill, w};

use crate::more::with_app;
use crate::{AppPhone, TalkWindow, Ui};

/// A pairing under way.
#[derive(Default)]
struct Pairing {
    /// Stops showing this device's code.
    stop: Option<Arc<AtomicBool>>,
    /// The answer to "Do the codes match?".
    answer: Option<std::sync::mpsc::Sender<bool>>,
}

/// What the open dialog is for.
#[derive(Default)]
struct Asking {
    /// A choice: its key and its values, in order.
    choice: Option<(&'static str, Vec<plenty_ui::settings::Value>)>,
    /// A password: `set` (the backup password), `open_backup` or `folder` (the sync files' own).
    password: String,
    /// What a yes to a question does (the speech model's download).
    yes: Option<Then>,
    /// What a choice of the apps' own does with the place chosen (Mute's hours).
    picked: Option<Picked>,
}

/// Something done with the place chosen in a choice.
type Picked = Box<dyn FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui, usize)>;

/// Something done later with the window, the phone and the state.
type Then = Box<dyn FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui)>;

thread_local! {
    static PAIRING: RefCell<Pairing> = RefCell::new(Pairing::default());
    static ASKING: RefCell<Asking> = RefCell::new(Asking::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

fn asking<R>(f: impl FnOnce(&mut Asking) -> R) -> R {
    ASKING.with(|a| f(&mut a.borrow_mut()))
}

/// Later, on the screen's thread, with the window, the phone and the state.
fn later(f: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_app(f));
}

fn say(win: &TalkWindow, words: &str) {
    if !words.is_empty() {
        win.set_undo_label(SharedString::new());
        win.set_message(words.into());
    }
}

fn refresh(win: &TalkWindow, u: &mut Ui) {
    if win.get_screen() == crate::screen::SETTINGS {
        crate::show_settings(win, u);
    }
}

/// A pairing row (Pair with another device, Show this device's code, Scan the other's); false when it isn't one.
pub(crate) fn action(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, id: &str) -> bool {
    match id {
        "pair" => {
            u.settings_stack.push("pair".into());
            crate::show_settings(win, u);
        }
        "pair_show" => pair(phone, None),
        // Make it yours' Back to the app's own colours: Plenty Core's own setting (Shared::set answers it)
        "reset_colours" => {
            talk_logic::pages::set_shared(
                &mut u.k,
                plenty_ui::shared::RESET_COLOURS,
                &plenty_ui::settings::Value::Bool(true),
            );
            let _ = u.k.save();
            crate::apply_look(win, u);
            crate::show_settings(win, u);
        }
        "pair_scan" => phone.scan_code(
            &w("plenty_sync_scan_prompt"),
            Box::new(|code| {
                let Some(code) = code else { return };
                later(move |win, phone, _u| {
                    say(win, &w("plenty_sync_connecting"));
                    pair(phone, Some(code));
                });
            }),
        ),
        // Sync through a folder's Lock the sync files: the backup password, one of their own, or not locked
        "folder_lock" => {
            let at = match phone.sync_lock().as_str() {
                "own" => 1,
                "none" => 2,
                _ => 0,
            };
            choose(
                win,
                &w("plenty_sync_lock"),
                vec![
                    w("plenty_sync_lock_backup"),
                    w("plenty_sync_lock_own"),
                    w("plenty_sync_lock_none"),
                ],
                |win, phone, _u, i| match i {
                    0 if phone.has_backup_password() => {
                        phone.set_sync_lock("backup", None, words_then_refresh());
                    }
                    0 => ask(
                        win,
                        &w("plenty_sync_lock"),
                        &w("plenty_sync_no_backup_password"),
                        &w("ok"),
                        "",
                        |_, _, _| {},
                    ),
                    1 => open_password(
                        win,
                        "folder",
                        &w("plenty_sync_password_title"),
                        &w("plenty_sync_password_body"),
                        "",
                    ),
                    _ => ask(
                        win,
                        &w("plenty_sync_lock_none_title"),
                        &w("plenty_sync_lock_none_body"),
                        &w("plenty_sync_lock_none_yes"),
                        &w("cancel"),
                        |_, phone, _| phone.set_sync_lock("none", None, words_then_refresh()),
                    ),
                },
            );
            // the way it's locked now is the one ticked, so OK keeps it
            win.set_choice_index(at);
        }
        _ => return false,
    }
    true
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = Arc::new(AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, Ordering::Relaxed);
        }
    }
    // the check waits on the pairing's own thread for the person's answer (three minutes at most)
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, _phone, _u| {
            pairing(|p| p.answer = Some(tx));
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            win.set_check_title(plenty_ui::words::no_lone_word(&title).into());
            win.set_check_body(body.into());
            win.set_check_yes(plenty_ui::words::no_lone_word(&yes).into());
            win.set_check_no(no.into());
            win.set_dialog(5);
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, phone, _u| {
                win.set_qr_title(w("plenty_sync_pair_title").into());
                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &px, wd, ht,
                    );
                    win.set_qr_code(slint::Image::from_rgba8(buf));
                }
                let app = talk::flavour::Flavour::from_package(&phone.package());
                win.set_qr_hint(fill("plenty_sync_qr_hint", &[app.name()]).into());
                win.set_dialog(4);
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, _phone, u| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 4 || win.get_dialog() == 5 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if u.settings_stack.last().map(String::as_str) == Some("pair") {
                            u.settings_stack.pop();
                        }
                        say(win, &fill("plenty_sync_paired_with", &[&name]));
                        refresh(win, u);
                    }
                    Err(problem) => say(win, &problem),
                }
            });
        }),
    );
}

/// This device's code was closed: nobody can use it any more.
pub(crate) fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, Ordering::Relaxed);
    }
}

/// The answer to "Do the codes match?", or to another question asked with [`ask`].
pub(crate) fn check_answered(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
        return;
    }
    if let Some(then) = asking(|a| a.yes.take()) {
        if yes {
            then(win, phone, u);
        }
    }
}

/// A question with a yes and a no; `then` runs on a yes.
pub(crate) fn ask(
    win: &TalkWindow,
    title: &str,
    body: &str,
    yes: &str,
    no: &str,
    then: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui) + 'static,
) {
    asking(|a| a.yes = Some(Box::new(then)));
    win.set_check_title(plenty_ui::words::no_lone_word(title).into());
    win.set_check_body(body.into());
    win.set_check_yes(plenty_ui::words::no_lone_word(yes).into());
    win.set_check_no(no.into());
    win.set_dialog(5);
}

/// A choice of the apps' own (the shared choice dialog): `then` hears the place chosen.
pub(crate) fn choose(
    win: &TalkWindow,
    title: &str,
    options: Vec<String>,
    then: impl FnOnce(&TalkWindow, &dyn AppPhone, &mut Ui, usize) + 'static,
) {
    asking(|a| {
        a.choice = None;
        a.picked = Some(Box::new(then));
    });
    win.set_choice_title(plenty_ui::words::no_lone_word(title).into());
    win.set_choice_index(-1);
    win.set_choice_options(crate::model(
        options.into_iter().map(SharedString::from).collect(),
    ));
    win.set_dialog(6);
}

/// A choice row tapped: its dialog.
pub(crate) fn open_choice(win: &TalkWindow, row: &plenty_ui::settings::Row) -> bool {
    let plenty_ui::settings::Row::Choice {
        title,
        key,
        options,
        chosen,
        ..
    } = row.base()
    else {
        return false;
    };
    let at = options.iter().position(|(v, _)| v == chosen).unwrap_or(0);
    win.set_choice_title(plenty_ui::words::no_lone_word(title).into());
    win.set_choice_index(at as i32);
    win.set_choice_options(crate::model(
        options
            .iter()
            .map(|(_, n)| SharedString::from(n.as_str()))
            .collect(),
    ));
    asking(|a| {
        a.picked = None;
        a.choice = Some((*key, options.iter().map(|(v, _)| v.clone()).collect()));
    });
    win.set_dialog(6);
    true
}

/// A choice made.
pub(crate) fn chose(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: i32) {
    if let Some(then) = asking(|a| a.picked.take()) {
        if let Ok(i) = usize::try_from(i) {
            then(win, phone, u, i);
        }
        return;
    }
    let Some((key, values)) = asking(|a| a.choice.take()) else {
        return;
    };
    let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)) else {
        return;
    };
    // the "I'm OK" check's time (X13): sent to Plenty Connect with the phone's zone
    if crate::household::ok_check_chosen(win, phone, u, key, v) {
        return;
    }
    // the apps' own choices (App lock's Lock after), then the phone's shared pages' (Backups)
    if talk_logic::pages::chosen(&mut u.k, key, v) {
        if key == talk_logic::pages::LOCK_SCREEN {
            phone.lock_screen(&talk_logic::pages::lock_screen(&u.k));
        }
        crate::save(phone, u);
        // the Favourites widget's look (N2): drawn again
        if key.starts_with("talk_widget_") {
            phone.refresh_widgets();
        }
        refresh(win, u);
    } else if talk_logic::pages::set_shared(&mut u.k, key, v) {
        // Make it yours, Accessibility, Language and region, Format: kept as 0.20.4 kept them
        crate::save(phone, u);
        crate::apply_look(win, u);
        refresh(win, u);
    } else if phone.shared_choice(key, v) {
        refresh(win, u);
    }
}

fn open_password(win: &TalkWindow, for_what: &str, title: &str, body: &str, problem: &str) {
    asking(|a| a.password = for_what.to_string());
    // never a word alone on the title's last line (Plenty Core 0.34.8)
    win.set_pw_title(plenty_ui::words::no_lone_word(title).into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(problem.into());
    win.set_pw_main(w("ok").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(7);
}

/// Lock Simple mode (Plenty Core 0.35.1, C-T11): turning Simple mode or its lock off asks for App lock's PIN first,
/// the app staying open. False when the switch needs no PIN. A pattern or fingerprint lock asks with the phone's own
/// unlock, as the PIN pad can't take a pattern.
pub(crate) fn simple_pin(win: &TalkWindow, u: &Ui, key: &str, on: bool) -> bool {
    let choices = talk_logic::pages::shared(&u.k).choices;
    let to = plenty_ui::settings::Value::Bool(on);
    if !plenty_ui::accessibility::needs_pin(&choices, key, &to) {
        return false;
    }
    let lock = talk_logic::pages::lock(&u.k);
    if !lock.on {
        // no PIN to ask for: Lock Simple mode says to set one first
        return false;
    }
    if lock.kind == plenty_ui::lock::Kind::Pin {
        ask_simple_pin(win, key, "");
    } else {
        phone_unlock(win, key.to_string());
    }
    true
}

/// The PIN pad for Lock Simple mode, with what was wrong last time (or nothing).
fn ask_simple_pin(win: &TalkWindow, key: &str, problem: &str) {
    open_password(
        win,
        &format!("{SIMPLE_PIN}{key}"),
        &w("plenty_core_simple_lock"),
        &w("talk_simple_pin_body"),
        problem,
    );
    win.set_pw_label(w("plenty_core_lock_pin").into());
}

/// What the password dialog is for while it asks Lock Simple mode's PIN (then the switch's key).
const SIMPLE_PIN: &str = "simple_pin:";

/// The phone's own unlock, then the switch goes off; words when the phone can't ask.
fn phone_unlock(win: &TalkWindow, key: String) {
    let asked = plenty_ui::lock::ask_phone_unlock(Box::new(move |ok| {
        if ok {
            later(move |win, phone, u| simple_off(win, phone, u, &key));
        }
    }));
    if !asked {
        say(win, &w("plenty_core_lock_use_phone_now"));
    }
}

/// Lock Simple mode's PIN typed: checked against App lock without locking or opening anything; wrong tries count
/// towards the lock screen's waits.
fn simple_checked(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, key: &str, typed: &str) {
    use plenty_ui::lock::Checked;
    let mut lock = talk_logic::pages::lock(&u.k);
    let checked = plenty_ui::lock::check(&mut lock, typed, phone.now());
    talk_logic::pages::keep_lock(&mut u.k, &lock);
    crate::save(phone, u);
    match checked {
        Checked::Right => simple_off(win, phone, u, key),
        Checked::Wrong(said) | Checked::Wait(said) => ask_simple_pin(win, key, &said),
        Checked::UsePhone(said) => {
            say(win, &said);
            phone_unlock(win, key.to_string());
        }
    }
}

/// The PIN was right: the switch goes off.
fn simple_off(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, key: &str) {
    if talk_logic::pages::set_shared(&mut u.k, key, &plenty_ui::settings::Value::Bool(false)) {
        crate::save(phone, u);
        crate::apply_look(win, u);
    }
    refresh(win, u);
}

/// The backup password's switch; false when it isn't that switch.
pub(crate) fn toggled(win: &TalkWindow, phone: &dyn AppPhone, key: &str, on: bool) -> bool {
    if key != "plenty_backup_password" {
        return false;
    }
    if on {
        open_password(
            win,
            "set",
            &w("plenty_backup_password"),
            &w("plenty_backup_password_info"),
            "",
        );
    } else {
        phone.backup_password("set", None, words_then_refresh());
    }
    true
}

/// What a Bring in said: a locked backup asks for its password; anything else is words to show.
pub(crate) fn brought_in(win: &TalkWindow, said: &str) -> bool {
    if said != talk_logic::backups::ASK_PASSWORD {
        return false;
    }
    open_password(
        win,
        "open_backup",
        &w("talk_backup_locked_title"),
        &w("talk_backup_locked_body"),
        "",
    );
    true
}

fn words_then_refresh() -> Box<dyn FnOnce(String) + Send> {
    Box::new(|said| {
        later(move |win, _phone, u| {
            say(win, &said);
            refresh(win, u);
        });
    })
}

/// The password typed.
pub(crate) fn password_done(win: &TalkWindow, phone: &dyn AppPhone, text: &str) {
    // Lock Simple mode's PIN (C-T11): checked alone, then the switch goes off
    let simple = asking(|a| a.password.strip_prefix(SIMPLE_PIN).map(str::to_string));
    if let Some(key) = simple {
        asking(|a| a.password.clear());
        win.set_dialog(0);
        win.set_pw_text(SharedString::new());
        let typed = text.to_string();
        later(move |win, phone, u| {
            if typed.trim().is_empty() {
                refresh(win, u);
            } else {
                simple_checked(win, phone, u, &key, &typed);
            }
        });
        return;
    }
    if text.trim().is_empty() {
        // OK with nothing typed closes the box as Cancel does, and says why (an open box left behind it the page's
        // rows that couldn't be reached)
        win.set_dialog(0);
        win.set_pw_text(SharedString::new());
        if asking(|a| std::mem::take(&mut a.password)) == "open_backup" {
            phone.backup_password("open_backup", None, Box::new(|_| {}));
        }
        say(win, &w("talk_password_empty"));
        later(|win, _phone, u| refresh(win, u));
        return;
    }
    // a new password that seals data is at least 8 characters (the family rule, Plenty Core 0.35.0's
    // open_new_password): asked again, saying why
    let new = asking(|a| a.password.clone());
    if new == "set" || new == "folder" {
        if let Err(problem) = plenty_ui::protect::long_enough(text) {
            win.set_pw_problem(problem.into());
            win.set_pw_text(SharedString::new());
            return;
        }
    }
    win.set_dialog(0);
    win.set_pw_text(SharedString::new());
    let what = asking(|a| std::mem::take(&mut a.password));
    if what == "open_backup" {
        phone.backup_password(
            "open_backup",
            Some(text.to_string()),
            Box::new(|said| {
                later(move |win, _phone, u| {
                    if said == w("talk_backup_wrong_password") {
                        open_password(
                            win,
                            "open_backup",
                            &w("talk_backup_locked_title"),
                            &w("talk_backup_locked_body"),
                            &said,
                        );
                    } else {
                        say(win, &said);
                        refresh(win, u);
                    }
                });
            }),
        );
    } else if what == "folder" {
        phone.set_sync_lock("own", Some(text.to_string()), words_then_refresh());
    } else {
        phone.backup_password("set", Some(text.to_string()), words_then_refresh());
    }
}

/// The password dialog closed without one.
pub(crate) fn password_cancelled(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let what = asking(|a| std::mem::take(&mut a.password));
    if what == "open_backup" {
        // the locked backup waiting is let go
        phone.backup_password("open_backup", None, Box::new(|_| {}));
    }
    refresh(win, u);
}
