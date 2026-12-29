package dev.lilt.player.download

import android.content.ContentUris
import android.content.Context
import android.net.Uri
import android.provider.MediaStore
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import dev.lilt.player.MainActivity
import dev.lilt.player.data.SettingsStore
import dev.lilt.player.library.DownloadDestination
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.InputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

@RunWith(AndroidJUnit4::class)
class DirectDownloadServiceTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val folder = "Music/LiltTest"
    private val audioBytes = "ID3".toByteArray() + ByteArray(48 * 1024) { ((it % 251) - 125).toByte() }

    private fun serve(server: ServerSocket) {
        while (!server.isClosed) {
            val socket = runCatching { server.accept() }.getOrNull() ?: break
            runCatching { handle(socket) }
            runCatching { socket.close() }
        }
    }

    private fun handle(socket: Socket) {
        val input = socket.getInputStream()
        val request = readHeaders(input)
        val path = request.lineSequence().firstOrNull().orEmpty().split(' ').getOrNull(1).orEmpty()
        val output = socket.getOutputStream()
        if (path == "/redirect") {
            val response = "HTTP/1.1 302 Found\r\nLocation: /track.mp3\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            output.write(response.toByteArray())
            output.flush()
            return
        }
        val header = buildString {
            append("HTTP/1.1 200 OK\r\n")
            append("Content-Type: audio/mpeg\r\n")
            append("Content-Disposition: attachment; filename=\"server-name.mp3\"\r\n")
            append("Content-Length: ${audioBytes.size}\r\n")
            append("Connection: close\r\n\r\n")
        }
        output.write(header.toByteArray())
        output.write(audioBytes)
        output.flush()
    }

    private fun readHeaders(input: InputStream): String {
        val bytes = ArrayList<Byte>()
        var state = 0
        while (bytes.size < 16 * 1024) {
            val value = input.read()
            if (value < 0) break
            bytes += value.toByte()
            state = when {
                state == 0 && value == '\r'.code -> 1
                state == 1 && value == '\n'.code -> 2
                state == 2 && value == '\r'.code -> 3
                state == 3 && value == '\n'.code -> 4
                value == '\r'.code -> 1
                else -> 0
            }
            if (state == 4) break
        }
        return String(bytes.toByteArray(), Charsets.ISO_8859_1)
    }

    private fun deleteTestFolder() {
        val resolver = context.contentResolver
        val ids = ArrayList<Long>()
        resolver.query(
            MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
            arrayOf(MediaStore.Audio.Media._ID),
            "${MediaStore.Audio.Media.RELATIVE_PATH} = ?",
            arrayOf("$folder/"),
            null,
        )?.use { cursor ->
            while (cursor.moveToNext()) ids += cursor.getLong(0)
        }
        ids.forEach { id ->
            runCatching {
                resolver.delete(
                    ContentUris.withAppendedId(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, id),
                    null,
                    null,
                )
            }
        }
    }

    private fun findSaved(name: String): Uri? {
        val resolver = context.contentResolver
        var found: Uri? = null
        resolver.query(
            MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
            arrayOf(MediaStore.Audio.Media._ID),
            "${MediaStore.Audio.Media.RELATIVE_PATH} = ? AND ${MediaStore.Audio.Media.DISPLAY_NAME} = ? AND ${MediaStore.Audio.Media.IS_MUSIC} != 0",
            arrayOf("$folder/", name),
            null,
        )?.use { cursor ->
            if (cursor.moveToFirst()) {
                found = ContentUris.withAppendedId(
                    MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
                    cursor.getLong(0),
                )
            }
        }
        return found
    }

    private fun awaitFinished(): DirectDownloadState {
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(25)
        var state = DirectDownloadManager.state.value
        while (System.nanoTime() < deadline) {
            state = DirectDownloadManager.state.value
            if (state.phase == DirectDownloadPhase.SUCCESS ||
                state.phase == DirectDownloadPhase.ERROR ||
                state.phase == DirectDownloadPhase.CANCELLED
            ) {
                return state
            }
            Thread.sleep(100)
        }
        return state
    }

    @Test
    fun redirectDownloadSavesArtistDashTitleIntoChosenFolder() {
        deleteTestFolder()
        val scenario = ActivityScenario.launch(MainActivity::class.java)
        scenario.moveToState(Lifecycle.State.RESUMED)
        val settings = SettingsStore(context)
        val originalDestination = settings.downloadDestination.value
        val server = ServerSocket(0, 5, InetAddress.getByName("127.0.0.1"))
        val serverThread = thread(isDaemon = true) { serve(server) }
        val url = "http://127.0.0.1:${server.localPort}/redirect"
        try {
            settings.setDownloadDestination(DownloadDestination(null, folder, folder))
            DirectDownloadManager.clear()
            DirectDownloadManager.start(
                context,
                DirectDownloadRequest(
                    url = url,
                    pageUrl = "https://www.gequbao.com/music/1234",
                    title = "听海的颜色",
                    artist = "Yang.Lc",
                    userAgent = "LiltTest/1.0",
                ),
            )
            val state = awaitFinished()
            assertEquals("Download failed: ${state.error}", DirectDownloadPhase.SUCCESS, state.phase)
            assertEquals("Yang.Lc - 听海的颜色.mp3", state.savedName)
            assertEquals(folder, state.savedFolder)
            assertEquals(true, state.inLibrary)
            val saved = findSaved("Yang.Lc - 听海的颜色.mp3")
            assertNotNull("Downloaded file must be indexed in MediaStore", saved)
            val bytes = context.contentResolver.openInputStream(saved!!)?.use { it.readBytes() }
            assertNotNull(bytes)
            assertEquals(audioBytes.size, bytes!!.size)
            assertTrue(bytes.take(3).toByteArray().contentEquals("ID3".toByteArray()))

            var rawTitle = ""
            var rawArtist = ""
            context.contentResolver.query(
                saved,
                arrayOf(MediaStore.Audio.Media.TITLE, MediaStore.Audio.Media.ARTIST),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst()) {
                    rawTitle = cursor.getString(0).orEmpty()
                    rawArtist = cursor.getString(1).orEmpty()
                }
            }
            val resolved = dev.lilt.player.library.resolveScannedTags(
                "Yang.Lc - 听海的颜色.mp3",
                rawTitle,
                rawArtist,
                0,
            )
            assertEquals("听海的颜色", resolved.title)
            assertEquals("Yang.Lc", resolved.artist)

            DirectDownloadManager.clear()
            DirectDownloadManager.start(
                context,
                DirectDownloadRequest(
                    url = url,
                    pageUrl = "https://www.gequbao.com/music/1234",
                    title = "听海的颜色",
                    artist = "Yang.Lc",
                    userAgent = "LiltTest/1.0",
                ),
            )
            val second = awaitFinished()
            assertEquals(DirectDownloadPhase.SUCCESS, second.phase)
            assertEquals("Yang.Lc - 听海的颜色 (1).mp3", second.savedName)
            assertNotNull(findSaved("Yang.Lc - 听海的颜色 (1).mp3"))
        } finally {
            runCatching { server.close() }
            serverThread.join(1_000)
            deleteTestFolder()
            settings.setDownloadDestination(originalDestination)
            DirectDownloadManager.clear()
            scenario.close()
        }
    }
}
