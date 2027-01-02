//! Settings (handover §7): the shared main page in the family order (`plenty_ui::settings::main`), with the apps'
//! own section (Tabs, Calls and dialpad, Voicemail, Messages, Contacts, Blocking, Accounts, only where the app has
//! them), and the apps' own pages. Keys are 0.20.4's, so settings files keep working.

use plenty_ui::settings::{App, Page, Row, Section};
use serde_json::{json, Value};
use talk::flavour::{Flavour, Tab};
use talk::settings::{MAIN, MESSAGE_EXTRAS};

use crate::kept::Kept;
use crate::w;

/// The apps' own pages.
pub mod ids {
    /// Tabs.
    pub const TABS: &str = "talk_tabs";
    /// Calls and dialpad.
    pub const CALLS: &str = "talk_calls_and_dialpad";
    /// Voicemail.
    pub const VOICEMAIL: &str = "talk_voicemail";
    /// Messages.
    pub const MESSAGES: &str = "talk_messages";
    /// Contacts.
    pub const CONTACTS: &str = "talk_contacts";
    /// Blocking.
    pub const BLOCKING: &str = "talk_blocking";
    /// Accounts.
    pub const ACCOUNTS: &str = "talk_accounts";
    /// Your data › Change history (0.25.4).
    pub const HISTORY: &str = "talk_change_history";
}

/// Keep changes for (0.25.4): how long the change history keeps older versions, in hours.
pub const KEEP_CHANGES: &str = "talk_keep_changes_hours";

/// Keep changes for: the person's choice, else Plenty Core's default (7 days).
pub fn keep_hours(k: &Kept) -> i64 {
    let choices = plenty_ui::history::keep_choices();
    k.get(MAIN, KEEP_CHANGES)
        .and_then(|v| v.as_i64())
        .filter(|h| choices.iter().any(|c| c.1 == *h))
        .unwrap_or(plenty_model::limits::HISTORY_DEFAULT_HOURS)
}

/// The rows of Change history's bulk deletes, one each, the newest first (the page lists at most this many).
pub const HISTORY_ROWS: [&str; 12] = [
    "talk_history_0",
    "talk_history_1",
    "talk_history_2",
    "talk_history_3",
    "talk_history_4",
    "talk_history_5",
    "talk_history_6",
    "talk_history_7",
    "talk_history_8",
    "talk_history_9",
    "talk_history_10",
    "talk_history_11",
];

/// Which bulk delete a Change history row is (its place in [`crate::bin::batches`]), or None for any other row.
pub fn history_row(id: &str) -> Option<usize> {
    HISTORY_ROWS.iter().position(|r| *r == id)
}

/// Puts Change history into Your data, before On this phone (0.25.4); other pages are left as they are.
pub fn add_change_history(page: &mut Page) {
    if page.id != plenty_ui::settings::ids::YOUR_DATA {
        return;
    }
    let row = Row::Page {
        title: w("plenty_core_history_title"),
        icon: "history",
        page: ids::HISTORY.into(),
        summary: None,
    };
    let at = page.sections.len().saturating_sub(1);
    let section = Section {
        label: None,
        rows: vec![row],
    };
    page.sections.insert(at, section);
}

/// Your data › Change history (0.25.4): the bulk deletes of the last 7 days still in the bin, each brought back by
/// a tap (more than one thing asks first), and Keep changes for. `offset` is the phone's offset from UTC (minutes).
pub fn change_history(k: &Kept, now: i64, offset: i64) -> Page {
    let batches = crate::bin::batches(k, now);
    let note = if batches.is_empty() {
        "talk_change_history_none"
    } else {
        "talk_change_history_note"
    };
    let mut rows = vec![Row::Note { text: w(note) }];
    for (b, id) in batches.iter().zip(HISTORY_ROWS) {
        let when = plenty_ui::bin::line(b.at, now, offset, "d MMMM yyyy", false);
        let action = Row::Action {
            title: crate::bin::batch_title(b),
            info: None,
            id,
            value: None,
            danger: false,
            icon: Some("undo"),
        };
        rows.push(action.lined(&when));
    }
    let hours = keep_hours(k);
    let options = plenty_ui::history::keep_choices()
        .into_iter()
        .map(|(words, h, _)| (plenty_ui::settings::Value::Int(h), words))
        .collect();
    let keep = Row::Choice {
        title: w("plenty_core_history_keep_title"),
        info: Some(
            plenty_ui::history::kept_for(hours)
                .trim_end_matches('.')
                .to_string(),
        ),
        key: KEEP_CHANGES,
        options,
        chosen: plenty_ui::settings::Value::Int(hours),
    };
    Page {
        id: ids::HISTORY.into(),
        title: w("plenty_core_history_title"),
        description: String::new(),
        sections: vec![
            Section { label: None, rows },
            Section {
                label: None,
                rows: vec![keep],
            },
        ],
    }
}

fn page_row(title: &str, icon: &'static str, id: &str) -> Row {
    Row::Page {
        title: w(title),
        icon,
        page: id.into(),
        summary: None,
    }
}

/// What the shared main page needs to know about this app.
pub fn app(f: Flavour) -> App {
    let mut rows = Vec::new();
    if f != Flavour::Contacts {
        rows.push(page_row("talk_tabs", "home", ids::TABS));
    }
    if f.calls() {
        rows.push(page_row("talk_calls_and_dialpad", "call", ids::CALLS));
        rows.push(page_row("talk_voicemail", "voicemail", ids::VOICEMAIL));
    }
    if f.texting() {
        // "Texts", never "Messages": the Messages app's own screen and Talk's tab are called that, and Back from
        // Quick replies, through a page of the same name, looked like going round (Screens' Back rule, 27 Dec)
        rows.push(page_row("talk_texts_page", "message", ids::MESSAGES));
    }
    // "Contact list", never "Contacts", for the same reason as "Texts"
    rows.push(page_row("talk_contact_list_page", "person", ids::CONTACTS));
    rows.push(page_row("talk_blocking", "block", ids::BLOCKING));
    rows.push(page_row("talk_accounts", "people", ids::ACCOUNTS));
    // Send my settings (C14, 0.25.6): this app's settings to a file, and taken from one
    rows.push(Row::Action {
        title: w("talk_send_settings"),
        info: None,
        id: "send_settings",
        value: None,
        danger: false,
        icon: None,
    });
    rows.push(Row::Action {
        title: w("talk_take_settings"),
        info: None,
        id: "take_settings",
        value: None,
        danger: false,
        icon: None,
    });
    App {
        name: f.short_name().into(),
        description: w(match f {
            Flavour::Talk => "talk_settings_line_talk",
            Flavour::Phone => "talk_settings_line_phone",
            Flavour::Messages => "talk_settings_line_messages",
            Flavour::Contacts => "talk_settings_line_contacts",
        }),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![Section {
            label: Some(f.short_name().into()),
            rows,
        }],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: None,
        version: crate::VERSION.into(),
        home_assistant: false,
        // Widgets, tiles and shortcuts (C6, 0.25.6)
        widgets: vec![plenty_ui::reach::row(f.short_name())],
        bottom_bar: f != Flavour::Contacts,
        export: Default::default(),
    }
}

/// The main page.
pub fn main(f: Flavour) -> Page {
    plenty_ui::settings::main(&app(f))
}

/// Which file a switch's key lives in.
pub fn file_of(key: &str) -> &'static str {
    match key {
        "copy_codes" | "delete_codes" | "mms_carrier_max" => MESSAGE_EXTRAS,
        _ => MAIN,
    }
}

fn toggle(k: &Kept, title: &str, key: &'static str) -> Row {
    Row::Toggle {
        title: w(title),
        info: None,
        key,
        on: k.on_in(file_of(key), key),
        summary: None,
    }
}

fn toggle_info(k: &Kept, title: &str, key: &'static str, info: &str) -> Row {
    Row::Toggle {
        title: w(title),
        info: Some(w(info)),
        key,
        on: k.on_in(file_of(key), key),
        summary: None,
    }
}

fn hidden_tabs(k: &Kept) -> Vec<Tab> {
    k.get(MAIN, "talk_hidden_tabs")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_str().and_then(Tab::from_name))
        .collect()
}

fn tab_key(t: Tab) -> &'static str {
    match t {
        Tab::Calls => "talk_tab_calls",
        Tab::Messages => "talk_tab_messages",
        Tab::Contacts => "talk_tab_contacts",
    }
}

fn section(label: Option<&str>, rows: Vec<Row>) -> Section {
    Section {
        label: label.map(w),
        rows,
    }
}

