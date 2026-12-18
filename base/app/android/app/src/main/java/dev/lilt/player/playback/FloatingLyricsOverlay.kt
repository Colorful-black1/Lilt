package dev.lilt.player.playback

import android.content.Context
import android.database.ContentObserver
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.Shader
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.util.TypedValue
import android.view.Choreographer
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.edit
import dev.lilt.player.library.FLOATING_WIDTH_DEFAULT_DP
import dev.lilt.player.library.LrcDocument
import dev.lilt.player.library.clampFloatingFontSize
import dev.lilt.player.library.clampFloatingWidthDp
import dev.lilt.player.library.floatingLyricCycleProgress
import dev.lilt.player.library.floatingLyricLines
import dev.lilt.player.library.floatingLyricLoopOffset
import dev.lilt.player.library.floatingLyricOffset
import dev.lilt.player.library.floatingLyricPageIndex
import dev.lilt.player.library.floatingLyricPageRanges
import dev.lilt.player.library.floatingLyricProgress
import java.text.BreakIterator
import java.util.Locale
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** Everything the overlay needs for one repaint. */
data class FloatingLyricsState(
    val mediaId: Long,
    val title: String,
    val artist: String,
    val isPlaying: Boolean,
    val positionMs: Long,
    val durationMs: Long,
    val lyrics: LrcDocument?,
    val offsetMs: Int,
    val accent: Int,
    val playedColor: Int,
    val unplayedColor: Int,
    val opacity: Float,
    val fontSp: Float,
    val widthDp: Int,
    val playbackSpeed: Float,
    val locked: Boolean,
    val chinese: Boolean,
    val hasPrevious: Boolean,
    val hasNext: Boolean,
) {
    val hasTrack: Boolean get() = mediaId > 0
}

interface FloatingLyricsActions {
    fun togglePlay()
    fun previous()
    fun next()
    fun close()
    fun lock()
    fun openApp()
}

/**
 * A native WindowManager overlay rather than a Compose view, so it can live
 * above other apps without an activity and without per-frame recomposition
 * when the screen is off. The service feeds it a state snapshot; local frame
 * interpolation only runs while an overflowing lyric line is scrolling.
 *
 * The overlay deliberately mirrors KuGou's mobile floating lyrics: the locked
 * state is only one outlined lyric line with no card, while the unlocked state
 * adds a small semi-transparent drag strip with lock/close buttons. The font
 * size and window width stay exactly as configured: overflow is revealed by
 * scrolling the single line with playback progress, never by shrinking text.
 */
