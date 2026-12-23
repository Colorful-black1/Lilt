package dev.lilt.player.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.lilt.player.data.SongEntity

@Composable
fun DeleteSongDialog(
    song: SongEntity,
    onDismiss: () -> Unit,
    onConfirmRemove: () -> Unit,
    onConfirmLocal: () -> Unit,
) {
    var deleteFile by remember(song.mediaId) { mutableStateOf(false) }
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
                Spacer(Modifier.height(12.dp))
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { deleteFile = !deleteFile }
                        .padding(vertical = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Checkbox(
                        checked = deleteFile,
                        onCheckedChange = { deleteFile = it },
                    )
                    Text(
                        t("Also delete local file", "同时删除本地文件"),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
                Spacer(Modifier.height(6.dp))
                Text(
                    if (deleteFile) {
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
                    color = if (deleteFile) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                )
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    if (deleteFile) onConfirmLocal() else onConfirmRemove()
                },
            ) {
                Text(
                    if (deleteFile) t("Delete", "删除") else t("Remove", "移除"),
                    color = MaterialTheme.colorScheme.error,
                )
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}
