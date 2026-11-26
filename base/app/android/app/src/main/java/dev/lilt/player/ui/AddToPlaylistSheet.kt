package dev.lilt.player.ui

import android.widget.Toast
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity

/**
 * KuGou-style “add to” sheet used by the player, song menus and batch
 * selection. Favourites and playlists can be chosen together; every selected
 * playlist receives the whole batch. Duplicate rows are ignored by the
 * repository, so tapping confirm twice is safe.
 */
@Composable
fun AddToPlaylistSheet(
    vm: LiltViewModel,
    songs: List<SongEntity>,
    onDismiss: () -> Unit,
) {
    if (songs.isEmpty()) {
        onDismiss()
        return
    }
    val context = LocalContext.current
    val playlists by vm.playlists.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val mediaIds = remember(songs) { songs.map { it.mediaId } }
    val matches by produceState(emptyMap<Long, Int>(), mediaIds) {
        value = vm.playlistMatches(mediaIds)
    }
    var selected by remember(mediaIds) { mutableStateOf(emptySet<Long>()) }
    var favorite by remember(mediaIds) {
        mutableStateOf(mediaIds.isNotEmpty() && mediaIds.all { it in favoriteIds })
    }
    var showCreate by remember { mutableStateOf(false) }
    val isZh = LocalLanguage.current == "zh"
    val playlistCreatedMessage = t("Playlist created", "歌单已创建")

    AlertDialog(
        onDismissRequest = onDismiss,
        title = {
            Text(
                if (songs.size == 1) {
                    t("Add to", "添加到")
                } else {
                    t("Add ${songs.size} songs to", "将 ${songs.size} 首歌曲添加到")
                },
            )
        },
        text = {
            Column(Modifier.heightIn(max = 520.dp)) {
                Text(
                    t("Choose one or more playlists.", "可多选歌单。"),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.height(8.dp))
                TargetRow(
                    selected = favorite,
                    title = t("Favorites", "我喜欢"),
                    subtitle = t("Add to favourites", "加入收藏"),
                    icon = {
                        Icon(
                            Icons.Rounded.Favorite,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                        )
                    },
                    onClick = { favorite = !favorite },
                )
                TargetRow(
                    selected = false,
                    title = t("New playlist", "新建歌单"),
                    subtitle = t("Create and add these songs", "创建并加入这些歌曲"),
                    showCheckbox = false,
                    icon = {
                        Icon(
                            Icons.Rounded.Add,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    },
                    onClick = { showCreate = true },
                )
                Spacer(Modifier.height(6.dp))
                HorizontalDivider()
                Spacer(Modifier.height(4.dp))
                if (playlists.isEmpty()) {
                    Text(
                        t(
                            "No playlists yet. Use New playlist above.",
                            "还没有歌单，请使用上方的“新建歌单”。",
                        ),
                        modifier = Modifier.padding(vertical = 14.dp),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    LazyColumn(Modifier.heightIn(max = 300.dp)) {
                        items(playlists, key = { it.id }) { playlist ->
                            val already = (matches[playlist.id] ?: 0) >= songs.size
                            PlaylistTargetRow(
                                playlist = playlist,
                                selected = playlist.id in selected,
                                already = already,
                                onClick = {
                                    selected = if (playlist.id in selected) {
                                        selected - playlist.id
                                    } else {
                                        selected + playlist.id
                                    }
                                },
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(
                enabled = selected.isNotEmpty() || favorite,
                onClick = {
                    if (favorite) vm.setFavorite(mediaIds, true)
                    if (selected.isNotEmpty()) vm.addSongsToPlaylists(selected, songs)
                    val message = when {
                        selected.isNotEmpty() && favorite -> if (isZh) {
                            "已添加到 ${selected.size} 个歌单并收藏"
                        } else {
                            "Added to ${selected.size} playlist(s) and favourites"
                        }
                        selected.isNotEmpty() -> if (isZh) {
                            "已添加到 ${selected.size} 个歌单"
                        } else {
                            "Added to ${selected.size} playlist(s)"
                        }
                        else -> if (isZh) "已收藏" else "Added to favourites"
                    }
                    Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
                    onDismiss()
                },
            ) { Text(t("Confirm", "确定")) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )

    if (showCreate) {
        TextPromptDialog(
            title = t("New playlist", "新建歌单"),
            label = t("Playlist name", "歌单名称"),
            onDismiss = { showCreate = false },
            onConfirm = { name ->
                vm.createPlaylistWithSongs(name, songs)
                if (favorite) vm.setFavorite(mediaIds, true)
                Toast.makeText(
                    context,
                    playlistCreatedMessage,
                    Toast.LENGTH_SHORT,
                ).show()
                showCreate = false
                onDismiss()
            },
        )
    }
}

@Composable
private fun TargetRow(
    selected: Boolean,
    title: String,
    subtitle: String,
    icon: @Composable () -> Unit,
    onClick: () -> Unit,
    showCheckbox: Boolean = true,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 8.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            modifier = Modifier
                .size(38.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(MaterialTheme.colorScheme.surfaceVariant),
            contentAlignment = Alignment.Center,
        ) { icon() }
        Column(Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.bodyLarge)
            Text(
                subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (showCheckbox) {
            Checkbox(checked = selected, onCheckedChange = null)
        } else {
            Icon(
                Icons.Rounded.KeyboardArrowRight,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun PlaylistTargetRow(
    playlist: PlaylistSummary,
    selected: Boolean,
    already: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(enabled = !already, onClick = onClick)
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(Modifier.size(42.dp).clip(RoundedCornerShape(10.dp))) {
            AlbumArt(
                albumId = playlist.coverAlbumId,
                modifier = Modifier.fillMaxSize(),
                corner = 10.dp,
                showNote = false,
            )
            if (playlist.coverAlbumId <= 0) {
                Icon(
                    Icons.Rounded.PlaylistAdd,
                    contentDescription = null,
                    tint = Color.White.copy(alpha = 0.88f),
                    modifier = Modifier.align(Alignment.Center).size(20.dp),
                )
            }
        }
        Column(Modifier.weight(1f)) {
            Text(
                playlist.name,
                style = MaterialTheme.typography.bodyLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                buildString {
                    append(trackCountLabel(playlist.songCount))
                    if (already) {
                        append(" · ")
                        append(t("already included", "已包含"))
                    }
                },
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (already) {
            Icon(
                Icons.Rounded.Check,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
            )
        } else {
            Checkbox(checked = selected, onCheckedChange = null)
        }
    }
}