/// One of the apps' own pages, or `None` when the app hasn't it.
pub fn page(f: Flavour, k: &Kept, id: &str) -> Option<Page> {
    let (title, line, sections) = match id {
        ids::TABS if f != Flavour::Contacts => {
            let hidden = hidden_tabs(k);
            let rows = f
                .tabs()
                .iter()
                .map(|t| Row::Toggle {
                    title: w(match t {
                        Tab::Calls => "talk_show_calls_tab",
                        Tab::Messages => "talk_show_messages_tab",
                        Tab::Contacts => "talk_show_contacts_tab",
                    }),
                    info: None,
                    key: tab_key(*t),
                    on: !hidden.contains(t),
                    summary: None,
                })
                .chain([Row::Note {
                    text: w("talk_tabs_note"),
                }])
                .collect();
            // 0.20.4's tab to open on: the last one used, or one of the app's
            let mut options = vec![(
                plenty_ui::settings::Value::Text(String::new()),
                w("talk_open_on_last"),
            )];
            options.extend(f.tabs().iter().map(|t| {
                (
                    plenty_ui::settings::Value::Text(t.name().to_string()),
                    w(match t {
                        Tab::Calls => "talk_calls",
                        Tab::Messages => "talk_messages",
                        Tab::Contacts => "talk_contacts",
                    }),
                )
            }));
            let open_on = Row::Choice {
                title: w("talk_open_on"),
                info: None,
                key: "talk_start_tab",
                options,
                chosen: plenty_ui::settings::Value::Text(k.text("talk_start_tab")),
            };
            (
                "talk_tabs",
                "talk_tabs_line",
                vec![section(None, rows), section(None, vec![open_on])],
            )
        }
        ids::CALLS if f.calls() => (
            "talk_calls_and_dialpad",
            "talk_calls_and_dialpad_line",
            vec![
                section(
                    Some("talk_calls"),
                    vec![
                        toggle(k, "talk_show_needs_you", "talk_show_needs_you"),
                        toggle(k, "talk_group_calls", "group_subsequent_calls"),
                        toggle(k, "talk_ask_before_calling", "show_call_confirmation"),
                        Row::Toggle {
                            title: w("talk_screen_off_at_ear"),
                            info: None,
                            key: "talk_screen_off_at_ear",
                            on: !k.on("disable_proximity_sensor"),
                            summary: None,
                        },
                        toggle(k, "talk_tap_to_answer", "disable_swipe_to_answer"),
                        toggle(k, "talk_full_screen_calls", "always_show_fullscreen"),
                    ],
                ),
                // Announce who's calling (T14), flip to silence and pocket mode (T15): 0.25.7, all off
                crate::ringing::announce_section(k),
                crate::ringing::moves_section(k),
                // 0.20.4's call history: delete some, or all of it
                section(
                    Some("talk_call_history"),
                    vec![
                        open_row("talk_delete_some_calls", "select_calls"),
                        Row::Action {
                            title: w("talk_clear_calls"),
                            info: None,
                            id: "clear_calls",
                            value: None,
                            danger: true,
                            icon: None,
                        },
                    ],
                ),
                // T26 (0.25.6): counted on this phone only, on to start
                // "Who's calling?" text (T20, 0.25.6, off): only where the app texts too
                section(Some("talk_unknown_numbers"), {
                    let mut rows = Vec::new();
                    if f.texting() {
                        rows.push(toggle_info(
                            k,
                            "talk_whos_calling",
                            crate::whos_calling::ON,
                            "talk_whos_calling_info",
                        ));
                        if k.on(crate::whos_calling::ON) {
                            rows.push(Row::Note {
                                text: crate::fill(
                                    "talk_whos_calling_note",
                                    &[&crate::whos_calling::words()],
                                ),
                            });
                        }
                    }
                    rows
                }),
                // Saved phone menus (T13, 0.25.6, off)
                section(Some("talk_phone_menus_section"), {
                    let mut rows = vec![toggle_info(
                        k,
                        "talk_phone_menus",
                        crate::phone_menus::ON,
                        "talk_phone_menus_info",
                    )];
                    if k.on(crate::phone_menus::ON) {
                        rows.push(open_row("talk_phone_menus_title", crate::phone_menus::KIND));
                    }
                    rows
                }),
                // Call back later (T9, 0.25.6): "Later" on missed-call notices
                section(
                    Some("talk_later_section"),
                    vec![toggle_info(
                        k,
                        "talk_later_switch",
                        crate::call_later::SHOWN,
                        "talk_later_switch_info",
                    )],
                ),
                section(Some("talk_statistics"), {
                    let mut rows = vec![toggle_info(
                        k,
                        "talk_statistics_switch",
                        crate::stats::SHOWN,
                        "talk_statistics_info",
                    )];
                    if k.on(crate::stats::SHOWN) {
                        rows.push(open_row("talk_statistics_open", "statistics"));
                    }
                    rows
                }),
                section(
                    Some("talk_dialpad"),
                    vec![
                        open_row("talk_speed_dial", "speed_dial"),
                        toggle(k, "talk_open_dialpad_at_start", "open_dial_pad_at_launch"),
                        toggle(k, "talk_hide_dialpad_numbers", "hide_dialpad_numbers"),
                        toggle(k, "talk_dialpad_vibrate", "dialpad_vibration"),
                        toggle(k, "talk_dialpad_tones", "dialpad_beeps"),
                    ],
                ),
            ],
        ),
        ids::MESSAGES if f.texting() => (
            "talk_texts_page",
            "talk_messages_line",
            vec![
                section(
                    None,
                    vec![
                        toggle(k, "talk_show_character_count", "show_character_counter"),
                        toggle(k, "talk_simple_characters", "use_simple_characters"),
                        toggle(k, "talk_enter_sends", "send_on_enter"),
                        toggle(k, "talk_delivery_reports", "enable_delivery_reports"),
                        toggle(k, "talk_long_as_mms", "send_long_message_mms"),
                        toggle(k, "talk_group_as_mms", "send_group_message_mms"),
                        toggle(k, "talk_carrier_max", "mms_carrier_max"),
                    ],
                ),
                // TD-02: what the messages list shows of each conversation's last text
                section(None, {
                    let mut rows = vec![preview_row(k), sort_row(k), lock_screen_row(k)];
                    if LINK_PREVIEWS_SHOWN {
                        rows.push(link_previews_row(k));
                    }
                    rows
                }),
                section(
                    None,
                    vec![
                        toggle(k, "talk_copy_codes", "copy_codes"),
                        toggle(k, "talk_tidy_codes", "delete_codes"),
                    ],
                ),
                section(
                    None,
                    vec![
                        toggle(k, "talk_quick_replies_on", talk::settings::QUICK_REPLIES_ON),
                        open_row("talk_quick_replies", "quick_replies"),
                        // shortcuts while typing (0.25.8)
                        toggle(k, "talk_shortcut_at_title", crate::shortcuts::AT_ON),
                        toggle(k, "talk_shortcut_emoji_title", crate::shortcuts::EMOJI_ON),
                        toggle(
                            k,
                            "talk_shortcut_snippets_title",
                            crate::shortcuts::SNIPPETS_ON,
                        ),
                        open_row("talk_snippets", crate::lists::kind::SNIPPETS),
                        open_row("talk_archived", "archived"),
                        open_row("talk_scheduled", crate::lists::kind::SCHEDULED_ALL),
                        open_row("talk_group_names", crate::lists::kind::GROUP_NAMES),
                        toggle(k, "talk_keep_archived", "keep_conversations_archived"),
                        toggle(k, "talk_use_bin", "use_recycle_bin"),
                    ],
                ),
            ],
        ),
        ids::CONTACTS => (
            "talk_contact_list_page",
            "talk_contacts_line",
            vec![
                section(
                    None,
                    vec![Row::Choice {
                        title: w("talk_contact_tap"),
                        info: None,
                        key: "on_contact_click",
                        options: vec![
                            (
                                plenty_ui::settings::Value::Int(
                                    talk::settings::ON_CLICK_VIEW_CONTACT,
                                ),
                                w("talk_contact_tap_open"),
                            ),
                            (
                                plenty_ui::settings::Value::Int(
                                    talk::settings::ON_CLICK_CALL_CONTACT,
                                ),
                                w("talk_contact_tap_call"),
                            ),
                            (
                                plenty_ui::settings::Value::Int(
                                    talk::settings::ON_CLICK_EDIT_CONTACT,
                                ),
                                w("talk_contact_tap_edit"),
                            ),
                        ],
                        chosen: plenty_ui::settings::Value::Int(contact_tap(k)),
                    }],
                ),
                // DA-02: how names show in lists
                section(
                    Some("talk_names_in_lists"),
                    vec![
                        toggle(k, "talk_nickname_first", talk::settings::NICKNAME_FIRST),
                        name_row(k),
                    ],
                ),
                // where Plenty Connect's contacts are kept (0.25.8): in Talk, encrypted; the phone's list too only
                // when this is on
                section(
                    None,
                    vec![Row::Toggle {
                        title: w("talk_also_phone_list"),
                        info: None,
                        key: crate::storage::ALSO_PHONE_LIST,
                        on: k.on(crate::storage::ALSO_PHONE_LIST),
                        summary: Some(w("talk_also_phone_list_line")),
                    }],
                ),
                section(
                    None,
                    // the last move between this phone and Plenty Connect, for 7 days (0.25.8)
                    crate::storage::has_move(k)
                        .then(|| open_row("talk_undo_move", "undo_move"))
                        .into_iter()
                        .chain([
                            open_row("talk_import_contacts", "import_contacts"),
                            // Scan a business card or sign (T18, 0.25.6): its models download once, asked first
                            open_row("talk_scan_card", "scan_card"),
                            toggle_info(
                                k,
                                "talk_scan_wifi_only",
                                crate::card_scan::WIFI_ONLY,
                                "talk_scan_wifi_only_info",
                            ),
                            toggle(k, "talk_merge_duplicates", "merge_duplicate_contacts"),
                            toggle_info(
                                k,
                                "talk_my_card",
                                crate::my_card::SHOWN,
                                "talk_my_card_info",
                            ),
                            // "Show private contacts" went in 0.25.8: Plenty Connect's contacts live in Talk's
                            // store, so they're always shown
                            toggle(k, "talk_start_with_surname", "start_name_with_surname"),
                            toggle(k, "talk_format_numbers", "format_phone_numbers"),
                        ])
                        .collect(),
                ),
                section(
                    None,
                    vec![
                        toggle(
                            k,
                            "talk_only_with_numbers",
                            "show_only_contacts_with_numbers",
                        ),
                        toggle(k, "talk_show_photos", "show_contact_thumbnails"),
                        toggle(k, "talk_show_numbers", "show_phone_numbers"),
                    ],
                ),
                // Sharing my card (X7, 0.25.6): only once the server keeps My cards; household on, name always,
                // every other field off until switched on
                section(Some("talk_my_card_sharing"), {
                    let mut rows = Vec::new();
                    if k.on(crate::my_card::SHOWN)
                        && crate::my_card::server_said(k, crate::my_card::SERVER_CARDS)
                    {
                        rows.push(toggle_info(
                            k,
                            "talk_my_card_household",
                            crate::my_card::HOUSEHOLD,
                            "talk_my_card_household_info",
                        ));
                        if k.on(crate::my_card::HOUSEHOLD) {
                            rows.push(toggle(k, "talk_my_card_photo", crate::my_card::SHOW_PHOTO));
                            for (_, key, title) in crate::my_card::FIELDS {
                                rows.push(toggle(k, title, key));
                            }
                            rows.push(Row::Note {
                                text: w("talk_my_card_sharing_note"),
                            });
                        }
                    }
                    rows
                }),
                // Birthdays that help (X12, 0.25.6)
                section(Some("talk_bday_section"), {
                    use crate::birthdays as b;
                    let mut rows = vec![toggle_info(k, "talk_bday_on", b::ON, "talk_bday_on_info")];
                    if k.on(b::ON) {
                        rows.push(toggle_info(
                            k,
                            "talk_bday_week",
                            b::WEEK,
                            "talk_bday_week_info",
                        ));
                        rows.push(toggle_info(
                            k,
                            "talk_bday_day",
                            b::DAY,
                            "talk_bday_day_info",
                        ));
                        let times = ["07:00", "08:00", "09:00", "10:00", "12:00", "18:00"];
                        rows.push(Row::Choice {
                            title: w("talk_bday_at"),
                            info: None,
                            key: b::AT,
                            options: times
                                .iter()
                                .map(|t| {
                                    let (h, m) = t.split_once(':').unwrap_or(("9", "00"));
                                    let h: u32 = h.parse().unwrap_or(9);
                                    let label = format!(
                                        "{}:{m} {}",
                                        if h % 12 == 0 { 12 } else { h % 12 },
                                        if h < 12 { "am" } else { "pm" }
                                    );
                                    (plenty_ui::settings::Value::Text((*t).to_string()), label)
                                })
                                .collect(),
                            chosen: plenty_ui::settings::Value::Text(format!(
                                "{:02}:{:02}",
                                b::at_time(k).0,
                                b::at_time(k).1
                            )),
                        });
                        rows.push(Row::Choice {
                            title: w("talk_bday_who"),
                            info: None,
                            key: b::WHO,
                            options: vec![
                                (
                                    plenty_ui::settings::Value::Text("family".into()),
                                    w("talk_bday_who_family"),
                                ),
                                (
                                    plenty_ui::settings::Value::Text("everyone".into()),
                                    w("talk_bday_who_everyone"),
                                ),
                            ],
                            chosen: plenty_ui::settings::Value::Text(
                                if k.text(b::WHO) == "everyone" {
                                    "everyone"
                                } else {
                                    "family"
                                }
                                .into(),
                            ),
                        });
                    }
                    // Gift ideas on the card (T25, on)
                    rows.push(toggle_info(
                        k,
                        "talk_gift_ideas",
                        crate::gifts::ON,
                        "talk_gift_ideas_info",
                    ));
                    rows
                }),
                // 0.20.4's People: Emergency contacts, Birthdays in Plenty Calendar, Find duplicates
                section(
                    Some("talk_people"),
                    vec![
                        open_row("talk_emergency_contacts", "emergency_contacts"),
                        open_row("talk_checkin_people", "checkin_people"),
                        Row::Action {
                            title: w("talk_birthdays"),
                            info: Some(w("talk_birthdays_info")),
                            id: "birthdays",
                            value: None,
                            danger: false,
                            icon: None,
                        },
                        open_row("talk_find_duplicates", "find_duplicates"),
                        // Contact cleanup suggestions (T16, 0.25.6)
                        open_row("talk_tidy_up", crate::tidy::KIND),
                        toggle_info(
                            k,
                            "talk_tidy_suggest",
                            crate::tidy::SUGGEST,
                            "talk_tidy_suggest_info",
                        ),
                    ],
                ),
            ],
        ),
        ids::BLOCKING => {
            let mut rows = vec![
                open_row("talk_blocked_numbers", "blocked_numbers"),
                open_row("talk_blocked_import", "import_blocked"),
            ];
            if f.texting() {
                rows.push(open_row("talk_blocked_words", "blocked_words"));
            }
            // Block by prefix and country (T28, 0.25.6)
            rows.push(open_row("talk_block_rules", "block_rules"));
            rows.extend([
                toggle(k, "talk_block_unknown", "block_unknown_numbers"),
                toggle(k, "talk_block_hidden", "block_hidden_numbers"),
            ]);
            if f.calls() {
                rows.push(toggle(k, "talk_silence_unknown", "plenty_silence_unknown"));
            }
            if f.calls() || f.texting() {
                rows.push(toggle_info(
                    k,
                    "talk_scam_check",
                    talk::settings::SCAM_CHECK,
                    "talk_scam_check_info",
                ));
                rows.push(toggle_info(
                    k,
                    "talk_scam_block",
                    talk::settings::SCAM_BLOCK,
                    "talk_scam_block_info",
                ));
            }
            (
                "talk_blocking",
                "talk_blocking_line",
                vec![section(None, rows)],
            )
        }
        // the messages (played, turned into words), calling it, and where its words come from; the rows' names
        // aren't the page's own, so it reads as a page and not a loop (the screens walk stopped here)
        ids::VOICEMAIL if f.calls() => (
            "talk_voicemail",
            "talk_voicemail_line",
            vec![section(
                None,
                vec![
                    open_row("talk_voicemail_messages", "open_voicemail"),
                    open_row("talk_call_voicemail", "call_voicemail"),
                    Row::Note {
                        text: w("talk_voicemail_note"),
                    },
                ],
            )],
        ),
        plenty_ui::settings::ids::PRIVACY => return Some(privacy(k)),
        plenty_ui::settings::ids::NOTIFICATIONS => return Some(notifications(f)),
        _ => return None,
    };
    Some(Page {
        id: id.into(),
        title: w(title),
        description: w(line),
        // a section with nothing in it yet is left out: Sharing my card before the server keeps My cards, Unknown
        // numbers in an app that doesn't text
        sections: {
            let optional = [w("talk_my_card_sharing"), w("talk_unknown_numbers")];
            sections
                .into_iter()
                .filter(|s| {
                    !(s.rows.is_empty() && s.label.as_ref().is_some_and(|l| optional.contains(l)))
                })
                .collect()
        },
    })
}

