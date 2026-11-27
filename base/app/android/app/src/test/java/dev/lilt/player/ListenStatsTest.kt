package dev.lilt.player

import dev.lilt.player.ui.formatListenTime
import dev.lilt.player.ui.listenStats
import dev.lilt.player.ui.nextStatsUnit
import org.junit.Assert.assertEquals
import org.junit.Test
import java.time.LocalDate

class ListenStatsTest {
    @Test
    fun bucketsTodayAndMondayWeek() {
        val days = mapOf(
            "2026-11-27" to 120L,
            "2026-11-26" to 30L,
            "2026-11-23" to 60L,
            "2026-11-22" to 600L,
        )
        val stats = listenStats(days, LocalDate.of(2026, 11, 27))
        assertEquals(120L, stats.today)
        assertEquals(210L, stats.week)
        assertEquals(810L, stats.total)
    }

    @Test
    fun formatsMinutesAndHours() {
        assertEquals("0 min", formatListenTime(0, "auto", false))
        assertEquals("<1 min", formatListenTime(20, "auto", false))
        assertEquals("5 min", formatListenTime(300, "auto", false))
        assertEquals("2 h 5 min", formatListenTime(7_500, "auto", false))
        assertEquals("125 min", formatListenTime(7_500, "minutes", false))
        assertEquals("2.1 h", formatListenTime(7_500, "hours", false))
        assertEquals("2 小时 5 分", formatListenTime(7_500, "auto", true))
        assertEquals("<1 min", formatListenTime(30, "minutes", false))
        assertEquals("<0.1 h", formatListenTime(30, "hours", false))
        assertEquals("<1 分钟", formatListenTime(30, "minutes", true))
    }

    @Test
    fun cyclesUnit() {
        assertEquals("minutes", nextStatsUnit("auto"))
        assertEquals("hours", nextStatsUnit("minutes"))
        assertEquals("auto", nextStatsUnit("hours"))
    }
}
