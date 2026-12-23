package dev.lilt.player.ui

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
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Backup
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.PlayCircle
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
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
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.LockScreenActivity
import dev.lilt.player.data.UpdateChecker
import dev.lilt.player.data.BackupPreview
import dev.lilt.player.data.ScanState
import dev.lilt.player.library.DEFAULT_FLOATING_PLAYED_COLOR
import dev.lilt.player.library.DEFAULT_FLOATING_UNPLAYED_COLOR
import dev.lilt.player.library.FLOATING_WIDTH_MAX_DP
import dev.lilt.player.library.FLOATING_WIDTH_MIN_DP
import dev.lilt.player.widget.LiltWidgetProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.roundToInt

private enum class SettingsCategory {
    Home,
    General,
    Library,
    Playback,
    Lyrics,
    Data,
}

@Composable
private fun SettingsCategory.title(): String = when (this) {
    SettingsCategory.Home -> t("Settings", "设置")
    SettingsCategory.General -> t("General", "通用")
    SettingsCategory.Library -> t("Library", "曲库")
    SettingsCategory.Playback -> t("Playback", "播放")
    SettingsCategory.Lyrics -> t("Lyrics", "歌词")
    SettingsCategory.Data -> t("Data", "数据")
}

@Composable
private fun SettingsCategory.icon(): ImageVector = when (this) {
    SettingsCategory.Home -> Icons.Rounded.Tune
    SettingsCategory.General -> Icons.Rounded.Tune
    SettingsCategory.Library -> Icons.Rounded.LibraryMusic
    SettingsCategory.Playback -> Icons.Rounded.PlayCircle
    SettingsCategory.Lyrics -> Icons.Rounded.Lyrics
    SettingsCategory.Data -> Icons.Rounded.Backup
}

