//! The four apps' own words, in plain Australian English (design handover §5 to §8; 0.20.4's where they carry
//! over). Anything not here is Plenty Core's (`plenty_ui::words`).

const WORDS: &[(&str, &str)] = &[
    // tabs and screens
    ("talk_calls", "Calls"),
    ("talk_messages", "Messages"),
    ("talk_contacts", "Contacts"),
    ("talk_dialpad", "Dialpad"),
    ("talk_voicemail", "Voicemail"),
    ("talk_search_calls", "Search calls"),
    ("talk_search_messages", "Search messages"),
    ("talk_search_contacts", "Search contacts"),
    ("talk_needs_you", "Needs you"),
    ("talk_today", "Today"),
    ("talk_yesterday", "Yesterday"),
    ("talk_pin", "Pin"),
    ("talk_all", "All"),
    ("talk_private", "Private"),
    ("talk_archive", "Archive"),
    ("talk_archive_count", "Archive · %1$s"),
    ("talk_call_back", "Call back"),
    ("talk_reply", "Reply"),
    ("talk_missed_call", "Missed call"),
    ("talk_missed_calls", "%1$s missed calls"),
    ("talk_unread_text", "Unread text"),
    ("talk_calls_empty", "Calls you make and get show here."),
    ("talk_open_dialpad", "Open the dialpad"),
    ("talk_messages_empty", "Texts you send and get show here."),
    ("talk_start_conversation", "Start a conversation"),
    ("talk_contacts_empty", "Contacts you add show here."),
    ("talk_add_contact", "Add a contact"),
    ("talk_text_message", "Text message"),
    ("talk_send", "Send"),
    ("talk_call", "Call"),
    ("talk_text", "Text"),
    ("talk_email", "Email"),
    ("talk_share", "Share"),
    ("talk_phone_numbers", "Phone numbers"),
    ("talk_emails", "Email"),
    ("talk_addresses", "Address"),
    ("talk_dates", "Dates"),
    ("talk_work", "Work"),
    ("talk_website", "Website"),
    ("talk_notes", "Notes"),
    ("talk_calls_and_texts", "Calls and texts"),
    ("talk_mobile", "Mobile"),
    ("talk_home", "Home"),
    ("talk_main", "Main"),
    ("talk_other", "Other"),
    ("talk_emergency", "Emergency contact"),
    // the default-app step and texting off (handover §8)
    ("talk_default_title_both", "Make Talk your phone and texting app?"),
    ("talk_default_title_phone", "Make Phone your phone app?"),
    ("talk_default_title_texts", "Make Messages your texting app?"),
    ("talk_default_phone_line", "Phone app: calls ring here, with your contacts and notes."),
    ("talk_default_texts_line", "Texting app: texts and picture messages arrive and send here."),
    ("talk_default_twice", "Android asks you twice, once for each. You can change it back any time in your phone's settings."),
    ("talk_default_once", "You can change it back any time in your phone's settings."),
    ("talk_default_go_both", "Make it my phone and texting app"),
    ("talk_default_go_phone", "Make it my phone app"),
    ("talk_default_go_texts", "Make it my texting app"),
    ("talk_not_now", "Not now"),
    ("talk_android_said_no_title", "Set %1$s as default"),
    ("talk_android_said_no", "Android didn't make the change. Some phones skip the question. You can do it yourself in a minute."),
    ("talk_android_step_1", "Open Apps, then Default apps"),
    ("talk_android_step_2", "Phone app › %1$s"),
    ("talk_android_step_3", "SMS app › %1$s"),
    ("talk_android_step_4", "Come back here: the app checks again by itself"),
    ("talk_open_default_apps", "Open default apps"),
    ("talk_texting_off", "To send and get texts here, Android needs %1$s set as your messaging app."),
    ("talk_use_for_texts", "Use %1$s for texts"),
    ("talk_phone_off", "To make and get calls here, Android needs %1$s set as your phone app."),
    ("talk_use_for_calls", "Use %1$s for calls"),
    // first open (handover §5.1)
    ("talk_promise_talk", "Your calls, texts and contacts stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."),
    ("talk_promise_phone", "Your calls and contacts stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."),
    ("talk_promise_messages", "Your texts and contacts stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."),
    ("talk_promise_contacts", "Your contacts stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."),
    // calls
    ("talk_incoming_call", "Incoming call"),
    ("talk_incoming_call_sim", "Incoming call · %1$s"),
    ("talk_calling", "Calling…"),
    ("talk_on_hold", "On hold"),
    ("talk_answer", "Answer"),
    ("talk_decline", "Decline"),
    ("talk_end_call", "End call"),
    ("talk_mute", "Mute"),
    ("talk_keypad", "Keypad"),
    ("talk_speaker", "Speaker"),
    ("talk_hold", "Hold"),
    ("talk_add_call", "Add call"),
    ("talk_merge", "Merge"),
    ("talk_swap", "Swap"),
    ("talk_manage", "Manage"),
    ("talk_silence", "Silence"),
    ("talk_reply_with_text", "Reply with a text"),
    ("talk_back_to_app", "Back to %1$s"),
    ("talk_call_bar_spoken", "On a call with %1$s, %2$s. Tap to open the call."),
    ("talk_hidden_number", "Hidden number"),
    ("talk_channel_ringing", "Incoming calls"),
    ("talk_channel_call", "Calls"),
    ("talk_on_a_call_title", "On a call already"),
    ("talk_on_a_call_body", "You're on a call. Add %1$s to it, or put this call on hold and call them?"),
    ("talk_add_to_call", "Add call"),
    ("talk_hold_and_call", "Swap"),
    // scam checks (Declan, 16 December 2026)
    ("talk_potential_scam", "Potential scam"),
    ("talk_suspicious_number", "Suspicious number"),
    ("talk_not_a_scam", "Not a scam"),
    ("talk_this_is_a_scam", "This is a scam"),
    ("talk_scam_check", "Check calls and texts for scams"),
    ("talk_scam_check_info", "Numbers known for scams are fetched as a list about once a week over Wi-Fi and checked on this phone. Numbers are never sent anywhere."),
    ("talk_scam_block", "Send scam numbers to voicemail"),
    ("talk_scam_block_info", "Calls from numbers on the list go to voicemail and still show in Calls. Texts from them go to Blocked."),
    // the server's reasons (TalkSync.refusedWords)
    ("talk_sync_too_big", "it's too big for the server"),
    ("talk_sync_full", "the server is full"),
    ("talk_sync_private_only", "the server keeps these private only"),
    ("talk_sync_taken", "that name is already taken"),
    ("talk_sync_note_too_long", "its call note is too long"),
    ("talk_sync_refused", "the server didn't keep it"),
    ("talk_sync_named", "%1$s wasn't kept: %2$s."),
    ("talk_sync_unnamed", "Something wasn't kept: %1$s."),
    // Settings (handover §7)
    ("talk_settings_line_talk", "Calls, texts and contacts, how they sync and how they look"),
    ("talk_settings_line_phone", "Calls and contacts, how they sync and how they look"),
    ("talk_settings_line_messages", "Texts and contacts, how they sync and how they look"),
    ("talk_settings_line_contacts", "Your contacts and groups, where they sync and how they look"),
    ("talk_tabs", "Tabs"),
    ("talk_tabs_line", "Which tabs show, where the app opens and what tapping someone does"),
    ("talk_calls_and_dialpad", "Calls and dialpad"),
    ("talk_calls_and_dialpad_line", "How calls look and behave, and the dialpad"),
    ("talk_voicemail_line", "Your voicemail number and messages"),
    ("talk_messages_line", "How texts and picture messages are sent, archived and deleted"),
    ("talk_contacts_line", "Which contacts show, how they're listed and what happens when you tap one"),
    ("talk_blocking", "Blocking"),
    ("talk_blocking_line", "Numbers and words you never want to hear from"),
    ("talk_accounts", "Accounts"),
    ("talk_accounts_line", "Where your contacts, calls and texts are kept in step"),
    ("talk_show_calls_tab", "Show the Calls tab"),
    ("talk_show_messages_tab", "Show the Messages tab"),
    ("talk_show_contacts_tab", "Show the Contacts tab"),
    ("talk_tabs_note", "Turn a tab off if you use another app for it."),
    ("talk_show_needs_you", "Show \"Needs you\""),
    ("talk_group_calls", "Group calls from the same person"),
    ("talk_ask_before_calling", "Ask before calling"),
    ("talk_screen_off_at_ear", "Turn the screen off at your ear"),
    ("talk_tap_to_answer", "Tap to answer"),
    ("talk_full_screen_calls", "Incoming calls full screen"),
    ("talk_open_dialpad_at_start", "Open the dialpad when the app opens"),
    ("talk_hide_dialpad_numbers", "Hide dialpad numbers"),
    ("talk_dialpad_vibrate", "Vibrate on key press"),
    ("talk_dialpad_tones", "Key tones"),
    ("talk_silence_unknown", "Silence unknown callers"),
    ("talk_block_unknown", "Block numbers not in contacts"),
    ("talk_block_hidden", "Block hidden numbers"),
    ("talk_show_character_count", "Show character count"),
    ("talk_simple_characters", "Use simple characters"),
    ("talk_enter_sends", "Enter key sends"),
    ("talk_delivery_reports", "Delivery reports"),
    ("talk_long_as_mms", "Send long texts as picture messages"),
    ("talk_group_as_mms", "Send group texts as picture messages"),
    ("talk_carrier_max", "As big as my carrier allows"),
    ("talk_copy_codes", "Copy button for codes"),
    ("talk_tidy_codes", "Tidy away codes after a day"),
    ("talk_keep_archived", "Keep chats archived"),
    ("talk_use_bin", "Use the recycle bin"),
    ("talk_start_with_surname", "Start names with surname"),
    ("talk_format_numbers", "Format phone numbers"),
    ("talk_only_with_numbers", "Only contacts with numbers"),
    ("talk_show_photos", "Show contact photos"),
    ("talk_show_numbers", "Show numbers in the list"),
    ("talk_show_private", "Show private contacts"),
    ("talk_merge_duplicates", "Merge duplicate contacts"),
    ("talk_copy_code", "Copy %1$s"),
    ("talk_colour", "Colour"),
    ("talk_colour_line", "%1$s's colour shows around their photo, on their page, in their texts and when they call. Kept with a photo too."),
    ("talk_colour_line_new", "Their colour shows around their photo, on their page, in their texts and when they call. Kept with a photo too."),
    ("talk_name", "Name"),
    ("talk_first_name", "First name"),
    ("talk_surname", "Surname"),
    ("talk_nickname", "Nickname"),
    ("talk_title", "Title"),
    ("talk_middle_name", "Middle name"),
    ("talk_suffix", "After the name"),
    ("talk_number", "Number"),
    ("talk_type", "Type"),
    ("talk_remove_number", "Remove this number"),
    ("talk_add_number", "Add a number"),
    ("talk_remove_email", "Remove this email"),
    ("talk_add_email", "Add an email"),
    ("talk_street", "Street"),
    ("talk_town", "Town or suburb"),
    ("talk_state", "State"),
    ("talk_postcode", "Postcode"),
    ("talk_country", "Country"),
    ("talk_remove_address", "Remove this address"),
    ("talk_add_address", "Add an address"),
    ("talk_date_hint", "Date (2026-12-14, or --12-14 without the year)"),
    ("talk_remove_date", "Remove this date"),
    ("talk_add_date", "Add a date"),
    ("talk_birthday", "Birthday"),
    ("talk_anniversary", "Anniversary"),
    ("talk_more_about", "More about %1$s"),
    ("talk_more_about_new", "More about them"),
    ("talk_relationship", "Relationship"),
    ("talk_company", "Company"),
    ("talk_job_title", "Job title"),
    ("talk_pinned", "Pinned"),
    ("talk_edit_needs_something", "Add a name, a number or an email first."),
    ("talk_photo_unreadable", "That picture couldn't be read. Try a JPEG or PNG."),
    ("talk_edit_contact", "Edit contact"),
    ("talk_new_contact", "New contact"),
    ("talk_edit", "Edit"),
    ("talk_change_photo", "Change photo"),
    ("talk_add_photo", "Add a photo"),
    ("talk_remove_photo", "Remove photo"),
    ("talk_colour_wheel", "Colour wheel"),
    ("talk_pick_from_photo", "Pick from their photo"),
    ("talk_back_to_automatic", "Back to automatic"),
    ("talk_use", "Use"),
    ("talk_colour_title", "%1$s's colour"),
    ("talk_colour_title_new", "Their colour"),
    ("talk_automatic", "Automatic"),
    ("talk_delete_contact", "Delete contact"),
    ("talk_moved_to_bin", "Moved to the bin"),
    ("talk_undo", "Undo"),
    ("talk_saved", "Saved"),
    ("talk_not_saved", "That couldn't be saved. Check Talk may change contacts (Settings, Permissions)."),
    ("talk_bin_contact", "Contact"),
    ("talk_bin_call", "Call"),
    ("talk_bin_text", "Text"),
    ("talk_bin_title", "Recycle bin"),
    ("talk_bin_explain", "Deleted contacts, calls and texts wait here for 30 days. Shared with Phone, Messages and Contacts."),
    ("talk_bin_nothing", "Nothing in the bin."),
    ("talk_brought_back", "Brought back"),
    ("talk_swatch_spoken", "Colour %1$s of %2$s"),
    ("talk_photo_no_colour", "That photo has no clear colour to pick."),
    ("talk_bin_empty_body", "Everything in the bin is deleted for good. This can't be undone."),
    ("talk_coming_soon", "This part of the rewrite comes in the next build."),
];

