package dev.lilt.player.library

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class BrowseR1LogicTest {
    @Test
    fun tabIdsHaveExpectedOrderAndSize() {
        assertEquals(
            listOf(
                "songs", "albums", "artists", "favorites", "playlists",
                "folders", "recent", "leaderboard", "history", "bookmarks",
            ),
            R1_LIBRARY_TAB_IDS,
        )
        assertEquals(10, R1_LIBRARY_TAB_IDS.toSet().size)
    }

    @Test
    fun canonicalIdsRoundTrip() {
        R1_LIBRARY_TAB_IDS.forEach { id ->
            assertEquals(id, normalizeR1LibraryTab(id))
        }
    }

    @Test
    fun legacyAndCaseAliasesNormalize() {
        assertEquals("leaderboard", normalizeR1LibraryTab("MostPlayed"))
        assertEquals("leaderboard", normalizeR1LibraryTab("most_played"))
        assertEquals("leaderboard", normalizeR1LibraryTab("LEADERBOARD"))
        assertEquals("recent", normalizeR1LibraryTab("Recent"))
        assertEquals("recent", normalizeR1LibraryTab("recent"))
        assertEquals("songs", normalizeR1LibraryTab(" Songs "))
        assertEquals("favorites", normalizeR1LibraryTab("Favorites"))
    }

    @Test
    fun unknownOrBlankFallsBackToSongs() {
        assertEquals("songs", normalizeR1LibraryTab(null))
        assertEquals("songs", normalizeR1LibraryTab(""))
        assertEquals("songs", normalizeR1LibraryTab("   "))
        assertEquals("songs", normalizeR1LibraryTab("not-a-tab"))
        assertEquals("songs", normalizeR1LibraryTab("123"))
    }

    @Test
    fun chineseLabelsAreExactAndNonEmpty() {
        val expected = listOf(
            "歌曲", "专辑", "艺术家", "我喜欢", "歌单",
            "文件夹", "最近添加", "排行榜", "历史", "书签",
        )
        assertEquals(expected, R1_LIBRARY_TAB_IDS.map { r1LibraryTabLabel(it, zh = true) })
        R1_LIBRARY_TAB_IDS.forEach { id ->
            assertTrue(r1LibraryTabLabel(id, zh = true).isNotBlank())
        }
    }

    @Test
    fun englishLabelsAreExactAndNonEmpty() {
        val expected = listOf(
            "Songs", "Albums", "Artists", "Favorites", "Playlists",
            "Folders", "Recent", "Top played", "History", "Bookmarks",
        )
        assertEquals(expected, R1_LIBRARY_TAB_IDS.map { r1LibraryTabLabel(it, zh = false) })
        R1_LIBRARY_TAB_IDS.forEach { id ->
            assertTrue(r1LibraryTabLabel(id, zh = false).isNotBlank())
        }
    }
}
