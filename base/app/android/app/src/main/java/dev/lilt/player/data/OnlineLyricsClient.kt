package dev.lilt.player.data

import android.content.Context
import dev.lilt.player.library.AiConfig
import dev.lilt.player.library.LrclibRecord
import dev.lilt.player.library.LyricsSearchHit
import dev.lilt.player.library.MAX_SEARCH_HITS
import dev.lilt.player.library.OnlineLyricsText
import dev.lilt.player.library.ProviderStatus
import dev.lilt.player.library.SearchHitsResult
import dev.lilt.player.library.artistExact
import dev.lilt.player.library.cleanAiText
import dev.lilt.player.library.hitRelevance
import dev.lilt.player.library.isOpencodeGo
import dev.lilt.player.library.lrclibSearchUrl
import dev.lilt.player.library.normalizeMatchText
import dev.lilt.player.library.rankHits
import dev.lilt.player.library.titleExact
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.util.Locale
import java.util.UUID

/**
 * Minimal HTTP client for the optional online lyrics feature. Android's
 * HttpURLConnection is used so the app does not pull in OkHttp/Retrofit.
 * Every call is blocking; callers must run it on Dispatchers.IO.
 */
object OnlineLyricsClient {
    private const val USER_AGENT = "Lilt/1.0 (https://github.com/Colorful-black1/Lilt)"
    private const val LRCLIB_LIMIT = 2 * 1024 * 1024
    private const val ONLINE_LIMIT = 2 * 1024 * 1024
    private const val AI_LIMIT = 1024 * 1024
    private const val CONNECT_TIMEOUT_MS = 10_000
    private const val READ_TIMEOUT_MS = 25_000
    private const val AI_READ_TIMEOUT_MS = 90_000
    private const val NETEASE_SEARCH = "https://music.163.com/api/search/get/web"
    private const val NETEASE_LYRIC = "https://music.163.com/api/song/lyric"
    private const val QQ_SEARCH = "https://c.y.qq.com/soso/fcgi-bin/client_search_cp"
    private const val QQ_LYRIC = "https://c.y.qq.com/lyric/fcgi-bin/fcg_query_lyric_new.fcg"
    private const val ONLINE_MIN_INTERVAL_MS = 500L
    private val session = UUID.randomUUID().toString()

    /** Serializes and spaces every online request across providers. */
    private var lastOnlineAt = 0L

    @Synchronized
    private fun paceOnline() {
        val wait = ONLINE_MIN_INTERVAL_MS - (System.currentTimeMillis() - lastOnlineAt)
        if (wait > 0) Thread.sleep(wait)
        lastOnlineAt = System.currentTimeMillis()
    }

    class OnlineLyricsException(message: String) : Exception(message)

    /**
     * Online search used by the automatic lookup and the manual "versions"
     * picker. Domestic services are tried first; LRCLIB remains the fallback
     * for non-Chinese and niche tracks.
     */
    fun searchOnline(
        context: Context,
        providers: List<String>,
        title: String,
        artist: String,
        album: String,
        durationMs: Long,
        simplified: Boolean,
    ): List<LrclibRecord> {
        if (title.isBlank()) return emptyList()
        OnlineLyricsText.load(context)
        val duration = durationMs / 1000.0
        val all = mutableListOf<LrclibRecord>()
        var lastError: OnlineLyricsException? = null
        for (provider in providers) {
            val records = try {
                when (provider) {
                    "netease" -> searchNetease(title, artist, duration, simplified)
                    "qq" -> searchQq(title, artist, duration, simplified)
                    else -> searchLrclib(title, artist, album, simplified)
                }
            } catch (error: OnlineLyricsException) {
                lastError = error
                continue
            }
            if (records.isEmpty()) continue
            if (records.any { isCredible(it, artist, duration) }) {
                return records
            }
            all += records
        }
        if (all.isEmpty() && lastError != null) throw lastError
        return all
    }

    private fun isCredible(record: LrclibRecord, artist: String, duration: Double): Boolean {
        val unknown = artist.isBlank() || normalizeMatchText(artist) == "unknown artist"
        val artistOk = unknown || artistExact(artist, record.artistName)
        val durationOk = duration <= 1.0 || record.duration <= 1.0 ||
            kotlin.math.abs(record.duration - duration) <= 5.0
        return artistOk && durationOk
    }

