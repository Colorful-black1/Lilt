package dev.lilt.player.library

/** Pure Kotlin R1 settings category model, alias normalization and search matching. */

val R1_SETTINGS_CAT_IDS: List<String> = listOf(
    "appearance",
    "playback-audio",
    "library-scan",
    "lyrics",
    "system",
    "data",
    "about",
)

/**
 * Normalizes a raw or legacy settings category id to one of [R1_SETTINGS_CAT_IDS].
 * Unknown, blank or null input falls back to `"appearance"`.
 */
fun normalizeR1SettingsCat(raw: String?): String {
    return when (raw?.trim()?.lowercase()) {
        "appearance", "general" -> "appearance"
        "playback-audio", "playback", "audio" -> "playback-audio"
        "library-scan", "library" -> "library-scan"
        "lyrics" -> "lyrics"
        "system", "desktop" -> "system"
        "data" -> "data"
        "about" -> "about"
        else -> "appearance"
    }
}

/** Localized display title for an R1 settings category (accepts aliases via normalization). */
fun r1SettingsCatTitle(id: String, zh: Boolean): String {
    val normalized = normalizeR1SettingsCat(id)
    return if (zh) {
        when (normalized) {
            "appearance" -> "外观"
            "playback-audio" -> "播放与音频"
            "library-scan" -> "曲库与扫描"
            "lyrics" -> "歌词"
            "system" -> "系统与集成"
            "data" -> "数据与备份"
            "about" -> "关于"
            else -> "外观"
        }
    } else {
        when (normalized) {
            "appearance" -> "Appearance"
            "playback-audio" -> "Playback & audio"
            "library-scan" -> "Library & scan"
            "lyrics" -> "Lyrics"
            "system" -> "System & integration"
            "data" -> "Data & backup"
            "about" -> "About"
            else -> "Appearance"
        }
    }
}

/**
 * Case-insensitive substring match over [fields] (label, subtitle, extra keywords).
 * A blank or whitespace-only [query] matches every item.
 */
fun settingsTextMatches(query: String, vararg fields: String): Boolean {
    val q = query.trim().lowercase()
    if (q.isEmpty()) return true
    return fields.any { it.lowercase().contains(q) }
}
