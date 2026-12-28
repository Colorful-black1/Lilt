package dev.lilt.player.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.LyricsFetchStatus
import dev.lilt.player.library.LrcDocument
import dev.lilt.player.library.LrcLine
import dev.lilt.player.library.activeLrcLine
import dev.lilt.player.library.lyricLineProgress
import dev.lilt.player.library.lyricsSeekMs
import dev.lilt.player.library.parseLrc
import dev.lilt.player.library.providerLabel

/** Track identity for the header; only changes when the song changes. */
private data class HeaderTrack(
    val mediaId: Long = -1L,
    val title: String = "",
    val artist: String = "",
    val album: String = "",
    val albumId: Long = -1L,
)

/** Transport flags; only changes when playback state changes. */
private data class PlaybackFlags(
    val isPlaying: Boolean = false,
    val shuffle: Boolean = false,
    val repeatMode: Int = 0,
    val hasTrack: Boolean = false,
)

/**
 * Immersive playback lyrics. The current line stays in the middle and each
 * timed line can be tapped to seek; editing still happens in [LyricsScreen].
 *
 * The whole surface shares one cover-derived backdrop: the header is painted
 * straight onto it and the lyric viewport dissolves into it at both edges
 * instead of sitting in its own tinted box. Everything frame-paced (the wipe,
 * the seek rail, the backdrop pulse) is read in a draw scope from [Playhead]
 * and the analyser energy, so the composition only restarts when the song, the
 * playback state or the highlighted line actually changes.
 */
