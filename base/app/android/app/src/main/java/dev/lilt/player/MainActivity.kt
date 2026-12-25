package dev.lilt.player

import android.Manifest
import android.app.Activity
import android.app.RecoverableSecurityException
import android.content.ContentUris
import android.content.Intent
import android.content.pm.PackageManager
import android.database.ContentObserver
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.provider.Settings
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.IntentSenderRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Box
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.core.view.WindowCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import dev.lilt.player.ui.AlbumDetailScreen
import dev.lilt.player.ui.AboutScreen
import dev.lilt.player.ui.ArtistDetailScreen
import dev.lilt.player.ui.DeleteSongDialog
import dev.lilt.player.ui.DuplicatesScreen
import dev.lilt.player.ui.HomeScreen
import dev.lilt.player.ui.LiltMotion
import dev.lilt.player.ui.LiltTheme
import dev.lilt.player.ui.LiltThemeBackground
import dev.lilt.player.ui.LyricsScreen
import dev.lilt.player.ui.LyricsPlayerScreen
import dev.lilt.player.ui.LocalR1Colors
import dev.lilt.player.ui.MissingFilesScreen
import dev.lilt.player.ui.PlayerScreen
import dev.lilt.player.ui.PlaylistScreen
import dev.lilt.player.ui.QueueDetailScreen
import dev.lilt.player.ui.QuarkFinderScreen
import dev.lilt.player.ui.R1AppShell
import dev.lilt.player.ui.R1LibraryScreen
import dev.lilt.player.ui.R1QueuesHubScreen
import dev.lilt.player.ui.RulesScreen
import dev.lilt.player.ui.SearchScreen
import dev.lilt.player.ui.SettingsScreen
import dev.lilt.player.ui.TagEditorScreen
import dev.lilt.player.ui.t
import dev.lilt.player.data.ScanState
import dev.lilt.player.data.SongEntity

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val vm: LiltViewModel = viewModel()
            val theme by vm.theme.collectAsStateWithLifecycle()
            val accent by vm.accent.collectAsStateWithLifecycle()
            val themePack by vm.themePack.collectAsStateWithLifecycle()
            val customThemeImage by vm.customThemeImage.collectAsStateWithLifecycle()
            val language by vm.language.collectAsStateWithLifecycle()
            LiltTheme(
                theme = theme,
                accentId = accent,
                language = language,
                themePack = themePack,
                customWallpaper = customThemeImage,
            ) {
                val resolvedDark = LocalR1Colors.current.dark
                LaunchedEffect(resolvedDark) {
                    WindowCompat.getInsetsController(window, window.decorView).apply {
                        isAppearanceLightStatusBars = !resolvedDark
                        isAppearanceLightNavigationBars = !resolvedDark
                    }
                }
                LiltThemeBackground {
                    LiltRoot(vm)
                }
            }
        }
    }
}

private fun audioPermission(): String =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU)
        Manifest.permission.READ_MEDIA_AUDIO
    else Manifest.permission.READ_EXTERNAL_STORAGE

private fun hasPermission(context: android.content.Context, permission: String): Boolean =
    ContextCompat.checkSelfPermission(context, permission) == PackageManager.PERMISSION_GRANTED

