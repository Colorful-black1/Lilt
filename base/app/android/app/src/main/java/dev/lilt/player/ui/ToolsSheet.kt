package dev.lilt.player.ui

import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.widget.Toast
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BookmarkAdd
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.MyLocation
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.StopCircle
import androidx.compose.material.icons.rounded.Tag
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.PlayerUiState
import dev.lilt.player.data.SongEntity

/**
 * R1 playback tools sheet: aggregates every legacy overflow item and playback
 * toggle into one grouped bottom sheet backed by real ViewModel actions.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ToolsSheet(
    vm: LiltViewModel,
    state: PlayerUiState,
    currentSong: SongEntity?,
    onDismiss: () -> Unit,
    onOpenLyricsView: () -> Unit,
    onOpenLyricsEdit: () -> Unit,
    onOpenLyricsSearch: () -> Unit,
    onOpenTags: () -> Unit,
    onOpenEqualizer: () -> Unit,
    onOpenQuarkFinder: () -> Unit,
    onRequestAddBookmark: () -> Unit,
    onRequestSaveQueue: () -> Unit,
    onRequestAddToPlaylist: () -> Unit,
    onRequestSpeed: () -> Unit,
    onRequestSleep: () -> Unit,
) {
    val context = LocalContext.current
    val speed by vm.playbackSpeed.collectAsStateWithLifecycle()
    val sleep by vm.sleep.collectAsStateWithLifecycle()
    val abLoop by vm.abLoop.collectAsStateWithLifecycle()
    val stopAfter by vm.stopAfter.collectAsStateWithLifecycle()
    val floating by vm.floatingLyrics.collectAsStateWithLifecycle()
    val eqUi by vm.eq.collectAsStateWithLifecycle()

    val toastOverlayPermission = t(
        "Allow display over other apps first, then toggle floating lyrics again.",
        "请先允许显示在其他应用上层，然后再次打开悬浮歌词开关。",
    )
    val onText = t("On", "开")
    val offText = t("Off", "关")
    val tracksUnit = t(" songs", " 首")
    val setBHint = t("set B", "待设 B")
    val afterTrackLabel = t("After track", "曲后停")

    val aMs = abLoop.startMs
    val bMs = abLoop.endMs
    val abSummary = when {
        aMs != null && bMs != null -> "A-B ${formatDuration(aMs)} – ${formatDuration(bMs)}"
        aMs != null -> "A ${formatDuration(aMs)} · $setBHint"
        else -> ""
    }
    val sleepTrailing = if (sleep.active) {
        when {
            sleep.mode == "tracks" -> "${sleep.tracksLeft}$tracksUnit"
            sleep.pendingStop -> afterTrackLabel
            else -> formatDuration(sleep.remainingMs.coerceAtLeast(0L))
        }
    } else {
        null
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = MaterialTheme.colorScheme.surface,
        contentColor = MaterialTheme.colorScheme.onSurface,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(bottom = 14.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 20.dp, end = 12.dp, top = 2.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    Text(
                        text = t("Playback tools", "音效与工具"),
                        fontSize = 18.sp,
                        lineHeight = 24.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                    )
                    if (currentSong != null) {
                        Text(
                            text = currentSong.title,
                            fontSize = 12.sp,
                            lineHeight = 17.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                IconButton(onClick = onDismiss, modifier = Modifier.size(36.dp)) {
                    Icon(
                        Icons.Rounded.Close,
                        contentDescription = t("Close", "关闭"),
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(20.dp),
                    )
                }
            }

            ToolSectionHeader(t("Sound & playback", "声音与播放"))
            ToolRow(
                title = t("Equalizer", "均衡器"),
                icon = Icons.Rounded.Equalizer,
                active = eqUi.profile.enabled,
                trailing = {
                    Text(
                        text = if (eqUi.profile.enabled) onText else offText,
                        color = MaterialTheme.colorScheme.primary,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                    )
                },
                onClick = { onDismiss(); onOpenEqualizer() },
            )
            ToolRow(
                title = t("Playback speed", "播放速度"),
                icon = Icons.Rounded.Speed,
                active = speed != 1f,
                trailing = {
                    Text(
                        text = "%.2f×".format(speed),
                        color = MaterialTheme.colorScheme.primary,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                    )
                },
                onClick = { onDismiss(); onRequestSpeed() },
            )
            ToolRow(
                title = t("Sleep timer", "睡眠定时"),
                icon = Icons.Rounded.Timer,
                active = sleep.active,
                trailing = if (sleepTrailing != null) {
                    { Text(text = sleepTrailing, color = MaterialTheme.colorScheme.primary, fontSize = 12.sp, fontWeight = FontWeight.Medium) }
                } else {
                    null
                },
                onClick = { onDismiss(); onRequestSleep() },
            )

            ToolSectionHeader(t("Loops & stops", "循环与停止"))
            ToolRow(
                title = if (aMs != null) {
                    t("Move A to here", "将 A 移到当前位置")
                } else {
                    t("Set A for A-B loop", "设置 A-B 循环的 A 点")
                },
                sub = if (abSummary.isBlank()) null else abSummary,
                icon = Icons.Rounded.Repeat,
                enabled = currentSong != null,
                active = aMs != null,
                onClick = { vm.markAbStart(); onDismiss() },
            )
            ToolRow(
                title = t("Set B for A-B loop", "设置 A-B 循环的 B 点"),
                icon = Icons.Rounded.MyLocation,
                enabled = aMs != null,
                active = aMs != null && bMs == null,
                onClick = { vm.markAbEnd(); onDismiss() },
            )
            if (abLoop.active || aMs != null) {
                ToolRow(
                    title = t("Clear A-B loop", "清除 A-B 循环"),
                    icon = Icons.Rounded.Close,
                    active = true,
                    onClick = { vm.clearAbLoop(); onDismiss() },
                )
            }
            ToolSwitchRow(
                title = t("Stop after this song", "本曲结束后停止"),
                sub = if (stopAfter) {
                    t("Pause when current track ends", "当前曲目播完后暂停")
                } else {
                    null
                },
                icon = Icons.Rounded.StopCircle,
                checked = stopAfter,
                onToggle = { next -> if (next != stopAfter) vm.toggleStopAfter() },
            )

            ToolSectionHeader(t("Lyrics & bookmarks", "歌词与书签"))
            ToolRow(
                title = t("Lyrics", "歌词"),
                icon = Icons.Rounded.Lyrics,
                enabled = currentSong != null,
                onClick = { onDismiss(); onOpenLyricsView() },
            )
            ToolRow(
                title = t("Edit lyrics", "编辑歌词"),
                icon = Icons.Rounded.Edit,
                enabled = currentSong != null,
                onClick = { onDismiss(); onOpenLyricsEdit() },
            )
            ToolRow(
                title = t("Lyrics search", "歌词搜索"),
                icon = Icons.Rounded.Search,
                enabled = currentSong != null,
                onClick = { onDismiss(); onOpenLyricsSearch() },
            )
            ToolRow(
                title = t("Add bookmark", "添加书签"),
                sub = formatDuration(state.positionMs),
                icon = Icons.Rounded.BookmarkAdd,
                enabled = currentSong != null,
                onClick = { onDismiss(); onRequestAddBookmark() },
            )
            ToolSwitchRow(
                title = t("Floating lyrics", "悬浮歌词"),
                icon = Icons.Rounded.Lyrics,
                checked = floating,
                onToggle = { enable ->
                    if (enable && !Settings.canDrawOverlays(context)) {
                        runCatching {
                            context.startActivity(
                                Intent(
                                    Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                                    Uri.parse("package:${context.packageName}"),
                                ),
                            )
                        }
                        Toast.makeText(context, toastOverlayPermission, Toast.LENGTH_SHORT).show()
                    } else {
                        vm.setFloatingLyrics(enable)
                    }
                },
            )

            ToolSectionHeader(t("Queues, playlists & tags", "队列、歌单与标签"))
            ToolRow(
                title = t("Save as named queue", "存为命名队列"),
                sub = if (state.itemCount > 0) {
                    "${state.itemCount} ${t("tracks", "首")}"
                } else {
                    null
                },
                icon = Icons.Rounded.QueueMusic,
                enabled = state.itemCount > 0,
                onClick = { onDismiss(); onRequestSaveQueue() },
            )
            ToolRow(
                title = t("Add to playlist", "加入歌单"),
                icon = Icons.Rounded.PlaylistAdd,
                enabled = currentSong != null,
                onClick = { onDismiss(); onRequestAddToPlaylist() },
            )
            ToolRow(
                title = t("Edit tags", "编辑标签"),
                icon = Icons.Rounded.Tag,
                enabled = currentSong != null,
                onClick = { onDismiss(); onOpenTags() },
            )
            ToolRow(
                title = t("Get Quark netdisk link", "夸克网盘链接"),
                sub = t("Local resolve / online finder", "本地解析 / 在线找歌"),
                icon = Icons.Rounded.Link,
                onClick = { onDismiss(); onOpenQuarkFinder() },
            )

            ToolSectionHeader(t("Danger zone", "危险操作"))
            ToolRow(
                title = t("Delete", "删除歌曲"),
                icon = Icons.Rounded.Delete,
                enabled = currentSong != null,
                danger = true,
                onClick = {
                    onDismiss()
                    currentSong?.let { vm.requestDeleteSong(it) }
                },
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.End,
            ) {
                OutlinedButton(
                    onClick = onDismiss,
                    modifier = Modifier.height(38.dp),
                    contentPadding = PaddingValues(horizontal = 20.dp, vertical = 0.dp),
                ) {
                    Text(text = t("Close", "关闭"), fontSize = 13.sp)
                }
            }
        }
    }
}

@Composable
private fun ToolSectionHeader(text: String) {
    Text(
        text = text,
        fontSize = 12.sp,
        lineHeight = 17.sp,
        fontWeight = FontWeight.SemiBold,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(start = 20.dp, end = 20.dp, top = 12.dp, bottom = 4.dp),
    )
}

@Composable
private fun ToolRow(
    title: String,
    sub: String? = null,
    icon: ImageVector,
    enabled: Boolean = true,
    danger: Boolean = false,
    active: Boolean = false,
    trailing: (@Composable () -> Unit)? = null,
    onClick: () -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    val iconTint = when {
        !enabled -> scheme.onSurfaceVariant.copy(alpha = 0.38f)
        danger -> scheme.error
        active -> scheme.primary
        else -> scheme.onSurfaceVariant
    }
    val titleColor = when {
        !enabled -> scheme.onSurface.copy(alpha = 0.42f)
        danger -> scheme.error
        else -> scheme.onSurface
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 50.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = iconTint,
            modifier = Modifier.size(22.dp),
        )
        Spacer(Modifier.width(14.dp))
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                fontSize = 14.sp,
                lineHeight = 19.sp,
                color = titleColor,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!sub.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = sub,
                    fontSize = 11.5.sp,
                    lineHeight = 15.sp,
                    color = scheme.onSurfaceVariant.copy(alpha = if (enabled) 1f else 0.6f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (trailing != null) {
            Spacer(Modifier.width(10.dp))
            trailing()
        } else {
            Spacer(Modifier.width(10.dp))
            Icon(
                Icons.Rounded.KeyboardArrowRight,
                contentDescription = null,
                tint = scheme.onSurfaceVariant.copy(alpha = if (enabled) 0.55f else 0.28f),
                modifier = Modifier.size(20.dp),
            )
        }
    }
}

@Composable
private fun ToolSwitchRow(
    title: String,
    sub: String? = null,
    checked: Boolean,
    onToggle: (Boolean) -> Unit,
    icon: ImageVector,
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 50.dp)
            .clip(RoundedCornerShape(8.dp))
            .clickable { onToggle(!checked) }
            .padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = if (checked) scheme.primary else scheme.onSurfaceVariant,
            modifier = Modifier.size(22.dp),
        )
        Spacer(Modifier.width(14.dp))
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                fontSize = 14.sp,
                lineHeight = 19.sp,
                color = scheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!sub.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = sub,
                    fontSize = 11.5.sp,
                    lineHeight = 15.sp,
                    color = scheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Spacer(Modifier.width(12.dp))
        Switch(
            checked = checked,
            onCheckedChange = onToggle,
            colors = SwitchDefaults.colors(
                checkedTrackColor = scheme.primary,
                checkedThumbColor = scheme.onPrimary,
            ),
        )
    }
}
