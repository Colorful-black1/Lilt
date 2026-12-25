package dev.lilt.player.ui

import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.KeyboardArrowUp
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Sort
import androidx.compose.material.icons.rounded.ViewAgenda
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.BookmarkEntity
import dev.lilt.player.data.SongEntity
import dev.lilt.player.data.SongStateEntity
import dev.lilt.player.library.AlbumGroup
import dev.lilt.player.library.ArtistGroup
import dev.lilt.player.library.FolderTree
import dev.lilt.player.library.LibraryGroups
import dev.lilt.player.library.PinyinSort
import dev.lilt.player.library.R1_LIBRARY_TAB_IDS
import dev.lilt.player.library.SongSort
import dev.lilt.player.library.normalizeR1LibraryTab
import dev.lilt.player.library.r1LibraryTabLabel
import dev.lilt.player.library.letterForSong
import dev.lilt.player.library.resolveSongSort
import dev.lilt.player.library.sortSongs
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

enum class LibrarySection {
    Songs,
    Albums,
    Artists,
    Favorites,
    Recent,
    MostPlayed,
    History,
    Bookmarks,
}

@Composable
internal fun songCountLabel(count: Int): String =
    if (count == 1) t("1 song", "1 首歌曲") else t("$count songs", "$count 首歌曲")

@Composable
internal fun trackCountLabel(count: Int): String =
    if (count == 1) t("1 track", "1 首") else t("$count tracks", "$count 首")

@Composable
internal fun albumCountLabel(count: Int): String =
    if (count == 1) t("1 album", "1 张专辑") else t("$count albums", "$count 张专辑")

@Composable
internal fun artistCountLabel(count: Int): String =
    if (count == 1) t("1 artist", "1 位艺术家") else t("$count artists", "$count 位艺术家")

@Composable
private fun playCountLabel(count: Int): String =
    if (count == 1) t("1 play", "1 条记录") else t("$count plays", "$count 条记录")

@Composable
private fun bookmarkCountLabel(count: Int): String =
    if (count == 1) t("1 bookmark", "1 个书签") else t("$count bookmarks", "$count 个书签")

@Composable
private fun recentCountLabel(count: Int): String =
    if (count == 1) t("1 recent song", "1 首最近添加") else t("$count recent songs", "$count 首最近添加")

@Composable
private fun playedSongCountLabel(count: Int): String =
    if (count == 1) t("1 played song", "1 首播放过的歌曲") else t("$count played songs", "$count 首播放过的歌曲")