@Composable
private fun LiltRoot(vm: LiltViewModel) {
    val context = LocalContext.current
    val lifecycle = LocalLifecycleOwner.current
    var granted by remember { mutableStateOf(hasPermission(context, audioPermission())) }
    var needsPermissionScan by remember { mutableStateOf(!granted) }
    var permissionDenied by rememberSaveable { mutableStateOf(false) }
    val nav = rememberNavController()
    val audioLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        granted = ok
        permissionDenied = !ok
        // The granted-state effect owns scanning, including permission recovery.
    }
    val notificationLauncher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { }
    val deleteTarget by vm.deleteTarget.collectAsStateWithLifecycle()
    val deleteFailedText = t("Could not delete the local file", "无法删除本地文件")
    val deleteCancelledText = t("Cancelled", "已取消")
    val deleteResultLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.StartIntentSenderForResult(),
    ) { result ->
        val song = vm.pendingFileDeleteSong()
        vm.setPendingFileDelete(null)
        if (song != null) {
            if (result.resultCode == Activity.RESULT_OK) {
                vm.deleteLocalSong(song)
            } else {
                Toast.makeText(context, deleteCancelledText, Toast.LENGTH_SHORT).show()
            }
        }
    }
    val writePermissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { grantedWrite ->
        val song = vm.pendingFileDeleteSong()
        vm.setPendingFileDelete(null)
        if (song != null) {
            if (!grantedWrite) {
                Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
            } else {
                val uri = ContentUris.withAppendedId(
                    MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
                    song.mediaId,
                )
                val deleted = runCatching {
                    context.contentResolver.delete(uri, null, null)
                }.getOrDefault(0)
                if (deleted > 0) {
                    vm.deleteLocalSong(song)
                } else {
                    Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
                }
            }
        }
    }
    fun startLocalFileDelete(song: SongEntity) {
        val uri = ContentUris.withAppendedId(
            MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
            song.mediaId,
        )
        when {
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.R -> {
                vm.setPendingFileDelete(song)
                val request = runCatching {
                    MediaStore.createDeleteRequest(
                        context.contentResolver,
                        listOf(uri),
                    )
                }.getOrNull()
                if (request == null) {
                    vm.setPendingFileDelete(null)
                    Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
                } else {
                    deleteResultLauncher.launch(
                        IntentSenderRequest.Builder(request.intentSender).build(),
                    )
                }
            }
            Build.VERSION.SDK_INT == Build.VERSION_CODES.Q -> {
                vm.setPendingFileDelete(song)
                try {
                    val deleted = context.contentResolver.delete(uri, null, null)
                    vm.setPendingFileDelete(null)
                    if (deleted > 0) {
                        vm.deleteLocalSong(song)
                    } else {
                        Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
                    }
                } catch (error: RecoverableSecurityException) {
                    deleteResultLauncher.launch(
                        IntentSenderRequest.Builder(
                            error.userAction.actionIntent.intentSender,
                        ).build(),
                    )
                } catch (_: SecurityException) {
                    vm.setPendingFileDelete(null)
                    Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
                }
            }
            else -> {
                if (hasPermission(context, Manifest.permission.WRITE_EXTERNAL_STORAGE)) {
                    val deleted = runCatching {
                        context.contentResolver.delete(uri, null, null)
                    }.getOrDefault(0)
                    if (deleted > 0) {
                        vm.deleteLocalSong(song)
                    } else {
                        Toast.makeText(context, deleteFailedText, Toast.LENGTH_SHORT).show()
                    }
                } else {
                    vm.setPendingFileDelete(song)
                    writePermissionLauncher.launch(
                        Manifest.permission.WRITE_EXTERNAL_STORAGE,
                    )
                }
            }
        }
    }
    val floatingLyrics by vm.floatingLyrics.collectAsStateWithLifecycle()
    var overlayAllowed by remember { mutableStateOf(Settings.canDrawOverlays(context)) }
    val mediaObserver = remember(context) {
        object : ContentObserver(Handler(Looper.getMainLooper())) {
            private fun notifyChanged() {
                if (hasPermission(context, audioPermission())) vm.onMediaStoreChanged()
            }

            override fun onChange(selfChange: Boolean) {
                notifyChanged()
            }

            override fun onChange(selfChange: Boolean, uri: Uri?) {
                notifyChanged()
            }
        }
    }

    DisposableEffect(lifecycle) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                val audioGranted = hasPermission(context, audioPermission())
                granted = audioGranted
                overlayAllowed = Settings.canDrawOverlays(context)
                vm.refreshFloatingOverlay()
                // Coming back from a file manager or settings can carry
                // MediaStore changes made while the observer was inactive.
                if (audioGranted) vm.scanSilently()
            }
        }
        lifecycle.lifecycle.addObserver(observer)
        onDispose { lifecycle.lifecycle.removeObserver(observer) }
    }

    DisposableEffect(lifecycle, granted) {
        val resolver = context.contentResolver
        var observing = false

        fun startObserving() {
            if (!granted || observing) return
            resolver.registerContentObserver(
                MediaStore.Audio.Media.EXTERNAL_CONTENT_URI,
                true,
                mediaObserver,
            )
            observing = true
        }

        fun stopObserving() {
            if (!observing) return
            resolver.unregisterContentObserver(mediaObserver)
            observing = false
        }

        startObserving()
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_START -> startObserving()
                Lifecycle.Event.ON_STOP -> stopObserving()
                else -> Unit
            }
        }
        lifecycle.lifecycle.addObserver(observer)
        onDispose {
            lifecycle.lifecycle.removeObserver(observer)
            stopObserving()
        }
    }

    LaunchedEffect(floatingLyrics, overlayAllowed, granted) {
        if (granted) vm.refreshFloatingOverlay()
    }

    LaunchedEffect(granted) {
        if (granted) {
            if (needsPermissionScan || vm.scanState.value is ScanState.Idle ||
                (vm.scanState.value as? ScanState.Error)?.permissionDenied == true
            ) vm.scanSilently()
            needsPermissionScan = false
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
                !hasPermission(context, Manifest.permission.POST_NOTIFICATIONS)
            ) {
                notificationLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        } else {
            needsPermissionScan = true
        }
    }

    if (!granted) {
        PermissionScreen(
            denied = permissionDenied,
            onRequest = { audioLauncher.launch(audioPermission()) },
            onSettings = {
                context.startActivity(
                    Intent(
                        Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                        Uri.parse("package:${context.packageName}"),
                    )
                )
            },
        )
        return
    }

    Box(Modifier.fillMaxSize()) {
        LiltNavHost(vm = vm, nav = nav)
        deleteTarget?.let { song ->
            DeleteSongDialog(
                song = song,
                onDismiss = vm::cancelDeleteSong,
                onConfirmRemove = { vm.removeSongFromLibrary(song) },
                onConfirmLocal = {
                    vm.cancelDeleteSong()
                    startLocalFileDelete(song)
                },
            )
        }
    }
}

