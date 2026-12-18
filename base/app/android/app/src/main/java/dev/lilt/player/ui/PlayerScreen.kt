package dev.lilt.player.ui

import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.widget.Toast
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BookmarkAdd
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.StopCircle
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.AiLyricsUiState
import dev.lilt.player.LyricsSearchUiState
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.SleepUiState
import dev.lilt.player.library.INSTRUMENTAL_LYRIC_TEXT
import dev.lilt.player.library.floatingLyricLines
import dev.lilt.player.library.inspectLyrics
import dev.lilt.player.library.lyricLineProgress
import dev.lilt.player.library.parseLrc
import dev.lilt.player.library.providerLabel
import kotlinx.coroutines.delay

@Composable
fun PlayerScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenQueues: () -> Unit,
    onOpenEqualizer: () -> Unit,
    onOpenLyrics: (Long) -> Unit,
    onOpenLyricsView: (Long) -> Unit,
    onEditTags: (Long) -> Unit,
) {
    val context = LocalContext.current
    val overlayPermissionHint = t(
        "Allow display over other apps to show floating lyrics.",
        "请允许显示在其他应用上层以显示悬浮歌词。",
    )
    val playerState = vm.player.collectAsStateWithLifecycle()
    val state by playerState
    val positionState = vm.positionMs.collectAsStateWithLifecycle()
    val songs by vm.songs.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val bookmarks by vm.bookmarks.collectAsStateWithLifecycle()
    val speed by vm.playbackSpeed.collectAsStateWithLifecycle()
    val lyricsFontSize by vm.lyricsFontSize.collectAsStateWithLifecycle()
    val lyricsOpacity by vm.lyricsOpacity.collectAsStateWithLifecycle()
    val floatingLyrics by vm.floatingLyrics.collectAsStateWithLifecycle()
    val lyrics by remember(state.mediaId) { vm.lyricsFor(state.mediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val lyricsFetch by remember(state.mediaId) { vm.lyricsFetchFor(state.mediaId) }
        .collectAsStateWithLifecycle(initialValue = null)
    val aiLyrics by vm.aiLyrics.collectAsStateWithLifecycle()
    val lyricsSearch by vm.lyricsSearch.collectAsStateWithLifecycle()
    val sleep by vm.sleep.collectAsStateWithLifecycle()
    val abLoop by vm.abLoop.collectAsStateWithLifecycle()
    val stopAfter by vm.stopAfter.collectAsStateWithLifecycle()
    val stopAfterNotice by vm.stopAfterNotice.collectAsStateWithLifecycle()
    val defaultHours by vm.sleepHours.collectAsStateWithLifecycle()
    val defaultMinutes by vm.sleepMinutes.collectAsStateWithLifecycle()
    val defaultTracks by vm.sleepTracks.collectAsStateWithLifecycle()
    val defaultWait by vm.sleepWaitTillEnd.collectAsStateWithLifecycle()
    val defaultFade by vm.sleepFade.collectAsStateWithLifecycle()
    var menu by remember { mutableStateOf(false) }
    var showSleep by remember { mutableStateOf(false) }
    var showSpeed by remember { mutableStateOf(false) }
    var showSaveQueue by remember { mutableStateOf(false) }
    var showPlaylistPicker by remember { mutableStateOf(false) }
    var showBookmark by remember { mutableStateOf(false) }
    var bookmarkPosition by remember { mutableStateOf(0L) }
    // Turning floating lyrics on without the overlay permission used to Toast
    // and throw the user into system settings. Now the request is answered in
    // place, and the switch flips by itself once the permission is granted.
    val overlayPermissionNeeded = remember { mutableStateOf(false) }
    val lifecycle = LocalLifecycleOwner.current
    DisposableEffect(lifecycle) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME &&
                overlayPermissionNeeded.value &&
                Settings.canDrawOverlays(context)
            ) {
                overlayPermissionNeeded.value = false
                vm.setFloatingLyrics(true)
            }
        }
        lifecycle.lifecycle.addObserver(observer)
        onDispose { lifecycle.lifecycle.removeObserver(observer) }
    }

    val current = remember(songs, state.mediaId) {
        songs.firstOrNull { it.mediaId == state.mediaId }
    }
    val allSongs by vm.allSongs.collectAsStateWithLifecycle()
    val songsById = remember(allSongs) { allSongs.associateBy { it.mediaId } }
    var showQueue by remember { mutableStateOf(false) }
    val currentBookmarks = remember(bookmarks, state.mediaId) {
        bookmarks.filter { it.mediaId == state.mediaId }.sortedBy { it.positionMs }
    }

    val visualizer by vm.visualizer.collectAsStateWithLifecycle()
    val colors = rememberCoverColors(state.albumId)
    val spectrumState = rememberSpectrumState(
        playing = state.isPlaying,
        mediaId = state.mediaId,
        enabled = visualizer,
    )
    val lowEnergy = spectrumState.lowEnergy
    // One interpolated playhead per surface: the controller only samples twice
    // a second, so the seek rail and the karaoke fill read this instead.
    val playhead = rememberPlayhead(playerState, positionState)
    Box(Modifier.fillMaxSize()) {
        ImmersiveBackdrop(colors, playing = state.isPlaying, dim = 1f, energy = lowEnergy)
        Scaffold(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.statusBars)
                .windowInsetsPadding(WindowInsets.navigationBars),
            containerColor = Color.Transparent,
            contentColor = MaterialTheme.colorScheme.onBackground,
            topBar = {
            AppBar(
                title = t("Now playing", "正在播放"),
                subtitle = listOf(
                    t("LOCAL", "本地"),
                    current?.album.orEmpty(),
                ).filter { it.isNotBlank() }.joinToString(" · "),
                onBack = onBack,
                containerColor = Color.Transparent,
                actions = {
                    IconButton(
                        onClick = { showSaveQueue = true },
                        enabled = state.itemCount > 0,
                    ) {
                        Icon(Icons.Rounded.PlaylistAdd, t("Save queue", "存为队列"))
                    }
                    Box {
                        IconButton(onClick = { menu = true }) {
                            Icon(Icons.Rounded.MoreVert, t("More", "更多"))
                        }
                        DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                            DropdownMenuItem(
                                text = { Text(t("Add bookmark", "添加书签")) },
                                leadingIcon = { Icon(Icons.Rounded.BookmarkAdd, null) },
                                enabled = current != null,
                                onClick = {
                                    menu = false
                                    bookmarkPosition = positionState.value
                                    showBookmark = true
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Lyrics", "歌词")) },
                                leadingIcon = { Icon(Icons.Rounded.Lyrics, null) },
                                enabled = current != null,
                                onClick = {
                                    menu = false
                                    current?.let { onOpenLyricsView(it.mediaId) }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Edit lyrics", "编辑歌词")) },
                                leadingIcon = { Icon(Icons.Rounded.Edit, null) },
                                enabled = current != null,
                                onClick = {
                                    menu = false
                                    current?.let { onOpenLyrics(it.mediaId) }
                                },
                            )
                            DropdownMenuItem(
                                text = {
                                    Text(
                                        if (abLoop.startMs != null) {
                                            t("Move A to here", "将 A 移到当前位置")
                                        } else {
                                            t("Set A for A-B loop", "设置 A-B 循环的 A 点")
                                        },
                                    )
                                },
                                enabled = current != null,
                                onClick = { menu = false; vm.markAbStart() },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Set B for A-B loop", "设置 A-B 循环的 B 点")) },
                                enabled = abLoop.startMs != null,
                                onClick = { menu = false; vm.markAbEnd() },
                            )
                            if (abLoop.active) {
                                DropdownMenuItem(
                                    text = { Text(t("Clear A-B loop", "清除 A-B 循环")) },
                                    onClick = { menu = false; vm.clearAbLoop() },
                                )
                            }
                            DropdownMenuItem(
                                text = {
                                    Text(
                                        if (stopAfter) {
                                            t("Stop after this song: on", "本曲结束后停止：开")
                                        } else {
                                            t("Stop after this song", "本曲结束后停止")
                                        },
                                    )
                                },
                                leadingIcon = { Icon(Icons.Rounded.StopCircle, null) },
                                onClick = { menu = false; vm.toggleStopAfter() },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Sleep timer", "睡眠定时")) },
                                leadingIcon = { Icon(Icons.Rounded.Timer, null) },
                                onClick = { menu = false; showSleep = true },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Playback speed", "播放速度")) },
                                leadingIcon = { Icon(Icons.Rounded.Speed, null) },
                                onClick = { menu = false; showSpeed = true },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Equalizer", "均衡器")) },
                                leadingIcon = { Icon(Icons.Rounded.Equalizer, null) },
                                onClick = { menu = false; onOpenEqualizer() },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Save as named queue", "存为命名队列")) },
                                leadingIcon = { Icon(Icons.Rounded.QueueMusic, null) },
                                enabled = state.itemCount > 0,
                                onClick = { menu = false; showSaveQueue = true },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Add to playlist", "加入歌单")) },
                                leadingIcon = { Icon(Icons.Rounded.PlaylistAdd, null) },
                                enabled = current != null,
                                onClick = { menu = false; showPlaylistPicker = true },
                            )
                            DropdownMenuItem(
                                text = { Text(t("Edit tags", "编辑标签")) },
                                leadingIcon = { Icon(Icons.Rounded.Edit, null) },
                                enabled = current != null,
                                onClick = {
                                    menu = false
                                    current?.let { onEditTags(it.mediaId) }
                                },
                            )
                        }
                    }
                },
            )
        },
    ) { inner ->
        BoxWithConstraints(Modifier.fillMaxSize().padding(inner)) {
            // The title and lyric blocks reserve their worst-case line counts so
            // a one-line lyric or title does not resize the cover. The transport
            // and quick actions live in the pinned column below, so a long lyric
            // can never push them off the screen.
            val titleBlockHeight = 56.dp
            val lyricsBlockHeight = compactLyricsHeight(lyricsFontSize)
            val showSpectrum = visualizer && state.mediaId > 0

            Column(Modifier.fillMaxSize()) {
                // Cover, lyrics, title and spectrum share the flexible upper
                // area. The cover shrinks when the phone is short or the font is
                // large, instead of pushing the controls out of the viewport.
                BoxWithConstraints(Modifier.weight(1f).fillMaxWidth()) {
                    val coverSize = minOf(maxWidth * 0.64f, 258.dp).coerceAtLeast(180.dp)
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 22.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Spacer(Modifier.height(6.dp))
                        AnimatedContent(
                            targetState = state.albumId,
                            transitionSpec = {
                                (fadeIn(tween(380, easing = LiltMotion.EaseOut)) +
                                    scaleIn(initialScale = 0.94f)) togetherWith
                                    (fadeOut(tween(210)) + scaleOut(targetScale = 1.035f))
                            },
                            label = "cover-change",
                        ) { album ->
                            ArtworkStage(
                                albumId = album,
                                colors = if (album == state.albumId) colors else rememberCoverColors(album),
                                playing = state.isPlaying,
                                size = coverSize,
                                energy = lowEnergy,
                            )
                        }
                        Spacer(Modifier.height(12.dp))
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(Modifier.weight(1f)) {
                                AnimatedContent(
                                    targetState = state.title to state.artist,
                                    modifier = Modifier.height(titleBlockHeight),
                                    contentAlignment = Alignment.CenterStart,
                                    transitionSpec = {
                                        (fadeIn(tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut)) +
                                            slideInVertically { it / 6 }) togetherWith
                                            (fadeOut(tween(LiltMotion.FastMs)) + slideOutVertically { -it / 7 })
                                    },
                                    label = "track-title",
                                ) { (title, artist) ->
                                    Column(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalAlignment = Alignment.Start,
                                        verticalArrangement = Arrangement.Center,
                                    ) {
                                        Text(
                                            title.ifBlank { t("Nothing playing", "暂无播放") },
                                            style = MaterialTheme.typography.headlineMedium.copy(
                                                fontSize = 25.sp,
                                                lineHeight = 30.sp,
                                                fontWeight = FontWeight.SemiBold,
                                            ),
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                            textAlign = TextAlign.Start,
                                        )
                                        Spacer(Modifier.height(4.dp))
                                        Text(
                                            listOf(artist, state.album)
                                                .filter { it.isNotBlank() }
                                                .joinToString(" · "),
                                            style = MaterialTheme.typography.bodyMedium,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                            if (current != null) {
                                FavoriteButton(
                                    favorite = current.mediaId in favoriteIds,
                                    enabled = true,
                                    onClick = { vm.toggleFavorite(current.mediaId) },
                                    iconSize = 24.dp,
                                )
                            }
                        }
                        if (current != null) {
                            Spacer(Modifier.height(6.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                PlayerBadge(t("LOCAL", "本地"))
                                if (current.year > 0) PlayerBadge(current.year.toString())
                                PlayerBadge(formatDuration(state.durationMs))
                            }
                        }
                        Spacer(Modifier.height(4.dp))
                        CompactLyrics(
                            text = lyrics?.text,
                            fetchState = lyricsFetch,
                            playhead = playhead,
                            offsetMs = lyrics?.offsetMs ?: 0,
                            fontSize = lyricsFontSize,
                            opacity = lyricsOpacity,
                            reservedHeight = lyricsBlockHeight,
                            onOpen = { if (state.mediaId > 0) onOpenLyricsView(state.mediaId) },
                        )
                        AnimatedVisibility(
                            visible = showSpectrum,
                            enter = fadeIn(tween(LiltMotion.StandardMs)) + expandVertically(),
                            exit = fadeOut(tween(LiltMotion.FastMs)) + shrinkVertically(),
                            label = "spectrum",
                        ) {
                            SpectrumVisualizer(
                                bars = spectrumState.bars,
                                colors = colors,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(top = 8.dp, start = 14.dp, end = 14.dp),
                            )
                        }
                    }
                }
                // Pinned controls: always visible, whatever the lyric length.
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 22.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Spacer(Modifier.height(8.dp))
                    SeekBar(
                        mediaId = state.mediaId,
                        durationMs = state.durationMs,
                        playhead = playhead,
                        onSeek = vm::seekTo,
                    )
                    Spacer(Modifier.height(2.dp))
                    CenteredTransport(
                        isPlaying = state.isPlaying,
                        onPrevious = vm::previous,
                        onPlayPause = vm::togglePlayPause,
                        onNext = vm::next,
                        enabled = current != null,
                        playSize = 70.dp,
                        sideSize = 48.dp,
                        iconSize = 30.dp,
                        trailing = {
                            PlaybackModeButton(
                                shuffle = state.shuffle,
                                repeatMode = state.repeatMode,
                                enabled = current != null,
                                onClick = vm::cyclePlaybackMode,
                                showLabel = true,
                                iconSize = 22.dp,
                                modifier = Modifier.widthIn(min = 52.dp),
                            )
                        },
                    )
                    if (speed != 1f) {
                        Spacer(Modifier.height(4.dp))
                        Text(
                            t("Speed %.2f×".format(speed), "速度 %.2f×".format(speed)),
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                    if (abLoop.active) {
                        Text(
                            "A-B ${formatDuration(abLoop.startMs ?: 0L)} – ${formatDuration(abLoop.endMs ?: 0L)}",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }
                    if (stopAfterNotice) {
                        Text(
                            t("Stopped after this song", "本曲结束后已停止"),
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                    if (sleep.active) {
                        SleepStatus(sleep)
                    }
                    Spacer(Modifier.height(14.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceEvenly,
                    ) {
                        QuickAction(
                            t("Sleep", "定时"),
                            Icons.Rounded.Timer,
                            modifier = Modifier.weight(1f),
                        ) { showSleep = true }
                        QuickAction(
                            t("Speed", "速度"),
                            Icons.Rounded.Speed,
                            modifier = Modifier.weight(1f),
                        ) { showSpeed = true }
                        QuickAction(
                            t("Add to", "添加到"),
                            Icons.Rounded.PlaylistAdd,
                            enabled = current != null,
                            modifier = Modifier.weight(1f),
                        ) {
                            if (current != null) showPlaylistPicker = true
                        }
                        QuickAction(
                            t("Queue", "队列"),
                            Icons.Rounded.QueueMusic,
                            enabled = state.itemCount > 0,
                            modifier = Modifier.weight(1f),
                        ) {
                            showQueue = true
                        }
                        QuickAction(
                            label = t("Overlay", "词"),
                            icon = Icons.Rounded.Lyrics,
                            active = floatingLyrics,
                            toggle = true,
                            modifier = Modifier.weight(1f),
                        ) {
                            val enabling = !floatingLyrics
                            if (enabling && !Settings.canDrawOverlays(context)) {
                                overlayPermissionNeeded.value = true
                            } else {
                                overlayPermissionNeeded.value = false
                                vm.setFloatingLyrics(enabling)
                            }
                        }
                    }
                    if (overlayPermissionNeeded.value && !floatingLyrics) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(top = 8.dp)
                                .clip(RoundedCornerShape(12.dp))
                                .background(MaterialTheme.colorScheme.surfaceVariant)
                                .padding(start = 10.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                Icons.Rounded.Lyrics,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(Modifier.width(8.dp))
                            Text(
                                overlayPermissionHint,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.weight(1f),
                            )
                            TextButton(
                                onClick = {
                                    runCatching {
                                        context.startActivity(
                                            Intent(
                                                Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                                                Uri.parse("package:${context.packageName}"),
                                            ),
                                        )
                                    }
                                },
                            ) {
                                Text(t("Allow", "去开启"), style = MaterialTheme.typography.labelLarge)
                            }
                        }
                    }
                    if (currentBookmarks.isNotEmpty()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState())
                                .padding(top = 8.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            currentBookmarks.forEach { bookmark ->
                                val label = bookmark.note.ifBlank {
                                    formatDuration(bookmark.positionMs)
                                }
                                Text(
                                    label,
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(12.dp))
                                        .background(MaterialTheme.colorScheme.surfaceVariant)
                                        .clickable { vm.seekTo(bookmark.positionMs) }
                                        .padding(horizontal = 10.dp, vertical = 6.dp),
                                )
                            }
                        }
                    }
                    Spacer(Modifier.height(10.dp))
                }
            }
        }
        }
    }

    if (showSleep) {
        SleepDialog(
            sleep = sleep,
            initialHours = defaultHours,
            initialMinutes = defaultMinutes,
            initialTracks = defaultTracks,
            initialWait = defaultWait,
            initialFade = defaultFade,
            onDismiss = { showSleep = false },
            onStartTime = { hours, minutes, wait, fade ->
                vm.startSleepTime(hours, minutes, wait, fade)
            },
            onStartTracks = { tracks, fade ->
                vm.startSleepTracks(tracks, fade)
            },
            onCancelTimer = vm::cancelSleep,
        )
    }
    if (showSpeed) {
        SpeedDialog(
            initial = speed,
            onDismiss = { value -> showSpeed = false; value?.let(vm::setSpeed) },
        )
    }
    if (showBookmark) {
        TextPromptDialog(
            title = t(
                "Add bookmark at ${formatDuration(bookmarkPosition)}",
                "在 ${formatDuration(bookmarkPosition)} 添加书签",
            ),
            label = t("Note (optional)", "备注（可选）"),
            onDismiss = { showBookmark = false },
            onConfirm = {
                vm.addBookmark(bookmarkPosition, it)
                showBookmark = false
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
    if (showPlaylistPicker) {
        current?.let { song ->
            AddToPlaylistSheet(
                vm = vm,
                songs = listOf(song),
                onDismiss = { showPlaylistPicker = false },
            )
        }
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

internal data class SeekBarStyle(
    val activeStart: Color,
    val activeEnd: Color,
    val inactive: Color,
    val tick: Color,
    val haloIdle: Color,
    val haloDragging: Color,
    val thumb: Color,
    val thumbDot: Color,
    val elapsed: Color,
    val elapsedDragging: Color,
    val total: Color,
    val timeStyle: TextStyle,
    val previewSurface: Color,
    val previewContent: Color,
)

@Composable
private fun playerSeekBarStyle(): SeekBarStyle {
    val scheme = MaterialTheme.colorScheme
    return SeekBarStyle(
        activeStart = lerp(scheme.primary, Color.White, 0.20f),
        activeEnd = scheme.primary,
        inactive = scheme.onSurface.copy(alpha = 0.13f),
        tick = scheme.onSurface.copy(alpha = 0.20f),
        haloIdle = scheme.primary.copy(alpha = 0.10f),
        haloDragging = scheme.primary.copy(alpha = 0.18f),
        thumb = scheme.primary,
        thumbDot = scheme.onPrimary,
        elapsed = scheme.onSurfaceVariant,
        elapsedDragging = scheme.primary,
        total = scheme.onSurfaceVariant,
        timeStyle = TextStyle(fontSize = 10.sp, fontFamily = FontFamily.Monospace),
        previewSurface = scheme.surface.copy(alpha = 0.97f),
        previewContent = scheme.onSurface,
    )
}

@Composable
internal fun SeekBar(
    mediaId: Long,
    durationMs: Long,
    playhead: Playhead,
    onSeek: (Long) -> Unit,
    style: SeekBarStyle = playerSeekBarStyle(),
    enabled: Boolean = true,
) {
    var dragging by remember(mediaId) { mutableStateOf<Float?>(null) }
    // A seek only lands in the controller sample a moment later; holding the
    // released position for that moment keeps the thumb from snapping back.
    var committed by remember(mediaId) { mutableStateOf<Long?>(null) }
    LaunchedEffect(committed) {
        if (committed == null) return@LaunchedEffect
        delay(SEEK_HOLD_MS)
        committed = null
    }
    val duration = durationMs.coerceAtLeast(1L)
    val durationKnown = durationMs > 0L
    val draggingNow = dragging != null
    val railHeight by animateDpAsState(
        targetValue = if (draggingNow) 6.dp else 3.dp,
        animationSpec = tween(LiltMotion.FastMs, easing = LiltMotion.EaseOut),
        label = "seek-rail",
    )
    val thumbScale by animateFloatAsState(
        targetValue = if (draggingNow) 1.28f else 1f,
        animationSpec = tween(LiltMotion.FastMs, easing = LiltMotion.EaseOut),
        label = "seek-thumb",
    )
    // Whole seconds only: this read happens in composition, so it must not
    // change on every frame like the playhead itself does.
    val elapsedSeconds by remember(playhead) {
        derivedStateOf { (playhead.position / 1_000L).coerceAtLeast(0L) }
    }
    val position = dragging?.let { (it * duration).toLong() }
        ?: committed
        ?: (elapsedSeconds * 1_000L)
    val seekDescription = t("Playback position", "播放进度")
    Column(Modifier.fillMaxWidth()) {
        BoxWithConstraints(
            modifier = Modifier
                .fillMaxWidth()
                .height(34.dp),
        ) {
            Canvas(
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer { alpha = if (enabled) 1f else 0.35f }
                    .semantics {
                        contentDescription = seekDescription
                        progressBarRangeInfo = ProgressBarRangeInfo(
                            if (durationKnown) {
                                (position.toFloat() / duration).coerceIn(0f, 1f)
                            } else {
                                0f
                            },
                            0f..1f,
                        )
                        setProgress { next ->
                            if (!enabled) return@setProgress false
                            onSeek((next.coerceIn(0f, 1f) * duration).toLong())
                            true
                        }
                    }
                    .pointerInput(mediaId, duration, enabled) {
                        if (!enabled) return@pointerInput
                        awaitEachGesture {
                            val down = awaitFirstDown(requireUnconsumed = false)
                            fun fractionAt(x: Float): Float =
                                (x / size.width.coerceAtLeast(1)).coerceIn(0f, 1f)
                            dragging = fractionAt(down.position.x)
                            down.consume()
                            drag(down.id) { change ->
                                dragging = fractionAt(change.position.x)
                                change.consume()
                            }
                            dragging?.let {
                                val target = (it * duration).toLong()
                                committed = target
                                onSeek(target)
                            }
                            dragging = null
                        }
                    },
            ) {
                // Draw-phase read: the rail and the thumb follow the
                // frame-driven playhead without recomposing the bar at all.
                val shownMs = dragging?.let { (it * duration).toLong() }
                    ?: committed
                    ?: playhead.position
                // An unknown duration (right after a cold start or a theme
                // change) must not read as a full rail.
                val fraction = if (durationKnown) {
                    (shownMs.toFloat() / duration).coerceIn(0f, 1f)
                } else {
                    0f
                }
                val centerY = size.height / 2f
                val railPx = railHeight.toPx()
                val rail = Size(size.width, railPx)
                val radius = CornerRadius(railPx / 2f, railPx / 2f)
                drawRoundRect(
                    color = style.inactive,
                    topLeft = Offset(0f, centerY - railPx / 2f),
                    size = rail,
                    cornerRadius = radius,
                )
                for (tick in listOf(0.27f, 0.545f, 0.79f)) {
                    if (draggingNow) {
                        drawLine(
                            color = style.tick,
                            start = Offset(size.width * tick, centerY - 4.5.dp.toPx()),
                            end = Offset(size.width * tick, centerY + 4.5.dp.toPx()),
                            strokeWidth = 1.dp.toPx(),
                        )
                    }
                }
                val progressWidth = size.width * fraction
                drawRoundRect(
                    brush = Brush.horizontalGradient(
                        colors = listOf(style.activeStart, style.activeEnd),
                    ),
                    topLeft = Offset(0f, centerY - railPx / 2f),
                    size = Size(progressWidth, railPx),
                    cornerRadius = radius,
                )
                val thumb = Offset(progressWidth.coerceIn(0f, size.width), centerY)
                drawCircle(
                    color = if (draggingNow) style.haloDragging else style.haloIdle,
                    radius = 10.dp.toPx() * thumbScale,
                    center = thumb,
                )
                drawCircle(
                    color = style.thumb,
                    radius = 5.5.dp.toPx() * thumbScale,
                    center = thumb,
                )
                drawCircle(
                    color = style.thumbDot,
                    radius = 2.0.dp.toPx() * thumbScale,
                    center = thumb,
                )
            }
            dragging?.let { preview ->
                val previewMs = (preview * duration).toLong()
                val remaining = (duration - previewMs).coerceAtLeast(0L)
                val bubbleWidth = 96.dp
                val maxX = (maxWidth - bubbleWidth).coerceAtLeast(0.dp)
                val bubbleX = (maxWidth * preview - bubbleWidth / 2).coerceIn(0.dp, maxX)
                Surface(
                    color = style.previewSurface,
                    shape = RoundedCornerShape(10.dp),
                    tonalElevation = 3.dp,
                    shadowElevation = 8.dp,
                    modifier = Modifier.offset(x = bubbleX, y = (-26).dp),
                ) {
                    Text(
                        "${formatDuration(previewMs)}  -${formatDuration(remaining)}",
                        modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
                        style = TextStyle(
                            fontFamily = FontFamily.Monospace,
                            fontSize = 10.sp,
                            fontWeight = FontWeight.Medium,
                        ),
                        color = style.previewContent,
                        maxLines = 1,
                    )
                }
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text(
                formatDuration(position),
                style = style.timeStyle,
                color = if (dragging != null) style.elapsedDragging else style.elapsed,
            )
            Text(
                formatDuration(duration),
                style = style.timeStyle,
                color = style.total,
            )
        }
    }
}

@Composable
private fun SleepStatus(sleep: SleepUiState) {
    val label = when {
        sleep.mode == "tracks" -> t(
            "Sleep timer · ${sleep.tracksLeft} songs left",
            "睡眠定时 · 还剩 ${sleep.tracksLeft} 首",
        )
        sleep.pendingStop -> t(
            "Sleep timer · after this track",
            "睡眠定时 · 当前曲目结束后停止",
        )
        else -> t(
            "Sleep timer · ${formatDuration(sleep.remainingMs)} left",
            "睡眠定时 · 还剩 ${formatDuration(sleep.remainingMs)}",
        )
    }
    Text(
        label,
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 4.dp),
    )
}

@Composable
private fun compactLyricsHeight(fontSize: Float): Dp {
    val line = (fontSize + 1f).coerceIn(14f, 20f) * 1.30f
    return with(LocalDensity.current) { (line * 3f).sp.toDp() } + 8.dp
}

@Composable
private fun CompactLyrics(
    text: String?,
    fetchState: dev.lilt.player.data.LyricsFetchEntity?,
    playhead: Playhead,
    offsetMs: Int,
    fontSize: Float,
    opacity: Float,
    reservedHeight: Dp,
    onOpen: () -> Unit,
) {
    val document = remember(text) { parseLrc(text.orEmpty()) }
    // Derived from the playhead: the strip switches lines on the frame the LRC
    // line changes, and the equality check keeps composition to one pass per
    // line instead of one per frame.
    val lines by remember(document, offsetMs, playhead) {
        derivedStateOf { floatingLyricLines(document, playhead.position, offsetMs) }
    }
    val activeIndex = lines.activeIndex
    val alpha = opacity.coerceIn(0.35f, 1f)
    val activeSize = (fontSize + 3f).coerceIn(18f, 24f)
    val sideSize = (fontSize - 1f).coerceIn(12f, 16f)
    val muted = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = alpha * 0.58f)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = reservedHeight)
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onOpen)
            .padding(horizontal = 12.dp, vertical = 6.dp),
        horizontalAlignment = Alignment.Start,
        verticalArrangement = Arrangement.Center,
    ) {
        if (document.isEmpty) {
            if (fetchState?.status == dev.lilt.player.data.LyricsFetchStatus.FETCHING) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    CircularProgressIndicator(Modifier.size(14.dp), strokeWidth = 2.dp)
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Looking up lyrics…", "正在获取歌词…"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = muted,
                    )
                }
            } else {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        Icons.Rounded.Lyrics,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary.copy(alpha = alpha),
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(7.dp))
                    Text(
                        t("Tap for lyrics", "点击查看歌词"),
                        style = MaterialTheme.typography.bodyLarge,
                        color = MaterialTheme.colorScheme.primary.copy(alpha = alpha),
                    )
                }
            }
            return@Column
        }
        val instrumentalOnly = document.lines.all { it.text == INSTRUMENTAL_LYRIC_TEXT }
        if (instrumentalOnly) {
            // A pure-music placeholder is a complete sentence rather than a
            // lyric line; centre it on the screen without the chevron offset.
            Box(
                modifier = Modifier.fillMaxWidth(),
                contentAlignment = Alignment.Center,
            ) {
                ProgressLyricText(
                    text = INSTRUMENTAL_LYRIC_TEXT,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth(),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    baseColor = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = alpha),
                    progressColor = MaterialTheme.colorScheme.primary.copy(alpha = alpha),
                    progress = {
                        lyricLineProgress(document, activeIndex, playhead.position, offsetMs)
                    },
                    style = TextStyle(
                        fontSize = activeSize.sp,
                        lineHeight = (activeSize * 1.30f).sp,
                        fontWeight = FontWeight.SemiBold,
                    ),
                )
            }
            return@Column
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                LyricStripLine(lines.before, sideSize, muted)
                ProgressLyricText(
                    text = lines.active.ifBlank { "♪" },
                    baseColor = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = alpha),
                    progressColor = MaterialTheme.colorScheme.primary.copy(alpha = alpha),
                    progress = {
                        lyricLineProgress(document, activeIndex, playhead.position, offsetMs)
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    style = TextStyle(
                        fontSize = activeSize.sp,
                        lineHeight = (activeSize * 1.30f).sp,
                        fontWeight = FontWeight.SemiBold,
                    ),
                )
                LyricStripLine(lines.after, sideSize, muted)
            }
            Icon(
                Icons.Rounded.KeyboardArrowRight,
                contentDescription = null,
                tint = muted.copy(alpha = 0.7f),
                modifier = Modifier.size(18.dp),
            )
        }
    }
}

