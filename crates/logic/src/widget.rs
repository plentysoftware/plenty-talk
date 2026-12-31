//! The Favourites widget (T29 and N2, 0.25.6; the redesign's page 81): the first four favourites on the home screen,
//! each a round initial and a name, in the new widget look (Plenty Core 0.35.2's `widget_look`, Solid in the app's
//! colours, the words always readable). A tap calls them in Talk and Phone, texts them in Messages, and opens their
//! page in Contacts.

use plenty_shell::rows::{Query, Row};
use plenty_shell::widget::{Backdrop, WidgetView};
use plenty_ui::settings::Value as SettingValue;
use plenty_ui::widget_look::{draw, Behind, Colours, Corners, Drawn, Look, Style};
use serde_json::{json, Value};

use crate::kept::Kept;
use crate::w;

/// The widget's look (N2): Solid, Tinted, Glass or Clear.
pub const STYLE: &str = "talk_widget_style";
/// How see-through Tinted and Glass are (20, 40, 60 or 80).
pub const SEE_THROUGH: &str = "talk_widget_see_through";
/// The app's colours or the theme's.
pub const COLOURS: &str = "talk_widget_colours";
/// Round or square corners.
pub const CORNERS: &str = "talk_widget_corners";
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
        corners: if k.text(CORNERS) == "square" {
            Corners::Square
        } else {
            Corners::Round
        },
        names: k.on(NAMES),
    }
}

/// The corner choices on the page: Round (Android's own widget corner from Android 12) and Square.
pub const CORNER_CHOICES: [Corners; 2] = [Corners::Round, Corners::Square];

/// The see-through as the page's slider sets it, kept to the nearest choice (20 to 80).
pub fn see_through_of(v: f32) -> u8 {
    SEE.into_iter()
        .min_by_key(|n| (f32::from(*n) - v).abs().round() as u32)
        .unwrap_or(40)
}

/// How the page and its live preview show `look` (on the app's colours `bar` and `accent`; the dark theme, as
/// the widget is drawn).
pub fn preview(look: &Look, bar: u32, accent: u32) -> Drawn {
    let mut d = draw(look, &Behind::dark_theme(bar, accent));
    // Square is Android's square widget (6 points on the page, as Plenty Core draws it)
    if look.corners == Corners::Square {
        d.corner = Corners::Square.radius();
    }
    d
}

/// Whether a choice is the widget look's, and it's kept.
pub fn chosen(k: &mut Kept, key: &str, v: &SettingValue) -> bool {
    match (key, v) {
        (STYLE | SEE_THROUGH | COLOURS | CORNERS, SettingValue::Text(t)) => {
            k.set(talk::settings::MAIN, key, json!(t))
        }
        _ => false,
    }
}

/// The card's covers the layout has a layer for (`fav_back_<cover>`), in percent.
pub const COVERS: [u8; 5] = [100, 80, 60, 40, 20];

/// The card's shape for `corners` (a drawable): round is Android's own widget corner from Android 12.
pub fn card_shape(corners: Corners) -> &'static str {
    if corners == Corners::Square {
        "talk_widget_card_square"
    } else {
        "talk_widget_card_round"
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
    // the card: a home-screen widget can't be given a see-through colour on a rounded shape, so the layout has the
    // card at each cover (100, 80, 60, 40 and 20%) and the nearest is shown, its shape (Android's own widget corner
    // from Android 12, square before; `res/drawable*/talk_widget_card_*.xml`) tinted the look's fill; Clear shows none
    let cover = (drawn.cover.clamp(0.0, 1.0) * 100.0).round() as u8;
    let shape = card_shape(look.corners);
    let mut v = WidgetView::new(LAYOUT);
    let nearest = COVERS
        .into_iter()
        .min_by_key(|c| c.abs_diff(cover))
        .filter(|_| cover > 0);
    for c in COVERS {
        let layer = format!("fav_back_{c}");
        v = v.shown(&layer, nearest == Some(c));
        if nearest == Some(c) {
            v = v.image(&layer, shape).tint(&layer, solid(drawn.fill));
        }
    }
    let mut v = v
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
        assert!(chosen(
            &mut k,
            CORNERS,
            &SettingValue::Text("square".into())
        ));
        assert_eq!(look_of(&k).corners, Corners::Square);
        assert_eq!(see_through_of(57.0), 60);
        assert!((preview(&look_of(&k), 0x13233F, 0x17A35B).corner - 6.0).abs() < 0.01);
        // the one card layer shown is the nearest to the cover Core's draw chose, in the look's shape
        let shown = |look: &Look| {
            let lines = view(&favs, 0x13233F, 0x17A35B, look).encode();
            let layers: Vec<String> = COVERS
                .iter()
                .map(|c| format!("fav_back_{c}"))
                .filter(|layer| {
                    lines
                        .iter()
                        .any(|l| l.contains(layer.as_str()) && l.contains("talk_widget_card_"))
                })
                .collect();
            assert_eq!(layers.len(), 1, "one card layer: {layers:?}");
            layers.into_iter().next().unwrap()
        };
        let nearest = |cover: f32| {
            let c = (cover * 100.0).round() as u8;
            let n = COVERS.into_iter().min_by_key(|x| x.abs_diff(c)).unwrap();
            format!("fav_back_{n}")
        };
        // Glass at 60% see-through: on a wallpaper that may be white, Talk's navy reads only at 35%, so draw covers
        // 65% and the 60% layer shows
        let glass = look_of(&k);
        let d = preview(&glass, 0x13233F, 0x17A35B);
        assert_eq!(d.see_through, 35);
        assert_eq!(nearest(d.cover), "fav_back_60");
        assert_eq!(shown(&glass), nearest(d.cover));
        let lines = view(&favs, 0x13233F, 0x17A35B, &glass).encode();
        assert!(lines
            .iter()
            .any(|l| l.contains("fav_back_60") && l.contains("talk_widget_card_square")));
        assert!(!lines.iter().any(|l| l.contains("talk_widget_card_round")));
        // where the words read as asked (20% see-through), it's kept: the 80% layer, round
        let light = Look {
            style: Style::Glass,
            see_through: 20,
            ..Look::default()
        };
        let d = preview(&light, 0x13233F, 0x17A35B);
        assert_eq!(d.see_through, 20);
        assert_eq!(shown(&light), "fav_back_80");
        assert!(view(&favs, 0x13233F, 0x17A35B, &light)
            .encode()
            .iter()
            .any(|l| l.contains("fav_back_80") && l.contains("talk_widget_card_round")));
        let clear = Look {
            style: Style::Clear,
            ..Look::default()
        };
        let clear = view(&favs, 0x13233F, 0x17A35B, &clear).encode();
        assert!(!clear.iter().any(|l| l.contains("talk_widget_card_")));
        assert!(!empty.iter().any(|l| l.contains("fav:")));
    }
}
