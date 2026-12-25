package dev.lilt.player.ui

import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.SwapVert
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel

/**
 * Queue contents with the same immediate reorder and remove actions as a
 * playlist. The header Play button starts at the first song; tapping a row
 * starts the queue at that row.
 */
@Suppress("UNUSED_PARAMETER")
@Composable
fun QueueDetailScreen(
    vm: LiltViewModel,
    queueId: Long,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onEditTags: (Long) -> Unit,
) {
    val queues by vm.queues.collectAsStateWithLifecycle()
    val queue = queues.firstOrNull { it.id == queueId }
    val flow = remember(queueId) { vm.queueSongs(queueId) }
    val songs by flow.collectAsStateWithLifecycle(initialValue = emptyList())
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val activeQueueId by vm.activeQueueId.collectAsStateWithLifecycle()
    val listState = rememberLazyListState()
    val scheme = MaterialTheme.colorScheme
    var reordering by rememberSaveable { mutableStateOf(false) }
    var menu by remember { mutableStateOf(false) }
    var rename by remember { mutableStateOf(false) }
    var confirmDelete by remember { mutableStateOf(false) }
    var playlistTarget by remember { mutableStateOf<dev.lilt.player.data.SongEntity?>(null) }

    val export = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("audio/x-mpegurl")) { uri ->
        uri?.let { vm.exportQueue(queueId, it) }
    }

    BackHandler(enabled = reordering) {
        reordering = false
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (LocalR1Colors.current.pack == "custom") Color.Transparent else scheme.background,
        bottomBar = {},
    ) { _ ->
        Column(Modifier.fillMaxSize()) {
            R1DetailHeroHeader(
                albumId = songs.firstOrNull()?.albumId ?: queueId,
                kindLabel = t("Queue", "队列"),
                title = queue?.name ?: t("Queue", "队列"),
                metaText = "${trackCountLabel(songs.size)} · ${
                    if (queueId == activeQueueId) {
                        t("Active queue", "当前队列")
                    } else {
                        t("Saved queue", "已保存队列")
                    }
                }",
                onBack = { if (reordering) reordering = false else onBack() },
                onPlay = { if (songs.isNotEmpty()) vm.playQueueAt(queueId, 0) },
                onShuffle = { if (songs.isNotEmpty()) vm.playSongs(songs.shuffled(), 0, queueId) },
                heroTrailingIcons = {
                    if (reordering) {
                        IconButton(
                            onClick = { reordering = false },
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
                                text = t("Rename queue", "重命名队列"),
                                icon = Icons.Rounded.Edit,
                                onClick = { menu = false; rename = true },
                            )
                            R1MenuItem(
                                text = t("Export M3U", "导出 M3U"),
                                icon = Icons.Rounded.FileDownload,
                                onClick = {
                                    menu = false
                                    export.launch("${queue?.name ?: "queue"}.m3u")
                                },
                            )
                            R1MenuDivider()
                            R1MenuItem(
                                text = t("Delete queue", "删除队列"),
                                icon = Icons.Rounded.Delete,
                                danger = true,
                                onClick = { menu = false; confirmDelete = true },
                            )
                        }
                    }
                },
            )

            if (reordering) {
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
                        title = t("This queue is empty", "这个队列是空的"),
                        body = t(
                            "Play songs or add tracks to your playback queue first.",
                            "先播放歌曲或把歌曲加入播放队列。",
                        ),
                    )
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 8.dp, bottom = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        trackCountLabel(songs.size),
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(
                        onClick = { reordering = !reordering },
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                    ) {
                        Text(
                            if (reordering) t("Done", "完成") else t("Reorder", "调整顺序"),
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.primary,
                        )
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
                                    if (!reordering) vm.playQueueAt(queueId, index)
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
                                onRemove = if (reordering) {
                                    null
                                } else {
                                    { vm.removeQueueSong(queueId, song.mediaId) }
                                },
                                subtitle = if (reordering) song.album else null,
                                onMoveUp = if (reordering && index > 0) {
                                    { vm.moveQueueSong(queueId, index, index - 1) }
                                } else {
                                    null
                                },
                                onMoveDown = if (reordering && index < songs.lastIndex) {
                                    { vm.moveQueueSong(queueId, index, index + 1) }
                                } else {
                                    null
                                },
                                showQuickQueue = false,
                            )
                        }
                    }
                    if (!reordering) {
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

    if (rename) {
        TextPromptDialog(
            title = t("Rename queue", "重命名队列"),
            initial = queue?.name.orEmpty(),
            onDismiss = { rename = false },
            onConfirm = {
                vm.renameQueue(queueId, it)
                rename = false
            },
        )
    }
    if (confirmDelete) {
        ConfirmDialog(
            title = t("Delete this queue?", "删除这个队列？"),
            body = t("Songs are not deleted from your library.", "不会从曲库中删除歌曲。"),
            onDismiss = { confirmDelete = false },
            onConfirm = {
                vm.deleteQueue(queueId)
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
