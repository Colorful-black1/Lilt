package dev.lilt.player.lan

import java.security.MessageDigest
import java.security.SecureRandom
import java.time.Instant
import java.time.ZoneId
import java.util.Locale

/** Wire protocol shared with the desktop client. Bump only on breaking changes. */
const val LAN_PROTOCOL = 1
const val LAN_HTTP_PORT = 47823
const val LAN_DISCOVERY_PORT = 47821
const val LAN_SSE_HEARTBEAT_MS = 5_000L
const val LAN_SESSION_TIMEOUT_MS = 45_000L
const val LAN_CODE_TTL_MS = 120_000L
const val LAN_MAX_CODE_ATTEMPTS = 5
const val LAN_MAX_PLAY_ID_ENTRIES = 300

private val lanRandom = SecureRandom()

fun generatePairingCode(random: SecureRandom = lanRandom): String =
    (100_000 + random.nextInt(900_000)).toString()

fun generateOpaqueToken(bytes: Int = 32): String {
    val data = ByteArray(bytes)
    lanRandom.nextBytes(data)
    return data.joinToString("") { "%02x".format(it) }
}

fun sha256Hex(value: String): String {
    val digest = MessageDigest.getInstance("SHA-256").digest(value.toByteArray(Charsets.UTF_8))
    return digest.joinToString("") { "%02x".format(it) }
}

fun normalizeDeviceToken(raw: String?): String? {
    val value = raw?.trim()?.lowercase(Locale.US).orEmpty()
    if (value.length !in 32..128) return null
    if (!value.all { it in '0'..'9' || it in 'a'..'f' }) return null
    return value
}

fun isValidDeviceId(raw: String?): Boolean {
    val value = raw?.trim().orEmpty()
    return value.length in 1..80 && value.all { it.isLetterOrDigit() || it == '-' || it == '_' || it == '.' }
}

/**
 * Cumulative listen checkpoints are idempotent: only the increase over the
 * already-applied total for a play instance is credited.
 */
fun listenDeltaMs(previousAppliedMs: Long, totalMs: Long): Long {
    val total = totalMs.coerceIn(0L, 24L * 60L * 60L * 1000L)
    return (total - previousAppliedMs.coerceAtLeast(0L)).coerceAtLeast(0L)
}

/**
 * Turns a millisecond delta into whole Room seconds plus a carried remainder,
 * so many 0.6 s / 1.2 s listens still accumulate without losing sub-second time.
 */
fun splitListenMs(carryMs: Long, deltaMs: Long): Pair<Long, Long> {
    val total = carryMs.coerceAtLeast(0L) + deltaMs.coerceAtLeast(0L)
    return (total / 1000L) to (total % 1000L)
}

fun listenDayFor(epochMs: Long, zone: ZoneId = ZoneId.systemDefault()): String =
    Instant.ofEpochMilli(epochMs.coerceAtLeast(1L)).atZone(zone).toLocalDate().toString()

fun normalizeOccurredAt(raw: Long, nowMs: Long = System.currentTimeMillis()): Long {
    // Reject obviously bogus future timestamps while still allowing an offline
    // outbox to replay old checkpoints at their original time.
    val maxFuture = nowMs + 10L * 60L * 1000L
    return when {
        raw <= 0L -> nowMs
        raw > maxFuture -> nowMs
        else -> raw
    }
}
