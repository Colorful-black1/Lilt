package dev.lilt.player

import dev.lilt.player.library.movedItem
import dev.lilt.player.library.reinsertedItems
import org.junit.Assert.assertEquals
import org.junit.Test

class ReorderingTest {
    @Test
    fun movedItemInsertsAtTarget() {
        assertEquals(listOf("a", "c", "b"), movedItem(listOf("a", "b", "c"), 1, 2))
        assertEquals(listOf("b", "a", "c"), movedItem(listOf("a", "b", "c"), 1, 0))
    }

    @Test
    fun movedItemIgnoresInvalidMoves() {
        val items = listOf("a", "b", "c")
        assertEquals(items, movedItem(items, 0, 0))
        assertEquals(items, movedItem(items, -1, 1))
        assertEquals(items, movedItem(items, 1, 3))
    }

    @Test
    fun undoRestoresTheOriginalOrder() {
        // 2 and 5 were removed from 1…6; the undo knows the indexes they left.
        val restored = reinsertedItems(listOf(1, 3, 4, 6), listOf(5 to 4, 2 to 1))
        assertEquals(listOf(1, 2, 3, 4, 5, 6), restored)
    }

    @Test
    fun undoHandlesHeadAndTailRemovals() {
        val restored = reinsertedItems(
            listOf("c", "d"),
            listOf("e" to 4, "a" to 0, "b" to 1),
        )
        assertEquals(listOf("a", "b", "c", "d", "e"), restored)
    }

    @Test
    fun undoSkipsSongsThatAreStillPresent() {
        val current = listOf(1, 2, 3)
        assertEquals(current, reinsertedItems(current, listOf(2 to 1)))
    }
}
