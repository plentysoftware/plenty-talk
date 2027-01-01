//! Widgets, tiles and shortcuts (C6, 0.25.6; the redesign's page 22): Settings › Make it yours › Widgets, tiles and
//! shortcuts (Plenty Core 0.35.2's `plenty_ui::reach`). The Quick Settings tiles are Dial (Talk and Phone) and New
//! text (Talk and Messages); the long-press shortcuts are New text, Search contacts and the first two favourites.
//!
//! Android can be asked to add each tile (Plenty Core 0.35.3's `widget::request_tile_named`: Talk's second tile, New
//! text, by its class, [`tile_class`]). Whether a tile is added is what Android last answered here (it doesn't say
//! otherwise).

use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_ui::reach::Tile;
use plenty_ui::settings::Page;
use serde_json::{json, Value};
use talk::flavour::Flavour;

use crate::kept::Kept;
use crate::w;

/// The Dial tile's row id.
pub const TILE_DIAL: &str = "tile_dial";
/// The New text tile's row id.
pub const TILE_TEXT: &str = "tile_new_text";
/// Where New text opens.
pub const NEW_TEXT: &str = "new_text";
/// Where Search contacts opens.
pub const SEARCH_CONTACTS: &str = "search_contacts";
/// Where a favourite's shortcut opens: their page (`contact:<lookup>`).
pub const CONTACT: &str = "contact:";
/// The tiles Android said are added (this phone's own).
const ADDED: &str = "talk_tiles_added";
/// How many favourites get a shortcut.
const FAVOURITES: usize = 2;

/// The app's tiles, in the manifest's order (the first is the one Android can be asked to add).
pub fn tiles(f: Flavour, k: &Kept) -> Vec<Tile> {
    let added = added(k);
    let mut out = Vec::new();
    if f.calls() {
        out.push(Tile {
            id: TILE_DIAL,
            name: w("talk_tile_dial"),
            what: w("talk_tile_dial_what"),
            added: added.iter().any(|a| a == TILE_DIAL),
        });
    }
    if f.texting() {
        out.push(Tile {
            id: TILE_TEXT,
            name: w("talk_tile_new_text"),
            what: w("talk_tile_new_text_what"),
            added: added.iter().any(|a| a == TILE_TEXT),
        });
    }
    out
}

fn added(k: &Kept) -> Vec<String> {
    k.get(talk::settings::MAIN, ADDED)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// Notes that Android said tile `id` is added (or isn't).
pub fn set_added(k: &mut Kept, id: &str, on: bool) {
    let mut now = added(k);
    now.retain(|a| a != id);
    if on {
        now.push(id.to_string());
    }
    let list: Vec<Value> = now.into_iter().map(Value::String).collect();
    k.set(talk::settings::MAIN, ADDED, json!(list));
}

/// The long-press shortcuts' names, in Android's order.
pub fn shortcut_names(f: Flavour) -> Vec<String> {
    let mut out = Vec::new();
    if f.texting() {
        out.push(w("talk_tile_new_text"));
    }
    if f != Flavour::Phone && f != Flavour::Messages {
        out.push(w("talk_search_contacts"));
    }
    out
}

/// The page. `asks`: this phone's Android can be asked to add a tile (13 and later).
pub fn page(f: Flavour, k: &Kept, asks: bool) -> Page {
    let tiles = tiles(f, k);
    let mut names = shortcut_names(f);
    names.push(w("talk_shortcut_favourites"));
    let widgets = [plenty_ui::reach::Widget {
        id: crate::widget::ROW,
        name: w("talk_widget_favourites"),
        size: w("talk_widget_size"),
    }];
    // every tile can be asked for (Plenty Core 0.35.3); the Favourites widget's row opens its own page (N2): the
    // live preview, Style, see-through, colours, corners, names and Add to home screen
    plenty_ui::reach::page(f.short_name(), &widgets, &tiles, &names, Vec::new(), asks)
}

/// Whether Android can be asked to add tile `id` here: each of the app's tiles can (Plenty Core 0.35.3).
pub fn askable(f: Flavour, k: &Kept, id: &str) -> bool {
    tiles(f, k).iter().any(|t| t.id == id)
}

/// The tile's class for Android's question (`widget::request_tile_named`): Talk's New text tile is its second
/// (`NewTextTile`); every other is the app's first (`""`).
pub fn tile_class(f: Flavour, id: &str) -> &'static str {
    if f == Flavour::Talk && id == TILE_TEXT {
        "NewTextTile"
    } else {
        ""
    }
}

