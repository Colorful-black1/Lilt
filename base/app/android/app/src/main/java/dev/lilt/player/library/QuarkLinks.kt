package dev.lilt.player.library

import org.json.JSONObject
import java.util.Base64

/**
 * Pure helpers for the optional "online Quark link" finder. None of these
 * functions perform network requests or touch Android framework classes, so
 * they run in local JVM unit tests.
 */
data class QuarkLinkInfo(
    val url: String,
    val pwd: String? = null,
)

sealed interface QuarkInputParse {
    data class Found(val info: QuarkLinkInfo) : QuarkInputParse
    data object DetailPageOnly : QuarkInputParse
    data object Unrecognized : QuarkInputParse
}

data class QuarkCandidate(
    val businessKey: String,
    val label: String,
    val subLabel: String,
)

sealed interface QuarkSearchResult {
    data class Success(val items: List<QuarkCandidate>) : QuarkSearchResult
    data class Failure(val message: String) : QuarkSearchResult
}

data class QuarkDetailLinks(
    val title: String,
    val artist: String,
    val links: List<QuarkLinkInfo>,
    val playId: String = "",
    val mp3Type: Int = 0,
)

object QuarkLinks {
    const val ORIGIN = "https://www.gequbao.com"
    const val BRIDGE_NAME = "LiltQuarkBridge"

    fun quarkSearchUrl(keyword: String): String =
        "$ORIGIN/search-fallback?keyword=${encodeQueryComponent(keyword.trim())}"

    fun parseQuarkInput(input: String): QuarkInputParse {
        val trimmed = input.trim()
        if (trimmed.isEmpty()) return QuarkInputParse.Unrecognized

        val dpIndex = trimmed.indexOf("/dp/")
        if (dpIndex >= 0) {
            val after = trimmed.substring(dpIndex + 4)
            val token = after.takeWhile { ch ->
                ch.isLetterOrDigit() && ch.code < 128 ||
                    ch in charArrayOf('+', '/', '=', '-', '_')
            }
            val decoded = decodeBase64Text(token)
            if (decoded != null) {
                val url = extractQuarkUrl(decoded)
                if (url != null) {
                    return QuarkInputParse.Found(QuarkLinkInfo(url, extractPwd(decoded)))
                }
            }
        }

        val direct = extractQuarkUrl(trimmed)
        if (direct != null) {
            return QuarkInputParse.Found(QuarkLinkInfo(direct, extractPwd(trimmed)))
        }

        if (isDetailPageUrl(trimmed)) return QuarkInputParse.DetailPageOnly
        return QuarkInputParse.Unrecognized
    }

    fun decodeShareLink(base64ShareLink: String, explicitPwd: String? = null): QuarkLinkInfo? {
        val decoded = decodeBase64Text(base64ShareLink) ?: return null
        val url = extractQuarkUrl(decoded) ?: return null
        val pwd = explicitPwd?.trim()?.takeIf { it.isNotEmpty() } ?: extractPwd(decoded)
        return QuarkLinkInfo(url, pwd)
    }

    fun parseSearchResult(body: String): QuarkSearchResult {
        val root = runCatching { JSONObject(body) }.getOrNull()
            ?: return QuarkSearchResult.Failure("Invalid response")
        if (root.optInt("code", -1) != 1) {
            val msg = root.optString("msg").takeIf { it.isNotBlank() && it != "null" }
            return QuarkSearchResult.Failure(msg ?: "code=${root.optInt("code")}")
        }
        val group = root.optJSONObject("data")?.optJSONObject("data")?.optJSONArray("1")
            ?: return QuarkSearchResult.Success(emptyList())
        val items = LinkedHashMap<String, QuarkCandidate>()
        for (index in 0 until group.length()) {
            val obj = group.optJSONObject(index) ?: continue
            val rawKey = obj.opt("business_key")
            val key = if (rawKey == null || rawKey == JSONObject.NULL) "" else rawKey.toString().trim()
            if (key.isEmpty() || !key.all { it.isLetterOrDigit() && it.code < 128 || it == '-' || it == '_' }) {
                continue
            }
            val label = cleanJsonString(obj.optString("keyword"))
            val sub = cleanJsonString(obj.optString("sub_keyword"))
            val title = label.ifBlank { sub }
            if (title.isBlank()) continue
            items.putIfAbsent(key, QuarkCandidate(key, title, sub.takeIf { it != title }.orEmpty()))
            if (items.size >= 12) break
        }
        return QuarkSearchResult.Success(items.values.toList())
    }

