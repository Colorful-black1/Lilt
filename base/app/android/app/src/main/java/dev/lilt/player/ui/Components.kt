package dev.lilt.player.ui

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.os.Build
import android.util.LruCache
import android.util.Size
import android.widget.Toast
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.KeyboardArrowUp
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.PlaylistPlay
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.media3.common.Player
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.clampLyricsOffset
import dev.lilt.player.library.miniSwipeDirection
import dev.lilt.player.library.restartOnPrevious
import dev.lilt.player.library.rowSwipeSettleOffset
import dev.lilt.player.playback.PlaybackMode
import dev.lilt.player.playback.playbackMode
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.Collections
import kotlin.math.abs
import kotlin.math.absoluteValue

private val artCache: LruCache<Long, Bitmap> =
    object : LruCache<Long, Bitmap>(64) {}

private suspend fun loadAlbumArt(albumId: Long, resolver: android.content.ContentResolver): Bitmap? {
    if (albumId <= 0) return null
    artCache.get(albumId)?.let { return it }
    return withContext(Dispatchers.IO) {
        runCatching {
            val uri = android.net.Uri.parse("content://media/external/audio/albumart/$albumId")
            val bitmap = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                resolver.loadThumbnail(uri, Size(320, 320), null)
            } else {
                resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it) }
            }
            if (bitmap != null) artCache.put(albumId, bitmap)
            bitmap
        }.getOrNull()
    }
}

private val artPalettes = listOf(
    Color(0xFF5B4BC4) to Color(0xFFEAA574),
    Color(0xFF2E6F63) to Color(0xFF9BC49A),
    Color(0xFF8C4B5F) to Color(0xFFE6A0B4),
    Color(0xFF365C8D) to Color(0xFF8FB7F0),
    Color(0xFF6D4C8C) to Color(0xFFB4A4F4),
)

fun artBrush(seed: Long): Brush {
    val pair = artPalettes[(seed.absoluteValue % artPalettes.size).toInt()]
    return Brush.linearGradient(listOf(pair.first, pair.second))
}

/**
 * Four colours taken from the current cover. They are intentionally dark
 * enough for white copy, and the fallback uses the same seed palette as the
 * generated cover so the first frame does not flash a different hue.
 */
data class CoverColors(
    val base: Color,
    val deep: Color,
    val tint: Color,
    val glow: Color,
)

private val coverColorCache = LruCache<Long, CoverColors>(64)

private fun hsvColor(hue: Float, saturation: Float, value: Float): Color {
    val color = android.graphics.Color.HSVToColor(
        floatArrayOf(
            hue.coerceIn(0f, 360f),
            saturation.coerceIn(0f, 1f),
            value.coerceIn(0f, 1f),
        ),
    )
    return Color(color)
}

private fun fallbackCoverColors(seed: Long): CoverColors {
    val pair = artPalettes[(seed.absoluteValue % artPalettes.size).toInt()]
    return CoverColors(
        base = lerp(pair.first, Color(0xFF050507), 0.52f),
        deep = lerp(pair.first, Color(0xFF020203), 0.78f),
        tint = lerp(pair.second, Color.White, 0.16f),
        glow = lerp(pair.second, pair.first, 0.26f),
    )
}

private fun extractCoverColors(bitmap: Bitmap): CoverColors? {
    val sampleW = minOf(bitmap.width, 56)
    val sampleH = minOf(bitmap.height, 56)
    if (sampleW <= 0 || sampleH <= 0) return null
    val width = maxOf(1, bitmap.width / sampleW)
    val height = maxOf(1, bitmap.height / sampleH)
    val columns = bitmap.width / width
    val rows = bitmap.height / height
    if (columns <= 0 || rows <= 0) return null
    val pixels = IntArray(columns * rows)
    bitmap.getPixels(pixels, 0, columns, 0, 0, columns, rows)

    val counts = IntArray(8 * 8 * 8)
    val sumR = IntArray(counts.size)
    val sumG = IntArray(counts.size)
    val sumB = IntArray(counts.size)
    val hsv = FloatArray(3)
    for (pixel in pixels) {
        val alpha = pixel ushr 24 and 0xFF
        if (alpha < 160) continue
        val r = pixel ushr 16 and 0xFF
        val g = pixel ushr 8 and 0xFF
        val b = pixel and 0xFF
        val max = maxOf(r, g, b)
        val min = minOf(r, g, b)
        if (max < 20 || min > 242 || max - min < 8) continue
        val index = (r shr 5 shl 6) or (g shr 5 shl 3) or (b shr 5)
        counts[index]++
        sumR[index] += r
        sumG[index] += g
        sumB[index] += b
    }

    var best = -1
    var bestScore = 0f
    for (index in counts.indices) {
        val count = counts[index]
        if (count == 0) continue
        val r = sumR[index] / count
        val g = sumG[index] / count
        val b = sumB[index] / count
        android.graphics.Color.colorToHSV(android.graphics.Color.rgb(r, g, b), hsv)
        val brightness = hsv[2].coerceIn(0f, 1f)
        val score = count * (0.35f + hsv[1]) * (0.55f + brightness * 0.65f)
        if (score > bestScore) {
            bestScore = score
            best = index
        }
    }
    if (best < 0) return null
    val count = counts[best]
    val r = sumR[best] / count
    val g = sumG[best] / count
    val b = sumB[best] / count
    android.graphics.Color.colorToHSV(android.graphics.Color.rgb(r, g, b), hsv)
    val hue = hsv[0]
    val sat = hsv[1].coerceAtLeast(0.16f)
    return CoverColors(
        base = hsvColor(hue, sat * 0.62f, 0.22f),
        deep = hsvColor(hue, sat * 0.72f, 0.09f),
        tint = hsvColor(hue, sat * 0.72f, 0.84f),
        glow = hsvColor((hue + 24f) % 360f, sat * 0.64f, 0.70f),
    )
}

@Composable
fun rememberCoverColors(albumId: Long): CoverColors {
    val context = LocalContext.current
    val fallback = remember(albumId) {
        coverColorCache.get(albumId) ?: fallbackCoverColors(albumId)
    }
    val colors by produceState(initialValue = fallback, albumId) {
        coverColorCache.get(albumId)?.let {
            value = it
            return@produceState
        }
        // Album-art decoding and the 56×56 colour sample are both off the main
        // thread. The previous version sampled the bitmap after `loadAlbumArt`
        // resumed on the UI dispatcher, which made the first open of a full
        // player hitch for a whole frame on slower phones.
        val extracted = withContext(Dispatchers.Default) {
            val bitmap = loadAlbumArt(albumId, context.contentResolver)
                ?: return@withContext null
            extractCoverColors(bitmap)
        }
        extracted?.let {
            coverColorCache.put(albumId, it)
            value = it
        }
    }
    return colors
}