    private fun neteaseHeaders(): List<Pair<String, String>> = listOf(
        "User-Agent" to USER_AGENT,
        "Referer" to "https://music.163.com/",
        "Cookie" to "appver=2.0.2",
        "Accept" to "application/json",
    )

    private fun qqHeaders(): List<Pair<String, String>> = listOf(
        "User-Agent" to USER_AGENT,
        "Referer" to "https://y.qq.com/portal/player.html",
        "Accept" to "application/json",
    )

    private fun searchNetease(
        title: String,
        artist: String,
        duration: Double,
        simplified: Boolean,
    ): List<LrclibRecord> {
        val query = "$title $artist".trim()
        val url = "$NETEASE_SEARCH?s=${encodeUrl(query)}&type=1&limit=10"
        paceOnline()
        val text = requestJson(
            url = url,
            method = "GET",
            headers = neteaseHeaders(),
            body = null,
            limit = ONLINE_LIMIT,
            timeout = READ_TIMEOUT_MS,
        )
        val picks = pickHits(parseNeteaseSearch(text), title, artist, duration, 2)
        val out = mutableListOf<LrclibRecord>()
        var lastError: OnlineLyricsException? = null
        for (record in picks) {
            try {
                val lyricUrl = "$NETEASE_LYRIC?id=${record.id}&lv=1&kv=1&tv=-1"
                paceOnline()
                val lyricText = requestJson(
                    url = lyricUrl,
                    method = "GET",
                    headers = neteaseHeaders(),
                    body = null,
                    limit = ONLINE_LIMIT,
                    timeout = READ_TIMEOUT_MS,
                )
                val lyric = parseNeteaseLyric(lyricText) ?: continue
                out += record.copy(
                    syncedLyrics = OnlineLyricsText.prepare(
                        lyric.first,
                        lyric.second,
                        simplified,
                    ),
                )
            } catch (error: OnlineLyricsException) {
                lastError = error
            }
        }
        if (out.isEmpty() && lastError != null) throw lastError
        return out
    }

    private fun searchQq(
        title: String,
        artist: String,
        duration: Double,
        simplified: Boolean,
    ): List<LrclibRecord> {
        val query = "$title $artist".trim()
        val url = "$QQ_SEARCH?w=${encodeUrl(query)}&format=json&n=10&cr=1&new_json=1"
        paceOnline()
        val text = requestJson(
            url = url,
            method = "GET",
            headers = qqHeaders(),
            body = null,
            limit = ONLINE_LIMIT,
            timeout = READ_TIMEOUT_MS,
        )
        val hits = parseQqSearch(text)
            .filter { titleExact(title, it.record.trackName) }
            .sortedWith(
                compareByDescending<QqHit> {
                    artistExact(artist, it.record.artistName)
                }.thenBy {
                    if (duration <= 1.0 || it.record.duration <= 1.0) {
                        0.0
                    } else {
                        kotlin.math.abs(it.record.duration - duration)
                    }
                },
            )
            .take(2)
        val out = mutableListOf<LrclibRecord>()
        var lastError: OnlineLyricsException? = null
        for (hit in hits) {
            if (hit.mid.isBlank()) continue
            try {
                val lyricUrl = "$QQ_LYRIC?songmid=${encodeUrl(hit.mid)}" +
                    "&format=json&nobase64=1&g_tk=5381"
                paceOnline()
                val lyricText = requestJson(
                    url = lyricUrl,
                    method = "GET",
                    headers = qqHeaders(),
                    body = null,
                    limit = ONLINE_LIMIT,
                    timeout = READ_TIMEOUT_MS,
                )
                val lyric = parseQqLyric(lyricText) ?: continue
                out += hit.record.copy(
                    syncedLyrics = OnlineLyricsText.prepare(
                        lyric.first,
                        lyric.second,
                        simplified,
                    ),
                )
            } catch (error: OnlineLyricsException) {
                lastError = error
            }
        }
        if (out.isEmpty() && lastError != null) throw lastError
        return out
    }

