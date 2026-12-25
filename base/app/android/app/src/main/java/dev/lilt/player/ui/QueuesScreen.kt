package dev.lilt.player.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material.icons.rounded.FileUpload
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.QueueSummary

@Composable
fun QueuesScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenQueue: (Long) -> Unit,
) {
    R1QueuesHubScreen(
        vm = vm,
        onBack = onBack,
        onOpenQueue = onOpenQueue,
    )
}

@Composable
fun R1QueuesHubScreen(
    vm: LiltViewModel,
    onBack: (() -> Unit)? = null,
    onOpenQueue: (Long) -> Unit,
) {
    val queues by vm.queues.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val allSongs by vm.allSongs.collectAsStateWithLifecycle()
    val songs by vm.songs.collectAsStateWithLifecycle()
    val active by vm.activeQueueId.collectAsStateWithLifecycle()
    val conflict by vm.queueConflict.collectAsStateWithLifecycle()
    val rememberPositions by vm.rememberQueuePositions.collectAsStateWithLifecycle()

    val r1 = LocalR1Colors.current
    val scheme = MaterialTheme.colorScheme
    val zh = LocalLanguage.current == "zh"

    var seg by rememberSaveable { mutableStateOf("live") }
    var showSavePrompt by remember { mutableStateOf(false) }
    var showQueueSheet by remember { mutableStateOf(false) }
    var showImportPrompt by remember { mutableStateOf(false) }
    var pendingImportName by remember { mutableStateOf<String?>(null) }
    var renameTarget by remember { mutableStateOf<QueueSummary?>(null) }
    var deleteTarget by remember { mutableStateOf<QueueSummary?>(null) }
    var exportTarget by remember { mutableStateOf<QueueSummary?>(null) }

    val exportLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("audio/x-mpegurl"),
    ) { uri ->
        val target = exportTarget
        if (uri != null && target != null) vm.exportQueue(target.id, uri)
        exportTarget = null
    }
    val importLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val name = pendingImportName?.takeIf { it.isNotBlank() }
        pendingImportName = null
        if (uri != null) {
            val fallback = uri.lastPathSegment
                ?.substringAfterLast('/')
                ?.substringBeforeLast('.')
                ?.takeIf { it.isNotBlank() }
                ?: "Imported queue"
            vm.importQueue(uri, name ?: fallback)
        }
    }

    val songsById = remember(allSongs, songs) { (allSongs + songs).associateBy { it.mediaId } }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (r1.pack == "custom") Color.Transparent else scheme.background,
        bottomBar = {},
    ) { inner ->
        Column(Modifier.fillMaxSize().padding(inner)) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = if (onBack != null) 6.dp else 20.dp, end = 10.dp, top = 6.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (onBack != null) {
                    IconButton(onClick = onBack) {
                        Icon(Icons.Rounded.ArrowBack, contentDescription = t("Back", "返回"))
                    }
                }
                Column(Modifier.weight(1f)) {
                    Text(
                        t("Queues", "队列"),
                        fontSize = 28.sp,
                        lineHeight = 33.sp,
                        fontWeight = FontWeight.Bold,
                        color = scheme.onBackground,
                    )
                    Text(
                        if (zh) "已使用 ${queues.size}/20 个命名队列" else "${queues.size} of 20 named queues used",
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant,
                    )
                }
                IconButton(onClick = { showImportPrompt = true }) {
                    Icon(
                        Icons.Rounded.FileUpload,
                        contentDescription = t("Import M3U", "导入 M3U"),
                        tint = scheme.onSurface,
                    )
                }
                IconButton(onClick = { showSavePrompt = true }) {
                    Icon(
                        Icons.Rounded.Add,
                        contentDescription = t("Save current queue", "存为命名队列"),
                        tint = scheme.onSurface,
                    )
                }
            }

            Surface(
                shape = RoundedCornerShape(24.dp),
                color = scheme.surfaceVariant,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp),
            ) {
                Row(Modifier.fillMaxWidth().padding(3.dp)) {
                    listOf(
                        "live" to "${t("Current queue", "当前队列")} (${player.itemCount})",
                        "named" to "${t("Named", "命名队列")} (${queues.size}/20)",
                    ).forEach { (value, label) ->
                        val selected = seg == value
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(999.dp))
                                .background(if (selected) r1.accentSoft else Color.Transparent)
                                .clickable { seg = value }
                                .padding(vertical = 8.dp, horizontal = 6.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                label,
                                fontSize = 13.sp,
                                fontWeight = if (selected) FontWeight.Bold else FontWeight.SemiBold,
                                color = if (selected) scheme.primary else scheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }

            if (seg == "live") {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 10.dp, top = 4.dp, bottom = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        if (zh) "当前队列 ${player.itemCount} 首" else "${player.itemCount} tracks in live queue",
                        fontSize = 12.sp,
                        color = scheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(
                        onClick = { showSavePrompt = true },
                        enabled = player.itemCount > 0,
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                    ) {
                        Text(t("Save as queue", "存为队列"), fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold)
                    }
                    TextButton(
                        onClick = { showQueueSheet = true },
                        enabled = player.itemCount > 0,
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                    ) {
                        Text(t("Sheet", "弹层编辑"), fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold)
                    }
                }

                val liveItems = remember(player.queueIds, songsById) {
                    player.queueIds.mapIndexedNotNull { idx, id ->
                        songsById[id]?.let { song -> Triple(idx, id, song) }
                    }
                }

                Box(Modifier.fillMaxWidth().weight(1f)) {
                    if (player.queueIds.isEmpty() || liveItems.isEmpty()) {
                        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
                            EmptyState(
                                title = t("The queue is empty", "队列为空"),
                                body = t("Play a song to build a queue.", "播放一首歌来建立队列。"),
                            )
                        }
                    } else {
                        LazyColumn(
                            modifier = Modifier.fillMaxSize(),
                            contentPadding = PaddingValues(top = 2.dp, bottom = 16.dp),
                        ) {
                            items(liveItems, key = { (idx, id, _) -> "$idx-$id" }) { (originalIdx, _, song) ->
                                val isCur = originalIdx == player.index
                                Surface(
                                    shape = RoundedCornerShape(20.dp),
                                    color = if (isCur) r1.accentSoft else scheme.surface,
                                    contentColor = scheme.onSurface,
                                    border = BorderStroke(1.dp, if (isCur) scheme.primary else scheme.outline),
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 16.dp, vertical = 4.dp),
                                ) {
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clickable { vm.playQueueIndex(originalIdx) }
                                            .padding(start = 12.dp, end = 6.dp, top = 9.dp, bottom = 9.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        AlbumArt(
                                            albumId = song.albumId,
                                            modifier = Modifier.size(42.dp),
                                            corner = 10.dp,
                                        )
                                        Spacer(Modifier.width(10.dp))
                                        Column(Modifier.weight(1f)) {
                                            Text(
                                                song.title,
                                                fontSize = 13.5.sp,
                                                fontWeight = if (isCur) FontWeight.Bold else FontWeight.Medium,
                                                color = if (isCur) scheme.primary else scheme.onSurface,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                            Spacer(Modifier.height(2.dp))
                                            Text(
                                                song.artist,
                                                fontSize = 11.5.sp,
                                                color = scheme.onSurfaceVariant,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        IconButton(
                                            onClick = { vm.removeCurrentQueueItem(originalIdx) },
                                            modifier = Modifier.size(34.dp),
                                        ) {
                                            Icon(
                                                Icons.Rounded.Close,
                                                contentDescription = t("Remove", "移除"),
                                                tint = scheme.onSurfaceVariant,
                                                modifier = Modifier.size(17.dp),
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxWidth().weight(1f),
                    contentPadding = PaddingValues(top = 8.dp, bottom = 16.dp),
                ) {
                    item(key = "named-summary") {
                        R1Card(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp),
                            corner = 20.dp,
                        ) {
                            Column(Modifier.fillMaxWidth().padding(16.dp)) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text(
                                        if (zh) "命名队列 ${queues.size}/20" else "Named queues ${queues.size}/20",
                                        fontSize = 13.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = scheme.onSurface,
                                        modifier = Modifier.weight(1f),
                                    )
                                    Box(
                                        modifier = Modifier
                                            .clip(RoundedCornerShape(999.dp))
                                            .background(r1.accentSoft)
                                            .padding(horizontal = 8.dp, vertical = 2.dp),
                                    ) {
                                        Text(
                                            "MAX 20",
                                            fontSize = 10.5.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = scheme.primary,
                                        )
                                    }
                                }
                                Spacer(Modifier.height(6.dp))
                                val conflictText = if (conflict == "merge") {
                                    if (zh) "合并" else "Merge"
                                } else {
                                    if (zh) "替换" else "Replace"
                                }
                                val positionText = if (rememberPositions) {
                                    if (zh) "每个队列记忆续播位置。" else "Positions are remembered."
                                } else {
                                    if (zh) "每次从第一首开始。" else "Starts from song 1."
                                }
                                Text(
                                    if (zh) {
                                        "同名时：$conflictText。$positionText"
                                    } else {
                                        "Same name: $conflictText. $positionText"
                                    },
                                    fontSize = 12.sp,
                                    lineHeight = 17.sp,
                                    color = scheme.onSurfaceVariant,
                                )
                                Spacer(Modifier.height(12.dp))
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    QueueActionPill(
                                        label = t("Save current", "保存当前队列"),
                                        icon = Icons.Rounded.Add,
                                        primary = true,
                                        enabled = player.itemCount > 0,
                                        onClick = { showSavePrompt = true },
                                    )
                                    QueueActionPill(
                                        label = t("Import M3U", "导入 M3U"),
                                        icon = Icons.Rounded.FileUpload,
                                        primary = false,
                                        enabled = true,
                                        onClick = { showImportPrompt = true },
                                    )
                                }
                            }
                        }
                    }

                    if (queues.isEmpty()) {
                        item(key = "named-empty") {
                            EmptyState(
                                title = t("No queues yet", "还没有队列"),
                                body = t(
                                    "A queue is a snapshot of what you are playing. Save one before changing direction.",
                                    "队列是当前播放内容的快照。换方向之前，先存一个。",
                                ),
                            )
                        }
                    } else {
                        items(queues, key = { it.id }) { queue ->
                            val isActive = queue.id == active && player.itemCount > 0
                            R1Card(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp, vertical = 5.dp),
                                corner = 20.dp,
                                onClick = { onOpenQueue(queue.id) },
                            ) {
                                Column(Modifier.fillMaxWidth().padding(13.dp)) {
                                    Row(verticalAlignment = Alignment.Top) {
                                        Column(Modifier.weight(1f)) {
                                            Row(verticalAlignment = Alignment.CenterVertically) {
                                                if (isActive) {
                                                    Box(
                                                        modifier = Modifier
                                                            .clip(RoundedCornerShape(4.dp))
                                                            .background(scheme.primary)
                                                            .padding(horizontal = 5.dp, vertical = 1.dp),
                                                    ) {
                                                        Text(
                                                            "PLAYING",
                                                            fontSize = 9.sp,
                                                            fontWeight = FontWeight.Bold,
                                                            color = scheme.onPrimary,
                                                        )
                                                    }
                                                    Spacer(Modifier.width(6.dp))
                                                }
                                                Text(
                                                    queue.name,
                                                    fontSize = 13.5.sp,
                                                    fontWeight = FontWeight.Bold,
                                                    color = if (isActive) scheme.primary else scheme.onSurface,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                    modifier = Modifier.weight(1f, fill = false),
                                                )
                                            }
                                            Spacer(Modifier.height(4.dp))
                                            val countText = trackCountLabel(queue.songCount)
                                            val resumeText = if (rememberPositions && queue.lastPositionMs > 0L) {
                                                " · ${t("resume", "续播")} ${formatDuration(queue.lastPositionMs)}"
                                            } else {
                                                ""
                                            }
                                            Text(
                                                "$countText$resumeText",
                                                fontSize = 12.sp,
                                                color = scheme.onSurfaceVariant,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }

                                        var menuOpen by remember { mutableStateOf(false) }
                                        R1DropdownMenu(
                                            expanded = menuOpen,
                                            onExpandedChange = { menuOpen = it },
                                            trigger = { toggle ->
                                                IconButton(
                                                    onClick = toggle,
                                                    modifier = Modifier.size(32.dp),
                                                ) {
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
                                                text = t("Rename", "重命名"),
                                                icon = Icons.Rounded.Edit,
                                                onClick = {
                                                    menuOpen = false
                                                    renameTarget = queue
                                                },
                                            )
                                            R1MenuItem(
                                                text = t("Export M3U", "导出 M3U"),
                                                icon = Icons.Rounded.FileDownload,
                                                onClick = {
                                                    menuOpen = false
                                                    exportTarget = queue
                                                    exportLauncher.launch("${queue.name}.m3u")
                                                },
                                            )
                                            R1MenuItem(
                                                text = t("Delete", "删除"),
                                                icon = Icons.Rounded.Delete,
                                                danger = true,
                                                onClick = {
                                                    menuOpen = false
                                                    deleteTarget = queue
                                                },
                                            )
                                        }
                                    }

                                    Row(
                                        modifier = Modifier.padding(top = 10.dp),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        QueueSmallPill(
                                            label = t("Play", "播放"),
                                            icon = Icons.Rounded.PlayArrow,
                                            primary = true,
                                            onClick = { vm.playQueue(queue.id) },
                                        )
                                        QueueSmallPill(
                                            label = t("View queue", "查看队列"),
                                            icon = null,
                                            primary = false,
                                            onClick = { onOpenQueue(queue.id) },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (showSavePrompt) {
        TextPromptDialog(
            title = t("Save current queue", "存为命名队列"),
            initial = "",
            label = t("Queue name", "队列名称"),
            confirm = t("Save", "保存"),
            onDismiss = { showSavePrompt = false },
            onConfirm = {
                vm.saveCurrentQueue(it)
                showSavePrompt = false
            },
        )
    }
    if (showImportPrompt) {
        TextPromptDialog(
            title = t("Import M3U queue", "导入 M3U 队列"),
            initial = "",
            label = t("Queue name", "队列名称"),
            confirm = t("Import", "导入"),
            onDismiss = { showImportPrompt = false },
            onConfirm = { name ->
                showImportPrompt = false
                pendingImportName = name
                importLauncher.launch(arrayOf("audio/x-mpegurl", "audio/mpegurl", "text/plain", "*/*"))
            },
        )
    }
    renameTarget?.let { target ->
        TextPromptDialog(
            title = t("Rename queue", "重命名队列"),
            initial = target.name,
            onDismiss = { renameTarget = null },
            onConfirm = {
                vm.renameQueue(target.id, it)
                renameTarget = null
            },
        )
    }
    deleteTarget?.let { target ->
        ConfirmDialog(
            title = t("Delete this queue?", "删除这个队列？"),
            body = t("Songs are not deleted from your library.", "不会从曲库中删除歌曲。"),
            onDismiss = { deleteTarget = null },
            onConfirm = { vm.deleteQueue(target.id) },
        )
    }
    if (showQueueSheet) {
        QueueSheet(
            state = player,
            songsById = songsById,
            onDismiss = { showQueueSheet = false },
            onPlayIndex = { vm.playQueueIndex(it) },
            onMove = { from, to -> vm.moveCurrentQueueItem(from, to) },
            onRemove = { vm.removeCurrentQueueItem(it) },
            onSaveQueue = {
                showQueueSheet = false
                showSavePrompt = true
            },
            onOpenQueues = {
                showQueueSheet = false
                seg = "named"
            },
        )
    }
}

@Composable
private fun QueueActionPill(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    primary: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .height(36.dp)
            .clip(RoundedCornerShape(999.dp))
            .background(if (primary) scheme.primary else scheme.surfaceVariant)
            .liltClickable(pressedScale = 0.96f, enabled = enabled, onClick = onClick)
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            icon,
            contentDescription = null,
            tint = if (primary) scheme.onPrimary else scheme.onSurface,
            modifier = Modifier.size(17.dp),
        )
        Spacer(Modifier.width(5.dp))
        Text(
            label,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (primary) scheme.onPrimary else scheme.onSurface,
        )
    }
}

@Composable
private fun QueueSmallPill(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector?,
    primary: Boolean,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .height(34.dp)
            .clip(RoundedCornerShape(999.dp))
            .background(if (primary) scheme.primary else scheme.surfaceVariant)
            .clickable(onClick = onClick)
            .padding(horizontal = 15.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) {
            Icon(
                icon,
                contentDescription = null,
                tint = if (primary) scheme.onPrimary else scheme.onSurface,
                modifier = Modifier.size(16.dp),
            )
            Spacer(Modifier.width(4.dp))
        }
        Text(
            label,
            fontSize = 12.5.sp,
            fontWeight = FontWeight.SemiBold,
            color = if (primary) scheme.onPrimary else scheme.onSurface,
        )
    }
}