@Composable
fun LibraryBrowser(
    vm: LiltViewModel,
    songs: List<SongEntity>,
    player: PlayerUiState,
    favoriteIds: Set<Long>,
    sectionName: String,
    onSectionChange: (String) -> Unit,
    onOpenAlbum: (String, Long) -> Unit,
    onOpenArtist: (String) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
    modifier: Modifier = Modifier,
    locateRequest: Int = 0,
    onLocateConsumed: () -> Unit = {},
    fixedSection: LibrarySection? = null,
    showSectionChips: Boolean = true,
    onBrowseSongs: (() -> Unit)? = null,
) {
    val states by vm.songStates.collectAsStateWithLifecycle()
    val history by vm.history.collectAsStateWithLifecycle()
    val bookmarks by vm.bookmarks.collectAsStateWithLifecycle()
    val librarySortId by vm.librarySort.collectAsStateWithLifecycle()
    val libraryDescending by vm.librarySortDescending.collectAsStateWithLifecycle()
    val favoriteSortId by vm.favoriteSort.collectAsStateWithLifecycle()
    val favoriteDescending by vm.favoriteSortDescending.collectAsStateWithLifecycle()

    val section = fixedSection ?: LibrarySection.valueOf(sectionName)
    var selectionMode by rememberSaveable { mutableStateOf(false) }
    var selectedIds by remember { mutableStateOf<Set<Long>>(emptySet()) }
    var playlistTarget by remember { mutableStateOf<List<SongEntity>>(emptyList()) }

    val librarySort = SongSort.fromId(librarySortId)
    val favoriteSort = SongSort.fromId(favoriteSortId, fallback = SongSort.DateAdded)
    val albums = remember(songs) { LibraryGroups.albums(songs) }
    val artists = remember(songs) { LibraryGroups.artists(songs) }
    val favorites = remember(songs, favoriteIds) { songs.filter { it.mediaId in favoriteIds } }
    val recent = remember(songs) {
        songs.sortedWith(
            compareByDescending<SongEntity> { it.dateAdded }
                .thenBy { PinyinSort.sortKey(it.title) }
        )
    }
    val mostPlayed = remember(songs, states) {
        songs.filter { (states[it.mediaId]?.playCount ?: 0) > 0 }
            .sortedWith(
                compareByDescending<SongEntity> { states[it.mediaId]?.playCount ?: 0 }
                    .thenByDescending { states[it.mediaId]?.lastPlayedAt ?: 0L }
                    .thenBy { PinyinSort.sortKey(it.title) }
            )
    }
    val songsById = remember(songs) { songs.associateBy { it.mediaId } }
    val historyRows = remember(history, songsById) {
        history.mapNotNull { entry -> songsById[entry.mediaId]?.let { it to entry.playedAt } }
    }
    val bookmarkRows = remember(bookmarks, songsById) {
        bookmarks.mapNotNull { bookmark -> songsById[bookmark.mediaId]?.let { it to bookmark } }
    }
    val language = LocalLanguage.current
    val dateFormatter = remember(language) {
        SimpleDateFormat("MMM d, yyyy", Locale.getDefault())
    }
    val recentLabels = remember(recent, language) {
        recent.associate { song ->
            val date = if (song.dateAdded <= 0) null else dateFormatter.format(Date(song.dateAdded * 1000))
            song.mediaId to when {
                date == null && language == "zh" -> "添加时间未知"
                date == null -> "Added date unknown"
                language == "zh" -> "添加于 $date"
                else -> "Added $date"
            }
        }
    }
    val playLabels = remember(mostPlayed, states, language) {
        mostPlayed.associate { song ->
            val count = states[song.mediaId]?.playCount ?: 0
            val plays = when {
                count == 1 && language == "zh" -> "播放 1 次"
                count == 1 -> "1 play"
                language == "zh" -> "播放 $count 次"
                else -> "$count plays"
            }
            song.mediaId to "$plays · ${song.artist}"
        }
    }

    LaunchedEffect(section) {
        selectionMode = false
        selectedIds = emptySet()
    }

    Column(modifier.fillMaxSize()) {
        if (showSectionChips) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 14.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                LibrarySection.entries
                    .filter { it != LibrarySection.Favorites }
                    .forEach { entry ->
                        ChoicePill(
                            label = when (entry) {
                                LibrarySection.Songs -> t("Songs", "歌曲")
                                LibrarySection.Albums -> t("Albums", "专辑")
                                LibrarySection.Artists -> t("Artists", "艺术家")
                                LibrarySection.Favorites -> t("Favorites", "我喜欢")
                                LibrarySection.Recent -> t("Recent", "最近添加")
                                LibrarySection.MostPlayed -> t("Leaderboard", "排行榜")
                                LibrarySection.History -> t("History", "历史")
                                LibrarySection.Bookmarks -> t("Bookmarks", "书签")
                            },
                            selected = section == entry,
                            onClick = { onSectionChange(entry.name) },
                        )
                    }
            }
        }

        val commonSelection = SelectionCallbacks(
            mode = selectionMode,
            ids = selectedIds,
            onChange = { selectedIds = it },
            onModeChange = { selectionMode = it },
            // The batch heart passes the state it wants, so the button can show
            // the real answer and the tap always means what it looks like.
            onSetFavorite = { selected, favorite ->
                vm.setFavorite(selected.map { it.mediaId }, favorite)
            },
            onQueue = vm::addSongsToQueue,
            onPlaylist = { playlistTarget = it },
        )

        when (section) {
            LibrarySection.Songs -> SongListSection(
                songs = songs,
                states = states,
                player = player,
                favoriteIds = favoriteIds,
                emptyTitle = t("No songs yet", "还没有歌曲"),
                emptyBody = t("Scan your device, then songs appear here.", "扫描设备后，歌曲会显示在这里。"),
                countLabel = songCountLabel(songs.size),
                sort = librarySort,
                descending = libraryDescending,
                onPickSort = { tapped ->
                    val (nextSort, nextDescending) =
                        resolveSongSort(librarySort, libraryDescending, tapped)
                    if (nextSort != librarySort) vm.setLibrarySort(nextSort.id)
                    if (nextDescending != libraryDescending) {
                        vm.setLibrarySortDescending(nextDescending)
                    }
                },
                subtitle = { null },
                selection = commonSelection,
                onPlay = { list, index -> vm.playSongs(list, index) },
                onToggleFavorite = vm::toggleFavorite,
                onSongAction = onSongAction,
                locateRequest = locateRequest,
                onLocateConsumed = onLocateConsumed,
            )

            LibrarySection.Favorites -> {
                val openSongs = onBrowseSongs
                val favoritesAction: (@Composable () -> Unit)? = if (openSongs == null) {
                    null
                } else {
                    {
                        Button(onClick = openSongs) {
                            Text(t("Browse songs", "去曲库找歌"))
                        }
                    }
                }
                SongListSection(
                    songs = favorites,
                    states = states,
                    player = player,
                    favoriteIds = favoriteIds,
                    isFavorites = true,
                    emptyTitle = t("No favorites yet", "还没有喜欢的歌曲"),
                    emptyBody = t("Tap the heart beside a song to save it here.", "点击歌曲旁的心形即可收藏到这里。"),
                    emptyAction = favoritesAction,
                    countLabel = songCountLabel(favorites.size),
                    sort = favoriteSort,
                    descending = favoriteDescending,
                    onPickSort = { tapped ->
                        val (nextSort, nextDescending) =
                            resolveSongSort(favoriteSort, favoriteDescending, tapped)
                        if (nextSort != favoriteSort) vm.setFavoriteSort(nextSort.id)
                        if (nextDescending != favoriteDescending) {
                            vm.setFavoriteSortDescending(nextDescending)
                        }
                    },
                    subtitle = { null },
                    selection = commonSelection,
                    onPlay = { list, index -> vm.playSongs(list, index) },
                    onToggleFavorite = vm::toggleFavorite,
                    onSongAction = onSongAction,
                )
            }

            LibrarySection.Recent -> SongListSection(
                songs = recent,
                states = states,
                player = player,
                favoriteIds = favoriteIds,
                emptyTitle = t("No recent additions", "还没有最近添加"),
                emptyBody = t("Newly scanned songs are listed here first.", "新扫描到的歌曲会排在这里。"),
                countLabel = recentCountLabel(recent.size),
                sort = null,
                descending = false,
                onPickSort = {},
                subtitle = { song -> recentLabels[song.mediaId] },
                selection = commonSelection,
                onPlay = { list, index -> vm.playSongs(list, index) },
                onToggleFavorite = vm::toggleFavorite,
                onSongAction = onSongAction,
            )

            LibrarySection.MostPlayed -> SongListSection(
                songs = mostPlayed,
                states = states,
                player = player,
                favoriteIds = favoriteIds,
                emptyTitle = t("No play counts yet", "还没有播放次数"),
                emptyBody = t("A play is counted after 30% of a track.", "播放到 30% 后会计入一次播放。"),
                countLabel = playedSongCountLabel(mostPlayed.size),
                sort = null,
                descending = true,
                onPickSort = {},
                subtitle = { song -> playLabels[song.mediaId] },
                selection = commonSelection,
                onPlay = { list, index -> vm.playSongs(list, index) },
                onToggleFavorite = vm::toggleFavorite,
                onSongAction = onSongAction,
            )

            LibrarySection.Albums -> AlbumLibraryList(
                albums = albums,
                player = player,
                onOpenAlbum = onOpenAlbum,
                onPlay = { album -> vm.playSongs(album.songs, 0) },
            )

            LibrarySection.Artists -> ArtistLibraryList(
                artists = artists,
                player = player,
                onOpenArtist = onOpenArtist,
                onPlay = { artist -> vm.playSongs(artist.songs, 0) },
            )

            LibrarySection.History -> HistorySection(
                rows = historyRows,
                player = player,
                favoriteIds = favoriteIds,
                onClear = vm::clearHistory,
                onPlay = { list, index -> vm.playSongs(list, index) },
                onToggleFavorite = vm::toggleFavorite,
                onSongAction = onSongAction,
            )

            LibrarySection.Bookmarks -> BookmarkSection(
                rows = bookmarkRows,
                player = player,
                onPlayAt = { song, position -> vm.playAt(song, position) },
                onDelete = vm::deleteBookmark,
            )
        }
    }

    if (playlistTarget.isNotEmpty()) {
        BatchPlaylistDialog(
            songs = playlistTarget,
            vm = vm,
            onDismiss = { playlistTarget = emptyList() },
        )
    }
}

