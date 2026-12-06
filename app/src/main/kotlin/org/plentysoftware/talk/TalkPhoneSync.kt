package org.plentysoftware.talk

import android.content.ContentValues
import android.content.Context
import android.provider.CallLog
import android.provider.ContactsContract.CommonDataKinds
import android.provider.Telephony
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.extensions.groupsDB
import org.fossify.commons.extensions.hasPermission
import org.fossify.commons.extensions.isDefaultDialer
import org.fossify.commons.extensions.normalizePhoneNumber
import org.fossify.commons.helpers.ContactsHelper
import org.fossify.commons.helpers.FIRST_CONTACT_ID
import org.fossify.commons.helpers.PERMISSION_READ_CALL_LOG
import org.fossify.commons.helpers.PERMISSION_READ_CONTACTS
import org.fossify.commons.helpers.PERMISSION_READ_SMS
import org.fossify.commons.helpers.PERMISSION_WRITE_CALL_LOG
import org.fossify.commons.helpers.PERMISSION_WRITE_CONTACTS
import org.fossify.commons.helpers.PHOTO_UNCHANGED
import org.fossify.commons.models.PhoneNumber
import org.fossify.commons.models.contacts.Address
import org.fossify.commons.models.contacts.Email
import org.fossify.commons.models.contacts.Event
import org.fossify.commons.models.contacts.Group
import org.fossify.commons.models.contacts.Organization
import org.plentysoftware.sync.PlentySyncSource
import org.plentysoftware.talk.TalkRestore.digits
import org.plentysoftware.talk.TalkRestore.key
import org.plentysoftware.talk.TalkRestore.names
import org.plentysoftware.talk.TalkRestore.objects
import org.plentysoftware.talk.TalkRestore.str
import org.plentysoftware.talk.TalkRestore.strings
import org.plentysoftware.talk.texting.Texting
import java.io.File
import java.security.MessageDigest

/**
 * Sync with your other phone (and Sync through a folder) for Talk, Phone, Messages and Contacts: your contacts and
 * contact groups, your call history (with each call's note) and your texts, kept the same on both of your phones.
 *
 * The records are the ones Plenty Connect gets, less what's different on every phone (a text's conversation number,
 * the SIM, the name the phone looked up for a call), so they read back the same on both phones. Calls and texts are
 * only written by the phone's default phone app and default texting app (Android lets only them); until this app
 * is one, those are left for later. Deleted on the other phone: to the recycle bin here (Recently deleted, or
 * Deleted texts).
 */
object TalkPhoneSync : PlentySyncSource {
    private const val CONTACTS = TalkSync.CONTACTS
    private const val CALLS = TalkSync.CALLS
    private const val MESSAGES = TalkSync.MESSAGES

    /** How many of the newest calls and texts are kept in step (older ones stay as they are on each phone). */
    private const val MAX_CALLS = 5000
    private const val MAX_TEXTS = 50000

    @Volatile
    private var app: Context? = null

    fun register(context: Context) {
        app = context.applicationContext
        org.plentysoftware.sync.PlentySync.register(context, this)
    }

    /** What this app has and may read now. A kind it can't read isn't synced (and nothing of it is deleted anywhere). */
    override val collections: List<String>
        get() {
            val c = app ?: return listOf(CONTACTS)
            return listOfNotNull(
                CONTACTS.takeIf { c.hasPermission(PERMISSION_READ_CONTACTS) },
                CALLS.takeIf { Flavour.calls && c.hasPermission(PERMISSION_READ_CALL_LOG) },
                MESSAGES.takeIf { Texting.available && c.hasPermission(PERMISSION_READ_SMS) },
            )
        }

    override fun records(context: Context, collection: String): Map<String, JsonObject> = when (collection) {
        CONTACTS -> echoed(context, CONTACTS, contactRecords(context))
        CALLS -> TalkSync.calls(context, notes = true, forPhones = true, max = MAX_CALLS)?.records
            ?: throw IllegalStateException(context.getString(org.fossify.phone.R.string.ts_sync_cant_read_calls))
        MESSAGES -> TalkSync.texts(context, forPhones = true, max = MAX_TEXTS)?.records
            ?: throw IllegalStateException(context.getString(org.fossify.phone.R.string.ts_sync_cant_read_texts))
        else -> emptyMap()
    }

