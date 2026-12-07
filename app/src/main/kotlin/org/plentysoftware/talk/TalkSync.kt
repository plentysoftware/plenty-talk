package org.plentysoftware.talk

import android.content.Context
import android.provider.CallLog
import android.provider.ContactsContract.CommonDataKinds
import android.provider.Telephony
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectPush
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.contentOrNull
import org.fossify.commons.extensions.getIntValue
import org.fossify.commons.extensions.getLongValue
import org.fossify.commons.extensions.getStringValue
import org.fossify.commons.extensions.hasPermission
import org.fossify.commons.helpers.ContactsHelper
import org.fossify.commons.helpers.PERMISSION_READ_CALL_LOG
import org.fossify.commons.helpers.PERMISSION_READ_CONTACTS
import org.fossify.commons.helpers.PERMISSION_READ_SMS
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.models.contacts.Contact
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Sends Plenty Talk's contacts, call history and texts to Plenty Connect, so the household server has a
 * copy (its web page shows them and can download them). Only what changed is sent. Each kind can be turned
 * off in Plenty Connect settings. Texts are sent as text; picture messages' pictures aren't sent yet.
 */
object TalkSync {
    const val CONTACTS = "contacts"
    const val CALLS = "calls"
    const val MESSAGES = "messages"

    private const val EVERY = 15 * 60 * 1000L
    private const val MAX_CALLS = 5000
    private const val MAX_TEXTS = 20000
    private val running = AtomicBoolean(false)

    /** What the server didn't keep in this round: each one's name and why, in plain words (see [summary]). */
    private val refusals = java.util.Collections.synchronizedList(ArrayList<Pair<String, String>>())

    /** The server's reason (its code, 0.20.0 and later) in plain words, or null for none. */
    internal fun refusedWords(context: Context, code: String?): String? = when (code) {
        null, "" -> null
        "too-big" -> context.getString(org.fossify.phone.R.string.ts_sync_too_big)
        "full" -> context.getString(org.fossify.phone.R.string.ts_sync_full)
        "private-only" -> context.getString(org.fossify.phone.R.string.ts_sync_private_only)
        "taken", "name-taken" -> context.getString(org.fossify.phone.R.string.ts_sync_taken)
        "too-long", "note-too-long" -> context.getString(org.fossify.phone.R.string.ts_sync_note_too_long)
        else -> context.getString(org.fossify.phone.R.string.ts_sync_refused)
    }

    /** What a push left out (ConnectPush.Result.problems), by name: [name] gives a record's name from its id on the phone. */
    private fun noteProblems(context: Context, result: ConnectPush.Result, name: (String) -> String) {
        for (p in result.problems) {
            val words = p.message?.takeIf { it.isNotBlank() } ?: refusedWords(context, p.code) ?: continue
            refusals += name(p.localId) to words
        }
    }

    /**
     * What to show for what the server didn't keep: the first one by name with the server's reason, and how many
     * more there were (null when it kept everything).
     */
    internal fun summary(context: Context, refused: List<Pair<String, String>>): String? {
        val (name, why) = refused.firstOrNull() ?: return null
        val first = if (name.isBlank()) context.getString(org.fossify.phone.R.string.ts_sync_unnamed, why)
        else context.getString(org.fossify.phone.R.string.ts_sync_named, name.trim(), why)
        val more = refused.size - 1
        return if (more == 0) first else first + " " + context.resources.getQuantityString(org.fossify.phone.R.plurals.ts_sync_more, more, more)
    }

