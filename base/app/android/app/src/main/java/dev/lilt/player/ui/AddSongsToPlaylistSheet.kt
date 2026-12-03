package dev.lilt.player.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.SongEntity

/**
 * The Android twin of the desktop “Add songs” dialog: it lists the songs the
 * playlist does not contain yet, narrows them by title, artist or album, and
 * adds the ticked batch at once. Already contained songs never show up here,
 * matching the desktop candidate filter.
 */
@Composable
fun AddSongsToPlaylistSheet(
    vm: LiltViewModel,
    playlistId: Long,
    playlistName: String,
    existingIds: Set<Long>,
    onDismiss: () -> Unit,
    onAdded: (Int) -> Unit,
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    var query by rememberSaveable { mutableStateOf("") }
    var selected by remember { mutableStateOf<Set<Long>>(emptySet()) }
    val needle = query.trim()
    val candidates = remember(songs, needle, existingIds) {
        songs
            .filter { it.mediaId !in existingIds }
            .filter { song ->
                needle.isEmpty() ||
                    song.title.contains(needle, ignoreCase = true) ||
                    song.artist.contains(needle, ignoreCase = true) ||
                    song.album.contains(needle, ignoreCase = true)
            }
    }
    val selectedSongs = remember(candidates, selected) {
        candidates.filter { it.mediaId in selected }
    }
    val addLabel = "${t("Add selected", "添加所选")} (${selectedSongs.size})"

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(t("Add songs", "添加歌曲")) },
        text = {
            Column(Modifier.heightIn(max = 560.dp)) {
                Text(
                    "$playlistName · ${trackCountLabel(existingIds.size)}",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = query,
                    onValueChange = { query = it },
                    modifier = Modifier.fillMaxWidth(),
                    placeholder = { Text(t("Search title, artist or album", "搜索歌名、歌手或专辑")) },
                    leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null) },
                    trailingIcon = {
                        if (query.isNotEmpty()) {
                            IconButton(onClick = { query = "" }) {
                                Icon(Icons.Rounded.Close, contentDescription = t("Clear", "清空"))
                            }
                        }
                    },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                )
                Spacer(Modifier.height(8.dp))
                when {
                    candidates.isNotEmpty() -> LazyColumn(Modifier.heightIn(max = 360.dp)) {
                        items(candidates, key = { it.mediaId }) { song ->
                            CandidateRow(
                                song = song,
                                checked = song.mediaId in selected,
                                onToggle = {
                                    selected = if (song.mediaId in selected) {
                                        selected - song.mediaId
                                    } else {
                                        selected + song.mediaId
                                    }
                                },
                            )
                        }
                    }
                    needle.isNotEmpty() -> CandidateHint(
                        t("No matching songs.", "没有匹配的歌曲。"),
                    )
                    songs.isEmpty() -> CandidateHint(
                        t("The library is empty.", "曲库中没有歌曲。"),
                    )
                    else -> CandidateHint(
                        t(
                            "Every song is already in this playlist.",
                            "所有歌曲都已经在这个歌单里了。",
                        ),
                    )
                }
            }
        },
        confirmButton = {
            TextButton(
                enabled = selectedSongs.isNotEmpty(),
                onClick = {
                    vm.addSongsToPlaylist(playlistId, selectedSongs)
                    onAdded(selectedSongs.size)
                    onDismiss()
                },
            ) { Text(addLabel) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}

@Composable
private fun CandidateHint(text: String) {
    Text(
        text,
        modifier = Modifier.padding(vertical = 14.dp),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun CandidateRow(
    song: SongEntity,
    checked: Boolean,
    onToggle: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .toggleable(value = checked, role = Role.Checkbox, onValueChange = { onToggle() })
            .padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Checkbox(checked = checked, onCheckedChange = null)
        AlbumArt(
            albumId = song.albumId,
            modifier = Modifier.size(40.dp),
            corner = 8.dp,
            showNote = false,
        )
        Column(Modifier.weight(1f)) {
            Text(
                song.title,
                style = MaterialTheme.typography.bodyLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                "${song.artist} · ${song.album}",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
