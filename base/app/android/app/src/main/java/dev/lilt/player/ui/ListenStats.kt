package dev.lilt.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.TemporalAdjusters
import java.util.Locale

data class ListenStats(
    val today: Long,
    val week: Long,
    val total: Long,
)

/** Folds daily listening buckets into today, this week (Monday start) and all time. */
fun listenStats(days: Map<String, Long>, today: LocalDate = LocalDate.now()): ListenStats {
    val weekStart = today.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
    var todaySeconds = 0L
    var weekSeconds = 0L
    var totalSeconds = 0L
    days.forEach { (day, seconds) ->
        totalSeconds += seconds
        val date = runCatching { LocalDate.parse(day) }.getOrNull() ?: return@forEach
        if (date == today) todaySeconds += seconds
        if (!date.isBefore(weekStart) && !date.isAfter(today)) weekSeconds += seconds
    }
    return ListenStats(todaySeconds, weekSeconds, totalSeconds)
}

fun formatListenTime(seconds: Long, unit: String, chinese: Boolean): String {
    val minutes = seconds / 60
    val hours = minutes / 60
    val rest = minutes % 60
    return when (unit) {
        "minutes" -> when {
            seconds > 0 && minutes == 0L -> if (chinese) "<1 分钟" else "<1 min"
            chinese -> "$minutes 分钟"
            else -> "$minutes min"
        }
        "hours" -> when {
            seconds > 0 && seconds < 360L -> if (chinese) "<0.1 小时" else "<0.1 h"
            else -> String.format(
                Locale.US,
                if (chinese) "%.1f 小时" else "%.1f h",
                seconds / 3600.0,
            )
        }
        else -> when {
            seconds > 0 && minutes == 0L -> if (chinese) "<1 分钟" else "<1 min"
            hours == 0L -> if (chinese) "$minutes 分钟" else "$minutes min"
            rest == 0L -> if (chinese) "$hours 小时" else "$hours h"
            chinese -> "$hours 小时 $rest 分"
            else -> "$hours h $rest min"
        }
    }
}

fun nextStatsUnit(unit: String): String = when (unit) {
    "auto" -> "minutes"
    "minutes" -> "hours"
    else -> "auto"
}

@Composable
private fun statsUnitLabel(unit: String): String = when (unit) {
    "minutes" -> t("Minutes", "分钟")
    "hours" -> t("Hours", "小时")
    else -> t("Auto", "自动")
}

@Composable
fun ListeningStatsCard(
    stats: ListenStats,
    unit: String,
    onCycleUnit: () -> Unit,
    onOpenLeaderboard: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(22.dp)
    val primary = MaterialTheme.colorScheme.primary
    val chinese = LocalLanguage.current == "zh"
    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(
                Brush.linearGradient(
                    listOf(
                        primary.copy(alpha = 0.22f),
                        MaterialTheme.colorScheme.surface,
                    ),
                ),
            )
            .border(1.dp, primary.copy(alpha = 0.26f), shape)
            .padding(horizontal = 16.dp, vertical = 13.dp),
    ) {
        Column {
            Row(verticalAlignment = Alignment.Top) {
                Column(Modifier.weight(1f)) {
                    Text(
                        t("ALL-TIME LISTENING", "累计听歌"),
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Text(
                        formatListenTime(stats.total, unit, chinese),
                        fontSize = 27.sp,
                        lineHeight = 32.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                }
                TextButton(onClick = onCycleUnit) {
                    Text(statsUnitLabel(unit), style = MaterialTheme.typography.labelLarge)
                }
            }
            Spacer(Modifier.height(6.dp))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                StatsMetric(t("Today", "今日"), formatListenTime(stats.today, unit, chinese))
                StatsMetric(t("This week", "本周"), formatListenTime(stats.week, unit, chinese))
                Spacer(Modifier.weight(1f))
                TextButton(
                    onClick = onOpenLeaderboard,
                    contentPadding = androidx.compose.foundation.layout.PaddingValues(
                        horizontal = 4.dp,
                        vertical = 4.dp,
                    ),
                ) {
                    Text(
                        t("Leaderboard →", "排行榜 →"),
                        style = MaterialTheme.typography.labelMedium,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

@Composable
private fun StatsMetric(label: String, value: String) {
    Column {
        Text(
            label,
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Text(
            value,
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurface,
        )
    }
}

@Composable
fun QuickEntryRow(
    favoriteCount: Int,
    songCount: Int,
    playlistCount: Int,
    folderCount: Int,
    onFavorites: () -> Unit,
    onLibrary: () -> Unit,
    onPlaylists: () -> Unit,
    onFolders: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        QuickEntry(
            icon = Icons.Rounded.Favorite,
            count = favoriteCount,
            label = t("Favorites", "我喜欢"),
            onClick = onFavorites,
            tint = FavoriteRed,
            modifier = Modifier.weight(1f),
        )
        QuickEntry(
            icon = Icons.Rounded.LibraryMusic,
            count = songCount,
            label = t("Library", "曲库"),
            onClick = onLibrary,
            modifier = Modifier.weight(1f),
        )
        QuickEntry(
            icon = Icons.Rounded.QueueMusic,
            count = playlistCount,
            label = t("Playlists", "歌单"),
            onClick = onPlaylists,
            modifier = Modifier.weight(1f),
        )
        QuickEntry(
            icon = Icons.Rounded.Folder,
            count = folderCount,
            label = t("Folders", "文件夹"),
            onClick = onFolders,
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun QuickEntry(
    icon: ImageVector,
    count: Int,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = MaterialTheme.colorScheme.primary,
) {
    val shape = RoundedCornerShape(14.dp)
    Column(
        modifier = modifier
            .clip(shape)
            .background(MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f))
            .clickable(onClick = onClick)
            .padding(vertical = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Icon(
            icon,
            contentDescription = label,
            tint = tint,
            modifier = Modifier.size(19.dp),
        )
        Spacer(Modifier.height(2.dp))
        Text(
            count.toString(),
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurface,
        )
        Text(
            label,
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
        )
    }
}
