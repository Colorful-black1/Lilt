package dev.lilt.player.playback

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

const val SPECTRUM_FFT_SIZE: Int = 1_024
const val SPECTRUM_BANDS: Int = 64
const val SPECTRUM_LOW_BAND_COUNT: Int = 7
private const val MIN_SPECTRUM_FREQ = 60f
private const val MAX_SPECTRUM_FREQ = 12_000f

fun spectrumBandFrequency(
    index: Int,
    count: Int = SPECTRUM_BANDS,
    maxFrequency: Float = MAX_SPECTRUM_FREQ,
): Float {
    val safeCount = count.coerceAtLeast(2)
    val safeIndex = index.coerceIn(0, safeCount - 1)
    val maxFreq = maxFrequency.coerceAtLeast(MIN_SPECTRUM_FREQ * 1.2f)
    val t = safeIndex.toFloat() / (safeCount - 1)
    return MIN_SPECTRUM_FREQ * (maxFreq / MIN_SPECTRUM_FREQ).pow(t)
}

/** Low-bass average (~60–100 Hz) used by ambient cover/background motion. */
fun spectrumLowBandEnergy(
    values: FloatArray,
    lowCount: Int = SPECTRUM_LOW_BAND_COUNT,
): Float {
    val count = lowCount.coerceIn(0, values.size)
    if (count == 0) return 0f
    var sum = 0f
    for (i in 0 until count) sum += values[i]
    return sum / count
}

/**
 * Pure Hann-windowed radix-2 FFT followed by 64 logarithmic frequency samples.
 *
 * All tables and work buffers are allocated once in [init], and [pushSample]
 * writes into a caller-supplied array so a block never allocates on the audio
 * thread. The class touches no Android APIs and is unit-testable on the JVM.
 */