@Composable
private fun LyricStripLine(text: String, size: Float, color: Color) {
    Text(
        text.ifBlank { " " },
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        style = TextStyle(
            fontSize = size.sp,
            lineHeight = (size * 1.30f).sp,
        ),
        color = color,
    )
}

@Composable
internal fun LyricsEmptyState(
    fetchState: dev.lilt.player.data.LyricsFetchEntity?,
    onlineLyrics: Boolean,
    aiKeySaved: Boolean,
    onRetry: () -> Unit,
    onAi: () -> Unit,
    onCandidates: () -> Unit,
) {
    val status = fetchState?.status ?: dev.lilt.player.data.LyricsFetchStatus.IDLE
    val muted = MaterialTheme.colorScheme.onSurfaceVariant
    when (status) {
        dev.lilt.player.data.LyricsFetchStatus.FETCHING -> Row(
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CircularProgressIndicator(
                modifier = Modifier.size(14.dp),
                strokeWidth = 2.dp,
            )
            Spacer(Modifier.width(8.dp))
            Text(
                t("Looking up lyrics…", "正在获取歌词…"),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
        }
        dev.lilt.player.data.LyricsFetchStatus.AI_FETCHING -> Row(
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CircularProgressIndicator(
                modifier = Modifier.size(14.dp),
                strokeWidth = 2.dp,
            )
            Spacer(Modifier.width(8.dp))
            Text(
                t("Asking the AI provider…", "正在请求 AI…"),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
        }
        dev.lilt.player.data.LyricsFetchStatus.NOT_FOUND -> {
            Text(
                t(
                    "No verified lyrics match was found for this track.",
                    "没有找到可靠的歌词匹配。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
            LyricsOnlineActions(
                onlineLyrics = onlineLyrics,
                canChoose = false,
                onRetry = onRetry,
                onAi = onAi,
                onCandidates = onCandidates,
            )
        }
        dev.lilt.player.data.LyricsFetchStatus.INSTRUMENTAL -> {
            Text(
                t(
                    "This track is listed as instrumental.",
                    "这首歌被标记为纯音乐。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
            LyricsOnlineActions(
                onlineLyrics = onlineLyrics,
                canChoose = false,
                onRetry = onRetry,
                onAi = onAi,
                onCandidates = onCandidates,
            )
        }
        dev.lilt.player.data.LyricsFetchStatus.AMBIGUOUS -> {
            Text(
                t(
                    "Found ${fetchState?.candidateCount ?: 0} lyrics versions.",
                    "找到 ${fetchState?.candidateCount ?: 0} 个歌词版本。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
            LyricsOnlineActions(
                onlineLyrics = onlineLyrics,
                canChoose = true,
                onRetry = onRetry,
                onAi = onAi,
                onCandidates = onCandidates,
            )
        }
        dev.lilt.player.data.LyricsFetchStatus.ERROR -> {
            Text(
                t(
                    "Could not fetch lyrics: ${fetchState?.error.orEmpty()}",
                    "获取歌词失败：${fetchState?.error.orEmpty()}",
                ),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.error,
            )
            LyricsOnlineActions(
                onlineLyrics = onlineLyrics,
                canChoose = false,
                onRetry = onRetry,
                onAi = onAi,
                onCandidates = onCandidates,
            )
        }
        else -> {
            Text(
                t(
                    "Tap to add lyrics for this song. LRC timestamps highlight the current line.",
                    "点击为这首歌添加歌词。LRC 时间标签会高亮当前行。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = muted,
            )
            LyricsOnlineActions(
                onlineLyrics = onlineLyrics,
                canChoose = false,
                onRetry = onRetry,
                onAi = onAi,
                onCandidates = onCandidates,
            )
        }
    }
    if (!onlineLyrics) {
        Text(
            t(
                "Online lyrics are off. Enable them in Settings.",
                "在线歌词已关闭，可在设置中开启。",
            ),
            style = MaterialTheme.typography.labelSmall,
            color = muted,
        )
    } else if (!aiKeySaved) {
        Text(
            t(
                "AI fallback needs an API key in Settings.",
                "AI 兜底需要先在设置中填写 API Key。",
            ),
            style = MaterialTheme.typography.labelSmall,
            color = muted,
        )
    }
}

@Composable
internal fun LyricsOnlineActions(
    onlineLyrics: Boolean,
    canChoose: Boolean,
    onRetry: () -> Unit,
    onAi: () -> Unit,
    onCandidates: () -> Unit,
) {
    if (!onlineLyrics) return
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        if (canChoose) {
            TextButton(onClick = onCandidates) {
                Text(t("Choose version", "选择版本"))
            }
        }
        TextButton(onClick = onAi) {
            Text(t("AI lyrics", "AI 获取"))
        }
        TextButton(onClick = onRetry) {
            Text(t("Search again", "重新搜索"))
        }
    }
}

@Composable
internal fun lyricsSourceLabel(source: String?): String = when (source) {
    "lrclib" -> "LRCLIB"
    "ai" -> "AI"
    "user" -> t("Edited", "已编辑")
    else -> t("Local", "本地")
}

@Composable
private fun PlayerBadge(text: String) {
    Text(
        text,
        style = TextStyle(
            fontSize = 8.5.sp,
            fontWeight = FontWeight.SemiBold,
            letterSpacing = 0.4.sp,
        ),
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        maxLines = 1,
        modifier = Modifier
            .border(
                width = 1.dp,
                color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.28f),
                shape = RoundedCornerShape(4.dp),
            )
            .padding(horizontal = 5.dp, vertical = 1.dp),
    )
}

@Composable
private fun QuickAction(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    active: Boolean = false,
    toggle: Boolean = false,
    enabled: Boolean = true,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    // The on state is a filled pill plus an animated tint, not a hue swap on a
    // 21 dp glyph: a toggle has to be readable at arm's length without hovering.
    val tint by animateColorAsState(
        targetValue = when {
            !enabled -> MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.38f)
            active -> MaterialTheme.colorScheme.primary
            else -> MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(LiltMotion.FastMs, easing = LiltMotion.EaseOut),
        label = "quick-action-tint",
    )
    val plate by animateColorAsState(
        targetValue = if (active) {
            MaterialTheme.colorScheme.primary.copy(alpha = 0.14f)
        } else {
            Color.Transparent
        },
        animationSpec = tween(LiltMotion.FastMs, easing = LiltMotion.EaseOut),
        label = "quick-action-plate",
    )
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .background(plate)
            .liltClickable(
                pressedScale = 0.94f,
                enabled = enabled,
                haptic = if (toggle) ToggleHaptic else null,
                onClick = onClick,
            )
            .padding(horizontal = 3.dp, vertical = 7.dp),
    ) {
        Icon(icon, null, tint = tint, modifier = Modifier.size(21.dp))
        Spacer(Modifier.height(3.dp))
        Text(
            label,
            style = TextStyle(fontSize = 9.5.sp, fontWeight = FontWeight.Medium),
            color = tint,
            maxLines = 1,
            softWrap = false,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun SleepDialog(
    sleep: SleepUiState,
    initialHours: Int,
    initialMinutes: Int,
    initialTracks: Int,
    initialWait: Boolean,
    initialFade: Boolean,
    onDismiss: () -> Unit,
    onStartTime: (Int, Int, Boolean, Boolean) -> Unit,
    onStartTracks: (Int, Boolean) -> Unit,
    onCancelTimer: () -> Unit,
) {
    var mode by remember { mutableStateOf("time") }
    var hours by remember { mutableStateOf(initialHours.toString()) }
    var minutes by remember { mutableStateOf(initialMinutes.toString()) }
    var tracks by remember { mutableStateOf(initialTracks.toString()) }
    var waitTillEnd by remember { mutableStateOf(initialWait) }
    var fade by remember { mutableStateOf(initialFade) }
    val timeTotal = (hours.toIntOrNull() ?: 0) * 60 + (minutes.toIntOrNull() ?: 0)
    val trackCount = tracks.toIntOrNull() ?: 0
    val valid = if (mode == "time") timeTotal > 0 else trackCount in 1..99

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(t("Sleep timer", "睡眠定时")) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                if (sleep.active) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            when {
                                sleep.mode == "tracks" -> t(
                                    "Running · ${sleep.tracksLeft} songs left",
                                    "运行中 · 还剩 ${sleep.tracksLeft} 首",
                                )
                                sleep.pendingStop -> t(
                                    "Running · after this track",
                                    "运行中 · 当前曲目结束后停止",
                                )
                                else -> t(
                                    "Running · ${formatDuration(sleep.remainingMs)} left",
                                    "运行中 · 还剩 ${formatDuration(sleep.remainingMs)}",
                                )
                            },
                            color = MaterialTheme.colorScheme.primary,
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(onClick = { onCancelTimer(); onDismiss() }) {
                            Text(t("Cancel timer", "取消定时"))
                        }
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ChoicePill(
                        label = t("After time", "按时长"),
                        selected = mode == "time",
                    ) { mode = "time" }
                    ChoicePill(
                        label = t("After songs", "按曲目数"),
                        selected = mode == "tracks",
                    ) { mode = "tracks" }
                }
                Spacer(Modifier.height(10.dp))
                if (mode == "time") {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        NumberField(
                            value = hours,
                            label = t("Hours", "小时"),
                            onValueChange = { hours = it.filter(Char::isDigit).take(2) },
                        )
                        NumberField(
                            value = minutes,
                            label = t("Minutes", "分钟"),
                            onValueChange = { minutes = it.filter(Char::isDigit).take(2) },
                        )
                    }
                    Row(
                        modifier = Modifier.padding(top = 6.dp),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        listOf(15, 30, 60, 90).forEach { preset ->
                            ChoicePill(
                                label = when {
                                    preset < 60 -> "$preset m"
                                    preset == 60 -> "1 h"
                                    else -> "1.5 h"
                                },
                                selected = timeTotal == preset,
                            ) {
                                hours = (preset / 60).toString()
                                minutes = (preset % 60).toString()
                            }
                        }
                    }
                    Spacer(Modifier.height(6.dp))
                    DialogSwitch(
                        title = t(
                            "Stop after the current track",
                            "等当前曲目结束后停止",
                        ),
                        checked = waitTillEnd,
                    ) { waitTillEnd = it }
                } else {
                    NumberField(
                        value = tracks,
                        label = t("Songs", "曲目数"),
                        onValueChange = { tracks = it.filter(Char::isDigit).take(2) },
                    )
                }
                DialogSwitch(
                    title = t("Fade out before stopping", "停止前淡出"),
                    checked = fade,
                ) { fade = it }
                Text(
                    t(
                        "The timer runs in the playback service, so it keeps working with the screen off.",
                        "定时器在播放服务中运行，息屏后仍会继续计时。",
                    ),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 8.dp),
                )
            }
        },
        confirmButton = {
            TextButton(
                enabled = valid,
                onClick = {
                    if (mode == "time") {
                        onStartTime(
                            hours.toIntOrNull() ?: 0,
                            minutes.toIntOrNull() ?: 0,
                            waitTillEnd,
                            fade,
                        )
                    } else {
                        onStartTracks(trackCount, fade)
                    }
                    onDismiss()
                },
            ) { Text(t("Start", "开始")) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Close", "关闭")) }
        },
    )
}

@Composable
private fun NumberField(value: String, label: String, onValueChange: (String) -> Unit) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        modifier = Modifier.width(118.dp),
    )
}

@Composable
private fun DialogSwitch(title: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(1f),
        )
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun SpeedDialog(initial: Float, onDismiss: (Float?) -> Unit) {
    var value by remember { mutableFloatStateOf(initial) }
    AlertDialog(
        onDismissRequest = { onDismiss(null) },
        title = { Text(t("Playback speed", "播放速度")) },
        text = {
            Column {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text("%.2f×".format(value), style = MaterialTheme.typography.headlineMedium)
                    Spacer(Modifier.weight(1f))
                    // One-tap restore: dragging a 0.5×–3.0× slider back to exactly
                    // 1.00× is fiddly, so give an explicit reset that applies and
                    // closes (hidden the moment the speed is already normal).
                    TextButton(
                        onClick = { onDismiss(1f) },
                        enabled = value != 1f,
                    ) {
                        Text(t("Reset to 1.00×", "恢复 1.00×"))
                    }
                }
                Slider(
                    value = value,
                    onValueChange = { value = (it * 20).toInt() / 20f },
                    valueRange = 0.5f..3f,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf(0.75f, 1f, 1.25f, 1.5f, 2f).forEach { preset ->
                        Text(
                            "%.2f×".format(preset),
                            modifier = Modifier
                                .clip(RoundedCornerShape(10.dp))
                                .background(
                                    if (value == preset) MaterialTheme.colorScheme.primary
                                    else MaterialTheme.colorScheme.surfaceVariant
                                )
                                .clickable { value = preset }
                                .padding(horizontal = 8.dp, vertical = 5.dp),
                            style = MaterialTheme.typography.bodyMedium,
                            color = if (value == preset) MaterialTheme.colorScheme.onPrimary
                            else MaterialTheme.colorScheme.onSurface,
                        )
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onDismiss(value) }) { Text(t("Done", "完成")) }
        },
        dismissButton = {
            TextButton(onClick = { onDismiss(null) }) { Text(t("Cancel", "取消")) }
        },
    )
}

@Composable
internal fun AiLyricsDialog(
    state: AiLyricsUiState,
    onSave: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var text by remember(state.mediaId, state.text) { mutableStateOf(state.text) }
    val check = remember(text) { inspectLyrics(text, 0L) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(t("AI lyrics", "AI 歌词")) },
        text = {
            Column(Modifier.heightIn(max = 480.dp)) {
                Text(
                    listOf(state.title, state.provider).filter { it.isNotBlank() }.joinToString(" · "),
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.primary,
                )
                Spacer(Modifier.height(6.dp))
                when {
                    state.loading -> Row(verticalAlignment = Alignment.CenterVertically) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(18.dp),
                            strokeWidth = 2.dp,
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(t("Asking the AI provider…", "正在请求 AI…"))
                    }
                    state.error.isNotBlank() -> Text(
                        state.error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    else -> {
                        Text(
                            t(
                                "AI results can be incomplete or inaccurate. Check the text before saving. Only LRC with timestamps highlights lines.",
                                "AI 结果可能不完整或不准确，请检查后再保存。只有带时间轴的 LRC 才能同步高亮。",
                            ),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Spacer(Modifier.height(4.dp))
                        Text(
                            t(
                                "${check.lines} line(s) · ${if (check.timed) "timed LRC" else "plain text"}",
                                "${check.lines} 行 · ${if (check.timed) "带时间轴" else "纯文本"}",
                            ),
                            style = MaterialTheme.typography.labelSmall,
                            color = if (check.timed) {
                                MaterialTheme.colorScheme.primary
                            } else {
                                MaterialTheme.colorScheme.onSurfaceVariant
                            },
                        )
                        Spacer(Modifier.height(6.dp))
                        OutlinedTextField(
                            value = text,
                            onValueChange = { text = it },
                            modifier = Modifier.fillMaxWidth().height(280.dp),
                            textStyle = TextStyle(
                                fontFamily = FontFamily.Monospace,
                                fontSize = 12.sp,
                            ),
                        )
                    }
                }
            }
        },
        confirmButton = {
            if (!state.loading && state.error.isBlank()) {
                TextButton(
                    onClick = { onSave(text) },
                    enabled = text.isNotBlank(),
                ) {
                    Text(t("Save AI lyrics", "保存 AI 歌词"))
                }
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(t("Cancel", "取消"))
            }
        },
    )
}