@Suppress("UNUSED_PARAMETER")
@Composable
fun R1LibraryScreen(
    vm: LiltViewModel,
    initialTab: String = "songs",
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenSearch: () -> Unit,
    onOpenRules: () -> Unit,
    onOpenPlaylist: (Long) -> Unit,
    onOpenAlbum: (String, Long) -> Unit,
    onOpenArtist: (String) -> Unit,
    onEditTags: (Long) -> Unit,
) {
    var tabId by rememberSaveable { mutableStateOf(normalizeR1LibraryTab(initialTab)) }
    LaunchedEffect(initialTab) {
        tabId = normalizeR1LibraryTab(initialTab)
    }

    val songs by vm.songs.collectAsStateWithLifecycle()
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val r1 = LocalR1Colors.current
    val scheme = MaterialTheme.colorScheme
    val zh = LocalLanguage.current == "zh"
    val context = LocalContext.current

    var songForPlaylist by remember { mutableStateOf<SongEntity?>(null) }
    var showNewPlaylist by remember { mutableStateOf(false) }
    val importPlaylist = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { vm.importPlaylist(it, importedFileName(context, it)) }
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
    ) { pad ->
        Column(Modifier.fillMaxSize().padding(pad)) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 14.dp, top = 6.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    t("Library", "曲库"),
                    fontSize = 28.sp,
                    lineHeight = 33.sp,
                    fontWeight = FontWeight.Bold,
                    color = scheme.onBackground,
                    modifier = Modifier.weight(1f),
                )
                IconButton(onClick = onOpenSearch) {
                    Icon(
                        Icons.Rounded.Search,
                        contentDescription = t("Search", "搜索"),
                    )
                }
                IconButton(onClick = onOpenSettings) {
                    Icon(Icons.Rounded.Settings, contentDescription = t("Settings", "设置"))
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(7.dp),
            ) {
                R1_LIBRARY_TAB_IDS.forEach { id ->
                    ChoicePill(
                        label = r1LibraryTabLabel(id, zh),
                        selected = tabId == id,
                    ) {
                        tabId = id
                    }
                }
            }

            Box(Modifier.fillMaxWidth().weight(1f)) {
                key(tabId) {
                    when (tabId) {
                        "playlists" -> PlaylistBrowser(
                            vm = vm,
                            playlists = playlists,
                            onCreate = { showNewPlaylist = true },
                            onOpen = onOpenPlaylist,
                            onImport = {
                                importPlaylist.launch(
                                    arrayOf("audio/x-mpegurl", "audio/mpegurl", "text/plain", "*/*"),
                                )
                            },
                            modifier = Modifier.fillMaxSize(),
                        )

                        "folders" -> {
                            val tree = remember(songs) { FolderTree.build(songs) }
                            var folderPath by rememberSaveable { mutableStateOf("") }
                            val node = remember(tree, folderPath) { FolderTree.find(tree, folderPath) }
                            FolderBrowser(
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

                        else -> {
                            val section = when (tabId) {
                                "albums" -> LibrarySection.Albums
                                "artists" -> LibrarySection.Artists
                                "favorites" -> LibrarySection.Favorites
                                "recent" -> LibrarySection.Recent
                                "leaderboard" -> LibrarySection.MostPlayed
                                "history" -> LibrarySection.History
                                "bookmarks" -> LibrarySection.Bookmarks
                                else -> LibrarySection.Songs
                            }
                            LibraryBrowser(
                                vm = vm,
                                songs = songs,
                                player = player,
                                favoriteIds = favoriteIds,
                                sectionName = section.name,
                                onSectionChange = {},
                                onOpenAlbum = onOpenAlbum,
                                onOpenArtist = onOpenArtist,
                                onSongAction = songAction,
                                modifier = Modifier.fillMaxSize(),
                                fixedSection = section,
                                showSectionChips = false,
                                onBrowseSongs = { tabId = "songs" },
                            )
                        }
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
    songForPlaylist?.let { song ->
        AddToPlaylistSheet(
            vm = vm,
            songs = listOf(song),
            onDismiss = { songForPlaylist = null },
        )
    }
}

private data class SelectionCallbacks(
    val mode: Boolean,
    val ids: Set<Long>,
    val onChange: (Set<Long>) -> Unit,
    val onModeChange: (Boolean) -> Unit,
    val onSetFavorite: (List<SongEntity>, Boolean) -> Unit,
    val onQueue: (List<SongEntity>) -> Unit,
    val onPlaylist: (List<SongEntity>) -> Unit,
)

@Composable
private fun SongListSection(
    songs: List<SongEntity>,
    states: Map<Long, SongStateEntity>,
    player: PlayerUiState,
    favoriteIds: Set<Long>,
    emptyTitle: String,
    emptyBody: String,
    countLabel: String,
    sort: SongSort?,
    descending: Boolean,
    onPickSort: (SongSort) -> Unit,
    subtitle: (SongEntity) -> String?,
    selection: SelectionCallbacks,
    onPlay: (List<SongEntity>, Int) -> Unit,
    onToggleFavorite: (Long) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
    locateRequest: Int = 0,
    onLocateConsumed: () -> Unit = {},
    emptyAction: (@Composable () -> Unit)? = null,
    isFavorites: Boolean = false,
) {
    val ordered = remember(songs, states, sort, descending, isFavorites) {
        if (sort == null) {
            songs
        } else {
            sortSongs(songs, states, sort, descending, byFavoriteTime = isFavorites)
        }
    }
    val selected = remember(selection.ids, ordered) {
        ordered.filter { it.mediaId in selection.ids }
    }
    // Un-favouriting removes a row from the Favorites page mid-selection, so
    // forget ids that left the list: the count and the batch buttons stay true.
    val orderedIds = remember(ordered) { ordered.map { it.mediaId }.toSet() }
    LaunchedEffect(ordered, selection.ids) {
        val stale = selection.ids - orderedIds
        if (stale.isNotEmpty()) {
            selection.onChange(selection.ids - stale)
        }
    }
    val listState = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val addedToQueueMsg = t("Added to queue", "已加入队列")
    var handledLocate by remember { mutableIntStateOf(0) }
    val currentIndex = remember(ordered, player.mediaId) {
        ordered.indexOfFirst { it.mediaId == player.mediaId }
    }

    BackHandler(enabled = selection.mode) {
        selection.onModeChange(false)
        selection.onChange(emptySet())
    }

    LaunchedEffect(locateRequest, currentIndex) {
        if (locateRequest == 0) {
            handledLocate = 0
        } else if (locateRequest > handledLocate) {
            handledLocate = locateRequest
            if (currentIndex >= 0) {
                listState.animateScrollToItem(currentIndex)
            }
            onLocateConsumed()
        }
    }
    val indexable = sort == SongSort.Title
    val letterStarts = remember(ordered, indexable) {
        if (!indexable) emptyMap()
        else ordered.foldIndexed(linkedMapOf<Char, Int>()) { index, map, song ->
            map.apply { putIfAbsent(letterForSong(song), index) }
        }
    }
    val railVisible = letterStarts.isNotEmpty() && ordered.size >= 24

    Column(Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier.fillMaxWidth()
                .padding(start = 20.dp, end = 10.dp, top = 2.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                if (selection.mode) {
                    t("${selection.ids.size} selected", "已选 ${selection.ids.size} 首")
                } else {
                    countLabel
                },
                fontSize = 12.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (sort != null) {
                R1SortMenuButton(
                    sort = sort,
                    descending = descending,
                    isFavorites = isFavorites,
                    onPick = onPickSort,
                )
            }
            if (ordered.isNotEmpty()) {
                IconButton(
                    onClick = {
                        if (selection.mode) {
                            selection.onModeChange(false)
                            selection.onChange(emptySet())
                        } else {
                            selection.onModeChange(true)
                        }
                    },
                ) {
                    Icon(
                        Icons.Rounded.Checklist,
                        contentDescription = t("Multi-select", "多选歌曲"),
                        tint = if (selection.mode) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            LocalContentColor.current
                        },
                    )
                }
            }
        }

        Box(Modifier.fillMaxWidth().weight(1f)) {
            if (ordered.isEmpty()) {
                Column(
                    Modifier
                        .fillMaxSize()
                        .verticalScroll(rememberScrollState()),
                ) {
                    EmptyState(title = emptyTitle, body = emptyBody, action = emptyAction)
                }
            } else {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 24.dp),
                ) {
                    items(ordered, key = { it.mediaId }) { song ->
                        SongRow(
                            song = song,
                            isCurrent = song.mediaId == player.mediaId,
                            isFavorite = song.mediaId in favoriteIds,
                            onToggleFavorite = { onToggleFavorite(song.mediaId) },
                            onClick = {
                                if (selection.mode) {
                                    selection.onChange(
                                        if (song.mediaId in selection.ids) selection.ids - song.mediaId
                                        else selection.ids + song.mediaId,
                                    )
                                } else {
                                    onPlay(ordered, ordered.indexOf(song))
                                }
                            },
                            onAction = { onSongAction(song, it) },
                            subtitle = subtitle(song),
                            selectionMode = selection.mode,
                            selected = song.mediaId in selection.ids,
                        )
                    }
                }
            }

            if (railVisible) {
                Column(
                    modifier = Modifier
                        .align(Alignment.CenterEnd)
                        .padding(end = 2.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    letterStarts.forEach { (letter, index) ->
                        Text(
                            letter.toString(),
                            fontSize = 9.sp,
                            lineHeight = 9.sp,
                            color = MaterialTheme.colorScheme.primary,
                            fontWeight = FontWeight.SemiBold,
                            textAlign = TextAlign.Center,
                            modifier = Modifier
                                .sizeIn(minWidth = 22.dp, minHeight = 18.dp)
                                .clip(CircleShape)
                                .liltClickable(pressedScale = 0.86f) {
                                    scope.launch {
                                        listState.animateScrollToItem(index)
                                    }
                                }
                                .padding(horizontal = 3.dp, vertical = 1.dp),
                        )
                    }
                }
            }

            if (!selection.mode) {
                SongListFloatingActions(
                    listState = listState,
                    currentItemIndex = currentIndex,
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(end = if (railVisible) 36.dp else 12.dp, bottom = 14.dp),
                )
            }

            if (selection.mode) {
                Surface(
                    shape = RoundedCornerShape(20.dp),
                    color = MaterialTheme.colorScheme.surfaceContainerHighest,
                    contentColor = MaterialTheme.colorScheme.onSurface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary.copy(alpha = 0.3f)),
                    shadowElevation = 10.dp,
                    tonalElevation = 0.dp,
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp)
                        .padding(bottom = 8.dp),
                ) {
                    SelectionBar(
                        selected = selected,
                        all = ordered,
                        favoriteIds = favoriteIds,
                        onSetFavorite = selection.onSetFavorite,
                        onQueue = { list ->
                            if (list.isNotEmpty()) {
                                selection.onQueue(list)
                                Toast.makeText(context, addedToQueueMsg, Toast.LENGTH_SHORT).show()
                                selection.onModeChange(false)
                                selection.onChange(emptySet())
                            }
                        },
                        onPlaylist = selection.onPlaylist,
                        onChange = selection.onChange,
                        onClose = {
                            selection.onModeChange(false)
                            selection.onChange(emptySet())
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun SelectionBar(
    selected: List<SongEntity>,
    all: List<SongEntity>,
    favoriteIds: Set<Long>,
    onSetFavorite: (List<SongEntity>, Boolean) -> Unit,
    onQueue: (List<SongEntity>) -> Unit,
    onPlaylist: (List<SongEntity>) -> Unit,
    onChange: (Set<Long>) -> Unit,
    onClose: () -> Unit,
) {
    val allFavorite = selected.isNotEmpty() && selected.all { it.mediaId in favoriteIds }
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onClose, modifier = Modifier.size(38.dp)) {
            Icon(Icons.Rounded.Close, contentDescription = t("Cancel selection", "取消多选"))
        }
        Text(
            t("${selected.size} selected", "已选 ${selected.size} 首"),
            fontSize = 14.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        IconButton(
            onClick = { if (selected.isNotEmpty()) onSetFavorite(selected, !allFavorite) },
            enabled = selected.isNotEmpty(),
            modifier = Modifier.size(38.dp),
        ) {
            Icon(
                if (allFavorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                contentDescription = if (allFavorite) {
                    t("Remove favorite", "取消收藏")
                } else {
                    t("Favorite", "收藏")
                },
                tint = if (allFavorite) FavoriteRed else LocalContentColor.current,
            )
        }
        IconButton(
            onClick = { if (selected.isNotEmpty()) onQueue(selected) },
            enabled = selected.isNotEmpty(),
            modifier = Modifier.size(38.dp),
        ) {
            Icon(Icons.Rounded.QueueMusic, contentDescription = t("Add to queue", "加入队列"))
        }
        IconButton(
            onClick = { if (selected.isNotEmpty()) onPlaylist(selected) },
            enabled = selected.isNotEmpty(),
            modifier = Modifier.size(38.dp),
        ) {
            Icon(Icons.Rounded.PlaylistAdd, contentDescription = t("Add to playlist", "加入歌单"))
        }
        TextButton(
            onClick = {
                onChange(
                    if (selected.size == all.size && all.isNotEmpty()) emptySet()
                    else all.map { it.mediaId }.toSet(),
                )
            },
            contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
        ) {
            Text(
                if (selected.size == all.size && all.isNotEmpty()) t("None", "全不选") else t("All", "全选"),
                fontSize = 12.5.sp,
            )
        }
    }
}

@Composable
fun R1SortMenuButton(
    sort: SongSort,
    descending: Boolean,
    isFavorites: Boolean = false,
    onPick: (SongSort) -> Unit,
    modifier: Modifier = Modifier,
) {
    var expanded by remember { mutableStateOf(false) }
    R1DropdownMenu(
        expanded = expanded,
        onExpandedChange = { expanded = it },
        trigger = { toggle ->
            IconButton(onClick = toggle, modifier = modifier) {
                Icon(Icons.Rounded.Sort, contentDescription = t("Sort", "排序"))
            }
        },
    ) {
        SongSort.entries.forEach { option ->
            val selected = option == sort
            R1MenuItem(
                text = sortLabel(option, isFavorites),
                selected = selected,
                trailing = if (selected) {
                    ({ Text(if (descending) "↓" else "↑", color = MaterialTheme.colorScheme.primary) })
                } else {
                    null
                },
                onClick = {
                    onPick(option)
                    if (option != sort) expanded = false
                },
            )
        }
        R1MenuDivider()
        R1MenuItem(
            text = if (descending) t("Descending", "降序") else t("Ascending", "升序"),
            icon = if (descending) Icons.Rounded.KeyboardArrowDown else Icons.Rounded.KeyboardArrowUp,
            onClick = { onPick(sort) },
        )
    }
}

@Composable
fun SortMenu(
    expanded: Boolean,
    sort: SongSort,
    descending: Boolean,
    onDismiss: () -> Unit,
    onPickSort: (SongSort) -> Unit,
    isFavorites: Boolean = false,
) {
    R1DropdownMenu(
        expanded = expanded,
        onExpandedChange = { if (!it) onDismiss() },
        trigger = { _ -> Spacer(Modifier.size(0.dp)) },
    ) {
        SongSort.entries.forEach { option ->
            val selected = option == sort
            R1MenuItem(
                text = sortLabel(option, isFavorites),
                selected = selected,
                trailing = if (selected) {
                    ({ Text(if (descending) "↓" else "↑", color = MaterialTheme.colorScheme.primary) })
                } else {
                    null
                },
                onClick = {
                    onPickSort(option)
                    if (option != sort) onDismiss()
                },
            )
        }
        R1MenuDivider()
        R1MenuItem(
            text = if (descending) t("Descending", "降序") else t("Ascending", "升序"),
            icon = if (descending) Icons.Rounded.KeyboardArrowDown else Icons.Rounded.KeyboardArrowUp,
            onClick = { onPickSort(sort) },
        )
    }
}

@Composable
private fun sortLabel(sort: SongSort, isFavorites: Boolean): String = when (sort) {
    SongSort.Title -> t("Title", "标题")
    SongSort.Artist -> t("Artist", "艺术家")
    SongSort.Album -> t("Album", "专辑")
    SongSort.Duration -> t("Duration", "时长")
    SongSort.DateAdded -> if (isFavorites) {
        t("Date favorited", "收藏时间")
    } else {
        t("Date added", "添加时间")
    }
    SongSort.PlayCount -> t("Play count", "播放次数")
    SongSort.LastPlayed -> t("Last played", "最后播放")
    SongSort.Track -> t("Track number", "音轨号")
    SongSort.FileName -> t("File name", "文件名")
}

@Composable
private fun BatchPlaylistDialog(
    songs: List<SongEntity>,
    vm: LiltViewModel,
    onDismiss: () -> Unit,
) {
    AddToPlaylistSheet(vm = vm, songs = songs, onDismiss = onDismiss)
}

@Composable
private fun HistorySection(
    rows: List<Pair<SongEntity, Long>>,
    player: PlayerUiState,
    favoriteIds: Set<Long>,
    onClear: () -> Unit,
    onPlay: (List<SongEntity>, Int) -> Unit,
    onToggleFavorite: (Long) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
) {
    if (rows.isEmpty()) {
        EmptyState(
            title = t("No playback history", "还没有播放历史"),
            body = t("Songs you play are listed here, newest first.", "播放过的歌曲会按时间倒序显示。"),
        )
        return
    }
    val songs = rows.map { it.first }
    val listState = rememberLazyListState()
    val currentIndex = remember(rows, player.mediaId) {
        rows.indexOfFirst { it.first.mediaId == player.mediaId }
    }
    var confirmClear by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 2.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                playCountLabel(rows.size),
                fontSize = 12.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f),
            )
            TextButton(onClick = { confirmClear = true }) {
                Text(t("Clear", "清空"))
            }
        }
        Box(Modifier.fillMaxWidth().weight(1f)) {
            LazyColumn(
                state = listState,
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 24.dp),
            ) {
                items(rows, key = { "h${it.second}-${it.first.mediaId}" }) { (song, playedAt) ->
                    SongRow(
                        song = song,
                        isCurrent = song.mediaId == player.mediaId,
                        isFavorite = song.mediaId in favoriteIds,
                        onToggleFavorite = { onToggleFavorite(song.mediaId) },
                        onClick = { onPlay(songs, songs.indexOf(song)) },
                        onAction = { onSongAction(song, it) },
                        subtitle = "${song.artist} · ${playedAtLabel(playedAt)}",
                    )
                }
            }
            SongListFloatingActions(
                listState = listState,
                currentItemIndex = currentIndex,
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = 12.dp, bottom = 14.dp),
            )
        }
    }
    if (confirmClear) {
        ConfirmDialog(
            title = t("Clear playback history?", "清空播放历史？"),
            body = t(
                "Only the listening history list is cleared. Songs and play counts are kept.",
                "只会清空播放历史列表，不会删除歌曲或播放次数。",
            ),
            confirm = t("Clear", "清空"),
            onDismiss = { confirmClear = false },
            onConfirm = onClear,
        )
    }
}

@Composable
private fun BookmarkSection(
    rows: List<Pair<SongEntity, BookmarkEntity>>,
    player: PlayerUiState,
    onPlayAt: (SongEntity, Long) -> Unit,
    onDelete: (Long) -> Unit,
) {
    if (rows.isEmpty()) {
        EmptyState(
            title = t("No bookmarks yet", "还没有书签"),
            body = t(
                "Open the player and add a bookmark to remember a moment in a song.",
                "打开播放页，添加书签即可记住歌曲中的位置。",
            ),
        )
        return
    }
    val listState = rememberLazyListState()
    val currentIndex = remember(rows, player.mediaId) {
        rows.indexOfFirst { it.first.mediaId == player.mediaId }
    }
    Box(Modifier.fillMaxSize()) {
        LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
            item {
                Text(
                    bookmarkCountLabel(rows.size),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 8.dp),
                )
            }
            items(rows, key = { "b${it.second.id}" }) { (song, bookmark) ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { onPlayAt(song, bookmark.positionMs) }
                        .background(
                            if (song.mediaId == player.mediaId)
                                MaterialTheme.colorScheme.primary.copy(alpha = 0.08f)
                            else Color.Transparent
                        )
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AlbumArt(albumId = song.albumId, modifier = Modifier.size(46.dp), corner = 8.dp)
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(
                            bookmark.note.ifBlank {
                                t(
                                    "Bookmark at ${formatDuration(bookmark.positionMs)}",
                                    "书签 ${formatDuration(bookmark.positionMs)}",
                                )
                            },
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            "${song.title} · ${song.artist} · ${formatDuration(bookmark.positionMs)}",
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Text(
                            playedAtLabel(bookmark.createdAt),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    IconButton(onClick = { onDelete(bookmark.id) }) {
                        Icon(Icons.Rounded.Delete, contentDescription = t("Delete bookmark", "删除书签"))
                    }
                }
            }
            item { Spacer(Modifier.height(24.dp)) }
        }
        SongListFloatingActions(
            listState = listState,
            currentItemIndex = if (currentIndex >= 0) currentIndex + 1 else -1,
            modifier = Modifier
                .align(Alignment.BottomEnd)
                .padding(end = 12.dp, bottom = 14.dp),
        )
    }
}

