package dev.lilt.player.ui

import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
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
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.SwapVert
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.SongEntity
import java.util.Locale
import kotlinx.coroutines.launch

@Suppress("UNUSED_PARAMETER")
@Composable
fun PlaylistScreen(
    vm: LiltViewModel,
    playlistId: Long,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onEditTags: (Long) -> Unit,
) {
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val playlist = playlists.firstOrNull { it.id == playlistId }
    val flow = remember(playlistId) { vm.playlistSongs(playlistId) }
    val songs by flow.collectAsStateWithLifecycle(initialValue = emptyList())
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val listState = rememberLazyListState()
    val scheme = MaterialTheme.colorScheme
    var menu by remember { mutableStateOf(false) }
    var rename by remember { mutableStateOf(false) }
    var confirmDelete by remember { mutableStateOf(false) }
    var selecting by remember { mutableStateOf(false) }
    var selectedIds by remember { mutableStateOf<Set<Long>>(emptySet()) }
    var reordering by rememberSaveable { mutableStateOf(false) }
    var playlistTarget by remember { mutableStateOf<SongEntity?>(null) }
    val selectedSongs = songs.filter { it.mediaId in selectedIds }
    val export = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("audio/x-mpegurl")) { uri ->
        uri?.let { vm.exportPlaylist(playlistId, it) }
    }
    val scope = rememberCoroutineScope()
    val snackbarHostState = remember { SnackbarHostState() }
    val existingIds = remember(songs) { songs.map { it.mediaId }.toSet() }
    var addSongs by remember { mutableStateOf(false) }
    var addedSongs by remember { mutableStateOf<Int?>(null) }
    val removedOneMessage = t("Removed 1 song", "已移除 1 首歌曲")
    val removedFormat = t("Removed %d songs", "已移除 %d 首歌曲")
    val undoLabel = t("Undo", "撤销")

    fun removeWithUndo(target: List<SongEntity>) {
        if (target.isEmpty()) return
        val removed = target.mapNotNull { song ->
            val idx = songs.indexOf(song)
            if (idx >= 0) song to idx else null
        }
        if (removed.isEmpty()) return
        if (target.size == 1) {
            vm.removeFromPlaylist(playlistId, target.first())
        } else {
            vm.removeSongsFromPlaylist(playlistId, target)
        }
        selecting = false
        selectedIds = emptySet()
        val message = if (removed.size == 1) {
            removedOneMessage
        } else {
            String.format(Locale.getDefault(), removedFormat, removed.size)
        }
        scope.launch {
            val result = snackbarHostState.showSnackbar(
                message = message,
                actionLabel = undoLabel,
                duration = SnackbarDuration.Long,
            )
            if (result == SnackbarResult.ActionPerformed) {
                vm.restoreRemovedPlaylistSongs(playlistId, removed)
            }
        }
    }

    BackHandler(enabled = selecting || reordering) {
        selecting = false
        reordering = false
        selectedIds = emptySet()
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (LocalR1Colors.current.pack == "custom") Color.Transparent else scheme.background,
        snackbarHost = { SnackbarHost(snackbarHostState) },
        bottomBar = {},
    ) { _ ->
        Column(Modifier.fillMaxSize()) {
            R1DetailHeroHeader(
                albumId = songs.firstOrNull()?.albumId ?: playlistId,
                kindLabel = t("Playlist", "歌单"),
                title = playlist?.name ?: t("Playlist", "歌单"),
                metaText = "${trackCountLabel(songs.size)} · ${formatDuration(totalDuration(songs))}",
                onBack = {
                    when {
                        selecting -> {
                            selecting = false
                            selectedIds = emptySet()
                        }
                        reordering -> reordering = false
                        else -> onBack()
                    }
                },
                onPlay = { if (songs.isNotEmpty()) vm.playSongs(songs, 0) },
                onShuffle = { if (songs.isNotEmpty()) vm.playSongs(songs.shuffled(), 0) },
                topRightAction = if (!selecting && !reordering) {
                    ({
                        IconButton(onClick = { addSongs = true }, modifier = Modifier.size(40.dp)) {
                            Icon(
                                Icons.Rounded.PlaylistAdd,
                                contentDescription = t("Add songs", "添加歌曲"),
                                tint = Color(0xFFF8F3EE),
                            )
                        }
                    })
                } else {
                    null
                },
                heroTrailingIcons = {
                    if (selecting || reordering) {
                        IconButton(
                            onClick = {
                                selecting = false
                                selectedIds = emptySet()
                                reordering = false
                            },
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                Icons.Rounded.Check,
                                contentDescription = t("Done", "完成"),
                                tint = Color(0xFFF8F3EE),
                                modifier = Modifier.size(21.dp),
                            )
                        }
                    } else {
                        IconButton(
                            onClick = { reordering = true },
                            enabled = songs.isNotEmpty(),
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                Icons.Rounded.SwapVert,
                                contentDescription = t("Reorder", "调整顺序"),
                                tint = Color(0xD9FFFFFF),
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        IconButton(
                            onClick = { selecting = true },
                            enabled = songs.isNotEmpty(),
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                Icons.Rounded.Checklist,
                                contentDescription = t("Select songs", "多选歌曲"),
                                tint = Color(0xD9FFFFFF),
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        R1DropdownMenu(
                            expanded = menu,
                            onExpandedChange = { menu = it },
                            trigger = { toggle ->
                                IconButton(onClick = toggle, modifier = Modifier.size(36.dp)) {
                                    Icon(
                                        Icons.Rounded.MoreVert,
                                        contentDescription = t("More", "更多"),
                                        tint = Color(0xD9FFFFFF),
                                        modifier = Modifier.size(20.dp),
                                    )
                                }
                            },
                        ) {
                            R1MenuItem(
                                text = t("Rename", "重命名"),
                                icon = Icons.Rounded.Edit,
                                onClick = { menu = false; rename = true },
                            )
                            R1MenuItem(
                                text = t("Add songs", "添加歌曲"),
                                icon = Icons.Rounded.PlaylistAdd,
                                onClick = { menu = false; addSongs = true },
                            )
                            R1MenuItem(
                                text = t("Export M3U", "导出 M3U"),
                                icon = Icons.Rounded.FileDownload,
                                onClick = {
                                    menu = false
                                    export.launch("${playlist?.name ?: "playlist"}.m3u")
                                },
                            )
                            R1MenuDivider()
                            R1MenuItem(
                                text = t("Delete", "删除"),
                                icon = Icons.Rounded.Delete,
                                danger = true,
                                onClick = { menu = false; confirmDelete = true },
                            )
                        }
                    }
                },
            )

            if (selecting) {
                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = scheme.surface,
                    contentColor = scheme.onSurface,
                    border = BorderStroke(1.dp, scheme.outline),
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    val allFavorite = selectedSongs.isNotEmpty() &&
                        selectedSongs.all { it.mediaId in favoriteIds }
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 3.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            t("${selectedSongs.size} selected", "已选 ${selectedSongs.size} 首"),
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        IconButton(
                            onClick = {
                                if (selectedSongs.isNotEmpty()) {
                                    vm.setFavorite(selectedSongs.map { it.mediaId }, !allFavorite)
                                }
                            },
                            enabled = selectedSongs.isNotEmpty(),
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                if (allFavorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                                contentDescription = if (allFavorite) {
                                    t("Remove favorite", "取消收藏")
                                } else {
                                    t("Favorite", "收藏")
                                },
                                tint = if (allFavorite) FavoriteRed else LocalContentColor.current,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        IconButton(
                            onClick = { if (selectedSongs.isNotEmpty()) vm.addSongsToQueue(selectedSongs) },
                            enabled = selectedSongs.isNotEmpty(),
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                Icons.Rounded.QueueMusic,
                                contentDescription = t("Add to queue", "加入队列"),
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        IconButton(
                            onClick = { removeWithUndo(selectedSongs) },
                            enabled = selectedSongs.isNotEmpty(),
                            modifier = Modifier.size(36.dp),
                        ) {
                            Icon(
                                Icons.Rounded.Delete,
                                contentDescription = t("Remove selected", "移除所选"),
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        TextButton(
                            onClick = {
                                selectedIds = if (selectedSongs.size == songs.size) {
                                    emptySet()
                                } else {
                                    songs.map { it.mediaId }.toSet()
                                }
                            },
                            contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
                        ) {
                            Text(
                                if (selectedSongs.size == songs.size && songs.isNotEmpty()) {
                                    t("None", "全不选")
                                } else {
                                    t("All", "全选")
                                },
                                fontSize = 12.5.sp,
                            )
                        }
                    }
                }
            } else if (reordering) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        t(
                            "Use the arrows to change the order. Changes save immediately.",
                            "使用箭头调整顺序，修改会立即保存。",
                        ),
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = { reordering = false }) {
                        Text(t("Done", "完成"), fontSize = 12.5.sp)
                    }
                }
            }

            if (songs.isEmpty()) {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .verticalScroll(rememberScrollState()),
                ) {
                    EmptyState(
                        title = t("Nothing here yet", "列表还是空的"),
                        body = t(
                            "Use Add songs to pick tracks from your library.",
                            "点上方「添加歌曲」，从曲库中挑选歌曲吧。",
                        ),
                        action = {
                            Button(onClick = { addSongs = true }) {
                                Text(t("Add songs", "添加歌曲"))
                            }
                        },
                    )
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 2.dp, bottom = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        "${songs.size} ${t("tracks", "首")}" + if (reordering) {
                            " · ${t("Reordering", "调整顺序中")}"
                        } else {
                            ""
                        },
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                    )
                    if (!reordering && !selecting) {
                        TextButton(
                            onClick = { selecting = true },
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                        ) {
                            Text(
                                t("Select", "多选"),
                                fontSize = 12.5.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = scheme.primary,
                            )
                        }
                    }
                }
                Box(Modifier.fillMaxWidth().weight(1f)) {
                    LazyColumn(
                        state = listState,
                        modifier = Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(start = 4.dp, end = 4.dp, bottom = 16.dp),
                    ) {
                        itemsIndexed(songs, key = { _, song -> song.mediaId }) { index, song ->
                            SongRow(
                                song = song,
                                isCurrent = song.mediaId == player.mediaId,
                                isFavorite = song.mediaId in favoriteIds,
                                onToggleFavorite = if (reordering) {
                                    null
                                } else {
                                    { vm.toggleFavorite(song.mediaId) }
                                },
                                onClick = {
                                    when {
                                        selecting -> {
                                            selectedIds = if (song.mediaId in selectedIds) {
                                                selectedIds - song.mediaId
                                            } else {
                                                selectedIds + song.mediaId
                                            }
                                        }
                                        reordering -> Unit
                                        else -> vm.playSongs(songs, index)
                                    }
                                },
                                onAction = { action ->
                                    when (action) {
                                        SongAction.PlayNext -> vm.enqueueNext(song)
                                        SongAction.AddToQueue -> vm.addToQueue(song)
                                        SongAction.AddToPlaylist -> playlistTarget = song
                                        SongAction.EditTags -> onEditTags(song.mediaId)
                                        SongAction.Delete -> vm.requestDeleteSong(song)
                                    }
                                },
                                onRemove = if (reordering || selecting) {
                                    null
                                } else {
                                    { removeWithUndo(listOf(song)) }
                                },
                                subtitle = if (reordering) song.album else null,
                                selectionMode = selecting,
                                selected = song.mediaId in selectedIds,
                                onMoveUp = if (reordering && index > 0) {
                                    { vm.movePlaylistSong(playlistId, index, index - 1) }
                                } else {
                                    null
                                },
                                onMoveDown = if (reordering && index < songs.lastIndex) {
                                    { vm.movePlaylistSong(playlistId, index, index + 1) }
                                } else {
                                    null
                                },
                            )
                        }
                    }
                    if (!selecting && !reordering) {
                        SongListFloatingActions(
                            listState = listState,
                            currentItemIndex = songs.indexOfFirst { it.mediaId == player.mediaId },
                            modifier = Modifier.align(Alignment.BottomEnd).padding(end = 12.dp, bottom = 14.dp),
                        )
                    }
                }
            }
        }
    }

    if (addSongs) {
        AddSongsToPlaylistSheet(
            vm = vm,
            playlistId = playlistId,
            playlistName = playlist?.name.orEmpty(),
            existingIds = existingIds,
            onDismiss = { addSongs = false },
            onAdded = { addedSongs = it },
        )
    }
    val addedCount = addedSongs
    if (addedCount != null) {
        val addedMessage = if (addedCount == 1) {
            t("Added 1 song", "已添加 1 首歌曲")
        } else {
            t("Added $addedCount songs", "已添加 $addedCount 首歌曲")
        }
        LaunchedEffect(addedCount) {
            snackbarHostState.showSnackbar(addedMessage)
            addedSongs = null
        }
    }
    if (rename) {
        TextPromptDialog(
            title = t("Rename playlist", "重命名歌单"),
            initial = playlist?.name.orEmpty(),
            onDismiss = { rename = false },
            onConfirm = {
                vm.renamePlaylist(playlistId, it)
                rename = false
            },
        )
    }
    if (confirmDelete) {
        ConfirmDialog(
            title = t("Delete this playlist?", "删除这个歌单？"),
            body = t("The audio files stay on your phone.", "音频文件仍会保留在手机上。"),
            onDismiss = { confirmDelete = false },
            onConfirm = {
                vm.deletePlaylist(playlistId)
                onBack()
            },
        )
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
fun RoundAction(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    primary: Boolean,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(20.dp))
            .background(
                if (primary) MaterialTheme.colorScheme.primary
                else MaterialTheme.colorScheme.surfaceVariant,
            )
            .alpha(if (enabled) 1f else 0.38f)
            .then(
                if (enabled) {
                    Modifier.liltClickable(pressedScale = 0.95f, onClick = onClick)
                } else {
                    Modifier
                },
            )
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            icon,
            null,
            tint = if (primary) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.size(17.dp),
        )
        Spacer(Modifier.width(5.dp))
        Text(
            label,
            color = if (primary) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}
