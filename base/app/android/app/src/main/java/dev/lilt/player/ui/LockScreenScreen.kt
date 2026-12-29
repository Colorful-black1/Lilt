package dev.lilt.player.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.KeyboardArrowLeft
import androidx.compose.material.icons.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.lilt.player.LockScreenState
import dev.lilt.player.data.LyricsEntity
import dev.lilt.player.library.activeLrcLine
import dev.lilt.player.library.lockAxisAbortedVertical
import dev.lilt.player.library.lockAxisHorizontal
import dev.lilt.player.library.lockSwipeUnlockTriggered
import dev.lilt.player.library.lyricLineProgress
import dev.lilt.player.library.parseLrc
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay

@Composable
fun LockScreenScreen(
    state: LockScreenState,
    positionMs: State<Long>,
    lyrics: LyricsEntity?,
    isFavorite: Boolean,
    onPlayPause: () -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onSeek: (Long) -> Unit,
    onCyclePlaybackMode: () -> Unit,
    onToggleFavorite: () -> Unit,
    onUnlock: () -> Unit,
) {
    BackHandler(onBack = onUnlock)
    val language = LocalLanguage.current
    var dragDistance by remember { mutableFloatStateOf(0f) }
    var dragging by remember { mutableStateOf(false) }
    val unlockThreshold = with(LocalDensity.current) { 104.dp.toPx() }
    val touchSlopPx = with(LocalDensity.current) { 8.dp.toPx() }
    val exclusionPadPx = with(LocalDensity.current) { 4.dp.toPx() }
    // Window-space bounds of the interactive rows; touches starting inside
    // them are left entirely to SeekBar and the transport/hint buttons.
    var rootWinRect by remember { mutableStateOf(Rect.Zero) }
    var seekWinRect by remember { mutableStateOf(Rect.Zero) }
    var transportWinRect by remember { mutableStateOf(Rect.Zero) }
    var hintWinRect by remember { mutableStateOf(Rect.Zero) }
    // Feedback for the swipe: the whole lock surface follows the finger
    // horizontally and springs back when the drag stops short.
    val contentOffset by animateFloatAsState(
        targetValue = dragDistance,
        animationSpec = if (dragging) {
            snap()
        } else {
            spring(dampingRatio = 0.62f, stiffness = 480f)
        },
        label = "lock-drag-offset",
    )

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.Black)
            .onGloballyPositioned { rootWinRect = it.boundsInWindow() }
            .pointerInput(unlockThreshold, touchSlopPx, exclusionPadPx) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val downWin = down.position + rootWinRect.topLeft
                    if (
                        seekWinRect.containsPadded(downWin, exclusionPadPx) ||
                        transportWinRect.containsPadded(downWin, exclusionPadPx) ||
                        hintWinRect.containsPadded(downWin, exclusionPadPx)
                    ) {
                        return@awaitEachGesture
                    }

                    var locked = false
                    var cancelled = false
                    dragDistance = 0f
                    dragging = false
                    try {
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) {
                                // Normal finger-up arrives as Release; system cancellation does not.
                                if (event.type != PointerEventType.Release) cancelled = true
                                break
                            }
                            val dx = change.position.x - down.position.x
                            val dy = change.position.y - down.position.y
                            if (!locked) {
                                when {
                                    lockAxisAbortedVertical(dx, dy, touchSlopPx) -> {
                                        cancelled = true
                                        break
                                    }
                                    lockAxisHorizontal(dx, dy, touchSlopPx) -> {
                                        locked = true
                                        dragging = true
                                    }
                                }
                            }
                            if (locked) {
                                dragDistance = dx.coerceIn(-unlockThreshold * 1.6f, unlockThreshold * 1.6f)
                                change.consume()
                            }
                        }
                    } catch (ce: CancellationException) {
                        dragging = false
                        dragDistance = 0f
                        throw ce
                    }
                    dragging = false
                    val finalOffset = if (cancelled) 0f else dragDistance
                    if (!cancelled && lockSwipeUnlockTriggered(finalOffset, unlockThreshold)) {
                        onUnlock()
                    } else {
                        dragDistance = 0f
                    }
                }
            },
    ) {
        AlbumArt(
            albumId = state.albumId,
            modifier = Modifier.fillMaxSize().alpha(0.42f),
            corner = 0.dp,
            showNote = false,
        )
        Box(
            Modifier
                .fillMaxSize()
                .background(
                    Brush.verticalGradient(
                        listOf(
                            Color.Black.copy(alpha = 0.22f),
                            Color.Black.copy(alpha = 0.42f),
                            Color.Black.copy(alpha = 0.92f),
                        ),
                    ),
                ),
        )
        BoxWithConstraints(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer { translationX = contentOffset }
                .windowInsetsPadding(WindowInsets.statusBars)
                .windowInsetsPadding(WindowInsets.navigationBars)
                .padding(horizontal = 26.dp),
        ) {
            val compact = maxHeight < 700.dp
            // The lock surface re-reads the player four times a second; the
            // karaoke wipe and the slider read this instead so they move once
            // per frame.
            val playhead = rememberPlayhead(state.isPlaying, state.durationMs, positionMs)
            val coverSize = if (compact) {
                minOf(maxWidth * 0.42f, maxHeight * 0.20f).coerceIn(92.dp, 148.dp)
            } else {
                // Cap the cover so tall screens give the extra height to the
                // lyric window instead of a larger artwork square.
                minOf(maxWidth * 0.62f, maxHeight * 0.26f).coerceIn(150.dp, 200.dp)
            }
            val playSize = if (compact) 64.dp else 76.dp
            val sideSize = if (compact) 48.dp else 52.dp
            val transportIcon = if (compact) 32.dp else 36.dp
            Column(
                modifier = Modifier.fillMaxSize(),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Spacer(Modifier.height(if (compact) 6.dp else 12.dp))
                LockScreenClock(language, compact)
                Spacer(Modifier.height(if (compact) 10.dp else 18.dp))
                Box(
                    modifier = Modifier
                        .size(coverSize)
                        .shadow(26.dp, RoundedCornerShape(20.dp))
                        .clip(RoundedCornerShape(20.dp)),
                ) {
                    AlbumArt(
                        albumId = state.albumId,
                        modifier = Modifier.fillMaxSize(),
                        corner = 20.dp,
                    )
                }
                Spacer(Modifier.height(if (compact) 10.dp else 16.dp))
                val subtitle = listOf(state.artist, state.album)
                    .filter { it.isNotBlank() }
                    .joinToString(" · ")
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        state.title.ifBlank { t("Nothing playing", "暂无播放") },
                        color = Color.White,
                        style = if (compact) {
                            MaterialTheme.typography.titleMedium
                        } else {
                            MaterialTheme.typography.titleLarge
                        },
                        textAlign = TextAlign.Center,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (subtitle.isNotBlank()) {
                        Spacer(Modifier.height(4.dp))
                        Text(
                            subtitle,
                            color = Color.White.copy(alpha = 0.72f),
                            style = MaterialTheme.typography.bodySmall,
                            textAlign = TextAlign.Center,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Spacer(Modifier.height(if (compact) 4.dp else 8.dp))
                LockScreenLyrics(
                    lyrics = lyrics,
                    hasTrack = state.hasTrack,
                    playhead = playhead,
                    compact = compact,
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                )
                Spacer(Modifier.height(if (compact) 4.dp else 8.dp))
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onGloballyPositioned { seekWinRect = it.boundsInWindow() },
                ) {
                    LockScreenProgress(
                        state = state,
                        playhead = playhead,
                        onSeek = onSeek,
                        compact = compact,
                    )
                }
                Spacer(Modifier.height(if (compact) 8.dp else 14.dp))
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onGloballyPositioned { transportWinRect = it.boundsInWindow() },
                ) {
                    LockScreenTransport(
                        state = state,
                        compact = compact,
                        playSize = playSize,
                        sideSize = sideSize,
                        transportIcon = transportIcon,
                        isFavorite = isFavorite,
                        onPlayPause = onPlayPause,
                        onPrevious = onPrevious,
                        onNext = onNext,
                        onCyclePlaybackMode = onCyclePlaybackMode,
                        onToggleFavorite = onToggleFavorite,
                    )
                }
                Spacer(Modifier.height(if (compact) 8.dp else 14.dp))
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onGloballyPositioned { hintWinRect = it.boundsInWindow() },
                ) {
                    UnlockHint(onUnlock = onUnlock)
                }
                Spacer(Modifier.height(if (compact) 4.dp else 10.dp))
            }
        }
    }
}

