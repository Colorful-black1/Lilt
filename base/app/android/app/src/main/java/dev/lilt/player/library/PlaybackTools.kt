package dev.lilt.player.library

/**
 * Index where a new "Play next" item goes: after the current item and after a
 * contiguous block of already-pending "Play next" items, so successive calls
 * keep FIFO order instead of pushing the newest item to the front.
 */
fun playNextInsertIndex(
    itemCount: Int,
    currentIndex: Int,
    isPendingPlayNext: (Int) -> Boolean,
): Int {
    if (itemCount <= 0 || currentIndex < 0) return itemCount.coerceAtLeast(0)
    var index = (currentIndex + 1).coerceAtMost(itemCount)
    while (index < itemCount && isPendingPlayNext(index)) index += 1
    return index
}

/** Same strict ten-second boundary as the desktop previous button. */
fun restartOnPrevious(positionMs: Long, alwaysPrevious: Boolean): Boolean =
    !alwaysPrevious && positionMs > 10_000L

/** True when both markers are present and B is later than A. */
fun abLoopReady(startMs: Long, endMs: Long): Boolean =
    startMs >= 0L && endMs > startMs

/** Queue neighbours used by the mini player's interactive swipe preview. */
data class MiniPlayerNeighborIds(
    val previousId: Long?,
    val nextId: Long?,
)

/**
 * Resolves the player's true neighbours for the mini player preview. The
 * indices come from Media3 (`nextMediaItemIndex` / `previousMediaItemIndex`),
 * so shuffle order and repeat modes are already applied; the linear queue is
 * only used to map those indices back to media ids. `wrapNext` mirrors the
 * next button, which returns to the first item at the end of a queue.
 */
fun miniPlayerNeighborIds(
    queueIds: List<Long>,
    nextIndex: Int,
    previousIndex: Int,
    wrapNext: Boolean = false,
): MiniPlayerNeighborIds {
    if (queueIds.size <= 1) return MiniPlayerNeighborIds(null, null)
    val nextId = when {
        nextIndex in queueIds.indices -> queueIds[nextIndex]
        wrapNext -> queueIds.first()
        else -> null
    }
    val previousId = queueIds.getOrNull(previousIndex)
    return MiniPlayerNeighborIds(previousId = previousId, nextId = nextId)
}

/**
 * Resolves the release of a horizontal drag: -1 for previous, 1 for next and
 * 0 to spring back. A drag left of zero targets next; a drag right of zero
 * targets previous. A quick flick shortens the distance needed.
 */
fun miniSwipeDirection(
    offsetPx: Float,
    velocityPxPerSec: Float,
    distanceThresholdPx: Float,
    flingThresholdPxPerSec: Float,
): Int {
    if (!offsetPx.isFinite() || !velocityPxPerSec.isFinite()) return 0
    val distance = distanceThresholdPx.coerceAtLeast(0f)
    val fling = flingThresholdPxPerSec.coerceAtLeast(0f)
    if (offsetPx <= -distance || (offsetPx < 0f && fling > 0f && velocityPxPerSec <= -fling)) {
        return 1
    }
    if (offsetPx >= distance || (offsetPx > 0f && fling > 0f && velocityPxPerSec >= fling)) {
        return -1
    }
    return 0
}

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
