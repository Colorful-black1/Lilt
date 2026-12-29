package dev.lilt.player.download

import android.content.Context
import androidx.core.content.ContextCompat
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

data class DirectDownloadRequest(
    val url: String,
    val pageUrl: String,
    val title: String,
    val artist: String,
    val mime: String = "",
    val contentDisposition: String = "",
    val userAgent: String = "",
    val cookie: String = "",
)

enum class DirectDownloadPhase { IDLE, PREPARING, DOWNLOADING, SAVING, SUCCESS, ERROR, CANCELLED }

data class DirectDownloadState(
    val phase: DirectDownloadPhase = DirectDownloadPhase.IDLE,
    val title: String = "",
    val artist: String = "",
    val received: Long = 0L,
    val total: Long? = null,
    val savedName: String? = null,
    val savedFolder: String? = null,
    val savedLocation: String? = null,
    val inLibrary: Boolean? = null,
    val error: String? = null,
) {
    val active: Boolean
        get() = phase == DirectDownloadPhase.PREPARING ||
            phase == DirectDownloadPhase.DOWNLOADING ||
            phase == DirectDownloadPhase.SAVING
}

object DirectDownloadManager {
    private val _state = MutableStateFlow(DirectDownloadState())
    val state: StateFlow<DirectDownloadState> = _state.asStateFlow()

    fun start(context: Context, request: DirectDownloadRequest) {
        if (_state.value.active) return
        _state.value = DirectDownloadState(
            phase = DirectDownloadPhase.PREPARING,
            title = request.title,
            artist = request.artist,
        )
        val intent = DirectDownloadService.startIntent(context, request)
        runCatching { ContextCompat.startForegroundService(context, intent) }.onFailure {
            val zh = context.getSharedPreferences("lilt_settings", Context.MODE_PRIVATE)
                .getString("language", "en") == "zh"
            _state.value = DirectDownloadState(
                phase = DirectDownloadPhase.ERROR,
                title = request.title,
                artist = request.artist,
                error = if (zh) "无法启动下载服务" else "Could not start the download service",
            )
        }
    }

    fun cancel(context: Context) {
        if (!_state.value.active) return
        runCatching { context.startService(DirectDownloadService.cancelIntent(context)) }
    }

    fun clear() {
        if (!_state.value.active) _state.value = DirectDownloadState()
    }

    internal fun update(value: DirectDownloadState) {
        _state.value = value
    }
}
