//! Every setting the four apps keep, with 0.20.4's key and default (`TalkSettingsFiles.kt`, `TalkConfig.kt`, Fossify
//! Phone's, Messages' and Contacts' `Config.kt`, and the shared `BaseConfig.kt`). Keys never change, so settings
//! files, Move and phone sync from 0.20.4 keep working.

use serde_json::{json, Value};

/// A settings file of 0.20.4 (Android's `shared_prefs/<name>.xml`).
pub const MAIN: &str = "Prefs";
/// Call notes (`CallExtras.PREFS`): any keys (`note_<call id>`).
pub const CALL_EXTRAS: &str = "plenty_call_extras";
/// Texts' extras (`MessageExtras.PREFS`).
pub const MESSAGE_EXTRAS: &str = "plenty_message_extras";
/// How contact groups are shared.
pub const CONTACT_GROUPS: &str = "plenty_contact_groups";
/// Backups (`TalkBackup.PREFS`).
pub const BACKUP: &str = "plenty_talk_backup";
/// Voicemail words made on the phone, by voicemail id.
pub const VOICEMAIL: &str = "plenty_voicemail";

/// Which apps a setting belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// All four.
    All,
    /// Talk and Phone (calls).
    Calls,
    /// Talk and Messages (texts).
    Texts,
}

/// One setting: its file, key, default, and who has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    /// The `shared_prefs` file.
    pub file: &'static str,
    /// The key.
    pub key: &'static str,
    /// The default, as JSON (a set as a list).
    pub default: Value,
    /// Which apps have it.
    pub who: Who,
}

fn s(file: &'static str, key: &'static str, default: Value, who: Who) -> Setting {
    Setting {
        file,
        key,
        default,
        who,
    }
}

