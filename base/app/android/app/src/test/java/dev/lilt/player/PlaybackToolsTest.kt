package dev.lilt.player

import dev.lilt.player.library.restartOnPrevious
import dev.lilt.player.library.abLoopReady
import dev.lilt.player.library.abLoopShouldJump
import dev.lilt.player.library.miniPlayerNeighborIds
import dev.lilt.player.library.miniSwipeDirection
import dev.lilt.player.library.playNextInsertIndex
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
    fun miniPlayerNeighborsUsePlayerOrderAndHandleQueueEdges() {
        val queue = listOf(10L, 20L, 30L, 40L)
        // Media3 indices may jump around the linear queue in shuffle order.
        assertEquals(
            20L to 40L,
            miniPlayerNeighborIds(queue, nextIndex = 3, previousIndex = 1)
                .let { it.previousId to it.nextId },
        )
        assertEquals(
            40L to 30L,
            miniPlayerNeighborIds(queue, nextIndex = 2, previousIndex = 3)
                .let { it.previousId to it.nextId },
        )
        // No next index falls back to the first item, mirroring next() at the
        // end of a non-looping queue. No previous index reveals nothing.
        assertEquals(
            null to 10L,
            miniPlayerNeighborIds(queue, nextIndex = -1, previousIndex = -1, wrapNext = true)
                .let { it.previousId to it.nextId },
        )
        assertEquals(
            null to null,
            miniPlayerNeighborIds(queue, nextIndex = -1, previousIndex = -1)
                .let { it.previousId to it.nextId },
        )
        // A single-item queue has no adjacent track to preview.
        assertEquals(
            null to null,
            miniPlayerNeighborIds(listOf(10L), nextIndex = 0, previousIndex = 0, wrapNext = true)
                .let { it.previousId to it.nextId },
        )
        assertEquals(
            null to null,
            miniPlayerNeighborIds(emptyList(), nextIndex = -1, previousIndex = -1, wrapNext = true)
                .let { it.previousId to it.nextId },
        )
    }

    @Test
    fun playNextInsertsAfterExistingPendingBlock() {
        // Queue: P(current) A B. No pending block: insert right after P.
        assertEquals(1, playNextInsertIndex(3, 0) { false })
        // Queue: P X* Y* A B. Append after Y, before A/first normal item.
        val pendingAfterCurrent = setOf(1, 2)
        assertEquals(3, playNextInsertIndex(5, 0) { it in pendingAfterCurrent })
        // Queue: P X* Y* A. Current is X*; append after Y.
        assertEquals(3, playNextInsertIndex(4, 1) { it in pendingAfterCurrent })
        // Queue: X* P Y* A. Pending marker before current is ignored, Y* is
        // the contiguous block after P, so insert between Y* and A.
        assertEquals(3, playNextInsertIndex(4, 1) { it == 0 || it == 2 })
        // A non-pending item ends the block: append before it.
        // Queue: P X* A B, inserting Z* yields P X* Z* A B (index 2).
        assertEquals(2, playNextInsertIndex(5, 0) { it == 1 })
        // At the tail of the queue, append at the end.
        assertEquals(3, playNextInsertIndex(3, 2) { false })
        assertEquals(3, playNextInsertIndex(3, 2) { it == 2 })
        // Empty or invalid current index starts at the end (defensive).
        assertEquals(0, playNextInsertIndex(0, -1) { false })
        assertEquals(3, playNextInsertIndex(3, -1) { false })
    }

    @Test
    fun miniSwipeUsesDistanceOrFlickDirection() {
        // offset is pixels from the resting position; negative = drag left/next.
        assertEquals(1, miniSwipeDirection(-120f, 0f, 110f, 800f))
        assertEquals(-1, miniSwipeDirection(120f, 0f, 110f, 800f))
        assertEquals(0, miniSwipeDirection(-60f, 0f, 110f, 800f))
        assertEquals(0, miniSwipeDirection(60f, 0f, 110f, 800f))
        // A quick flick counts even before the distance threshold.
        assertEquals(1, miniSwipeDirection(-25f, -950f, 110f, 800f))
        assertEquals(-1, miniSwipeDirection(25f, 950f, 110f, 800f))
        // A flick in the opposite direction never flips the result.
        assertEquals(0, miniSwipeDirection(-25f, 950f, 110f, 800f))
        assertEquals(0, miniSwipeDirection(0f, 2_000f, 110f, 800f))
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
