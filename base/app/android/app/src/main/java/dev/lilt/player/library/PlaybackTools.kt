package dev.lilt.player.library

/** Same strict ten-second boundary as the desktop previous button. */
fun restartOnPrevious(positionMs: Long, alwaysPrevious: Boolean): Boolean =
    !alwaysPrevious && positionMs > 10_000L

/** True when both markers are present and B is later than A. */
fun abLoopReady(startMs: Long, endMs: Long): Boolean =
    startMs >= 0L && endMs > startMs

/** The service ticker asks this before seeking back to A. */
fun abLoopShouldJump(startMs: Long, endMs: Long, positionMs: Long): Boolean =
    abLoopReady(startMs, endMs) && positionMs >= endMs

/** Longest stretch a sample may be projected forward, in milliseconds. */
const val PLAYHEAD_PROJECTION_LIMIT_MS = 2_000L

/**
 * Position the UI shows [elapsedMs] after the controller reported [sampleMs].
 *
 * The media controller only publishes `currentPosition` twice a second, which
 * is too coarse for the karaoke wipe or the seek thumb. The UI projects the
 * last sample with the frame clock instead of polling harder; the cap keeps a
 * stalled sample (buffering, a blocked main thread) from running away from the
 * real playhead, and the duration keeps the projection inside the track.
 */
fun projectPlaybackPosition(
    sampleMs: Long,
    elapsedMs: Long,
    durationMs: Long,
): Long {
    val projected = sampleMs.coerceAtLeast(0L) +
        elapsedMs.coerceIn(0L, PLAYHEAD_PROJECTION_LIMIT_MS)
    return if (durationMs > 0L) projected.coerceIn(0L, durationMs) else projected
}

/**
 * True when the one-shot stop-after flag should pause the current track. The
 * headroom lets the 100 ms ticker pause before ExoPlayer advances.
 */
fun stopAfterShouldStop(
    enabled: Boolean,
    isPlaying: Boolean,
    durationMs: Long,
    positionMs: Long,
): Boolean =
    enabled &&
        isPlaying &&
        durationMs > 0L &&
        positionMs >= 0L &&
        durationMs - positionMs <= 180L
