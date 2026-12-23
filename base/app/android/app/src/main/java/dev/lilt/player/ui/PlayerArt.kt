package dev.lilt.player.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import android.os.SystemClock
import dev.lilt.player.library.spectrumStrandCount
import dev.lilt.player.library.spectrumStrandTarget
import dev.lilt.player.playback.AudioSpectrum
import dev.lilt.player.playback.spectrumLowBandEnergy
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlin.math.max

/**
 * Backdrop drift is sampled ten times a second instead of on every display
 * frame: the backdrop is a stack of full-screen gradients, and repainting it at
 * refresh rate (even while paused) was the largest per-frame cost on phones.
 */
private const val BACKDROP_DRIFT_TICK_MS = 100L

/** One full out-and-back cycle of the light drift, matching the old 2×28 s tween. */
private const val BACKDROP_DRIFT_PERIOD_MS = 56_000f

/**
 * The cover-derived atmosphere behind the player and lyric sheet. The colour
 * change is slow and the light drift stops when the platform requests reduced
 * motion.
 *
 * [playing] gates the drift: while paused the drift value stops changing, so no
 * frame is requested and the page can go completely idle.
 *
 * [energy] is a lambda-owned state read in the draw phase only: the analyser
 * updates it twenty times a second and the surface behind the lyrics must not
 * recompose at that rate.
 */
@Composable
fun ImmersiveBackdrop(
    colors: CoverColors,
    playing: Boolean,
    modifier: Modifier = Modifier,
    dim: Float = 1f,
    energy: State<Float> = remember { mutableStateOf(0f) },
) {
    val reduceMotion = LocalReduceMotion.current
    val pack = LocalThemePack.current
    val lightPack = pack == ThemePack.Genshin || pack == ThemePack.Soft
    // Classic remains album-art driven. Named packs own their backdrop so the
    // light packs (Teyvat / Soft) can use dark-on-parchment text without a
    // dark cover tint swallowing it.
    val baseTarget = when (pack) {
        ThemePack.Genshin -> Color(0xFFF7F1E6)
        ThemePack.Soft -> Color(0xFFFBFAF7)
        ThemePack.Zzz -> Color(0xFF171710)
        ThemePack.Neon -> Color(0xFF1B1030)
        ThemePack.Custom -> MaterialTheme.colorScheme.background
        ThemePack.Classic -> colors.base
    }
    val deepTarget = when (pack) {
        ThemePack.Genshin -> Color(0xFFECE2CF)
        ThemePack.Soft -> Color(0xFFF0EFE8)
        ThemePack.Zzz -> Color(0xFF0A0A07)
        ThemePack.Neon -> Color(0xFF05030C)
        ThemePack.Custom -> MaterialTheme.colorScheme.surface
        ThemePack.Classic -> colors.deep
    }
    val tintTarget = when (pack) {
        ThemePack.Genshin -> Color(0xFF3F9F9A)
        ThemePack.Soft -> Color(0xFF7FA88F)
        ThemePack.Zzz -> Color(0xFFF5E04A)
        ThemePack.Neon -> Color(0xFFFF2F87)
        ThemePack.Custom, ThemePack.Classic -> colors.tint
    }
    val glowTarget = when (pack) {
        ThemePack.Genshin -> Color(0xFFC9A24A)
        ThemePack.Soft -> Color(0xFFE8C4A0)
        ThemePack.Zzz -> Color(0xFFFF5A36)
        ThemePack.Neon -> Color(0xFF9B5CFF)
        ThemePack.Custom, ThemePack.Classic -> colors.glow
    }
    val base by animateColorAsState(
        targetValue = baseTarget,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-base",
    )
    val deep by animateColorAsState(
        targetValue = deepTarget,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-deep",
    )
    val tint by animateColorAsState(
        targetValue = tintTarget,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-tint",
    )
    val glow by animateColorAsState(
        targetValue = glowTarget,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-glow",
    )
    val driftState = rememberBackdropDrift(playing = playing, reduceMotion = reduceMotion)

    Canvas(modifier.fillMaxSize()) {
        val pulse = if (reduceMotion) 0f else energy.value.coerceIn(0f, 1f)
        val drift = driftState?.value ?: 0f
        drawRect(
            brush = Brush.verticalGradient(
                colorStops = arrayOf(
                    0f to base,
                    0.44f to deep,
                    1f to if (lightPack) Color(0xFFE7DCC8) else Color(0xFF040405),
                ),
            ),
        )
        val firstCenter = Offset(
            x = size.width * (0.82f + drift * 0.05f),
            y = size.height * (0.12f + drift * 0.035f),
        )
        val firstRadius = size.width.coerceAtLeast(size.height) * (0.62f + pulse * 0.05f)
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(
                    tint.copy(alpha = ((if (lightPack) 0.13f else 0.28f) + pulse * 0.12f) * dim),
                    Color.Transparent,
                ),
                center = firstCenter,
                radius = firstRadius,
            ),
            radius = firstRadius,
            center = firstCenter,
        )
        val secondCenter = Offset(
            x = size.width * (0.08f + drift * 0.08f),
            y = size.height * (0.66f - drift * 0.05f),
        )
        val secondRadius = size.width.coerceAtLeast(size.height) * (0.52f + pulse * 0.04f)
        drawCircle(
            brush = Brush.radialGradient(
                colors = listOf(
                    glow.copy(alpha = ((if (lightPack) 0.11f else 0.22f) + pulse * 0.10f) * dim),
                    Color.Transparent,
                ),
                center = secondCenter,
                radius = secondRadius,
            ),
            radius = secondRadius,
            center = secondCenter,
        )
        drawRect(
            brush = Brush.verticalGradient(
                colors = if (lightPack) {
                    listOf(
                        Color.White.copy(alpha = 0.10f),
                        Color.Transparent,
                        Color.White.copy(alpha = 0.16f),
                    )
                } else {
                    listOf(
                        Color.Black.copy(alpha = 0.34f),
                        Color.Transparent,
                        Color.Black.copy(alpha = 0.40f),
                    )
                },
            ),
        )
    }
}

