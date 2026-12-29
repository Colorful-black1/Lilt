package dev.lilt.player.data

import android.content.Context
import android.content.SharedPreferences
import androidx.core.content.edit
import dev.lilt.player.library.DEFAULT_DOWNLOAD_PATH
import dev.lilt.player.library.DownloadDestination
import dev.lilt.player.library.FLOATING_WIDTH_DEFAULT_DP
import dev.lilt.player.library.clampFloatingFontSize
import dev.lilt.player.library.clampFloatingWidthDp
import dev.lilt.player.library.normalizeR1Accent
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlin.math.roundToInt

fun normalizeRepeatMode(value: String?): String = when (value) {
    "all", "one" -> value
    else -> "off"
}

fun normalizeStatsUnit(value: String?): String = when (value) {
    "minutes", "hours" -> value
    else -> "auto"
}

fun normalizeMinPlayPercent(value: Int): Int = value.coerceIn(1, 100)

fun normalizeEqLayout(value: String?): String = if (value == "sliders") "sliders" else "faders"

/** Small, local preferences. No account and no network. */
class SettingsStore(context: Context) {
    private val prefs = context.getSharedPreferences("lilt_settings", Context.MODE_PRIVATE)

    val language: StateFlow<String> = MutableStateFlow(prefs.getString("language", "en") ?: "en")
    val theme: StateFlow<String> = MutableStateFlow(prefs.getString("theme", "dark") ?: "dark")
    val accent: StateFlow<String> =
        MutableStateFlow(normalizeR1Accent(prefs.getString("accent", "ember") ?: "ember"))
    val eqLayout: StateFlow<String> =
        MutableStateFlow(normalizeEqLayout(prefs.getString("eq_layout", "faders")))
    val themePack: StateFlow<String> =
        MutableStateFlow(prefs.getString("theme_pack", "classic") ?: "classic")
    val customThemeImage: StateFlow<String?> =
        MutableStateFlow(prefs.getString("custom_theme_image", null))
    val includeOnly: StateFlow<Boolean> = MutableStateFlow(prefs.getBoolean("include_only", false))
    val queueConflict: StateFlow<String> =
        MutableStateFlow(prefs.getString("queue_conflict", "replace") ?: "replace")
    val playbackSpeed: StateFlow<Float> = MutableStateFlow(prefs.getFloat("speed", 1f))
    val shuffle: StateFlow<Boolean> = MutableStateFlow(prefs.getBoolean("shuffle", false))
    val repeatMode: StateFlow<String> =
        MutableStateFlow(normalizeRepeatMode(prefs.getString("repeat_mode", "off")))
    val activeQueueId: StateFlow<Long> = MutableStateFlow(prefs.getLong("active_queue", -1L))
    /** Library (songs and folders) default: title ascending. */
    val librarySort: StateFlow<String> =
        MutableStateFlow(prefs.getString("library_sort", "title") ?: "title")
    val librarySortDescending: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("library_sort_desc", false))
    /** Favorites keep a separate order; default is newest favorited first. */
    val favoriteSort: StateFlow<String> =
        MutableStateFlow(prefs.getString("favorite_sort", "date_added") ?: "date_added")
    val favoriteSortDescending: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("favorite_sort_desc", true))
    /** `auto`, `minutes` or `hours`. */
    val statsUnit: StateFlow<String> =
        MutableStateFlow(normalizeStatsUnit(prefs.getString("stats_unit", "auto")))
    val previousAlways: StateFlow<Boolean> = MutableStateFlow(prefs.getBoolean("previous_always", false))
    val minPlayPercent: StateFlow<Int> =
        MutableStateFlow(normalizeMinPlayPercent(prefs.getInt("min_play_percent", 30)))
    val fadeInMs: StateFlow<Int> = MutableStateFlow(prefs.getInt("fade_in_ms", 0))
    val fadeOutMs: StateFlow<Int> = MutableStateFlow(prefs.getInt("fade_out_ms", 0))
    val sleepHours: StateFlow<Int> = MutableStateFlow(prefs.getInt("sleep_hours", 1))
    val sleepMinutes: StateFlow<Int> = MutableStateFlow(prefs.getInt("sleep_minutes", 30))
    val sleepTracks: StateFlow<Int> = MutableStateFlow(prefs.getInt("sleep_tracks", 10))
    val sleepWaitTillEnd: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("sleep_wait_end", false))
    val sleepFade: StateFlow<Boolean> = MutableStateFlow(prefs.getBoolean("sleep_fade", true))
    val rememberQueuePositions: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("remember_queue_positions", true))
    val lyricsFontSize: StateFlow<Float> =
        MutableStateFlow(prefs.getFloat("lyrics_font_size", 15f))
    val lyricsOpacity: StateFlow<Float> =
        MutableStateFlow(prefs.getFloat("lyrics_opacity", 1f))
    val visualizer: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("audio_visualizer", true))
    val floatingLyrics: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("floating_lyrics", false))
    val floatingLyricsLocked: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("floating_lyrics_locked", false))
    val floatingFontSize: StateFlow<Float> =
        MutableStateFlow(clampFloatingFontSize(prefs.getFloat("floating_font_size", 26f)))
    val floatingWidthDp: StateFlow<Int> =
        MutableStateFlow(
            clampFloatingWidthDp(prefs.getInt("floating_width_dp", FLOATING_WIDTH_DEFAULT_DP)),
        )
    val floatingPlayedColor: StateFlow<Int?> =
        MutableStateFlow(readOptionalColor("floating_played_color"))
    val floatingUnplayedColor: StateFlow<Int?> =
        MutableStateFlow(readOptionalColor("floating_unplayed_color"))
    val lockScreenPlayer: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("lock_screen_player", true))
    val onlineLyrics: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("online_lyrics", true))
    /** `auto`, `netease`, `qq` or `lrclib`. */
    val lyricsProvider: StateFlow<String> =
        MutableStateFlow(prefs.getString("lyrics_provider", "auto") ?: "auto")
    val lyricsSimplified: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("lyrics_simplified", true))
    val lyricsTranslation: StateFlow<Boolean> =
        MutableStateFlow(prefs.getBoolean("lyrics_translation", true))
    val downloadDestination: StateFlow<DownloadDestination> =
        MutableStateFlow(readDownloadDestination())

    /**
     * The overlay service and the app share one preferences file. The service
     * can close or lock the overlay itself, so the StateFlows must follow
     * external writes as well as local setters.
     */
    private val preferenceListener =
        SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
            when (key) {
                "floating_lyrics" ->
                    (floatingLyrics as MutableStateFlow).value =
                        prefs.getBoolean(key, false)
                "floating_lyrics_locked" ->
                    (floatingLyricsLocked as MutableStateFlow).value =
                        prefs.getBoolean(key, false)
                "floating_font_size" ->
                    (floatingFontSize as MutableStateFlow).value =
                        clampFloatingFontSize(prefs.getFloat(key, 26f))
                "floating_width_dp" ->
                    (floatingWidthDp as MutableStateFlow).value =
                        clampFloatingWidthDp(prefs.getInt(key, FLOATING_WIDTH_DEFAULT_DP))
                "floating_played_color" ->
                    (floatingPlayedColor as MutableStateFlow).value =
                        readOptionalColor(key)
                "floating_unplayed_color" ->
                    (floatingUnplayedColor as MutableStateFlow).value =
                        readOptionalColor(key)
                "lock_screen_player" ->
                    (lockScreenPlayer as MutableStateFlow).value =
                        prefs.getBoolean(key, true)
                "lyrics_opacity" ->
                    (lyricsOpacity as MutableStateFlow).value =
                        prefs.getFloat(key, 1f)
                "lyrics_font_size" ->
                    (lyricsFontSize as MutableStateFlow).value =
                        prefs.getFloat(key, 15f)
                "lyrics_provider" ->
                    (lyricsProvider as MutableStateFlow).value =
                        prefs.getString(key, "auto") ?: "auto"
                "lyrics_simplified" ->
                    (lyricsSimplified as MutableStateFlow).value =
                        prefs.getBoolean(key, true)
                "lyrics_translation" ->
                    (lyricsTranslation as MutableStateFlow).value =
                        prefs.getBoolean(key, true)
                "audio_visualizer" ->
                    (visualizer as MutableStateFlow).value =
                        prefs.getBoolean(key, true)
                "shuffle" ->
                    (shuffle as MutableStateFlow).value = prefs.getBoolean(key, false)
                "repeat_mode" ->
                    (repeatMode as MutableStateFlow).value =
                        normalizeRepeatMode(prefs.getString(key, "off"))
            }
        }

    init {
        prefs.registerOnSharedPreferenceChangeListener(preferenceListener)
        // Removing the AI fallback also discards its old configuration and key.
        val staleKeys = prefs.all.keys.filter { it.startsWith("ai_") }
        if (staleKeys.isNotEmpty()) {
            prefs.edit { staleKeys.forEach { remove(it) } }
        }
        runCatching {
            val secrets = context.getSharedPreferences("lilt_secrets", Context.MODE_PRIVATE)
            if (secrets.all.isNotEmpty()) secrets.edit { clear() }
        }
    }

    fun setLanguage(value: String) {
        prefs.edit { putString("language", value) }
        (language as MutableStateFlow).value = value
    }

    fun setTheme(value: String) {
        val cleaned = if (value in setOf("light", "dark", "black", "system", "day_night")) value else "dark"
        prefs.edit { putString("theme", cleaned) }
        (theme as MutableStateFlow).value = cleaned
    }

    fun setAccent(value: String) {
        val cleaned = normalizeR1Accent(value)
        prefs.edit { putString("accent", cleaned) }
        (accent as MutableStateFlow).value = cleaned
    }

    fun setEqLayout(value: String) {
        val cleaned = normalizeEqLayout(value)
        prefs.edit { putString("eq_layout", cleaned) }
        (eqLayout as MutableStateFlow).value = cleaned
    }

    fun setThemePack(value: String) {
        val cleaned = if (value in setOf("classic", "genshin", "zzz", "neon", "soft", "custom")) {
            value
        } else {
            "classic"
        }
        prefs.edit { putString("theme_pack", cleaned) }
        (themePack as MutableStateFlow).value = cleaned
    }

    fun setCustomThemeImage(value: String?) {
        prefs.edit {
            if (value == null) remove("custom_theme_image") else putString("custom_theme_image", value)
        }
        (customThemeImage as MutableStateFlow).value = value
    }

    fun setIncludeOnly(value: Boolean) {
        prefs.edit { putBoolean("include_only", value) }
        (includeOnly as MutableStateFlow).value = value
    }

    fun setQueueConflict(value: String) {
        prefs.edit { putString("queue_conflict", value) }
        (queueConflict as MutableStateFlow).value = value
    }

    fun setPlaybackSpeed(value: Float) {
        prefs.edit { putFloat("speed", value) }
        (playbackSpeed as MutableStateFlow).value = value
    }

    fun setShuffle(value: Boolean) {
        prefs.edit { putBoolean("shuffle", value) }
        (shuffle as MutableStateFlow).value = value
    }

    fun setRepeatMode(value: String) {
        val cleaned = normalizeRepeatMode(value)
        prefs.edit { putString("repeat_mode", cleaned) }
        (repeatMode as MutableStateFlow).value = cleaned
    }

    fun setActiveQueue(id: Long) {
        prefs.edit { putLong("active_queue", id) }
        (activeQueueId as MutableStateFlow).value = id
    }

    fun setLibrarySort(value: String) {
        prefs.edit { putString("library_sort", value) }
        (librarySort as MutableStateFlow).value = value
    }

    fun setLibrarySortDescending(value: Boolean) {
        prefs.edit { putBoolean("library_sort_desc", value) }
        (librarySortDescending as MutableStateFlow).value = value
    }

    fun setFavoriteSort(value: String) {
        prefs.edit { putString("favorite_sort", value) }
        (favoriteSort as MutableStateFlow).value = value
    }

    fun setFavoriteSortDescending(value: Boolean) {
        prefs.edit { putBoolean("favorite_sort_desc", value) }
        (favoriteSortDescending as MutableStateFlow).value = value
    }

    fun setStatsUnit(value: String) {
        val clean = normalizeStatsUnit(value)
        prefs.edit { putString("stats_unit", clean) }
        (statsUnit as MutableStateFlow).value = clean
    }

    /** Fade lengths are kept in 250 ms steps between off and four seconds. */
    fun setPreviousAlways(value: Boolean) {
        prefs.edit { putBoolean("previous_always", value) }
        (previousAlways as MutableStateFlow).value = value
    }

    fun setMinPlayPercent(value: Int) {
        val cleaned = normalizeMinPlayPercent(value)
        prefs.edit { putInt("min_play_percent", cleaned) }
        (minPlayPercent as MutableStateFlow).value = cleaned
    }

    fun setFadeInMs(value: Int) {
        val cleaned = ((value.coerceIn(0, 4_000) + 125) / 250) * 250
        prefs.edit { putInt("fade_in_ms", cleaned) }
        (fadeInMs as MutableStateFlow).value = cleaned
    }

    fun setFadeOutMs(value: Int) {
        val cleaned = ((value.coerceIn(0, 4_000) + 125) / 250) * 250
        prefs.edit { putInt("fade_out_ms", cleaned) }
        (fadeOutMs as MutableStateFlow).value = cleaned
    }

    fun setRememberQueuePositions(value: Boolean) {
        prefs.edit { putBoolean("remember_queue_positions", value) }
        (rememberQueuePositions as MutableStateFlow).value = value
    }

    /** Font size is kept on half-point steps between 12 and 24 sp. */
    fun setLyricsFontSize(value: Float) {
        val cleaned = ((value.coerceIn(12f, 24f) * 2f).roundToInt() / 2f)
        prefs.edit { putFloat("lyrics_font_size", cleaned) }
        (lyricsFontSize as MutableStateFlow).value = cleaned
    }

    fun setLyricsOpacity(value: Float) {
        val cleaned = value.coerceIn(0.35f, 1f)
        prefs.edit { putFloat("lyrics_opacity", cleaned) }
        (lyricsOpacity as MutableStateFlow).value = cleaned
    }

    fun setLyricsProvider(value: String) {
        val cleaned = when (value) {
            "netease", "qq", "lrclib" -> value
            else -> "auto"
        }
        prefs.edit { putString("lyrics_provider", cleaned) }
        (lyricsProvider as MutableStateFlow).value = cleaned
    }

    fun setLyricsSimplified(value: Boolean) {
        prefs.edit { putBoolean("lyrics_simplified", value) }
        (lyricsSimplified as MutableStateFlow).value = value
    }

    fun setLyricsTranslation(value: Boolean) {
        prefs.edit { putBoolean("lyrics_translation", value) }
        (lyricsTranslation as MutableStateFlow).value = value
    }

    fun setVisualizer(value: Boolean) {
        prefs.edit { putBoolean("audio_visualizer", value) }
        (visualizer as MutableStateFlow).value = value
    }

    fun setFloatingLyrics(value: Boolean) {
        prefs.edit { putBoolean("floating_lyrics", value) }
        (floatingLyrics as MutableStateFlow).value = value
    }

    fun setFloatingLyricsLocked(value: Boolean) {
        prefs.edit { putBoolean("floating_lyrics_locked", value) }
        (floatingLyricsLocked as MutableStateFlow).value = value
    }

    /** Floating sizes use half-point steps between 18 and 44 sp. */
    fun setFloatingFontSize(value: Float) {
        val cleaned = clampFloatingFontSize(value)
        prefs.edit { putFloat("floating_font_size", cleaned) }
        (floatingFontSize as MutableStateFlow).value = cleaned
    }

    fun setFloatingWidthDp(value: Int) {
        val cleaned = clampFloatingWidthDp(value)
        prefs.edit { putInt("floating_width_dp", cleaned) }
        (floatingWidthDp as MutableStateFlow).value = cleaned
    }

    fun setFloatingPlayedColor(value: Int?) {
        val cleaned = value?.let(::opaqueColor)
        prefs.edit {
            if (cleaned == null) remove("floating_played_color")
            else putInt("floating_played_color", cleaned)
        }
        (floatingPlayedColor as MutableStateFlow).value = cleaned
    }

    fun setFloatingUnplayedColor(value: Int?) {
        val cleaned = value?.let(::opaqueColor)
        prefs.edit {
            if (cleaned == null) remove("floating_unplayed_color")
            else putInt("floating_unplayed_color", cleaned)
        }
        (floatingUnplayedColor as MutableStateFlow).value = cleaned
    }

    fun setLockScreenPlayer(value: Boolean) {
        prefs.edit { putBoolean("lock_screen_player", value) }
        (lockScreenPlayer as MutableStateFlow).value = value
    }

    fun setOnlineLyrics(value: Boolean) {
        prefs.edit { putBoolean("online_lyrics", value) }
        (onlineLyrics as MutableStateFlow).value = value
    }

    fun setDownloadDestination(value: DownloadDestination) {
        val tree = value.treeUri?.trim()?.takeIf { it.isNotEmpty() }
        val path = value.path.trim().trim('/')
        val clean = DownloadDestination(
            treeUri = tree,
            path = if (tree == null) path.ifEmpty { DEFAULT_DOWNLOAD_PATH } else path,
            label = value.label.trim().ifEmpty {
                if (tree == null) path.ifEmpty { DEFAULT_DOWNLOAD_PATH } else path
            },
        )
        prefs.edit {
            if (clean.treeUri == null) remove("download_tree_uri")
            else putString("download_tree_uri", clean.treeUri)
            putString("download_path", clean.path)
            putString("download_label", clean.label)
        }
        (downloadDestination as MutableStateFlow).value = clean
    }

    private fun readDownloadDestination(): DownloadDestination {
        val tree = prefs.getString("download_tree_uri", null)?.takeIf { it.isNotBlank() }
        val path = prefs.getString("download_path", DEFAULT_DOWNLOAD_PATH)?.trim().orEmpty()
        val label = prefs.getString("download_label", null)?.trim().orEmpty()
        return if (tree == null) {
            val cleanPath = path.ifEmpty { DEFAULT_DOWNLOAD_PATH }
            DownloadDestination(treeUri = null, path = cleanPath, label = label.ifEmpty { cleanPath })
        } else {
            DownloadDestination(
                treeUri = tree,
                path = path.trim('/'),
                label = label.ifEmpty { path.ifEmpty { DEFAULT_DOWNLOAD_PATH } },
            )
        }
    }

    /** Resets lyric appearance without touching online/fetch switches. */
    fun resetLyricsAppearance() {
        prefs.edit {
            putFloat("lyrics_font_size", 15f)
            putFloat("lyrics_opacity", 1f)
            putFloat("floating_font_size", 26f)
            putInt("floating_width_dp", FLOATING_WIDTH_DEFAULT_DP)
            remove("floating_played_color")
            remove("floating_unplayed_color")
        }
        (lyricsFontSize as MutableStateFlow).value = 15f
        (lyricsOpacity as MutableStateFlow).value = 1f
        (floatingFontSize as MutableStateFlow).value = 26f
        (floatingWidthDp as MutableStateFlow).value = FLOATING_WIDTH_DEFAULT_DP
        (floatingPlayedColor as MutableStateFlow).value = null
        (floatingUnplayedColor as MutableStateFlow).value = null
    }

    fun snapshotForBackup(): BackupSettings = BackupSettings(
        language = language.value,
        theme = theme.value,
        accent = accent.value,
        themePack = themePack.value,
        includeOnly = includeOnly.value,
        queueConflict = queueConflict.value,
        playbackSpeed = playbackSpeed.value,
        shuffle = shuffle.value,
        repeatMode = repeatMode.value,
        songSort = librarySort.value,
        songSortDescending = librarySortDescending.value,
        favoriteSort = favoriteSort.value,
        favoriteSortDescending = favoriteSortDescending.value,
        statsUnit = statsUnit.value,
        previousAlways = previousAlways.value,
        minPlayPercent = minPlayPercent.value,
        fadeInMs = fadeInMs.value,
        fadeOutMs = fadeOutMs.value,
        sleepHours = sleepHours.value,
        sleepMinutes = sleepMinutes.value,
        sleepTracks = sleepTracks.value,
        sleepWaitTillEnd = sleepWaitTillEnd.value,
        sleepFade = sleepFade.value,
        rememberQueuePositions = rememberQueuePositions.value,
        lyricsFontSize = lyricsFontSize.value,
        lyricsOpacity = lyricsOpacity.value,
        visualizer = visualizer.value,
        floatingLyrics = floatingLyrics.value,
        floatingLyricsLocked = floatingLyricsLocked.value,
        floatingFontSize = floatingFontSize.value,
        floatingWidthDp = floatingWidthDp.value,
        floatingPlayedColor = floatingPlayedColor.value,
        floatingUnplayedColor = floatingUnplayedColor.value,
        lockScreenPlayer = lockScreenPlayer.value,
        onlineLyrics = onlineLyrics.value,
    )

    /** Applies typed, range-checked values from a backup through the normal setters. */
    fun restoreFromBackup(backup: BackupSettings) {
        setLanguage(backup.language)
        setTheme(backup.theme)
        setAccent(backup.accent)
        setThemePack(backup.themePack)
        setIncludeOnly(backup.includeOnly)
        setQueueConflict(backup.queueConflict)
        setPlaybackSpeed(backup.playbackSpeed)
        setShuffle(backup.shuffle)
        setRepeatMode(backup.repeatMode)
        setLibrarySort(backup.songSort)
        setLibrarySortDescending(backup.songSortDescending)
        setFavoriteSort(backup.favoriteSort)
        setFavoriteSortDescending(backup.favoriteSortDescending)
        setStatsUnit(backup.statsUnit)
        setPreviousAlways(backup.previousAlways)
        setMinPlayPercent(backup.minPlayPercent)
        setFadeInMs(backup.fadeInMs)
        setFadeOutMs(backup.fadeOutMs)
        setSleepDefaults(
            hours = backup.sleepHours,
            minutes = backup.sleepMinutes,
            tracks = backup.sleepTracks,
            waitTillEnd = backup.sleepWaitTillEnd,
            fade = backup.sleepFade,
        )
        setRememberQueuePositions(backup.rememberQueuePositions)
        setLyricsFontSize(backup.lyricsFontSize)
        setLyricsOpacity(backup.lyricsOpacity)
        setVisualizer(backup.visualizer)
        setFloatingLyrics(backup.floatingLyrics)
        setFloatingLyricsLocked(backup.floatingLyricsLocked)
        setFloatingFontSize(backup.floatingFontSize)
        setFloatingWidthDp(backup.floatingWidthDp)
        setFloatingPlayedColor(backup.floatingPlayedColor)
        setFloatingUnplayedColor(backup.floatingUnplayedColor)
        setLockScreenPlayer(backup.lockScreenPlayer)
        setOnlineLyrics(backup.onlineLyrics)
    }

    fun setSleepDefaults(
        hours: Int,
        minutes: Int,
        tracks: Int,
        waitTillEnd: Boolean,
        fade: Boolean,
    ) {
        val cleanHours = hours.coerceIn(0, 23)
        val cleanMinutes = minutes.coerceIn(0, 59)
        val cleanTracks = tracks.coerceIn(1, 99)
        prefs.edit {
            putInt("sleep_hours", cleanHours)
            putInt("sleep_minutes", cleanMinutes)
            putInt("sleep_tracks", cleanTracks)
            putBoolean("sleep_wait_end", waitTillEnd)
            putBoolean("sleep_fade", fade)
        }
        (sleepHours as MutableStateFlow).value = cleanHours
        (sleepMinutes as MutableStateFlow).value = cleanMinutes
        (sleepTracks as MutableStateFlow).value = cleanTracks
        (sleepWaitTillEnd as MutableStateFlow).value = waitTillEnd
        (sleepFade as MutableStateFlow).value = fade
    }

    private fun readOptionalColor(key: String): Int? =
        if (prefs.contains(key)) opaqueColor(prefs.getInt(key, 0)) else null

    private fun opaqueColor(value: Int): Int = value or 0xFF000000.toInt()
}