    /** Your own contacts (not ones shared with you, nor ones in a group kept on this phone only), and your groups. */
    private fun contactRecords(context: Context): Map<String, JsonObject> {
        val own = TalkSync.ownContacts(context, "")?.first
            ?: throw IllegalStateException(context.getString(org.fossify.phone.R.string.ts_sync_cant_read_contacts))
        val out = LinkedHashMap<String, JsonObject>()
        val mirror = org.plentysoftware.connect.FamilyContacts.mirrorGroupIds(context)
        ContactsHelper(context).getStoredGroupsSync().filter { (it.id ?: -1L) !in mirror }.map { it.title.trim() }
            .filter { it.isNotEmpty() && !ContactGroups.isLocal(context, it) }.distinct().forEach { g ->
                out[ContactGroups.idOf(g)] = buildJsonObject { put("kind", "group"); put("name", g) }
            }
        own.forEach { (id, data) ->
            // Plenty Connect's sharing and the server's group ids mean nothing to your other phone
            if (data["kind"]?.let { (it as? JsonPrimitive)?.contentOrNull } == "group") return@forEach
            out[id] = JsonObject(data - "groupIds")
        }
        return out
    }

    /** One record, not two, when both phones already have it (after Move to a new phone, or a restore). */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String? = sharedId(collection, localId, data)

    /** The same id on both phones for the same contact, group, call or text (made from what they are, not where). */
    internal fun sharedId(collection: String, localId: String, data: JsonObject): String? = when (collection) {
        CONTACTS -> if (data.str("kind") == "group") "group.$localId" else {
            val (given, family) = names(data)
            "contact." + short(key(given, family, data.objects("phones").map { it.str("number") }, data.objects("emails").map { it.str("address") }))
        }
        CALLS -> "call." + data.str("start") + "." + digits(data.str("number"))
        MESSAGES -> "text." + data.str("date") + "." + digits(data.strings("addresses").firstOrNull().orEmpty()) + "." + short(data.str("body"))
        else -> null
    }

    private fun short(s: String) = MessageDigest.getInstance("SHA-256").digest(s.toByteArray()).take(12).joinToString("") { "%02x".format(it) }

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? = when (collection) {
        CONTACTS -> writeContact(context, localId, data)?.also { echo(context, CONTACTS, it, data) }
        CALLS -> writeCall(context, localId, data)
        MESSAGES -> writeText(context, localId, data)
        else -> null
    }

    override fun delete(context: Context, collection: String, localId: String) {
        when (collection) {
            CONTACTS -> deleteContact(context, localId)
            CALLS -> deleteCall(context, localId)
            MESSAGES -> localId.removePrefix("sms").toLongOrNull()?.let { if (canWriteTexts(context)) Texting.syncToBin(context, it) }
        }
    }

    override fun synced(context: Context, changed: Int) {
        here = null
        if (changed > 0) Texting.syncRefresh(context)
    }

    // ------------------------------------------------------------------ contacts

    /** The contacts on this phone by what makes two the same (see [TalkRestore.key]), read once a round. */
    @Volatile
    private var here: Pair<Long, HashMap<String, String>>? = null

    private fun hereNow(context: Context): HashMap<String, String> {
        here?.takeIf { System.currentTimeMillis() - it.first < 120_000 }?.let { return it.second }
        val out = HashMap<String, String>()
        TalkSync.ownContacts(context, "")?.first?.forEach { (id, d) ->
            if (d.str("kind") == "group") return@forEach
            val (given, family) = names(d)
            val k = key(given, family, d.objects("phones").map { it.str("number") }, d.objects("emails").map { it.str("address") })
            if (k !in out) out[k] = id
        }
        here = System.currentTimeMillis() to out
        return out
    }

