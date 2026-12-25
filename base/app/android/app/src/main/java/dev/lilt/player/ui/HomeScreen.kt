package dev.lilt.player.ui

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material.icons.rounded.Bookmark
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.FolderNode
import dev.lilt.player.library.FolderTree
import dev.lilt.player.library.SongSort
import dev.lilt.player.library.resolveSongSort
import dev.lilt.player.library.sortSongs
import java.util.Calendar

internal fun importedFileName(
    context: Context,
    uri: Uri,
    fallback: String = "Imported playlist",
): String {
    return runCatching {
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            }
    }.getOrNull()?.substringBeforeLast('.')?.takeIf { it.isNotBlank() } ?: fallback
}

@Suppress("UNUSED_PARAMETER")
@Composable
fun HomeScreen(
    vm: LiltViewModel,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenSearch: () -> Unit,
    onOpenRules: () -> Unit,
    onOpenPlaylist: (Long) -> Unit,
    onOpenAlbum: (String, Long) -> Unit,
    onOpenArtist: (String) -> Unit,
    onEditTags: (Long) -> Unit,
    onOpenLibraryTab: (String) -> Unit = {},
    onOpenEqualizer: () -> Unit = {},
    onOpenQuarkFinder: () -> Unit = {},
    onOpenQueue: ((Long) -> Unit)? = null,
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val listenDays by vm.listenDays.collectAsStateWithLifecycle()
    val statsUnit by vm.statsUnit.collectAsStateWithLifecycle()
    val scan by vm.scanState.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val history by vm.history.collectAsStateWithLifecycle()
    val states by vm.songStates.collectAsStateWithLifecycle()
    val queues by vm.queues.collectAsStateWithLifecycle()
    val activeQueueId by vm.activeQueueId.collectAsStateWithLifecycle()
    val rememberPositions by vm.rememberQueuePositions.collectAsStateWithLifecycle()
    val positionMs by vm.positionMs.collectAsStateWithLifecycle()

    val r1 = LocalR1Colors.current
    val scheme = MaterialTheme.colorScheme
    val chinese = LocalLanguage.current == "zh"
    var songForPlaylist by remember { mutableStateOf<SongEntity?>(null) }

    val stats = remember(listenDays) { listenStats(listenDays) }
    val songsById = remember(songs) { songs.associateBy { it.mediaId } }
    val recentSongs = remember(history, songsById) {
        history.mapNotNull { entry -> songsById[entry.mediaId] }
            .distinctBy { it.mediaId }
            .take(10)
    }
    val mostPlayed = remember(songs, states) {
        songs.filter { (states[it.mediaId]?.playCount ?: 0) > 0 }
            .sortedWith(
                compareByDescending<SongEntity> { states[it.mediaId]?.playCount ?: 0 }
                    .thenByDescending { states[it.mediaId]?.lastPlayedAt ?: 0L }
                    .thenBy { it.title },
            )
            .take(4)
    }

    val hour = remember { Calendar.getInstance().get(Calendar.HOUR_OF_DAY) }
    val greeting = when (hour) {
        in 5..10 -> t("Good morning", "早上好")
        in 11..17 -> t("Good afternoon", "下午好")
        in 18..22 -> t("Good evening", "晚上好")
        else -> t("Up late", "夜深了")
    }

    val songAction: (SongEntity, SongAction) -> Unit = { song, action ->
        when (action) {
            SongAction.PlayNext -> vm.enqueueNext(song)
            SongAction.AddToQueue -> vm.addToQueue(song)
            SongAction.AddToPlaylist -> songForPlaylist = song
            SongAction.EditTags -> onEditTags(song.mediaId)
            SongAction.Delete -> vm.requestDeleteSong(song)
        }
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (r1.pack == "custom") Color.Transparent else scheme.background,
        bottomBar = {},
    ) { inner ->
        Column(Modifier.fillMaxSize().padding(inner)) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    Text(
                        t("Lilt Soundfield", "Lilt 声场"),
                        fontSize = 28.sp,
                        lineHeight = 33.sp,
                        fontWeight = FontWeight.Bold,
                        color = scheme.onBackground,
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        "$greeting${t(" · local music, your way", " · 本地音乐，你的节奏")}",
                        fontSize = 12.5.sp,
                        color = scheme.onSurfaceVariant,
                    )
                }
                IconButton(onClick = onOpenSettings) {
                    Icon(Icons.Rounded.Settings, contentDescription = t("Settings", "设置"))
                }
            }

            if (songs.isNotEmpty()) {
                LibraryScanFeedback(scan = scan, onRetry = vm::scan)
            }

            if (songs.isEmpty()) {
                EmptyLibraryGuide(
                    scan = scan,
                    onRetry = vm::scan,
                    onRules = onOpenRules,
                    modifier = Modifier.weight(1f),
                )
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxWidth().weight(1f),
                    contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 20.dp),
                ) {
                    item(key = "hero-stats") {
                        HomeHeroStatsCard(
                            todayText = formatListenTime(stats.today, statsUnit, chinese),
                            weekText = formatListenTime(stats.week, statsUnit, chinese),
                            libraryText = if (chinese) {
                                "${songs.size} 首 · ${playlists.size} 单"
                            } else {
                                "${songs.size} songs · ${playlists.size} lists"
                            },
                            onClick = { onOpenLibraryTab("leaderboard") },
                        )
                    }

                    item(key = "grid8") {
                        val items8: List<Triple<ImageVector, String, () -> Unit>> = listOf(
                            Triple(Icons.Rounded.Favorite, t("Favorites", "我喜欢")) {
                                onOpenLibraryTab("favorites")
                            },
                            Triple(Icons.Rounded.QueueMusic, t("Playlists", "歌单")) {
                                onOpenLibraryTab("playlists")
                            },
                            Triple(Icons.Rounded.Folder, t("Folders", "文件夹")) {
                                onOpenLibraryTab("folders")
                            },
                            Triple(Icons.Rounded.Schedule, t("Recent", "最近添加")) {
                                onOpenLibraryTab("recent")
                            },
                            Triple(Icons.Rounded.BarChart, t("Top played", "排行榜")) {
                                onOpenLibraryTab("leaderboard")
                            },
                            Triple(Icons.Rounded.History, t("History", "历史")) {
                                onOpenLibraryTab("history")
                            },
                            Triple(Icons.Rounded.Bookmark, t("Bookmarks", "书签")) {
                                onOpenLibraryTab("bookmarks")
                            },
                            Triple(Icons.Rounded.Equalizer, t("EQ", "均衡器")) {
                                onOpenEqualizer()
                            },
                        )
                        Column(Modifier.fillMaxWidth()) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(top = 12.dp),
                                horizontalArrangement = Arrangement.spacedBy(9.dp),
                            ) {
                                items8.take(4).forEach { (icon, label, onClick) ->
                                    HomeGridCard(icon, label, onClick, Modifier.weight(1f))
                                }
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(top = 9.dp),
                                horizontalArrangement = Arrangement.spacedBy(9.dp),
                            ) {
                                items8.drop(4).forEach { (icon, label, onClick) ->
                                    HomeGridCard(icon, label, onClick, Modifier.weight(1f))
                                }
                            }
                        }
                    }

                    item(key = "quick-play") {
                        HomeSectionHead(title = t("Quick play", "快速播放"))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HomePillButton(
                                label = t("Play all", "播放全部"),
                                icon = Icons.Rounded.PlayArrow,
                                primary = true,
                                enabled = songs.isNotEmpty(),
                                onClick = { vm.playSongs(songs, 0) },
                            )
                            HomePillButton(
                                label = t("Shuffle", "随机播放"),
                                icon = Icons.Rounded.Shuffle,
                                primary = false,
                                enabled = songs.isNotEmpty(),
                                onClick = { vm.playSongs(songs.shuffled(), 0) },
                            )
                        }
                    }

                    if (recentSongs.isNotEmpty()) {
                        item(key = "recent-head") {
                            HomeSectionHead(
                                title = t("Recently played", "最近播放"),
                                actionLabel = t("All", "全部"),
                                onAction = { onOpenLibraryTab("history") },
                            )
                        }
                        item(key = "recent-shelf") {
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                itemsIndexed(recentSongs, key = { _, s -> "rp_${s.mediaId}" }) { index, song ->
                                    Column(
                                        modifier = Modifier
                                            .width(124.dp)
                                            .clip(RoundedCornerShape(16.dp))
                                            .clickable { vm.playSongs(recentSongs, index) },
                                    ) {
                                        AlbumArt(
                                            albumId = song.albumId,
                                            modifier = Modifier.size(124.dp),
                                            corner = 16.dp,
                                        )
                                        Spacer(Modifier.height(6.dp))
                                        Text(
                                            song.title,
                                            fontSize = 13.sp,
                                            lineHeight = 17.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = if (song.mediaId == player.mediaId) scheme.primary else scheme.onSurface,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        Text(
                                            song.artist,
                                            fontSize = 11.5.sp,
                                            lineHeight = 15.sp,
                                            color = scheme.onSurfaceVariant,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                        }
                    }

                    val activeQueue = queues.firstOrNull { it.id == activeQueueId } ?: queues.firstOrNull()
                    if (activeQueue != null) {
                        item(key = "your-queues") {
                            HomeSectionHead(
                                title = t("Your queues", "你的队列"),
                                actionLabel = "${queues.size}/20",
                                onAction = onOpenQueues,
                            )
                            R1Card(
                                modifier = Modifier.fillMaxWidth(),
                                corner = 20.dp,
                                onClick = {
                                    if (onOpenQueue != null) onOpenQueue(activeQueue.id) else onOpenQueues()
                                },
                            ) {
                                Column(Modifier.fillMaxWidth().padding(14.dp)) {
                                    Row(verticalAlignment = Alignment.CenterVertically) {
                                        Text(
                                            activeQueue.name,
                                            fontSize = 13.sp,
                                            fontWeight = FontWeight.Bold,
                                            color = scheme.onSurface,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                            modifier = Modifier.weight(1f),
                                        )
                                        Spacer(Modifier.width(8.dp))
                                        Box(
                                            modifier = Modifier
                                                .clip(RoundedCornerShape(999.dp))
                                                .background(r1.accentSoft)
                                                .padding(horizontal = 8.dp, vertical = 2.dp),
                                        ) {
                                            Text(
                                                "${queues.size}/20",
                                                fontSize = 11.sp,
                                                fontWeight = FontWeight.SemiBold,
                                                color = scheme.primary,
                                            )
                                        }
                                    }
                                    Spacer(Modifier.height(5.dp))
                                    val pos = if (activeQueue.id == activeQueueId && positionMs > 0L) {
                                        positionMs
                                    } else {
                                        activeQueue.lastPositionMs
                                    }
                                    val countText = trackCountLabel(activeQueue.songCount)
                                    val resumeLabel = t("resume", "续播")
                                    val meta = buildString {
                                        append(countText)
                                        if (rememberPositions) {
                                            append(" · ")
                                            append(resumeLabel)
                                            append(' ')
                                            append(formatDuration(pos))
                                        }
                                    }
                                    Text(
                                        meta,
                                        fontSize = 12.sp,
                                        color = scheme.onSurfaceVariant,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }

                    if (mostPlayed.isNotEmpty()) {
                        item(key = "top-head") {
                            HomeSectionHead(
                                title = t("Top played", "常听排行"),
                                actionLabel = t("All", "全部"),
                                onAction = { onOpenLibraryTab("leaderboard") },
                            )
                        }
                        itemsIndexed(mostPlayed, key = { _, s -> "top_${s.mediaId}" }) { index, song ->
                            val plays = states[song.mediaId]?.playCount ?: 0
                            val playsLabel = if (chinese) "播放 $plays 次" else "$plays plays"
                            SongRow(
                                song = song,
                                isCurrent = song.mediaId == player.mediaId,
                                isFavorite = song.mediaId in favoriteIds,
                                onToggleFavorite = { vm.toggleFavorite(song.mediaId) },
                                onClick = { vm.playSongs(mostPlayed, index) },
                                onAction = { songAction(song, it) },
                                subtitle = "$playsLabel · ${song.artist}",
                            )
                        }
                    }

                    item(key = "online-links") {
                        HomeSectionHead(title = t("Online & links", "在线与链接"))
                        R1Card(
                            modifier = Modifier.fillMaxWidth(),
                            corner = 20.dp,
                            onClick = onOpenQuarkFinder,
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(14.dp),
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(
                                    Icons.Rounded.Language,
                                    contentDescription = null,
                                    tint = scheme.primary,
                                    modifier = Modifier.size(22.dp),
                                )
                                Column(Modifier.weight(1f)) {
                                    Text(
                                        t("Quark finder & local decoding", "夸克找歌与链接本地解码"),
                                        fontSize = 13.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = scheme.onSurface,
                                    )
                                    Spacer(Modifier.height(3.dp))
                                    Text(
                                        t(
                                            "The online finder page loads a third-party gequbao page; paste-link decoding stays offline.",
                                            "进入在线找歌页会加载第三方歌曲宝网页；粘贴链接本地解码不联网。",
                                        ),
                                        fontSize = 11.5.sp,
                                        lineHeight = 16.sp,
                                        color = scheme.onSurfaceVariant,
                                    )
                                }
                                Icon(
                                    Icons.Rounded.ChevronRight,
                                    contentDescription = null,
                                    tint = scheme.onSurfaceVariant,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    val pickedSong = songForPlaylist
    if (pickedSong != null) {
        AddToPlaylistSheet(
            vm = vm,
            songs = listOf(pickedSong),
            onDismiss = { songForPlaylist = null },
        )
    }
}

@Composable
private fun HomeHeroStatsCard(
    todayText: String,
    weekText: String,
    libraryText: String,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(24.dp)
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 6.dp)
            .clip(shape)
            .background(r1AccentHeroBrush())
            .border(1.dp, scheme.primary.copy(alpha = 0.22f), shape)
            .clickable(onClick = onClick)
            .padding(16.dp),
    ) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    t("Today listening", "今日听歌"),
                    fontSize = 12.sp,
                    fontWeight = FontWeight.Medium,
                    color = scheme.onSurfaceVariant,
                    modifier = Modifier.weight(1f),
                )
                Text(
                    t("Stats →", "排行榜 →"),
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = scheme.primary,
                )
            }
            Spacer(Modifier.height(4.dp))
            Text(
                todayText,
                fontSize = 28.sp,
                lineHeight = 33.sp,
                fontWeight = FontWeight.Bold,
                color = scheme.onSurface,
            )
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                HomeStatsSubBox(
                    label = t("Last 7 days", "近 7 天"),
                    value = weekText,
                    modifier = Modifier.weight(1f),
                )
                HomeStatsSubBox(
                    label = t("Library", "本地曲库"),
                    value = libraryText,
                    modifier = Modifier.weight(1f),
                    valueSize = 13.sp,
                )
            }
        }
    }
}

@Composable
private fun HomeStatsSubBox(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
    valueSize: androidx.compose.ui.unit.TextUnit = 15.sp,
) {
    val scheme = MaterialTheme.colorScheme
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(14.dp))
            .background(scheme.surface.copy(alpha = 0.82f))
            .padding(horizontal = 12.dp, vertical = 10.dp),
    ) {
        Text(label, fontSize = 11.5.sp, color = scheme.onSurfaceVariant)
        Spacer(Modifier.height(3.dp))
        Text(
            value,
            fontSize = valueSize,
            fontWeight = FontWeight.SemiBold,
            color = scheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun HomeGridCard(
    icon: ImageVector,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val scheme = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(18.dp)
    Column(
        modifier = modifier
            .clip(shape)
            .background(scheme.surface)
            .border(1.dp, scheme.outline, shape)
            .clickable(onClick = onClick)
            .padding(vertical = 10.dp, horizontal = 2.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .size(36.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(scheme.primary.copy(alpha = 0.12f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, tint = scheme.primary, modifier = Modifier.size(20.dp))
        }
        Spacer(Modifier.height(6.dp))
        Text(
            label,
            fontSize = 11.5.sp,
            lineHeight = 14.sp,
            fontWeight = FontWeight.Medium,
            color = scheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun HomeSectionHead(
    title: String,
    actionLabel: String? = null,
    onAction: (() -> Unit)? = null,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            fontSize = 17.sp,
            lineHeight = 22.sp,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.onBackground,
            modifier = Modifier.weight(1f),
        )
        if (actionLabel != null && onAction != null) {
            TextButton(onClick = onAction, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp)) {
                Text(
                    actionLabel,
                    fontSize = 12.5.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }
    }
}

@Composable
internal fun HomePillButton(
    label: String,
    icon: ImageVector,
    primary: Boolean,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(if (primary) scheme.primary else scheme.surfaceVariant)
            .liltClickable(pressedScale = 0.96f, enabled = enabled, onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            icon,
            contentDescription = null,
            tint = if (primary) scheme.onPrimary else scheme.onSurface,
            modifier = Modifier.size(if (primary) 19.dp else 18.dp),
        )
        Spacer(Modifier.width(5.dp))
        Text(
            label,
            fontSize = 13.5.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (primary) scheme.onPrimary else scheme.onSurface,
        )
    }
}

@Composable
internal fun FolderBrowser(
    vm: LiltViewModel,
    tree: List<FolderNode>,
    node: FolderNode?,
    songs: List<SongEntity>,
    player: PlayerUiState,
    favoriteIds: Set<Long>,
    folderPath: String,
    onFolder: (String) -> Unit,
    onRescan: () -> Unit,
    onToggleFavorite: (Long) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
    modifier: Modifier = Modifier,
) {
    val folders = node?.children ?: tree
    val displaySongs = node?.directSongs ?: emptyList()
    val allHere = node?.let { FolderTree.recursiveSongs(it) } ?: tree.flatMap { FolderTree.recursiveSongs(it) }
    val currentId = player.mediaId
    val states by vm.songStates.collectAsStateWithLifecycle()
    val sortId by vm.librarySort.collectAsStateWithLifecycle()
    val descending by vm.librarySortDescending.collectAsStateWithLifecycle()
    val sort = SongSort.fromId(sortId)
    val orderedSongs = remember(displaySongs, states, sort, descending) {
        sortSongs(displaySongs, states, sort, descending)
    }
    val listState = rememberLazyListState()
    val currentSongIdx = remember(orderedSongs, currentId) {
        orderedSongs.indexOfFirst { it.mediaId == currentId }
    }
    val beforeTracksTitle = 1 +
        (if (allHere.isNotEmpty()) 1 else 0) +
        (if (folders.isNotEmpty()) 1 + folders.size else 0)
    val currentItemIndex =
        if (currentSongIdx >= 0 && orderedSongs.isNotEmpty()) beforeTracksTitle + 1 + currentSongIdx else -1

    BackHandler(enabled = folderPath.isNotEmpty()) {
        onFolder(folderPath.substringBeforeLast('/', ""))
    }

    Box(modifier.fillMaxSize()) {
        LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
            item {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(
                        modifier = Modifier.weight(1f).horizontalScroll(rememberScrollState()),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            t("All folders", "全部目录"),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .background(MaterialTheme.colorScheme.primary.copy(alpha = 0.12f))
                                .liltClickable(pressedScale = 0.94f) { onFolder("") }
                                .padding(horizontal = 8.dp, vertical = 4.dp),
                        )
                        FolderTree.breadcrumb(folderPath).forEach { (path, label) ->
                            Text("  /  ", color = MaterialTheme.colorScheme.onSurfaceVariant)
                            Text(
                                label,
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier
                                    .clip(RoundedCornerShape(8.dp))
                                    .liltClickable(pressedScale = 0.94f) { onFolder(path) }
                                    .padding(horizontal = 4.dp, vertical = 4.dp),
                            )
                        }
                    }
                    IconButton(onClick = onRescan) {
                        Icon(Icons.Rounded.Refresh, contentDescription = t("Rescan", "重新扫描"))
                    }
                }
            }
            if (allHere.isNotEmpty()) {
                item {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        HomePillButton(
                            label = t("Play all", "全部播放"),
                            icon = Icons.Rounded.PlayArrow,
                            primary = true,
                            onClick = { vm.playSongs(allHere, 0) },
                        )
                        HomePillButton(
                            label = t("Shuffle", "随机"),
                            icon = Icons.Rounded.Shuffle,
                            primary = false,
                            onClick = { vm.playSongs(allHere.shuffled(), 0) },
                        )
                    }
                }
            }
            if (folders.isNotEmpty()) {
                item { SectionTitle(t("Folders", "文件夹")) }
                items(folders, key = { it.path }) { folder ->
                    val folderSongs = FolderTree.recursiveSongs(folder)
                    FolderRow(
                        name = folder.name,
                        trackCount = folderSongs.size,
                        durationMs = totalDuration(folderSongs),
                        seed = folder.path.hashCode().toLong(),
                        onClick = { onFolder(folder.path) },
                        onPlay = { vm.playSongs(folderSongs, 0) },
                    )
                }
            }
            if (orderedSongs.isNotEmpty()) {
                item {
                    SectionTitle(t("Tracks here", "此处的歌曲")) {
                        R1SortMenuButton(
                            sort = sort,
                            descending = descending,
                            onPick = { picked ->
                                val (nextSort, nextDescending) = resolveSongSort(sort, descending, picked)
                                if (nextSort != sort) vm.setLibrarySort(nextSort.id)
                                if (nextDescending != descending) vm.setLibrarySortDescending(nextDescending)
                            },
                        )
                    }
                }
                items(orderedSongs, key = { it.mediaId }) { song ->
                    SongRow(
                        song = song,
                        isCurrent = song.mediaId == currentId,
                        isFavorite = song.mediaId in favoriteIds,
                        onToggleFavorite = { onToggleFavorite(song.mediaId) },
                        onClick = { vm.playSongs(orderedSongs, orderedSongs.indexOf(song)) },
                        onAction = { onSongAction(song, it) },
                    )
                }
            }
            if (songs.isEmpty()) {
                item {
                    EmptyState(
                        title = t("No music visible", "没有可见的音乐"),
                        body = t(
                            "Check the folder rules, grant audio access, or scan this phone again. Everything stays on the device.",
                            "请检查文件夹规则、授予音频访问权限，或重新扫描。所有内容只留在这台手机上。",
                        ),
                        action = {
                            HomePillButton(
                                label = t("Scan device", "扫描设备"),
                                icon = Icons.Rounded.Refresh,
                                primary = true,
                                onClick = onRescan,
                            )
                        },
                    )
                }
            } else if (folders.isEmpty() && displaySongs.isEmpty()) {
                item {
                    EmptyState(
                        title = t("This folder is empty", "此文件夹为空"),
                        body = t("Try the parent folder or rescan.", "返回上级文件夹或重新扫描。"),
                    )
                }
            }
            item { Spacer(Modifier.height(24.dp)) }
        }
        SongListFloatingActions(
            listState = listState,
            currentItemIndex = currentItemIndex,
            modifier = Modifier.align(Alignment.BottomEnd).padding(end = 12.dp, bottom = 14.dp),
        )
    }
}

@Composable
internal fun PlaylistBrowser(
    vm: LiltViewModel,
    playlists: List<PlaylistSummary>,
    onCreate: () -> Unit,
    onOpen: (Long) -> Unit,
    onImport: () -> Unit,
    modifier: Modifier = Modifier,
) {
    LazyColumn(modifier = modifier.fillMaxSize()) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ChoicePill(label = t("New playlist", "新建歌单"), selected = false, onClick = onCreate)
                ChoicePill(label = t("Import M3U", "导入 M3U"), selected = false, onClick = onImport)
            }
        }
        if (playlists.isEmpty()) {
            item {
                EmptyState(
                    title = t("No playlists yet", "还没有歌单"),
                    body = t(
                        "Make a list for a mood, a trip or a set of favourites.",
                        "按心情、旅程或收藏创建自己的歌单。",
                    ),
                )
            }
        } else {
            item {
                Text(
                    text = if (LocalLanguage.current == "zh") {
                        "${playlists.size} 个歌单"
                    } else {
                        "${playlists.size} playlists"
                    },
                    fontSize = 12.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 2.dp),
                )
            }
            items(playlists, key = { it.id }) { playlist ->
                PlaylistRow(playlist = playlist, onClick = { onOpen(playlist.id) })
            }
        }
        item { Spacer(Modifier.height(24.dp)) }
    }
}
