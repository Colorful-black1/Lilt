package dev.lilt.player.data

import androidx.room.ColumnInfo
import androidx.room.Entity
import androidx.room.Index
import androidx.room.PrimaryKey

@Entity(tableName = "songs", indices = [Index("folder"), Index("albumId")])
data class SongEntity(
    @PrimaryKey val mediaId: Long,
    val title: String,
    val artist: String,
    val album: String,
    val albumId: Long,
    val folder: String,
    val displayName: String,
    val durationMs: Long,
    val track: Int,
    val year: Int,
    val mime: String,
    val dateAdded: Long,
    val size: Long,
    val lastSeen: Long,
) {
    val contentUri: String
        get() = "content://media/external/audio/media/$mediaId"

    val artworkUri: String?
        get() = if (albumId > 0) "content://media/external/audio/albumart/$albumId" else null
}

/**
 * Last-known metadata for a track that disappeared from MediaStore. Scans
 * delete stale rows from `songs` but keep this snapshot so the missing-files
 * screen can name the track and reconnect it to a new media id.
 */
@Entity(tableName = "missing_songs")
data class MissingSongEntity(
    @PrimaryKey val mediaId: Long,
    val title: String,
    val artist: String,
    val album: String,
    val folder: String,
    val displayName: String,
    val durationMs: Long,
    val lastSeen: Long,
)

@Entity(tableName = "playlists")
data class PlaylistEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val name: String,
    val createdAt: Long,
)

@Entity(tableName = "playlist_songs", primaryKeys = ["playlistId", "mediaId"])
data class PlaylistSongEntity(
    val playlistId: Long,
    val mediaId: Long,
    val position: Int,
)

@Entity(tableName = "queues")
data class QueueEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val name: String,
    val createdAt: Long,
    @ColumnInfo(defaultValue = "0") val lastIndex: Int = 0,
    @ColumnInfo(defaultValue = "0") val lastPositionMs: Long = 0,
)

@Entity(tableName = "queue_songs", primaryKeys = ["queueId", "mediaId"])
data class QueueSongEntity(
    val queueId: Long,
    val mediaId: Long,
    val position: Int,
)

@Entity(tableName = "history")
data class HistoryEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val mediaId: Long,
    val playedAt: Long,
)

/**
 * User-owned state for a scanned song. Kept separate from [SongEntity] because
 * MediaStore scans replace the songs table; favourites and play counts must not
 * be wiped by a rescan.
 */
@Entity(tableName = "song_state")
data class SongStateEntity(
    @PrimaryKey val mediaId: Long,
    val favorite: Boolean = false,
    val playCount: Int = 0,
    val lastPlayedAt: Long = 0,
    /** Epoch milliseconds when the song was added to favorites; 0 = legacy unknown. */
    val favoriteAt: Long = 0,
)

/** Listening time in whole seconds, keyed by a local `YYYY-MM-DD` day. */
@Entity(tableName = "listen_daily")
data class ListenDailyEntity(
    @PrimaryKey val day: String,
    val seconds: Long = 0,
)

/**
 * Non-destructive user tag overrides. The scanned [SongEntity] row remains the
 * source of truth for the media file; display and playback use these values
 * when present, and deleting a row restores the scanned tags.
 */
@Entity(tableName = "tag_overrides")
data class TagOverrideEntity(
    @PrimaryKey val mediaId: Long,
    val title: String,
    val artist: String,
    val album: String,
    val year: Int,
    val track: Int,
    val updatedAt: Long,
)

@Entity(
    tableName = "bookmarks",
    indices = [Index(value = ["mediaId", "positionMs"], unique = true)],
)
data class BookmarkEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val mediaId: Long,
    val positionMs: Long,
    val note: String,
    val createdAt: Long,
)

@Entity(tableName = "search_history")
data class SearchHistoryEntity(
    @PrimaryKey val query: String,
    val searchedAt: Long,
)

/** User-entered or imported LRC/plain lyrics. Kept apart from scan data. */
@Entity(tableName = "lyrics")
data class LyricsEntity(
    @PrimaryKey val mediaId: Long,
    val text: String,
    /** Positive values delay the lyrics; line `t` lights up at `t + offsetMs`. */
    val offsetMs: Int = 0,
    /** `local`, `lrclib`, `ai` or `user`; see `LyricsSource`. */
    @ColumnInfo(defaultValue = "'local'") val source: String = "local",
    /** Online service that produced the text: `netease`, `qq` or `lrclib`. */
    @ColumnInfo(defaultValue = "''") val provider: String = "",
    /** Unix ms when online lyrics were applied; zero for local text. */
    @ColumnInfo(defaultValue = "0") val fetchedAt: Long = 0,
    val updatedAt: Long,
)

/**
 * Cached outcome of an online lookup. Lyrics themselves live in `lyrics`; this
 * table keeps the negative/ambiguous state so a miss is not retried on every
 * play, and records that the user explicitly cleared this song's lyrics.
 */
@Entity(tableName = "lyrics_fetch_state")
data class LyricsFetchEntity(
    @PrimaryKey val mediaId: Long,
    val status: String,
    val lastAttemptAt: Long,
    val nextRetryAt: Long,
    val candidateCount: Int = 0,
    /** Full candidate records as JSON, only for `ambiguous`. */
    val candidates: String = "",
    val error: String = "",
    val autoDisabled: Boolean = false,
)

object LyricsFetchStatus {
    const val IDLE = "idle"
    const val FETCHING = "fetching"
    const val NOT_FOUND = "not_found"
    const val INSTRUMENTAL = "instrumental"
    const val AMBIGUOUS = "ambiguous"
    const val ERROR = "error"
    const val READY = "ready"
}

@Entity(tableName = "folder_rules")
data class FolderRuleEntity(
    @PrimaryKey val path: String,
    val kind: String,
)

/**
 * Tracks removed from the library without deleting their files. Scans skip
 * these entries so automatic MediaStore refreshes cannot add them back until
 * the user restores removed songs.
 */
@Entity(tableName = "removed_songs", primaryKeys = ["folder", "displayName"])
data class RemovedSongEntity(
    val folder: String,
    val displayName: String,
    val removedAt: Long,
)

data class PlaylistSummary(
    val id: Long,
    val name: String,
    val createdAt: Long,
    val songCount: Int,
    val coverAlbumId: Long = -1L,
)

data class PlaylistMatch(
    val playlistId: Long,
    val matched: Int,
)

data class QueueSummary(
    val id: Long,
    val name: String,
    val createdAt: Long,
    val songCount: Int,
    val lastIndex: Int = 0,
    val lastPositionMs: Long = 0,
)
