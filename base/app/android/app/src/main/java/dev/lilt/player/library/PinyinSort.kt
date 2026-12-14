package dev.lilt.player.library

import net.sourceforge.pinyin4j.PinyinHelper
import net.sourceforge.pinyin4j.format.HanyuPinyinCaseType
import net.sourceforge.pinyin4j.format.HanyuPinyinOutputFormat
import net.sourceforge.pinyin4j.format.HanyuPinyinToneType
import net.sourceforge.pinyin4j.format.HanyuPinyinVCharType
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

/**
 * Text collation shared by songs, albums, artists and folders. Han characters
 * become plain pinyin syllables so Chinese titles sort next to Latin ones by
 * sound instead of by Unicode code point.
 */
object PinyinSort {
    private const val CACHE_LIMIT = 4096

    private val format = HanyuPinyinOutputFormat().apply {
        caseType = HanyuPinyinCaseType.LOWERCASE
        toneType = HanyuPinyinToneType.WITHOUT_TONE
        vCharType = HanyuPinyinVCharType.WITH_V
    }
    private val cache = ConcurrentHashMap<String, String>()
    private val initialsCache = ConcurrentHashMap<String, String>()

    fun sortKey(value: String): String {
        cache[value]?.let { return it }
        val key = buildString(value.length) {
            var started = false
            for (ch in value) {
                if (!started) {
                    if (!ch.isLetterOrDigit()) continue
                    started = true
                }
                val pinyin = pinyinOf(ch)
                if (pinyin != null) {
                    append(pinyin)
                } else {
                    append(ch.lowercaseChar())
                }
            }
        }.ifEmpty { value.trim().lowercase(Locale.ROOT) }
        if (cache.size >= CACHE_LIMIT) cache.clear()
        cache[value] = key
        return key
    }

    /**
     * A-Z bucket for the index rail. Han characters use the first letter of
     * their pinyin; anything that is not a Latin letter falls into `#`.
     */
    fun initial(value: String): Char {
        for (ch in value) {
            if (!ch.isLetterOrDigit()) continue
            val pinyin = pinyinOf(ch)
            if (pinyin != null) {
                return pinyin.firstOrNull()?.uppercaseChar() ?: '#'
            }
            val upper = ch.uppercaseChar()
            return if (upper in 'A'..'Z') upper else '#'
        }
        return '#'
    }

    fun searchRank(value: String, query: String): Int? {
        val raw = normalizeSearch(value)
        val needle = normalizeSearch(query)
        if (needle.isEmpty()) return null
        if (raw == needle) return 0
        if (raw.startsWith(needle)) return 1
        if (raw.contains(needle)) return 2

        if (query.none { it in 'a'..'z' || it in 'A'..'Z' }) return null
        val pinyin = normalizeSearch(sortKey(value))
        val pinyinQuery = normalizeSearch(sortKey(query))
        if (pinyin == pinyinQuery) return 3
        if (pinyin.startsWith(pinyinQuery)) return 4
        if (pinyin.contains(pinyinQuery)) return 5

        val initials = searchInitials(value)
        val initialsQuery = normalizeSearch(query)
        if (initialsQuery.length < 2) return null
        if (initials.startsWith(initialsQuery)) return 6
        if (initials.contains(initialsQuery)) return 7
        return null
    }

    private fun normalizeSearch(value: String): String =
        value.filter(Char::isLetterOrDigit).lowercase(Locale.ROOT)

    private fun searchInitials(value: String): String = initialsCache[value] ?: buildString {
        value.filter(Char::isLetterOrDigit).forEach { ch ->
            append(pinyinOf(ch)?.firstOrNull() ?: ch.lowercaseChar())
        }
    }.also { initials ->
        if (initialsCache.size >= CACHE_LIMIT) initialsCache.clear()
        initialsCache[value] = initials
    }

    private fun pinyinOf(ch: Char): String? = runCatching {
        PinyinHelper.toHanyuPinyinStringArray(ch, format)?.firstOrNull()
    }.getOrNull()
}
