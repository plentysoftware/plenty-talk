//! The Favourites widget (T29 and N2, 0.25.6; the redesign's page 81): the first four favourites on the home screen,
//! each a round initial and a name, in the new widget look (Plenty Core 0.35.2's `widget_look`, Solid in the app's
//! colours, the words always readable). A tap calls them in Talk and Phone, texts them in Messages, and opens their
//! page in Contacts.

use plenty_shell::rows::{Query, Row};
use plenty_shell::widget::{Backdrop, WidgetView};
use plenty_ui::settings::{Row as SettingRow, Section, Value as SettingValue};
use plenty_ui::widget_look::{draw, Behind, Colours, Look, Style};
use serde_json::{json, Value};

use crate::kept::Kept;
use crate::w;

/// The widget's look (N2): Solid, Tinted, Glass or Clear.
pub const STYLE: &str = "talk_widget_style";
/// How see-through Tinted and Glass are (20, 40, 60 or 80).
pub const SEE_THROUGH: &str = "talk_widget_see_through";
/// The app's colours or the theme's.
pub const COLOURS: &str = "talk_widget_colours";
/// Names under the people.
pub const NAMES: &str = "talk_widget_names";
/// The see-through choices.
const SEE: [u8; 4] = [20, 40, 60, 80];

/// The look as chosen (Solid in the app's colours, with names, to start).
pub fn look_of(k: &Kept) -> Look {
    let style = Style::ALL
        .into_iter()
        .find(|s| s.name().to_lowercase() == k.text(STYLE))
        .unwrap_or_default();
    let see_through = k
        .text(SEE_THROUGH)
        .parse::<u8>()
        .ok()
        .filter(|n| SEE.contains(n))
        .unwrap_or(40);
    Look {
        style,
        see_through,
        colours: if k.text(COLOURS) == "theme" {
            Colours::Theme
        } else {
            Colours::App
        },
        names: k.on(NAMES),
        ..Look::default()
    }
}

/// The look's rows on Settings › Make it yours › Home screen (`app`: the app's name, for "Plenty Talk's colours").
pub fn look_section(k: &Kept, app: &str) -> Section {
    let look = look_of(k);
    let text = |s: &str| SettingValue::Text(s.to_string());
    let mut rows = vec![SettingRow::Choice {
        title: w("talk_widget_style"),
        info: None,
        key: STYLE,
        options: Style::ALL
            .iter()
            .map(|s| (text(&s.name().to_lowercase()), s.name()))
            .collect(),
        chosen: text(&look.style.name().to_lowercase()),
    }];
    if look.style.sees_through() {
        rows.push(SettingRow::Choice {
            title: w("talk_widget_see_through"),
            info: None,
            key: SEE_THROUGH,
            options: SEE
                .iter()
                .map(|n| (text(&n.to_string()), format!("{n}%")))
                .collect(),
            chosen: text(&look.see_through.to_string()),
        });
    }
    rows.push(SettingRow::Choice {
        title: w("talk_widget_colours"),
        info: None,
        key: COLOURS,
        options: vec![
            (text("app"), Colours::App.name(app)),
            (text("theme"), Colours::Theme.name(app)),
        ],
        chosen: text(if look.colours == Colours::Theme {
            "theme"
        } else {
            "app"
        }),
    });
    rows.push(SettingRow::Toggle {
        title: w("talk_widget_names"),
        info: None,
        key: NAMES,
        on: look.names,
        summary: None,
    });
    Section {
        label: Some(w("talk_widget_look")),
        rows,
    }
}

/// Whether a choice is the widget look's, and it's kept.
pub fn chosen(k: &mut Kept, key: &str, v: &SettingValue) -> bool {
    match (key, v) {
        (STYLE | SEE_THROUGH | COLOURS, SettingValue::Text(t)) => {
            k.set(talk::settings::MAIN, key, json!(t))
        }
        _ => false,
    }
}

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
    out.sort_by_key(|a| a.1.to_lowercase());
    out.truncate(SLOTS);
    out
}

/// What the widget shows in `look` (N2), on the app's colours (`bar`, `accent`): the words always readable.
pub fn view(favourites: &[(String, String)], bar: u32, accent: u32, look: &Look) -> WidgetView {
    let drawn = draw(look, &Behind::dark_theme(bar, accent));
    let solid = |rgb: u32| 0xFF00_0000 | (rgb & 0x00FF_FFFF);
    // the card at its cover: Solid fully, Tinted and Glass see-through, Clear not at all
    let cover = (drawn.cover.clamp(0.0, 1.0) * 255.0).round() as u32;
    let mut v = WidgetView::new(LAYOUT)
        // tinted, so the card and the circles keep their round shapes
        .backdrop("fav_card", Backdrop::App(drawn.fill))
        .tint("fav_card", (cover << 24) | (drawn.fill & 0x00FF_FFFF))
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
                    .shown(&format!("{slot}_name"), look.names)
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
        let lines = view(&favs, 0x13233F, 0x17A35B, &Look::default()).encode();
        assert_eq!(lines.first().map(String::as_str), Some(LAYOUT));
        assert!(lines.iter().any(|l| l.contains("fav:a")));
        assert!(lines.iter().any(|l| l.ends_with("Ava")));
        let empty = view(&[], 0x13233F, 0x17A35B, &Look::default()).encode();
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        assert_eq!(look_of(&k), Look::default());
        assert!(chosen(&mut k, STYLE, &SettingValue::Text("glass".into())));
        assert!(chosen(
            &mut k,
            SEE_THROUGH,
            &SettingValue::Text("60".into())
        ));
        assert_eq!(look_of(&k).style, Style::Glass);
        assert_eq!(look_of(&k).see_through, 60);
        assert_eq!(look_section(&k, "Plenty Talk").rows.len(), 4);
        assert!(!empty.iter().any(|l| l.contains("fav:")));
    }
}
