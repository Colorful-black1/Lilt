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
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.lilt.player.library.R1PaletteSpec
import dev.lilt.player.library.computeR1Palette
import dev.lilt.player.library.compositeOver
import dev.lilt.player.library.ensureContrastArgb
import dev.lilt.player.library.isDaylightMinutes
import dev.lilt.player.library.normalizeR1Accent
import dev.lilt.player.library.onAccentArgb
import dev.lilt.player.library.r1AccentHex
import java.util.Calendar
import kotlin.math.roundToInt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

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

/** The six unified R1 accents (dark swatch variant for settings circles). */
val accents = listOf(
    AccentChoice("ember", "Ember", Color(r1AccentHex("ember", true))),
    AccentChoice("sage", "Sage", Color(r1AccentHex("sage", true))),
    AccentChoice("cobalt", "Cobalt", Color(r1AccentHex("cobalt", true))),
    AccentChoice("rose", "Rose", Color(r1AccentHex("rose", true))),
    AccentChoice("gold", "Gold", Color(r1AccentHex("gold", true))),
    AccentChoice("violet", "Violet", Color(r1AccentHex("violet", true))),
)

fun accentColor(id: String): Color = Color(r1AccentHex(normalizeR1Accent(id), dark = true))

@Composable
fun r1AccentColor(id: String): Color = Color(r1AccentHex(id, LocalR1Colors.current.dark))

@Composable
fun currentR1AccentColor(): Color = LocalR1Colors.current.accent

/**
 * The one colour the favourite heart uses when a song is liked. It is
 * deliberately outside the accent system: a heart reads as "liked" by its red
 * fill, the same way the emoji does, so the state is legible whatever accent
 * or theme the user picked.
 */
val FavoriteRed = Color(0xFFE8323C)

/** Converts a Compose [Color] into a 32-bit ARGB [Long] via channel floats (never touches packed ULong bits). */
fun colorToArgbLong(c: Color): Long {
    val a = (c.alpha * 255f).roundToInt().coerceIn(0, 255).toLong()
    val r = (c.red * 255f).roundToInt().coerceIn(0, 255).toLong()
    val g = (c.green * 255f).roundToInt().coerceIn(0, 255).toLong()
    val b = (c.blue * 255f).roundToInt().coerceIn(0, 255).toLong()
    return (a shl 24) or (r shl 16) or (g shl 8) or b
}

/** Compose mirror of [R1PaletteSpec] for R1 screens and the shared R1 component kit. */
data class R1Colors(
    val dark: Boolean,
    val pack: String,
    val mode: String,
    val accent: Color,
    val accentHi: Color,
    val accentLo: Color,
    val onAccent: Color,
    val secondary: Color,
    val bg: Color,
    val bgAlt: Color,
    val sidebar: Color,
    val surface: Color,
    val surfaceHi: Color,
    val surfaceLow: Color,
    val surfaceHighest: Color,
    val border: Color,
    val borderStrong: Color,
    val text: Color,
    val muted: Color,
    val faint: Color,
    val accentSoft: Color,
    val accentDim: Color,
    val primaryContainer: Color,
    val onPrimaryContainer: Color,
    val good: Color,
    val warn: Color,
    val danger: Color,
    val radiusCover: Dp,
    val radiusCard: Dp,
    val radiusPanel: Dp,
    val radiusS: Dp,
    val radiusM: Dp,
    val radiusL: Dp,
    val contentPad: Dp,
    val itemGap: Dp = 10.dp,
)

fun R1PaletteSpec.toCompose(): R1Colors = R1Colors(
    dark = dark,
    pack = pack,
    mode = mode,
    accent = Color(accent),
    accentHi = Color(accentHi),
    accentLo = Color(accentLo),
    onAccent = Color(onAccent),
    secondary = Color(secondary),
    bg = Color(bg),
    bgAlt = Color(bgAlt),
    sidebar = Color(sidebar),
    surface = Color(surface),
    surfaceHi = Color(surfaceHi),
    surfaceLow = Color(surfaceLow),
    surfaceHighest = Color(surfaceHighest),
    border = Color(border),
    borderStrong = Color(borderStrong),
    text = Color(text),
    muted = Color(muted),
    faint = Color(faint),
    accentSoft = Color(accentSoft),
    accentDim = Color(accentDim),
    primaryContainer = Color(primaryContainer),
    onPrimaryContainer = Color(onPrimaryContainer),
    good = Color(good),
    warn = Color(warn),
    danger = Color(danger),
    radiusCover = radiusCover.dp,
    radiusCard = radiusCard.dp,
    radiusPanel = radiusPanel.dp,
    radiusS = radiusS.dp,
    radiusM = radiusM.dp,
    radiusL = radiusL.dp,
    contentPad = contentPad.dp,
    itemGap = itemGap.dp,
)

