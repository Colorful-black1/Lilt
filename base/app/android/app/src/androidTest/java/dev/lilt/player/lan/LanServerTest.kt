package dev.lilt.player.lan

import android.Manifest
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.lilt.player.data.LiltDatabase
import dev.lilt.player.data.LyricsEntity
import dev.lilt.player.data.MusicRepository
import dev.lilt.player.data.SettingsStore
import dev.lilt.player.data.SongEntity
import kotlinx.coroutines.runBlocking
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.net.HttpURLConnection
import java.net.Socket
import java.net.URL
import java.time.LocalDate
import java.util.UUID

@RunWith(AndroidJUnit4::class)
class LanServerTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val db = LiltDatabase.get(context)
    private val settings = SettingsStore(context)
    private var mediaId = 0L
    private var mediaUri: Uri? = null
    private val audioBytes = "ID3".toByteArray() + ByteArray(32 * 1024) { ((it % 251) - 125).toByte() }
    private val base = "http://127.0.0.1:$LAN_HTTP_PORT"

    private fun request(
        method: String,
        path: String,
        token: String? = null,
        body: JSONObject? = null,
    ): Pair<Int, String> {
        val connection = URL(base + path).openConnection() as HttpURLConnection
        connection.requestMethod = method
        connection.connectTimeout = 5_000
        connection.readTimeout = 8_000
        connection.setRequestProperty("Accept", "application/json")
        if (token != null) connection.setRequestProperty("Authorization", "Bearer $token")
        if (body != null) {
            connection.doOutput = true
            connection.setRequestProperty("Content-Type", "application/json")
            connection.outputStream.use { it.write(body.toString().toByteArray(Charsets.UTF_8)) }
        }
        val code = connection.responseCode
        val stream = if (code in 200..299) connection.inputStream else connection.errorStream
        val text = stream?.bufferedReader()?.use { it.readText() }.orEmpty()
        connection.disconnect()
        return code to text
    }

    private fun seedSong() = runBlocking {
        val resolver = context.contentResolver
        val collection = MediaStore.Audio.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
        val values = ContentValues().apply {
            put(MediaStore.Audio.Media.DISPLAY_NAME, "lilt-lan-${System.currentTimeMillis()}.mp3")
            put(MediaStore.Audio.Media.MIME_TYPE, "audio/mpeg")
            put(MediaStore.Audio.Media.RELATIVE_PATH, "Music/LiltLanTest/")
            put(MediaStore.Audio.Media.TITLE, "LAN Test Song")
            put(MediaStore.Audio.Media.ARTIST, "Lilt Tester")
            put(MediaStore.Audio.Media.IS_MUSIC, 1)
            put(MediaStore.Audio.Media.IS_PENDING, 1)
        }
        val uri = resolver.insert(collection, values) ?: error("Could not insert test media")
        mediaUri = uri
        mediaId = ContentUris.parseId(uri)
        resolver.openOutputStream(uri, "w")!!.use { it.write(audioBytes) }
        resolver.update(uri, ContentValues().apply { put(MediaStore.Audio.Media.IS_PENDING, 0) }, null, null)
        db.musicDao().upsertSongs(
            listOf(
                SongEntity(
                    mediaId = mediaId,
                    title = "LAN Test Song",
                    artist = "Lilt Tester",
                    album = "LAN Album",
                    albumId = 0L,
                    folder = "/test/lan",
                    displayName = "LAN Test Song.mp3",
                    durationMs = 180_000L,
                    track = 1,
                    year = 2024,
                    mime = "audio/mpeg",
                    dateAdded = 1_700_000_000_000L,
                    size = audioBytes.size.toLong(),
                    lastSeen = 1L,
                ),
            ),
        )
        db.lyricsDao().put(
            LyricsEntity(
                mediaId = mediaId,
                text = "[00:01.00]Hello from the phone\n[00:05.00]Second line",
                offsetMs = 250,
                source = "user",
                provider = "",
                fetchedAt = 0L,
                updatedAt = 1L,
            ),
        )
    }

    private fun cleanupSong() = runBlocking {
        if (mediaId > 0L) {
            db.musicDao().deleteSong(mediaId)
            db.musicDao().deleteHistory(mediaId)
            db.songStateDao().deleteReferences(mediaId)
            db.lyricsDao().delete(mediaId)
        }
        runCatching { mediaUri?.let { context.contentResolver.delete(it, null, null) } }
        mediaUri = null
        mediaId = 0L
        Unit
    }

    private fun readSseReady(token: String): Boolean {
        Socket("127.0.0.1", LAN_HTTP_PORT).use { socket ->
            socket.soTimeout = 6_000
            val request = "GET /v1/events HTTP/1.1\r\n" +
                "Host: 127.0.0.1:$LAN_HTTP_PORT\r\n" +
                "Authorization: Bearer $token\r\n" +
                "Accept: text/event-stream\r\n\r\n"
            socket.getOutputStream().apply {
                write(request.toByteArray(Charsets.US_ASCII))
                flush()
            }
            val reader = socket.getInputStream().bufferedReader(Charsets.UTF_8)
            var sawReady = false
            repeat(120) {
                val line = runCatching { reader.readLine() }.getOrNull() ?: return@repeat
                if (line.contains("event: ready")) sawReady = true
                if (sawReady && line.contains("data:") && line.contains("libraryRevision")) {
                    return true
                }
            }
        }
        return false
    }

    @Test
    fun pairingLibraryStatisticsAndIdempotencyWorkEndToEnd() {
        runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                InstrumentationRegistry.getInstrumentation().uiAutomation
                    .grantRuntimePermission(context.packageName, Manifest.permission.READ_MEDIA_AUDIO)
            }
        }
        settings.setIncludeOnly(false)
        context.getSharedPreferences("lilt_lan_ledger", Context.MODE_PRIVATE).edit().clear().commit()
        context.getSharedPreferences("lilt_lan_share", Context.MODE_PRIVATE).edit().clear().commit()
        runBlocking { cleanupSong() }
        seedSong()
        val repository = MusicRepository(context, db, settings)
        val trust = LanTrustStore(context)
        val ledger = LanLedgerStore(context)
        val server = LanServer(context, repository, db, settings, trust, ledger) {}
        var started = false
        try {
            runBlocking { server.start() }
            started = true
            // Ktor's CIO engine binds asynchronously with start(wait = false).
            var infoCode = 0
            var infoBody = ""
            repeat(30) {
                val result = request("GET", "/v1/info")
                infoCode = result.first
                infoBody = result.second
                if (infoCode == 200) return@repeat
                Thread.sleep(100)
            }
            assertEquals(200, infoCode)
            assertEquals(LAN_PROTOCOL, JSONObject(infoBody).optInt("protocol"))

            assertEquals(401, request("GET", "/v1/library").first)
            assertEquals(401, request("GET", "/v1/stats").first)

            val deviceId = "pc-test-${UUID.randomUUID()}"
            val deviceToken = generateOpaqueToken()
            val badPair = request(
                "POST",
                "/v1/pair",
                body = JSONObject()
                    .put("protocol", LAN_PROTOCOL)
                    .put("code", "000000")
                    .put("deviceId", deviceId)
                    .put("deviceName", "Test PC")
                    .put("deviceToken", deviceToken),
            )
            assertEquals(401, badPair.first)

            val code = server.currentState().pairingCode
            val pair = request(
                "POST",
                "/v1/pair",
                body = JSONObject()
                    .put("protocol", LAN_PROTOCOL)
                    .put("code", code)
                    .put("deviceId", deviceId)
                    .put("deviceName", "Test PC")
                    .put("deviceToken", deviceToken),
            )
            assertEquals(200, pair.first)
            val session = JSONObject(pair.second)
            val token = session.getString("sessionToken")
            assertTrue(token.length >= 32)
            assertEquals(30, session.optInt("minPlayPercent", -1))

            val library = request("GET", "/v1/library", token)
            assertEquals(200, library.first)
            val libraryJson = JSONObject(library.second)
            val initialLibraryRevision = libraryJson.getString("revision")
            val songs = libraryJson.getJSONArray("songs")
            assertTrue((0 until songs.length()).any { songs.getJSONObject(it).getLong("id") == mediaId })

            val lyrics = request("GET", "/v1/songs/$mediaId/lyrics", token)
            assertEquals(200, lyrics.first)
            assertTrue(JSONObject(lyrics.second).getString("text").contains("Hello from the phone"))
            assertEquals(250, JSONObject(lyrics.second).getInt("offsetMs"))

            val mediaConnection = URL("$base/v1/media/$mediaId").openConnection() as HttpURLConnection
            mediaConnection.connectTimeout = 5_000
            mediaConnection.readTimeout = 8_000
            mediaConnection.setRequestProperty("Authorization", "Bearer $token")
            assertEquals(200, mediaConnection.responseCode)
            assertEquals(audioBytes.size, mediaConnection.contentLength)
            val served = mediaConnection.inputStream.use { it.readBytes() }
            mediaConnection.disconnect()
            assertTrue("Served audio must match the phone file", served.contentEquals(audioBytes))

            assertTrue("SSE stream must send a ready event", readSseReady(token))

            val today = LocalDate.now().toString()
            val baselineSeconds = listenSeconds(today)
            val now = System.currentTimeMillis()
            val events = JSONObject().put(
                "events",
                JSONArray()
                    .put(
                        JSONObject()
                            .put("kind", "play_started")
                            .put("eventId", "started-${UUID.randomUUID()}")
                            .put("mediaId", mediaId)
                            .put("occurredAt", now),
                    )
                    .put(
                        JSONObject()
                            .put("kind", "play_counted")
                            .put("eventId", "counted-${UUID.randomUUID()}")
                            .put("mediaId", mediaId)
                            .put("occurredAt", now + 5),
                    )
                    .put(listenEvent(UUID.randomUUID().toString(), "listen-${UUID.randomUUID()}", 1_500, now + 10))
                    .put(listenEvent(UUID.randomUUID().toString(), "listen-${UUID.randomUUID()}", 600, now + 20))
                    .put(listenEvent(UUID.randomUUID().toString(), "listen-${UUID.randomUUID()}", 600, now + 30)),
            )
            val posted = request("POST", "/v1/playback-events", token, events)
            assertEquals(200, posted.first)
            val postedJson = JSONObject(posted.second)
            val results = postedJson.getJSONArray("results")
            assertEquals(5, results.length())
            for (index in 0 until results.length()) {
                assertEquals("applied", results.getJSONObject(index).getString("status"))
            }
            // 1.5s credits one second with a 0.5s carry; two 0.6s listens add
            // another second. The final 0.7s stays in the carry.
            assertEquals(baselineSeconds + 2L, listenSeconds(today))

            // Replaying the exact same events must not double count anything.
            val replay = request("POST", "/v1/playback-events", token, events)
            assertEquals(200, replay.first)
            val replayResults = JSONObject(replay.second).getJSONArray("results")
            for (index in 0 until replayResults.length()) {
                assertEquals("duplicate", replayResults.getJSONObject(index).getString("status"))
            }
            assertEquals(baselineSeconds + 2L, listenSeconds(today))

            val stats = request("GET", "/v1/stats", token)
            assertEquals(200, stats.first)
            val statsJson = JSONObject(stats.second)
            val states = statsJson.getJSONArray("states")
            var foundState = false
            for (index in 0 until states.length()) {
                val state = states.getJSONObject(index)
                if (state.getLong("id") == mediaId) {
                    foundState = true
                    assertEquals(1, state.getInt("playCount"))
                }
            }
            assertTrue(foundState)
            val history = statsJson.getJSONArray("history")
            val historyCount = (0 until history.length()).count { history.getJSONObject(it).getLong("id") == mediaId }
            assertEquals(1, historyCount)
            assertEquals(
                baselineSeconds + 2L,
                statsJson.getJSONObject("listenDays").getLong(today),
            )
            // Play counts/timestamps live in stats; they must not force a full
            // library refetch on the PC.
            val libraryAfterStats = JSONObject(request("GET", "/v1/library", token).second)
            assertEquals(initialLibraryRevision, libraryAfterStats.getString("revision"))

            // A second session replaces the first and resume still works.
            val resume = request(
                "POST",
                "/v1/session/resume",
                body = JSONObject()
                    .put("protocol", LAN_PROTOCOL)
                    .put("deviceId", deviceId)
                    .put("deviceToken", deviceToken),
            )
            assertEquals(200, resume.first)
            val newToken = JSONObject(resume.second).getString("sessionToken")
            assertNotEquals(token, newToken)
            assertEquals(200, request("POST", "/v1/presence", newToken, JSONObject()).first)

            // Unknown media ids are rejected instead of touching statistics.
            val unknown = request(
                "POST",
                "/v1/playback-events",
                newToken,
                JSONObject().put(
                    "events",
                    JSONArray().put(
                        JSONObject()
                            .put("kind", "play_counted")
                            .put("eventId", "unknown-${UUID.randomUUID()}")
                            .put("mediaId", 42L)
                            .put("occurredAt", now),
                    ),
                ),
            )
            assertEquals("rejected", JSONObject(unknown.second).getJSONArray("results").getJSONObject(0).getString("status"))
        } finally {
            if (started) runCatching { server.stop() }
            runBlocking { cleanupSong() }
            context.getSharedPreferences("lilt_lan_ledger", Context.MODE_PRIVATE).edit().clear().commit()
            context.getSharedPreferences("lilt_lan_share", Context.MODE_PRIVATE).edit().clear().commit()
        }
    }

    private fun listenSeconds(day: String): Long = runBlocking { db.listenDao().seconds(day) ?: 0L }

    private fun listenEvent(playId: String, eventId: String, totalMs: Long, at: Long): JSONObject =
        JSONObject()
            .put("kind", "listen")
            .put("eventId", eventId)
            .put("playId", playId)
            .put("mediaId", mediaId)
            .put("totalMs", totalMs)
            .put("occurredAt", at)
}
