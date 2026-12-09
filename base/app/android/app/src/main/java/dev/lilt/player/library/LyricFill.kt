package dev.lilt.player.library

/**
 * How much of one lyric line should already be filled in, given the progress of
 * the whole (possibly wrapped) text and the character range of that line.
 *
 * The karaoke fill is drawn by clipping the laid-out text at a fractional pixel
 * offset, so this only has to answer "which part of this line". Splitting by
 * character ranges keeps the wipe in reading order across wrapped lines instead
 * of sweeping a vertical curtain through all of them at once.
 *
 * [lineStart] and [lineEnd] are character offsets in the laid-out text,
 * [visibleChars] is the character count that is actually drawn (it is shorter
 * than the raw text when the last line is ellipsized) and [progress] is 0..1.
 */
fun lyricLineFill(
    progress: Float,
    lineStart: Int,
    lineEnd: Int,
    visibleChars: Int,
): Float {
    if (visibleChars <= 0) return 0f
    val from = lineStart.coerceAtLeast(0)
    val chars = (lineEnd - from).coerceAtLeast(1)
    val sung = visibleChars * progress.coerceIn(0f, 1f)
    return ((sung - from) / chars).coerceIn(0f, 1f)
}
