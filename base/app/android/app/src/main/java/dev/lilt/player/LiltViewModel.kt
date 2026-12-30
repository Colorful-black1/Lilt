package dev.lilt.player

import android.app.Application
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Build
import android.provider.Settings as AndroidSettings
import androidx.core.content.FileProvider
import dev.lilt.player.data.UpdateCheckResult
import dev.lilt.player.data.UpdateChecker
import kotlinx.coroutines.flow.update
import java.io.File
import android.os.SystemClock
import androidx.core.content.ContextCompat
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.Timeline
import androidx.media3.session.MediaController
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import dev.lilt.player.data.BackupManager
import dev.lilt.player.data.BackupPreview
import dev.lilt.player.data.BookmarkEntity
import dev.lilt.player.data.HistoryEntity
import dev.lilt.player.data.LiltBackup
import dev.lilt.player.data.LiltDatabase
import dev.lilt.player.data.LyricsEntity
import dev.lilt.player.data.LyricsFetchEntity
import dev.lilt.player.data.MusicRepository
import dev.lilt.player.data.MissingReference
import dev.lilt.player.data.OnlineLyricsEngine
import dev.lilt.player.data.RestoreSummary
import dev.lilt.player.data.ScanState
import dev.lilt.player.data.toProfile
import dev.lilt.player.data.SearchHistoryEntity
import dev.lilt.player.data.SettingsStore
import dev.lilt.player.data.SongEntity
import dev.lilt.player.data.songMediaItem
import dev.lilt.player.data.playNextToken
import dev.lilt.player.data.SongStateEntity
import dev.lilt.player.library.DownloadDestination
import dev.lilt.player.library.EQ_PRESETS
import dev.lilt.player.library.EqProfile
import dev.lilt.player.library.LyricsSearchHit
import dev.lilt.player.library.LyricsSource
import dev.lilt.player.library.PreampMode
import dev.lilt.player.library.ProviderStatus
import dev.lilt.player.library.miniPlayerNeighborIds
import dev.lilt.player.library.playNextInsertIndex
import dev.lilt.player.library.presetNameFor
import dev.lilt.player.library.queueStart
import dev.lilt.player.playback.PlaybackService
import dev.lilt.player.playback.playbackMode
import dev.lilt.player.playback.repeatMode
import dev.lilt.player.playback.repeatSetting
import dev.lilt.player.playback.effectiveRepeatMode
import dev.lilt.player.playback.shuffleEnabled
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

private const val MEDIA_CHANGE_DEBOUNCE_MS = 900L

data class PlayerUiState(
    val mediaId: Long = -1,
    val title: String = "",
    val artist: String = "",
    val album: String = "",
    val albumId: Long = -1,
    val artworkUri: Uri? = null,
    val isPlaying: Boolean = false,
    val positionMs: Long = 0,
    val durationMs: Long = 0,
    val shuffle: Boolean = false,
    val repeatMode: Int = Player.REPEAT_MODE_OFF,
    val hasNext: Boolean = false,
    val hasPrevious: Boolean = false,
    val itemCount: Int = 0,
    val index: Int = 0,
    val queueIds: List<Long> = emptyList(),
    val nextMediaId: Long? = null,
    val previousMediaId: Long? = null,
)

data class EqUiState(
    val profile: EqProfile = EqProfile(),
    val perDevice: Boolean = true,
    val deviceName: String = "Phone speaker",
    val virtualizerAvailable: Boolean = false,
)

data class SleepUiState(
    val mode: String = "off",
    val remainingMs: Long = 0,
    val totalMs: Long = 0,
    val tracksLeft: Int = 0,
    val waitTillEnd: Boolean = false,
    val fade: Boolean = true,
    val pendingStop: Boolean = false,
) {
    val active: Boolean get() = mode != "off"
}

data class AbLoopUiState(
    val startMs: Long? = null,
    val endMs: Long? = null,
) {
    val active: Boolean get() = startMs != null && endMs != null
}

data class LyricsSearchUiState(
    val mediaId: Long = -1L,
    val keyword: String = "",
    val hits: List<LyricsSearchHit> = emptyList(),
    val statuses: List<ProviderStatus> = emptyList(),
    val selected: Int = 0,
    val preview: String = "",
    val previewFor: Int? = null,
    val previewError: String = "",
    val loading: Boolean = false,
    val previewLoading: Boolean = false,
) {
    val visible: Boolean get() = mediaId > 0
}

data class UpdateUiState(
    val currentVersion: String = "",
    val checking: Boolean = false,
    val downloading: Boolean = false,
    val latestVersion: String? = null,
    val releaseUrl: String? = null,
    val progress: Float? = null,
    val downloadedPath: String? = null,
    val upToDate: Boolean = false,
    val noRelease: Boolean = false,
    val error: String? = null,
)

class LiltViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application
    private val db = LiltDatabase.get(application)
    private val settings = SettingsStore(application)
    private val backupManager by lazy { BackupManager(application) }
    val repository = MusicRepository(application, db, settings)
    private var scanJob: Job? = null
    private var pendingSilentScan = false
    private var pendingManualScan = false
    private var mediaChangeJob: Job? = null

    val songs: StateFlow<List<SongEntity>> = repository.observeSongs()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val allSongs: StateFlow<List<SongEntity>> = repository.observeAllSongs()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val playlists = repository.observePlaylists()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val queues = repository.observeQueues()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val rules = repository.observeRules()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val removedSongCount: StateFlow<Int> = repository.observeRemovedCount()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), 0)
    val favoriteIds: StateFlow<Set<Long>> = repository.observeFavoriteIds()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptySet())
    val songStates: StateFlow<Map<Long, SongStateEntity>> = repository.observeSongStates()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyMap())
    val listenDays: StateFlow<Map<String, Long>> = repository.observeListenDays()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyMap())
    val history: StateFlow<List<HistoryEntity>> = repository.observeHistory()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val bookmarks: StateFlow<List<BookmarkEntity>> = repository.observeBookmarks()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val searchHistory: StateFlow<List<SearchHistoryEntity>> = repository.observeSearchHistory()
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), emptyList())
    val scanState: StateFlow<ScanState> = repository.scanState.asStateFlow()

    val language = settings.language
    val theme = settings.theme
    val accent = settings.accent
    val themePack = settings.themePack
    val customThemeImage = settings.customThemeImage
    val includeOnly = settings.includeOnly
    val queueConflict = settings.queueConflict
    val playbackSpeed = settings.playbackSpeed
    val activeQueueId = settings.activeQueueId
    val librarySort = settings.librarySort
    val librarySortDescending = settings.librarySortDescending
    val favoriteSort = settings.favoriteSort
    val favoriteSortDescending = settings.favoriteSortDescending
    val statsUnit = settings.statsUnit
    val previousAlways = settings.previousAlways
    val minPlayPercent = settings.minPlayPercent
    val fadeInMs = settings.fadeInMs
    val fadeOutMs = settings.fadeOutMs
    val sleepHours = settings.sleepHours
    val sleepMinutes = settings.sleepMinutes
    val sleepTracks = settings.sleepTracks
    val sleepWaitTillEnd = settings.sleepWaitTillEnd
    val sleepFade = settings.sleepFade
    val rememberQueuePositions = settings.rememberQueuePositions
    val lyricsFontSize = settings.lyricsFontSize
    val lyricsOpacity = settings.lyricsOpacity
    val visualizer = settings.visualizer
    val floatingLyrics = settings.floatingLyrics
    val floatingLyricsLocked = settings.floatingLyricsLocked
    val floatingFontSize = settings.floatingFontSize
    val floatingWidthDp = settings.floatingWidthDp
    val floatingPlayedColor = settings.floatingPlayedColor
    val floatingUnplayedColor = settings.floatingUnplayedColor
    val lockScreenPlayer = settings.lockScreenPlayer
    val onlineLyrics = settings.onlineLyrics
    val lyricsProvider = settings.lyricsProvider
    val lyricsSimplified = settings.lyricsSimplified
    val lyricsTranslation = settings.lyricsTranslation
    val downloadDestination = settings.downloadDestination
    val eqLayout: StateFlow<String> = settings.eqLayout

    private val _lyricsSearch = MutableStateFlow(LyricsSearchUiState())
    val lyricsSearch: StateFlow<LyricsSearchUiState> = _lyricsSearch.asStateFlow()

    private val _update = MutableStateFlow(
        UpdateUiState(currentVersion = UpdateChecker.currentVersion(application)),
    )
    val updateState: StateFlow<UpdateUiState> = _update.asStateFlow()

    private val _lyricsCacheStatus = MutableStateFlow("")
    val lyricsCacheStatus: StateFlow<String> = _lyricsCacheStatus.asStateFlow()

    private val _player = MutableStateFlow(PlayerUiState())
    val player: StateFlow<PlayerUiState> = _player.asStateFlow()

    private val _deleteTarget = MutableStateFlow<SongEntity?>(null)
    val deleteTarget: StateFlow<SongEntity?> = _deleteTarget.asStateFlow()
    @Volatile
    private var pendingFileDelete: SongEntity? = null

    fun setPendingFileDelete(song: SongEntity?) {
        pendingFileDelete = song
    }

    fun pendingFileDeleteSong(): SongEntity? = pendingFileDelete
    private val _positionMs = MutableStateFlow(0L)
    val positionMs: StateFlow<Long> = _positionMs.asStateFlow()

    private val _sleep = MutableStateFlow(SleepUiState())
    val sleep: StateFlow<SleepUiState> = _sleep.asStateFlow()

    private val _abLoop = MutableStateFlow(AbLoopUiState())
    val abLoop: StateFlow<AbLoopUiState> = _abLoop.asStateFlow()

    private val _stopAfter = MutableStateFlow(false)
    val stopAfter: StateFlow<Boolean> = _stopAfter.asStateFlow()

    private val _stopAfterNotice = MutableStateFlow(false)
    val stopAfterNotice: StateFlow<Boolean> = _stopAfterNotice.asStateFlow()

    private val _missingFiles = MutableStateFlow<List<MissingReference>>(emptyList())
    val missingFiles: StateFlow<List<MissingReference>> = _missingFiles.asStateFlow()

    private val _eq = MutableStateFlow(EqUiState())
    val eq: StateFlow<EqUiState> = _eq.asStateFlow()

    private var controllerFuture: ListenableFuture<MediaController>? = null
    private var controller: MediaController? = null
    private var lastRecorded = -1L
    private var countedMediaId = -1L
    private var pendingPlay: (() -> Unit)? = null
    private var lastQueueSaveQueue = -1L
    private var lastQueueSaveIndex = -1
    private var lastQueueSavePosition = -1L
    private var queueSaveGuardUntil = 0L
    private var cachedQueueIds: List<Long> = emptyList()
    private var queueIdsDirty = true
    /** Serialises playlist edits so an undo never races the removal it reverts. */
    private val playlistEditLock = Mutex()

    private val listener = object : Player.Listener {
        override fun onTimelineChanged(timeline: Timeline, reason: Int) {
            queueIdsDirty = true
        }

        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            countedMediaId = -1L
            _abLoop.value = AbLoopUiState()
            _stopAfter.value = false
            _stopAfterNotice.value = false
            if (SystemClock.elapsedRealtime() >= queueSaveGuardUntil) {
                saveActiveQueuePosition(force = true)
            }
            controller?.let { player ->
                prunePendingPlayNext(player)
                if (playNextRestoresShuffle && pendingPlayNextTokens.isEmpty()) {
                    // The whole inserted play-next block has been reached; put
                    // shuffle back the way the user had it for what follows.
                    playNextRestoresShuffle = false
                    player.shuffleModeEnabled = true
                    publish(player)
                }
            }
        }

        override fun onIsPlayingChanged(isPlaying: Boolean) {
            if (!isPlaying) saveActiveQueuePosition(force = true)
        }

        override fun onEvents(player: Player, events: Player.Events) {
            publish(player)
            if (player.currentMediaItemIndex != _player.value.index || player.currentMediaItem != null) {
                val id = player.currentMediaItem?.mediaId?.toLongOrNull() ?: -1L
                if (id > 0 && id != lastRecorded && player.isPlaying) {
                    lastRecorded = id
                    viewModelScope.launch { repository.recordHistory(id) }
                }
            }
        }
    }

    init {
        val token = SessionToken(app, ComponentName(app, PlaybackService::class.java))
        val future = MediaController.Builder(app, token).buildAsync()
        controllerFuture = future
        future.addListener(
            {
                try {
                    val c = future.get()
                    controller = c
                    c.addListener(listener)
                    publish(c)
                    c.setPlaybackParameters(PlaybackParameters(settings.playbackSpeed.value))
                    refreshEq(c)
                    refreshSleep(c)
                    refreshAbLoop(c)
                    refreshStopAfter(c)
                    pendingPlay?.invoke()
                    pendingPlay = null
                } catch (_: Exception) {
                    // The service can be unavailable while a device is locked
                    // down; the UI simply stays idle and can retry later.
                }
            },
            ContextCompat.getMainExecutor(app),
        )
        viewModelScope.launch {
            while (isActive) {
                controller?.let {
                    if (it.isPlaying) {
                        publish(it)
                        maybeCountPlay(it)
                    }
                }
                delay(500)
            }
        }
        viewModelScope.launch {
            while (isActive) {
                delay(1_000)
                if (_sleep.value.active) controller?.let(::refreshSleep)
                if (_stopAfter.value) controller?.let(::refreshStopAfter)
            }
        }
        viewModelScope.launch {
            while (isActive) {
                delay(5_000)
                if (controller?.isPlaying == true) saveActiveQueuePosition()
            }
        }
    }

    private fun saveActiveQueuePosition(force: Boolean = false) {
        if (SystemClock.elapsedRealtime() < queueSaveGuardUntil) return
        val player = controller ?: return
        val queueId = settings.activeQueueId.value
        if (queueId <= 0 || player.mediaItemCount == 0) return
        if (!settings.rememberQueuePositions.value) return
        val index = player.currentMediaItemIndex.coerceAtLeast(0)
        val position = if (player.playbackState == Player.STATE_ENDED) {
            0L
        } else {
            player.currentPosition.coerceAtLeast(0)
        }
        if (!force &&
            queueId == lastQueueSaveQueue &&
            index == lastQueueSaveIndex &&
            kotlin.math.abs(position - lastQueueSavePosition) < 2_000
        ) {
            return
        }
        lastQueueSaveQueue = queueId
        lastQueueSaveIndex = index
        lastQueueSavePosition = position
        viewModelScope.launch {
            repository.saveQueuePosition(queueId, index, position)
        }
    }

    private fun maybeCountPlay(player: Player) {
        val id = player.currentMediaItem?.mediaId?.toLongOrNull() ?: return
        if (id <= 0 || id == countedMediaId) return
        val duration = player.duration
        if (duration <= 0) return
        val threshold = (duration * settings.minPlayPercent.value / 100).coerceAtLeast(1L)
        if (player.currentPosition >= threshold) {
            countedMediaId = id
            viewModelScope.launch { repository.recordPlayed(id) }
        }
    }

    private fun publish(player: Player) {
        val item = player.currentMediaItem
        if (queueIdsDirty) {
            cachedQueueIds = (0 until player.mediaItemCount).mapNotNull { index ->
                player.getMediaItemAt(index).mediaId.toLongOrNull()
            }
            queueIdsDirty = false
        }
        val neighbors = miniPlayerNeighborIds(
            queueIds = cachedQueueIds,
            nextIndex = player.getNextMediaItemIndex(),
            previousIndex = player.getPreviousMediaItemIndex(),
            wrapNext = true,
        )
        val position = player.currentPosition.coerceAtLeast(0)
        _positionMs.value = position
        val next = PlayerUiState(
            mediaId = item?.mediaId?.toLongOrNull() ?: -1L,
            title = item?.mediaMetadata?.title?.toString().orEmpty(),
            artist = item?.mediaMetadata?.artist?.toString().orEmpty(),
            album = item?.mediaMetadata?.albumTitle?.toString().orEmpty(),
            albumId = item?.mediaMetadata?.artworkUri?.lastPathSegment?.toLongOrNull() ?: -1L,
            artworkUri = item?.mediaMetadata?.artworkUri,
            isPlaying = player.isPlaying,
            positionMs = position,
            durationMs = player.duration.takeIf { it > 0 } ?: 0,
            shuffle = shuffleState(player),
            repeatMode = player.repeatMode,
            hasNext = player.hasNextMediaItem(),
            hasPrevious = player.hasPreviousMediaItem(),
            itemCount = player.mediaItemCount,
            index = player.currentMediaItemIndex.coerceAtLeast(0),
            queueIds = cachedQueueIds,
            nextMediaId = neighbors.nextId,
            previousMediaId = neighbors.previousId,
        )
        // Position samples change twice a second; only emit a new UI state when
        // a track flag or metadata field actually changed. Screens that collect
        // `player` (Home, Settings, lists) no longer recompose at 2 Hz while a
        // song is playing; live progress uses the separate `positionMs` flow.
        val previous = _player.value
        if (next.copy(positionMs = previous.positionMs) != previous) {
            _player.value = next
        }
    }

    /** Manual rescan: keeps the visible progress feedback. */
    fun scan() {
        requestScan(silent = false)
    }

    /** Startup, resume and MediaStore refreshes run without scan chrome. */
    fun scanSilently() {
        requestScan(silent = true)
    }

    fun setDownloadDestination(value: DownloadDestination) {
        settings.setDownloadDestination(value)
    }

    /**
     * Called after a website direct download was saved. The file itself was
     * already written by the download service; this clears a stale removed-song
     * marker and refreshes the library so the new track appears immediately.
     */
    fun onDirectDownloadSaved(folder: String?, displayName: String?) {
        if (folder.isNullOrBlank() || displayName.isNullOrBlank()) return
        viewModelScope.launch {
            repository.clearRemovedEntry(folder, displayName)
            scanSilently()
        }
    }

    /** MediaStore can emit a burst while a file is copied; scan once it settles. */
    fun onMediaStoreChanged() {
        mediaChangeJob?.cancel()
        mediaChangeJob = viewModelScope.launch {
            delay(MEDIA_CHANGE_DEBOUNCE_MS)
            requestScan(silent = true)
        }
    }

    private fun requestScan(silent: Boolean) {
        if (scanJob?.isActive == true) {
            if (silent) pendingSilentScan = true else pendingManualScan = true
            return
        }
        scanJob = viewModelScope.launch {
            var nextSilent = silent
            while (true) {
                repository.scan(silent = nextSilent)
                refreshMissingFiles()
                if (pendingManualScan) {
                    pendingManualScan = false
                    pendingSilentScan = false
                    nextSilent = false
                    continue
                }
                if (pendingSilentScan) {
                    pendingSilentScan = false
                    nextSilent = true
                    continue
                }
                break
            }
        }
    }

    fun refreshMissingFiles() {
        viewModelScope.launch {
            _missingFiles.value = repository.missingReferences()
        }
    }

    fun relinkMissing(oldId: Long, newId: Long) {
        viewModelScope.launch {
            repository.relinkMissing(oldId, newId)
            _missingFiles.value = repository.missingReferences()
        }
    }

    fun playSongs(
        songs: List<SongEntity>,
        startIndex: Int,
        queueId: Long? = null,
        startPositionMs: Long = 0L,
    ) {
        val player = controller
        if (player == null) {
            pendingPlay = { playSongs(songs, startIndex, queueId, startPositionMs) }
            return
        }
        if (songs.isEmpty()) return
        if (queueId == null || queueId != settings.activeQueueId.value) {
            saveActiveQueuePosition(force = true)
        }
        if (queueId == null) settings.setActiveQueue(-1) else settings.setActiveQueue(queueId)
        queueSaveGuardUntil = SystemClock.elapsedRealtime() + 1_500
        countedMediaId = -1L
        _stopAfterNotice.value = false
        clearPlayNextState(player)
        queueIdsDirty = true
        player.setMediaItems(
            songs.map(::songMediaItem),
            startIndex.coerceIn(0, songs.lastIndex),
            startPositionMs.coerceAtLeast(0),
        )
        player.prepare()
        player.play()
        player.setPlaybackParameters(PlaybackParameters(settings.playbackSpeed.value))
        publish(player)
    }

    /** Starts a song at a stored bookmark position. */
    fun playAt(song: SongEntity, positionMs: Long) {
        playSongs(listOf(song), 0, startPositionMs = positionMs)
    }

    fun playQueue(queueId: Long) {
        viewModelScope.launch {
            val queue = repository.queue(queueId) ?: return@launch
            val songs = repository.queueSongs(queueId)
            if (songs.isEmpty()) return@launch
            val start = queueStart(
                savedIndex = queue.lastIndex,
                savedPositionMs = queue.lastPositionMs,
                songCount = songs.size,
                remember = settings.rememberQueuePositions.value,
            )
            playSongs(songs, start.index, queueId, start.positionMs)
            lastQueueSaveQueue = -1
            lastQueueSaveIndex = -1
            lastQueueSavePosition = -1
        }
    }

    /** Plays a queue from an explicit row, ignoring the saved resume position. */
    fun playQueueAt(queueId: Long, index: Int) {
        viewModelScope.launch {
            val songs = repository.queueSongs(queueId)
            if (songs.isEmpty()) return@launch
            playSongs(songs, index.coerceIn(0, songs.lastIndex), queueId)
        }
    }

    fun moveQueueSong(queueId: Long, from: Int, to: Int) {
        viewModelScope.launch { repository.moveQueueSong(queueId, from, to) }
    }

    fun removeQueueSong(queueId: Long, mediaId: Long) {
        viewModelScope.launch { repository.removeQueueSong(queueId, mediaId) }
    }

    /**
     * True while a "play next" insert has temporarily turned shuffle off so the
     * requested block really plays in order. Media3's default shuffle order
     * places newly added items at random positions, so shuffle is dropped until
     * every pending play-next item has been reached, then restored.
     */
    private var playNextRestoresShuffle = false
    private val pendingPlayNextTokens = mutableSetOf<String>()
    private var playNextTokenSeq = 0L

    private fun isPendingPlayNext(player: Player, index: Int): Boolean {
        if (index !in 0 until player.mediaItemCount) return false
        val token = player.getMediaItemAt(index).playNextToken() ?: return false
        return token in pendingPlayNextTokens
    }

    /** Drops tokens that are no longer ahead of the current item. */
    private fun prunePendingPlayNext(player: Player) {
        if (pendingPlayNextTokens.isEmpty()) return
        val current = player.currentMediaItemIndex
        val ahead = HashSet<String>()
        for (index in current + 1 until player.mediaItemCount) {
            val token = player.getMediaItemAt(index).playNextToken() ?: continue
            if (token in pendingPlayNextTokens) ahead += token
        }
        pendingPlayNextTokens.retainAll(ahead)
    }

    private fun clearPlayNextState(player: Player? = null) {
        pendingPlayNextTokens.clear()
        if (playNextRestoresShuffle) {
            playNextRestoresShuffle = false
            if (player != null) player.shuffleModeEnabled = true
        }
    }

    fun enqueueNext(song: SongEntity) {
        val player = controller ?: return
        val index = player.currentMediaItemIndex
        if (player.mediaItemCount == 0 || index < 0) {
            clearPlayNextState(player)
            player.setMediaItem(songMediaItem(song))
            player.prepare()
            player.play()
            queueIdsDirty = true
            publish(player)
            return
        }
        if (player.shuffleModeEnabled) {
            playNextRestoresShuffle = true
            player.shuffleModeEnabled = false
        }
        val insertAt = playNextInsertIndex(
            itemCount = player.mediaItemCount,
            currentIndex = player.currentMediaItemIndex,
            isPendingPlayNext = { at -> isPendingPlayNext(player, at) },
        )
        val token = "pn-${++playNextTokenSeq}"
        pendingPlayNextTokens += token
        player.addMediaItem(insertAt, songMediaItem(song, token))
        queueIdsDirty = true
        publish(player)
    }

    /** Shuffle as the user sees it, including a pending one-transition override. */
    private fun shuffleState(player: Player): Boolean =
        playNextRestoresShuffle || player.shuffleModeEnabled

    fun addToQueue(song: SongEntity) {
        val player = controller ?: return
        player.addMediaItem(songMediaItem(song))
        queueIdsDirty = true
        publish(player)
    }

    /** Plays the row at [index] in the live queue without rebuilding it. */
    fun playQueueIndex(index: Int) {
        val player = controller ?: return
        if (index !in 0 until player.mediaItemCount) return
        player.seekToDefaultPosition(index)
        player.play()
        publish(player)
    }

    /** Moves a row in the live queue; named queues keep their own order. */
    fun moveCurrentQueueItem(from: Int, to: Int) {
        val player = controller ?: return
        if (from !in 0 until player.mediaItemCount) return
        if (to !in 0 until player.mediaItemCount) return
        if (from == to) return
        player.moveMediaItem(from, to)
        queueIdsDirty = true
        publish(player)
    }

    /** Removes a row from the live queue and lets Media3 pick the next item. */
    fun removeCurrentQueueItem(index: Int) {
        val player = controller ?: return
        if (index !in 0 until player.mediaItemCount) return
        player.removeMediaItem(index)
        queueIdsDirty = true
        publish(player)
    }

    fun requestDeleteSong(song: SongEntity) {
        _deleteTarget.value = song
    }

    fun cancelDeleteSong() {
        _deleteTarget.value = null
    }

    /** Removes the song from the library and queues while keeping its file. */
    fun removeSongFromLibrary(song: SongEntity) {
        _deleteTarget.value = null
        removeFromLivePlayer(song.mediaId)
        viewModelScope.launch { repository.removeFromLibrary(song.mediaId) }
    }

    /** Cleans up a song whose local file has already been deleted. */
    fun deleteLocalSong(song: SongEntity) {
        _deleteTarget.value = null
        removeFromLivePlayer(song.mediaId)
        viewModelScope.launch { repository.deleteSong(song.mediaId) }
    }

    fun restoreRemovedSongs() {
        viewModelScope.launch {
            repository.restoreRemovedSongs()
            requestScan(silent = true)
        }
    }

    private fun removeFromLivePlayer(mediaId: Long) {
        val player = controller ?: return
        var removed = false
        for (index in player.mediaItemCount - 1 downTo 0) {
            if (player.getMediaItemAt(index).mediaId.toLongOrNull() == mediaId) {
                player.removeMediaItem(index)
                removed = true
            }
        }
        if (removed) {
            queueIdsDirty = true
            publish(player)
        }
    }

    fun saveCurrentQueue(name: String) {
        val player = controller ?: return
        val ids = (0 until player.mediaItemCount).mapNotNull { index ->
            player.getMediaItemAt(index).mediaId.toLongOrNull()
        }
        val index = player.currentMediaItemIndex.coerceAtLeast(0)
        val position = player.currentPosition.coerceAtLeast(0)
        viewModelScope.launch {
            val id = repository.createQueue(
                name,
                ids,
                lastIndex = index,
                lastPositionMs = position,
            )
            settings.setActiveQueue(id)
            lastQueueSaveQueue = -1
            lastQueueSaveIndex = -1
            lastQueueSavePosition = -1
        }
    }

    fun renameQueue(id: Long, name: String) {
        viewModelScope.launch { repository.renameQueue(id, name) }
    }

    fun deleteQueue(id: Long) {
        viewModelScope.launch { repository.deleteQueue(id) }
    }

    fun createPlaylist(name: String) {
        viewModelScope.launch { repository.createPlaylist(name) }
    }

    fun createPlaylistWithSongs(name: String, songs: List<SongEntity>) {
        if (name.isBlank() || songs.isEmpty()) return
        viewModelScope.launch {
            repository.createPlaylistWithSongs(name, songs.map { it.mediaId })
        }
    }

    fun addSongsToPlaylists(playlistIds: Collection<Long>, songs: List<SongEntity>) {
        if (playlistIds.isEmpty() || songs.isEmpty()) return
        val ids = songs.map { it.mediaId }
        viewModelScope.launch {
            playlistIds.forEach { id -> repository.addToPlaylist(id, ids) }
        }
    }

    suspend fun playlistMatches(mediaIds: List<Long>): Map<Long, Int> =
        repository.playlistsContaining(mediaIds)

    fun renamePlaylist(id: Long, name: String) {
        viewModelScope.launch { repository.renamePlaylist(id, name) }
    }

    fun deletePlaylist(id: Long) {
        viewModelScope.launch { repository.deletePlaylist(id) }
    }

    fun addToPlaylist(playlistId: Long, song: SongEntity) {
        viewModelScope.launch { repository.addToPlaylist(playlistId, song.mediaId) }
    }

    fun removeFromPlaylist(playlistId: Long, song: SongEntity) {
        viewModelScope.launch { repository.removeFromPlaylist(playlistId, song.mediaId) }
    }

    fun movePlaylistSong(playlistId: Long, from: Int, to: Int) {
        viewModelScope.launch { repository.movePlaylistSong(playlistId, from, to) }
    }

    fun playlistSongs(id: Long) = repository.observePlaylistSongs(id)
    fun queueSongs(id: Long) = repository.observeQueueSongs(id)

    fun tagOverride(mediaId: Long) = repository.observeTagOverride(mediaId)

    fun saveTagOverride(
        mediaId: Long,
        title: String,
        artist: String,
        album: String,
        year: Int,
        track: Int,
    ) {
        viewModelScope.launch {
            repository.saveTagOverride(mediaId, title, artist, album, year, track)
            refreshCurrentMetadata(mediaId)
        }
    }

    fun resetTagOverride(mediaId: Long) {
        viewModelScope.launch {
            repository.deleteTagOverride(mediaId)
            refreshCurrentMetadata(mediaId)
        }
    }

    /**
     * Re-applies the current listing metadata if the edited song is already
     * playing, without rebuilding the queue. Position is restored after the
     * item replacement.
     */
    private suspend fun refreshCurrentMetadata(mediaId: Long) {
        val player = controller ?: return
        val index = player.currentMediaItemIndex
        if (index < 0 || player.currentMediaItem?.mediaId?.toLongOrNull() != mediaId) return
        val song = repository.songWithTags(mediaId) ?: return
        val position = player.currentPosition.coerceAtLeast(0)
        val wasPlaying = player.isPlaying
        runCatching {
            player.replaceMediaItem(index, songMediaItem(song))
            player.seekTo(index, position)
            if (wasPlaying) player.play()
        }
        publish(player)
    }

    fun togglePlayPause() {
        _stopAfterNotice.value = false
        val player = controller
        if (player == null) {
            pendingPlay = { togglePlayPause() }
            return
        }
        if (player.isPlaying) player.pause() else {
            if (player.mediaItemCount == 0 && songs.value.isNotEmpty()) {
                playSongs(songs.value, 0)
            } else {
                player.play()
            }
        }
        publish(player)
    }

    fun next() {
        _stopAfterNotice.value = false
        val player = controller ?: return
        if (player.hasNextMediaItem()) {
            player.seekToNextMediaItem()
        } else if (player.mediaItemCount > 0) {
            // The end of a non-looping queue: wrap instead of leaving the
            // button without a visible effect.
            player.seekToDefaultPosition(0)
            player.play()
        }
    }

    /** All previous controls use the service's persisted rule. */
    fun previous() {
        _stopAfterNotice.value = false
        controller?.seekToPrevious()
    }

    fun seekTo(positionMs: Long) {
        val ab = _abLoop.value
        val start = ab.startMs
        val end = ab.endMs
        if (start != null && end != null && (positionMs < start || positionMs > end)) {
            clearAbLoop()
        }
        controller?.seekTo(positionMs)
        controller?.let(::publish)
        _positionMs.value = positionMs.coerceAtLeast(0)
    }

    /**
     * One transport button cycles in-order, repeat-all, repeat-one and
     * shuffle. Shuffle and repeat are exclusive, which keeps the icon
     * unambiguous; the choice is still persisted in the existing settings.
     */
    fun cyclePlaybackMode() {
        val player = controller ?: return
        val next = playbackMode(shuffleState(player), player.repeatMode).next()
        pendingPlayNextTokens.clear()
        playNextRestoresShuffle = false
        player.shuffleModeEnabled = next.shuffleEnabled
        player.repeatMode = next.effectiveRepeatMode
        settings.setShuffle(next.shuffleEnabled)
        settings.setRepeatMode(next.repeatSetting)
        publish(player)
    }

    fun setSpeed(speed: Float) {
        settings.setPlaybackSpeed(speed)
        controller?.setPlaybackParameters(PlaybackParameters(speed))
    }

    fun setEqEnabled(enabled: Boolean) {
        updateEqProfile(_eq.value.profile.copy(enabled = enabled))
    }

    fun setEqGain(index: Int, gain: Float) {
        val profile = _eq.value.profile
        val gains = profile.gains.toMutableList()
        if (index !in gains.indices) return
        gains[index] = gain.coerceIn(-15f, 15f)
        updateEqProfile(
            profile.copy(gains = gains, preset = presetNameFor(gains)),
        )
    }

    fun setEqPreset(name: String) {
        val profile = _eq.value.profile
        if (!EQ_PRESETS.containsKey(name)) return
        updateEqProfile(profile.withPreset(name))
    }

    fun setEqPreampMode(mode: PreampMode) {
        updateEqProfile(_eq.value.profile.copy(preampMode = mode))
    }

    fun setEqHeadroom(value: Float) {
        updateEqProfile(_eq.value.profile.copy(headroomDb = value))
    }

    fun setEqBoost(value: Float) {
        updateEqProfile(_eq.value.profile.copy(boostDb = value))
    }

    fun setEqBass(value: Float) {
        updateEqProfile(_eq.value.profile.copy(bass = value))
    }

    fun setEqVirtualizer(value: Float) {
        updateEqProfile(_eq.value.profile.copy(virtualizer = value))
    }

    fun setEqBalance(value: Float) {
        updateEqProfile(_eq.value.profile.copy(balance = value))
    }

    fun setEqPerDevice(enabled: Boolean) {
        _eq.value = _eq.value.copy(perDevice = enabled)
        pushEq()
    }

    fun refreshEq() {
        controller?.let(::refreshEq)
    }

    fun markAbStart() {
        val player = controller ?: return
        val start = player.currentPosition.coerceAtLeast(0L)
        _abLoop.value = AbLoopUiState(startMs = start)
        sendAbLoop(player, start, -1L)
    }

    fun markAbEnd() {
        val player = controller ?: return
        val start = _abLoop.value.startMs ?: return
        val end = player.currentPosition.coerceAtLeast(0L)
        if (end <= start + 250L) {
            _abLoop.value = AbLoopUiState(startMs = start)
            return
        }
        _abLoop.value = AbLoopUiState(startMs = start, endMs = end)
        sendAbLoop(player, start, end)
    }

    fun clearAbLoop() {
        if (_abLoop.value.startMs == null && _abLoop.value.endMs == null) return
        _abLoop.value = AbLoopUiState()
        val player = controller ?: return
        player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_AB_CLEAR, Bundle.EMPTY),
            Bundle.EMPTY,
        )
    }

    private fun sendAbLoop(player: MediaController, start: Long, end: Long) {
        val args = Bundle().apply {
            putLong("startMs", start)
            putLong("endMs", end)
        }
        player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_AB_SET, Bundle.EMPTY),
            args,
        )
    }

    private fun refreshAbLoop(player: MediaController) {
        val future = player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_AB_GET, Bundle.EMPTY),
            Bundle.EMPTY,
        )
        future.addListener(
            {
                runCatching {
                    val extras = future.get().extras
                    val start = extras.getLong("startMs", -1L)
                    val end = extras.getLong("endMs", -1L)
                    _abLoop.value = if (start >= 0L) {
                        AbLoopUiState(
                            startMs = start,
                            endMs = end.takeIf { it > start },
                        )
                    } else {
                        AbLoopUiState()
                    }
                }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    fun toggleStopAfter() {
        val next = !_stopAfter.value
        _stopAfter.value = next
        if (next) _stopAfterNotice.value = false
        val player = controller ?: return
        val args = Bundle().apply { putBoolean("enabled", next) }
        player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_STOP_AFTER_SET, Bundle.EMPTY),
            args,
        )
    }

    private fun refreshStopAfter(player: MediaController) {
        val future = player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_STOP_AFTER_GET, Bundle.EMPTY),
            Bundle.EMPTY,
        )
        future.addListener(
            {
                runCatching {
                    val enabled = future.get().extras.getBoolean("enabled", false)
                    val wasEnabled = _stopAfter.value
                    _stopAfter.value = enabled
                    if (
                        wasEnabled &&
                        !enabled &&
                        !player.isPlaying &&
                        player.currentPosition <= 1_500L
                    ) {
                        _stopAfterNotice.value = true
                    }
                }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    private fun updateEqProfile(profile: EqProfile) {
        _eq.value = _eq.value.copy(profile = profile.cleaned())
        pushEq()
    }

    private fun pushEq() {
        val player = controller ?: return
        val state = _eq.value
        val profile = state.profile
        val args = Bundle().apply {
            putBoolean("enabled", profile.enabled)
            putFloatArray("gains", profile.gains.toFloatArray())
            putString("preampMode", profile.preampMode.id)
            putFloat("headroomDb", profile.headroomDb)
            putFloat("boostDb", profile.boostDb)
            putFloat("bass", profile.bass)
            putFloat("virtualizer", profile.virtualizer)
            putFloat("balance", profile.balance)
            putString("preset", profile.preset)
            putBoolean("perDevice", state.perDevice)
        }
        val future = player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_EQ_SET, Bundle.EMPTY),
            args,
        )
        future.addListener(
            {
                runCatching { applyEqExtras(future.get().extras) }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    private fun refreshEq(player: MediaController) {
        val future = player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_EQ_GET, Bundle.EMPTY),
            Bundle.EMPTY,
        )
        future.addListener(
            {
                runCatching { applyEqExtras(future.get().extras) }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    private fun applyEqExtras(extras: Bundle?) {
        if (extras == null) return
        val gains = extras.getFloatArray("gains")?.toList()
        val current = _eq.value.profile
        val profile = EqProfile(
            enabled = extras.getBoolean("enabled", current.enabled),
            gains = gains ?: current.gains,
            preset = extras.getString("preset") ?: current.preset,
            preampMode = PreampMode.fromId(
                extras.getString("preampMode") ?: current.preampMode.id
            ),
            headroomDb = extras.getFloat("headroomDb", current.headroomDb),
            boostDb = extras.getFloat("boostDb", current.boostDb),
            bass = extras.getFloat("bass", current.bass),
            virtualizer = extras.getFloat("virtualizer", current.virtualizer),
            balance = extras.getFloat("balance", current.balance),
        ).cleaned()
        _eq.value = EqUiState(
            profile = profile,
            perDevice = extras.getBoolean("perDevice", _eq.value.perDevice),
            deviceName = extras.getString("deviceName") ?: _eq.value.deviceName,
            virtualizerAvailable = extras.getBoolean(
                "virtualizerAvailable",
                _eq.value.virtualizerAvailable,
            ),
        )
    }

    fun startSleepTime(hours: Int, minutes: Int, waitTillEnd: Boolean, fade: Boolean) {
        if (hours <= 0 && minutes <= 0) return
        settings.setSleepDefaults(
            hours = hours,
            minutes = minutes,
            tracks = settings.sleepTracks.value,
            waitTillEnd = waitTillEnd,
            fade = fade,
        )
        sendSleep(
            PlaybackService.CMD_SLEEP_SET,
            Bundle().apply {
                putString("mode", "time")
                putInt("hours", hours)
                putInt("minutes", minutes)
                putBoolean("waitTillEnd", waitTillEnd)
                putBoolean("fade", fade)
            },
        )
    }

    fun startSleepTracks(tracks: Int, fade: Boolean) {
        val count = tracks.coerceIn(1, 99)
        settings.setSleepDefaults(
            hours = settings.sleepHours.value,
            minutes = settings.sleepMinutes.value,
            tracks = count,
            waitTillEnd = false,
            fade = fade,
        )
        sendSleep(
            PlaybackService.CMD_SLEEP_SET,
            Bundle().apply {
                putString("mode", "tracks")
                putInt("tracks", count)
                putBoolean("fade", fade)
            },
        )
    }

    fun cancelSleep() {
        sendSleep(PlaybackService.CMD_SLEEP_CANCEL, Bundle.EMPTY)
    }

    private fun sendSleep(action: String, args: Bundle) {
        val player = controller ?: return
        val future = player.sendCustomCommand(SessionCommand(action, Bundle.EMPTY), args)
        future.addListener(
            {
                runCatching { applySleep(future.get().extras) }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    private fun refreshSleep(player: MediaController) {
        val future = player.sendCustomCommand(
            SessionCommand(PlaybackService.CMD_SLEEP_GET, Bundle.EMPTY),
            Bundle.EMPTY,
        )
        future.addListener(
            {
                runCatching { applySleep(future.get().extras) }
            },
            ContextCompat.getMainExecutor(app),
        )
    }

    private fun applySleep(extras: Bundle?) {
        if (extras == null) return
        _sleep.value = SleepUiState(
            mode = extras.getString("mode") ?: "off",
            remainingMs = extras.getLong("remainingMs", 0),
            totalMs = extras.getLong("totalMs", 0),
            tracksLeft = extras.getInt("tracksLeft", 0),
            waitTillEnd = extras.getBoolean("waitTillEnd", false),
            fade = extras.getBoolean("fade", true),
            pendingStop = extras.getBoolean("pendingStop", false),
        )
    }

    fun setPreviousAlways(value: Boolean) = settings.setPreviousAlways(value)
    fun setMinPlayPercent(value: Int) = settings.setMinPlayPercent(value)
    fun setFadeInMs(value: Int) = settings.setFadeInMs(value)
    fun setFadeOutMs(value: Int) = settings.setFadeOutMs(value)

    fun setLanguage(value: String) = settings.setLanguage(value)
    fun setTheme(value: String) = settings.setTheme(value)
    fun setEqLayout(value: String) = settings.setEqLayout(value)
    fun setAccent(value: String) = settings.setAccent(value)
    fun setThemePack(value: String) = settings.setThemePack(value)
    fun setCustomThemeImage(value: String?) = settings.setCustomThemeImage(value)
    fun setIncludeOnly(value: Boolean) = settings.setIncludeOnly(value)
    fun setQueueConflict(value: String) = settings.setQueueConflict(value)
    fun setLibrarySort(value: String) = settings.setLibrarySort(value)
    fun setLibrarySortDescending(value: Boolean) = settings.setLibrarySortDescending(value)
    fun setFavoriteSort(value: String) = settings.setFavoriteSort(value)
    fun setFavoriteSortDescending(value: Boolean) = settings.setFavoriteSortDescending(value)
    fun setStatsUnit(value: String) = settings.setStatsUnit(value)
    fun setRememberQueuePositions(value: Boolean) = settings.setRememberQueuePositions(value)
    fun setLyricsFontSize(value: Float) = settings.setLyricsFontSize(value)
    fun setLyricsOpacity(value: Float) = settings.setLyricsOpacity(value)
    fun setVisualizer(value: Boolean) = settings.setVisualizer(value)

    fun setFloatingLyrics(value: Boolean) {
        settings.setFloatingLyrics(value)
        refreshFloatingOverlay()
    }

    fun setFloatingLyricsLocked(value: Boolean) {
        settings.setFloatingLyricsLocked(value)
        refreshFloatingOverlay()
    }

    fun setFloatingFontSize(value: Float) = settings.setFloatingFontSize(value)

    fun setFloatingWidthDp(value: Int) = settings.setFloatingWidthDp(value)

    fun resetLyricsAppearance() = settings.resetLyricsAppearance()

    fun setLockScreenPlayer(value: Boolean) = settings.setLockScreenPlayer(value)

    fun setFloatingPlayedColor(value: Int?) = settings.setFloatingPlayedColor(value)

    fun setFloatingUnplayedColor(value: Int?) = settings.setFloatingUnplayedColor(value)

    suspend fun exportBackup(): String = backupManager.export(settings)

    fun previewBackup(text: String): BackupPreview = LiltBackup.decode(text).preview()

    /** Replaces user-owned data and applies the restored settings to the running player. */
    suspend fun restoreBackup(text: String): RestoreSummary {
        val backup = withContext(Dispatchers.IO) { LiltBackup.decode(text) }
        val result = backupManager.restore(backup, settings)
        result.eq?.let { eq ->
            _eq.value = _eq.value.copy(
                profile = eq.toProfile(),
                perDevice = eq.perDevice,
            )
            pushEq()
        }
        controller?.let { player ->
            pendingPlayNextTokens.clear()
            playNextRestoresShuffle = false
            player.setPlaybackParameters(PlaybackParameters(settings.playbackSpeed.value))
            val mode = playbackMode(
                settings.shuffle.value,
                when (settings.repeatMode.value) {
                    "all" -> Player.REPEAT_MODE_ALL
                    "one" -> Player.REPEAT_MODE_ONE
                    else -> Player.REPEAT_MODE_OFF
                },
            )
            player.shuffleModeEnabled = mode.shuffleEnabled
            player.repeatMode = mode.effectiveRepeatMode
        }
        refreshFloatingOverlay()
        _missingFiles.value = repository.missingReferences()
        return result.summary
    }

    /** Asks the playback service to add or remove the overlay from current preferences. */
    fun refreshFloatingOverlay() {
        runCatching {
            app.startService(
                Intent(app, PlaybackService::class.java)
                    .setAction(PlaybackService.ACTION_FLOATING_REFRESH),
            )
        }
    }

    private var lyricsScreenVisible = false

    /**
     * Hides the floating lyrics only while the in-app full-screen lyrics page
     * (or editor) is on screen; the preference, permission and saved position
     * stay untouched so leaving the page restores the overlay.
     */
    fun setLyricsScreenVisible(visible: Boolean) {
        if (lyricsScreenVisible == visible) return
        lyricsScreenVisible = visible
        runCatching {
            app.startService(
                Intent(app, PlaybackService::class.java)
                    .setAction(PlaybackService.ACTION_LYRICS_SCREEN_VISIBLE)
                    .putExtra(PlaybackService.EXTRA_LYRICS_SCREEN_VISIBLE, visible),
            )
        }
    }

    fun toggleFavorite(mediaId: Long) {
        if (mediaId <= 0) return
        viewModelScope.launch { repository.toggleFavorite(mediaId) }
    }

    fun setFavorite(mediaIds: Collection<Long>, favorite: Boolean) {
        val ids = mediaIds.filter { it > 0 }.distinct()
        if (ids.isEmpty()) return
        viewModelScope.launch { repository.setFavorite(ids, favorite) }
    }

    fun addSongsToQueue(songs: List<SongEntity>) {
        if (songs.isEmpty()) return
        controller?.addMediaItems(songs.map(::songMediaItem))
    }

    fun addSongsToPlaylist(playlistId: Long, songs: List<SongEntity>) {
        if (songs.isEmpty()) return
        viewModelScope.launch { repository.addToPlaylist(playlistId, songs.map { it.mediaId }) }
    }

    fun removeSongsFromPlaylist(playlistId: Long, songs: List<SongEntity>) {
        if (songs.isEmpty()) return
        val ids = songs.map { it.mediaId }
        viewModelScope.launch {
            playlistEditLock.withLock { repository.removeFromPlaylist(playlistId, ids) }
        }
    }

    /**
     * Undoes a batch removal: every song goes back to the index it was cut
     * from, so the playlist keeps the order it had before the removal.
     */
    fun restoreRemovedPlaylistSongs(playlistId: Long, songs: List<Pair<SongEntity, Int>>) {
        if (songs.isEmpty()) return
        val entries = songs.map { (song, index) -> song.mediaId to index }
        viewModelScope.launch {
            playlistEditLock.withLock { repository.restorePlaylistSongs(playlistId, entries) }
        }
    }

    fun clearHistory() {
        viewModelScope.launch { repository.clearHistory() }
    }

    fun addBookmark(positionMs: Long, note: String) {
        val mediaId = _player.value.mediaId
        if (mediaId <= 0) return
        viewModelScope.launch {
            repository.addBookmark(mediaId, positionMs, note)
        }
    }

    fun deleteBookmark(id: Long) {
        viewModelScope.launch { repository.deleteBookmark(id) }
    }

    fun recordSearch(query: String) {
        viewModelScope.launch { repository.recordSearch(query) }
    }

    fun clearSearchHistory() {
        viewModelScope.launch { repository.clearSearchHistory() }
    }

    fun lyricsFor(mediaId: Long): kotlinx.coroutines.flow.Flow<LyricsEntity?> =
        repository.observeLyrics(mediaId)

    fun saveLyrics(mediaId: Long, text: String, offsetMs: Int = 0) {
        viewModelScope.launch { repository.saveLyrics(mediaId, text, offsetMs) }
    }

    fun setLyricsOffset(mediaId: Long, offsetMs: Int) {
        viewModelScope.launch { repository.setLyricsOffset(mediaId, offsetMs) }
    }

    fun deleteLyrics(mediaId: Long) {
        viewModelScope.launch { repository.deleteLyrics(mediaId) }
    }

    fun lyricsFetchFor(mediaId: Long): kotlinx.coroutines.flow.Flow<LyricsFetchEntity?> =
        repository.observeLyricsFetch(mediaId)

    fun retryOnlineLyrics(mediaId: Long) {
        if (!settings.onlineLyrics.value) return
        viewModelScope.launch {
            val song = repository.songWithTags(mediaId) ?: return@launch
            repository.setLyricsAutoFetch(mediaId, true)
            repository.clearLyricsFetchState(mediaId)
            OnlineLyricsEngine.fetchLrclib(
                context = app,
                mediaId = mediaId,
                title = song.title,
                artist = song.artist,
                album = song.album,
                durationMs = song.durationMs,
                force = true,
            )
        }
    }

    private fun defaultKeyword(title: String, artist: String): String {
        val clean = artist.trim()
        return if (clean.isEmpty() || clean.equals("unknown artist", true)) {
            title
        } else {
            "$title $clean"
        }
    }

    fun openLyricsSearch(mediaId: Long) {
        if (!settings.onlineLyrics.value) return
        viewModelScope.launch {
            val song = repository.songWithTags(mediaId) ?: return@launch
            val keyword = defaultKeyword(song.title, song.artist)
            _lyricsSearch.value = LyricsSearchUiState(
                mediaId = mediaId,
                keyword = keyword,
                loading = true,
            )
            runLyricsSearch(song, keyword)
        }
    }

    fun setLyricsSearchKeyword(value: String) {
        val state = _lyricsSearch.value
        if (state.mediaId > 0) {
            _lyricsSearch.value = state.copy(keyword = value)
        }
    }

    fun refreshLyricsSearch() {
        val state = _lyricsSearch.value
        if (state.mediaId <= 0 || state.keyword.isBlank()) return
        viewModelScope.launch {
            val song = repository.songWithTags(state.mediaId) ?: return@launch
            _lyricsSearch.value = state.copy(
                hits = emptyList(),
                statuses = emptyList(),
                selected = 0,
                preview = "",
                previewFor = null,
                previewError = "",
                loading = true,
                previewLoading = false,
            )
            runLyricsSearch(song, state.keyword)
        }
    }

    private suspend fun runLyricsSearch(song: SongEntity, keyword: String) {
        val result = try {
            OnlineLyricsEngine.searchHits(
                context = app,
                keyword = keyword,
                title = song.title,
                artist = song.artist,
                album = song.album,
                durationMs = song.durationMs,
            )
        } catch (error: Exception) {
            val state = _lyricsSearch.value
            _lyricsSearch.value = state.copy(
                loading = false,
                previewError = "搜索失败：${error.message ?: "未知错误"}",
            )
            return
        }
        val current = _lyricsSearch.value
        if (current.mediaId != song.mediaId) return
        val first = result.hits.firstOrNull()
        _lyricsSearch.value = current.copy(
            hits = result.hits,
            statuses = result.statuses,
            selected = 0,
            preview = first?.text.orEmpty(),
            previewFor = if (first != null) 0 else null,
            previewError = "",
            loading = false,
            previewLoading = first != null && first.text.isNullOrBlank(),
        )
        if (first == null) return
        if (!first.text.isNullOrBlank()) return
        previewFirstPlayable(song.mediaId, result.hits)
    }

    /**
     * Auto-picks the first result that actually has lyrics. NetEase and QQ
     * only reveal this after fetching, so try a few candidates instead of
     * stopping on a version with an empty lyric.
     */
    private suspend fun previewFirstPlayable(
        mediaId: Long,
        hits: List<LyricsSearchHit>,
    ) {
        val attempts = minOf(hits.size, 3)
        for (index in 0 until attempts) {
            val hit = hits[index]
            val text = if (!hit.text.isNullOrBlank()) {
                hit.text
            } else {
                _lyricsSearch.value = _lyricsSearch.value.copy(
                    selected = index,
                    preview = "",
                    previewFor = index,
                    previewError = "",
                    previewLoading = true,
                )
                OnlineLyricsEngine.hitLyric(app, hit)
            }
            val state = _lyricsSearch.value
            if (state.mediaId != mediaId) return
            if (!text.isNullOrBlank()) {
                _lyricsSearch.value = state.copy(
                    selected = index,
                    preview = text,
                    previewFor = index,
                    previewError = "",
                    previewLoading = false,
                )
                return
            }
        }
        val state = _lyricsSearch.value
        _lyricsSearch.value = state.copy(
            preview = "",
            previewFor = null,
            previewError = "前几个版本没有歌词，请选择其他结果。",
            previewLoading = false,
        )
    }

    fun selectLyricsHit(index: Int) {
        val state = _lyricsSearch.value
        val hit = state.hits.getOrNull(index) ?: return
        if (!hit.text.isNullOrBlank()) {
            _lyricsSearch.value = state.copy(
                selected = index,
                preview = hit.text,
                previewFor = index,
                previewError = "",
                previewLoading = false,
            )
            return
        }
        _lyricsSearch.value = state.copy(
            selected = index,
            preview = "",
            previewFor = index,
            previewError = "",
            previewLoading = true,
        )
        viewModelScope.launch { loadLyricsPreview(state.mediaId, hit, index) }
    }

    private suspend fun loadLyricsPreview(
        mediaId: Long,
        hit: LyricsSearchHit,
        index: Int,
    ) {
        val text = try {
            OnlineLyricsEngine.hitLyric(app, hit)
        } catch (error: Exception) {
            null
        }
        val state = _lyricsSearch.value
        if (state.mediaId != mediaId || state.selected != index) return
        _lyricsSearch.value = state.copy(
            preview = text.orEmpty(),
            previewFor = index,
            previewLoading = false,
            previewError = if (text.isNullOrBlank()) "这个版本没有歌词。" else "",
        )
    }

    fun saveSelectedLyricsHit() {
        val state = _lyricsSearch.value
        val hit = state.hits.getOrNull(state.selected) ?: return
        if (state.previewFor != state.selected || state.preview.isBlank()) return
        viewModelScope.launch {
            repository.saveFetchedLyrics(
                mediaId = state.mediaId,
                text = state.preview,
                source = LyricsSource.LRCLIB,
                provider = hit.provider,
            )
            _lyricsSearch.value = LyricsSearchUiState()
        }
    }

    fun dismissLyricsSearch() {
        _lyricsSearch.value = LyricsSearchUiState()
    }

    fun setOnlineLyrics(value: Boolean) {
        settings.setOnlineLyrics(value)
    }

    fun setLyricsProvider(value: String) {
        settings.setLyricsProvider(value)
        // A cached miss from the previous source must not hide the new one.
        viewModelScope.launch { OnlineLyricsEngine.clearAll(app) }
    }
    fun setLyricsSimplified(value: Boolean) = settings.setLyricsSimplified(value)
    fun setLyricsTranslation(value: Boolean) = settings.setLyricsTranslation(value)

    fun clearLyricsFetchCache() {
        viewModelScope.launch {
            OnlineLyricsEngine.clearAll(app)
            _lyricsCacheStatus.value = "歌词获取缓存已清理"
        }
    }

    fun setFolderRule(path: String, kind: String, on: Boolean) {
        viewModelScope.launch { repository.setRule(path, kind, on) }
    }

    fun exportQueue(queueId: Long, uri: Uri) {
        viewModelScope.launch {
            val songs = repository.queueSongs(queueId)
            val text = dev.lilt.player.library.M3u.write(songs)
            runCatching {
                app.contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(text.toByteArray())
                }
            }
        }
    }

    fun importQueue(uri: Uri, name: String) {
        viewModelScope.launch {
            val text = runCatching {
                app.contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText() }
            }.getOrNull() ?: return@launch
            val songs = repository.resolveTargets(dev.lilt.player.library.M3u.parseTargets(text))
            if (songs.isNotEmpty()) repository.createQueue(name, songs.map { it.mediaId })
        }
    }

    fun exportPlaylist(playlistId: Long, uri: Uri) {
        viewModelScope.launch {
            val songs = repository.playlistSongs(playlistId)
            val text = dev.lilt.player.library.M3u.write(songs)
            runCatching {
                app.contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(text.toByteArray())
                }
            }
        }
    }

    fun importPlaylist(uri: Uri, name: String) {
        viewModelScope.launch {
            val text = runCatching {
                app.contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText() }
            }.getOrNull() ?: return@launch
            val songs = repository.resolveTargets(dev.lilt.player.library.M3u.parseTargets(text))
            if (songs.isNotEmpty()) {
                val id = repository.createPlaylist(name)
                songs.forEach { repository.addToPlaylist(id, it.mediaId) }
            }
        }
    }

    fun checkForUpdates() {
        val snapshot = _update.value
        if (snapshot.checking || snapshot.downloading) return
        val current = UpdateChecker.currentVersion(app)
        _update.value = snapshot.copy(
            currentVersion = current,
            checking = true,
            downloading = false,
            latestVersion = null,
            releaseUrl = null,
            progress = null,
            downloadedPath = null,
            upToDate = false,
            noRelease = false,
            error = null,
        )
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                UpdateChecker.fetchLatestRelease(
                    current,
                    "Lilt/$current (https://github.com/${UpdateChecker.REPO})",
                )
            }
            when (result) {
                is UpdateCheckResult.NoRelease -> _update.update {
                    it.copy(checking = false, noRelease = true)
                }
                is UpdateCheckResult.UpToDate -> _update.update {
                    it.copy(
                        checking = false,
                        upToDate = true,
                        latestVersion = result.latest,
                    )
                }
                is UpdateCheckResult.Error -> _update.update {
                    it.copy(checking = false, error = result.message)
                }
                is UpdateCheckResult.Available -> {
                    _update.update {
                        it.copy(
                            checking = false,
                            latestVersion = result.version,
                            releaseUrl = result.releaseUrl,
                        )
                    }
                    val apkUrl = result.apkUrl
                    if (apkUrl.isNullOrBlank()) {
                        _update.update {
                            it.copy(
                                downloading = false,
                                error = "The latest release has no APK asset.",
                            )
                        }
                        return@launch
                    }
                    _update.update { it.copy(downloading = true, progress = null) }
                    runCatching {
                        withContext(Dispatchers.IO) {
                            UpdateChecker.downloadApk(
                                context = app,
                                url = apkUrl,
                                version = result.version,
                            ) { received, total ->
                                val fraction = total?.takeIf { it > 0 }?.let {
                                    (received.toFloat() / it).coerceIn(0f, 1f)
                                }
                                _update.update { state ->
                                    state.copy(downloading = true, progress = fraction)
                                }
                            }
                        }
                    }.onSuccess { file ->
                        _update.update {
                            it.copy(
                                downloading = false,
                                progress = 1f,
                                downloadedPath = file.absolutePath,
                                error = null,
                            )
                        }
                    }.onFailure { error ->
                        _update.update {
                            it.copy(
                                downloading = false,
                                error = error.message ?: error.javaClass.simpleName,
                            )
                        }
                    }
                }
            }
        }
    }

    fun installDownloadedUpdate() {
        val path = _update.value.downloadedPath ?: return
        val file = File(path)
        if (!file.exists()) {
            _update.update { it.copy(error = "The downloaded APK is missing.") }
            return
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
            !app.packageManager.canRequestPackageInstalls()
        ) {
            runCatching {
                app.startActivity(
                    Intent(
                        AndroidSettings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                        Uri.parse("package:${app.packageName}"),
                    ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                )
            }
            _update.update {
                it.copy(error = "Allow Lilt to install unknown apps, then tap Install again.")
            }
            return
        }
        runCatching {
            val uri = FileProvider.getUriForFile(
                app,
                "${app.packageName}.fileprovider",
                file,
            )
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            app.startActivity(intent)
            _update.update { it.copy(error = null) }
        }.onFailure { error ->
            _update.update {
                it.copy(error = error.message ?: "Could not open the installer.")
            }
        }
    }

    override fun onCleared() {
        controller?.removeListener(listener)
        controllerFuture?.let { if (it.isDone && !it.isCancelled) runCatching { it.get().release() } }
        controller = null
        controllerFuture = null
        super.onCleared()
    }

}