    /** Parses the callback value of [detailEvalJs] from `WebView.evaluateJavascript`. */
    fun parseDetailEvalResult(rawEvalValue: String?): QuarkDetailLinks? {
        val inner = unwrapJsEvalResult(rawEvalValue) ?: return null
        val obj = runCatching { JSONObject(inner) }.getOrNull() ?: return null
        val links = LinkedHashMap<String, QuarkLinkInfo>()
        val extras = obj.optJSONArray("extras")
        if (extras != null) {
            for (index in 0 until extras.length()) {
                val item = extras.optJSONObject(index) ?: continue
                val shareLink = item.optString("share_link")
                val itemPwd = item.optString("pwd").takeIf { it.isNotBlank() && it != "null" }
                val info = decodeShareLink(shareLink, itemPwd) ?: continue
                mergeLink(links, info)
            }
        }
        val recommend = obj.optString("recommend")
        if (recommend.isNotBlank() && recommend != "null") {
            decodeShareLink(recommend)?.let { mergeLink(links, it) }
        }
        return QuarkDetailLinks(
            title = cleanJsonString(obj.optString("title")),
            artist = cleanJsonString(obj.optString("artist")),
            links = links.values.toList(),
            playId = cleanJsonString(obj.optString("play_id")),
            mp3Type = obj.optInt("mp3_type", 0),
        )
    }

    fun buildSearchJs(keyword: String, reqId: String): String {
        val keywordJs = jsStringLiteral(keyword)
        val reqIdJs = jsStringLiteral(reqId)
        val bridgeJs = jsStringLiteral(BRIDGE_NAME)
        return """
            (function(){
              var reqId = $reqIdJs;
              fetch('/api/pre-s', {
                method: 'POST',
                credentials: 'same-origin',
                headers: {
                  'Content-Type': 'application/x-www-form-urlencoded; charset=UTF-8',
                  'X-Requested-With': 'XMLHttpRequest'
                },
                body: new URLSearchParams({keyword: $keywordJs}).toString()
              }).then(function(r){
                return r.text().then(function(t){ return {status: r.status, text: t}; });
              }).then(function(res){
                if (window[${bridgeJs}]) {
                  window[${bridgeJs}].postMessage(JSON.stringify({
                    reqId: reqId, kind: 'search', status: res.status,
                    body: String(res.text || '').slice(0, 200000)
                  }));
                }
              }).catch(function(err){
                if (window[${bridgeJs}]) {
                  window[${bridgeJs}].postMessage(JSON.stringify({
                    reqId: reqId, kind: 'search', status: -1, body: String(err)
                  }));
                }
              });
            })();
        """.trimIndent()
    }

    fun detailEvalJs(): String = """
        (function(){
          var a = window.appData || {};
          var list = Array.isArray(a.mp3_extra_urls) ? a.mp3_extra_urls : [];
          var extras = list.slice(0, 12).map(function(e){
            e = e || {};
            return {
              share_link: e.share_link ? String(e.share_link) : '',
              pwd: e.pwd ? String(e.pwd) : '',
              type: e.type ? String(e.type) : ''
            };
          });
          return JSON.stringify({
            title: a.mp3_title ? String(a.mp3_title) : '',
            artist: a.mp3_author ? String(a.mp3_author) : '',
            play_id: a.play_id === undefined || a.play_id === null ? '' : String(a.play_id),
            mp3_type: Number(a.mp3_type) || 0,
            extras: extras,
            recommend: a.extra_recommend_wap_url ? String(a.extra_recommend_wap_url) : ''
          });
        })();
    """.trimIndent()

