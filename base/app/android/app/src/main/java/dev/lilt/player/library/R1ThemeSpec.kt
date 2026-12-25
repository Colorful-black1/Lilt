package dev.lilt.player.library

/**
 * Pure Kotlin port of `prototypes/ui-lab/js/data.js::r1Palette`.
 * All colours are ARGB `Long` values (alpha colours such as `border`/`accentSoft` keep alpha).
 */
data class R1PaletteSpec(
    val dark: Boolean,
    val pack: String,
    val mode: String,
    val accent: Long,
    val accentHi: Long,
    val accentLo: Long,
    val onAccent: Long,
    val secondary: Long,
    val bg: Long,
    val bgAlt: Long,
    val sidebar: Long,
    val surface: Long,
    val surfaceHi: Long,
    val surfaceLow: Long,
    val surfaceHighest: Long,
    val border: Long,
    val borderStrong: Long,
    val text: Long,
    val muted: Long,
    val faint: Long,
    val accentSoft: Long,
    val accentDim: Long,
    val primaryContainer: Long,
    val onPrimaryContainer: Long,
    val good: Long,
    val warn: Long,
    val danger: Long,
    val radiusS: Int,
    val radiusM: Int,
    val radiusL: Int,
    val radiusCover: Int,
    val radiusCard: Int,
    val radiusPanel: Int,
    val itemGap: Int,
    val contentPad: Int,
)

private data class R1PackMeta(
    val rS: Int,
    val rM: Int,
    val rL: Int,
    val rCover: Int,
    val rCard: Int,
    val rPanel: Int,
    val gap: Int,
    val pad: Int,
)

private val R1_PACK_META: Map<String, R1PackMeta> = mapOf(
    "classic" to R1PackMeta(8, 12, 18, 16, 16, 20, 10, 24),
    "genshin" to R1PackMeta(8, 12, 18, 14, 16, 20, 11, 26),
    "zzz" to R1PackMeta(0, 2, 4, 0, 4, 6, 8, 20),
    "neon" to R1PackMeta(10, 16, 24, 20, 20, 24, 10, 24),
    "soft" to R1PackMeta(10, 16, 24, 20, 20, 26, 12, 28),
    "custom" to R1PackMeta(10, 16, 22, 18, 18, 24, 10, 24),
)

private const val HEX_WHITE: Long = 0xFFFFFFFFL
private const val HEX_BLACK: Long = 0xFF000000L

private fun resolveOnAccent(accent: Long, preferred: Long?): Long {
    if (preferred != null && wcagContrastRatio(preferred, accent) >= 4.5) return preferred
    val auto = onAccentArgb(accent)
    if (wcagContrastRatio(auto, accent) >= 4.5) return auto
    return ensureContrastArgb(auto, accent, 4.5)
}