@Composable
fun LyricsPlayerScreen(
    vm: LiltViewModel,
    mediaId: Long,
    onBack: () -> Unit,
    onEdit: (Long) -> Unit,
) {
    // One state for the whole player, narrowed through derived states so a
    // position-only sample never restarts this screen.
    val playerState = vm.player.collectAsStateWithLifecycle()
    val positionState = vm.positionMs.collectAsStateWithLifecycle()
    val playhead = rememberPlayhead(playerState, positionState)
    val track by remember {
        derivedStateOf {
            val state = playerState.value
            HeaderTrack(
                mediaId = state.mediaId,
                title = state.title,
                artist = state.artist,
                album = state.album,
                albumId = state.albumId,
            )
        }
    }
    val playback by remember {
        derivedStateOf {
            val state = playerState.value
            PlaybackFlags(
                isPlaying = state.isPlaying,
                shuffle = state.shuffle,
                repeatMode = state.repeatMode,
                hasTrack = state.mediaId > 0L,
            )
        }
    }
    val durationMs by remember { derivedStateOf { playerState.value.durationMs } }

    val songs by vm.allSongs.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val activeMediaId = if (track.mediaId > 0L) track.mediaId else mediaId
    val stored by remember(activeMediaId) { vm.lyricsFor(activeMediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val fetchState by remember(activeMediaId) { vm.lyricsFetchFor(activeMediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val onlineLyrics by vm.onlineLyrics.collectAsStateWithLifecycle()
    val lyricsFontSize by vm.lyricsFontSize.collectAsStateWithLifecycle()
    val lyricsOpacity by vm.lyricsOpacity.collectAsStateWithLifecycle()
    val showTranslation by vm.lyricsTranslation.collectAsStateWithLifecycle()
    val visualizer by vm.visualizer.collectAsStateWithLifecycle()
    val lyricsSearch by vm.lyricsSearch.collectAsStateWithLifecycle()

    val song = remember(songs, activeMediaId) {
        songs.firstOrNull { it.mediaId == activeMediaId }
    }
    var offsetMs by remember(activeMediaId) { mutableIntStateOf(stored?.offsetMs ?: 0) }
    LaunchedEffect(activeMediaId, stored?.offsetMs) {
        stored?.let { offsetMs = it.offsetMs }
    }
    val document = remember(stored?.text) { parseLrc(stored?.text.orEmpty()) }
    val listState = rememberLazyListState()
    val alpha = lyricsOpacity.coerceIn(0.35f, 1f)
    val albumId = song?.albumId ?: track.albumId
    val colors = rememberCoverColors(albumId)
    val spectrumState = rememberSpectrumState(
        playing = playback.isPlaying,
        mediaId = activeMediaId,
        enabled = visualizer,
        emitBars = false,
    )
    val lowEnergy = spectrumState.lowEnergy
    // The heart follows the playing track even when that track is missing from
    // the filtered library list, otherwise a tap writes the database and the
    // icon never fills.
    val favorite = activeMediaId > 0L && activeMediaId in favoriteIds
    val title = song?.title?.takeIf { it.isNotBlank() }
        ?: track.title.ifBlank { t("Lyrics", "歌词") }
    val subtitle = listOf(
        song?.artist?.takeIf { it.isNotBlank() } ?: track.artist,
        song?.album?.takeIf { it.isNotBlank() } ?: track.album,
    ).filter { it.isNotBlank() }.joinToString(" · ")
    val storedProvider = stored?.provider.orEmpty()
    val sourceChip = when {
        storedProvider.isNotBlank() -> {
            val (sourceEn, sourceZh) = providerLabel(storedProvider)
            t(sourceEn, sourceZh)
        }
        !stored?.source.isNullOrBlank() -> lyricsSourceLabel(stored?.source)
        else -> ""
    }
    val ambiguousCount = if (fetchState?.status == LyricsFetchStatus.AMBIGUOUS) {
        fetchState?.candidateCount ?: 0
    } else {
        0
    }
    val versionChip = if (!document.isEmpty && ambiguousCount > 1) {
        "$ambiguousCount ${t("versions", "个版本")}"
    } else {
        null
    }

    // This page paints its own chrome instead of using a Scaffold, so it has to
    // provide the content colour itself: without it the untinted icons
    // (previous, next, back, versions, edit) fall back to Compose's black
    // default and disappear on the dark backdrop.
    CompositionLocalProvider(
        LocalContentColor provides MaterialTheme.colorScheme.onBackground,
    ) {
        Box(Modifier.fillMaxSize()) {
            ImmersiveBackdrop(colors, playing = playback.isPlaying, dim = 0.72f, energy = lowEnergy)
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.statusBars)
                    .windowInsetsPadding(WindowInsets.navigationBars),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                LyricsHeader(
                    title = title,
                    subtitle = subtitle,
                    albumId = albumId,
                    sourceChip = sourceChip,
                    versionChip = versionChip,
                    onBack = onBack,
                    onVersions = if (onlineLyrics && !document.isEmpty) {
                        { vm.openLyricsSearch(activeMediaId) }
                    } else {
                        null
                    },
                    onEdit = if (document.isEmpty) null else {
                        { onEdit(activeMediaId) }
                    },
                )

                if (document.isEmpty) {
                    LyricsMissingBlock(
                        modifier = Modifier.fillMaxWidth().weight(1f),
                        fetchState = fetchState,
                        onlineLyrics = onlineLyrics,
                        onRetry = { vm.retryOnlineLyrics(activeMediaId) },
                        onCandidates = { vm.openLyricsSearch(activeMediaId) },
                        onEdit = { onEdit(activeMediaId) },
                    )
                } else {
                    LyricsLines(
                        document = document,
                        playhead = playhead,
                        offsetMs = offsetMs,
                        listState = listState,
                        lyricsFontSize = lyricsFontSize,
                        alpha = alpha,
                        showTranslation = showTranslation,
                        onSeekLine = { lineTimeMs ->
                            vm.seekTo(lyricsSeekMs(lineTimeMs, offsetMs))
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .padding(horizontal = 20.dp)
                            .lyricEdgeFade(),
                    )
                }

                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 20.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    if (document.timed) {
                        LyricsOffsetControls(
                            offsetMs = offsetMs,
                            onOffsetChange = {
                                offsetMs = it
                                vm.setLyricsOffset(activeMediaId, it)
                            },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    Spacer(Modifier.height(4.dp))
                    SeekBar(
                        mediaId = track.mediaId,
                        durationMs = durationMs,
                        playhead = playhead,
                        onSeek = vm::seekTo,
                    )
                    Spacer(Modifier.height(4.dp))
                    LyricsTransport(
                        player = playerState,
                        favorite = favorite,
                        vm = vm,
                    )
                    Spacer(Modifier.height(12.dp))
                }
            }
        }
    }

    if (lyricsSearch.visible) {
        LyricsSearchDialog(
            state = lyricsSearch,
            onKeyword = vm::setLyricsSearchKeyword,
            onSearch = vm::refreshLyricsSearch,
            onSelect = vm::selectLyricsHit,
            onUse = vm::saveSelectedLyricsHit,
            onDismiss = vm::dismissLyricsSearch,
        )
    }
}

/**
 * One continuous header block instead of a page title bar plus a separate
 * info row: cover, title, artist and the lyric source all sit on the shared
 * backdrop with no surface or divider of their own.
 */
@Composable
private fun LyricsHeader(
    title: String,
    subtitle: String,
    albumId: Long,
    sourceChip: String,
    versionChip: String?,
    onBack: () -> Unit,
    onVersions: (() -> Unit)?,
    onEdit: (() -> Unit)?,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = 4.dp, end = 6.dp, top = 2.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onBack, modifier = Modifier.size(40.dp)) {
            Icon(
                Icons.Rounded.ArrowBack,
                contentDescription = t("Back", "返回"),
                modifier = Modifier.size(22.dp),
            )
        }
        AlbumArt(albumId = albumId, modifier = Modifier.size(42.dp), corner = 12.dp)
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(
                title,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
                style = TextStyle(
                    fontSize = 18.sp,
                    lineHeight = 23.sp,
                    fontWeight = FontWeight.SemiBold,
                ),
            )
            if (subtitle.isNotBlank() || sourceChip.isNotBlank() || versionChip != null) {
                Spacer(Modifier.height(3.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (subtitle.isNotBlank()) {
                        Text(
                            subtitle,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f, fill = false),
                        )
                    }
                    if (sourceChip.isNotBlank()) {
                        Spacer(Modifier.width(6.dp))
                        HeaderChip(sourceChip, MaterialTheme.colorScheme.primary)
                    }
                    versionChip?.let { label ->
                        Spacer(Modifier.width(4.dp))
                        HeaderChip(
                            label = label,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            onClick = onVersions,
                        )
                    }
                }
            }
        }
        if (onVersions != null) {
            IconButton(onClick = onVersions, modifier = Modifier.size(40.dp)) {
                Icon(
                    Icons.Rounded.QueueMusic,
                    contentDescription = t("Lyrics versions", "歌词版本"),
                    modifier = Modifier.size(22.dp),
                )
            }
        }
        if (onEdit != null) {
            IconButton(onClick = onEdit, modifier = Modifier.size(40.dp)) {
                Icon(
                    Icons.Rounded.Edit,
                    contentDescription = t("Edit lyrics", "编辑歌词"),
                    modifier = Modifier.size(20.dp),
                )
            }
        }
    }
}

@Composable
private fun HeaderChip(
    label: String,
    color: Color,
    onClick: (() -> Unit)? = null,
) {
    Text(
        label,
        style = MaterialTheme.typography.labelSmall,
        color = color,
        maxLines = 1,
        modifier = Modifier
            .clip(RoundedCornerShape(8.dp))
            .background(color.copy(alpha = 0.12f))
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier)
            .padding(horizontal = 7.dp, vertical = 2.dp),
    )
}

