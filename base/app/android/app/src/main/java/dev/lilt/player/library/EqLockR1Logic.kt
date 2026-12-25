package dev.lilt.player.library

import java.util.Locale
import kotlin.math.roundToInt

/**
 * Pure JVM-testable mapping for the R1 vertical EQ band faders. Top of the
 * track (`yPx = padPx`) is [maxGain], bottom (`yPx = heightPx - padPx`) is
 * [minGain]; values outside the track clamp to the nearest end. No Android or
 * Compose imports so local JVM unit tests run without a device.
 */
fun faderYToGain(
    yPx: Float,
    heightPx: Float,
    padPx: Float,
    minGain: Float = -15f,
    maxGain: Float = 15f,
): Float {
    val track = (heightPx - 2f * padPx).coerceAtLeast(1f)
    val fraction = if (yPx.isNaN()) 1f else ((yPx - padPx) / track).coerceIn(0f, 1f)
    val span = (maxGain - minGain).coerceAtLeast(0f)
    return (maxGain - fraction * span).coerceIn(minGain, maxGain)
}

/** Inverse of [faderYToGain]: maps a band gain (dB) to a vertical y coordinate (px). */
fun gainToFaderY(
    gain: Float,
    heightPx: Float,
    padPx: Float,
    minGain: Float = -15f,
    maxGain: Float = 15f,
): Float {
    val track = (heightPx - 2f * padPx).coerceAtLeast(1f)
    val span = (maxGain - minGain).takeIf { it > 0f } ?: 1f
    val safeGain = if (gain.isNaN()) minGain else gain.coerceIn(minGain, maxGain)
    val fraction = ((safeGain - minGain) / span).coerceIn(0f, 1f)
    return padPx + (1f - fraction) * track
}

/** Compact fader value label (`0` at centre, `+6` / `-6` otherwise), locale-stable. */
fun formatFaderGainDb(gain: Float): String {
    if (gain.isNaN()) return "0"
    val rounded = gain.roundToInt()
    return if (rounded == 0) "0" else String.format(Locale.US, "%+d", rounded)
}