@Composable
fun SettingsScreen(
    vm: LiltViewModel,
    onBack: () -> Unit,
    onOpenRules: () -> Unit,
    onOpenMissingFiles: () -> Unit,
    onOpenDuplicates: () -> Unit,
    onOpenAbout: () -> Unit,
    onOpenEqualizer: () -> Unit,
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
    val removedSongCount by vm.removedSongCount.collectAsStateWithLifecycle()

    val context = LocalContext.current
    val wallpaperPicker = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        if (uri != null) {
            val saved = copyCustomWallpaper(context, uri)
            if (saved != null) {
                vm.setCustomThemeImage(saved)
                vm.setThemePack("custom")
            }
        }
    }
    val lifecycle = LocalLifecycleOwner.current
    val effectivePlayedColor = floatingPlayedColor ?: DEFAULT_FLOATING_PLAYED_COLOR
    val effectiveUnplayedColor = floatingUnplayedColor ?: DEFAULT_FLOATING_UNPLAYED_COLOR
    var colorTarget by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) { vm.refreshMissingFiles() }
    val isChinese = language == "zh"
    fun countText(count: Int, one: String, many: String, zh: String): String =
        "$count " + if (isChinese) zh else if (count == 1) one else many
    var overlayAllowed by remember { mutableStateOf(Settings.canDrawOverlays(context)) }
    DisposableEffect(lifecycle) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                overlayAllowed = Settings.canDrawOverlays(context)
                vm.refreshFloatingOverlay()
            }
        }
        lifecycle.lifecycle.addObserver(observer)
        onDispose { lifecycle.lifecycle.removeObserver(observer) }
    }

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

    var categoryName by rememberSaveable { mutableStateOf(SettingsCategory.Home.name) }
    val category = SettingsCategory.valueOf(categoryName)
    val reduceMotion = LocalReduceMotion.current
    BackHandler(enabled = category != SettingsCategory.Home) {
        categoryName = SettingsCategory.Home.name
    }

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        topBar = {
            AppBar(
                title = category.title(),
                onBack = {
                    if (category == SettingsCategory.Home) onBack()
                    else categoryName = SettingsCategory.Home.name
                },
            )
        },
    ) { inner ->
        AnimatedContent(
            targetState = category,
            transitionSpec = {
                if (reduceMotion) {
                    fadeIn(tween(0)) togetherWith fadeOut(tween(0))
                } else {
                    val forward = targetState != SettingsCategory.Home
                    val enter = fadeIn(
                        tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
                    ) + slideInHorizontally(
                        tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
                    ) { width -> if (forward) width / 10 else -width / 10 }
                    val exit = fadeOut(tween(LiltMotion.FastMs)) + slideOutHorizontally(
                        tween(LiltMotion.StandardMs, easing = LiltMotion.EaseOut),
                    ) { width -> if (forward) -width / 14 else width / 14 }
                    enter togetherWith exit
                }
            },
            modifier = Modifier.fillMaxSize().padding(inner),
            label = "settings-category",
        ) { currentCategory ->
            val category = currentCategory
            val settingsScroll = rememberScrollState()
            Column(
                modifier = Modifier.fillMaxSize().verticalScroll(settingsScroll)
                    .padding(horizontal = 18.dp),
            ) {
            if (category == SettingsCategory.Home) {
                SettingsCategoryList(
                    onOpen = { categoryName = it.name },
                    onOpenAbout = onOpenAbout,
                )
                Spacer(Modifier.height(40.dp))
                return@Column
            }

            if (category == SettingsCategory.General) {
            SettingCard(t("Appearance", "外观")) {
                SettingLabel(t("Theme pack", "主题皮肤"))
                Column(
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                    modifier = Modifier.padding(vertical = 8.dp),
                ) {
                    ThemePack.values().toList().chunked(3).forEach { row ->
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            row.forEach { pack ->
                                ChoicePill(
                                    if (language == "zh") pack.zh else pack.en,
                                    selected = themePack == pack.id,
                                ) {
                                    vm.setThemePack(pack.id)
                                    // The custom pack is the wallpaper. Ask for
                                    // one straight away instead of leaving the
                                    // user on a shell with no image.
                                    if (pack == ThemePack.Custom && customThemeImage == null) {
                                        wallpaperPicker.launch("image/*")
                                    }
                                }
                            }
                        }
                    }
                }
                if (themePack == "classic") {
                    Spacer(Modifier.height(4.dp))
                    SettingLabel(t("Theme", "主题"))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(vertical = 8.dp)) {
                        listOf(
                            "black" to t("Black", "纯黑"),
                            "dark" to t("Dark", "深色"),
                            "light" to t("Light", "浅色"),
                            "system" to t("System", "跟随系统"),
                        ).forEach { (id, label) ->
                            ChoicePill(label, selected = theme == id) { vm.setTheme(id) }
                        }
                    }
                    Spacer(Modifier.height(10.dp))
                    SettingLabel(t("Accent", "强调色"))
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(vertical = 10.dp)) {
                        accents.forEach { choice ->
                            Box(
                                modifier = Modifier
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .background(choice.color)
                                    .clickable { vm.setAccent(choice.id) },
                                contentAlignment = Alignment.Center,
                            ) {
                                if (accent == choice.id) {
                                    Icon(Icons.Rounded.Check, null, tint = Color(0xFF201A12), modifier = Modifier.size(18.dp))
                                }
                            }
                        }
                    }
                } else {
                    if (themePack == "custom") {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.padding(vertical = 4.dp),
                        ) {
                            Button(onClick = { wallpaperPicker.launch("image/*") }) {
                                Text(t("Choose wallpaper", "选择壁纸"))
                            }
                            if (customThemeImage != null) {
                                TextButton(
                                    onClick = {
                                        vm.setCustomThemeImage(null)
                                        // Without a wallpaper the pack would only
                                        // show its fallback shell, so return to a
                                        // normal skin like the desktop build does.
                                        vm.setThemePack(ThemePack.Classic.id)
                                    },
                                ) {
                                    Text(t("Clear", "清除"))
                                }
                                Text(
                                    File(customThemeImage!!).name,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                    }
                }
            }

            Spacer(Modifier.height(12.dp))
            SettingCard(t("Language", "语言")) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ChoicePill("English", selected = language == "en") { vm.setLanguage("en") }
                    ChoicePill("中文", selected = language == "zh") { vm.setLanguage("zh") }
                }
            }
            }

            if (category == SettingsCategory.Library) {
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Library", "曲库")) {
                SettingSwitch(
                    title = t("Include-only folders", "仅包含指定文件夹"),
                    checked = includeOnly,
                ) { vm.setIncludeOnly(it) }
                SettingLink(
                    title = t("Folder rules", "文件夹规则"),
                    onClick = onOpenRules,
                )
                SettingLink(
                    title = t("Missing files", "失效文件"),
                    onClick = onOpenMissingFiles,
                )
                SettingLink(
                    title = t("Duplicate songs", "重复歌曲"),
                    onClick = onOpenDuplicates,
                )
                Row(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(t("Device scan", "设备扫描"), style = MaterialTheme.typography.titleMedium)
                        Text(
                            when (val state = scan) {
                                is ScanState.Scanning -> t("Scanning… ${state.seen} found", "正在扫描… 已找到 ${state.seen} 首")
                                is ScanState.Done -> t(
                                    "${allSongs.size} songs in the library · ${songs.size} visible",
                                    "曲库中有 ${allSongs.size} 首歌 · 当前显示 ${songs.size} 首",
                                )
                                is ScanState.Error -> state.message
                                else -> t(
                                    "${allSongs.size} songs in the library · ${songs.size} visible",
                                    "曲库中有 ${allSongs.size} 首歌 · 当前显示 ${songs.size} 首",
                                )
                            },
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    TextButton(onClick = vm::scan) {
                        Icon(Icons.Rounded.Refresh, null, modifier = Modifier.size(17.dp))
                        Spacer(Modifier.width(5.dp))
                        Text(t("Rescan", "重新扫描"))
                    }
                }
            }
            }

            if (category == SettingsCategory.Playback) {
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Audio", "音频")) {
                SettingLink(
                    title = t("Equalizer", "均衡器"),
                    onClick = onOpenEqualizer,
                )
                SettingLabel(t("Previous button", "上一首按钮"))
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ChoicePill(t("Restart after 10s", "10 秒后重播"), selected = !previousAlways) { vm.setPreviousAlways(false) }
                    ChoicePill(t("Always previous", "总是上一首"), selected = previousAlways) { vm.setPreviousAlways(true) }
                }
                SettingLabel(t("Play counts after", "计入播放的阈值"))
                Row(
                    modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    listOf(10, 30, 50, 90).forEach { value ->
                        ChoicePill(
                            label = "$value%",
                            selected = minPlayPercent == value,
                        ) { vm.setMinPlayPercent(value) }
                    }
                }
                FadeSlider(
                    title = t("Fade in on play", "播放淡入"),
                    valueMs = fadeIn,
                    onChange = vm::setFadeInMs,
                )
                FadeSlider(
                    title = t("Fade out on pause", "暂停淡出"),
                    valueMs = fadeOut,
                    onChange = vm::setFadeOutMs,
                )
                SettingSwitch(
                    title = t("Audio visualizer", "音频可视化"),
                    checked = visualizer,
                ) { vm.setVisualizer(it) }
            }
            }

            if (category == SettingsCategory.Lyrics) {
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Lyrics", "歌词")) {
                LyricsDisplaySlider(
                    title = t("Font size", "字号"),
                    value = lyricsFontSize,
                    range = 12f..24f,
                    steps = 23,
                    format = { "%.1f sp".format(it) },
                    zoom = true,
                    onChange = vm::setLyricsFontSize,
                )
                LyricsDisplaySlider(
                    title = t("Opacity", "透明度"),
                    value = lyricsOpacity,
                    range = 0.35f..1f,
                    steps = 12,
                    format = { "${(it * 100).roundToInt()} %" },
                    onChange = vm::setLyricsOpacity,
                )
                Spacer(Modifier.height(6.dp))
                Text(
                    LYRICS_PREVIEW_TITLE,
                    style = TextStyle(
                        fontSize = (lyricsFontSize + 2f).sp,
                        lineHeight = (lyricsFontSize * 1.45f).sp,
                        fontWeight = FontWeight.SemiBold,
                    ),
                    color = MaterialTheme.colorScheme.primary.copy(alpha = lyricsOpacity),
                )
                Text(
                    LYRICS_PREVIEW_BODY,
                    style = TextStyle(
                        fontSize = lyricsFontSize.sp,
                        lineHeight = (lyricsFontSize * 1.45f).sp,
                    ),
                    color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = lyricsOpacity),
                )
                val restoredText = t("Lyric appearance restored", "歌词外观已恢复默认")
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                ) {
                    TextButton(
                        onClick = {
                            vm.resetLyricsAppearance()
                            Toast.makeText(context, restoredText, Toast.LENGTH_SHORT).show()
                        },
                    ) {
                        Text(t("Restore defaults", "恢复默认"))
                    }
                }
            }

            Spacer(Modifier.height(12.dp))
            SettingCard(t("Online lyrics", "在线歌词")) {
                SettingSwitch(
                    title = t("Fetch lyrics while playing", "播放时获取歌词"),
                    checked = onlineLyrics,
                ) { vm.setOnlineLyrics(it) }

                Spacer(Modifier.height(6.dp))
                Text(
                    t("Preferred source", "首选歌词源"),
                    style = MaterialTheme.typography.labelLarge,
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(
                        "auto" to t("Automatic", "自动"),
                        "netease" to t("NetEase", "网易云"),
                        "qq" to t("QQ Music", "QQ音乐"),
                        "lrclib" to "LRCLIB",
                    ).forEach { (value, label) ->
                        FilterChip(
                            selected = lyricsProvider == value,
                            onClick = { vm.setLyricsProvider(value) },
                            label = { Text(label) },
                        )
                    }
                }
                SettingSwitch(
                    title = t("Convert to Simplified Chinese", "转换为简体中文"),
                    checked = lyricsSimplified,
                ) { vm.setLyricsSimplified(it) }
                SettingSwitch(
                    title = t("Show translation", "显示翻译"),
                    checked = lyricsTranslation,
                ) { vm.setLyricsTranslation(it) }

                Row(
                    modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TextButton(onClick = { vm.clearLyricsFetchCache() }) {
                        Text(t("Clear cache", "清理缓存"))
                    }
                    if (lyricsCacheStatus.isNotBlank()) {
                        Text(
                            lyricsCacheStatus,
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                }
            }

            Spacer(Modifier.height(12.dp))
            SettingCard(t("Floating lyrics", "悬浮歌词")) {
                SettingSwitch(
                    title = t("Show over other apps", "在其他应用上层显示"),
                    checked = floatingLyrics,
                ) { enabled ->
                    vm.setFloatingLyrics(enabled)
                    overlayAllowed = Settings.canDrawOverlays(context)
                    if (enabled && !overlayAllowed) {
                        requestOverlayPermission(context)
                    }
                }
                if (floatingLyrics && !overlayAllowed) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            t(
                                "Overlay permission is not granted yet.",
                                "尚未授予悬浮窗权限。",
                            ),
                            modifier = Modifier.weight(1f),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        TextButton(onClick = { requestOverlayPermission(context) }) {
                            Text(t("Grant", "去授权"))
                        }
                    }
                }
                SettingSwitch(
                    title = t("Lock position and controls", "锁定位置与控件"),
                    checked = floatingLocked,
                ) { vm.setFloatingLyricsLocked(it) }
                LyricsDisplaySlider(
                    title = t("Floating size", "悬浮歌词字号"),
                    value = floatingFontSize,
                    range = 18f..44f,
                    steps = 51,
                    format = { "%.1f sp".format(it) },
                    zoom = true,
                    onChange = vm::setFloatingFontSize,
                )
                LyricsDisplaySlider(
                    title = t("Floating width", "悬浮歌词宽度"),
                    value = floatingWidthDp.toFloat(),
                    range = FLOATING_WIDTH_MIN_DP.toFloat()..FLOATING_WIDTH_MAX_DP.toFloat(),
                    steps = 17,
                    format = { "${it.roundToInt()} dp" },
                    onChange = { vm.setFloatingWidthDp(it.roundToInt()) },
                )
                FloatingColorRow(
                    title = t("Played color", "已播放颜色"),
                    color = effectivePlayedColor,
                    resetLabel = if (floatingPlayedColor != null) t("Default", "默认") else null,
                    onPick = { colorTarget = "played" },
                    onReset = { vm.setFloatingPlayedColor(null) },
                )
                FloatingColorRow(
                    title = t("Unplayed color", "未播放颜色"),
                    color = effectiveUnplayedColor,
                    resetLabel = if (floatingUnplayedColor != null) t("Default", "默认") else null,
                    onPick = { colorTarget = "unplayed" },
                    onReset = { vm.setFloatingUnplayedColor(null) },
                )
                FloatingLyricPreview(
                    played = effectivePlayedColor,
                    unplayed = effectiveUnplayedColor,
                )
                colorTarget?.let { target ->
                    LyricsColorDialog(
                        initial = if (target == "played") {
                            effectivePlayedColor
                        } else {
                            effectiveUnplayedColor
                        },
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
                Spacer(Modifier.height(8.dp))
                val widgetUnavailable = t(
                    "Add Lilt from your launcher's widget picker.",
                    "请在桌面启动器的小部件列表中添加 Lilt。",
                )
                SettingLink(
                    t("Add home screen widget", "添加主屏小部件"),
                ) {
                    requestWidgetPin(context, widgetUnavailable)
                }
            }
            }

            if (category == SettingsCategory.Playback) {
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Lock screen", "锁屏")) {
                SettingSwitch(
                    title = t("Show the player on the lock screen", "锁屏显示播放界面"),
                    checked = lockScreenPlayer,
                ) { enabled ->
                    vm.setLockScreenPlayer(enabled)
                    overlayAllowed = Settings.canDrawOverlays(context)
                    if (enabled && !overlayAllowed) requestOverlayPermission(context)
                }
                if (lockScreenPlayer && !overlayAllowed) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            t(
                                "Overlay permission is not granted yet, so automatic display may be blocked.",
                                "尚未授予悬浮窗权限，自动弹出可能被系统拦截。",
                            ),
                            modifier = Modifier.weight(1f),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        TextButton(onClick = { requestOverlayPermission(context) }) {
                            Text(t("Grant", "去授权"))
                        }
                    }
                }
                LockScreenPreviewControl(vm)
            }
            }

            if (category == SettingsCategory.Data) {
            if (removedSongCount > 0) {
                Spacer(Modifier.height(12.dp))
                SettingCard(t("Removed songs", "已移除的歌曲")) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            "$removedSongCount " + t("removed", "首已移除"),
                            modifier = Modifier.weight(1f),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        TextButton(onClick = vm::restoreRemovedSongs) {
                            Text(t("Restore", "恢复"))
                        }
                    }
                }
            }
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Backup & restore", "备份与恢复")) {
                SettingLink(
                    t("Export backup", "导出备份"),
                ) {
                    if (!backupBusy) {
                        val stamp = SimpleDateFormat("yyyyMMdd-HHmm", Locale.US)
                            .format(Date())
                        createBackup.launch("lilt-backup-$stamp.json")
                    }
                }
                SettingLink(
                    t("Restore backup", "恢复备份"),
                ) {
                    if (!backupBusy) openBackup.launch(arrayOf("*/*"))
                }
                if (backupBusy) {
                    Text(
                        t("Working…", "处理中…"),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            }

            if (category == SettingsCategory.Playback) {
            Spacer(Modifier.height(12.dp))
            SettingCard(t("Queues", "队列")) {
                SettingSwitch(
                    title = t("Remember queue positions", "记住队列位置"),
                    checked = rememberPositions,
                ) { vm.setRememberQueuePositions(it) }
                SettingLabel(t("Same-name queue", "同名队列"))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
                    ChoicePill(t("Replace", "替换"), selected = conflict == "replace") { vm.setQueueConflict("replace") }
                    ChoicePill(t("Merge", "合并"), selected = conflict == "merge") { vm.setQueueConflict("merge") }
                }
            }
            }

            Spacer(Modifier.height(40.dp))
        }
        }
    }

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
}

