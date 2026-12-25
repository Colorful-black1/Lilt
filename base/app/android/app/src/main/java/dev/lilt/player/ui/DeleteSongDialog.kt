package dev.lilt.player.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.RadioButtonDefaults
import androidx.compose.material3.Surface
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.lilt.player.data.SongEntity

@Composable
fun DeleteSongDialog(
    song: SongEntity,
    onDismiss: () -> Unit,
    onConfirmRemove: () -> Unit,
    onConfirmLocal: () -> Unit,
) {
    var deleteLocal by remember(song.mediaId) { mutableStateOf(false) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(t("Delete song", "删除歌曲")) },
        text = {
            Column {
                Text(
                    song.title,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                val meta = listOf(song.artist, song.album)
                    .filter { it.isNotBlank() }
                    .joinToString(" · ")
                if (meta.isNotBlank()) {
                    Text(
                        meta,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Spacer(Modifier.height(14.dp))
                Column {
                    DeleteOptionCard(
                        selected = !deleteLocal,
                        title = t("Keep local file", "保留本地文件"),
                        subtitle = t(
                            "Only removes from library; restore in Settings → Data",
                            "仅从曲库移除，可在设置 → 数据中恢复",
                        ),
                        icon = Icons.Rounded.Folder,
                        accentColor = MaterialTheme.colorScheme.primary,
                        onSelect = { deleteLocal = false },
                    )
                    Spacer(Modifier.height(8.dp))
                    DeleteOptionCard(
                        selected = deleteLocal,
                        title = t("Delete local file", "永久删除文件"),
                        subtitle = t(
                            "Asks the system to delete the audio file from this device",
                            "请求系统删除设备上的音频文件（不可恢复）",
                        ),
                        icon = Icons.Rounded.Delete,
                        accentColor = MaterialTheme.colorScheme.error,
                        onSelect = { deleteLocal = true },
                    )
                }
                Spacer(Modifier.height(10.dp))
                Text(
                    if (deleteLocal) {
                        t(
                            "The local file will be permanently deleted and cannot be recovered. The system will ask you to confirm.",
                            "将永久删除本地文件，无法恢复。确认后系统会再次要求确认。",
                        )
                    } else {
                        t(
                            "The file stays on the device and automatic scans skip it; restore it in Settings → Data.",
                            "不删除本地文件；自动扫描不会再次加入，可在 设置 → 数据 中恢复。",
                        )
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = if (deleteLocal) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
            }
        },
        confirmButton = {
            Button(
                onClick = {
                    if (deleteLocal) onConfirmLocal() else onConfirmRemove()
                },
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (deleteLocal) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.primary
                    },
                    contentColor = if (deleteLocal) {
                        MaterialTheme.colorScheme.onError
                    } else {
                        MaterialTheme.colorScheme.onPrimary
                    },
                ),
            ) {
                Text(
                    if (deleteLocal) {
                        t("Delete local file", "删除本地文件")
                    } else {
                        t("Remove from library", "从曲库移除")
                    },
                )
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}

@Composable
private fun DeleteOptionCard(
    selected: Boolean,
    title: String,
    subtitle: String,
    icon: ImageVector,
    accentColor: Color,
    onSelect: () -> Unit,
) {
    val shape = RoundedCornerShape(14.dp)
    val borderColor = if (selected) accentColor else MaterialTheme.colorScheme.outline
    val bg = if (selected) accentColor.copy(alpha = 0.10f) else Color.Transparent
    Surface(
        shape = shape,
        color = bg,
        border = BorderStroke(if (selected) 1.5.dp else 1.dp, borderColor),
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .clickable(onClick = onSelect),
    ) {
        Row(
            modifier = Modifier.padding(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            RadioButton(
                selected = selected,
                onClick = onSelect,
                colors = RadioButtonDefaults.colors(selectedColor = accentColor),
                modifier = Modifier.size(34.dp),
            )
            Spacer(Modifier.width(6.dp))
            Column(Modifier.weight(1f)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        icon,
                        contentDescription = null,
                        tint = if (selected) accentColor else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        title,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (selected) accentColor else MaterialTheme.colorScheme.onSurface,
                    )
                }
                Spacer(Modifier.height(3.dp))
                Text(
                    subtitle,
                    fontSize = 12.sp,
                    lineHeight = 17.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}
