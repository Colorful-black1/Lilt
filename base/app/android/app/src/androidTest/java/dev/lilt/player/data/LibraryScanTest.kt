package dev.lilt.player.data

import android.content.ContentProvider
import android.content.ContentResolver
import android.content.ContentValues
import android.content.Context
import android.content.ContextWrapper
import android.content.pm.ProviderInfo
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import androidx.room.Room
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class LibraryScanTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()

    private fun oldSong() = SongEntity(
        mediaId = 42, title = "Kept track", artist = "Artist", album = "Album", albumId = 1,
        folder = "Music", displayName = "kept.mp3", durationMs = 180000, track = 1,
        year = 2026, mime = "audio/mpeg", dateAdded = 1, size = 1024, lastSeen = 1,
    )

    private fun withRepository(
        query: (Array<out String>?) -> Cursor?,
        block: suspend (MusicRepository, LiltDatabase) -> Unit,
    ) = runBlocking {
        val provider = object : ContentProvider() {
            override fun onCreate() = true
            override fun query(uri: Uri, projection: Array<out String>?, selection: String?, args: Array<out String>?, order: String?) = query(projection)
            override fun getType(uri: Uri): String? = null
            override fun insert(uri: Uri, values: ContentValues?): Uri? = null
            override fun delete(uri: Uri, selection: String?, args: Array<out String>?) = 0
            override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<out String>?) = 0
        }
        provider.attachInfo(context, ProviderInfo())
        val resolver = ContentResolver.wrap(provider)
        val scanContext = object : ContextWrapper(context) {
            override fun getContentResolver() = resolver
        }
        val db = Room.inMemoryDatabaseBuilder(context, LiltDatabase::class.java).build()
        try {
            db.musicDao().upsertSongs(listOf(oldSong()))
            db.songStateDao().upsert(SongStateEntity(42, favorite = true, playCount = 3, lastPlayedAt = 1))
            block(MusicRepository(scanContext, db, SettingsStore(context)), db)
        } finally {
            db.close()
        }
    }

    @Test
    fun unavailableMediaLibraryKeepsExistingSongs() = withRepository({ null }) { repository, db ->
        repository.scan()
        assertTrue(repository.scanState.value is ScanState.Error)
        assertEquals("Kept track", db.musicDao().song(42)?.title)
        assertTrue(db.musicDao().allMissing().isEmpty())
        assertTrue(db.songStateDao().all().single().favorite)
    }

    @Test
    fun deniedAudioAccessKeepsExistingSongsAndExplainsPermission() = withRepository({ throw SecurityException("Denied") }) { repository, db ->
        repository.scan()
        assertTrue((repository.scanState.value as ScanState.Error).permissionDenied)
        assertEquals(1, db.musicDao().count())
        assertTrue(db.songStateDao().all().single().favorite)
    }

    @Test
    fun successfulEmptyScanRetainsMissingReferenceAndPersonalData() = withRepository({ columns -> MatrixCursor(columns!!) }) { repository, db ->
        repository.scan()
        assertEquals(0, (repository.scanState.value as ScanState.Done).count)
        assertEquals(0, db.musicDao().count())
        assertEquals("Kept track", db.musicDao().allMissing().single().title)
        assertTrue(db.songStateDao().all().single().favorite)
    }

    @Test
    fun songsBecomeAvailableBeforeTheCursorFinishes() {
        lateinit var repository: MusicRepository
        lateinit var database: LiltDatabase
        withRepository({ columns ->
            object : MatrixCursor(columns!!) {
                override fun onMove(oldPosition: Int, newPosition: Int): Boolean {
                    if (newPosition == 100) {
                        assertEquals(100, (repository.scanState.value as ScanState.Scanning).seen)
                        runBlocking { assertEquals(101, database.musicDao().count()) }
                    }
                    return super.onMove(oldPosition, newPosition)
                }
            }.apply {
                repeat(101) { index ->
                    addRow(columns!!.map { column ->
                        when (column) {
                            "_id" -> 1000L + index
                            "title" -> "Track $index"
                            "artist" -> "Artist"
                            "album" -> "Album"
                            "_display_name" -> "Track $index.mp3"
                            "mime_type" -> "audio/mpeg"
                            "relative_path", "_data" -> "Music/"
                            else -> 1L
                        }
                    })
                }
            }
        }) { repo, db ->
            repository = repo
            database = db
            repo.scan()
            assertEquals(101, (repo.scanState.value as ScanState.Done).count)
            assertEquals(101, db.musicDao().count())
        }
    }
}
