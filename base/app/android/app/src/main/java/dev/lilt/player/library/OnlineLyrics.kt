package dev.lilt.player.library

import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

/**
 * Pure matching/model helpers for the optional online lyrics feature. Network
 * calls live in `data/OnlineLyricsClient.kt`; keeping this file free of Android
 * APIs lets the JVM unit tests cover the fragile parts.
 */

enum class LyricsSource(val wire: String) {
    LOCAL("local"),
    LRCLIB("lrclib"),
    USER("user"),
    ;

    companion object {
        fun fromWire(value: String?): LyricsSource = when (value) {
            // Lyrics saved by the removed AI fallback remain user-owned text.
            "ai" -> USER
            else -> entries.firstOrNull { it.wire == value } ?: LOCAL
        }
    }
}

data class LrclibRecord(
    val id: Long = 0,
    val trackName: String = "",
    val artistName: String = "",
    val albumName: String = "",
    /** Seconds, as returned by LRCLIB. */
    val duration: Double = 0.0,
    val instrumental: Boolean = false,
    val hasWordSync: Boolean = false,
    val plainLyrics: String? = null,
    val syncedLyrics: String? = null,
    /** `netease`, `qq` or `lrclib`. */
    val provider: String = "lrclib",
) {
    fun text(): String? =
        syncedLyrics?.takeIf { it.isNotBlank() }
            ?: plainLyrics?.takeIf { it.isNotBlank() }

    fun isSynced(): Boolean = !syncedLyrics.isNullOrBlank()

    fun toJson(): JSONObject = JSONObject().apply {
        put("id", id)
        put("trackName", trackName)
        put("artistName", artistName)
        put("albumName", albumName)
        put("duration", duration)
        put("instrumental", instrumental)
        put("hasWordSync", hasWordSync)
        put("plainLyrics", plainLyrics ?: JSONObject.NULL)
        put("syncedLyrics", syncedLyrics ?: JSONObject.NULL)
        put("provider", provider)
    }

    companion object {
        fun fromJson(obj: JSONObject): LrclibRecord = LrclibRecord(
            id = obj.optLong("id", 0L),
            trackName = obj.optString("trackName", ""),
            artistName = obj.optString("artistName", ""),
            albumName = obj.optString("albumName", ""),
            duration = obj.optDouble("duration", 0.0),
            instrumental = obj.optBoolean("instrumental", false),
            hasWordSync = obj.optBoolean("hasWordSync", false),
            plainLyrics = if (obj.isNull("plainLyrics")) {
                null
            } else {
                obj.optString("plainLyrics", "").takeIf { it.isNotBlank() }
            },
            syncedLyrics = if (obj.isNull("syncedLyrics")) {
                null
            } else {
                obj.optString("syncedLyrics", "").takeIf { it.isNotBlank() }
            },
            provider = obj.optString("provider", "lrclib").ifBlank { "lrclib" },
        )
    }
}

/** English and Chinese labels for the online lyrics providers. */
fun providerLabel(provider: String): Pair<String, String> = when (provider) {
    "netease" -> "Netease Cloud Music" to "网易云音乐"
    "qq" -> "QQ Music" to "QQ音乐"
    else -> "LRCLIB" to "LRCLIB"
}

/** One row in the manual lyrics search dialog. */
data class LyricsSearchHit(
    val provider: String,
    /** NetEase song id, QQ `mid` or LRCLIB id. */
    val fetchId: String,
    val trackName: String,
    val artistName: String,
    val albumName: String,
    val duration: Double,
    val instrumental: Boolean = false,
    /** `null` when the service only reveals the format after fetching. */
    val synced: Boolean? = null,
    /** LRCLIB returns the text with the search; others fetch on demand. */
    val text: String? = null,
)

data class ProviderStatus(
    val provider: String,
    val hits: Int,
    val error: String? = null,
)

data class SearchHitsResult(
    val hits: List<LyricsSearchHit>,
    val statuses: List<ProviderStatus>,
)

const val MAX_HITS_PER_PROVIDER = 8
/** The manual search picker never shows more than this many combined rows. */
const val MAX_SEARCH_HITS = 10