@Composable
private fun AlbumLibraryList(
    albums: List<AlbumGroup>,
    player: PlayerUiState,
    onOpenAlbum: (String, Long) -> Unit,
    onPlay: (AlbumGroup) -> Unit,
) {
    if (albums.isEmpty()) {
        EmptyState(
            title = t("No albums yet", "还没有专辑"),
            body = t("Albums are grouped from the tags in your files.", "专辑会根据文件标签自动分组。"),
        )
        return
    }
    var grid by rememberSaveable { mutableStateOf(true) }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val columns = when {
            maxWidth >= 840.dp -> 5
            maxWidth >= 620.dp -> 4
            maxWidth >= 420.dp -> 3
            else -> 2
        }
        val header: @Composable () -> Unit = {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    albumCountLabel(albums.size),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.weight(1f),
                )
                IconButton(onClick = { grid = !grid }) {
                    Icon(
                        if (grid) Icons.Rounded.ViewAgenda else Icons.Rounded.GridView,
                        contentDescription = if (grid) {
                            t("List layout", "列表布局")
                        } else {
                            t("Grid layout", "网格布局")
                        },
                    )
                }
            }
        }
        if (grid) {
            LazyVerticalGrid(
                columns = GridCells.Fixed(columns),
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(start = 14.dp, end = 14.dp, bottom = 24.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalArrangement = Arrangement.spacedBy(18.dp),
            ) {
                item(span = { GridItemSpan(maxLineSpan) }) { header() }
                itemsIndexed(
                    albums,
                    key = { _, album -> "${album.name}|${album.albumId}" },
                ) { index, album ->
                    StaggeredReveal(index) {
                        AlbumCard(
                            album = album,
                            isCurrent = album.songs.any { it.mediaId == player.mediaId },
                            onClick = { onOpenAlbum(album.name, album.albumId) },
                            onPlay = { onPlay(album) },
                        )
                    }
                }
            }
        } else {
            LazyColumn(Modifier.fillMaxSize()) {
                item {
                    Box(Modifier.padding(horizontal = 14.dp)) { header() }
                }
                items(albums, key = { "${it.name}|${it.albumId}" }) { album ->
                    AlbumRow(
                        album = album,
                        isCurrent = album.songs.any { it.mediaId == player.mediaId },
                        onClick = { onOpenAlbum(album.name, album.albumId) },
                        onPlay = { onPlay(album) },
                    )
                }
            }
        }
    }
}

