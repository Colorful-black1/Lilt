package dev.lilt.player

import dev.lilt.player.library.R1_MAIN_TAB_IDS
import dev.lilt.player.library.r1BottomChromeForRoute
import dev.lilt.player.library.r1MainTabTargetRoute
import dev.lilt.player.library.r1RouteIsFullscreenSurface
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShellR1LogicTest {
    @Test
    fun mainTabRoutesShowMiniAndTabsWithMatchingActiveTab() {
        val expected = mapOf(
            "home" to "home",
            "library" to "library",
            "library/{tab}" to "library",
            "search" to "search",
            "queues" to "queues",
            "queues-hub" to "queues",
        )
        expected.forEach { (route, active) ->
            val chrome = r1BottomChromeForRoute(route)
            assertTrue(route, chrome.showTabs)
            assertTrue(route, chrome.showMini)
            assertEquals(route, active, chrome.activeTab)
        }
    }

    @Test
    fun detailAndQuarkRoutesShowMiniOnly() {
        listOf(
            "playlist/{id}",
            "album/{name}/{albumId}",
            "artist/{name}",
            "queue/{id}",
            "quark-finder",
        ).forEach { route ->
            val chrome = r1BottomChromeForRoute(route)
            assertTrue(route, chrome.showMini)
            assertFalse(route, chrome.showTabs)
            assertNull(route, chrome.activeTab)
            assertFalse(route, r1RouteIsFullscreenSurface(route))
        }
    }

    @Test
    fun playerLyricsEditorSettingsAndSubpagesHideBothMiniAndTabs() {
        listOf(
            "player",
            "lyrics-view/{id}",
            "lyrics/{id}",
            "tags/{id}",
            "settings",
            "about",
            "equalizer",
            "rules",
            "missing",
            "duplicates",
            null,
        ).forEach { route ->
            val chrome = r1BottomChromeForRoute(route)
            assertFalse("$route", chrome.showMini)
            assertFalse("$route", chrome.showTabs)
            assertNull("$route", chrome.activeTab)
        }
        assertTrue(r1RouteIsFullscreenSurface("player"))
        assertTrue(r1RouteIsFullscreenSurface("lyrics-view/{id}"))
        assertFalse(r1RouteIsFullscreenSurface("settings"))
    }

    @Test
    fun mainTabTargetMappingCoversAllFourTabs() {
        assertEquals(listOf("home", "library", "search", "queues"), R1_MAIN_TAB_IDS)
        assertEquals("home", r1MainTabTargetRoute("home"))
        assertEquals("library", r1MainTabTargetRoute("library"))
        assertEquals("search", r1MainTabTargetRoute("search"))
        assertEquals("queues", r1MainTabTargetRoute("queues"))
    }
}
