package dev.lilt.player.playback

import androidx.media3.common.Player
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PlaybackModeTest {
    @Test
    fun oneButtonCyclesAllFourModes() {
        assertEquals(PlaybackMode.LoopAll, PlaybackMode.Sequential.next())
        assertEquals(PlaybackMode.RepeatOne, PlaybackMode.LoopAll.next())
        assertEquals(PlaybackMode.Shuffle, PlaybackMode.RepeatOne.next())
        assertEquals(PlaybackMode.Sequential, PlaybackMode.Shuffle.next())
    }

    @Test
    fun shuffleWinsOverLegacyRepeatState() {
        assertEquals(
            PlaybackMode.Shuffle,
            playbackMode(shuffle = true, repeatMode = Player.REPEAT_MODE_ALL),
        )
        assertEquals(
            PlaybackMode.RepeatOne,
            playbackMode(shuffle = false, repeatMode = Player.REPEAT_MODE_ONE),
        )
        assertEquals(
            PlaybackMode.LoopAll,
            playbackMode(shuffle = false, repeatMode = Player.REPEAT_MODE_ALL),
        )
        assertEquals(
            PlaybackMode.Sequential,
            playbackMode(shuffle = false, repeatMode = Player.REPEAT_MODE_OFF),
        )
    }

    @Test
    fun modeMapsToPlayerAndSavedSettings() {
        assertFalse(PlaybackMode.Sequential.shuffleEnabled)
        assertEquals(Player.REPEAT_MODE_OFF, PlaybackMode.Sequential.repeatMode)
        assertEquals("off", PlaybackMode.Sequential.repeatSetting)

        assertEquals(Player.REPEAT_MODE_ALL, PlaybackMode.LoopAll.repeatMode)
        assertEquals("all", PlaybackMode.LoopAll.repeatSetting)

        assertEquals(Player.REPEAT_MODE_ONE, PlaybackMode.RepeatOne.repeatMode)
        assertEquals("one", PlaybackMode.RepeatOne.repeatSetting)

        assertTrue(PlaybackMode.Shuffle.shuffleEnabled)
        assertEquals(Player.REPEAT_MODE_OFF, PlaybackMode.Shuffle.repeatMode)
        assertEquals("off", PlaybackMode.Shuffle.repeatSetting)
    }

    @Test
    fun shuffleLoopsTheShuffledOrder() {
        assertEquals(Player.REPEAT_MODE_ALL, PlaybackMode.Shuffle.effectiveRepeatMode)
        assertEquals(Player.REPEAT_MODE_OFF, PlaybackMode.Sequential.effectiveRepeatMode)
        assertEquals(Player.REPEAT_MODE_ALL, PlaybackMode.LoopAll.effectiveRepeatMode)
        assertEquals(Player.REPEAT_MODE_ONE, PlaybackMode.RepeatOne.effectiveRepeatMode)
    }
}
