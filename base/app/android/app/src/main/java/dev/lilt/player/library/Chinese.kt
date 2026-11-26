package dev.lilt.player.library

import android.content.Context
import kotlin.math.abs
import kotlin.math.roundToLong

/**
 * Traditional-to-Simplified conversion plus bilingual line merging for online
 * lyrics. The table is the exact file the desktop build includes, so both
 * platforms produce the same text.
 */
object OnlineLyricsText {
    @Volatile
    private var table: Map<String, String>? = null

    @Volatile
    private var maxKeyLength: Int = 1

    /** Loads `assets/zh_t2s.tsv`. Safe to call from any thread; loads once. */
    fun load(context: Context) {
        if (table != null) return
        synchronized(this) {
            if (table != null) return
            val lines = context.assets.open("zh_t2s.tsv").bufferedReader(Charsets.UTF_8)
                .use { reader -> reader.lineSequence().toList() }
            loadFromLines(lines)
        }
    }

    /** Visible for JVM tests: same parser without an Android Context. */
    fun loadFromLines(lines: Iterable<String>) {
        val map = HashMap<String, String>(5200)
        var max = 1
        for (line in lines) {
            if (line.isBlank() || line.startsWith("#")) continue
            val tab = line.indexOf('\t')
            if (tab <= 0 || tab == line.length - 1) continue
            val key = line.substring(0, tab)
            val value = line.substring(tab + 1)
            map[key] = value
            if (key.length > max) max = key.length
        }
        maxKeyLength = max
        table = map
    }

    fun toSimplified(text: String): String {
        val map = table ?: return text
        if (text.isEmpty()) return text
        val out = StringBuilder(text.length)
        var index = 0
        while (index < text.length) {
            var matched = false
            var length = minOf(maxKeyLength, text.length - index)
            while (length >= 2) {
                val key = text.substring(index, index + length)
                val value = map[key]
                if (value != null) {
                    out.append(value)
                    index += length
                    matched = true
                    break
                }
                length--
            }
            if (!matched) {
                val single = text.substring(index, index + 1)
                out.append(map[single] ?: single)
                index++
            }
        }
        return out.toString()
    }

    /** Applies simplification and appends `// translation` lines when present. */
    fun prepare(lyric: String, translation: String, simplified: Boolean): String {
        val text = lyric.replace("\r\n", "\n")
        val body = if (simplified) toSimplified(text) else text
        val translated = if (simplified) toSimplified(translation) else translation
        if (translated.isBlank()) return body
        return mergeTranslation(body, translated)
    }

    fun mergeTranslation(original: String, translation: String): String {
        val lines = parseLrc(translation).lines
        if (lines.isEmpty()) return original
        val used = BooleanArray(lines.size)
        val out = StringBuilder(original.length * 2)
        for (raw in original.lineSequence()) {
            val line = raw.trimEnd()
            if (line.isBlank()) continue
            out.append(line).append('\n')
            val tag = leadingTimeTag(line) ?: continue
            var best = -1
            var bestDiff = 150L
            lines.forEachIndexed { index, entry ->
                if (used[index]) return@forEachIndexed
                val diff = abs(entry.timeMs - tag.second)
                if (diff <= bestDiff) {
                    best = index
                    bestDiff = diff
                }
            }
            if (best >= 0) {
                used[best] = true
                out.append(tag.first).append("// ")
                    .append(lines[best].text.trim()).append('\n')
            }
        }
        return out.toString().trimEnd()
    }

    private fun leadingTimeTag(line: String): Pair<String, Long>? {
        var rest = line.trimStart()
        while (rest.startsWith("[")) {
            val end = rest.indexOf(']')
            if (end <= 0) return null
            val tag = rest.substring(1, end)
            val millis = parseTagMillis(tag)
            if (millis != null) return "[$tag]" to millis
            rest = rest.substring(end + 1)
        }
        return null
    }

    private fun parseTagMillis(tag: String): Long? {
        val parts = tag.split(':', limit = 2)
        if (parts.size != 2) return null
        val minutes = parts[0].trim().toLongOrNull() ?: return null
        val seconds = parts[1].trim().replace(',', '.').toDoubleOrNull() ?: return null
        if (minutes < 0 || seconds < 0.0) return null
        return minutes * 60_000L + (seconds * 1000.0).roundToLong()
    }
}