/// The shortcuts: New text, Search contacts, then the first favourites (`favourites`: lookup, name, colour) with
/// their initials on a badge.
pub fn shortcuts(f: Flavour, favourites: &[(String, String, u32)]) -> Vec<Shortcut> {
    let mut out = Vec::new();
    if f.texting() {
        out.push(Shortcut::new(
            "new_text",
            &w("talk_tile_new_text"),
            NEW_TEXT,
        ));
    }
    if f != Flavour::Phone && f != Flavour::Messages {
        out.push(Shortcut::new(
            "search_contacts",
            &w("talk_search_contacts"),
            SEARCH_CONTACTS,
        ));
    }
    for (lookup, name, colour) in favourites.iter().take(FAVOURITES) {
        let letters = plenty_ui::people::initial(name);
        out.push(
            Shortcut::new(
                &format!("person-{}", short_id(lookup)),
                name,
                &format!("{CONTACT}{lookup}"),
            )
            .icon(ShortcutIcon::Badge {
                colour: 0xFF00_0000 | (colour & 0x00FF_FFFF),
                on: 0xFF00_0000 | (plenty_ui::people::ink(*colour) & 0x00FF_FFFF),
                letters,
            }),
        );
    }
    out
}

/// A shortcut id from a lookup key: letters and digits only, 40 at most.
fn short_id(lookup: &str) -> String {
    lookup
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(40)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_and_shortcuts_for_each_app() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::load(dir.path());
        let talk = tiles(Flavour::Talk, &k);
        assert_eq!(talk.len(), 2);
        assert!(askable(Flavour::Talk, &k, TILE_DIAL));
        assert!(askable(Flavour::Talk, &k, TILE_TEXT), "Plenty Core 0.35.3");
        assert!(askable(Flavour::Messages, &k, TILE_TEXT));
        assert!(!askable(Flavour::Contacts, &k, TILE_TEXT));
        assert_eq!(tile_class(Flavour::Talk, TILE_TEXT), "NewTextTile");
        assert_eq!(tile_class(Flavour::Talk, TILE_DIAL), "");
        assert_eq!(tile_class(Flavour::Messages, TILE_TEXT), "");
        assert!(tiles(Flavour::Contacts, &k).is_empty());
        set_added(&mut k, TILE_DIAL, true);
        assert!(tiles(Flavour::Phone, &k).first().is_some_and(|t| t.added));
        set_added(&mut k, TILE_DIAL, false);
        assert!(!tiles(Flavour::Phone, &k).first().is_some_and(|t| t.added));
        let favs = vec![(
            "0r1-ABC.def".to_string(),
            "Ava Nguyen".to_string(),
            0x4A90E2,
        )];
        let s = shortcuts(Flavour::Talk, &favs);
        assert_eq!(s.len(), 3);
        assert_eq!(
            s.last().map(|x| x.place.as_str()),
            Some("contact:0r1-ABC.def")
        );
        assert_eq!(s.last().map(|x| x.id.as_str()), Some("person-0r1ABCdef"));
        assert!(s.iter().all(Shortcut::usable));
        assert_eq!(shortcuts(Flavour::Phone, &favs).len(), 1);
        let p = page(Flavour::Talk, &k, true);
        assert_eq!(p.id, plenty_ui::reach::PAGE);
    }
}
