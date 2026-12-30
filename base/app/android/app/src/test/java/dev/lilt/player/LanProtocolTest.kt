package dev.lilt.player

import dev.lilt.player.lan.LAN_MAX_PLAY_ID_ENTRIES
import dev.lilt.player.lan.generateOpaqueToken
import dev.lilt.player.lan.generatePairingCode
import dev.lilt.player.lan.isValidDeviceId
import dev.lilt.player.lan.listenDeltaMs
import dev.lilt.player.lan.listenDayFor
import dev.lilt.player.lan.normalizeDeviceToken
import dev.lilt.player.lan.normalizeOccurredAt
import dev.lilt.player.lan.splitListenMs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.security.SecureRandom
import java.time.ZoneOffset

class LanProtocolTest {
    @Test
    fun pairingCodeIsAlwaysSixDigits() {
        val random = SecureRandom()
        repeat(200) {
            val code = generatePairingCode(random)
            assertEquals(6, code.length)
            assertTrue(code.all { it.isDigit() })
            assertTrue(code.toInt() in 100_000..999_999)
        }
    }

    @Test
    fun opaqueTokensAreLongLowercaseHexAndUnique() {
        val first = generateOpaqueToken()
        val second = generateOpaqueToken()
        assertEquals(64, first.length)
        assertTrue(first.all { it in '0'..'9' || it in 'a'..'f' })
        assertNotEquals(first, second)
        assertNotNull(normalizeDeviceToken(first))
        assertNull(normalizeDeviceToken("short"))
        assertNull(normalizeDeviceToken("z".repeat(64)))
    }

    @Test
    fun deviceIdsAreRestrictedToSafeCharacters() {
        assertTrue(isValidDeviceId("pc-abc_123.xyz"))
        assertFalse(isValidDeviceId(""))
        assertFalse(isValidDeviceId("pc/../../etc"))
        assertFalse(isValidDeviceId("pc name"))
        assertFalse(isValidDeviceId("a".repeat(81)))
    }

    @Test
    fun listenDeltasAreCumulativeAndIgnoreRegressions() {
        assertEquals(0L, listenDeltaMs(0, 0))
        assertEquals(600L, listenDeltaMs(0, 600))
        assertEquals(500L, listenDeltaMs(600, 1100))
        // A retried or stale checkpoint never subtracts time.
        assertEquals(0L, listenDeltaMs(1100, 1100))
        assertEquals(0L, listenDeltaMs(1100, 600))
        // Absurd totals are capped to 24 hours per play instance.
        assertEquals(86_400_000L, listenDeltaMs(0, Long.MAX_VALUE))
    }

    @Test
    fun subSecondListensAccumulateWithoutLosingTime() {
        assertEquals(0L to 600L, splitListenMs(0, 600))
        assertEquals(1L to 200L, splitListenMs(600, 600))
        assertEquals(1L to 500L, splitListenMs(0, 1500))
        assertEquals(0L to 0L, splitListenMs(0, 0))
        // Short tracks with the threshold below one second still count their
        // actual audited milliseconds when combined with the carry.
        assertEquals(2L to 800L, splitListenMs(300, 2500))
    }

    @Test
    fun listenDayUsesThePlaybackTimestampInTheGivenZone() {
        val timestamp = 1_700_000_000_000L
        assertEquals("2023-11-14", listenDayFor(timestamp, ZoneOffset.UTC))
        // Local zone still yields a parsable YYYY-MM-DD day.
        assertTrue(Regex("\\d{4}-\\d{2}-\\d{2}").matches(listenDayFor(timestamp)))
    }

    @Test
    fun futureClockSkewFallsBackToNowButOldOutboxTimesSurvive() {
        val now = 2_000_000_000_000L
        assertEquals(now, normalizeOccurredAt(0, now))
        assertEquals(now, normalizeOccurredAt(now + 3_600_000L, now))
        assertEquals(now - 86_400_000L, normalizeOccurredAt(now - 86_400_000L, now))
        assertTrue(LAN_MAX_PLAY_ID_ENTRIES >= 100)
    }
}