/** Cover with a slow 1.8 % breathing scale while music is playing. */
@Composable
fun ArtworkStage(
    albumId: Long,
    colors: CoverColors,
    playing: Boolean,
    size: Dp,
    modifier: Modifier = Modifier,
    energy: State<Float> = remember { mutableStateOf(0f) },
) {
    val reduceMotion = LocalReduceMotion.current
    val scale = remember { Animatable(1f) }
    LaunchedEffect(playing, reduceMotion) {
        if (reduceMotion) {
            scale.snapTo(1f)
        } else if (playing) {
            while (isActive) {
                scale.animateTo(1.018f, tween(7_800, easing = LinearEasing))
                scale.animateTo(1f, tween(7_800, easing = LinearEasing))
            }
        } else {
            scale.animateTo(1f, tween(1_050, easing = LiltMotion.EaseOut))
        }
    }
    val shape = RoundedCornerShape(28.dp)
    Box(modifier.size(size), contentAlignment = Alignment.Center) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    val pulse = if (reduceMotion) 0f else energy.value.coerceIn(0f, 1f)
                    scaleX = scale.value * (0.94f + pulse * 0.06f)
                    scaleY = scale.value * (0.94f + pulse * 0.06f)
                }
                // A radial gradient gives the same soft halo as the old 42 dp
                // RenderEffect blur without asking the GPU to allocate a
                // full-size blur layer every time the cover breathes or the
                // player page slides in. The analyser-driven alpha is read in
                // the draw phase, so the halo pulses without recomposition.
                .drawBehind {
                    val pulse = if (reduceMotion) 0f else energy.value.coerceIn(0f, 1f)
                    drawRoundRect(
                        brush = Brush.radialGradient(
                            colors = listOf(
                                colors.tint.copy(alpha = 0.36f + pulse * 0.22f),
                                colors.glow.copy(alpha = 0.14f + pulse * 0.08f),
                                Color.Transparent,
                            ),
                        ),
                        cornerRadius = CornerRadius(42.dp.toPx()),
                    )
                },
        )
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    scaleX = scale.value
                    scaleY = scale.value
                }
                .shadow(
                    elevation = 28.dp,
                    shape = shape,
                    ambientColor = colors.glow.copy(alpha = 0.50f),
                    spotColor = colors.tint.copy(alpha = 0.75f),
                )
                .clip(shape)
                .border(1.dp, Color.White.copy(alpha = 0.14f), shape),
        ) {
            AlbumArt(
                albumId = albumId,
                modifier = Modifier.fillMaxSize(),
                corner = 28.dp,
            )
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(
                        Brush.verticalGradient(
                            listOf(
                                Color.White.copy(alpha = 0.075f),
                                Color.Transparent,
                                Color.Black.copy(alpha = 0.18f),
                            ),
                        ),
                    ),
            )
        }
    }
}

