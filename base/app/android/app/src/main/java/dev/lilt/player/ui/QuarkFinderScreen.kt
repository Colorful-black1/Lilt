package dev.lilt.player.ui

import android.annotation.SuppressLint
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color as AndroidColor
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.annotation.Keep
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.OpenInBrowser
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.library.QuarkCandidate
import dev.lilt.player.library.QuarkInputParse
import dev.lilt.player.library.QuarkLinkInfo
import dev.lilt.player.library.QuarkLinks
import dev.lilt.player.library.QuarkSearchResult
import kotlinx.coroutines.delay
import org.json.JSONObject
import java.io.ByteArrayInputStream

private const val CACHE_TTL_MS = 10 * 60 * 1000L

@Keep
private class QuarkJsBridge(private val onMessage: (String) -> Unit) {
    @JavascriptInterface
    fun postMessage(message: String) {
        onMessage(message)
    }
}

/**
 * Finds Quark netdisk share URLs on gequbao and lets the user copy or open them
 * in Quark / a browser. Never downloads audio or writes local files.
 */
@SuppressLint("SetJavaScriptEnabled")
@Composable
fun QuarkFinderScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenPlayer: () -> Unit,
    onOpenQueues: () -> Unit,
) {
    val context = LocalContext.current
    val keyboard = LocalSoftwareKeyboardController.current
    val player by vm.player.collectAsStateWithLifecycle()
    val mainHandler = remember { Handler(Looper.getMainLooper()) }

    var query by rememberSaveable { mutableStateOf("") }
    var candidates by remember { mutableStateOf<List<QuarkCandidate>>(emptyList()) }
    var searching by remember { mutableStateOf(false) }
    var searchError by remember { mutableStateOf<String?>(null) }
    var lastSearchReqId by remember { mutableStateOf("") }
    var lastSearchKeyword by remember { mutableStateOf("") }
    var searchSeq by remember { mutableIntStateOf(0) }

    var selectedKey by remember { mutableStateOf<String?>(null) }
    var detailTitle by remember { mutableStateOf("") }
    var detailArtist by remember { mutableStateOf("") }
    var detailLinks by remember { mutableStateOf<List<QuarkLinkInfo>>(emptyList()) }
    var detailLoading by remember { mutableStateOf(false) }
    var detailError by remember { mutableStateOf<String?>(null) }
    var detailExtractingKey by remember { mutableStateOf<String?>(null) }

    var webView by remember { mutableStateOf<WebView?>(null) }
    var webReady by remember { mutableStateOf(false) }
    var challengeActive by remember { mutableStateOf(false) }
    var webExpanded by remember { mutableStateOf(true) }
    var autoExpandedWeb by remember { mutableStateOf(true) }
    var canGoBackInWeb by remember { mutableStateOf(false) }
    var queuedAction by remember { mutableStateOf<String?>(null) }

    var pasteInput by rememberSaveable { mutableStateOf("") }
    var pasteParseState by remember { mutableStateOf<QuarkInputParse?>(null) }

    val searchCache = remember { HashMap<String, Pair<Long, List<QuarkCandidate>>>() }
    val detailCache = remember { HashMap<String, Pair<Long, dev.lilt.player.library.QuarkDetailLinks>>() }

    val copyToast = t("Copied to clipboard", "已复制到剪贴板")
    val noAppMsg = t("Could not open a browser or app for this link", "未找到可打开该链接的应用")
    val searchFailedMsg = t("Search failed, please try again", "搜索失败，请稍后重试")
    val detailFailedMsg = t("Could not load Quark link for this song", "未能获取这首歌的夸克链接")
    val timeoutMsg = t("Timed out, please retry", "请求超时，请重试")
    val detailOnlyPasteMsg = t(
        "This is a song page URL. Copy the “下载歌曲” link (containing /dp/) from that page, or paste a Quark link.",
        "这是歌曲详情页地址。请在该页右键「下载歌曲」复制链接（含 /dp/），或直接粘贴夸克分享链接。",
    )
    val invalidPasteMsg = t(
        "No Quark share link found in the pasted text",
        "未能从粘贴内容中识别出夸克网盘链接",
    )

    fun openExternal(url: String) {
        val ok = runCatching {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            true
        }.getOrDefault(false)
        if (!ok) Toast.makeText(context, noAppMsg, Toast.LENGTH_SHORT).show()
    }

    fun copyText(label: String, value: String) {
        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText(label, value))
        // Android 13+ already shows the system clipboard confirmation overlay.
        if (Build.VERSION.SDK_INT < 33) {
            Toast.makeText(context, copyToast, Toast.LENGTH_SHORT).show()
        }
    }

    fun executeSearchNow(keyword: String) {
        val wv = webView ?: return
        val trimmed = keyword.trim()
        if (trimmed.isEmpty()) {
            searching = false
            return
        }
        searchSeq += 1
        val reqId = "s$searchSeq"
        lastSearchReqId = reqId
        lastSearchKeyword = trimmed
        searching = true
        searchError = null
        wv.evaluateJavascript(QuarkLinks.buildSearchJs(trimmed, reqId), null)
    }

    fun submitSearch() {
        val trimmed = query.trim()
        if (trimmed.isEmpty()) return
        keyboard?.hide()
        val cacheKey = trimmed.lowercase()
        val cached = searchCache[cacheKey]
        if (cached != null && System.currentTimeMillis() - cached.first < CACHE_TTL_MS) {
            candidates = cached.second
            searching = false
            searchError = null
            return
        }
        if (webView != null && webReady && !challengeActive) {
            executeSearchNow(trimmed)
        } else {
            queuedAction = "search:$trimmed"
            searching = true
            searchError = null
            val wv = webView
            if (!challengeActive && wv != null && !QuarkLinks.isSameOrigin(wv.url)) {
                wv.loadUrl("${QuarkLinks.ORIGIN}/")
            }
        }
    }

    fun loadDetail(key: String, force: Boolean = false) {
        val item = candidates.firstOrNull { it.businessKey == key }
        selectedKey = key
        detailTitle = item?.label.orEmpty()
        detailArtist = item?.subLabel.orEmpty()
        detailLinks = emptyList()
        detailError = null
        detailExtractingKey = null
        val cached = if (force) null else detailCache[key]?.takeIf {
            System.currentTimeMillis() - it.first < CACHE_TTL_MS
        }
        if (cached != null) {
            detailTitle = cached.second.title.ifBlank { detailTitle }
            detailArtist = cached.second.artist
            detailLinks = cached.second.links
            detailLoading = false
            return
        }
        detailLoading = true
        if (webView != null && webReady && !challengeActive) {
            webView?.loadUrl("${QuarkLinks.ORIGIN}/music/$key")
        } else {
            queuedAction = "detail:$key"
            val wv = webView
            if (!challengeActive && wv != null && !QuarkLinks.isSameOrigin(wv.url)) {
                wv.loadUrl("${QuarkLinks.ORIGIN}/")
            }
        }
    }

    // Runs whenever the site session becomes ready (initial load or after a Cloudflare challenge).
    LaunchedEffect(queuedAction, webReady, challengeActive, webView) {
        val action = queuedAction
        val wv = webView
        if (action != null && webReady && !challengeActive && wv != null) {
            queuedAction = null
            when {
                action.startsWith("search:") -> executeSearchNow(action.removePrefix("search:"))
                action.startsWith("detail:") -> {
                    val key = action.removePrefix("detail:")
                    if (selectedKey == key && detailLoading) {
                        wv.loadUrl("${QuarkLinks.ORIGIN}/music/$key")
                    }
                }
            }
        }
    }

    LaunchedEffect(searching, lastSearchReqId, queuedAction, challengeActive) {
        if (searching && !challengeActive && queuedAction == null) {
            delay(20_000)
            if (searching) {
                searching = false
                searchError = timeoutMsg
            }
        }
    }

    LaunchedEffect(detailLoading, selectedKey, challengeActive) {
        if (detailLoading && !challengeActive) {
            delay(20_000)
            if (detailLoading) {
                detailLoading = false
                detailError = timeoutMsg
            }
        }
    }

    BackHandler(enabled = webExpanded && canGoBackInWeb) {
        webView?.goBack()
    }

    DisposableEffect(Unit) {
        onDispose {
            webView?.let { wv ->
                runCatching {
                    wv.stopLoading()
                    wv.removeJavascriptInterface(QuarkLinks.BRIDGE_NAME)
                    (wv.parent as? ViewGroup)?.removeView(wv)
                    wv.destroy()
                }
            }
            webView = null
        }
    }

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        topBar = {
            AppBar(
                title = t("Online songs", "在线找歌"),
                onBack = onBack,
                actions = {
                    IconButton(onClick = { openExternal("${QuarkLinks.ORIGIN}/") }) {
                        Icon(
                            Icons.Rounded.OpenInBrowser,
                            contentDescription = t("Open gequbao in browser", "在浏览器打开歌曲宝"),
                        )
                    }
                },
            )
        },
        bottomBar = {
            PlayerQueueBar(
                vm = vm,
                state = player,
                onOpenPlayer = onOpenPlayer,
                onOpenQueues = onOpenQueues,
            )
        },
    ) { inner ->
        Column(Modifier.fillMaxSize().padding(inner)) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 6.dp),
                placeholder = { Text(t("Song name or artist", "歌名或歌手")) },
                leadingIcon = { Icon(Icons.Rounded.Search, null) },
                trailingIcon = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        if (query.isNotEmpty()) {
                            IconButton(onClick = { query = "" }) {
                                Icon(Icons.Rounded.Close, contentDescription = t("Clear", "清空"))
                            }
                        }
                        IconButton(onClick = { submitSearch() }, enabled = query.isNotBlank()) {
                            Icon(Icons.Rounded.Search, contentDescription = t("Search", "搜索"))
                        }
                    }
                },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { submitSearch() }),
            )

            val isWebVisible = webExpanded || challengeActive
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (!webReady && !challengeActive) {
                    CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp)
                    Spacer(Modifier.width(8.dp))
                }
                Text(
                    when {
                        challengeActive -> t(
                            "Complete security verification below, then links appear automatically",
                            "请在下方完成网页安全验证，通过后会自动继续",
                        )
                        webReady -> t("Connected to gequbao", "歌曲宝连接已就绪")
                        else -> t("Connecting to gequbao…", "正在连接歌曲宝…")
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = if (challengeActive) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                    modifier = Modifier.weight(1f),
                )
                if (isWebVisible) {
                    TextButton(
                        onClick = { webView?.reload() },
                        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 0.dp),
                    ) {
                        Icon(Icons.Rounded.Refresh, null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(2.dp))
                        Text(t("Reload", "刷新"), style = MaterialTheme.typography.bodySmall)
                    }
                }
                if (!challengeActive) {
                    TextButton(
                        onClick = {
                            val next = !webExpanded
                            webExpanded = next
                            if (!next) autoExpandedWeb = false
                        },
                        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 0.dp),
                    ) {
                        Text(
                            if (webExpanded) t("Hide web", "收起网页") else t("Show web", "展开网页"),
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }

            Box(
                modifier = Modifier
                    .padding(
                        horizontal = if (isWebVisible) 16.dp else 0.dp,
                        vertical = if (isWebVisible) 4.dp else 0.dp,
                    )
                    .fillMaxWidth()
                    .height(if (isWebVisible) 380.dp else 1.dp)
                    .alpha(if (isWebVisible) 1f else 0f)
                    .then(
                        if (isWebVisible) Modifier.clip(RoundedCornerShape(12.dp)) else Modifier,
                    ),
            ) {
                AndroidView(
                    modifier = Modifier.fillMaxSize(),
                    update = { container ->
                        container.importantForAccessibility = if (isWebVisible) {
                            View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
                        } else {
                            View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                        }
                    },
                    factory = { ctx ->
                        val container = FrameLayout(ctx).apply {
                            importantForAccessibility = if (isWebVisible) {
                                View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
                            } else {
                                View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                            }
                            setBackgroundColor(AndroidColor.TRANSPARENT)
                        }
                        val wv = WebView(ctx)
                        wv.setBackgroundColor(AndroidColor.TRANSPARENT)
                        val bridgeHandlerRef = arrayOfNulls<(String) -> Unit>(1)
                        wv.settings.apply {
                            javaScriptEnabled = true
                            domStorageEnabled = true
                            mediaPlaybackRequiresUserGesture = true
                            builtInZoomControls = true
                            displayZoomControls = false
                        }
                        wv.addJavascriptInterface(
                            QuarkJsBridge { message ->
                                if (message.length <= 250_000) {
                                    mainHandler.post { bridgeHandlerRef[0]?.invoke(message) }
                                }
                            },
                            QuarkLinks.BRIDGE_NAME,
                        )
                        bridgeHandlerRef[0] = { message ->
                            val json = runCatching { JSONObject(message) }.getOrNull()
                            if (json != null && json.optString("kind") == "search") {
                                val reqId = json.optString("reqId")
                                if (reqId == lastSearchReqId) {
                                    val status = json.optInt("status", -1)
                                    val body = json.optString("body")
                                    val parsed = QuarkLinks.parseSearchResult(body)
                                    when {
                                        status == 200 && parsed is QuarkSearchResult.Success -> {
                                            val items = parsed.items
                                            searchCache[lastSearchKeyword.lowercase()] =
                                                System.currentTimeMillis() to items
                                            candidates = items
                                            searching = false
                                            searchError = null
                                        }
                                        status == 403 || body.contains("Just a moment") -> {
                                            // Session clearance expired; reload home so the challenge UI shows.
                                            searching = true
                                            queuedAction = query.trim().takeIf { it.isNotEmpty() }
                                                ?.let { "search:$it" }
                                            webReady = false
                                            wv.loadUrl("${QuarkLinks.ORIGIN}/")
                                        }
                                        else -> {
                                            searching = false
                                            searchError = searchFailedMsg
                                        }
                                    }
                                }
                            }
                        }
                        wv.webViewClient = object : WebViewClient() {
                            override fun shouldInterceptRequest(
                                view: WebView,
                                request: WebResourceRequest,
                            ): WebResourceResponse? {
                                val path = request.url?.path.orEmpty().lowercase()
                                if (
                                    path.endsWith(".mp3") ||
                                    path.endsWith(".flac") ||
                                    path.endsWith(".m4a") ||
                                    path.contains("/trackmedia/")
                                ) {
                                    return WebResourceResponse(
                                        "audio/mpeg",
                                        "utf-8",
                                        ByteArrayInputStream(ByteArray(0)),
                                    )
                                }
                                return super.shouldInterceptRequest(view, request)
                            }

                            override fun shouldOverrideUrlLoading(
                                view: WebView,
                                request: WebResourceRequest,
                            ): Boolean {
                                val url = request.url?.toString().orEmpty()
                                if (QuarkLinks.isSameOrigin(url)) return false
                                openExternal(url)
                                return true
                            }

                            override fun onPageStarted(
                                view: WebView,
                                url: String?,
                                favicon: Bitmap?,
                            ) {
                                super.onPageStarted(view, url, favicon)
                                if (url?.contains("/music/") == true) detailExtractingKey = null
                                canGoBackInWeb = view.canGoBack()
                                if (QuarkLinks.isChallengeUrlOrTitle(url, view.title)) {
                                    challengeActive = true
                                    webReady = false
                                    autoExpandedWeb = true
                                    webExpanded = true
                                }
                            }

                            override fun onPageFinished(view: WebView, url: String?) {
                                super.onPageFinished(view, url)
                                val loadedUrl = url ?: view.url
                                val challenge = QuarkLinks.isChallengeUrlOrTitle(
                                    loadedUrl,
                                    view.title,
                                )
                                val ready = !challenge && QuarkLinks.isSameOrigin(loadedUrl)
                                challengeActive = challenge
                                webReady = ready
                                canGoBackInWeb = view.canGoBack()
                                if (challenge) {
                                    if (!autoExpandedWeb) {
                                        autoExpandedWeb = true
                                    }
                                    webExpanded = true
                                } else if (ready && autoExpandedWeb) {
                                    webExpanded = false
                                    autoExpandedWeb = false
                                }

                                val currentKey = selectedKey
                                if (
                                    detailLoading &&
                                    currentKey != null &&
                                    ready &&
                                    Uri.parse(loadedUrl).path == "/music/$currentKey" &&
                                    detailExtractingKey != currentKey
                                ) {
                                    detailExtractingKey = currentKey
                                    view.evaluateJavascript(QuarkLinks.detailEvalJs()) { raw ->
                                        if (selectedKey == currentKey) {
                                            detailExtractingKey = null
                                            detailLoading = false
                                            val parsed = QuarkLinks.parseDetailEvalResult(raw)
                                            if (parsed != null) {
                                                detailTitle = parsed.title.ifBlank { detailTitle }
                                                detailArtist = parsed.artist
                                                detailLinks = parsed.links
                                                detailError = null
                                                detailCache[currentKey] =
                                                    System.currentTimeMillis() to parsed
                                            } else {
                                                detailError = detailFailedMsg
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        container.addView(
                            wv,
                            FrameLayout.LayoutParams(
                                ViewGroup.LayoutParams.MATCH_PARENT,
                                ViewGroup.LayoutParams.MATCH_PARENT,
                            ),
                        )
                        wv.loadUrl("${QuarkLinks.ORIGIN}/")
                        webView = wv
                        container
                    },
                )
            }

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
            ) {
                if (searching && candidates.isEmpty()) {
                    item(key = "searching") {
                        Row(
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(18.dp),
                                strokeWidth = 2.dp,
                            )
                            Spacer(Modifier.width(10.dp))
                            Text(
                                t("Searching…", "正在搜索…"),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                if (searchError != null) {
                    item(key = "search-error") {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 18.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                searchError.orEmpty(),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.error,
                                modifier = Modifier.weight(1f),
                            )
                            TextButton(onClick = { submitSearch() }) { Text(t("Retry", "重试")) }
                        }
                    }
                }
                if (candidates.isNotEmpty()) {
                    item(key = "results-title") {
                        SectionTitle(
                            text = t("Song matches (tap for Quark link)", "歌曲匹配（点击获取夸克链接）"),
                            trailing = if (searching) {
                                {
                                    CircularProgressIndicator(
                                        modifier = Modifier.size(14.dp),
                                        strokeWidth = 2.dp,
                                    )
                                }
                            } else {
                                null
                            },
                        )
                    }
                    items(candidates, key = { it.businessKey }) { item ->
                        val selected = selectedKey == item.businessKey
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(
                                    if (selected) {
                                        MaterialTheme.colorScheme.primary.copy(alpha = 0.08f)
                                    } else {
                                        androidx.compose.ui.graphics.Color.Transparent
                                    },
                                )
                                .clickable {
                                    keyboard?.hide()
                                    loadDetail(item.businessKey)
                                }
                                .padding(horizontal = 18.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(
                                    item.label,
                                    style = MaterialTheme.typography.bodyLarge,
                                    fontWeight = FontWeight.Medium,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                if (item.subLabel.isNotBlank()) {
                                    Text(
                                        item.subLabel,
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                            Icon(
                                Icons.Rounded.ChevronRight,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                } else if (!searching && searchError == null && query.isBlank()) {
                    item(key = "intro") {
                        Text(
                            t(
                                "Enter a song name above to find its Quark share link, or paste a download link below to decode it locally.",
                                "在上方输入歌名搜索夸克网盘分享链接，或在下方粘贴下载链接直接本地解码。",
                            ),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 8.dp),
                        )
                    }
                } else if (!searching && searchError == null && query.isNotBlank()) {
                    item(key = "empty-results") {
                        Row(
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                t("No matching suggestions", "没有找到匹配的歌曲"),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                            TextButton(onClick = {
                                openExternal(QuarkLinks.quarkSearchUrl(query))
                            }) {
                                Text(t("Open in browser", "浏览器搜索"))
                            }
                        }
                    }
                }

                val currentSelected = selectedKey
                if (currentSelected != null) {
                    item(key = "detail-header") {
                        SectionTitle(
                            text = t("Quark share", "夸克网盘分享"),
                            trailing = {
                                TextButton(
                                    onClick = {
                                        openExternal("${QuarkLinks.ORIGIN}/music/$currentSelected")
                                    },
                                ) {
                                    Text(t("Song page", "歌曲网页"))
                                }
                            },
                        )
                    }
                    when {
                        detailLoading -> item(key = "detail-loading") {
                            Row(
                                modifier = Modifier.padding(horizontal = 18.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(18.dp),
                                    strokeWidth = 2.dp,
                                )
                                Spacer(Modifier.width(10.dp))
                                Text(
                                    t("Fetching Quark link…", "正在获取夸克链接…"),
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                        detailError != null -> item(key = "detail-error") {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 18.dp, vertical = 4.dp),
                            ) {
                                Text(
                                    detailError.orEmpty(),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.error,
                                )
                                TextButton(
                                    onClick = { loadDetail(currentSelected, force = true) },
                                ) {
                                    Text(t("Retry", "重试"))
                                }
                            }
                        }
                        detailLinks.isEmpty() -> item(key = "detail-empty") {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 18.dp, vertical = 6.dp),
                            ) {
                                Text(
                                    t("This song has no Quark share link", "该曲暂无夸克网盘分享链接"),
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Spacer(Modifier.height(4.dp))
                                OutlinedButton(
                                    onClick = {
                                        openExternal("${QuarkLinks.ORIGIN}/music/$currentSelected")
                                    },
                                ) {
                                    Text(t("Open song page in browser", "在浏览器打开歌曲页"))
                                }
                            }
                        }
                        else -> items(
                            items = detailLinks,
                            key = { info -> "link-${info.url}" },
                        ) { info ->
                            val index = detailLinks.indexOf(info)
                            Box(modifier = Modifier.padding(bottom = 8.dp)) {
                                QuarkLinkResultCard(
                                    info = info,
                                    title = if (index == 0) detailTitle else null,
                                    artist = if (index == 0) detailArtist else null,
                                    onCopy = { value -> copyText("quark", value) },
                                    onOpen = { url -> openExternal(url) },
                                )
                            }
                        }
                    }
                }

                item(key = "paste-header") {
                    Spacer(Modifier.height(10.dp))
                    SectionTitle(text = t("Decode pasted link", "粘贴链接本地解码"))
                }
                item(key = "paste-input") {
                    OutlinedTextField(
                        value = pasteInput,
                        onValueChange = { value ->
                            pasteInput = value
                            pasteParseState = if (value.isBlank()) {
                                null
                            } else {
                                QuarkLinks.parseQuarkInput(value)
                            }
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp),
                        placeholder = {
                            Text("https://www.gequbao.com/dp/… 或 https://pan.quark.cn/s/…")
                        },
                        trailingIcon = if (pasteInput.isNotEmpty()) {
                            {
                                IconButton(onClick = {
                                    pasteInput = ""
                                    pasteParseState = null
                                }) {
                                    Icon(
                                        Icons.Rounded.Close,
                                        contentDescription = t("Clear", "清空"),
                                    )
                                }
                            }
                        } else {
                            null
                        },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { keyboard?.hide() }),
                    )
                    when (val state = pasteParseState) {
                        QuarkInputParse.DetailPageOnly -> Text(
                            detailOnlyPasteMsg,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 6.dp),
                        )
                        QuarkInputParse.Unrecognized -> Text(
                            invalidPasteMsg,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.error,
                            modifier = Modifier.padding(horizontal = 18.dp, vertical = 6.dp),
                        )
                        is QuarkInputParse.Found -> Box(
                            modifier = Modifier.padding(top = 10.dp),
                        ) {
                            QuarkLinkResultCard(
                                info = state.info,
                                title = null,
                                artist = null,
                                onCopy = { value -> copyText("quark", value) },
                                onOpen = { url -> openExternal(url) },
                            )
                        }
                        null -> Unit
                    }
                }

                item(key = "footer-note") {
                    Text(
                        t(
                            "Links come from gequbao (third-party site). Download only music you have the right to access.",
                            "链接来自第三方网站歌曲宝（gequbao），请仅下载和使用自己有版权或已获授权的音乐。",
                        ),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.75f),
                        modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun QuarkLinkResultCard(
    info: QuarkLinkInfo,
    title: String?,
    artist: String?,
    onCopy: (String) -> Unit,
    onOpen: (String) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surface)
            .padding(14.dp),
    ) {
        if (!title.isNullOrBlank()) {
            Text(
                title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
        }
        if (!artist.isNullOrBlank()) {
            Text(
                artist,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (!title.isNullOrBlank() || !artist.isNullOrBlank()) {
            Spacer(Modifier.height(8.dp))
        }
        SelectionContainer {
            Text(
                info.url,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.primary,
                fontWeight = FontWeight.Medium,
            )
        }
        val pwd = info.pwd
        if (!pwd.isNullOrBlank()) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    "${t("Extraction code: ", "提取码：")}$pwd",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.weight(1f),
                )
                TextButton(onClick = { onCopy(pwd) }) {
                    Text(t("Copy code", "复制提取码"), style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        Spacer(Modifier.height(10.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(
                onClick = { onCopy(info.url) },
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
                modifier = Modifier.heightIn(min = 38.dp),
            ) {
                Text(t("Copy link", "复制链接"))
            }
            OutlinedButton(
                onClick = { onOpen(info.url) },
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
                modifier = Modifier.heightIn(min = 38.dp),
            ) {
                Text(t("Open", "打开"))
            }
        }
    }
}
