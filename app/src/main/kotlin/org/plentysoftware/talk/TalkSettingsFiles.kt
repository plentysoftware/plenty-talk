package org.plentysoftware.talk

import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.settings.PlentySettingsRules

/**
 * Every settings file the app keeps, with each setting you can change and its default, so settings files, Move to a
 * new phone and phone sync give a new phone every setting (not only the ones it already has).
 */
object TalkSettingsFiles {
    fun register(texting: Boolean) {
        // Talk's own settings in the shared "Prefs" file (the dial pad, calls, Home and tabs)
        PlentySettingsFile.addDefaults(
            PlentySettingsFile.MAIN_FILE, mapOf(
                "talk_show_needs_you" to true,
                "talk_start_tab" to "",
                "plenty_silence_unknown" to false,
                "group_subsequent_calls" to true,
                "open_dial_pad_at_launch" to false,
                "disable_proximity_sensor" to false,
                "disable_swipe_to_answer" to false,
                "dialpad_vibration" to true,
                "dialpad_beeps" to true,
                "hide_dialpad_numbers" to false,
                "always_show_fullscreen" to false,
            )
        )
        PlentySettingsRules.appTextRules += mapOf(
            "talk_start_tab" to { v: String -> v.isEmpty() || TalkTab.entries.any { it.name == v } },
        )
        // call notes: entries (one per call), so they go with Move and Export everything, not a plain settings file
        PlentySettingsFile.addFile(org.plentysoftware.talk.calls.CallExtras.PREFS, defaults = emptyMap(), anyKeys = true)
        // backups: "daily backups" only (the folder and what happened last are this phone's, and never travel)
        PlentySettingsFile.addFile(TalkBackup.PREFS, defaults = mapOf("daily" to false))
        PlentySettingsFile.phoneOnly(TalkBackup.PREFS, *TalkBackup.THIS_PHONE)
        // how each contact group is shared on Plenty Connect
        PlentySettingsFile.addFile("plenty_contact_groups", defaults = mapOf("shares" to "{}"))
        if (texting) {
            // texts' extras: one-time codes, picture message size, quick replies. Muted conversations and sounds for
            // people and groups name this phone's conversations and sound files: they're this phone's own, never in a
            // settings file, Move or phone sync, and never taken from one.
            PlentySettingsFile.addFile(
                "plenty_message_extras", defaults = mapOf(
                    "copy_codes" to true,
                    "delete_codes" to false,
                    "mms_carrier_max" to true,
                    "quick_replies" to "[]",
                )
            )
            PlentySettingsFile.phoneOnly("plenty_message_extras", "muted", "sounds")
        }
    }
}