/**
 * Shared 20 Hz spectrum sampler for one player surface.
 *
 * Only runs while [playing] and [enabled] are true. Pausing decays the low-band
 * energy to zero and then stops the coroutine, so a stationary player page asks
 * for no frames and allocates nothing. Read [bars] and [lowEnergy] in a draw or
 * graphics-layer phase, never inside composition.
 */
@Stable
class SpectrumState(
    val bars: State<FloatArray>,
    val peaks: State<FloatArray>,
    val lowEnergy: State<Float>,
)

@Composable
fun rememberSpectrumState(
    playing: Boolean,
    mediaId: Long,
    enabled: Boolean,
    emitBars: Boolean = true,
): SpectrumState {
    val barsState = remember(mediaId) { mutableStateOf(FloatArray(AudioSpectrum.BANDS)) }
    val peaksState = remember(mediaId) { mutableStateOf(FloatArray(AudioSpectrum.BANDS)) }
    val energyState = remember(mediaId) { mutableFloatStateOf(0f) }
    val smoothBars = remember(mediaId) { FloatArray(AudioSpectrum.BANDS) }
    val smoothPeaks = remember(mediaId) { FloatArray(AudioSpectrum.BANDS) }
    val smoothEnergy = remember(mediaId) { floatArrayOf(0f) }
    LaunchedEffect(playing, mediaId, enabled) {
        if (!enabled) {
            barsState.value = FloatArray(AudioSpectrum.BANDS)
            peaksState.value = FloatArray(AudioSpectrum.BANDS)
            energyState.floatValue = 0f
            smoothEnergy[0] = 0f
            smoothBars.fill(0f)
            smoothPeaks.fill(0f)
            return@LaunchedEffect
        }
        if (!playing) {
            var decay = energyState.floatValue
            if (decay > 0.001f) {
                var steps = 0
                while (isActive && decay > 0.001f && steps < 12) {
                    decay *= 0.6f
                    if (decay < 0.001f) decay = 0f
                    energyState.floatValue = decay
                    smoothEnergy[0] = decay
                    steps++
                    delay(40)
                }
                energyState.floatValue = 0f
                smoothEnergy[0] = 0f
            }
            return@LaunchedEffect
        }
        while (isActive) {
            val raw = AudioSpectrum.current()
            if (emitBars) {
                for (index in smoothBars.indices) {
                    val target = raw.getOrElse(index) { 0f }.coerceIn(0f, 1f)
                    val previous = smoothBars[index]
                    smoothBars[index] = if (target > previous) {
                        previous * 0.3f + target * 0.7f
                    } else {
                        previous * 0.5f + target * 0.5f
                    }
                    val level = smoothBars[index]
                    smoothPeaks[index] = maxOf(level, smoothPeaks[index] - 0.035f)
                }
                barsState.value = smoothBars.copyOf()
                peaksState.value = smoothPeaks.copyOf()
            }
            val target = spectrumLowBandEnergy(raw).coerceIn(0f, 1f)
            val previous = smoothEnergy[0]
            val next = if (target > previous) target else max(target, previous * 0.86f)
            smoothEnergy[0] = next
            if (next != energyState.floatValue) energyState.floatValue = next
            delay(50)
        }
    }
    return remember(barsState, peaksState, energyState) {
        SpectrumState(barsState, peaksState, energyState)
    }
}

