package dev.lilt.player.library

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SettingsCatLogicTest {
    @Test
    fun categoryIdsMatchExactSevenOrder() {
        assertEquals(
            listOf(
                "appearance",
                "playback-audio",
                "library-scan",
                "lyrics",
                "system",
                "data",
                "about",
            ),
            R1_SETTINGS_CAT_IDS,
        )
        assertEquals(7, R1_SETTINGS_CAT_IDS.size)
    }

    @Test
    fun normalizeMapsAllAliasesCaseAndWhitespace() {
        assertEquals("appearance", normalizeR1SettingsCat("appearance"))
        assertEquals("appearance", normalizeR1SettingsCat("general"))
        assertEquals("appearance", normalizeR1SettingsCat("  GENERAL  "))

        assertEquals("playback-audio", normalizeR1SettingsCat("playback-audio"))
        assertEquals("playback-audio", normalizeR1SettingsCat("playback"))
        assertEquals("playback-audio", normalizeR1SettingsCat("audio"))
        assertEquals("playback-audio", normalizeR1SettingsCat(" Playback-Audio "))

        assertEquals("library-scan", normalizeR1SettingsCat("library-scan"))
        assertEquals("library-scan", normalizeR1SettingsCat("library"))
        assertEquals("library-scan", normalizeR1SettingsCat("LIBRARY"))

        assertEquals("lyrics", normalizeR1SettingsCat("lyrics"))
        assertEquals("lyrics", normalizeR1SettingsCat(" Lyrics "))

        assertEquals("system", normalizeR1SettingsCat("system"))
        assertEquals("system", normalizeR1SettingsCat("desktop"))
        assertEquals("system", normalizeR1SettingsCat("DESKTOP"))

        assertEquals("data", normalizeR1SettingsCat("data"))
        assertEquals("data", normalizeR1SettingsCat(" DATA "))

        assertEquals("about", normalizeR1SettingsCat("about"))
        assertEquals("about", normalizeR1SettingsCat("About"))
    }

    @Test
    fun normalizeFallsBackToAppearanceForNullBlankAndUnknown() {
        assertEquals("appearance", normalizeR1SettingsCat(null))
        assertEquals("appearance", normalizeR1SettingsCat(""))
        assertEquals("appearance", normalizeR1SettingsCat("   "))
        assertEquals("appearance", normalizeR1SettingsCat("keyboard-shortcuts"))
        assertEquals("appearance", normalizeR1SettingsCat("developer"))
    }

    @Test
    fun zhAndEnTitlesAreNonEmptyAndMatchSpecForAllSeven() {
        val expectedZh = listOf("外观", "播放与音频", "曲库与扫描", "歌词", "系统与集成", "数据与备份", "关于")
        val expectedEn = listOf(
            "Appearance",
            "Playback & audio",
            "Library & scan",
            "Lyrics",
            "System & integration",
            "Data & backup",
            "About",
        )
        R1_SETTINGS_CAT_IDS.forEachIndexed { index, id ->
            val zhTitle = r1SettingsCatTitle(id, zh = true)
            val enTitle = r1SettingsCatTitle(id, zh = false)
            assertTrue(zhTitle.isNotBlank())
            assertTrue(enTitle.isNotBlank())
            assertEquals(expectedZh[index], zhTitle)
            assertEquals(expectedEn[index], enTitle)
            assertNotEquals(zhTitle, enTitle)
        }
        assertEquals("播放与音频", r1SettingsCatTitle("audio", zh = true))
        assertEquals("Library & scan", r1SettingsCatTitle("library", zh = false))
    }

    @Test
    fun settingsTextMatchesBlankQueryMatchesEverything() {
        assertTrue(settingsTextMatches("", "Theme pack", "主题皮肤"))
        assertTrue(settingsTextMatches("   ", "Theme pack", "主题皮肤"))
        assertTrue(settingsTextMatches("\t\n", "均衡器", "10 段均衡"))
    }

    @Test
    fun settingsTextMatchesCaseInsensitiveLabelAndSubtitle() {
        assertTrue(settingsTextMatches("THEME", "Theme pack", "主题皮肤"))
        assertTrue(settingsTextMatches("theme", "Theme pack", "主题皮肤"))
        assertTrue(settingsTextMatches("壁纸", "Theme pack", "自定义壁纸皮肤"))
        assertTrue(settingsTextMatches("NETEASE", "首选歌词源", "NetEase · QQ Music · LRCLIB"))
        assertTrue(settingsTextMatches("  fade  ", "播放淡入", "淡入淡出 fade"))
        assertTrue(settingsTextMatches("10 段", "均衡器", "已关闭 · 10 段均衡、22 种预设"))
    }

    @Test
    fun settingsTextMatchesSearchesExtraFieldsAndRejectsNonMatches() {
        assertTrue(settingsTextMatches("小部件", "System", "", "widget 小部件 桌面"))
        assertFalse(settingsTextMatches("zzz-not-found", "Theme pack", "主题皮肤", "appearance"))
        assertFalse(settingsTextMatches("均衡", "播放速度", "Playback speed", "speed 倍速"))
        assertFalse(settingsTextMatches("theme", "播放淡入", "暂停淡出"))
    }
}