/// What tapping a contact does (0.20.4's `on_contact_click`): open their page, call them, or edit them.
pub fn contact_tap(k: &Kept) -> i64 {
    k.get(MAIN, "on_contact_click")
        .and_then(|v| v.as_i64())
        .unwrap_or(talk::settings::ON_CLICK_VIEW_CONTACT)
}

/// Conversations pinned to the top of Messages (0.20.4's `pinned_conversations`, thread ids).
pub fn pinned_conversations(k: &Kept) -> Vec<i64> {
    k.get(MAIN, "pinned_conversations")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|x| {
            x.as_i64()
                .or_else(|| x.as_str().and_then(|t| t.parse().ok()))
        })
        .collect()
}

/// Pins a conversation to the top, or takes it off (kept as 0.20.4 kept them, ids as words).
pub fn pin_conversation(k: &mut Kept, thread: i64, on: bool) {
    let mut list = pinned_conversations(k);
    list.retain(|t| *t != thread);
    if on {
        list.push(thread);
    }
    let words: Vec<String> = list.iter().map(i64::to_string).collect();
    k.set(MAIN, "pinned_conversations", json!(words));
}

/// An account contacts are kept in (as 0.20.4's Accounts showed them).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Account {
    /// Its name ("jess@example.com"; "" for this phone).
    pub name: String,
    /// Its type (`com.google`, DAVx⁵'s `bitfire.at.davdroid`; "" for this phone; private contacts' own).
    pub kind: String,
    /// How many contacts are in it.
    pub count: usize,
}

impl Account {
    /// How it's kept in the settings: the type, a new line, the name ("" and "" for this phone).
    pub fn key(&self) -> String {
        format!("{}\n{}", self.kind, self.name)
    }
    /// What it's called on screen ("Google · jess@example.com", "This phone", "Private contacts").
    pub fn title(&self) -> String {
        let kind = match self.kind.as_str() {
            "" => return w("talk_this_phone"),
            talk::takeover::PRIVATE_SOURCE => return w("talk_private_contacts"),
            "com.google" => "Google".to_string(),
            // the SIM card's contacts (Android's, Samsung's and others' SIM accounts)
            k if k.ends_with(".sim") || k.contains(".sim.") || k.ends_with("_sim") => {
                return w("talk_sim_card")
            }
            // DAVx⁵'s accounts and its address books (`bitfire.at.davdroid.address_book`)
            k if k.starts_with("bitfire.at.davdroid") || k.starts_with("at.bitfire.davdroid") => {
                "DAVx⁵".to_string()
            }
            "org.thoughtcrime.securesms" => "Signal".to_string(),
            "com.whatsapp" | "com.whatsapp.w4b" => "WhatsApp".to_string(),
            "org.telegram.messenger" => "Telegram".to_string(),
            "com.samsung.android.coreapps" | "com.osp.app.signin" => "Samsung".to_string(),
            "com.android.exchange" | "com.google.android.gm.exchange" => "Exchange".to_string(),
            other => other.rsplit('.').next().unwrap_or(other).to_string(),
        };
        if self.name.is_empty() || self.name == kind {
            kind
        } else {
            format!("{kind} · {}", self.name)
        }
    }
    /// Whether contacts can be added to it here (not private contacts, which have their own place).
    pub fn takes_new(&self) -> bool {
        self.kind != talk::takeover::PRIVATE_SOURCE
    }
}

/// The accounts the contacts are in, the biggest first (this phone's own always among them).
pub fn accounts_of(contacts: &[crate::rows::PhoneContact]) -> Vec<Account> {
    let mut list: Vec<Account> = vec![Account::default()];
    for c in contacts {
        let (name, kind) = (c.contact.source.clone(), c.account_type.clone());
        let (name, kind) = if kind.is_empty() && name != talk::takeover::PRIVATE_SOURCE {
            (String::new(), String::new())
        } else if name == talk::takeover::PRIVATE_SOURCE {
            (String::new(), talk::takeover::PRIVATE_SOURCE.to_string())
        } else {
            (name, kind)
        };
        match list.iter_mut().find(|a| a.name == name && a.kind == kind) {
            Some(a) => a.count += 1,
            None => list.push(Account {
                name,
                kind,
                count: 1,
            }),
        }
    }
    list.sort_by(|a, b| b.count.cmp(&a.count).then(a.title().cmp(&b.title())));
    list
}

/// Accounts whose contacts aren't shown (their keys).
pub const HIDDEN_ACCOUNTS: &str = "talk_hidden_accounts";
/// Where new contacts go (an account's key; "\n" for this phone).
pub const NEW_CONTACTS_TO: &str = "talk_new_contacts_to";

/// The hidden accounts' keys.
pub fn hidden_accounts(k: &Kept) -> Vec<String> {
    k.get(MAIN, HIDDEN_ACCOUNTS)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Whether a contact's account is shown in Contacts (0.20.4's accounts to show).
pub fn account_shown(hidden: &[String], c: &crate::rows::PhoneContact) -> bool {
    if hidden.is_empty() {
        return true;
    }
    let one = accounts_of(std::slice::from_ref(c));
    let key = one
        .iter()
        .find(|a| a.count > 0)
        .map(Account::key)
        .unwrap_or_default();
    !hidden.contains(&key)
}

/// Shows or hides an account's contacts.
pub fn toggle_account(k: &mut Kept, a: &Account) {
    let mut hidden = hidden_accounts(k);
    let key = a.key();
    if hidden.contains(&key) {
        hidden.retain(|x| *x != key);
    } else {
        hidden.push(key);
    }
    k.set(MAIN, HIDDEN_ACCOUNTS, json!(hidden));
}

/// Where new contacts go: the account chosen (when it's still here), else the one most contacts are in (the phone's
/// own place on a phone with no accounts). `(name, type)`; both "" for this phone.
pub fn new_contacts_to(k: &Kept, accounts: &[Account]) -> (String, String) {
    let chosen = k
        .get(MAIN, NEW_CONTACTS_TO)
        .and_then(|v| v.as_str().map(str::to_string));
    let pick = chosen
        .and_then(|key| accounts.iter().find(|a| a.key() == key && a.takes_new()))
        .or_else(|| accounts.iter().find(|a| a.takes_new()));
    pick.map(|a| (a.name.clone(), a.kind.clone()))
        .unwrap_or_default()
}

/// Settings › Accounts: which accounts' contacts are shown (a tap shows or hides one; rows in `accounts`' order),
/// and where new contacts go.
pub fn accounts(k: &Kept, accounts: &[Account]) -> Page {
    let hidden = hidden_accounts(k);
    let shown_rows = accounts
        .iter()
        .map(|a| Row::Action {
            title: a.title(),
            info: None,
            id: "account_shown",
            value: Some(if hidden.contains(&a.key()) {
                w("talk_account_hidden")
            } else {
                crate::fill("talk_account_count", &[&a.count.to_string()])
            }),
            danger: false,
            icon: None,
        })
        .collect();
    let (name, kind) = new_contacts_to(k, accounts);
    let chosen = format!("{kind}\n{name}");
    let options = accounts
        .iter()
        .filter(|a| a.takes_new())
        .map(|a| (plenty_ui::settings::Value::Text(a.key()), a.title()))
        .collect();
    Page {
        id: ids::ACCOUNTS.into(),
        title: w("talk_accounts"),
        description: w("talk_accounts_line"),
        sections: vec![
            section(Some("talk_accounts_shown"), shown_rows),
            section(
                None,
                vec![Row::Choice {
                    title: w("talk_new_contacts_to"),
                    info: Some(w("talk_new_contacts_to_info")),
                    key: NEW_CONTACTS_TO,
                    options,
                    chosen: plenty_ui::settings::Value::Text(chosen),
                }],
            ),
        ],
    }
}

/// App lock as kept (0.20.4's keys in `Prefs`, this phone's own).
pub fn lock(k: &Kept) -> plenty_ui::lock::Lock {
    plenty_ui::lock::Lock::from_prefs(&k.files.get(MAIN).cloned().unwrap_or_default())
}

/// Keeps App lock.
pub fn keep_lock(k: &mut Kept, lock: &plenty_ui::lock::Lock) {
    let f = k.files.entry(MAIN.into()).or_default();
    for (key, v) in lock.to_prefs() {
        f.insert(key, v);
    }
}

/// Lock the data on this phone (Plenty Core 0.35.0, C4; 0.25.3): the person's own choice, when they made one.
pub fn data_lock_chosen(k: &Kept) -> Option<bool> {
    k.get(MAIN, plenty_ui::data_lock::KEY)
        .and_then(|v| v.as_bool())
}

/// Whether the data is locked on this phone: their choice, else on when joined to Plenty Connect.
pub fn data_lock_on(k: &Kept, joined: bool) -> bool {
    plenty_ui::data_lock::is_on(data_lock_chosen(k), joined)
}

/// Puts Lock the data on this phone into Privacy and security (straight after Hide from screenshots); other pages
/// are left as they are.
pub fn add_data_lock(page: &mut Page, f: Flavour, k: &Kept, joined: bool) {
    if page.id != plenty_ui::settings::ids::PRIVACY {
        return;
    }
    let on = data_lock_on(k, joined);
    let chosen = data_lock_chosen(k).is_some();
    let row = plenty_ui::data_lock::row(f.short_name(), on, joined, chosen);
    plenty_ui::data_lock::add_to_privacy(page, row);
}

/// Simple mode's less-used extras (Plenty Core 0.35.0, C3; 0.25.3): a conversation's Scheduled texts and Name this
/// group, both kept in Settings › Texts while Simple mode is on. Phone and Contacts, without texts, move nothing.
pub fn simple_moves(f: Flavour) -> Vec<String> {
    if f.texting() {
        vec![w("talk_scheduled"), w("talk_name_group")]
    } else {
        Vec::new()
    }
}

