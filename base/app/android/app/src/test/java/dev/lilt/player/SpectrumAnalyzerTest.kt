package dev.lilt.player

import dev.lilt.player.library.spectrumStrandCount
import dev.lilt.player.library.spectrumStrandGain
import dev.lilt.player.library.spectrumStrandLevel
import dev.lilt.player.library.spectrumStrandTarget
import dev.lilt.player.playback.SPECTRUM_BANDS
import dev.lilt.player.playback.SPECTRUM_FFT_SIZE
import dev.lilt.player.playback.SpectrumFftAnalyzer
import dev.lilt.player.playback.spectrumBandFrequency
import dev.lilt.player.playback.spectrumLowBandEnergy
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.sin

class SpectrumAnalyzerTest {
    @Test
    fun pureTonePeaksNearItsFrequency() {
        val rate = 44_100
        val analyzer = SpectrumFftAnalyzer(rate)
        val out = FloatArray(SPECTRUM_BANDS)
        val freqHz = 1_050.0
        var published = false
        for (i in 0 until SPECTRUM_FFT_SIZE * 3) {
            val phase = 2.0 * PI * freqHz * i / rate
            val level = analyzer.pushSample(sin(phase).toFloat() * 0.5f, out)
            if (level >= 0f) published = true
        }
        assertTrue(published)
        assertTrue(out.all { it.isFinite() && it in 0f..1f })
        val peak = out.indices.maxByOrNull { out[it] } ?: -1
        val expectedCenter = spectrumBandFrequency(peak)
        assertTrue(
            "expected peak near 1050 Hz, got $expectedCenter Hz at $peak ($out)",
            abs(expectedCenter - freqHz).toFloat() < 95f,
        )
        assertTrue(out[peak] > 0.3f)
    }

    @Test
    fun highFrequencyAndSilenceSeparateCleanly() {
        val rate = 48_000
        val analyzer = SpectrumFftAnalyzer(rate)
        val out = FloatArray(SPECTRUM_BANDS)
        for (i in 0 until SPECTRUM_FFT_SIZE * 3) {
            analyzer.pushSample(sin(2.0 * PI * 6_000.0 * i / rate).toFloat() * 0.4f, out)
        }
        val peak = out.indices.maxByOrNull { out[it] } ?: -1
        assertTrue(
            "expected peak near 6000 Hz, got $peak at ${spectrumBandFrequency(peak)} Hz",
            abs(spectrumBandFrequency(peak) - 6_000f) < 650f,
        )

        val quiet = SpectrumFftAnalyzer(rate)
        assertEquals(-1f, quiet.pushSample(Float.NaN, out))
        for (i in 0 until SPECTRUM_FFT_SIZE * 2) {
            quiet.pushSample(0f, out)
        }
        assertTrue(out.all { it == 0f })
    }

    @Test
    fun lowBandEnergyAndStrandGeometryStayBounded() {
        val values = FloatArray(SPECTRUM_BANDS)
        values[SPECTRUM_BANDS - 1] = 1f
        assertEquals(0f, spectrumLowBandEnergy(values), 0.0f)
        values[1] = 0.7f
        assertEquals(
            0.7f / dev.lilt.player.playback.SPECTRUM_LOW_BAND_COUNT,
            spectrumLowBandEnergy(values),
            1e-6f,
        )

        val silent = FloatArray(SPECTRUM_BANDS)
        for (i in 0 until 72) {
            assertEquals(0f, spectrumStrandTarget(silent, i.toFloat(), i), 0f)
        }

        val uneven = FloatArray(SPECTRUM_BANDS) { if (it % 5 == 0) 0.9f else 0.25f }
        val targets = (0 until 72).map { index ->
            spectrumStrandTarget(uneven, index * (SPECTRUM_BANDS - 1).toFloat() / 71f, index)
        }
        assertTrue(targets.all { it.isFinite() && it in 0f..1f })
        assertTrue(targets.zipWithNext().any { (a, b) -> abs(a - b) > 0.02f })
        assertEquals(0f, spectrumStrandLevel(silent, Float.NaN), 0f)

        val gains = (0 until 72).map(::spectrumStrandGain)
        assertTrue(gains.all { it in 0.78f..1.0f })
        assertTrue(gains.zipWithNext().any { (a, b) -> abs(a - b) > 0.01f })

        assertEquals(80, spectrumStrandCount(10_000f, 10f, 32, 80))
        assertEquals(32, spectrumStrandCount(1f, 10f, 32, 80))
        val phoneCount = spectrumStrandCount(860f, 12.6f, 32, 80)
        assertTrue(phoneCount in 60..72)
    }
}