class SpectrumFftAnalyzer(
    sampleRate: Int,
    private val bandCount: Int = SPECTRUM_BANDS,
) {
    private val rate = sampleRate.coerceAtLeast(1).toFloat()
    private val block = FloatArray(SPECTRUM_FFT_SIZE)
    private val re = FloatArray(SPECTRUM_FFT_SIZE)
    private val im = FloatArray(SPECTRUM_FFT_SIZE)
    private val window = FloatArray(SPECTRUM_FFT_SIZE)
    private val bitReverse = IntArray(SPECTRUM_FFT_SIZE)
    private val cosTable = FloatArray(SPECTRUM_FFT_SIZE / 2)
    private val sinTable = FloatArray(SPECTRUM_FFT_SIZE / 2)
    private val bandStart = IntArray(bandCount)
    private val bandEnd = IntArray(bandCount)
    private val smoothed = FloatArray(bandCount)
    private var frameCount = 0
    private var energy = 0.0

    init {
        require(bandCount >= 2) { "Spectrum needs at least two bands" }
        val bits = Integer.numberOfTrailingZeros(SPECTRUM_FFT_SIZE)
        for (i in 0 until SPECTRUM_FFT_SIZE) {
            bitReverse[i] = Integer.reverse(i) ushr (32 - bits)
            window[i] = (0.5 - 0.5 * cos(2.0 * PI * i / SPECTRUM_FFT_SIZE)).toFloat()
        }
        for (i in 0 until SPECTRUM_FFT_SIZE / 2) {
            val angle = 2.0 * PI * i / SPECTRUM_FFT_SIZE
            cosTable[i] = cos(angle).toFloat()
            sinTable[i] = (-sin(angle)).toFloat()
        }
        val maxFreq = minOf(MAX_SPECTRUM_FREQ, rate * 0.45f).coerceAtLeast(MIN_SPECTRUM_FREQ * 1.2f)
        val maxBin = (maxFreq * SPECTRUM_FFT_SIZE / rate).toInt().coerceIn(4, SPECTRUM_FFT_SIZE / 2 - 1)
        // Each band owns the FFT bins inside its geometric midpoints and takes
        // their peak magnitude. Low bands may share a bin (bin spacing is
        // ~43 Hz), keeping labels true; high bands never skip narrow peaks.
        for (i in 0 until bandCount) {
            val center = spectrumBandFrequency(i, bandCount, maxFreq)
            val lowerFreq = if (i == 0) {
                center * 0.85f
            } else {
                sqrt(spectrumBandFrequency(i - 1, bandCount, maxFreq) * center)
            }
            val upperFreq = if (i + 1 == bandCount) {
                center * 1.15f
            } else {
                sqrt(center * spectrumBandFrequency(i + 1, bandCount, maxFreq))
            }
            val start = (lowerFreq * SPECTRUM_FFT_SIZE / rate).toInt().coerceIn(1, maxBin)
            val ceilEnd = kotlin.math.ceil(upperFreq * SPECTRUM_FFT_SIZE / rate).toInt()
            bandStart[i] = start
            bandEnd[i] = maxOf(start + 1, ceilEnd).coerceAtMost(maxBin + 1).coerceAtLeast(start + 1)
        }
    }

    fun reset(clearSmoothed: Boolean = false) {
        block.fill(0f)
        frameCount = 0
        energy = 0.0
        if (clearSmoothed) smoothed.fill(0f)
    }

    /**
     * Adds one mono sample. Returns `-1f` until a full block is ready; once a
     * block completes, writes band levels into [out] and returns the block's
     * overall RMS level.
     */
    fun pushSample(sample: Float, out: FloatArray): Float {
        if (!sample.isFinite()) return -1f
        block[frameCount] = sample
        energy += (sample * sample).toDouble()
        frameCount++
        if (frameCount < SPECTRUM_FFT_SIZE) return -1f
        publish(out)
        frameCount = 0
        val rms = (sqrt(energy / SPECTRUM_FFT_SIZE).toFloat()).coerceIn(0f, 1f)
        energy = 0.0
        block.fill(0f)
        return rms
    }

    private fun transform() {
        for (i in 0 until SPECTRUM_FFT_SIZE) {
            re[i] = block[i] * window[i]
            im[i] = 0f
        }
        for (i in 0 until SPECTRUM_FFT_SIZE) {
            val j = bitReverse[i]
            if (j > i) {
                val tr = re[i]
                re[i] = re[j]
                re[j] = tr
                val ti = im[i]
                im[i] = im[j]
                im[j] = ti
            }
        }
        var size = 2
        while (size <= SPECTRUM_FFT_SIZE) {
            val half = size / 2
            val stride = SPECTRUM_FFT_SIZE / size
            var base = 0
            while (base < SPECTRUM_FFT_SIZE) {
                for (offset in 0 until half) {
                    val tw = offset * stride
                    val wr = cosTable[tw]
                    val wi = sinTable[tw]
                    val a = base + offset
                    val b = a + half
                    val tr = re[b] * wr - im[b] * wi
                    val ti = re[b] * wi + im[b] * wr
                    re[b] = re[a] - tr
                    im[b] = im[a] - ti
                    re[a] += tr
                    im[a] += ti
                }
                base += size
            }
            size = size shl 1
        }
    }

    private fun publish(out: FloatArray) {
        transform()
        val scale = 4f / SPECTRUM_FFT_SIZE
        for (band in 0 until bandCount) {
            var peakPower = 0f
            for (bin in bandStart[band] until bandEnd[band]) {
                val power = re[bin] * re[bin] + im[bin] * im[bin]
                if (power > peakPower) peakPower = power
            }
            val amplitude = sqrt(peakPower) * scale
            val db = 20f * log10(amplitude + 1e-6f)
            val normalized = ((db + 58f) / 58f).coerceIn(0f, 1f).pow(1.35f)
            val tilt = 1f + band.toFloat() / (bandCount - 1) * 0.35f
            val target = (normalized * tilt).coerceIn(0f, 1f)
            val current = smoothed[band]
            smoothed[band] = if (target > current) {
                current * 0.15f + target * 0.85f
            } else {
                current * 0.62f + target * 0.38f
            }
            out[band] = smoothed[band].coerceIn(0f, 1f)
        }
    }
}