class FloatingLyricsOverlay(
    private val context: Context,
    private val actions: FloatingLyricsActions,
) {
    private val windowManager = context.getSystemService(WindowManager::class.java)
    private val prefs = context.getSharedPreferences("lilt_settings", Context.MODE_PRIVATE)
    private val plainScrollSpeedPx: Float = dp(30).toFloat()

    private var root: LinearLayout? = null
    private var params: WindowManager.LayoutParams? = null
    private var header: LinearLayout? = null
    private var activeText: FloatingLyricLineView? = null
    private var lockButton: ImageButton? = null
    private var closeButton: ImageButton? = null

    private var lastLocked: Boolean? = null
    private var lastFont: Float = 0f
    private var lastWidthDp: Int = 0
    private var configuredWidthDp: Int = FLOATING_WIDTH_DEFAULT_DP
    private var lastAccent: Int = 0
    private var lastOpacity: Float = 0f
    private var lastUnplayedColor: Int = 0
    private var lastPlayedColor: Int = 0
    private var dragStartX = 0
    private var dragStartY = 0
    private var dragDownRawX = 0f
    private var dragDownRawY = 0f

    private var reduceMotion = false
    private var animatorObserver: ContentObserver? = null
    private var frameScheduled = false

    private var snapshotPositionMs = 0L
    private var snapshotAtNanos = 0L
    private var snapshotPlaying = false
    private var snapshotSpeed = 1f
    private var snapshotDurationMs = 0L
    private var snapshotLyrics: LrcDocument? = null
    private var snapshotOffsetMs = 0
    private var snapshotHasTrack = false
    private var snapshotChinese = false

    private val frameCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            onFrame(frameTimeNanos)
        }
    }

    val showing: Boolean get() = root != null

    fun show(state: FloatingLyricsState) {
        if (root != null) {
            applyState(state, force = true)
            return
        }
        if (!Settings.canDrawOverlays(context) || windowManager == null) return
        reduceMotion = readReduceMotion()
        configuredWidthDp = clampFloatingWidthDp(state.widthDp)
        lastWidthDp = configuredWidthDp
        val (screenWidth, screenHeight) = screenSize()
        val width = overlayWidth(screenWidth, configuredWidthDp)
        val view = buildView()
        val savedX = prefs.getInt(KEY_X, Int.MIN_VALUE)
        val savedY = prefs.getInt(KEY_Y, Int.MIN_VALUE)
        val layout = WindowManager.LayoutParams(
            width,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            baseFlags() or if (state.locked) WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE else 0,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            alpha = 1f
            x = if (savedX == Int.MIN_VALUE) {
                ((screenWidth - width) / 2).coerceAtLeast(0)
            } else {
                savedX.coerceIn(0, (screenWidth - width).coerceAtLeast(0))
            }
            y = if (savedY == Int.MIN_VALUE) {
                (screenHeight * 0.55f).toInt()
            } else {
                savedY.coerceIn(dp(24), (screenHeight - dp(80)).coerceAtLeast(dp(24)))
            }
        }
        root = view
        params = layout
        runCatching { windowManager.addView(view, layout) }.onFailure {
            root = null
            params = null
            return
        }
        registerAnimatorObserver()
        applyState(state, force = true)
        view.post {
            clampIntoViewport()
            savePosition()
        }
    }

    fun applyState(state: FloatingLyricsState, force: Boolean = false) {
        val view = root ?: return
        if (state.locked != lastLocked || state.accent != lastAccent || force) {
            applyVisualStyle(state)
        }
        val widthDp = clampFloatingWidthDp(state.widthDp)
        if (widthDp != lastWidthDp || force) {
            val keepCenter = lastWidthDp != 0 && widthDp != lastWidthDp
            lastWidthDp = widthDp
            applyWidth(widthDp, keepCenter)
        }
        if (state.opacity != lastOpacity || force) {
            lastOpacity = state.opacity
            activeText?.alpha = state.opacity
        }
        if (state.fontSp != lastFont || force) {
            lastFont = state.fontSp
            activeText?.setFontSp(state.fontSp)
        }
        activeText?.setPaging(reduceMotion)

        val activeColor = when {
            !state.hasTrack -> withAlpha(INK, 235)
            state.lyrics == null || state.lyrics.isEmpty -> withAlpha(INK, 245)
            else -> state.unplayedColor
        }
        val playedColor = if (state.hasTrack && state.lyrics != null && !state.lyrics.isEmpty) {
            state.playedColor
        } else {
            activeColor
        }
        if (activeColor != lastUnplayedColor || playedColor != lastPlayedColor || force) {
            lastUnplayedColor = activeColor
            lastPlayedColor = playedColor
            activeText?.setColors(playedColor, activeColor)
        }

        snapshotPositionMs = state.positionMs.coerceAtLeast(0L)
        snapshotAtNanos = System.nanoTime()
        snapshotPlaying = state.isPlaying
        snapshotSpeed = state.playbackSpeed.takeIf { it.isFinite() && it > 0f } ?: 1f
        snapshotDurationMs = state.durationMs.coerceAtLeast(0L)
        snapshotLyrics = state.lyrics
        snapshotOffsetMs = state.offsetMs
        snapshotHasTrack = state.hasTrack
        snapshotChinese = state.chinese
        renderAt(snapshotPositionMs)
        updateFrameLoop()
        view.post { clampIntoViewport() }
    }

    /** Re-fits the card after rotation, split-screen or a display-size change. */
    fun onScreenChanged() {
        val view = root ?: return
        val p = params ?: return
        val (sw, sh) = screenSize()
        val width = overlayWidth(sw, configuredWidthDp)
        p.width = width
        p.x = p.x.coerceIn(0, (sw - width).coerceAtLeast(0))
        p.y = p.y.coerceIn(dp(24), (sh - dp(80)).coerceAtLeast(dp(24)))
        runCatching { windowManager?.updateViewLayout(view, p) }
        view.post {
            clampIntoViewport()
            savePosition()
        }
    }

    fun hide() {
        cancelFrameLoop()
        animatorObserver?.let { observer ->
            runCatching { context.contentResolver.unregisterContentObserver(observer) }
        }
        animatorObserver = null
        val view = root ?: return
        runCatching { windowManager?.removeView(view) }
        root = null
        params = null
        header = null
        activeText = null
        lockButton = null
        closeButton = null
        lastLocked = null
        lastFont = 0f
        lastWidthDp = 0
        lastAccent = 0
        lastOpacity = 0f
        lastUnplayedColor = 0
        lastPlayedColor = 0
        snapshotPlaying = false
        snapshotLyrics = null
        snapshotAtNanos = 0L
        reduceMotion = false
    }

    private fun renderAt(positionMs: Long) {
        val view = activeText ?: return
        val lyrics = snapshotLyrics
        val line = when {
            !snapshotHasTrack -> {
                if (snapshotChinese) "打开 Lilt 开始播放" else "Open Lilt to play"
            }
            lyrics == null || lyrics.isEmpty -> {
                if (snapshotChinese) "这首歌没有歌词" else "No lyrics for this track"
            }
            else -> {
                floatingLyricLines(lyrics, positionMs, snapshotOffsetMs)
                    .active
                    .ifBlank { "♪" }
            }
        }
        val hasTimedLyrics = lyrics != null && !lyrics.isEmpty && lyrics.timed
        val progress = if (snapshotHasTrack && lyrics != null && !lyrics.isEmpty) {
            floatingLyricProgress(lyrics, positionMs, snapshotOffsetMs)
        } else {
            0f
        }
        view.setText(line)
        view.setProgress(progress)
        val pageProgress = if (hasTimedLyrics) {
            progress
        } else if (view.isPaged) {
            floatingLyricCycleProgress(positionMs)
        } else {
            0f
        }
        view.setPageProgress(pageProgress)
        val offset = when {
            !view.isOverflowing || view.isPaged || reduceMotion -> 0f
            hasTimedLyrics -> floatingLyricOffset(view.textWidth, view.viewportWidth, progress)
            else -> floatingLyricLoopOffset(
                view.maxScroll,
                positionMs,
                plainScrollSpeedPx,
            )
        }
        view.setScrollX(offset)
    }

    private fun currentSnapshotPositionMs(
        nowNanos: Long = System.nanoTime(),
    ): Long {
        if (!snapshotPlaying) return snapshotPositionMs
        val elapsedMs = ((nowNanos - snapshotAtNanos).coerceAtLeast(0L)) / 1_000_000.0
        val next = snapshotPositionMs + (elapsedMs * snapshotSpeed).toLong()
        if (snapshotDurationMs > 0L) {
            val ceiling = max(snapshotPositionMs, snapshotDurationMs)
            return next.coerceIn(snapshotPositionMs, ceiling)
        }
        return next.coerceAtLeast(0L)
    }

    private fun onFrame(frameTimeNanos: Long) {
        frameScheduled = false
        if (root == null || !snapshotPlaying || reduceMotion) return
        renderAt(currentSnapshotPositionMs(frameTimeNanos))
        updateFrameLoop()
    }

    private fun wantsFrameLoop(): Boolean {
        if (root == null || !snapshotPlaying || reduceMotion) return false
        val view = activeText ?: return false
        return view.isOverflowing && !view.isPaged
    }

    private fun updateFrameLoop() {
        val wanted = wantsFrameLoop()
        if (wanted && !frameScheduled) {
            frameScheduled = true
            Choreographer.getInstance().postFrameCallback(frameCallback)
        } else if (!wanted && frameScheduled) {
            frameScheduled = false
            Choreographer.getInstance().removeFrameCallback(frameCallback)
        }
    }

    private fun cancelFrameLoop() {
        if (frameScheduled) {
            frameScheduled = false
            runCatching { Choreographer.getInstance().removeFrameCallback(frameCallback) }
        }
    }

    private fun onLineMetricsChanged() {
        val view = root ?: return
        view.post {
            if (root != null) {
                renderAt(currentSnapshotPositionMs())
                updateFrameLoop()
            }
        }
    }

    private fun readReduceMotion(): Boolean = runCatching {
        Settings.Global.getFloat(
            context.contentResolver,
            Settings.Global.ANIMATOR_DURATION_SCALE,
            1f,
        ) == 0f
    }.getOrDefault(false)

    private fun registerAnimatorObserver() {
        if (animatorObserver != null) return
        val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
            override fun onChange(selfChange: Boolean) {
                onReduceMotionChanged()
            }
        }
        runCatching {
            context.contentResolver.registerContentObserver(
                Settings.Global.getUriFor(Settings.Global.ANIMATOR_DURATION_SCALE),
                false,
                observer,
            )
            animatorObserver = observer
        }
    }

    private fun onReduceMotionChanged() {
        val next = readReduceMotion()
        if (next == reduceMotion) return
        reduceMotion = next
        activeText?.setPaging(reduceMotion)
        renderAt(currentSnapshotPositionMs())
        updateFrameLoop()
    }

    private fun applyWidth(widthDp: Int, keepCenter: Boolean) {
        configuredWidthDp = widthDp
        val view = root ?: return
        val p = params ?: return
        val (screenWidth, _) = screenSize()
        val newWidth = overlayWidth(screenWidth, widthDp)
        if (p.width == newWidth) return
        if (keepCenter) p.x += (p.width - newWidth) / 2
        p.width = newWidth
        p.x = p.x.coerceIn(0, (screenWidth - newWidth).coerceAtLeast(0))
        runCatching { windowManager?.updateViewLayout(view, p) }
        view.post {
            clampIntoViewport()
            savePosition()
        }
    }

    private fun buildView(): LinearLayout {
        val root = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(6), dp(14), dp(10))
            elevation = dp(8).toFloat()
            addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
                if (bottom - top != oldBottom - oldTop) {
                    clampIntoViewport()
                }
            }
        }

        val header = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                dp(30),
            )
        }
        val drag = TextView(context).apply {
            text = "⠿"
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
            setTextColor(withAlpha(INK, 155))
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, dp(30), 1f)
            isClickable = true
            isFocusable = false
            contentDescription = "Drag floating lyrics"
        }
        attachDrag(drag)
        header.addView(drag)

        val lock = iconButton(
            dev.lilt.player.R.drawable.ic_float_lock,
            if (prefs.getString("language", "en") == "zh") "锁定悬浮歌词" else "Lock floating lyrics",
            dp(30),
            dp(7),
        ) {
            actions.lock()
            Toast.makeText(
                context,
                if (prefs.getString("language", "en") == "zh") {
                    "悬浮歌词已锁定，请在设置中解锁"
                } else {
                    "Floating lyrics locked. Unlock in Settings."
                },
                Toast.LENGTH_SHORT,
            ).show()
        }
        val close = iconButton(
            dev.lilt.player.R.drawable.ic_float_close,
            if (prefs.getString("language", "en") == "zh") "关闭悬浮歌词" else "Close floating lyrics",
            dp(30),
            dp(7),
        ) { actions.close() }
        header.addView(lock)
        header.addView(close)

        // Tapping the lyric opens the app; dragging it moves the window. The
        // drag listener used to swallow every touch, so openApp() was dead.
        val active = FloatingLyricLineView(context).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            )
            setPadding(dp(4), dp(1), dp(4), dp(1))
            onMetricsChanged = { onLineMetricsChanged() }
        }
        attachDrag(active) { actions.openApp() }

        root.addView(header)
        root.addView(active)

        this.header = header
        this.activeText = active
        this.lockButton = lock
        this.closeButton = close
        this.lastLocked = null
        this.lastFont = 0f
        this.lastWidthDp = configuredWidthDp
        this.lastAccent = 0
        this.lastOpacity = 0f
        this.lastUnplayedColor = 0
        this.lastPlayedColor = 0
        return root
    }

    private fun attachDrag(target: View, onTap: (() -> Unit)? = null) {
        val slop = android.view.ViewConfiguration.get(context).scaledTouchSlop
        var moved = false
        target.setOnTouchListener { _, event ->
            val view = root
            val p = params
            if (view == null || p == null) {
                false
            } else {
                when (event.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        dragStartX = p.x
                        dragStartY = p.y
                        dragDownRawX = event.rawX
                        dragDownRawY = event.rawY
                        moved = false
                        true
                    }
                    MotionEvent.ACTION_MOVE -> {
                        val dx = event.rawX - dragDownRawX
                        val dy = event.rawY - dragDownRawY
                        if (kotlin.math.abs(dx) > slop || kotlin.math.abs(dy) > slop) {
                            moved = true
                        }
                        if (moved) {
                            val (sw, sh) = screenSize()
                            val viewWidth = view.width.coerceAtLeast(p.width)
                            val viewHeight = view.height.coerceAtLeast(dp(48))
                            p.x = (dragStartX + dx.toInt())
                                .coerceIn(0, (sw - viewWidth).coerceAtLeast(0))
                            p.y = (dragStartY + dy.toInt())
                                .coerceIn(
                                    dp(24),
                                    (sh - viewHeight - dp(28)).coerceAtLeast(dp(24)),
                                )
                            windowManager?.updateViewLayout(view, p)
                        }
                        true
                    }
                    MotionEvent.ACTION_UP -> {
                        if (!moved && onTap != null) onTap()
                        savePosition()
                        true
                    }
                    MotionEvent.ACTION_CANCEL -> {
                        savePosition()
                        true
                    }
                    else -> false
                }
            }
        }
    }

    private fun applyVisualStyle(state: FloatingLyricsState) {
        lastLocked = state.locked
        lastAccent = state.accent
        val view = root ?: return
        header?.visibility = if (state.locked) View.GONE else View.VISIBLE
        if (state.locked) {
            view.background = null
            view.elevation = 0f
            // Keep the same horizontal inset so locking never changes the
            // lyric viewport width or triggers a scroll reset.
            view.setPadding(dp(14), dp(3), dp(14), dp(3))
        } else {
            view.background = card(state.accent)
            view.elevation = dp(8).toFloat()
            view.setPadding(dp(14), dp(6), dp(14), dp(10))
        }
        lockButton?.setColorFilter(withAlpha(INK, 205))
        closeButton?.setColorFilter(withAlpha(INK, 205))
        updateFlags(state.locked)
        view.post { clampIntoViewport() }
    }

    private fun updateFlags(locked: Boolean) {
        val view = root ?: return
        val p = params ?: return
        val wanted = baseFlags() or if (locked) WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE else 0
        if (p.flags != wanted || p.alpha != 1f) {
            p.flags = wanted
            p.alpha = 1f
            runCatching { windowManager?.updateViewLayout(view, p) }
        }
    }

    private fun baseFlags(): Int =
        WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
            WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL or
            WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN

    private fun card(accent: Int): GradientDrawable =
        GradientDrawable().apply {
            cornerRadius = dp(18).toFloat()
            setColor(0xCC0D0B0A.toInt())
            setStroke(dp(1), withAlpha(accent, 70))
        }

    private fun iconButton(
        resource: Int,
        description: String,
        size: Int,
        padding: Int,
        onClick: () -> Unit,
    ): ImageButton = ImageButton(context).apply {
        setImageResource(resource)
        contentDescription = description
        // The buttons used to have no background at all, so a tap showed
        // nothing until the action landed elsewhere. Now they get the platform
        // borderless ripple plus a short press scale.
        background = borderlessRipple()
        isFocusable = false
        scaleType = android.widget.ImageView.ScaleType.FIT_CENTER
        setPadding(padding, padding, padding, padding)
        layoutParams = LinearLayout.LayoutParams(size, size)
        setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> view.animate()
                    .scaleX(0.86f).scaleY(0.86f).setDuration(90).start()
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> view.animate()
                    .scaleX(1f).scaleY(1f).setDuration(140).start()
            }
            false
        }
        setOnClickListener { onClick() }
    }

    private fun borderlessRipple(): android.graphics.drawable.Drawable? {
        val value = TypedValue()
        val themed = context.theme.resolveAttribute(
            android.R.attr.selectableItemBackgroundBorderless,
            value,
            true,
        )
        return if (themed && value.resourceId != 0) {
            androidx.core.content.ContextCompat.getDrawable(context, value.resourceId)
        } else {
            null
        }
    }

    private fun clampIntoViewport() {
        val view = root ?: return
        val p = params ?: return
        val (sw, sh) = screenSize()
        val maxX = (sw - view.width).coerceAtLeast(0)
        val maxY = (sh - view.height - dp(28)).coerceAtLeast(dp(24))
        val x = p.x.coerceIn(0, maxX)
        val y = p.y.coerceIn(dp(24), maxY)
        if (x != p.x || y != p.y) {
            p.x = x
            p.y = y
            runCatching { windowManager?.updateViewLayout(view, p) }
        }
    }

    private fun savePosition() {
        val p = params ?: return
        prefs.edit {
            putInt(KEY_X, p.x)
            putInt(KEY_Y, p.y)
        }
    }

    private fun overlayWidth(screenWidth: Int, widthDp: Int): Int {
        val available = (screenWidth - dp(24)).coerceAtLeast(1)
        return min(available, dp(clampFloatingWidthDp(widthDp))).coerceAtLeast(1)
    }

    private fun screenSize(): Pair<Int, Int> {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val bounds = windowManager?.currentWindowMetrics?.bounds
            if (bounds != null) bounds.width() to bounds.height()
            else context.resources.displayMetrics.widthPixels to
                context.resources.displayMetrics.heightPixels
        } else {
            @Suppress("DEPRECATION")
            context.resources.displayMetrics.widthPixels to
                context.resources.displayMetrics.heightPixels
        }
    }

    private fun dp(value: Int): Int =
        (value * context.resources.displayMetrics.density).roundToInt()

    private fun withAlpha(color: Int, alpha: Int): Int =
        Color.argb(
            alpha.coerceIn(0, 255),
            Color.red(color),
            Color.green(color),
            Color.blue(color),
        )

    private companion object {
        const val KEY_X = "floating_x"
        const val KEY_Y = "floating_y"
        const val INK = 0xFFF8F3EA.toInt()
    }
}

