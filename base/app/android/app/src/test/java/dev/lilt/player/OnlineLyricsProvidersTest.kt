package dev.lilt.player

import dev.lilt.player.data.OnlineLyricsClient
import dev.lilt.player.library.OnlineLyricsText
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Test
import java.io.File

/** Parser and text-preparation coverage for the domestic lyrics providers. */
class OnlineLyricsProvidersTest {
    companion object {
        @JvmStatic
        @BeforeClass
        fun loadSharedTable() {
            val candidates = listOf(
                File("../../assets/zh_t2s.tsv"),
                File("base/app/assets/zh_t2s.tsv"),
                File("../assets/zh_t2s.tsv"),
            )
            val file = candidates.firstOrNull { it.isFile }
                ?: error("zh_t2s.tsv not found from ${File(".").absolutePath}")
            OnlineLyricsText.loadFromLines(file.readLines())
            assertTrue(file.length() > 10_000)
        }
    }

    @Test
    fun convertsTraditionalLyrics() {
        assertEquals(
            "故事的小黄花 从出生那年就飘着",
            OnlineLyricsText.toSimplified("故事的小黃花 從出生那年就飄著"),
        )
        assertEquals(
            "乾隆皇帝 著名著作 显著",
            OnlineLyricsText.toSimplified("乾隆皇帝 著名著作 顯著"),
        )
        assertEquals("只因你太美", OnlineLyricsText.toSimplified("祇因你太美"))
        assertEquals("Shape of You", OnlineLyricsText.toSimplified("Shape of You"))
    }

    @Test
    fun mergesTranslationOnTheSameTimestamp() {
        assertEquals(
            "[00:09.48]Hello\n[00:09.48]// 你好\n[00:11.00]World",
            OnlineLyricsText.mergeTranslation(
                "[00:09.48]Hello\n[00:11.00]World",
                "[00:09.48]你好",
            ),
        )
    }

    @Test
    fun preparesBilingualSimplifiedText() {
        val text = OnlineLyricsText.prepare(
            "[00:09.48]The club isn't the best place",
            "[00:09.48]夜店不是最好的地方",
            simplified = true,
        )
        assertTrue(text.contains("[00:09.48]The club"))
        assertTrue(text.contains("[00:09.48]// 夜店不是最好的地方"))
    }

    @Test
    fun parsesNeteaseSearchAndLyric() {
        val search = """
            {"result":{"songs":[{"id":186016,"name":"晴天","artists":[{"name":"周杰伦"}],
            "album":{"name":"叶惠美"},"duration":270738}]}}
        """.trimIndent()
        val records = OnlineLyricsClient.parseNeteaseSearch(search)
        assertEquals(1, records.size)
        assertEquals("晴天", records[0].trackName)
        assertEquals("周杰伦", records[0].artistName)
        assertEquals("netease", records[0].provider)
        assertEquals(270.738, records[0].duration, 0.01)

        val lyric = OnlineLyricsClient.parseNeteaseLyric(
            """{"lrc":{"lyric":"[00:09.48]Hello"},"tlyric":{"lyric":"[00:09.48]你好"}}""",
        )
        assertEquals("[00:09.48]Hello", lyric!!.first)
        assertEquals("[00:09.48]你好", lyric.second)
        assertNull(OnlineLyricsClient.parseNeteaseLyric("""{"nolyric":true}"""))
        assertNull(OnlineLyricsClient.parseNeteaseLyric("""{"lrc":{"lyric":""}}"""))
    }

    @Test
    fun parsesQqSearchAndLyric() {
        val search = """
            {"data":{"song":{"list":[{"mid":"0039MnYb0qxYhV","id":1,"title":"晴天",
            "singer":[{"name":"周杰伦"}],"album":{"name":"叶惠美"},"interval":269}]}}}
        """.trimIndent()
        val hits = OnlineLyricsClient.parseQqSearch(search)
        assertEquals(1, hits.size)
        assertEquals("0039MnYb0qxYhV", hits[0].mid)
        assertEquals("qq", hits[0].record.provider)
        assertEquals(269.0, hits[0].record.duration, 0.01)

        val lyric = OnlineLyricsClient.parseQqLyric(
            """{"retcode":0,"lyric":"[00:01.00]It&#39;s fine","trans":""}""",
        )
        assertEquals("[00:01.00]It's fine", lyric!!.first)
        assertNull(OnlineLyricsClient.parseQqLyric("""{"retcode":-1901}"""))
    }

    @Test
    fun unescapesHtmlEntities() {
        assertEquals("a&b'c\"", OnlineLyricsClient.htmlUnescape("a&amp;b&#39;c&quot;"))
        assertEquals("plain & text", OnlineLyricsClient.htmlUnescape("plain & text"))
    }
}
