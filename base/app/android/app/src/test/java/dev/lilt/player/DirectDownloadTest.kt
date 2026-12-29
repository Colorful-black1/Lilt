package dev.lilt.player

import dev.lilt.player.library.DEFAULT_DOWNLOAD_PATH
import dev.lilt.player.library.DirectPlayOutcome
import dev.lilt.player.library.buildDirectDownloadFileName
import dev.lilt.player.library.inferDownloadExtension
import dev.lilt.player.library.looksLikeAudioUrl
import dev.lilt.player.library.mimeTypeForExtension
import dev.lilt.player.library.parseDirectPlayOutcome
import dev.lilt.player.library.parseExternalStorageDocId
import dev.lilt.player.library.sanitizeDirectDownloadPart
import dev.lilt.player.library.uniqueDirectDownloadFileName
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DirectDownloadTest {
    @Test
    fun parsesPlayUrlResponsesAndErrors() {
        assertEquals(
            DirectPlayOutcome.Success("https://cdn.example.com/a.mp3"),
            parseDirectPlayOutcome(
                """{"code":1,"msg":"ok","data":{"url":"https://cdn.example.com/a.mp3"}}""",
            ),
        )
        assertTrue(
            parseDirectPlayOutcome("""{"code":2,"msg":"请输入验证码"}""") is
                DirectPlayOutcome.NeedsVerification,
        )
        assertTrue(
            parseDirectPlayOutcome("""{"code":3,"msg":"captcha"}""") is
                DirectPlayOutcome.NeedsVerification,
        )
        val quota = parseDirectPlayOutcome(
            """{"code":4,"msg":"今日额度已用完","data":{"reason":"parse_quota_exhausted"}}""",
        )
        assertTrue(quota is DirectPlayOutcome.QuotaExhausted)
        assertEquals("parse_quota_exhausted", (quota as DirectPlayOutcome.QuotaExhausted).reason)
        assertTrue(parseDirectPlayOutcome("""{"code":5,"msg":"busy"}""") is DirectPlayOutcome.Busy)
        assertTrue(parseDirectPlayOutcome("""{"code":9,"msg":"nope"}""") is DirectPlayOutcome.Failed)
        assertTrue(parseDirectPlayOutcome("not json") is DirectPlayOutcome.Failed)
        assertTrue(
            parseDirectPlayOutcome("""{"code":1,"data":{"url":"javascript:alert(1)"}}""") is
                DirectPlayOutcome.Failed,
        )
    }

    @Test
    fun buildsArtistDashTitleFileNameByDefault() {
        assertEquals(
            "Yang.Lc - 听海的颜色.mp3",
            buildDirectDownloadFileName("Yang.Lc", "听海的颜色"),
        )
        assertEquals("听海的颜色.mp3", buildDirectDownloadFileName("", "听海的颜色"))
        assertEquals("Yang.Lc.mp3", buildDirectDownloadFileName("Yang.Lc", ""))
        assertEquals("download.mp3", buildDirectDownloadFileName("", ""))
        assertEquals(
            "A B - C D.flac",
            buildDirectDownloadFileName(" A/B ", " C:D ", "FLAC"),
        )
        assertEquals("same.mp3", buildDirectDownloadFileName("Same", "same"))
        assertEquals("x".repeat(80) + ".mp3", buildDirectDownloadFileName("", "x".repeat(120)))
    }

    @Test
    fun sanitizesForbiddenCharactersAndDots() {
        assertEquals("a b c d d", sanitizeDirectDownloadPart("a\\b/c:d\u0001d"))
        assertEquals("name", sanitizeDirectDownloadPart("  name... "))
        assertEquals("", sanitizeDirectDownloadPart(" /// "))
    }

    @Test
    fun makesDuplicateFileNamesUniqueCaseInsensitively() {
        val existing = setOf("Yang.Lc - 听海的颜色.mp3")
        assertEquals(
            "Yang.Lc - 听海的颜色 (1).mp3",
            uniqueDirectDownloadFileName("Yang.Lc - 听海的颜色.mp3", existing),
        )
        assertEquals(
            "yang.lc - 听海的颜色 (1).MP3",
            uniqueDirectDownloadFileName(
                "yang.lc - 听海的颜色.MP3",
                setOf("YANG.LC - 听海的颜色.mp3"),
            ),
        )
        assertEquals(
            "Yang.Lc - 听海的颜色 (2).mp3",
            uniqueDirectDownloadFileName(
                "Yang.Lc - 听海的颜色.mp3",
                setOf("Yang.Lc - 听海的颜色.mp3", "Yang.Lc - 听海的颜色 (1).mp3"),
            ),
        )
        assertEquals(
            "noext (1)",
            uniqueDirectDownloadFileName("noext", setOf("noext")),
        )
    }

    @Test
    fun infersAudioExtensionFromHeadersBeforeUrlAndMime() {
        assertEquals(
            "flac",
            inferDownloadExtension(
                "https://cdn.example.com/play?id=1",
                "audio/mpeg",
                "attachment; filename=\"artist - title.flac\"",
            ),
        )
        assertEquals(
            "m4a",
            inferDownloadExtension(
                "https://cdn.example.com/track.m4a?token=1",
                "audio/mpeg",
                null,
            ),
        )
        assertEquals(
            "aac",
            inferDownloadExtension("https://cdn.example.com/stream?id=1", "audio/aac", null),
        )
        assertEquals(
            "wav",
            inferDownloadExtension("https://cdn.example.com/play", "audio/x-wav; charset=binary", null),
        )
        assertEquals(
            "mp3",
            inferDownloadExtension("https://cdn.example.com/play?id=1", "application/octet-stream", null),
        )
        assertEquals(
            "flac",
            inferDownloadExtension(
                "https://cdn.example.com/play",
                "application/octet-stream",
                "attachment; filename*=UTF-8''%E6%AD%8C%E6%9B%B2.flac",
            ),
        )
        assertEquals("audio/flac", mimeTypeForExtension("flac"))
        assertEquals("audio/mpeg", mimeTypeForExtension("mp3"))
        assertTrue(looksLikeAudioUrl("https://cdn.example.com/a.mp3?x=1"))
        assertFalse(looksLikeAudioUrl("https://www.gequbao.com/music/123"))
        assertFalse(looksLikeAudioUrl("https://cdn.example.com/a.html"))
    }

    @Test
    fun parsesExternalStorageDocumentIds() {
        val primary = parseExternalStorageDocId("primary:Music/Lilt")
        assertEquals("primary", primary?.volume)
        assertEquals("Music/Lilt", primary?.relativePath)
        val card = parseExternalStorageDocId("1234-ABCD:Download/Music/")
        assertEquals("1234-ABCD", card?.volume)
        assertEquals("Download/Music", card?.relativePath)
        assertEquals("", parseExternalStorageDocId("primary:")?.relativePath)
        assertNull(parseExternalStorageDocId("no-colon"))
        assertNull(parseExternalStorageDocId(":Music"))
        assertEquals("Music/Lilt", DEFAULT_DOWNLOAD_PATH)
    }
}