/// Every setting a person can change, with its default (the table in `docs/REWRITE.md`).
pub fn all() -> Vec<Setting> {
    use Who::*;
    vec![
        // Talk's own (TalkSettingsFiles, TalkConfig)
        s(MAIN, "talk_show_needs_you", json!(true), All),
        s(MAIN, "talk_start_tab", json!(""), All),
        s(MAIN, "talk_hidden_tabs", json!([]), All),
        s(MAIN, "plenty_silence_unknown", json!(false), Calls),
        // calls and the dialpad (Fossify Phone)
        s(MAIN, "group_subsequent_calls", json!(true), Calls),
        s(MAIN, "open_dial_pad_at_launch", json!(false), Calls),
        s(MAIN, "disable_proximity_sensor", json!(false), Calls),
        s(MAIN, "disable_swipe_to_answer", json!(false), Calls),
        s(MAIN, "dialpad_vibration", json!(true), Calls),
        s(MAIN, "dialpad_beeps", json!(true), Calls),
        s(MAIN, "hide_dialpad_numbers", json!(false), Calls),
        s(MAIN, "always_show_fullscreen", json!(false), Calls),
        s(MAIN, "speed_dial", json!(""), Calls),
        s(MAIN, "show_call_confirmation", json!(false), Calls),
        // contacts (the shared BaseConfig and Fossify Contacts)
        s(MAIN, "on_contact_click", json!(ON_CLICK_VIEW_CONTACT), All),
        s(MAIN, "start_name_with_surname", json!(false), All),
        s(MAIN, "show_contact_thumbnails", json!(true), All),
        s(MAIN, "show_phone_numbers", json!(false), All),
        s(MAIN, "show_only_contacts_with_numbers", json!(false), All),
        s(MAIN, "ignored_contact_sources_2", json!(["."]), All),
        s(MAIN, "merge_duplicate_contacts", json!(true), All),
        s(MAIN, "show_private_contacts", json!(true), All),
        s(MAIN, "format_phone_numbers", json!(true), All),
        s(MAIN, "block_unknown_numbers", json!(false), All),
        s(MAIN, "block_hidden_numbers", json!(false), All),
        s(MAIN, "auto_backup", json!(false), All),
        s(MAIN, "auto_backup_contact_sources", json!([]), All),
        // texts (Fossify Messages)
        // on since 0.25.1 (the texting features check: shown only near the end of a text)
        s(MAIN, "show_character_counter", json!(true), Texts),
        s(MAIN, "use_simple_characters", json!(false), Texts),
        s(MAIN, "send_on_enter", json!(false), Texts),
        s(MAIN, "enable_delivery_reports", json!(true), Texts),
        s(MAIN, "send_long_message_mms", json!(false), Texts),
        // on since 0.25.1: a group text is one group conversation, as every other app (the texting features check)
        s(MAIN, "send_group_message_mms", json!(true), Texts),
        s(MAIN, "mms_file_size_limit", json!(FILE_SIZE_200_KB), Texts),
        s(
            MAIN,
            "lock_screen_visibility",
            json!(LOCK_SCREEN_SENDER_MESSAGE),
            Texts,
        ),
        s(MAIN, "keep_conversations_archived", json!(false), Texts),
        s(MAIN, "use_recycle_bin", json!(true), Texts),
        s(MAIN, "blocked_keywords", json!([]), Texts),
        s(MAIN, "pinned_conversations", json!([]), Texts),
        // texts' extras (TalkSettingsFiles)
        s(MESSAGE_EXTRAS, "copy_codes", json!(true), Texts),
        s(MESSAGE_EXTRAS, "delete_codes", json!(false), Texts),
        s(MESSAGE_EXTRAS, "mms_carrier_max", json!(true), Texts),
        s(MESSAGE_EXTRAS, "quick_replies", json!("[]"), Texts),
        // contact groups and backups
        s(CONTACT_GROUPS, "shares", json!("{}"), All),
        s(BACKUP, "daily", json!(false), All),
        // new in 0.21.0: scam checks (Declan, 16 December 2026)
        s(MAIN, SCAM_CHECK, json!(true), Calls),
        s(MAIN, SCAM_BLOCK, json!(false), Calls),
        // new in 0.24.0 (Declan, 21 December 2026): how names show in lists (DA-02), the messages list's preview
        // (TD-02) and quick replies on or off (DA-04)
        s(MAIN, NICKNAME_FIRST, json!(true), All),
        s(MAIN, NAME_SHOWN, json!(NAME_FIRST), All),
        // the first line since 0.24.8 (Declan, 25 Dec: the last message's first line under the name, as Fossify)
        s(MAIN, MESSAGE_PREVIEW, json!(PREVIEW_FIRST), Texts),
        s(MAIN, QUICK_REPLIES_ON, json!(true), Texts),
        // the order of conversations (T4, 0.25.1): unread first, as before
        s(MAIN, "talk_sort", json!("unread"), Texts),
        // My card, the first row of Contacts (T24, 0.25.6; on to start)
        s(MAIN, "talk_my_card", json!(true), All),
        // Sharing my card with the household (X7, 0.25.6): on, with the name; every other field off to start
        s(MAIN, "talk_my_card_household", json!(true), All),
        // Birthdays that help (X12, 0.25.6): on, a week before and on the day, at 9 am, for favourites and family
        s(MAIN, "talk_call_later", json!(true), Calls),
        // "Who's calling?" text (T20, 0.25.6): off by default
        s(MAIN, "talk_whos_calling", json!(false), Calls),
        // Saved phone menus (T13, 0.25.6): off by default
        s(MAIN, "talk_phone_menus", json!(false), Calls),
        // Announce who's calling (T14, 0.25.7): off by default; with headphones only to start
        s(MAIN, "talk_announce", json!(false), Calls),
        s(MAIN, "talk_announce_when", json!("headphones"), Calls),
        // Flip to silence and pocket mode (T15, 0.25.7): off by default
        s(MAIN, "talk_flip_silence", json!(false), Calls),
        s(MAIN, "talk_pocket_ring", json!(false), Calls),
        // Gift ideas on the card (T25, 0.25.6): on, private to this phone
        s(MAIN, "talk_gift_ideas", json!(true), All),
        // Contact cleanup suggestions (T16, 0.25.6): on, never automatic
        s(MAIN, "talk_tidy_suggest", json!(true), All),
        // shortcuts while typing (0.25.8): @ for a contact card, : for emoji, / for snippets, each on; the snippets
        // start as made-up examples ("" until changed)
        s(MAIN, "talk_shortcut_at", json!(true), Texts),
        s(MAIN, "talk_shortcut_emoji", json!(true), Texts),
        s(MAIN, "talk_shortcut_snippets", json!(true), Texts),
        s(MAIN, "talk_snippets", json!(""), Texts),
        // Plenty Connect's contacts in the phone's list too (0.25.8): off, so they're kept in Talk only, encrypted
        s(MAIN, "talk_contacts_also_phone_list", json!(false), All),
        // Scan a business card (T18, 0.25.6): its models download on Wi-Fi only
        s(MAIN, "talk_scan_wifi_only", json!(true), All),
        // the Favourites widget's look (N2, 0.25.6): Solid in the app's colours, with names
        s(MAIN, "talk_widget_style", json!("solid"), All),
        s(MAIN, "talk_widget_see_through", json!("40"), All),
        s(MAIN, "talk_widget_colours", json!("app"), All),
        s(MAIN, "talk_widget_corners", json!("round"), All),
        s(MAIN, "talk_widget_names", json!(true), All),
        s(MAIN, "talk_birthday_reminders", json!(true), All),
        // Block by prefix and country (T28, 0.25.6): calls from other countries allowed; no rule to start
        s(MAIN, "talk_block_countries", json!("allow"), All),
        s(MAIN, "talk_birthday_week_before", json!(true), All),
        s(MAIN, "talk_birthday_on_day", json!(true), All),
        s(MAIN, "talk_birthday_at", json!("09:00"), All),
        s(MAIN, "talk_birthday_who", json!("family"), All),
        s(MAIN, "talk_my_card_show_photo", json!(true), All),
        s(MAIN, "talk_my_card_show_phones", json!(false), All),
        s(MAIN, "talk_my_card_show_emails", json!(false), All),
        s(MAIN, "talk_my_card_show_addresses", json!(false), All),
        s(MAIN, "talk_my_card_show_org", json!(false), All),
        s(MAIN, "talk_my_card_show_birthday", json!(false), All),
        // call and text statistics, counted on the phone (T26, 0.25.6; on to start, Declan's D15)
        s(MAIN, "talk_statistics", json!(true), Calls),
    ]
}

