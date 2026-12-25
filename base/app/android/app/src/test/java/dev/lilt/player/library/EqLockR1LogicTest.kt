package dev.lilt.player.library

import org.junit.Assert.assertEquals
import org.junit.Test

class EqLockR1LogicTest {
    @Test
    fun faderEndpointsAndCentreMapToExpectedGains() {
        val height = 110f
        val pad = 10f
        assertEquals(15f, faderYToGain(pad, height, pad), 1e-4f)
        assertEquals(15f, faderYToGain(0f, height, pad), 1e-4f)
        assertEquals(15f, faderYToGain(-80f, height, pad), 1e-4f)
        assertEquals(-15f, faderYToGain(height - pad, height, pad), 1e-4f)
        assertEquals(-15f, faderYToGain(height, height, pad), 1e-4f)
        assertEquals(-15f, faderYToGain(height + 80f, height, pad), 1e-4f)
        assertEquals(0f, faderYToGain(height / 2f, height, pad), 1e-4f)
    }

    @Test
    fun gainToFaderYEndpointsMatchTrackBounds() {
        val height = 110f
        val pad = 10f
        assertEquals(pad, gainToFaderY(15f, height, pad), 1e-4f)
        assertEquals(height - pad, gainToFaderY(-15f, height, pad), 1e-4f)
        assertEquals(height / 2f, gainToFaderY(0f, height, pad), 1e-4f)
        assertEquals(pad, gainToFaderY(99f, height, pad), 1e-4f)
        assertEquals(height - pad, gainToFaderY(-99f, height, pad), 1e-4f)
    }

    @Test
    fun faderCoordinateRoundTripIsStableAcrossRange() {
        val height = 110f
        val pad = 10f
        val samples = listOf(-15f, -12.5f, -6.25f, -1f, 0f, 1f, 6.25f, 12.5f, 15f)
        for (gain in samples) {
            val y = gainToFaderY(gain, height, pad)
            assertEquals(gain, faderYToGain(y, height, pad), 1e-3f)
            assertEquals(y, gainToFaderY(faderYToGain(y, height, pad), height, pad), 1e-3f)
        }
        // Out-of-range gains clamp to their track endpoint before mapping back.
        assertEquals(15f, faderYToGain(gainToFaderY(40f, height, pad), height, pad), 1e-3f)
        assertEquals(-15f, faderYToGain(gainToFaderY(-40f, height, pad), height, pad), 1e-3f)
    }

    @Test
    fun degenerateTrackHeightDoesNotDivideByZero() {
        val pad = 10f
        // Exactly 1px track (exercises the coerceAtLeast(1f) guard).
        val thinHeight = 21f
        assertEquals(15f, faderYToGain(pad, thinHeight, pad), 1e-4f)
        assertEquals(-15f, faderYToGain(thinHeight - pad, thinHeight, pad), 1e-4f)
        // Zero-length track (top == bottom coordinate): finite value, never NaN.
        val zeroTrack = 20f
        val top = faderYToGain(zeroTrack / 2f, zeroTrack, pad)
        val roundTrip = gainToFaderY(faderYToGain(0f, zeroTrack, pad), zeroTrack, pad)
        assertEquals(true, top.isFinite())
        assertEquals(true, roundTrip.isFinite())
    }

    @Test
    fun faderGainLabelsAreCompactAndLocaleStable() {
        assertEquals("0", formatFaderGainDb(0f))
        assertEquals("0", formatFaderGainDb(0.2f))
        assertEquals("+6", formatFaderGainDb(6f))
        assertEquals("-6", formatFaderGainDb(-6.1f))
        assertEquals("+15", formatFaderGainDb(15f))
        assertEquals("-15", formatFaderGainDb(-15f))
        assertEquals("0", formatFaderGainDb(Float.NaN))
    }
}
