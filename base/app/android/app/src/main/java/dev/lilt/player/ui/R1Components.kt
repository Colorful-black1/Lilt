package dev.lilt.player.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import dev.lilt.player.library.eqCurvePoints
import dev.lilt.player.library.mixArgb
import dev.lilt.player.library.wcagContrastRatio
import kotlin.math.roundToInt

/** Coordinates open left-swipe rows so only one drawer stays open at a time. */
class R1SwipeHost {
    var openId by mutableStateOf<Long?>(null)
}

/**
 * Process-wide default coordinator (overridable with `CompositionLocalProvider(LocalR1SwipeHost provides ...)`),
 * so rows on any screen close each other's swipe drawers even without a custom provider wrapper.
 */
val LocalR1SwipeHost = staticCompositionLocalOf { R1SwipeHost() }

/**
 * R1 capsule filter/option pill. [onClick] is the last parameter so both
 * `ChoicePill(label, selected) { ... }` (trailing lambda, existing call sites)
 * and `ChoicePill(label = ..., selected = ..., modifier = ..., onClick = ...)` compile.
 */
@Composable
fun ChoicePill(
    label: String,
    selected: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val r1 = LocalR1Colors.current
    val shape = RoundedCornerShape(999.dp)
    val bg = if (selected) r1.accentSoft else MaterialTheme.colorScheme.surfaceVariant
    val textColor = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant
    val borderColor = if (selected) r1.accent.copy(alpha = 0.38f) else Color.Transparent
    Surface(
        shape = shape,
        color = bg,
        border = BorderStroke(1.dp, borderColor),
        modifier = modifier.defaultMinSize(minHeight = 34.dp),
    ) {
        Box(
            modifier = Modifier
                .clip(shape)
                .clickable(onClick = onClick)
                .defaultMinSize(minHeight = 34.dp)
                .padding(horizontal = 14.dp, vertical = 6.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = label,
                fontSize = 13.sp,
                lineHeight = 17.sp,
                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                color = textColor,
                maxLines = 1,
            )
        }
    }
}