/**
 * Fine, centre-mirrored filaments sampled from the 64-band FFT snapshot.
 * Static per-strand gain texture separates neighbouring strands without fake
 * per-frame noise. Both levels and peak sparks are read only in the draw phase.
 */
@Composable
fun SpectrumVisualizer(
    bars: State<FloatArray>,
    peaks: State<FloatArray>,
    colors: CoverColors,
    modifier: Modifier = Modifier,
) {
    val pack = LocalThemePack.current
    val scheme = MaterialTheme.colorScheme
    val reduceMotion = LocalReduceMotion.current
    val density = LocalDensity.current
    val spectrum = remember(pack, colors, scheme) {
        val raw = when (pack) {
            ThemePack.Genshin -> listOf(Color(0xFF2C7C78), Color(0xFF63BDB7), Color(0xFFC9A24A))
            ThemePack.Zzz -> listOf(Color(0xFFC9B72E), Color(0xFFF5E04A), Color(0xFFFFF27A))
            ThemePack.Neon -> listOf(Color(0xFF3EE8FF), Color(0xFF9B5CFF), Color(0xFFFF2F87))
            ThemePack.Soft -> listOf(Color(0xFFA9C6B2), Color(0xFF7FA88F), Color(0xFF4F7A63))
            ThemePack.Custom -> listOf(
                scheme.primary,
                scheme.secondary,
                scheme.primary,
            )
            ThemePack.Classic -> listOf(
                colors.tint,
                colors.glow,
                colors.tint,
            )
        }
        raw.map { it.copy(alpha = 1f) }
    }
    val axisColors = remember(spectrum) {
        listOf(
            spectrum[0].copy(alpha = 0.04f),
            spectrum[1].copy(alpha = 0.30f),
            spectrum[2].copy(alpha = 0.30f),
            spectrum[2].copy(alpha = 0.04f),
        )
    }
    val hard = pack == ThemePack.Zzz
    val lightPack = pack == ThemePack.Genshin || pack == ThemePack.Soft
    val pitchPx = with(density) { 4.2.dp.toPx() }
    val strandWidthPx = with(density) { 1.3.dp.toPx() }
    val glowWidthPx = with(density) { 3.4.dp.toPx() }
    val halfMarginPx = with(density) { 3.dp.toPx() }
    val minHalfPx = with(density) { 0.9.dp.toPx() }
    val dotRadiusPx = with(density) { 0.75.dp.toPx() }
    val dotOffsetPx = with(density) { 1.3.dp.toPx() }
    val tickWidthPx = with(density) { 1.dp.toPx() }
    val tickHalfPx = with(density) { 1.dp.toPx() }
    val tickStepPx = with(density) { 7.dp.toPx() }
    val cap = if (hard) StrokeCap.Butt else StrokeCap.Round
    val levelBuffer = remember { FloatArray(80) }

    Canvas(modifier.height(40.dp)) {
        val values = bars.value
        if (values.isEmpty() || size.width <= 1f) return@Canvas
        val count = spectrumStrandCount(size.width, pitchPx, 32, 80)
        val midY = size.height * 0.5f
        val halfMax = (size.height * 0.5f - halfMarginPx).coerceAtLeast(minHalfPx * 2f)
        val axisBrush = Brush.horizontalGradient(
            colors = axisColors,
            startX = 0f,
            endX = size.width,
        )
        drawLine(
            brush = axisBrush,
            start = Offset(0f, midY),
            end = Offset(size.width, midY),
            strokeWidth = tickWidthPx,
        )

        val anySignal = values.any { it > 0.015f }
        if (!anySignal) {
            var x = tickStepPx * 0.5f
            while (x < size.width) {
                drawLine(
                    color = spectrum[1].copy(alpha = 0.20f),
                    start = Offset(x, midY - tickHalfPx),
                    end = Offset(x, midY + tickHalfPx),
                    strokeWidth = tickWidthPx,
                    cap = cap,
                )
                x += tickStepPx
            }
            return@Canvas
        }

        val peakValues = peaks.value
        // Pass 1: soft halo behind every filament.
        for (index in 0 until count) {
            val position = if (count > 1) {
                index.toFloat() * (values.size - 1) / (count - 1)
            } else {
                0f
            }
            val level = spectrumStrandTarget(values, position, index)
            levelBuffer[index] = level
            val x = if (count > 1) index.toFloat() * size.width / (count - 1) else size.width * 0.5f
            val halfH = (minHalfPx + halfMax * level).coerceAtMost(halfMax)
            val glowColor = spectrumColorAt(spectrum, count, index).copy(
                alpha = if (pack == ThemePack.Soft) 0.045f else 0.11f,
            )
            drawLine(
                color = glowColor,
                start = Offset(x, midY - halfH),
                end = Offset(x, midY + halfH),
                strokeWidth = glowWidthPx,
                cap = cap,
            )
        }

        // Pass 2: crisp hairline cores and small peak sparks.
        for (index in 0 until count) {
            val level = levelBuffer[index]
            val x = if (count > 1) index.toFloat() * size.width / (count - 1) else size.width * 0.5f
            val halfH = (minHalfPx + halfMax * level).coerceAtMost(halfMax)
            val baseColor = spectrumColorAt(spectrum, count, index)
            drawLine(
                color = baseColor.copy(alpha = (0.64f + 0.32f * level).coerceIn(0f, 0.97f)),
                start = Offset(x, midY - halfH),
                end = Offset(x, midY + halfH),
                strokeWidth = strandWidthPx,
                cap = cap,
            )
            if (!reduceMotion && index < peakValues.size) {
                val peak = peakValues[index].coerceIn(0f, 1f)
                if (peak > level + 0.025f && peak > 0.08f) {
                    val peakHalf = (minHalfPx + halfMax * peak).coerceAtMost(halfMax)
                    val dotColor = lerp(baseColor, Color.White, if (lightPack) 0f else 0.22f)
                        .copy(alpha = (0.45f + 0.45f * peak).coerceIn(0f, 1f))
                    val topY = (midY - peakHalf - dotOffsetPx).coerceAtLeast(dotRadiusPx)
                    val bottomY = (midY + peakHalf + dotOffsetPx).coerceAtMost(size.height - dotRadiusPx)
                    drawCircle(dotColor, dotRadiusPx, Offset(x, topY))
                    drawCircle(dotColor, dotRadiusPx, Offset(x, bottomY))
                }
            }
        }
    }
}

