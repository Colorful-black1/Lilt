package dev.lilt.player.library

import kotlin.math.roundToInt
import kotlin.math.roundToLong

/** The three lyric lines shown by the floating overlay. */
data class FloatingLyricLines(
    val before: String,
    val active: String,
    val after: String,
    /**
     * Timed line index that is currently active, or -1 before the first tag.
     * Plain lyrics use 0 so the first line gets the normal emphasis.
     */
    val activeIndex: Int,
)

/**
 * Picks the line window around the current position. Blank documents return
 * empty strings; plain text shows the first two lines without timing.
 */
fun floatingLyricLines(
    document: LrcDocument?,
    positionMs: Long,
    offsetMs: Int,
): FloatingLyricLines {
    val lines = document?.lines.orEmpty()
    if (lines.isEmpty()) return FloatingLyricLines("", "", "", -1)
    if (document?.timed != true) {
        return FloatingLyricLines(
            before = "",
            active = lines.getOrNull(0)?.text.orEmpty(),
            after = lines.getOrNull(1)?.text.orEmpty(),
            activeIndex = 0,
        )
    }
    val raw = activeLrcLine(document, positionMs, offsetMs)
    val center = if (raw >= 0) raw else 0
    return FloatingLyricLines(
        before = lines.getOrNull(center - 1)?.text.orEmpty(),
        active = lines[center].text,
        after = lines.getOrNull(center + 1)?.text.orEmpty(),
        activeIndex = raw,
    )
}

/** Floating lyric sizes use half-point steps between 18 and 44 sp. */
fun clampFloatingFontSize(value: Float): Float =
    ((value.coerceIn(18f, 44f) * 2f).roundToInt() / 2f)

const val FLOATING_WIDTH_MIN_DP = 200
const val FLOATING_WIDTH_MAX_DP = 560
const val FLOATING_WIDTH_DEFAULT_DP = 560

/** Default floating lyric colours: bright green played, sky blue unplayed. */
const val DEFAULT_FLOATING_PLAYED_COLOR: Int = 0xFF7CFC00.toInt()
const val DEFAULT_FLOATING_UNPLAYED_COLOR: Int = 0xFF87CEEB.toInt()

/** Floating overlay width is configured in dp and kept on a bounded range. */
fun clampFloatingWidthDp(value: Int): Int =
    value.coerceIn(FLOATING_WIDTH_MIN_DP, FLOATING_WIDTH_MAX_DP)

/**
 * Horizontal translation for a long active line. Progress 0 starts at the
 * left edge, progress 1 aligns the lyric's tail with the viewport's right
 * edge, and short lines never move. The viewport therefore advances from left
 * to right through the line exactly as the song progresses.
 */
fun floatingLyricOffset(
    textWidth: Float,
    viewportWidth: Float,
    progress: Float,
): Float {
    val overflow = textWidth - viewportWidth
    if (!overflow.isFinite() || overflow <= 0f) return 0f
    return overflow * progress.coerceIn(0f, 1f)
}

/**
 * Untimed lyrics have no progress to follow, so an overflowing line drifts
 * slowly from start to end while playing, then pauses and loops. Timed
 * positions are used as the clock, so pausing playback and seeking freeze or
 * move the drift naturally.
 */
fun floatingLyricLoopOffset(
    maxScroll: Float,
    positionMs: Long,
    speedPxPerSecond: Float,
    holdMs: Long = 1_200L,
): Float {
    if (!maxScroll.isFinite() || maxScroll <= 0f) return 0f
    if (!speedPxPerSecond.isFinite() || speedPxPerSecond <= 0f) return 0f
    val hold = holdMs.coerceAtLeast(0L)
    val travelMs = ((maxScroll / speedPxPerSecond) * 1_000f)
        .roundToLong()
        .coerceAtLeast(1L)
    val cycleMs = hold * 2L + travelMs
    val time = positionMs.coerceAtLeast(0L) % cycleMs
    return when {
        time < hold -> 0f
        time < hold + travelMs -> maxScroll * (time - hold).toFloat() / travelMs
        else -> maxScroll
    }
}

/**
 * Progress clock for paging untimed lyrics: one full pass over the available
 * pages every [cycleMs], driven by the player position so pausing freezes it.
 */