    /**
     * Observes the website's own download request while the user completes its
     * normal web flow. It never calls the endpoint or starts a download itself;
     * it only reports the response/URL that the site produces so the app can
     * save the file locally.
     */
    fun buildDirectCaptureJs(): String {
        val bridgeJs = jsStringLiteral(BRIDGE_NAME)
        val dollar = "${'$'}"
        return """
            (function(){
              if (window.__liltDirectCaptureInstalled) return;
              window.__liltDirectCaptureInstalled = true;
              var bridge = window[$bridgeJs];
              function send(payload) {
                try {
                  if (window[$bridgeJs]) window[$bridgeJs].postMessage(JSON.stringify(payload));
                } catch (e) {}
              }
              function isAudioUrl(value) {
                try {
                  var u = String(value || '');
                  if (!/^https?:\/\//i.test(u)) return false;
                  return /\.(mp3|flac|m4a|m4b|aac|ogg|opus|wav)([?#]|$dollar)/i.test(u);
                } catch (e) { return false; }
              }
              function bodyText(body) {
                try {
                  if (body === undefined || body === null) return '';
                  if (typeof body === 'string') return body;
                  if (typeof URLSearchParams !== 'undefined' && body instanceof URLSearchParams) return body.toString();
                  if (typeof FormData !== 'undefined' && body instanceof FormData) {
                    var parts = [];
                    body.forEach(function(value, key) { parts.push(String(key) + '=' + String(value)); });
                    return parts.join('&');
                  }
                  return String(body);
                } catch (e) { return ''; }
              }
              function reportApi(url, status, text, requestBody) {
                try {
                  var target = String(url || '');
                  if (target.indexOf('/member/common-play-url') < 0) return;
                  send({
                    kind: 'direct',
                    status: status || 0,
                    body: String(text || '').slice(0, 20000),
                    purpose: String(requestBody || '').slice(0, 400)
                  });
                } catch (e) {}
              }
              try {
                var originalOpen = XMLHttpRequest.prototype.open;
                var originalSend = XMLHttpRequest.prototype.send;
                XMLHttpRequest.prototype.open = function(method, url) {
                  try { this.__liltUrl = String(url || ''); } catch (e) {}
                  return originalOpen.apply(this, arguments);
                };
                XMLHttpRequest.prototype.send = function(body) {
                  try { this.__liltBody = bodyText(body); } catch (e) {}
                  try {
                    var url = String(this.__liltUrl || '');
                    if (url.indexOf('/member/common-play-url') >= 0 && !this.__liltObserved) {
                      this.__liltObserved = true;
                      var xhr = this;
                      xhr.addEventListener('load', function() {
                        var text = '';
                        try { text = xhr.responseText || ''; } catch (e) {}
                        reportApi(url, xhr.status, text, xhr.__liltBody);
                      });
                    }
                  } catch (e) {}
                  return originalSend.apply(this, arguments);
                };
              } catch (e) {}
              try {
                if (window.fetch) {
                  var originalFetch = window.fetch;
                  window.fetch = function(input, init) {
                    var url = typeof input === 'string' ? input : (input && input.url) || '';
                    var body = bodyText(init && init.body);
                    var promise = originalFetch.apply(this, arguments);
                    if (String(url).indexOf('/member/common-play-url') >= 0) {
                      promise.then(function(response) {
                        try {
                          response.clone().text().then(function(text) {
                            reportApi(url, response.status, text, body);
                          }, function() {});
                        } catch (e) {}
                      }, function() {});
                    }
                    return promise;
                  };
                }
              } catch (e) {}
              try {
                var originalWindowOpen = window.open;
                window.open = function(url) {
                  try {
                    var value = String(url || '');
                    if (isAudioUrl(value)) {
                      send({ kind: 'direct_url', url: value });
                      return null;
                    }
                  } catch (e) {}
                  return originalWindowOpen.apply(this, arguments);
                };
              } catch (e) {}
              try {
                document.addEventListener('click', function(event) {
                  try {
                    var target = event.target;
                    var anchor = target && target.closest ? target.closest('a[href]') : null;
                    if (!anchor) return;
                    var href = anchor.href || anchor.getAttribute('href') || '';
                    if (anchor.hasAttribute('download') || isAudioUrl(href)) {
                      if (/^https?:\/\//i.test(href)) send({ kind: 'direct_url', url: href });
                    }
                  } catch (e) {}
                }, true);
              } catch (e) {}
            })();
        """.trimIndent()
    }

    fun isChallengeUrlOrTitle(url: String?, title: String?): Boolean {
        val u = url.orEmpty()
        val t = title.orEmpty()
        return u.contains("__cf_chl") ||
            t.contains("Just a moment", ignoreCase = true) ||
            t.contains("请稍候")
    }

    fun isSameOrigin(url: String?): Boolean {
        if (url == null) return false
        return url.startsWith("$ORIGIN/") || url == ORIGIN
    }

    fun unwrapJsEvalResult(raw: String?): String? {
        if (raw == null) return null
        val s = raw.trim()
        if (s.isEmpty() || s == "null") return null
        if (s.first() != '"') return s
        val out = StringBuilder(s.length)
        var i = 1
        while (i < s.length) {
            when (val c = s[i]) {
                '"' -> return out.toString()
                '\\' -> {
                    i++
                    if (i >= s.length) return null
                    when (val esc = s[i]) {
                        '"', '\\', '/' -> out.append(esc)
                        'b' -> out.append('\b')
                        'f' -> out.append('\u000C')
                        'n' -> out.append('\n')
                        'r' -> out.append('\r')
                        't' -> out.append('\t')
                        'u' -> {
                            if (i + 4 >= s.length) return null
                            val code = s.substring(i + 1, i + 5).toIntOrNull(16) ?: return null
                            out.append(code.toChar())
                            i += 4
                        }
                        else -> return null
                    }
                }
                else -> out.append(c)
            }
            i++
        }
        return null
    }