/// Accessibility's What moves to Settings (Plenty Core 0.35.0, C3): Core shows the names on the right, and at large
/// text on a small phone "Scheduled texts, Name this group" pushed the row past the page's margin (0.25.3). Here the
/// right says how many, as Core's "Nothing in this app" does, and its ⓘ names them. Other pages are left as they are.
pub fn shorten_simple_moves(page: &mut Page, f: Flavour) {
    let moves = simple_moves(f);
    if moves.is_empty() || page.id != plenty_ui::settings::ids::ACCESSIBILITY {
        return;
    }
    let title = w("plenty_core_simple_moves");
    for section in &mut page.sections {
        for row in &mut section.rows {
            if let Row::Fixed {
                title: t,
                info,
                value,
            } = row
            {
                if *t == title {
                    *value = crate::fill("talk_simple_moves_count", &[&moves.len().to_string()]);
                    *info = Some(crate::fill("talk_simple_moves_info", &[&moves.join(", ")]));
                }
            }
        }
    }
}

/// Whether Simple mode is on (its less-used extras are then only in Settings).
pub fn simple(k: &Kept) -> bool {
    shared(k).choices.simple_mode
}

/// The person's shared settings (look, accessibility, language and region), from 0.20.4's own `Prefs` keys.
pub fn shared(k: &Kept) -> plenty_ui::shared::Shared {
    plenty_ui::shared::Shared::from_prefs(&k.files.get(MAIN).cloned().unwrap_or_default())
}

/// A shared setting changed (Make it yours, Accessibility, Language and region, Format), kept under its own key in
/// `Prefs` as 0.20.4 kept it; nothing else is written. False when it isn't a shared one.
pub fn set_shared(k: &mut Kept, key: &str, v: &plenty_ui::settings::Value) -> bool {
    let mut s = shared(k);
    if !s.set(key, v) {
        return false;
    }
    // Make it yours' Back to the app's own colours (Plenty Core answers it as a setting of its own, kept nowhere)
    if key == plenty_ui::shared::RESET_COLOURS {
        reset_colours(k);
        return true;
    }
    let f = k.files.entry(MAIN.to_string()).or_default();
    match s.to_prefs().remove(key) {
        Some(x) => {
            f.insert(key.to_string(), x);
        }
        None => {
            f.remove(key);
        }
    }
    true
}

/// At joining (Plenty Core 0.35.0, the privacy pages): the household's defaults (time and date format, units,
/// currency, theme) onto the shared settings still at Use device default, kept as `set_shared` keeps each; the
/// person's own choices stay. Gives the keys changed.
pub fn at_join(k: &mut Kept, hello: &serde_json::Value) -> Vec<&'static str> {
    let mut s = shared(k);
    let changed = plenty_ui::household::at_join(&mut s, hello);
    let mut prefs = s.to_prefs();
    let f = k.files.entry(MAIN.to_string()).or_default();
    for key in &changed {
        match prefs.remove(*key) {
            Some(x) => {
                f.insert((*key).to_string(), x);
            }
            None => {
                f.remove(*key);
            }
        }
    }
    changed
}

/// Your data › Reset all settings: the shared settings (Make it yours, Accessibility, Language and region, Format)
/// back as they started; everything else (the app's own settings, App lock, its data) stays.
pub fn reset_shared(k: &mut Kept) {
    let keys: Vec<String> = plenty_ui::shared::Shared::default()
        .to_prefs()
        .keys()
        .cloned()
        .collect();
    if let Some(f) = k.files.get_mut(MAIN) {
        for key in keys {
            f.remove(&key);
        }
        f.remove("plenty_bar_color");
        f.remove("plenty_accent_color");
    }
}

/// Make it yours' Back to the app's own colours: the chosen app colour and accent forgotten.
pub fn reset_colours(k: &mut Kept) {
    if let Some(f) = k.files.get_mut(MAIN) {
        f.remove("plenty_bar_color");
        f.remove("plenty_accent_color");
    }
}

/// What the projects the apps are built with are, for About.
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "whisper.cpp (MIT), with FUTO's voice models",
        "ocrs and rten (MIT or Apache-2.0)",
        crate::card_scan::CREDIT,
        "serde and serde_json (MIT or Apache-2.0)",
        "rusqlite and SQLite (MIT, public domain)",
        "Ideas from Fossify Phone, Messages and Contacts (GPL-3.0), which 0.20.4 was built on",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// What Plenty Core's shared pages need: `phone_country` the phone's region ("AU"), `today` the date, `joined`
/// whether the app is joined to Plenty Connect (Going online's line, Plenty Core 0.34.8).
pub fn ctx(
    f: Flavour,
    k: &Kept,
    phone_country: &str,
    phone_first_day: Option<i32>,
    today: (i32, u32, u32),
    joined: bool,
) -> plenty_ui::shared::Ctx {
    let (bar, accent) = f.colours();
    let l = lock(k);
    let online = vec![
        Row::Note {
            text: w("talk_online_connect"),
        },
        Row::Note {
            text: w("talk_online_words"),
        },
        Row::Note {
            text: w("talk_online_scan"),
        },
    ];
    plenty_ui::shared::Ctx {
        app: app(f),
        bar,
        accent,
        phone_country: phone_country.to_string(),
        phone_first_day,
        today,
        licence: "GPL-3.0-or-later".into(),
        credits: credits(),
        internet: true,
        your_data: Vec::new(),
        lock: (l.on, l.after_ms),
        online,
        joined,
        privacy: Default::default(),
    }
}

/// The shared pages Plenty Core builds (Make it yours, Accessibility, Language and region, Format, About, Transfer
/// between devices), or
/// `None` for any other.
pub fn shared_page(k: &Kept, id: &str, cx: &plenty_ui::shared::Ctx) -> Option<Page> {
    use plenty_ui::settings::ids as shared_ids;
    if !matches!(
        id,
        shared_ids::MAKE_IT_YOURS
            | shared_ids::ACCESSIBILITY
            | shared_ids::LANGUAGE
            | shared_ids::FORMAT
            | shared_ids::ABOUT
            | "move"
    ) {
        return None;
    }
    let nav = plenty_ui::shared::Nav {
        stack: vec![id.to_string()],
        ..plenty_ui::shared::Nav::default()
    };
    Some(nav.page(&shared(k), cx, &|_| None))
}

