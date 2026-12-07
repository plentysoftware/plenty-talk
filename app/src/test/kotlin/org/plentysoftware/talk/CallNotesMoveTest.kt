package org.plentysoftware.talk

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.plentysoftware.talk.calls.CallExtras
import org.plentysoftware.talk.calls.CallExtras.CallRef
import org.plentysoftware.talk.calls.CallExtras.NoteRef
import org.junit.Test

/** Call notes after Move to a new phone: the new phone's calls have other ids, so each note finds its call by time and number. */
class CallNotesMoveTest {
    private fun obj(s: String) = Json.parseToJsonElement(s) as JsonObject

    @Test
    fun aNoteFollowsItsCallToAnotherId() {
        val plan = CallExtras.plan(
            listOf(NoteRef("7", 1000L, "400111222")),
            listOf(CallRef("55", 1000L, "+61 400 111 222"), CallRef("56", 2000L, "0400 999 999")),
        )
        assertEquals(mapOf("7" to "55"), plan.moves)
    }

    @Test
    fun aNoteAlreadyOnItsCallStaysAndLearnsTheNumber() {
        val plan = CallExtras.plan(listOf(NoteRef("7", 1000L, "")), listOf(CallRef("7", 1000L, "0400 111 222")))
        assertTrue(plan.moves.isEmpty())
        assertEquals(mapOf("7" to "400111222"), plan.numbers)
    }

    @Test
    fun twoCallsAtTheSameTimeNeedTheNumberToChoose() {
        val calls = listOf(CallRef("1", 5000L, "0400 111 222"), CallRef("2", 5000L, "0400 333 444"))
        // a note from an old phone that never learned the number: not guessed
        assertTrue(CallExtras.plan(listOf(NoteRef("9", 5000L, "")), calls).moves.isEmpty())
        // one that knows it goes to the right call
        assertEquals(mapOf("9" to "2"), CallExtras.plan(listOf(NoteRef("9", 5000L, "400333444")), calls).moves)
    }

    @Test
    fun aNoteWhoseCallIsntHereYetWaits() {
        val plan = CallExtras.plan(listOf(NoteRef("7", 1000L, "400111222")), listOf(CallRef("55", 3000L, "0400 111 222")))
        assertTrue(plan.moves.isEmpty())
    }

    @Test
    fun aCallThatHasANoteIsNeverGivenAnother() {
        val plan = CallExtras.plan(
            listOf(NoteRef("55", 1000L, "400111222"), NoteRef("7", 1000L, "400111222")),
            listOf(CallRef("55", 1000L, "0400 111 222")),
        )
        assertTrue(plan.moves.isEmpty())
    }

    @Test
    fun twoNotesNeverTakeTheSameCall() {
        val plan = CallExtras.plan(
            listOf(NoteRef("7", 1000L, ""), NoteRef("8", 1000L, "")),
            listOf(CallRef("55", 1000L, "0400 111 222")),
        )
        assertEquals(1, plan.moves.size)
    }

    @Test
    fun numbersAreComparedByTheirLastDigits() {
        assertEquals(CallExtras.digitsOf("0400 111 222"), CallExtras.digitsOf("+61 400 111 222"))
        assertEquals("", CallExtras.digitsOf("Private"))
    }

    @Test
    fun aRecordIsNamedForTheServersReason() {
        assertEquals("Sam Smith", TalkSync.nameOf(obj("""{"name":{"display":"Sam Smith"}}""")))
        assertEquals("Family", TalkSync.nameOf(obj("""{"kind":"group","name":"Family"}""")))
        assertEquals("0400 111 222", TalkSync.nameOf(obj("""{"number":"0400 111 222","name":""}""")))
        assertEquals("Aunty May", TalkSync.nameOf(obj("""{"number":"0400 111 222","name":"Aunty May"}""")))
        assertEquals("0411 000 000", TalkSync.nameOf(obj("""{"addresses":["0411 000 000"],"body":"hi"}""")))
        assertEquals("", TalkSync.nameOf(null))
    }
}
