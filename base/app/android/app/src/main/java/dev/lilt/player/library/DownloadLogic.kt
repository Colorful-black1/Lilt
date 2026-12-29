package dev.lilt.player.library

import org.json.JSONObject
import java.net.URLDecoder
import java.util.Locale

const val DEFAULT_DOWNLOAD_PATH = "Music/Lilt"

/** Where a completed direct download is stored. */
data class DownloadDestination(
    /** Persisted Storage Access Framework tree URI, or null for a primary-storage path. */
    val treeUri: String? = null,
    /** Relative path under primary storage when known (for example `Music/Lilt`). */
    val path: String = DEFAULT_DOWNLOAD_PATH,
    /** Human-readable label shown in the UI. */
    val label: String = DEFAULT_DOWNLOAD_PATH,
)

/** Parsed `com.android.externalstorage.documents` document id. */
data class ExternalStorageDoc(
    val volume: String,
    val relativePath: String,
)

/**
 * Splits an external-storage document id such as `primary:Music/Lilt` or
 * `1234-ABCD:Download` into volume and relative path. Returns null for ids
 * from providers that do not use this format.
 */
fun parseExternalStorageDocId(raw: String?): ExternalStorageDoc? {
    val value = raw?.trim().orEmpty()
    val separator = value.indexOf(':')
    if (separator <= 0) return null
    val volume = value.substring(0, separator).trim()
    if (volume.isEmpty()) return null
    val relative = value.substring(separator + 1)
        .replace('\\', '/')
        .trim('/')
    return ExternalStorageDoc(volume, relative)
}

sealed interface DirectPlayOutcome {
    data class Success(val url: String) : DirectPlayOutcome
    data class NeedsVerification(val message: String) : DirectPlayOutcome
    data class QuotaExhausted(val message: String, val reason: String) : DirectPlayOutcome
    data class Busy(val message: String) : DirectPlayOutcome
    data class Failed(val message: String) : DirectPlayOutcome
}

/**
 * Interprets the response of gequbao's own `/member/common-play-url` request.
 * The app only observes responses that the website itself requested after the
 * user clicked the site's download action.
 */
fun parseDirectPlayOutcome(body: String): DirectPlayOutcome {
    val root = runCatching { JSONObject(body) }.getOrNull()
        ?: return DirectPlayOutcome.Failed("Invalid response")
    val code = root.optInt("code", -1)
    val message = root.optString("msg").let { if (it == "null") "" else it.trim() }
    return when (code) {
        1 -> {
            val url = root.optJSONObject("data")?.optString("url").orEmpty().trim()
            if (url.startsWith("https://") || url.startsWith("http://")) {
                DirectPlayOutcome.Success(url)
            } else {
                DirectPlayOutcome.Failed(message)
            }
        }
        2, 3 -> DirectPlayOutcome.NeedsVerification(message)
        4 -> {
            val reason = root.optJSONObject("data")?.optString("reason").orEmpty()
            DirectPlayOutcome.QuotaExhausted(message, reason)
        }
        5 -> DirectPlayOutcome.Busy(message)
        else -> DirectPlayOutcome.Failed(message)
    }
}

private val AUDIO_EXTENSIONS = listOf("mp3", "flac", "m4a", "m4b", "aac", "ogg", "opus", "wav")

private fun isAudioExtension(value: String?): Boolean =
    value != null && value.lowercase(Locale.ROOT) in AUDIO_EXTENSIONS

fun looksLikeAudioUrl(url: String?): Boolean {
    val raw = url?.trim().orEmpty()
    if (raw.isEmpty()) return false
    val withoutQuery = raw.substringBefore('#').substringBefore('?')
    val tail = withoutQuery.substringAfterLast('/').substringAfterLast('.', "")
    return isAudioExtension(tail)
}

/** Cleans one filename component without dropping non-Latin characters. */
fun sanitizeDirectDownloadPart(raw: String, maxLength: Int = 80): String {
    val replaced = buildString(raw.length) {
        for (ch in raw) {
            if (ch.code < 0x20 || ch.code == 0x7F || ch in "\\/:*?\"<>|") append(' ') else append(ch)
        }
    }
    val collapsed = replaced.replace(Regex("\\s+"), " ").trim()
    return collapsed.trim('.', ' ').take(maxLength).trim().trim('.', ' ')
}

/**
 * Default downloaded filename: `Artist - Title.ext`, falling back to whichever
 * part exists. Extension is normalized to a plain lowercase audio suffix.
 */
