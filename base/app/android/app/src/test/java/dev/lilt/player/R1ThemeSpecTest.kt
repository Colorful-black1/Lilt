package dev.lilt.player

import dev.lilt.player.library.R1_FAV_RED_ARGB
import dev.lilt.player.library.computeR1Palette
import dev.lilt.player.library.compositeOver
import dev.lilt.player.library.normalizeR1Accent
import dev.lilt.player.library.r1AccentHex
import dev.lilt.player.library.wcagContrastRatio
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class R1ThemeSpecTest {
    @Test
    fun paletteContrastHoldsAcrossEveryPackModeAndAccentCombination() {
        val packs = listOf("classic", "genshin", "zzz", "neon", "soft", "custom", "unknown-pack")
        val modes = listOf("dark", "light", "black", "day_night", "system")
        val flags = listOf(false, true)
        val accentIds = listOf("ember", "sage", "cobalt", "rose", "gold", "violet", "sky", "bogus")

        var count = 0
        for (pack in packs) {
            for (mode in modes) {
                for (systemDark in flags) {
                    for (daylight in flags) {
                        for (accentId in accentIds) {
                            val spec = computeR1Palette(
                                pack = pack,
                                mode = mode,
                                accentId = accentId,
                                systemDark = systemDark,
                                daylight = daylight,
                                wallpaperAccent = 0xFF7E57C2L,
                            )
                            val label = "pack=$pack mode=$mode sysDark=$systemDark day=$daylight accent=$accentId"
                            assertTrue("accent/surface $label", wcagContrastRatio(spec.accent, spec.surface) >= 4.5 - 1e-6)
                            assertTrue("muted/surface $label", wcagContrastRatio(spec.muted, spec.surface) >= 4.55)
                            assertTrue("faint/surface $label", wcagContrastRatio(spec.faint, spec.surface) >= 4.55)
                            assertTrue("text/surface $label", wcagContrastRatio(spec.text, spec.surface) >= 7.0)
                            assertTrue("onAccent/accent $label", wcagContrastRatio(spec.onAccent, spec.accent) >= 4.5)
                            val containerSolid = compositeOver(spec.primaryContainer, spec.surface)
                            assertTrue(
                                "onPrimaryContainer/primaryContainer $label",
                                wcagContrastRatio(spec.onPrimaryContainer, containerSolid) >= 4.49,
                            )
                            assertEquals(0xFF000000L, spec.accent and 0xFF000000L)
                            assertEquals(spec.dark, spec.mode == "dark" || spec.mode == "black")
                            assertTrue(spec.radiusCard >= 0 && spec.contentPad > 0)
                            count++
                        }
                    }
                }
            }
        }
        assertTrue(count >= 1000)
    }

    @Test
    fun classicPaletteMatchesExactR1HexTokensAndModeResolution() {
        val dark = computeR1Palette(pack = "classic", mode = "dark", accentId = "ember")
        assertTrue(dark.dark)
        assertEquals("dark", dark.mode)
        assertEquals(0xFF0F1114L, dark.bg)
        assertEquals(0xFF171A20L, dark.surface)
        assertEquals(0xFFEAA574L, dark.accent)
        assertEquals(0xFFF7C9A1L, dark.accentHi)
        assertEquals(0xFFD08B57L, dark.accentLo)
        assertEquals(0xFFF5F3EEL, dark.text)
        assertEquals(16, dark.radiusCard)
        assertEquals(24, dark.contentPad)
        assertEquals(0xFFE8323CL, R1_FAV_RED_ARGB)

        val black = computeR1Palette(pack = "classic", mode = "black")
        assertEquals("black", black.mode)
        assertEquals(0xFF050505L, black.bg)
        assertEquals(0xFF0E0E10L, black.surface)

        val light = computeR1Palette(pack = "classic", mode = "light", accentId = "sky")
        assertEquals("light", light.mode)
        assertEquals(0xFFF5F4F0L, light.bg)
        assertEquals(0xFFFCFBF8L, light.surface)
        assertEquals(r1AccentHex("cobalt", false), light.accent)

        val dayLight = computeR1Palette(pack = "classic", mode = "day_night", daylight = true)
        assertEquals("light", dayLight.mode)
        assertEquals(false, dayLight.dark)
        val nightDark = computeR1Palette(pack = "classic", mode = "day_night", daylight = false)
        assertEquals("dark", nightDark.mode)
        assertEquals(true, nightDark.dark)

        val sysDark = computeR1Palette(pack = "classic", mode = "system", systemDark = true)
        assertEquals("dark", sysDark.mode)
        val sysLight = computeR1Palette(pack = "classic", mode = "system", systemDark = false)
        assertEquals("light", sysLight.mode)

        // Named packs override mode and accent per data.js r1Palette.
        assertEquals("light", computeR1Palette(pack = "genshin", mode = "dark").mode)
        assertEquals("light", computeR1Palette(pack = "soft", mode = "dark").mode)
        assertEquals("dark", computeR1Palette(pack = "zzz", mode = "light").mode)
        assertEquals("dark", computeR1Palette(pack = "neon", mode = "light").mode)
        assertEquals("dark", computeR1Palette(pack = "custom", mode = "light").mode)
        assertEquals(0, computeR1Palette(pack = "zzz").radiusCover)

        val customWithWallpaper = computeR1Palette(
            pack = "custom",
            accentId = "rose",
            wallpaperAccent = 0xFF4477AAL,
        )
        assertEquals("custom", customWithWallpaper.pack)
        // wallpaperAccent (#4477AA) mixed 16% toward white is ~#648CC8, contrast >= 4.5 on #17212D.
        assertEquals(0xFF628DB8L, customWithWallpaper.accent)
        assertTrue(customWithWallpaper.accent != computeR1Palette(pack = "custom", accentId = "rose").accent)

        assertEquals("cobalt", normalizeR1Accent("sky"))
        assertEquals(0xFF86ABEEL, r1AccentHex("cobalt", true))
        assertEquals(0xFF624BB0L, r1AccentHex("violet", false))
    }
}