    internal fun decodeBase64Text(input: String): String? {
        val filtered = buildString(input.length) {
            for (c in input) {
                if (!c.isWhitespace()) append(c)
            }
        }
        val unpadded = filtered.trimEnd('=')
        val padCount = filtered.length - unpadded.length
        if (unpadded.isEmpty()) return if (filtered.isEmpty()) "" else null
        val validChars = unpadded.all { ch ->
            ch.code < 128 &&
                (ch.isLetterOrDigit() || ch == '+' || ch == '/' || ch == '-' || ch == '_')
        }
        if (!validChars) return null
        if (unpadded.length % 4 == 1) return null
        if (padCount > 0 && (unpadded.length + padCount) % 4 != 0) return null
        val normalized = unpadded.replace('-', '+').replace('_', '/')
        val padded = normalized + "=".repeat((4 - unpadded.length % 4) % 4)
        return runCatching { String(Base64.getDecoder().decode(padded), Charsets.UTF_8) }
            .getOrNull()
    }

    private fun mergeLink(map: LinkedHashMap<String, QuarkLinkInfo>, info: QuarkLinkInfo) {
        val existing = map[info.url]
        when {
            existing == null -> map[info.url] = info
            existing.pwd.isNullOrBlank() && !info.pwd.isNullOrBlank() -> map[info.url] = info
            else -> Unit
        }
    }

    private fun cleanJsonString(value: String): String =
        value.takeIf { it != "null" }?.trim().orEmpty()

    private fun isDetailPageUrl(text: String): Boolean {
        for (marker in listOf("gequbao.com/music/", "/music/")) {
            val pos = text.indexOf(marker)
            if (pos >= 0) {
                val tail = text.substring(pos + marker.length)
                if (tail.firstOrNull()?.isDigit() == true) return true
            }
        }
        return false
    }

    private fun extractQuarkUrl(text: String): String? {
        for (scheme in listOf("https://pan.quark.cn/s/", "http://pan.quark.cn/s/")) {
            val pos = text.indexOf(scheme)
            if (pos >= 0) {
                val after = text.substring(pos + scheme.length)
                val id = after.takeWhile { it.code < 128 && it.isLetterOrDigit() }
                if (id.isNotEmpty()) return "https://pan.quark.cn/s/$id"
            }
        }
        return null
    }

    private fun extractPwd(text: String): String? {
        val qPos = text.indexOf("pwd=")
        if (qPos >= 0) {
            val code = text.substring(qPos + 4).takeWhile { it.code < 128 && it.isLetterOrDigit() }
            if (code.isNotEmpty()) return code
        }
        val cPos = text.indexOf("提取码")
        if (cPos >= 0) {
            val after = text.substring(cPos + "提取码".length)
                .dropWhile { it == ':' || it == '：' || it.isWhitespace() }
            val code = after.takeWhile { it.code < 128 && it.isLetterOrDigit() }
            if (code.length >= 3) return code
        }
        return null
    }

    private fun encodeQueryComponent(value: String): String {
        val hex = "0123456789ABCDEF"
        val out = StringBuilder(value.length)
        for (byte in value.toByteArray(Charsets.UTF_8)) {
            val unsigned = byte.toInt() and 0xFF
            val safe = unsigned in 'A'.code..'Z'.code ||
                unsigned in 'a'.code..'z'.code ||
                unsigned in '0'.code..'9'.code ||
                unsigned == '-'.code || unsigned == '_'.code ||
                unsigned == '.'.code || unsigned == '~'.code
            if (safe) {
                out.append(unsigned.toChar())
            } else {
                out.append('%')
                out.append(hex[unsigned shr 4])
                out.append(hex[unsigned and 0x0F])
            }
        }
        return out.toString()
    }

    private fun jsStringLiteral(value: String): String {
        val hex = "0123456789ABCDEF"
        val out = StringBuilder(value.length + 2)
        out.append('"')
        for (c in value) {
            when (c) {
                '"' -> out.append("\\\"")
                '\\' -> out.append("\\\\")
                '\n' -> out.append("\\n")
                '\r' -> out.append("\\r")
                '\t' -> out.append("\\t")
                '\b' -> out.append("\\b")
                '\u000C' -> out.append("\\f")
                '<' -> out.append("\\u003C")
                '\u2028' -> out.append("\\u2028")
                '\u2029' -> out.append("\\u2029")
                else -> {
                    if (c.code < 0x20) {
                        val code = c.code
                        out.append("\\u00")
                        out.append(hex[(code shr 4) and 0xF])
                        out.append(hex[code and 0xF])
                    } else {
                        out.append(c)
                    }
                }
            }
        }
        out.append('"')
        return out.toString()
    }
}
