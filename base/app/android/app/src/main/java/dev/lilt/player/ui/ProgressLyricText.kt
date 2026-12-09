package dev.lilt.player.ui

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.layout.layout
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import dev.lilt.player.library.lyricLineFill

/**
 * Draws one lyric line as a karaoke wipe: [progressColor] fills the text from
 * left to right over [baseColor], following normal wrapping and centring.
 *
 * The text is laid out once and painted twice: the base pass, then the same
 * layout clipped to the filled part. The clip reads [progress] inside the draw
 * phase, so the wipe advances every frame without recomposing or re-measuring
 * the paragraph. Clipping a laid-out text at a fractional pixel is what the
 * desktop lyric page does, and it is why its fill glides instead of stepping.
 *
 * Wrapped lines are filled in reading order: each line gets its share of the
 * visible characters (see [lyricLineFill]) and is only clipped inside its own
 * bounds, so a two-line lyric fills the first line before the second instead of
 * sweeping a vertical curtain through both.
 */
@Composable
internal fun ProgressLyricText(
    text: String,
    style: TextStyle,
    baseColor: Color,
    progressColor: Color,
    progress: () -> Float,
    modifier: Modifier = Modifier,
    textAlign: TextAlign = TextAlign.Start,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
) {
    val measurer = rememberTextMeasurer()
    val currentProgress = rememberUpdatedState(progress)
    val alignment = when (textAlign) {
        TextAlign.Center -> Alignment.TopCenter
        TextAlign.End -> Alignment.TopEnd
        else -> Alignment.TopStart
    }
    BoxWithConstraints(modifier, contentAlignment = alignment) {
        val maxWidth = constraints.maxWidth
        val textLayout = remember(text, style, textAlign, maxLines, overflow, maxWidth, measurer) {
            measurer.measure(
                text = AnnotatedString(text),
                style = style.copy(textAlign = textAlign),
                overflow = overflow,
                maxLines = maxLines,
                constraints = Constraints(maxWidth = maxWidth),
            )
        }
        val width = textLayout.size.width
        val height = textLayout.size.height
        Spacer(
            Modifier
                // Text sizes itself to the laid-out paragraph, so the spacer has
                // to take that exact pixel size instead of a rounded dp value.
                .layout { measurable, _ ->
                    val placeable = measurable.measure(Constraints.fixed(width, height))
                    layout(width, height) { placeable.place(0, 0) }
                }
                .drawBehind {
                    drawKaraoke(textLayout, baseColor, progressColor, currentProgress)
                },
        )
    }
}

/**
 * Paints [layout] in [baseColor] and then repaints its filled part in
 * [progressColor]. [progress] is read here on purpose: it changes every frame,
 * and a draw-phase read only invalidates drawing.
 */
private fun DrawScope.drawKaraoke(
    layout: TextLayoutResult,
    baseColor: Color,
    progressColor: Color,
    progress: State<() -> Float>,
) {
    drawText(layout, topLeft = Offset.Zero, color = baseColor)
    if (layout.lineCount <= 0) return
    val value = progress.value().coerceIn(0f, 1f)
    if (value <= 0f) return
    if (value >= 1f) {
        drawText(layout, topLeft = Offset.Zero, color = progressColor)
        return
    }
    val lastLine = layout.lineCount - 1
    val visibleChars = layout.getLineEnd(lastLine)
    if (visibleChars <= 0) return
    for (line in 0..lastLine) {
        val fill = lyricLineFill(
            progress = value,
            lineStart = layout.getLineStart(line),
            lineEnd = layout.getLineEnd(line),
            visibleChars = visibleChars,
        )
        if (fill <= 0f) break
        val left = layout.getLineLeft(line)
        val right = layout.getLineRight(line)
        if (right <= left) continue
        clipRect(
            left = left,
            top = layout.getLineTop(line),
            right = left + (right - left) * fill,
            bottom = layout.getLineBottom(line),
        ) {
            drawText(layout, topLeft = Offset.Zero, color = progressColor)
        }
    }
}
