package dev.lilt.player.playback

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.BaseAudioProcessor
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * Bridge between the decoder tap and the player UI.
 *
 * The audio processor writes a new immutable 64-band snapshot at roughly 40 Hz.
 * The UI only copies that array, so drawing the spectrum can never block playback.
 */
object AudioSpectrum {
    const val BANDS: Int = SPECTRUM_BANDS

    private val frequencies: FloatArray = FloatArray(BANDS) { spectrumBandFrequency(it, BANDS) }

    @Volatile
    private var bars: FloatArray = FloatArray(BANDS)

    @Volatile
    private var level: Float = 0f

    @Volatile
    private var lastUpdateMs: Long = 0L

    /** Mirrors the settings switch so a hidden visualizer costs no transform work. */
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
     * The latest 64-band snapshot. The array reference is replaced atomically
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
 * unchanged while running a Hann-windowed FFT on the left channel.
 */
class SpectrumAudioProcessor : BaseAudioProcessor() {
    private var channels = 2
    private var analyzer: SpectrumFftAnalyzer? = null
    private val levels = FloatArray(AudioSpectrum.BANDS)

    override fun onConfigure(inputAudioFormat: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
        if (inputAudioFormat.encoding != C.ENCODING_PCM_16BIT &&
            inputAudioFormat.encoding != C.ENCODING_PCM_FLOAT
        ) {
            throw AudioProcessor.UnhandledAudioFormatException(inputAudioFormat)
        }
        channels = inputAudioFormat.channelCount.coerceAtLeast(1)
        analyzer = SpectrumFftAnalyzer(inputAudioFormat.sampleRate.coerceAtLeast(1))
        return inputAudioFormat
    }

    override fun queueInput(inputBuffer: ByteBuffer) {
        val output = replaceOutputBuffer(inputBuffer.remaining())
        val active = analyzer
        if (AudioSpectrum.enabled && active != null) {
            analyze(inputBuffer.duplicate().order(ByteOrder.LITTLE_ENDIAN), active)
        }
        // The sink may hand back the same object from replaceOutputBuffer().
        // A duplicate keeps java.nio from rejecting the copy as self-put.
        output.put(inputBuffer.duplicate())
        output.flip()
        inputBuffer.position(inputBuffer.limit())
    }

    override fun onFlush() {
        analyzer?.reset(clearSmoothed = false)
    }

    override fun onReset() {
        analyzer?.reset(clearSmoothed = true)
    }

    private fun analyze(buffer: ByteBuffer, active: SpectrumFftAnalyzer) {
        when (inputAudioFormat.encoding) {
            C.ENCODING_PCM_FLOAT -> {
                val samples = buffer.asFloatBuffer()
                while (samples.remaining() >= channels) {
                    val left = samples.get()
                    repeat(channels - 1) { samples.get() }
                    push(left, active)
                }
            }
            else -> {
                val samples = buffer.asShortBuffer()
                while (samples.remaining() >= channels) {
                    val left = samples.get() / 32_768f
                    repeat(channels - 1) { samples.get() }
                    push(left, active)
                }
            }
        }
    }

    private fun push(sample: Float, active: SpectrumFftAnalyzer) {
        val level = active.pushSample(sample, levels)
        if (level >= 0f) {
            AudioSpectrum.update(levels, level * 2.4f)
        }
    }
}