/// Hide from screenshots (on unless turned off: family answer 23).
pub fn hide_screens(k: &Kept) -> bool {
    k.files
        .get(MAIN)
        .and_then(|f| f.get(SECURE_SCREEN))
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

/// Hide from screenshots' key.
pub const SECURE_SCREEN: &str = "plenty_secure_screen";

/// The shared settings with Hide from screenshots as Talk keeps it (on unless turned off).
fn shared_with_screens(k: &Kept) -> plenty_ui::shared::Shared {
    let mut s = shared(k);
    s.hide_screens = hide_screens(k);
    s
}

/// Whether a screenshot just tried gets the screenshot notice (Plenty Core 0.34.7): screenshots are blocked, and Do
/// not show again isn't ticked.
pub fn screenshot_notice(k: &Kept) -> bool {
    plenty_ui::screenshots::show_notice(&shared_with_screens(k))
}

/// The screenshot notice's answer kept (Plenty Core 0.34.7's `screenshots::answer`): Turn screenshots on turns Hide
/// from screenshots off; Do not show again keeps the notice away. Gives Hide from screenshots as it is now. The
/// caller saves.
pub fn keep_screenshot_answer(k: &mut Kept, a: plenty_ui::screenshots::Answer) -> bool {
    let mut s = shared_with_screens(k);
    plenty_ui::screenshots::answer(&mut s, a);
    let prefs = s.to_prefs();
    let f = k.files.entry(MAIN.to_string()).or_default();
    for key in [
        SECURE_SCREEN,
        "plenty_screenshots_asked",
        plenty_ui::screenshots::NOTICE_OFF,
    ] {
        if let Some(v) = prefs.get(key) {
            f.insert(key.to_string(), v.clone());
        }
    }
    s.hide_screens
}

/// Privacy and security: App lock, Lock after, Hide from screenshots, and where the apps go online.
pub fn privacy(k: &Kept) -> Page {
    let l = lock(k);
    let online = vec![
        Row::Note {
            text: w("talk_online_connect"),
        },
        Row::Note {
            text: w("talk_online_words"),
        },
        Row::Note {
            text: w("talk_online_scan"),
        },
    ];
    plenty_ui::settings::privacy(l.on, l.after_ms, hide_screens(k), &online)
}

/// Notifications: texts' sounds for people and groups and muted conversations (Talk and Messages), the ringtone's
/// note (Talk and Phone), then Android's own settings.
pub fn notifications(f: Flavour) -> Page {
    let mut own = Vec::new();
    if f.texting() {
        own.push(section(
            Some("talk_texts"),
            vec![
                open_row("talk_sounds", "sounds"),
                open_row("talk_muted_conversations", "muted"),
            ],
        ));
    }
    if f.calls() {
        own.push(section(
            Some("talk_calls"),
            vec![Row::Note {
                text: w("talk_ringtone_note"),
            }],
        ));
    }
    // Pinned is Android's starred (Fossify reference §2): Do Not Disturb's "starred contacts" reads it
    if f.calls() || f.texting() {
        own.push(section(
            Some("talk_dnd"),
            vec![Row::Note {
                text: w(if f.calls() {
                    "talk_pinned_dnd"
                } else {
                    "talk_pinned_dnd_texts"
                }),
            }],
        ));
    }
    plenty_ui::settings::notifications(own, true)
}

/// Notifications with the row for calls over the lock screen when Android doesn't allow it (Android 14 and later
/// ask; Plenty Core 0.34.5's `telecom::full_screen_allowed`): first in the Calls section, opening Android's page.
/// The shell still opens the call screen itself for a ringing call when it's off.
pub fn with_full_screen_row(mut page: Page, f: Flavour, allowed: bool) -> Page {
    if allowed || !f.calls() {
        return page;
    }
    let calls = w("talk_calls");
    if let Some(sec) = page
        .sections
        .iter_mut()
        .find(|s| s.label.as_deref() == Some(calls.as_str()))
    {
        sec.rows.insert(
            0,
            Row::Action {
                title: w("talk_full_screen_off"),
                info: Some(w("talk_full_screen_off_line")),
                id: "full_screen",
                value: None,
                danger: false,
                icon: None,
            },
        );
    }
    page
}

/// A choice on one of the apps' pages (App lock's Lock after); false when it isn't one.
pub fn chosen(k: &mut Kept, key: &str, v: &plenty_ui::settings::Value) -> bool {
    match (key, v) {
        ("talk_start_tab", plenty_ui::settings::Value::Text(t)) => {
            k.set(MAIN, "talk_start_tab", json!(t))
        }
        ("on_contact_click", plenty_ui::settings::Value::Int(n)) => {
            k.set(MAIN, "on_contact_click", json!(n));
            true
        }
        (LOCK_SCREEN, plenty_ui::settings::Value::Text(t))
            if matches!(t.as_str(), "everything" | "words" | "nothing") =>
        {
            k.set(MAIN, LOCK_SCREEN, json!(t));
            true
        }
        (
            talk::settings::NAME_SHOWN | talk::settings::MESSAGE_PREVIEW,
            plenty_ui::settings::Value::Text(t),
        ) => {
            k.set(MAIN, key, json!(t));
            true
        }
        (crate::birthdays::AT | crate::birthdays::WHO, plenty_ui::settings::Value::Text(t)) => {
            k.set(MAIN, key, json!(t))
        }
        (crate::ringing::ANNOUNCE_WHEN, _) => crate::ringing::chosen(k, key, v),
        (
            crate::widget::STYLE
            | crate::widget::SEE_THROUGH
            | crate::widget::COLOURS
            | crate::widget::CORNERS,
            _,
        ) => crate::widget::chosen(k, key, v),
        (NEW_CONTACTS_TO, plenty_ui::settings::Value::Text(t)) => {
            k.set(MAIN, NEW_CONTACTS_TO, json!(t));
            true
        }
        (KEEP_CHANGES, plenty_ui::settings::Value::Int(h)) => {
            k.set(MAIN, KEEP_CHANGES, json!(h));
            true
        }
        (crate::texting::SORT, plenty_ui::settings::Value::Text(t))
            if matches!(t.as_str(), "unread" | "newest" | "people") =>
        {
            k.set(MAIN, crate::texting::SORT, json!(t));
            true
        }
        (talk::settings::LINK_PREVIEWS, plenty_ui::settings::Value::Text(t))
            if matches!(t.as_str(), "tap" | "contacts" | "everyone") =>
        {
            k.set(MAIN, talk::settings::LINK_PREVIEWS, json!(t));
            true
        }
        ("unlock_timeout_duration_ms", plenty_ui::settings::Value::Int(ms)) => {
            let mut l = lock(k);
            l.after_ms = (*ms).max(0);
            keep_lock(k, &l);
            true
        }
        _ => false,
    }
}

/// Where the texts' notifications' lock-screen choice is kept (`everything`, `words`, `nothing`).
pub const LOCK_SCREEN: &str = "talk_lock_screen";

/// What new texts' notifications show on a locked phone (Plenty Core 0.33.0's lock-screen words): everything, as
/// Android's own setting allows; only "New message"; or nothing.
pub fn lock_screen(k: &Kept) -> String {
    k.get(MAIN, LOCK_SCREEN)
        .and_then(|v| v.as_str().map(str::to_string))
        .filter(|v| matches!(v.as_str(), "everything" | "words" | "nothing"))
        .unwrap_or_else(|| "everything".into())
}

fn lock_screen_row(k: &Kept) -> Row {
    let v = |s: &str| plenty_ui::settings::Value::Text(s.into());
    Row::Choice {
        title: w("talk_lock_screen"),
        info: Some(w("talk_lock_screen_info")),
        key: LOCK_SCREEN,
        options: vec![
            (v("everything"), w("talk_lock_screen_everything")),
            (v("words"), w("talk_lock_screen_words")),
            (v("nothing"), w("talk_lock_screen_nothing")),
        ],
        chosen: v(&lock_screen(k)),
    }
}

/// Link previews (T3, PRIV-05; Declan, 27 Dec): "Don't load automatically (tap to load)", the default; "Load
/// automatically for people in my contacts"; "Load automatically for everyone (not recommended)", with why. Shown
/// once Plenty Core 0.35.1's preview card draws the previews ([`LINK_PREVIEWS_SHOWN`]).
pub fn link_previews_row(k: &Kept) -> Row {
    use talk::settings as ts;
    let v = |s: &str| plenty_ui::settings::Value::Text(s.into());
    let now = k
        .get(MAIN, ts::LINK_PREVIEWS)
        .and_then(|x| x.as_str().map(str::to_string))
        .unwrap_or_else(|| ts::LINKS_TAP.to_string());
    Row::Choice {
        title: w("talk_link_previews"),
        info: Some(w("talk_link_previews_info")),
        key: ts::LINK_PREVIEWS,
        options: vec![
            (v(ts::LINKS_TAP), w("talk_links_tap")),
            (v(ts::LINKS_CONTACTS), w("talk_links_contacts")),
            (v(ts::LINKS_EVERYONE), w("talk_links_everyone")),
        ],
        chosen: v(&now),
    }
}

/// Whether Settings › Messages shows [`link_previews_row`]: not until the previews are drawn (Plenty Core 0.35.1's
/// preview card), so the choice never promises what the app doesn't do yet.
pub const LINK_PREVIEWS_SHOWN: bool = false;

/// Message preview (TD-02): None, First line (the default since 0.24.8), Whole message.
fn preview_row(k: &Kept) -> Row {
    use talk::settings::{MESSAGE_PREVIEW, PREVIEW_FIRST, PREVIEW_NONE, PREVIEW_WHOLE};
    let v = |s: &str| plenty_ui::settings::Value::Text(s.into());
    let now = k
        .get(MAIN, MESSAGE_PREVIEW)
        .and_then(|x| x.as_str().map(str::to_string))
        .unwrap_or_else(|| PREVIEW_FIRST.to_string());
    Row::Choice {
        title: w("talk_message_preview"),
        info: Some(w("talk_message_preview_info")),
        key: MESSAGE_PREVIEW,
        options: vec![
            (v(PREVIEW_NONE), w("talk_preview_none")),
            (v(PREVIEW_FIRST), w("talk_preview_first")),
            (v(PREVIEW_WHOLE), w("talk_preview_whole")),
        ],
        chosen: v(&now),
    }
}

/// The order of conversations (T4, 0.25.1): unread first (TD-03, the default), newest first, or people in your
/// contacts first.
fn sort_row(k: &Kept) -> Row {
    use crate::texting::{SORT, SORT_NEWEST, SORT_PEOPLE, SORT_UNREAD};
    let v = |s: &str| plenty_ui::settings::Value::Text(s.into());
    let now = k
        .get(MAIN, SORT)
        .and_then(|x| x.as_str().map(str::to_string))
        .unwrap_or_else(|| SORT_UNREAD.to_string());
    Row::Choice {
        title: w("talk_sort"),
        info: Some(w("talk_sort_info")),
        key: SORT,
        options: vec![
            (v(SORT_UNREAD), w("talk_sort_unread")),
            (v(SORT_NEWEST), w("talk_sort_newest")),
            (v(SORT_PEOPLE), w("talk_sort_people")),
        ],
        chosen: v(&now),
    }
}

/// Which name lists show (DA-02): first (the default), middle, last, or the whole name.
fn name_row(k: &Kept) -> Row {
    use talk::settings::{NAME_FIRST, NAME_FULL, NAME_LAST, NAME_MIDDLE, NAME_SHOWN};
    let v = |s: &str| plenty_ui::settings::Value::Text(s.into());
    let (_, now) = crate::people::name_choice(k);
    Row::Choice {
        title: w("talk_name_shown"),
        info: Some(w("talk_name_shown_info")),
        key: NAME_SHOWN,
        options: vec![
            (v(NAME_FIRST), w("talk_name_first")),
            (v(NAME_MIDDLE), w("talk_name_middle")),
            (v(NAME_LAST), w("talk_name_last")),
            (v(NAME_FULL), w("talk_name_full")),
        ],
        chosen: v(&now),
    }
}

/// A row that opens one of the apps' screens (handled by the app by its id).
fn open_row(title: &str, id: &'static str) -> Row {
    Row::Action {
        title: w(title),
        info: None,
        id,
        value: None,
        danger: false,
        icon: None,
    }
}

/// What a version before 0.25.0 kept off this phone, by kind, with its "Deletes reach Plenty Connect" switches (0.24.6):
/// the kind, its bring-back row's words, and the row's id. Since 0.25.0 every delete reaches the household (one sync:
/// Declan, 26 Dec 2026; the Standard 5.0.0 §6.7), so there's no switch; only bringing those back is left.
pub const DELETES: [(&str, &str, &str); 3] = [
    (
        talk::records::CONTACTS,
        "talk_bring_back_contacts",
        "bring_back_contacts",
    ),
    (
        talk::records::CALLS,
        "talk_bring_back_calls",
        "bring_back_calls",
    ),
    (
        talk::records::MESSAGES,
        "talk_bring_back_messages",
        "bring_back_messages",
    ),
];

/// The section on Settings › Plenty Connect for what an older version kept off this phone, for the kinds this app
/// has: a row per kind to bring them back, only where there are some; `None` when there's nothing to bring back.
pub fn kept_off_section(k: &Kept, kinds: &[&str]) -> Option<Section> {
    let mut rows = Vec::new();
    for (kind, words, back) in DELETES {
        if !kinds.contains(&kind) {
            continue;
        }
        let n = crate::sync::removed_here(k, kind);
        if n > 0 {
            rows.push(Row::Action {
                title: w(words),
                info: Some(w("talk_bring_back_line")),
                id: back,
                value: Some(n.to_string()),
                danger: false,
                icon: None,
            });
        }
    }
    (!rows.is_empty()).then(|| Section {
        label: Some(w("talk_kept_off_title")),
        rows,
    })
}

/// The action ids of [`waiting_section`]'s button.
pub const CONTACTS_ALLOW: &str = "contacts_allow";
/// See [`CONTACTS_ALLOW`].
pub const CONTACTS_TRY_AGAIN: &str = "contacts_try_again";

/// 0.25.0: the card at the top of Settings › Plenty Connect when contacts from the household can't go into the
/// phone's contacts: an action, not a sentence. Without the permission, "10 contacts can't be added yet", why, and
/// Allow; with it (Android refused them), "10 contacts couldn't be added" and Try again. `None` when no contact waits.
/// Plenty Core's family warning card takes this over once its settings pages have one.
pub fn waiting_section(
    waiting: usize,
    app: &str,
    allowed: bool,
    names: &[String],
) -> Option<Section> {
    if waiting == 0 {
        return None;
    }
    let n = crate::bulk::count(waiting);
    let one = waiting == 1;
    let pick = |key: &str| {
        if one {
            w(&format!("{key}_one"))
        } else {
            crate::fill(key, &[&n])
        }
    };
    // plain words, never Android's own (0.25.1: Declan's 9a showed "OperationApplicationException…"); the
    // contacts by name where they're known, and Android's words in the log only
    let refused = match named(names, waiting) {
        Some(who) if one => crate::fill("talk_contacts_refused_named_one", &[&who]),
        Some(who) => crate::fill("talk_contacts_refused_named", &[&who]),
        None => pick("talk_contacts_refused_line"),
    };
    let (title, line, button, id) = if allowed {
        (
            pick("talk_contacts_refused_title"),
            refused,
            w("talk_contacts_try_again"),
            CONTACTS_TRY_AGAIN,
        )
    } else {
        (
            pick("talk_contacts_card_title"),
            crate::fill("talk_contacts_card_line", &[app]),
            w("talk_contacts_card_allow"),
            CONTACTS_ALLOW,
        )
    };
    Some(Section {
        label: Some(title),
        rows: vec![
            Row::Note { text: line },
            Row::Action {
                title: button,
                info: None,
                id,
                value: None,
                danger: false,
                icon: None,
            },
        ],
    })
}

/// The contacts card while they go in, after Allow or Try again (0.25.0): "Adding 6,604 contacts…", nothing to tap,
/// never the last try's "couldn't be added". `None` when no contact waits.
pub fn adding_section(waiting: usize) -> Option<Section> {
    let title = match waiting {
        0 => return None,
        1 => w("talk_contacts_adding_one"),
        n => crate::fill("talk_contacts_adding", &[&crate::bulk::count(n)]),
    };
    Some(Section {
        label: Some(title),
        rows: vec![Row::Note {
            text: w("talk_contacts_adding_line"),
        }],
    })
}

/// "2 contacts couldn't be saved to this phone's contact list. They're safe in Plenty. Try again", when Try again
/// didn't bring them in (never Android's own words, 0.25.1).
pub fn refused_words(n: usize) -> String {
    if n == 1 {
        w("talk_contacts_couldnt_one")
    } else {
        crate::fill("talk_contacts_couldnt", &[&crate::bulk::count(n)])
    }
}

/// Disconnect this app and Leave the server, asked first (Declan, 28 Dec 2026: no one-tap action in Settings that
/// changes everything at once): the question, what happens, and the red button. `None` for every other row.
pub fn sure_words(id: &str) -> Option<(String, String, String)> {
    let all = match id {
        "leave" => false,
        "leave_all" => true,
        _ => return None,
    };
    // Leave the server is a choice ([`leave_choice`]); these are its question's words
    let server = ["Plenty Connect"];
    let title = if all {
        crate::fill("plenty_connect_leave_all_title", &server)
    } else {
        crate::fill("talk_leave_sure", &server)
    };
    let body = if all {
        "plenty_connect_leave_all_confirm"
    } else {
        "plenty_connect_leave_confirm"
    };
    let button = if all {
        "plenty_connect_leave_all"
    } else {
        "plenty_connect_leave"
    };
    Some((title, crate::fill(body, &server), w(button)))
}

/// The Plenty Connect page's answer to deletes waiting on the brake (Plenty Core 0.35.0, ENG-10).
pub const BRAKE_ANSWER: &str = "brake_answer";

/// The app's plural word for a kind, for the brake's words ("contacts", "calls", "texts"); "" for another kind
/// (Core then uses the collection's name).
pub fn brake_things(c: &str) -> String {
    match c {
        talk::records::CONTACTS => w("talk_brake_contacts"),
        talk::records::CALLS => w("talk_brake_calls"),
        talk::records::MESSAGES => w("talk_brake_texts"),
        _ => String::new(),
    }
}

/// Deletes waiting for the person (this phone's brake or the server's), under Waiting for you: each kind's line
/// ("2,400 contacts wait for your answer before they're deleted") and one Answer, which asks Core's question
/// (Go ahead or Keep them) for the first. Nothing when none wait, so the page never asks what it can't answer.
pub fn brake_section(held: &[plenty_sync::brake::Held]) -> Option<Section> {
    if held.is_empty() {
        return None;
    }
    let mut rows: Vec<Row> = held
        .iter()
        .map(|h| Row::Note {
            text: plenty_ui::brake::waiting_line(h, &brake_things(&h.c)),
        })
        .collect();
    rows.push(Row::Action {
        title: w("talk_brake_answer"),
        info: None,
        id: BRAKE_ANSWER,
        value: None,
        danger: false,
        icon: None,
    });
    Some(Section {
        label: Some(w("plenty_core_connect_waiting_you")),
        rows,
    })
}

/// Waiting for you's Choose a version: the newest sync clash opens, side by side (Plenty Core 0.35.0, K8).
pub const CLASH_OPEN: &str = "clash_open";

/// A clash's name and kind, for its line and its question ("Nan", "contact").
pub fn clash_name(c: &plenty_sync::clash::Clash) -> (String, String) {
    let text = |k: &str| {
        c.mine
            .get(k)
            .or_else(|| c.theirs.get(k))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let (name, kind) = match c.c.as_str() {
        talk::records::CONTACTS => {
            let full = format!("{} {}", text("given"), text("family"));
            (full.trim().to_string(), "talk_clash_contact")
        }
        talk::records::CALLS => (text("number"), "talk_clash_call"),
        _ => (text("address"), "talk_clash_text"),
    };
    let name = if name.is_empty() {
        w("talk_clash_no_name")
    } else {
        name
    };
    (name, w(kind))
}

/// The clashes under Waiting for you: each one's line, then Choose a version for the newest. None without any.
pub fn clash_section(clashes: &[plenty_sync::clash::Clash]) -> Option<Section> {
    if clashes.is_empty() {
        return None;
    }
    let mut rows: Vec<Row> = clashes
        .iter()
        .map(|c| {
            let (name, kind) = clash_name(c);
            let (title, line) = plenty_ui::clash::waiting_line(&name, &kind);
            Row::Note {
                text: format!("{title}: {line}"),
            }
        })
        .collect();
    rows.push(Row::Action {
        title: w("talk_clash_choose"),
        info: None,
        id: CLASH_OPEN,
        value: None,
        danger: false,
        icon: None,
    });
    Some(Section {
        label: Some(w("plenty_core_clash_group")),
        rows,
    })
}

/// A field's label in a clash ("" leaves it out: ids, sync's own fields, pictures).
pub fn clash_label(key: &str) -> String {
    let k = match key {
        "prefix" => "talk_title",
        "given" => "talk_first_name",
        "middle" => "talk_middle_name",
        "family" => "talk_surname",
        "suffix" => "talk_suffix",
        "nickname" => "talk_nickname",
        "phones" => "talk_phone_numbers",
        "emails" => "talk_emails",
        "addresses" => "talk_addresses",
        "dates" => "talk_dates",
        "company" => "talk_company",
        "job" => "talk_job_title",
        "websites" => "talk_website",
        "relation" => "talk_relationship",
        "notes" => "talk_notes",
        "groups" => "talk_groups",
        "body" => "talk_clash_words",
        _ => return String::new(),
    };
    w(k)
}

/// The clash as the person reads it: a list of numbers, emails or addresses shown by their values, never as data.
pub fn clash_view(c: &plenty_sync::clash::Clash) -> plenty_sync::clash::Clash {
    fn plain(v: &Value) -> Value {
        match v {
            Value::Array(a) => {
                let values = a.iter().map(|x| x.get("value").unwrap_or(x).clone());
                Value::Array(values.collect())
            }
            other => other.clone(),
        }
    }
    let flat = |v: &Value| match v.as_object() {
        Some(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), plain(x))).collect()),
        None => v.clone(),
    };
    plenty_sync::clash::Clash {
        mine: flat(&c.mine),
        theirs: flat(&c.theirs),
        ..c.clone()
    }
}

