package dev.lilt.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavHostController
import dev.lilt.player.LiltViewModel
import dev.lilt.player.data.SongEntity
import dev.lilt.player.library.R1BottomChrome
import dev.lilt.player.library.r1BottomChromeForRoute
import dev.lilt.player.library.r1MainTabTargetRoute
import dev.lilt.player.library.restartOnPrevious

private data class R1TabSpec(val id: String, val icon: ImageVector, val en: String, val zh: String)

private val R1_TABS = listOf(
    R1TabSpec("home", Icons.Rounded.Home, "Home", "首页"),
    R1TabSpec("library", Icons.Rounded.LibraryMusic, "Library", "曲库"),
    R1TabSpec("search", Icons.Rounded.Search, "Search", "搜索"),
    R1TabSpec("queues", Icons.Rounded.QueueMusic, "Queues", "队列"),
)

fun navigateToMainTab(nav: NavHostController, tabId: String, currentRoute: String?) {
    val target = r1MainTabTargetRoute(tabId)
    if (currentRoute == target) return
    if (target == "home") {
        if (!nav.popBackStack("home", inclusive = false)) {
            nav.navigate("home") { launchSingleTop = true }
        }
    } else {
        nav.navigate(target) {
            popUpTo("home") { inclusive = false }
            launchSingleTop = true
        }
    }
}

/**
 * Persistent R1 outer chrome wrapping NavHost. Individual screens never render their own
 * bottom mini player or QueueButton strip, so chrome never duplicates across routes.
 */
@Composable
fun R1AppShell(
    nav: NavHostController,
    vm: LiltViewModel,
    route: String?,
    content: @Composable (Modifier) -> Unit,
) {
    val chrome: R1BottomChrome = r1BottomChromeForRoute(route)
    val r1 = LocalR1Colors.current
    val bgColor = if (r1.pack == "custom") Color.Transparent else MaterialTheme.colorScheme.background
    val hasBottomChrome = chrome.showMini || chrome.showTabs
    val navBottomOnly = WindowInsets.navigationBars.only(WindowInsetsSides.Bottom)

    Column(Modifier.fillMaxSize().background(bgColor)) {
        Box(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .then(if (hasBottomChrome) Modifier.consumeWindowInsets(navBottomOnly) else Modifier),
        ) {
            content(Modifier.fillMaxSize())
        }

        if (hasBottomChrome) {
            Column(
                Modifier
                    .fillMaxWidth()
                    .background(if (r1.pack == "custom") Color.Transparent else MaterialTheme.colorScheme.background),
            ) {
                if (chrome.showMini) {
                    R1FloatingMiniPlayer(
                        vm = vm,
                        onOpenPlayer = {
                            if (route != "player") nav.navigate("player") { launchSingleTop = true }
                        },
                    )
                }
                if (chrome.showTabs) {
                    R1BottomTabBar(
                        activeTab = chrome.activeTab.orEmpty(),
                        onSelect = { tabId -> navigateToMainTab(nav, tabId, route) },
                    )
                    Spacer(
                        Modifier
                            .fillMaxWidth()
                            .background(r1.surfaceLow)
                            .windowInsetsPadding(WindowInsets.navigationBars),
                    )
                } else {
                    // Mini-only routes (details & quark-finder): 4dp extra gap below MiniPlayer's
                    // own 4dp vertical padding gives the 8dp bottom gap from mobile-r1.css, then
                    // the real system navigation-bar inset.
                    Spacer(
                        Modifier
                            .fillMaxWidth()
                            .background(MaterialTheme.colorScheme.background)
                            .padding(bottom = 4.dp)
                            .windowInsetsPadding(WindowInsets.navigationBars),
                    )
                }
            }
        }
    }
}

@Composable
private fun R1BottomTabBar(activeTab: String, onSelect: (String) -> Unit) {
    val r1 = LocalR1Colors.current
    Column(Modifier.fillMaxWidth().background(r1.surfaceLow)) {
        Box(Modifier.fillMaxWidth().height(1.dp).background(MaterialTheme.colorScheme.outline))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(62.dp)
                .padding(start = 6.dp, end = 6.dp, top = 5.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            R1_TABS.forEach { tab ->
                val selected = activeTab == tab.id
                val contentColor = if (selected) MaterialTheme.colorScheme.onSurface
                else MaterialTheme.colorScheme.onSurfaceVariant
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .clip(RoundedCornerShape(14.dp))
                        .selectable(
                            selected = selected,
                            onClick = { onSelect(tab.id) },
                            role = Role.Tab,
                        ),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.Center,
                ) {
                    Box(
                        modifier = Modifier
                            .width(48.dp)
                            .height(28.dp)
                            .clip(RoundedCornerShape(999.dp))
                            .background(if (selected) r1.accentSoft else Color.Transparent),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            tab.icon,
                            contentDescription = null,
                            tint = if (selected) MaterialTheme.colorScheme.primary
                            else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(21.dp),
                        )
                    }
                    Spacer(Modifier.height(3.dp))
                    Text(
                        text = t(tab.en, tab.zh),
                        fontSize = 11.sp,
                        lineHeight = 13.sp,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                        color = contentColor,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

@Composable
private fun R1FloatingMiniPlayer(vm: LiltViewModel, onOpenPlayer: () -> Unit) {
    val state by vm.player.collectAsStateWithLifecycle()
    if (state.title.isBlank()) return
    val allSongs by vm.allSongs.collectAsStateWithLifecycle()
    val songsById = remember(allSongs) { allSongs.associateBy { it.mediaId } }
    val favoriteIds by vm.favoriteIds.collectAsStateWithLifecycle()
    val previousAlways by vm.previousAlways.collectAsStateWithLifecycle()
    val positionState = vm.positionMs.collectAsStateWithLifecycle()

    val previousRestarts by remember(previousAlways) {
        derivedStateOf { restartOnPrevious(positionState.value, previousAlways) }
    }
    val nextLabel = t("Next", "下一首")
    val previousLabel = t("Previous", "上一首")
    val restartLabel = t("Restart", "从头播放")
    val currentTrack = MiniTrack(state.mediaId, state.title, state.artist, state.albumId)
    val nextPreview = state.nextMediaId?.let { id ->
        songsById[id]?.let { song -> MiniTrackPreview(song.toR1MiniTrack(), nextLabel) }
    }
    val previousPreview = when {
        previousRestarts && state.mediaId > 0 ->
            MiniTrackPreview(currentTrack, restartLabel, restartsCurrent = true)
        else -> state.previousMediaId?.let { id ->
            songsById[id]?.let { song -> MiniTrackPreview(song.toR1MiniTrack(), previousLabel) }
        }
    }

    MiniPlayer(
        state = state,
        positionMs = positionState,
        currentTrack = currentTrack,
        nextPreview = nextPreview,
        previousPreview = previousPreview,
        isFavorite = state.mediaId in favoriteIds,
        onOpen = onOpenPlayer,
        onToggle = vm::togglePlayPause,
        onNext = vm::next,
        onPrevious = vm::previous,
        onCyclePlaybackMode = vm::cyclePlaybackMode,
        onToggleFavorite = { if (state.mediaId > 0) vm.toggleFavorite(state.mediaId) },
    )
}

private fun SongEntity.toR1MiniTrack() = MiniTrack(
    mediaId = mediaId,
    title = title,
    artist = artist.ifBlank { "Unknown artist" },
    albumId = albumId,
)
