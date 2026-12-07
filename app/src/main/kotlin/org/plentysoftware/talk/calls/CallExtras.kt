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
 *
 * A call's id is the phone's own, so on a new phone the same call has another id. Each note also remembers its
 * call's time (`at`) and number (`n`), and [refresh] puts a note that came with Move to a new phone (or any
 * file) on the matching call of this phone, whenever that call turns up in the call history.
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

    /** Old notes made ready (one entry per call): called when the app starts, before anything is moved or exported. */
    fun migrateNow(context: Context) {
        prefs(context)
    }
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
        val entry = JSONObject().put("at", startTs).put("text", words).put("changed", changed)
        // the call's number (for finding it again on a new phone) stays
        had?.optString("n")?.takeIf { it.isNotEmpty() }?.let { entry.put("n", it) }
        p.edit().putString(NOTE + callId, entry.toString()).apply()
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

    /** A call in the call history, as much as is needed to match a note to it. */
    class CallRef(val id: String, val at: Long, val number: String)

    /** A note's entry: which call it was made for. [n] is the call's number's last digits ("" if not known). */
    class NoteRef(val key: String, val at: Long, val n: String)

    /** What [refresh] does: notes to put on another call (entry id to call id), and notes to give their number. */
    class Plan(val moves: Map<String, String>, val numbers: Map<String, String>)

    /** The last nine digits of a number, so "0400 111 222" and "+61 400 111 222" are the same. */
    fun digitsOf(number: String): String = number.filter { it.isDigit() }.takeLast(9)

    /**
     * Which notes belong to which calls. A note whose call (same id and time) is here stays; one whose call isn't
     * here under that id is moved to the one call with the same time (and the same number, when the note knows it),
     * but only when that's certain: two possible calls, or a call that already has a note, leave it where it is.
     * Notes that don't match any call yet are kept for when it turns up. Pure, so it's tested on its own.
     */
    fun plan(notes: List<NoteRef>, calls: List<CallRef>): Plan {
        val byId = calls.associateBy { it.id }
        val entryKeys = notes.map { it.key }.toSet()
        val claimed = HashSet<String>()
        val numbers = LinkedHashMap<String, String>()
        val moves = LinkedHashMap<String, String>()
        // the notes already on their call: they hold it, and learn its number
        for (n in notes) {
            val call = byId[n.key] ?: continue
            if (call.at != n.at) continue
            claimed.add(call.id)
            val digits = digitsOf(call.number)
            if (n.n.isEmpty() && digits.isNotEmpty()) numbers[n.key] = digits
        }
        val byTime = calls.groupBy { it.at }
        for (n in notes) {
            val here = byId[n.key]
            if (here != null && here.at == n.at) continue
            val same = byTime[n.at].orEmpty().filter { it.id !in claimed && it.id !in entryKeys }
            val fits = if (n.n.isNotEmpty()) same.filter { digitsOf(it.number) == n.n } else same
            val only = fits.singleOrNull() ?: continue
            if (!claimed.add(only.id)) continue
            moves[n.key] = only.id
            val digits = digitsOf(only.number)
            if (n.n.isEmpty() && digits.isNotEmpty()) numbers[only.id] = digits
        }
        return Plan(moves, numbers)
    }

    @Volatile
    private var lastRefresh = 0L

    /**
     * Puts every note on its call after a Move to a new phone, a file, or a restored call history, and gives notes
     * their call's number. Cheap and safe to call often (at most once a minute unless [force]); does nothing without
     * the call history, and never loses a note. Call away from the main thread.
     */
    fun refresh(context: Context, force: Boolean = false) {
        val now = System.currentTimeMillis()
        if (!force && now - lastRefresh < 60_000L) return
        lastRefresh = now
        try {
            val p = prefs(context)
            val notes = ArrayList<NoteRef>()
            for (key in p.all.keys.filter { it.startsWith(NOTE) }) {
                val o = try {
                    JSONObject(p.getString(key, null) ?: continue)
                } catch (_: Exception) {
                    continue
                }
                notes.add(NoteRef(key.removePrefix(NOTE), o.optLong("at"), o.optString("n")))
            }
            if (notes.isEmpty()) return
            val calls = ArrayList<CallRef>()
            val cursor = context.contentResolver.query(
                android.provider.CallLog.Calls.CONTENT_URI,
                arrayOf(android.provider.CallLog.Calls._ID, android.provider.CallLog.Calls.DATE, android.provider.CallLog.Calls.NUMBER),
                null, null, null,
            ) ?: return
            cursor.use { c ->
                while (c.moveToNext()) calls.add(CallRef(c.getLong(0).toString(), c.getLong(1), c.getString(2) ?: ""))
            }
            val plan = plan(notes, calls)
            if (plan.moves.isEmpty() && plan.numbers.isEmpty()) return
            val all = HashMap<String, String>()
            for (key in p.all.keys.filter { it.startsWith(NOTE) }) p.getString(key, null)?.let { all[key.removePrefix(NOTE)] = it }
            val edit = p.edit()
            for ((from, to) in plan.moves) {
                val text = all.remove(from) ?: continue
                edit.remove(NOTE + from)
                // a note that's already there for the new call is never replaced
                if (to !in all) all[to] = text
            }
            for ((id, digits) in plan.numbers) {
                val raw = all[id] ?: continue
                try {
                    all[id] = JSONObject(raw).put("n", digits).toString()
                } catch (_: Exception) {
                }
            }
            val ids = HashSet(plan.moves.values) + plan.numbers.keys
            for (id in ids) all[id]?.let { edit.putString(NOTE + id, it) }
            edit.apply()
            if (plan.moves.isNotEmpty()) org.plentysoftware.talk.TalkSync.changed(context)
        } catch (_: SecurityException) {
            // no call history permission yet: nothing to match
        } catch (_: Exception) {
        }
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