/// Whether the apps have a word of their own for `key`.
pub fn has(key: &str) -> bool {
    WORDS.iter().any(|(k, _)| *k == key)
}

/// The word for `key`: the apps' own, else Plenty Core's.
pub fn w(key: &str) -> String {
    WORDS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| (*v).to_string())
        .unwrap_or_else(|| plenty_ui::words::word(key).to_string())
}

/// Fills `%1$s`, `%2$s`… (and a plain `%s` or `%d` with the first).
pub fn fill_text(text: &str, args: &[&str]) -> String {
    let mut out = text.to_string();
    for (i, a) in args.iter().enumerate() {
        out = out.replace(&format!("%{}$s", i + 1), a);
        out = out.replace(&format!("%{}$d", i + 1), a);
    }
    if let Some(first) = args.first() {
        out = out.replacen("%s", first, 1).replacen("%d", first, 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_blanks() {
        assert_eq!(w("talk_calls"), "Calls");
        assert_eq!(
            fill_text(&w("talk_use_for_texts"), &["Talk"]),
            "Use Talk for texts"
        );
        assert_eq!(
            fill_text(
                &w("talk_sync_named"),
                &["Sam", "it's too big for the server"]
            ),
            "Sam wasn't kept: it's too big for the server."
        );
        // no key twice
        for (i, (k, _)) in WORDS.iter().enumerate() {
            assert!(!WORDS.iter().skip(i + 1).any(|(x, _)| x == k), "{k}");
        }
        // every refused-word key the engine names is here
        for code in [
            "too-big",
            "full",
            "private-only",
            "taken",
            "too-long",
            "odd",
        ] {
            let key = talk::records::refused_word(Some(code)).unwrap_or("");
            assert!(has(key), "{key}");
        }
    }
}
