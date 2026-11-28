package dev.lilt.player.ui

import android.graphics.Bitmap
import android.graphics.Color as AndroidColor
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

/**
 * Named visual skins. Classic keeps the existing light/dark/black selector.
 *
 * Genshin (提瓦特 / Teyvat) and Zzz (新艾利都 / New Eridu) are independent
 * visual interpretations inspired by HoYoverse's Genshin Impact and Zenless
 * Zone Zero. They use no original game assets. See NOTICE.md at the repo root.
 */
enum class ThemePack(
    val id: String,
    val zh: String,
    val en: String,
    val fixedDark: Boolean?,
) {
    Classic("classic", "Lilt 原味", "Classic", null),
    Genshin("genshin", "提瓦特", "Teyvat", false),
    Zzz("zzz", "新艾利都", "New Eridu", true),
    Neon("neon", "霓虹 · NEON", "Neon", true),
    Soft("soft", "简约 · 轻松", "Soft", false),
    Custom("custom", "自定义 · 我的壁纸", "My Wallpaper", true),
}

fun themePackById(id: String): ThemePack =
    ThemePack.values().firstOrNull { it.id == id } ?: ThemePack.Classic

val LocalThemePack = staticCompositionLocalOf { ThemePack.Classic }
val LocalCustomWallpaper = staticCompositionLocalOf<String?> { null }

/** dp scale per pack; sp/fontScale is untouched so text stays readable. */
fun packDensityScale(pack: ThemePack): Float = when (pack) {
    ThemePack.Classic -> 1.0f
    ThemePack.Genshin -> 1.01f
    ThemePack.Zzz -> 0.93f
    ThemePack.Neon -> 0.98f
    ThemePack.Soft -> 1.04f
    ThemePack.Custom -> 1.0f
}

/**
 * Pack-specific Material 3 schemes. Classic returns null so the existing
 * light/dark/black scheme keeps its exact current behaviour.
 */
fun packColorScheme(pack: ThemePack, accent: Color): ColorScheme? = when (pack) {
    ThemePack.Classic -> null
    ThemePack.Custom -> customColorScheme(null)
    ThemePack.Genshin -> lightColorScheme(
        primary = Color(0xFF286E6A),
        onPrimary = Color(0xFFFFFDF7),
        primaryContainer = Color(0xFFD9E8E4),
        onPrimaryContainer = Color(0xFF143B38),
        secondary = Color(0xFFC9A24A),
        onSecondary = Color(0xFF241C0D),
        background = Color(0xFFF2ECE0),
        onBackground = Color(0xFF4A3F33),
        surface = Color(0xFFFAF6EE),
        onSurface = Color(0xFF4A3F33),
        surfaceVariant = Color(0xFFF3ECDD),
        onSurfaceVariant = Color(0xFF665B4C),
        outline = Color(0xFFDED3BD),
        outlineVariant = Color(0xFFC9B99A),
        error = Color(0xFFA84A44),
    )
    ThemePack.Zzz -> darkColorScheme(
        primary = Color(0xFFF5E04A),
        onPrimary = Color(0xFF14140F),
        primaryContainer = Color(0xFF3A3520),
        onPrimaryContainer = Color(0xFFFFF27A),
        secondary = Color(0xFFFF5A36),
        onSecondary = Color(0xFF14140F),
        background = Color(0xFF14140F),
        onBackground = Color(0xFFF4F2E6),
        surface = Color(0xFF1E1E18),
        onSurface = Color(0xFFF4F2E6),
        surfaceVariant = Color(0xFF26261E),
        onSurfaceVariant = Color(0xFFA9A58F),
        outline = Color(0xFF3A3A30),
        outlineVariant = Color(0xFF55554A),
        error = Color(0xFFFF5A36),
    )
    ThemePack.Neon -> darkColorScheme(
        primary = Color(0xFFF45BB6),
        onPrimary = Color(0xFF1A0F18),
        primaryContainer = Color(0xFF4A1C3E),
        onPrimaryContainer = Color(0xFFFF8ED0),
        secondary = Color(0xFF45D6E8),
        onSecondary = Color(0xFF06171A),
        background = Color(0xFF14101F),
        onBackground = Color(0xFFF0EEF8),
        surface = Color(0xFF1E1930),
        onSurface = Color(0xFFF0EEF8),
        surfaceVariant = Color(0xFF272040),
        onSurfaceVariant = Color(0xFF9A93B5),
        outline = Color(0xFF3B3550),
        outlineVariant = Color(0xFF5A4F78),
        error = Color(0xFFFB7185),
    )
    ThemePack.Soft -> lightColorScheme(
        primary = Color(0xFF4F7A63),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFDDEBE2),
        onPrimaryContainer = Color(0xFF1E3327),
        secondary = Color(0xFFE8C4A0),
        onSecondary = Color(0xFF3A2A18),
        background = Color(0xFFF7F6F2),
        onBackground = Color(0xFF3C4149),
        surface = Color(0xFFFDFCFA),
        onSurface = Color(0xFF3C4149),
        surfaceVariant = Color(0xFFF2F0E9),
        onSurfaceVariant = Color(0xFF6B717B),
        outline = Color(0xFFE6E3DC),
        outlineVariant = Color(0xFFD5D0C5),
        error = Color(0xFFB25454),
    )
}

