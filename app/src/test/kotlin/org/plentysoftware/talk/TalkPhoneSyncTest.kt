package org.plentysoftware.talk

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

/** Sync with your other phone: the same contact, call or text has the same id on both phones. */
class TalkPhoneSyncTest {
    private fun obj(s: String) = Json.parseToJsonElement(s) as JsonObject

    @Test
    fun theSameContactOnTwoPhonesIsOneRecord() {
        val a = obj("""{"name":{"given":"Sam","family":"Smith"},"phones":[{"type":"mobile","number":"0400 111 222"}],"source":"one"}""")
        val b = obj("""{"name":{"given":"sam","family":"SMITH"},"phones":[{"type":"mobile","number":"+61 400 111 222"}],"source":"two"}""")
        assertEquals(TalkPhoneSync.sharedId("contacts", "12", a), TalkPhoneSync.sharedId("contacts", "987", b))
        val c = obj("""{"name":{"given":"Sam","family":"Smith"},"phones":[{"type":"mobile","number":"0400 111 999"}]}""")
        assertNotEquals(TalkPhoneSync.sharedId("contacts", "12", a), TalkPhoneSync.sharedId("contacts", "13", c))
    }

    @Test
    fun groupsAreKnownByTheirName() {
        val g = obj("""{"kind":"group","name":"Family"}""")
        assertEquals("group." + ContactGroups.idOf("Family"), TalkPhoneSync.sharedId("contacts", ContactGroups.idOf("Family"), g))
    }

    @Test
    fun aCallIsItsTimeAndNumber() {
        val a = obj("""{"number":"0400 111 222","type":"incoming","start":1700000000000,"duration":30}""")
        val b = obj("""{"number":"+61400111222","type":"incoming","start":1700000000000,"duration":30,"note":"Ring back"}""")
        assertEquals(TalkPhoneSync.sharedId("calls", "5", a), TalkPhoneSync.sharedId("calls", "77", b))
        assertNotEquals(TalkPhoneSync.sharedId("calls", "5", a), TalkPhoneSync.sharedId("calls", "6", obj("""{"number":"0400 111 222","start":1700000000001}""")))
    }

    @Test
    fun aTextIsItsTimeNumberAndWords() {
        val a = obj("""{"addresses":["0400 111 222"],"type":"in","body":"Hi","date":1700000000000,"read":true}""")
        val b = obj("""{"addresses":["+61 400 111 222"],"type":"in","body":"Hi","date":1700000000000,"read":false}""")
        assertEquals(TalkPhoneSync.sharedId("messages", "sms1", a), TalkPhoneSync.sharedId("messages", "sms9", b))
        val c = obj("""{"addresses":["0400 111 222"],"type":"in","body":"Hello","date":1700000000000}""")
        assertNotEquals(TalkPhoneSync.sharedId("messages", "sms1", a), TalkPhoneSync.sharedId("messages", "sms2", c))
    }
}
