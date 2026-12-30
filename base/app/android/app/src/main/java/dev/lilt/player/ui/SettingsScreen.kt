package dev.lilt.player.ui

import android.app.NotificationManager
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Paint as AndroidPaint
import android.graphics.Typeface
import android.graphics.Color as AndroidColor
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.EqUiState
import dev.lilt.player.LiltViewModel
import dev.lilt.player.LockScreenActivity
import dev.lilt.player.UpdateUiState
import dev.lilt.player.data.BackupPreview
import dev.lilt.player.data.ScanState
import dev.lilt.player.data.UpdateChecker
import dev.lilt.player.library.DEFAULT_FLOATING_PLAYED_COLOR
import dev.lilt.player.library.DEFAULT_FLOATING_UNPLAYED_COLOR
import dev.lilt.player.library.FLOATING_WIDTH_MAX_DP
import dev.lilt.player.library.FLOATING_WIDTH_MIN_DP
import dev.lilt.player.library.R1_SETTINGS_CAT_IDS
import dev.lilt.player.library.normalizeR1SettingsCat
import dev.lilt.player.library.r1SettingsCatTitle
import dev.lilt.player.library.settingsTextMatches
import dev.lilt.player.widget.LiltWidgetProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.round
import kotlin.math.roundToInt

private class R1SettingItemSpec(
    val id: String,
    val title: String,
    val subtitle: String,
    val searchExtra: String = "",
    val content: @Composable () -> Unit,
)

private class R1SettingGroupSpec(
    val id: String,
    val title: String,
    val items: List<R1SettingItemSpec>,
)

private class R1SettingsSnapshot(
    val theme: String,
    val accent: String,
    val themePack: String,
    val customThemeImage: String?,
    val language: String,
    val includeOnly: Boolean,
    val queueConflict: String,
    val rememberPositions: Boolean,
    val previousAlways: Boolean,
    val minPlayPercent: Int,
    val fadeIn: Int,
    val fadeOut: Int,
    val visualizer: Boolean,
    val lyricsFontSize: Float,
    val lyricsOpacity: Float,
    val onlineLyrics: Boolean,
    val lyricsProvider: String,
    val lyricsSimplified: Boolean,
    val lyricsTranslation: Boolean,
    val lyricsCacheStatus: String,
    val floatingLyrics: Boolean,
    val floatingLocked: Boolean,
    val floatingFontSize: Float,
    val floatingWidthDp: Int,
    val floatingPlayedColor: Int?,
    val floatingUnplayedColor: Int?,
    val lockScreenPlayer: Boolean,
    val removedSongCount: Int,
    val eq: EqUiState,
    val scan: ScanState,
    val songsCount: Int,
    val allSongsCount: Int,
    val excludedRuleCount: Int,
    val includedRuleCount: Int,
    val missingCount: Int,
    val update: UpdateUiState,
    val appVersionName: String,
    val overlayAllowed: Boolean,
    val notificationsEnabled: Boolean,
    val backupBusy: Boolean,
    val onOpenRules: () -> Unit,
    val onOpenMissingFiles: () -> Unit,
    val onOpenDuplicates: () -> Unit,
    val onOpenEqualizer: () -> Unit,
    val onOpenLanShare: () -> Unit,
    val onPickWallpaper: () -> Unit,
    val onExportBackup: () -> Unit,
    val onRestoreBackupClick: () -> Unit,
    val onPickFloatingColor: (String) -> Unit,
    val onRefreshOverlayPermission: () -> Boolean,
    val onRequestOverlayPermission: () -> Unit,
    val onOpenNotificationSettings: () -> Unit,
    val onLaunchLockPreview: () -> Unit,
    val onPinWidget: (String) -> Unit,
    val onOpenReleaseUrl: (String) -> Unit,
)