    /** A record's name to show: the display name of a contact, the name or number of a call, who a text is with. */
    internal fun nameOf(record: JsonObject?): String {
        record ?: return ""
        fun text(e: kotlinx.serialization.json.JsonElement?) = (e as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull.orEmpty()
        val name = record["name"]
        val display = if (name is JsonObject) text(name["display"]) else text(name)
        if (display.isNotBlank()) return display
        text(record["number"]).let { if (it.isNotBlank()) return it }
        return (record["addresses"] as? kotlinx.serialization.json.JsonArray)?.firstOrNull()?.let { text(it) }.orEmpty()
    }

    /** At start: background sync at the phone's interval, what to sync for "Welcome back", and forgetting on leaving. */
    fun setUp(app: android.app.Application) {
        org.plentysoftware.connect.ConnectSync.register(app) { c, force, done -> maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c ->
            org.plentysoftware.connect.FamilyContacts.forget(c, Connect.client(c))
            ContactGroups.forget(c)
        }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(CONTACTS to app.getString(org.fossify.phone.R.string.ts_sync_contacts)) +
            (if (org.plentysoftware.talk.Flavour.calls) listOf(CALLS to app.getString(org.fossify.phone.R.string.ts_sync_calls)) else emptyList()) +
            (if (org.plentysoftware.talk.texting.Texting.available) listOf(MESSAGES to app.getString(org.fossify.phone.R.string.ts_sync_texts)) else emptyList())
    }

    /**
     * Something changed on this phone (a call's note, a contact): Plenty Connect and your other phone hear about it
     * in a few seconds.
     */
    fun changed(context: Context) {
        try {
            org.plentysoftware.connect.ConnectSync.soon(context)
        } catch (_: Exception) {
        }
        try {
            org.plentysoftware.sync.PlentySync.soon(context)
        } catch (_: Exception) {
        }
    }

    /** What the server says it can do (its hello's "features"), as last heard. Never a version compare. */
    private const val FEATURES_FILE = "plenty_connect_talk_features"

    internal fun serverHas(context: Context, feature: String): Boolean =
        context.getSharedPreferences(FEATURES_FILE, Context.MODE_PRIVATE).getStringSet("features", emptySet())?.contains(feature) == true

    /** Asks the server what it can do (once a sync). A server that can't be asked keeps what it said last. */
    private fun learnFeatures(context: Context, client: org.plentysoftware.connect.ConnectClient) {
        try {
            val list = (client.hello()["features"] as? kotlinx.serialization.json.JsonArray)
                ?.mapNotNull { (it as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull }?.toSet().orEmpty()
            context.getSharedPreferences(FEATURES_FILE, Context.MODE_PRIVATE).edit().putStringSet("features", list).apply()
        } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
            if (e.code == "unreachable") throw e
        } catch (_: Exception) {
        }
    }

    /** Syncs in the background if it's been a while (or [force]). [done] gets a problem to show, or null. */
    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined) {
            done?.invoke(null)
            return
        }
        if (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }

