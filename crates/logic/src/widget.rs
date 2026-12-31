//! The Favourites widget (T29 and N2, 0.25.6; the redesign's page 81): the first four favourites on the home screen,
//! each a round initial and a name, in the new widget look (Plenty Core 0.35.2's `widget_look`, Solid in the app's
//! colours, the words always readable). A tap calls them in Talk and Phone, texts them in Messages, and opens their
//! page in Contacts.

use plenty_shell::rows::{Query, Row};
use plenty_shell::widget::{Backdrop, WidgetView};
use plenty_ui::widget_look::{draw, Behind, Look};
use serde_json::Value;

use crate::w;

/// The widget's layout (`res/layout/talk_favourites_widget.xml`).
pub const LAYOUT: &str = "talk_favourites_widget";
/// Its receiver's class, for Add to home screen.
pub const RECEIVER: &str = "org.plentysoftware.talk.FavouritesWidget";
/// The reach page's row id for it.
pub const ROW: &str = "widget_favourites";
/// How many people it shows.
pub const SLOTS: usize = 4;
/// Where a tap on a person opens the app (`fav:<lookup>`).
pub const PLACE: &str = "fav:";

/// The favourites (Android's starred contacts): their names and lookup keys.
pub fn favourites_query() -> Query {
    Query::new(crate::rows::CONTACTS)
        .filter("starred = 1", &[])
        .columns(&["lookup", "display_name"])
        .max(SLOTS * 4)
}

fn text_of(r: &Row, k: &str) -> String {
    match r.get(k) {
        Some(Value::String(x)) => x.clone(),
        _ => String::new(),
    }
}

/// The favourites from [`favourites_query`]'s rows, by name: (lookup, name).
pub fn favourites(rows: &[Row]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = rows
        .iter()
        .map(|r| (text_of(r, "lookup"), text_of(r, "display_name")))
        .filter(|(l, n)| !l.is_empty() && !n.trim().is_empty())
        .collect();
    out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
    out.truncate(SLOTS);
    out
}

/// What the widget shows, in the app's colours (`bar`, `accent`).
pub fn view(favourites: &[(String, String)], bar: u32, accent: u32) -> WidgetView {
    let drawn = draw(&Look::default(), &Behind::dark_theme(bar, accent));
    let solid = |rgb: u32| 0xFF00_0000 | (rgb & 0x00FF_FFFF);
    let mut v = WidgetView::new(LAYOUT)
        // tinted, so the card and the circles keep their round shapes
        .backdrop("fav_card", Backdrop::App(drawn.fill))
        .text("fav_title", &w("talk_widget_favourites"))
        .text_colour("fav_title", solid(drawn.words))
        .text("fav_empty", &w("talk_widget_favourites_empty"))
        .text_colour("fav_empty", solid(drawn.quiet))
        .shown("fav_empty", favourites.is_empty());
    for i in 0..SLOTS {
        let slot = format!("fav_{i}");
        match favourites.get(i) {
            Some((lookup, name)) => {
                let colour = talk::colour::of(None, name);
                let short = name.split_whitespace().next().unwrap_or(name);
                v = v
                    .shown(&slot, true)
                    .text(
                        &format!("{slot}_initial"),
                        &plenty_ui::people::initial(name),
                    )
                    .backdrop(&format!("{slot}_initial"), Backdrop::App(colour))
                    .text_colour(
                        &format!("{slot}_initial"),
                        solid(plenty_ui::people::ink(colour)),
                    )
                    .text(&format!("{slot}_name"), short)
                    .text_colour(&format!("{slot}_name"), solid(drawn.words))
                    .spoken(&slot, name)
                    .open(&slot, &format!("{PLACE}{lookup}"));
            }
            None => v = v.shown(&slot, false),
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_favourites_widget() {
        let row = |l: &str, n: &str| {
            let mut r = Row::new();
            r.insert("lookup".into(), Value::String(l.into()));
            r.insert("display_name".into(), Value::String(n.into()));
            r
        };
        let favs = favourites(&[
            row("b", "Sam Citizen"),
            row("a", "Ava Nguyen"),
            row("", "Nobody"),
        ]);
        assert_eq!(favs.len(), 2);
        assert_eq!(favs.first().map(|f| f.1.as_str()), Some("Ava Nguyen"));
        let lines = view(&favs, 0x13233F, 0x17A35B).encode();
        assert_eq!(lines.first().map(String::as_str), Some(LAYOUT));
        assert!(lines.iter().any(|l| l.contains("fav:a")));
        assert!(lines.iter().any(|l| l.ends_with("Ava")));
        let empty = view(&[], 0x13233F, 0x17A35B).encode();
        assert!(!empty.iter().any(|l| l.contains("fav:")));
    }
}