    private fun writeContact(context: Context, localId: String?, d: JsonObject): String? {
        if (!context.hasPermission(PERMISSION_WRITE_CONTACTS)) return null
        if (d.str("kind") == "group") {
            val name = d.str("name").trim().ifEmpty { return null }
            val have = ContactsHelper(context).getStoredGroupsSync().any { it.title.trim() == name }
            if (!have) context.groupsDB.insertOrUpdate(Group(null, name))
            return ContactGroups.idOf(name)
        }
        val (given, family) = names(d)
        val phones = d.objects("phones").map { it.str("number") }.filter { it.isNotBlank() }
        val emails = d.objects("emails").map { it.str("address") }.filter { it.isNotBlank() }
        if (given.isBlank() && family.isBlank() && phones.isEmpty() && emails.isEmpty()) return null
        if (localId != null) {
            update(context, localId, d, given, family)?.let { return it }
        }
        val k = key(given, family, phones, emails)
        val known = hereNow(context)
        known[k]?.let { return it }
        val id = TalkRestore.Contacts(context).make(d, given, family) ?: return null
        known[k] = id
        return id
    }

    /** Changes a contact that's on this phone to what the other phone says. Null if it isn't here any more. */
    private fun update(context: Context, localId: String, d: JsonObject, given: String, family: String): String? {
        val id = localId.toIntOrNull() ?: return null
        val helper = ContactsHelper(context)
        val c = helper.getContactWithId(id, id >= FIRST_CONTACT_ID) ?: return null
        val name = d["name"] as? JsonObject
        c.firstName = given
        c.surname = family
        c.middleName = name?.str("middle").orEmpty()
        c.prefix = name?.str("prefix").orEmpty()
        c.suffix = name?.str("suffix").orEmpty()
        c.phoneNumbers = ArrayList(d.objects("phones").filter { it.str("number").isNotBlank() }.map {
            val (type, label) = TalkRestore.phoneTypeOf(it.str("type"))
            PhoneNumber(it.str("number"), type, label, it.str("number").normalizePhoneNumber())
        })
        c.emails = ArrayList(d.objects("emails").filter { it.str("address").isNotBlank() }.map {
            val (type, label) = TalkRestore.kindTypeOf(it.str("type"))
            Email(it.str("address"), type, label)
        })
        c.addresses = ArrayList(d.objects("addresses").map {
            val (type, label) = TalkRestore.kindTypeOf(it.str("type"))
            val parts = listOf(it.str("street"), it.str("city"), it.str("region"), it.str("postcode"), it.str("country")).filter { p -> p.isNotBlank() }
            Address(parts.joinToString(", "), type, label, it.str("country"), it.str("region"), it.str("city"), it.str("postcode"), "", it.str("street"))
        }.filter { it.value.isNotBlank() })
        // only the birthday travels: other dates on the contact stay as they are
        val birthday = d.str("birthday")
        c.events = ArrayList(c.events.filter { it.type != CommonDataKinds.Event.TYPE_BIRTHDAY } +
            listOfNotNull(birthday.takeIf { it.isNotBlank() }?.let { Event(it, CommonDataKinds.Event.TYPE_BIRTHDAY) }))
        val org = d.str("org")
        c.organization = Organization(org.substringBefore(", "), if (", " in org) org.substringAfter(", ") else "")
        c.notes = d.str("notes")
        c.starred = if ((d["starred"] as? JsonPrimitive)?.booleanOrNull == true) 1 else 0
        return if (helper.updateContact(c, PHOTO_UNCHANGED)) localId else null
    }

    private fun deleteContact(context: Context, localId: String) {
        if (!context.hasPermission(PERMISSION_WRITE_CONTACTS)) return
        // a group is only a name here: it stays (its contacts come and go on their own)
        val id = localId.toIntOrNull() ?: return
        val helper = ContactsHelper(context)
        val c = helper.getContactWithId(id, id >= FIRST_CONTACT_ID) ?: return
        // to Recently deleted, where it can be put back for 30 days
        helper.deleteContacts(arrayListOf(c))
        here = null
    }

