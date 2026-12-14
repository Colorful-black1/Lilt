package dev.lilt.player.playback

import android.content.ComponentName
import android.content.Context
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import androidx.test.core.app.ActivityScenario
import dev.lilt.player.MainActivity
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.lilt.player.data.SettingsStore
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.TimeUnit

@RunWith(AndroidJUnit4::class)
class PreviousRuleTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val instrumentation = InstrumentationRegistry.getInstrumentation()

    private fun onMain(block: () -> Unit) = instrumentation.runOnMainSync(block)

    private fun await(description: String, condition: () -> Boolean) {
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(8)
        while (System.nanoTime() < deadline) {
            var ready = false
            onMain { ready = condition() }
            if (ready) return
            Thread.sleep(40)
        }
        throw AssertionError("Timed out: $description")
    }

    @Test
    fun sessionPreviousCommandsShareLivePreferenceAndResumeAfterPause() {
        val scenario = ActivityScenario.launch(MainActivity::class.java)
        val settings = SettingsStore(context)
        val original = settings.snapshotForBackup()
        val file = File(context.cacheDir, "previous-rule-test.wav")
        val pcmSize = 8_000 * 2 * 30
        val bytes = ByteBuffer.allocate(44 + pcmSize).order(ByteOrder.LITTLE_ENDIAN)
        bytes.put("RIFF".toByteArray()).putInt(36 + pcmSize).put("WAVEfmt ".toByteArray())
            .putInt(16).putShort(1).putShort(1).putInt(8_000).putInt(16_000)
            .putShort(2).putShort(16).put("data".toByteArray()).putInt(pcmSize)
        file.writeBytes(bytes.array())
        var controller: MediaController? = null
        try {
            lateinit var future: com.google.common.util.concurrent.ListenableFuture<MediaController>
            onMain {
                settings.setPreviousAlways(false)
                future = MediaController.Builder(context, SessionToken(context, ComponentName(context, PlaybackService::class.java))).buildAsync()
            }
            val player = future.get(8, TimeUnit.SECONDS)
            controller = player
            onMain {
                player.setMediaItems(listOf("previous-test-a", "previous-test-b").map {
                    MediaItem.Builder().setMediaId(it).setUri(file.toURI().toString()).build()
                }, 1, 15_000L)
                player.prepare()
            }
            await("ready at second track") { player.playbackState == Player.STATE_READY && player.currentMediaItemIndex == 1 && player.currentPosition > 10_000 }
            onMain { player.seekToPrevious() }
            await("default restarts and resumes") { player.currentMediaItemIndex == 1 && player.currentPosition < 5_000 && player.playWhenReady }

            onMain {
                settings.setPreviousAlways(true)
                player.pause()
                player.seekTo(1, 15_000)
            }
            await("seek before always-previous") { player.currentPosition > 10_000 }
            onMain { player.seekToPreviousMediaItem() }
            await("always previous changes track and resumes") { player.currentMediaItemIndex == 0 && player.playWhenReady }

            onMain {
                settings.setPreviousAlways(false)
                player.pause()
                player.seekTo(1, 5_000)
            }
            await("seek below threshold") { player.currentMediaItemIndex == 1 && player.currentPosition in 4_000..9_000 }
            onMain { player.seekToPrevious() }
            await("default below threshold changes track") { player.currentMediaItemIndex == 0 }

            onMain { settings.restoreFromBackup(original.copy(previousAlways = true)) }
            assertTrue(SettingsStore(context).previousAlways.value)
            onMain { settings.setPreviousAlways(false) }
            assertFalse(SettingsStore(context).previousAlways.value)
        } finally {
            onMain {
                controller?.stop()
                controller?.release()
                settings.restoreFromBackup(original)
            }
            scenario.close()
            file.delete()
        }
    }
}
