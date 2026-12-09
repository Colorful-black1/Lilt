package dev.lilt.player

import dev.lilt.player.library.lyricLineFill
import org.junit.Assert.assertEquals
import org.junit.Test

class LyricFillTest {

    @Test
    fun singleLineFillsLinearlyWithProgress() {
        assertEquals(0f, lyricLineFill(0f, 0, 20, 20), 0.0001f)
        assertEquals(0.25f, lyricLineFill(0.25f, 0, 20, 20), 0.0001f)
        assertEquals(1f, lyricLineFill(1f, 0, 20, 20), 0.0001f)
    }

    @Test
    fun wrappedLinesFillInReadingOrder() {
        // 30 visible characters over two lines of 15.
        assertEquals(0.5f, lyricLineFill(0.25f, 0, 15, 30), 0.0001f)
        assertEquals(0f, lyricLineFill(0.25f, 15, 30, 30), 0.0001f)
        assertEquals(1f, lyricLineFill(0.5f, 0, 15, 30), 0.0001f)
        assertEquals(0f, lyricLineFill(0.5f, 15, 30, 30), 0.0001f)
        assertEquals(1f, lyricLineFill(0.75f, 0, 15, 30), 0.0001f)
        assertEquals(0.5f, lyricLineFill(0.75f, 15, 30, 30), 0.0001f)
    }

    @Test
    fun ellipsizedTextOnlyCountsVisibleCharacters() {
        // The paragraph shows 12 of 40 characters; the fill still reaches the
        // end of the visible line exactly at progress 1 instead of stalling.
        assertEquals(0.5f, lyricLineFill(0.5f, 0, 12, 12), 0.0001f)
        assertEquals(1f, lyricLineFill(1f, 0, 12, 12), 0.0001f)
    }

    @Test
    fun progressIsClamped() {
        assertEquals(0f, lyricLineFill(-0.5f, 0, 10, 10), 0.0001f)
        assertEquals(1f, lyricLineFill(1.5f, 0, 10, 10), 0.0001f)
    }

    @Test
    fun emptyLayoutsStayEmpty() {
        assertEquals(0f, lyricLineFill(0.5f, 0, 10, 0), 0.0001f)
        assertEquals(0f, lyricLineFill(0f, 0, 0, 0), 0.0001f)
    }
}