    // ------------------------------------------------------------------ calls

    private fun canWriteCalls(context: Context) =
        Flavour.calls && context.isDefaultDialer() && context.hasPermission(PERMISSION_WRITE_CALL_LOG)

    private fun writeCall(context: Context, localId: String?, d: JsonObject): String? {
        // only the default phone app may change the call history: until then the calls wait (they come again)
        if (!canWriteCalls(context)) return null
        val start = (d["start"] as? JsonPrimitive)?.longOrNull ?: return null
        val number = d.str("number")
        val id = localId?.takeIf { callExists(context, it) } ?: findCall(context, start, number) ?: run {
            val v = ContentValues().apply {
                put(CallLog.Calls.NUMBER, number)
                put(CallLog.Calls.TYPE, TalkRestore.callTypeOf(d.str("type")))
                put(CallLog.Calls.DATE, start)
                put(CallLog.Calls.DURATION, (d["duration"] as? JsonPrimitive)?.intOrNull ?: 0)
                put(CallLog.Calls.NEW, 0)
                put(CallLog.Calls.IS_READ, 1)
            }
            context.contentResolver.insert(CallLog.Calls.CONTENT_URI, v)?.lastPathSegment
        } ?: return null
        // the note: what the other phone says (none there: none here)
        val note = (d["note"] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull
        org.plentysoftware.talk.calls.CallExtras.setNote(context, id, start, note)
        return id
    }

    private fun callExists(context: Context, id: String) =
        context.contentResolver.query(CallLog.Calls.CONTENT_URI, arrayOf(CallLog.Calls._ID), "${CallLog.Calls._ID} = ?", arrayOf(id), null)
            ?.use { it.count > 0 } == true

    private fun findCall(context: Context, start: Long, number: String): String? =
        context.contentResolver.query(
            CallLog.Calls.CONTENT_URI, arrayOf(CallLog.Calls._ID, CallLog.Calls.NUMBER), "${CallLog.Calls.DATE} = ?", arrayOf(start.toString()), null,
        )?.use { c ->
            while (c.moveToNext()) {
                if (digits(c.getString(1) ?: "") == digits(number)) return@use c.getLong(0).toString()
            }
            null
        }

    private fun deleteCall(context: Context, localId: String) {
        if (!canWriteCalls(context)) return
        // to Recently deleted first, so it can be put back
        if (org.plentysoftware.talk.bin.CallBin.keepFromLog(context, localId)) {
            context.contentResolver.delete(CallLog.Calls.CONTENT_URI, "${CallLog.Calls._ID} = ?", arrayOf(localId))
        }
    }

    // ------------------------------------------------------------------ texts

    private fun canWriteTexts(context: Context) = Texting.available && Texting.isDefaultTexting(context)

    private fun writeText(context: Context, localId: String?, d: JsonObject): String? {
        // only the default texting app may write texts: until then they wait (they come again)
        if (!canWriteTexts(context)) return null
        val date = (d["date"] as? JsonPrimitive)?.longOrNull ?: return null
        val address = d.strings("addresses").firstOrNull().orEmpty().ifBlank { return null }
        val body = d.str("body")
        val read = (d["read"] as? JsonPrimitive)?.booleanOrNull != false
        val found = localId?.removePrefix("sms")?.toLongOrNull()?.takeIf { textExists(context, it) } ?: findText(context, date, address, body)
        if (found != null) {
            val v = ContentValues().apply { put(Telephony.Sms.READ, if (read) 1 else 0) }
            context.contentResolver.update(Telephony.Sms.CONTENT_URI, v, "${Telephony.Sms._ID} = ?", arrayOf(found.toString()))
            return "sms$found"
        }
        val v = ContentValues().apply {
            put(Telephony.Sms.ADDRESS, address)
            put(Telephony.Sms.BODY, body)
            put(Telephony.Sms.DATE, date)
            put(Telephony.Sms.READ, if (read) 1 else 0)
            put(Telephony.Sms.SEEN, 1)
            put(Telephony.Sms.TYPE, if (d.str("type") == "out") Telephony.Sms.MESSAGE_TYPE_SENT else Telephony.Sms.MESSAGE_TYPE_INBOX)
        }
        val id = context.contentResolver.insert(Telephony.Sms.CONTENT_URI, v)?.lastPathSegment?.toLongOrNull() ?: return null
        return "sms$id"
    }

    private fun textExists(context: Context, id: Long) =
        context.contentResolver.query(Telephony.Sms.CONTENT_URI, arrayOf(Telephony.Sms._ID), "${Telephony.Sms._ID} = ?", arrayOf(id.toString()), null)
            ?.use { it.count > 0 } == true

    private fun findText(context: Context, date: Long, address: String, body: String): Long? =
        context.contentResolver.query(
            Telephony.Sms.CONTENT_URI, arrayOf(Telephony.Sms._ID, Telephony.Sms.ADDRESS, Telephony.Sms.BODY),
            "${Telephony.Sms.DATE} = ?", arrayOf(date.toString()), null,
        )?.use { c ->
            while (c.moveToNext()) {
                if (digits(c.getString(1) ?: "") == digits(address) && (c.getString(2) ?: "") == body) return@use c.getLong(0)
            }
            null
        }

    // ------------------------------------------------------------------ reading back what came in

    /**
     * A contact written from the other phone doesn't always read back word for word (an account this phone doesn't
     * have, a group only kept on the other phone, an address put together differently). So what came in is kept,
     * with how it read back the first time: while the contact still reads back that way, it's sent as what came in,
     * and nothing goes back and forth. Once it's changed here, it's sent as it is now.
     */
    private fun echoFile(context: Context) = File(context.noBackupFilesDir, "plenty_talk_sync_echo.json")

    @Synchronized
    private fun loadEcho(context: Context): MutableMap<String, MutableMap<String, JsonObject>> = try {
        val root = Json.parseToJsonElement(echoFile(context).readText()) as JsonObject
        root.mapValues { (_, v) -> (v as JsonObject).mapValues { it.value as JsonObject }.toMutableMap() }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    @Synchronized
    private fun saveEcho(context: Context, all: Map<String, Map<String, JsonObject>>) {
        try {
            val f = echoFile(context)
            val tmp = File(f.parentFile, f.name + ".tmp")
            tmp.writeText(JsonObject(all.mapValues { JsonObject(it.value) }).toString())
            tmp.renameTo(f)
        } catch (_: Exception) {
        }
    }

    private fun hashOf(data: JsonObject) =
        MessageDigest.getInstance("SHA-256").digest(data.toString().toByteArray()).joinToString("") { "%02x".format(it) }

    @Synchronized
    private fun echo(context: Context, collection: String, localId: String, incoming: JsonObject) {
        val all = loadEcho(context)
        all.getOrPut(collection) { HashMap() }[localId] = buildJsonObject {
            put("d", incoming)
            put("h", JsonNull)
        }
        saveEcho(context, all)
    }

    @Synchronized
    private fun echoed(context: Context, collection: String, records: Map<String, JsonObject>): Map<String, JsonObject> {
        val all = loadEcho(context)
        val mine = all[collection] ?: return records
        var changed = false
        val out = LinkedHashMap<String, JsonObject>(records)
        mine.keys.toList().forEach { id ->
            val e = mine[id]!!
            val now = records[id]
            if (now == null) {
                mine.remove(id)
                changed = true
                return@forEach
            }
            val first = (e["h"] as? JsonPrimitive)?.contentOrNull
            val came = e["d"] as? JsonObject
            when {
                came == null -> {
                    mine.remove(id)
                    changed = true
                }
                first == null -> {
                    mine[id] = JsonObject(e + mapOf<String, JsonElement>("h" to JsonPrimitive(hashOf(now))))
                    out[id] = came
                    changed = true
                }
                first == hashOf(now) -> out[id] = came
                else -> {
                    // changed on this phone since: it goes as it is now
                    mine.remove(id)
                    changed = true
                }
            }
        }
        if (changed) saveEcho(context, all)
        return out
    }
}
