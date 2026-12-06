package org.plentysoftware.talk.calls

import android.app.Activity
import android.content.Context
import org.fossify.phone.R
import org.fossify.commons.extensions.getProperTextColor
import org.json.JSONObject

/**
 * Calls extras: silencing callers who aren't in your contacts, and a note on any call in your history.
 *
 * Notes are kept one per call (`note_<call id>` = {"at": the call's start, "text": the note}) in their own small
 * file, `plenty_call_extras`, which goes with Move to a new phone and Export everything (an entries file:
 * PlentySettingsFile.addFile(..., anyKeys = true)). They also go to Plenty Connect with the call (`note`, up to
 * 1000 characters) and come back with it, and to your other phone with Sync with your other phone.
 * A note that's taken away is kept as an empty entry for a while, so the removal travels too.
 */
object CallExtras {
    const val PREFS = "plenty_call_extras"

    /** In the shared settings file ("Prefs"), so it goes with the settings file too. */
    private const val SILENCE_UNKNOWN = "plenty_silence_unknown"
    private const val OLD_SILENCE_UNKNOWN = "silence_unknown"

    /** Before 0.20.0 every note was in one entry (too big for a settings file once there were many). */
    private const val OLD_NOTES = "call_notes"
    private const val NOTE = "note_"
    private const val MAX_NOTES = 2000

    /** The server's limit for a call's note. */
    const val MAX_LENGTH = 1000

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).also { migrate(context, it) }
    private fun main(context: Context) = context.getSharedPreferences("Prefs", Context.MODE_PRIVATE)

    @Volatile
    private var migrated = false

    /** Old one-entry notes become one entry per call; the silence setting moves to the shared settings file. */
    private fun migrate(context: Context, p: android.content.SharedPreferences) {
        if (migrated) return
        migrated = true
        val edit = p.edit()
        var changed = false
        p.getString(OLD_NOTES, null)?.let { old ->
            try {
                val all = JSONObject(old)
                all.keys().forEach { id ->
                    val o = all.optJSONObject(id) ?: return@forEach
                    if (!p.contains(NOTE + id)) edit.putString(NOTE + id, o.toString())
                }
            } catch (_: Exception) {
            }
            edit.remove(OLD_NOTES)
            changed = true
        }
        if (p.contains(OLD_SILENCE_UNKNOWN)) {
            val on = p.getBoolean(OLD_SILENCE_UNKNOWN, false)
            if (!main(context).contains(SILENCE_UNKNOWN)) main(context).edit().putBoolean(SILENCE_UNKNOWN, on).apply()
            edit.remove(OLD_SILENCE_UNKNOWN)
            changed = true
        }
        if (changed) edit.apply()
    }

    /** Callers not in your contacts get through and show in your history, but don't ring (Android 10 and later). */
    fun silenceUnknown(context: Context): Boolean {
        prefs(context)
        return main(context).getBoolean(SILENCE_UNKNOWN, false)
    }

    fun setSilenceUnknown(context: Context, on: Boolean) = main(context).edit().putBoolean(SILENCE_UNKNOWN, on).apply()

    // ------------------------------------------------------------------ call notes

    private fun entry(context: Context, callId: String): JSONObject? = try {
        prefs(context).getString(NOTE + callId, null)?.let { JSONObject(it) }
    } catch (_: Exception) {
        null
    }

    /** The note on a call (by its call-history id and time, so a reused id never shows someone else's note). */
    fun note(context: Context, callId: Int, startTs: Long): String? = note(context, callId.toString(), startTs)

    fun note(context: Context, callId: String, startTs: Long): String? =
        entry(context, callId)?.takeIf { it.optLong("at") == startTs }?.optString("text")?.ifEmpty { null }

    /**
     * Whether this call ever had a note on this phone (one now, or one taken away): the call then tells Plenty
     * Connect and your other phone about it ("note": the words, or null for none).
     */
    fun hasNoteEntry(context: Context, callId: String, startTs: Long): Boolean =
        entry(context, callId)?.optLong("at") == startTs

    /** When the call's note last changed (ms), or 0. */
    fun noteChanged(context: Context, callId: String, startTs: Long): Long =
        entry(context, callId)?.takeIf { it.optLong("at") == startTs }?.optLong("changed") ?: 0L

    fun setNote(context: Context, callId: Int, startTs: Long, text: String?) = setNote(context, callId.toString(), startTs, text)

    fun setNote(context: Context, callId: String, startTs: Long, text: String?, changed: Long = System.currentTimeMillis()) {
        val p = prefs(context)
        val words = text?.trim()?.take(MAX_LENGTH).orEmpty()
        val had = entry(context, callId)?.takeIf { it.optLong("at") == startTs }
        // nothing there and nothing to say: nothing to keep
        if (words.isEmpty() && had == null) return
        if (had != null && had.optString("text") == words) return
        // an empty entry remembers that the note was taken away
        p.edit().putString(NOTE + callId, JSONObject().put("at", startTs).put("text", words).put("changed", changed).toString()).apply()
        trim(p)
    }

    /** The oldest calls' notes go first once there are lots. */
    private fun trim(p: android.content.SharedPreferences) {
        val keys = p.all.keys.filter { it.startsWith(NOTE) }
        if (keys.size <= MAX_NOTES) return
        val at = keys.associateWith { k ->
            try {
                JSONObject(p.getString(k, "{}") ?: "{}").optLong("at")
            } catch (_: Exception) {
                0L
            }
        }
        val edit = p.edit()
        keys.sortedBy { at[it] ?: 0L }.take(keys.size - MAX_NOTES).forEach { edit.remove(it) }
        edit.apply()
    }

    /** Asks for (or changes, or clears) the note on a call. */
    fun editNote(activity: Activity, callId: Int, startTs: Long, done: () -> Unit) {
        val now = note(activity, callId, startTs).orEmpty()
        val dp = { v: Int -> org.plentysoftware.ui.PlentyUi.dp(activity, v) }
        val field = android.widget.EditText(activity).apply {
            setText(now)
            setSelection(now.length)
            hint = activity.getString(R.string.ts_call_note_hint)
            contentDescription = activity.getString(R.string.ts_call_note)
            minLines = 3
            minHeight = dp(48)
            gravity = android.view.Gravity.TOP
            filters = arrayOf(android.text.InputFilter.LengthFilter(MAX_LENGTH))
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            setTextColor(activity.getProperTextColor())
            org.plentysoftware.ui.PlentyUi.readableHint(this)
        }
        val box = android.widget.FrameLayout(activity).apply {
            setPadding(dp(24), dp(4), dp(24), 0)
            addView(field)
        }
        val b = org.plentysoftware.ui.PlentyAlertBuilder(activity).setTitle(R.string.ts_call_note)
            .setView(box)
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ ->
                setNote(activity, callId, startTs, field.text.toString())
                done()
                org.plentysoftware.talk.TalkSync.changed(activity)
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
        if (now.isNotEmpty()) b.setNeutralButton(org.fossify.commons.R.string.delete) { _, _ ->
            setNote(activity, callId, startTs, null)
            done()
            org.plentysoftware.talk.TalkSync.changed(activity)
        }
        val dialog = b.create()
        // the keyboard pushes the dialog up rather than covering the note
        dialog.window?.setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE or android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_VISIBLE)
        dialog.show()
    }
}
