package dev.lilt.player.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.lilt.player.data.ScanState
import dev.lilt.player.data.SongEntity

@Composable
fun LibraryScanFeedback(
    scan: ScanState,
    onRetry: () -> Unit,
) {
    if (scan !is ScanState.Scanning && scan !is ScanState.Error) return
    // Startup, resume and MediaStore refreshes happen behind the library
    // already on screen. Manual scans and empty-library onboarding keep the
    // progress strip; errors are always shown.
    if (scan is ScanState.Scanning && scan.silent) return
    var showDetails by remember { mutableStateOf(false) }

    Column(Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 8.dp)) {
        Text(
            when (scan) {
                is ScanState.Scanning -> t(
                    "Finding music · ${scan.seen} songs ready",
                    "正在查找音乐 · 已发现 ${scan.seen} 首",
                )
                is ScanState.Error -> if (scan.permissionDenied) t(
                    "Audio access is needed. Allow it in the app's system settings, then retry.",
                    "需要音频访问权限。请在系统应用设置中允许访问，再重试。",
                ) else t(
                    "The scan could not finish. Your existing music and personal data have been kept.",
                    "扫描未能完成，已有音乐和个人数据已保留。",
                )
                else -> ""
            },
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurface,
        )
        if (scan is ScanState.Scanning) {
            Spacer(Modifier.height(8.dp))
            LinearProgressIndicator(Modifier.fillMaxWidth())
            Text(t("You can play the songs already found.", "已发现的歌曲可以先播放。"),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        if (scan is ScanState.Error) {
            FlowRow {
                TextButton(onClick = onRetry) { Text(t("Retry scan", "重新扫描")) }
                TextButton(onClick = { showDetails = true }) { Text(t("Details", "查看详情")) }
            }
        }
    }
    if (showDetails && scan is ScanState.Error) AlertDialog(
        onDismissRequest = { showDetails = false },
        title = { Text(t("Scan details", "扫描详情")) },
        text = { Text(scan.message) },
        confirmButton = { TextButton(onClick = { showDetails = false }) { Text(t("Close", "关闭")) } },
    )
}

@Composable
fun EmptyLibraryGuide(scan: ScanState, onRetry: () -> Unit, onRules: () -> Unit, modifier: Modifier = Modifier) {
    var showDetails by remember { mutableStateOf(false) }
    val foundCount = (scan as? ScanState.Done)?.count ?: 0
    val hiddenByRules = foundCount > 0
    Column(modifier.fillMaxSize().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.Center) {
        EmptyState(
            title = when (scan) {
                is ScanState.Scanning -> t("Finding your music", "正在查找你的音乐")
                is ScanState.Error -> t("The scan could not finish", "扫描未能完成")
                else -> if (hiddenByRules) t("Your music is hidden by folder rules", "音乐被文件夹规则隐藏了")
                    else t("Add your first songs", "添加你的第一首音乐")
            },
            body = when (scan) {
                is ScanState.Scanning -> t(
                    "Reading the device's audio library. Songs appear as they are found; you can keep browsing.",
                    "正在读取设备音频库，发现的歌曲会陆续显示，你可以继续浏览其他页面。",
                )
                is ScanState.Error -> t(
                    "The device's audio library could not be read. Check audio access, view the error details or retry. Your personal data has been kept.",
                    "无法读取设备音频库。请检查音频权限、查看错误详情或重试。个人数据已保留。",
                )
                else -> if (hiddenByRules) t(
                    "The scan found $foundCount songs, but your include and exclude rules hide them. Check folder rules to make your music visible.",
                    "扫描发现了 $foundCount 首歌曲，但被包含与排除规则隐藏。请检查文件夹规则，让音乐重新显示。",
                ) else t(
                    "Copy audio files into this phone's Music folder, then scan again. If music is already on the phone, check the include and exclude rules. Everything stays on this device.",
                    "将音频文件复制到手机的 Music 文件夹，再重新扫描。如果手机上已有音乐，请检查包含与排除规则。所有内容保留在本机。",
                )
            },
            action = {
                Column {
                    if (scan is ScanState.Scanning) {
                        LinearProgressIndicator(Modifier.fillMaxWidth())
                    } else {
                        Button(onClick = onRetry) { Text(t("Scan device", "扫描设备")) }
                    }
                    TextButton(onClick = onRules) { Text(t("Check folder rules", "检查文件夹规则")) }
                    if (scan is ScanState.Error) TextButton(onClick = { showDetails = true }) {
                        Text(t("Error details", "错误详情"))
                    }
                }
            },
        )
    }
    if (showDetails && scan is ScanState.Error) AlertDialog(
        onDismissRequest = { showDetails = false },
        title = { Text(t("Scan details", "扫描详情")) },
        text = { Text(scan.message) },
        confirmButton = { TextButton(onClick = { showDetails = false }) { Text(t("Close", "关闭")) } },
    )
}
