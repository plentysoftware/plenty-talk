//! Send my settings (C14, 0.25.6): Plenty Core's Send page (which groups, then Copy) and its Take page for settings
//! someone sent (each group ticked to start, Use them or Don't use them). Nothing changes until Use them is tapped.

use std::cell::RefCell;

use slint::SharedString;
use talk_logic::{fill, send_settings, w};

use crate::{model, screen, AppPhone, TalkWindow, TickRowData, Ui};

thread_local! {
    /// The groups ticked on the Send page, by id.
    static TICKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// What came in, and the groups ticked to take.
    static CAME: RefCell<Option<(plenty_backup::send::Received, Vec<String>)>> = const { RefCell::new(None) };
}

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// Opens Send my settings, with every group but Privacy and safety ticked.
pub(crate) fn open(win: &TalkWindow, u: &Ui) {
    let groups = send_settings::groups(u.f);
    TICKED.with(|t| *t.borrow_mut() = plenty_backup::send::ticked_to_start(&groups));
    win.set_send_to_titles(model(vec![SharedString::from(w("talk_send_to_file"))]));
    win.set_send_to_lines(model(vec![SharedString::from(w("talk_send_to_file_line"))]));
    win.set_send_to_off(model(vec![false]));
    win.set_send_chosen_to(0);
    show_send(win, u);
    win.set_screen(screen::SEND_SETTINGS);
}

fn show_send(win: &TalkWindow, u: &Ui) {
    let ticked = TICKED.with(|t| t.borrow().clone());
    let rows: Vec<TickRowData> = send_settings::groups(u.f)
        .iter()
        .map(|g| TickRowData {
            title: g.title.clone().into(),
            line: g.line.clone().into(),
            ticked: ticked.contains(&g.id),
            own: false,
            remove_spoken: SharedString::new(),
        })
        .collect();
    win.set_send_groups(model(rows));
    win.set_send_button(plenty_backup::send::button_words(ticked.len()).into());
}

/// A group ticked or unticked on the Send page.
pub(crate) fn toggled(win: &TalkWindow, u: &mut Ui, i: usize) {
    if let Some(g) = send_settings::groups(u.f).get(i) {
        TICKED.with(|t| {
            let mut t = t.borrow_mut();
            if let Some(at) = t.iter().position(|x| *x == g.id) {
                t.remove(at);
            } else {
                t.push(g.id.clone());
            }
        });
    }
    show_send(win, u);
}

/// Copy: the ticked groups to a file, through Android's share sheet.
pub(crate) fn send(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let ticked = TICKED.with(|t| t.borrow().clone());
    if ticked.is_empty() {
        say(win, &w("talk_send_choose"));
        return;
    }
    let pack = send_settings::pack(u.f, &u.k, &ticked);
    let bytes = serde_json::to_vec_pretty(&pack).unwrap_or_default();
    let name = plenty_backup::send::file_name(u.f.name());
    if phone.share_file(&name, "application/json", &bytes) {
        win.set_screen(screen::SETTINGS);
    } else {
        say(win, &w("talk_not_saved"));
    }
}

/// Use settings from a file: Android's file picker, then the Take page.
pub(crate) fn pick(phone: &dyn AppPhone) {
    phone.pick_file(
        "*/*",
        Box::new(|got| {
            let Some(bytes) = got else {
                return;
            };
            crate::people::later(move |w, _p, u| came(w, u, &bytes));
        }),
    );
}

/// A settings file opened: what came, each group ticked.
fn came(win: &TalkWindow, u: &Ui, bytes: &[u8]) {
    let Some(r) = send_settings::unpack(u.f, bytes).filter(|r| !r.groups.is_empty()) else {
        say(win, &w("talk_take_not_settings"));
        return;
    };
    let ticked: Vec<String> = r.groups.iter().map(|g| g.id.clone()).collect();
    win.set_take_line(fill("talk_take_line", &[u.f.short_name()]).into());
    CAME.with(|c| *c.borrow_mut() = Some((r, ticked)));
    show_take(win);
    win.set_screen(screen::TAKE_SETTINGS);
}

fn show_take(win: &TalkWindow) {
    CAME.with(|c| {
        let c = c.borrow();
        let Some((r, ticked)) = c.as_ref() else {
            return;
        };
        let rows: Vec<TickRowData> = r
            .groups
            .iter()
            .map(|g| TickRowData {
                title: g.title.clone().into(),
                line: SharedString::new(),
                ticked: ticked.contains(&g.id),
                own: false,
                remove_spoken: SharedString::new(),
            })
            .collect();
        win.set_take_groups(model(rows));
        win.set_take_button(
            if ticked.is_empty() {
                w("talk_send_choose")
            } else {
                w("talk_take_use")
            }
            .into(),
        );
    });
}

/// A group ticked or unticked on the Take page.
pub(crate) fn take_toggled(win: &TalkWindow, i: usize) {
    CAME.with(|c| {
        if let Some((r, ticked)) = c.borrow_mut().as_mut() {
            if let Some(g) = r.groups.get(i) {
                if let Some(at) = ticked.iter().position(|x| *x == g.id) {
                    ticked.remove(at);
                } else {
                    ticked.push(g.id.clone());
                }
            }
        }
    });
    show_take(win);
}

/// Use them: the ticked groups' settings, through the rules.
pub(crate) fn take(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    let Some((r, ticked)) = CAME.with(|c| c.borrow().clone()) else {
        return;
    };
    if ticked.is_empty() {
        say(win, &w("talk_send_choose"));
        return;
    }
    let n = send_settings::take(u.f, &mut u.k, &r, &ticked);
    crate::save(phone, u);
    CAME.with(|c| *c.borrow_mut() = None);
    win.set_screen(screen::SETTINGS);
    crate::show_settings(win, u);
    say(win, &fill("talk_take_done", &[&n.to_string()]));
}

/// Don't use them: nothing changes.
pub(crate) fn decline(win: &TalkWindow) {
    CAME.with(|c| *c.borrow_mut() = None);
    win.set_screen(screen::SETTINGS);
}
