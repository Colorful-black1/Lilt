package dev.lilt.player.library

import dev.lilt.player.data.PlaylistSummary
import dev.lilt.player.data.SongEntity
import java.util.Locale

data class FolderHit(val path: String, val songs: List<SongEntity>) {
    val name: String get() = path.substringAfterLast('/').ifBlank { path }
}

data class SearchResults(
    val songs: List<SongEntity> = emptyList(),
    val albums: List<AlbumGroup> = emptyList(),
    val artists: List<ArtistGroup> = emptyList(),
    val folders: List<FolderHit> = emptyList(),
    val playlists: List<PlaylistSummary> = emptyList(),
) {
    val isEmpty: Boolean
        get() = songs.isEmpty() && albums.isEmpty() && artists.isEmpty() &&
            folders.isEmpty() && playlists.isEmpty()

    val total: Int
        get() = songs.size + albums.size + artists.size + folders.size + playlists.size
}

/**
 * Offline search across the five local groups. Matching is case-insensitive
 * literal, full pinyin and Han initial matching, ranked by precision.
 */
fun searchLibrary(
    songs: List<SongEntity>,
    playlists: List<PlaylistSummary>,
    query: String,
): SearchResults {
    val needle = query.trim().lowercase(Locale.ROOT)
    if (needle.isEmpty()) return SearchResults()

    fun rank(value: String): Int? = PinyinSort.searchRank(value, needle)

    val songHits = songs.mapNotNull { song ->
        listOf(song.title, song.artist, song.album, song.folder, song.displayName)
            .mapNotNull(::rank).minOrNull()?.let { it to song }
    }.sortedWith(compareBy<Pair<Int, SongEntity>> { it.first }
        .thenBy { PinyinSort.sortKey(it.second.title) }).map { it.second }
    val albumHits = LibraryGroups.albums(songs).mapNotNull { group ->
        listOfNotNull(rank(group.name), rank(group.artist)).minOrNull()?.let { it to group }
    }.sortedBy { it.first }.map { it.second }
    val artistHits = LibraryGroups.artists(songs).mapNotNull { group ->
        rank(group.name)?.let { it to group }
    }.sortedBy { it.first }.map { it.second }
    val folderHits = songs.filter { rank(it.folder) != null }
        .groupBy { it.folder }
        .map { (path, tracks) -> FolderHit(path, tracks) }
        .sortedWith(compareBy<FolderHit> { PinyinSort.searchRank(it.path, needle) ?: Int.MAX_VALUE }
            .thenBy { PinyinSort.sortKey(it.path) })
    val playlistHits = playlists.mapNotNull { playlist ->
        rank(playlist.name)?.let { it to playlist }
    }.sortedBy { it.first }.map { it.second }

    return SearchResults(
        songs = songHits,
        albums = albumHits,
        artists = artistHits,
        folders = folderHits,
        playlists = playlistHits,
    )
}
