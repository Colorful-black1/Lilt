package dev.lilt.player.library

import kotlin.math.abs
import kotlin.math.pow
import kotlin.math.roundToInt

/** Pure JVM-testable R1 logic: accent tokens, WCAG colour math, gesture helpers and EQ curve. */

const val R1_FAV_RED_ARGB: Long = 0xFFE8323CL

private const val ARGB_WHITE: Long = 0xFFFFFFFFL
private const val ARGB_BLACK: Long = 0xFF000000L

private val R1_ACCENT_IDS = setOf("ember", "sage", "cobalt", "rose", "gold", "violet")

private data class R1AccentToken(
    val dark: Long,
    val light: Long,
    val hi: Long,
    val lo: Long,
)

private val R1_ACCENT_TOKENS: Map<String, R1AccentToken> = mapOf(
    "ember" to R1AccentToken(
        dark = 0xFFEAA574L,
        light = 0xFFB7532EL,
        hi = 0xFFF7C9A1L,
        lo = 0xFFD08B57L,
    ),
    "sage" to R1AccentToken(
        dark = 0xFF8ECDB4L,
        light = 0xFF2F6F5CL,
        hi = 0xFFB9E4D3L,
        lo = 0xFF6AA88EL,
    ),
    "cobalt" to R1AccentToken(
        dark = 0xFF86ABEEL,
        light = 0xFF3B62A3L,
        hi = 0xFFB5CBF5L,
        lo = 0xFF5E88D2L,
    ),
    "rose" to R1AccentToken(
        dark = 0xFFE795A3L,
        light = 0xFFA84462L,
        hi = 0xFFF3BFC8L,
        lo = 0xFFC4687AL,
    ),
    "gold" to R1AccentToken(
        dark = 0xFFDEBB6EL,
        light = 0xFF8A6518L,
        hi = 0xFFF2D99EL,
        lo = 0xFFBD9647L,
    ),
    "violet" to R1AccentToken(
        dark = 0xFFB4A4F4L,
        light = 0xFF624BB0L,
        hi = 0xFFD0C5FAL,
        lo = 0xFF8A76D4L,
    ),
)

/** Maps legacy `"sky"` to `"cobalt"`, keeps the six valid R1 ids, and falls back to `"ember"`. */
fun normalizeR1Accent(id: String): String = when {
    id == "sky" -> "cobalt"
    id in R1_ACCENT_IDS -> id
    else -> "ember"
}

fun r1AccentHex(id: String, dark: Boolean): Long {
    val token = R1_ACCENT_TOKENS[normalizeR1Accent(id)] ?: R1_ACCENT_TOKENS.getValue("ember")
    return if (dark) token.dark else token.light
}

fun r1AccentHi(id: String): Long =
    (R1_ACCENT_TOKENS[normalizeR1Accent(id)] ?: R1_ACCENT_TOKENS.getValue("ember")).hi

fun r1AccentLo(id: String): Long =
    (R1_ACCENT_TOKENS[normalizeR1Accent(id)] ?: R1_ACCENT_TOKENS.getValue("ember")).lo

fun r1AccentHiLo(
    id: String,
    dark: Boolean,
    lightMixAccent: Boolean = false,
): Pair<Long, Long> {
    val normalized = normalizeR1Accent(id)
    return if (dark || !lightMixAccent) {
        Pair(r1AccentHi(normalized), r1AccentLo(normalized))
    } else {
        val light = r1AccentHex(normalized, false)
        Pair(
            mixArgb(light, ARGB_WHITE, 0.18f),
            mixArgb(light, ARGB_BLACK, 0.16f),
        )
    }
}

