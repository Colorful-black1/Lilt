package dev.lilt.player

import dev.lilt.player.library.restartOnPrevious
import dev.lilt.player.library.abLoopReady
import dev.lilt.player.library.abLoopShouldJump
import dev.lilt.player.library.projectPlaybackPosition
import dev.lilt.player.library.stopAfterShouldStop
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PlaybackToolsTest {
    @Test
    fun previousRuleUsesStrictTenSecondBoundaryAndAlwaysOption() {
        for (position in listOf(-1L, 0L, 9_999L, 10_000L)) {
            assertFalse(restartOnPrevious(position, false))
        }
        assertTrue(restartOnPrevious(10_001L, false))
        assertTrue(restartOnPrevious(180_000L, false))
        for (position in listOf(0L, 10_000L, 10_001L, 180_000L)) {
            assertFalse(restartOnPrevious(position, true))
        }
    }

    @Test
    fun abLoopNeedsAAndLaterB() {
        assertFalse(abLoopReady(-1L, 5_000L))
        assertFalse(abLoopReady(5_000L, 5_000L))
        assertFalse(abLoopReady(6_000L, 5_000L))
        assertTrue(abLoopReady(5_000L, 8_000L))
    }

    @Test
    fun abLoopJumpsOnlyAtTheEnd() {
        assertFalse(abLoopShouldJump(5_000L, 8_000L, 4_999L))
        assertFalse(abLoopShouldJump(5_000L, 8_000L, 7_999L))
        assertTrue(abLoopShouldJump(5_000L, 8_000L, 8_000L))
        assertTrue(abLoopShouldJump(5_000L, 8_000L, 9_000L))
        assertFalse(abLoopShouldJump(-1L, 8_000L, 9_000L))
    }

    @Test
    fun stopAfterNeedsAnEnabledPlayingTrackNearTheEnd() {
        assertFalse(stopAfterShouldStop(false, true, 20_000L, 19_900L))
        assertFalse(stopAfterShouldStop(true, false, 20_000L, 19_900L))
        assertFalse(stopAfterShouldStop(true, true, 0L, 0L))
        assertFalse(stopAfterShouldStop(true, true, 20_000L, 19_000L))
        assertTrue(stopAfterShouldStop(true, true, 20_000L, 19_820L))
        assertTrue(stopAfterShouldStop(true, true, 20_000L, 20_000L))
    }

    @Test
    fun playheadProjectsBetweenControllerSamples() {
        // Half a second after the sample the fill sits between two samples.
        assertEquals(10_500L, projectPlaybackPosition(10_000L, 500L, 240_000L))
        // A fresh sample is shown as it is.
        assertEquals(10_000L, projectPlaybackPosition(10_000L, 0L, 240_000L))
        // A negative elapsed time (frame clock skew) never rewinds the UI.
        assertEquals(10_000L, projectPlaybackPosition(10_000L, -40L, 240_000L))
    }

    @Test
    fun playheadProjectionStaysInsideTheTrack() {
        assertEquals(240_000L, projectPlaybackPosition(239_900L, 500L, 240_000L))
        // No duration yet (still buffering): project without a ceiling.
        assertEquals(10_100L, projectPlaybackPosition(10_000L, 100L, 0L))
        assertEquals(0L, projectPlaybackPosition(-5L, 0L, 240_000L))
    }

    @Test
    fun playheadNeverRunsAwayFromAStalledSample() {
        // Buffering or a blocked main thread can stall the samples; the
        // projection is capped so the fill cannot sprint ahead.
        assertEquals(12_000L, projectPlaybackPosition(10_000L, 5_000L, 240_000L))
        assertEquals(
            projectPlaybackPosition(10_000L, 2_000L, 240_000L),
            projectPlaybackPosition(10_000L, 9_000L, 240_000L),
        )
    }
}