fun hitRelevance(
    hit: LyricsSearchHit,
    title: String,
    artist: String,
    duration: Double,
): Float {
    var score = 0f
    val wanted = normalizeMatchText(title)
    val found = normalizeMatchText(hit.trackName)
    if (wanted.isNotEmpty() && wanted == found) {
        score += 0.45f
    } else if (wanted.isNotEmpty() && found.isNotEmpty() &&
        (found.contains(wanted) || wanted.contains(found))
    ) {
        score += 0.20f
    }
    val unknownArtist = artist.isBlank() || normalizeMatchText(artist) == "unknown artist"
    if (!unknownArtist && artistExact(artist, hit.artistName)) score += 0.25f
    val diff = if (duration > 1.0 && hit.duration > 1.0) {
        kotlin.math.abs(hit.duration - duration)
    } else {
        Double.POSITIVE_INFINITY
    }
    if (diff <= 2.5) score += 0.20f else if (diff <= 5.0) score += 0.08f
    if (hit.synced == true) score += 0.03f
    return score
}

private fun sameSearchHit(left: LyricsSearchHit, right: LyricsSearchHit): Boolean {
    if (left.provider != right.provider) return false
    if (normalizeMatchText(left.trackName) != normalizeMatchText(right.trackName)) return false
    if (normalizeMatchText(left.artistName) != normalizeMatchText(right.artistName)) return false
    if (!left.duration.isFinite() || !right.duration.isFinite() ||
        left.duration <= 1.0 || right.duration <= 1.0
    ) {
        return true
    }
    return kotlin.math.abs(left.duration - right.duration) <= 2.5
}

/** Ranks and caps one provider's hits; never drops a genuinely different title. */
fun rankHits(
    hits: List<LyricsSearchHit>,
    title: String,
    artist: String,
    duration: Double,
): List<LyricsSearchHit> {
    val sorted = hits.sortedWith(
        compareByDescending<LyricsSearchHit> { hitRelevance(it, title, artist, duration) }
            .thenBy { it.duration },
    )
    val out = mutableListOf<LyricsSearchHit>()
    for (hit in sorted) {
        if (out.any { sameSearchHit(it, hit) }) continue
        out += hit
        if (out.size >= MAX_HITS_PER_PROVIDER) break
    }
    return out
}

data class LyricsCandidate(
    val record: LrclibRecord,
    val score: Float,
    val durationDiff: Double,
    val titleExact: Boolean,
    val artistExact: Boolean,
) {
    fun toJson(): JSONObject = JSONObject().apply {
        put("record", record.toJson())
        put("score", score.toDouble())
        put("durationDiff", durationDiff)
        put("titleExact", titleExact)
        put("artistExact", artistExact)
    }

    companion object {
        fun fromJson(obj: JSONObject): LyricsCandidate? {
            val record = obj.optJSONObject("record") ?: return null
            return LyricsCandidate(
                record = LrclibRecord.fromJson(record),
                score = obj.optDouble("score", 0.0).toFloat(),
                durationDiff = obj.optDouble("durationDiff", Double.POSITIVE_INFINITY),
                titleExact = obj.optBoolean("titleExact", false),
                artistExact = obj.optBoolean("artistExact", false),
            )
        }
    }
}

sealed class MatchOutcome {
    data class Best(val candidate: LyricsCandidate) : MatchOutcome()
    data class Ambiguous(val candidates: List<LyricsCandidate>) : MatchOutcome()
    data object Instrumental : MatchOutcome()
    data object None : MatchOutcome()
}

fun candidatesToJson(candidates: List<LyricsCandidate>): String =
    JSONArray().apply { candidates.forEach { put(it.toJson()) } }.toString()

fun candidatesFromJson(text: String?): List<LyricsCandidate> {
    if (text.isNullOrBlank()) return emptyList()
    return runCatching {
        val array = JSONArray(text)
        (0 until array.length()).mapNotNull { index ->
            array.optJSONObject(index)?.let(LyricsCandidate::fromJson)
        }
    }.getOrDefault(emptyList())
}

