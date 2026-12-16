package dev.lilt.player.library

import kotlin.math.roundToLong

/** Short display form for lyric files that ship a pure-music placeholder line. */
const val INSTRUMENTAL_LYRIC_TEXT = "纯音乐，请欣赏"

private val INSTRUMENTAL_LYRIC_PLACEHOLDERS = setOf(
    "此歌曲为没有填词的纯音乐请您欣赏",
    "此歌曲为没有填词的纯音乐请欣赏",
    "此歌曲是没有填词的纯音乐请您欣赏",
    "此歌曲是没有填词的纯音乐请欣赏",
    "此歌曲为纯音乐请您欣赏",
    "此歌曲为纯音乐请欣赏",
    "这歌曲为没有填词的纯音乐请您欣赏",
    "这首歌为没有填词的纯音乐请您欣赏",
    "这首歌是没有填词的纯音乐请您欣赏",
    "这首歌为纯音乐请您欣赏",
    "这首歌是纯音乐请您欣赏",
    "本歌曲为没有填词的纯音乐请您欣赏",
    "本歌曲为纯音乐请您欣赏",
    "这是一首没有填词的纯音乐请您欣赏",
    "这是没有填词的纯音乐请您欣赏",
    "纯音乐请您欣赏",
    "纯音乐请欣赏",
    "此歌曲為沒有填詞的純音樂請您欣賞",
    "純音樂請您欣賞",
    "純音樂請欣賞",
)

/**
 * Matches the full-line placeholder some lyric files use for instrumentals,
 * ignoring punctuation and whitespace so comma/period variants all match.
 */
fun isInstrumentalLyricPlaceholder(value: String): Boolean {
    val key = value.filter { it.isLetterOrDigit() }
    return key.isNotEmpty() && key in INSTRUMENTAL_LYRIC_PLACEHOLDERS
}

/** One parsed LRC line. Plain-text lyrics use [timeMs] = 0 for every line. */
data class LrcLine(
    val timeMs: Long,
    val text: String,
    /** Chinese translation supplied by the lyrics service, when available. */
    val translation: String? = null,
)

/** Original line without its translation, for compact surfaces. */
fun LrcLine.original(): String = text

data class LrcDocument(
    val lines: List<LrcLine>,
    val timed: Boolean,
) {
    val isEmpty: Boolean get() = lines.isEmpty()
}

/**
 * Parses standard LRC time tags such as `[01:23.45]`, `[01:23,450]` and
 * `[1:23]`. Several tags may share one line. Metadata tags (`[ar:...]`) are
 * ignored. Lines without any tag are kept as plain lyrics at time zero.
 */
fun parseLrc(text: String): LrcDocument {
    val parsed = mutableListOf<LrcLine>()
    var sawRealTime = false
    text.removePrefix("\uFEFF").lineSequence().forEach { raw ->
        var rest = raw.trim()
        if (rest.isEmpty()) return@forEach
        val times = mutableListOf<Long>()
        while (rest.startsWith("[")) {
            val end = rest.indexOf(']')
            if (end <= 0) break
            val tag = rest.substring(1, end)
            rest = rest.substring(end + 1).trimStart()
            val parts = tag.split(':', limit = 2)
            if (parts.size != 2) continue
            val minutes = parts[0].trim().toLongOrNull() ?: continue
            val seconds = parts[1].trim().replace(',', '.').toDoubleOrNull() ?: continue
            if (minutes < 0 || seconds < 0.0) continue
            times += (minutes * 60_000L + (seconds * 1000.0).roundToLong()).coerceAtLeast(0)
        }
        val line = rest.trim()
        if (line.isEmpty()) return@forEach
        // `// …` lines carry the translation for the original line that shares
        // their timestamp. Fold them so highlighting and seeking stay
        // line-based; the renderer decides whether to show the translation.
        if (line.startsWith("//")) {
            val translation = line.removePrefix("//").trim()
            if (translation.isNotEmpty()) {
                if (times.size == 1) {
                    val index = parsed.indexOfLast {
                        it.translation == null &&
                            kotlin.math.abs(it.timeMs - times[0]) <= 150L
                    }
                    if (index >= 0) {
                        parsed[index] = parsed[index].copy(translation = translation)
                        return@forEach
                    }
                }
                parsed += LrcLine(times.firstOrNull() ?: 0L, translation)
                return@forEach
            }
        }
        val text = if (isInstrumentalLyricPlaceholder(line)) {
            INSTRUMENTAL_LYRIC_TEXT
        } else {
            line
        }
        if (times.isEmpty()) {
            parsed += LrcLine(0, text)
        } else {
            sawRealTime = true
            times.forEach { parsed += LrcLine(it, text) }
        }
    }
    return LrcDocument(
        lines = parsed.sortedBy { it.timeMs },
        timed = sawRealTime,
    )
}