/// Tapping a contact: call them (the shared `ON_CLICK_CALL_CONTACT`).
pub const ON_CLICK_CALL_CONTACT: i64 = 1;
/// Tapping a contact: open their page (the default).
pub const ON_CLICK_VIEW_CONTACT: i64 = 2;
/// Tapping a contact: edit them.
pub const ON_CLICK_EDIT_CONTACT: i64 = 3;

/// Fossify Messages' picture message size limit default (200 KB).
pub const FILE_SIZE_200_KB: i64 = 204_800;
/// Notifications on the lock screen: sender and message (Fossify Messages' default).
pub const LOCK_SCREEN_SENDER_MESSAGE: i64 = 1;

/// Scam checks on (new; Talk, Phone and Messages: the Messages app checks texts by the same setting).
pub const SCAM_CHECK: &str = "talk_scam_check";
/// Send numbers the person reported as a scam to voicemail (new, off).
pub const SCAM_BLOCK: &str = "talk_scam_block";

/// Lists show a person's nickname first, when they have one (DA-02; on by default).
pub const NICKNAME_FIRST: &str = "talk_nickname_first";
/// Which part of a person's name lists show (DA-02): [`NAME_FIRST`] (the default), [`NAME_MIDDLE`], [`NAME_LAST`] or
/// [`NAME_FULL`].
pub const NAME_SHOWN: &str = "talk_name_shown";
/// The first name.
pub const NAME_FIRST: &str = "first";
/// The middle name.
pub const NAME_MIDDLE: &str = "middle";
/// The surname.
pub const NAME_LAST: &str = "last";
/// The whole name.
pub const NAME_FULL: &str = "full";
/// What the messages list shows of the last text (TD-02): [`PREVIEW_NONE`], [`PREVIEW_FIRST`] (the default since
/// 0.24.8, Standard 4.9.1 §0b.4 as changed on 25 Dec) or [`PREVIEW_WHOLE`].
pub const MESSAGE_PREVIEW: &str = "talk_message_preview";
/// Just who it's from.
pub const PREVIEW_NONE: &str = "none";
/// The first line.
pub const PREVIEW_FIRST: &str = "first";
/// The whole message.
pub const PREVIEW_WHOLE: &str = "whole";
/// Link previews in a conversation (T3, PRIV-05; Declan, 27 Dec): [`LINKS_TAP`] (the default: every link says "Tap
/// to load preview"), [`LINKS_CONTACTS`] or [`LINKS_EVERYONE`] (not recommended).
pub const LINK_PREVIEWS: &str = "talk_link_previews";
/// Never by themselves: tap to load.
pub const LINKS_TAP: &str = "tap";
/// By themselves for texts from people in your contacts.
pub const LINKS_CONTACTS: &str = "contacts";
/// By themselves for everyone.
pub const LINKS_EVERYONE: &str = "everyone";

