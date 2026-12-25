package dev.lilt.player.library

/**
 * Pure route-to-bottom-chrome policy for the R1 Android shell.
 *
 * Mirrors mobile-r1.js `bottomStackR1` usage:
 * - Main 4-tab pages: floating rounded mini player + 4-tab bar.
 * - Detail pages (playlist/album/artist/queue) and quark-finder: floating mini player only.
 * - Fullscreen player/lyrics, lyrics editor, tag editor, settings/about, equalizer and
 *   maintenance subpages: neither mini player nor bottom tabs (inner Scaffold handles
 *   system navigation-bar insets itself).
 */
data class R1BottomChrome(
    val showTabs: Boolean,
    val activeTab: String?,
    val showMini: Boolean,
)

val R1_MAIN_TAB_IDS = listOf("home", "library", "search", "queues")

fun r1BottomChromeForRoute(route: String?): R1BottomChrome = when (route) {
    "home" -> R1BottomChrome(showTabs = true, activeTab = "home", showMini = true)
    "library", "library/{tab}" -> R1BottomChrome(showTabs = true, activeTab = "library", showMini = true)
    "search" -> R1BottomChrome(showTabs = true, activeTab = "search", showMini = true)
    "queues", "queues-hub" -> R1BottomChrome(showTabs = true, activeTab = "queues", showMini = true)
    "playlist/{id}", "album/{name}/{albumId}", "artist/{name}", "queue/{id}", "quark-finder" ->
        R1BottomChrome(showTabs = false, activeTab = null, showMini = true)
    else -> R1BottomChrome(showTabs = false, activeTab = null, showMini = false)
}

fun r1MainTabTargetRoute(tabId: String): String = when (tabId) {
    "home" -> "home"
    "library" -> "library"
    "search" -> "search"
    else -> "queues"
}

/** Only player and lyrics-view draw their own edge-to-edge full-screen bottom area. */
fun r1RouteIsFullscreenSurface(route: String?): Boolean =
    route == "player" || route == "lyrics-view/{id}"
