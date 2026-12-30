package dev.lilt.player.data

import android.net.Uri
import android.os.Bundle
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata

const val MEDIA_EXTRA_PLAY_NEXT_TOKEN = "dev.lilt.player.extra.PLAY_NEXT_TOKEN"

/** The one metadata shape used by both the app and the restored play queue. */
fun songMediaItem(song: SongEntity, playNextToken: String? = null): MediaItem =
    MediaItem.Builder()
        .setMediaId(song.mediaId.toString())
        .setUri(song.contentUri)
        .setMediaMetadata(
            MediaMetadata.Builder()
                .setTitle(song.title)
                .setArtist(song.artist)
                .setAlbumTitle(song.album)
                .setDurationMs(song.durationMs)
                .setArtworkUri(song.artworkUri?.let(Uri::parse))
                .apply {
                    if (playNextToken != null) {
                        setExtras(Bundle().apply { putString(MEDIA_EXTRA_PLAY_NEXT_TOKEN, playNextToken) })
                    }
                }
                .build()
        )
        .build()

/** Token assigned when a track was inserted through "Play next". */
fun MediaItem.playNextToken(): String? =
    mediaMetadata.extras?.getString(MEDIA_EXTRA_PLAY_NEXT_TOKEN)?.takeIf { it.isNotEmpty() }
