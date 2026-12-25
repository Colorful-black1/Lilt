package dev.lilt.player.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.animation.core.tween
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.key
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.coroutines.delay
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.SearchResults
import dev.lilt.player.library.searchLibrary

@Suppress("UNUSED_PARAMETER")
@Composable
fun SearchScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onOpenPlaylist: (Long) -> Unit,
    onOpenAlbum: (String, Long) -> Unit,
    onOpenArtist: (String) -> Unit,
    onEditTags: (Long) -> Unit,
    onOpenQuarkFinder: () -> Unit,
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val searchHistory by vm.searchHistory.collectAsStateWithLifecycle()
    var query by rememberSaveable { mutableStateOf("") }
    var playlistTarget by remember { mutableStateOf<SongEntity?>(null) }
    val pending by produceState<Pair<String, SearchResults>?>(null, songs, playlists, query) {
        value = null
        val requested = query
        if (requested.isNotBlank()) delay(120)
        value = requested to withContext(Dispatchers.Default) { searchLibrary(songs, playlists, requested) }
    }
    val results = pending?.takeIf { it.first == query }?.second
    val focusRequester = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    var autoFocused by rememberSaveable { mutableStateOf(false) }

    // Entering search puts the caret in the field and raises the keyboard. A
    // restored query means the user already searched, so it is left untouched.
    LaunchedEffect(Unit) {
        if (!autoFocused && query.isEmpty()) {
            autoFocused = true
            focusRequester.requestFocus()
            keyboard?.show()
        }
    }

    fun record() {
        if (query.isNotBlank()) vm.recordSearch(query)
    }

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        containerColor = if (LocalR1Colors.current.pack == "custom") {
            Color.Transparent
        } else {
            MaterialTheme.colorScheme.background
        },
        topBar = {
            AppBar(
                title = t("Search", "搜索"),
                onBack = onBack,
                actions = {
                    IconButton(onClick = onOpenQuarkFinder) {
                        Icon(
                            Icons.Rounded.Language,
                            contentDescription = t("Online songs (Quark links)", "在线找歌（夸克链接）"),
                        )
                    }
                },
            )
        },
        bottomBar = {},
    ) { inner ->
        Column(Modifier.fillMaxSize().padding(inner)) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 6.dp)
                    .focusRequester(focusRequester),
                placeholder = { Text(t("Songs, albums, artists, folders", "歌曲、专辑、艺术家、文件夹")) },
                leadingIcon = { Icon(Icons.Rounded.Search, null) },
                trailingIcon = {
                    if (query.isNotEmpty()) {
                        IconButton(onClick = { query = "" }) {
                            Icon(Icons.Rounded.Close, contentDescription = t("Clear", "清空"))
                        }
                    }
                },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { record() }),
            )

            val mode = when {
                query.isBlank() -> 0
                results == null -> 3
                results.isEmpty -> 1
                else -> 2
            }
            AnimatedContent(
                targetState = mode,
                transitionSpec = {
                    fadeIn(tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut)) togetherWith
                        fadeOut(tween(LiltMotion.FastMs))
                },
                modifier = Modifier.weight(1f),
                label = "search-content",
            ) { contentMode ->
                when (contentMode) {
                    0 -> if (searchHistory.isEmpty()) {
                        EmptyState(
                            title = t("Type to search", "输入以搜索"),
                            body = t(
                                "Results cover songs, albums, artists, folders and playlists on this phone.",
                                "搜索范围包括本机的歌曲、专辑、艺术家、文件夹和歌单。",
                            ),
                        )
                    } else {
                        SearchHistory(
                            queries = searchHistory.map { it.query },
                            onPick = { query = it },
                            onClear = vm::clearSearchHistory,
                        )
                    }
                    3 -> EmptyState(title = t("Searching…", "正在搜索…"), body = "")
                    1 -> Column {
                        TextButton(onClick = { query = "" }) { Text(t("Clear search", "清空搜索")) }
                        TextButton(onClick = { query = ""; onBack() }) {
                            Text(t("Return to library", "返回曲库"))
                        }
                        EmptyState(
                            title = t("No matches", "没有匹配项"),
                            body = t(
                                "Check spelling, try an artist, file name or pinyin, or return to the library to browse folders.",
                                "检查拼写，试试歌手名、文件名或拼音，也可以返回曲库浏览文件夹。",
                            ),
                        )
                    }
                    else -> SearchResultList(
                        results = results ?: SearchResults(),
                        query = query.trim(),
                        player = player,
                        favoriteIds = favoriteIds,
                        onPlay = { list, index ->
                            record()
                            // The mini player lives behind the IME, so a tap on a
                            // result dismisses the keyboard and shows the bar.
                            keyboard?.hide()
                            vm.playSongs(list, index)
                        },
                        onToggleFavorite = vm::toggleFavorite,
                        onSongAction = { song, action ->
                            when (action) {
                                SongAction.PlayNext -> vm.enqueueNext(song)
                                SongAction.AddToQueue -> vm.addToQueue(song)
                                SongAction.AddToPlaylist -> playlistTarget = song
                                SongAction.EditTags -> onEditTags(song.mediaId)
                                SongAction.Delete -> vm.requestDeleteSong(song)
                            }
                        },
                        onOpenPlaylist = {
                            record()
                            onOpenPlaylist(it)
                        },
                        onOpenAlbum = { name, id ->
                            record()
                            onOpenAlbum(name, id)
                        },
                        onOpenArtist = {
                            record()
                            onOpenArtist(it)
                        },
                        record = { record() },
                    )
                }
            }
        }
    }
    playlistTarget?.let { song ->
        AddToPlaylistSheet(
            vm = vm,
            songs = listOf(song),
            onDismiss = { playlistTarget = null },
        )
    }
}