private fun spectrumColorAt(colors: List<Color>, count: Int, index: Int): Color {
    val t = if (count > 1) index.toFloat() / (count - 1) else 0f
    return if (t < 0.5f) {
        lerp(colors[0], colors[1], t * 2f)
    } else {
        lerp(colors[1], colors[2], (t - 0.5f) * 2f)
    }
}

/**
 * Slow out-and-back drift for the backdrop light sources.
 *
 * The value is produced away from the frame clock on purpose: the drift moves a
 * couple of pixels per second, so ten samples per second look continuous while
 * costing a fraction of a full-screen repaint at display refresh rate. While
 * [playing] is false the value is left untouched, so nothing invalidates and the
 * page can idle.
 */
@Composable
private fun rememberBackdropDrift(playing: Boolean, reduceMotion: Boolean): State<Float>? {
    if (reduceMotion) return null
    val currentPlaying = rememberUpdatedState(playing)
    return produceState(0f) {
        var phase = 0f
        var lastTick = 0L
        while (isActive) {
            val now = SystemClock.elapsedRealtime()
            if (currentPlaying.value && lastTick != 0L) {
                phase = (phase + (now - lastTick) / BACKDROP_DRIFT_PERIOD_MS) % 1f
                val triangle = if (phase < 0.5f) phase * 2f else (1f - phase) * 2f
                if (triangle != value) value = triangle
            }
            lastTick = now
            delay(BACKDROP_DRIFT_TICK_MS)
        }
    }
}
