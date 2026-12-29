package dev.lilt.player

import dev.lilt.player.library.QuarkCandidate
import dev.lilt.player.library.QuarkInputParse
import dev.lilt.player.library.QuarkLinkInfo
import dev.lilt.player.library.QuarkLinks
import dev.lilt.player.library.QuarkSearchResult
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class QuarkLinksTest {
    private val sampleToken = "aHR0cHM6Ly9wYW4ucXVhcmsuY24vcy83YjVlNDM2ZTJhZDA="
    private val sampleQuarkUrl = "https://pan.quark.cn/s/7b5e436e2ad0"

    @Test
    fun decodesDpLinkFromFullOrRelativeUrl() {
        val expected = QuarkInputParse.Found(QuarkLinkInfo(sampleQuarkUrl))
        assertEquals(
            QuarkInputParse.Found(QuarkLinkInfo(sampleQuarkUrl)),
            QuarkLinks.parseQuarkInput("https://www.gequbao.com/dp/$sampleToken"),
        )
        assertEquals(expected, QuarkLinks.parseQuarkInput("/dp/$sampleToken"))
        assertEquals(expected, QuarkLinks.parseQuarkInput("  /dp/$sampleToken?from=btn  "))
    }

    @Test
    fun handlesUnpaddedUrlSafeAndNonQuarkBase64() {
        assertEquals(
            QuarkInputParse.Found(QuarkLinkInfo(sampleQuarkUrl)),
            QuarkLinks.parseQuarkInput("/dp/${sampleToken.trimEnd('=')}"),
        )
        assertEquals("Hello-world", QuarkLinks.decodeBase64Text("SGVsbG8td29ybGQ"))
        assertEquals("\u4e3e", QuarkLinks.decodeBase64Text("5Li+"))
        assertEquals("\u4e3e", QuarkLinks.decodeBase64Text("5Li-"))
        assertNull(QuarkLinks.decodeBase64Text("abcde"))
        // A non-Quark /dp/ link should fall through to a direct Quark link if present.
        val nonQuarkDp = "/dp/aHR0cHM6Ly9leGFtcGxlLmNvbS9mb28="
        assertEquals(
            QuarkInputParse.Found(QuarkLinkInfo(sampleQuarkUrl)),
            QuarkLinks.parseQuarkInput("$nonQuarkDp then $sampleQuarkUrl"),
        )
    }

    @Test
    fun parsesDirectQuarkUrlAndExtractionCode() {
        assertEquals(
            QuarkInputParse.Found(QuarkLinkInfo("https://pan.quark.cn/s/abc123DEF", "x7k2")),
            QuarkLinks.parseQuarkInput("夸克网盘 https://pan.quark.cn/s/abc123DEF 提取码：x7k2"),
        )
        assertEquals(
            QuarkInputParse.Found(QuarkLinkInfo("https://pan.quark.cn/s/abc123", "ab12")),
            QuarkLinks.parseQuarkInput("https://pan.quark.cn/s/abc123?pwd=ab12&utm=1"),
        )
        assertEquals(
            QuarkInputParse.DetailPageOnly,
            QuarkLinks.parseQuarkInput("https://www.gequbao.com/music/4188"),
        )
        assertEquals(QuarkInputParse.Unrecognized, QuarkLinks.parseQuarkInput("https://pan.baidu.com/s/123"))
        assertEquals(QuarkInputParse.Unrecognized, QuarkLinks.parseQuarkInput(""))
    }

    @Test
    fun parsesRealPreSearchResponseShape() {
        val body = """
            {
              "code": 1,
              "data": {
                "keyword": "晴天 周杰伦",
                "data": {
                  "3": [],
                  "1": [
                    {"id": 500002, "keyword": "晴天 周杰伦", "sub_keyword": "周杰伦 晴天", "business_key": "4188", "type": 1},
                    {"id": 506900, "keyword": "晴天 周杰伦", "sub_keyword": "周杰伦 晴天", "business_key": "14109", "type": 1},
                    {"id": 1, "keyword": "repeat", "business_key": "4188", "type": 1},
                    {"id": 2, "keyword": "empty", "business_key": "", "type": 1}
                  ],
                  "2": [
                    {"id": 191, "keyword": "晴天", "sub_keyword": null, "business_key": null, "type": 2}
                  ]
                }
              },
              "msg": "操作成功"
            }
        """.trimIndent()
        val result = QuarkLinks.parseSearchResult(body)
        assertTrue(result is QuarkSearchResult.Success)
        assertEquals(
            listOf(
                QuarkCandidate("4188", "晴天 周杰伦", "周杰伦 晴天"),
                QuarkCandidate("14109", "晴天 周杰伦", "周杰伦 晴天"),
            ),
            (result as QuarkSearchResult.Success).items,
        )

        val failure = QuarkLinks.parseSearchResult("""{"code":0,"msg":"请求过于频繁"}""")
        assertEquals(QuarkSearchResult.Failure("请求过于频繁"), failure)
    }

    @Test
    fun parsesEvaluateJavascriptDoubleEncodedAppData() {
        val inner = JSONObject()
            .put("title", "晴天")
            .put("artist", "周杰伦")
            .put("play_id", "play-4188")
            .put("mp3_type", 0)
            .put(
                "extras",
                org.json.JSONArray().put(
                    JSONObject()
                        .put("share_link", sampleToken)
                        .put("pwd", "")
                        .put("type", "夸克APP"),
                ),
            )
            .put("recommend", sampleToken)
            .toString()
        // Android's WebView serializes a JS string return value as a JSON string literal.
        val callbackValue = JSONObject.quote(inner)
        val parsed = QuarkLinks.parseDetailEvalResult(callbackValue)
        assertNotNull(parsed)
        assertEquals("晴天", parsed!!.title)
        assertEquals("周杰伦", parsed.artist)
        assertEquals(listOf(QuarkLinkInfo(sampleQuarkUrl)), parsed.links)
        assertEquals("play-4188", parsed.playId)
        assertEquals(0, parsed.mp3Type)

        val withPwdInner = JSONObject()
            .put("title", "Song")
            .put("artist", "Singer")
            .put(
                "extras",
                org.json.JSONArray().put(
                    JSONObject()
                        .put("share_link", sampleToken)
                        .put("pwd", "abcd")
                        .put("type", "夸克APP"),
                ),
            )
            .toString()
        val withPwd = QuarkLinks.parseDetailEvalResult(JSONObject.quote(withPwdInner))
        assertEquals(listOf(QuarkLinkInfo(sampleQuarkUrl, "abcd")), withPwd?.links)

        val emptyLinks = QuarkLinks.parseDetailEvalResult(JSONObject.quote("{\"extras\":[]}"))
        assertNotNull(emptyLinks)
        assertTrue(emptyLinks!!.links.isEmpty())

        val paid = JSONObject()
            .put("title", "Song")
            .put("artist", "Singer")
            .put("play_id", "paid-1")
            .put("mp3_type", 1)
            .put("extras", org.json.JSONArray())
            .toString()
        val paidParsed = QuarkLinks.parseDetailEvalResult(JSONObject.quote(paid))
        assertEquals("paid-1", paidParsed?.playId)
        assertEquals(1, paidParsed?.mp3Type)

        val readme = QuarkLinks.detailEvalJs()
        assertTrue(readme.contains("play_id"))
        assertTrue(readme.contains("mp3_type"))
        assertNull(QuarkLinks.parseDetailEvalResult("null"))
        assertNull(QuarkLinks.parseDetailEvalResult(null))
    }

    @Test
    fun buildsEscapedJavascriptAndDetectsChallengePages() {
        val script = QuarkLinks.buildSearchJs("a\"b\nc<d", "s7")
        assertTrue(script.contains("/api/pre-s"))
        assertTrue(script.contains(QuarkLinks.BRIDGE_NAME))
        assertTrue(script.contains("a\\\"b\\nc\\u003Cd"))
        assertFalse(script.contains("keyword: \"a\"b"))

        val capture = QuarkLinks.buildDirectCaptureJs()
        assertTrue(capture.contains("/member/common-play-url"))
        assertTrue(capture.contains(QuarkLinks.BRIDGE_NAME))
        assertTrue(capture.contains("__liltDirectCaptureInstalled"))
        assertTrue(capture.contains("(mp3|flac|m4a|m4b|aac|ogg|opus|wav)"))
        assertFalse(capture.contains("purpose=download'"))

        assertEquals(
            "{\"k\":\"晴\",\"n\":\"hi\"}",
            QuarkLinks.unwrapJsEvalResult(JSONObject.quote("{\"k\":\"晴\",\"n\":\"hi\"}")),
        )
        assertEquals("{\"k\":\"晴\"}", QuarkLinks.unwrapJsEvalResult("\"{\\\"k\\\":\\\"\\u6674\\\"}\""))

        assertTrue(QuarkLinks.isChallengeUrlOrTitle("https://www.gequbao.com/", "Just a moment..."))
        assertTrue(QuarkLinks.isChallengeUrlOrTitle("https://www.gequbao.com/?__cf_chl_rt_tk=x", "歌曲宝"))
        assertTrue(QuarkLinks.isChallengeUrlOrTitle("https://www.gequbao.com/", "请稍候…"))
        assertFalse(QuarkLinks.isChallengeUrlOrTitle("https://www.gequbao.com/music/4188", "晴天-周杰伦"))

        assertTrue(QuarkLinks.isSameOrigin("https://www.gequbao.com/music/4188"))
        assertFalse(QuarkLinks.isSameOrigin("https://pan.quark.cn/s/123"))
        assertFalse(QuarkLinks.isSameOrigin("https://www.gequbao.com.evil.example/"))
        assertEquals(
            "https://www.gequbao.com/search-fallback?keyword=%E6%99%B4%E5%A4%A9%20%E5%91%A8%E6%9D%B0%E4%BC%A6",
            QuarkLinks.quarkSearchUrl("晴天 周杰伦"),
        )
    }
}