/**
 * R1 anchored overflow/dropdown menu with a right-aligned popup (right edge ~12dp from screen right).
 *
 * Purely controlled API — [trigger] receives a `toggle` callback to pass straight to your button's `onClick`:
 *
 * ```kotlin
 * var menuOpen by remember { mutableStateOf(false) }
 * R1DropdownMenu(
 *     expanded = menuOpen,
 *     onExpandedChange = { menuOpen = it },
 *     trigger = { toggle -> IconButton(onClick = toggle) { Icon(Icons.Rounded.MoreVert, null) } },
 * ) {
 *     R1MenuItem(text = "下一首播放", onClick = { menuOpen = false; /* action */ })
 * }
 * ```
 */
@Composable
fun R1DropdownMenu(
    expanded: Boolean,
    onExpandedChange: (Boolean) -> Unit,
    trigger: @Composable (onClick: () -> Unit) -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    var anchorRect by remember { mutableStateOf<Rect?>(null) }
    val density = LocalDensity.current
    val marginPx = with(density) { 12.dp.roundToPx() }
    val edgePx = with(density) { 8.dp.roundToPx() }
    val gapPx = with(density) { 4.dp.roundToPx() }
    val maxMenuHeightDp = (LocalConfiguration.current.screenHeightDp - 32).coerceAtLeast(120).dp

    Box(modifier = Modifier.onGloballyPositioned { coords -> anchorRect = coords.boundsInWindow() }) {
        trigger({ onExpandedChange(!expanded) })

        if (expanded) {
            val capturedAnchor = remember(anchorRect) {
                anchorRect?.let {
                    IntRect(
                        it.left.roundToInt(),
                        it.top.roundToInt(),
                        it.right.roundToInt(),
                        it.bottom.roundToInt(),
                    )
                }
            }
            val positionProvider = remember(capturedAnchor, marginPx, edgePx, gapPx) {
                object : PopupPositionProvider {
                    override fun calculatePosition(
                        anchorBounds: IntRect,
                        windowSize: IntSize,
                        layoutDirection: LayoutDirection,
                        popupContentSize: IntSize,
                    ): IntOffset {
                        val anchor = capturedAnchor ?: anchorBounds
                        val minX = edgePx
                        val maxX = maxOf(minX, windowSize.width - popupContentSize.width - edgePx)
                        val targetRight = windowSize.width - marginPx
                        val x = (targetRight - popupContentSize.width).coerceIn(minX, maxX)

                        val minY = edgePx
                        val maxY = maxOf(minY, windowSize.height - popupContentSize.height - edgePx)
                        val belowY = anchor.bottom + gapPx
                        val aboveY = anchor.top - popupContentSize.height - gapPx
                        val y = when {
                            belowY + popupContentSize.height <= windowSize.height - edgePx -> belowY
                            aboveY >= edgePx -> aboveY
                            else -> belowY
                        }.coerceIn(minY, maxY)
                        return IntOffset(x, y)
                    }
                }
            }

            Popup(
                popupPositionProvider = positionProvider,
                onDismissRequest = { onExpandedChange(false) },
                properties = PopupProperties(
                    focusable = true,
                    dismissOnBackPress = true,
                    dismissOnClickOutside = true,
                ),
            ) {
                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = MaterialTheme.colorScheme.surfaceContainerHigh,
                    contentColor = MaterialTheme.colorScheme.onSurface,
                    shadowElevation = 12.dp,
                    tonalElevation = 3.dp,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
                    modifier = Modifier
                        .widthIn(min = 196.dp, max = 280.dp)
                        .heightIn(max = maxMenuHeightDp),
                ) {
                    Column(
                        modifier = Modifier
                            .verticalScroll(rememberScrollState())
                            .padding(vertical = 6.dp),
                        content = content,
                    )
                }
            }
        }
    }
}

/** Menu row with optional leading icon, selected/danger tinting and composable trailing slot. */
@Composable
fun R1MenuItem(
    text: String,
    onClick: () -> Unit,
    icon: ImageVector? = null,
    enabled: Boolean = true,
    danger: Boolean = false,
    selected: Boolean = false,
    trailing: (@Composable () -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val textColor = when {
        !enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f)
        danger -> MaterialTheme.colorScheme.error
        selected -> MaterialTheme.colorScheme.primary
        else -> MaterialTheme.colorScheme.onSurface
    }
    val iconTint = when {
        !enabled -> MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.45f)
        danger -> MaterialTheme.colorScheme.error
        selected -> MaterialTheme.colorScheme.primary
        else -> MaterialTheme.colorScheme.onSurfaceVariant
    }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 44.dp)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = iconTint,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(12.dp))
        }
        Text(
            text = text,
            fontSize = 14.sp,
            lineHeight = 19.sp,
            color = textColor,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        if (trailing != null) {
            Spacer(Modifier.width(8.dp))
            trailing()
        }
    }
}

@Composable
fun R1MenuDivider() {
    HorizontalDivider(
        modifier = Modifier.padding(vertical = 4.dp),
        thickness = 1.dp,
        color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.6f),
    )
}

/** Opaque R1 card (`colorScheme.surface`) with 1dp R1 outline and optional tap action. */
@Composable
fun R1Card(
    modifier: Modifier = Modifier,
    corner: Dp = LocalR1Colors.current.radiusCard,
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    Surface(
        color = MaterialTheme.colorScheme.surface,
        contentColor = MaterialTheme.colorScheme.onSurface,
        shape = RoundedCornerShape(corner),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
        tonalElevation = 0.dp,
        shadowElevation = 0.dp,
        modifier = modifier,
    ) {
        Column(
            modifier = if (onClick != null) Modifier.liltClickable(onClick = onClick) else Modifier,
            content = content,
        )
    }
}

/** Grouped settings/list section: accent group title (+ optional subtitle) above an [R1Card]. */
@Composable
fun R1GroupCard(
    title: String,
    subtitle: String? = null,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier = modifier) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 4.dp, end = 4.dp, bottom = 8.dp),
        ) {
            Text(
                text = title,
                fontSize = 12.sp,
                lineHeight = 16.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.primary,
            )
            if (subtitle != null) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = subtitle,
                    fontSize = 12.sp,
                    lineHeight = 16.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        R1Card(
            modifier = Modifier.fillMaxWidth(),
            content = content,
        )
    }
}

/** Alias for [R1GroupCard] so `R1SectionCard` and `R1GroupCard` call sites both resolve. */
@Composable
fun R1SectionCard(
    title: String,
    subtitle: String? = null,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    R1GroupCard(
        title = title,
        subtitle = subtitle,
        modifier = modifier,
        content = content,
    )
}

private fun darkenHeroStop(argb: Long, initialBlackMix: Float): Long {
    var c = mixArgb(argb or 0xFF000000L, 0xFF000000L, initialBlackMix) or 0xFF000000L
    var guard = 0
    while (wcagContrastRatio(0xFFF8F3EEL, c) < 5.0 && guard < 24) {
        c = mixArgb(c, 0xFF000000L, 0.12f) or 0xFF000000L
        guard++
    }
    return c
}

/**
 * Cover-derived hero gradient dark enough for `#F8F3EE` light copy (every stop >= 5:1 contrast
 * against `#F8F3EE`).
 */
