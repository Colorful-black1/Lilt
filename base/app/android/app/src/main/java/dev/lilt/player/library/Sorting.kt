package dev.lilt.player.library

import dev.lilt.player.data.SongEntity
import dev.lilt.player.data.SongStateEntity

/** Sort keys shared by the library list and the persisted preference. */
enum class SongSort(val id: String) {
    Title("title"),
    Artist("artist"),
    Album("album"),
    Duration("duration"),
    DateAdded("date_added"),
    PlayCount("play_count"),
    LastPlayed("last_played"),
    Track("track"),
    FileName("file_name"),
    ;

    companion object {
        fun fromId(id: String, fallback: SongSort = Title): SongSort =
            entries.firstOrNull { it.id == id } ?: fallback
    }
}

/** Direction a field reads best in when it is picked for the first time. */
val SongSort.naturalDescending: Boolean
    get() = when (this) {
        SongSort.DateAdded, SongSort.PlayCount, SongSort.LastPlayed -> true
        else -> false
    }

/**
 * Tapping the active field flips its direction; tapping another field selects
 * it in its natural direction. [current] and [descending] come from the saved
 * preference, so repeated taps keep cycling without a separate direction row.
 */
fun resolveSongSort(
    current: SongSort,
    descending: Boolean,
    tapped: SongSort,
): Pair<SongSort, Boolean> =
    if (tapped == current) tapped to !descending else tapped to tapped.naturalDescending

private fun text(value: String): String = PinyinSort.sortKey(value)

/**
 * Favorite state after adding/removing. New favorites record `now`, batch
 * favorites keep the original timestamp of songs already favorited, and
 * removing clears it so favoriting again later records a fresh time.
 */
fun favoriteStateAfter(
    mediaId: Long,
    current: SongStateEntity?,
    favorite: Boolean,
    now: Long,
): SongStateEntity {
    val base = current ?: SongStateEntity(mediaId = mediaId)
    return when {
        !favorite -> base.copy(favorite = false, favoriteAt = 0L)
        base.favorite -> base
        else -> base.copy(favorite = true, favoriteAt = now)
    }
}

/**
 * Favorites created before timestamps existed have `favoriteAt == 0`; use the
 * library-added time (seconds, converted to ms) so upgrades keep their order.
 */
fun favoriteSortTime(song: SongEntity, state: SongStateEntity?): Long {
    val favoriteAt = state?.favoriteAt ?: 0L
    return if (favoriteAt > 0L) favoriteAt else song.dateAdded * 1000L
}

/**
 * Returns a new list ordered by [sort]. Ties always fall back to the title and
 * media id so repeated sorts and rescans keep a predictable order. When
 * [byFavoriteTime] is true, `DateAdded` means when the song was favorited.
 */
fun sortSongs(
    songs: List<SongEntity>,
    states: Map<Long, SongStateEntity>,
    sort: SongSort,
    descending: Boolean,
    byFavoriteTime: Boolean = false,
): List<SongEntity> {
    val comparator = when (sort) {
        SongSort.Title -> compareBy<SongEntity> { text(it.title) }
            .thenBy { text(it.artist) }
            .thenBy { text(it.album) }
        SongSort.Artist -> compareBy<SongEntity> { text(it.artist) }
            .thenBy { text(it.album) }
            .thenBy { if (it.track > 0) it.track else Int.MAX_VALUE }
            .thenBy { text(it.title) }
        SongSort.Album -> compareBy<SongEntity> { text(it.album) }
            .thenBy { if (it.track > 0) it.track else Int.MAX_VALUE }
            .thenBy { text(it.title) }
        SongSort.Duration -> compareBy<SongEntity> { it.durationMs }
        SongSort.DateAdded -> compareBy<SongEntity> {
            if (byFavoriteTime) {
                favoriteSortTime(it, states[it.mediaId])
            } else {
                it.dateAdded * 1000L
            }
        }
        SongSort.PlayCount -> compareBy<SongEntity> { states[it.mediaId]?.playCount ?: 0 }
        SongSort.LastPlayed -> compareBy<SongEntity> { states[it.mediaId]?.lastPlayedAt ?: 0L }
        SongSort.Track -> compareBy<SongEntity> { if (it.track > 0) it.track else Int.MAX_VALUE }
            .thenBy { text(it.album) }
            .thenBy { text(it.title) }
        SongSort.FileName -> compareBy<SongEntity> { text(it.displayName) }
    }.thenBy { text(it.title) }
        .thenBy { it.mediaId }

    return if (descending) songs.sortedWith(comparator.reversed()) else songs.sortedWith(comparator)
}

/** First-letter bucket used by the A-Z index strip. Han titles use pinyin. */
fun letterOf(value: String): Char = PinyinSort.initial(value)

fun letterForSong(song: SongEntity): Char = letterOf(song.title)