@Composable
fun AlbumArt(
    albumId: Long,
    modifier: Modifier = Modifier,
    corner: Dp = 10.dp,
    showNote: Boolean = true,
    crossfade: Boolean = true,
) {
    val context = LocalContext.current
    val cached = remember(albumId) { artCache.get(albumId) }
    val bitmap by produceState<Bitmap?>(initialValue = cached, albumId) {
        if (cached == null) {
            value = loadAlbumArt(albumId, context.contentResolver)
        }
    }
    val content: @Composable (Bitmap?) -> Unit = { image ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(artBrush(albumId)),
            contentAlignment = Alignment.Center,
        ) {
            if (image != null) {
                Image(
                    bitmap = image.asImageBitmap(),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.matchParentSize(),
                )
            } else if (showNote) {
                Icon(
                    Icons.Rounded.MusicNote,
                    contentDescription = null,
                    tint = Color.White.copy(alpha = 0.82f),
                    modifier = Modifier.size(28.dp),
                )
            }
        }
    }
    if (crossfade) {
        Crossfade(
            targetState = bitmap,
            animationSpec = tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
            label = "album-art",
            modifier = modifier.clip(RoundedCornerShape(corner)),
        ) { image -> content(image) }
    } else {
        Box(modifier = modifier.clip(RoundedCornerShape(corner))) {
            content(bitmap)
        }
    }
}

@Composable
fun EmptyState(title: String, body: String, action: (@Composable () -> Unit)? = null) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 28.dp, vertical = 44.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier.size(62.dp).clip(CircleShape)
                .background(MaterialTheme.colorScheme.surfaceVariant),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                Icons.Rounded.MusicNote,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.size(28.dp),
            )
        }
        Spacer(Modifier.height(16.dp))
        Text(title, style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.onSurface)
        Spacer(Modifier.height(6.dp))
        Text(
            body,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (action != null) {
            Spacer(Modifier.height(16.dp))
            action()
        }
    }
}

@Composable
fun SectionTitle(text: String, trailing: (@Composable () -> Unit)? = null) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text.uppercase(),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.weight(1f),
        )
        trailing?.invoke()
    }
}

enum class SongAction { PlayNext, AddToQueue, AddToPlaylist, EditTags, Delete }

@Composable
private fun SongTitle(title: String, highlight: String?, isCurrent: Boolean) {
    val color = if (isCurrent) MaterialTheme.colorScheme.primary
    else MaterialTheme.colorScheme.onSurface
    val needle = highlight.orEmpty().trim()
    val index = if (needle.isEmpty()) -1 else title.indexOf(needle, ignoreCase = true)
    if (index < 0) {
        Text(
            title,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.titleMedium,
            color = color,
        )
        return
    }
    val marked = buildAnnotatedString {
        append(title.substring(0, index))
        withStyle(
            SpanStyle(
                color = MaterialTheme.colorScheme.primary,
                fontWeight = FontWeight.SemiBold,
            )
        ) {
            append(title.substring(index, index + needle.length))
        }
        append(title.substring(index + needle.length))
    }
    Text(
        marked,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.titleMedium,
        color = color,
    )
}

/**
 * R1 song row: 46dp cover (11dp corner), 64dp min height, rounded 14dp face.
 *
 * - Non-selection/non-reorder tail: duration (>=400dp wide), compact favorite, overflow [R1DropdownMenu].
 * - [showQuickQueue] is kept for source compatibility only; R1 moves enqueue into the overflow menu
 *   and the left-swipe drawer.
 * - Left-swipe drawer (enabled when not selecting/reordering): reveal up to 160dp with `下一首` / `入队`
 *   buttons (52dp release threshold). Vertical intent aborts unconsumed so parent scroll wins; the
 *   rightmost 132dp (tail buttons) never starts a swipe. [LocalR1SwipeHost] keeps at most one row open.
 */
