package dev.lilt.player.ui

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import kotlin.math.roundToInt

/**
 * Draws one lyric line as a karaoke-style progress wipe: [progressColor] fills
 * the text from left to right over [baseColor]. Character spans are used so the
 * wipe follows normal text wrapping and centering instead of clipping a whole
 * rectangular text block.
 */
@Composable
internal fun ProgressLyricText(
    text: String,
    style: TextStyle,
    baseColor: Color,
    progressColor: Color,
    progress: Float,
    modifier: Modifier = Modifier,
    textAlign: TextAlign = TextAlign.Start,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
) {
    val split = (text.length * progress.coerceIn(0f, 1f)).roundToInt()
        .coerceIn(0, text.length)
    val annotated = remember(text, split, baseColor, progressColor) {
        buildAnnotatedString {
            if (split > 0) {
                withStyle(SpanStyle(color = progressColor)) {
                    append(text.substring(0, split))
                }
            }
            if (split < text.length) {
                withStyle(SpanStyle(color = baseColor)) {
                    append(text.substring(split))
                }
            }
        }
    }
    Text(
        text = annotated,
        modifier = modifier,
        color = Color.Unspecified,
        style = style,
        textAlign = textAlign,
        maxLines = maxLines,
        overflow = overflow,
    )
}