@Composable
private fun SearchHistory(
    queries: List<String>,
    onPick: (String) -> Unit,
    onClear: () -> Unit,
) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                Icons.Rounded.History,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Text(
                t("Recent searches", "最近搜索"),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.weight(1f).padding(start = 8.dp),
            )
            TextButton(onClick = onClear) {
                Text(t("Clear", "清空"))
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            queries.forEach { value ->
                ChoicePill(
                    label = value,
                    selected = false,
                    onClick = { onPick(value) },
                )
            }
        }
    }
}

@Composable
private fun SearchResultList(
    results: SearchResults,
    query: String,
    player: dev.lilt.player.PlayerUiState,
    favoriteIds: Set<Long>,
    onPlay: (List<SongEntity>, Int) -> Unit,
    onToggleFavorite: (Long) -> Unit,
    onSongAction: (SongEntity, SongAction) -> Unit,
    onOpenPlaylist: (Long) -> Unit,
    onOpenAlbum: (String, Long) -> Unit,
    onOpenArtist: (String) -> Unit,
    record: () -> Unit,
) {
    var selected by rememberSaveable(query) { mutableStateOf(0) }
    val labels = listOf(t("All", "全部"), t("Songs", "歌曲"), t("Albums", "专辑"), t("Artists", "艺术家"), t("Folders", "文件夹"), t("Playlists", "歌单"))
    val counts = listOf(results.total, results.songs.size, results.albums.size, results.artists.size, results.folders.size, results.playlists.size)
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            labels.forEachIndexed { index, label ->
                if (counts[index] > 0) ChoicePill(label = "$label (${counts[index]})", selected = selected == index, onClick = { selected = index })
            }
        }
        key(query, selected) {
            LazyColumn(
                Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 12.dp),
            ) {

                if (results.songs.isNotEmpty() && (selected == 0 || selected == 1)) {
                    item { ResultHeader(t("Songs", "歌曲"), results.songs.size, selected == 0 && results.songs.size > 5) { selected = 1 } }
                    items(if (selected == 0) results.songs.take(5) else results.songs, key = { "s${it.mediaId}" }) { song ->
                        SongRow(
                            song = song,
                            isCurrent = song.mediaId == player.mediaId,
                            isFavorite = song.mediaId in favoriteIds,
                            onToggleFavorite = { onToggleFavorite(song.mediaId) },
                            onClick = { onPlay(results.songs, results.songs.indexOf(song)) },
                            onAction = { onSongAction(song, it) },
                            highlight = query,
                        )
                    }
                }
                if (results.albums.isNotEmpty() && (selected == 0 || selected == 2)) {
                    item { ResultHeader(t("Albums", "专辑"), results.albums.size, selected == 0 && results.albums.size > 5) { selected = 2 } }
                    items(if (selected == 0) results.albums.take(5) else results.albums, key = { "a${it.name}|${it.albumId}" }) { album ->
                        AlbumRow(
                            album = album,
                            isCurrent = album.songs.any { it.mediaId == player.mediaId },
                            onClick = {
                                record()
                                onOpenAlbum(album.name, album.albumId)
                            },
                            onPlay = {
                                record()
                                onPlay(album.songs, 0)
                            },
                        )
                    }
                }
                if (results.artists.isNotEmpty() && (selected == 0 || selected == 3)) {
                    item { ResultHeader(t("Artists", "艺术家"), results.artists.size, selected == 0 && results.artists.size > 5) { selected = 3 } }
                    items(if (selected == 0) results.artists.take(5) else results.artists, key = { "r${it.name}" }) { artist ->
                        ArtistRow(
                            artist = artist,
                            isCurrent = artist.songs.any { it.mediaId == player.mediaId },
                            onClick = {
                                record()
                                onOpenArtist(artist.name)
                            },
                            onPlay = {
                                record()
                                onPlay(artist.songs, 0)
                            },
                        )
                    }
                }
                if (results.folders.isNotEmpty() && (selected == 0 || selected == 4)) {
                    item { ResultHeader(t("Folders", "文件夹"), results.folders.size, selected == 0 && results.folders.size > 5) { selected = 4 } }
                    items(if (selected == 0) results.folders.take(5) else results.folders, key = { "f${it.path}" }) { folder ->
                        FolderRow(
                            name = folder.name,
                            trackCount = folder.songs.size,
                            durationMs = totalDuration(folder.songs),
                            seed = folder.path.hashCode().toLong(),
                            onClick = {
                                record()
                                onPlay(folder.songs, 0)
                            },
                            onPlay = {
                                record()
                                onPlay(folder.songs, 0)
                            },
                        )
                    }
                }
                if (results.playlists.isNotEmpty() && (selected == 0 || selected == 5)) {
                    item { ResultHeader(t("Playlists", "歌单"), results.playlists.size, selected == 0 && results.playlists.size > 5) { selected = 5 } }
                    items(if (selected == 0) results.playlists.take(5) else results.playlists, key = { "p${it.id}" }) { playlist ->
                        PlaylistRow(
                            playlist = playlist,
                            onClick = { onOpenPlaylist(playlist.id) },
                        )
                    }
                }
                item { Spacer(Modifier.height(24.dp)) }
            }
        }
    }
}

@Composable
private fun ResultHeader(label: String, count: Int, showAll: Boolean, onShowAll: () -> Unit) {
    SectionTitle(
        text = label,
        trailing = {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (showAll) TextButton(onClick = onShowAll) { Text(t("View all", "查看全部")) }
                Text(
                    "$count",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
    )
}
