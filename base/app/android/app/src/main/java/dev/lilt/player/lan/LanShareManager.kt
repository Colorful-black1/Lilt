package dev.lilt.player.lan

import android.content.Context
import android.content.Intent
import androidx.core.content.ContextCompat
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

/** UI-facing state for the Android LAN sharing service. */
object LanShareManager {
    private val _state = MutableStateFlow(LanShareState())
    val state: StateFlow<LanShareState> = _state.asStateFlow()

    fun start(context: Context) {
        val current = _state.value
        if (current.active || current.starting) return
        _state.value = current.copy(starting = true, error = null)
        val intent = Intent(context, LanShareService::class.java).setAction(LanShareService.ACTION_START)
        runCatching { ContextCompat.startForegroundService(context, intent) }.onFailure { error ->
            val zh = context.getSharedPreferences("lilt_settings", Context.MODE_PRIVATE)
                .getString("language", "en") == "zh"
            _state.value = current.copy(
                starting = false,
                active = false,
                error = if (zh) "无法启动共享服务" else "Could not start sharing",
            )
        }
    }

    fun stop(context: Context) {
        if (!_state.value.active && !_state.value.starting) return
        val intent = Intent(context, LanShareService::class.java).setAction(LanShareService.ACTION_STOP)
        runCatching { context.startService(intent) }.onFailure { error ->
            _state.update { it.copy(starting = false, error = error.message) }
        }
    }

    fun refreshCode(context: Context) {
        if (!_state.value.active) return
        val intent = Intent(context, LanShareService::class.java).setAction(LanShareService.ACTION_REFRESH_CODE)
        runCatching { context.startService(intent) }
    }

    fun disconnectAll(context: Context) {
        if (!_state.value.active) return
        val intent = Intent(context, LanShareService::class.java).setAction(LanShareService.ACTION_DISCONNECT_ALL)
        runCatching { context.startService(intent) }
    }

    fun unpairAll(context: Context) {
        if (!_state.value.active) return
        val intent = Intent(context, LanShareService::class.java).setAction(LanShareService.ACTION_UNPAIR_ALL)
        runCatching { context.startService(intent) }
    }

    internal fun update(state: LanShareState) {
        _state.value = state
    }

    internal fun markFailed(error: String, pairedDevices: List<String>) {
        _state.value = LanShareState(error = error, pairedDevices = pairedDevices)
    }

    internal fun markInactive(pairedDevices: List<String>) {
        _state.value = LanShareState(pairedDevices = pairedDevices)
    }
}
