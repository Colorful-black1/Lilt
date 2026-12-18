package dev.lilt.player.playback

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.BaseAudioProcessor
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sqrt

/**
 * Bridge between the decoder tap and the player UI.
 *
 * The audio processor writes a new immutable snapshot at roughly 40 Hz. The
 * UI only copies that array, so drawing the spectrum can never block playback.
 */
object AudioSpectrum {
    const val BANDS = 16
    private val frequencies = floatArrayOf(
        60f, 90f, 130f, 190f, 270f, 390f, 560f, 780f,
        1_050f, 1_400f, 1_900f, 2_600f, 3_600f, 5_000f, 7_200f, 10_000f,
    )

    @Volatile
    private var bars: FloatArray = FloatArray(BANDS)

    @Volatile
    private var level: Float = 0f

    @Volatile
    private var lastUpdateMs: Long = 0L

    /** Mirrors the settings switch so a hidden visualizer costs no filter work. */
    @Volatile
    var enabled: Boolean = true
        private set

    fun setEnabled(value: Boolean) {
        enabled = value
        if (!value) reset()
    }

    fun update(next: FloatArray, nextLevel: Float) {
        bars = next.copyOf()
        level = nextLevel.coerceIn(0f, 1f)
        lastUpdateMs = android.os.SystemClock.elapsedRealtime()
    }

    /**
     * The latest 16-band snapshot. The array reference is replaced atomically
     * by the audio processor and must be treated as read-only by the UI.
     */
    fun current(): FloatArray = bars

    /** Copy-returning compatibility wrapper; prefer [current] to avoid churn. */
    fun snapshot(): FloatArray = bars

    fun currentLevel(): Float = level

    fun lastUpdateAgeMs(): Long =
        android.os.SystemClock.elapsedRealtime() - lastUpdateMs

    fun reset() {
        bars = FloatArray(BANDS)
        level = 0f
        lastUpdateMs = 0L
    }

    fun frequencies(): FloatArray = frequencies.copyOf()
}

/**
 * A transparent audio sink processor. It copies every PCM frame through
 * unchanged while running a tiny Goertzel filter bank on the left channel.
 */
class SpectrumAudioProcessor : BaseAudioProcessor() {
    private val coefficient = FloatArray(AudioSpectrum.BANDS)
    private val s1 = FloatArray(AudioSpectrum.BANDS)
    private val s2 = FloatArray(AudioSpectrum.BANDS)
    private val smoothed = FloatArray(AudioSpectrum.BANDS)
    private var channels = 2
    private var sampleRate = 44_100
    private var frameCount = 0
    private var energy = 0.0

    override fun onConfigure(inputAudioFormat: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
        if (inputAudioFormat.encoding != C.ENCODING_PCM_16BIT &&
            inputAudioFormat.encoding != C.ENCODING_PCM_FLOAT
        ) {
            throw AudioProcessor.UnhandledAudioFormatException(inputAudioFormat)
        }
        channels = inputAudioFormat.channelCount.coerceAtLeast(1)
        sampleRate = inputAudioFormat.sampleRate.coerceAtLeast(1)
        val frequencies = AudioSpectrum.frequencies()
        for (index in coefficient.indices) {
            coefficient[index] =
                2f * cos(2.0 * Math.PI * frequencies[index] / sampleRate).toFloat()
        }
        clearBlock()
        return inputAudioFormat
    }

    override fun queueInput(inputBuffer: ByteBuffer) {
        val output = replaceOutputBuffer(inputBuffer.remaining())
        if (AudioSpectrum.enabled) {
            analyze(inputBuffer.duplicate().order(ByteOrder.LITTLE_ENDIAN))
        }
        // The sink may hand back the same object from replaceOutputBuffer().
        // A duplicate keeps java.nio from rejecting the copy as self-put.
        output.put(inputBuffer.duplicate())
        output.flip()
        inputBuffer.position(inputBuffer.limit())
    }

    override fun onFlush() {
        clearBlock()
    }

    override fun onReset() {
        clearBlock()
        smoothed.fill(0f)
    }

    private fun analyze(buffer: ByteBuffer) {
        when (inputAudioFormat.encoding) {
            C.ENCODING_PCM_FLOAT -> {
                val samples = buffer.asFloatBuffer()
                while (samples.remaining() >= channels) {
                    val left = samples.get()
                    repeat(channels - 1) { samples.get() }
                    pushSample(left)
                }
            }
            else -> {
                val samples = buffer.asShortBuffer()
                while (samples.remaining() >= channels) {
                    val left = samples.get() / 32_768f
                    repeat(channels - 1) { samples.get() }
                    pushSample(left)
                }
            }
        }
    }

    private fun pushSample(sample: Float) {
        energy += sample * sample
        var band = 0
        while (band < coefficient.size) {
            val value = sample + coefficient[band] * s1[band] - s2[band]
            s2[band] = s1[band]
            s1[band] = value
            band++
        }
        frameCount++
        if (frameCount >= BLOCK_FRAMES) publishBlock()
    }

    private fun publishBlock() {
        val count = frameCount.coerceAtLeast(1)
        val rms = sqrt(energy / count).toFloat()
        for (band in smoothed.indices) {
            val power = (s1[band] * s1[band] + s2[band] * s2[band] -
                coefficient[band] * s1[band] * s2[band]).coerceAtLeast(0f)
            val magnitude = sqrt(power) / count
            val db = 20f * log10(magnitude + 1e-6f)
            val normalized = ((db + 58f) / 58f).coerceIn(0f, 1f).pow(1.35f)
            val tilt = 1f + band.toFloat() / AudioSpectrum.BANDS * 0.18f
            val target = (normalized * tilt).coerceIn(0f, 1f)
            smoothed[band] = max(target, smoothed[band] * 0.70f)
        }
        AudioSpectrum.update(smoothed, rms * 2.4f)
        frameCount = 0
        energy = 0.0
    }

    private fun clearBlock() {
        s1.fill(0f)
        s2.fill(0f)
        frameCount = 0
        energy = 0.0
    }

    private companion object {
        const val BLOCK_FRAMES = 1_024
    }
}
