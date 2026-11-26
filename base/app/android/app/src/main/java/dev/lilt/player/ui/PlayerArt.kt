package dev.lilt.player.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.lilt.player.playback.AudioSpectrum
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlin.math.max

/**
 * The cover-derived atmosphere behind the player and lyric sheet. The colour
 * change is slow and the light drift stops when the platform requests reduced
 * motion.
 */
@Composable
fun ImmersiveBackdrop(
    colors: CoverColors,
    modifier: Modifier = Modifier,
    dim: Float = 1f,
    energy: Float = 0f,
) {
    val reduceMotion = LocalReduceMotion.current
    val pulse = if (reduceMotion) 0f else energy.coerceIn(0f, 1f)
    val base by animateColorAsState(
        targetValue = colors.base,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-base",
    )
    val deep by animateColorAsState(
        targetValue = colors.deep,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-deep",
    )
    val tint by animateColorAsState(
        targetValue = colors.tint,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-tint",
    )
    val glow by animateColorAsState(
        targetValue = colors.glow,
        animationSpec = tween(LiltMotion.BackdropMs, easing = LiltMotion.EaseInOut),
        label = "backdrop-glow",
    )
    val drift = if (reduceMotion) {
        0f
    } else {
        rememberInfiniteTransition(label = "backdrop-drift").animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(
                animation = tween(28_000, easing = LinearEasing),
                repeatMode = RepeatMode.Reverse,
            ),
            label = "backdrop-drift-value",
        ).value
    }

    Canvas(modifier.fillMaxSize()) {
        drawRect(
            brush = Brush.verticalGradient(
                colorStops = arrayOf(
                    0f to base,
                    0.44f to deep,
                    1f to Color(0xFF040405),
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
                    tint.copy(alpha = (0.28f + pulse * 0.12f) * dim),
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
                    glow.copy(alpha = (0.22f + pulse * 0.10f) * dim),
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
                colors = listOf(
                    Color.Black.copy(alpha = 0.34f),
                    Color.Transparent,
                    Color.Black.copy(alpha = 0.40f),
                ),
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
    energy: Float = 0f,
) {
    val reduceMotion = LocalReduceMotion.current
    val pulse = if (reduceMotion) 0f else energy.coerceIn(0f, 1f)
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
                    scaleX = scale.value * (0.94f + pulse * 0.06f)
                    scaleY = scale.value * (0.94f + pulse * 0.06f)
                }
                .blur(42.dp)
                .background(
                    colors.tint.copy(alpha = 0.34f + pulse * 0.20f),
                    RoundedCornerShape(42.dp),
                ),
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
    val tint = colors.tint
    val glow = colors.glow
    Canvas(modifier.height(54.dp)) {
        val count = bars.size.coerceAtLeast(1)
        val gap = 4.dp.toPx()
        val barWidth = ((size.width - gap * (count - 1)) / count).coerceAtLeast(1f)
        val anySignal = bars.any { it > 0.02f }
        if (!anySignal) {
            val lineHeight = 1.5.dp.toPx()
            drawRoundRect(
                color = tint.copy(alpha = 0.22f),
                topLeft = Offset(0f, size.height / 2f - lineHeight / 2f),
                size = Size(size.width, lineHeight),
                cornerRadius = CornerRadius(lineHeight, lineHeight),
            )
            return@Canvas
        }
        val minHeight = 2.dp.toPx()
        val maxHeight = size.height - 8.dp.toPx()
        val brush = Brush.verticalGradient(
            colors = listOf(
                tint.copy(alpha = 0.96f),
                glow.copy(alpha = 0.72f),
                tint.copy(alpha = 0.30f),
            ),
            startY = size.height,
            endY = 0f,
        )
        for (index in bars.indices) {
            val level = bars[index].coerceIn(0f, 1f)
            val height = (minHeight + (maxHeight - minHeight) * level).coerceAtMost(maxHeight)
            val x = index * (barWidth + gap)
            drawRoundRect(
                brush = brush,
                topLeft = Offset(x, size.height - height),
                size = Size(barWidth, height),
                cornerRadius = CornerRadius(barWidth / 2f, barWidth / 2f),
            )
            if (level > 0.04f) {
                drawRoundRect(
                    color = tint.copy(alpha = 0.10f * level),
                    topLeft = Offset(x, size.height - height * 0.45f),
                    size = Size(barWidth, height * 0.45f),
                    cornerRadius = CornerRadius(barWidth / 2f, barWidth / 2f),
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
 */
@Composable
fun rememberLowBandEnergy(playing: Boolean, mediaId: Long, enabled: Boolean): Float {
    val currentPlaying by rememberUpdatedState(playing)
    val currentEnabled by rememberUpdatedState(enabled)
    val energy by produceState(0f, mediaId, enabled) {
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
    return if (enabled) energy else 0f
}