@Composable
fun r1HeroBrush(albumId: Long): Brush {
    val colors = rememberCoverColors(albumId)
    val start = remember(colors) { darkenHeroStop(colorToArgbLong(colors.tint), 0.52f) }
    val mid = remember(colors) { darkenHeroStop(colorToArgbLong(colors.base), 0.35f) }
    val end = remember(colors) { darkenHeroStop(colorToArgbLong(colors.deep), 0.10f) }
    return remember(start, mid, end) {
        Brush.linearGradient(listOf(Color(start), Color(mid), Color(end)))
    }
}

@Composable
fun rememberR1HeroBrush(albumId: Long, fallbackSeed: Long = albumId): Brush =
    r1HeroBrush(if (albumId > 0L) albumId else fallbackSeed)

/** Accent-tinted surface gradient for stats/insight cards (keeps `r1.text` high contrast). */
@Composable
fun r1AccentHeroBrush(): Brush {
    val r1 = LocalR1Colors.current
    val top = lerp(r1.surface, r1.accent, if (r1.dark) 0.22f else 0.12f)
    return remember(top, r1.surface) {
        Brush.linearGradient(listOf(top, r1.surface))
    }
}

/** 10-band EQ response curve (Catmull-Rom from [eqCurvePoints]) with 0 dB reference and band dots. */
@Composable
fun R1EqCurve(
    gains: List<Float>,
    enabled: Boolean,
    modifier: Modifier = Modifier,
) {
    val points = remember(gains) { eqCurvePoints(gains, subdivisions = 8) }
    val lineColor = if (enabled) MaterialTheme.colorScheme.primary else LocalR1Colors.current.muted
    val referenceColor = MaterialTheme.colorScheme.outline
    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(86.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(MaterialTheme.colorScheme.background.copy(alpha = 0.45f))
            .padding(horizontal = 12.dp, vertical = 10.dp),
    ) {
        val w = size.width
        val h = size.height
        val midY = h * 0.5f
        drawLine(
            color = referenceColor,
            start = Offset(0f, midY),
            end = Offset(w, midY),
            strokeWidth = 1.dp.toPx(),
            pathEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 8f)),
        )
        if (points.isNotEmpty()) {
            val curvePath = Path()
            val fillPath = Path()
            points.forEachIndexed { index, (nx, ny) ->
                val px = nx * w
                val py = ny * h
                if (index == 0) {
                    curvePath.moveTo(px, py)
                    fillPath.moveTo(px, py)
                } else {
                    curvePath.lineTo(px, py)
                    fillPath.lineTo(px, py)
                }
            }
            fillPath.lineTo(w, h)
            fillPath.lineTo(0f, h)
            fillPath.close()
            drawPath(fillPath, color = lineColor.copy(alpha = 0.14f))
            drawPath(
                curvePath,
                color = lineColor,
                style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round),
            )
        }
        for (i in 0 until 10) {
            val raw = gains.getOrElse(i) { 0f }
            val g = (if (raw.isNaN()) 0f else raw).coerceIn(-15f, 15f)
            val cx = (i / 9f) * w
            val cy = ((15f - g) / 30f) * h
            drawCircle(color = lineColor, radius = 2.6.dp.toPx(), center = Offset(cx, cy))
        }
    }
}
