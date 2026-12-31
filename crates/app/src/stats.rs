//! Call and text statistics (T26, 0.25.6): the list page's big numbers and week strip above the top people, counted
//! each time the page opens from the call log and the texts' dates (`talk_logic::stats`); nothing is kept or sent.

use slint::SharedString;

use crate::{model, AppPhone, StatNumber, TalkWindow, Ui};

/// Counts and draws the numbers and the week strip, and gives the page under them.
pub(crate) fn page(win: &TalkWindow, phone: &dyn AppPhone, u: &Ui) -> talk_logic::lists::ListPage {
    let now = phone.now();
    let texts = if u.f.texting() || phone.has_permission("android.permission.READ_SMS") {
        phone
            .query(&talk_logic::stats::texts_query(now))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let names = |n: &str| u.name_for(n);
    let counted = talk_logic::stats::count(&u.lines, &texts, &names);
    let period = talk_logic::stats::period(&u.k);
    let numbers = talk_logic::stats::numbers(&counted, period, now);
    win.set_stats_spoken(plenty_ui::stats::big_spoken(&numbers).into());
    win.set_stats_numbers(model(
        numbers
            .into_iter()
            .map(|n| StatNumber {
                value: n.value.into(),
                label: n.label.into(),
            })
            .collect(),
    ));
    let (bars, spoken) = talk_logic::stats::weeks(&counted, now, phone.offset(now));
    win.set_stats_week_spoken(spoken.into());
    win.set_stats_heights(model(bars.iter().map(|b| b.height).collect()));
    win.set_stats_labels(model(
        bars.iter()
            .map(|b| SharedString::from(b.label.as_str()))
            .collect(),
    ));
    win.set_stats_shown(true);
    talk_logic::stats::page(&counted, period, now)
}

/// Takes the numbers away (any other list).
pub(crate) fn clear(win: &TalkWindow) {
    if win.get_stats_shown() {
        win.set_stats_shown(false);
        win.set_stats_numbers(model(Vec::<StatNumber>::new()));
    }
}