    /**
     * Keyword search used by the manual dialog. Unlike the automatic lookup it
     * returns every provider's hits without requiring an exact title or runtime
     * match; only near-duplicates inside one provider are collapsed.
     */
    fun searchHits(
        context: Context,
        providers: List<String>,
        keyword: String,
        title: String,
        artist: String,
        durationMs: Long,
        simplified: Boolean,
    ): SearchHitsResult {
        if (keyword.isBlank()) return SearchHitsResult(emptyList(), emptyList())
        OnlineLyricsText.load(context)
        val hits = mutableListOf<LyricsSearchHit>()
        val statuses = mutableListOf<ProviderStatus>()
        for (provider in providers) {
            try {
                val raw = when (provider) {
                    "netease" -> {
                        val url = "$NETEASE_SEARCH?s=${encodeUrl(keyword)}&type=1&limit=10"
                        paceOnline()
                        val text = requestJson(
                            url = url,
                            method = "GET",
                            headers = neteaseHeaders(),
                            body = null,
                            limit = ONLINE_LIMIT,
                            timeout = READ_TIMEOUT_MS,
                        )
                        parseNeteaseSearch(text).map { record ->
                            hitFromRecord(record, record.id.toString())
                        }
                    }
                    "qq" -> {
                        val url = "$QQ_SEARCH?w=${encodeUrl(keyword)}" +
                            "&format=json&n=10&cr=1&new_json=1"
                        paceOnline()
                        val text = requestJson(
                            url = url,
                            method = "GET",
                            headers = qqHeaders(),
                            body = null,
                            limit = ONLINE_LIMIT,
                            timeout = READ_TIMEOUT_MS,
                        )
                        parseQqSearch(text).map { hit ->
                            hitFromRecord(hit.record, hit.mid)
                        }
                    }
                    else -> {
                        paceOnline()
                        val text = requestJson(
                            url = lrclibSearchUrl("", "", "", queryOnly = keyword),
                            method = "GET",
                            headers = lrclibHeaders(),
                            body = null,
                            limit = LRCLIB_LIMIT,
                            timeout = READ_TIMEOUT_MS,
                        )
                        parseLrclib(text).map { record ->
                            val text = record.text()?.let {
                                if (simplified) OnlineLyricsText.toSimplified(it) else it
                            }
                            hitFromRecord(
                                record = record,
                                fetchId = record.id.toString(),
                                text = text,
                                synced = record.isSynced(),
                            )
                        }
                    }
                }
                val ranked = rankHits(raw, title, artist, durationMs / 1000.0)
                statuses += ProviderStatus(provider = provider, hits = ranked.size)
                hits += ranked
            } catch (error: OnlineLyricsException) {
                statuses += ProviderStatus(
                    provider = provider,
                    hits = 0,
                    error = error.message ?: "request failed",
                )
            }
        }
        val order = providers.withIndex().associate { (index, value) -> value to index }
        val duration = durationMs / 1000.0
        val sorted = hits.sortedWith(
            compareByDescending<LyricsSearchHit> { hitRelevance(it, title, artist, duration) }
                .thenBy { order[it.provider] ?: Int.MAX_VALUE }
                .thenBy { it.duration },
        )
        val capped = sorted.take(MAX_SEARCH_HITS)
        val cappedStatuses = statuses.map { status ->
            if (status.error != null) {
                status
            } else {
                status.copy(
                    hits = capped.count { it.provider == status.provider },
                )
            }
        }
        return SearchHitsResult(capped, cappedStatuses)
    }

