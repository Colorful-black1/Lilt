package dev.lilt.player.download

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import dev.lilt.player.MainActivity
import dev.lilt.player.data.SettingsStore
import dev.lilt.player.library.DownloadDestination
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import java.io.File
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import kotlin.coroutines.coroutineContext

/**
 * Foreground download service for direct audio links that the gequbao website
 * issued through its own download flow. The service only downloads the URL it
 * receives, saves it into the configured folder and cleans up temporary files.
 */
class DirectDownloadService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var job: Job? = null
    private val settings by lazy { SettingsStore(applicationContext) }

    private val isZh: Boolean
        get() = settings.language.value == "zh"

    private fun text(en: String, zh: String): String = if (isZh) zh else en

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_CANCEL -> {
                val active = job
                if (active != null && active.isActive) {
                    active.cancel()
                } else {
                    DirectDownloadManager.update(
                        DirectDownloadState(phase = DirectDownloadPhase.CANCELLED),
                    )
                    stopForeground(STOP_FOREGROUND_REMOVE)
                    stopSelf()
                }
                return START_NOT_STICKY
            }
            ACTION_START -> {
                val request = parseRequest(intent)
                val title = request?.title?.ifBlank { text("Online song", "在线歌曲") } ?: text("Online song", "在线歌曲")
                val artist = request?.artist.orEmpty()
                startForeground(
                    NOTIFICATION_ID,
                    progressNotification(title, artist, 0L, null),
                )
                if (request == null) {
                    DirectDownloadManager.update(
                        DirectDownloadState(
                            phase = DirectDownloadPhase.ERROR,
                            error = text("Invalid download link", "下载链接无效"),
                        ),
                    )
                    stopForeground(STOP_FOREGROUND_REMOVE)
                    stopSelf()
                    return START_NOT_STICKY
                }
                if (job?.isActive == true) return START_NOT_STICKY
                job = scope.launch { runDownload(request) }
                return START_NOT_STICKY
            }
            else -> {
                stopSelf()
                return START_NOT_STICKY
            }
        }
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }

    private fun parseRequest(intent: Intent): DirectDownloadRequest? {
        val url = intent.getStringExtra(EXTRA_URL)?.trim().orEmpty()
        if (!url.startsWith("https://") && !url.startsWith("http://")) return null
        return DirectDownloadRequest(
            url = url,
            pageUrl = intent.getStringExtra(EXTRA_PAGE_URL).orEmpty(),
            title = intent.getStringExtra(EXTRA_TITLE).orEmpty(),
            artist = intent.getStringExtra(EXTRA_ARTIST).orEmpty(),
            mime = intent.getStringExtra(EXTRA_MIME).orEmpty(),
            contentDisposition = intent.getStringExtra(EXTRA_DISPOSITION).orEmpty(),
            userAgent = intent.getStringExtra(EXTRA_USER_AGENT).orEmpty(),
            cookie = intent.getStringExtra(EXTRA_COOKIE).orEmpty(),
        )
    }

    private suspend fun runDownload(request: DirectDownloadRequest) {
        val title = request.title.ifBlank { request.url.substringAfterLast('/').ifBlank { "audio" } }
        val artist = request.artist
        val destination: DownloadDestination = settings.downloadDestination.value
        val tempDirectory = File(cacheDir, "direct-download")
        val tempFile = File(tempDirectory, "direct-${System.currentTimeMillis()}.part")
        val runningJob = coroutineContext[Job]
        try {
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.PREPARING,
                    title = title,
                    artist = artist,
                ),
            )
            val meta = DirectDownloadIo.downloadToTemp(
                request = request,
                target = tempFile,
                shouldCancel = { runningJob?.isActive != true },
                onProgress = { received, total ->
                    DirectDownloadManager.update(
                        DirectDownloadState(
                            phase = DirectDownloadPhase.DOWNLOADING,
                            title = title,
                            artist = artist,
                            received = received,
                            total = total,
                        ),
                    )
                    updateProgressNotification(title, artist, received, total)
                },
            )
            coroutineContext.ensureActive()
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.SAVING,
                    title = title,
                    artist = artist,
                    received = tempFile.length(),
                    total = tempFile.length().takeIf { it > 0 } ?: null,
                ),
            )
            updateSavingNotification(title, artist)
            val saved = DirectDownloadIo.saveDownloadedFile(
                context = this,
                tempFile = tempFile,
                destination = destination,
                title = title,
                artist = artist,
                sourceUrl = request.url,
                contentType = meta.contentType,
                contentDisposition = meta.contentDisposition,
            )
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.SUCCESS,
                    title = title,
                    artist = artist,
                    savedName = saved.fileName,
                    savedFolder = saved.folder,
                    savedLocation = saved.location,
                    inLibrary = saved.inLibrary,
                    received = tempFile.length(),
                    total = tempFile.length(),
                ),
            )
            finishWithNotification(
                successNotification(saved, title, artist),
                keepNotification = true,
            )
        } catch (_: CancellationException) {
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.CANCELLED,
                    title = title,
                    artist = artist,
                ),
            )
            finishWithNotification(null, keepNotification = false)
        } catch (_: InterruptedException) {
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.CANCELLED,
                    title = title,
                    artist = artist,
                ),
            )
            finishWithNotification(null, keepNotification = false)
        } catch (error: Throwable) {
            val message = errorMessage(error)
            DirectDownloadManager.update(
                DirectDownloadState(
                    phase = DirectDownloadPhase.ERROR,
                    title = title,
                    artist = artist,
                    error = message,
                ),
            )
            finishWithNotification(
                errorNotification(title, message),
                keepNotification = true,
            )
        } finally {
            runCatching { tempFile.delete() }
            runCatching { if (tempDirectory.list()?.isEmpty() == true) tempDirectory.delete() }
        }
    }

    private fun finishWithNotification(notification: Notification?, keepNotification: Boolean) {
        if (notification != null && keepNotification) {
            val manager = getSystemService(NotificationManager::class.java)
            manager.notify(NOTIFICATION_ID, notification)
            stopForeground(STOP_FOREGROUND_DETACH)
        } else {
            stopForeground(STOP_FOREGROUND_REMOVE)
        }
        stopSelf()
    }

    private fun errorMessage(error: Throwable): String = when (error) {
        is DirectDownloadHttpException -> when (error.status) {
            401, 403 -> text(
                "The download link was rejected (HTTP ${error.status})",
                "下载链接被拒绝（HTTP ${error.status}），请重试",
            )
            404, 410 -> text("The download link has expired", "下载链接已失效，请重试")
            429 -> text("Too many requests, try again later", "请求过于频繁，请稍后再试")
            else -> text("Download failed (HTTP ${error.status})", "下载失败（HTTP ${error.status}）")
        }
        is DirectDownloadContentException -> when (error.reason) {
            "too_large" -> text("The audio file is too large", "音频文件过大，已停止下载")
            "empty", "not_audio" -> text(
                "The link did not return an audio file",
                "该链接没有返回音频文件",
            )
            "too_many_redirects" -> text("Too many redirects", "重定向次数过多，下载失败")
            else -> text("The audio file could not be downloaded", "无法下载该音频文件")
        }
        is SecurityException -> text(
            "No permission to write to the selected folder",
            "没有写入所选文件夹的权限，请重新选择保存位置",
        )
        is UnknownHostException, is SocketTimeoutException -> text(
            "Network error, please check your connection",
            "网络连接失败，请检查网络后重试",
        )
        else -> text(
            "Download failed: ${error.message ?: "unknown error"}",
            "下载失败：${error.message ?: "未知错误"}",
        )
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val manager = getSystemService(NotificationManager::class.java)
        if (manager.getNotificationChannel(CHANNEL_ID) != null) return
        val channel = NotificationChannel(
            CHANNEL_ID,
            text("Direct downloads", "歌曲下载"),
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = text(
                "Downloads from the online songs page",
                "在线找歌页面的直链下载",
            )
            setSound(null, null)
            enableVibration(false)
        }
        manager.createNotificationChannel(channel)
    }

    private fun contentIntent(): PendingIntent {
        val intent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
        return PendingIntent.getActivity(
            this,
            1,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun cancelIntent(): PendingIntent = PendingIntent.getService(
        this,
        2,
        cancelIntent(this),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )

    private fun baseNotification(): NotificationCompat.Builder =
        NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentIntent(contentIntent())
            .setOnlyAlertOnce(true)
            .setSilent(true)

    private fun progressNotification(
        title: String,
        artist: String,
        received: Long,
        total: Long?,
    ): Notification {
        val base = baseNotification()
            .setContentTitle(text("Downloading", "正在下载"))
            .setContentText(if (artist.isBlank()) title else "$artist - $title")
            .setOngoing(true)
            .addAction(
                0,
                text("Cancel", "取消"),
                cancelIntent(),
            )
        if (total != null && total > 0L) {
            val percent = ((received * 100L) / total).toInt().coerceIn(0, 100)
            base.setProgress(100, percent, false)
            base.setContentText(
                (if (artist.isBlank()) title else "$artist - $title") + " · $percent%",
            )
        } else {
            base.setProgress(0, 0, true)
        }
        return base.build()
    }

    private fun updateProgressNotification(title: String, artist: String, received: Long, total: Long?) {
        val manager = getSystemService(NotificationManager::class.java)
        runCatching {
            manager.notify(
                NOTIFICATION_ID,
                progressNotification(title, artist, received, total),
            )
        }
    }

    private fun updateSavingNotification(title: String, artist: String) {
        val manager = getSystemService(NotificationManager::class.java)
        val notification = baseNotification()
            .setContentTitle(text("Saving", "正在保存"))
            .setContentText(if (artist.isBlank()) title else "$artist - $title")
            .setOngoing(true)
            .setProgress(0, 0, true)
            .addAction(0, text("Cancel", "取消"), cancelIntent())
            .build()
        runCatching { manager.notify(NOTIFICATION_ID, notification) }
    }

    private fun successNotification(saved: SavedDownload, title: String, artist: String): Notification {
        val location = saved.location.trimEnd('/')
        val where = if (location.isBlank()) saved.fileName else "$location/${saved.fileName}"
        val detail = if (saved.inLibrary) {
            where
        } else {
            where + " · " + text(
                "not in the system media library yet",
                "尚未进入系统媒体库",
            )
        }
        return baseNotification()
            .setSmallIcon(android.R.drawable.stat_sys_download_done)
            .setContentTitle(text("Download complete", "下载完成"))
            .setContentText(detail)
            .setStyle(NotificationCompat.BigTextStyle().bigText(detail))
            .setOngoing(false)
            .setAutoCancel(true)
            .setProgress(0, 0, false)
            .build()
    }

    private fun errorNotification(title: String, message: String): Notification =
        baseNotification()
            .setSmallIcon(android.R.drawable.stat_notify_error)
            .setContentTitle(text("Download failed", "下载失败"))
            .setContentText(if (title.isBlank()) message else "$title · $message")
            .setStyle(NotificationCompat.BigTextStyle().bigText(message))
            .setOngoing(false)
            .setAutoCancel(true)
            .setProgress(0, 0, false)
            .build()

    companion object {
        const val ACTION_START = "dev.lilt.player.action.DIRECT_DOWNLOAD_START"
        const val ACTION_CANCEL = "dev.lilt.player.action.DIRECT_DOWNLOAD_CANCEL"
        private const val EXTRA_URL = "direct_url"
        private const val EXTRA_PAGE_URL = "direct_page_url"
        private const val EXTRA_TITLE = "direct_title"
        private const val EXTRA_ARTIST = "direct_artist"
        private const val EXTRA_MIME = "direct_mime"
        private const val EXTRA_DISPOSITION = "direct_disposition"
        private const val EXTRA_USER_AGENT = "direct_user_agent"
        private const val EXTRA_COOKIE = "direct_cookie"
        private const val CHANNEL_ID = "lilt_direct_downloads"
        private const val NOTIFICATION_ID = 4102

        fun startIntent(context: Context, request: DirectDownloadRequest): Intent =
            Intent(context, DirectDownloadService::class.java).apply {
                action = ACTION_START
                putExtra(EXTRA_URL, request.url)
                putExtra(EXTRA_PAGE_URL, request.pageUrl)
                putExtra(EXTRA_TITLE, request.title)
                putExtra(EXTRA_ARTIST, request.artist)
                putExtra(EXTRA_MIME, request.mime)
                putExtra(EXTRA_DISPOSITION, request.contentDisposition)
                putExtra(EXTRA_USER_AGENT, request.userAgent)
                putExtra(EXTRA_COOKIE, request.cookie)
            }

        fun cancelIntent(context: Context): Intent =
            Intent(context, DirectDownloadService::class.java).apply {
                action = ACTION_CANCEL
            }
    }
}
