package dev.lilt.player.library

import kotlin.math.pow

/**
 * Fixed per-strand gain variation shared with the desktop player. It never
 * changes over time, so adjacent filaments separate in height without adding
 * fake frame-to-frame noise.
 */
fun spectrumStrandGain(index: Int): Float {
    var x = (index * 0x9E3779B9.toInt()) xor 0xA5A55A5A.toInt()
    x = x xor (x ushr 16)
    x *= 0x85EBCA6B.toInt()
    x = x xor (x ushr 13)
    return 0.78f + 0.22f * ((x and 0xFFFF).toFloat() / 65_535f)
}

/** Smooth Catmull-Rom sampling of a band snapshot at a fractional band index. */
fun spectrumStrandLevel(values: FloatArray, position: Float): Float {
    if (values.isEmpty() || !position.isFinite()) return 0f
    val last = (values.size - 1).toFloat()
    val p = position.coerceIn(0f, last)
    val i1 = p.toInt()
    val i2 = (i1 + 1).coerceAtMost(values.size - 1)
    val i0 = (i1 - 1).coerceAtLeast(0)
    val i3 = (i2 + 1).coerceAtMost(values.size - 1)
    val t = p - i1
    val p0 = values[i0]
    val p1 = values[i1]
    val p2 = values[i2]
    val p3 = values[i3]
    val value = 0.5f * (
        2f * p1 +
            (-p0 + p2) * t +
            (2f * p0 - 5f * p1 + 4f * p2 - p3) * t * t +
            (-p0 + 3f * p1 - 3f * p2 + p3) * t * t * t
        )
    return if (value.isFinite()) value.coerceIn(0f, 1f) else 0f
}

/** Target height of one visual filament from the real band snapshot. */
fun spectrumStrandTarget(values: FloatArray, position: Float, index: Int): Float =
    (spectrumStrandLevel(values, position) * spectrumStrandGain(index))
        .pow(0.78f)
        .coerceIn(0f, 1f)

fun spectrumStrandCount(
    widthPx: Float,
    pitchPx: Float,
    minCount: Int,
    maxCount: Int,
): Int {
    if (!widthPx.isFinite() || widthPx <= 0f) return minCount.coerceAtLeast(1)
    val pitch = pitchPx.takeIf { it.isFinite() && it > 0f } ?: 4.5f
    return (widthPx / pitch).toInt().coerceIn(minCount, maxCount)
}