    /** Loads the text for one search hit. LRCLIB hits already carry it. */
    fun hitLyric(hit: LyricsSearchHit, simplified: Boolean): String? {
        hit.text?.takeIf { it.isNotBlank() }?.let { return it }
        return when (hit.provider) {
            "netease" -> {
                val id = hit.fetchId.toLongOrNull() ?: return null
                val lyricUrl = "$NETEASE_LYRIC?id=$id&lv=1&kv=1&tv=-1"
                paceOnline()
                val text = requestJson(
                    url = lyricUrl,
                    method = "GET",
                    headers = neteaseHeaders(),
                    body = null,
                    limit = ONLINE_LIMIT,
                    timeout = READ_TIMEOUT_MS,
                )
                parseNeteaseLyric(text)?.let {
                    OnlineLyricsText.prepare(it.first, it.second, simplified)
                }
            }
            "qq" -> {
                if (hit.fetchId.isBlank()) return null
                val lyricUrl = "$QQ_LYRIC?songmid=${encodeUrl(hit.fetchId)}" +
                    "&format=json&nobase64=1&g_tk=5381"
                paceOnline()
                val text = requestJson(
                    url = lyricUrl,
                    method = "GET",
                    headers = qqHeaders(),
                    body = null,
                    limit = ONLINE_LIMIT,
                    timeout = READ_TIMEOUT_MS,
                )
                parseQqLyric(text)?.let {
                    OnlineLyricsText.prepare(it.first, it.second, simplified)
                }
            }
            else -> null
        }
    }

    private fun hitFromRecord(
        record: LrclibRecord,
        fetchId: String,
        text: String? = null,
        synced: Boolean? = null,
    ): LyricsSearchHit = LyricsSearchHit(
        provider = record.provider,
        fetchId = fetchId,
        trackName = record.trackName,
        artistName = record.artistName,
        albumName = record.albumName,
        duration = record.duration,
        instrumental = record.instrumental,
        synced = synced,
        text = text,
    )

    fun searchLrclib(
        title: String,
        artist: String,
        album: String,
        simplified: Boolean = false,
    ): List<LrclibRecord> {
        if (title.isBlank()) return emptyList()
        paceOnline()
        val first = requestJson(
            url = lrclibSearchUrl(title, artist, album),
            method = "GET",
            headers = lrclibHeaders(),
            body = null,
            limit = LRCLIB_LIMIT,
            timeout = READ_TIMEOUT_MS,
        )
        var records = parseLrclib(first)
        if (records.isEmpty()) {
            Thread.sleep(350)
            paceOnline()
            val query = listOf(title.trim(), artist.trim())
                .filter { it.isNotEmpty() }
                .joinToString(" ")
            val second = requestJson(
                url = lrclibSearchUrl(title, artist, album, queryOnly = query),
                method = "GET",
                headers = lrclibHeaders(),
                body = null,
                limit = LRCLIB_LIMIT,
                timeout = READ_TIMEOUT_MS,
            )
            records = parseLrclib(second)
        }
        return if (simplified) {
            records.map { record ->
                record.copy(
                    syncedLyrics = record.syncedLyrics?.let(OnlineLyricsText::toSimplified),
                    plainLyrics = record.plainLyrics?.let(OnlineLyricsText::toSimplified),
                )
            }
        } else {
            records
        }
    }

    fun fetchModels(config: AiConfig): List<String> {
        val normalized = config.normalized()
            ?: throw OnlineLyricsException("接口地址或模型无效")
        val text = aiRequest(normalized, "models", null, READ_TIMEOUT_MS)
        val root = runCatching { JSONObject(text) }.getOrNull()
        val array = root?.optJSONArray("data")
            ?: root?.optJSONArray("models")
            ?: runCatching { JSONArray(text) }.getOrNull()
            ?: throw OnlineLyricsException("模型列表不是合法 JSON")
        val models = linkedSetOf<String>()
        for (index in 0 until array.length()) {
            val item = array.opt(index)
            val id = when (item) {
                is String -> item
                is JSONObject -> item.optString("id").ifEmpty {
                    item.optString("name").ifEmpty { item.optString("model") }
                }
                else -> ""
            }.trim().removePrefix("models/")
            if (id.isNotEmpty()) models += id
            if (models.size >= 300) break
        }
        if (models.isEmpty()) throw OnlineLyricsException("未获取到任何模型")
        return models.sorted()
    }