@Composable
private fun LockScreenClock(language: String, compact: Boolean) {
    val now by produceState(initialValue = LocalDateTime.now()) {
        while (true) {
            value = LocalDateTime.now()
            delay(1_000L)
        }
    }
    val dateFormatter = remember(language) {
        DateTimeFormatter.ofPattern(
            if (language == "zh") "M月d日 EEE" else "EEE, MMM d",
            if (language == "zh") Locale.CHINA else Locale.ENGLISH,
        )
    }
    val dateText = remember(language, now.year, now.monthValue, now.dayOfMonth) {
        dateFormatter.format(now)
    }
    val timeText = "%02d:%02d".format(now.hour, now.minute)
    Text(
        dateText,
        color = Color.White.copy(alpha = 0.72f),
        style = MaterialTheme.typography.bodyLarge,
    )
    Spacer(Modifier.height(2.dp))
    Text(
        timeText,
        color = Color.White,
        fontSize = if (compact) 48.sp else 64.sp,
        fontWeight = FontWeight.Light,
        letterSpacing = (-2).sp,
        maxLines = 1,
    )
}

/**
 * A five-line window that follows the active LRC line. Only the window is
 * composed, so long lyrics never push the active line outside the viewport;
 * a one-line slide keeps the highlight in the middle as playback advances.
 */