fun computeR1Palette(
    pack: String = "classic",
    mode: String = "dark",
    accentId: String = "ember",
    systemDark: Boolean = true,
    daylight: Boolean = true,
    wallpaperAccent: Long? = null,
): R1PaletteSpec {
    val resolvedPack = if (pack in R1_PACK_META) pack else "classic"
    val meta = R1_PACK_META.getValue(resolvedPack)

    var m = mode
    if (m == "system") m = if (!systemDark) "light" else "dark"
    if (m == "day_night") m = if (!daylight) "dark" else "light"
    if (resolvedPack == "genshin" || resolvedPack == "soft") m = "light"
    else if (resolvedPack == "zzz" || resolvedPack == "neon" || resolvedPack == "custom") m = "dark"
    if (m !in setOf("light", "dark", "black")) m = "dark"
    val dark = m == "dark" || m == "black"

    val aId = normalizeR1Accent(accentId)
    var accent = r1AccentHex(aId, dark)
    val bg: Long
    val bgAlt: Long
    val sidebar: Long
    val surface: Long
    val surfaceHi: Long
    val surfaceLow: Long
    val surfaceHighest: Long
    val text: Long
    val mutedRaw: Long
    val faintRaw: Long
    val secondary: Long
    val preferredOnAccent: Long?

    when (resolvedPack) {
        "classic" -> {
            if (dark) {
                val black = m == "black"
                bg = if (black) 0xFF050505L else 0xFF0F1114L
                bgAlt = if (black) 0xFF020202L else 0xFF0B0D10L
                sidebar = if (black) 0xFF080808L else 0xFF12151AL
                surface = if (black) 0xFF0E0E10L else 0xFF171A20L
                surfaceLow = if (black) 0xFF0A0A0CL else 0xFF13161BL
                surfaceHi = if (black) 0xFF17171BL else 0xFF20252EL
                surfaceHighest = if (black) 0xFF1E1E23L else 0xFF272D38L
            } else {
                bg = 0xFFF5F4F0L
                bgAlt = 0xFFEEEDE8L
                sidebar = 0xFFF0EFEAL
                surface = 0xFFFCFBF8L
                surfaceLow = 0xFFF7F6F2L
                surfaceHi = 0xFFECEAE4L
                surfaceHighest = 0xFFE3E0D8L
            }
            text = if (dark) 0xFFF5F3EEL else 0xFF1D2025L
            mutedRaw = if (dark) 0xFFA6A8AEL else 0xFF5B606AL
            faintRaw = if (dark) 0xFF858892L else 0xFF6E737DL
            secondary = if (dark) 0xFF8ECDB4L else 0xFF3F7A67L
            preferredOnAccent = null
        }
        "genshin" -> {
            bg = 0xFFF3EDE2L
            bgAlt = 0xFFECE4D5L
            sidebar = 0xFFEFE7D9L
            surface = 0xFFFBF7EEL
            surfaceLow = 0xFFF7F1E6L
            surfaceHi = 0xFFEFE5D3L
            surfaceHighest = 0xFFE7DAC3L
            text = 0xFF3D352BL
            mutedRaw = 0xFF655B4CL
            faintRaw = 0xFF786C5BL
            accent = 0xFF286E6AL
            secondary = 0xFFB89138L
            preferredOnAccent = 0xFFFFFDF7L
        }
        "zzz" -> {
            bg = 0xFF14140FL
            bgAlt = 0xFF0D0D09L
            sidebar = 0xFF181812L
            surface = 0xFF1E1E18L
            surfaceLow = 0xFF181812L
            surfaceHi = 0xFF282820L
            surfaceHighest = 0xFF323229L
            text = 0xFFF4F2E6L
            mutedRaw = 0xFFB5B19CL
            faintRaw = 0xFF8C8878L
            accent = 0xFFF5E04AL
            secondary = 0xFFFF5A36L
            preferredOnAccent = 0xFF14140FL
        }
        "neon" -> {
            bg = 0xFF120E1CL
            bgAlt = 0xFF0B0812L
            sidebar = 0xFF161124L
            surface = 0xFF1C172BL
            surfaceLow = 0xFF171223L
            surfaceHi = 0xFF28203EL
            surfaceHighest = 0xFF342A4DL
            text = 0xFFF6F3FFL
            mutedRaw = 0xFFB3ACC9L
            faintRaw = 0xFF8F87A8L
            accent = 0xFFF45BB6L
            secondary = 0xFF45D6E8L
            preferredOnAccent = 0xFF1A0F18L
        }
        "soft" -> {
            bg = 0xFFF7F6F2L
            bgAlt = 0xFFEFEEE8L
            sidebar = 0xFFF2F1ECL
            surface = 0xFFFDFCFAL
            surfaceLow = 0xFFF8F7F3L
            surfaceHi = 0xFFECEAE3L
            surfaceHighest = 0xFFE2DFD5L
            text = 0xFF333840L
            mutedRaw = 0xFF5E6470L
            faintRaw = 0xFF737985L
            accent = 0xFF4F7A63L
            secondary = 0xFFC69464L
            preferredOnAccent = 0xFFFFFFFFL
        }
        else -> { // custom dark glass over wallpaper
            bg = 0xFF10161EL
            bgAlt = 0xFF0B1017L
            sidebar = 0xFF121A24L
            surface = 0xFF17212DL
            surfaceLow = 0xFF141D28L
            surfaceHi = 0xFF22303FL
            surfaceHighest = 0xFF2B3B4EL
            text = 0xFFF6F4EEL
            mutedRaw = 0xFFB8C1CCL
            faintRaw = 0xFF99A5B4L
            secondary = 0xFF7FD6C3L
            if (wallpaperAccent != null) {
                val wp = wallpaperAccent or HEX_BLACK
                accent = if (dark) mixArgb(wp, HEX_WHITE, 0.16f) else wp
            }
            preferredOnAccent = null
        }
    }

    accent = ensureContrastArgb(accent, surface, 4.5)
    val onAccent = resolveOnAccent(accent, preferredOnAccent)
    val accentHi = if (resolvedPack == "classic") {
        if (dark) r1AccentHi(aId) else mixArgb(accent, HEX_WHITE, 0.18f)
    } else {
        mixArgb(accent, HEX_WHITE, 0.22f)
    } or HEX_BLACK
    val accentLo = if (resolvedPack == "classic") {
        if (dark) r1AccentLo(aId) else mixArgb(accent, HEX_BLACK, 0.16f)
    } else {
        mixArgb(accent, HEX_BLACK, 0.2f)
    } or HEX_BLACK

    val muted = ensureContrastArgb(mutedRaw, surface, 4.6)
    val faint = ensureContrastArgb(faintRaw, surface, 4.6)

    val border = if (dark) {
        alphaArgb(text, if (resolvedPack == "zzz") 0.22f else 0.085f)
    } else if (resolvedPack == "genshin") {
        0xFFDED3BFL
    } else {
        alphaArgb(0xFF1D2025L, 0.11f)
    }
    val borderStrong = if (dark) {
        alphaArgb(text, if (resolvedPack == "zzz") 0.42f else 0.18f)
    } else if (resolvedPack == "genshin") {
        0xFFC9B99AL
    } else {
        alphaArgb(0xFF1D2025L, 0.20f)
    }

    val accentSoft = alphaArgb(accent, if (dark) 0.17f else 0.13f)
    val accentDim = alphaArgb(accent, if (dark) 0.08f else 0.06f)
    val primaryContainer = alphaArgb(accent, if (dark) 0.22f else 0.16f)
    val containerOverSurface = compositeOver(primaryContainer, surface)
    val onPrimaryContainer = ensureContrastArgb(
        if (dark) mixArgb(accent, HEX_WHITE, 0.45f) else accent,
        containerOverSurface,
        4.5,
    )

    val good = ensureContrastArgb(
        if (dark) 0xFF8FD6A0L else 0xFF2F7A52L,
        surface,
        4.5,
    )

    return R1PaletteSpec(
        dark = dark,
        pack = resolvedPack,
        mode = m,
        accent = accent,
        accentHi = accentHi,
        accentLo = accentLo,
        onAccent = onAccent,
        secondary = secondary,
        bg = bg,
        bgAlt = bgAlt,
        sidebar = sidebar,
        surface = surface,
        surfaceHi = surfaceHi,
        surfaceLow = surfaceLow,
        surfaceHighest = surfaceHighest,
        border = border,
        borderStrong = borderStrong,
        text = text,
        muted = muted,
        faint = faint,
        accentSoft = accentSoft,
        accentDim = accentDim,
        primaryContainer = primaryContainer,
        onPrimaryContainer = onPrimaryContainer,
        good = good,
        warn = if (dark) 0xFFF0C36AL else 0xFF8A6413L,
        danger = if (dark) 0xFFF28B8BL else 0xFFB43434L,
        radiusS = meta.rS,
        radiusM = meta.rM,
        radiusL = meta.rL,
        radiusCover = meta.rCover,
        radiusCard = meta.rCard,
        radiusPanel = meta.rPanel,
        itemGap = meta.gap,
        contentPad = meta.pad,
    )
}