    fun testAi(config: AiConfig): String {
        val normalized = config.normalized()
            ?: throw OnlineLyricsException("接口地址或模型无效")
        // Listing models only proves authentication. Also send a tiny chat
        // request so a broken generation endpoint is not reported as success.
        val models = runCatching { fetchModels(normalized) }
        val text = complete(
            normalized,
            "You are a connection test. Reply with exactly OK.",
            "OK",
            READ_TIMEOUT_MS,
        )
        val line = text.lineSequence().firstOrNull()?.trim().orEmpty()
        if (line.isEmpty()) throw OnlineLyricsException("AI 未返回内容")
        return models.getOrNull()?.let { "连接成功 · ${it.size} 个模型 · $line" }
            ?: "连接成功 · $line"
    }

    fun fetchAiLyrics(
        config: AiConfig,
        title: String,
        artist: String,
        album: String,
        durationMs: Long,
    ): String? {
        val normalized = config.normalized()
            ?: throw OnlineLyricsException("接口地址或模型无效")
        val minutes = if (durationMs > 0L) {
            val total = durationMs / 1000L
            "%d:%02d".format(Locale.ROOT, total / 60, total % 60)
        } else {
            "unknown"
        }
        val system = "You prepare a draft LRC file for a user who owns a local copy " +
            "of the recording. Write the lyric lines you know from your own knowledge, " +
            "each prefixed with an approximate [mm:ss.xx] timestamp. The user will review " +
            "and edit the draft before saving, so approximate timing is acceptable; never " +
            "return NOT_FOUND just because the exact timing is uncertain. Return only the " +
            "LRC lines. Do not add a title, translation, notes or explanation. If you do " +
            "not know this song at all, return exactly NOT_FOUND."
        val user = "Title: $title\nArtist: $artist\nAlbum: $album\nDuration: $minutes\n\n" +
            "The user owns a local copy. Return draft LRC lyrics, or NOT_FOUND."
        val cleaned = cleanAiText(complete(normalized, system, user, AI_READ_TIMEOUT_MS))
            ?: return null
        if (looksLikeRefusal(cleaned)) {
            throw OnlineLyricsException("AI 供应商拒绝提供歌词（可能受版权限制）")
        }
        return cleaned
    }

    private fun looksLikeRefusal(text: String): Boolean {
        val lower = text.lowercase(Locale.ROOT)
        val short = text.lineSequence().count { it.isNotBlank() } <= 3
        return short && listOf(
            "i can't provide",
            "i cannot provide",
            "i can't help with",
            "i cannot help with",
            "unable to provide",
            "can't provide lyrics",
            "cannot provide lyrics",
            "cannot reproduce",
            "can't reproduce",
            "copyright",
            "版权",
            "无法提供",
            "不能提供",
            "抱歉，我",
        ).any { lower.contains(it) }
    }

    private fun complete(
        config: AiConfig,
        system: String,
        user: String,
        timeout: Int,
    ): String {
        val body = JSONObject().apply {
            put("model", config.model)
            put(
                "messages",
                JSONArray().apply {
                    put(JSONObject().put("role", "system").put("content", system))
                    put(JSONObject().put("role", "user").put("content", user))
                },
            )
            put("temperature", 0)
            put("stream", false)
        }.toString()
        val text = aiRequest(config, "chat/completions", body, timeout)
        val root = runCatching { JSONObject(text) }.getOrNull()
            ?: throw OnlineLyricsException("AI 响应不是合法 JSON")
        root.optJSONObject("error")?.let { error ->
            val message = error.optString("message").ifEmpty { "AI 请求失败" }
            throw OnlineLyricsException(message)
        }
        val choices = root.optJSONArray("choices")
            ?: throw OnlineLyricsException("AI 未返回内容")
        val choice = choices.optJSONObject(0)
            ?: throw OnlineLyricsException("AI 未返回内容")
        choice.optString("text").takeIf { it.isNotBlank() }?.let { return it }
        val content = choice.optJSONObject("message")?.opt("content")
        when (content) {
            is String -> if (content.isNotBlank()) return content
            is JSONArray -> {
                val joined = buildString {
                    for (index in 0 until content.length()) {
                        val part = content.opt(index)
                        when (part) {
                            is String -> append(part)
                            is JSONObject -> append(part.optString("text"))
                        }
                    }
                }
                if (joined.isNotBlank()) return joined
            }
        }
        throw OnlineLyricsException("AI 未返回内容")
    }