@Composable
fun SongRow(
    song: SongEntity,
    isCurrent: Boolean,
    isFavorite: Boolean = false,
    onToggleFavorite: (() -> Unit)? = null,
    onClick: () -> Unit,
    onAction: (SongAction) -> Unit,
    onRemove: (() -> Unit)? = null,
    subtitle: String? = null,
    selectionMode: Boolean = false,
    selected: Boolean = false,
    highlight: String? = null,
    onMoveUp: (() -> Unit)? = null,
    onMoveDown: (() -> Unit)? = null,
    showQuickQueue: Boolean = true,
) {
    var menu by remember { mutableStateOf(false) }
    val compact = LocalConfiguration.current.screenWidthDp < 400
    val context = LocalContext.current
    val haptics = LocalHapticFeedback.current
    val addedToQueueMessage = t("Added to queue", "已加入队列")
    val addToQueue = {
        haptics.performHapticFeedback(ToggleHaptic)
        onAction(SongAction.AddToQueue)
        Toast.makeText(context, addedToQueueMessage, Toast.LENGTH_SHORT).show()
    }
    val reordering = onMoveUp != null || onMoveDown != null
    val swipeEnabled = !selectionMode && !reordering
    val scheme = MaterialTheme.colorScheme
    val pageBg = scheme.background
    // Opaque row face so the underlying swipe drawer never bleeds through at rest.
    val faceColor = when {
        selected -> lerp(pageBg, scheme.primary, 0.17f)
        isCurrent -> lerp(pageBg, scheme.primary, 0.11f)
        else -> pageBg
    }
    val rowShape = RoundedCornerShape(14.dp)
    val reduceMotion = LocalReduceMotion.current
    val swipeOffset = remember(song.mediaId) { mutableFloatStateOf(0f) }
    val scope = rememberCoroutineScope()
    var settleJob by remember(song.mediaId) { mutableStateOf<Job?>(null) }
    val swipeHost = LocalR1SwipeHost.current
    val density = LocalDensity.current
    val maxPx = with(density) { 160.dp.toPx() }
    val triggerPx = with(density) { 52.dp.toPx() }
    val slopPx = with(density) { 8.dp.toPx() }
    val excludeRightPx = with(density) { 132.dp.toPx() }

    val animateSwipeTo: (Float, Int) -> Unit = { target, durationMs ->
        settleJob?.cancel()
        settleJob = null
        val start = swipeOffset.floatValue
        if (reduceMotion || start == target) {
            swipeOffset.floatValue = target
        } else {
            settleJob = scope.launch {
                Animatable(start).animateTo(
                    targetValue = target,
                    animationSpec = tween(durationMs, easing = LiltMotion.EaseOut),
                ) {
                    swipeOffset.floatValue = value
                }
            }
        }
    }
    val closeSwipe: () -> Unit = {
        if (swipeHost.openId == song.mediaId) swipeHost.openId = null
        animateSwipeTo(0f, LiltMotion.FastMs)
    }

    LaunchedEffect(swipeHost.openId, song.mediaId, reduceMotion) {
        if (swipeHost.openId != song.mediaId && swipeOffset.floatValue != 0f) {
            animateSwipeTo(0f, LiltMotion.StandardMs)
        }
    }
    LaunchedEffect(swipeEnabled) {
        if (!swipeEnabled) {
            settleJob?.cancel()
            settleJob = null
            if (swipeHost.openId == song.mediaId) swipeHost.openId = null
            swipeOffset.floatValue = 0f
        }
    }

    Box(modifier = Modifier.fillMaxWidth()) {
        if (swipeEnabled) {
            Box(
                modifier = Modifier.matchParentSize(),
                contentAlignment = Alignment.CenterEnd,
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxHeight()
                        .width(160.dp)
                        .clip(rowShape)
                        .background(scheme.primary.copy(alpha = 0.14f)),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .clickable {
                                closeSwipe()
                                onAction(SongAction.PlayNext)
                            },
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Icon(
                            Icons.Rounded.PlaylistPlay,
                            contentDescription = null,
                            tint = scheme.primary,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(Modifier.height(2.dp))
                        Text(
                            t("Next", "下一首"),
                            fontSize = 11.sp,
                            color = scheme.primary,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                        )
                    }
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .background(scheme.primary.copy(alpha = 0.06f))
                            .clickable {
                                closeSwipe()
                                addToQueue()
                            },
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Icon(
                            Icons.Rounded.QueueMusic,
                            contentDescription = null,
                            tint = scheme.primary,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(Modifier.height(2.dp))
                        Text(
                            t("Queue", "入队"),
                            fontSize = 11.sp,
                            color = scheme.primary,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                        )
                    }
                }
            }
        }

        Surface(
            color = faceColor,
            shape = rowShape,
            modifier = Modifier
                .fillMaxWidth()
                .clip(rowShape)
                .graphicsLayer { translationX = swipeOffset.floatValue }
                .pointerInput(song.mediaId, swipeEnabled, maxPx, triggerPx, slopPx, excludeRightPx, reduceMotion) {
                    if (!swipeEnabled) return@pointerInput
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        // Never steal gestures starting on the duration/heart/more tail zone.
                        if (down.position.x > size.width - excludeRightPx) {
                            return@awaitEachGesture
                        }
                        var locked = false
                        var rawOffset = swipeOffset.floatValue
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id }
                            if (change == null || !change.pressed) break
                            val totalDx = change.position.x - down.position.x
                            val totalDy = change.position.y - down.position.y
                            if (!locked) {
                                if (abs(totalDy) > slopPx && abs(totalDy) > abs(totalDx)) {
                                    // Vertical intent: leave events unconsumed for LazyColumn.
                                    break
                                }
                                if (abs(totalDx) > slopPx && abs(totalDx) > abs(totalDy)) {
                                    locked = true
                                    settleJob?.cancel()
                                    settleJob = null
                                    rawOffset = swipeOffset.floatValue
                                }
                            }
                            if (locked) {
                                val deltaX = change.positionChange().x
                                rawOffset = (rawOffset + deltaX).coerceIn(-maxPx, 0f)
                                swipeOffset.floatValue = rawOffset
                                change.consume()
                            }
                        }
                        if (locked) {
                            val settle = rowSwipeSettleOffset(swipeOffset.floatValue, maxPx, triggerPx)
                            if (settle < 0f) {
                                swipeHost.openId = song.mediaId
                            } else if (swipeHost.openId == song.mediaId) {
                                swipeHost.openId = null
                            }
                            animateSwipeTo(settle, 240)
                        }
                    }
                },
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 64.dp)
                    .liltClickable(
                        pressedScale = 0.99f,
                        onClick = {
                            if (swipeOffset.floatValue < -2f) {
                                closeSwipe()
                            } else {
                                if (swipeHost.openId != null) swipeHost.openId = null
                                onClick()
                            }
                        },
                    )
                    .padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AlbumArt(
                    albumId = song.albumId,
                    modifier = Modifier.size(46.dp),
                    corner = 11.dp,
                    crossfade = false,
                )
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    SongTitle(
                        title = song.title,
                        highlight = highlight,
                        isCurrent = isCurrent,
                    )
                    Text(
                        subtitle ?: listOf(song.artist, song.album)
                            .filter { it.isNotBlank() }
                            .joinToString(" · "),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        style = MaterialTheme.typography.bodyMedium,
                        color = scheme.onSurfaceVariant,
                    )
                }
                if (selectionMode) {
                    Checkbox(checked = selected, onCheckedChange = null)
                    return@Row
                }
                if (!compact) {
                    Text(
                        formatDuration(song.durationMs),
                        fontSize = 11.5.sp,
                        color = scheme.onSurfaceVariant,
                        modifier = Modifier.padding(end = 2.dp),
                    )
                }
                if (reordering) {
                    IconButton(
                        onClick = { onMoveUp?.invoke() },
                        enabled = onMoveUp != null,
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(Icons.Rounded.KeyboardArrowUp, t("Move up", "上移"))
                    }
                    IconButton(
                        onClick = { onMoveDown?.invoke() },
                        enabled = onMoveDown != null,
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(Icons.Rounded.KeyboardArrowDown, t("Move down", "下移"))
                    }
                    return@Row
                }
                if (onToggleFavorite != null) {
                    FavoriteButton(
                        favorite = isFavorite,
                        enabled = true,
                        onClick = onToggleFavorite,
                        compact = true,
                        iconSize = 20.dp,
                        modifier = Modifier.size(38.dp),
                    )
                }
                R1DropdownMenu(
                    expanded = menu,
                    onExpandedChange = { menu = it },
                    trigger = { open ->
                        IconButton(onClick = open, modifier = Modifier.size(38.dp)) {
                            Icon(
                                Icons.Rounded.MoreVert,
                                contentDescription = t("More", "更多"),
                                tint = scheme.onSurfaceVariant,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                    },
                ) {
                    R1MenuItem(
                        text = t("Play next", "下一首播放"),
                        icon = Icons.Rounded.PlaylistPlay,
                        onClick = { menu = false; onAction(SongAction.PlayNext) },
                    )
                    R1MenuItem(
                        text = t("Add to queue", "加入队列"),
                        icon = Icons.Rounded.QueueMusic,
                        onClick = { menu = false; addToQueue() },
                    )
                    R1MenuItem(
                        text = t("Add to playlist", "加入歌单"),
                        icon = Icons.Rounded.PlaylistAdd,
                        onClick = { menu = false; onAction(SongAction.AddToPlaylist) },
                    )
                    R1MenuItem(
                        text = t("Edit tags", "编辑标签"),
                        icon = Icons.Rounded.Edit,
                        onClick = { menu = false; onAction(SongAction.EditTags) },
                    )
                    if (onRemove != null) {
                        R1MenuItem(
                            text = t("Remove", "从当前列表移除"),
                            icon = Icons.Rounded.Close,
                            onClick = { menu = false; onRemove() },
                        )
                    }
                    R1MenuDivider()
                    R1MenuItem(
                        text = t("Delete", "删除"),
                        icon = Icons.Rounded.Delete,
                        danger = true,
                        onClick = { menu = false; onAction(SongAction.Delete) },
                    )
                }
            }
        }
    }
}

@Composable
fun FolderRow(
    name: String,
    trackCount: Int,
    durationMs: Long,
    seed: Long,
    onClick: () -> Unit,
    onPlay: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(52.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(artBrush(seed)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                Icons.Rounded.Folder,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.9f),
                modifier = Modifier.size(26.dp),
            )
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
            Text(
                "${trackCountLabel(trackCount)} · ${formatDuration(durationMs)}",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        IconButton(onClick = onPlay) {
            Icon(Icons.Rounded.PlayArrow, contentDescription = t("Play", "播放"))
        }
    }
}