fun buildDirectDownloadFileName(artist: String, title: String, extension: String = "mp3"): String {
    val cleanArtist = sanitizeDirectDownloadPart(artist)
    val cleanTitle = sanitizeDirectDownloadPart(title)
    val cleanExt = extension.trim().trimStart('.').lowercase(Locale.ROOT)
        .filter { it.isLetterOrDigit() }
        .take(5)
        .ifEmpty { "mp3" }
    val base = when {
        cleanArtist.isNotEmpty() && cleanTitle.isNotEmpty() &&
            !cleanArtist.equals(cleanTitle, ignoreCase = true) -> "$cleanArtist - $cleanTitle"
        cleanTitle.isNotEmpty() -> cleanTitle
        cleanArtist.isNotEmpty() -> cleanArtist
        else -> "download"
    }
    return "$base.$cleanExt"
}

/** Appends ` (1)`, ` (2)` … before the extension until the name is unused. */
fun uniqueDirectDownloadFileName(fileName: String, existingNames: Set<String>): String {
    val existing = existingNames.mapTo(mutableSetOf()) { it.lowercase(Locale.ROOT) }
    if (fileName.lowercase(Locale.ROOT) !in existing) return fileName
    val dot = fileName.lastIndexOf('.')
    val stem = if (dot > 0) fileName.substring(0, dot) else fileName
    val ext = if (dot > 0) fileName.substring(dot) else ""
    var index = 1
    while (true) {
        val candidate = "$stem ($index)$ext"
        if (candidate.lowercase(Locale.ROOT) !in existing) return candidate
        index += 1
    }
}

private fun extensionFromFileName(name: String): String? {
    val clean = name.trim().trim('"', '\'')
    if (clean.isEmpty()) return null
    val tail = clean.substringAfterLast('/').substringAfterLast('\\')
        .substringAfterLast('.', "")
        .lowercase(Locale.ROOT)
    return tail.takeIf(::isAudioExtension)
}

private fun extensionFromContentDisposition(value: String?): String? {
    val header = value?.trim().orEmpty()
    if (header.isEmpty()) return null
    val star = Regex("filename\\*\\s*=\\s*([^;]+)", RegexOption.IGNORE_CASE)
        .find(header)?.groupValues?.getOrNull(1)?.trim()?.trim('"')
    if (!star.isNullOrEmpty()) {
        val encoded = star.replaceFirst(Regex("^[A-Za-z0-9_-]+''"), "")
        val decoded = runCatching { URLDecoder.decode(encoded, "UTF-8") }.getOrDefault(encoded)
        extensionFromFileName(decoded)?.let { return it }
    }
    val plain = Regex("filename\\s*=\\s*(\"([^\"]*)\"|([^;]+))", RegexOption.IGNORE_CASE)
        .find(header) ?: return null
    val name = (plain.groupValues.getOrNull(2).orEmpty().ifEmpty { plain.groupValues.getOrNull(3).orEmpty() })
    return extensionFromFileName(name)
}

private fun extensionFromMime(mime: String?): String? {
    val clean = mime?.substringBefore(';')?.trim()?.lowercase(Locale.ROOT).orEmpty()
    return when (clean) {
        "audio/mpeg", "audio/mp3" -> "mp3"
        "audio/flac", "audio/x-flac" -> "flac"
        "audio/mp4", "audio/x-m4a", "audio/m4a" -> "m4a"
        "audio/aac" -> "aac"
        "audio/ogg", "application/ogg" -> "ogg"
        "audio/opus" -> "opus"
        "audio/wav", "audio/x-wav", "audio/wave" -> "wav"
        else -> null
    }
}

/**
 * Picks the saved suffix from the response filename, MIME type or source URL.
 * Defaults to mp3 when nothing identifies a known audio format.
 */
fun inferDownloadExtension(
    url: String?,
    mime: String?,
    contentDisposition: String? = null,
): String {
    extensionFromContentDisposition(contentDisposition)?.let { return it }
    val withoutQuery = url.orEmpty().substringBefore('#').substringBefore('?')
    val urlTail = withoutQuery.substringAfterLast('/').substringAfterLast('.', "")
    if (isAudioExtension(urlTail)) return urlTail.lowercase(Locale.ROOT)
    extensionFromMime(mime)?.let { return it }
    return "mp3"
}

fun isAudioMimeType(mime: String?): Boolean =
    mime?.substringBefore(';')?.trim()?.lowercase(Locale.ROOT)?.startsWith("audio/") == true

fun mimeTypeForExtension(extension: String): String = when (extension.lowercase(Locale.ROOT)) {
    "flac" -> "audio/flac"
    "m4a", "m4b" -> "audio/mp4"
    "aac" -> "audio/aac"
    "ogg" -> "audio/ogg"
    "opus" -> "audio/opus"
    "wav" -> "audio/wav"
    else -> "audio/mpeg"
}