@Composable
private fun LiltNavHost(vm: LiltViewModel, nav: NavHostController) {
    val backStackEntry by nav.currentBackStackEntryAsState()
    val route = backStackEntry?.destination?.route
    val onLyricsScreen = route == "lyrics-view/{id}" || route == "lyrics/{id}"
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    var resumed by remember {
        mutableStateOf(lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED))
    }
    DisposableEffect(lifecycle) {
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_RESUME -> resumed = true
                Lifecycle.Event.ON_PAUSE -> resumed = false
                else -> Unit
            }
        }
        lifecycle.addObserver(observer)
        onDispose { lifecycle.removeObserver(observer) }
    }
    // Suppress the floating lyrics only while this activity is actually showing
    // its own lyrics page; pressing Home must bring the overlay back.
    val suppressFloatingLyrics = resumed && onLyricsScreen
    DisposableEffect(vm, suppressFloatingLyrics) {
        vm.setLyricsScreenVisible(suppressFloatingLyrics)
        onDispose {
            if (suppressFloatingLyrics) vm.setLyricsScreenVisible(false)
        }
    }
    R1AppShell(nav = nav, vm = vm, route = route) { shellModifier ->
        LiltNavHostGraph(vm = vm, nav = nav, modifier = shellModifier)
    }
}