/// Leave the server's choice (Plenty Core 0.35.0's words): the question, Leave and delete my data (the main,
/// red answer, asked again), Leave and keep my data (the other one), and for delete the second question: "Are you
/// sure?" and what happens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveChoice {
    /// "Leave Plenty Connect?"
    pub title: String,
    /// What leaving does.
    pub body: String,
    /// "Leave, keep my data".
    pub keep: String,
    /// "Leave, delete my data".
    pub delete: String,
    /// "Are you sure?"
    pub sure_title: String,
    /// The data goes in 30 days.
    pub sure_body: String,
}

/// [`LeaveChoice`]'s words.
pub fn leave_choice() -> LeaveChoice {
    let server = ["Plenty Connect"];
    LeaveChoice {
        title: crate::fill("plenty_connect_leave_all_title", &server),
        body: crate::fill("plenty_connect_leave_all_confirm", &server),
        keep: w("plenty_connect_leave_keep"),
        delete: w("plenty_connect_leave_delete"),
        sure_title: w("plenty_connect_leave_sure_title"),
        sure_body: crate::fill("plenty_connect_leave_sure", &server),
    }
}

/// What Plenty Connect refused, as the status says it (0.25.1): its mass-delete brake's question ("This phone
/// wants to delete 4000 of 6913 contacts. Go ahead?"), one per held change, can't be answered from this phone
/// until Talk takes Plenty Core 0.35.0's brake, so it's said once, plainly, with nothing asked. Each other refusal
/// is kept, once.
pub fn plain_refusals(refused: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in refused {
        let held = r
            .strip_prefix("This phone wants to delete ")
            .and_then(|rest| rest.split_once(' '))
            .and_then(|(n, _)| n.replace(',', "").parse::<usize>().ok());
        let line = match held {
            Some(1) => w("talk_deletes_waiting_one"),
            Some(n) => crate::fill("talk_deletes_waiting", &[&crate::bulk::count(n)]),
            None => r,
        };
        if !out.contains(&line) {
            out.push(line);
        }
    }
    out
}

/// Bringing back more than one thing from the recycle bin asks first (Declan, 28 Dec 2026): "Bring back 214
/// contacts?", by what they all are.
pub fn restore_sure(kinds: &[&str]) -> String {
    use crate::bin::kind;
    let n = crate::bulk::count(kinds.len());
    let all = |k: &str| kinds.iter().all(|x| *x == k);
    let key = if all(kind::CONTACT) {
        "talk_restore_sure_contacts"
    } else if all(kind::CALL) {
        "talk_restore_sure_calls"
    } else if all(kind::TEXT) {
        "talk_restore_sure_texts"
    } else {
        "talk_restore_sure_things"
    };
    crate::fill(key, &[&n])
}

/// The refused contacts' names for the card: "Sam Lee", "Sam Lee and Jess Ng", "Sam Lee, Jess Ng and 3 more";
/// `None` when none are known. `total`: how many were refused.
fn named(names: &[String], total: usize) -> Option<String> {
    let (last, first) = names.split_last()?;
    let more = total.saturating_sub(names.len());
    if more > 0 {
        let all = names.join(", ");
        let words = crate::fill("talk_contacts_names_more", &[&all, &more.to_string()]);
        return Some(words);
    }
    if first.is_empty() {
        return Some(last.clone());
    }
    let words = crate::fill("talk_contacts_names_two", &[&first.join(", "), last]);
    Some(words)
}

/// "10 contacts added", once they're in.
pub fn contacts_added(n: usize) -> String {
    if n == 1 {
        w("talk_contacts_added_one")
    } else {
        crate::fill("talk_contacts_added", &[&crate::bulk::count(n)])
    }
}

/// The kind a bring-back row's id is for.
pub fn bring_back_kind(id: &str) -> Option<&'static str> {
    DELETES
        .iter()
        .find(|(_, _, back)| *back == id)
        .map(|(kind, _, _)| *kind)
}