private const val LYRICS_PREVIEW_TITLE = "Glass horizon, open wide"
private const val LYRICS_PREVIEW_BODY = "A steady pulse beneath the floor"

@Composable
private fun LockScreenPreviewControl(vm: LiltViewModel) {
    val playerState by vm.player.collectAsStateWithLifecycle()
    val context = LocalContext.current
    TextButton(
        onClick = {
            context.startActivity(
                Intent(context, LockScreenActivity::class.java).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    putExtra(LockScreenActivity.EXTRA_PREVIEW, true)
                },
            )
        },
        enabled = playerState.mediaId > 0L,
    ) {
        Text(t("Preview lock screen", "预览锁屏界面"))
    }
    if (playerState.mediaId <= 0L) {
        Text(
            t(
                "Play a song first to preview the lock screen.",
                "先播放一首歌再预览锁屏界面。",
            ),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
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
private fun LyricsDisplaySlider(
    title: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    steps: Int,
    format: (Float) -> String,
    zoom: Boolean = false,
    onChange: (Float) -> Unit,
) {
    var local by remember(value) { mutableFloatStateOf(value) }
    fun commit(next: Float) {
        local = next.coerceIn(range.start, range.endInclusive)
        onChange(local)
    }
    Column(Modifier.padding(top = 8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                title,
                style = MaterialTheme.typography.bodyLarge,
                modifier = Modifier.weight(1f),
            )
            Text(
                format(local),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (zoom) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = { commit(local - 1f) }) {
                    Text(t("Smaller", "缩小"))
                }
                Slider(
                    value = local,
                    onValueChange = { local = it },
                    valueRange = range,
                    steps = steps,
                    modifier = Modifier.weight(1f),
                    onValueChangeFinished = { onChange(local) },
                )
                TextButton(onClick = { commit(local + 1f) }) {
                    Text(t("Larger", "放大"))
                }
            }
        } else {
            Slider(
                value = local,
                onValueChange = { local = it },
                valueRange = range,
                steps = steps,
                onValueChangeFinished = { onChange(local) },
            )
        }
    }
}