private fun stripBrackets(input: String): String {
    val out = StringBuilder(input.length)
    var depth = 0
    for (ch in input) {
        when (ch) {
            '(', '[', '{', '（', '【', '｛' -> depth++
            ')', ']', '}', '）', '】', '｝' -> depth = (depth - 1).coerceAtLeast(0)
            else -> if (depth == 0) out.append(ch)
        }
    }
    return out.toString()
}

/** Lowercase, drop punctuation and bracketed/live/remaster suffixes. */
fun normalizeMatchText(input: String): String {
    var text = stripBrackets(input).lowercase(Locale.ROOT)
    text = text.replace(Regex("\\s+-\\s+remaster(ed)?.*$"), "")
    text = text.replace(Regex("\\s+remaster(ed)?.*$"), "")
    text = text.replace(Regex("\\s+(feat\\.|ft\\.|featuring)\\s+.*$"), "")
    for (suffix in listOf(
        " - live",
        " live version",
        " album version",
        " - demo",
        " - edit",
    )) {
        if (text.endsWith(suffix)) text = text.dropLast(suffix.length)
    }
    val out = StringBuilder(text.length)
    var lastSpace = false
    for (ch in text) {
        if (ch.isLetterOrDigit() || ch == '\'') {
            out.append(ch)
            lastSpace = false
        } else if (!lastSpace && out.isNotEmpty()) {
            out.append(' ')
            lastSpace = true
        }
    }
    return out.toString().trim()
}

private fun artistTokens(input: String): List<String> {
    var expanded = input.lowercase(Locale.ROOT)
    for (marker in listOf(" feat.", " feat ", " ft.", " ft ", " featuring ")) {
        expanded = expanded.replace(marker, ";")
    }
    return expanded
        .split(';', '/', '&', ',', '、', '|')
        .map(::normalizeMatchText)
        .filter { it.isNotEmpty() && it != "the" }
}

fun artistExact(left: String, right: String): Boolean {
    val leftTokens = artistTokens(left)
    val rightTokens = artistTokens(right)
    if (leftTokens.isEmpty() || rightTokens.isEmpty()) return false
    return rightTokens.any { token ->
        leftTokens.any { other ->
            other == token ||
                (token.length >= 4 && other.length >= 4 &&
                    (other.contains(token) || token.contains(other)))
        }
    }
}

fun titleExact(left: String, right: String): Boolean {
    val a = normalizeMatchText(left)
    val b = normalizeMatchText(right)
    if (a.isEmpty() || b.isEmpty()) return false
    if (a == b) return true
    val shorter = minOf(a.length, b.length)
    return shorter >= 6 && (a.contains(b) || b.contains(a))
}

fun rankCandidates(
    records: List<LrclibRecord>,
    title: String,
    artist: String,
    durationSeconds: Double,
): List<LyricsCandidate> {
    val artistUnknown = artist.isBlank() || normalizeMatchText(artist) == "unknown artist"
    val ranked = mutableListOf<LyricsCandidate>()
    for (record in records) {
        if (record.text() == null && !record.instrumental) continue
        if (!titleExact(title, record.trackName)) continue
        val artistSame = !artistUnknown && artistExact(artist, record.artistName)
        val diff = if (durationSeconds > 1.0 && record.duration > 1.0) {
            kotlin.math.abs(durationSeconds - record.duration)
        } else {
            Double.POSITIVE_INFINITY
        }
        var score = 0.55f
        if (artistSame) score += 0.25f else if (artistUnknown) score += 0.15f
        if (diff <= 2.5) score += 0.20f else if (diff <= 5.0) score += 0.08f
        if (record.isSynced()) score += 0.03f
        if (record.instrumental) score -= 0.25f
        if (!durationSeconds.isFinite() || durationSeconds <= 1.0) score += 0.10f
        ranked += LyricsCandidate(
            record = record,
            score = score.coerceIn(0f, 1f),
            durationDiff = diff,
            titleExact = true,
            artistExact = artistSame || artistUnknown,
        )
    }
    return ranked.sortedWith(
        compareByDescending<LyricsCandidate> { it.score }
            .thenBy { it.durationDiff },
    )
}