/// A settings switch turned on or off; whether it was this app's.
pub fn toggled(f: Flavour, k: &mut Kept, key: &str, on: bool) -> bool {
    match key {
        "talk_tab_calls" | "talk_tab_messages" | "talk_tab_contacts" => {
            let t = match key {
                "talk_tab_calls" => Tab::Calls,
                "talk_tab_messages" => Tab::Messages,
                _ => Tab::Contacts,
            };
            let mut hidden = hidden_tabs(k);
            hidden.retain(|x| *x != t);
            if !on {
                hidden.push(t);
            }
            // at least one of the app's tabs stays
            if f.tabs().iter().any(|x| !hidden.contains(x)) {
                let names: Vec<Value> = hidden.iter().map(|t| json!(t.name())).collect();
                k.set(MAIN, "talk_hidden_tabs", Value::Array(names));
            }
            true
        }
        "talk_screen_off_at_ear" => k.set(MAIN, "disable_proximity_sensor", json!(!on)),
        SECURE_SCREEN => k.set(MAIN, SECURE_SCREEN, json!(on)),
        _ => {
            let known = talk::settings::all()
                .iter()
                .any(|s| s.key == key && s.default.is_boolean());
            known && k.set(file_of(key), key, json!(on))
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_servers_held_deletes_are_said_plainly_never_asked() {
        let held = "This phone wants to delete 4000 of 6913 contacts. Go ahead?".to_string();
        let other = "That arrived with nothing in it.".to_string();
        let said = super::plain_refusals(vec![held.clone(), held, other.clone(), other]);
        let waiting = "4,000 deletes are waiting on your server. Nothing has been removed";
        assert_eq!(said, [waiting, "That arrived with nothing in it."]);
        assert!(!said.iter().any(|l| l.contains('?')));
    }

    use super::*;

    #[test]
    fn no_deletes_switch_only_bringing_back_what_was_kept_off() {
        let (_d, mut k) = kept();
        let kinds = [talk::records::CONTACTS, talk::records::CALLS];
        assert!(
            kept_off_section(&k, &kinds).is_none(),
            "nothing kept off: no section, and never a switch"
        );
        // the switches 0.24.6 had are no setting any more
        assert!(!toggled(Flavour::Talk, &mut k, "deletes_calls", true));
        // what an older version kept off this phone: one row to bring it back, for a kind this app has
        k.set(
            "talk_sync",
            "removed",
            json!({ "calls": ["7", "8"], "messages": ["3"] }),
        );
        let sec = kept_off_section(&k, &kinds).unwrap();
        assert_eq!(sec.rows.len(), 1, "no texts in an app without them");
        assert!(sec.rows.iter().all(|r| !matches!(r, Row::Toggle { .. })));
        assert_eq!(
            bring_back_kind("bring_back_messages"),
            Some(talk::records::MESSAGES)
        );
        assert_eq!(bring_back_kind("held_keep"), None);
        for (_, words, _) in DELETES {
            assert!(crate::words::has(words), "{words}");
        }
    }

    fn kept() -> (tempfile::TempDir, Kept) {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::load(d.path());
        (d, k)
    }

    #[test]
    fn a_clash_is_named_listed_and_shown_by_its_values() {
        let clash = plenty_sync::clash::Clash {
            c: talk::records::CONTACTS.into(),
            id: "p1-7".into(),
            mine: json!({ "given": "Nan", "family": "Testperson", "id": "7",
                "phones": [{ "value": "0400 000 001", "kind": 2, "label": "" }] }),
            theirs: json!({ "given": "Nan", "family": "Testperson", "id": "7",
                "phones": [{ "value": "0400 000 002", "kind": 2, "label": "" }] }),
            at: 0,
        };
        assert_eq!(
            clash_name(&clash),
            ("Nan Testperson".into(), w("talk_clash_contact"))
        );
        let sec = clash_section(std::slice::from_ref(&clash)).unwrap();
        assert_eq!(sec.rows.len(), 2, "its line, then Choose a version");
        let (mine, theirs) = plenty_ui::clash::sides(&clash_view(&clash), "", "", &clash_label);
        let phones = |s: &plenty_ui::clash::Side| {
            s.lines
                .iter()
                .find(|l| l.label == w("talk_phone_numbers"))
                .cloned()
                .unwrap()
        };
        assert_eq!(phones(&mine).value, "0400 000 001");
        assert_eq!(phones(&theirs).value, "0400 000 002");
        assert!(phones(&mine).changed);
        assert!(
            mine.lines.iter().all(|l| !l.label.is_empty()),
            "no id shown"
        );
        assert!(clash_section(&[]).is_none());
        for key in ["talk_clash_choose", "talk_clash_no_name"] {
            assert!(crate::words::has(key), "{key}");
        }
    }

    #[test]
    fn the_data_lock_is_on_when_joined_and_the_persons_choice_stays() {
        let (_d, mut k) = kept();
        assert!(data_lock_on(&k, true), "on by default when joined");
        assert!(!data_lock_on(&k, false), "off by default when not");
        k.set(MAIN, plenty_ui::data_lock::KEY, json!(false));
        assert!(!data_lock_on(&k, true), "their own choice is kept");
        let mut p = privacy(&k);
        let before = p.sections.iter().map(|s| s.rows.len()).sum::<usize>();
        add_data_lock(&mut p, Flavour::Talk, &k, true);
        let after = p.sections.iter().map(|s| s.rows.len()).sum::<usize>();
        assert_eq!(after, before + 1, "the switch, once");
        let mut other = page(Flavour::Talk, &k, ids::TABS).unwrap();
        let rows = other.sections.len();
        add_data_lock(&mut other, Flavour::Talk, &k, true);
        assert_eq!(other.sections.len(), rows, "only Privacy and security");
    }

    #[test]
    fn change_history_lists_big_deletes_and_keeps_the_chosen_time() {
        let (_d, mut k) = kept();
        let now = 20 * 86_400_000;
        let empty = change_history(&k, now, 0);
        let first = &empty.sections[0].rows[0];
        assert_eq!(first.title(), "No big deletes in the last 7 days");
        let b = crate::bin::new_batch(crate::bin::kind::CALL, now);
        for i in 0..3 {
            let id = i.to_string();
            let _ = crate::bin::put_in(&k, "call", &id, "Call", json!({}), now, Some(&b));
        }
        let p = change_history(&k, now + 1, 0);
        let row = p.sections[0].rows[1].base().clone();
        assert!(matches!(
            row,
            Row::Action {
                id: "talk_history_0",
                ..
            }
        ));
        assert_eq!(row.title(), "Deleted 3 calls");
        assert_eq!(history_row("talk_history_0"), Some(0));
        assert_eq!(history_row("bin"), None);
        assert_eq!(keep_hours(&k), 168, "7 days to start");
        assert!(chosen(
            &mut k,
            KEEP_CHANGES,
            &plenty_ui::settings::Value::Int(24)
        ));
        assert_eq!(keep_hours(&k), 24);
        k.set(MAIN, KEEP_CHANGES, json!(5));
        assert_eq!(keep_hours(&k), 168, "only one of the choices");
        let mut data = plenty_ui::settings::your_data(Vec::new());
        let n = data.sections.len();
        add_change_history(&mut data);
        assert_eq!(data.sections.len(), n + 1);
        let at = &data.sections[n - 1].rows[0];
        assert!(matches!(at, Row::Page { page, .. } if page == ids::HISTORY));
    }

    #[test]
    fn what_moves_says_how_many_and_its_info_names_them() {
        let mut p = Page {
            id: plenty_ui::settings::ids::ACCESSIBILITY.into(),
            title: String::new(),
            description: String::new(),
            sections: vec![Section {
                label: None,
                rows: vec![Row::Fixed {
                    title: w("plenty_core_simple_moves"),
                    info: None,
                    value: "Scheduled texts, Name this group".into(),
                }],
            }],
        };
        shorten_simple_moves(&mut p, Flavour::Talk);
        let Row::Fixed { value, info, .. } = &p.sections[0].rows[0] else {
            panic!("still a fixed row");
        };
        assert_eq!(value, "2 in this app");
        assert!(info
            .as_deref()
            .unwrap()
            .contains("Scheduled texts, Name this group"));
        // Phone moves nothing: Core's own words stay
        let mut q = p.clone();
        shorten_simple_moves(&mut q, Flavour::Phone);
        assert_eq!(q, p);
    }

    #[test]
    fn simple_mode_moves_only_what_has_a_home_in_settings() {
        let (_d, mut k) = kept();
        assert!(!simple(&k), "off by default");
        assert!(simple_moves(Flavour::Phone).is_empty());
        assert_eq!(simple_moves(Flavour::Talk).len(), 2);
        // each one moved has its row in Settings › Texts
        let texts = page(Flavour::Talk, &k, ids::MESSAGES).unwrap();
        let rows: Vec<&str> = texts
            .sections
            .iter()
            .flat_map(|s| &s.rows)
            .filter_map(|r| match r.base() {
                Row::Action { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert!(rows.contains(&crate::lists::kind::SCHEDULED_ALL));
        assert!(rows.contains(&crate::lists::kind::GROUP_NAMES));
        k.set(MAIN, plenty_ui::accessibility::SIMPLE_KEY, json!(true));
        assert!(simple(&k));
    }

    #[test]
    fn joining_brings_the_households_defaults_onto_what_was_left_at_device_default() {
        let (_d, mut k) = kept();
        let defaults = json!({ "units": "imperial", "theme": "device" });
        let hello = json!({ "household": { "defaults": defaults } });
        let changed = at_join(&mut k, &hello);
        assert!(!changed.is_empty(), "the household's units");
        for key in &changed {
            assert!(k.files[MAIN].contains_key(*key), "{key} kept in Prefs");
        }
        // nothing from the household: nothing changes
        assert!(at_join(&mut k, &json!({})).is_empty());
    }

    #[test]
    fn the_screenshot_notice_and_its_answers_are_kept() {
        use plenty_ui::screenshots::Answer;
        let (_d, mut k) = kept();
        // blocked by default, and the notice shows
        assert!(hide_screens(&k) && screenshot_notice(&k));
        // Keep screenshots blocked: still blocked, and the notice shows next time too
        assert!(keep_screenshot_answer(&mut k, Answer::chosen(true, false)));
        assert!(hide_screens(&k) && screenshot_notice(&k));
        // Do not show again: still blocked, never shown again
        assert!(keep_screenshot_answer(&mut k, Answer::chosen(true, true)));
        assert!(hide_screens(&k) && !screenshot_notice(&k));
        // Turn screenshots on: Hide from screenshots is off, kept under its own key
        let (_e, mut k) = kept();
        assert!(!keep_screenshot_answer(
            &mut k,
            Answer::chosen(false, false)
        ));
        assert!(!hide_screens(&k) && !screenshot_notice(&k));
        assert_eq!(k.get(MAIN, SECURE_SCREEN), Some(json!(false)));
        // turned off in Settings before: no notice
        let (_f, mut k) = kept();
        k.set(MAIN, SECURE_SCREEN, json!(false));
        assert!(!screenshot_notice(&k));
    }

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| s.rows.iter().map(|r| r.title().to_string()))
            .collect()
    }

    #[test]
    fn notifications_say_pinned_is_starred_and_offer_the_full_screen_switch() {
        let notes = |p: &Page| -> Vec<String> {
            p.sections
                .iter()
                .flat_map(|s| s.rows.iter())
                .filter_map(|r| match r {
                    Row::Note { text } => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };
        for f in [Flavour::Talk, Flavour::Phone] {
            let p = notifications(f);
            assert!(notes(&p).contains(&w("talk_pinned_dnd")), "{f:?}");
            let off = with_full_screen_row(p.clone(), f, false);
            let calls = off
                .sections
                .iter()
                .find(|s| s.label.as_deref() == Some(w("talk_calls").as_str()))
                .unwrap();
            assert!(matches!(
                &calls.rows[0],
                Row::Action {
                    id: "full_screen",
                    ..
                }
            ));
            assert_eq!(with_full_screen_row(p.clone(), f, true), p);
        }
        let m = notifications(Flavour::Messages);
        assert!(notes(&m).contains(&w("talk_pinned_dnd_texts")));
        assert_eq!(with_full_screen_row(m.clone(), Flavour::Messages, false), m);
    }

    #[test]
    fn each_app_has_only_its_own_pages() {
        let (_d, k) = kept();
        assert!(page(Flavour::Contacts, &k, ids::TABS).is_none());
        assert!(page(Flavour::Messages, &k, ids::CALLS).is_none());
        assert!(page(Flavour::Phone, &k, ids::MESSAGES).is_none());
        assert!(page(Flavour::Talk, &k, ids::CALLS).is_some());
        let contacts = titles(&main(Flavour::Contacts));
        assert!(contacts.contains(&w("talk_contact_list_page")));
        assert!(!contacts.contains(&w("talk_tabs")));
        assert!(!contacts.contains(&w("talk_calls_and_dialpad")));
        let talk = titles(&main(Flavour::Talk));
        assert!(talk.contains(&w("talk_voicemail")));
        assert!(talk.contains(&w("talk_texts_page")));
    }

    #[test]
    fn accounts_are_listed_shown_and_chosen_for_new_contacts() {
        use crate::rows::PhoneContact;
        let pc = |name: &str, kind: &str| PhoneContact {
            contact: talk::records::Contact {
                source: name.into(),
                ..Default::default()
            },
            account_type: kind.into(),
            ..Default::default()
        };
        let list = vec![
            pc("jess@example.com", "com.google"),
            pc("jess@example.com", "com.google"),
            pc("", ""),
            pc(talk::takeover::PRIVATE_SOURCE, ""),
        ];
        let accounts = accounts_of(&list);
        assert_eq!(accounts.len(), 3);
        assert_eq!(accounts[0].title(), "Google · jess@example.com");
        // the app's name, not its raw account type (the Pixel, 19 Dec: "address_book · …", "securesms · Signal")
        let named = |kind: &str, name: &str| Account {
            kind: kind.into(),
            name: name.into(),
            count: 1,
        };
        assert_eq!(
            named("bitfire.at.davdroid.address_book", "Home #15").title(),
            "DAVx⁵ · Home #15"
        );
        assert_eq!(
            named("org.thoughtcrime.securesms", "Signal").title(),
            "Signal"
        );
        // the SIM card's contacts (0.25.8: a contact's Storage names it)
        assert_eq!(named("com.android.sim", "SIM1").title(), "SIM card");
        assert_eq!(
            named("vnd.sec.contact.sim", "primary.sim.account_name").title(),
            "SIM card"
        );
        assert_eq!(accounts[0].count, 2);
        let (_d, mut k) = kept();
        // the biggest account takes new contacts until another is chosen
        assert_eq!(
            new_contacts_to(&k, &accounts),
            ("jess@example.com".to_string(), "com.google".to_string())
        );
        assert!(chosen(
            &mut k,
            NEW_CONTACTS_TO,
            &plenty_ui::settings::Value::Text("\n".into())
        ));
        assert_eq!(
            new_contacts_to(&k, &accounts),
            (String::new(), String::new())
        );
        // hiding Google's leaves this phone's and the private ones shown
        toggle_account(&mut k, &accounts[0]);
        let hidden = hidden_accounts(&k);
        assert!(!account_shown(&hidden, &list[0]));
        assert!(account_shown(&hidden, &list[2]));
        assert!(account_shown(&hidden, &list[3]));
        let p = accounts_page_titles(&k, &accounts);
        assert!(p.contains(&w("talk_new_contacts_to")));
    }

    fn accounts_page_titles(k: &Kept, a: &[Account]) -> Vec<String> {
        titles(&accounts(k, a))
    }

    #[test]
    fn switches_keep_todays_keys() {
        let (_d, mut k) = kept();
        assert!(toggled(Flavour::Talk, &mut k, "dialpad_beeps", false));
        assert!(!k.on("dialpad_beeps"));
        assert!(toggled(Flavour::Talk, &mut k, "copy_codes", false));
        assert!(!k.on_in(MESSAGE_EXTRAS, "copy_codes"));
        assert!(toggled(
            Flavour::Talk,
            &mut k,
            "talk_screen_off_at_ear",
            false
        ));
        assert!(k.on("disable_proximity_sensor"));
        assert!(!toggled(Flavour::Talk, &mut k, "not_a_key", true));
        // 0.24.0: quick replies off, nickname first off, the surname shown, the first line as the preview
        assert!(toggled(
            Flavour::Talk,
            &mut k,
            talk::settings::QUICK_REPLIES_ON,
            false
        ));
        assert!(!k.on(talk::settings::QUICK_REPLIES_ON));
        assert!(toggled(
            Flavour::Contacts,
            &mut k,
            talk::settings::NICKNAME_FIRST,
            false
        ));
        assert!(!crate::people::name_choice(&k).0);
        use plenty_ui::settings::Value as V;
        assert!(chosen(
            &mut k,
            talk::settings::NAME_SHOWN,
            &V::Text("last".into())
        ));
        assert_eq!(crate::people::name_choice(&k).1, "last");
        assert!(chosen(
            &mut k,
            talk::settings::MESSAGE_PREVIEW,
            &V::Text("first".into())
        ));
        assert_eq!(crate::people::preview(&k, "a\nb"), "a");
        // link previews: tap to load unless chosen, and never anything else
        let Row::Choice {
            chosen: V::Text(t),
            options,
            ..
        } = link_previews_row(&k)
        else {
            panic!("a choice");
        };
        assert_eq!((t.as_str(), options.len()), ("tap", 3));
        assert!(!chosen(
            &mut k,
            talk::settings::LINK_PREVIEWS,
            &V::Text("all".into())
        ));
        assert!(chosen(
            &mut k,
            talk::settings::LINK_PREVIEWS,
            &V::Text("contacts".into())
        ));
        let Row::Choice {
            chosen: V::Text(t), ..
        } = link_previews_row(&k)
        else {
            panic!("a choice");
        };
        assert_eq!(t, "contacts");
        // the rows are on their pages
        let messages = titles(&page(Flavour::Messages, &k, ids::MESSAGES).unwrap());
        assert!(messages.contains(&w("talk_message_preview")));
        assert!(messages.contains(&w("talk_quick_replies_on")));
        let contacts = titles(&page(Flavour::Contacts, &k, ids::CONTACTS).unwrap());
        assert!(contacts.contains(&w("talk_nickname_first")));
        assert!(contacts.contains(&w("talk_name_shown")));
        // tabs: one always stays
        toggled(Flavour::Phone, &mut k, "talk_tab_calls", false);
        toggled(Flavour::Phone, &mut k, "talk_tab_contacts", false);
        assert_eq!(Flavour::Phone.shown_tabs(&hidden_tabs(&k)).len(), 1);
        assert_eq!(hidden_tabs(&k), vec![Tab::Calls]);
    }

    #[test]
    fn the_shared_pages_open_and_keep_their_own_key() {
        use plenty_ui::settings::{ids as shared_ids, Value as V};
        let (_d, mut k) = kept();
        k.set(MAIN, SECURE_SCREEN, json!(false));
        let cx = ctx(Flavour::Talk, &k, "AU", None, (2026, 12, 17), false);
        // every row on the main page opens a page: Plenty Core builds the five shared ones
        for id in [
            shared_ids::MAKE_IT_YOURS,
            shared_ids::ACCESSIBILITY,
            shared_ids::LANGUAGE,
            shared_ids::FORMAT,
            shared_ids::ABOUT,
        ] {
            let p = shared_page(&k, id, &cx).unwrap();
            assert_eq!(p.id, id);
            assert!(!p.sections.is_empty());
        }
        assert!(shared_page(&k, ids::CALLS, &cx).is_none());
        assert!(set_shared(&mut k, "plenty_bold", &V::Bool(true)));
        assert!(set_shared(&mut k, "plenty_accent_color", &V::Int(0x17A35B)));
        assert!(!set_shared(&mut k, "dialpad_beeps", &V::Bool(true)));
        assert_eq!(k.get(MAIN, "plenty_bold"), Some(json!(true)));
        assert_eq!(
            k.get(MAIN, "plenty_accent_color"),
            Some(json!(i64::from((0xFF17_A35Bu32) as i32)))
        );
        assert!(shared(&k).choices.bold);
        // only the key changed is written: Hide from screenshots stays as the person left it
        assert!(!hide_screens(&k));
        // the accent chosen is the one drawn, and Back to the app's own colours forgets it
        assert_eq!(
            shared(&k).choices.accent.map(|c| c & 0xFFFFFF),
            Some(0x17A35B)
        );
        assert!(set_shared(&mut k, "plenty_bar_color", &V::Int(0x1E4FB3)));
        assert!(set_shared(
            &mut k,
            plenty_ui::shared::RESET_COLOURS,
            &V::Bool(true)
        ));
        assert_eq!(shared(&k).choices.accent, None);
        assert_eq!(shared(&k).choices.bar, None);
        assert!(shared(&k).choices.bold);
    }

    #[test]
    fn reset_all_settings_puts_the_look_back() {
        use plenty_ui::settings::Value as V;
        let (_d, mut k) = kept();
        assert!(set_shared(&mut k, "plenty_bold", &V::Bool(true)));
        assert!(set_shared(&mut k, "plenty_accent_color", &V::Int(0x17A35B)));
        k.set(MAIN, "talk_start_tab", json!("CONTACTS"));
        reset_shared(&mut k);
        assert!(!shared(&k).choices.bold);
        assert_eq!(shared(&k).choices.accent, None);
        // the app's own settings stay
        assert_eq!(k.get(MAIN, "talk_start_tab"), Some(json!("CONTACTS")));
    }

    #[test]
    fn what_the_lock_screen_shows() {
        use plenty_ui::settings::Value as V;
        let (_d, mut k) = kept();
        assert_eq!(lock_screen(&k), "everything");
        assert!(chosen(&mut k, LOCK_SCREEN, &V::Text("words".into())));
        assert_eq!(lock_screen(&k), "words");
        assert!(!chosen(&mut k, LOCK_SCREEN, &V::Text("all".into())));
        assert_eq!(lock_screen(&k), "words");
    }

    #[test]
    fn contacts_waiting_is_an_action_not_a_sentence() {
        assert!(waiting_section(0, "Plenty Talk", false, &[]).is_none());
        let ask = waiting_section(10, "Plenty Talk", false, &[]).unwrap();
        assert_eq!(ask.label.as_deref(), Some("10 contacts can't be added yet"));
        assert!(matches!(&ask.rows[1], Row::Action { id, .. } if *id == CONTACTS_ALLOW));
        let again = waiting_section(1, "Plenty Talk", true, &[]).unwrap();
        assert_eq!(
            again.label.as_deref(),
            Some("1 contact couldn't be saved to this phone's contact list")
        );
        assert!(matches!(&again.rows[1], Row::Action { id, .. } if *id == CONTACTS_TRY_AGAIN));
        assert!(matches!(&again.rows[0], Row::Note { text } if text == "It's safe in Plenty"));
        let names = ["Sam Lee".to_string(), "Jess Ng".to_string()];
        let two = waiting_section(2, "Plenty Talk", true, &names).unwrap();
        assert!(
            matches!(&two.rows[0], Row::Note { text } if text == "Sam Lee and Jess Ng are safe in Plenty")
        );
        let five = waiting_section(5, "Plenty Talk", true, &names).unwrap();
        assert!(
            matches!(&five.rows[0], Row::Note { text } if text == "Sam Lee, Jess Ng and 3 more are safe in Plenty")
        );
        assert_eq!(contacts_added(10), "10 contacts added");
        assert!(adding_section(0).is_none());
        let adding = adding_section(6604).unwrap();
        assert_eq!(adding.label.as_deref(), Some("Adding 6,604 contacts…"));
        assert!(!adding.rows.iter().any(|r| matches!(r, Row::Action { .. })));
        assert_eq!(
            adding_section(1).unwrap().label.as_deref(),
            Some("Adding 1 contact…")
        );
        assert_eq!(
            refused_words(2),
            "2 contacts couldn't be saved to this phone's contact list. They're safe in Plenty. Try again"
        );
        assert!(!refused_words(1).contains("Exception"));
        // what changes everything at once asks first
        let (title, body, _) = sure_words("leave_all").unwrap();
        assert_eq!(title, "Leave Plenty Connect?");
        assert!(body.contains("Plenty Connect"));
        assert!(sure_words("leave").is_some());
        assert!(sure_words("sync_now").is_none());
        // deletes waiting on the brake: each kind's line and one Answer, nothing when none wait
        let held = plenty_sync::brake::Held {
            c: "contacts".into(),
            count: 4000,
            total: 6913,
            hold: Some("del_abcdefgh".into()),
        };
        assert!(brake_section(&[]).is_none());
        let s = brake_section(std::slice::from_ref(&held)).unwrap();
        let line = "4,000 contacts wait for your answer before they're deleted";
        assert!(matches!(&s.rows[0], Row::Note { text } if text == line));
        assert!(matches!(&s.rows[1], Row::Action { id, .. } if *id == BRAKE_ANSWER));
        let (_, body, go, keep) = plenty_ui::brake::question(&held, &brake_things(&held.c));
        assert_eq!(
            body,
            "This phone wants to delete 4,000 of 6,913 contacts. Go ahead?"
        );
        assert_eq!((go.as_str(), keep.as_str()), ("Go ahead", "Keep them"));
        // Leave the server: keep my data or delete it, delete asked again (Plenty Core 0.35.0)
        let c = leave_choice();
        assert_eq!(c.title, "Leave Plenty Connect?");
        assert_eq!(
            (c.keep.as_str(), c.delete.as_str()),
            ("Leave, keep my data", "Leave, delete my data")
        );
        assert_eq!(c.sure_title, "Are you sure?");
        assert!(c.sure_body.contains("30 days"));
        let contacts = ["contact"; 214];
        assert_eq!(restore_sure(&contacts), "Bring back 214 contacts?");
        assert_eq!(restore_sure(&["call", "text"]), "Bring back 2 things?");
    }
}