@Composable
private fun FadeSlider(title: String, valueMs: Int, onChange: (Int) -> Unit) {
    var local by remember(valueMs) { mutableFloatStateOf(valueMs.toFloat()) }
    Column(Modifier.padding(top = 10.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                title,
                style = MaterialTheme.typography.bodyLarge,
                modifier = Modifier.weight(1f),
            )
            Text(
                if (local <= 0f) t("Off", "关闭") else "%.1f s".format(local / 1000f),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Slider(
            value = local,
            onValueChange = { local = it },
            valueRange = 0f..4_000f,
            steps = 15,
            onValueChangeFinished = { onChange(local.toInt()) },
        )
    }
}

@Composable
private fun SettingsCategoryList(
    onOpen: (SettingsCategory) -> Unit,
    onOpenAbout: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        listOf(
            SettingsCategory.General,
            SettingsCategory.Library,
            SettingsCategory.Playback,
            SettingsCategory.Lyrics,
            SettingsCategory.Data,
        ).forEach { category ->
            SettingsCategoryRow(
                icon = category.icon(),
                title = category.title(),
                onClick = { onOpen(category) },
            )
        }
        SettingsCategoryRow(
            icon = Icons.Rounded.Info,
            title = t("About", "关于"),
            onClick = onOpenAbout,
        )
    }
}

