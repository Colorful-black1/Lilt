package dev.lilt.player.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableLongState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import dev.lilt.player.PlayerUiState
import dev.lilt.player.library.projectPlaybackPosition
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.isActive
import kotlin.coroutines.coroutineContext

/**
 * Playback position that advances once per frame instead of once per
 * controller sample.
 *
 * The media controller publishes `currentPosition` about twice a second, which
 * is fine for a `mm:ss` label but far too coarse for the karaoke wipe: the fill
 * moved in half-second bursts. [Playhead] keeps the last authoritative sample,
 * projects it with the frame clock and snaps on every new sample, so the wipe
 * and the seek rail move every frame while the ViewModel keeps its cheap poll.
 *
 * Read [position] in a draw scope or a `derivedStateOf`, never in composition:
 * it changes on every frame.
 */
@Stable
class Playhead internal constructor(private val frame: State<Long>) {
    /** Current playback position in milliseconds. */
    val position: Long get() = frame.value
}

/**
 * How long a released seek is shown before the interpolated playhead takes over
 * again. One controller sample is enough for a seek to be published, so the
 * thumb never jumps back first.
 */
internal const val SEEK_HOLD_MS = 650L

@Composable
fun rememberPlayhead(player: State<PlayerUiState>, position: State<Long>): Playhead {
    val frame = remember { mutableLongStateOf(0L) }
    LaunchedEffect(player, position) {
        snapshotFlow {
            val state = player.value
            PlayheadSample(position.value, state.isPlaying, state.durationMs)
        }
            .distinctUntilChanged()
            .collectLatest { sample ->
                frame.longValue = sample.positionMs
                if (!sample.isPlaying) return@collectLatest
                followPlayhead(frame, sample.positionMs, sample.durationMs)
            }
    }
    return remember(frame) { Playhead(frame) }
}

/**
 * A playhead for a caller that owns the play/pause flags but receives the
 * position as a separate state. The position is read inside snapshotFlow, so
 * the caller does not recompose on every controller sample.
 */
@Composable
fun rememberPlayhead(isPlaying: Boolean, durationMs: Long, position: State<Long>): Playhead {
    val frame = remember { mutableLongStateOf(0L) }
    LaunchedEffect(isPlaying, durationMs, position) {
        snapshotFlow {
            PlayheadSample(position.value, isPlaying, durationMs)
        }
            .distinctUntilChanged()
            .collectLatest { sample ->
                frame.longValue = sample.positionMs
                if (!sample.isPlaying) return@collectLatest
                followPlayhead(frame, sample.positionMs, sample.durationMs)
            }
    }
    return remember(frame) { Playhead(frame) }
}

/**
 * A playhead driven by the shared player state. That state is read inside an
 * effect, so a position-only sample never recomposes the caller.
 */
@Composable
fun rememberPlayhead(player: State<PlayerUiState>): Playhead {
    val frame = remember { mutableLongStateOf(0L) }
    LaunchedEffect(player) {
        snapshotFlow {
            val state = player.value
            PlayheadSample(state.positionMs, state.isPlaying, state.durationMs)
        }
            .distinctUntilChanged()
            .collectLatest { sample ->
                frame.longValue = sample.positionMs
                if (!sample.isPlaying) return@collectLatest
                followPlayhead(frame, sample.positionMs, sample.durationMs)
            }
    }
    return remember(frame) { Playhead(frame) }
}

/**
 * A playhead for callers that already hold the position values. Prefer the
 * [PlayerUiState] overload where the whole screen would otherwise recompose on
 * every sample.
 */
@Composable
fun rememberPlayhead(positionMs: Long, isPlaying: Boolean, durationMs: Long): Playhead {
    val frame = remember { mutableLongStateOf(positionMs) }
    LaunchedEffect(positionMs, isPlaying, durationMs) {
        frame.longValue = positionMs
        if (!isPlaying) return@LaunchedEffect
        followPlayhead(frame, positionMs, durationMs)
    }
    return remember(frame) { Playhead(frame) }
}

private data class PlayheadSample(
    val positionMs: Long,
    val isPlaying: Boolean,
    val durationMs: Long,
)

/**
 * Writes the projected position on every frame until the coroutine is
 * cancelled, which happens as soon as a new sample arrives, the track pauses
 * or the surface leaves composition.
 */
private suspend fun followPlayhead(
    frame: MutableLongState,
    positionMs: Long,
    durationMs: Long,
) {
    val anchor = System.nanoTime()
    while (coroutineContext.isActive) {
        withFrameNanos { frameTime ->
            val elapsedMs = (frameTime - anchor) / 1_000_000L
            val projected = projectPlaybackPosition(positionMs, elapsedMs, durationMs)
            if (projected != frame.longValue) frame.longValue = projected
        }
    }
}