/**
 * Providers often carry the same master under different ids with a second or
 * two of runtime difference. Candidates are treated as the same recording when
 * normalized title and artist agree and the runtimes are within 2.5 s (or one
 * runtime is unknown), so near-duplicates keep the automatic path quiet.
 */
private fun sameRecording(left: LyricsCandidate, right: LyricsCandidate): Boolean {
    if (normalizeMatchText(left.record.trackName) !=
        normalizeMatchText(right.record.trackName)
    ) {
        return false
    }
    if (normalizeMatchText(left.record.artistName) !=
        normalizeMatchText(right.record.artistName)
    ) {
        return false
    }
    val leftDuration = left.record.duration
    val rightDuration = right.record.duration
    if (!leftDuration.isFinite() || !rightDuration.isFinite() ||
        leftDuration <= 1.0 || rightDuration <= 1.0
    ) {
        return true
    }
    return kotlin.math.abs(leftDuration - rightDuration) <= 2.5
}

/** Keeps the best-scored entry per recording, in ranking order. */
fun distinctVersions(ranked: List<LyricsCandidate>, minScore: Float): List<LyricsCandidate> {
    val out = mutableListOf<LyricsCandidate>()
    for (candidate in ranked) {
        if (candidate.record.instrumental || candidate.score < minScore) continue
        if (out.any { sameRecording(it, candidate) }) continue
        out += candidate
        if (out.size >= MAX_SEARCH_HITS) break
    }
    return out
}

fun chooseMatch(rankedInput: List<LyricsCandidate>): MatchOutcome {
    if (rankedInput.isEmpty()) return MatchOutcome.None
    if (rankedInput.none { !it.record.instrumental }) return MatchOutcome.Instrumental
    val ranked = rankedInput.filter { !it.record.instrumental }
    val top = ranked.first()
    val exactEnough = top.titleExact && top.artistExact &&
        (top.durationDiff <= 2.5 || !top.durationDiff.isFinite())
    if (exactEnough && top.score >= 0.90f) {
        // A second credible recording (live take, different master or a second
        // source) is offered instead of silently picking the highest score.
        val credible = distinctVersions(ranked, 0.80f)
        if (credible.size > 1) return MatchOutcome.Ambiguous(credible)
        return MatchOutcome.Best(top)
    }
    val ambiguous = distinctVersions(ranked, 0.62f)
    return if (ambiguous.isEmpty()) MatchOutcome.None else MatchOutcome.Ambiguous(ambiguous)
}

data class LrcCheck(
    val lines: Int,
    val timed: Boolean,
    val lastTimeMs: Long,
    val tooFewLines: Boolean,
    val beyondDuration: Boolean,
)

fun inspectLyrics(text: String, durationMs: Long): LrcCheck {
    val parsed = parseLrc(text)
    val lines = parsed.lines.count { it.text.isNotBlank() }
    val last = parsed.lines.maxOfOrNull { it.timeMs } ?: 0L
    return LrcCheck(
        lines = lines,
        timed = parsed.timed,
        lastTimeMs = last,
        tooFewLines = lines < 4,
        beyondDuration = durationMs > 1000L && last > durationMs + 15_000L,
    )
}

fun lrclibSearchUrl(
    title: String,
    artist: String,
    album: String,
    queryOnly: String? = null,
): String {
    val base = "https://lrclib.net/api/search"
    if (queryOnly != null) {
        return "$base?q=${encodeUrl(queryOnly)}"
    }
    val parts = mutableListOf("track_name=${encodeUrl(title)}")
    if (artist.isNotBlank() && !artist.equals("unknown artist", ignoreCase = true)) {
        parts += "artist_name=${encodeUrl(artist)}"
    }
    if (album.isNotBlank()) parts += "album_name=${encodeUrl(album)}"
    return "$base?${parts.joinToString("&")}"
}

private fun encodeUrl(value: String): String =
    java.net.URLEncoder.encode(value, "UTF-8").replace("+", "%20")
