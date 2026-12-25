package dev.lilt.player.library

/**
 * Short real format tag for the R1 player quality row. Only MIME type and the
 * file extension are consulted — no sample-rate or bitrate numbers are invented.
 */
fun shortAudioFormatLabel(mime: String?, displayName: String = ""): String {
    val normalized = mime?.substringBefore(';')?.trim()?.lowercase().orEmpty()
    val fromMime = when (normalized) {
        "audio/flac", "audio/x-flac" -> "FLAC"
        "audio/mpeg", "audio/mp3" -> "MP3"
        "audio/mp4", "audio/m4a", "audio/x-m4a" -> "M4A"
        "audio/aac" -> "AAC"
        "audio/wav", "audio/x-wav", "audio/wave", "audio/vnd.wave" -> "WAV"
        "audio/ogg", "application/ogg" -> "OGG"
        "audio/opus" -> "OPUS"
        else -> null
    }
    if (fromMime != null) return fromMime

    val ext = displayName.trim().substringAfterLast('.', "")
    if (
        ext.length in 2..4 &&
        ext.all { it.isLetterOrDigit() } &&
        ext.any { it.isLetter() }
    ) {
        return ext.uppercase()
    }
    return "AUDIO"
}

/**
 * Deterministic previous / current / next window for three-line lyric previews.
 * [activeIndex] before the first timed line (-1) falls back to line 0.
 */
fun centeredTriplet(
    lines: List<String>,
    activeIndex: Int,
): Triple<String, String, String> {
    if (lines.isEmpty()) return Triple("", "", "")
    val idx = activeIndex.coerceAtLeast(0)
    return Triple(
        lines.getOrNull(idx - 1).orEmpty(),
        lines.getOrNull(idx).orEmpty(),
        lines.getOrNull(idx + 1).orEmpty(),
    )
}

/** Non-breaking placeholder so empty prev/next cells never collapse in height. */
fun previewCellText(text: String): String = if (text.isBlank()) "\u00A0" else text
