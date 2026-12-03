package dev.lilt.player.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.asImageBitmap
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
    val scheme = MaterialTheme.colorScheme
    val wallpaper = LocalCustomWallpaper.current
    val bitmap = remember(wallpaper) {
        wallpaper?.let { BitmapFactory.decodeFile(it) }
    }
    val brush = when (pack) {
        ThemePack.Genshin -> Brush.verticalGradient(
            listOf(Color(0xFFF2ECE0), Color(0xFFFAF6EE)),
        )
        ThemePack.Zzz -> Brush.verticalGradient(
            listOf(Color(0xFF14140F), Color(0xFF0F0F0B)),
        )
        ThemePack.Neon -> Brush.linearGradient(
            listOf(Color(0xFF2A1533), Color(0xFF14101F), Color(0xFF1E1930)),
        )
        ThemePack.Soft -> Brush.verticalGradient(
            listOf(Color(0xFFF7F6F2), Color(0xFFF1F0EA)),
        )
        // Custom always keeps its dark glass base. The wallpaper image is drawn
        // on top of this layer when one is set, so clearing the image (or
        // picking the pack before choosing one) can no longer pair the dark
        // Custom scheme with the light Soft paper gradient.
        ThemePack.Custom -> Brush.verticalGradient(
            listOf(scheme.background, scheme.background),
        )
        ThemePack.Classic -> Brush.verticalGradient(
            listOf(scheme.background, scheme.background),
        )
    }
    Box(modifier = modifier.fillMaxSize().background(brush)) {
        if (pack == ThemePack.Custom && bitmap != null) {
            Image(
                bitmap = bitmap.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
            Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.32f)))
        }
        if (pack == ThemePack.Zzz) {
            Canvas(Modifier.fillMaxWidth().height(6.dp)) {
                val step = 18.dp.toPx()
                val color = Color(0xFFF5E04A)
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