    private fun aiRequest(
        config: AiConfig,
        path: String,
        body: String?,
        timeout: Int,
    ): String {
        val base = config.baseUrl.trimEnd('/')
        val url = "$base/${path.trimStart('/')}"
        val headers = mutableListOf(
            "User-Agent" to USER_AGENT,
            "Accept" to "application/json",
            "Authorization" to "Bearer ${config.apiKey}",
        )
        if (isOpencodeGo(config.provider, base)) {
            headers += "x-opencode-session" to session
        }
        if (body != null) headers += "Content-Type" to "application/json"
        return try {
            requestJson(
                url = url,
                method = if (body == null) "GET" else "POST",
                headers = headers,
                body = body,
                limit = AI_LIMIT,
                timeout = timeout,
            )
        } catch (error: OnlineLyricsException) {
            throw OnlineLyricsException(error.message.orEmpty().replace(config.apiKey, "***"))
        }
    }

    private fun lrclibHeaders(): List<Pair<String, String>> = listOf(
        "User-Agent" to USER_AGENT,
        "Accept" to "application/json",
    )

    internal data class QqHit(val mid: String, val record: LrclibRecord)

    internal fun parseNeteaseSearch(text: String): List<LrclibRecord> {
        val root = runCatching { JSONObject(text) }.getOrNull() ?: return emptyList()
        val songs = root.optJSONObject("result")?.optJSONArray("songs") ?: return emptyList()
        val out = mutableListOf<LrclibRecord>()
        for (index in 0 until songs.length()) {
            val song = songs.optJSONObject(index) ?: continue
            val artists = song.optJSONArray("artists") ?: JSONArray()
            val names = (0 until artists.length()).mapNotNull { artistIndex ->
                artists.optJSONObject(artistIndex)
                    ?.optString("name")
                    ?.trim()
                    ?.takeIf { it.isNotEmpty() }
            }
            val name = song.optString("name").trim()
            if (name.isEmpty()) continue
            out += LrclibRecord(
                id = song.optLong("id", 0L),
                trackName = name,
                artistName = names.joinToString(", "),
                albumName = song.optJSONObject("album")?.optString("name").orEmpty(),
                duration = song.optDouble("duration", 0.0) / 1000.0,
                provider = "netease",
            )
        }
        return out
    }

    internal fun parseNeteaseLyric(text: String): Pair<String, String>? {
        val root = runCatching { JSONObject(text) }.getOrNull() ?: return null
        if (root.optBoolean("nolyric", false) || root.optBoolean("uncollected", false)) {
            return null
        }
        val lyric = root.optJSONObject("lrc")?.optString("lyric").orEmpty().trim()
        if (lyric.isEmpty()) return null
        val translation = root.optJSONObject("tlyric")?.optString("lyric").orEmpty().trim()
        return lyric to translation
    }

    internal fun parseQqSearch(text: String): List<QqHit> {
        val root = runCatching { JSONObject(text) }.getOrNull() ?: return emptyList()
        val list = root.optJSONObject("data")
            ?.optJSONObject("song")
            ?.optJSONArray("list")
            ?: return emptyList()
        val out = mutableListOf<QqHit>()
        for (index in 0 until list.length()) {
            val song = list.optJSONObject(index) ?: continue
            val title = htmlUnescape(song.optString("title")).trim()
            if (title.isEmpty()) continue
            val singers = song.optJSONArray("singer") ?: JSONArray()
            val names = (0 until singers.length()).mapNotNull { singerIndex ->
                singers.optJSONObject(singerIndex)
                    ?.optString("name")
                    ?.trim()
                    ?.takeIf { it.isNotEmpty() }
            }
            out += QqHit(
                mid = song.optString("mid"),
                record = LrclibRecord(
                    id = song.optLong("id", 0L),
                    trackName = title,
                    artistName = names.joinToString(", "),
                    albumName = song.optJSONObject("album")?.optString("name").orEmpty(),
                    duration = song.optDouble("interval", 0.0),
                    provider = "qq",
                ),
            )
        }
        return out
    }

