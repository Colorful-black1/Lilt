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
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.library.activeLrcLine
import dev.lilt.player.library.lyricLineProgress
import dev.lilt.player.library.lyricsSeekMs
import dev.lilt.player.library.parseLrc
import dev.lilt.player.library.providerLabel

/**
 * Immersive playback lyrics. The current line stays in the middle and each
 * timed line can be tapped to seek; editing still happens in [LyricsScreen].
 */
@Composable
fun LyricsPlayerScreen(
    vm: LiltViewModel,
    mediaId: Long,
    onBack: () -> Unit,
    onEdit: (Long) -> Unit,
) {
    val player by vm.player.collectAsStateWithLifecycle()
    val songs by vm.allSongs.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val activeMediaId = if (player.mediaId > 0) player.mediaId else mediaId
    val stored by remember(activeMediaId) { vm.lyricsFor(activeMediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val fetchState by remember(activeMediaId) { vm.lyricsFetchFor(activeMediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val onlineLyrics by vm.onlineLyrics.collectAsStateWithLifecycle()
    val aiKeySaved by vm.aiKeySaved.collectAsStateWithLifecycle()
    val lyricsFontSize by vm.lyricsFontSize.collectAsStateWithLifecycle()
    val lyricsOpacity by vm.lyricsOpacity.collectAsStateWithLifecycle()
    val showTranslation by vm.lyricsTranslation.collectAsStateWithLifecycle()
    val visualizer by vm.visualizer.collectAsStateWithLifecycle()
    val aiLyrics by vm.aiLyrics.collectAsStateWithLifecycle()
    val lyricsSearch by vm.lyricsSearch.collectAsStateWithLifecycle()

    val song = remember(songs, activeMediaId) {
        songs.firstOrNull { it.mediaId == activeMediaId }
    }
    var offsetMs by remember(activeMediaId) { mutableIntStateOf(stored?.offsetMs ?: 0) }
    LaunchedEffect(activeMediaId, stored?.offsetMs) {
        stored?.let { offsetMs = it.offsetMs }
    }
    val document = remember(stored?.text) { parseLrc(stored?.text.orEmpty()) }
    val active = activeLrcLine(document, player.positionMs, offsetMs)
    val listState = rememberLazyListState()
    val alpha = lyricsOpacity.coerceIn(0.35f, 1f)
    val colors = rememberCoverColors(song?.albumId ?: -1L)
    val lowEnergy = rememberLowBandEnergy(
        playing = player.isPlaying,
        mediaId = activeMediaId,
        enabled = visualizer,
    )

    Box(Modifier.fillMaxSize()) {
        ImmersiveBackdrop(colors, dim = 0.72f, energy = lowEnergy)
        Scaffold(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.statusBars)
                .windowInsetsPadding(WindowInsets.navigationBars),
            containerColor = Color.Transparent,
            contentColor = MaterialTheme.colorScheme.onBackground,
            topBar = {
            AppBar(
                title = song?.title ?: t("Lyrics", "歌词"),
                onBack = onBack,
                containerColor = Color.Transparent,
                actions = {
                    if (onlineLyrics && !document.isEmpty) {
                        IconButton(onClick = { vm.openLyricsSearch(activeMediaId) }) {
                            Icon(Icons.Rounded.QueueMusic, t("Lyrics versions", "歌词版本"))
                        }
                    }
                    IconButton(onClick = { onEdit(activeMediaId) }) {
                        Icon(Icons.Rounded.Edit, t("Edit lyrics", "编辑歌词"))
                    }
                },
            )
        },
    ) { inner ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(inner)
                .padding(horizontal = 20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                AlbumArt(
                    albumId = song?.albumId ?: -1L,
                    modifier = Modifier.size(38.dp),
                    corner = 10.dp,
                )
                Spacer(Modifier.width(10.dp))
                Text(
                    listOf(song?.artist.orEmpty(), song?.album.orEmpty())
                        .filter { it.isNotBlank() }
                        .joinToString(" · "),
                    style = MaterialTheme.typography.bodyLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                val storedProvider = stored?.provider.orEmpty()
                val sourceChip = if (storedProvider.isNotBlank()) {
                    val (sourceEn, sourceZh) = providerLabel(storedProvider)
                    t(sourceEn, sourceZh)
                } else if (!stored?.source.isNullOrBlank()) {
                    lyricsSourceLabel(stored?.source)
                } else {
                    ""
                }
                if (sourceChip.isNotBlank()) {
                    Spacer(Modifier.width(8.dp))
                    Text(
                        sourceChip,
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier
                            .clip(RoundedCornerShape(8.dp))
                            .background(MaterialTheme.colorScheme.primary.copy(alpha = 0.12f))
                            .padding(horizontal = 7.dp, vertical = 2.dp),
                    )
                }
                val ambiguousCount =
                    if (fetchState?.status == dev.lilt.player.data.LyricsFetchStatus.AMBIGUOUS) {
                        fetchState?.candidateCount ?: 0
                    } else {
                        0
                    }
                if (!document.isEmpty && ambiguousCount > 1) {
                    Spacer(Modifier.width(6.dp))
                    Text(
                        "$ambiguousCount ${t("versions", "个版本")}",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier
                            .clip(RoundedCornerShape(8.dp))
                            .background(
                                MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f),
                            )
                            .clickable { vm.openLyricsSearch(activeMediaId) }
                            .padding(horizontal = 7.dp, vertical = 2.dp),
                    )
                }
            }
            Spacer(Modifier.height(6.dp))

            if (document.isEmpty) {
                Box(
                    modifier = Modifier.fillMaxWidth().weight(1f),
                    contentAlignment = Alignment.Center,
                ) {
                    Column(
                        modifier = Modifier.widthIn(max = 430.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Icon(
                            Icons.Rounded.Lyrics,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f),
                            modifier = Modifier.size(34.dp),
                        )
                        Spacer(Modifier.height(8.dp))
                        Text(
                            t("No lyrics yet", "还没有歌词"),
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Spacer(Modifier.height(4.dp))
                        Text(
                            t(
                                "Tap a timed line to seek. Lyrics stay on this phone.",
                                "点击带时间的歌词可以跳转。歌词只保存在本机。",
                            ),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                        )
                        Spacer(Modifier.height(10.dp))
                        LyricsEmptyState(
                            fetchState = fetchState,
                            onlineLyrics = onlineLyrics,
                            aiKeySaved = aiKeySaved,
                            onRetry = { vm.retryOnlineLyrics(activeMediaId) },
                            onAi = { vm.startAiLyrics(activeMediaId) },
                            onCandidates = { vm.openLyricsSearch(activeMediaId) },
                        )
                        Spacer(Modifier.height(8.dp))
                        Text(
                            t("Edit or import lyrics", "编辑或导入歌词"),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier
                                .clip(RoundedCornerShape(10.dp))
                                .clickable { onEdit(activeMediaId) }
                                .padding(horizontal = 10.dp, vertical = 6.dp),
                        )
                    }
                }
            } else {
                BoxWithConstraints(Modifier.fillMaxWidth().weight(1f)) {
                    val density = LocalDensity.current
                    val viewportPx = with(density) { maxHeight.toPx() }
                    val centerOffset =
                        (-(viewportPx * 0.5f) + with(density) { 16.dp.toPx() }).toInt()
                    LaunchedEffect(active, viewportPx) {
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
                        contentPadding = PaddingValues(vertical = 0.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        if (document.timed) {
                            item { Spacer(Modifier.height(maxHeight / 2)) }
                        }
                        itemsIndexed(document.lines) { index, line ->
                            val isActive = index == active
                            val played = active >= 0 && index < active
                            val targetSize = if (isActive) {
                                (lyricsFontSize + 7f).coerceIn(20f, 32f)
                            } else {
                                (lyricsFontSize + 2f).coerceIn(15f, 24f)
                            }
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
                            val lineScale by animateFloatAsState(
                                targetValue = if (isActive) 1.035f else 1f,
                                animationSpec = spring(
                                    dampingRatio = 0.90f,
                                    stiffness = 420f,
                                ),
                                label = "lyric-scale",
                            )
                            val activeBackground by animateColorAsState(
                                targetValue = if (isActive) {
                                    MaterialTheme.colorScheme.primary.copy(alpha = 0.10f)
                                } else {
                                    Color.Transparent
                                },
                                animationSpec = tween(220, easing = LiltMotion.EaseOut),
                                label = "lyric-background",
                            )
                            val color = when {
                                isActive -> MaterialTheme.colorScheme.primary.copy(alpha = alpha * emphasis)
                                played -> MaterialTheme.colorScheme.onSurfaceVariant
                                    .copy(alpha = alpha * emphasis)
                                else -> MaterialTheme.colorScheme.onSurfaceVariant
                                    .copy(alpha = alpha * emphasis)
                            }
                            val activeProgress = if (isActive) {
                                lyricLineProgress(
                                    document,
                                    index,
                                    player.positionMs,
                                    offsetMs,
                                )
                            } else {
                                0f
                            }
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .background(activeBackground, RoundedCornerShape(14.dp))
                                    .graphicsLayer {
                                        scaleX = lineScale
                                        scaleY = lineScale
                                    }
                                    .clip(RoundedCornerShape(14.dp))
                                    .clickable(enabled = document.timed) {
                                        vm.seekTo(lyricsSeekMs(line.timeMs, offsetMs))
                                    }
                                    .padding(horizontal = 14.dp, vertical = 8.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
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
                                        progress = activeProgress,
                                        style = TextStyle(
                                            fontSize = size.sp,
                                            lineHeight = (size * 1.45f).sp,
                                            fontWeight = FontWeight.SemiBold,
                                        ),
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
                                    )
                                }
                                val translation = line.translation
                                if (showTranslation && !translation.isNullOrBlank()) {
                                    Text(
                                        translation,
                                        textAlign = TextAlign.Center,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                        style = TextStyle(
                                            fontSize = (size * 0.72f).sp,
                                            lineHeight = (size * 1.18f).sp,
                                        ),
                                        color = color.copy(alpha = color.alpha * 0.72f),
                                    )
                                }
                            }
                        }
                        if (document.timed) {
                            item { Spacer(Modifier.height(maxHeight / 2)) }
                        }
                    }
                    val flatBackground = colors.deep.copy(alpha = 0.86f)
                    Box(
                        modifier = Modifier
                            .align(Alignment.TopCenter)
                            .fillMaxWidth()
                            .height(34.dp)
                            .background(
                                Brush.verticalGradient(
                                    listOf(flatBackground, Color.Transparent),
                                ),
                            ),
                    )
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .fillMaxWidth()
                            .height(34.dp)
                            .background(
                                Brush.verticalGradient(
                                    listOf(Color.Transparent, flatBackground),
                                ),
                            ),
                    )
                }
            }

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
            SeekBar(state = player, onSeek = vm::seekTo)
            Spacer(Modifier.height(4.dp))
            LyricsTransport(
                player = player,
                isFavorite = song != null && song.mediaId in favoriteIds,
                onToggleFavorite = { song?.let { vm.toggleFavorite(it.mediaId) } },
                vm = vm,
            )
            Spacer(Modifier.height(12.dp))
        }
        }
    }

    if (aiLyrics.visible) {
        AiLyricsDialog(
            state = aiLyrics,
            onSave = vm::saveAiLyrics,
            onDismiss = vm::dismissAiLyrics,
        )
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

@Composable
private fun LyricsTransport(
    player: PlayerUiState,
    isFavorite: Boolean,
    onToggleFavorite: () -> Unit,
    vm: LiltViewModel,
) {
    CenteredTransport(
        isPlaying = player.isPlaying,
        onPrevious = vm::previous,
        onPlayPause = vm::togglePlayPause,
        onNext = vm::next,
        playSize = 68.dp,
        sideSize = 50.dp,
        iconSize = 34.dp,
        leading = {
            FavoriteButton(
                favorite = isFavorite,
                enabled = player.mediaId > 0L,
                onClick = onToggleFavorite,
            )
        },
        trailing = {
            PlaybackModeButton(
                shuffle = player.shuffle,
                repeatMode = player.repeatMode,
                enabled = player.mediaId > 0L,
                onClick = vm::cyclePlaybackMode,
            )
        },
    )
}
