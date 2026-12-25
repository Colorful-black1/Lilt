package dev.lilt.player.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp

/**
 * Root background for a theme pack. Screens with an opaque Scaffold still paint
 * their own scheme colour; Home uses a transparent container so this layer shows
 * through. Decorative marks stay clipped to the top edge.
 */
@Composable
fun LiltThemeBackground(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val pack = LocalThemePack.current
    val r1 = LocalR1Colors.current
    val wallpaper = LocalWallpaperTheme.current
    val brush = when (pack) {
        ThemePack.Genshin -> Brush.verticalGradient(listOf(r1.bg, r1.bgAlt))
        ThemePack.Zzz -> Brush.verticalGradient(listOf(r1.bg, r1.bgAlt))
        ThemePack.Neon -> Brush.linearGradient(listOf(r1.bg, r1.bgAlt, r1.surfaceLow))
        ThemePack.Soft -> Brush.verticalGradient(listOf(r1.bg, r1.bgAlt))
        // Custom always keeps its dark glass base. The wallpaper image is drawn
        // on top of this layer when one is set, so clearing the image (or
        // picking the pack before choosing one) can no longer pair the dark
        // Custom scheme with the light Soft paper gradient.
        ThemePack.Custom -> Brush.verticalGradient(listOf(r1.bg, r1.bg))
        ThemePack.Classic -> Brush.verticalGradient(listOf(r1.bg, r1.bg))
    }
    Box(modifier = modifier.fillMaxSize().background(brush)) {
        if (pack == ThemePack.Custom && wallpaper != null) {
            Image(
                bitmap = wallpaper.image,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
            Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.32f)))
        }
        if (pack == ThemePack.Zzz) {
            Canvas(Modifier.fillMaxWidth().height(6.dp)) {
                val step = 18.dp.toPx()
                val color = r1.accent
                var x = -step
                while (x < size.width + step) {
                    val path = Path().apply {
                        moveTo(x, 0f)
                        lineTo(x + 8.dp.toPx(), 0f)
                        lineTo(x + 14.dp.toPx(), size.height)
                        lineTo(x + 6.dp.toPx(), size.height)
                        close()
                    }
                    drawPath(path, color)
                    x += step
                }
            }
        }
        content()
    }
}