@Composable
private fun SettingsCategoryRow(
    icon: ImageVector,
    title: String,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(MaterialTheme.colorScheme.surface)
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(42.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.primary.copy(alpha = 0.12f)),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                icon,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.size(22.dp),
            )
        }
        Spacer(Modifier.width(12.dp))
        Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
        Icon(
            Icons.Rounded.ChevronRight,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onSurfaceVariant,
        )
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

@Composable
private fun SettingCard(title: String, content: @Composable () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(MaterialTheme.colorScheme.surface)
            .padding(16.dp),
    ) {
        Text(title.uppercase(), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
        Spacer(Modifier.height(10.dp))
        content()
    }
}

@Composable
private fun SettingLabel(title: String) {
    Text(title, style = MaterialTheme.typography.titleMedium)
}

@Composable
fun ChoicePill(label: String, selected: Boolean, onClick: () -> Unit) {
    Text(
        label,
        modifier = Modifier
            .clip(RoundedCornerShape(16.dp))
            .background(
                if (selected) MaterialTheme.colorScheme.primary
                else MaterialTheme.colorScheme.surfaceVariant
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        style = MaterialTheme.typography.bodyMedium,
        color = if (selected) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
    )
}

@Composable
private fun SettingSwitch(title: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            style = MaterialTheme.typography.titleMedium,
            modifier = Modifier.weight(1f),
        )
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun SettingLink(title: String, onClick: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable(onClick = onClick).padding(vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            style = MaterialTheme.typography.titleMedium,
            modifier = Modifier.weight(1f),
        )
        Icon(Icons.Rounded.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
fun AboutScreen(vm: LiltViewModel, onBack: () -> Unit) {
    val context = LocalContext.current
    val update by vm.updateState.collectAsStateWithLifecycle()
    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        topBar = { AppBar(title = t("About", "关于"), onBack = onBack) },
    ) { inner ->
        Column(
            Modifier.fillMaxSize().padding(inner).verticalScroll(rememberScrollState()).padding(22.dp),
        ) {
            Text("Lilt", style = MaterialTheme.typography.displaySmall, color = MaterialTheme.colorScheme.primary)
            Spacer(Modifier.height(18.dp))
            Text(t("Software update", "软件更新"), style = MaterialTheme.typography.titleLarge)
            Spacer(Modifier.height(4.dp))
            Text(
                "${t("Current version", "当前版本")}: ${update.currentVersion}",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(8.dp))
            when {
                update.checking -> Row(verticalAlignment = Alignment.CenterVertically) {
                    CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Checking GitHub Releases…", "正在检查 GitHub Releases…"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                update.downloading -> {
                    Text(
                        t(
                            "Downloading v${update.latestVersion.orEmpty()}…",
                            "正在下载 v${update.latestVersion.orEmpty()}…",
                        ),
                        style = MaterialTheme.typography.bodyMedium,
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
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error,
                )
                update.downloadedPath != null -> Text(
                    t(
                        "v${update.latestVersion.orEmpty()} downloaded. The system installer will ask for confirmation.",
                        "v${update.latestVersion.orEmpty()} 已下载。系统安装器会再次确认。",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
                update.upToDate -> Text(
                    t(
                        "You are up to date (latest v${update.latestVersion.orEmpty()}).",
                        "已是最新版本（最新 v${update.latestVersion.orEmpty()}）。",
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                update.noRelease -> Text(
                    t("No release has been published yet.", "还没有已发布的版本。"),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                else -> Unit
            }
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(
                    onClick = vm::checkForUpdates,
                    enabled = !update.checking && !update.downloading,
                ) {
                    Text(t("Check for updates", "检查更新"))
                }
                if (update.downloadedPath != null) {
                    Button(onClick = vm::installDownloadedUpdate) {
                        Text(t("Install update", "安装更新"))
                    }
                }
            }
            Spacer(Modifier.height(6.dp))
            Text(
                UpdateChecker.RELEASES_URL,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.primary,
                textDecoration = TextDecoration.Underline,
                modifier = Modifier.clickable {
                    runCatching {
                        context.startActivity(
                            Intent(Intent.ACTION_VIEW, Uri.parse(UpdateChecker.RELEASES_URL)),
                        )
                    }
                },
            )
        }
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
            style = MaterialTheme.typography.titleMedium,
            modifier = Modifier.weight(1f),
        )
        if (resetLabel != null) {
            TextButton(onClick = onReset) { Text(resetLabel) }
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