/** A quiet entrance that does not reserve or release layout space mid-grid. */
@Composable
private fun StaggeredReveal(index: Int, content: @Composable () -> Unit) {
    val reduceMotion = LocalReduceMotion.current
    var shown by remember(index) { mutableStateOf(reduceMotion || index > 11) }
    LaunchedEffect(index, reduceMotion) {
        if (!reduceMotion && !shown) {
            delay(index * 30L)
            shown = true
        }
    }
    val alpha by animateFloatAsState(
        targetValue = if (shown) 1f else 0f,
        animationSpec = tween(220, easing = LiltMotion.EaseOut),
        label = "album-reveal-alpha",
    )
    val offset by animateFloatAsState(
        targetValue = if (shown) 0f else 10f,
        animationSpec = tween(260, easing = LiltMotion.EaseOut),
        label = "album-reveal-offset",
    )
    Box(
        Modifier.graphicsLayer {
            this.alpha = alpha
            translationY = offset
        },
    ) { content() }
}

@Composable
private fun AlbumCard(
    album: AlbumGroup,
    isCurrent: Boolean,
    onClick: () -> Unit,
    onPlay: () -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .pressScale(interaction, pressedScale = 0.97f)
            .clip(RoundedCornerShape(18.dp))
            .clickable(
                interactionSource = interaction,
                indication = null,
                onClick = onClick,
            )
            .padding(2.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f)
                .shadow(
                    elevation = 12.dp,
                    shape = RoundedCornerShape(16.dp),
                    ambientColor = MaterialTheme.colorScheme.primary.copy(alpha = 0.12f),
                    spotColor = MaterialTheme.colorScheme.primary.copy(alpha = 0.22f),
                ),
        ) {
            AlbumArt(
                albumId = album.coverAlbumId,
                modifier = Modifier.fillMaxSize(),
                corner = 16.dp,
            )
            if (isCurrent) {
                Box(
                    Modifier
                        .fillMaxSize()
                        .border(
                            width = 2.dp,
                            color = MaterialTheme.colorScheme.primary,
                            shape = RoundedCornerShape(16.dp),
                        ),
                )
            }
            Box(
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(8.dp)
                    .size(34.dp)
                    .clip(CircleShape)
                    .background(MaterialTheme.colorScheme.surface.copy(alpha = 0.82f))
                    .clickable(onClick = onPlay),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    Icons.Rounded.PlayArrow,
                    contentDescription = t("Play album", "播放专辑"),
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(22.dp),
                )
            }
        }
        Spacer(Modifier.height(9.dp))
        Text(
            album.name,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.titleMedium,
            color = if (isCurrent) MaterialTheme.colorScheme.primary
            else MaterialTheme.colorScheme.onSurface,
        )
        Text(
            album.artist,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun ArtistLibraryList(
    artists: List<ArtistGroup>,
    player: PlayerUiState,
    onOpenArtist: (String) -> Unit,
    onPlay: (ArtistGroup) -> Unit,
) {
    if (artists.isEmpty()) {
        EmptyState(
            title = t("No artists yet", "还没有艺术家"),
            body = t("Artist names come from the tags in your files.", "艺术家名称来自文件标签。"),
        )
        return
    }
    LazyColumn(Modifier.fillMaxSize()) {
        item {
            Text(
                artistCountLabel(artists.size),
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 18.dp, vertical = 8.dp),
            )
        }
        items(artists, key = { it.name }) { artist ->
            ArtistRow(
                artist = artist,
                isCurrent = artist.songs.any { it.mediaId == player.mediaId },
                onClick = { onOpenArtist(artist.name) },
                onPlay = { onPlay(artist) },
            )
        }
    }
}