@Suppress("UNUSED_PARAMETER")
@Composable
fun SettingsScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenRules: () -> Unit,
    onOpenMissingFiles: () -> Unit,
    onOpenDuplicates: () -> Unit,
    onOpenAbout: () -> Unit,
    onOpenEqualizer: () -> Unit,
    onOpenLanShare: () -> Unit = {},
    initialCategory: String? = null,
) {
    val theme by vm.theme.collectAsStateWithLifecycle()
    val accent by vm.accent.collectAsStateWithLifecycle()
    val themePack by vm.themePack.collectAsStateWithLifecycle()
    val customThemeImage by vm.customThemeImage.collectAsStateWithLifecycle()
    val language by vm.language.collectAsStateWithLifecycle()
    val includeOnly by vm.includeOnly.collectAsStateWithLifecycle()
    val conflict by vm.queueConflict.collectAsStateWithLifecycle()
    val rememberPositions by vm.rememberQueuePositions.collectAsStateWithLifecycle()
    val previousAlways by vm.previousAlways.collectAsStateWithLifecycle()
    val minPlayPercent by vm.minPlayPercent.collectAsStateWithLifecycle()
    val fadeIn by vm.fadeInMs.collectAsStateWithLifecycle()
    val fadeOut by vm.fadeOutMs.collectAsStateWithLifecycle()
    val lyricsFontSize by vm.lyricsFontSize.collectAsStateWithLifecycle()
    val lyricsOpacity by vm.lyricsOpacity.collectAsStateWithLifecycle()
    val visualizer by vm.visualizer.collectAsStateWithLifecycle()
    val floatingLyrics by vm.floatingLyrics.collectAsStateWithLifecycle()
    val floatingLocked by vm.floatingLyricsLocked.collectAsStateWithLifecycle()
    val floatingFontSize by vm.floatingFontSize.collectAsStateWithLifecycle()
    val floatingWidthDp by vm.floatingWidthDp.collectAsStateWithLifecycle()
    val floatingPlayedColor by vm.floatingPlayedColor.collectAsStateWithLifecycle()
    val floatingUnplayedColor by vm.floatingUnplayedColor.collectAsStateWithLifecycle()
    val lockScreenPlayer by vm.lockScreenPlayer.collectAsStateWithLifecycle()
    val onlineLyrics by vm.onlineLyrics.collectAsStateWithLifecycle()
    val lyricsProvider by vm.lyricsProvider.collectAsStateWithLifecycle()
    val lyricsSimplified by vm.lyricsSimplified.collectAsStateWithLifecycle()
    val lyricsTranslation by vm.lyricsTranslation.collectAsStateWithLifecycle()
    val lyricsCacheStatus by vm.lyricsCacheStatus.collectAsStateWithLifecycle()
    val scan by vm.scanState.collectAsStateWithLifecycle()
    val songs by vm.songs.collectAsStateWithLifecycle()
    val allSongs by vm.allSongs.collectAsStateWithLifecycle()
    val rules by vm.rules.collectAsStateWithLifecycle()
    val missingFiles by vm.missingFiles.collectAsStateWithLifecycle()
    val removedSongCount by vm.removedSongCount.collectAsStateWithLifecycle()
    val update by vm.updateState.collectAsStateWithLifecycle()
    val eq by vm.eq.collectAsStateWithLifecycle()

    val context = LocalContext.current
    val colorScheme = MaterialTheme.colorScheme
    val isChinese = LocalLanguage.current == "zh"
    val effectivePlayedColor = floatingPlayedColor ?: DEFAULT_FLOATING_PLAYED_COLOR
    val effectiveUnplayedColor = floatingUnplayedColor ?: DEFAULT_FLOATING_UNPLAYED_COLOR

    var selectedCat by rememberSaveable { mutableStateOf(normalizeR1SettingsCat(initialCategory)) }
    var query by rememberSaveable { mutableStateOf("") }
    var colorTarget by remember { mutableStateOf<String?>(null) }
    var overlayAllowed by remember { mutableStateOf(Settings.canDrawOverlays(context)) }
    var notificationsEnabled by remember {
        mutableStateOf(readNotificationsEnabled(context))
    }

    val lifecycleOwner = LocalLifecycleOwner.current
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                overlayAllowed = Settings.canDrawOverlays(context)
                notificationsEnabled = readNotificationsEnabled(context)
                vm.refreshFloatingOverlay()
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    LaunchedEffect(Unit) { vm.refreshMissingFiles() }

    BackHandler(enabled = query.isNotEmpty()) { query = "" }

    // Wallpaper picker & copy helper (same flow as pre-R1 SettingsScreen).
    val wallpaperPicker = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        if (uri != null) {
            val saved = copyCustomWallpaper(context, uri)
            if (saved != null) {
                vm.setCustomThemeImage(saved)
                vm.setThemePack("custom")
            }
        }
    }

    // Real backup export / restore-preview launchers.
    val backupScope = rememberCoroutineScope()
    var backupBusy by remember { mutableStateOf(false) }
    var pendingRestore by remember { mutableStateOf<Pair<String, BackupPreview>?>(null) }
    val backupExportedText = t("Backup exported.", "备份已导出。")
    val exportFailedText = t("Export failed.", "导出失败。")
    val notBackupText = t("This is not a Lilt backup.", "这不是 Lilt 备份文件。")
    val restoreFailedText = t("Restore failed.", "恢复失败。")
    val referencesMissingText = t("references were not found.", "个引用未找到。")
    val backupRestoredText = t("Backup restored: ", "备份已恢复：")
    val createBackup = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        backupScope.launch {
            backupBusy = true
            val result = runCatching {
                val text = withContext(Dispatchers.IO) { vm.exportBackup() }
                withContext(Dispatchers.IO) {
                    context.contentResolver.openOutputStream(uri)?.use { stream ->
                        stream.write(text.toByteArray(Charsets.UTF_8))
                    } ?: error("Could not open the selected file.")
                }
            }
            backupBusy = false
            Toast.makeText(
                context,
                if (result.isSuccess) {
                    backupExportedText
                } else {
                    result.exceptionOrNull()?.message ?: exportFailedText
                },
                Toast.LENGTH_LONG,
            ).show()
        }
    }
    val openBackup = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        backupScope.launch {
            backupBusy = true
            val result = runCatching {
                val text = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText() }
                        ?: error("Could not read the selected file.")
                }
                text to withContext(Dispatchers.IO) { vm.previewBackup(text) }
            }
            backupBusy = false
            result.onSuccess { pendingRestore = it }
                .onFailure {
                    Toast.makeText(
                        context,
                        it.message ?: notBackupText,
                        Toast.LENGTH_LONG,
                    ).show()
                }
        }
    }

    fun countText(count: Int, one: String, many: String, zh: String): String =
        "$count " + if (isChinese) zh else if (count == 1) one else many

    val appVersionName = remember {
        runCatching {
            context.packageManager.getPackageInfo(context.packageName, 0).versionName
        }.getOrNull().orEmpty().ifBlank { "0.4.0" }
    }

    val snapshot = R1SettingsSnapshot(
        theme = theme,
        accent = accent,
        themePack = themePack,
        customThemeImage = customThemeImage,
        language = language,
        includeOnly = includeOnly,
        queueConflict = conflict,
        rememberPositions = rememberPositions,
        previousAlways = previousAlways,
        minPlayPercent = minPlayPercent,
        fadeIn = fadeIn,
        fadeOut = fadeOut,
        visualizer = visualizer,
        lyricsFontSize = lyricsFontSize,
        lyricsOpacity = lyricsOpacity,
        onlineLyrics = onlineLyrics,
        lyricsProvider = lyricsProvider,
        lyricsSimplified = lyricsSimplified,
        lyricsTranslation = lyricsTranslation,
        lyricsCacheStatus = lyricsCacheStatus,
        floatingLyrics = floatingLyrics,
        floatingLocked = floatingLocked,
        floatingFontSize = floatingFontSize,
        floatingWidthDp = floatingWidthDp,
        floatingPlayedColor = floatingPlayedColor,
        floatingUnplayedColor = floatingUnplayedColor,
        lockScreenPlayer = lockScreenPlayer,
        removedSongCount = removedSongCount,
        eq = eq,
        scan = scan,
        songsCount = songs.size,
        allSongsCount = allSongs.size,
        excludedRuleCount = rules.count { it.kind == "exclude" },
        includedRuleCount = rules.count { it.kind == "include" },
        missingCount = missingFiles.size,
        update = update,
        appVersionName = appVersionName,
        overlayAllowed = overlayAllowed,
        notificationsEnabled = notificationsEnabled,
        backupBusy = backupBusy,
        onOpenRules = onOpenRules,
        onOpenMissingFiles = onOpenMissingFiles,
        onOpenDuplicates = onOpenDuplicates,
        onOpenEqualizer = onOpenEqualizer,
        onOpenLanShare = onOpenLanShare,
        onPickWallpaper = { wallpaperPicker.launch("image/*") },
        onExportBackup = {
            if (!backupBusy) {
                val stamp = SimpleDateFormat("yyyyMMdd-HHmm", Locale.US).format(Date())
                createBackup.launch("lilt-backup-$stamp.json")
            }
        },
        onRestoreBackupClick = {
            if (!backupBusy) openBackup.launch(arrayOf("*/*"))
        },
        onPickFloatingColor = { target -> colorTarget = target },
        onRefreshOverlayPermission = {
            Settings.canDrawOverlays(context).also { overlayAllowed = it }
        },
        onRequestOverlayPermission = { requestOverlayPermission(context) },
        onOpenNotificationSettings = { openAppNotificationSettings(context) },
        onLaunchLockPreview = {
            context.startActivity(
                Intent(context, LockScreenActivity::class.java).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    putExtra(LockScreenActivity.EXTRA_PREVIEW, true)
                },
            )
        },
        onPinWidget = { unavailable -> requestWidgetPin(context, unavailable) },
        onOpenReleaseUrl = { url ->
            runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
        },
    )

    val contentScroll = rememberScrollState()

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        containerColor = colorScheme.background,
        bottomBar = {},
        topBar = {
            AppBar(
                title = t("Settings", "设置"),
                onBack = onBack,
                containerColor = colorScheme.background,
            )
        },
    ) { innerPad ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPad)
                .background(colorScheme.background),
        ) {
            // 1. Search bar
            Surface(
                shape = RoundedCornerShape(22.dp),
                color = colorScheme.surfaceVariant,
                modifier = Modifier
                    .padding(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 4.dp)
                    .fillMaxWidth()
                    .height(44.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        Icons.Rounded.Search,
                        contentDescription = null,
                        tint = colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(8.dp))
                    Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        BasicTextField(
                            value = query,
                            onValueChange = { query = it },
                            singleLine = true,
                            textStyle = TextStyle(color = colorScheme.onSurface, fontSize = 14.sp),
                            cursorBrush = SolidColor(colorScheme.primary),
                            modifier = Modifier.fillMaxWidth(),
                        )
                        if (query.isEmpty()) {
                            Text(
                                t("Search all settings…", "搜索全部设置项…"),
                                color = colorScheme.onSurfaceVariant,
                                fontSize = 13.5.sp,
                            )
                        }
                    }
                    if (query.isNotEmpty()) {
                        Box(
                            modifier = Modifier
                                .size(28.dp)
                                .clip(CircleShape)
                                .clickable { query = "" },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                Icons.Rounded.Close,
                                contentDescription = t("Clear search", "清除搜索"),
                                tint = colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(15.dp),
                            )
                        }
                    }
                }
            }

            // 2. Category capsules
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(7.dp),
            ) {
                R1_SETTINGS_CAT_IDS.forEach { id ->
                    ChoicePill(
                        label = r1SettingsCatTitle(id, isChinese),
                        selected = selectedCat == id && query.isBlank(),
                    ) {
                        selectedCat = id
                        query = ""
                    }
                }
            }

            // 3. Grouped content (selected category, or cross-category search results)
            val renderableGroups: List<R1SettingGroupSpec> = if (query.isBlank()) {
                r1GroupsForCategory(normalizeR1SettingsCat(selectedCat), vm, snapshot)
            } else {
                val results = ArrayList<R1SettingGroupSpec>()
                R1_SETTINGS_CAT_IDS.forEach { catId ->
                    val matchedItems = ArrayList<R1SettingItemSpec>()
                    r1GroupsForCategory(catId, vm, snapshot).forEach { group ->
                        group.items.forEach { item ->
                            if (settingsTextMatches(query, item.title, item.subtitle, item.searchExtra)) {
                                matchedItems.add(item)
                            }
                        }
                    }
                    if (matchedItems.isNotEmpty()) {
                        val header = "${r1SettingsCatTitle(catId, isChinese)} · ${t("matches", "匹配项")}"
                        results.add(
                            R1SettingGroupSpec(
                                id = "search_$catId",
                                title = header,
                                items = matchedItems,
                            ),
                        )
                    }
                }
                results
            }

            LaunchedEffect(selectedCat) {
                if (query.isBlank()) contentScroll.scrollTo(0)
            }

            Column(
                modifier = Modifier
                    .weight(1f)
                    .verticalScroll(contentScroll)
                    .padding(bottom = 20.dp),
            ) {
                if (renderableGroups.isEmpty()) {
                    SettingsCard(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 6.dp),
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp, vertical = 30.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text(
                                t("No settings match", "没有匹配的设置项"),
                                fontSize = 13.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = colorScheme.onSurface,
                            )
                            Spacer(Modifier.height(6.dp))
                            Text(
                                query,
                                fontSize = 12.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                } else {
                    renderableGroups.forEach { group ->
                        key(group.id) {
                            SettingsCard(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp, vertical = 6.dp),
                            ) {
                                Text(
                                    text = group.title,
                                    fontSize = 12.sp,
                                    lineHeight = 16.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = colorScheme.primary,
                                    modifier = Modifier.padding(
                                        start = 16.dp,
                                        end = 16.dp,
                                        top = 10.dp,
                                        bottom = 4.dp,
                                    ),
                                )
                                group.items.forEachIndexed { index, item ->
                                    key(item.id) { item.content() }
                                    if (index < group.items.lastIndex) {
                                        HorizontalDivider(
                                            color = colorScheme.outlineVariant.copy(alpha = 0.65f),
                                            thickness = 0.5.dp,
                                            modifier = Modifier.padding(start = 16.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Restore confirmation dialog (exact pre-R1 flow and count fields).
    pendingRestore?.let { (text, preview) ->
        AlertDialog(
            onDismissRequest = { if (!backupBusy) pendingRestore = null },
            title = { Text(t("Restore this backup?", "恢复此备份？")) },
            text = {
                Text(
                    t(
                        "This replaces playlists, queues, favourites, listening time, history, lyrics, bookmarks, tags and settings on this phone. Audio files are not changed.",
                        "这会替换本机的歌单、队列、收藏、听歌时长、历史、歌词、书签、标签和设置；音频文件不会被修改。",
                    ) + "\n\n" + t(
                        "Backup contains: ",
                        "备份包含：",
                    ) + countText(preview.playlists, "playlist", "playlists", "个歌单") +
                        ", " + countText(preview.queues, "queue", "queues", "个队列") +
                        ", " + countText(preview.favorites, "favourite", "favourites", "首收藏") +
                        ", " + countText(preview.lyrics, "lyric file", "lyric files", "份歌词") +
                        ", " + countText(preview.bookmarks, "bookmark", "bookmarks", "个书签"),
                )
            },
            confirmButton = {
                TextButton(
                    enabled = !backupBusy,
                    onClick = {
                        backupScope.launch {
                            backupBusy = true
                            val result = runCatching { vm.restoreBackup(text) }
                            backupBusy = false
                            pendingRestore = null
                            result.onSuccess { summary ->
                                val unresolved = if (summary.unresolved > 0) {
                                    " ${summary.unresolved} $referencesMissingText"
                                } else {
                                    ""
                                }
                                Toast.makeText(
                                    context,
                                    backupRestoredText +
                                        countText(
                                            summary.playlists,
                                            "playlist",
                                            "playlists",
                                            "个歌单",
                                        ) +
                                        ", " + countText(
                                            summary.queues,
                                            "queue",
                                            "queues",
                                            "个队列",
                                        ) +
                                        unresolved,
                                    Toast.LENGTH_LONG,
                                ).show()
                            }.onFailure {
                                Toast.makeText(
                                    context,
                                    it.message ?: restoreFailedText,
                                    Toast.LENGTH_LONG,
                                ).show()
                            }
                        }
                    },
                ) {
                    Text(t("Restore", "恢复"))
                }
            },
            dismissButton = {
                TextButton(onClick = { pendingRestore = null }) {
                    Text(t("Cancel", "取消"))
                }
            },
        )
    }

    // Floating lyric color picker dialog (hoisted so search filtering never drops it).
    colorTarget?.let { target ->
        LyricsColorDialog(
            initial = if (target == "played") effectivePlayedColor else effectiveUnplayedColor,
            onDismiss = { colorTarget = null },
            onSave = { color ->
                if (target == "played") {
                    vm.setFloatingPlayedColor(color)
                } else {
                    vm.setFloatingUnplayedColor(color)
                }
                colorTarget = null
            },
        )
    }
}

@Composable
fun AboutScreen(vm: LiltViewModel, onBack: () -> Unit) {
    SettingsScreen(
        vm = vm,
        onBack = onBack,
        onOpenRules = {},
        onOpenMissingFiles = {},
        onOpenDuplicates = {},
        onOpenAbout = {},
        onOpenEqualizer = {},
        initialCategory = "about",
    )
}

@Composable
private fun r1GroupsForCategory(
    catId: String,
    vm: LiltViewModel,
    s: R1SettingsSnapshot,
): List<R1SettingGroupSpec> = when (normalizeR1SettingsCat(catId)) {
    "appearance" -> appearanceGroups(vm, s)
    "playback-audio" -> playbackAudioGroups(vm, s)
    "library-scan" -> libraryScanGroups(vm, s)
    "lyrics" -> lyricsGroups(vm, s)
    "system" -> systemGroups(vm, s)
    "data" -> dataGroups(vm, s)
    "about" -> aboutGroups(vm, s)
    else -> appearanceGroups(vm, s)
}

// ---------------------------------------------------------------------------
// Category group builders
// ---------------------------------------------------------------------------

@Composable
private fun appearanceGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val titleThemePack = t("Theme pack", "主题皮肤")
    val allSkinsNote = t("All 6 skins preserved", "6 套皮肤全部保留")
    val packNamesExtra = ThemePack.values().joinToString(" ") { "${it.zh} ${it.en}" }

    val items = ArrayList<R1SettingItemSpec>()
    items.add(
        R1SettingItemSpec(
            id = "theme_pack",
            title = titleThemePack,
            subtitle = allSkinsNote,
            searchExtra = "theme pack 主题皮肤 壁纸 $packNamesExtra",
            content = {
                val colorScheme = MaterialTheme.colorScheme
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 10.dp),
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            titleThemePack,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Bold,
                            color = colorScheme.onSurface,
                            modifier = Modifier.weight(1f),
                        )
                        Text(allSkinsNote, fontSize = 11.sp, color = colorScheme.onSurfaceVariant)
                    }
                    Spacer(Modifier.height(8.dp))
                    ThemePack.values().toList().chunked(2).forEach { rowPacks ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            rowPacks.forEach { pack ->
                                key(pack.id) {
                                    val selected = s.themePack == pack.id
                                    val previewMode = if (pack.fixedDark == false) "light" else "dark"
                                    val preview = remember(pack.id, previewMode, s.accent) {
                                        previewColorScheme(pack, previewMode, s.accent)
                                    }
                                    Column(
                                        modifier = Modifier
                                            .weight(1f)
                                            .clip(RoundedCornerShape(12.dp))
                                            .background(preview.surface)
                                            .border(
                                                border = BorderStroke(
                                                    width = if (selected) 1.5.dp else 1.dp,
                                                    color = if (selected) preview.primary else colorScheme.outline,
                                                ),
                                                shape = RoundedCornerShape(12.dp),
                                            )
                                            .clickable {
                                                vm.setThemePack(pack.id)
                                                if (pack == ThemePack.Custom && s.customThemeImage == null) {
                                                    s.onPickWallpaper()
                                                }
                                            },
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .height(56.dp)
                                                .background(preview.background),
                                        ) {
                                            Column(
                                                modifier = Modifier
                                                    .align(Alignment.TopStart)
                                                    .padding(start = 10.dp, top = 10.dp),
                                            ) {
                                                Box(
                                                    modifier = Modifier
                                                        .width(56.dp)
                                                        .height(8.dp)
                                                        .clip(RoundedCornerShape(4.dp))
                                                        .background(preview.surfaceVariant),
                                                )
                                                Spacer(Modifier.height(5.dp))
                                                Box(
                                                    modifier = Modifier
                                                        .width(40.dp)
                                                        .height(6.dp)
                                                        .clip(RoundedCornerShape(4.dp))
                                                        .background(preview.primary.copy(alpha = 0.85f)),
                                                )
                                            }
                                            Box(
                                                modifier = Modifier
                                                    .align(Alignment.BottomStart)
                                                    .padding(start = 10.dp, bottom = 7.dp)
                                                    .width(28.dp)
                                                    .height(6.dp)
                                                    .clip(RoundedCornerShape(4.dp))
                                                    .background(preview.primary),
                                            )
                                        }
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .padding(horizontal = 10.dp, vertical = 8.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Text(
                                                text = if (s.language == "zh") pack.zh else pack.en,
                                                fontSize = 12.sp,
                                                fontWeight = FontWeight.SemiBold,
                                                color = preview.onSurface,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                                modifier = Modifier.weight(1f),
                                            )
                                            if (selected) {
                                                Icon(
                                                    Icons.Rounded.Check,
                                                    contentDescription = null,
                                                    tint = preview.primary,
                                                    modifier = Modifier.size(14.dp),
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                            if (rowPacks.size == 1) {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            },
        ),
    )

    if (s.themePack == "classic") {
        val themeTitle = t("Theme", "主题模式")
        val themeSub = t("Classic supports all 5 light/dark modes", "Classic 支持浅色/深色/纯黑/昼夜/跟随系统")
        items.add(
            R1SettingItemSpec(
                id = "theme_mode",
                title = themeTitle,
                subtitle = themeSub,
                searchExtra = "theme mode light dark black day_night system 主题 明暗 浅色 深色 纯黑 昼夜 跟随系统",
                content = {
                    R1ChoiceRow(
                        title = themeTitle,
                        sub = themeSub,
                        options = listOf(
                            "light" to t("Light", "浅色"),
                            "dark" to t("Dark", "深色"),
                            "black" to t("Black", "纯黑"),
                            "day_night" to t("Day/Night", "昼夜"),
                            "system" to t("System", "跟随系统"),
                        ),
                        selectedValue = s.theme,
                        onSelect = { vm.setTheme(it) },
                        columns = 3,
                        stack = true,
                    )
                },
            ),
        )

        val accentTitle = t("Accent", "强调色")
        val accentSub = t(
            "6 accent colours (including Gold and Violet)",
            "6 种强调色（含琥珀金与暮紫）",
        )
        items.add(
            R1SettingItemSpec(
                id = "accent",
                title = accentTitle,
                subtitle = accentSub,
                searchExtra = "accent color colour 强调色 颜色 ember sage cobalt rose gold violet 琥珀 暮紫",
                content = {
                    R1AccentRow(
                        title = accentTitle,
                        sub = accentSub,
                        selectedAccent = s.accent,
                        onSelect = { vm.setAccent(it) },
                    )
                },
            ),
        )
    } else if (s.themePack == "custom") {
        val wallpaperTitle = t("Wallpaper", "自定义壁纸")
        val wallpaperName = s.customThemeImage?.let { File(it).name } ?: "wallpaper.png"
        items.add(
            R1SettingItemSpec(
                id = "custom_wallpaper",
                title = wallpaperTitle,
                subtitle = wallpaperName,
                searchExtra = "wallpaper custom image 壁纸 自定义图片",
                content = {
                    val colorScheme = MaterialTheme.colorScheme
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text(
                                wallpaperTitle,
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Medium,
                                color = colorScheme.onSurface,
                            )
                            Spacer(Modifier.height(2.dp))
                            Text(
                                wallpaperName,
                                fontSize = 11.5.sp,
                                color = colorScheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Spacer(Modifier.width(8.dp))
                        TextButton(onClick = s.onPickWallpaper) {
                            Text(t("Choose wallpaper", "选择壁纸"), fontSize = 12.sp)
                        }
                        if (s.customThemeImage != null) {
                            TextButton(
                                onClick = {
                                    vm.setCustomThemeImage(null)
                                    vm.setThemePack(ThemePack.Classic.id)
                                },
                            ) {
                                Text(t("Clear", "清除"), fontSize = 12.sp)
                            }
                        }
                    }
                },
            ),
        )
    }

    val langTitle = t("Language", "语言")
    items.add(
        R1SettingItemSpec(
            id = "language",
            title = langTitle,
            subtitle = "",
            searchExtra = "language 语言 english 中文 zh en",
            content = {
                R1ChoiceRow(
                    title = langTitle,
                    options = listOf("en" to "English", "zh" to "中文"),
                    selectedValue = s.language,
                    onSelect = { vm.setLanguage(it) },
                    stack = false,
                )
            },
        ),
    )

    return listOf(R1SettingGroupSpec(id = "appearance_main", title = t("Appearance", "外观"), items = items))
}

@Composable
private fun playbackAudioGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val pbItems = ArrayList<R1SettingItemSpec>()

    val eqTitle = t("Equalizer", "均衡器")
    val eqSub = if (s.eq.profile.enabled) {
        "${t("On", "已开启")} · ${s.eq.profile.preset}"
    } else {
        t("Off · 10 bands, 22 presets", "已关闭 · 10 段均衡、22 种预设")
    }
    val eqRight = if (s.eq.profile.enabled) t("On", "开") else t("Off", "关")
    pbItems.add(
        R1SettingItemSpec(
            id = "equalizer",
            title = eqTitle,
            subtitle = eqSub,
            searchExtra = "eq equalizer preset 均衡器 预设",
            content = {
                R1LinkRow(
                    title = eqTitle,
                    sub = eqSub,
                    rightText = eqRight,
                    onClick = s.onOpenEqualizer,
                )
            },
        ),
    )

    val prevTitle = t("Previous button", "上一首按钮")
    pbItems.add(
        R1SettingItemSpec(
            id = "previous_always",
            title = prevTitle,
            subtitle = "",
            searchExtra = "previous button 上一首 重播 10秒 previous",
            content = {
                R1ChoiceRow(
                    title = prevTitle,
                    options = listOf(
                        "false" to t("Restart after 10s", "10 秒后重播"),
                        "true" to t("Always previous", "总是上一首"),
                    ),
                    selectedValue = s.previousAlways.toString(),
                    onSelect = { vm.setPreviousAlways(it == "true") },
                    columns = 2,
                    stack = true,
                )
            },
        ),
    )

    val minPctTitle = t("Play counts after", "计入播放的阈值")
    val minPctSub = t("Fraction of track needed to count a play", "播放达到该比例后计入一次播放")
    pbItems.add(
        R1SettingItemSpec(
            id = "min_play_percent",
            title = minPctTitle,
            subtitle = minPctSub,
            searchExtra = "play count threshold min play percent 播放 阈值 比例",
            content = {
                R1ChoiceRow(
                    title = minPctTitle,
                    sub = minPctSub,
                    options = listOf("10" to "10%", "30" to "30%", "50" to "50%", "90" to "90%"),
                    selectedValue = s.minPlayPercent.toString(),
                    onSelect = { value -> value.toIntOrNull()?.let(vm::setMinPlayPercent) },
                    columns = 4,
                    stack = true,
                )
            },
        ),
    )

    val fadeInTitle = t("Fade in on play", "播放淡入")
    val fadeInValueText = if (s.fadeIn <= 0) {
        t("Off", "关闭")
    } else {
        String.format(Locale.US, "%.1f s", s.fadeIn / 1000f)
    }
    pbItems.add(
        R1SettingItemSpec(
            id = "fade_in_ms",
            title = fadeInTitle,
            subtitle = fadeInValueText,
            searchExtra = "fade fadeInMs 淡入 淡入淡出",
            content = {
                R1SliderRow(
                    title = fadeInTitle,
                    value = s.fadeIn.toFloat(),
                    valueRange = 0f..4_000f,
                    valueText = fadeInValueText,
                    onValueChange = { vm.setFadeInMs(((it.toInt() + 125) / 250) * 250) },
                )
            },
        ),
    )

    val fadeOutTitle = t("Fade out on pause", "暂停淡出")
    val fadeOutValueText = if (s.fadeOut <= 0) {
        t("Off", "关闭")
    } else {
        String.format(Locale.US, "%.1f s", s.fadeOut / 1000f)
    }
    pbItems.add(
        R1SettingItemSpec(
            id = "fade_out_ms",
            title = fadeOutTitle,
            subtitle = fadeOutValueText,
            searchExtra = "fade fadeOutMs 淡出 淡入淡出",
            content = {
                R1SliderRow(
                    title = fadeOutTitle,
                    value = s.fadeOut.toFloat(),
                    valueRange = 0f..4_000f,
                    valueText = fadeOutValueText,
                    onValueChange = { vm.setFadeOutMs(((it.toInt() + 125) / 250) * 250) },
                )
            },
        ),
    )

    val visTitle = t("Audio visualizer", "音频可视化")
    val visSub = t("Light-strand spectrum pauses when music pauses", "光丝频谱在暂停时静止")
    pbItems.add(
        R1SettingItemSpec(
            id = "visualizer",
            title = visTitle,
            subtitle = visSub,
            searchExtra = "visualizer spectrum 可视化 频谱 光丝",
            content = {
                R1SwitchRow(
                    title = visTitle,
                    sub = visSub,
                    checked = s.visualizer,
                    onChange = vm::setVisualizer,
                )
            },
        ),
    )

    val rememberPosTitle = t("Remember queue positions", "记住队列位置")
    val conflictTitle = t("Same-name queue", "同名队列")
    val conflictSub = t("Merge keeps existing items", "合并保留已有曲目")
    return listOf(
        R1SettingGroupSpec(
            id = "playback_audio_main",
            title = t("Audio & playback", "播放与音频"),
            items = pbItems,
        ),
        R1SettingGroupSpec(
            id = "playback_queues",
            title = t("Queues", "队列"),
            items = listOf(
                R1SettingItemSpec(
                    id = "remember_queue_positions",
                    title = rememberPosTitle,
                    subtitle = "",
                    searchExtra = "queue position resume 队列 位置 记忆 续播",
                    content = {
                        R1SwitchRow(
                            title = rememberPosTitle,
                            checked = s.rememberPositions,
                            onChange = vm::setRememberQueuePositions,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "queue_conflict",
                    title = conflictTitle,
                    subtitle = conflictSub,
                    searchExtra = "queue conflict merge replace 队列 冲突 合并 替换",
                    content = {
                        R1ChoiceRow(
                            title = conflictTitle,
                            sub = conflictSub,
                            options = listOf(
                                "replace" to t("Replace", "替换"),
                                "merge" to t("Merge", "合并"),
                            ),
                            selectedValue = s.queueConflict,
                            onSelect = vm::setQueueConflict,
                            columns = 2,
                            stack = false,
                        )
                    },
                ),
            ),
        ),
    )
}

@Composable
private fun libraryScanGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val includeTitle = t("Include-only folders", "仅包含指定文件夹")
    val includeSub = t("Only scan/play folders marked as included", "仅处理包含规则中的文件夹")

    val scanTitle = t("Device scan", "设备扫描")
    val scanStatus = when (val state = s.scan) {
        is ScanState.Scanning -> t("Scanning… ${state.seen} found", "正在扫描… 已找到 ${state.seen} 首")
        is ScanState.Done -> t(
            "${s.allSongsCount} songs in the library · ${s.songsCount} visible",
            "曲库中有 ${s.allSongsCount} 首歌 · 当前显示 ${s.songsCount} 首",
        )
        is ScanState.Error -> state.message
        else -> t(
            "${s.allSongsCount} songs in the library · ${s.songsCount} visible",
            "曲库中有 ${s.allSongsCount} 首歌 · 当前显示 ${s.songsCount} 首",
        )
    }

    val rulesTitle = t("Folder rules", "文件夹规则")
    val rulesSub = t(
        "${s.excludedRuleCount} excluded · ${s.includedRuleCount} included",
        "${s.excludedRuleCount} 条排除 · ${s.includedRuleCount} 条包含",
    )

    val missingTitle = t("Missing files", "失效文件")
    val missingSub = t("Reconnect moved tracks without losing data", "重新关联移动过的文件，保留歌单与统计")
    val dupTitle = t("Duplicate songs", "重复歌曲")
    val dupSub = t("Report only — never deletes audio files", "仅报告重复，绝不删除音频文件")

    return listOf(
        R1SettingGroupSpec(
            id = "library_scan_folders",
            title = t("Scan & folders", "扫描与文件夹"),
            items = listOf(
                R1SettingItemSpec(
                    id = "include_only",
                    title = includeTitle,
                    subtitle = includeSub,
                    searchExtra = "include only folder 包含 文件夹 仅扫描",
                    content = {
                        R1SwitchRow(
                            title = includeTitle,
                            sub = includeSub,
                            checked = s.includeOnly,
                            onChange = vm::setIncludeOnly,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "device_scan",
                    title = scanTitle,
                    subtitle = scanStatus,
                    searchExtra = "scan rescan mediascanner 设备扫描 重新扫描 重扫 曲库",
                    content = {
                        val colorScheme = MaterialTheme.colorScheme
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 52.dp)
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(
                                    scanTitle,
                                    fontSize = 13.5.sp,
                                    lineHeight = 19.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = colorScheme.onSurface,
                                )
                                Spacer(Modifier.height(2.dp))
                                Text(
                                    scanStatus,
                                    fontSize = 11.5.sp,
                                    lineHeight = 16.sp,
                                    color = colorScheme.onSurfaceVariant,
                                )
                            }
                            Spacer(Modifier.width(8.dp))
                            TextButton(onClick = vm::scan) {
                                Icon(
                                    Icons.Rounded.Refresh,
                                    contentDescription = null,
                                    modifier = Modifier.size(16.dp),
                                )
                                Spacer(Modifier.width(4.dp))
                                Text(t("Rescan", "重新扫描"), fontSize = 12.sp)
                            }
                        }
                    },
                ),
                R1SettingItemSpec(
                    id = "folder_rules",
                    title = rulesTitle,
                    subtitle = rulesSub,
                    searchExtra = "rules exclude include folder 规则 排除 包含 文件夹",
                    content = {
                        R1LinkRow(
                            title = rulesTitle,
                            sub = rulesSub,
                            onClick = s.onOpenRules,
                        )
                    },
                ),
            ),
        ),
        R1SettingGroupSpec(
            id = "library_maintenance",
            title = t("Library maintenance", "曲库维护"),
            items = listOf(
                R1SettingItemSpec(
                    id = "missing_files",
                    title = missingTitle,
                    subtitle = missingSub,
                    searchExtra = "missing broken lost files 失效 丢失 文件 重新关联",
                    content = {
                        R1LinkRow(
                            title = missingTitle,
                            sub = missingSub,
                            rightText = "${s.missingCount}",
                            onClick = s.onOpenMissingFiles,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "duplicate_songs",
                    title = dupTitle,
                    subtitle = dupSub,
                    searchExtra = "duplicate duplicates 重复 歌曲",
                    content = {
                        R1LinkRow(
                            title = dupTitle,
                            sub = dupSub,
                            onClick = s.onOpenDuplicates,
                        )
                    },
                ),
            ),
        ),
    )
}

@Composable
private fun lyricsGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val fontTitle = t("Font size", "字号")
    val fontValue = String.format(Locale.US, "%.1f sp", s.lyricsFontSize)
    val opacityTitle = t("Opacity", "透明度")
    val opacityValue = "${(s.lyricsOpacity * 100f).roundToInt()} %"
    val previewTitle = t("Lyrics preview", "歌词预览")
    val previewSub = t("Restore defaults", "恢复默认")

    val onlineTitle = t("Fetch lyrics while playing", "播放时获取歌词")
    val onlineSub = t("Sends title, artist, album and duration only", "仅发送歌名、艺术家、专辑与时长")
    val providerTitle = t("Preferred source", "首选歌词源")
    val simpTitle = t("Convert to Simplified Chinese", "转换为简体中文")
    val transTitle = t("Show translation", "显示翻译")
    val transSub = t("Shows // translation lines under original text", "在原歌词下方显示 // 译文行")
    val cacheTitle = t("Lyrics cache", "歌词缓存")
    val cacheSub = if (s.lyricsCacheStatus.isNotBlank()) {
        s.lyricsCacheStatus
    } else {
        t("Cached lyric lookups from providers", "歌词源查询缓存")
    }

    return listOf(
        R1SettingGroupSpec(
            id = "lyrics_display",
            title = t("Lyrics appearance", "歌词显示"),
            items = listOf(
                R1SettingItemSpec(
                    id = "lyrics_font_size",
                    title = fontTitle,
                    subtitle = fontValue,
                    searchExtra = "font size lyrics size 字号 歌词大小",
                    content = {
                        R1SliderRow(
                            title = fontTitle,
                            value = s.lyricsFontSize,
                            valueRange = 12f..24f,
                            valueText = fontValue,
                            onValueChange = { vm.setLyricsFontSize(round(it * 2f) / 2f) },
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_opacity",
                    title = opacityTitle,
                    subtitle = opacityValue,
                    searchExtra = "opacity alpha 透明度 歌词",
                    content = {
                        R1SliderRow(
                            title = opacityTitle,
                            value = s.lyricsOpacity,
                            valueRange = 0.35f..1f,
                            valueText = opacityValue,
                            onValueChange = { vm.setLyricsOpacity(round(it * 20f) / 20f) },
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_preview_reset",
                    title = previewTitle,
                    subtitle = previewSub,
                    searchExtra = "preview restore defaults reset 预览 恢复默认",
                    content = {
                        val colorScheme = MaterialTheme.colorScheme
                        val context = LocalContext.current
                        val toastMsg = t("Lyric appearance restored", "歌词外观已恢复默认")
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                        ) {
                            Text(
                                text = t("Glass horizon, open wide", "玻璃地平线，向远处展开"),
                                style = TextStyle(
                                    fontSize = (s.lyricsFontSize + 2f).sp,
                                    lineHeight = ((s.lyricsFontSize + 2f) * 1.45f).sp,
                                    fontWeight = FontWeight.SemiBold,
                                ),
                                color = colorScheme.primary.copy(alpha = s.lyricsOpacity),
                            )
                            Text(
                                text = t("A steady pulse beneath the floor", "地板下稳定的脉搏"),
                                style = TextStyle(
                                    fontSize = s.lyricsFontSize.sp,
                                    lineHeight = (s.lyricsFontSize * 1.45f).sp,
                                ),
                                color = colorScheme.onSurface.copy(alpha = s.lyricsOpacity),
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.End,
                            ) {
                                TextButton(
                                    onClick = {
                                        vm.setLyricsFontSize(15f)
                                        vm.setLyricsOpacity(1f)
                                        Toast.makeText(context, toastMsg, Toast.LENGTH_SHORT).show()
                                    },
                                ) {
                                    Icon(
                                        Icons.Rounded.Refresh,
                                        contentDescription = null,
                                        modifier = Modifier.size(14.dp),
                                    )
                                    Spacer(Modifier.width(4.dp))
                                    Text(previewSub, fontSize = 12.sp)
                                }
                            }
                        }
                    },
                ),
            ),
        ),
        R1SettingGroupSpec(
            id = "lyrics_online",
            title = t("Online lyrics", "在线歌词"),
            items = listOf(
                R1SettingItemSpec(
                    id = "online_lyrics",
                    title = onlineTitle,
                    subtitle = onlineSub,
                    searchExtra = "online lyrics network 在线歌词 联网 获取",
                    content = {
                        R1SwitchRow(
                            title = onlineTitle,
                            sub = onlineSub,
                            checked = s.onlineLyrics,
                            onChange = vm::setOnlineLyrics,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_provider",
                    title = providerTitle,
                    subtitle = "",
                    searchExtra = "provider source netease qq lrclib 歌词源 网易云 QQ LRCLIB",
                    content = {
                        R1ChoiceRow(
                            title = providerTitle,
                            options = listOf(
                                "auto" to t("Automatic", "自动"),
                                "netease" to t("NetEase", "网易云"),
                                "qq" to t("QQ Music", "QQ音乐"),
                                "lrclib" to "LRCLIB",
                            ),
                            selectedValue = s.lyricsProvider,
                            onSelect = vm::setLyricsProvider,
                            columns = 2,
                            stack = true,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_simplified",
                    title = simpTitle,
                    subtitle = "",
                    searchExtra = "simplified chinese traditional 简体 繁体 简繁转换",
                    content = {
                        R1SwitchRow(
                            title = simpTitle,
                            checked = s.lyricsSimplified,
                            onChange = vm::setLyricsSimplified,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_translation",
                    title = transTitle,
                    subtitle = transSub,
                    searchExtra = "translation translate 翻译 译文",
                    content = {
                        R1SwitchRow(
                            title = transTitle,
                            sub = transSub,
                            checked = s.lyricsTranslation,
                            onChange = vm::setLyricsTranslation,
                        )
                    },
                ),
                R1SettingItemSpec(
                    id = "lyrics_cache",
                    title = cacheTitle,
                    subtitle = cacheSub,
                    searchExtra = "cache clear 缓存 清理缓存",
                    content = {
                        val colorScheme = MaterialTheme.colorScheme
                        val context = LocalContext.current
                        val clearedMsg = t("Lyrics fetch cache cleared", "歌词获取缓存已清理")
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 52.dp)
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(
                                    cacheTitle,
                                    fontSize = 13.5.sp,
                                    lineHeight = 19.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = colorScheme.onSurface,
                                )
                                Spacer(Modifier.height(2.dp))
                                Text(
                                    cacheSub,
                                    fontSize = 11.5.sp,
                                    lineHeight = 16.sp,
                                    color = if (s.lyricsCacheStatus.isNotBlank()) colorScheme.primary else colorScheme.onSurfaceVariant,
                                )
                            }
                            Spacer(Modifier.width(8.dp))
                            TextButton(
                                onClick = {
                                    vm.clearLyricsFetchCache()
                                    Toast.makeText(context, clearedMsg, Toast.LENGTH_SHORT).show()
                                },
                            ) {
                                Text(t("Clear cache", "清理缓存"), fontSize = 12.sp)
                            }
                        }
                    },
                ),
            ),
        ),
    )
}

@Composable
private fun systemGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val floatItems = ArrayList<R1SettingItemSpec>()

    val floatTitle = t("Show over other apps", "在其他应用上层显示")
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_lyrics",
            title = floatTitle,
            subtitle = "",
            searchExtra = "floating lyrics overlay 悬浮歌词 悬浮窗 桌面歌词",
            content = {
                R1SwitchRow(
                    title = floatTitle,
                    checked = s.floatingLyrics,
                    onChange = { enabled ->
                        vm.setFloatingLyrics(enabled)
                        val allowed = s.onRefreshOverlayPermission()
                        if (enabled && !allowed) s.onRequestOverlayPermission()
                    },
                )
            },
        ),
    )

    if (!s.overlayAllowed) {
        floatItems.add(
            R1SettingItemSpec(
                id = "floating_overlay_permission",
                title = t("Overlay permission", "悬浮窗权限"),
                subtitle = t("Overlay permission is not granted yet.", "尚未授予悬浮窗权限。"),
                searchExtra = "overlay permission grant 悬浮窗 权限 授权",
                content = {
                    R1PermissionHintRow(
                        text = t("Overlay permission is not granted yet.", "尚未授予悬浮窗权限。"),
                        buttonLabel = t("Grant", "去授权"),
                        accentText = true,
                        onClick = s.onRequestOverlayPermission,
                    )
                },
            ),
        )
    }

    val lockFloatTitle = t("Lock position and controls", "锁定位置与控件")
    val fFontTitle = t("Floating size", "悬浮歌词字号")
    val fFontValue = String.format(Locale.US, "%.1f sp", s.floatingFontSize)
    val fWidthTitle = t("Floating width", "悬浮歌词宽度")
    val fWidthValue = "${s.floatingWidthDp} dp"
    val playedColorTitle = t("Played color", "已播放颜色")
    val unplayedColorTitle = t("Unplayed color", "未播放颜色")
    val defaultColorLabel = t("Default", "默认")
    val previewTitle = t("Floating preview", "悬浮歌词预览")

    floatItems.add(
        R1SettingItemSpec(
            id = "floating_lyrics_locked",
            title = lockFloatTitle,
            subtitle = "",
            searchExtra = "lock position floating 锁定 位置 控件",
            content = {
                R1SwitchRow(
                    title = lockFloatTitle,
                    checked = s.floatingLocked,
                    onChange = vm::setFloatingLyricsLocked,
                )
            },
        ),
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_font_size",
            title = fFontTitle,
            subtitle = fFontValue,
            searchExtra = "floating size font 悬浮 字号 大小",
            content = {
                R1SliderRow(
                    title = fFontTitle,
                    value = s.floatingFontSize,
                    valueRange = 18f..44f,
                    valueText = fFontValue,
                    onValueChange = { vm.setFloatingFontSize(round(it * 2f) / 2f) },
                )
            },
        ),
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_width_dp",
            title = fWidthTitle,
            subtitle = fWidthValue,
            searchExtra = "floating width dp 悬浮 宽度",
            content = {
                R1SliderRow(
                    title = fWidthTitle,
                    value = s.floatingWidthDp.toFloat(),
                    valueRange = FLOATING_WIDTH_MIN_DP.toFloat()..FLOATING_WIDTH_MAX_DP.toFloat(),
                    valueText = fWidthValue,
                    onValueChange = { vm.setFloatingWidthDp((round(it / 10f) * 10f).roundToInt()) },
                )
            },
        ),
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_played_color",
            title = playedColorTitle,
            subtitle = defaultColorLabel,
            searchExtra = "color played colour 颜色 已播放 配色",
            content = {
                Box(Modifier.padding(horizontal = 16.dp, vertical = 2.dp)) {
                    FloatingColorRow(
                        title = playedColorTitle,
                        color = s.floatingPlayedColor ?: DEFAULT_FLOATING_PLAYED_COLOR,
                        resetLabel = if (s.floatingPlayedColor != null) defaultColorLabel else null,
                        onPick = { s.onPickFloatingColor("played") },
                        onReset = { vm.setFloatingPlayedColor(null) },
                    )
                }
            },
        ),
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_unplayed_color",
            title = unplayedColorTitle,
            subtitle = defaultColorLabel,
            searchExtra = "color unplayed colour 颜色 未播放 配色",
            content = {
                Box(Modifier.padding(horizontal = 16.dp, vertical = 2.dp)) {
                    FloatingColorRow(
                        title = unplayedColorTitle,
                        color = s.floatingUnplayedColor ?: DEFAULT_FLOATING_UNPLAYED_COLOR,
                        resetLabel = if (s.floatingUnplayedColor != null) defaultColorLabel else null,
                        onPick = { s.onPickFloatingColor("unplayed") },
                        onReset = { vm.setFloatingUnplayedColor(null) },
                    )
                }
            },
        ),
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "floating_preview",
            title = previewTitle,
            subtitle = "",
            searchExtra = "preview floating 预览 悬浮歌词",
            content = {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 8.dp),
                ) {
                    Text(
                        previewTitle,
                        fontSize = 13.sp,
                        color = MaterialTheme.colorScheme.onSurface,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                    )
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .clip(RoundedCornerShape(8.dp))
                            .background(Color(0xFF16120F))
                            .padding(horizontal = 12.dp, vertical = 4.dp),
                    ) {
                        FloatingLyricPreview(
                            played = s.floatingPlayedColor ?: DEFAULT_FLOATING_PLAYED_COLOR,
                            unplayed = s.floatingUnplayedColor ?: DEFAULT_FLOATING_UNPLAYED_COLOR,
                        )
                    }
                }
            },
        ),
    )

    val widgetTitle = t("Add home screen widget", "添加主屏小部件")
    val widgetSub = t("Pin Lilt 4×2 playback widget to home screen", "将 Lilt 播放小部件固定到桌面")
    val widgetUnavailableMsg = t(
        "Add Lilt from your launcher's widget picker.",
        "请在桌面启动器的小部件列表中添加 Lilt。",
    )
    floatItems.add(
        R1SettingItemSpec(
            id = "add_widget",
            title = widgetTitle,
            subtitle = widgetSub,
            searchExtra = "widget home screen desktop 小部件 桌面 小组件",
            content = {
                R1LinkRow(
                    title = widgetTitle,
                    sub = widgetSub,
                    onClick = { s.onPinWidget(widgetUnavailableMsg) },
                )
            },
        ),
    )

    val lockItems = ArrayList<R1SettingItemSpec>()
    val lockScreenTitle = t("Show the player on the lock screen", "锁屏显示播放界面")
    lockItems.add(
        R1SettingItemSpec(
            id = "lock_screen_player",
            title = lockScreenTitle,
            subtitle = "",
            searchExtra = "lock screen player 锁屏 播放界面",
            content = {
                R1SwitchRow(
                    title = lockScreenTitle,
                    checked = s.lockScreenPlayer,
                    onChange = { enabled ->
                        vm.setLockScreenPlayer(enabled)
                        val allowed = s.onRefreshOverlayPermission()
                        if (enabled && !allowed) s.onRequestOverlayPermission()
                    },
                )
            },
        ),
    )
    if (s.lockScreenPlayer && !s.overlayAllowed) {
        lockItems.add(
            R1SettingItemSpec(
                id = "lock_overlay_permission",
                title = t("Overlay permission", "悬浮窗权限"),
                subtitle = t(
                    "Overlay permission is not granted yet, so automatic display may be blocked.",
                    "尚未授予悬浮窗权限，自动弹出可能被系统拦截。",
                ),
                searchExtra = "overlay permission lock screen 悬浮窗 权限 锁屏 授权",
                content = {
                    R1PermissionHintRow(
                        text = t(
                            "Overlay permission is not granted yet, so automatic display may be blocked.",
                            "尚未授予悬浮窗权限，自动弹出可能被系统拦截。",
                        ),
                        buttonLabel = t("Grant", "去授权"),
                        accentText = false,
                        onClick = s.onRequestOverlayPermission,
                    )
                },
            ),
        )
    }

    val previewLockTitle = t("Preview lock screen", "预览锁屏界面")
    val previewLockSub = t(
        "Swipe left/right shows system keyguard, never bypasses it",
        "左右滑均可露出系统锁屏，不会绕过系统锁屏",
    )
    lockItems.add(
        R1SettingItemSpec(
            id = "preview_lock_screen",
            title = previewLockTitle,
            subtitle = previewLockSub,
            searchExtra = "lock screen preview keyguard 锁屏 预览",
            content = {
                R1LinkRow(
                    title = previewLockTitle,
                    sub = previewLockSub,
                    onClick = s.onLaunchLockPreview,
                )
            },
        )
    )

    val notifTitle = t("Notifications permission", "通知权限")
    val notifSub = t("Allows media playback notification", "用于显示媒体播放通知")
    val notifRight = if (s.notificationsEnabled) t("Enabled", "已开启") else t("Enable", "去开启")
    lockItems.add(
        R1SettingItemSpec(
            id = "notifications_permission",
            title = notifTitle,
            subtitle = notifSub,
            searchExtra = "notification permission media 通知 权限 媒体通知",
            content = {
                R1LinkRow(
                    title = notifTitle,
                    sub = notifSub,
                    rightText = notifRight,
                    onClick = s.onOpenNotificationSettings,
                )
            },
        ),
    )

    return listOf(
        R1SettingGroupSpec(id = "system_floating", title = t("Floating lyrics", "悬浮歌词"), items = floatItems),
        R1SettingGroupSpec(
            id = "system_lock_notification",
            title = t("Lock screen & notification", "锁屏与通知"),
            items = lockItems,
        ),
    )
}

@Composable
private fun dataGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val groups = ArrayList<R1SettingGroupSpec>()
    if (s.removedSongCount > 0) {
        val removedTitle = "$s.removedSongCount " + t("removed", "首已移除")
        val removedSub = t("Files stayed on disk", "本地文件未被删除")
        groups.add(
            R1SettingGroupSpec(
                id = "data_removed",
                title = t("Removed songs", "已移除的歌曲"),
                items = listOf(
                    R1SettingItemSpec(
                        id = "restore_removed_songs",
                        title = removedTitle,
                        subtitle = removedSub,
                        searchExtra = "removed songs restore deleted 已移除 恢复 歌曲",
                        content = {
                            val colorScheme = MaterialTheme.colorScheme
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 52.dp)
                                    .padding(horizontal = 16.dp, vertical = 10.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(Modifier.weight(1f)) {
                                    Text(
                                        removedTitle,
                                        fontSize = 13.5.sp,
                                        lineHeight = 19.sp,
                                        fontWeight = FontWeight.Medium,
                                        color = colorScheme.onSurface,
                                    )
                                    Spacer(Modifier.height(2.dp))
                                    Text(removedSub, fontSize = 11.5.sp, color = colorScheme.onSurfaceVariant)
                                }
                                TextButton(onClick = vm::restoreRemovedSongs) {
                                    Text(t("Restore", "恢复"), fontSize = 12.sp)
                                }
                            }
                        },
                    ),
                ),
            ),
        )
    }

    val lanTitle = t("Connect to computer", "连接电脑")
    val lanSub = t(
        "Share this phone's library with Lilt on the same Wi-Fi or hotspot",
        "在同一 Wi-Fi 或手机热点下把本机曲库共享给电脑版 Lilt",
    )
    groups.add(
        R1SettingGroupSpec(
            id = "data_lan",
            title = t("Phone library sharing", "手机曲库共享"),
            items = listOf(
                R1SettingItemSpec(
                    id = "connect_computer",
                    title = lanTitle,
                    subtitle = lanSub,
                    searchExtra = "connect computer lan wifi hotspot share library sse pairing 连接电脑 局域网 共享 曲库 热点 匹配码 电脑",
                    content = {
                        R1LinkRow(
                            title = lanTitle,
                            sub = lanSub,
                            onClick = s.onOpenLanShare,
                        )
                    },
                ),
            ),
        ),
    )

    val exportTitle = t("Export backup", "导出备份")
    val exportSub = t("JSON backup of playlists, queues, tags & settings", "导出歌单、队列、标签与设置 JSON")
    val restoreTitle = t("Restore backup", "恢复备份")
    val restoreSub = t("Previews contents before replacing local data", "恢复前预览备份内容，确认后再替换")

    val backupItems = ArrayList<R1SettingItemSpec>()
    backupItems.add(
        R1SettingItemSpec(
            id = "export_backup",
            title = exportTitle,
            subtitle = exportSub,
            searchExtra = "backup export json 备份 导出",
            content = {
                R1LinkRow(
                    title = exportTitle,
                    sub = exportSub,
                    onClick = s.onExportBackup,
                )
            },
        ),
    )
    backupItems.add(
        R1SettingItemSpec(
            id = "restore_backup",
            title = restoreTitle,
            subtitle = restoreSub,
            searchExtra = "backup restore import 备份 恢复 导入",
            content = {
                R1LinkRow(
                    title = restoreTitle,
                    sub = restoreSub,
                    onClick = s.onRestoreBackupClick,
                )
            },
        ),
    )
    if (s.backupBusy) {
        backupItems.add(
            R1SettingItemSpec(
                id = "backup_busy",
                title = t("Working", "处理中"),
                subtitle = t("Working…", "处理中…"),
                searchExtra = "backup busy working 备份 处理中",
                content = {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
                        Spacer(Modifier.width(8.dp))
                        Text(
                            t("Working…", "处理中…"),
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                },
            ),
        )
    }

    groups.add(
        R1SettingGroupSpec(
            id = "data_backup",
            title = t("Backup & restore", "备份与恢复"),
            items = backupItems,
        ),
    )
    return groups
}

@Composable
private fun aboutGroups(vm: LiltViewModel, s: R1SettingsSnapshot): List<R1SettingGroupSpec> {
    val versionTitle = t("About Lilt", "关于 Lilt")
    val versionSub = "${s.appVersionName} · ${t("Lilt Soundfield", "Lilt 声场")}"
    val privacyTitle = t("Privacy & network truth", "隐私与联网说明")
    val localLead = t("Local by default:", "默认本地：")
    val localBody = t(
        " Playlists, queues, favourites, listening history and lyrics stay on this device.",
        "歌单、队列、收藏、听歌记录与歌词只保存在本机。",
    )

    return listOf(
        R1SettingGroupSpec(
            id = "about_main",
            title = t("About Lilt", "关于"),
            items = listOf(
                R1SettingItemSpec(
                    id = "about_version_update",
                    title = versionTitle,
                    subtitle = versionSub,
                    searchExtra = "version update about github release 版本 更新 关于 检查更新",
                    content = {
                        val colorScheme = MaterialTheme.colorScheme
                        val update = s.update
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp, vertical = 12.dp),
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Column(Modifier.weight(1f)) {
                                    Text(
                                        "Lilt",
                                        fontSize = 26.sp,
                                        lineHeight = 32.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = colorScheme.primary,
                                    )
                                    Spacer(Modifier.height(2.dp))
                                    Text(versionSub, fontSize = 12.sp, color = colorScheme.onSurfaceVariant)
                                }
                                Icon(
                                    Icons.Rounded.MusicNote,
                                    contentDescription = null,
                                    tint = colorScheme.primary,
                                    modifier = Modifier.size(30.dp),
                                )
                            }
                            HorizontalDivider(
                                color = colorScheme.outlineVariant.copy(alpha = 0.65f),
                                thickness = 0.5.dp,
                                modifier = Modifier.padding(vertical = 12.dp),
                            )
                            Text(
                                t("Software update", "软件更新"),
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = colorScheme.onSurface,
                            )
                            Spacer(Modifier.height(4.dp))
                            Text(
                                "${t("Current version", "当前版本")}: ${update.currentVersion}",
                                fontSize = 12.5.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                            Spacer(Modifier.height(8.dp))
                            when {
                                update.checking -> Row(verticalAlignment = Alignment.CenterVertically) {
                                    CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
                                    Spacer(Modifier.width(8.dp))
                                    Text(
                                        t("Checking GitHub Releases…", "正在检查 GitHub Releases…"),
                                        fontSize = 13.sp,
                                        color = colorScheme.onSurfaceVariant,
                                    )
                                }
                                update.downloading -> {
                                    Text(
                                        t(
                                            "Downloading v${update.latestVersion.orEmpty()}…",
                                            "正在下载 v${update.latestVersion.orEmpty()}…",
                                        ),
                                        fontSize = 13.sp,
                                        color = colorScheme.onSurface,
                                    )
                                    Spacer(Modifier.height(6.dp))
                                    val progress = update.progress
                                    if (progress == null) {
                                        LinearProgressIndicator(Modifier.fillMaxWidth())
                                    } else {
                                        LinearProgressIndicator(
                                            progress = { progress },
                                            modifier = Modifier.fillMaxWidth(),
                                        )
                                    }
                                }
                                update.error != null -> Text(
                                    "${t("Update check failed", "检查更新失败")}: ${update.error}",
                                    fontSize = 13.sp,
                                    color = colorScheme.error,
                                )
                                update.downloadedPath != null -> Text(
                                    t(
                                        "v${update.latestVersion.orEmpty()} downloaded. The system installer will ask for confirmation.",
                                        "v${update.latestVersion.orEmpty()} 已下载。系统安装器会再次确认。",
                                    ),
                                    fontSize = 13.sp,
                                    color = colorScheme.primary,
                                )
                                update.upToDate -> Text(
                                    t(
                                        "You are up to date (latest v${update.latestVersion.orEmpty()}).",
                                        "已是最新版本（最新 v${update.latestVersion.orEmpty()}）。",
                                    ),
                                    fontSize = 13.sp,
                                    color = colorScheme.onSurfaceVariant,
                                )
                                update.noRelease -> Text(
                                    t("No release has been published yet.", "还没有已发布的版本。"),
                                    fontSize = 13.sp,
                                    color = colorScheme.onSurfaceVariant,
                                )
                                else -> Unit
                            }
                            Spacer(Modifier.height(10.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    onClick = vm::checkForUpdates,
                                    enabled = !update.checking && !update.downloading,
                                ) {
                                    Text(t("Check for updates", "检查更新"), fontSize = 12.sp)
                                }
                                if (update.downloadedPath != null) {
                                    Button(onClick = vm::installDownloadedUpdate) {
                                        Text(t("Install update", "安装更新"), fontSize = 12.sp)
                                    }
                                }
                            }
                            Spacer(Modifier.height(8.dp))
                            Text(
                                UpdateChecker.RELEASES_URL,
                                fontSize = 11.5.sp,
                                color = colorScheme.primary,
                                textDecoration = TextDecoration.Underline,
                                modifier = Modifier.clickable {
                                    s.onOpenReleaseUrl(UpdateChecker.RELEASES_URL)
                                },
                            )
                        }
                    },
                ),
            ),
        ),
        R1SettingGroupSpec(
            id = "about_privacy",
            title = privacyTitle,
            items = listOf(
                R1SettingItemSpec(
                    id = "privacy_network",
                    title = privacyTitle,
                    subtitle = t(
                        "Local by default · online lyrics · Quark finder · LAN sharing · update check",
                        "默认本地 · 在线歌词 · 夸克在线找歌 · 局域网共享 · 检查更新",
                    ),
                    searchExtra = "privacy network online lyrics quark gequbao lan wifi hotspot share 隐私 联网 本地 在线歌词 夸克 歌曲宝 局域网 手机曲库 共享 更新",
                    content = {
                        val colorScheme = MaterialTheme.colorScheme
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp, vertical = 12.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Text(
                                buildAnnotatedString {
                                    withStyle(
                                        SpanStyle(
                                            fontWeight = FontWeight.Bold,
                                            color = colorScheme.onSurface,
                                        ),
                                    ) {
                                        append(localLead)
                                    }
                                    append(localBody)
                                },
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                            Text(
                                t("When network is used:", "会使用网络的明确入口："),
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                fontWeight = FontWeight.Bold,
                                color = colorScheme.onSurface,
                            )
                            Text(
                                "1. " + t(
                                    "Online lyrics (when enabled): sends title/artist/album/duration to lyric providers.",
                                    "在线歌词（开启时）：向歌词源发送歌名/歌手/专辑/时长。",
                                ),
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                            Text(
                                "2. " + t(
                                    "Quark finder / online search: entering the Android Quark page loads third-party gequbao WebView; paste-link decoding is always local and offline.",
                                    "夸克在线找歌：进入「在线找歌」页会加载第三方歌曲宝 WebView；粘贴链接解码始终纯本地。",
                                ),
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                            Text(
                                "3. " + t(
                                    "Update check: only when you tap \"Check for updates\".",
                                    "检查更新：仅在手动点击「检查更新」时。",
                                ),
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                            Text(
                                "4. " + t(
                                    "Phone library sharing: only after you start sharing; the PC talks to this phone directly over the local Wi-Fi/hotspot and no data goes to the internet.",
                                    "连接电脑 / 手机曲库共享：仅在你手动开启共享后，电脑通过本地 Wi-Fi 或手机热点直接访问本机；不经过互联网，也不会上传到云端。",
                                ),
                                fontSize = 12.5.sp,
                                lineHeight = 19.sp,
                                color = colorScheme.onSurfaceVariant,
                            )
                        }
                    },
                ),
            ),
        ),
    )
}

// ---------------------------------------------------------------------------
// Standard R1 row builders
// ---------------------------------------------------------------------------

@Composable
private fun R1SwitchRow(
    title: String,
    sub: String = "",
    checked: Boolean,
    onChange: (Boolean) -> Unit,
) {
    val colorScheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .clickable { onChange(!checked) }
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                title,
                fontSize = 13.5.sp,
                lineHeight = 19.sp,
                fontWeight = FontWeight.Medium,
                color = colorScheme.onSurface,
            )
            if (sub.isNotEmpty()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    sub,
                    fontSize = 11.5.sp,
                    lineHeight = 16.sp,
                    color = colorScheme.onSurfaceVariant,
                )
            }
        }
        Spacer(Modifier.width(12.dp))
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun R1LinkRow(
    title: String,
    sub: String = "",
    rightText: String = "",
    onClick: () -> Unit,
) {
    val colorScheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                title,
                fontSize = 13.5.sp,
                lineHeight = 19.sp,
                fontWeight = FontWeight.Medium,
                color = colorScheme.onSurface,
            )
            if (sub.isNotEmpty()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    sub,
                    fontSize = 11.5.sp,
                    lineHeight = 16.sp,
                    color = colorScheme.onSurfaceVariant,
                )
            }
        }
        if (rightText.isNotEmpty()) {
            Spacer(Modifier.width(8.dp))
            Text(rightText, fontSize = 12.sp, color = colorScheme.onSurfaceVariant)
        }
        Spacer(Modifier.width(2.dp))
        Icon(
            Icons.Rounded.ChevronRight,
            contentDescription = null,
            tint = colorScheme.onSurfaceVariant,
            modifier = Modifier.size(18.dp),
        )
    }
}