val LocalR1Colors = staticCompositionLocalOf<R1Colors> { computeR1Palette().toCompose() }

/**
 * Maps an R1 palette onto Material 3 so un-migrated screens pick up R1 surfaces too.
 * Container backgrounds are solid opaque blends over `surface` so tonal elevation does not stack alpha.
 */
fun r1MaterialScheme(spec: R1PaletteSpec): ColorScheme {
    val base = if (spec.dark) darkColorScheme() else lightColorScheme()
    val primaryContainerSolid = compositeOver(spec.primaryContainer, spec.surface)
    val accentSoftSolid = compositeOver(spec.accentSoft, spec.surface)
    return base.copy(
        primary = Color(spec.accent),
        onPrimary = Color(spec.onAccent),
        primaryContainer = Color(primaryContainerSolid),
        onPrimaryContainer = Color(spec.onPrimaryContainer),
        inversePrimary = Color(spec.accentHi),
        secondary = Color(spec.secondary),
        onSecondary = Color(onAccentArgb(spec.secondary)),
        secondaryContainer = Color(accentSoftSolid),
        onSecondaryContainer = Color(ensureContrastArgb(spec.accent, accentSoftSolid, 4.5)),
        background = Color(spec.bg),
        onBackground = Color(spec.text),
        surface = Color(spec.surface),
        onSurface = Color(spec.text),
        surfaceVariant = Color(spec.surfaceHi),
        onSurfaceVariant = Color(spec.muted),
        surfaceTint = Color.Transparent,
        surfaceContainerLowest = Color(spec.bgAlt),
        surfaceContainerLow = Color(spec.surfaceLow),
        surfaceContainer = Color(spec.surface),
        surfaceContainerHigh = Color(spec.surfaceHi),
        surfaceContainerHighest = Color(spec.surfaceHighest),
        surfaceBright = Color(spec.surfaceHighest),
        surfaceDim = Color(spec.bgAlt),
        inverseSurface = Color(spec.text),
        inverseOnSurface = Color(spec.bg),
        outline = Color(spec.border),
        outlineVariant = Color(spec.border),
        error = Color(spec.danger),
        onError = Color(onAccentArgb(spec.danger)),
    )
}

private fun currentMinuteOfDay(): Int {
    val cal = Calendar.getInstance()
    return cal.get(Calendar.HOUR_OF_DAY) * 60 + cal.get(Calendar.MINUTE)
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
    val systemDark = isSystemInDarkTheme()
    val minuteOfDay = currentMinuteOfDay()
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
    val wallpaperAccent = remember(wallpaperTheme) {
        wallpaperTheme?.colorScheme?.primary?.let(::colorToArgbLong)?.let { it or 0xFF000000L }
    }
    val spec = remember(pack.id, theme, accentId, systemDark, minuteOfDay, wallpaperAccent) {
        computeR1Palette(
            pack = pack.id,
            mode = theme,
            accentId = accentId,
            systemDark = systemDark,
            daylight = isDaylightMinutes(minuteOfDay),
            wallpaperAccent = wallpaperAccent,
        )
    }
    val colorScheme = remember(spec) { r1MaterialScheme(spec) }
    CompositionLocalProvider(
        LocalLanguage provides language,
        LocalThemePack provides pack,
        LocalCustomWallpaper provides customWallpaper,
        LocalWallpaperTheme provides wallpaperTheme,
        LocalReduceMotion provides rememberReduceMotion(),
        LocalR1Colors provides spec.toCompose(),
    ) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = typography,
            content = content,
        )
    }
}
