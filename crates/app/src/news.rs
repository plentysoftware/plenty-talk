//! What's new (0.25.2; Plenty Core 0.35.0's `whats_new`): shown once after an update, before the first screen, and
//! every version from Settings › About › What's new. The notes and the bookkeeping are in `talk_logic::news`.

use plenty_ui::whats_new::{self as wn, Show};
use slint::{Image, ModelRc, VecModel};

use crate::{AppPhone, TalkWindow, Ui, WhatsNewRow};

fn rows(list: Vec<wn::ScreenRow>) -> ModelRc<WhatsNewRow> {
    let icon = |name: &str| {
        plenty_ui::icons::svg(name)
            .and_then(|b| Image::load_from_svg_data(b).ok())
            .unwrap_or_default()
    };
    ModelRc::new(VecModel::from(
        list.into_iter()
            .map(|r| WhatsNewRow {
                heading: r.heading,
                icon: icon(&r.icon),
                title: r.title.into(),
                line: r.line.into(),
            })
            .collect::<Vec<_>>(),
    ))
}

/// At the start: after an update, What's new over the first screen; otherwise this version kept as seen.
pub(crate) fn at_start(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    match talk_logic::news::at_start(&u.k) {
        Show::Seen => {}
        Show::Nothing { save } => {
            talk_logic::news::seen(&mut u.k, &save);
            crate::save(phone, u);
        }
        Show::After { .. } => {
            let notes = talk_logic::news::notes();
            let current = talk_logic::VERSION;
            let seen = u.k.text(talk_logic::news::SEEN_KEY);
            let Some(v) = wn::this_version(&notes, current) else {
                return;
            };
            let skipped = wn::skipped(&notes, &seen, current);
            win.set_wn_title(wn::title(u.f.name()).into());
            win.set_wn_version(wn::version_line(v).into());
            win.set_wn_rows(rows(wn::after_rows(v)));
            win.set_wn_skipped_title(wn::skipped_title(skipped.len()).into());
            win.set_wn_skipped_line(wn::skipped_line(&skipped).into());
            let only = Some(skipped.as_slice());
            win.set_wn_skipped_rows(rows(wn::every_row(&notes, current, &seen, only)));
            win.set_whats_new(1);
        }
    }
}

/// Got it, or Back: this version kept as seen, and the first screen.
pub(crate) fn done(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui) {
    talk_logic::news::seen(&mut u.k, talk_logic::VERSION);
    crate::save(phone, u);
    win.set_whats_new(0);
    win.invoke_take_back_focus();
}

/// Settings › About › What's new: every version, newest first.
pub(crate) fn open_every(win: &TalkWindow, u: &Ui) {
    let notes = talk_logic::news::notes();
    let seen = u.k.text(talk_logic::news::SEEN_KEY);
    let every = wn::every_row(&notes, talk_logic::VERSION, &seen, None);
    win.set_wn_every_title(plenty_ui::words::word("plenty_about_whats_new").into());
    win.set_wn_every_rows(rows(every));
    win.set_whats_new(3);
}
