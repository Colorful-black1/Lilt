package dev.lilt.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowBack
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.LibraryGroups

private val HeroTextColor = Color(0xFFF8F3EE)
private val HeroMetaColor = Color(0xC4F8F3EE)

@Composable
internal fun R1DetailHeroHeader(
    albumId: Long,
    kindLabel: String,
    title: String,
    metaText: String,
    onBack: () -> Unit,
    onPlay: () -> Unit,
    onShuffle: () -> Unit,
    modifier: Modifier = Modifier,
    avatarInitial: String? = null,
    topRightAction: (@Composable () -> Unit)? = null,
    heroTrailingIcons: @Composable RowScope.() -> Unit = {},
    extraActions: (@Composable RowScope.() -> Unit)? = null,
) {
    val brush = rememberR1HeroBrush(albumId = albumId, fallbackSeed = title.hashCode().toLong())
    val scheme = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(bottomStart = 28.dp, bottomEnd = 28.dp)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(shape)
            .background(brush)
            .windowInsetsPadding(WindowInsets.statusBars)
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onBack, modifier = Modifier.size(40.dp)) {
                Icon(
                    Icons.Rounded.ArrowBack,
                    contentDescription = t("Back", "返回"),
                    tint = HeroTextColor,
                )
            }
            Text(
                kindLabel.uppercase(),
                fontSize = 11.sp,
                lineHeight = 15.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 1.sp,
                color = HeroTextColor.copy(alpha = 0.86f),
                textAlign = TextAlign.Center,
                maxLines = 1,
                modifier = Modifier.weight(1f),
            )
            Box(modifier = Modifier.width(40.dp), contentAlignment = Alignment.CenterEnd) {
                if (topRightAction != null) {
                    topRightAction()
                } else {
                    Spacer(Modifier.size(40.dp))
                }
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (avatarInitial != null) {
                Box(
                    modifier = Modifier
                        .size(96.dp)
                        .clip(CircleShape)
                        .background(Color(0x26FFFFFF)),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        avatarInitial.ifBlank { "♪" },
                        fontSize = 34.sp,
                        fontWeight = FontWeight.Bold,
                        color = HeroTextColor,
                    )
                }
            } else {
                AlbumArt(
                    albumId = albumId,
                    modifier = Modifier.size(104.dp),
                    corner = 18.dp,
                )
            }
            Column(Modifier.weight(1f)) {
                Text(
                    title,
                    fontSize = 22.sp,
                    lineHeight = 27.sp,
                    fontWeight = FontWeight.Bold,
                    color = HeroTextColor,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(4.dp))
                Text(
                    metaText,
                    fontSize = 12.5.sp,
                    lineHeight = 17.sp,
                    color = HeroMetaColor,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                modifier = Modifier
                    .height(40.dp)
                    .clip(RoundedCornerShape(999.dp))
                    .background(scheme.primary)
                    .clickable(onClick = onPlay)
                    .padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    Icons.Rounded.PlayArrow,
                    contentDescription = null,
                    tint = scheme.onPrimary,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(4.dp))
                Text(
                    t("Play", "播放"),
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = scheme.onPrimary,
                )
            }
            Spacer(Modifier.width(8.dp))
            Row(
                modifier = Modifier
                    .height(40.dp)
                    .clip(RoundedCornerShape(999.dp))
                    .background(Color(0x24FFFFFF))
                    .clickable(onClick = onShuffle)
                    .padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    Icons.Rounded.Shuffle,
                    contentDescription = null,
                    tint = HeroTextColor,
                    modifier = Modifier.size(17.dp),
                )
                Spacer(Modifier.width(4.dp))
                Text(
                    t("Shuffle", "随机"),
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = HeroTextColor,
                )
            }
            Spacer(Modifier.weight(1f))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                heroTrailingIcons()
                if (extraActions != null) {
                    extraActions()
                }
            }
        }
    }
}

