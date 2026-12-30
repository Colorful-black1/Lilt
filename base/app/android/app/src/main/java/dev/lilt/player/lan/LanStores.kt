package dev.lilt.player.lan

import android.content.Context
import androidx.core.content.edit
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

data class TrustedDevice(
    val deviceId: String,
    val name: String,
    val tokenHash: String,
    val pairedAt: Long,
)

/**
 * Small persistent idempotency ledger for LAN playback statistics. It lives in
 * SharedPreferences on purpose: the Room schema must stay unchanged.
 */
class LanLedgerStore(context: Context) {
    private val prefs = context.applicationContext
        .getSharedPreferences("lilt_lan_ledger", Context.MODE_PRIVATE)
    private val lock = Any()

    fun isEventSeen(eventId: String): Boolean = synchronized(lock) {
        if (eventId.isBlank()) return false
        val seen = readSeen()
        seen.contains(eventId)
    }

    fun markEventSeen(eventId: String) = synchronized(lock) {
        if (eventId.isBlank()) return
        val seen = readSeen()
        if (seen.contains(eventId)) return
        seen.add(eventId)
        while (seen.size > MAX_SEEN_EVENTS) seen.removeAt(0)
        prefs.edit(commit = true) { putString(KEY_SEEN, JSONArray(seen).toString()) }
    }

    fun appliedListenMs(playId: String): Long = synchronized(lock) {
        if (playId.isBlank()) return 0L
        val root = readAppliedRoot()
        root.optJSONObject(playId)?.optLong("ms", 0L)?.coerceAtLeast(0L) ?: 0L
    }

    fun setAppliedListenMs(playId: String, totalMs: Long, nowMs: Long = System.currentTimeMillis()) =
        synchronized(lock) {
            if (playId.isBlank()) return
            val root = readAppliedRoot()
            root.put(
                playId,
                JSONObject()
                    .put("ms", totalMs.coerceAtLeast(0L))
                    .put("at", nowMs),
            )
            while (root.length() > LAN_MAX_PLAY_ID_ENTRIES) {
                val oldest = root.keys().asSequence()
                    .minByOrNull { root.optJSONObject(it)?.optLong("at", 0L) ?: 0L }
                    ?: break
                root.remove(oldest)
            }
            prefs.edit(commit = true) { putString(KEY_APPLIED, root.toString()) }
        }

    fun carryMs(day: String): Long = synchronized(lock) {
        prefs.getLong("$KEY_CARRY$day", 0L).coerceIn(0L, 999L)
    }

    fun setCarryMs(day: String, remainderMs: Long) = synchronized(lock) {
        prefs.edit(commit = true) { putLong("$KEY_CARRY$day", remainderMs.coerceIn(0L, 999L)) }
    }

    private fun readSeen(): ArrayList<String> {
        val raw = prefs.getString(KEY_SEEN, null) ?: return ArrayList()
        return runCatching {
            val array = JSONArray(raw)
            ArrayList<String>(array.length()).also { list ->
                for (index in 0 until array.length()) {
                    val value = array.optString(index)
                    if (value.isNotBlank()) list.add(value)
                }
            }
        }.getOrElse { ArrayList() }
    }

    private fun readAppliedRoot(): JSONObject {
        val raw = prefs.getString(KEY_APPLIED, null) ?: return JSONObject()
        return runCatching { JSONObject(raw) }.getOrElse { JSONObject() }
    }

    private companion object {
        const val KEY_SEEN = "seen_event_ids"
        const val KEY_APPLIED = "listen_applied_ms"
        const val KEY_CARRY = "listen_carry_ms."
        const val MAX_SEEN_EVENTS = 1_500
    }
}

/** Trusted PC credentials and the phone's stable LAN identity. No Room tables. */
class LanTrustStore(context: Context) {
    private val prefs = context.applicationContext
        .getSharedPreferences("lilt_lan_share", Context.MODE_PRIVATE)
    private val lock = Any()

    fun phoneId(): String = synchronized(lock) {
        val existing = prefs.getString(KEY_PHONE_ID, null)
        if (!existing.isNullOrBlank()) return existing
        val created = UUID.randomUUID().toString()
        prefs.edit(commit = true) { putString(KEY_PHONE_ID, created) }
        created
    }

    fun devices(): List<TrustedDevice> = synchronized(lock) {
        prefs.all.keys.asSequence()
            .filter { it.startsWith(PREFIX_TRUSTED) }
            .mapNotNull { key ->
                parseDevice(key.removePrefix(PREFIX_TRUSTED), prefs.getString(key, null))
            }
            .sortedByDescending { it.pairedAt }
            .toList()
    }

    fun saveDevice(deviceId: String, name: String, deviceToken: String): TrustedDevice {
        val device = TrustedDevice(
            deviceId = deviceId,
            name = name.trim().take(80).ifBlank { "PC" },
            tokenHash = sha256Hex(deviceToken),
            pairedAt = System.currentTimeMillis(),
        )
        synchronized(lock) {
            prefs.edit(commit = true) {
                putString(
                    PREFIX_TRUSTED + deviceId,
                    JSONObject()
                        .put("name", device.name)
                        .put("hash", device.tokenHash)
                        .put("at", device.pairedAt)
                        .toString(),
                )
            }
        }
        return device
    }

    fun verify(deviceId: String, deviceToken: String): TrustedDevice? = synchronized(lock) {
        val device = parseDevice(deviceId, prefs.getString(PREFIX_TRUSTED + deviceId, null))
            ?: return null
        val candidate = sha256Hex(deviceToken)
        if (constantTimeEquals(device.tokenHash, candidate)) device else null
    }

    fun clearAll() = synchronized(lock) {
        prefs.edit(commit = true) {
            prefs.all.keys.filter { it.startsWith(PREFIX_TRUSTED) }.forEach { remove(it) }
        }
    }

    private fun parseDevice(deviceId: String, raw: String?): TrustedDevice? {
        if (raw.isNullOrBlank()) return null
        return runCatching {
            val json = JSONObject(raw)
            TrustedDevice(
                deviceId = deviceId,
                name = json.optString("name").ifBlank { "PC" },
                tokenHash = json.optString("hash"),
                pairedAt = json.optLong("at", 0L),
            )
        }.getOrNull()?.takeIf { it.tokenHash.isNotBlank() }
    }

    private fun constantTimeEquals(a: String, b: String): Boolean {
        if (a.length != b.length) return false
        var diff = 0
        for (index in a.indices) diff = diff or (a[index].code xor b[index].code)
        return diff == 0
    }

    private companion object {
        const val KEY_PHONE_ID = "phone_id"
        const val PREFIX_TRUSTED = "trusted."
    }
}
