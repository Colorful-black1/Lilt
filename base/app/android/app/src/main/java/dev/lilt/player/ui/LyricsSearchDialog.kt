package dev.lilt.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.lilt.player.LyricsSearchUiState
import dev.lilt.player.library.providerLabel
import kotlin.math.roundToInt

/**
 * R1 manual lyrics search bottom sheet: keyword search across providers,
 * narrow `候选 / 预览` segmented tabs (dual panes on wide screens), provider
 * failure summary and one-tap apply of the previewed version.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LyricsSearchDialog(
    state: LyricsSearchUiState,
    onKeyword: (String) -> Unit,
    onSearch: () -> Unit,
    onSelect: (Int) -> Unit,
    onUse: () -> Unit,
    onDismiss: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val configuration = LocalConfiguration.current
    val isWide = configuration.screenWidthDp >= 600
    val maxSheetHeight = (configuration.screenHeightDp * 0.88f).dp
    var narrowTab by remember { mutableStateOf("candidates") }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = MaterialTheme.colorScheme.surface,
        contentColor = MaterialTheme.colorScheme.onSurface,
        scrimColor = Color.Black.copy(alpha = 0.55f),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .heightIn(max = maxSheetHeight)
                .padding(bottom = 12.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 20.dp, end = 12.dp, top = 2.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    t("Lyrics search", "歌词搜索"),
                    fontSize = 18.sp,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.weight(1f),
                    maxLines = 1,
                )
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, t("Close", "关闭"))
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedTextField(
                    value = state.keyword,
                    onValueChange = onKeyword,
                    modifier = Modifier.weight(1f),
                    singleLine = true,
                    placeholder = { Text(t("Song title, artist", "歌名、歌手")) },
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                    keyboardActions = KeyboardActions(
                        onSearch = {
                            if (!state.loading && state.keyword.isNotBlank()) onSearch()
                        },
                    ),
                )
                Spacer(Modifier.width(8.dp))
                Button(
                    onClick = onSearch,
                    enabled = !state.loading && state.keyword.isNotBlank(),
                ) {
                    Icon(Icons.Rounded.Search, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(t("Search", "搜索"))
                }
            }

            if (state.statuses.isNotEmpty()) {
                val hasFailure = state.statuses.any { it.error != null }
                val statusTexts = state.statuses.map { status ->
                    val (sourceEn, sourceZh) = providerLabel(status.provider)
                    val label = t(sourceEn, sourceZh)
                    if (status.error != null) {
                        val detail = status.error.orEmpty().trim()
                        "$label: " + t("request failed", "请求失败") +
                            (if (detail.isNotEmpty()) " ($detail)" else "")
                    } else {
                        "$label ${status.hits}"
                    }
                }
                Text(
                    text = statusTexts.joinToString(" · "),
                    style = MaterialTheme.typography.labelSmall,
                    color = if (hasFailure) {
                        MaterialTheme.colorScheme.error
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 4.dp),
                )
            }

            if (!isWide) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 20.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                        ChoicePill(
                            label = t("Candidates", "候选") + " (${state.hits.size})",
                            selected = narrowTab == "candidates",
                        ) { narrowTab = "candidates" }
                    }
                    Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                        ChoicePill(
                            label = t("Preview", "预览"),
                            selected = narrowTab == "preview",
                        ) { narrowTab = "preview" }
                    }
                }
            } else {
                Spacer(Modifier.height(4.dp))
            }

            if (isWide) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(horizontal = 20.dp),
                ) {
                    Box(Modifier.weight(0.46f).fillMaxHeight()) {
                        LyricsCandidatePane(
                            state = state,
                            onSelect = onSelect,
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                    Spacer(Modifier.width(10.dp))
                    Box(Modifier.weight(0.54f).fillMaxHeight()) {
                        LyricsPreviewPane(
                            state = state,
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                }
            } else {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(horizontal = 20.dp),
                ) {
                    if (narrowTab == "candidates") {
                        LyricsCandidatePane(
                            state = state,
                            onSelect = { index ->
                                onSelect(index)
                                if (!isWide) narrowTab = "preview"
                            },
                            modifier = Modifier.fillMaxSize(),
                        )
                    } else {
                        LyricsPreviewPane(
                            state = state,
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedButton(onClick = onDismiss) {
                    Text(t("Cancel", "取消"))
                }
                Button(
                    onClick = onUse,
                    enabled = state.preview.isNotBlank() &&
                        state.previewFor == state.selected &&
                        !state.previewLoading,
                ) {
                    Text(t("Use this version", "使用此版本"))
                }
            }
        }
    }
}

@Composable
private fun LyricsCandidatePane(
    state: LyricsSearchUiState,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(modifier = modifier) {
        when {
            state.loading -> {
                Row(
                    modifier = Modifier.align(Alignment.Center),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Searching NetEase, QQ and LRCLIB…", "正在搜索网易云、QQ 和 LRCLIB…"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            state.hits.isEmpty() -> {
                Text(
                    t("No results. Try a different keyword.", "没有候选歌词，换个关键词试试"),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                    modifier = Modifier
                        .align(Alignment.Center)
                        .padding(horizontal = 12.dp),
                )
            }
            else -> {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(vertical = 2.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    itemsIndexed(state.hits) { index, hit ->
                        val selected = index == state.selected
                        val rowShape = RoundedCornerShape(10.dp)
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(rowShape)
                                .background(
                                    if (selected) {
                                        MaterialTheme.colorScheme.primary.copy(alpha = 0.12f)
                                    } else {
                                        MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.28f)
                                    },
                                )
                                .border(
                                    1.dp,
                                    if (selected) {
                                        MaterialTheme.colorScheme.primary
                                    } else {
                                        Color.Transparent
                                    },
                                    rowShape,
                                )
                                .clickable { onSelect(index) }
                                .padding(horizontal = 12.dp, vertical = 8.dp),
                        ) {
                            val (sourceEn, sourceZh) = providerLabel(hit.provider)
                            val format = when (hit.synced) {
                                true -> " · LRC"
                                false -> t(" · text", " · 文本")
                                null -> ""
                            }
                            Text(
                                hit.trackName,
                                style = MaterialTheme.typography.bodyMedium,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                color = if (selected) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurface
                                },
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                t(sourceEn, sourceZh) + " · " + hit.artistName +
                                    " · " + hitDuration(hit.duration) + format,
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun LyricsPreviewPane(
    state: LyricsSearchUiState,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier,
        color = MaterialTheme.colorScheme.background,
        shape = RoundedCornerShape(12.dp),
        border = androidx.compose.foundation.BorderStroke(
            1.dp,
            MaterialTheme.colorScheme.outline.copy(alpha = 0.6f),
        ),
    ) {
        when {
            state.previewLoading -> {
                Row(
                    modifier = Modifier.fillMaxSize(),
                    horizontalArrangement = Arrangement.Center,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        t("Loading this version…", "正在获取这一版歌词…"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            state.previewError.isNotBlank() -> {
                val err = state.previewError
                val mentionsFailure = err.contains("失败") ||
                    err.contains("failed", ignoreCase = true) ||
                    err.contains("error", ignoreCase = true)
                Text(
                    text = if (mentionsFailure) err else t("Request failed", "请求失败") + ": " + err,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error,
                    modifier = Modifier
                        .fillMaxSize()
                        .verticalScroll(rememberScrollState())
                        .padding(12.dp),
                )
            }
            else -> {
                Text(
                    state.preview.ifBlank {
                        t("Select a result to preview it.", "选择一个结果查看歌词预览。")
                    },
                    modifier = Modifier
                        .fillMaxSize()
                        .verticalScroll(rememberScrollState())
                        .padding(12.dp),
                    color = if (state.preview.isBlank()) {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    } else {
                        MaterialTheme.colorScheme.onSurface
                    },
                    style = TextStyle(
                        fontFamily = FontFamily.Monospace,
                        fontSize = 12.5.sp,
                        lineHeight = 19.sp,
                    ),
                )
            }
        }
    }
}

private fun hitDuration(seconds: Double): String {
    if (!seconds.isFinite() || seconds <= 1.0) return "--:--"
    val total = seconds.roundToInt()
    return "%d:%02d".format(total / 60, total % 60)
}
