package dev.lilt.player.ui

import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.animation.core.tween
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
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.Sort
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.ScanState
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.FolderNode
import dev.lilt.player.library.FolderTree
import dev.lilt.player.library.SongSort
import dev.lilt.player.library.resolveSongSort
import dev.lilt.player.library.sortSongs
import androidx.compose.foundation.shape.RoundedCornerShape

private fun fileName(context: android.content.Context, uri: Uri): String {
    return runCatching {
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            }
    }.getOrNull()?.substringBeforeLast('.') ?: "Imported playlist"
}

private enum class HomeSection { Home, Library, Favorites, Playlists, Folders }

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
    onOpenQuarkFinder: () -> Unit = {},
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val listenDays by vm.listenDays.collectAsStateWithLifecycle()
    val statsUnit by vm.statsUnit.collectAsStateWithLifecycle()
    val scan by vm.scanState.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val context = LocalContext.current

    var sectionName by rememberSaveable { mutableStateOf(HomeSection.Home.name) }
    val section = HomeSection.valueOf(sectionName)
    var librarySection by rememberSaveable { mutableStateOf(LibrarySection.Songs.name) }
    var folderPath by rememberSaveable { mutableStateOf("") }
    var showNewPlaylist by remember { mutableStateOf(false) }
    var songForPlaylist by remember { mutableStateOf<SongEntity?>(null) }
    var locateRequest by rememberSaveable { mutableIntStateOf(0) }

    val tree = remember(songs) { FolderTree.build(songs) }
    val node = remember(tree, folderPath) { FolderTree.find(tree, folderPath) }
    val importPlaylist = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { vm.importPlaylist(it, fileName(context, it)) }
    }
    val reduceMotion = LocalReduceMotion.current
    val songAction: (SongEntity, SongAction) -> Unit = { song, action ->
        when (action) {
            SongAction.PlayNext -> vm.enqueueNext(song)
            SongAction.AddToQueue -> vm.addToQueue(song)
            SongAction.AddToPlaylist -> songForPlaylist = song
            SongAction.EditTags -> onEditTags(song.mediaId)
            SongAction.Delete -> vm.requestDeleteSong(song)
        }
    }

    BackHandler(enabled = section != HomeSection.Home) {
        sectionName = HomeSection.Home.name
    }

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        containerColor = androidx.compose.ui.graphics.Color.Transparent,
        contentColor = MaterialTheme.colorScheme.onBackground,
        topBar = {
            AppBar(
                title = when (section) {
                    HomeSection.Home -> t("Lilt", "Lilt 音乐")
                    HomeSection.Library -> t("Library", "曲库")
                    HomeSection.Favorites -> t("Favorites", "我喜欢")
                    HomeSection.Playlists -> t("Playlists", "歌单")
                    HomeSection.Folders -> t("Folders", "文件夹")
                },
                onBack = if (section == HomeSection.Home) {
                    null
                } else {
                    { sectionName = HomeSection.Home.name }
                },
                actions = {
                    IconButton(onClick = onOpenSearch) {
                        Icon(Icons.Rounded.Search, contentDescription = t("Search", "搜索"))
                    }
                    IconButton(onClick = onOpenQueues) {
                        Icon(Icons.Rounded.QueueMusic, contentDescription = t("Queues", "队列"))
                    }
                    IconButton(onClick = onOpenSettings) {
                        Icon(Icons.Rounded.Settings, contentDescription = t("Settings", "设置"))
                    }
                },
            )
        },
        bottomBar = {
            PlayerQueueBar(
                vm = vm,
                state = player,
                onOpenPlayer = onOpenPlayer,
                onOpenQueues = onOpenQueues,
            )
        },
    ) { inner ->
        Column(Modifier.fillMaxSize().padding(inner)) {
            if (songs.isNotEmpty()) {
                LibraryScanFeedback(
                    scan = scan,
                    onRetry = vm::scan,
                )
            }
            if (songs.isEmpty() && section in listOf(HomeSection.Home, HomeSection.Library, HomeSection.Folders)) {
                EmptyLibraryGuide(scan, vm::scan, onOpenRules, Modifier.weight(1f))
            } else {
                AnimatedContent(
                    targetState = section,
                    transitionSpec = {
                        if (reduceMotion) {
                            fadeIn(tween(0)) togetherWith fadeOut(tween(0))
                        } else {
                            (fadeIn(tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut)) +
                                slideInHorizontally { it / 18 }) togetherWith
                                (fadeOut(tween(LiltMotion.FastMs)) +
                                    slideOutHorizontally { -it / 22 })
                        }
                    },
                    modifier = Modifier.weight(1f),
                    label = "home-section",
                ) { current ->
                    when (current) {
                        HomeSection.Home -> HomeDashboard(
                            vm = vm,
                            songs = songs,
                            playlistCount = playlists.size,
                            favoriteIds = favoriteIds,
                            listenDays = listenDays,
                            statsUnit = statsUnit,
                            player = player,
                            onCycleUnit = { vm.setStatsUnit(nextStatsUnit(statsUnit)) },
                            onOpenFavorites = { sectionName = HomeSection.Favorites.name },
                            onOpenLibrary = {
                                sectionName = HomeSection.Library.name
                                librarySection = LibrarySection.Songs.name
                            },
                            onOpenPlaylists = { sectionName = HomeSection.Playlists.name },
                            onOpenFolders = { sectionName = HomeSection.Folders.name },
                            onOpenLeaderboard = {
                                sectionName = HomeSection.Library.name
                                librarySection = LibrarySection.MostPlayed.name
                            },
                            onOpenHistory = {
                                sectionName = HomeSection.Library.name
                                librarySection = LibrarySection.History.name
                            },
                            onOpenRecent = {
                                sectionName = HomeSection.Library.name
                                librarySection = LibrarySection.Recent.name
                            },
                            onToggleFavorite = vm::toggleFavorite,
                            onSongAction = songAction,
                            onOpenQuarkFinder = onOpenQuarkFinder,
                            modifier = Modifier.fillMaxSize(),
                        )
                        HomeSection.Library -> LibraryBrowser(
                            vm = vm,
                            songs = songs,
                            player = player,
                            favoriteIds = favoriteIds,
                            sectionName = librarySection,
                            onSectionChange = { librarySection = it },
                            locateRequest = locateRequest,
                            onLocateConsumed = { locateRequest = 0 },
                            onOpenAlbum = onOpenAlbum,
                            onOpenArtist = onOpenArtist,
                            onSongAction = songAction,
                            modifier = Modifier.fillMaxSize(),
                        )
                        HomeSection.Favorites -> LibraryBrowser(
                            vm = vm,
                            songs = songs,
                            player = player,
                            favoriteIds = favoriteIds,
                            sectionName = LibrarySection.Favorites.name,
                            onSectionChange = {},
                            onOpenAlbum = onOpenAlbum,
                            onOpenArtist = onOpenArtist,
                            onSongAction = songAction,
                            modifier = Modifier.fillMaxSize(),
                            fixedSection = LibrarySection.Favorites,
                            showSectionChips = false,
                            onBrowseSongs = {
                                sectionName = HomeSection.Library.name
                                librarySection = LibrarySection.Songs.name
                            },
                        )
                        HomeSection.Playlists -> PlaylistBrowser(
                            vm = vm,
                            playlists = playlists,
                            onCreate = { showNewPlaylist = true },
                            onOpen = onOpenPlaylist,
                            onImport = { importPlaylist.launch(arrayOf("audio/x-mpegurl", "audio/mpegurl", "text/plain", "*/*")) },
                            modifier = Modifier.fillMaxSize(),
                        )
                        HomeSection.Folders -> FolderBrowser(
                            vm = vm,
                            tree = tree,
                            node = node,
                            songs = songs,
                            player = player,
                            favoriteIds = favoriteIds,
                            folderPath = folderPath,
                            onFolder = { folderPath = it },
                            onRescan = vm::scan,
                            onToggleFavorite = vm::toggleFavorite,
                            onSongAction = songAction,
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                }
            }
        }
    }

    if (showNewPlaylist) {
        TextPromptDialog(
            title = t("New playlist", "新建歌单"),
            onDismiss = { showNewPlaylist = false },
            onConfirm = {
                vm.createPlaylist(it)
                showNewPlaylist = false
            },
        )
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
private fun HomeDashboard(
    vm: LiltViewModel,
    songs: List<SongEntity>,
    playlistCount: Int,
    favoriteIds: Set<Long>,
    listenDays: Map<String, Long>,
    statsUnit: String,
    player: PlayerUiState,
    onCycleUnit: () -> Unit,
    onOpenFavorites: () -> Unit,
    onOpenLibrary: () -> Unit,
    onOpenPlaylists: () -> Unit,
    onOpenFolders: () -> Unit,
    onOpenLeaderboard: () -> Unit,
    onOpenHistory: () -> Unit,
    onOpenRecent: () -> Unit,
    onToggleFavorite: (Long) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
    onOpenQuarkFinder: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val states by vm.songStates.collectAsStateWithLifecycle()
    val history by vm.history.collectAsStateWithLifecycle()
    val stats = remember(listenDays) { listenStats(listenDays) }
    val folderCount = remember(songs) { FolderTree.build(songs).size }
    val songsById = remember(songs) { songs.associateBy { it.mediaId } }
    val recentPlay = remember(history, songsById) {
        history.mapNotNull { entry -> songsById[entry.mediaId]?.let { it to entry.playedAt } }
            .distinctBy { it.first.mediaId }
            .take(8)
    }
    val recentSongs = remember(recentPlay) { recentPlay.map { it.first } }
    val recentAdded = remember(songs) {
        songs.sortedWith(
            compareByDescending<SongEntity> { it.dateAdded }
                .thenBy { it.title },
        ).take(5)
    }
    val mostPlayed = remember(songs, states) {
        songs.filter { (states[it.mediaId]?.playCount ?: 0) > 0 }
            .sortedWith(
                compareByDescending<SongEntity> { states[it.mediaId]?.playCount ?: 0 }
                    .thenByDescending { states[it.mediaId]?.lastPlayedAt ?: 0L }
                    .thenBy { it.title },
            )
            .take(3)
    }

    LazyColumn(modifier = modifier.fillMaxSize()) {
        item {
            Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) {
                ListeningStatsCard(
                    stats = stats,
                    unit = statsUnit,
                    onCycleUnit = onCycleUnit,
                    onOpenLeaderboard = onOpenLeaderboard,
                )
                Spacer(Modifier.height(10.dp))
                QuickEntryRow(
                    favoriteCount = favoriteIds.size,
                    songCount = songs.size,
                    playlistCount = playlistCount,
                    folderCount = folderCount,
                    onFavorites = onOpenFavorites,
                    onLibrary = onOpenLibrary,
                    onPlaylists = onOpenPlaylists,
                    onFolders = onOpenFolders,
                )
            }
        }
        if (recentPlay.isNotEmpty()) {
            item { HomeHeading(t("Recently played", "最近播放"), onOpenHistory) }
            item {
                LazyRow(
                    contentPadding = PaddingValues(horizontal = 16.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    items(recentPlay, key = { it.first.mediaId }) { (song, _) ->
                        RecentPlayCard(
                            song = song,
                            isCurrent = song.mediaId == player.mediaId,
                            onClick = {
                                vm.playSongs(recentSongs, recentSongs.indexOf(song))
                            },
                        )
                    }
                }
            }
        }
        if (mostPlayed.isNotEmpty()) {
            item { HomeHeading(t("Leaderboard", "排行榜"), onOpenLeaderboard) }
            items(mostPlayed, key = { "top${it.mediaId}" }) { song ->
                val plays = states[song.mediaId]?.playCount ?: 0
                val label = if (plays == 1) t("1 play", "播放 1 次") else t("$plays plays", "播放 $plays 次")
                SongRow(
                    song = song,
                    isCurrent = song.mediaId == player.mediaId,
                    isFavorite = song.mediaId in favoriteIds,
                    onToggleFavorite = { onToggleFavorite(song.mediaId) },
                    onClick = {
                        vm.playSongs(mostPlayed, mostPlayed.indexOf(song))
                    },
                    onAction = { onSongAction(song, it) },
                    subtitle = "$label · ${song.artist}",
                )
            }
        }
        if (recentAdded.isNotEmpty()) {
            item { HomeHeading(t("Recently added", "最近添加"), onOpenRecent) }
            items(recentAdded, key = { "new${it.mediaId}" }) { song ->
                SongRow(
                    song = song,
                    isCurrent = song.mediaId == player.mediaId,
                    isFavorite = song.mediaId in favoriteIds,
                    onToggleFavorite = { onToggleFavorite(song.mediaId) },
                    onClick = {
                        vm.playSongs(recentAdded, recentAdded.indexOf(song))
                    },
                    onAction = { onSongAction(song, it) },
                )
            }
        }
        item(key = "online-links") {
            val shape = RoundedCornerShape(20.dp)
            val primary = MaterialTheme.colorScheme.primary
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                Text(
                    t("Online & links", "在线与链接"),
                    style = MaterialTheme.typography.titleLarge,
                    color = MaterialTheme.colorScheme.onBackground,
                    modifier = Modifier.padding(start = 2.dp, top = 18.dp, bottom = 8.dp),
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(shape)
                        .background(MaterialTheme.colorScheme.surface)
                        .border(1.dp, primary.copy(alpha = 0.22f), shape)
                        .liltClickable(pressedScale = 0.98f, onClick = onOpenQuarkFinder)
                        .padding(horizontal = 14.dp, vertical = 13.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        Icons.Rounded.Language,
                        contentDescription = null,
                        tint = primary,
                        modifier = Modifier.size(22.dp),
                    )
                    Column(Modifier.weight(1f)) {
                        Text(
                            t(
                                "Quark links, direct downloads & local decoding",
                                "夸克链接、直链下载与本地解码",
                            ),
                            style = MaterialTheme.typography.titleSmall.copy(
                                fontWeight = FontWeight.SemiBold,
                            ),
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        Spacer(Modifier.height(3.dp))
                        Text(
                            t(
                                "The online page loads the third-party gequbao site; songs without a Quark link can use its own download flow. Paste-link decoding stays offline.",
                                "在线页面会加载第三方歌曲宝网页，无夸克链接的歌曲可走站点自身下载流程；粘贴链接本地解码不联网。",
                            ),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Icon(
                        Icons.Rounded.ChevronRight,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
        }
        item { Spacer(Modifier.height(24.dp)) }
    }
}

@Composable
private fun HomeHeading(title: String, onOpen: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = 18.dp, end = 8.dp, top = 18.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            style = MaterialTheme.typography.titleLarge,
            color = MaterialTheme.colorScheme.onBackground,
            modifier = Modifier.weight(1f),
        )
        TextButton(onClick = onOpen) {
            Text(t("All", "全部"), style = MaterialTheme.typography.labelLarge)
        }
    }
}

@Composable
private fun RecentPlayCard(song: SongEntity, isCurrent: Boolean, onClick: () -> Unit) {
    Column(
        modifier = Modifier
            .width(126.dp)
            .clip(RoundedCornerShape(16.dp))
            .liltClickable(pressedScale = 0.96f, onClick = onClick)
            .padding(4.dp),
    ) {
        AlbumArt(
            albumId = song.albumId,
            modifier = Modifier.fillMaxWidth().aspectRatio(1f),
            corner = 16.dp,
        )
        Spacer(Modifier.height(6.dp))
        Text(
            song.title,
            style = MaterialTheme.typography.titleSmall,
            color = if (isCurrent) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            song.artist,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun FolderBrowser(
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
    val seed = folderPath.hashCode().toLong()
    val currentId = player.mediaId
    val states by vm.songStates.collectAsStateWithLifecycle()
    val sortId by vm.librarySort.collectAsStateWithLifecycle()
    val descending by vm.librarySortDescending.collectAsStateWithLifecycle()
    val sort = SongSort.fromId(sortId)
    var sortMenu by remember { mutableStateOf(false) }
    val orderedSongs = remember(displaySongs, states, sort, descending) {
        sortSongs(displaySongs, states, sort, descending)
    }
    val listState = rememberLazyListState()
    // The LazyColumn interleaves breadcrumb / play-all / folder items before the
    // "Tracks here" section, so the playing row's absolute item index is the
    // number of preceding items plus one title plus the row's position.
    val currentSongIdx = remember(orderedSongs, currentId) {
        orderedSongs.indexOfFirst { it.mediaId == currentId }
    }
    val beforeTracksTitle = 1 +
        (if (allHere.isNotEmpty()) 1 else 0) +
        (if (folders.isNotEmpty()) 1 + folders.size else 0)
    val currentItemIndex =
        if (currentSongIdx >= 0) beforeTracksTitle + 1 + currentSongIdx else -1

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
                        t("Library", "曲库"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.clip(RoundedCornerShape(8.dp)).background(MaterialTheme.colorScheme.primary.copy(alpha = 0.12f))
                            .padding(horizontal = 8.dp, vertical = 4.dp)
                            .liltClickable(pressedScale = 0.94f) { onFolder("") },
                    )
                    FolderTree.breadcrumb(folderPath).forEach { (path, label) ->
                        Text("  /  ", color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text(
                            label,
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.clip(RoundedCornerShape(8.dp))
                                .liltClickable(pressedScale = 0.94f) { onFolder(path) }
                                .padding(horizontal = 4.dp, vertical = 4.dp),
                        )
                    }
                }
                IconButton(onClick = onRescan) {
                    Icon(Icons.Rounded.Refresh, t("Rescan", "重新扫描"))
                }
            }
        }
        if (allHere.isNotEmpty()) {
            item {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(24.dp))
                            .background(MaterialTheme.colorScheme.primary)
                            .liltClickable(pressedScale = 0.95f) { vm.playSongs(allHere, 0) }
                            .padding(horizontal = 18.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Rounded.PlayArrow, null, tint = MaterialTheme.colorScheme.onPrimary, modifier = Modifier.size(20.dp))
                        Spacer(Modifier.width(4.dp))
                        Text(t("Play all", "全部播放"), color = MaterialTheme.colorScheme.onPrimary, style = MaterialTheme.typography.titleMedium)
                    }
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(24.dp))
                            .background(MaterialTheme.colorScheme.surfaceVariant)
                            .liltClickable(pressedScale = 0.95f) { vm.playSongs(allHere.shuffled(), 0) }
                            .padding(horizontal = 18.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Rounded.Shuffle, null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(5.dp))
                        Text(t("Shuffle", "随机"), style = MaterialTheme.typography.titleMedium)
                    }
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
                    Box {
                        IconButton(onClick = { sortMenu = true }) {
                            Icon(
                                Icons.Rounded.Sort,
                                contentDescription = t("Sort", "排序"),
                            )
                        }
                        SortMenu(
                            expanded = sortMenu,
                            sort = sort,
                            descending = descending,
                            onDismiss = { sortMenu = false },
                            onPickSort = { picked ->
                                val (nextSort, nextDescending) =
                                    resolveSongSort(sort, descending, picked)
                                if (nextSort != sort) vm.setLibrarySort(nextSort.id)
                                if (nextDescending != descending) {
                                    vm.setLibrarySortDescending(nextDescending)
                                }
                                if (picked != sort) sortMenu = false
                            },
                        )
                    }
                }
            }
            items(orderedSongs, key = { it.mediaId }) { song ->
                SongRow(
                    song = song,
                    isCurrent = song.mediaId == currentId,
                    isFavorite = song.mediaId in favoriteIds,
                    onToggleFavorite = { onToggleFavorite(song.mediaId) },
                    onClick = {
                        vm.playSongs(orderedSongs, orderedSongs.indexOf(song))
                    },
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
                        Row(
                            modifier = Modifier.clip(RoundedCornerShape(20.dp))
                                .background(MaterialTheme.colorScheme.primary)
                                .liltClickable(pressedScale = 0.95f, onClick = onRescan)
                                .padding(horizontal = 18.dp, vertical = 10.dp)
                        ) { Text(t("Scan device", "扫描设备"), color = MaterialTheme.colorScheme.onPrimary) }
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
private fun PlaylistBrowser(
    vm: LiltViewModel,
    playlists: List<dev.lilt.player.data.PlaylistSummary>,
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
            ) {
                AddChip(t("New playlist", "新建歌单"), onCreate)
                AddChip(t("Import M3U", "导入 M3U"), onImport)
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
            items(playlists, key = { it.id }) { playlist ->
                PlaylistRow(playlist = playlist, onClick = { onOpen(playlist.id) })
            }
        }
        item { Spacer(Modifier.height(24.dp)) }
    }
}