@Composable
private fun LiltNavHostGraph(vm: LiltViewModel, nav: NavHostController, modifier: Modifier) {
    NavHost(
        navController = nav,
        modifier = modifier,
        startDestination = "home",
        enterTransition = {
            fadeIn(tween(220, easing = LiltMotion.EaseOut)) +
                slideInHorizontally { it / 22 }
        },
        exitTransition = { fadeOut(tween(150)) },
        popEnterTransition = { fadeIn(tween(200)) },
        popExitTransition = {
            fadeOut(tween(160)) + slideOutHorizontally { it / 26 }
        },
    ) {
        composable("home") {
            HomeScreen(
                vm = vm,
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") { launchSingleTop = true } },
                onOpenSettings = { nav.navigate("settings") },
                onOpenSearch = { nav.navigate("search") { launchSingleTop = true } },
                onOpenRules = { nav.navigate("rules") },
                onOpenPlaylist = { nav.navigate("playlist/$it") },
                onOpenAlbum = { name, albumId -> nav.navigate("album/${Uri.encode(name)}/$albumId") },
                onOpenArtist = { nav.navigate("artist/${Uri.encode(it)}") },
                onEditTags = { nav.navigate("tags/$it") },
                onOpenLibraryTab = { tab ->
                    nav.navigate("library/$tab") {
                        popUpTo("home") { inclusive = false }
                        launchSingleTop = true
                    }
                },
                onOpenEqualizer = { nav.navigate("equalizer") },
                onOpenQuarkFinder = { nav.navigate("quark-finder") },
                onOpenQueue = { queueId -> nav.navigate("queue/$queueId") },
            )
        }
        composable("library") {
            R1LibraryScreen(
                vm = vm,
                initialTab = "songs",
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") { launchSingleTop = true } },
                onOpenSettings = { nav.navigate("settings") },
                onOpenSearch = { nav.navigate("search") { launchSingleTop = true } },
                onOpenRules = { nav.navigate("rules") },
                onOpenPlaylist = { nav.navigate("playlist/$it") },
                onOpenAlbum = { name, albumId -> nav.navigate("album/${Uri.encode(name)}/$albumId") },
                onOpenArtist = { nav.navigate("artist/${Uri.encode(it)}") },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable("library/{tab}") { entry ->
            R1LibraryScreen(
                vm = vm,
                initialTab = entry.arguments?.getString("tab") ?: "songs",
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") { launchSingleTop = true } },
                onOpenSettings = { nav.navigate("settings") },
                onOpenSearch = { nav.navigate("search") { launchSingleTop = true } },
                onOpenRules = { nav.navigate("rules") },
                onOpenPlaylist = { nav.navigate("playlist/$it") },
                onOpenAlbum = { name, albumId -> nav.navigate("album/${Uri.encode(name)}/$albumId") },
                onOpenArtist = { nav.navigate("artist/${Uri.encode(it)}") },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable(
            "player",
            enterTransition = {
                fadeIn(tween(230)) + slideInVertically(tween(LiltMotion.ScreenMs, easing = LiltMotion.EaseOut)) { it / 3 }
            },
            exitTransition = { fadeOut(tween(160)) },
            popEnterTransition = { fadeIn(tween(200)) },
            popExitTransition = {
                fadeOut(tween(190)) +
                    slideOutVertically(tween(LiltMotion.ScreenMs, easing = LiltMotion.EaseOut)) { it / 3 }
            },
        ) {
            PlayerScreen(
                vm = vm,
                onBack = { nav.popBackStack() },
                onOpenQueues = { nav.navigate("queues") },
                onOpenEqualizer = { nav.navigate("equalizer") },
                onOpenLyrics = { nav.navigate("lyrics/$it") },
                onOpenLyricsView = { nav.navigate("lyrics-view/$it") },
                onEditTags = { nav.navigate("tags/$it") },
                onOpenQuarkFinder = { nav.navigate("quark-finder") },
            )
        }
        composable("lyrics/{id}") { entry ->
            val id = entry.arguments?.getString("id")?.toLongOrNull() ?: return@composable
            LyricsScreen(vm = vm, mediaId = id, onBack = { nav.popBackStack() })
        }
        composable(
            "lyrics-view/{id}",
            enterTransition = {
                fadeIn(tween(240)) + slideInVertically(tween(LiltMotion.ScreenMs, easing = LiltMotion.EaseOut)) { it / 4 }
            },
            popExitTransition = {
                fadeOut(tween(190)) + slideOutVertically(tween(LiltMotion.ScreenMs)) { it / 4 }
            },
        ) { entry ->
            val id = entry.arguments?.getString("id")?.toLongOrNull() ?: return@composable
            LyricsPlayerScreen(
                vm = vm,
                mediaId = id,
                onBack = { nav.popBackStack() },
                onEdit = { editId -> nav.navigate("lyrics/$editId") },
            )
        }
        composable("tags/{id}") { entry ->
            val id = entry.arguments?.getString("id")?.toLongOrNull() ?: return@composable
            TagEditorScreen(vm = vm, mediaId = id, onBack = { nav.popBackStack() })
        }
        composable("queues") {
            R1QueuesHubScreen(
                vm = vm,
                onBack = null,
                onOpenQueue = { nav.navigate("queue/$it") },
            )
        }
        composable("queues-hub") {
            R1QueuesHubScreen(
                vm = vm,
                onBack = null,
                onOpenQueue = { nav.navigate("queue/$it") },
            )
        }
        composable("queue/{id}") { entry ->
            val id = entry.arguments?.getString("id")?.toLongOrNull() ?: return@composable
            QueueDetailScreen(
                vm = vm,
                queueId = id,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = {
                    if (!nav.popBackStack("queues", inclusive = false)) nav.navigate("queues")
                },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable("playlist/{id}") { entry ->
            val id = entry.arguments?.getString("id")?.toLongOrNull() ?: return@composable
            PlaylistScreen(
                vm = vm,
                playlistId = id,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable("album/{name}/{albumId}") { entry ->
            val name = entry.arguments?.getString("name")?.let(Uri::decode) ?: return@composable
            val albumId = entry.arguments?.getString("albumId")?.toLongOrNull() ?: -1L
            AlbumDetailScreen(
                vm = vm,
                albumName = name,
                albumId = albumId,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable("artist/{name}") { entry ->
            val name = entry.arguments?.getString("name")?.let(Uri::decode) ?: return@composable
            ArtistDetailScreen(
                vm = vm,
                artistName = name,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") },
                onEditTags = { nav.navigate("tags/$it") },
            )
        }
        composable("settings") {
            SettingsScreen(
                vm = vm,
                onBack = { nav.popBackStack() },
                onOpenRules = { nav.navigate("rules") },
                onOpenMissingFiles = { nav.navigate("missing") },
                onOpenDuplicates = { nav.navigate("duplicates") },
                onOpenAbout = { nav.navigate("about") },
                onOpenEqualizer = { nav.navigate("equalizer") },
            )
        }
        composable("missing") {
            MissingFilesScreen(vm, onBack = { nav.popBackStack() })
        }
        composable("duplicates") {
            DuplicatesScreen(vm, onBack = { nav.popBackStack() })
        }
        composable("equalizer") {
            dev.lilt.player.ui.EqualizerScreen(vm, onBack = { nav.popBackStack() })
        }
        composable("rules") {
            RulesScreen(vm, onBack = { nav.popBackStack() })
        }
        composable("about") {
            AboutScreen(vm = vm, onBack = { nav.popBackStack() })
        }
        composable("search") {
            SearchScreen(
                vm = vm,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") },
                onOpenPlaylist = { nav.navigate("playlist/$it") },
                onOpenAlbum = { name, albumId -> nav.navigate("album/${Uri.encode(name)}/$albumId") },
                onOpenArtist = { nav.navigate("artist/${Uri.encode(it)}") },
                onEditTags = { nav.navigate("tags/$it") },
                onOpenQuarkFinder = { nav.navigate("quark-finder") },
            )
        }
        composable("quark-finder") {
            QuarkFinderScreen(
                vm = vm,
                onBack = { nav.popBackStack() },
                onOpenPlayer = { nav.navigate("player") },
                onOpenQueues = { nav.navigate("queues") },
            )
        }
    }
}

@Composable
private fun PermissionScreen(denied: Boolean, onRequest: () -> Unit, onSettings: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(androidx.compose.foundation.layout.WindowInsets.systemBars.asPaddingValues())
            .verticalScroll(rememberScrollState())
            .background(MaterialTheme.colorScheme.background)
            .padding(28.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Icon(
            Icons.Rounded.FolderOpen,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
            modifier = Modifier.size(56.dp),
        )
        Spacer(Modifier.height(20.dp))
        Text(
            t("Your music stays here", "你的音乐留在这里"),
            style = MaterialTheme.typography.headlineMedium,
            color = MaterialTheme.colorScheme.onBackground,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(10.dp))
        Text(
            t(
                "Lilt needs permission to read audio files on this phone. Your library, playlists and listening history stay on this device.",
                "Lilt 需要读取手机上的音频文件。曲库、歌单与收听记录都保存在本机。",
            ),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(10.dp))
        Text(
            t(
                "Online lyrics are on by default and can be turned off in Settings. Looking up lyrics sends only the song title, artist, album and duration — never your audio files, paths or listening history. Apart from that, the app goes online only when you check for updates in About.",
                "在线歌词默认开启，可在设置中关闭。查找歌词时只发送歌名、艺术家、专辑和时长——不会上传音频文件、路径或收听记录。除此之外，只有在「关于」页手动检查更新时才会联网。",
            ),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(24.dp))
        if (denied) {
            Text(
                t(
                    "Audio access was not granted, so Lilt cannot find or play your local songs. You can retry, or enable Music and audio in the app's system settings.",
                    "尚未获得音频权限，Lilt 无法查找和播放本地歌曲。你可以重试，或在系统应用设置中允许「音乐和音频」访问。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(16.dp))
        }
        Button(onClick = onRequest, modifier = Modifier.clip(RoundedCornerShape(22.dp))) {
            Text(if (denied) t("Try audio access again", "重新授予音频权限") else t("Allow audio access", "允许访问音频"))
        }
        Spacer(Modifier.height(8.dp))
        OutlinedButton(onClick = onSettings) {
            Icon(Icons.Rounded.Settings, null, modifier = Modifier.size(17.dp))
            Spacer(Modifier.width(6.dp))
            Text(t("Open app settings", "打开应用设置"))
        }
    }
}
