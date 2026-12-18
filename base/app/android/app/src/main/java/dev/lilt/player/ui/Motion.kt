package dev.lilt.player.ui

import android.provider.Settings
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import kotlinx.coroutines.flow.collectLatest

/**
 * One motion vocabulary for both the phone and the desktop build.
 *
 * The values mirror the task's ranges, but are deliberately short for actions
 * that happen often. Continuous motion is reserved for the player surface and
 * is switched off when the system asks for reduced motion.
 */
object LiltMotion {
    const val PressMs = 90
    const val FastMs = 160
    const val StandardMs = 220
    const val EmphasizedMs = 320
    const val ScreenMs = 340
    const val BackdropMs = 700

    val EaseOut = CubicBezierEasing(0.23f, 1f, 0.32f, 1f)
    val EaseInOut = CubicBezierEasing(0.77f, 0f, 0.175f, 1f)
    val Standard = FastOutSlowInEasing

    fun <T> standardSpring(): FiniteAnimationSpec<T> = spring(
        dampingRatio = 0.88f,
        stiffness = Spring.StiffnessMediumLow,
    )
}

/**
 * True when the Android animator scale is zero. Compose already slows its
 * animations down for this setting, but continuous loops need an explicit
 * opt-out as well.
 */
val LocalReduceMotion = compositionLocalOf { false }

@Composable
fun rememberReduceMotion(): Boolean {
    val context = LocalContext.current
    return remember(context) {
        Settings.Global.getFloat(
            context.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        ) == 0f
    }
}

/** A small press response for custom-drawn controls. */
@Composable
fun Modifier.pressScale(
    interactionSource: InteractionSource,
    pressedScale: Float = 0.95f,
    enabled: Boolean = true,
): Modifier {
    val scale = remember { Animatable(1f) }
    val targetScale by rememberUpdatedState(pressedScale)
    val isEnabled by rememberUpdatedState(enabled)
    LaunchedEffect(interactionSource) {
        interactionSource.interactions.collectLatest { interaction ->
            val pressed = when (interaction) {
                is PressInteraction.Press -> true
                is PressInteraction.Release, is PressInteraction.Cancel -> false
                else -> null
            }
            if (pressed != null) {
                scale.animateTo(
                    targetValue = if (pressed && isEnabled) targetScale else 1f,
                    animationSpec = tween(LiltMotion.PressMs, easing = LiltMotion.EaseOut),
                )
            }
        }
    }
    // Reading Animatable.value inside the layer lambda invalidates only the
    // layer transform; the row never recomposes while the press animates.
    return graphicsLayer {
        scaleX = scale.value
        scaleY = scale.value
    }
}

/**
 * The one tap surface used across the app: the Material ripple, the shared press
 * scale and — for state changes — a haptic tick, driven by a single interaction
 * source so a custom-drawn button answers a press exactly like `IconButton`.
 *
 * Replaces the old `clickableNoRipple` helper, which despite its name was a
 * plain `clickable` and therefore had a ripple but no press movement.
 */
@Composable
fun Modifier.liltClickable(
    pressedScale: Float = 0.96f,
    enabled: Boolean = true,
    haptic: HapticFeedbackType? = null,
    onClick: () -> Unit,
): Modifier {
    val interaction = remember { MutableInteractionSource() }
    if (haptic != null) {
        val haptics = LocalHapticFeedback.current
        LaunchedEffect(interaction) {
            interaction.interactions.collect { event ->
                if (event is PressInteraction.Press) {
                    haptics.performHapticFeedback(haptic)
                }
            }
        }
    }
    return this
        .pressScale(interaction, pressedScale = pressedScale, enabled = enabled)
        .clickable(
            interactionSource = interaction,
            indication = LocalIndication.current,
            enabled = enabled,
            onClick = onClick,
        )
}

/** Haptic for a control that changes a persistent state (heart, mode, toggle). */
val ToggleHaptic: HapticFeedbackType = HapticFeedbackType.ToggleOn