@Composable
fun AlbumRow(
    album: AlbumGroup,
    isCurrent: Boolean,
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
        AlbumArt(
            albumId = album.coverAlbumId,
            modifier = Modifier.size(52.dp),
            corner = 10.dp,
        )
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(
                album.name,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.titleMedium,
                color = if (isCurrent) MaterialTheme.colorScheme.primary
                else MaterialTheme.colorScheme.onSurface,
            )
            Text(
                listOf(
                    album.artist,
                    trackCountLabel(album.trackCount),
                    formatDuration(album.durationMs),
                ).joinToString(" · "),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        IconButton(onClick = onPlay) {
            Icon(Icons.Rounded.PlayArrow, contentDescription = t("Play album", "播放专辑"))
        }
    }
}

@Composable
fun ArtistRow(
    artist: ArtistGroup,
    isCurrent: Boolean,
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
                .clip(CircleShape)
                .background(artBrush(artist.name.hashCode().toLong())),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                initials(artist.name),
                color = Color.White,
                fontWeight = FontWeight.SemiBold,
                style = MaterialTheme.typography.titleMedium,
            )
        }
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(
                artist.name,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.titleMedium,
                color = if (isCurrent) MaterialTheme.colorScheme.primary
                else MaterialTheme.colorScheme.onSurface,
            )
            Text(
                "${trackCountLabel(artist.trackCount)} · ${albumCountLabel(artist.albumCount)}",
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        IconButton(onClick = onPlay) {
            Icon(Icons.Rounded.PlayArrow, contentDescription = t("Play artist", "播放艺术家"))
        }
    }
}

internal fun initials(name: String): String {
    val parts = name.trim().split(Regex("\\s+")).filter { it.isNotBlank() }
    if (parts.isEmpty()) return "♪"
    return parts.take(2).mapNotNull { it.firstOrNull()?.uppercaseChar() }.joinToString("")
}

private fun playedAtLabel(timestamp: Long): String =
    SimpleDateFormat("MMM d, HH:mm", Locale.getDefault()).format(Date(timestamp))