/**
 * Soft top and bottom edges for the lyric viewport. The old version painted a
 * dark scrim rectangle over the list, which left a visible box inside the
 * padded content column; this erases the lyric layer itself to transparent, so
 * lines dissolve into the backdrop at any width.
 */
private fun Modifier.lyricEdgeFade(): Modifier = graphicsLayer {
    compositingStrategy = CompositingStrategy.Offscreen
}.drawWithContent {
    drawContent()
    val top = 26.dp.toPx()
    val bottom = 42.dp.toPx()
    // A viewport shorter than both bands keeps its content: fading there would
    // erase the whole list instead of its edges.
    if (size.height > top + bottom) {
        drawRect(
            brush = Brush.verticalGradient(
                0f to Color.Black,
                1f to Color.Transparent,
                startY = 0f,
                endY = top,
            ),
            size = Size(size.width, top),
            blendMode = BlendMode.DstOut,
        )
        drawRect(
            brush = Brush.verticalGradient(
                0f to Color.Transparent,
                1f to Color.Black,
                startY = size.height - bottom,
                endY = size.height,
            ),
            topLeft = Offset(0f, size.height - bottom),
            size = Size(size.width, bottom),
            blendMode = BlendMode.DstOut,
        )
    }
}

@Composable
private fun LyricsLines(
    document: LrcDocument,
    playhead: Playhead,
    offsetMs: Int,
    listState: LazyListState,
    lyricsFontSize: Float,
    alpha: Float,
    showTranslation: Boolean,
    onSeekLine: (Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    // Only the highlighted index depends on playback here; deriving it keeps
    // the frame-driven playhead out of composition.
    val active by remember(document, offsetMs, playhead) {
        derivedStateOf { activeLrcLine(document, playhead.position, offsetMs) }
    }
    val activeTargetSize = (lyricsFontSize + 7f).coerceIn(20f, 32f)
    val inactiveTargetSize = (lyricsFontSize + 2f).coerceIn(15f, 24f)
    val activeTextStyle = TextStyle(
        fontSize = activeTargetSize.sp,
        lineHeight = (activeTargetSize * 1.45f).sp,
        fontWeight = FontWeight.SemiBold,
    )
    val activeTranslationStyle = TextStyle(
        fontSize = (activeTargetSize * 0.72f).sp,
        lineHeight = (activeTargetSize * 1.18f).sp,
    )
    val rowVerticalPadding = 5.dp
    val measurer = rememberTextMeasurer()
    BoxWithConstraints(modifier) {
        val density = LocalDensity.current
        val viewportPx = with(density) { maxHeight.toPx() }
        val textWidthPx = with(density) {
            (maxWidth - 28.dp).roundToPx().coerceAtLeast(1)
        }
        fun activeMainHeight(line: LrcLine): Int = measurer.measure(
            text = AnnotatedString(line.text),
            style = activeTextStyle.copy(textAlign = TextAlign.Center),
            overflow = TextOverflow.Ellipsis,
            maxLines = 3,
            constraints = Constraints(maxWidth = textWidthPx),
        ).size.height
        fun activeTranslationHeight(line: LrcLine): Int {
            val translation = line.translation
            if (!showTranslation || translation.isNullOrBlank()) return 0
            return measurer.measure(
                text = AnnotatedString(translation),
                style = activeTranslationStyle.copy(textAlign = TextAlign.Center),
                overflow = TextOverflow.Ellipsis,
                maxLines = 2,
                constraints = Constraints(maxWidth = textWidthPx),
            ).size.height
        }
        val targetHeightPx = remember(
            active,
            document,
            showTranslation,
            textWidthPx,
            lyricsFontSize,
            density,
        ) {
            val line = document.lines.getOrNull(active)
            if (line == null) {
                0
            } else {
                activeMainHeight(line) + activeTranslationHeight(line) +
                    with(density) { (rowVerticalPadding * 2).roundToPx() }
            }
        }
        val centerOffset = if (targetHeightPx > 0) {
            ((targetHeightPx - viewportPx) * 0.5f).toInt()
        } else {
            (-(viewportPx * 0.5f) + with(density) { 16.dp.toPx() }).toInt()
        }
        LaunchedEffect(active, viewportPx, targetHeightPx) {
            if (active >= 0) {
                listState.animateScrollToItem(
                    active + if (document.timed) 1 else 0,
                    centerOffset,
                )
            }
        }
        LazyColumn(
            state = listState,
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            if (document.timed) {
                item { Spacer(Modifier.height(maxHeight / 2)) }
            }
            itemsIndexed(
                document.lines,
                key = { index, line -> "$index:${line.timeMs}" },
            ) { index, line ->
                val isActive = index == active
                val played = active >= 0 && index < active
                val targetSize = if (isActive) activeTargetSize else inactiveTargetSize
                val size by animateFloatAsState(
                    targetValue = targetSize,
                    animationSpec = tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
                    label = "lyric-size",
                )
                val emphasis by animateFloatAsState(
                    targetValue = when {
                        isActive -> 1f
                        played -> 0.46f
                        else -> 0.76f
                    },
                    animationSpec = tween(210, easing = LiltMotion.EaseOut),
                    label = "lyric-emphasis",
                )
                val activeBackground = if (isActive) {
                    MaterialTheme.colorScheme.primary.copy(alpha = 0.10f)
                } else {
                    Color.Transparent
                }
                val color = when {
                    isActive -> MaterialTheme.colorScheme.primary.copy(alpha = alpha * emphasis)
                    played -> MaterialTheme.colorScheme.onSurfaceVariant
                        .copy(alpha = alpha * emphasis)
                    else -> MaterialTheme.colorScheme.onSurfaceVariant
                        .copy(alpha = alpha * emphasis)
                }
                // Reserve the active-size layout height even while this line is
                // inactive. The row height then never changes when the active
                // line switches, so animateScrollToItem's final snap cannot
                // leave a visible jump.
                val mainSlotPx = remember(line.text, activeTextStyle, textWidthPx, measurer) {
                    activeMainHeight(line)
                }
                val translation = line.translation
                val showLineTranslation = showTranslation && !translation.isNullOrBlank()
                val translationSlotPx = remember(
                    translation,
                    showTranslation,
                    activeTranslationStyle,
                    textWidthPx,
                    measurer,
                ) {
                    activeTranslationHeight(line)
                }
                val mainSlotHeight = with(density) {
                    (mainSlotPx + 1).toDp()
                }
                val translationSlotHeight = with(density) {
                    (translationSlotPx + if (translationSlotPx > 0) 1 else 0).toDp()
                }
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(activeBackground, RoundedCornerShape(14.dp))
                        .clickable(enabled = document.timed) { onSeekLine(line.timeMs) }
                        .padding(horizontal = 14.dp, vertical = rowVerticalPadding),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box(
                        modifier = Modifier.fillMaxWidth().height(mainSlotHeight),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (isActive) {
                            ProgressLyricText(
                                text = line.text,
                                textAlign = TextAlign.Center,
                                maxLines = 3,
                                overflow = TextOverflow.Ellipsis,
                                baseColor = MaterialTheme.colorScheme.onSurfaceVariant
                                    .copy(alpha = alpha),
                                progressColor = MaterialTheme.colorScheme.primary
                                    .copy(alpha = alpha),
                                progress = {
                                    lyricLineProgress(document, index, playhead.position, offsetMs)
                                },
                                style = TextStyle(
                                    fontSize = size.sp,
                                    lineHeight = (size * 1.45f).sp,
                                    fontWeight = FontWeight.SemiBold,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        } else {
                            Text(
                                line.text,
                                textAlign = TextAlign.Center,
                                maxLines = 3,
                                overflow = TextOverflow.Ellipsis,
                                style = TextStyle(
                                    fontSize = size.sp,
                                    lineHeight = (size * 1.45f).sp,
                                    fontWeight = FontWeight.Normal,
                                ),
                                color = color,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                    if (showLineTranslation) {
                        Box(
                            modifier = Modifier.fillMaxWidth().height(translationSlotHeight),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                translation.orEmpty(),
                                textAlign = TextAlign.Center,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                                style = TextStyle(
                                    fontSize = (size * 0.72f).sp,
                                    lineHeight = (size * 1.18f).sp,
                                ),
                                color = color.copy(alpha = color.alpha * 0.72f),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            }
            if (document.timed) {
                item { Spacer(Modifier.height(maxHeight / 2)) }
            }
        }
    }
}

@Composable
private fun LyricsMissingBlock(
    fetchState: dev.lilt.player.data.LyricsFetchEntity?,
    onlineLyrics: Boolean,
    onRetry: () -> Unit,
    onCandidates: () -> Unit,
    onEdit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val status = fetchState?.status ?: LyricsFetchStatus.IDLE
    val muted = MaterialTheme.colorScheme.onSurfaceVariant
    Box(
        modifier = modifier,
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier
                .widthIn(max = 360.dp)
                .fillMaxWidth()
                .padding(horizontal = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(
                Icons.Rounded.Lyrics,
                contentDescription = null,
                tint = muted.copy(alpha = 0.5f),
                modifier = Modifier.size(36.dp),
            )
            Spacer(Modifier.height(10.dp))
            Text(
                t("No lyrics yet", "还没有歌词"),
                style = MaterialTheme.typography.titleMedium.copy(
                    fontSize = 19.sp,
                    fontWeight = FontWeight.SemiBold,
                ),
            )
            Spacer(Modifier.height(8.dp))
            when (status) {
                LyricsFetchStatus.FETCHING -> Row(
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Looking up lyrics…", "正在获取歌词…"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = muted,
                    )
                }
                LyricsFetchStatus.NOT_FOUND -> Text(
                    t(
                        "No verified lyrics match was found for this track.",
                        "没有找到可靠的歌词匹配。",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    color = muted,
                    textAlign = TextAlign.Center,
                )
                LyricsFetchStatus.INSTRUMENTAL -> Text(
                    t(
                        "This track is listed as instrumental.",
                        "这首歌被标记为纯音乐。",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    color = muted,
                    textAlign = TextAlign.Center,
                )
                LyricsFetchStatus.AMBIGUOUS -> Text(
                    t(
                        "Found ${fetchState?.candidateCount ?: 0} lyrics versions.",
                        "找到 ${fetchState?.candidateCount ?: 0} 个歌词版本。",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    color = muted,
                    textAlign = TextAlign.Center,
                )
                LyricsFetchStatus.ERROR -> Text(
                    t(
                        "Could not fetch lyrics: ${fetchState?.error.orEmpty()}",
                        "获取歌词失败：${fetchState?.error.orEmpty()}",
                    ),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.error,
                    textAlign = TextAlign.Center,
                )
                else -> Text(
                    if (onlineLyrics) {
                        t(
                            "Search online, or add lyrics from this phone.",
                            "可以联网搜索，也可以手动添加本地歌词。",
                        )
                    } else {
                        t(
                            "Online lyrics are off in Settings. You can still add lyrics from this phone.",
                            "在线歌词已关闭，可在设置中开启；也可以手动添加本地歌词。",
                        )
                    },
                    style = MaterialTheme.typography.bodyMedium,
                    color = muted,
                    textAlign = TextAlign.Center,
                )
            }
            Spacer(Modifier.height(16.dp))
            if (status == LyricsFetchStatus.AMBIGUOUS) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Button(onClick = onCandidates) {
                        Text(t("Choose version", "选择版本"))
                    }
                    OutlinedButton(onClick = onRetry) {
                        Text(t("Search again", "重新搜索"))
                    }
                }
                Spacer(Modifier.height(2.dp))
                TextButton(onClick = onEdit) {
                    Text(t("Edit or import lyrics", "编辑或导入歌词"))
                }
            } else {
                Button(onClick = onEdit) {
                    Text(t("Edit or import lyrics", "编辑或导入歌词"))
                }
                if (onlineLyrics && status != LyricsFetchStatus.FETCHING) {
                    val searchLabel = if (status == LyricsFetchStatus.IDLE) {
                        t("Search online", "搜索在线歌词")
                    } else {
                        t("Search again", "重新搜索")
                    }
                    TextButton(onClick = onRetry) {
                        Text(searchLabel)
                    }
                }
            }
        }
    }
}

@Composable
private fun LyricsTransport(
    player: State<PlayerUiState>,
    favorite: Boolean,
    vm: LiltViewModel,
) {
    val state = player.value
    val hasTrack = state.mediaId > 0L
    CenteredTransport(
        isPlaying = state.isPlaying,
        onPrevious = vm::previous,
        onPlayPause = vm::togglePlayPause,
        onNext = vm::next,
        enabled = hasTrack,
        playSize = 68.dp,
        sideSize = 50.dp,
        iconSize = 34.dp,
        leading = {
            FavoriteButton(
                favorite = favorite,
                enabled = hasTrack,
                onClick = { if (hasTrack) vm.toggleFavorite(state.mediaId) },
            )
        },
        trailing = {
            PlaybackModeButton(
                shuffle = state.shuffle,
                repeatMode = state.repeatMode,
                enabled = hasTrack,
                onClick = vm::cyclePlaybackMode,
            )
        },
    )
}
