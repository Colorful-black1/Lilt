package dev.lilt.player.playback

import androidx.media3.common.Player

/**
 * The single playback-mode control combines the old shuffle and repeat
 * buttons. The modes are exclusive so one icon always describes the current
 * state: in-order playback, repeat the queue, repeat the current song, or
 * shuffle the queue.
 */
enum class PlaybackMode {
    Sequential,
    LoopAll,
    RepeatOne,
    Shuffle;

    fun next(): PlaybackMode = entries[(ordinal + 1) % entries.size]
}

/** Shuffle wins if an older build left shuffle and repeat enabled together. */
fun playbackMode(shuffle: Boolean, repeatMode: Int): PlaybackMode = when {
    shuffle -> PlaybackMode.Shuffle
    repeatMode == Player.REPEAT_MODE_ONE -> PlaybackMode.RepeatOne
    repeatMode == Player.REPEAT_MODE_ALL -> PlaybackMode.LoopAll
    else -> PlaybackMode.Sequential
}

val PlaybackMode.shuffleEnabled: Boolean
    get() = this == PlaybackMode.Shuffle

val PlaybackMode.repeatMode: Int
    get() = when (this) {
        PlaybackMode.LoopAll -> Player.REPEAT_MODE_ALL
        PlaybackMode.RepeatOne -> Player.REPEAT_MODE_ONE
        else -> Player.REPEAT_MODE_OFF
    }

val PlaybackMode.repeatSetting: String
    get() = when (this) {
        PlaybackMode.LoopAll -> "all"
        PlaybackMode.RepeatOne -> "one"
        else -> "off"
    }

/**
 * What the player actually needs for this mode. Shuffle keeps looping the
 * shuffled order so the queue never falls off the end and the next control
 * keeps working; the UI still shows Shuffle because [playbackMode] gives
 * shuffle priority over the internal repeat-all flag.
 */
val PlaybackMode.effectiveRepeatMode: Int
    get() = if (this == PlaybackMode.Shuffle) Player.REPEAT_MODE_ALL else repeatMode