@Composable
private fun R1ChoiceRow(
    title: String,
    sub: String = "",
    options: List<Pair<String, String>>,
    selectedValue: String,
    onSelect: (String) -> Unit,
    columns: Int = 3,
    stack: Boolean = options.size >= 3,
) {
    val colorScheme = MaterialTheme.colorScheme
    if (!stack) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = 52.dp)
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(
                    title,
                    fontSize = 13.5.sp,
                    lineHeight = 19.sp,
                    fontWeight = FontWeight.Medium,
                    color = colorScheme.onSurface,
                )
                if (sub.isNotEmpty()) {
                    Spacer(Modifier.height(2.dp))
                    Text(
                        sub,
                        fontSize = 11.5.sp,
                        lineHeight = 16.sp,
                        color = colorScheme.onSurfaceVariant,
                    )
                }
            }
            Spacer(Modifier.width(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                options.forEach { (value, label) ->
                    ChoicePill(
                        label = label,
                        selected = selectedValue == value,
                    ) {
                        onSelect(value)
                    }
                }
            }
        }
    } else {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
        ) {
            Text(
                title,
                fontSize = 13.5.sp,
                lineHeight = 19.sp,
                fontWeight = FontWeight.Medium,
                color = colorScheme.onSurface,
            )
            if (sub.isNotEmpty()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    sub,
                    fontSize = 11.5.sp,
                    lineHeight = 16.sp,
                    color = colorScheme.onSurfaceVariant,
                )
            }
            Spacer(Modifier.height(8.dp))
            options.chunked(columns.coerceAtLeast(1)).forEach { chunk ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 3.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    chunk.forEach { (value, label) ->
                        ChoicePill(
                            label = label,
                            selected = selectedValue == value,
                            modifier = Modifier.weight(1f),
                        ) {
                            onSelect(value)
                        }
                    }
                    if (chunk.size < columns) {
                        repeat(columns - chunk.size) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun R1SliderRow(
    title: String,
    value: Float,
    valueRange: ClosedFloatingPointRange<Float>,
    valueText: String,
    onValueChange: (Float) -> Unit,
) {
    val colorScheme = MaterialTheme.colorScheme
    var local by remember(value) { mutableFloatStateOf(value) }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                title,
                fontSize = 13.sp,
                fontWeight = FontWeight.Medium,
                color = colorScheme.onSurface,
                modifier = Modifier.weight(1f),
            )
            Text(
                valueText,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = colorScheme.primary,
            )
        }
        Slider(
            value = local.coerceIn(valueRange.start, valueRange.endInclusive),
            onValueChange = {
                local = it
                onValueChange(it)
            },
            valueRange = valueRange,
        )
    }
}