/** Largest per-song lyric shift accepted from the UI, in milliseconds. */
const val LYRICS_OFFSET_LIMIT_MS = 60_000

fun clampLyricsOffset(offsetMs: Int): Int =
    offsetMs.coerceIn(-LYRICS_OFFSET_LIMIT_MS, LYRICS_OFFSET_LIMIT_MS)

/** Position used to pick the highlighted line. Positive offsets delay the lyrics. */
fun lyricsPositionMs(positionMs: Long, offsetMs: Int): Long =
    (positionMs - offsetMs).coerceAtLeast(0L)

/** Song position to seek to when the user taps a timed line. */
fun lyricsSeekMs(lineTimeMs: Long, offsetMs: Int): Long =
    (lineTimeMs + offsetMs).coerceAtLeast(0L)

/** Index of the line that should be highlighted, or -1 before the first tag. */
fun activeLrcLine(document: LrcDocument, positionMs: Long, offsetMs: Int = 0): Int {
    if (!document.timed) return -1
    val adjusted = lyricsPositionMs(positionMs, offsetMs)
    var active = -1
    // Stops at the first later line: this runs once per frame on the surfaces
    // that follow the playhead, so it must not scan the whole document.
    for (index in document.lines.indices) {
        if (document.lines[index].timeMs <= adjusted) active = index else break
    }
    return active
}

/**
 * Fraction of one timed lyric line that has already been sung, 0..1.
 * LRC only carries line timestamps, so this is a continuous wipe until the
 * next non-empty line. Long instrumental gaps are capped at eight seconds so
 * the line does not crawl for half a minute.
 */
fun lyricLineProgress(
    document: LrcDocument?,
    index: Int,
    positionMs: Long,
    offsetMs: Int,
): Float {
    if (document == null || document.lines.isEmpty()) return 0f
    if (!document.timed) return 1f
    val line = document.lines.getOrNull(index) ?: return 0f
    if (line.text.isBlank()) return 0f
    // Scanned with an index instead of `drop`: the surfaces that follow the
    // playhead call this on every frame and a sublist copy per frame showed up
    // as allocation churn.
    var next: Long? = null
    for (later in index + 1 until document.lines.size) {
        val candidate = document.lines[later]
        if (candidate.text.isNotBlank()) {
            next = candidate.timeMs
            break
        }
    }
    val span = ((next ?: (line.timeMs + 6_000L)) - line.timeMs).coerceIn(500L, 8_000L)
    val adjusted = lyricsPositionMs(positionMs, offsetMs)
    return ((adjusted - line.timeMs).toFloat() / span).coerceIn(0f, 1f)
}

fun formatLrcTimestamp(timeMs: Long): String {
    val totalSeconds = (timeMs.coerceAtLeast(0) / 1000).toInt()
    return "%d:%02d".format(totalSeconds / 60, totalSeconds % 60)
}

/** `mm:ss.d`; used where a 100 ms lyric shift must be visible. */
fun formatAdjustedTimestamp(timeMs: Long): String {
    val total = timeMs.coerceAtLeast(0)
    val minutes = total / 60_000
    val seconds = (total % 60_000) / 1000.0
    return "%d:%04.1f".format(minutes, seconds)
}
