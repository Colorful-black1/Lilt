package dev.lilt.player.lan

import android.content.Context
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import android.util.Size
import androidx.core.content.ContextCompat
import dev.lilt.player.data.ListenDailyEntity
import dev.lilt.player.data.LiltDatabase
import dev.lilt.player.data.MusicRepository
import dev.lilt.player.data.SettingsStore
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.call
import io.ktor.server.cio.CIO
import io.ktor.server.cio.CIOApplicationEngine
import io.ktor.server.engine.EmbeddedServer
import io.ktor.server.engine.embeddedServer
import io.ktor.server.request.receiveText
import io.ktor.server.response.header
import io.ktor.server.response.respondBytes
import io.ktor.server.response.respondOutputStream
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.routing
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetSocketAddress
import java.net.SocketTimeoutException
import java.nio.charset.StandardCharsets
import java.util.concurrent.ConcurrentHashMap

data class LanShareState(
    val active: Boolean = false,
    val starting: Boolean = false,
    val phoneName: String = "",
    val port: Int = LAN_HTTP_PORT,
    val pairingCode: String = "",
    val pairingExpiresAt: Long = 0L,
    val connectedDevices: List<String> = emptyList(),
    val pairedDevices: List<String> = emptyList(),
    val error: String? = null,
)

private data class SseEvent(val name: String, val data: String)

private class LanSession(
    val token: String,
    val sessionId: String,
    val deviceId: String,
    val deviceName: String,
    @Volatile var lastSeenMs: Long,
    @Volatile var channel: Channel<SseEvent> = Channel(Channel.UNLIMITED),
)

/**
 * LAN-only Ktor server hosted by the phone while the user has sharing turned on.
 * Control notifications use SSE; pairing, statistics and files use short HTTP
 * requests. Nothing listens when sharing is stopped.
 */
