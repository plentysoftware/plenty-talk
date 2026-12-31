//! The Favourites widget's page (N2, 0.25.6; the redesign's page 30): Settings › Make it yours › Widgets, tiles and
//! shortcuts › Favourites opens Plenty Core's `WidgetSettings` with the widget's live preview on a made-up
//! wallpaper, then Style, See-through (Tinted and Glass), Colours, Size and layout, Corners (Round is Android's own
//! widget corner from Android 12; square before), Names under the people, and Add to home screen. Each change is
//! kept, the preview drawn again and the placed widget refreshed.

use std::rc::Rc;

use plenty_ui::settings::Value as SettingValue;
use plenty_ui::widget_look::{labels, style_line, Colours, Corners, Style};
use slint::{Color, ModelRc, SharedString, VecModel};
use talk_logic::w;
use talk_logic::widget::{self, COLOURS, CORNERS, NAMES, SEE_THROUGH, STYLE};

use crate::menus::MenuChoice;
use crate::{screen, AppPhone, TalkWindow, Ui, WidgetLook, WidgetPerson};

fn colour(argb: u32) -> Color {
    Color::from_argb_encoded(0xFF00_0000 | (argb & 0x00FF_FFFF))
}

/// Opens the page.
pub(crate) fn open(win: &TalkWindow, u: &Ui) {
    fill(win, u);
    win.set_screen(screen::WIDGET_LOOK);
}

/// The page's words, choices and live preview from what's kept.
pub(crate) fn fill(win: &TalkWindow, u: &Ui) {
    let look = widget::look_of(&u.k);
    let (bar, accent) = u.f.colours();
    let d = widget::preview(&look, bar, accent);
    let l = labels();
    let app = u.f.name();
    win.set_wl_title(w("talk_widget_look").into());
    win.set_wl_spoken(look.spoken(&w("talk_widget_favourites"), app).into());
    win.set_wl_look(WidgetLook {
        fill: colour(d.fill),
        cover: d.cover,
        words: colour(d.words),
        quiet: colour(d.quiet),
        accent: colour(d.accent),
        edge: colour(d.edge.unwrap_or(d.fill)),
        has_edge: d.edge.is_some(),
        corner: d.corner,
    });
    win.set_wl_widget_title(w("talk_widget_favourites").into());
    let people: Vec<WidgetPerson> = u
        .contacts
        .iter()
        .filter(|c| c.contact.starred && !c.lookup.is_empty())
        .take(widget::SLOTS)
        .map(|c| {
            let name = c.contact.display(false);
            let rgb = u.colour_of(c);
            WidgetPerson {
                initial: plenty_ui::people::initial(&name).into(),
                name: name.split_whitespace().next().unwrap_or("").into(),
                colour: colour(rgb),
                ink: colour(plenty_ui::people::ink(rgb)),
            }
        })
        .collect();
    win.set_wl_people(ModelRc::from(Rc::new(VecModel::from(people))));
    let styles: Vec<SharedString> = Style::ALL.iter().map(|s| s.name().into()).collect();
    win.set_wl_styles(ModelRc::from(Rc::new(VecModel::from(styles))));
    win.set_wl_style(look.style.index() as i32);
    win.set_wl_style_label(l.style.into());
    win.set_wl_style_line(style_line(look.style).into());
    win.set_wl_sees_through(look.style.sees_through());
    win.set_wl_see_through_label(l.see_through.into());
    win.set_wl_see_through(f32::from(look.see_through));
    win.set_wl_see_through_words(look.see_through_words().into());
    win.set_wl_colours_label(l.colours.into());
    win.set_wl_colours_value(look.colours.name(app).into());
    win.set_wl_size_label(l.size.into());
    win.set_wl_size_value(w("talk_widget_size").into());
    win.set_wl_corners_label(l.corners.into());
    win.set_wl_corners_value(look.corners.name().into());
    win.set_wl_show_label(w("talk_widget_names").into());
    win.set_wl_show(look.names);
    win.set_wl_add_label(l.add.into());
}

/// Keeps one choice, refreshes the placed widget, and draws the page again.
fn keep(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, key: &str, v: SettingValue) {
    if widget::chosen(&mut u.k, key, &v) {
        crate::save(phone, u);
        phone.refresh_widgets();
    }
    fill(win, u);
}

fn text(s: &str) -> SettingValue {
    SettingValue::Text(s.to_string())
}

/// A style was tapped.
pub(crate) fn style_picked(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, i: i32) {
    let s = Style::at(usize::try_from(i).unwrap_or(0));
    keep(win, phone, u, STYLE, text(&s.name().to_lowercase()));
}

/// The see-through slider moved (kept to 20, 40, 60 or 80).
pub(crate) fn see_through_moved(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, v: f32) {
    let n = widget::see_through_of(v);
    if widget::look_of(&u.k).see_through != n {
        keep(win, phone, u, SEE_THROUGH, text(&n.to_string()));
    }
}

/// Names under the people, on or off.
pub(crate) fn names_toggled(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, on: bool) {
    if u.k.set(talk::settings::MAIN, NAMES, serde_json::json!(on)) {
        crate::save(phone, u);
        phone.refresh_widgets();
    }
    fill(win, u);
}

/// Colours: the app's or the theme's.
pub(crate) fn colours(win: &TalkWindow, u: &Ui) {
    let app = u.f.name();
    crate::menus::menu(
        win,
        &labels().colours,
        vec![
            MenuChoice::new(&Colours::App.name(app), "wl_colours:app", false),
            MenuChoice::new(&Colours::Theme.name(app), "wl_colours:theme", false),
        ],
    );
}

/// Corners: Round (Android's own) or Square.
pub(crate) fn corners(win: &TalkWindow) {
    let rows = widget::CORNER_CHOICES
        .iter()
        .map(|c| {
            let key = if *c == Corners::Square {
                "square"
            } else {
                "round"
            };
            MenuChoice::new(&c.name(), &format!("wl_corners:{key}"), false)
        })
        .collect();
    crate::menus::menu(win, &labels().corners, rows);
}

/// Size and layout: the widget comes in one size.
pub(crate) fn size(win: &TalkWindow) {
    win.set_undo_label(SharedString::new());
    win.set_message(w("talk_widget_one_size").into());
}

/// Add to home screen: Android asked to place it, else how to add it.
pub(crate) fn add(win: &TalkWindow, phone: &dyn AppPhone) {
    if !phone.pin_widget() {
        win.set_undo_label(SharedString::new());
        win.set_message(w("talk_widget_how").into());
    }
}

/// The page's menu rows (`wl_colours:<app|theme>`, `wl_corners:<round|square>`). False when it isn't one.
pub(crate) fn act(win: &TalkWindow, phone: &dyn AppPhone, u: &mut Ui, verb: &str) -> bool {
    if let Some(c) = verb.strip_prefix("wl_colours:") {
        keep(win, phone, u, COLOURS, text(c));
    } else if let Some(c) = verb.strip_prefix("wl_corners:") {
        keep(win, phone, u, CORNERS, text(c));
    } else {
        return false;
    }
    true
}
