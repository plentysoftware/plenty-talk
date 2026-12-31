//! Call back later (T9, 0.25.6): the one menu ("Call Leo back later": In 15 minutes, In 1 hour, This evening), the
//! reminder it sets (`AppPhone::plan_call_backs`), and the Call back rows at the top of Calls once one is due.

use slint::SharedString;
use talk_logic::call_later::{self as cl, Later};
use talk_logic::{fill, w};

use crate::menus::{menu, MenuChoice};
use crate::{AppPhone, TalkWindow, Ui};

fn say(win: &TalkWindow, words: &str) {
    win.set_undo_label(SharedString::new());
    win.set_message(words.into());
}

/// When `number` last rang and was missed (ms), 0 when it never was.
fn missed_at(u: &Ui, number: &str) -> i64 {
    u.lines
        .iter()
        .flat_map(|g| g.calls.iter())
        .filter(|c| {
            c.kind == talk::records::call_type::MISSED && talk::numbers::same(&c.number, number)
        })
        .map(|c| c.start)
        .max()
        .unwrap_or(0)
}

/// The row for a call's hold menu: Call back later, or Cancel call back once one is set.
pub(crate) fn row(u: &Ui, number: &str) -> Option<MenuChoice> {
    if !u.f.calls() || talk::numbers::hidden(number) {
        return None;
    }
    Some(if cl::of(&u.k, number).is_some() {
        MenuChoice::new(
            &w("talk_later_cancel"),
            &format!("call_later_cancel:{number}"),
            false,
        )
    } else {
        MenuChoice::new(
            &w("talk_later_menu"),
            &format!("call_later:{number}"),
            false,
        )
    })
}

/// The menu's acts (`call_later`, `call_later_at`, `call_later_cancel`): false when `verb` isn't one of them.
pub(crate) fn act(
    win: &TalkWindow,
    phone: &dyn AppPhone,
    u: &mut Ui,
    verb: &str,
    arg: &str,
) -> bool {
    match verb {
        "call_later" => {
            let now = phone.now();
            let who = u
                .name_for(arg)
                .unwrap_or_else(|| talk::numbers::format_au(arg));
            let rows = cl::choices(now, |x| phone.offset(x))
                .into_iter()
                .map(|(words, at)| {
                    MenuChoice::new(&words, &format!("{}:{arg}|{at}", cl::AT), false)
                })
                .collect();
            menu(win, &fill("talk_later_menu_title", &[&who]), rows);
        }
        cl::AT => {
            let Some((number, at)) = arg.rsplit_once('|') else {
                return true;
            };
            let Ok(at) = at.parse::<i64>() else {
                return true;
            };
            let l = Later {
                number: number.to_string(),
                name: u.name_for(number).unwrap_or_default(),
                missed: missed_at(u, number),
                at,
            };
            if cl::set(&mut u.k, &l) {
                crate::save(phone, u);
                phone.plan_call_backs(&u.k);
                say(
                    win,
                    &fill("talk_later_set", &[&cl::clock(at, phone.offset(at))]),
                );
            }
        }
        "call_later_cancel" => {
            if cl::done(&mut u.k, arg, phone.now()) {
                crate::save(phone, u);
                phone.plan_call_backs(&u.k);
                say(win, &w("talk_later_cancelled"));
            }
        }
        _ => return false,
    }
    true
}

/// The Call back rows at the top of Calls: each call back that's due, "Call Leo back · Now · missed at 3:10 pm".
pub(crate) fn due_rows(phone: &dyn AppPhone, u: &Ui) -> Vec<(String, String)> {
    cl::due(&u.k, phone.now())
        .into_iter()
        .map(|l| {
            let line = if l.missed > 0 {
                fill(
                    "talk_later_card_line",
                    &[&cl::clock(l.missed, phone.offset(l.missed))],
                )
            } else {
                w("talk_later_card_due")
            };
            (
                format!("{} · {line}", fill("talk_later_card", &[&l.who()])),
                l.number,
            )
        })
        .collect()
}

/// A Call back row's Call: the call, and the call back is done.
pub(crate) fn call_due(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, number: &str) {
    if cl::done(&mut u.k, number, phone.now()) {
        crate::save(phone, u);
        phone.plan_call_backs(&u.k);
    }
    crate::call(win, phone, u, number);
}
