package dev.lilt.player.library

/** Canonical R1 library capsule order (matches mobile-r1 R1_LIB_CAPS). */
val R1_LIBRARY_TAB_IDS: List<String> = listOf(
    "songs",
    "albums",
    "artists",
    "favorites",
    "playlists",
    "folders",
    "recent",
    "leaderboard",
    "history",
    "bookmarks",
)

/**
 * Normalizes a route argument or legacy LibrarySection name into one of
 * [R1_LIBRARY_TAB_IDS]. Unknown, blank or null values fall back to `"songs"`.
 */
fun normalizeR1LibraryTab(raw: String?): String {
    val key = raw?.trim()?.lowercase().orEmpty()
    if (key.isEmpty()) return "songs"
    val canonical = when (key) {
        "mostplayed", "most_played", "most-played", "topplayed", "top_played" -> "leaderboard"
        "favourites", "favorite" -> "favorites"
        "folder" -> "folders"
        "playlist" -> "playlists"
        "artist" -> "artists"
        "album" -> "albums"
        "song" -> "songs"
        else -> key
    }
    return if (canonical in R1_LIBRARY_TAB_IDS) canonical else "songs"
}

/** Localized capsule label for a canonical (or alias) R1 library tab id. */
fun r1LibraryTabLabel(id: String, zh: Boolean): String {
    return when (normalizeR1LibraryTab(id)) {
        "songs" -> if (zh) "歌曲" else "Songs"
        "albums" -> if (zh) "专辑" else "Albums"
        "artists" -> if (zh) "艺术家" else "Artists"
        "favorites" -> if (zh) "我喜欢" else "Favorites"
        "playlists" -> if (zh) "歌单" else "Playlists"
        "folders" -> if (zh) "文件夹" else "Folders"
        "recent" -> if (zh) "最近添加" else "Recent"
        "leaderboard" -> if (zh) "排行榜" else "Top played"
        "history" -> if (zh) "历史" else "History"
        "bookmarks" -> if (zh) "书签" else "Bookmarks"
        else -> if (zh) "歌曲" else "Songs"
    }
}
