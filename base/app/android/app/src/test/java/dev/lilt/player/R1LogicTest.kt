package dev.lilt.player

import dev.lilt.player.data.normalizeEqLayout
import dev.lilt.player.library.R1_FAV_RED_ARGB
import dev.lilt.player.library.alphaArgb
import dev.lilt.player.library.compositeOver
import dev.lilt.player.library.ensureContrastArgb
import dev.lilt.player.library.eqCurvePoints
import dev.lilt.player.library.isDaylightMinutes
import dev.lilt.player.library.lockAxisAbortedVertical
import dev.lilt.player.library.lockAxisHorizontal
import dev.lilt.player.library.lockSwipeUnlockTriggered
import dev.lilt.player.library.mixArgb
import dev.lilt.player.library.normalizeR1Accent
import dev.lilt.player.library.onAccentArgb
import dev.lilt.player.library.r1AccentHex
import dev.lilt.player.library.r1AccentHiLo
import dev.lilt.player.library.rowSwipeSettleOffset
import dev.lilt.player.library.wcagContrastRatio
import dev.lilt.player.library.wcagRelativeLuminance
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class R1LogicTest {
    @Test
    fun accentNormalizationAndHexTokensMatchSpec() {
        assertEquals("cobalt", normalizeR1Accent("sky"))
        assertEquals("ember", normalizeR1Accent("unknown"))
        assertEquals("ember", normalizeR1Accent(""))
        assertEquals("cobalt", normalizeR1Accent("cobalt"))
        assertEquals("gold", normalizeR1Accent("gold"))
        assertEquals("violet", normalizeR1Accent("violet"))

        assertEquals(0xFFEAA574L, r1AccentHex("ember", true))
        assertEquals(0xFFB7532EL, r1AccentHex("ember", false))
        assertEquals(0xFF8ECDB4L, r1AccentHex("sage", true))
        assertEquals(0xFF2F6F5CL, r1AccentHex("sage", false))
        assertEquals(0xFF86ABEEL, r1AccentHex("cobalt", true))
        assertEquals(0xFF3B62A3L, r1AccentHex("cobalt", false))
        assertEquals(0xFF86ABEEL, r1AccentHex("sky", true))
        assertEquals(0xFFE795A3L, r1AccentHex("rose", true))
        assertEquals(0xFFA84462L, r1AccentHex("rose", false))
        assertEquals(0xFFDEBB6EL, r1AccentHex("gold", true))
        assertEquals(0xFF8A6518L, r1AccentHex("gold", false))
        assertEquals(0xFFB4A4F4L, r1AccentHex("violet", true))
        assertEquals(0xFF624BB0L, r1AccentHex("violet", false))

        assertEquals(0xFFE8323CL, R1_FAV_RED_ARGB)
        assertEquals(0xFFF7C9A1L to 0xFFD08B57L, r1AccentHiLo("ember", dark = true))
    }

    @Test
    fun wcagAndCompositingMathBehaveCorrectly() {
        assertEquals(0.0, wcagRelativeLuminance(0xFF000000L), 1e-9)
        assertEquals(1.0, wcagRelativeLuminance(0xFFFFFFFFL), 1e-6)
        assertEquals(21.0, wcagContrastRatio(0xFFFFFFFFL, 0xFF000000L), 1e-6)
        assertEquals(1.0, wcagContrastRatio(0xFF123456L, 0xFF123456L), 1e-9)

        assertEquals(0xFFFF0000L, mixArgb(0xFFFF0000L, 0xFF0000FFL, 0f))
        assertEquals(0xFF0000FFL, mixArgb(0xFFFF0000L, 0xFF0000FFL, 1f))
        assertEquals(0xFF808080L, mixArgb(0xFF000000L, 0xFFFFFFFFL, 0.5f))

        val halfRed = alphaArgb(0xFFFF0000L, 0.5f)
        assertEquals(0x80FF0000L, halfRed)
        // alpha byte 0x80 = 128/255 -> 255 * (1 - 128/255) = 127.25 -> 127 (0x7F).
        assertEquals(0xFFFF7F7FL, compositeOver(halfRed, 0xFFFFFFFFL))
        assertEquals(0xFFFF0000L, compositeOver(0xFFFF0000L, 0xFF00FF00L))

        // White has higher max contrast against a dark surface; black against a light surface.
        val liftedOnDark = ensureContrastArgb(0xFF222222L, 0xFF101010L, 4.5)
        assertTrue(wcagContrastRatio(liftedOnDark, 0xFF101010L) >= 4.5)
        val darkenedOnLight = ensureContrastArgb(0xFFDDDDDDL, 0xFFFFFFFFL, 4.5)
        assertTrue(wcagContrastRatio(darkenedOnLight, 0xFFFFFFFFL) >= 4.5)

        assertEquals(0xFF1C1410L, onAccentArgb(0xFFEAA574L))
        val whiteInk = onAccentArgb(0xFF222244L)
        assertTrue(wcagContrastRatio(whiteInk, 0xFF222244L) >= 10.0)
    }

    @Test
    fun daylightWindowAndEqLayoutNormalizationWork() {
        assertFalse(isDaylightMinutes(359))
        assertTrue(isDaylightMinutes(360))
        assertTrue(isDaylightMinutes(1078))
        assertFalse(isDaylightMinutes(1079))
        assertFalse(isDaylightMinutes(0))
        // Overnight wrap window: 20:00 to 06:00.
        assertTrue(isDaylightMinutes(22 * 60, startMin = 1200, endMin = 360))
        assertTrue(isDaylightMinutes(2 * 60, startMin = 1200, endMin = 360))
        assertFalse(isDaylightMinutes(12 * 60, startMin = 1200, endMin = 360))

        assertEquals("sliders", normalizeEqLayout("sliders"))
        assertEquals("faders", normalizeEqLayout("faders"))
        assertEquals("faders", normalizeEqLayout("rings"))
        assertEquals("faders", normalizeEqLayout(null))
    }

    @Test
    fun lockScreenGestureDecisionsMatchBothDirections() {
        assertTrue(lockSwipeUnlockTriggered(-120f, 104f))
        assertTrue(lockSwipeUnlockTriggered(120f, 104f))
        assertTrue(lockSwipeUnlockTriggered(-104f, 104f))
        assertTrue(lockSwipeUnlockTriggered(104f, 104f))
        assertFalse(lockSwipeUnlockTriggered(-30f, 104f))
        assertFalse(lockSwipeUnlockTriggered(30f, 104f))
        assertFalse(lockSwipeUnlockTriggered(500f, 0f))

        assertTrue(lockAxisHorizontal(-20f, 4f, 8f))
        assertTrue(lockAxisHorizontal(20f, -4f, 8f))
        assertFalse(lockAxisHorizontal(4f, -20f, 8f))
        assertTrue(lockAxisAbortedVertical(4f, -20f, 8f))

        // Vertical swipe: dx=2, dy=-150 -> not horizontal, aborted vertical.
        assertFalse(lockAxisHorizontal(2f, -150f, 8f))
        assertTrue(lockAxisAbortedVertical(2f, -150f, 8f))
    }

    @Test
    fun rowSwipeSettleThresholdsAreCorrect() {
        assertEquals(-160f, rowSwipeSettleOffset(-53f, 160f, 52f), 0f)
        assertEquals(-160f, rowSwipeSettleOffset(-52f, 160f, 52f), 0f)
        assertEquals(0f, rowSwipeSettleOffset(-20f, 160f, 52f), 0f)
        assertEquals(0f, rowSwipeSettleOffset(20f, 160f, 52f), 0f)
        assertEquals(0f, rowSwipeSettleOffset(0f, 160f, 52f), 0f)
    }

    @Test
    fun eqCurvePointsAreBoundedSmoothAndFlatAtZero() {
        val flat = eqCurvePoints(List(10) { 0f }, subdivisions = 8)
        assertEquals(73, flat.size)
        assertTrue(flat.all { it.second in 0.4999f..0.5001f })
        assertEquals(0f, flat.first().first, 1e-6f)
        assertEquals(1f, flat.last().first, 1e-6f)
        for (i in 1 until flat.size) {
            assertTrue(flat[i].first >= flat[i - 1].first)
            assertTrue(flat[i].first in 0f..1f)
            assertTrue(flat[i].second in 0f..1f)
        }

        val maxBoost = eqCurvePoints(List(10) { 15f })
        assertEquals(73, maxBoost.size)
        assertTrue(maxBoost.all { kotlin.math.abs(it.second) < 1e-4f })

        val maxCut = eqCurvePoints(List(10) { -15f })
        assertTrue(maxCut.all { kotlin.math.abs(it.second - 1f) < 1e-4f })

        val wild = eqCurvePoints(listOf(-100f, 100f, Float.NaN, 5f), subdivisions = 6)
        assertEquals(9 * 6 + 1, wild.size)
        assertTrue(wild.all { !it.first.isNaN() && !it.second.isNaN() })
        assertTrue(wild.all { it.first in 0f..1f && it.second in 0f..1f })
        for (i in 1 until wild.size) {
            assertTrue(wild[i].first >= wild[i - 1].first)
        }
    }
}