/** Dark glass shell for the custom wallpaper; accent comes from the image. */
fun customColorScheme(bitmap: Bitmap?): ColorScheme {
    val accent = bitmap?.let(::dominantAccent) ?: Color(0xFFE8C4A0)
    val onAccent = if (luminance(accent) > 0.55f) Color(0xFF1A1612) else Color(0xFFFFFDF8)
    return darkColorScheme(
        primary = accent,
        onPrimary = onAccent,
        primaryContainer = accent.copy(alpha = 0.28f),
        onPrimaryContainer = Color(0xFFFFFDF8),
        secondary = Color(0xFF7FD6C3),
        onSecondary = Color(0xFF08201C),
        background = Color(0xFF14101F),
        onBackground = Color(0xFFF0EEF8),
        surface = Color(0xE61E1930),
        onSurface = Color(0xFFF0EEF8),
        surfaceVariant = Color(0xCC272040),
        onSurfaceVariant = Color(0xFFB9B2CE),
        outline = Color(0xCC5A4F78),
        outlineVariant = Color(0x995A4F78),
        error = Color(0xFFFB7185),
    )
}

private fun luminance(color: Color): Float =
    0.2126f * color.red + 0.7152f * color.green + 0.0722f * color.blue

private fun dominantAccent(bitmap: Bitmap): Color {
    val scaled = Bitmap.createScaledBitmap(bitmap, 56, 56, true)
    val buckets = HashMap<Int, IntArray>()
    for (y in 0 until scaled.height) {
        for (x in 0 until scaled.width) {
            val pixel = scaled.getPixel(x, y)
            if (AndroidColor.alpha(pixel) < 160) continue
            val r = AndroidColor.red(pixel)
            val g = AndroidColor.green(pixel)
            val b = AndroidColor.blue(pixel)
            val max = maxOf(r, g, b)
            val min = minOf(r, g, b)
            if (max < 24 || min > 240 || max - min < 10) continue
            val key = ((r shr 4) shl 8) or ((g shr 4) shl 4) or (b shr 4)
            val bucket = buckets.getOrPut(key) { IntArray(4) }
            bucket[0]++
            bucket[1] += r
            bucket[2] += g
            bucket[3] += b
        }
    }
    var bestScore = 0f
    var best = AndroidColor.rgb(232, 196, 160)
    buckets.values.forEach { bucket ->
        val count = bucket[0]
        if (count == 0) return@forEach
        val r = bucket[1] / count
        val g = bucket[2] / count
        val b = bucket[3] / count
        val max = maxOf(r, g, b)
        val min = minOf(r, g, b)
        val saturation = if (max == 0) 0f else (max - min).toFloat() / max
        val score = count * (0.35f + saturation * 2f)
        if (score > bestScore) {
            bestScore = score
            best = AndroidColor.rgb(r, g, b)
        }
    }
    return ensureReadableAccent(Color(best))
}

private fun ensureReadableAccent(accent: Color): Color {
    var lifted = accent
    var guard = 0
    while (luminance(lifted) < 0.55f && guard < 16) {
        lifted = Color(
            lifted.red * 0.90f + 0.10f,
            lifted.green * 0.90f + 0.10f,
            lifted.blue * 0.90f + 0.10f,
        )
        guard++
    }
    return lifted
}
