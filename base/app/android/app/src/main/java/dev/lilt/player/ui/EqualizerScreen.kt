package dev.lilt.player.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.LiltViewModel
import dev.lilt.player.library.EQ_PRESETS
import dev.lilt.player.library.PreampMode
import dev.lilt.player.library.eqCurvePoints
import dev.lilt.player.library.faderYToGain
import dev.lilt.player.library.formatFaderGainDb
import dev.lilt.player.library.gainToFaderY
import java.util.Locale
import kotlinx.coroutines.delay

private val bandLabels = listOf("31.5", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")

@Composable
fun EqualizerScreen(vm: LiltViewModel, onBack: () -> Unit) {
    val eq by vm.eq.collectAsStateWithLifecycle()
    val eqLayout by vm.eqLayout.collectAsStateWithLifecycle()
    val profile = eq.profile
    LaunchedEffect(Unit) {
        while (true) {
            vm.refreshEq()
            delay(3_000)
        }
    }
    Scaffold(
        modifier = Modifier
            .fillMaxSize()
            .windowInsetsPadding(WindowInsets.statusBars),
        containerColor = MaterialTheme.colorScheme.background,
        topBar = { AppBar(title = t("Equalizer", "均衡器"), onBack = onBack) },
    ) { inner ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(inner)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp)
                .padding(bottom = 24.dp),
        ) {
            Text(
                t("Ten-band real-time EQ, saved per output device.", "十段实时调整，按输出设备保存"),
                fontSize = 12.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 4.dp),
                maxLines = 2,
            )
            Spacer(Modifier.height(10.dp))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    ChoicePill(
                        label = t("Faders", "推子"),
                        selected = eqLayout != "sliders",
                    ) { vm.setEqLayout("faders") }
                    ChoicePill(
                        label = t("Sliders", "滑条"),
                        selected = eqLayout == "sliders",
                    ) { vm.setEqLayout("sliders") }
                }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Switch(
                        checked = profile.enabled,
                        onCheckedChange = vm::setEqEnabled,
                    )
                    Spacer(Modifier.width(4.dp))
                    Text(
                        if (profile.enabled) t("On", "开") else t("Off", "关"),
                        fontSize = 11.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.width(4.dp))
                    TextButton(
                        onClick = {
                            vm.setEqPreset("Flat")
                            vm.setEqPreampMode(PreampMode.Off)
                            vm.setEqBass(0f)
                            vm.setEqVirtualizer(0f)
                            vm.setEqBalance(100f)
                        },
                    ) {
                        Icon(
                            Icons.Rounded.Refresh,
                            contentDescription = null,
                            modifier = Modifier.size(15.dp),
                        )
                        Spacer(Modifier.width(4.dp))
                        Text(t("Reset", "重置"), fontSize = 12.sp)
                    }
                }
            }
            Spacer(Modifier.height(12.dp))

            EqSection(title = t("Output", "输出")) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            eq.deviceName,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                        )
                        Text(
                            t(
                                "The profile follows the active output device.",
                                "配置会跟随当前输出设备。",
                            ),
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Per device", "按设备保存"),
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.width(4.dp))
                    Switch(
                        checked = eq.perDevice,
                        onCheckedChange = vm::setEqPerDevice,
                    )
                }
            }
            Spacer(Modifier.height(10.dp))

            val preampLabel = String.format(Locale.US, "%+.1f dB", profile.preampDb())
            EqSection(
                title = t("Response curve", "响应曲线"),
                trailing = {
                    Text(
                        preampLabel,
                        fontSize = 12.sp,
                        fontFamily = FontFamily.Monospace,
                        color = MaterialTheme.colorScheme.primary,
                    )
                },
            ) {
                EqCurve(
                    gains = profile.gains,
                    enabled = profile.enabled,
                    modifier = Modifier.fillMaxWidth(),
                )
                Text(
                    "31.5 Hz – 16 kHz · ±15 dB",
                    fontSize = 10.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 6.dp),
                )
            }
            Spacer(Modifier.height(14.dp))

            Text(
                t("Presets", "预设") + " (${EQ_PRESETS.size})",
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.primary,
                modifier = Modifier.padding(start = 4.dp, bottom = 8.dp),
            )
            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(EQ_PRESETS.keys.toList()) { name ->
                    ChoicePill(
                        label = name,
                        selected = profile.preset == name,
                    ) { vm.setEqPreset(name) }
                }
            }
            Spacer(Modifier.height(4.dp))

            EqSection(
                title = t("Bands", "频段"),
                trailing = {
                    Text(
                        if (profile.enabled) t("On", "开启") else t("Off", "关闭"),
                        fontSize = 12.sp,
                        color = if (profile.enabled) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSurfaceVariant
                        },
                    )
                },
            ) {
                if (eqLayout == "sliders") {
                    bandLabels.forEachIndexed { index, label ->
                        val gain = profile.gains.getOrElse(index) { 0f }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 1.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                label,
                                fontSize = 12.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.width(44.dp),
                            )
                            Slider(
                                value = gain,
                                onValueChange = { vm.setEqGain(index, it) },
                                valueRange = -15f..15f,
                                enabled = true,
                                modifier = Modifier.weight(1f),
                            )
                            Text(
                                String.format(Locale.US, "%+.1f", gain),
                                fontSize = 11.sp,
                                fontFamily = FontFamily.Monospace,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                textAlign = TextAlign.End,
                                modifier = Modifier.width(46.dp),
                            )
                        }
                    }
                } else {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 6.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.Top,
                    ) {
                        for (index in 0 until 10) {
                            val gain = profile.gains.getOrElse(index) { 0f }
                            Column(
                                modifier = Modifier.weight(1f),
                                horizontalAlignment = Alignment.CenterHorizontally,
                            ) {
                                Text(
                                    formatFaderGainDb(gain),
                                    fontSize = 9.sp,
                                    fontFamily = FontFamily.Monospace,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                )
                                Spacer(Modifier.height(2.dp))
                                VerticalBandFader(
                                    value = gain,
                                    onChange = { vm.setEqGain(index, it) },
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(110.dp),
                                )
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    bandLabels[index],
                                    fontSize = 9.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    softWrap = false,
                                )
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(10.dp))

            EqSection(title = t("Preamp", "前级")) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    PreampMode.entries.forEach { mode ->
                        ChoicePill(
                            label = when (mode) {
                                PreampMode.Off -> t("Off", "关闭")
                                PreampMode.Headroom -> t("Headroom", "余量")
                                PreampMode.Boost -> t("Boost", "提升")
                            },
                            selected = profile.preampMode == mode,
                        ) { vm.setEqPreampMode(mode) }
                    }
                }
                when (profile.preampMode) {
                    PreampMode.Headroom -> LabeledSlider(
                        label = t("Headroom", "余量"),
                        valueText = "-%.0f dB".format(profile.headroomDb),
                        value = profile.headroomDb,
                        range = 1f..30f,
                        onChange = vm::setEqHeadroom,
                    )
                    PreampMode.Boost -> LabeledSlider(
                        label = t("Boost", "提升"),
                        valueText = "+%.0f dB".format(profile.boostDb),
                        value = profile.boostDb,
                        range = 1f..9f,
                        onChange = vm::setEqBoost,
                    )
                    PreampMode.Off -> Text(
                        t("No preamp gain is applied.", "当前不应用前级增益。"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                }
                profile.suggestedHeadroomDb()?.let { suggestion ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            t(
                                "Suggested headroom: -%.0f dB".format(suggestion),
                                "建议余量：-%.0f dB".format(suggestion),
                            ),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(
                            onClick = {
                                vm.setEqHeadroom(suggestion)
                                vm.setEqPreampMode(PreampMode.Headroom)
                            },
                        ) {
                            Text(t("Use", "采用"))
                        }
                    }
                }
            }
            Spacer(Modifier.height(10.dp))

            EqSection(title = t("Tone", "音色")) {
                LabeledSlider(
                    label = t("Bass boost", "低音增强"),
                    valueText = "${(profile.bass * 100).toInt()}%",
                    value = profile.bass,
                    range = 0f..1f,
                    onChange = vm::setEqBass,
                )
                LabeledSlider(
                    label = t("Virtual surround", "虚拟环绕"),
                    valueText = if (!eq.virtualizerAvailable) {
                        t("Not supported", "此设备不支持")
                    } else {
                        "${(profile.virtualizer * 100).toInt()}%"
                    },
                    value = profile.virtualizer,
                    range = 0f..1f,
                    enabled = eq.virtualizerAvailable,
                    onChange = vm::setEqVirtualizer,
                )
                val balanceText = when {
                    profile.balance < 99.5f -> "L ${(100f - profile.balance).toInt()}"
                    profile.balance > 100.5f -> "R ${(profile.balance - 100f).toInt()}"
                    else -> t("Center", "居中")
                }
                LabeledSlider(
                    label = t("Balance", "左右平衡"),
                    valueText = balanceText,
                    value = profile.balance,
                    range = 0f..200f,
                    onChange = vm::setEqBalance,
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("L", style = MaterialTheme.typography.labelSmall)
                    Text(t("Center", "居中"), style = MaterialTheme.typography.labelSmall)
                    Text("R", style = MaterialTheme.typography.labelSmall)
                }
            }
            Spacer(Modifier.height(12.dp))

            Text(
                t(
                    "Ten bands from 31.5 Hz to 16 kHz, ±15 dB. Preamp, bass and balance are applied per channel; the surround strength uses the device effect when available. Profiles and the current device selection are stored locally and restored when the service restarts.",
                    "十段 31.5 Hz 至 16 kHz，±15 dB。前级、低音和平衡会按声道应用；环绕强度在设备支持时使用系统音效。配置与当前设备选择保存在本机，服务重启后恢复。",
                ),
                fontSize = 12.sp,
                lineHeight = 18.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 2.dp),
            )
        }
    }
}