@Suppress("UNUSED_PARAMETER")
@Composable
fun AlbumDetailScreen(
    vm: LiltViewModel,
    albumName: String,
    albumId: Long,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onEditTags: (Long) -> Unit,
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val album = remember(songs, albumName, albumId) {
        LibraryGroups.albums(songs).firstOrNull {
            it.name == albumName && (albumId <= 0 || it.albumId == albumId)
        }
    }
    var playlistTarget by remember { mutableStateOf<List<SongEntity>?>(null) }
    val scheme = MaterialTheme.colorScheme

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (LocalR1Colors.current.pack == "custom") Color.Transparent else scheme.background,
        bottomBar = {},
    ) { _ ->
        if (album == null) {
            Column(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars)) {
                AppBar(title = t("Album", "专辑"), onBack = onBack)
                EmptyState(
                    title = t("Album not found", "找不到专辑"),
                    body = t("The library changed or the file is hidden by a folder rule.", "曲库已变化，或文件被文件夹规则隐藏了。"),
                )
            }
            return@Scaffold
        }

        val listState = rememberLazyListState()
        val currentIndex = album.songs.indexOfFirst { it.mediaId == player.mediaId }
        Column(Modifier.fillMaxSize()) {
            R1DetailHeroHeader(
                albumId = album.coverAlbumId,
                kindLabel = t("Album", "专辑"),
                title = album.name,
                metaText = "${album.artist} · ${trackCountLabel(album.trackCount)} · ${formatDuration(album.durationMs)}",
                onBack = onBack,
                onPlay = { if (album.songs.isNotEmpty()) vm.playSongs(album.songs, 0) },
                onShuffle = { if (album.songs.isNotEmpty()) vm.playSongs(album.songs.shuffled(), 0) },
                heroTrailingIcons = {
                    IconButton(
                        onClick = { playlistTarget = album.songs },
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(
                            Icons.Rounded.PlaylistAdd,
                            contentDescription = t("Add all to playlist", "全部加入歌单"),
                            tint = HeroTextColor,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                },
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 16.dp, top = 12.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    trackCountLabel(album.trackCount),
                    fontSize = 12.sp,
                    color = scheme.onSurfaceVariant,
                )
            }
            Box(Modifier.fillMaxWidth().weight(1f)) {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 16.dp),
                ) {
                    itemsIndexed(album.songs, key = { _, song -> song.mediaId }) { index, song ->
                        SongRow(
                            song = song,
                            isCurrent = song.mediaId == player.mediaId,
                            isFavorite = song.mediaId in favoriteIds,
                            onToggleFavorite = { vm.toggleFavorite(song.mediaId) },
                            onClick = { vm.playSongs(album.songs, index) },
                            onAction = { action ->
                                when (action) {
                                    SongAction.PlayNext -> vm.enqueueNext(song)
                                    SongAction.AddToQueue -> vm.addToQueue(song)
                                    SongAction.AddToPlaylist -> playlistTarget = listOf(song)
                                    SongAction.EditTags -> onEditTags(song.mediaId)
                                    SongAction.Delete -> vm.requestDeleteSong(song)
                                }
                            },
                        )
                    }
                }
                SongListFloatingActions(
                    listState = listState,
                    currentItemIndex = currentIndex,
                    modifier = Modifier.align(Alignment.BottomEnd).padding(end = 12.dp, bottom = 14.dp),
                )
            }
        }
    }

    playlistTarget?.let { target ->
        AddToPlaylistSheet(
            vm = vm,
            songs = target,
            onDismiss = { playlistTarget = null },
        )
    }
}

@Suppress("UNUSED_PARAMETER")
@Composable
fun ArtistDetailScreen(
    vm: LiltViewModel,
    artistName: String,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
    onEditTags: (Long) -> Unit,
) {
    val songs by vm.songs.collectAsStateWithLifecycle()
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val player by vm.player.collectAsStateWithLifecycle()
    val artist = remember(songs, artistName) {
        LibraryGroups.artists(songs).firstOrNull { it.name == artistName }
    }
    var playlistTarget by remember { mutableStateOf<List<SongEntity>?>(null) }
    val scheme = MaterialTheme.colorScheme

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = if (LocalR1Colors.current.pack == "custom") Color.Transparent else scheme.background,
        bottomBar = {},
    ) { _ ->
        if (artist == null) {
            Column(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars)) {
                AppBar(title = t("Artist", "艺术家"), onBack = onBack)
                EmptyState(
                    title = t("Artist not found", "找不到艺术家"),
                    body = t("The library changed or the file is hidden by a folder rule.", "曲库已变化，或文件被文件夹规则隐藏了。"),
                )
            }
            return@Scaffold
        }

        val listState = rememberLazyListState()
        val currentIndex = artist.songs.indexOfFirst { it.mediaId == player.mediaId }
        Column(Modifier.fillMaxSize()) {
            R1DetailHeroHeader(
                albumId = artist.coverAlbumId,
                kindLabel = t("Artist", "艺术家"),
                title = artist.name,
                metaText = "${albumCountLabel(artist.albumCount)} · ${trackCountLabel(artist.trackCount)}",
                onBack = onBack,
                onPlay = { if (artist.songs.isNotEmpty()) vm.playSongs(artist.songs, 0) },
                onShuffle = { if (artist.songs.isNotEmpty()) vm.playSongs(artist.songs.shuffled(), 0) },
                avatarInitial = artist.name.trim().firstOrNull()?.toString() ?: "♪",
                heroTrailingIcons = {
                    IconButton(
                        onClick = { playlistTarget = artist.songs },
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(
                            Icons.Rounded.PlaylistAdd,
                            contentDescription = t("Add all to playlist", "全部加入歌单"),
                            tint = HeroTextColor,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                },
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 16.dp, top = 12.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    trackCountLabel(artist.trackCount),
                    fontSize = 12.sp,
                    color = scheme.onSurfaceVariant,
                )
            }
            Box(Modifier.fillMaxWidth().weight(1f)) {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 16.dp),
                ) {
                    itemsIndexed(artist.songs, key = { _, song -> song.mediaId }) { index, song ->
                        SongRow(
                            song = song,
                            isCurrent = song.mediaId == player.mediaId,
                            isFavorite = song.mediaId in favoriteIds,
                            onToggleFavorite = { vm.toggleFavorite(song.mediaId) },
                            onClick = { vm.playSongs(artist.songs, index) },
                            onAction = { action ->
                                when (action) {
                                    SongAction.PlayNext -> vm.enqueueNext(song)
                                    SongAction.AddToQueue -> vm.addToQueue(song)
                                    SongAction.AddToPlaylist -> playlistTarget = listOf(song)
                                    SongAction.EditTags -> onEditTags(song.mediaId)
                                    SongAction.Delete -> vm.requestDeleteSong(song)
                                }
                            },
                        )
                    }
                }
                SongListFloatingActions(
                    listState = listState,
                    currentItemIndex = currentIndex,
                    modifier = Modifier.align(Alignment.BottomEnd).padding(end = 12.dp, bottom = 14.dp),
                )
            }
        }
    }

    playlistTarget?.let { target ->
        AddToPlaylistSheet(
            vm = vm,
            songs = target,
            onDismiss = { playlistTarget = null },
        )
    }
}
