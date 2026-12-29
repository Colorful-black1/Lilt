package dev.lilt.player.data

import androidx.room.Dao
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import androidx.room.Transaction
import kotlinx.coroutines.flow.Flow

@Dao
interface MusicDao {
    @Query("SELECT * FROM songs ORDER BY title COLLATE NOCASE")
    fun observeSongs(): Flow<List<SongEntity>>

    @Query("SELECT * FROM songs WHERE mediaId = :id")
    suspend fun song(id: Long): SongEntity?

    @Query("SELECT * FROM songs WHERE mediaId IN (:ids)")
    suspend fun songsById(ids: List<Long>): List<SongEntity>

    @Query("SELECT * FROM songs")
    suspend fun allSongs(): List<SongEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsertSongs(songs: List<SongEntity>)

    @Query("DELETE FROM songs WHERE lastSeen != :token")
    suspend fun deleteStale(token: Long)

    @Query("SELECT * FROM songs WHERE lastSeen != :token")
    suspend fun staleSongs(token: Long): List<SongEntity>

    @Query("SELECT * FROM missing_songs ORDER BY title COLLATE NOCASE")
    suspend fun allMissing(): List<MissingSongEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsertMissingSongs(songs: List<MissingSongEntity>)

    @Query("DELETE FROM missing_songs WHERE mediaId = :mediaId")
    suspend fun deleteMissing(mediaId: Long)

    @Query("DELETE FROM missing_songs WHERE mediaId IN (:mediaIds)")
    suspend fun deleteMissing(mediaIds: List<Long>)

    @Query("DELETE FROM songs WHERE mediaId = :mediaId")
    suspend fun deleteSong(mediaId: Long)

    @Query("DELETE FROM history WHERE mediaId = :mediaId")
    suspend fun deleteHistory(mediaId: Long)

    @Query("SELECT * FROM removed_songs")
    suspend fun removedSongs(): List<RemovedSongEntity>

    @Query("SELECT COUNT(*) FROM removed_songs")
    fun observeRemovedCount(): Flow<Int>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putRemoved(song: RemovedSongEntity)

    @Query("DELETE FROM removed_songs")
    suspend fun clearRemoved()

    @Query("DELETE FROM removed_songs WHERE folder = :folder AND displayName = :displayName")
    suspend fun deleteRemoved(folder: String, displayName: String)

    @Query("UPDATE history SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remapHistory(oldId: Long, newId: Long)

    @Query("SELECT COUNT(*) FROM songs")
    suspend fun count(): Int

    @Query("SELECT * FROM folder_rules")
    fun observeRules(): Flow<List<FolderRuleEntity>>

    @Query("SELECT * FROM folder_rules")
    suspend fun rules(): List<FolderRuleEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putRule(rule: FolderRuleEntity)

    @Query("DELETE FROM folder_rules WHERE path = :path AND kind = :kind")
    suspend fun removeRule(path: String, kind: String)

    @Insert
    suspend fun addHistory(entry: HistoryEntity)

    @Insert
    suspend fun addHistory(entries: List<HistoryEntity>)

    @Query("SELECT * FROM history ORDER BY playedAt DESC")
    suspend fun allHistory(): List<HistoryEntity>

    @Query("SELECT * FROM history ORDER BY playedAt DESC LIMIT 200")
    fun observeHistory(): Flow<List<HistoryEntity>>

    @Query("DELETE FROM history")
    suspend fun clearHistory()

    @Query("DELETE FROM folder_rules")
    suspend fun clearRules()
}

@Dao
interface SongStateDao {
    @Query("SELECT mediaId FROM song_state WHERE favorite = 1")
    fun observeFavoriteIds(): Flow<List<Long>>

    @Query("SELECT * FROM song_state WHERE mediaId = :id")
    suspend fun state(id: Long): SongStateEntity?

    @Query("SELECT * FROM song_state")
    fun observeStates(): Flow<List<SongStateEntity>>