@Composable
private fun LockScreenLyrics(
    lyrics: LyricsEntity?,
    hasTrack: Boolean,
    playhead: Playhead,
    compact: Boolean,
    modifier: Modifier = Modifier,
) {
    val document = remember(lyrics?.text) { parseLrc(lyrics?.text.orEmpty()) }
    val lineHeight = if (compact) 30.dp else 36.dp
    val reduceMotion = LocalReduceMotion.current
    if (document.isEmpty) {
        Box(modifier = modifier.clipToBounds(), contentAlignment = Alignment.Center) {
            if (hasTrack) {
                Text(
                    t("No lyrics", "暂无歌词"),
                    color = Color.White.copy(alpha = 0.42f),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        }
        return
    }
    val timed = document.timed
    val offsetMs = lyrics?.offsetMs ?: 0
    val active by remember(document, offsetMs, timed, playhead) {
        derivedStateOf {
            if (timed) activeLrcLine(document, playhead.position, offsetMs) else -1
        }
    }
    val focus = if (timed) active.coerceAtLeast(0) else 0
    val highlighted = timed && active >= 0
    BoxWithConstraints(
        modifier = modifier.clipToBounds(),
    ) {
        val viewportHeight = maxHeight
        val density = LocalDensity.current
        val lineHeightPx = with(density) { lineHeight.toPx() }
        val widthPx = with(density) { maxWidth.roundToPx() }.coerceAtLeast(1)
        val measurer = rememberTextMeasurer()
        // Keep the whole five-line window inside short screens too; a
        // two-line active lyric needs one extra row of headroom.
        val windowRadius = if (viewportHeight >= lineHeight * 5.5f) 2 else 1
        val activeStyle = remember(compact) {
            TextStyle(
                fontSize = if (compact) 15.sp else 16.sp,
                lineHeight = if (compact) 21.sp else 22.sp,
                fontWeight = FontWeight.SemiBold,
                textAlign = TextAlign.Center,
            )
        }
        AnimatedContent(
            targetState = focus,
            modifier = Modifier.fillMaxSize(),
            contentAlignment = Alignment.TopStart,
            transitionSpec = {
                if (reduceMotion) {
                    // A static window: no line slide when motion is reduced.
                    fadeIn(tween(0)) togetherWith fadeOut(tween(0))
                } else if (targetState == initialState + 1) {
                    (
                        slideInVertically(
                            animationSpec = tween(360, easing = FastOutSlowInEasing),
                            initialOffsetY = { lineHeightPx.roundToInt() },
                        ) + fadeIn(tween(140))
                        ) togetherWith (
                        slideOutVertically(
                            animationSpec = tween(360, easing = FastOutSlowInEasing),
                            targetOffsetY = { -lineHeightPx.roundToInt() },
                        ) + fadeOut(tween(90))
                        )
                } else {
                    fadeIn(tween(200)) togetherWith fadeOut(tween(120))
                }
            },
            label = "lock-lyrics",
        ) { index ->
            // A five-line window keeps every child near the viewport. A
            // single tall column would be clipped once playback moved past
            // the first few lines.
            val first = (index - windowRadius).coerceAtLeast(0)
            val last = (index + windowRadius).coerceAtMost(document.lines.lastIndex)
            val activeHeight = remember(index, widthPx, compact, document) {
                if (timed) {
                    val result = measurer.measure(
                        text = document.lines[index].text,
                        style = activeStyle,
                        constraints = Constraints(maxWidth = widthPx),
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                    lineHeight * result.lineCount.coerceAtLeast(1)
                } else {
                    lineHeight
                }
            }
            val rowsBefore = index - first
            val target = if (timed) {
                viewportHeight / 2 - (lineHeight * rowsBefore + activeHeight / 2)
            } else {
                // Plain text has no timestamps, so centre the whole block.
                viewportHeight / 2 - lineHeight * (last - first + 1) / 2
            }
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .offset(y = target),
            ) {
                for (lineIndex in first..last) {
                    val line = document.lines[lineIndex]
                    val activeLine = highlighted && lineIndex == index
                    val distance = abs(lineIndex - index)
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(if (activeLine) activeHeight else lineHeight),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (activeLine) {
                            ProgressLyricText(
                                text = line.text,
                                baseColor = Color.White,
                                progressColor = MaterialTheme.colorScheme.primary,
                                progress = {
                                    lyricLineProgress(
                                        document,
                                        lineIndex,
                                        playhead.position,
                                        offsetMs,
                                    )
                                },
                                style = activeStyle,
                                textAlign = TextAlign.Center,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        } else {
                            Text(
                                line.text,
                                color = when {
                                    !timed -> Color.White.copy(alpha = 0.76f)
                                    distance == 0 -> Color.White.copy(alpha = 0.56f)
                                    distance == 1 -> Color.White.copy(alpha = 0.66f)
                                    distance == 2 -> Color.White.copy(alpha = 0.42f)
                                    else -> Color.White.copy(alpha = 0.26f)
                                },
                                style = TextStyle(
                                    fontSize = if (compact) 14.sp else 15.sp,
                                    fontWeight = FontWeight.Normal,
                                    textAlign = TextAlign.Center,
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun LockScreenProgress(
    state: LockScreenState,
    playhead: Playhead,
    onSeek: (Long) -> Unit,
    compact: Boolean,
) {
    // Same rail geometry and drag feedback as the normal player page, adapted
    // to the lock screen's dark artwork backdrop.
    val style = SeekBarStyle(
        activeStart = Color.White,
        activeEnd = Color.White,
        inactive = Color.White.copy(alpha = 0.24f),
        tick = Color.White.copy(alpha = 0.36f),
        haloIdle = Color.White.copy(alpha = 0.10f),
        haloDragging = Color.White.copy(alpha = 0.18f),
        thumb = Color.White,
        thumbDot = Color.Black.copy(alpha = 0.32f),
        elapsed = Color.White.copy(alpha = 0.62f),
        elapsedDragging = Color.White,
        total = Color.White.copy(alpha = 0.62f),
        timeStyle = TextStyle(fontSize = if (compact) 11.sp else 12.sp),
        previewSurface = Color.Black.copy(alpha = 0.82f),
        previewContent = Color.White,
    )
    SeekBar(
        mediaId = state.mediaId,
        durationMs = state.durationMs,
        playhead = playhead,
        onSeek = onSeek,
        style = style,
        enabled = state.hasTrack && state.durationMs > 0L,
    )
}

@Composable
private fun LockScreenTransport(
    state: LockScreenState,
    compact: Boolean,
    playSize: Dp,
    sideSize: Dp,
    transportIcon: Dp,
    isFavorite: Boolean,
    onPlayPause: () -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onCyclePlaybackMode: () -> Unit,
    onToggleFavorite: () -> Unit,
) {
    val iconSize = if (compact) 26.dp else 28.dp
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            FavoriteButton(
                favorite = isFavorite,
                enabled = state.hasTrack,
                onClick = onToggleFavorite,
                activeTint = FavoriteRed,
                inactiveTint = Color.White.copy(alpha = 0.82f),
                iconSize = if (compact) 24.dp else 26.dp,
            )
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconButton(
                onClick = onPrevious,
                enabled = state.hasTrack,
                modifier = Modifier.size(sideSize),
            ) {
                Icon(
                    Icons.Rounded.SkipPrevious,
                    contentDescription = t("Previous", "上一首"),
                    tint = Color.White,
                    modifier = Modifier.size(transportIcon),
                )
            }
            val playInteraction = remember { MutableInteractionSource() }
            Box(
                modifier = Modifier
                    .size(playSize)
                    .pressScale(playInteraction, pressedScale = 0.94f, enabled = state.hasTrack)
                    .clip(CircleShape)
                    .background(Color.White.copy(alpha = 0.18f))
                    .clickable(
                        interactionSource = playInteraction,
                        indication = LocalIndication.current,
                        enabled = state.hasTrack,
                        onClick = onPlayPause,
                    ),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    if (state.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                    contentDescription = t("Play or pause", "播放或暂停"),
                    tint = Color.White,
                    modifier = Modifier.size(if (compact) 30.dp else 34.dp),
                )
            }
            IconButton(
                onClick = onNext,
                enabled = state.hasTrack,
                modifier = Modifier.size(sideSize),
            ) {
                Icon(
                    Icons.Rounded.SkipNext,
                    contentDescription = t("Next", "下一首"),
                    tint = Color.White,
                    modifier = Modifier.size(transportIcon),
                )
            }
        }
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterEnd) {
            PlaybackModeButton(
                shuffle = state.shuffle,
                repeatMode = state.repeatMode,
                enabled = state.hasTrack,
                onClick = onCyclePlaybackMode,
                activeTint = MaterialTheme.colorScheme.primary,
                inactiveTint = Color.White.copy(alpha = 0.82f),
                iconSize = iconSize,
            )
        }
    }
}

private fun Rect.containsPadded(point: Offset, padPx: Float): Boolean =
    width > 0f && height > 0f &&
        point.x >= left - padPx && point.x <= right + padPx &&
        point.y >= top - padPx && point.y <= bottom + padPx

@Composable
private fun UnlockHint(onUnlock: () -> Unit) {
    val reduceMotion = LocalReduceMotion.current
    val alphaState = rememberUnlockPulseAlpha(reduceMotion)
    val ariaLabel = t("Swipe left or right to unlock", "左右滑动解锁")
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .clickable(onClick = onUnlock)
            .semantics(mergeDescendants = true) { contentDescription = ariaLabel }
            .padding(vertical = 8.dp, horizontal = 12.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            modifier = Modifier.graphicsLayer { alpha = alphaState.value },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                Icons.Rounded.KeyboardArrowLeft,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.88f),
                modifier = Modifier.size(16.dp).offset(x = 2.dp),
            )
            Icon(
                Icons.Rounded.KeyboardArrowLeft,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.58f),
                modifier = Modifier.size(16.dp).offset(x = (-2).dp),
            )
        }
        Spacer(Modifier.width(10.dp))
        Text(
            t("Swipe left or right to unlock", "滑动解锁"),
            color = Color.White.copy(alpha = 0.86f),
            style = MaterialTheme.typography.bodyMedium,
        )
        Spacer(Modifier.width(10.dp))
        Row(
            modifier = Modifier.graphicsLayer { alpha = alphaState.value },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                Icons.Rounded.KeyboardArrowRight,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.58f),
                modifier = Modifier.size(16.dp).offset(x = 2.dp),
            )
            Icon(
                Icons.Rounded.KeyboardArrowRight,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.88f),
                modifier = Modifier.size(16.dp).offset(x = (-2).dp),
            )
        }
    }
}

/** The breathing alpha of the unlock pill; motion-reduced builds skip it. */
@Composable
private fun rememberUnlockPulseAlpha(reduceMotion: Boolean): State<Float> {
    if (reduceMotion) return remember { mutableFloatStateOf(0.85f) }
    val transition = rememberInfiniteTransition(label = "unlock")
    return transition.animateFloat(
        initialValue = 0.4f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 1_200),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "unlock-alpha",
    )
}