/// Whether a link's preview loads by itself under the [`LINK_PREVIEWS`] choice, in a text from someone in your
/// contacts (`known`) or not. Anything else chosen, or nothing, is tap to load.
pub fn loads_by_itself(chosen: Option<&str>, known: bool) -> bool {
    match chosen {
        Some(LINKS_EVERYONE) => true,
        Some(LINKS_CONTACTS) => known,
        _ => false,
    }
}

/// Quick replies offered at all (DA-04; on by default).
pub const QUICK_REPLIES_ON: &str = "talk_quick_replies_on";
/// Nearby devices was asked for once, when the sound chooser first had a Bluetooth device (0.24.2; this phone's own).
pub const NEARBY_ASKED: &str = "talk_nearby_asked";

/// Whether a key in a file stays on this phone (never in a settings file, Move or phone sync): 0.20.4's
/// `phoneOnly` rules, plus the new scam checks' own lists.
pub fn stays_here(file: &str, key: &str) -> bool {
    match file {
        MAIN => {
            key.starts_with("remember_sim_")
                || key.starts_with("use_sim_id_")
                || key == "talk_last_tab"
                || key == NEARBY_ASKED
                // TALK-05's marks of what this app handed to and took from the family store
                || key.starts_with("talk_extras_sent")
                || key.starts_with("talk_extras_seen")
                || key == "talk_scam_not_scam"
                // the emoji picked lately (0.25.8)
                || key == "talk_emoji_recent"
                // App lock (Fossify's keys, as plenty_ui::lock keeps them)
                || key.starts_with("app_password_")
                || key == "app_protection_type"
                || key == "unlock_timeout_duration_ms"
                || key == "last_unlock_timestamp_ms"
                || key == "password_retry_count"
                || key == "password_count_down_start_ms"
        }
        MESSAGE_EXTRAS => {
            key == "muted"
                || key == "sounds"
                || key == "temporarily_pending_code_deletes"
                || key == "pending_code_deletes"
        }
        BACKUP => key != "daily",
        VOICEMAIL => true,
        CONTACT_GROUPS => key == "local",
        _ => false,
    }
}

/// The settings files of an app, in the order 0.20.4 registers them (`TalkSettingsFiles.register`).
pub fn files(texting: bool) -> Vec<&'static str> {
    let mut f = vec![MAIN, CALL_EXTRAS, BACKUP, CONTACT_GROUPS];
    if texting {
        f.push(MESSAGE_EXTRAS);
    }
    f
}

/// Whether a value is allowed for a key with a rule of its own (`PlentySettingsRules.appTextRules`):
/// `talk_start_tab` is empty or a tab's name.
pub fn text_ok(key: &str, value: &str) -> bool {
    match key {
        "talk_start_tab" => value.is_empty() || crate::flavour::Tab::from_name(value).is_some(),
        "talk_birthday_who" => matches!(value, "family" | "everyone"),
        "talk_block_countries" => matches!(value, "allow" | "silence" | "block"),
        "talk_widget_style" => matches!(value, "solid" | "tinted" | "glass" | "clear"),
        "talk_widget_see_through" => matches!(value, "20" | "40" | "60" | "80"),
        "talk_widget_colours" => matches!(value, "app" | "theme"),
        "talk_widget_corners" => matches!(value, "round" | "square"),
        "talk_announce_when" => matches!(value, "headphones" | "always"),
        "talk_birthday_at" => value
            .split_once(':')
            .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)))
            .is_some_and(|(h, m)| h < 24 && m < 60 && value.len() == 5),
        _ => true,
    }
}

