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
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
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
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import android.os.SystemClock
import dev.lilt.player.playback.AudioSpectrum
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
 * 16 bars straight from the decoder tap. A paused player keeps the last
 * snapshot, so the display freezes instead of inventing motion.
 */
@Composable
fun SpectrumVisualizer(
    playing: Boolean,
    mediaId: Long,
    colors: CoverColors,
    modifier: Modifier = Modifier,
) {
    val currentPlaying by rememberUpdatedState(playing)
    val bars by produceState(initialValue = FloatArray(AudioSpectrum.BANDS), mediaId) {
        val smooth = FloatArray(AudioSpectrum.BANDS)
        while (isActive) {
            if (currentPlaying) {
                val raw = AudioSpectrum.snapshot()
                for (index in smooth.indices) {
                    smooth[index] = max(raw[index], smooth[index] * 0.82f)
                }
                value = smooth.copyOf()
            }
            delay(50)
        }
    }
    val pack = LocalThemePack.current
    val scheme = MaterialTheme.colorScheme
    val spectrum = when (pack) {
        ThemePack.Genshin -> listOf(Color(0xFF2C7C78), Color(0xFF63BDB7), Color(0xFFC9A24A))
        ThemePack.Zzz -> listOf(Color(0xFFC9B72E), Color(0xFFF5E04A), Color(0xFFFFF27A))
        ThemePack.Neon -> listOf(Color(0xFF3EE8FF), Color(0xFF9B5CFF), Color(0xFFFF2F87))
        ThemePack.Soft -> listOf(Color(0xFFA9C6B2), Color(0xFF7FA88F), Color(0xFF4F7A63))
        ThemePack.Custom -> listOf(
            scheme.primary.copy(alpha = 0.72f),
            scheme.secondary,
            scheme.primary,
        )
        ThemePack.Classic -> listOf(
            colors.tint.copy(alpha = 0.96f),
            colors.glow.copy(alpha = 0.72f),
            colors.tint.copy(alpha = 0.30f),
        )
    }
    val hard = pack == ThemePack.Zzz
    Canvas(modifier.height(54.dp)) {
        val count = bars.size.coerceAtLeast(1)
        val gap = 4.dp.toPx()
        val barWidth = ((size.width - gap * (count - 1)) / count).coerceAtLeast(1f)
        val anySignal = bars.any { it > 0.02f }
        if (!anySignal) {
            val lineHeight = 1.5.dp.toPx()
            drawRoundRect(
                color = spectrum[2].copy(alpha = 0.22f),
                topLeft = Offset(0f, size.height / 2f - lineHeight / 2f),
                size = Size(size.width, lineHeight),
                cornerRadius = CornerRadius(lineHeight, lineHeight),
            )
            return@Canvas
        }
        val minHeight = 2.dp.toPx()
        val maxHeight = size.height - 8.dp.toPx()
        val brush = Brush.verticalGradient(
            colors = spectrum,
            startY = size.height,
            endY = 0f,
        )
        for (index in bars.indices) {
            val level = bars[index].coerceIn(0f, 1f)
            val height = (minHeight + (maxHeight - minHeight) * level).coerceAtMost(maxHeight)
            val x = index * (barWidth + gap)
            if (!hard) {
                drawRoundRect(
                    color = spectrum[2].copy(alpha = 0.14f),
                    topLeft = Offset(x - 1.5.dp.toPx(), size.height - height - 1.dp.toPx()),
                    size = Size(barWidth + 3.dp.toPx(), height + 2.dp.toPx()),
                    cornerRadius = CornerRadius((barWidth + 3.dp.toPx()) / 2f),
                )
            }
            val corner = if (hard) CornerRadius(0f, 0f) else CornerRadius(barWidth / 2f, barWidth / 2f)
            drawRoundRect(
                brush = brush,
                topLeft = Offset(x, size.height - height),
                size = Size(barWidth, height),
                cornerRadius = corner,
            )
            if (level > 0.06f) {
                drawRoundRect(
                    color = spectrum[2].copy(alpha = 0.85f),
                    topLeft = Offset(x, size.height - height - 1.dp.toPx()),
                    size = Size(barWidth, 1.5.dp.toPx()),
                    cornerRadius = CornerRadius(0.75.dp.toPx()),
                )
            }
        }
    }
}

/**
 * Smoothed energy of the first three bands. Bass hits lift the cover halo and
 * the backdrop, while silence decays instead of freezing. The visualizer
 * setting switches the sampler off entirely, so no analyser work runs when the
 * user has turned the feature off.
 *
 * The result is a [State] on purpose: it changes twenty times a second and must
 * only be read from a draw phase, never from composition.
 */
@Composable
fun rememberLowBandEnergy(playing: Boolean, mediaId: Long, enabled: Boolean): State<Float> {
    val currentPlaying by rememberUpdatedState(playing)
    val currentEnabled by rememberUpdatedState(enabled)
    val energy = produceState(0f, mediaId, enabled) {
        if (!currentEnabled) {
            value = 0f
            return@produceState
        }
        var smooth = 0f
        while (isActive) {
            val raw = AudioSpectrum.snapshot()
            val low = (raw[0] + raw[1] + raw[2]) / 3f
            val target = if (currentPlaying) low.coerceIn(0f, 1f) else 0f
            smooth = if (target > smooth) target else max(target, smooth * 0.86f)
            value = smooth
            delay(50)
        }
    }
    return energy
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