    @Query("SELECT * FROM song_state")
    suspend fun all(): List<SongStateEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(state: SongStateEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsertAll(states: List<SongStateEntity>)

    @Query("DELETE FROM song_state")
    suspend fun clear()

    @Query("UPDATE OR IGNORE song_state SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remap(oldId: Long, newId: Long)

    @Query("DELETE FROM song_state WHERE mediaId = :oldId")
    suspend fun deleteReferences(oldId: Long)
}

@Dao
interface ListenDao {
    @Query("SELECT * FROM listen_daily ORDER BY day")
    fun observeAll(): Flow<List<ListenDailyEntity>>

    @Query("SELECT * FROM listen_daily ORDER BY day")
    suspend fun all(): List<ListenDailyEntity>

    @Query("SELECT seconds FROM listen_daily WHERE day = :day")
    suspend fun seconds(day: String): Long?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun put(entry: ListenDailyEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putAll(entries: List<ListenDailyEntity>)

    @Query("DELETE FROM listen_daily")
    suspend fun clear()
}

@Dao
interface TagOverrideDao {
    @Query("SELECT * FROM tag_overrides WHERE mediaId = :mediaId")
    fun observe(mediaId: Long): Flow<TagOverrideEntity?>

    @Query("SELECT * FROM tag_overrides")
    fun observeAll(): Flow<List<TagOverrideEntity>>

    @Query("SELECT * FROM tag_overrides WHERE mediaId = :mediaId")
    suspend fun get(mediaId: Long): TagOverrideEntity?

    @Query("SELECT * FROM tag_overrides")
    suspend fun all(): List<TagOverrideEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(entry: TagOverrideEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsertAll(entries: List<TagOverrideEntity>)

    @Query("DELETE FROM tag_overrides")
    suspend fun clear()

    @Query("UPDATE OR IGNORE tag_overrides SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remap(oldId: Long, newId: Long)

    @Query("DELETE FROM tag_overrides WHERE mediaId = :oldId")
    suspend fun deleteReferences(oldId: Long)

    @Query("DELETE FROM tag_overrides WHERE mediaId = :mediaId")
    suspend fun delete(mediaId: Long)
}

@Dao
interface BookmarkDao {
    @Query("SELECT * FROM bookmarks ORDER BY createdAt DESC")
    fun observeAll(): Flow<List<BookmarkEntity>>

    @Query("SELECT * FROM bookmarks WHERE mediaId = :mediaId ORDER BY positionMs ASC")
    fun observeForSong(mediaId: Long): Flow<List<BookmarkEntity>>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsert(bookmark: BookmarkEntity)

    @Insert
    suspend fun insertAll(bookmarks: List<BookmarkEntity>)

    @Query("SELECT * FROM bookmarks ORDER BY createdAt DESC")
    suspend fun all(): List<BookmarkEntity>

    @Query("DELETE FROM bookmarks")
    suspend fun clear()

    @Query("DELETE FROM bookmarks WHERE id = :id")
    suspend fun delete(id: Long)

    @Query("UPDATE OR IGNORE bookmarks SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remap(oldId: Long, newId: Long)

    @Query("DELETE FROM bookmarks WHERE mediaId = :oldId")
    suspend fun deleteReferences(oldId: Long)
}

@Dao
interface SearchHistoryDao {
    @Query("SELECT * FROM search_history ORDER BY searchedAt DESC LIMIT 12")
    fun observe(): Flow<List<SearchHistoryEntity>>

    @Query("SELECT * FROM search_history ORDER BY searchedAt DESC")
    suspend fun all(): List<SearchHistoryEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun put(entry: SearchHistoryEntity)

    @Query("DELETE FROM search_history WHERE query = :query COLLATE NOCASE")
    suspend fun remove(query: String)

    @Query("DELETE FROM search_history")
    suspend fun clear()
}

@Dao
interface LyricsDao {
    @Query("SELECT * FROM lyrics WHERE mediaId = :mediaId")
    fun observe(mediaId: Long): Flow<LyricsEntity?>

    @Query("SELECT * FROM lyrics WHERE mediaId = :mediaId")
    suspend fun get(mediaId: Long): LyricsEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun put(entry: LyricsEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putAll(entries: List<LyricsEntity>)

    @Query("SELECT * FROM lyrics")
    suspend fun all(): List<LyricsEntity>

    @Query("DELETE FROM lyrics")
    suspend fun clear()

    @Query("UPDATE lyrics SET offsetMs = :offsetMs, updatedAt = :updatedAt WHERE mediaId = :mediaId")
    suspend fun updateOffset(mediaId: Long, offsetMs: Int, updatedAt: Long): Int

    @Query("DELETE FROM lyrics WHERE mediaId = :mediaId")
    suspend fun delete(mediaId: Long)

    @Query("UPDATE OR IGNORE lyrics SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remap(oldId: Long, newId: Long)

    @Query("DELETE FROM lyrics WHERE mediaId = :oldId")
    suspend fun deleteReferences(oldId: Long)
}

@Dao
interface LyricsFetchDao {
    @Query("SELECT * FROM lyrics_fetch_state WHERE mediaId = :mediaId")
    fun observe(mediaId: Long): Flow<LyricsFetchEntity?>

    @Query("SELECT * FROM lyrics_fetch_state WHERE mediaId = :mediaId")
    suspend fun get(mediaId: Long): LyricsFetchEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun put(entry: LyricsFetchEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putAll(entries: List<LyricsFetchEntity>)

    @Query("SELECT * FROM lyrics_fetch_state")
    suspend fun all(): List<LyricsFetchEntity>

    @Query("UPDATE lyrics_fetch_state SET autoDisabled = :disabled WHERE mediaId = :mediaId")
    suspend fun setAutoDisabled(mediaId: Long, disabled: Boolean)

    @Query("DELETE FROM lyrics_fetch_state WHERE mediaId = :mediaId")
    suspend fun delete(mediaId: Long)

    @Query("DELETE FROM lyrics_fetch_state")
    suspend fun clear()

    @Query("UPDATE OR IGNORE lyrics_fetch_state SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remap(oldId: Long, newId: Long)

    @Query("DELETE FROM lyrics_fetch_state WHERE mediaId = :oldId")
    suspend fun deleteReferences(oldId: Long)
}

@Dao
interface PlaylistDao {
    @Query(
        """
        SELECT p.id, p.name, p.createdAt,
               (SELECT COUNT(*) FROM playlist_songs ps WHERE ps.playlistId = p.id) AS songCount,
               COALESCE((
                   SELECT s.albumId FROM playlist_songs ps
                   INNER JOIN songs s ON s.mediaId = ps.mediaId
                   WHERE ps.playlistId = p.id
                   ORDER BY ps.position
                   LIMIT 1
               ), -1) AS coverAlbumId
        FROM playlists p
        ORDER BY p.name COLLATE NOCASE
        """
    )
    fun observePlaylists(): Flow<List<PlaylistSummary>>

    @Query("SELECT * FROM playlists ORDER BY id")
    suspend fun allPlaylists(): List<PlaylistEntity>

    @Query("SELECT * FROM playlist_songs ORDER BY playlistId, position")
    suspend fun allPlaylistSongs(): List<PlaylistSongEntity>

    @Query("DELETE FROM playlist_songs")
    suspend fun clearAllPlaylistSongs()

    @Query("DELETE FROM playlists")
    suspend fun clearAllPlaylists()

    @Query("SELECT * FROM playlists WHERE id = :id")
    suspend fun playlist(id: Long): PlaylistEntity?

    @Query(
        """
        SELECT s.* FROM songs s
        INNER JOIN playlist_songs ps ON ps.mediaId = s.mediaId
        WHERE ps.playlistId = :id
        ORDER BY ps.position
        """
    )
    fun observePlaylistSongs(id: Long): Flow<List<SongEntity>>

    @Insert
    suspend fun insertPlaylist(playlist: PlaylistEntity): Long

    @Query("UPDATE playlists SET name = :name WHERE id = :id")
    suspend fun renamePlaylist(id: Long, name: String)

    @Query("DELETE FROM playlists WHERE id = :id")
    suspend fun deletePlaylist(id: Long)

    @Query("DELETE FROM playlist_songs WHERE playlistId = :id")
    suspend fun clearPlaylistSongs(id: Long)

    @Query("SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_songs WHERE playlistId = :id")
    suspend fun nextPosition(id: Long): Int

    @Query("SELECT mediaId FROM playlist_songs WHERE playlistId = :id ORDER BY position")
    suspend fun playlistMediaIds(id: Long): List<Long>

    @Query("UPDATE playlist_songs SET position = :position WHERE playlistId = :id AND mediaId = :mediaId")
    suspend fun setSongPosition(id: Long, mediaId: Long, position: Int)

    @Insert(onConflict = OnConflictStrategy.IGNORE)
    suspend fun addSong(entry: PlaylistSongEntity): Long

    @Insert(onConflict = OnConflictStrategy.IGNORE)
    suspend fun addSongs(entries: List<PlaylistSongEntity>)

    @Query(
        """
        SELECT playlistId, COUNT(*) AS matched
        FROM playlist_songs
        WHERE mediaId IN (:mediaIds)
        GROUP BY playlistId
        """
    )
    suspend fun playlistsContaining(mediaIds: List<Long>): List<PlaylistMatch>

    @Query("UPDATE OR IGNORE playlist_songs SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remapSong(oldId: Long, newId: Long)

    @Query("DELETE FROM playlist_songs WHERE mediaId = :oldId")
    suspend fun deleteSongReferences(oldId: Long)

    @Query("DELETE FROM playlist_songs WHERE playlistId = :id AND mediaId = :mediaId")
    suspend fun removeSong(id: Long, mediaId: Long)

    @Query(
        """
        SELECT s.* FROM songs s
        INNER JOIN playlist_songs ps ON ps.mediaId = s.mediaId
        WHERE ps.playlistId = :id
        ORDER BY ps.position
        """
    )
    suspend fun playlistSongs(id: Long): List<SongEntity>
}

@Dao
interface QueueDao {
    @Query(
        """
        SELECT q.id, q.name, q.createdAt,
               (SELECT COUNT(*) FROM queue_songs qs WHERE qs.queueId = q.id) AS songCount,
               q.lastIndex, q.lastPositionMs
        FROM queues q
        ORDER BY q.createdAt DESC
        """
    )
    fun observeQueues(): Flow<List<QueueSummary>>

    @Query("SELECT * FROM queues ORDER BY id")
    suspend fun allQueues(): List<QueueEntity>

    @Query("SELECT * FROM queue_songs ORDER BY queueId, position")
    suspend fun allQueueSongs(): List<QueueSongEntity>

    @Query("DELETE FROM queue_songs")
    suspend fun clearAllQueueSongs()

    @Query("DELETE FROM queues")
    suspend fun clearAllQueues()

    @Query("SELECT * FROM queues WHERE id = :id")
    suspend fun queue(id: Long): QueueEntity?

    @Query("SELECT * FROM queues WHERE name = :name COLLATE NOCASE LIMIT 1")
    suspend fun queueByName(name: String): QueueEntity?

    @Query("SELECT * FROM queues ORDER BY createdAt ASC LIMIT 1")
    suspend fun oldestQueue(): QueueEntity?

    @Query("SELECT COUNT(*) FROM queues")
    suspend fun count(): Int

    @Insert
    suspend fun insertQueue(queue: QueueEntity): Long

    @Query("UPDATE queues SET name = :name WHERE id = :id")
    suspend fun renameQueue(id: Long, name: String)

    @Query("UPDATE queues SET lastIndex = :index, lastPositionMs = :positionMs WHERE id = :id")
    suspend fun setQueuePosition(id: Long, index: Int, positionMs: Long)

    @Query("DELETE FROM queues WHERE id = :id")
    suspend fun deleteQueue(id: Long)

    @Query("DELETE FROM queue_songs WHERE queueId = :id")
    suspend fun clearQueueSongs(id: Long)

    @Query("SELECT COALESCE(MAX(position), -1) + 1 FROM queue_songs WHERE queueId = :id")
    suspend fun nextPosition(id: Long): Int

    @Query("SELECT mediaId FROM queue_songs WHERE queueId = :id ORDER BY position")
    suspend fun queueMediaIds(id: Long): List<Long>

    @Query("UPDATE queue_songs SET position = :position WHERE queueId = :id AND mediaId = :mediaId")
    suspend fun setSongPosition(id: Long, mediaId: Long, position: Int)

    @Query("DELETE FROM queue_songs WHERE queueId = :id AND mediaId = :mediaId")
    suspend fun removeSong(id: Long, mediaId: Long)

    @Query("SELECT COUNT(*) FROM queue_songs WHERE queueId = :id")
    suspend fun songCount(id: Long): Int

    @Insert(onConflict = OnConflictStrategy.IGNORE)
    suspend fun addQueueSong(entry: QueueSongEntity)

    @Insert(onConflict = OnConflictStrategy.IGNORE)
    suspend fun addQueueSongs(entries: List<QueueSongEntity>)

    @Query("UPDATE OR IGNORE queue_songs SET mediaId = :newId WHERE mediaId = :oldId")
    suspend fun remapSong(oldId: Long, newId: Long)

    @Query("DELETE FROM queue_songs WHERE mediaId = :oldId")
    suspend fun deleteSongReferences(oldId: Long)

    @Query(
        """
        SELECT s.* FROM songs s
        INNER JOIN queue_songs qs ON qs.mediaId = s.mediaId
        WHERE qs.queueId = :id
        ORDER BY qs.position
        """
    )
    fun observeQueueSongs(id: Long): Flow<List<SongEntity>>

    @Query(
        """
        SELECT s.* FROM songs s
        INNER JOIN queue_songs qs ON qs.mediaId = s.mediaId
        WHERE qs.queueId = :id
        ORDER BY qs.position
        """
    )
    suspend fun queueSongs(id: Long): List<SongEntity>

    @Transaction
    suspend fun createQueue(
        name: String,
        mediaIds: List<Long>,
        merge: Boolean,
        limit: Int = 20,
        lastIndex: Int = 0,
        lastPositionMs: Long = 0,
    ): Long {
        val existing = queueByName(name)
        val queueId: Long
        if (existing != null && !merge) {
            deleteQueueSongs(existing.id)
            queueId = existing.id
        } else if (existing != null) {
            queueId = existing.id
        } else {
            queueId = insertQueue(QueueEntity(name = name, createdAt = System.currentTimeMillis()))
        }
        var position = nextPosition(queueId)
        mediaIds.forEach { id ->
            addQueueSong(QueueSongEntity(queueId, id, position))
            position += 1
        }
        setQueuePosition(
            queueId,
            lastIndex.coerceAtLeast(0),
            lastPositionMs.coerceAtLeast(0),
        )
        while (count() > limit) {
            val oldest = oldestQueue() ?: break
            deleteQueueSongs(oldest.id)
            deleteQueue(oldest.id)
        }
        return queueId
    }

    @Transaction
    suspend fun deleteQueueSongs(id: Long) {
        clearQueueSongs(id)
    }
}