/// The default for a key in a file, if it's one of the known settings.
pub fn default_of(file: &str, key: &str) -> Option<Value> {
    all()
        .into_iter()
        .find(|s| s.file == file && s.key == key)
        .map(|s| s.default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todays_defaults() {
        assert_eq!(
            default_of(MAIN, "group_subsequent_calls"),
            Some(json!(true))
        );
        assert_eq!(default_of(MAIN, "talk_start_tab"), Some(json!("")));
        assert_eq!(default_of(MESSAGE_EXTRAS, "copy_codes"), Some(json!(true)));
        assert_eq!(
            default_of(MESSAGE_EXTRAS, "quick_replies"),
            Some(json!("[]"))
        );
        assert_eq!(default_of(BACKUP, "daily"), Some(json!(false)));
        assert_eq!(default_of(MAIN, SCAM_CHECK), Some(json!(true)));
        assert_eq!(default_of(MAIN, SCAM_BLOCK), Some(json!(false)));
        // 0.24.0: nickname first, the first name, quick replies on; 0.24.8: the first line as the preview
        assert_eq!(default_of(MAIN, NICKNAME_FIRST), Some(json!(true)));
        assert_eq!(default_of(MAIN, NAME_SHOWN), Some(json!("first")));
        assert_eq!(default_of(MAIN, MESSAGE_PREVIEW), Some(json!("first")));
        assert_eq!(default_of(MAIN, QUICK_REPLIES_ON), Some(json!(true)));
        // on by default (Declan, 27 Dec): a report that the text arrived takes back a carrier's false "Not sent"
        assert_eq!(
            default_of(MAIN, "enable_delivery_reports"),
            Some(json!(true))
        );
        // no key twice
        let all = all();
        for (i, a) in all.iter().enumerate() {
            assert!(
                !all.iter()
                    .skip(i + 1)
                    .any(|b| b.file == a.file && b.key == a.key),
                "{} twice",
                a.key
            );
        }
    }

    #[test]
    fn what_stays_on_this_phone() {
        assert!(stays_here(MAIN, "remember_sim_0400111222"));
        assert!(stays_here(MESSAGE_EXTRAS, "muted"));
        assert!(stays_here(MAIN, "app_password_hash"));
        assert!(stays_here(MESSAGE_EXTRAS, "sounds"));
        assert!(!stays_here(MESSAGE_EXTRAS, "quick_replies"));
        assert!(stays_here(BACKUP, "tree_folder"));
        assert!(!stays_here(BACKUP, "daily"));
        assert!(stays_here(VOICEMAIL, "12"));
        assert!(!stays_here(CALL_EXTRAS, "note_12"));
        assert!(!stays_here(MAIN, "dialpad_beeps"));
    }

    #[test]
    fn start_tab_rule() {
        assert!(text_ok("talk_start_tab", ""));
        assert!(text_ok("talk_start_tab", "CONTACTS"));
        assert!(!text_ok("talk_start_tab", "HOME"));
        assert_eq!(files(false).len(), 4);
        assert_eq!(files(true).last(), Some(&MESSAGE_EXTRAS));
    }

    #[test]
    fn link_previews_never_load_by_themselves_unless_chosen() {
        assert!(!loads_by_itself(None, true));
        assert!(!loads_by_itself(Some(LINKS_TAP), true));
        assert!(!loads_by_itself(Some("odd"), true));
        assert!(loads_by_itself(Some(LINKS_CONTACTS), true));
        assert!(!loads_by_itself(Some(LINKS_CONTACTS), false));
        assert!(loads_by_itself(Some(LINKS_EVERYONE), false));
    }
}