        ensureBackgroundThread {
            refusals.clear()
            val problem = try {
                val push = ConnectPush(app, client)
                learnFeatures(app, client)
                // your own contacts, calls and texts from an old install or an old phone, back first (Plenty Connect 0.11)
                TalkRestore.run(app, client)
                if (Connect.sends(app, CONTACTS)) {
                    // the household's family contacts, two ways, kept as private contacts in a Family group
                    try {
                        org.plentysoftware.connect.FamilyContacts.sync(app, client)
                    } catch (e: Exception) {
                        if (e is org.plentysoftware.connect.ConnectClient.ConnectException && e.code == "unreachable") throw e
                    }
                    if (app.hasPermission(PERMISSION_READ_CONTACTS)) {
                        // null: the phone's contacts couldn't be read this time, so nothing is sent (or deleted)
                        ownContacts(app, client.deviceId?.take(12)?.plus(".") ?: "")?.let { records ->
                            val result = push.push(CONTACTS, records.first) { records.second[it] ?: "private" }
                            noteProblems(app, result) { id -> nameOf(records.first[id]) }
                            org.plentysoftware.connect.FamilyContacts.sentOwn(app, client, records.first)
                        }
                    }
                }
                if (org.plentysoftware.talk.Flavour.calls && Connect.sends(app, CALLS) && app.hasPermission(PERMISSION_READ_CALL_LOG)) {
                    // notes that came with a Move (another phone's call ids) are put on this phone's calls first
                    org.plentysoftware.talk.calls.CallExtras.refresh(app)
                    // a call's note goes with it only to a server that keeps call notes (Plenty Connect 0.20.0: "call-notes")
                    calls(app, notes = serverHas(app, "call-notes"))?.let { read ->
                        noteProblems(app, push.push(CALLS, read.records, read.older) { "private" }) { id -> nameOf(read.records[id]) }
                    }
                }
                if (org.plentysoftware.talk.texting.Texting.available && Connect.sends(app, MESSAGES) && app.hasPermission(PERMISSION_READ_SMS)) {
                    texts(app)?.let { read ->
                        noteProblems(app, push.push(MESSAGES, read.records, read.older) { "private" }) { id -> nameOf(read.records[id]) }
                    }
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                summary(app, refusals.toList())
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    // ------------------------------------------------------------------ what's sent

    /**
     * Your own contacts (not the ones shared with you, nor ones in a group kept on this phone only), and the groups
     * you've shared, first. Each contact is shared the way its groups are. Returns the records and each one's share.
     */
    internal fun ownContacts(context: Context, prefix: String): Pair<Map<String, JsonObject>, Map<String, String>>? {
        var all: List<Contact> = emptyList()
        val latch = CountDownLatch(1)
        ContactsHelper(context).getContacts(getAll = true, showOnlyContactsWithNumbers = false) {
            all = ArrayList(it)
            latch.countDown()
        }
        // still reading after two minutes: try again next time rather than send a half list
        if (!latch.await(2, TimeUnit.MINUTES)) return null
        val theirs = org.plentysoftware.connect.FamilyContacts.localIds(context)
        val mirrorGroups = org.plentysoftware.connect.FamilyContacts.mirrorGroupIds(context)
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        val sharedGroups = ContactGroups.shared(context)
        for (g in sharedGroups) {
            if (ContactGroups.isLocal(context, g)) continue
            records[ContactGroups.idOf(g)] = buildJsonObject { put("kind", "group"); put("name", g) }
            shares[ContactGroups.idOf(g)] = ContactGroups.shareOf(context, g)
        }
        for (c in all) {
            if (c.id in theirs || c.groups.any { (it.id ?: -1L) in mirrorGroups }) continue
            val groups = c.groups.map { it.title }
            if (groups.any { ContactGroups.isLocal(context, it) }) continue
            val id = c.id.toString()
            val inShared = groups.filter { it in sharedGroups }
            records[id] = buildJsonObject {
                contact(c).forEach { (k, v) -> put(k, v) }
                if (inShared.isNotEmpty()) put("groupIds", buildJsonArray { inShared.forEach { add(kotlinx.serialization.json.JsonPrimitive(prefix + ContactGroups.idOf(it))) } })
            }
            shares[id] = ContactGroups.shareFor(context, inShared)
        }
        return records to shares
    }

    internal fun contact(c: Contact) = buildJsonObject {
        put("name", buildJsonObject {
            put("given", c.firstName)
            put("family", c.surname)
            put("middle", c.middleName)
            put("prefix", c.prefix)
            put("suffix", c.suffix)
            put("display", c.getNameToDisplay())
        })
        put("phones", buildJsonArray {
            c.phoneNumbers.forEach { p ->
                add(buildJsonObject {
                    put("type", TalkRecords.phoneType(p.type, p.label))
                    put("number", p.value)
                })
            }
        })
        put("emails", buildJsonArray {
            c.emails.forEach { e ->
                add(buildJsonObject {
                    put("type", TalkRecords.kindType(e.type, e.label))
                    put("address", e.value)
                })
            }
        })
        put("addresses", buildJsonArray {
            c.addresses.forEach { a ->
                add(buildJsonObject {
                    put("type", TalkRecords.kindType(a.type, a.label))
                    put("street", a.street.ifEmpty { a.value })
                    put("city", a.city)
                    put("region", a.region)
                    put("postcode", a.postcode)
                    put("country", a.country)
                })
            }
        })
        put("org", listOf(c.organization.company, c.organization.jobPosition).filter { it.isNotEmpty() }.joinToString(", "))
        put("birthday", c.events.firstOrNull { it.type == CommonDataKinds.Event.TYPE_BIRTHDAY }?.value ?: "")
        put("notes", c.notes)
        put("groups", buildJsonArray { c.groups.forEach { add(kotlinx.serialization.json.JsonPrimitive(it.title)) } })
        put("starred", c.starred == 1)
        put("source", c.source)
    }

    /** What's read from the phone: the newest [records], and the ids of the [older] ones past the limit (kept as they are). */
    class Read(val records: Map<String, JsonObject>, val older: Set<String>)

    /**
     * The call history, newest first, or null if the phone wouldn't say (nothing is sent or deleted then).
     * [notes]: each call's note goes with it ("note": the words, or null once it's been taken away). [forPhones]:
     * for your other phone, only what's the same on both phones (no SIM, no name the phone looked up, at most [max]).
     */
    internal fun calls(context: Context, notes: Boolean, forPhones: Boolean = false, max: Int = MAX_CALLS): Read? {
        val out = LinkedHashMap<String, JsonObject>()
        val older = HashSet<String>()
        val projection = arrayOf(CallLog.Calls._ID, CallLog.Calls.NUMBER, CallLog.Calls.CACHED_NAME, CallLog.Calls.TYPE, CallLog.Calls.DATE, CallLog.Calls.DURATION, CallLog.Calls.PHONE_ACCOUNT_ID)
        val cursor = context.contentResolver.query(CallLog.Calls.CONTENT_URI, projection, null, null, "${CallLog.Calls.DATE} DESC") ?: return null
        cursor.use {
            while (cursor.moveToNext()) {
                val id = cursor.getLongValue(CallLog.Calls._ID).toString()
                if (out.size >= max) {
                    older.add(id)
                    continue
                }
                val type = TalkRecords.callType(cursor.getIntValue(CallLog.Calls.TYPE))
                val start = cursor.getLongValue(CallLog.Calls.DATE)
                out[id] = buildJsonObject {
                    put("number", cursor.getStringValue(CallLog.Calls.NUMBER) ?: "")
                    if (!forPhones) put("name", cursor.getStringValue(CallLog.Calls.CACHED_NAME) ?: "")
                    put("type", type)
                    put("start", start)
                    put("duration", cursor.getIntValue(CallLog.Calls.DURATION))
                    if (!forPhones) put("sim", cursor.getStringValue(CallLog.Calls.PHONE_ACCOUNT_ID) ?: "")
                    if (notes) {
                        val note = org.plentysoftware.talk.calls.CallExtras.note(context, id, start)
                        if (forPhones) {
                            // between your phones: no note here means no note there
                            if (note != null) put("note", note)
                        } else if (org.plentysoftware.talk.calls.CallExtras.hasNoteEntry(context, id, start)) {
                            // null takes a note away on the server (leaving it out would keep the server's copy)
                            put("note", note?.let { kotlinx.serialization.json.JsonPrimitive(it) } ?: kotlinx.serialization.json.JsonNull)
                        }
                    }
                }
            }
        }
        return Read(out, older)
    }

    /**
     * The texts, newest first, or null if the phone wouldn't say (nothing is sent or deleted then). [forPhones]: for
     * your other phone, only what's the same on both (no conversation number or SIM: each phone has its own), and
     * not texts in Deleted texts.
     */
    internal fun texts(context: Context, forPhones: Boolean = false, max: Int = MAX_TEXTS): Read? {
        val out = LinkedHashMap<String, JsonObject>()
        val older = HashSet<String>()
        val binned = if (forPhones) org.plentysoftware.talk.texting.Texting.syncBinIds(context) else emptySet()
        val projection = arrayOf(Telephony.Sms._ID, Telephony.Sms.THREAD_ID, Telephony.Sms.ADDRESS, Telephony.Sms.TYPE, Telephony.Sms.BODY, Telephony.Sms.DATE, Telephony.Sms.READ, Telephony.Sms.SUBSCRIPTION_ID)
        val cursor = context.contentResolver.query(Telephony.Sms.CONTENT_URI, projection, null, null, "${Telephony.Sms.DATE} DESC") ?: return null
        cursor.use {
            while (cursor.moveToNext()) {
                val raw = cursor.getLongValue(Telephony.Sms._ID)
                val id = "sms$raw"
                if (raw in binned) continue
                if (out.size >= max) {
                    older.add(id)
                    continue
                }
                val type = cursor.getIntValue(Telephony.Sms.TYPE)
                // drafts, and texts still sending or that didn't go, stay on the phone they're on
                if (forPhones && type != Telephony.Sms.MESSAGE_TYPE_INBOX && type != Telephony.Sms.MESSAGE_TYPE_SENT) continue
                val sent = type != Telephony.Sms.MESSAGE_TYPE_INBOX
                out[id] = buildJsonObject {
                    if (!forPhones) put("thread", cursor.getLongValue(Telephony.Sms.THREAD_ID).toString())
                    put("addresses", buildJsonArray { add(kotlinx.serialization.json.JsonPrimitive(cursor.getStringValue(Telephony.Sms.ADDRESS) ?: "")) })
                    put("type", if (sent) "out" else "in")
                    put("body", cursor.getStringValue(Telephony.Sms.BODY) ?: "")
                    put("date", cursor.getLongValue(Telephony.Sms.DATE))
                    put("read", cursor.getIntValue(Telephony.Sms.READ) == 1)
                    if (!forPhones) {
                        put("sim", cursor.getIntValue(Telephony.Sms.SUBSCRIPTION_ID).toString())
                        put("parts", buildJsonArray { })
                    }
                }
            }
        }
        return Read(out, older)
    }
}