@Composable
fun PlaylistRow(playlist: PlaylistSummary, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(52.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(artBrush(playlist.id + 17)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                Icons.Rounded.PlaylistPlay,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.9f),
                modifier = Modifier.size(26.dp),
            )
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(playlist.name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
            Text(
                trackCountLabel(playlist.songCount),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
fun QueueButton(count: Int, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            Icons.Rounded.QueueMusic,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
            modifier = Modifier.size(19.dp),
        )
        Spacer(Modifier.width(8.dp))
        Text(t("Playback queue", "播放队列"), style = MaterialTheme.typography.titleMedium)
        Spacer(Modifier.weight(1f))
        Text(
            if (count == 1) t("1 track", "1 首") else t("$count tracks", "$count 首"),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QueueSheet(
    state: PlayerUiState,
    songsById: Map<Long, SongEntity>,
    onDismiss: () -> Unit,
    onPlayIndex: (Int) -> Unit,
    onMove: (Int, Int) -> Unit,
    onRemove: (Int) -> Unit,
    onSaveQueue: () -> Unit,
    onOpenQueues: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val listState = rememberLazyListState()
    var editing by remember { mutableStateOf(false) }
    // Opening the queue should reveal the playing track, not always start at
    // the top of a long list. This runs once per sheet presentation.
    LaunchedEffect(Unit) {
        if (state.index in state.queueIds.indices) {
            listState.scrollToItem(state.index)
        }
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = MaterialTheme.colorScheme.surface,
        contentColor = MaterialTheme.colorScheme.onSurface,
        scrimColor = Color.Black.copy(alpha = 0.55f),
    ) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 18.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(
                        t("Playback queue", "播放队列"),
                        style = TextStyle(fontSize = 16.sp, fontWeight = FontWeight.SemiBold),
                    )
                    Text(
                        if (state.itemCount == 1) t("1 track", "1 首") else t("${state.itemCount} tracks", "${state.itemCount} 首"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.75f),
                    )
                }
                if (state.itemCount > 1) {
                    TextButton(onClick = { editing = !editing }) {
                        Text(if (editing) t("Done", "完成") else t("Edit", "编辑"))
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            if (state.queueIds.isEmpty()) {
                EmptyState(
                    title = t("The queue is empty", "队列为空"),
                    body = t("Play a song to build a queue.", "播放一首歌来建立队列。"),
                )
            } else {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxWidth().heightIn(max = 460.dp),
                ) {
                    itemsIndexed(state.queueIds, key = { index, id -> "$index-$id" }) { index, id ->
                        val song = songsById[id]
                        val current = index == state.index
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(12.dp))
                                .background(
                                    if (current) MaterialTheme.colorScheme.primary.copy(alpha = 0.10f)
                                    else Color.Transparent
                                )
                                .clickable(enabled = !editing) { onPlayIndex(index) }
                                .padding(horizontal = 8.dp, vertical = 7.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                "${index + 1}",
                                modifier = Modifier.width(24.dp),
                                style = TextStyle(fontSize = 10.5.sp),
                                color = if (current) MaterialTheme.colorScheme.primary
                                else MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                            AlbumArt(
                                albumId = song?.albumId ?: -1L,
                                modifier = Modifier.size(40.dp),
                                corner = 8.dp,
                            )
                            Spacer(Modifier.width(10.dp))
                            Column(Modifier.weight(1f)) {
                                Text(
                                    song?.title ?: t("Unknown track", "未知歌曲"),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    style = TextStyle(
                                        fontSize = 12.5.sp,
                                        fontWeight = FontWeight.Medium,
                                    ),
                                    color = if (current) MaterialTheme.colorScheme.primary
                                    else MaterialTheme.colorScheme.onSurface,
                                )
                                Text(
                                    song?.artist ?: "",
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    style = TextStyle(fontSize = 10.5.sp),
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            if (editing) {
                                IconButton(
                                    onClick = { onMove(index, index - 1) },
                                    enabled = index > 0,
                                ) {
                                    Icon(Icons.Rounded.KeyboardArrowUp, t("Move up", "上移"))
                                }
                                IconButton(
                                    onClick = { onMove(index, index + 1) },
                                    enabled = index < state.queueIds.lastIndex,
                                ) {
                                    Icon(Icons.Rounded.KeyboardArrowDown, t("Move down", "下移"))
                                }
                                IconButton(onClick = { onRemove(index) }) {
                                    Icon(
                                        Icons.Rounded.Delete,
                                        t("Remove from queue", "从队列移除"),
                                        tint = MaterialTheme.colorScheme.error,
                                    )
                                }
                            } else if (current) {
                                Icon(
                                    Icons.Rounded.PlayArrow,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.primary,
                                )
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = onSaveQueue) {
                    Text(t("Save as queue", "保存为队列"))
                }
                TextButton(onClick = onOpenQueues) {
                    Text(t("Manage queues", "管理队列"))
                }
                Spacer(Modifier.weight(1f))
                TextButton(onClick = onDismiss) { Text(t("Close", "关闭")) }
            }
            Spacer(Modifier.height(14.dp))
        }
    }
}

data class MiniTrack(
    val mediaId: Long,
    val title: String,
    val artist: String,
    val albumId: Long,
)

data class MiniTrackPreview(
    val track: MiniTrack,
    val label: String,
    val restartsCurrent: Boolean = false,
)

private const val MINI_SWIPE_SETTLE_MS = 210
private const val MINI_SWIPE_CANCEL_MS = 180
private const val MINI_SWIPE_FALLBACK_MS = 450L

private fun SongEntity.toMiniTrack() = MiniTrack(
    mediaId = mediaId,
    title = title,
    artist = artist.ifBlank { "Unknown artist" },
    albumId = albumId,
)

@Composable
fun PlayerQueueBar(
    vm: LiltViewModel,
    state: PlayerUiState,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
) {
    val allSongs by vm.allSongs.collectAsStateWithLifecycle()
    val songsById = remember(allSongs) { allSongs.associateBy { it.mediaId } }
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val previousAlways by vm.previousAlways.collectAsStateWithLifecycle()
    val positionState = vm.positionMs.collectAsStateWithLifecycle()
    var showQueue by remember { mutableStateOf(false) }
    var showSaveQueue by remember { mutableStateOf(false) }

    val previousRestarts by remember(previousAlways) {
        derivedStateOf { restartOnPrevious(positionState.value, previousAlways) }
    }
    val nextLabel = t("Next", "下一首")
    val previousLabel = t("Previous", "上一首")
    val restartLabel = t("Restart", "从头播放")
    val currentTrack = MiniTrack(state.mediaId, state.title, state.artist, state.albumId)
    // The controller resolves next/previous through Media3's own timeline, so
    // the preview follows shuffle order and the active repeat mode exactly.
    val nextPreview = state.nextMediaId?.let { id ->
        songsById[id]?.let { song -> MiniTrackPreview(song.toMiniTrack(), nextLabel) }
    }
    val previousPreview = when {
        previousRestarts && state.mediaId > 0 ->
            MiniTrackPreview(currentTrack, restartLabel, restartsCurrent = true)
        else -> state.previousMediaId?.let { id ->
            songsById[id]?.let { song -> MiniTrackPreview(song.toMiniTrack(), previousLabel) }
        }
    }

    Column {
        AnimatedVisibility(
            visible = state.itemCount > 0,
            enter = fadeIn(tween(LiltMotion.FastMs)) + expandVertically(),
            exit = fadeOut(tween(LiltMotion.PressMs)) + shrinkVertically(),
            label = "queue-bar",
        ) {
            QueueButton(state.itemCount) { showQueue = true }
        }
        MiniPlayer(
            state = state,
            positionMs = positionState,
            currentTrack = currentTrack,
            nextPreview = nextPreview,
            previousPreview = previousPreview,
            isFavorite = state.mediaId in favoriteIds,
            onOpen = onOpenPlayer,
            onToggle = vm::togglePlayPause,
            onNext = vm::next,
            onPrevious = vm::previous,
            onCyclePlaybackMode = vm::cyclePlaybackMode,
            onToggleFavorite = { if (state.mediaId > 0) vm.toggleFavorite(state.mediaId) },
        )
    }

    if (showQueue) {
        QueueSheet(
            state = state,
            songsById = songsById,
            onDismiss = { showQueue = false },
            onPlayIndex = vm::playQueueIndex,
            onMove = vm::moveCurrentQueueItem,
            onRemove = vm::removeCurrentQueueItem,
            onSaveQueue = {
                showQueue = false
                showSaveQueue = true
            },
            onOpenQueues = {
                showQueue = false
                onOpenQueues()
            },
        )
    }
    if (showSaveQueue) {
        TextPromptDialog(
            title = t("Save the current queue", "保存当前队列"),
            initial = t("Queue", "队列"),
            onDismiss = { showSaveQueue = false },
            onConfirm = {
                vm.saveCurrentQueue(it)
                showSaveQueue = false
            },
        )
    }
}

@Composable
fun MiniPlayer(
    state: PlayerUiState,
    positionMs: androidx.compose.runtime.State<Long>,
    currentTrack: MiniTrack,
    nextPreview: MiniTrackPreview?,
    previousPreview: MiniTrackPreview?,
    isFavorite: Boolean,
    onOpen: () -> Unit,
    onToggle: () -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onCyclePlaybackMode: () -> Unit,
    onToggleFavorite: () -> Unit,
) {
    AnimatedVisibility(
        visible = state.title.isNotBlank(),
        enter = slideInVertically(
            initialOffsetY = { it / 3 },
            animationSpec = tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
        ) + fadeIn(tween(LiltMotion.FastMs)) + expandVertically(),
        exit = slideOutVertically(
            targetOffsetY = { it / 4 },
            animationSpec = tween(LiltMotion.FastMs, easing = LiltMotion.EaseOut),
        ) + fadeOut(tween(LiltMotion.PressMs)) + shrinkVertically(),
        label = "mini-player",
    ) {
        val currentOnNext by rememberUpdatedState(onNext)
        val currentOnPrevious by rememberUpdatedState(onPrevious)
        val nextAvailable by rememberUpdatedState(nextPreview != null)
        val previousAvailable by rememberUpdatedState(previousPreview != null)
        val previousRestarts by rememberUpdatedState(previousPreview?.restartsCurrent == true)
        val reduceMotion = LocalReduceMotion.current
        val density = LocalDensity.current
        val swipeThreshold = with(density) { 40.dp.toPx() }
        val flingThreshold = with(density) { 560.dp.toPx() }
        val edgeResist = with(density) { 24.dp.toPx() }
        val fallbackWidth = with(density) {
            (LocalConfiguration.current.screenWidthDp.dp * 0.6f).toPx()
        }
        val scope = rememberCoroutineScope()
        // Keyed by media id: when the controller publishes the previewed
        // track, the new current track starts at the resting position in the
        // same composition, so there is no one-frame flash of the old offset.
        val dragOffset = remember(state.mediaId) { mutableFloatStateOf(0f) }
        var trackWidthPx by remember { mutableIntStateOf(0) }
        var settleJob by remember { mutableStateOf<Job?>(null) }
        val nextLabel = t("Next", "下一首")
        val previousLabel = t("Previous", "上一首")
        val shape = RoundedCornerShape(22.dp)

        LaunchedEffect(state.mediaId) {
            settleJob?.cancel()
            settleJob = null
        }

        Surface(
            color = MaterialTheme.colorScheme.surfaceContainerHigh,
            tonalElevation = 2.dp,
            shadowElevation = 10.dp,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
            shape = shape,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 4.dp)
                .clip(shape)
                .liltClickable(pressedScale = 0.99f, onClick = onOpen)
                // The bar keeps only favorite, playback mode and play/pause.
                // Track changes live on an interactive horizontal swipe:
                // the track strip follows the finger, revealing the next or
                // previous track before the release commits or springs back.
                .pointerInput(state.mediaId, reduceMotion) {
                    val velocityTracker = VelocityTracker()
                    detectHorizontalDragGestures(
                        onDragStart = {
                            settleJob?.cancel()
                            settleJob = null
                            velocityTracker.resetTracking()
                        },
                        onDragCancel = {
                            settleJob?.cancel()
                            if (reduceMotion) {
                                dragOffset.floatValue = 0f
                            } else {
                                settleJob = scope.launch {
                                    Animatable(dragOffset.floatValue).animateTo(
                                        targetValue = 0f,
                                        animationSpec = spring(
                                            dampingRatio = 0.82f,
                                            stiffness = 520f,
                                        ),
                                    ) {
                                        dragOffset.floatValue = value
                                    }
                                }
                            }
                        },
                        onHorizontalDrag = { change, dragAmount ->
                            velocityTracker.addPosition(change.uptimeMillis, change.position)
                            val width = trackWidthPx.takeIf { it > 0 }?.toFloat() ?: fallbackWidth
                            val current = dragOffset.floatValue
                            val proposed = current + dragAmount
                            dragOffset.floatValue = when {
                                proposed < 0f && nextAvailable ->
                                    proposed.coerceAtLeast(-width)
                                proposed < 0f ->
                                    (current + dragAmount * 0.28f).coerceAtLeast(-edgeResist)
                                proposed > 0f && previousAvailable ->
                                    proposed.coerceAtMost(width)
                                proposed > 0f ->
                                    (current + dragAmount * 0.28f).coerceAtMost(edgeResist)
                                else -> 0f
                            }
                        },
                        onDragEnd = {
                            val offset = dragOffset.floatValue
                            val velocity = velocityTracker.calculateVelocity().x
                            val direction = miniSwipeDirection(
                                offsetPx = offset,
                                velocityPxPerSec = velocity,
                                distanceThresholdPx = swipeThreshold,
                                flingThresholdPxPerSec = flingThreshold,
                            )
                            val width = trackWidthPx.takeIf { it > 0 }?.toFloat() ?: fallbackWidth
                            // Offset and target use the drag direction: the
                            // next strip enters from the right, so committing
                            // it moves the current strip out to the left.
                            val target = when {
                                direction > 0 && nextAvailable -> -width
                                direction < 0 && previousAvailable -> width
                                else -> 0f
                            }
                            settleJob?.cancel()
                            if (target == 0f) {
                                if (reduceMotion) {
                                    dragOffset.floatValue = 0f
                                } else {
                                    settleJob = scope.launch {
                                        Animatable(offset).animateTo(
                                            targetValue = 0f,
                                            animationSpec = spring(
                                                dampingRatio = 0.82f,
                                                stiffness = 520f,
                                            ),
                                        ) {
                                            dragOffset.floatValue = value
                                        }
                                    }
                                }
                            } else {
                                settleJob = scope.launch {
                                    if (reduceMotion) {
                                        dragOffset.floatValue = target
                                    } else {
                                        Animatable(offset).animateTo(
                                            targetValue = target,
                                            animationSpec = tween(
                                                durationMillis = MINI_SWIPE_SETTLE_MS,
                                                easing = LiltMotion.EaseOut,
                                            ),
                                        ) {
                                            dragOffset.floatValue = value
                                        }
                                    }
                                    if (target > 0f && previousRestarts) {
                                        currentOnPrevious()
                                        dragOffset.floatValue = 0f
                                    } else if (target > 0f) {
                                        currentOnPrevious()
                                    } else {
                                        currentOnNext()
                                    }
                                    // The controller normally publishes the new
                                    // media id immediately, cancelling this job
                                    // through LaunchedEffect. If nothing changed
                                    // (controller unavailable), spring back.
                                    delay(MINI_SWIPE_FALLBACK_MS)
                                    if (dragOffset.floatValue != 0f) {
                                        if (reduceMotion) {
                                            dragOffset.floatValue = 0f
                                        } else {
                                            Animatable(dragOffset.floatValue).animateTo(
                                                targetValue = 0f,
                                                animationSpec = tween(
                                                    durationMillis = MINI_SWIPE_CANCEL_MS,
                                                    easing = LiltMotion.EaseOut,
                                                ),
                                            ) {
                                                dragOffset.floatValue = value
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    )
                }
                .semantics {
                    customActions = listOf(
                        CustomAccessibilityAction(nextLabel) {
                            currentOnNext()
                            true
                        },
                        CustomAccessibilityAction(previousLabel) {
                            currentOnPrevious()
                            true
                        },
                    )
                },
        ) {
            Column {
                // The bar is a deferred read: the playhead moves every frame,
                // and only the indicator's draw phase should notice.
                val playhead = rememberPlayhead(
                    isPlaying = state.isPlaying,
                    durationMs = state.durationMs,
                    position = positionMs,
                )
                LinearProgressIndicator(
                    progress = {
                        if (state.durationMs > 0) {
                            (playhead.position.toFloat() / state.durationMs).coerceIn(0f, 1f)
                        } else {
                            0f
                        }
                    },
                    modifier = Modifier.fillMaxWidth().height(2.dp),
                    trackColor = MaterialTheme.colorScheme.surfaceVariant,
                )
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    MiniTrackStrip(
                        current = currentTrack,
                        next = nextPreview,
                        previous = previousPreview,
                        offset = dragOffset,
                        modifier = Modifier
                            .weight(1f)
                            .onSizeChanged { trackWidthPx = it.width },
                    )
                    PlaybackModeButton(
                        shuffle = state.shuffle,
                        repeatMode = state.repeatMode,
                        enabled = state.mediaId > 0,
                        onClick = onCyclePlaybackMode,
                        showLabel = false,
                        modifier = Modifier.size(38.dp),
                        iconSize = 20.dp,
                    )
                    Box(
                        modifier = Modifier
                            .padding(horizontal = 2.dp)
                            .size(38.dp)
                            .clip(CircleShape)
                            .background(MaterialTheme.colorScheme.primary)
                            .clickable(onClick = onToggle),
                        contentAlignment = Alignment.Center,
                    ) {
                        AnimatedContent(
                            targetState = state.isPlaying,
                            transitionSpec = {
                                (fadeIn(tween(LiltMotion.PressMs)) +
                                    scaleIn(initialScale = 0.72f)) togetherWith
                                    (fadeOut(tween(100)) + scaleOut(targetScale = 0.72f))
                            },
                            label = "mini-play",
                        ) { playing ->
                            Icon(
                                if (playing) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                contentDescription = t("Play or pause", "播放或暂停"),
                                tint = MaterialTheme.colorScheme.onPrimary,
                                modifier = Modifier.size(22.dp),
                            )
                        }
                    }
                    FavoriteButton(
                        favorite = isFavorite,
                        enabled = state.mediaId > 0,
                        onClick = onToggleFavorite,
                        modifier = Modifier.size(38.dp),
                        iconSize = 20.dp,
                    )
                }
            }
        }
    }
}

/**
 * The sliding track viewport. Only the cover/title/artist strip moves; the
 * queue progress and the three controls stay fixed. Offset is read inside
 * `graphicsLayer` so a drag invalidates layers without recomposing the bar.
 */
@Composable
private fun MiniTrackStrip(
    current: MiniTrack,
    next: MiniTrackPreview?,
    previous: MiniTrackPreview?,
    offset: androidx.compose.runtime.State<Float>,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier.clipToBounds()) {
        val widthPx = constraints.maxWidth.toFloat().coerceAtLeast(1f)
        MiniTrackInfo(
            track = current,
            directionLabel = null,
            modifier = Modifier.fillMaxWidth().graphicsLayer {
                val value = offset.value
                translationX = value
                alpha = 1f - 0.22f * (value.absoluteValue / widthPx).coerceIn(0f, 1f)
            },
        )
        next?.let { preview ->
            MiniTrackInfo(
                track = preview.track,
                directionLabel = preview.label,
                modifier = Modifier
                    .fillMaxWidth()
                    .clearAndSetSemantics {}
                    .graphicsLayer {
                        val value = offset.value
                        translationX = widthPx + value
                        alpha = 0.55f + 0.45f * (-value / widthPx).coerceIn(0f, 1f)
                    },
            )
        }
        previous?.let { preview ->
            MiniTrackInfo(
                track = preview.track,
                directionLabel = preview.label,
                modifier = Modifier
                    .fillMaxWidth()
                    .clearAndSetSemantics {}
                    .graphicsLayer {
                        val value = offset.value
                        translationX = -widthPx + value
                        alpha = 0.55f + 0.45f * (value / widthPx).coerceIn(0f, 1f)
                    },
            )
        }
    }
}

@Composable
private fun MiniTrackInfo(
    track: MiniTrack,
    directionLabel: String?,
    modifier: Modifier = Modifier,
) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        AlbumArt(
            albumId = track.albumId,
            modifier = Modifier
                .size(44.dp)
                .shadow(8.dp, RoundedCornerShape(10.dp)),
            corner = 10.dp,
        )
        Spacer(Modifier.width(11.dp))
        Column(Modifier.weight(1f)) {
            Text(
                track.title,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.titleMedium,
            )
            Text(
                if (directionLabel == null) track.artist else "$directionLabel · ${track.artist}",
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

/**
 * Three-zone transport: equal-width side boxes keep the previous / play /
 * next group exactly in the middle of the row, even when the side actions
 * change size or disappear.
 *
 * The play button answers a tap with the 90 ms press scale and the short icon
 * cross-fade only; nothing else animates out of it on every state change.
 */
@Composable
fun CenteredTransport(
    isPlaying: Boolean,
    onPrevious: () -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    playSize: Dp = 72.dp,
    sideSize: Dp = 52.dp,
    iconSize: Dp = 36.dp,
) {
    val primary = MaterialTheme.colorScheme.primary
    val primaryHi = lerp(primary, Color.White, 0.30f)
    val primaryLo = lerp(primary, Color.Black, 0.18f)
    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.weight(1f).padding(end = 8.dp),
            contentAlignment = Alignment.CenterEnd,
        ) {
            leading?.invoke()
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            val prevInteraction = remember { MutableInteractionSource() }
            Box(Modifier.pressScale(prevInteraction, pressedScale = 0.92f, enabled = enabled)) {
                IconButton(
                    onClick = onPrevious,
                    enabled = enabled,
                    interactionSource = prevInteraction,
                    modifier = Modifier.size(sideSize),
                ) {
                    Icon(
                        Icons.Rounded.SkipPrevious,
                        contentDescription = t("Previous", "上一首"),
                        modifier = Modifier.size(iconSize),
                    )
                }
            }
            val playInteraction = remember { MutableInteractionSource() }
            Box(contentAlignment = Alignment.Center) {
                val shape = CircleShape
                Box(
                    modifier = Modifier
                        .size(playSize)
                        .shadow(
                            elevation = 16.dp,
                            shape = shape,
                            ambientColor = primary.copy(alpha = 0.35f),
                            spotColor = primary.copy(alpha = 0.62f),
                        )
                        .clip(shape)
                        .background(
                            Brush.linearGradient(
                                listOf(primaryHi, primary, primaryLo),
                            ),
                        )
                        .alpha(if (enabled) 1f else 0.38f)
                        .pressScale(playInteraction, pressedScale = 0.92f, enabled = enabled)
                        .clickable(
                            interactionSource = playInteraction,
                            indication = LocalIndication.current,
                            enabled = enabled,
                            onClick = onPlayPause,
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    AnimatedContent(
                        targetState = isPlaying,
                        transitionSpec = {
                            (fadeIn(tween(LiltMotion.PressMs, easing = LiltMotion.EaseOut)) +
                                scaleIn(initialScale = 0.68f)) togetherWith
                                (fadeOut(tween(90)) + scaleOut(targetScale = 0.68f))
                        },
                        label = "play-pause",
                    ) { playing ->
                        Icon(
                            if (playing) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = t("Play or pause", "播放或暂停"),
                            tint = MaterialTheme.colorScheme.onPrimary,
                            modifier = Modifier.size(if (playSize >= 70.dp) 30.dp else 28.dp),
                        )
                    }
                }
            }
            val nextInteraction = remember { MutableInteractionSource() }
            Box(Modifier.pressScale(nextInteraction, pressedScale = 0.92f, enabled = enabled)) {
                IconButton(
                    onClick = onNext,
                    enabled = enabled,
                    interactionSource = nextInteraction,
                    modifier = Modifier.size(sideSize),
                ) {
                    Icon(
                        Icons.Rounded.SkipNext,
                        contentDescription = t("Next", "下一首"),
                        modifier = Modifier.size(iconSize),
                    )
                }
            }
        }
        Box(
            Modifier.weight(1f).padding(start = 8.dp),
            contentAlignment = Alignment.CenterStart,
        ) {
            trailing?.invoke()
        }
    }
}

/**
 * One transport button cycles in-order, repeat-all, repeat-one and shuffle.
 * The icon and accent colour always describe the active mode.
 */
@Composable
fun PlaybackModeButton(
    shuffle: Boolean,
    repeatMode: Int,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    activeTint: Color = MaterialTheme.colorScheme.primary,
    inactiveTint: Color = MaterialTheme.colorScheme.onSurfaceVariant,
    iconSize: Dp = 24.dp,
    showLabel: Boolean = true,
) {
    val mode = playbackMode(shuffle, repeatMode)
    val icon = when (mode) {
        PlaybackMode.Sequential -> Icons.Rounded.PlaylistPlay
        PlaybackMode.LoopAll -> Icons.Rounded.Repeat
        PlaybackMode.RepeatOne -> Icons.Rounded.RepeatOne
        PlaybackMode.Shuffle -> Icons.Rounded.Shuffle
    }
    val haptics = LocalHapticFeedback.current
    IconButton(
        onClick = {
            haptics.performHapticFeedback(ToggleHaptic)
            onClick()
        },
        enabled = enabled,
        modifier = modifier,
    ) {
        val tint = when {
            !enabled -> inactiveTint.copy(alpha = 0.38f)
            mode == PlaybackMode.Sequential -> inactiveTint
            else -> activeTint
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Icon(
                icon,
                contentDescription = playbackModeDescription(mode),
                tint = tint,
                modifier = Modifier.size(iconSize),
            )
            if (showLabel) {
                Text(
                    playbackModeShortLabel(mode),
                    color = tint,
                    fontSize = 9.sp,
                    lineHeight = 10.sp,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
private fun playbackModeShortLabel(mode: PlaybackMode): String = when (mode) {
    PlaybackMode.Sequential -> t("Order", "顺序")
    PlaybackMode.LoopAll -> t("Loop", "列表")
    PlaybackMode.RepeatOne -> t("One", "单曲")
    PlaybackMode.Shuffle -> t("Shuffle", "随机")
}

@Composable
private fun playbackModeDescription(mode: PlaybackMode): String = when (mode) {
    PlaybackMode.Sequential -> t("Play in order", "顺序播放")
    PlaybackMode.LoopAll -> t("Repeat all", "列表循环")
    PlaybackMode.RepeatOne -> t("Repeat one", "单曲循环")
    PlaybackMode.Shuffle -> t("Shuffle", "随机播放")
}

@Composable
fun FavoriteButton(
    favorite: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    activeTint: Color = FavoriteRed,
    inactiveTint: Color = MaterialTheme.colorScheme.onSurfaceVariant,
    iconSize: Dp = 24.dp,
    compact: Boolean = false,
) {
    val reduceMotion = LocalReduceMotion.current
    val haptics = LocalHapticFeedback.current
    val tint = when {
        !enabled -> inactiveTint.copy(alpha = 0.38f)
        favorite -> activeTint
        else -> inactiveTint
    }
    if (compact) {
        // Dense song rows use a static heart: no per-row Animatable, coroutine
        // or crossfade layer just to render an unselected icon.
        IconButton(
            onClick = {
                haptics.performHapticFeedback(ToggleHaptic)
                onClick()
            },
            enabled = enabled,
            modifier = modifier,
        ) {
            Icon(
                if (favorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                contentDescription = if (favorite) {
                    t("Remove favorite", "取消收藏")
                } else {
                    t("Favorite", "收藏")
                },
                tint = tint,
                modifier = Modifier.size(iconSize),
            )
        }
        return
    }
    val pop = remember { Animatable(1f) }
    var wasFavorite by remember { mutableStateOf(favorite) }
    LaunchedEffect(favorite) {
        if (favorite && !wasFavorite && !reduceMotion) {
            pop.snapTo(0.78f)
            pop.animateTo(1.16f, spring(dampingRatio = 0.52f, stiffness = 500f))
            pop.animateTo(1f, spring(dampingRatio = 0.72f, stiffness = 420f))
        } else {
            pop.animateTo(1f, tween(LiltMotion.PressMs, easing = LiltMotion.EaseOut))
        }
        wasFavorite = favorite
    }
    val animatedTint by animateColorAsState(
        targetValue = tint,
        animationSpec = tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
        label = "favorite-tint",
    )
    IconButton(
        onClick = {
            haptics.performHapticFeedback(ToggleHaptic)
            onClick()
        },
        enabled = enabled,
        modifier = modifier,
    ) {
        Icon(
            if (favorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
            contentDescription = if (favorite) {
                t("Remove favorite", "取消收藏")
            } else {
                t("Favorite", "收藏")
            },
            tint = animatedTint,
            modifier = Modifier
                .size(iconSize)
                .graphicsLayer {
                    scaleX = pop.value
                    scaleY = pop.value
                },
        )
    }
}

@Composable
fun AppBar(
    title: String,
    onBack: (() -> Unit)? = null,
    containerColor: Color = MaterialTheme.colorScheme.background,
    subtitle: String? = null,
    actions: @Composable () -> Unit = {},
) {
    Surface(
        color = containerColor,
        contentColor = MaterialTheme.colorScheme.onBackground,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = if (onBack != null) 4.dp else 18.dp, end = 8.dp, top = 6.dp, bottom = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (onBack != null) {
                IconButton(onClick = onBack, modifier = Modifier.size(40.dp)) {
                    Icon(Icons.Rounded.ArrowBack, contentDescription = t("Back", "返回"))
                }
            }
            if (subtitle == null) {
                Text(
                    title,
                    style = MaterialTheme.typography.headlineMedium,
                    modifier = Modifier.weight(1f),
                )
            } else {
                Column(Modifier.weight(1f)) {
                    Text(
                        title,
                        style = TextStyle(fontSize = 14.sp, fontWeight = FontWeight.SemiBold),
                    )
                    Text(
                        subtitle,
                        style = TextStyle(
                            fontSize = 9.sp,
                            fontWeight = FontWeight.SemiBold,
                            letterSpacing = 1.1.sp,
                        ),
                        color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            actions()
        }
    }
}

@Composable
fun TextPromptDialog(
    title: String,
    initial: String = "",
    label: String = t("Name", "名称"),
    confirm: String = t("Save", "保存"),
    onDismiss: () -> Unit,
    onConfirm: (String) -> Unit,
) {
    var value by remember { mutableStateOf(initial) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = {
            OutlinedTextField(
                value = value,
                onValueChange = { value = it },
                label = { Text(label) },
                singleLine = true,
            )
        },
        confirmButton = {
            TextButton(enabled = value.isNotBlank(), onClick = { onConfirm(value.trim()) }) {
                Text(confirm)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}

@Composable
fun ConfirmDialog(
    title: String,
    body: String,
    confirm: String = t("Delete", "删除"),
    onDismiss: () -> Unit,
    onConfirm: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = { Text(body) },
        confirmButton = {
            TextButton(onClick = { onConfirm(); onDismiss() }) {
                Text(confirm, color = MaterialTheme.colorScheme.error)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}

@Composable
fun LoadingSkeleton(rows: Int = 6, modifier: Modifier = Modifier) {
    val reduceMotion = LocalReduceMotion.current
    val pulseState = if (reduceMotion) {
        null
    } else {
        rememberInfiniteTransition(label = "skeleton").animateFloat(
            initialValue = 0.32f,
            targetValue = 0.68f,
            animationSpec = infiniteRepeatable(
                animation = tween(1_200, easing = LinearEasing),
                repeatMode = RepeatMode.Reverse,
            ),
            label = "skeleton-pulse",
        )
    }
    val block = MaterialTheme.colorScheme.surfaceVariant
    Column(modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        repeat(rows) { index ->
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 9.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    Modifier
                        .size(46.dp)
                        .graphicsLayer { alpha = pulseState?.value ?: 0.55f }
                        .clip(RoundedCornerShape(10.dp))
                        .background(block),
                )
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Box(
                        Modifier
                            .fillMaxWidth(if (index % 2 == 0) 0.58f else 0.72f)
                            .height(13.dp)
                            .graphicsLayer { alpha = pulseState?.value ?: 0.55f }
                            .clip(RoundedCornerShape(7.dp))
                            .background(block),
                    )
                    Spacer(Modifier.height(8.dp))
                    Box(
                        Modifier
                            .fillMaxWidth(if (index % 3 == 0) 0.36f else 0.48f)
                            .height(9.dp)
                            .graphicsLayer { alpha = (pulseState?.value ?: 0.55f) * 0.68f }
                            .clip(RoundedCornerShape(5.dp))
                            .background(block),
                    )
                }
            }
        }
    }
}

@Composable
fun LoadingStrip(text: String) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
            Spacer(Modifier.width(10.dp))
            Text(text, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Spacer(Modifier.height(6.dp))
        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
    }
}

@Composable
fun CheckRow(checked: Boolean, label: String, onChecked: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable { onChecked(!checked) }.padding(14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(22.dp)
                .clip(RoundedCornerShape(6.dp))
                .background(
                    if (checked) MaterialTheme.colorScheme.primary
                    else MaterialTheme.colorScheme.surfaceVariant
                ),
            contentAlignment = Alignment.Center,
        ) {
            if (checked) Icon(Icons.Rounded.Check, null, tint = MaterialTheme.colorScheme.onPrimary, modifier = Modifier.size(16.dp))
        }
        Spacer(Modifier.width(12.dp))
        Text(label, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
    }
}

@Composable
fun AddChip(label: String, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(20.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .liltClickable(pressedScale = 0.95f, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.Add, null, modifier = Modifier.size(18.dp), tint = MaterialTheme.colorScheme.primary)
        Spacer(Modifier.width(4.dp))
        Text(label, style = MaterialTheme.typography.bodyMedium)
    }
}

/**
 * Compact per-song lyric timing controls. Positive values delay the lyrics,
 * so a line tagged at `t` lights up at `t + offset`.
 */
@Composable
fun LyricsOffsetControls(
    offsetMs: Int,
    onOffsetChange: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                t("Offset", "偏移") + " " +
                    (if (offsetMs > 0) "+$offsetMs" else "$offsetMs") + " ms",
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f),
            )
            if (offsetMs != 0) {
                TextButton(
                    onClick = { onOffsetChange(0) },
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 0.dp),
                ) {
                    Text(t("Reset", "重置"), style = MaterialTheme.typography.labelMedium)
                }
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            listOf(-500, -100, 100, 500).forEach { delta ->
                TextButton(
                    onClick = { onOffsetChange(clampLyricsOffset(offsetMs + delta)) },
                    modifier = Modifier.weight(1f),
                    contentPadding = PaddingValues(horizontal = 4.dp, vertical = 2.dp),
                ) {
                    Text(
                        if (delta > 0) "+$delta" else "$delta",
                        style = MaterialTheme.typography.labelMedium,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

fun formatDuration(ms: Long): String {
    val totalSeconds = (ms / 1000).coerceAtLeast(0)
    val hours = totalSeconds / 3600
    val minutes = (totalSeconds % 3600) / 60
    val seconds = totalSeconds % 60
    return if (hours > 0) "%d:%02d:%02d".format(hours, minutes, seconds)
    else "%d:%02d".format(minutes, seconds)
}

fun totalDuration(songs: List<SongEntity>): Long = songs.sumOf { it.durationMs }

@Composable
fun HeaderCover(albumId: Long, size: Dp = 72.dp) {
    AlbumArt(albumId = albumId, modifier = Modifier.size(size), corner = 14.dp)
}

@Composable
fun RowSpacer() = Spacer(Modifier.size(4.dp))