@Composable
private fun R1AccentRow(
    title: String,
    sub: String,
    selectedAccent: String,
    onSelect: (String) -> Unit,
) {
    val colorScheme = MaterialTheme.colorScheme
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 10.dp),
    ) {
        Text(
            title,
            fontSize = 13.5.sp,
            lineHeight = 19.sp,
            fontWeight = FontWeight.Medium,
            color = colorScheme.onSurface,
        )
        Spacer(Modifier.height(2.dp))
        Text(sub, fontSize = 11.5.sp, lineHeight = 16.sp, color = colorScheme.onSurfaceVariant)
        Spacer(Modifier.height(10.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            accents.forEach { choice ->
                val col = choice.color
                val isSelected = selectedAccent == choice.id
                Box(
                    modifier = Modifier
                        .size(30.dp)
                        .clip(CircleShape)
                        .background(col)
                        .border(
                            width = if (isSelected) 2.dp else 1.dp,
                            color = if (isSelected) colorScheme.onSurface else colorScheme.outline.copy(alpha = 0.6f),
                            shape = CircleShape,
                        )
                        .clickable { onSelect(choice.id) },
                    contentAlignment = Alignment.Center,
                ) {
                    if (isSelected) {
                        Icon(
                            Icons.Rounded.Check,
                            contentDescription = null,
                            tint = colorScheme.onPrimary,
                            modifier = Modifier.size(15.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun R1PermissionHintRow(
    text: String,
    buttonLabel: String,
    accentText: Boolean,
    onClick: () -> Unit,
) {
    val colorScheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text,
            modifier = Modifier.weight(1f),
            fontSize = 12.sp,
            lineHeight = 17.sp,
            color = if (accentText) colorScheme.primary else colorScheme.onSurfaceVariant,
        )
        Spacer(Modifier.width(8.dp))
        TextButton(onClick = onClick) {
            Text(buttonLabel, fontSize = 12.sp)
        }
    }
}

// ---------------------------------------------------------------------------
// Real Android helpers & preserved private components
// ---------------------------------------------------------------------------

private fun readNotificationsEnabled(context: Context): Boolean =
    ContextCompat.getSystemService(context, NotificationManager::class.java)
        ?.areNotificationsEnabled() ?: true

private fun openAppNotificationSettings(context: Context) {
    val intent = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
        .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
    val opened = runCatching { context.startActivity(intent) }.isSuccess
    if (!opened) {
        runCatching {
            context.startActivity(
                Intent(
                    Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                    Uri.parse("package:${context.packageName}"),
                ),
            )
        }
    }
}

private fun copyCustomWallpaper(context: Context, uri: Uri): String? {
    return try {
        val mime = context.contentResolver.getType(uri) ?: "image/png"
        val extension = when {
            mime.contains("jpeg") -> "jpg"
            mime.contains("webp") -> "webp"
            mime.contains("bmp") -> "bmp"
            else -> "png"
        }
        val dir = File(context.filesDir, "themes").apply { mkdirs() }
        val destination = File(dir, "custom-wallpaper.$extension")
        context.contentResolver.openInputStream(uri)?.use { input ->
            destination.outputStream().use { output -> input.copyTo(output) }
        } ?: return null
        destination.absolutePath
    } catch (_: Throwable) {
        null
    }
}

private fun requestOverlayPermission(context: Context) {
    val intent = Intent(
        Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
        Uri.parse("package:${context.packageName}"),
    )
    runCatching { context.startActivity(intent) }.onFailure {
        context.startActivity(
            Intent(
                Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.parse("package:${context.packageName}"),
            ),
        )
    }
}

private fun requestWidgetPin(context: Context, unavailable: String) {
    val manager = AppWidgetManager.getInstance(context)
    val provider = ComponentName(context, LiltWidgetProvider::class.java)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
        manager.isRequestPinAppWidgetSupported
    ) {
        manager.requestPinAppWidget(provider, null, null)
    } else {
        Toast.makeText(context, unavailable, Toast.LENGTH_LONG).show()
    }
}

@Composable
private fun FloatingColorRow(
    title: String,
    color: Int,
    resetLabel: String?,
    onPick: () -> Unit,
    onReset: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            fontSize = 13.5.sp,
            fontWeight = FontWeight.Medium,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.weight(1f),
        )
        if (resetLabel != null) {
            TextButton(onClick = onReset) { Text(resetLabel, fontSize = 12.sp) }
        }
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(CircleShape)
                .background(Color(color))
                .border(1.dp, MaterialTheme.colorScheme.outline, CircleShape)
                .clickable(onClick = onPick),
        )
    }
}

@Composable
private fun FloatingLyricPreview(played: Int, unplayed: Int) {
    val text = t("Played part / remaining part", "已播放部分 / 未播放部分")
    Canvas(Modifier.fillMaxWidth().height(40.dp)) {
        val paint = AndroidPaint(AndroidPaint.ANTI_ALIAS_FLAG).apply {
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            textSize = 20.sp.toPx()
        }
        val x = 2.dp.toPx()
        val baseline = size.height * 0.68f
        paint.color = unplayed
        drawContext.canvas.nativeCanvas.drawText(text, x, baseline, paint)
        val textWidth = paint.measureText(text)
        drawContext.canvas.nativeCanvas.save()
        drawContext.canvas.nativeCanvas.clipRect(
            x,
            0f,
            x + textWidth * 0.55f,
            size.height,
        )
        paint.color = played
        drawContext.canvas.nativeCanvas.drawText(text, x, baseline, paint)
        drawContext.canvas.nativeCanvas.restore()
    }
}

@Composable
private fun LyricsColorDialog(
    initial: Int,
    onDismiss: () -> Unit,
    onSave: (Int) -> Unit,
) {
    val hsv = remember(initial) {
        FloatArray(3).also { AndroidColor.colorToHSV(initial, it) }
    }
    var hue by remember { mutableFloatStateOf(hsv[0]) }
    var saturation by remember { mutableFloatStateOf(hsv[1]) }
    var brightness by remember { mutableFloatStateOf(hsv[2]) }
    val color = AndroidColor.HSVToColor(floatArrayOf(hue, saturation, brightness))
        .or(0xFF000000.toInt())
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(t("Lyric color", "歌词颜色")) },
        text = {
            Column {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(38.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(Color(color)),
                )
                Spacer(Modifier.height(12.dp))
                Text(t("Hue", "色相"), style = MaterialTheme.typography.bodyMedium)
                Slider(value = hue, onValueChange = { hue = it }, valueRange = 0f..360f)
                Text(t("Saturation", "饱和度"), style = MaterialTheme.typography.bodyMedium)
                Slider(
                    value = saturation,
                    onValueChange = { saturation = it },
                    valueRange = 0f..1f,
                )
                Text(t("Brightness", "亮度"), style = MaterialTheme.typography.bodyMedium)
                Slider(
                    value = brightness,
                    onValueChange = { brightness = it },
                    valueRange = 0f..1f,
                )
            }
        },
        confirmButton = {
            TextButton(onClick = { onSave(color) }) {
                Text(t("Use color", "使用此颜色"))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(t("Cancel", "取消")) }
        },
    )
}