/** WCAG relative luminance of an sRGB colour (`c <= 0.03928 -> c/12.92` piecewise curve). */
fun wcagRelativeLuminance(argb: Long): Double {
    fun channel(byte: Long): Double {
        val c = (byte and 0xFFL) / 255.0
        return if (c <= 0.03928) c / 12.92 else ((c + 0.055) / 1.055).pow(2.4)
    }
    val r = channel((argb ushr 16) and 0xFFL)
    val g = channel((argb ushr 8) and 0xFFL)
    val b = channel(argb and 0xFFL)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

fun wcagContrastRatio(a: Long, b: Long): Double {
    val la = wcagRelativeLuminance(a)
    val lb = wcagRelativeLuminance(b)
    val lighter = maxOf(la, lb)
    val darker = minOf(la, lb)
    return (lighter + 0.05) / (darker + 0.05)
}

/** Linear byte-space interpolation between two ARGB colours (`t = 0` -> `a`, `t = 1` -> `b`). */
fun mixArgb(a: Long, b: Long, t: Float): Long {
    val f = if (t.isNaN()) 0f else t.coerceIn(0f, 1f)
    val aa = ((a ushr 24) and 0xFFL).toFloat()
    val ar = ((a ushr 16) and 0xFFL).toFloat()
    val ag = ((a ushr 8) and 0xFFL).toFloat()
    val ab = (a and 0xFFL).toFloat()
    val ba = ((b ushr 24) and 0xFFL).toFloat()
    val br = ((b ushr 16) and 0xFFL).toFloat()
    val bg = ((b ushr 8) and 0xFFL).toFloat()
    val bb = (b and 0xFFL).toFloat()
    val outA = (aa + (ba - aa) * f).roundToInt().coerceIn(0, 255).toLong()
    val outR = (ar + (br - ar) * f).roundToInt().coerceIn(0, 255).toLong()
    val outG = (ag + (bg - ag) * f).roundToInt().coerceIn(0, 255).toLong()
    val outB = (ab + (bb - ab) * f).roundToInt().coerceIn(0, 255).toLong()
    return (outA shl 24) or (outR shl 16) or (outG shl 8) or outB
}

fun alphaArgb(color: Long, alpha: Float): Long {
    val a = (alpha.coerceIn(0f, 1f) * 255f).roundToInt().coerceIn(0, 255).toLong()
    return (a shl 24) or (color and 0x00FFFFFFL)
}

/** Porter-Duff source-over compositing of `fg` (may have alpha) onto `bg`. */
fun compositeOver(fg: Long, bg: Long): Long {
    val fa = ((fg ushr 24) and 0xFFL) / 255.0
    val ba = ((bg ushr 24) and 0xFFL) / 255.0
    val outA = fa + ba * (1.0 - fa)
    if (outA <= 0.0) return 0L
    fun blend(fgByte: Long, bgByte: Long): Long {
        val f = (fgByte and 0xFFL).toDouble()
        val b = (bgByte and 0xFFL).toDouble()
        return (((f * fa + b * ba * (1.0 - fa)) / outA).roundToInt()).coerceIn(0, 255).toLong()
    }
    val outAlpha = (outA * 255.0).roundToInt().coerceIn(0, 255).toLong()
    val r = blend((fg ushr 16) and 0xFFL, (bg ushr 16) and 0xFFL)
    val g = blend((fg ushr 8) and 0xFFL, (bg ushr 8) and 0xFFL)
    val b = blend(fg and 0xFFL, bg and 0xFFL)
    return (outAlpha shl 24) or (r shl 16) or (g shl 8) or b
}

/**
 * Adjusts [color] toward whichever of white or black gives the higher maximum contrast
 * against [background] until it reaches [minRatio] (binary search, 28 iterations).
 * Returns an opaque ARGB colour.
 */
fun ensureContrastArgb(color: Long, background: Long, minRatio: Double): Long {
    val opaqueColor = color or ARGB_BLACK
    val opaqueBg = if (((background ushr 24) and 0xFFL) >= 255L) background else compositeOver(background, ARGB_BLACK)
    if (wcagContrastRatio(opaqueColor, opaqueBg) >= minRatio) return opaqueColor
    val maxWhite = wcagContrastRatio(ARGB_WHITE, opaqueBg)
    val maxBlack = wcagContrastRatio(ARGB_BLACK, opaqueBg)
    val targetInk = if (maxWhite >= maxBlack) ARGB_WHITE else ARGB_BLACK
    var lo = 0.0
    var hi = 1.0
    repeat(28) {
        val mid = (lo + hi) / 2.0
        val candidate = mixArgb(opaqueColor, targetInk, mid.toFloat())
        if (wcagContrastRatio(candidate, opaqueBg) >= minRatio) {
            hi = mid
        } else {
            lo = mid
        }
    }
    var outT = hi.toFloat()
    var result = mixArgb(opaqueColor, targetInk, outT) or ARGB_BLACK
    var guard = 0
    while (wcagContrastRatio(result, opaqueBg) < minRatio && outT < 1f && guard < 16) {
        outT = (outT + 0.001f).coerceAtMost(1f)
        result = mixArgb(opaqueColor, targetInk, outT) or ARGB_BLACK
        guard++
    }
    return result
}

/** Legible ink on an accent fill: `#1C1410` vs `#FFF8F0` (ties favour `#1C1410`). */
fun onAccentArgb(accent: Long): Long {
    val darkInk = 0xFF1C1410L
    val lightInk = 0xFFFFF8F0L
    return if (wcagContrastRatio(darkInk, accent) >= wcagContrastRatio(lightInk, accent)) {
        darkInk
    } else {
        lightInk
    }
}

/** True inside the `[startMin, endMin)` minute-of-day window (supports overnight wrap). */
fun isDaylightMinutes(
    minuteOfDay: Int,
    startMin: Int = 360,
    endMin: Int = 1079,
): Boolean {
    val m = Math.floorMod(minuteOfDay, 1440)
    val s = Math.floorMod(startMin, 1440)
    val e = Math.floorMod(endMin, 1440)
    if (s == e) return false
    return if (s < e) m in s until e else m >= s || m < e
}

fun lockAxisHorizontal(dx: Float, dy: Float, touchSlopPx: Float): Boolean =
    abs(dx) > touchSlopPx && abs(dx) > abs(dy)

fun lockAxisAbortedVertical(dx: Float, dy: Float, touchSlopPx: Float): Boolean =
    abs(dy) > touchSlopPx && abs(dy) >= abs(dx)

fun lockSwipeUnlockTriggered(offsetPx: Float, thresholdPx: Float): Boolean =
    thresholdPx > 0f && abs(offsetPx) >= thresholdPx

fun rowSwipeSettleOffset(offsetPx: Float, maxRevealPx: Float, triggerPx: Float): Float =
    if (offsetPx <= -triggerPx) -maxRevealPx else 0f

/**
 * Smooth EQ response curve sampled across 10 band centres at `x = i / 9` using Catmull-Rom
 * interpolation (clamped endpoints). Returns `(x, y)` pairs in `[0, 1]` where `y = 0` is
 * +15 dB (top) and `y = 1` is -15 dB (bottom). Default 8 subdivisions -> 9*8 + 1 = 73 points.
 */
fun eqCurvePoints(gains: List<Float>, subdivisions: Int = 8): List<Pair<Float, Float>> {
    val steps = subdivisions.coerceAtLeast(1)
    val knots = FloatArray(10) { i ->
        val raw = gains.getOrElse(i) { 0f }
        val safe = if (raw.isNaN()) 0f else raw.coerceIn(-15f, 15f)
        (15f - safe) / 30f
    }
    val result = ArrayList<Pair<Float, Float>>(9 * steps + 1)
    for (seg in 0 until 9) {
        val p0 = knots[if (seg - 1 >= 0) seg - 1 else 0]
        val p1 = knots[seg]
        val p2 = knots[seg + 1]
        val p3 = knots[if (seg + 2 <= 9) seg + 2 else 9]
        for (step in 0 until steps) {
            val t = step.toFloat() / steps
            val t2 = t * t
            val t3 = t2 * t
            val y = 0.5f * (
                (2f * p1) +
                    (-p0 + p2) * t +
                    (2f * p0 - 5f * p1 + 4f * p2 - p3) * t2 +
                    (-p0 + 3f * p1 - 3f * p2 + p3) * t3
                )
            val x = (seg.toFloat() + t) / 9f
            result.add(Pair(x.coerceIn(0f, 1f), y.coerceIn(0f, 1f)))
        }
    }
    result.add(Pair(1f, knots[9].coerceIn(0f, 1f)))
    return result
}