class LanServer(
    private val context: Context,
    private val repository: MusicRepository,
    private val db: LiltDatabase,
    private val settings: SettingsStore,
    private val trust: LanTrustStore,
    private val ledger: LanLedgerStore,
    private val onStateChanged: (LanShareState) -> Unit,
) {
    private val appContext = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val phoneId = trust.phoneId()
    private val phoneName = buildPhoneName()
    private val sessions = ConcurrentHashMap<String, LanSession>()
    private val refreshMutex = Mutex()
    private val pairingLock = Any()

    @Volatile private var pairingCode: String = generatePairingCode()
    @Volatile private var pairingExpiresAt: Long = System.currentTimeMillis() + LAN_CODE_TTL_MS
    private var pairingFailures = 0

    @Volatile private var libraryRevision: String = "init"
    @Volatile private var statsRevision: String = "init"
    @Volatile private var lastLibrarySignature: String? = null
    @Volatile private var lastStatsSignature: String? = null

    private var engine: EmbeddedServer<CIOApplicationEngine, CIOApplicationEngine.Configuration>? = null
    private var discoverySocket: DatagramSocket? = null
    private var pollerJob: Job? = null
    private var started = false

    suspend fun start() {
        if (started) return
        refreshRevisionsLocked(broadcast = false)
        val socket = DatagramSocket(null).apply {
            reuseAddress = true
            bind(InetSocketAddress(LAN_DISCOVERY_PORT))
            soTimeout = 1_000
        }
        discoverySocket = socket
        engine = embeddedServer(CIO, port = LAN_HTTP_PORT, host = "0.0.0.0") {
            lanModule()
        }.also { it.start(wait = false) }
        started = true
        scope.launch { discoveryLoop(socket) }
        pollerJob = scope.launch { pollLoop() }
        publishState()
    }

    fun stop() {
        if (!started && engine == null) return
        started = false
        runCatching { discoverySocket?.close() }
        discoverySocket = null
        sessions.values.forEach { session ->
            runCatching { session.channel.trySend(SseEvent("session.bye", JSONObject().put("reason", "stopped").toString())) }
            session.channel.close()
        }
        sessions.clear()
        pollerJob?.cancel()
        pollerJob = null
        runCatching { engine?.stop(150, 500) }
        engine = null
        scope.cancel()
        publishState()
    }

    fun rotatePairingCode() = synchronized(pairingLock) {
        rotateCodeLocked()
        publishState()
    }

    fun disconnectAll(reason: String) {
        sessions.values.forEach { session ->
            session.channel.trySend(SseEvent("session.bye", JSONObject().put("reason", reason).toString()))
            session.channel.close()
        }
        sessions.clear()
        synchronized(pairingLock) { rotateCodeLocked() }
        publishState()
    }

    fun unpairAllDevices(reason: String = "unpaired") {
        trust.clearAll()
        disconnectAll(reason)
    }

    private fun buildPhoneName(): String {
        val manufacturer = Build.MANUFACTURER?.trim().orEmpty()
        val model = Build.MODEL?.trim().orEmpty()
        return when {
            model.isBlank() -> "Android"
            manufacturer.isBlank() || model.lowercase().startsWith(manufacturer.lowercase()) -> model
            else -> "$manufacturer $model"
        }.take(48)
    }

    private fun rotateCodeLocked() {
        pairingCode = generatePairingCode()
        pairingExpiresAt = System.currentTimeMillis() + LAN_CODE_TTL_MS
        pairingFailures = 0
    }

    private fun ensureFreshCodeLocked(now: Long = System.currentTimeMillis()) {
        if (now >= pairingExpiresAt || pairingFailures >= LAN_MAX_CODE_ATTEMPTS) {
            rotateCodeLocked()
        }
    }

    private fun validatePairingCodeLocked(input: String): Boolean {
        val now = System.currentTimeMillis()
        if (now >= pairingExpiresAt) {
            rotateCodeLocked()
            return false
        }
        if (pairingFailures >= LAN_MAX_CODE_ATTEMPTS) {
            rotateCodeLocked()
            return false
        }
        if (input.trim() == pairingCode) {
            rotateCodeLocked()
            return true
        }
        pairingFailures += 1
        if (pairingFailures >= LAN_MAX_CODE_ATTEMPTS) rotateCodeLocked()
        return false
    }

    fun currentState(): LanShareState = LanShareState(
        active = started,
        phoneName = phoneName,
        port = LAN_HTTP_PORT,
        pairingCode = pairingCode,
        pairingExpiresAt = pairingExpiresAt,
        connectedDevices = sessions.values.map { it.deviceName }.distinct().sorted(),
        pairedDevices = trust.devices().map { it.name }.sorted(),
    )

    private fun publishState() {
        onStateChanged(currentState())
    }

    private suspend fun pollLoop() {
        while (currentCoroutineContext().isActive) {
            delay(1_200)
            val now = System.currentTimeMillis()
            var codeChanged = false
            synchronized(pairingLock) {
                val before = pairingCode
                ensureFreshCodeLocked(now)
                codeChanged = before != pairingCode
            }
            var sessionsChanged = false
            sessions.entries.removeIf { (_, session) ->
                val stale = now - session.lastSeenMs > LAN_SESSION_TIMEOUT_MS
                if (stale) {
                    session.channel.trySend(
                        SseEvent("session.bye", JSONObject().put("reason", "timeout").toString()),
                    )
                    session.channel.close()
                }
                stale
            }.also { sessionsChanged = it }
            if (sessionsChanged || codeChanged) publishState()
            if (sessions.isNotEmpty()) {
                refreshRevisionsLocked(broadcast = true)
            }
        }
    }

    private suspend fun discoveryLoop(socket: DatagramSocket) {
        val buffer = ByteArray(2048)
        while (currentCoroutineContext().isActive) {
            val packet = try {
                DatagramPacket(buffer, buffer.size).also { socket.receive(it) }
            } catch (_: SocketTimeoutException) {
                continue
            } catch (_: IOException) {
                break
            } catch (_: SecurityException) {
                break
            }
            val text = String(packet.data, packet.offset, packet.length, StandardCharsets.UTF_8)
            val json = runCatching { JSONObject(text) }.getOrNull() ?: continue
            if (json.optInt("lilt", 0) != LAN_PROTOCOL || json.optString("type") != "discover") continue
            val reply = JSONObject()
                .put("lilt", LAN_PROTOCOL)
                .put("type", "phone")
                .put("protocol", LAN_PROTOCOL)
                .put("phoneId", phoneId)
                .put("phoneName", phoneName)
                .put("port", LAN_HTTP_PORT)
                .put("pairing", true)
                .put("nonce", json.optString("nonce"))
                .toString()
                .toByteArray(StandardCharsets.UTF_8)
            runCatching {
                socket.send(DatagramPacket(reply, reply.size, packet.address, packet.port))
            }
        }
    }

    private suspend fun ApplicationCall.respondJson(
        status: HttpStatusCode,
        body: JSONObject,
    ) = respondText(body.toString(), ContentType.Application.Json, status)

    private suspend fun ApplicationCall.fail(
        status: HttpStatusCode,
        code: String,
        message: String,
    ): Nothing? {
        respondJson(status, JSONObject().put("error", code).put("message", message))
        return null
    }

    private fun ApplicationCall.bearerToken(): String? {
        val header = request.headers[HttpHeaders.Authorization]?.trim().orEmpty()
        if (!header.startsWith("Bearer ", ignoreCase = true)) return null
        return header.substring(7).trim().takeIf { it.isNotBlank() }
    }

    private suspend fun ApplicationCall.authorizedSession(): LanSession? {
        val token = bearerToken()
        val session = token?.let { sessions[it] }
        if (session == null) {
            fail(HttpStatusCode.Unauthorized, "unauthorized", "Session expired or invalid")
            return null
        }
        session.lastSeenMs = System.currentTimeMillis()
        return session
    }

    private fun sessionPayload(session: LanSession): JSONObject = JSONObject()
        .put("ok", true)
        .put("protocol", LAN_PROTOCOL)
        .put("phoneId", phoneId)
        .put("phoneName", phoneName)
        .put("sessionToken", session.token)
        .put("sessionId", session.sessionId)
        .put("minPlayPercent", settings.minPlayPercent.value)
        .put("libraryRevision", libraryRevision)
        .put("statsRevision", statsRevision)

    private fun createSession(deviceId: String, deviceName: String): LanSession {
        // One active PC at a time: a reconnecting/new PC replaces older sessions.
        sessions.values.forEach { existing ->
            existing.channel.trySend(
                SseEvent("session.bye", JSONObject().put("reason", "replaced").toString()),
            )
            existing.channel.close()
        }
        sessions.clear()
        val token = generateOpaqueToken()
        val session = LanSession(
            token = token,
            sessionId = generateOpaqueToken(12),
            deviceId = deviceId,
            deviceName = deviceName,
            lastSeenMs = System.currentTimeMillis(),
        )
        sessions[token] = session
        publishState()
        return session
    }

    private fun Application.lanModule() {
        routing {
            get("/v1/info") {
                call.respondJson(
                    HttpStatusCode.OK,
                    JSONObject()
                        .put("protocol", LAN_PROTOCOL)
                        .put("phoneId", phoneId)
                        .put("phoneName", phoneName)
                        .put("port", LAN_HTTP_PORT)
                        .put("pairing", true)
                        .put("appVersion", appVersionName()),
                )
            }

            post("/v1/pair") {
                val body = runCatching { JSONObject(call.receiveText()) }.getOrNull()
                if (body == null) {
                    call.fail(HttpStatusCode.BadRequest, "bad_request", "Missing pairing data")
                    return@post
                }
                if (body.optInt("protocol", 0) != LAN_PROTOCOL) {
                    call.fail(HttpStatusCode.UpgradeRequired, "protocol", "Please update Lilt on both devices")
                    return@post
                }
                val deviceId = body.optString("deviceId").trim()
                val deviceName = body.optString("deviceName").trim().take(80)
                val deviceToken = normalizeDeviceToken(body.optString("deviceToken"))
                if (!isValidDeviceId(deviceId) || deviceToken == null) {
                    call.fail(HttpStatusCode.BadRequest, "bad_request", "Invalid device identity")
                    return@post
                }
                val code = body.optString("code").trim()
                val accepted = synchronized(pairingLock) { validatePairingCodeLocked(code) }
                if (!accepted) {
                    val rotated = currentState()
                    call.respondJson(
                        HttpStatusCode.Unauthorized,
                        JSONObject()
                            .put("error", "bad_code")
                            .put("message", "The matching code is wrong or expired")
                            .put("pairingExpiresAt", rotated.pairingExpiresAt),
                    )
                    publishState()
                    return@post
                }
                trust.saveDevice(deviceId, deviceName, deviceToken)
                val session = createSession(deviceId, deviceName.ifBlank { "PC" })
                call.respondJson(HttpStatusCode.OK, sessionPayload(session))
            }

            post("/v1/session/resume") {
                val body = runCatching { JSONObject(call.receiveText()) }.getOrNull()
                if (body == null) {
                    call.fail(HttpStatusCode.BadRequest, "bad_request", "Missing session data")
                    return@post
                }
                if (body.optInt("protocol", 0) != LAN_PROTOCOL) {
                    call.fail(HttpStatusCode.UpgradeRequired, "protocol", "Please update Lilt on both devices")
                    return@post
                }
                val deviceId = body.optString("deviceId").trim()
                val deviceToken = normalizeDeviceToken(body.optString("deviceToken"))
                if (!isValidDeviceId(deviceId) || deviceToken == null) {
                    call.fail(HttpStatusCode.Unauthorized, "not_paired", "This computer is not paired")
                    return@post
                }
                val device = trust.verify(deviceId, deviceToken)
                if (device == null) {
                    call.fail(HttpStatusCode.Unauthorized, "not_paired", "This computer is no longer paired")
                    return@post
                }
                val session = createSession(device.deviceId, device.name)
                call.respondJson(HttpStatusCode.OK, sessionPayload(session))
            }

            get("/v1/events") {
                val session = call.authorizedSession() ?: return@get
                val previous = session.channel
                val channel = Channel<SseEvent>(Channel.UNLIMITED)
                session.channel = channel
                previous.close()
                val ready = JSONObject()
                    .put("libraryRevision", libraryRevision)
                    .put("statsRevision", statsRevision)
                try {
                    call.respondOutputStream(ContentType.Text.EventStream) {
                        fun writeRaw(text: String) {
                            write(text.toByteArray(StandardCharsets.UTF_8))
                            flush()
                        }
                        writeRaw("retry: 3000\n\n")
                        writeRaw("event: ready\ndata: $ready\n\n")
                        try {
                            while (currentCoroutineContext().isActive) {
                                val event = withTimeoutOrNull(LAN_SSE_HEARTBEAT_MS) {
                                    channel.receiveCatching().getOrNull()
                                }
                                if (event == null) {
                                    if (channel.isClosedForReceive || !currentCoroutineContext().isActive) break
                                    writeRaw(": ping\n\n")
                                    continue
                                }
                                writeRaw("event: ${event.name}\ndata: ${event.data}\n\n")
                            }
                        } catch (_: IOException) {
                            // Client vanished; the presence timeout cleans the session.
                        } catch (_: Exception) {
                            // Closed channel during server shutdown.
                        } finally {
                            channel.close()
                        }
                    }
                } catch (_: Exception) {
                    channel.close()
                }
            }

            post("/v1/presence") {
                val session = call.authorizedSession() ?: return@post
                session.lastSeenMs = System.currentTimeMillis()
                call.respondJson(
                    HttpStatusCode.OK,
                    JSONObject()
                        .put("ok", true)
                        .put("libraryRevision", libraryRevision)
                        .put("statsRevision", statsRevision)
                        .put("expiresInMs", LAN_SESSION_TIMEOUT_MS),
                )
            }

            post("/v1/session/leave") {
                val session = call.authorizedSession() ?: return@post
                sessions.remove(session.token)
                session.channel.close()
                publishState()
                call.respondJson(HttpStatusCode.OK, JSONObject().put("ok", true))
            }

            get("/v1/library") {
                call.authorizedSession() ?: return@get
                val snapshot = buildLibrarySnapshot()
                val base = libraryContent(snapshot)
                updateRevision("library", base, broadcast = false)
                snapshot.put("revision", libraryRevision)
                call.respondJson(HttpStatusCode.OK, snapshot)
            }

            get("/v1/stats") {
                call.authorizedSession() ?: return@get
                val snapshot = buildStatsSnapshot()
                val signature = snapshot.withoutRevision()
                updateRevision("stats", signature, broadcast = false)
                snapshot.put("revision", statsRevision)
                call.respondJson(HttpStatusCode.OK, snapshot)
            }

            get("/v1/songs/{id}/lyrics") {
                call.authorizedSession() ?: return@get
                val id = call.parameters["id"]?.toLongOrNull()
                if (id == null || repository.song(id) == null) {
                    call.fail(HttpStatusCode.NotFound, "not_found", "Song not found")
                    return@get
                }
                val lyrics = db.lyricsDao().get(id)
                if (lyrics == null || lyrics.text.isBlank()) {
                    call.fail(HttpStatusCode.NotFound, "no_lyrics", "No lyrics saved on the phone")
                    return@get
                }
                call.respondJson(
                    HttpStatusCode.OK,
                    JSONObject()
                        .put("text", lyrics.text)
                        .put("offsetMs", lyrics.offsetMs),
                )
            }

            get("/v1/songs/{id}/cover") {
                call.authorizedSession() ?: return@get
                val id = call.parameters["id"]?.toLongOrNull()
                val song = id?.let { repository.song(it) }
                if (song == null) {
                    call.fail(HttpStatusCode.NotFound, "not_found", "Song not found")
                    return@get
                }
                val bytes = withContext(Dispatchers.IO) { loadAlbumCover(song.albumId) }
                if (bytes == null) {
                    call.fail(HttpStatusCode.NotFound, "no_cover", "No album cover")
                    return@get
                }
                call.respondBytes(bytes, ContentType.Image.JPEG)
            }

            get("/v1/media/{id}") {
                call.authorizedSession() ?: return@get
                val id = call.parameters["id"]?.toLongOrNull()
                val song = id?.let { repository.song(it) }
                if (song == null) {
                    call.fail(HttpStatusCode.NotFound, "not_found", "Song not found")
                    return@get
                }
                val input = withContext(Dispatchers.IO) {
                    runCatching {
                        appContext.contentResolver.openInputStream(Uri.parse(song.contentUri))
                    }.getOrNull()
                }
                if (input == null) {
                    call.fail(HttpStatusCode.NotFound, "file_missing", "The audio file is no longer available")
                    return@get
                }
                if (song.size > 0L) {
                    call.response.header(HttpHeaders.ContentLength, song.size.toString())
                }
                val contentType = runCatching { ContentType.parse(song.mime) }
                    .getOrDefault(ContentType.Application.OctetStream)
                try {
                    call.respondOutputStream(contentType) {
                        input.use { source -> source.copyTo(this, 64 * 1024) }
                        flush()
                    }
                } catch (_: IOException) {
                    // PC cancelled the download or disconnected; nothing to clean up.
                }
            }

            post("/v1/playback-events") {
                call.authorizedSession() ?: return@post
                val body = runCatching { JSONObject(call.receiveText()) }.getOrNull()
                val events = body?.optJSONArray("events")
                if (body == null || events == null) {
                    call.fail(HttpStatusCode.BadRequest, "bad_request", "Missing events")
                    return@post
                }
                val results = JSONArray()
                var changed = false
                for (index in 0 until events.length()) {
                    val event = events.optJSONObject(index) ?: continue
                    val outcome = applyPlaybackEvent(event)
                    results.put(outcome.first)
                    if (outcome.second) changed = true
                }
                if (changed) refreshRevisionsLocked(broadcast = true)
                call.respondJson(
                    HttpStatusCode.OK,
                    JSONObject()
                        .put("results", results)
                        .put("statsRevision", statsRevision),
                )
            }
        }
    }

    private fun appVersionName(): String = runCatching {
        appContext.packageManager.getPackageInfo(appContext.packageName, 0).versionName
    }.getOrNull().orEmpty().ifBlank { "0.4.0" }

    private suspend fun loadAlbumCover(albumId: Long): ByteArray? {
        if (albumId <= 0L) return null
        val uri = MusicRepository.albumArtUri(albumId) ?: return null
        return runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val bitmap = appContext.contentResolver.loadThumbnail(uri, Size(512, 512), null)
                val out = java.io.ByteArrayOutputStream()
                if (bitmap.compress(android.graphics.Bitmap.CompressFormat.JPEG, 86, out)) {
                    return@runCatching out.toByteArray()
                }
            }
            val bitmap = appContext.contentResolver.openInputStream(uri)?.use { stream ->
                android.graphics.BitmapFactory.decodeStream(stream)
            } ?: return@runCatching null
            val scaled = if (bitmap.width > 640 || bitmap.height > 640) {
                val scale = 640f / maxOf(bitmap.width, bitmap.height)
                android.graphics.Bitmap.createScaledBitmap(
                    bitmap,
                    (bitmap.width * scale).toInt().coerceAtLeast(1),
                    (bitmap.height * scale).toInt().coerceAtLeast(1),
                    true,
                )
            } else {
                bitmap
            }
            val out = java.io.ByteArrayOutputStream()
            scaled.compress(android.graphics.Bitmap.CompressFormat.JPEG, 86, out)
            out.toByteArray().takeIf { it.isNotEmpty() }
        }.getOrNull()
    }

    private suspend fun buildLibrarySnapshot(): JSONObject = withContext(Dispatchers.IO) {
        val songs = repository.lanVisibleSongs()
        val visibleIds = songs.map { it.mediaId }.toSet()
        val states = db.songStateDao().all().associateBy { it.mediaId }
        val songsJson = JSONArray()
        for (song in songs) {
            val state = states[song.mediaId]
            songsJson.put(
                JSONObject()
                    .put("id", song.mediaId)
                    .put("title", song.title)
                    .put("artist", song.artist)
                    .put("album", song.album)
                    .put("albumId", song.albumId)
                    .put("folder", song.folder)
                    .put("displayName", song.displayName)
                    .put("durationMs", song.durationMs)
                    .put("track", song.track)
                    .put("year", song.year)
                    .put("mime", song.mime)
                    .put("size", song.size)
                    .put("dateAdded", song.dateAdded)
                    .put("favorite", state?.favorite == true)
                    .put("favoriteAt", state?.favoriteAt ?: 0L)
                    .put("playCount", state?.playCount ?: 0)
                    .put("lastPlayedAt", state?.lastPlayedAt ?: 0L),
            )
        }
        val playlistsJson = JSONArray()
        repository.lanPlaylists().forEach { (playlist, ids) ->
            val filtered = ids.filter { it in visibleIds }
            if (filtered.isNotEmpty()) {
                playlistsJson.put(
                    JSONObject()
                        .put("id", playlist.id)
                        .put("name", playlist.name)
                        .put("createdAt", playlist.createdAt)
                        .put("songIds", JSONArray(filtered)),
                )
            }
        }
        JSONObject()
            .put("phoneId", phoneId)
            .put("phoneName", phoneName)
            .put("songs", songsJson)
            .put("playlists", playlistsJson)
    }

    private suspend fun buildStatsSnapshot(): JSONObject = withContext(Dispatchers.IO) {
        val songs = repository.lanVisibleSongs()
        val visibleIds = songs.map { it.mediaId }.toSet()
        val states = db.songStateDao().all()
            .filter { it.mediaId in visibleIds }
        val statesJson = JSONArray()
        states.forEach { state ->
            statesJson.put(
                JSONObject()
                    .put("id", state.mediaId)
                    .put("playCount", state.playCount)
                    .put("lastPlayedAt", state.lastPlayedAt)
                    .put("favorite", state.favorite)
                    .put("favoriteAt", state.favoriteAt),
            )
        }
        val historyJson = JSONArray()
        db.musicDao().allHistory()
            .filter { it.mediaId in visibleIds }
            .sortedByDescending { it.playedAt }
            .take(800)
            .forEach { entry ->
                historyJson.put(
                    JSONObject()
                        .put("id", entry.mediaId)
                        .put("playedAt", entry.playedAt),
                )
            }
        val listen = JSONObject()
        db.listenDao().all().forEach { entry ->
            listen.put(entry.day, entry.seconds)
        }
        JSONObject()
            .put("states", statesJson)
            .put("history", historyJson)
            .put("listenDays", listen)
    }

    private fun JSONObject.withoutRevision(): JSONObject =
        JSONObject(toString()).apply { remove("revision") }

    private fun libraryContent(snapshot: JSONObject): JSONObject {
        // Play counts and last-played timestamps belong to /v1/stats. Excluding
        // them here keeps a play-count update from bumping the library revision
        // and making the PC refetch the whole catalog.
        val songs = JSONArray()
        snapshot.optJSONArray("songs")?.let { array ->
            for (index in 0 until array.length()) {
                val song = array.optJSONObject(index) ?: continue
                val copy = JSONObject(song.toString())
                copy.remove("playCount")
                copy.remove("lastPlayedAt")
                songs.put(copy)
            }
        }
        return JSONObject()
            .put("songs", songs)
            .put("playlists", snapshot.optJSONArray("playlists"))
    }

    private fun updateRevision(kind: String, content: JSONObject, broadcast: Boolean): Boolean {
        val signature = content.toString()
        if (kind == "library") {
            if (signature == lastLibrarySignature) return false
            lastLibrarySignature = signature
            libraryRevision = sha256Hex(signature).take(16)
            if (broadcast) broadcast(
                SseEvent(
                    "library.changed",
                    JSONObject().put("revision", libraryRevision).toString(),
                ),
            )
            return true
        }
        if (signature == lastStatsSignature) return false
        lastStatsSignature = signature
        statsRevision = sha256Hex(signature).take(16)
        if (broadcast) broadcast(
            SseEvent("stats.changed", JSONObject().put("revision", statsRevision).toString()),
        )
        return true
    }

    private suspend fun refreshRevisionsLocked(broadcast: Boolean) {
        refreshMutex.withLock {
            val library = withContext(Dispatchers.IO) { buildLibrarySnapshot() }
            val stats = withContext(Dispatchers.IO) { buildStatsSnapshot() }
            updateRevision("library", libraryContent(library), broadcast)
            updateRevision("stats", stats, broadcast)
        }
    }

    private fun broadcast(event: SseEvent) {
        sessions.values.forEach { session -> session.channel.trySend(event) }
    }

    private suspend fun applyPlaybackEvent(event: JSONObject): Pair<JSONObject, Boolean> {
        val eventId = event.optString("eventId").trim()
        val kind = event.optString("kind").trim()
        val mediaId = event.optLong("mediaId", 0L)
        val result = JSONObject().put("eventId", eventId)
        if (eventId.isEmpty() || eventId.length > 100 || kind.isEmpty() || mediaId <= 0L) {
            return result.put("status", "rejected") to false
        }
        if (repository.song(mediaId) == null) {
            return result.put("status", "rejected") to false
        }
        val occurredAt = normalizeOccurredAt(event.optLong("occurredAt", 0L))
        return when (kind) {
            "play_started" -> {
                if (ledger.isEventSeen(eventId)) {
                    result.put("status", "duplicate") to false
                } else {
                    repository.recordHistoryAt(mediaId, occurredAt)
                    ledger.markEventSeen(eventId)
                    result.put("status", "applied") to true
                }
            }
            "play_counted" -> {
                if (ledger.isEventSeen(eventId)) {
                    result.put("status", "duplicate") to false
                } else {
                    repository.recordPlayedAt(mediaId, occurredAt)
                    ledger.markEventSeen(eventId)
                    result.put("status", "applied") to true
                }
            }
            "listen" -> {
                val playId = event.optString("playId").trim()
                if (!isValidDeviceId(playId)) {
                    result.put("status", "rejected") to false
                } else {
                    val totalMs = event.optLong("totalMs", 0L).coerceIn(0L, 24L * 60L * 60L * 1000L)
                    val previous = ledger.appliedListenMs(playId)
                    val delta = listenDeltaMs(previous, totalMs)
                    if (delta <= 0L) {
                        result.put("status", "duplicate") to false
                    } else {
                        val day = listenDayFor(occurredAt)
                        val (seconds, remainder) = splitListenMs(ledger.carryMs(day), delta)
                        // Persist the idempotency ledger before touching Room so a
                        // retry after a failed DB write cannot double count.
                        ledger.setAppliedListenMs(playId, maxOf(previous, totalMs))
                        ledger.setCarryMs(day, remainder)
                        if (seconds > 0L) repository.recordListening(seconds, day)
                        result.put("status", "applied") to true
                    }
                }
            }
            else -> result.put("status", "rejected") to false
        }
    }
}
