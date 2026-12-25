package dev.lilt.player

import dev.lilt.player.data.FolderRuleEntity
import dev.lilt.player.data.MusicRepository
import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity
import dev.lilt.player.data.SongStateEntity
import dev.lilt.player.data.TagOverrideEntity
import dev.lilt.player.library.DEFAULT_FLOATING_PLAYED_COLOR
import dev.lilt.player.library.DEFAULT_FLOATING_UNPLAYED_COLOR
import dev.lilt.player.library.EQ_PRESETS
import dev.lilt.player.library.EqProfile
import dev.lilt.player.library.INSTRUMENTAL_LYRIC_TEXT
import dev.lilt.player.library.LibraryGroups
import dev.lilt.player.library.PreampMode
import dev.lilt.player.library.M3u
import dev.lilt.player.library.SongSort
import dev.lilt.player.library.UNKNOWN_ALBUM
import dev.lilt.player.library.UNKNOWN_ARTIST
import dev.lilt.player.library.accentArgb
import dev.lilt.player.library.activeLrcLine
import dev.lilt.player.library.balanceOffsetsDb
import dev.lilt.player.library.clampFloatingFontSize
import dev.lilt.player.library.clampFloatingWidthDp
import dev.lilt.player.library.clampLyricsOffset
import dev.lilt.player.library.favoriteStateAfter
import dev.lilt.player.library.floatingLyricCycleProgress
import dev.lilt.player.library.floatingLyricLines
import dev.lilt.player.library.floatingLyricLoopOffset
import dev.lilt.player.library.floatingLyricOffset
import dev.lilt.player.library.floatingLyricPageIndex
import dev.lilt.player.library.floatingLyricPageRanges
import dev.lilt.player.library.floatingLyricProgress
import dev.lilt.player.library.formatAdjustedTimestamp
import dev.lilt.player.library.letterOf
import dev.lilt.player.library.lyricLineProgress
import dev.lilt.player.library.widgetProgress
import dev.lilt.player.library.widgetTimeLabel
import dev.lilt.player.library.lyricsPositionMs
import dev.lilt.player.library.lyricsSeekMs
import dev.lilt.player.library.movedItem
import dev.lilt.player.library.naturalDescending
import dev.lilt.player.library.parseLrc
import dev.lilt.player.library.parseTagNumber
import dev.lilt.player.library.presetNameFor
import dev.lilt.player.library.queueStart
import dev.lilt.player.library.resolveSongSort
import dev.lilt.player.library.searchLibrary
import dev.lilt.player.library.sortSongs
import dev.lilt.player.library.withTagOverride
import dev.lilt.player.library.withTagOverrides
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LibraryTest {
    private fun song(id: Long, folder: String = "Music/Rock", title: String = "Song $id") =
        SongEntity(
            mediaId = id,
            title = title,
            artist = "Artist",
            album = "Album",
            albumId = 1,
            folder = folder,
            displayName = "track$id.mp3",
            durationMs = 185_000,
            track = 1,
            year = 2020,
            mime = "audio/mpeg",
            dateAdded = 1,
            size = 10,
            lastSeen = 1,
        )

    @Test
    fun m3uRoundTripKeepsEveryIdInOrder() {
        val songs = listOf(song(4), song(9), song(12))
        val text = M3u.write(songs)
        assertEquals(listOf(4L, 9L, 12L), M3u.parseIds(text))
        assertTrue(text.startsWith("#EXTM3U"))
        assertTrue(text.contains("#EXTINF:185,Artist - Song 4"))
    }

    @Test
    fun m3uReadsPlainPathsAndSkipsComments() {
        val text = "#EXTM3U\r\n#EXTINF:3,One\r\nlilt:7\r\n\r\ncontent://media/external/audio/media/8\r\nMusic/two.mp3"
        assertEquals(listOf(7L, 8L), M3u.parseIds(text))
        assertEquals(3, M3u.parseTargets(text).size)
    }

    @Test
    fun excludeRuleRemovesFolderAndChildrenOnly() {
        val songs = listOf(
            song(1, "Music/Rock"),
            song(2, "Music/Rock/Live"),
            song(3, "Music/Jazz"),
        )
        val visible = MusicRepository.filterSongs(
            songs,
            listOf(FolderRuleEntity("Music/Rock", "exclude")),
            onlyIncluded = false,
        )
        assertEquals(listOf(3L), visible.map { it.mediaId })
    }

    @Test
    fun includeOnlyKeepsJustTheChosenTree() {
        val songs = listOf(
            song(1, "Music/Rock"),
            song(2, "Music/Jazz/Live"),
            song(3, "Podcasts"),
        )
        val visible = MusicRepository.filterSongs(
            songs,
            listOf(FolderRuleEntity("Music/Jazz", "include")),
            onlyIncluded = true,
        )
        assertEquals(listOf(2L), visible.map { it.mediaId })
        assertFalse(visible.any { it.folder == "Podcasts" })
    }

    @Test
    fun includeOnlyWithNoRulesHidesEverything() {
        val visible = MusicRepository.filterSongs(
            listOf(song(1), song(2, "Music/Jazz")),
            emptyList(),
            onlyIncluded = true,
        )
        assertTrue(visible.isEmpty())
    }

    @Test
    fun albumsGroupByTagAndOrderTracks() {
        val songs = listOf(
            song(1, title = "Third").copy(album = "Record", artist = "Band", track = 3),
            song(2, title = "First").copy(album = "Record", artist = "Band", track = 1),
            song(3, title = "Other").copy(album = "Another", artist = "Solo", track = 1),
        )
        val albums = LibraryGroups.albums(songs)
        assertEquals(listOf("Another", "Record"), albums.map { it.name })
        val record = albums.first { it.name == "Record" }
        assertEquals(listOf("First", "Third"), record.songs.map { it.title })
        assertEquals(2, record.trackCount)
        assertEquals("Band", record.artist)
    }

    @Test
    fun artistsGroupByNameAndCountAlbums() {
        val songs = listOf(
            song(1).copy(artist = "Band", album = "One"),
            song(2).copy(artist = "Band", album = "Two"),
            song(3).copy(artist = "Solo", album = "One"),
        )
        val artists = LibraryGroups.artists(songs)
        assertEquals(listOf("Band", "Solo"), artists.map { it.name })
        assertEquals(2, artists.first().trackCount)
        assertEquals(2, artists.first().albumCount)
    }

    @Test
    fun blankTagsGetReadableFallbacks() {
        val songs = listOf(song(1).copy(artist = "", album = ""))
        assertEquals(UNKNOWN_ALBUM, LibraryGroups.albums(songs).single().name)
        assertEquals(UNKNOWN_ARTIST, LibraryGroups.artists(songs).single().name)
    }

    @Test
    fun sortByTitleSwitchesDirection() {
        val songs = listOf(
            song(1, title = "Beta"),
            song(2, title = "alpha"),
            song(3, title = "Gamma"),
        )
        val ascending = sortSongs(songs, emptyMap(), SongSort.Title, descending = false)
        assertEquals(listOf("alpha", "Beta", "Gamma"), ascending.map { it.title })
        val descending = sortSongs(songs, emptyMap(), SongSort.Title, descending = true)
        assertEquals(listOf("Gamma", "Beta", "alpha"), descending.map { it.title })
    }

    @Test
    fun sortByTitleUsesPinyinForChinese() {
        val songs = listOf(
            song(1, title = "周杰伦"),
            song(2, title = "夜曲"),
            song(3, title = "晴天"),
            song(4, title = "阿杜"),
            song(5, title = "白安"),
            song(6, title = "ABC"),
        )
        val sorted = sortSongs(songs, emptyMap(), SongSort.Title, descending = false)
        assertEquals(
            listOf("ABC", "阿杜", "白安", "晴天", "夜曲", "周杰伦"),
            sorted.map { it.title },
        )
    }

    @Test
    fun sortByPlayCountUsesUserState() {
        val songs = listOf(song(1), song(2), song(3))
        val states = mapOf(
            1L to SongStateEntity(1, playCount = 2, lastPlayedAt = 100),
            2L to SongStateEntity(2, playCount = 9, lastPlayedAt = 300),
        )
        val sorted = sortSongs(songs, states, SongSort.PlayCount, descending = true)
        assertEquals(listOf(2L, 1L, 3L), sorted.map { it.mediaId })
    }

    @Test
    fun sortByDateAddedPutsNewestFirst() {
        val songs = listOf(
            song(1).copy(dateAdded = 100),
            song(2).copy(dateAdded = 300),
            song(3).copy(dateAdded = 200),
        )
        val sorted = sortSongs(songs, emptyMap(), SongSort.DateAdded, descending = true)
        assertEquals(listOf(2L, 3L, 1L), sorted.map { it.mediaId })
    }

    @Test
    fun favoritesSortByFavoriteTimeWithLegacyFallback() {
        val songs = listOf(
            song(1).copy(dateAdded = 100),
            song(2).copy(dateAdded = 300),
            song(3).copy(dateAdded = 200),
        )
        val states = mapOf(
            1L to SongStateEntity(1, favorite = true, favoriteAt = 900_000),
            2L to SongStateEntity(2, favorite = true, favoriteAt = 0),
            3L to SongStateEntity(3, favorite = true, favoriteAt = 500_000),
        )
        val favorites = sortSongs(
            songs,
            states,
            SongSort.DateAdded,
            descending = true,
            byFavoriteTime = true,
        )
        // Legacy favorite 2 falls back to its library dateAdded (300 s).
        assertEquals(listOf(1L, 3L, 2L), favorites.map { it.mediaId })
        val library = sortSongs(songs, states, SongSort.DateAdded, descending = true)
        assertEquals(listOf(2L, 3L, 1L), library.map { it.mediaId })
    }

    @Test
    fun favoriteStateRecordsTimeOnlyWhenAdded() {
        val added = favoriteStateAfter(1, null, favorite = true, now = 1_000)
        assertTrue(added.favorite)
        assertEquals(1_000L, added.favoriteAt)

        val preserved = favoriteStateAfter(1, added, favorite = true, now = 2_000)
        assertEquals(1_000L, preserved.favoriteAt)

        val legacy = SongStateEntity(1, favorite = true, favoriteAt = 0)
        assertEquals(0L, favoriteStateAfter(1, legacy, favorite = true, now = 2_000).favoriteAt)

        val removed = favoriteStateAfter(1, preserved, favorite = false, now = 3_000)
        assertFalse(removed.favorite)
        assertEquals(0L, removed.favoriteAt)

        val readded = favoriteStateAfter(1, removed, favorite = true, now = 4_000)
        assertEquals(4_000L, readded.favoriteAt)
    }

    @Test
    fun sortFieldsKnowTheirNaturalDirection() {
        assertTrue(SongSort.DateAdded.naturalDescending)
        assertTrue(SongSort.PlayCount.naturalDescending)
        assertTrue(SongSort.LastPlayed.naturalDescending)
        assertFalse(SongSort.Title.naturalDescending)
        assertFalse(SongSort.Artist.naturalDescending)
        assertFalse(SongSort.Duration.naturalDescending)
    }

    @Test
    fun tappingTheActiveSortFlipsItsDirection() {
        assertEquals(
            SongSort.DateAdded to false,
            resolveSongSort(SongSort.DateAdded, descending = true, tapped = SongSort.DateAdded),
        )
        assertEquals(
            SongSort.Title to true,
            resolveSongSort(SongSort.Title, descending = false, tapped = SongSort.Title),
        )
    }

    @Test
    fun pickingAnotherSortUsesItsNaturalDirection() {
        assertEquals(
            SongSort.DateAdded to true,
            resolveSongSort(SongSort.Title, descending = false, tapped = SongSort.DateAdded),
        )
        assertEquals(
            SongSort.Title to false,
            resolveSongSort(SongSort.DateAdded, descending = true, tapped = SongSort.Title),
        )
    }

    @Test
    fun unknownSortIdsFallBackToLibraryTitleOrDefault() {
        assertEquals(SongSort.Title, SongSort.fromId("not-a-sort"))
        assertEquals(
            SongSort.DateAdded,
            SongSort.fromId("not-a-sort", fallback = SongSort.DateAdded),
        )
    }

    @Test
    fun letterIndexBucketsLatinAndEverythingElse() {
        assertEquals('G', letterOf("glass horizon"))
        assertEquals('A', letterOf("  Aurora"))
        assertEquals('B', letterOf("北方的风"))
        assertEquals('Q', letterOf("晴天"))
        assertEquals('Y', letterOf("《夜曲》"))
        assertEquals('Z', letterOf("周杰伦"))
        assertEquals('#', letterOf("42"))
        assertEquals('#', letterOf("   "))
    }

    @Test
    fun searchGroupsSongsAlbumsArtistsFoldersAndPlaylists() {
        val songs = listOf(
            song(1, folder = "Music/LiltTest", title = "Glass Horizon")
                .copy(artist = "Aurora Drift", album = "Demo Album"),
            song(2, folder = "Music/LiltTest", title = "Last Train")
                .copy(artist = "Night Transit", album = "Night Tracks"),
            song(3, folder = "Music/Other", title = "Northlight")
                .copy(artist = "Aurora Drift", album = "Demo Album"),
        )
        val playlists = listOf(PlaylistSummary(1, "Night list", 1, 2))

        val night = searchLibrary(songs, playlists, "night")
        assertEquals(listOf(2L), night.songs.map { it.mediaId })
        assertEquals(listOf("Night Tracks"), night.albums.map { it.name })
        assertEquals(listOf("Night Transit"), night.artists.map { it.name })
        assertEquals(listOf("Night list"), night.playlists.map { it.name })
        assertTrue(night.folders.isEmpty())

        val music = searchLibrary(songs, playlists, "music")
        assertEquals(3, music.songs.size)
        assertEquals(listOf("Music/LiltTest", "Music/Other"), music.folders.map { it.path })
        assertEquals(listOf(2, 1), music.folders.map { it.songs.size })

        assertTrue(searchLibrary(songs, playlists, "   ").isEmpty)
    }

    @Test
    fun searchSupportsPinyinInitialsMixedInputAndFileNames() {
        val tracks = listOf(song(1, title = "晴天").copy(artist = "周杰伦", album = "叶惠美", folder = "Music/华语"))
        val playlists = listOf(PlaylistSummary(1, "睡前清单", 1, 1))
        for (query in listOf("qing tian", "qt", "晴tian", "zjl", "TRACK1.MP3")) {
            assertEquals(query, listOf(1L), searchLibrary(tracks, playlists, query).songs.map { it.mediaId })
        }
        assertEquals(1, searchLibrary(tracks, playlists, "yhm").albums.size)
        assertEquals(1, searchLibrary(tracks, playlists, "zjl").artists.size)
        assertEquals(1, searchLibrary(tracks, playlists, "huayu").folders.size)
        assertEquals(1, searchLibrary(tracks, playlists, "sqqd").playlists.size)
        assertTrue(searchLibrary(tracks, playlists, "---").isEmpty)
        assertTrue(searchLibrary(tracks, playlists, "秋天").isEmpty)
        assertTrue(searchLibrary(tracks, playlists, "青田").isEmpty)
    }

    @Test
    fun searchRanksExactBeforePrefixAndSubstring() {
        val hits = searchLibrary(listOf(song(1, title = "The Night"), song(2, title = "Night Train"), song(3, title = "Night")), emptyList(), "night")
        assertEquals(listOf(3L, 2L, 1L), hits.songs.map { it.mediaId })
    }

    @Test
    fun searchRetainsAllLargeLibraryResults() {
        val tracks = (1L..10000L).map { song(it, title = "晴天 $it") }
        val started = System.nanoTime()
        val hits = searchLibrary(tracks, emptyList(), "qt")
        assertEquals(10000, hits.songs.size)
        println("Search 10000 tracks: ${(System.nanoTime() - started) / 1000000} ms")
    }

    @Test
    fun lrcParsesTimestampsFractionsAndMultipleTags() {
        val document = parseLrc(
            """
            [ar:Demo]
            [00:12.50]First line
            [00:18,250][01:02.001]Shared chorus
            [01:30]Last line
            """.trimIndent(),
        )
        assertTrue(document.timed)
        assertEquals(4, document.lines.size)
        assertFalse(document.lines.any { it.text.contains("Demo") })
        assertEquals(12_500L, document.lines[0].timeMs)
        assertEquals("First line", document.lines[0].text)
        assertEquals(18_250L, document.lines[1].timeMs)
        assertEquals(62_001L, document.lines[2].timeMs)
        assertEquals("Shared chorus", document.lines[2].text)
        assertEquals(90_000L, document.lines[3].timeMs)
    }

    @Test
    fun lrcNormalizesInstrumentalPlaceholders() {
        val variants = listOf(
            "此歌曲为没有填词的纯音乐，请您欣赏",
            "此歌曲为没有填词的纯音乐请您欣赏",
            "此歌曲为没有填词的纯音乐，请您欣赏。",
            "此歌曲为纯音乐，请您欣赏",
            "纯音乐，请欣赏",
            "纯音乐，请您欣赏",
        )
        for (raw in variants) {
            val timed = parseLrc("[00:00.00]$raw")
            assertEquals(listOf(INSTRUMENTAL_LYRIC_TEXT), timed.lines.map { it.text })
        }
        val plain = parseLrc("此歌曲为没有填词的纯音乐请您欣赏")
        assertEquals(listOf(INSTRUMENTAL_LYRIC_TEXT), plain.lines.map { it.text })
        val normal = parseLrc("[00:01.00]纯音乐很动人，请欣赏这段旋律")
        assertEquals("纯音乐很动人，请欣赏这段旋律", normal.lines.single().text)
    }

    @Test
    fun lrcKeepsPlainTextAndSortsOutOfOrderTags() {
        val plain = parseLrc("Just a line\nAnother line")
        assertFalse(plain.timed)
        assertEquals(listOf("Just a line", "Another line"), plain.lines.map { it.text })
        assertEquals(-1, activeLrcLine(plain, 30_000))

        val shuffled = parseLrc("[00:20.00]Later\n[00:05.00]Earlier")
        assertEquals(listOf("Earlier", "Later"), shuffled.lines.map { it.text })
        assertEquals(-1, activeLrcLine(shuffled, 4_999))
        assertEquals(0, activeLrcLine(shuffled, 5_000))
        assertEquals(1, activeLrcLine(shuffled, 45_000))
    }

    @Test
    fun lyricsOffsetShiftsHighlightSeekAndClamps() {
        val document = parseLrc("[00:10.00]First\n[00:20.00]Second")
        assertEquals(0, activeLrcLine(document, 10_000))
        assertEquals(-1, activeLrcLine(document, 9_000, 500))
        assertEquals(0, activeLrcLine(document, 10_500, 500))
        assertEquals(0, activeLrcLine(document, 9_500, -500))
        assertEquals(1, activeLrcLine(document, 19_500, -500))

        assertEquals(10_000L, lyricsPositionMs(10_000, 0))
        assertEquals(9_500L, lyricsPositionMs(10_000, 500))
        assertEquals(10_500L, lyricsPositionMs(10_000, -500))
        assertEquals(0L, lyricsPositionMs(1_000, 5_000))

        assertEquals(10_500L, lyricsSeekMs(10_000, 500))
        assertEquals(9_500L, lyricsSeekMs(10_000, -500))
        assertEquals(0L, lyricsSeekMs(1_000, -5_000))

        assertEquals(60_000, clampLyricsOffset(90_000))
        assertEquals(-60_000, clampLyricsOffset(-90_000))
        assertEquals(250, clampLyricsOffset(250))

        assertEquals("0:02.5", formatAdjustedTimestamp(2_500))
        assertEquals("1:05.5", formatAdjustedTimestamp(65_500))
        assertEquals("0:00.0", formatAdjustedTimestamp(-200))
    }

    @Test
    fun floatingLyricsShowNeighboursAndRespectOffset() {
        val document = parseLrc(
            "[00:05.00]First\n[00:10.00]Second\n[00:15.00]Third",
        )
        val before = floatingLyricLines(document, 1_000, 0)
        assertEquals("", before.before)
        assertEquals("First", before.active)
        assertEquals("Second", before.after)
        assertEquals(-1, before.activeIndex)

        val middle = floatingLyricLines(document, 11_000, 0)
        assertEquals("First", middle.before)
        assertEquals("Second", middle.active)
        assertEquals("Third", middle.after)
        assertEquals(1, middle.activeIndex)

        val end = floatingLyricLines(document, 60_000, 0)
        assertEquals("Second", end.before)
        assertEquals("Third", end.active)
        assertEquals("", end.after)
        assertEquals(2, end.activeIndex)

        // Positive offsets delay the highlight: 11 s position behaves like 9 s.
        val delayed = floatingLyricLines(document, 11_000, 2_500)
        assertEquals("First", delayed.active)
        assertEquals(0, delayed.activeIndex)
    }

    @Test
    fun floatingLyricsHandlePlainTextAndEmptyDocuments() {
        val plain = floatingLyricLines(parseLrc("One\nTwo\nThree"), 5_000, 0)
        assertEquals("", plain.before)
        assertEquals("One", plain.active)
        assertEquals("Two", plain.after)
        assertEquals(0, plain.activeIndex)

        val empty = floatingLyricLines(null, 0, 0)
        assertEquals("", empty.active)
        assertEquals(-1, empty.activeIndex)
    }

    @Test
    fun floatingLyricProgressWipesBetweenTimedLines() {
        val document = parseLrc(
            "[00:10.00]First\n[00:12.00]Second\n[00:14.00]Third",
        )
        assertEquals(0f, floatingLyricProgress(document, 10_000, 0), 0.001f)
        assertEquals(0.5f, floatingLyricProgress(document, 11_000, 0), 0.001f)
        assertEquals(0.5f, floatingLyricProgress(document, 12_000, 1_000), 0.001f)
        assertEquals(1f / 3f, floatingLyricProgress(document, 16_000, 0), 0.001f)
        assertEquals(1f, floatingLyricProgress(parseLrc("One\nTwo"), 9_000, 0), 0.001f)
        assertEquals(0f, floatingLyricProgress(null, 9_000, 0), 0.001f)
    }

    @Test
    fun floatingLyricDefaultColorsAreBrightGreenAndSkyBlue() {
        assertEquals(0xFF7CFC00.toInt(), DEFAULT_FLOATING_PLAYED_COLOR)
        assertEquals(0xFF87CEEB.toInt(), DEFAULT_FLOATING_UNPLAYED_COLOR)
    }

    @Test
    fun floatingLyricWidthStaysWithinConfiguredBounds() {
        assertEquals(200, clampFloatingWidthDp(80))
        assertEquals(200, clampFloatingWidthDp(200))
        assertEquals(420, clampFloatingWidthDp(420))
        assertEquals(560, clampFloatingWidthDp(560))
        assertEquals(560, clampFloatingWidthDp(900))
    }

    @Test
    fun floatingLyricOffsetFollowsProgressOnlyWhenTextOverflows() {
        assertEquals(0f, floatingLyricOffset(240f, 360f, 0.5f), 0.001f)
        assertEquals(0f, floatingLyricOffset(360f, 360f, 1f), 0.001f)
        assertEquals(0f, floatingLyricOffset(800f, 300f, 0f), 0.001f)
        assertEquals(250f, floatingLyricOffset(800f, 300f, 0.5f), 0.001f)
        assertEquals(500f, floatingLyricOffset(800f, 300f, 1f), 0.001f)
        assertEquals(500f, floatingLyricOffset(800f, 300f, 2f), 0.001f)
        assertEquals(0f, floatingLyricOffset(800f, 300f, -1f), 0.001f)
    }

    @Test
    fun untimedFloatingLyricsLoopWithHoldsAndPauseNaturally() {
        // 100 px at 50 px/s takes two seconds; one-second holds make a 4 s cycle.
        assertEquals(0f, floatingLyricLoopOffset(100f, 0, 50f, 1_000L), 0.001f)
        assertEquals(0f, floatingLyricLoopOffset(100f, 500, 50f, 1_000L), 0.001f)
        assertEquals(25f, floatingLyricLoopOffset(100f, 1_500, 50f, 1_000L), 0.001f)
        assertEquals(100f, floatingLyricLoopOffset(100f, 3_000, 50f, 1_000L), 0.001f)
        assertEquals(100f, floatingLyricLoopOffset(100f, 3_500, 50f, 1_000L), 0.001f)
        assertEquals(0f, floatingLyricLoopOffset(100f, 4_000, 50f, 1_000L), 0.001f)
        assertEquals(25f, floatingLyricLoopOffset(100f, 5_500, 50f, 1_000L), 0.001f)
        assertEquals(0f, floatingLyricLoopOffset(0f, 1_500, 50f, 1_000L), 0.001f)
    }

    @Test
    fun floatingLyricPagesPreferWordBreaksAndFallbackToClusters() {
        val measureTenPerChar: (Int, Int) -> Float = { start, end -> (end - start) * 10f }
        val wordPages = floatingLyricPageRanges(
            length = 12,
            viewportWidth = 50f,
            preferredBreaks = listOf(4, 8),
            fallbackBreaks = (1 until 12).toList(),
            measure = measureTenPerChar,
        )
        assertEquals(listOf(0 until 4, 4 until 8, 8 until 12), wordPages)

        val splitWord = floatingLyricPageRanges(
            length = 10,
            viewportWidth = 40f,
            preferredBreaks = listOf(10),
            fallbackBreaks = (1 until 10).toList(),
            measure = measureTenPerChar,
        )
        assertEquals(listOf(0 until 4, 4 until 8, 8 until 10), splitWord)
        assertEquals(emptyList<IntRange>(), floatingLyricPageRanges(0, 40f, emptyList(), emptyList(), measureTenPerChar))
    }

    @Test
    fun untimedFloatingLyricsPagesAdvanceWithPlaybackPosition() {
        assertEquals(0f, floatingLyricCycleProgress(0L), 0.001f)
        assertEquals(0.25f, floatingLyricCycleProgress(3_000L), 0.001f)
        assertEquals(0.5f, floatingLyricCycleProgress(6_000L), 0.001f)
        assertEquals(0f, floatingLyricCycleProgress(12_000L), 0.001f)
        assertEquals(0.25f, floatingLyricCycleProgress(15_000L), 0.001f)
    }

    @Test
    fun floatingLyricPageIndexSplitsProgressByPageWidth() {
        val widths = listOf(40f, 60f, 100f)
        assertEquals(0, floatingLyricPageIndex(widths, 0f))
        assertEquals(0, floatingLyricPageIndex(widths, 0.19f))
        assertEquals(1, floatingLyricPageIndex(widths, 0.2f))
        assertEquals(1, floatingLyricPageIndex(widths, 0.49f))
        assertEquals(2, floatingLyricPageIndex(widths, 0.5f))
        assertEquals(2, floatingLyricPageIndex(widths, 1f))
        assertEquals(0, floatingLyricPageIndex(emptyList(), 0.5f))
    }

    @Test
    fun lyricLineProgressCanTargetTheActiveLineInAnyPlayerSurface() {
        val document = parseLrc(
            "[00:10.00]First\n[00:12.00]Second\n[00:14.00]Third",
        )
        assertEquals(0.25f, lyricLineProgress(document, 0, 10_500, 0), 0.001f)
        assertEquals(0.5f, lyricLineProgress(document, 1, 13_000, 0), 0.001f)
        assertEquals(0.5f, lyricLineProgress(document, 1, 14_000, 1_000), 0.001f)
        assertEquals(1f, lyricLineProgress(parseLrc("One\nTwo"), 0, 9_000, 0), 0.001f)
        assertEquals(0f, lyricLineProgress(document, -1, 9_000, 0), 0.001f)
    }

    @Test
    fun floatingSizeUsesHalfStepsAndStaysInRange() {
        assertEquals(18f, clampFloatingFontSize(10f))
        assertEquals(26f, clampFloatingFontSize(26f))
        assertEquals(26.5f, clampFloatingFontSize(26.26f))
        assertEquals(44f, clampFloatingFontSize(99f))
    }

    @Test
    fun widgetProgressAndTimeLabelsStayBounded() {
        assertEquals(0, widgetProgress(0, 10_000))
        assertEquals(500, widgetProgress(5_000, 10_000))
        assertEquals(1000, widgetProgress(11_000, 10_000))
        assertEquals(0, widgetProgress(1_000, 0))

        assertEquals("1:23 / 4:05", widgetTimeLabel(83_000, 245_000))
        assertEquals("1:00:00 / 1:05:00", widgetTimeLabel(3_600_000, 3_900_000))
        assertEquals("", widgetTimeLabel(0, 0))
    }

    @Test
    fun accentIdsMapToNativeOverlayColors() {
        assertEquals(0xFFEAA574.toInt(), accentArgb("ember"))
        assertEquals(0xFF8ECDB4.toInt(), accentArgb("sage"))
        assertEquals(0xFFEAA574.toInt(), accentArgb("missing"))
        assertEquals(0xFF86ABEE.toInt(), accentArgb("sky"))
        assertEquals(0xFF86ABEE.toInt(), accentArgb("cobalt"))
        assertEquals(0xFFDEBB6E.toInt(), accentArgb("gold"))
        assertEquals(0xFFB4A4F4.toInt(), accentArgb("violet"))
        assertEquals(0xFFB7532E.toInt(), accentArgb("ember", dark = false))
    }

    @Test
    fun eqPreampModesAndHeadroomSuggestionMatchDesktop() {
        val flat = EqProfile()
        assertEquals(0f, flat.preampDb(), 0.001f)
        assertEquals(-6f, flat.copy(preampMode = PreampMode.Headroom).preampDb(), 0.001f)
        assertEquals(2f, flat.copy(preampMode = PreampMode.Boost).preampDb(), 0.001f)
        assertNull(flat.suggestedHeadroomDb())

        val loud = flat.copy(
            gains = listOf(12f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f),
            bass = 0.5f,
        )
        assertEquals(13.5f, loud.suggestedHeadroomDb()!!, 0.01f)
    }

    @Test
    fun eqProfileStorageRoundTripKeepsEveryField() {
        val source = EqProfile(
            enabled = false,
            gains = listOf(1f, -2f, 3f, -4f, 5f, -6f, 7f, -8f, 9f, -10f),
            preset = "Rock",
            preampMode = PreampMode.Headroom,
            headroomDb = 8f,
            boostDb = 4f,
            bass = 0.4f,
            virtualizer = 0.7f,
            balance = 130f,
        )
        val restored = EqProfile.decode(source.encode())
        assertEquals(source, restored)
        assertNull(EqProfile.decode("broken"))
        assertNull(EqProfile.decode(null))
    }

    @Test
    fun eqBalanceKeepsOneChannelAndAttenuatesTheOther() {
        val center = balanceOffsetsDb(100f)
        assertEquals(0f, center.first, 0.01f)
        assertEquals(0f, center.second, 0.01f)
        val left = balanceOffsetsDb(0f)
        assertEquals(0f, left.first, 0.01f)
        assertTrue(left.second < -59f)
        val right = balanceOffsetsDb(200f)
        assertTrue(right.first < -59f)
        assertEquals(0f, right.second, 0.01f)
    }

    @Test
    fun eqPresetsKeepTheDesktopTwentyTwoCurves() {
        assertEquals(22, EQ_PRESETS.size)
        assertEquals(
            listOf(5.80f, 3.20f, 1.30f, -3f, -2.30f, 2.30f, 3.60f, 5.80f, 5.80f, 5.80f),
            EQ_PRESETS["Rock"],
        )
        assertEquals("Rock", presetNameFor(EQ_PRESETS.getValue("Rock")))
        assertEquals("Custom", presetNameFor(listOf(9f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f)))
    }

    @Test
    fun tagOverrideReplacesDisplayFieldsAndKeepsScanFields() {
        val original = song(7)
        val override = TagOverrideEntity(
            mediaId = 7,
            title = "New title",
            artist = "New artist",
            album = "New album",
            year = 2024,
            track = 5,
            updatedAt = 1,
        )
        val merged = original.withTagOverride(override)
        assertEquals("New title", merged.title)
        assertEquals("New artist", merged.artist)
        assertEquals("New album", merged.album)
        assertEquals(2024, merged.year)
        assertEquals(5, merged.track)
        assertEquals(original.albumId, merged.albumId)
        assertEquals(original.folder, merged.folder)
        assertEquals(original.durationMs, merged.durationMs)
        assertEquals(original, original.withTagOverride(null))
    }

    @Test
    fun tagOverrideBlanksFallBackAndListMappingWorks() {
        val original = song(1)
        val partial = TagOverrideEntity(1, "", "", "", 0, 0, 1)
        assertEquals(original, original.withTagOverride(partial))
        val mapped = listOf(original, song(2)).withTagOverrides(
            mapOf(1L to partial.copy(title = "One")),
        )
        assertEquals("One", mapped[0].title)
        assertEquals("Song 2", mapped[1].title)
    }

    @Test
    fun tagNumberParserAcceptsBlankAndRejectsInvalidValues() {
        assertEquals(0, parseTagNumber(" ")!!)
        assertEquals(2024, parseTagNumber(" 2024 ")!!)
        assertNull(parseTagNumber("-1"))
        assertNull(parseTagNumber("abc"))
        assertNull(parseTagNumber("999999999999"))
    }

    @Test
    fun movedItemReordersAndIgnoresInvalidPositions() {
        val source = listOf("A", "B", "C", "D")
        assertEquals(listOf("B", "A", "C", "D"), movedItem(source, 0, 1))
        assertEquals(listOf("A", "C", "D", "B"), movedItem(source, 1, 3))
        assertEquals(source, movedItem(source, 2, 2))
        assertEquals(source, movedItem(source, -1, 3))
        assertEquals(source, movedItem(source, 0, 4))
        assertEquals(emptyList<String>(), movedItem<String>(emptyList(), 0, 0))
    }

    @Test
    fun queueStartResumesClampsOrResets() {
        val resumed = queueStart(4, 61_000, songCount = 9, remember = true)
        assertEquals(4, resumed.index)
        assertEquals(61_000L, resumed.positionMs)

        val forgotten = queueStart(4, 61_000, songCount = 9, remember = false)
        assertEquals(0, forgotten.index)
        assertEquals(0L, forgotten.positionMs)

        val stale = queueStart(12, 61_000, songCount = 9, remember = true)
        assertEquals(0, stale.index)
        assertEquals(0L, stale.positionMs)

        val empty = queueStart(0, 1_000, songCount = 0, remember = true)
        assertEquals(0, empty.index)
        assertEquals(0L, empty.positionMs)
    }
}