@Composable
private fun EqCurve(
    gains: List<Float>,
    enabled: Boolean,
    modifier: Modifier = Modifier,
) {
    val points = remember(gains) { eqCurvePoints(gains, subdivisions = 8) }
    val lineColor = if (enabled) {
        MaterialTheme.colorScheme.primary
    } else {
        MaterialTheme.colorScheme.onSurfaceVariant
    }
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

@Composable
private fun EqSection(
    title: String,
    trailing: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(MaterialTheme.colorScheme.surface)
            .padding(horizontal = 14.dp, vertical = 12.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                title.uppercase(),
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.primary,
            )
            if (trailing != null) trailing()
        }
        Spacer(Modifier.height(8.dp))
        content()
    }
}

/**
 * Always-adjustable vertical band fader (works while EQ is bypassed so the
 * curve and band values update live). Drag anywhere on the track or tap to set.
 */
@Composable
private fun VerticalBandFader(
    value: Float,
    onChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    val primary = MaterialTheme.colorScheme.primary
    val rail = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)
    val thumbCenter = MaterialTheme.colorScheme.surface
    Box(
        modifier = modifier
            .widthIn(min = 26.dp)
            .semantics {
                progressBarRangeInfo = ProgressBarRangeInfo(
                    value.coerceIn(-15f, 15f),
                    -15f..15f,
                )
                setProgress { target ->
                    onChange(target.coerceIn(-15f, 15f))
                    true
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(Unit) {
                    val padPx = 10.dp.toPx()
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        onChange(faderYToGain(down.position.y, size.height.toFloat(), padPx))
                        down.consume()
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) break
                            onChange(faderYToGain(change.position.y, size.height.toFloat(), padPx))
                            change.consume()
                        }
                    }
                },
        ) {
            val w = size.width
            val h = size.height
            val padPx = 10.dp.toPx()
            val trackH = (h - 2f * padPx).coerceAtLeast(1f)
            val cx = w / 2f
            val thumbY = gainToFaderY(value, h, padPx)
            val midY = padPx + trackH / 2f
            // Centre zero tick behind the rail.
            drawLine(
                color = rail,
                start = Offset(cx - 5.dp.toPx(), midY),
                end = Offset(cx + 5.dp.toPx(), midY),
                strokeWidth = 1.dp.toPx(),
            )
            drawLine(
                color = rail,
                start = Offset(cx, padPx),
                end = Offset(cx, h - padPx),
                strokeWidth = 3.dp.toPx(),
                cap = StrokeCap.Round,
            )
            drawLine(
                color = primary,
                start = Offset(cx, thumbY),
                end = Offset(cx, h - padPx),
                strokeWidth = 3.dp.toPx(),
                cap = StrokeCap.Round,
            )
            drawCircle(color = primary, radius = 7.dp.toPx(), center = Offset(cx, thumbY))
            drawCircle(color = thumbCenter, radius = 2.5.dp.toPx(), center = Offset(cx, thumbY))
        }
    }
}

@Composable
private fun LabeledSlider(
    label: String,
    valueText: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    enabled: Boolean = true,
    onChange: (Float) -> Unit,
) {
    Column(Modifier.padding(top = 4.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(
                label,
                fontSize = 14.sp,
                modifier = Modifier.weight(1f),
            )
            Text(
                valueText,
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Slider(
            value = value,
            onValueChange = onChange,
            valueRange = range,
            modifier = Modifier.fillMaxWidth(),
            enabled = enabled,
        )
    }
}
