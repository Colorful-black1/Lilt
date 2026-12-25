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
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity

/**
 * R1 “add to” bottom sheet used by the player, song menus and batch selection.
 * Favourites and playlists can be chosen together; every selected playlist
 * receives the whole batch. Duplicate rows are ignored by the repository, so
 * tapping confirm twice is safe.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddToPlaylistSheet(
    vm: LiltViewModel,
    songs: List<SongEntity>,
    onDismiss: () -> Unit,
) {
    LaunchedEffect(songs.isEmpty()) {
        if (songs.isEmpty()) onDismiss()
    }
    if (songs.isEmpty()) return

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
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val titleText = if (songs.size > 1) {
        t("Add ${songs.size} songs to", "将 ${songs.size} 首歌曲添加到")
    } else {
        t("Add to", "添加到")
    }
    val subtitleText = t("${songs.size} songs", "${songs.size} 首歌曲")
    val totalPicked = selected.size + if (favorite) 1 else 0
    val confirmLabel = if (totalPicked > 0) {
        t("Add selected ($totalPicked)", "添加到所选 ($totalPicked)")
    } else {
        t("Confirm", "确定")
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = MaterialTheme.colorScheme.surface,
        contentColor = MaterialTheme.colorScheme.onSurface,
        scrimColor = Color.Black.copy(alpha = 0.55f),
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(bottom = 14.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 20.dp, end = 12.dp, top = 4.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    Text(
                        titleText,
                        fontSize = 18.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        subtitleText,
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                    )
                }
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, contentDescription = t("Close", "关闭"))
                }
            }

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f, fill = false)
                    .heightIn(max = 440.dp),
            ) {
                item(key = "favorites") {
                    Box(Modifier.padding(horizontal = 12.dp)) {
                        TargetRow(
                            selected = favorite,
                            title = t("Favorites", "我喜欢"),
                            subtitle = t("Add to favourites", "加入收藏"),
                            icon = {
                                Icon(
                                    Icons.Rounded.Favorite,
                                    contentDescription = null,
                                    tint = FavoriteRed,
                                )
                            },
                            onClick = { favorite = !favorite },
                        )
                    }
                }
                item(key = "new-playlist") {
                    Box(Modifier.padding(horizontal = 12.dp)) {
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
                    }
                }
                item(key = "divider") {
                    HorizontalDivider(Modifier.padding(horizontal = 20.dp, vertical = 4.dp))
                }
                if (playlists.isEmpty()) {
                    item(key = "empty") {
                        Text(
                            t(
                                "No playlists yet. Use New playlist above.",
                                "还没有歌单，请使用上方的“新建歌单”。",
                            ),
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 14.dp),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                } else {
                    items(playlists, key = { it.id }) { playlist ->
                        val already = (matches[playlist.id] ?: 0) >= songs.size
                        Box(Modifier.padding(horizontal = 12.dp)) {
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

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
                Button(
                    enabled = selected.isNotEmpty() || favorite,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.primary,
                        contentColor = MaterialTheme.colorScheme.onPrimary,
                    ),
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
                ) { Text(confirmLabel) }
            }
        }
    }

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
            .background(if (selected) LocalR1Colors.current.accentSoft else Color.Transparent)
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
            .background(if (selected) LocalR1Colors.current.accentSoft else Color.Transparent)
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
