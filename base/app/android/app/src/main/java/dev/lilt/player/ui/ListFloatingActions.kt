package dev.lilt.player.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.MyLocation
import androidx.compose.material.icons.rounded.VerticalAlignTop
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

/**
 * The pair of round buttons Kugou floats over a long list: "back to top" above
 * "locate current song".
 *
 * The phone app used to draw the locate button in the list header, at the top of
 * the page. That put it out of thumb reach and made it disappear the moment the
 * header scrolled away. This overlay keeps both actions at the right edge near
 * the thumb, and — like Kugou — stays invisible until the list moves:
 *
 *  * hidden on open,
 *  * revealed by any scroll,
 *  * five seconds after the scroll settles it fades back out,
 *  * the next scroll brings it back and restarts the timer.
 *
 * The locate button only exists when there is a playing row in this list, and
 * the back-to-top button only while the list is scrolled down, so neither
 * offers a tap that would do nothing.
 *
 * Callers position it inside a `Box` that wraps the list, e.g.
 * `Modifier.align(Alignment.BottomEnd).padding(end = 12.dp, bottom = 14.dp)`.
 *
 * @param currentItemIndex the LazyColumn item index of the playing row, or -1
 *   when the playing song is not in this list.
 */
@Composable
fun SongListFloatingActions(
    listState: LazyListState,
    currentItemIndex: Int,
    modifier: Modifier = Modifier,
) {
    val scope = rememberCoroutineScope()
    val reduceMotion = LocalReduceMotion.current
    var visible by remember { mutableStateOf(false) }

    // collectLatest cancels a pending hide-delay as soon as scrolling resumes,
    // so every new scroll both shows the buttons and restarts the 5 s timer.
    LaunchedEffect(listState) {
        snapshotFlow { listState.isScrollInProgress }.collectLatest { scrolling ->
            if (scrolling) {
                visible = true
            } else {
                delay(HIDE_AFTER_MS)
                visible = false
            }
        }
    }

    val showTop = visible && listState.canScrollBackward
    val showLocate = visible && currentItemIndex >= 0

    val enter = if (reduceMotion) {
        fadeIn(tween(0))
    } else {
        fadeIn(tween(EnterMs)) + scaleIn(tween(EnterMs), initialScale = 0.9f) +
            slideInVertically(tween(EnterMs)) { it / 4 }
    }
    val exit = if (reduceMotion) {
        fadeOut(tween(0))
    } else {
        fadeOut(tween(ExitMs)) + scaleOut(tween(ExitMs), targetScale = 0.9f) +
            slideOutVertically(tween(ExitMs)) { it / 4 }
    }

    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(10.dp),
        horizontalAlignment = Alignment.End,
    ) {
        AnimatedVisibility(visible = showTop, enter = enter, exit = exit) {
            FloatingCircleButton(
                icon = Icons.Rounded.VerticalAlignTop,
                description = t("Back to top", "回到顶部"),
                onClick = { scope.launch { listState.animateScrollToItem(0) } },
            )
        }
        AnimatedVisibility(visible = showLocate, enter = enter, exit = exit) {
            FloatingCircleButton(
                icon = Icons.Rounded.MyLocation,
                description = t("Locate current song", "定位当前歌曲"),
                onClick = { scope.launch { listState.animateScrollToItem(currentItemIndex) } },
            )
        }
    }
}

@Composable
private fun FloatingCircleButton(
    icon: ImageVector,
    description: String,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .size(46.dp)
            .shadow(6.dp, CircleShape)
            .clip(CircleShape)
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .liltClickable(pressedScale = 0.9f, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            icon,
            contentDescription = description,
            tint = MaterialTheme.colorScheme.primary,
            modifier = Modifier.size(22.dp),
        )
    }
}

private const val HIDE_AFTER_MS = 5_000L
private const val EnterMs = 160
private const val ExitMs = 180
