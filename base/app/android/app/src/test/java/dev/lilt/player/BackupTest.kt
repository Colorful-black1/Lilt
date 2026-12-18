package dev.lilt.player

import dev.lilt.player.data.BackupBookmark
import dev.lilt.player.data.BackupEq
import dev.lilt.player.data.BackupHistory
import dev.lilt.player.data.BackupListenDay
import dev.lilt.player.data.BackupLyrics
import dev.lilt.player.data.BackupPlaylist
import dev.lilt.player.data.BackupQueue
import dev.lilt.player.data.BackupRule
import dev.lilt.player.data.BackupSearch
import dev.lilt.player.data.BackupSettings
import dev.lilt.player.data.BackupSongRef
import dev.lilt.player.data.BackupSongState
import dev.lilt.player.data.BackupTag
import dev.lilt.player.data.LiltBackup
import dev.lilt.player.data.SongEntity
import dev.lilt.player.data.resolveBackupSongIds
import dev.lilt.player.data.toProfile
import dev.lilt.player.data.unresolvedCount
import dev.lilt.player.library.EQ_BANDS
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class BackupTest {
    private fun song(id: Long, title: String = "Glass Horizon"): SongEntity = SongEntity(
        mediaId = id,
        title = title,
        artist = "Aurora Drift",
        album = "Demo Album",
        albumId = 7,
        folder = "Music/LiltTest",
        displayName = "01 - $title.mp3",
        durationMs = 20_088,
        track = 1,
        year = 2026,
        mime = "audio/mpeg",
        dateAdded = 1,
        size = 2,
        lastSeen = 3,
    )

    private fun sampleBackup(): LiltBackup = LiltBackup(
        created = 1_700_000_000_000,
        songs = listOf(
            BackupSongRef(17, "Glass Horizon", "Aurora Drift", "Demo Album", "Music/LiltTest", "01 - Glass Horizon.mp3", 20_088),
            BackupSongRef(18, "Soft Static", "Aurora Drift", "Demo Album", "Music/LiltTest", "02 - Soft Static.mp3", 18_064),
        ),
        playlists = listOf(BackupPlaylist("Night list", 10, listOf(18, 17))),
        queues = listOf(BackupQueue("Evening", 20, 1, 12_500, listOf(17, 18))),
        activeQueueIndex = 0,
        songStates = listOf(BackupSongState(17, true, 4, 123, 456)),
        listenDays = listOf(BackupListenDay("2026-11-27", 540)),
        history = listOf(BackupHistory(17, 124)),
        bookmarks = listOf(BackupBookmark(17, 8_000, "Chorus", 125)),
        lyrics = listOf(BackupLyrics(17, "[00:01.00]First light", 250, 126)),
        tags = listOf(BackupTag(17, "Glass", "Aurora", "Demo", 2026, 1, 127)),
        rules = listOf(BackupRule("Music/LiltTest", "include")),
        searches = listOf(BackupSearch("glass", 128)),
        settings = BackupSettings(
            language = "zh",
            theme = "dark",
            accent = "sage",
            includeOnly = true,
            playbackSpeed = 1.25f,
            shuffle = true,
            repeatMode = "one",
            statsUnit = "hours",
            previousAlways = true,
            minPlayPercent = 50,
            fadeInMs = 750,
            floatingFontSize = 31.5f,
            floatingWidthDp = 420,
            floatingPlayedColor = 0xFF12AB34.toInt(),
            floatingUnplayedColor = 0xFFF0E6DC.toInt(),
            visualizer = false,
            lockScreenPlayer = false,
        ),
        eq = BackupEq(
            enabled = true,
            gains = List(EQ_BANDS) { index -> index.toFloat() },
            preampMode = "headroom",
            headroomDb = 7f,
            perDevice = false,
        ),
    )

    @Test
    fun backupJsonRoundTripKeepsEverything() {
        val original = sampleBackup()
        val decoded = LiltBackup.decode(original.encode())

        assertEquals(LiltBackup.PLATFORM, decoded.platform)
        assertEquals(1_700_000_000_000, decoded.created)
        assertEquals(2, decoded.songs.size)
        assertEquals(listOf(18L, 17L), decoded.playlists.single().songs)
        assertEquals(12_500L, decoded.queues.single().lastPositionMs)
        assertEquals(0, decoded.activeQueueIndex)
        assertTrue(decoded.songStates.single().favorite)
        assertEquals(456L, decoded.songStates.single().favoriteAt)
        assertEquals("title", decoded.settings.songSort)
        assertFalse(decoded.settings.songSortDescending)
        assertEquals("date_added", decoded.settings.favoriteSort)
        assertTrue(decoded.settings.favoriteSortDescending)
        assertEquals(540L, decoded.listenDays.single().seconds)
        assertEquals("Chorus", decoded.bookmarks.single().note)
        assertEquals(250, decoded.lyrics.single().offsetMs)
        assertEquals("Glass", decoded.tags.single().title)
        assertEquals("Music/LiltTest", decoded.rules.single().path)
        assertEquals("glass", decoded.searches.single().query)
        assertEquals("zh", decoded.settings.language)
        assertEquals(1.25f, decoded.settings.playbackSpeed, 0.001f)
        assertTrue(decoded.settings.shuffle)
        assertEquals("one", decoded.settings.repeatMode)
        assertEquals("hours", decoded.settings.statsUnit)
        assertTrue(decoded.settings.previousAlways)
        assertEquals(50, decoded.settings.minPlayPercent)
        assertEquals(31.5f, decoded.settings.floatingFontSize, 0.001f)
        assertEquals(420, decoded.settings.floatingWidthDp)
        assertEquals(0xFF12AB34.toInt(), decoded.settings.floatingPlayedColor)
        assertEquals(0xFFF0E6DC.toInt(), decoded.settings.floatingUnplayedColor)
        assertFalse(decoded.settings.visualizer)
        assertFalse(decoded.settings.lockScreenPlayer)
        assertEquals("headroom", decoded.eq?.preampMode)
        assertFalse(decoded.eq?.perDevice ?: true)
    }

    @Test
    fun olderBackupDefaultsToRestartAfterTenSeconds() {
        val json = JSONObject(sampleBackup().encode())
        json.getJSONObject("settings").remove("previousAlways")
        assertFalse(LiltBackup.decode(json.toString()).settings.previousAlways)
    }

    @Test
    fun olderBackupDefaultsPlayCountThresholdToThirtyPercent() {
        val json = JSONObject(sampleBackup().encode())
        json.getJSONObject("settings").remove("minPlayPercent")
        assertEquals(30, LiltBackup.decode(json.toString()).settings.minPlayPercent)
    }

    @Test
    fun olderBackupDefaultsFloatingWidthToFullSize() {
        val json = JSONObject(sampleBackup().encode())
        json.getJSONObject("settings").remove("floatingWidthDp")
        assertEquals(560, LiltBackup.decode(json.toString()).settings.floatingWidthDp)
    }

    @Test
    fun legacyAiSettingsDecodeButNewBackupsDoNotWriteThem() {
        val encoded = sampleBackup().encode()
        assertFalse(encoded.contains("aiProvider"))
        val json = JSONObject(encoded)
        json.getJSONObject("settings").apply {
            put("aiProvider", "kimi")
            put("aiBaseUrl", "https://api.moonshot.cn/v1")
            put("aiModel", "kimi-k2.5")
        }
        val decoded = LiltBackup.decode(json.toString())
        assertEquals("glass", decoded.searches.single().query)
        assertEquals(31.5f, decoded.settings.floatingFontSize, 0.001f)
        assertFalse(decoded.encode().contains("aiModel"))
    }

    @Test
    fun floatingWidthIsClampedDuringDecode() {
        val low = JSONObject(sampleBackup().encode())
        low.getJSONObject("settings").put("floatingWidthDp", 40)
        assertEquals(200, LiltBackup.decode(low.toString()).settings.floatingWidthDp)

        val high = JSONObject(sampleBackup().encode())
        high.getJSONObject("settings").put("floatingWidthDp", 9_999)
        assertEquals(560, LiltBackup.decode(high.toString()).settings.floatingWidthDp)
    }

    @Test
    fun backupRoundTripKeepsIndependentLibraryAndFavoriteSorts() {
        val backup = sampleBackup().copy(
            settings = sampleBackup().settings.copy(
                songSort = "artist",
                songSortDescending = true,
                favoriteSort = "play_count",
                favoriteSortDescending = false,
            ),
        )
        val decoded = LiltBackup.decode(backup.encode())
        assertEquals("artist", decoded.settings.songSort)
        assertTrue(decoded.settings.songSortDescending)
        assertEquals("play_count", decoded.settings.favoriteSort)
        assertFalse(decoded.settings.favoriteSortDescending)
    }

    @Test
    fun olderBackupIgnoresSharedSortAndUsesIndependentDefaults() {
        val json = JSONObject(sampleBackup().encode())
        val settings = json.getJSONObject("settings")
        settings.put("songSort", "date_added")
        settings.put("songSortDescending", true)
        settings.remove("favoriteSort")
        settings.remove("favoriteSortDescending")
        val decoded = LiltBackup.decode(json.toString()).settings
        assertEquals("title", decoded.songSort)
        assertFalse(decoded.songSortDescending)
        assertEquals("date_added", decoded.favoriteSort)
        assertTrue(decoded.favoriteSortDescending)
    }

    @Test
    fun olderBackupDefaultsFavoriteTimeToUnknown() {
        val json = JSONObject(sampleBackup().encode())
        json.getJSONArray("songStates").getJSONObject(0).remove("favoriteAt")
        val decoded = LiltBackup.decode(json.toString())
        assertTrue(decoded.songStates.single().favorite)
        assertEquals(0L, decoded.songStates.single().favoriteAt)
    }

    @Test
    fun backupRejectsOtherPlatformsAndFormats() {
        val android = sampleBackup().encode()
        try {
            LiltBackup.decode(android.replace("\"platform\": \"android\"", "\"platform\": \"pc\""))
            fail("a desktop backup should not restore on Android")
        } catch (error: IllegalArgumentException) {
            assertTrue(error.message.orEmpty().contains("computer"))
        }
        try {
            LiltBackup.decode(android.replace("\"format\": 1", "\"format\": 9"))
            fail("unknown formats must be rejected")
        } catch (error: IllegalArgumentException) {
            assertTrue(error.message.orEmpty().contains("format 9"))
        }
    }

    @Test
    fun invalidSettingsAreClampedDuringDecode() {
        val backup = sampleBackup().copy(
            settings = BackupSettings(
                playbackSpeed = 9f,
                repeatMode = "shuffle-ish",
                lyricsFontSize = 99f,
                fadeInMs = 99_999,
                minPlayPercent = 999,
                floatingFontSize = 2f,
            ),
        )
        val decoded = LiltBackup.decode(backup.encode())
        assertEquals(3f, decoded.settings.playbackSpeed, 0.001f)
        assertEquals("off", decoded.settings.repeatMode)
        assertEquals(24f, decoded.settings.lyricsFontSize, 0.001f)
        assertEquals(4_000, decoded.settings.fadeInMs)
        assertEquals(100, decoded.settings.minPlayPercent)
        assertEquals(18f, decoded.settings.floatingFontSize, 0.001f)
    }

    @Test
    fun songReferencesResolveByIdThenFileThenMetadata() {
        val backup = sampleBackup().copy(
            songs = listOf(
                BackupSongRef(17, "Glass Horizon", "Aurora Drift", "Demo Album", "Music/LiltTest", "01 - Glass Horizon.mp3", 20_088),
                BackupSongRef(99, "Soft Static", "Aurora Drift", "Demo Album", "Music/LiltTest", "02 - Soft Static.mp3", 18_064),
                BackupSongRef(55, "Northlight", "Aurora Drift", "Demo Album", "Elsewhere", "other.mp3", 16_000),
                BackupSongRef(44, "Missing", "Nobody", "None", "Elsewhere", "missing.mp3", 9_000),
            ),
        )
        val current = listOf(
            song(17),
            song(18, "Soft Static").copy(
                displayName = "02 - Soft Static.mp3",
                durationMs = 18_064,
            ),
            song(19, "Northlight").copy(durationMs = 16_000),
        )
        val resolved = resolveBackupSongIds(backup, current)
        assertEquals(17L, resolved[17])
        assertEquals(18L, resolved[99])
        assertEquals(19L, resolved[55])
        assertFalse(resolved.containsKey(44))
        assertEquals(1, unresolvedCount(backup, resolved))
    }

    @Test
    fun ambiguousMetadataIsNotGuessed() {
        val backup = sampleBackup().copy(
            songs = listOf(
                BackupSongRef(1, "Same", "Artist", "Album", "", "x.mp3", 10_000),
            ),
        )
        val current = listOf(
            song(2, "Same").copy(displayName = "a.mp3"),
            song(3, "Same").copy(displayName = "b.mp3"),
        )
        assertTrue(resolveBackupSongIds(backup, current).isEmpty())
    }

    @Test
    fun previewCountsWhatTheDialogShows() {
        val preview = sampleBackup().preview()
        assertEquals(2, preview.songs)
        assertEquals(1, preview.playlists)
        assertEquals(1, preview.queues)
        assertEquals(1, preview.favorites)
        assertEquals(1, preview.lyrics)
        assertEquals(1, preview.bookmarks)
        assertTrue(preview.settings)
    }

    @Test
    fun eqBackupBecomesARunnableProfile() {
        val profile = sampleBackup().eq!!.toProfile()
        assertEquals(EQ_BANDS, profile.gains.size)
        assertEquals("headroom", profile.preampMode.id)
        assertEquals(7f, profile.headroomDb, 0.001f)
        assertNotEquals("off", profile.preampMode.id)
    }
}