/**
 * One fixed-size, single-line lyric. Layout never changes the text size: short
 * lines are centred, long lines are scrolled by the overlay with playback
 * progress, and reduced-motion mode keeps the same size while swapping between
 * viewport-sized pages. The played-colour boundary is measured in full-line
 * coordinates, so it stays aligned with the words while the viewport moves.
 */
private class FloatingLyricLineView(context: Context) : View(context) {
    private val outlineColor = 0xE6000000.toInt()
    private var fontSp = 26f
    private var fontPx = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_SP,
        fontSp,
        context.resources.displayMetrics,
    )
    private val textPaint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        textAlign = Paint.Align.LEFT
        isSubpixelText = true
        textSize = fontPx
    }

    private var text = ""
    private var paging = false
    private var lineLayout: StaticLayout? = null
    private var pages: List<Page> = emptyList()
    private var pageWidths: List<Float> = emptyList()
    private var totalPageWidth = 0f
    private var paged = false
    private var scrollX = 0f
    private var progress = 0f
    private var pageProgress = 0f
    private var playedColor = 0
    private var unplayedColor = 0

    var textWidth = 0f
        private set
    var viewportWidth = 0f
        private set
    var maxScroll = 0f
        private set
    var isOverflowing = false
        private set
    val isPaged: Boolean get() = paged

    var onMetricsChanged: (() -> Unit)? = null

    init {
        isClickable = true
        isFocusable = false
    }

    fun setFontSp(value: Float) {
        val clean = clampFloatingFontSize(value)
        val nextPx = TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_SP,
            clean,
            resources.displayMetrics,
        )
        if (clean == fontSp && nextPx == fontPx) return
        fontSp = clean
        fontPx = nextPx
        textPaint.textSize = nextPx
        requestLayout()
        rebuild()
    }

    fun setPaging(enabled: Boolean) {
        if (paging == enabled) return
        paging = enabled
        rebuild()
    }

    fun setText(value: String) {
        if (text == value) return
        text = value
        contentDescription = value
        rebuild()
    }

    fun setColors(played: Int, unplayed: Int) {
        if (playedColor == played && unplayedColor == unplayed) return
        playedColor = played
        unplayedColor = unplayed
        invalidate()
    }

    fun setProgress(value: Float) {
        val clean = value.coerceIn(0f, 1f)
        if (progress == clean) return
        progress = clean
        invalidate()
    }

    fun setPageProgress(value: Float) {
        val clean = value.coerceIn(0f, 1f)
        if (pageProgress == clean) return
        pageProgress = clean
        if (paged) invalidate()
    }

    fun setScrollX(value: Float) {
        val clean = value.coerceIn(0f, maxScroll)
        if (scrollX == clean) return
        scrollX = clean
        invalidate()
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val metrics = textPaint.fontMetrics
        val metricsHeight = (metrics.bottom - metrics.top).coerceAtLeast(fontPx * 1.25f)
        val contentHeight = ceil(max(metricsHeight * 1.12f, fontPx * 1.45f)).toInt()
        val desiredHeight = contentHeight + paddingTop + paddingBottom
        val desiredWidth = max(suggestedMinimumWidth, dp(200))
        setMeasuredDimension(
            resolveSize(desiredWidth, widthMeasureSpec),
            resolveSize(desiredHeight, heightMeasureSpec),
        )
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        rebuild()
    }

    private fun rebuild() {
        val widthForText = width - paddingLeft - paddingRight
        if (widthForText <= 0) return
        viewportWidth = widthForText.toFloat()
        if (text.isEmpty()) {
            lineLayout = null
            pages = emptyList()
            pageWidths = emptyList()
            totalPageWidth = 0f
            paged = false
            textWidth = 0f
            maxScroll = 0f
            scrollX = 0f
            isOverflowing = false
            invalidate()
            onMetricsChanged?.invoke()
            return
        }
        resetPaintForLayout()
        val layout = buildLayout(text)
        val width = layoutWidth(layout, text)
        lineLayout = layout
        textWidth = width
        isOverflowing = width > viewportWidth + 0.5f
        if (paging && isOverflowing) {
            val built = buildPages()
            pages = built
            pageWidths = built.map { it.width }
            totalPageWidth = built.lastOrNull()?.let { it.startWidth + it.width } ?: 0f
            paged = built.isNotEmpty()
            maxScroll = 0f
            scrollX = 0f
        } else {
            pages = emptyList()
            pageWidths = emptyList()
            totalPageWidth = 0f
            paged = false
            maxScroll = (width - viewportWidth).coerceAtLeast(0f)
            scrollX = scrollX.coerceIn(0f, maxScroll)
        }
        invalidate()
        onMetricsChanged?.invoke()
    }

    private fun resetPaintForLayout() {
        textPaint.style = Paint.Style.FILL
        textPaint.shader = null
        textPaint.color = 0xFFFFFFFF.toInt()
    }

    private fun buildLayout(segment: String): StaticLayout {
        val desired = Layout.getDesiredWidth(segment, 0, segment.length, textPaint)
        val width = ceil(desired.coerceAtLeast(1f)).toInt() + 4
        return StaticLayout.Builder.obtain(segment, 0, segment.length, textPaint, width)
            .setAlignment(Layout.Alignment.ALIGN_NORMAL)
            .setIncludePad(false)
            .setLineSpacing(0f, 1.12f)
            .setMaxLines(1)
            .setBreakStrategy(Layout.BREAK_STRATEGY_SIMPLE)
            .setHyphenationFrequency(Layout.HYPHENATION_FREQUENCY_NONE)
            .build()
    }

    private fun layoutWidth(layout: StaticLayout, segment: String): Float {
        val lineWidth = if (layout.lineCount > 0) layout.getLineWidth(0) else 0f
        return if (lineWidth > 0f) lineWidth else textPaint.measureText(segment)
    }

    private fun buildPages(): List<Page> {
        val preferred = breakPoints(text, line = true)
        val fallback = breakPoints(text, line = false)
        val ranges = floatingLyricPageRanges(
            length = text.length,
            viewportWidth = viewportWidth,
            preferredBreaks = preferred,
            fallbackBreaks = fallback,
        ) { start, end ->
            Layout.getDesiredWidth(text, start, end, textPaint)
        }
        var startWidth = 0f
        val result = ArrayList<Page>(ranges.size)
        for (range in ranges) {
            val segment = text.substring(range.first, range.last + 1)
            val layout = buildLayout(segment)
            val width = layoutWidth(layout, segment)
            result += Page(layout, width, startWidth)
            startWidth += width
        }
        return result
    }

    private fun breakPoints(value: String, line: Boolean): List<Int> {
        val iterator = if (line) {
            BreakIterator.getLineInstance(Locale.getDefault())
        } else {
            BreakIterator.getCharacterInstance(Locale.getDefault())
        }
        iterator.setText(value)
        val result = ArrayList<Int>()
        var boundary = iterator.first()
        while (true) {
            boundary = iterator.next()
            if (boundary == BreakIterator.DONE) break
            if (boundary in 1 until value.length) result += boundary
        }
        return result
    }

    override fun onDraw(canvas: Canvas) {
        if (text.isEmpty()) return
        val widthForText = width - paddingLeft - paddingRight
        if (widthForText <= 0) return
        val left = paddingLeft.toFloat()
        val right = (width - paddingRight).toFloat()
        val viewportHeight = (height - paddingTop - paddingBottom).toFloat()
        canvas.save()
        canvas.clipRect(left, 0f, right, height.toFloat())
        if (paged && pages.isNotEmpty()) {
            val index = floatingLyricPageIndex(pageWidths, pageProgress)
            val page = pages[index]
            val consumed = progress * totalPageWidth
            val fill = if (page.width <= 0f) {
                1f
            } else {
                ((consumed - page.startWidth) / page.width).coerceIn(0f, 1f)
            }
            val x = left + (viewportWidth - page.width) / 2f
            val top = paddingTop + (viewportHeight - page.layout.height) / 2f
            canvas.translate(x, top)
            drawLayout(canvas, page.layout, page.width, fill)
        } else {
            val layout = lineLayout
            if (layout != null) {
                val x = if (isOverflowing) {
                    left - scrollX
                } else {
                    left + (viewportWidth - textWidth) / 2f
                }
                val top = paddingTop + (viewportHeight - layout.height) / 2f
                canvas.translate(x, top)
                drawLayout(canvas, layout, textWidth, progress)
            }
        }
        canvas.restore()
    }

    private fun drawLayout(
        canvas: Canvas,
        layout: StaticLayout,
        width: Float,
        fill: Float,
    ) {
        val paint = layout.paint
        paint.shader = null
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = max(fontPx * 0.06f, 2f)
        paint.color = outlineColor
        layout.draw(canvas)

        paint.style = Paint.Style.FILL
        val amount = fill.coerceIn(0f, 1f)
        if (amount > 0f && amount < 1f && playedColor != unplayedColor) {
            paint.color = unplayedColor
            paint.shader = LinearGradient(
                0f,
                0f,
                width.coerceAtLeast(1f),
                0f,
                intArrayOf(playedColor, playedColor, unplayedColor, unplayedColor),
                floatArrayOf(0f, amount, amount, 1f),
                Shader.TileMode.CLAMP,
            )
        } else {
            paint.shader = null
            paint.color = if (amount >= 1f) playedColor else unplayedColor
        }
        layout.draw(canvas)
        paint.shader = null
        paint.style = Paint.Style.FILL
    }

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).roundToInt()

    private data class Page(
        val layout: StaticLayout,
        val width: Float,
        val startWidth: Float,
    )
}