    internal fun parseQqLyric(text: String): Pair<String, String>? {
        val root = runCatching { JSONObject(text) }.getOrNull() ?: return null
        if (root.optInt("retcode", 0) != 0) return null
        val lyric = htmlUnescape(root.optString("lyric")).replace("\r\n", "\n")
        if (lyric.isBlank()) return null
        return lyric to htmlUnescape(root.optString("trans"))
    }

    private fun pickHits(
        hits: List<LrclibRecord>,
        title: String,
        artist: String,
        duration: Double,
        limit: Int,
    ): List<LrclibRecord> = hits
        .filter { titleExact(title, it.trackName) }
        .sortedWith(
            compareByDescending<LrclibRecord> { artistExact(artist, it.artistName) }
                .thenBy {
                    if (duration <= 1.0 || it.duration <= 1.0) {
                        0.0
                    } else {
                        kotlin.math.abs(it.duration - duration)
                    }
                },
        )
        .take(limit)

    internal fun htmlUnescape(text: String): String {
        if (!text.contains('&')) return text
        var value = text
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&nbsp;", " ")
        value = value.replace(Regex("&#(x?)([0-9a-fA-F]+);")) { match ->
            val hex = match.groupValues[1].isNotEmpty()
            val code = match.groupValues[2].toIntOrNull(if (hex) 16 else 10)
            code?.let { String(Character.toChars(it)) } ?: match.value
        }
        return value.replace("&amp;", "&")
    }

    private fun encodeUrl(value: String): String =
        URLEncoder.encode(value, "UTF-8").replace("+", "%20")

    private fun parseLrclib(text: String): List<LrclibRecord> {
        val array = runCatching { JSONArray(text) }.getOrNull() ?: return emptyList()
        return (0 until array.length()).mapNotNull { index ->
            array.optJSONObject(index)?.let(LrclibRecord::fromJson)
        }
    }

    private fun requestJson(
        url: String,
        method: String,
        headers: List<Pair<String, String>>,
        body: String?,
        limit: Int,
        timeout: Int,
    ): String {
        var connection: HttpURLConnection? = null
        try {
            val conn = URL(url).openConnection() as HttpURLConnection
            connection = conn
            conn.apply {
                requestMethod = method
                connectTimeout = CONNECT_TIMEOUT_MS
                readTimeout = timeout
                instanceFollowRedirects = true
                useCaches = false
                for ((name, value) in headers) setRequestProperty(name, value)
            }
            if (body != null) {
                conn.doOutput = true
                conn.outputStream.use { output ->
                    output.write(body.toByteArray(Charsets.UTF_8))
                }
            }
            val code = conn.responseCode
            if (code == 429) {
                val retry = conn.getHeaderField("Retry-After")
                    ?.trim()
                    ?.toLongOrNull()
                    ?.coerceIn(1L, 120L)
                    ?: 30L
                throw OnlineLyricsException("请求频率受限，请 $retry 秒后重试")
            }
            val stream: InputStream = if (code in 200..299) {
                conn.inputStream
            } else {
                conn.errorStream ?: throw OnlineLyricsException("HTTP $code")
            }
            val text = readLimited(stream, limit)
            if (code !in 200..299) {
                val detail = text.trim().take(240)
                throw OnlineLyricsException(
                    if (detail.isEmpty()) "HTTP $code" else "HTTP $code: $detail",
                )
            }
            return text
        } catch (error: OnlineLyricsException) {
            throw error
        } catch (error: Exception) {
            throw OnlineLyricsException(
                "无法连接服务：${error.message ?: error.javaClass.simpleName}",
            )
        } finally {
            connection?.disconnect()
        }
    }

    private fun readLimited(stream: InputStream, limit: Int): String {
        stream.use { input ->
            val output = ByteArrayOutputStream()
            val buffer = ByteArray(8192)
            var total = 0
            while (true) {
                val read = input.read(buffer)
                if (read <= 0) break
                val take = minOf(read, limit - total)
                if (take > 0) output.write(buffer, 0, take)
                total += read
                if (total >= limit) break
            }
            return output.toString(Charsets.UTF_8.name())
        }
    }
}
