package dev.lilt.player.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.sp
import dev.lilt.player.library.isDaylightMinutes
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.util.Calendar

val LocalLanguage = staticCompositionLocalOf { "en" }

/** Decoded once off the main thread and shared by the theme and background. */
data class WallpaperTheme(
    val image: ImageBitmap,
    val colorScheme: ColorScheme,
)

val LocalWallpaperTheme = staticCompositionLocalOf<WallpaperTheme?> { null }

@Composable
fun t(en: String, zh: String): String =
    if (LocalLanguage.current == "zh") zh else en

data class AccentChoice(val id: String, val name: String, val color: Color)

val accents = listOf(
    AccentChoice("ember", "Ember", Color(0xFFEAA574)),
    AccentChoice("sage", "Sage", Color(0xFF8ECDB4)),
    AccentChoice("cobalt", "Cobalt", Color(0xFF86ABEE)),
    AccentChoice("rose", "Rose", Color(0xFFE795A3)),
    AccentChoice("gold", "Gold", Color(0xFFDEBB6E)),
    AccentChoice("violet", "Violet", Color(0xFFB4A4F4)),
)

fun accentColor(id: String): Color = accents.firstOrNull { it.id == id }?.color ?: accents[0].color

/** Actual pre-R1 scheme for a pack, used by theme-pack previews in Settings. */
fun previewColorScheme(pack: ThemePack, mode: String, accentId: String): ColorScheme {
    val accent = accentColor(accentId)
    val isDark = pack.fixedDark ?: (mode != "light")
    val chosen = if (isDark) {
        if (mode == "black") "black" else "dark"
    } else {
        "light"
    }
    return packColorScheme(pack, accent) ?: scheme(chosen, accent)
}

/**
 * The one colour the favourite heart uses when a song is liked. It is
 * deliberately outside the accent system: a heart reads as "liked" by its red
 * fill, the same way the emoji does, so the state is legible whatever accent
 * or theme the user picked.
 */
val FavoriteRed = Color(0xFFE8323C)

private fun scheme(theme: String, accent: Color) = when (theme) {
    "light" -> lightColorScheme(
        primary = accent,
        onPrimary = Color(0xFF1C1410),
        secondary = accent,
        background = Color(0xFFF6F2EA),
        onBackground = Color(0xFF1E1A16),
        surface = Color(0xFFFBF8F2),
        onSurface = Color(0xFF1E1A16),
        surfaceVariant = Color(0xFFEFE9DE),
        onSurfaceVariant = Color(0xFF6F665C),
        outline = Color(0xFFDCD3C4),
        surfaceContainerHighest = Color(0xFFEFE9DE),
    )
    "dark" -> darkColorScheme(
        primary = accent,
        onPrimary = Color(0xFF1C1410),
        secondary = accent,
        background = Color(0xFF0B0A09),
        onBackground = Color(0xFFF8F3EA),
        surface = Color(0xFF131110),
        onSurface = Color(0xFFF8F3EA),
        surfaceVariant = Color(0xFF1B1816),
        onSurfaceVariant = Color(0xFFA39A8E),
        outline = Color(0xFF35302C),
        surfaceContainerHighest = Color(0xFF1B1816),
    )
    else -> darkColorScheme(
        primary = accent,
        onPrimary = Color(0xFF1C1410),
        secondary = accent,
        background = Color(0xFF030303),
        onBackground = Color(0xFFF8F3EA),
        surface = Color(0xFF0A0908),
        onSurface = Color(0xFFF8F3EA),
        surfaceVariant = Color(0xFF141110),
        onSurfaceVariant = Color(0xFF9B9286),
        outline = Color(0xFF302A26),
        surfaceContainerHighest = Color(0xFF141110),
    )
}

private val typography = Typography(
    displaySmall = TextStyle(fontSize = 34.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.5).sp),
    headlineMedium = TextStyle(fontSize = 26.sp, fontWeight = FontWeight.SemiBold),
    titleLarge = TextStyle(fontSize = 19.sp, fontWeight = FontWeight.SemiBold),
    titleMedium = TextStyle(fontSize = 15.sp, fontWeight = FontWeight.Medium),
    bodyLarge = TextStyle(fontSize = 15.sp, lineHeight = 21.sp),
    bodyMedium = TextStyle(fontSize = 13.sp, lineHeight = 18.sp),
    labelMedium = TextStyle(fontSize = 11.sp, fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
)

@Composable
fun LiltTheme(
    theme: String,
    accentId: String,
    language: String,
    themePack: String = "classic",
    customWallpaper: String? = null,
    content: @Composable () -> Unit,
) {
    val pack = themePackById(themePack)
    val minuteOfDay = Calendar.getInstance().let {
        it.get(Calendar.HOUR_OF_DAY) * 60 + it.get(Calendar.MINUTE)
    }
    val chosen = when (theme) {
        "system" -> if (isSystemInDarkTheme()) "dark" else "light"
        "day_night" -> if (isDaylightMinutes(minuteOfDay)) "light" else "dark"
        else -> theme
    }
    val dark = when (pack.fixedDark) {
        true -> true
        false -> false
        null -> chosen != "light"
    }
    val accent = accentColor(accentId)
    val wallpaperTheme by produceState<WallpaperTheme?>(initialValue = null, customWallpaper) {
        val path = customWallpaper
        if (path.isNullOrBlank()) {
            value = null
            return@produceState
        }
        value = withContext(Dispatchers.IO) {
            val bitmap = runCatching { BitmapFactory.decodeFile(path) }.getOrNull()
                ?: return@withContext null
            WallpaperTheme(
                image = bitmap.asImageBitmap(),
                colorScheme = customColorScheme(bitmap),
            )
        }
    }
    val colorScheme = remember(pack, chosen, accent, wallpaperTheme) {
        if (pack == ThemePack.Custom) {
            wallpaperTheme?.colorScheme ?: customColorScheme(null)
        } else {
            packColorScheme(pack, accent) ?: scheme(chosen, accent)
        }
    }
    val baseDensity = LocalDensity.current
    val scaledDensity = remember(baseDensity, pack) {
        Density(
            density = baseDensity.density * packDensityScale(pack),
            fontScale = baseDensity.fontScale,
        )
    }
    CompositionLocalProvider(
        LocalLanguage provides language,
        LocalThemePack provides pack,
        LocalCustomWallpaper provides customWallpaper,
        LocalWallpaperTheme provides wallpaperTheme,
        LocalReduceMotion provides rememberReduceMotion(),
    ) {
        CompositionLocalProvider(LocalDensity provides scaledDensity) {
            MaterialTheme(
                colorScheme = colorScheme,
                typography = typography,
                content = content,
            )
        }
    }
}
