package dev.lilt.player.lan

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import dev.lilt.player.MainActivity
import dev.lilt.player.data.LiltDatabase
import dev.lilt.player.data.MusicRepository
import dev.lilt.player.data.SettingsStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * User-started foreground service that hosts the LAN library server while the
 * phone is sharing. It uses the connectedDevice foreground type (no Android 15
 * six-hour dataSync limit) and keeps Wi-Fi/CPU awake so a locked phone can
 * still serve music to the paired PC.
 */
class LanShareService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var startJob: Job? = null
    private var server: LanServer? = null
    private lateinit var settings: SettingsStore
    private lateinit var trust: LanTrustStore
    private var wifiLock: WifiManager.WifiLock? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private val notifications by lazy { getSystemService(NotificationManager::class.java) }

    private val isZh: Boolean
        get() = settings.language.value == "zh"

    private fun text(en: String, zh: String): String = if (isZh) zh else en

    override fun onCreate() {
        super.onCreate()
        settings = SettingsStore(applicationContext)
        trust = LanTrustStore(applicationContext)
        ensureChannel()
        LanShareManager.update(LanShareState(starting = true, pairedDevices = pairedDeviceNames()))
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action != ACTION_START && server == null && startJob?.isActive != true) {
            // A stale button/action arrived after the process or service was
            // gone; never start a non-foreground service just to fail.
            LanShareManager.markInactive(pairedDeviceNames())
            stopSelf()
            return START_NOT_STICKY
        }
        when (intent?.action) {
            ACTION_START -> {
                startForeground(NOTIFICATION_ID, buildNotification(LanShareManager.state.value))
                if (server == null && startJob?.isActive != true) {
                    acquireLocks()
                    startJob = scope.launch { startServer() }
                }
            }
            ACTION_STOP -> scope.launch {
                stopServerAndSelf()
            }
            ACTION_REFRESH_CODE -> server?.rotatePairingCode()
            ACTION_DISCONNECT_ALL -> server?.disconnectAll("disconnected")
            ACTION_UNPAIR_ALL -> server?.unpairAllDevices("unpaired")
            else -> {
                stopSelf()
                return START_NOT_STICKY
            }
        }
        return START_NOT_STICKY
    }

    private suspend fun startServer() {
        try {
            val appContext = applicationContext
            val db = LiltDatabase.get(appContext)
            val repository = MusicRepository(appContext, db, settings)
            val ledger = LanLedgerStore(appContext)
            val started = LanServer(
                context = appContext,
                repository = repository,
                db = db,
                settings = settings,
                trust = trust,
                ledger = ledger,
                onStateChanged = { state ->
                    LanShareManager.update(state)
                    if (state.active) updateNotification(state)
                },
            )
            started.start()
            server = started
            LanShareManager.update(started.currentState())
            updateNotification(started.currentState())
        } catch (error: Throwable) {
            releaseLocks()
            val message = error.message ?: text("Could not start sharing", "无法启动共享")
            LanShareManager.markFailed(message, pairedDeviceNames())
            withContext(Dispatchers.Main) {
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
            }
        }
    }

    private suspend fun stopServerAndSelf() {
        startJob?.cancel()
        startJob = null
        val current = server
        server = null
        runCatching { current?.stop() }
        releaseLocks()
        withContext(Dispatchers.Main) {
            LanShareManager.markInactive(pairedDeviceNames())
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                stopForeground(STOP_FOREGROUND_REMOVE)
            } else {
                @Suppress("DEPRECATION")
                stopForeground(true)
            }
            stopSelf()
        }
    }

    override fun onDestroy() {
        startJob?.cancel()
        runCatching { server?.stop() }
        server = null
        releaseLocks()
        scope.cancel()
        LanShareManager.markInactive(pairedDeviceNames())
        super.onDestroy()
    }

    private fun pairedDeviceNames(): List<String> = trust.devices().map { it.name }.sorted()

    private fun acquireLocks() {
        if (wifiLock == null) {
            val wifi = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
            wifiLock = runCatching {
                wifi?.createWifiLock(
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                        WifiManager.WIFI_MODE_FULL_LOW_LATENCY
                    } else {
                        @Suppress("DEPRECATION")
                        WifiManager.WIFI_MODE_FULL_HIGH_PERF
                    },
                    "lilt:lan-share",
                )?.apply {
                    setReferenceCounted(false)
                    acquire()
                }
            }.getOrNull()
        }
        if (wakeLock == null) {
            val power = applicationContext.getSystemService(Context.POWER_SERVICE) as? PowerManager
            wakeLock = runCatching {
                power?.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lilt:lan-share")?.apply {
                    setReferenceCounted(false)
                    acquire()
                }
            }.getOrNull()
        }
    }

    private fun releaseLocks() {
        runCatching { if (wifiLock?.isHeld == true) wifiLock?.release() }
        wifiLock = null
        runCatching { if (wakeLock?.isHeld == true) wakeLock?.release() }
        wakeLock = null
    }

    private fun ensureChannel() {
        if (notifications.getNotificationChannel(CHANNEL_ID) != null) return
        val channel = NotificationChannel(
            CHANNEL_ID,
            text("Phone library sharing", "手机曲库共享"),
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = text(
                "Keeps the local Lilt library available to a paired PC",
                "让已配对的电脑在本机局域网内读取曲库",
            )
            setShowBadge(false)
        }
        notifications.createNotificationChannel(channel)
    }

    private fun buildNotification(state: LanShareState): Notification {
        val contentIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val stopIntent = PendingIntent.getService(
            this,
            1,
            Intent(this, LanShareService::class.java).setAction(ACTION_STOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val connected = state.connectedDevices
        val title = text("Sharing phone library", "正在共享手机曲库")
        val body = when {
            connected.isNotEmpty() -> text(
                "Connected: ${connected.joinToString()}",
                "已连接：${connected.joinToString()}",
            )
            state.pairingCode.isNotBlank() -> text(
                "Matching code ${state.pairingCode} · waiting for PC",
                "匹配码 ${state.pairingCode} · 等待电脑连接",
            )
            else -> text("Waiting for a paired PC", "等待已配对的电脑连接")
        }
        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle(title)
            .setContentText(body)
            .setContentIntent(contentIntent)
            .setOngoing(true)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .addAction(0, text("Stop sharing", "停止共享"), stopIntent)
            .build()
    }

    private fun updateNotification(state: LanShareState) {
        if (!state.active) return
        runCatching { notifications.notify(NOTIFICATION_ID, buildNotification(state)) }
    }

    companion object {
        const val ACTION_START = "dev.lilt.player.lan.START"
        const val ACTION_STOP = "dev.lilt.player.lan.STOP"
        const val ACTION_REFRESH_CODE = "dev.lilt.player.lan.REFRESH_CODE"
        const val ACTION_DISCONNECT_ALL = "dev.lilt.player.lan.DISCONNECT_ALL"
        const val ACTION_UNPAIR_ALL = "dev.lilt.player.lan.UNPAIR_ALL"
        private const val CHANNEL_ID = "lilt_lan_share"
        private const val NOTIFICATION_ID = 4217
    }
}