fun floatingLyricCycleProgress(
    positionMs: Long,
    cycleMs: Long = 12_000L,
): Float {
    if (cycleMs <= 0L) return 0f
    val safeCycle = cycleMs.coerceAtLeast(1L)
    return ((positionMs.coerceAtLeast(0L) % safeCycle).toFloat() / safeCycle)
        .coerceIn(0f, 1f)
}

/**
 * Splits one line into page ranges that each fit the viewport. Preferred
 * breaks (word or phrase boundaries) are used first; character clusters are
 * the fallback for a single word longer than the viewport.
 */
fun floatingLyricPageRanges(
    length: Int,
    viewportWidth: Float,
    preferredBreaks: List<Int>,
    fallbackBreaks: List<Int>,
    measure: (start: Int, end: Int) -> Float,
): List<IntRange> {
    if (length <= 0) return emptyList()
    if (!viewportWidth.isFinite() || viewportWidth <= 0f) return listOf(0 until length)
    val preferred = (preferredBreaks + length)
        .filter { it in 1..length }
        .distinct()
        .sorted()
    val fallback = (fallbackBreaks + length)
        .filter { it in 1..length }
        .distinct()
        .sorted()
    val pages = mutableListOf<IntRange>()
    var start = 0
    while (start < length) {
        var end = preferred.lastOrNull { it > start && measure(start, it) <= viewportWidth } ?: -1
        if (end <= start) {
            val fitting = fallback.lastOrNull { it > start && measure(start, it) <= viewportWidth }
            end = fitting ?: fallback.firstOrNull { it > start } ?: length
        }
        end = end.coerceIn(start + 1, length)
        pages += start until end
        start = end
    }
    return pages
}

/**
 * The page shown at a line's global progress. Each page owns the share of
 * progress equal to its width, so page one starts fully unplayed and the last
 * page finishes at progress 1.
 */
fun floatingLyricPageIndex(pageWidths: List<Float>, progress: Float): Int {
    if (pageWidths.isEmpty()) return 0
    val total = pageWidths.sum()
    if (!total.isFinite() || total <= 0f) return 0
    val target = progress.coerceIn(0f, 1f) * total
    var cumulative = 0f
    for (index in pageWidths.indices) {
        cumulative += pageWidths[index]
        if (target < cumulative || index == pageWidths.lastIndex) return index
    }
    return pageWidths.lastIndex
}

/**
 * Fraction of the active timed lyric line that has already been sung, 0..1.
 * LRC only has line timestamps, so this is a continuous wipe until the next
 * non-empty line. Long instrumental gaps are capped at eight seconds.
 */
fun floatingLyricProgress(
    document: LrcDocument?,
    positionMs: Long,
    offsetMs: Int,
): Float {
    if (document == null || document.lines.isEmpty()) return 0f
    if (!document.timed) return 1f
    val index = activeLrcLine(document, positionMs, offsetMs)
    if (index < 0) return 0f
    return lyricLineProgress(document, index, positionMs, offsetMs)
}

/** The five named accents, as opaque ARGB values for native overlay views. */
fun accentArgb(id: String): Int = when (id) {
    "sage" -> 0xFF9BC49A.toInt()
    "sky" -> 0xFF8FB7F0.toInt()
    "rose" -> 0xFFE6A0B4.toInt()
    "violet" -> 0xFFB4A4F4.toInt()
    else -> 0xFFF2B46B.toInt()
}

/** Widget progress uses a 0..1000 range so RemoteViews never overflows. */
fun widgetProgress(positionMs: Long, durationMs: Long): Int {
    if (durationMs <= 0L) return 0
    return ((positionMs.coerceAtLeast(0L).toDouble() / durationMs) * 1000.0)
        .roundToInt()
        .coerceIn(0, 1000)
}

/** `1:23 / 4:05`, or an empty string while the duration is unknown. */
fun widgetTimeLabel(positionMs: Long, durationMs: Long): String {
    if (durationMs <= 0L) return ""
    return "${clockLabel(positionMs)} / ${clockLabel(durationMs)}"
}

fun clockLabel(ms: Long): String {
    val total = (ms.coerceAtLeast(0L) / 1000L).toInt()
    val hours = total / 3600
    val minutes = (total % 3600) / 60
    val seconds = total % 60
    return if (hours > 0) "%d:%02d:%02d".format(hours, minutes, seconds)
    else "%d:%02d".format(minutes, seconds)
}
