package dev.lilt.player.playback

import android.Manifest
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import androidx.lifecycle.ViewModelProvider
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.lilt.player.LiltViewModel
import dev.lilt.player.MainActivity
import dev.lilt.player.data.SongEntity
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.TimeUnit

@RunWith(AndroidJUnit4::class)
class PlayNextOrderTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val folder = "Music/LiltPlayNextTest"

    private fun wakeScreen() {
        runCatching {
            instrumentation.uiAutomation.executeShellCommand("input keyevent KEYCODE_WAKEUP").close()
        }
        runCatching {
            instrumentation.uiAutomation.executeShellCommand("wm dismiss-keyguard").close()
        }
        Thread.sleep(300)
    }

    private fun onMain(block: () -> Unit) = instrumentation.runOnMainSync(block)

    private fun await(description: String, timeoutSeconds: Long = 20, condition: () -> Boolean) {
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(timeoutSeconds)
        while (System.nanoTime() < deadline) {
            var ok = false
            onMain { ok = condition() }
            if (ok) return
            Thread.sleep(50)
        }
        throw AssertionError("Timed out: $description")
    }

    private fun wavBytes(seconds: Int): ByteArray {
        val pcmSize = 8_000 * 2 * seconds
        val buffer = ByteBuffer.allocate(44 + pcmSize).order(ByteOrder.LITTLE_ENDIAN)
        buffer.put("RIFF".toByteArray()).putInt(36 + pcmSize).put("WAVEfmt ".toByteArray())
            .putInt(16).putShort(1).putShort(1).putInt(8_000).putInt(16_000)
            .putShort(2).putShort(16).put("data".toByteArray()).putInt(pcmSize)
        return buffer.array()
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

    private fun insertSong(name: String, seconds: Int = 30): SongEntity {
        val resolver = context.contentResolver
        val values = ContentValues().apply {
            put(MediaStore.Audio.Media.DISPLAY_NAME, "$name.wav")
            put(MediaStore.Audio.Media.TITLE, name)
            put(MediaStore.Audio.Media.ARTIST, "PlayNext Test")
            put(MediaStore.Audio.Media.MIME_TYPE, "audio/wav")
            put(MediaStore.Audio.Media.RELATIVE_PATH, "$folder/")
            put(MediaStore.Audio.Media.IS_MUSIC, 1)
            put(MediaStore.Audio.Media.IS_PENDING, 1)
        }
        val uri = resolver.insert(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, values)
        assertNotNull("MediaStore insert failed for $name", uri)
        resolver.openOutputStream(uri!!, "w")?.use { it.write(wavBytes(seconds)) }
        val done = ContentValues().apply { put(MediaStore.Audio.Media.IS_PENDING, 0) }
        resolver.update(uri, done, null, null)
        val id = ContentUris.parseId(uri)
        return SongEntity(
            mediaId = id,
            title = name,
            artist = "PlayNext Test",
            album = "PlayNext Test",
            albumId = 1L,
            folder = folder,
            displayName = "$name.wav",
            durationMs = seconds * 1_000L,
            track = 0,
            year = 0,
            mime = "audio/wav",
            dateAdded = 0L,
            size = 0L,
            lastSeen = 0L,
        )
    }

    private fun clearPlaybackMode(vm: LiltViewModel) {
        // Cycle through in-order, repeat-all, repeat-one and shuffle until the
        // player is back on plain in-order mode.
        var guard = 0
        while ((vm.player.value.shuffle || vm.player.value.repeatMode != 0) && guard < 6) {
            onMain { vm.cyclePlaybackMode() }
            Thread.sleep(100)
            guard += 1
        }
    }

    @Test
    fun multiplePlayNextItemsPlayFifoBeforeTheNormalQueue() {
        val permission = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            Manifest.permission.READ_MEDIA_AUDIO
        } else {
            Manifest.permission.READ_EXTERNAL_STORAGE
        }
        runCatching { instrumentation.uiAutomation.grantRuntimePermission(context.packageName, permission) }
        deleteTestFolder()
        wakeScreen()
        val scenario = ActivityScenario.launch(MainActivity::class.java)
        try {
            var vm: LiltViewModel? = null
            scenario.onActivity { activity ->
                activity.window.addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                vm = ViewModelProvider(activity)[LiltViewModel::class.java]
            }
            val viewModel = requireNotNull(vm)
            clearPlaybackMode(viewModel)

            val p = insertSong("P")
            val a = insertSong("A")
            val b = insertSong("B")
            val c = insertSong("C")
            val x = insertSong("X")
            val y = insertSong("Y")
            val z = insertSong("Z")
            val queue = listOf(p, a, b, c)
            onMain { viewModel.playSongs(queue, 0) }
            await("base queue loaded and playing P") {
                viewModel.player.value.itemCount == 4 &&
                    viewModel.player.value.mediaId == p.mediaId &&
                    viewModel.player.value.isPlaying
            }

            onMain {
                viewModel.enqueueNext(x)
                viewModel.enqueueNext(y)
                viewModel.enqueueNext(z)
            }
            val expectedIds = listOf(p, x, y, z, a, b, c).map { it.mediaId }
            await("queue order P X Y Z A B C") { viewModel.player.value.queueIds == expectedIds }
            assertEquals(x.mediaId, viewModel.player.value.nextMediaId)

            // Advancing manually must visit the inserted block in FIFO order,
            // then fall through to the original queue.
            for (expected in listOf(x, y, z, a)) {
                onMain { viewModel.next() }
                await("next reaches ${expected.title}") {
                    viewModel.player.value.mediaId == expected.mediaId
                }
            }
            onMain { if (viewModel.player.value.isPlaying) viewModel.togglePlayPause() }
            clearPlaybackMode(viewModel)
        } finally {
            deleteTestFolder()
            scenario.close()
        }
    }

    @Test
    fun playNextBlockPlaysInOrderWhileShuffleIsSelected() {
        val permission = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            Manifest.permission.READ_MEDIA_AUDIO
        } else {
            Manifest.permission.READ_EXTERNAL_STORAGE
        }
        runCatching { instrumentation.uiAutomation.grantRuntimePermission(context.packageName, permission) }
        deleteTestFolder()
        wakeScreen()
        val scenario = ActivityScenario.launch(MainActivity::class.java)
        try {
            var vm: LiltViewModel? = null
            scenario.onActivity { activity ->
                activity.window.addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                vm = ViewModelProvider(activity)[LiltViewModel::class.java]
            }
            val viewModel = requireNotNull(vm)
            clearPlaybackMode(viewModel)
            var guard = 0
            while (!viewModel.player.value.shuffle && guard < 6) {
                onMain { viewModel.cyclePlaybackMode() }
                Thread.sleep(100)
                guard += 1
            }
            assertTrue("Shuffle mode should be selected", viewModel.player.value.shuffle)

            val p = insertSong("P2")
            val a = insertSong("A2")
            val b = insertSong("B2")
            val c = insertSong("C2")
            val x = insertSong("X2")
            val y = insertSong("Y2")
            onMain { viewModel.playSongs(listOf(p, a, b, c), 0) }
            await("base shuffle queue loaded") {
                viewModel.player.value.itemCount == 4 && viewModel.player.value.mediaId == p.mediaId
            }
            onMain {
                viewModel.enqueueNext(x)
                viewModel.enqueueNext(y)
            }
            val expectedIds = listOf(p, x, y, a, b, c).map { it.mediaId }
            await("shuffled queue linear order P X Y A B C") {
                viewModel.player.value.queueIds == expectedIds
            }
            // Even with shuffle selected, the inserted block must still play
            // FIFO before the shuffled normal queue resumes.
            onMain { viewModel.next() }
            await("reaches X before shuffle resumes") {
                viewModel.player.value.mediaId == x.mediaId
            }
            onMain { viewModel.next() }
            await("reaches Y before shuffle resumes") {
                viewModel.player.value.mediaId == y.mediaId
            }
            assertTrue("Shuffle remains the selected mode", viewModel.player.value.shuffle)
            onMain { if (viewModel.player.value.isPlaying) viewModel.togglePlayPause() }
            clearPlaybackMode(viewModel)
        } finally {
            deleteTestFolder()
            scenario.close()
        }
    }
}
