//! Desktop lyrics and the compact always-on-top mini player.
//!
//! Both are deferred egui viewports.  The main app owns playback and writes a
//! small snapshot; the companion windows only render that snapshot and enqueue
//! actions, which keeps every playback change on the main UI thread.

use crate::desktop::{CompanionWindowKind, LYRICS_DESIGN_HEIGHT};
use crate::icons::{self, Icon};
use crate::library;
use crate::model::{format_duration, Language, PlaybackMode, RepeatMode};
use crate::theme::{display_font, with_alpha, Palette, FAVORITE_RED};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const LYRICS_VIEWPORT: &str = "lilt_desktop_lyrics";
pub const LYRICS_UNLOCK_VIEWPORT: &str = "lilt_desktop_lyrics_unlock";
pub const MINI_VIEWPORT: &str = "lilt_mini_player";

/// The locked-desktop-lyrics unlock control is deliberately a labelled pill
/// rather than a tiny lock glyph: at 30 px it read as a stray dot on dark
/// wallpapers.
const UNLOCK_PUCK_WIDTH: f32 = 96.0;
const UNLOCK_PUCK_HEIGHT: f32 = 38.0;

const LYRICS_TITLE: &str = "Lilt Lyrics";
const LYRICS_UNLOCK_TITLE: &str = "Lilt Lyrics Unlock";
const MINI_TITLE: &str = "Lilt Mini Player";

const LYRICS_TOOLBAR_BUTTON: f32 = 44.0;
const LYRICS_TOOLBAR_BUTTON_COMPACT: f32 = 38.0;

#[derive(Clone)]
pub struct CompanionSnapshot {
    pub language: Language,
    pub palette: Palette,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub has_song: bool,
    pub favorite: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub lyrics: Vec<(f64, String)>,
    pub lyrics_offset_ms: i64,
    pub lyrics_translation: bool,
    pub lyrics_opacity: u8,
    pub desktop_lyrics_font_size: f32,
    pub desktop_lyrics_played_color: Color32,
    pub desktop_lyrics_unplayed_color: Color32,
    pub lyrics_locked: bool,
    pub cover: Option<egui::TextureHandle>,
}

impl CompanionSnapshot {
    fn t(&self, en: &'static str, zh: &'static str) -> &'static str {
        if self.language == Language::Zh {
            zh
        } else {
            en
        }
    }
}

#[derive(Clone, Debug)]
pub enum CompanionAction {
    TogglePlay,
    Play,
    Pause,
    Previous,
    Next,
    Seek(f64),
    CyclePlaybackMode,
    ToggleShuffle,
    CycleRepeat,
    ToggleFavorite,
    ShowMain,
    CloseMini,
    CloseLyrics,
    ToggleLyricsLock,
    OpenNowPlaying,
}

#[derive(Default)]
struct ViewportMemory {
    lyrics_position: Option<egui::Pos2>,
    lyrics_size: Option<Vec2>,
    mini_position: Option<egui::Pos2>,
    mini_size: Option<Vec2>,
}

/// Last known companion-window geometry, for persisting across launches.
#[derive(Clone, Copy, Debug, Default)]
pub struct CompanionGeometry {
    pub lyrics_position: Option<egui::Pos2>,
    pub lyrics_size: Option<Vec2>,
    pub mini_position: Option<egui::Pos2>,
    pub mini_size: Option<Vec2>,
}

/// Owns the shared snapshots and the native viewport lifecycle.
pub struct CompanionWindows {
    snapshot: Arc<Mutex<Option<CompanionSnapshot>>>,
    actions: Arc<Mutex<Vec<CompanionAction>>>,
    memory: Arc<Mutex<ViewportMemory>>,
    main_window: Arc<AtomicIsize>,
    lyrics_visible_last: bool,
    mini_visible_last: bool,
    unlock_visible_last: bool,
    lyrics_needs_position: bool,
    mini_needs_position: bool,
    last_lyrics_repaint: Instant,
    last_mini_repaint: Instant,
    /// Hash of everything the companion windows draw. A change forces an
    /// immediate repaint so a click in the mini player updates its icon at
    /// once, while a paused window otherwise stays idle.
    last_signature: Option<u64>,
}

impl Default for CompanionWindows {
    fn default() -> Self {
        Self::new()
    }
}

impl CompanionWindows {
    pub fn new() -> Self {
        Self {
            snapshot: Arc::new(Mutex::new(None)),
            actions: Arc::new(Mutex::new(Vec::new())),
            memory: Arc::new(Mutex::new(ViewportMemory::default())),
            main_window: Arc::new(AtomicIsize::new(0)),
            lyrics_visible_last: false,
            mini_visible_last: false,
            unlock_visible_last: false,
            lyrics_needs_position: false,
            mini_needs_position: false,
            last_lyrics_repaint: Instant::now(),
            last_mini_repaint: Instant::now(),
            last_signature: None,
        }
    }

    pub fn set_main_window(&self, hwnd: isize) {
        self.main_window.store(hwnd, Ordering::Relaxed);
    }

    /// Seeds the in-memory viewport geometry from the saved settings. The
    /// first `sync` for a visible window then reopens it at this position.
    pub fn set_saved_geometry(
        &self,
        lyrics_position: Option<[f32; 2]>,
        lyrics_size: Option<[f32; 2]>,
        mini_position: Option<[f32; 2]>,
        mini_size: Option<[f32; 2]>,
    ) {
        let lyrics_position = lyrics_position.and_then(pair_pos);
        let lyrics_size = lyrics_size.and_then(pair_size);
        let mini_position = mini_position.and_then(pair_pos);
        let mini_size = mini_size.and_then(pair_size);
        if let Ok(mut memory) = self.memory.lock() {
            memory.lyrics_position = lyrics_position;
            memory.lyrics_size = lyrics_size;
            memory.mini_position = mini_position;
            memory.mini_size = mini_size;
        }
    }

    pub fn geometry(&self) -> CompanionGeometry {
        self.memory
            .lock()
            .map(|memory| CompanionGeometry {
                lyrics_position: memory.lyrics_position,
                lyrics_size: memory.lyrics_size,
                mini_position: memory.mini_position,
                mini_size: memory.mini_size,
            })
            .unwrap_or_default()
    }

    /// Whether the last sync kept either floating window on screen. Used by
    /// the root window when it is hidden to the tray: a new companion can only
    /// be created from a root UI pass, so the logic tick asks eframe for one.
    pub fn any_visible(&self) -> bool {
        self.lyrics_visible_last || self.mini_visible_last
    }

    pub fn take_actions(&self) -> Vec<CompanionAction> {
        self.actions
            .lock()
            .map(|mut guard| std::mem::take(&mut *guard))
            .unwrap_or_default()
    }

    /// Publish the current playback snapshot and create/hide the native
    /// windows. Must be called once per root update, after any UI changes.
    pub fn sync(
        &mut self,
        snapshot: Option<CompanionSnapshot>,
        ctx: &egui::Context,
        lyrics_visible: bool,
        mini_visible: bool,
    ) {
        if lyrics_visible && !self.lyrics_visible_last {
            self.lyrics_needs_position = true;
        }
        if mini_visible && !self.mini_visible_last {
            self.mini_needs_position = true;
        }
        self.lyrics_visible_last = lyrics_visible;
        self.mini_visible_last = mini_visible;

        let Some(snapshot) = snapshot else {
            if let Ok(mut slot) = self.snapshot.lock() {
                *slot = None;
            }
            self.unlock_visible_last = false;
            return;
        };
        let playing = snapshot.playing;
        let now = Instant::now();
        let locked = snapshot.lyrics_locked;
        let signature = snapshot_signature(&snapshot);
        let changed = self.last_signature != Some(signature);
        self.last_signature = Some(signature);
        if let Ok(mut slot) = self.snapshot.lock() {
            *slot = Some(snapshot.clone());
        }

        // A locked lyric window is click-through, so egui never receives
        // pointer movement over it. Poll the OS cursor while it is on screen
        // and reveal the unlock pill only on hover; the tray menu and Settings
        // stay available as alternate unlock paths.
        let cursor_hover =
            crate::desktop::cursor_inside_window(LYRICS_TITLE, CompanionWindowKind::Lyrics);
        if lyrics_visible && locked && cursor_hover.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let over_lyrics = cursor_hover.unwrap_or(true);
        let over_puck = self.unlock_visible_last
            && crate::desktop::cursor_inside_window(
                LYRICS_UNLOCK_TITLE,
                CompanionWindowKind::Unlock,
            )
            .unwrap_or(false);
        let unlock_visible = unlock_puck_visible(lyrics_visible, locked, over_lyrics || over_puck);
        self.unlock_visible_last = unlock_visible;

        if lyrics_visible {
            let (position, size) = {
                let (stored_position, stored_size) = self
                    .memory
                    .lock()
                    .map(|memory| (memory.lyrics_position, memory.lyrics_size))
                    .unwrap_or((None, None));
                (
                    stored_position.unwrap_or_else(|| default_lyrics_position(ctx)),
                    stored_size.unwrap_or_else(|| Vec2::new(900.0, 190.0)),
                )
            };
            let mut builder = egui::ViewportBuilder::default()
                .with_title(LYRICS_TITLE)
                .with_decorations(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_resizable(true)
                .with_close_button(false)
                .with_minimize_button(false)
                .with_maximize_button(false)
                .with_active(false);
            #[cfg(not(target_os = "windows"))]
            {
                builder = builder
                    .with_transparent(true)
                    .with_mouse_passthrough(locked);
            }
            let first_frame = self.lyrics_needs_position;
            if self.lyrics_needs_position {
                builder = builder.with_position(position).with_inner_size(size);
                self.lyrics_needs_position = false;
            }
            let snapshot = self.snapshot.clone();
            let actions = self.actions.clone();
            let memory = self.memory.clone();
            let main_window = self.main_window.clone();
            let viewport_id = egui::ViewportId::from_hash_of(LYRICS_VIEWPORT);
            ctx.show_viewport_deferred(viewport_id, builder, move |ui, _class| {
                render_lyrics(ui, &snapshot, &actions, &memory, &main_window);
            });
            let refresh = if playing {
                Duration::from_millis(16)
            } else {
                Duration::MAX
            };
            if first_frame || changed || now.duration_since(self.last_lyrics_repaint) >= refresh {
                ctx.request_repaint_of(viewport_id);
                self.last_lyrics_repaint = now;
            }

            if unlock_visible {
                let puck_scale = lyrics_scale(size.y);
                let puck_width = (UNLOCK_PUCK_WIDTH * puck_scale).max(1.0);
                let puck_height = (UNLOCK_PUCK_HEIGHT * puck_scale).max(1.0);
                let puck_position = egui::pos2(
                    position.x + (size.x - puck_width) * 0.5,
                    position.y + 4.0 * puck_scale,
                );
                let builder = egui::ViewportBuilder::default()
                    .with_title(LYRICS_UNLOCK_TITLE)
                    .with_decorations(false)
                    .with_always_on_top()
                    .with_taskbar(false)
                    .with_resizable(false)
                    .with_close_button(false)
                    .with_minimize_button(false)
                    .with_maximize_button(false)
                    .with_position(puck_position)
                    .with_inner_size([puck_width, puck_height]);
                let snapshot = self.snapshot.clone();
                let actions = self.actions.clone();
                let main_window = self.main_window.clone();
                let viewport_id = egui::ViewportId::from_hash_of(LYRICS_UNLOCK_VIEWPORT);
                ctx.show_viewport_deferred(viewport_id, builder, move |ui, _class| {
                    render_lyrics_unlock(ui, &snapshot, &actions, &main_window);
                });
                ctx.request_repaint_of(viewport_id);
            }
        }

        if mini_visible {
            let (position, size) = {
                let (stored_position, stored_size) = self
                    .memory
                    .lock()
                    .map(|memory| (memory.mini_position, memory.mini_size))
                    .unwrap_or((None, None));
                (
                    stored_position.unwrap_or_else(|| default_mini_position(ctx)),
                    stored_size.unwrap_or_else(|| Vec2::new(420.0, 176.0)),
                )
            };
            let mut builder = egui::ViewportBuilder::default()
                .with_title(MINI_TITLE)
                .with_decorations(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_resizable(false)
                .with_close_button(false)
                .with_minimize_button(false)
                .with_maximize_button(false);
            let first_frame = self.mini_needs_position;
            if self.mini_needs_position {
                builder = builder.with_position(position).with_inner_size(size);
                self.mini_needs_position = false;
            }
            let snapshot = self.snapshot.clone();
            let actions = self.actions.clone();
            let memory = self.memory.clone();
            let main_window = self.main_window.clone();
            let viewport_id = egui::ViewportId::from_hash_of(MINI_VIEWPORT);
            ctx.show_viewport_deferred(viewport_id, builder, move |ui, _class| {
                render_mini(ui, &snapshot, &actions, &memory, &main_window);
            });
            let refresh = if playing {
                Duration::from_millis(33)
            } else {
                Duration::MAX
            };
            if first_frame || changed || now.duration_since(self.last_mini_repaint) >= refresh {
                ctx.request_repaint_of(viewport_id);
                self.last_mini_repaint = now;
            }
        }
    }
}

/// Everything the companion windows draw. The playhead itself gets a coarse
/// one-second bucket: it keeps the 60 fps cadence in charge during playback but
/// still repaints at once after a seek while paused, so a click in the mini
/// player or the main window lands without the old 250 ms heartbeat delay.
fn snapshot_signature(snapshot: &CompanionSnapshot) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    snapshot.title.hash(&mut hasher);
    snapshot.artist.hash(&mut hasher);
    snapshot.album.hash(&mut hasher);
    snapshot.playing.hash(&mut hasher);
    snapshot.has_song.hash(&mut hasher);
    snapshot.favorite.hash(&mut hasher);
    snapshot.shuffle.hash(&mut hasher);
    (snapshot.repeat as u8).hash(&mut hasher);
    snapshot.position.round().to_bits().hash(&mut hasher);
    snapshot.duration.to_bits().hash(&mut hasher);
    snapshot.volume.to_bits().hash(&mut hasher);
    snapshot.lyrics.len().hash(&mut hasher);
    snapshot.lyrics_offset_ms.hash(&mut hasher);
    snapshot.lyrics_translation.hash(&mut hasher);
    snapshot.lyrics_opacity.hash(&mut hasher);
    snapshot
        .desktop_lyrics_font_size
        .to_bits()
        .hash(&mut hasher);
    snapshot.desktop_lyrics_played_color.hash(&mut hasher);
    snapshot.desktop_lyrics_unplayed_color.hash(&mut hasher);
    snapshot.lyrics_locked.hash(&mut hasher);
    (snapshot.language == Language::Zh).hash(&mut hasher);
    hasher.finish()
}

fn pair_pos(value: [f32; 2]) -> Option<egui::Pos2> {
    (value[0].is_finite() && value[1].is_finite()).then_some(egui::pos2(value[0], value[1]))
}

fn pair_size(value: [f32; 2]) -> Option<Vec2> {
    (value[0].is_finite() && value[1].is_finite() && value[0] > 1.0 && value[1] > 1.0)
        .then_some(Vec2::new(value[0], value[1]))
}

fn default_lyrics_position(ctx: &egui::Context) -> egui::Pos2 {
    let monitor = ctx
        .input(|input| input.viewport().monitor_size)
        .unwrap_or(Vec2::new(1920.0, 1080.0));
    egui::pos2(
        ((monitor.x - 900.0) * 0.5).max(20.0),
        (monitor.y - 280.0).max(20.0),
    )
}

fn default_mini_position(ctx: &egui::Context) -> egui::Pos2 {
    let monitor = ctx
        .input(|input| input.viewport().monitor_size)
        .unwrap_or(Vec2::new(1920.0, 1080.0));
    egui::pos2((monitor.x - 460.0).max(20.0), 72.0)
}

fn lyrics_chrome_visible(locked: bool) -> bool {
    !locked
}

fn unlock_puck_visible(lyrics_visible: bool, locked: bool, hovered: bool) -> bool {
    lyrics_visible && locked && hovered
}

/// Proportional lyric zoom for the unlocked overlay. The configured size is
/// the size at the 900×190 design height; every other height scales it by the
/// same factor, including when the user scrolls over the window. There is no
/// user-facing minimum or maximum.
fn lyrics_scale(inner_height: f32) -> f32 {
    (inner_height / LYRICS_DESIGN_HEIGHT).max(0.01)
}

/// Scroll over the unlocked lyrics to zoom the window and all of its contents
/// together. Positive `scroll_delta` (wheel up) is zoom in; both axes use one
/// factor so the window keeps its current proportions. The one-pixel floor is
/// only there because a zero-sized native window cannot exist.
fn zoomed_lyrics_size(size: Vec2, scroll_delta: f32) -> Option<Vec2> {
    if !scroll_delta.is_finite() || scroll_delta.abs() < 0.5 {
        return None;
    }
    let factor = (scroll_delta * 0.0015).exp();
    let next = Vec2::new((size.x * factor).max(1.0), (size.y * factor).max(1.0));
    (next != size).then_some(next)
}

fn push_action(
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    main_window: &Arc<AtomicIsize>,
    action: CompanionAction,
) {
    if let Ok(mut queue) = actions.lock() {
        queue.push(action);
    }
    crate::desktop::wake_main_window(main_window.load(Ordering::Relaxed));
}

fn remember_viewport(ctx: &egui::Context, memory: &Arc<Mutex<ViewportMemory>>, lyrics: bool) {
    let Some(rect) = ctx.input(|input| input.viewport().outer_rect) else {
        return;
    };
    if let Ok(mut memory) = memory.lock() {
        if lyrics {
            memory.lyrics_position = Some(rect.min);
            memory.lyrics_size = Some(rect.size());
        } else {
            memory.mini_position = Some(rect.min);
            memory.mini_size = Some(rect.size());
        }
    }
}

fn handle_close(
    ctx: &egui::Context,
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    main_window: &Arc<AtomicIsize>,
    action: CompanionAction,
) {
    if ctx.input(|input| input.viewport().close_requested()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        push_action(actions, main_window, action);
    }
}

fn draw_card(ui: &Ui, rect: Rect, palette: &Palette) {
    let radius = 18.0;
    ui.painter().rect_filled(
        rect.translate(Vec2::new(0.0, 3.0)),
        radius,
        Color32::from_rgba_unmultiplied(0, 0, 0, 110),
    );
    ui.painter().rect_filled(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(13, 11, 10, 255),
    );
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, with_alpha(palette.accent, 46)),
        StrokeKind::Inside,
    );
    let highlight = Rect::from_min_max(
        rect.left_top() + Vec2::new(18.0, 1.0),
        egui::pos2(rect.right() - 18.0, rect.top() + 2.0),
    );
    ui.painter().line_segment(
        [highlight.left_center(), highlight.right_center()],
        Stroke::new(1.0, with_alpha(Color32::WHITE, 18)),
    );
}

fn draw_cover(ui: &mut Ui, snapshot: &CompanionSnapshot, size: f32, palette: &Palette) {
    let (rect, _response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if let Some(texture) = &snapshot.cover {
        ui.painter()
            .rect_filled(rect.expand(2.0), 11.0, with_alpha(Color32::BLACK, 80));
        ui.put(
            rect,
            egui::Image::new(texture)
                .fit_to_exact_size(rect.size())
                .corner_radius(9.0),
        );
    } else {
        widgets::draw_cover(ui.painter(), rect, &snapshot.album, palette);
    }
}

/// Unlocked lyrics sit on a semi-transparent card. On Windows the window
/// itself carries the alpha (`LWA_ALPHA`), so an opaque fill here becomes
/// translucent on screen while the text and toolbar stay readable. Locked
/// lyrics skip this card entirely and use the colour-key transparency.
fn draw_lyrics_card(ui: &Ui, rect: Rect, palette: &Palette, scale: f32) {
    let radius = (18.0 * scale)
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5);
    let width = (1.0 * scale).max(0.5);
    ui.painter()
        .rect_filled(rect, radius, Color32::from_rgb(13, 11, 10));
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(width, with_alpha(palette.accent, 70)),
        StrokeKind::Inside,
    );
    let inset = (18.0 * scale).min(rect.width() * 0.45);
    let highlight = Rect::from_min_max(
        rect.left_top() + Vec2::new(inset, 1.0 * scale),
        egui::pos2(rect.right() - inset, rect.top() + 2.0 * scale),
    );
    ui.painter().line_segment(
        [highlight.left_center(), highlight.right_center()],
        Stroke::new(width, with_alpha(Color32::WHITE, 14)),
    );
}

/// Shrinks a font until its measured text fits the available box. The overlay
/// never wraps or ellipsizes lyric lines, so this is what keeps long lines fully
/// visible at any window width.
fn fit_font_size(
    base_size: f32,
    natural_width: f32,
    natural_height: f32,
    max_width: f32,
    max_height: f32,
) -> f32 {
    let mut scale = 1.0_f32;
    if natural_width > max_width.max(1.0) {
        scale = scale.min(max_width.max(1.0) / natural_width);
    }
    if natural_height > max_height.max(1.0) {
        scale = scale.min(max_height.max(1.0) / natural_height);
    }
    (base_size * scale).max(1.0)
}

fn lyric_galley(
    ui: &Ui,
    text: &str,
    base_size: f32,
    color: Color32,
    max_width: f32,
    max_height: f32,
) -> (f32, Arc<egui::Galley>) {
    let measured = ui
        .painter()
        .layout_no_wrap(text.to_owned(), display_font(base_size), color);
    let fitted = fit_font_size(
        base_size,
        measured.size().x,
        measured.size().y,
        max_width,
        max_height,
    );
    // Leave a hair of room so rounding cannot clip the final glyph.
    let fitted = if fitted < base_size {
        (fitted * 0.995).max(1.0)
    } else {
        base_size
    };
    if (fitted - base_size).abs() < 0.01 {
        (base_size, measured)
    } else {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), display_font(fitted), color);
        (fitted, galley)
    }
}

/// Draws a dark outline around the glyphs. KuGou-style desktop lyrics stay
/// readable over bright and busy wallpapers because the fill never touches the
/// background directly.
fn paint_outlined_line(
    ui: &Ui,
    text: &str,
    size: f32,
    galley: &Arc<egui::Galley>,
    position: egui::Pos2,
    color: Color32,
    outline: Color32,
    progress: f32,
    played_color: Color32,
) {
    if outline.a() > 0 {
        let stroke_galley =
            ui.painter()
                .layout_no_wrap(text.to_owned(), display_font(size), outline);
        let radius = (size * 0.065).clamp(1.0, 3.0);
        for (dx, dy) in [
            (-radius, 0.0),
            (radius, 0.0),
            (0.0, -radius),
            (0.0, radius),
            (-radius, -radius),
            (radius, -radius),
            (-radius, radius),
            (radius, radius),
        ] {
            ui.painter()
                .galley(position + Vec2::new(dx, dy), stroke_galley.clone(), outline);
        }
    }
    ui.painter().galley(position, galley.clone(), color);
    let progress = progress.clamp(0.0, 1.0);
    if progress <= 0.0 || played_color == color {
        return;
    }
    let played_galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), display_font(size), played_color);
    if progress >= 1.0 {
        ui.painter()
            .galley_with_override_text_color(position, played_galley, played_color);
        return;
    }
    let clip = Rect::from_min_max(
        position,
        egui::pos2(
            position.x + played_galley.size().x * progress,
            position.y + played_galley.size().y,
        ),
    )
    .intersect(ui.clip_rect());
    ui.painter()
        .with_clip_rect(clip)
        .galley_with_override_text_color(position, played_galley.clone(), played_color);
}

fn lyric_pair(
    lyrics: &[(f64, String)],
    position: f64,
    offset_ms: i64,
) -> (Option<usize>, Option<usize>) {
    let first_visible = lyrics.iter().position(|(_, line)| !line.trim().is_empty());
    let timed = lyrics.iter().any(|(time, _)| *time > 0.0);
    let current = if timed {
        active_lyric(lyrics, position, offset_ms)
            .map(|(index, _)| index)
            .or(first_visible)
    } else {
        first_visible
    };
    let next = current.and_then(|index| {
        lyrics
            .iter()
            .enumerate()
            .skip(index + 1)
            .find(|(_, (_, line))| !line.trim().is_empty())
            .map(|(index, _)| index)
    });
    (current, next)
}

/// How much of one lyric line has already been sung, from 0 to 1.
/// Kept as a thin wrapper so desktop lyrics and the full player share the
/// exact same timing rule.
fn lyric_line_progress(
    lyrics: &[(f64, String)],
    index: usize,
    position: f64,
    offset_ms: i64,
) -> f32 {
    library::lyric_line_progress(lyrics, index, position, offset_ms)
}

fn lyrics_toolbar(
    ui: &mut Ui,
    snapshot: &CompanionSnapshot,
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    main_window: &Arc<AtomicIsize>,
    palette: Palette,
    toolbar_button: f32,
    unit: f32,
) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0 * unit;
        if icons::icon_button_scaled(
            ui,
            Icon::Close,
            toolbar_button,
            with_alpha(Color32::WHITE, 210),
            with_alpha(Color32::WHITE, 34),
            snapshot.t("Close desktop lyrics", "关闭桌面歌词"),
            unit,
        )
        .clicked()
        {
            push_action(actions, main_window, CompanionAction::CloseLyrics);
        }
        if icons::icon_button_scaled(
            ui,
            Icon::Lock,
            toolbar_button,
            with_alpha(Color32::WHITE, 210),
            with_alpha(Color32::WHITE, 34),
            snapshot.t("Lock and click through", "锁定并鼠标穿透"),
            unit,
        )
        .clicked()
        {
            push_action(actions, main_window, CompanionAction::ToggleLyricsLock);
        }
        if icons::icon_button_scaled(
            ui,
            Icon::Expand,
            toolbar_button,
            with_alpha(Color32::WHITE, 210),
            with_alpha(Color32::WHITE, 34),
            snapshot.t("Open player", "打开播放页"),
            unit,
        )
        .clicked()
        {
            push_action(actions, main_window, CompanionAction::OpenNowPlaying);
        }
        let control_color = if snapshot.has_song {
            with_alpha(Color32::WHITE, 220)
        } else {
            with_alpha(Color32::WHITE, 70)
        };
        if icons::icon_button_scaled(
            ui,
            Icon::Next,
            toolbar_button,
            control_color,
            with_alpha(Color32::WHITE, 34),
            snapshot.t("Next", "下一首"),
            unit,
        )
        .clicked()
            && snapshot.has_song
        {
            push_action(actions, main_window, CompanionAction::Next);
        }
        let play_icon = if snapshot.playing {
            Icon::Pause
        } else {
            Icon::Play
        };
        let play_label = if snapshot.playing {
            snapshot.t("Pause", "暂停")
        } else {
            snapshot.t("Play", "播放")
        };
        if icons::icon_button_scaled(
            ui,
            play_icon,
            toolbar_button,
            control_color,
            with_alpha(Color32::WHITE, 34),
            play_label,
            unit,
        )
        .clicked()
            && snapshot.has_song
        {
            push_action(actions, main_window, CompanionAction::TogglePlay);
        }
        if icons::icon_button_scaled(
            ui,
            Icon::Prev,
            toolbar_button,
            control_color,
            with_alpha(Color32::WHITE, 34),
            snapshot.t("Previous", "上一首"),
            unit,
        )
        .clicked()
            && snapshot.has_song
        {
            push_action(actions, main_window, CompanionAction::Previous);
        }
        let heart_color = if snapshot.favorite {
            FAVORITE_RED
        } else if snapshot.has_song {
            with_alpha(Color32::WHITE, 220)
        } else {
            with_alpha(Color32::WHITE, 70)
        };
        let heart_label = if snapshot.favorite {
            snapshot.t("Remove from favorites", "取消收藏")
        } else {
            snapshot.t("Add to favorites", "添加到我喜欢")
        };
        if icons::icon_button_toggle_scaled(
            ui,
            Icon::Heart,
            toolbar_button,
            heart_color,
            with_alpha(Color32::WHITE, 34),
            heart_label,
            unit,
            snapshot.favorite,
        )
        .clicked()
            && snapshot.has_song
        {
            push_action(actions, main_window, CompanionAction::ToggleFavorite);
        }
    });
}

fn render_lyrics(
    ui: &mut egui::Ui,
    shared: &Arc<Mutex<Option<CompanionSnapshot>>>,
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    memory: &Arc<Mutex<ViewportMemory>>,
    main_window: &Arc<AtomicIsize>,
) {
    let ctx = ui.ctx().clone();
    let Some(snapshot) = shared.lock().map(|slot| slot.clone()).unwrap_or_default() else {
        return;
    };
    let window_scale = lyrics_scale(ctx.input(|input| {
        input
            .viewport()
            .inner_rect
            .or(input.viewport().outer_rect)
            .map(|rect| rect.height())
            .unwrap_or(LYRICS_DESIGN_HEIGHT)
    }));
    crate::desktop::configure_companion_window(
        LYRICS_TITLE,
        crate::desktop::CompanionWindowKind::Lyrics,
        snapshot.lyrics_locked,
        window_scale,
    );
    handle_close(&ctx, actions, main_window, CompanionAction::CloseLyrics);
    remember_viewport(&ctx, memory, true);

    let palette = snapshot.palette;
    let ink = Color32::from_rgb(0xF8, 0xF3, 0xEA);
    let opacity = (snapshot.lyrics_opacity as f32 / 100.0).clamp(0.3, 1.0);
    let alpha = |value: u8| ((value as f32) * opacity).round() as u8;
    let locked = snapshot.lyrics_locked;
    let outline = with_alpha(Color32::from_rgb(8, 7, 6), 235);

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
        .show(ui, |ui| {
            let viewport = ui.max_rect();
            let scale = lyrics_scale(viewport.height());
            if !locked {
                let scroll = ctx.input(|input| input.smooth_scroll_delta.y);
                if let Some(size) = zoomed_lyrics_size(viewport.size(), scroll) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                }
            }
            let active_size =
                (snapshot.desktop_lyrics_font_size.clamp(18.0, 56.0) * scale).max(1.0);
            let card_inset = Vec2::new(
                (6.0 * scale).min(viewport.width() * 0.25),
                (5.0 * scale).min(viewport.height() * 0.25),
            );
            let card = viewport.shrink2(card_inset);
            if lyrics_chrome_visible(locked) {
                draw_lyrics_card(ui, card, &palette, scale);
            }
            let inner = card.shrink2(Vec2::new(
                (20.0 * scale).min(card.width() * 0.25),
                (8.0 * scale).min(card.height() * 0.2),
            ));
            let mut body = inner;

            if lyrics_chrome_visible(locked) {
                let base_button = if inner.width() < 560.0 * scale {
                    LYRICS_TOOLBAR_BUTTON_COMPACT
                } else {
                    LYRICS_TOOLBAR_BUTTON
                };
                let toolbar_padding = 32.0 * scale;
                let max_button = ((inner.width() - toolbar_padding).max(1.0) / 7.0).max(1.0);
                let toolbar_button = (base_button * scale).min(max_button).max(1.0);
                let unit = (toolbar_button / base_button).max(0.01);
                let header_height = toolbar_button + 6.0 * unit;
                let pill_width = 7.0 * toolbar_button + 6.0 * 2.0 * unit + 20.0 * unit;
                let header =
                    Rect::from_min_size(inner.min, Vec2::new(inner.width(), header_height));
                let pill = Rect::from_min_size(
                    egui::pos2(header.right() - pill_width, header.top() + unit),
                    Vec2::new(pill_width, toolbar_button + 4.0 * unit),
                );
                let drag_rect = Rect::from_min_max(
                    header.min,
                    egui::pos2(
                        (pill.left() - 10.0 * unit).max(header.left() + 30.0 * unit),
                        header.bottom(),
                    ),
                );
                let drag = ui.allocate_rect(drag_rect, Sense::drag());
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(drag_rect.left() + 10.0 * unit, drag_rect.center().y),
                        Vec2::splat(22.0 * unit),
                    ),
                    Icon::Grip,
                    with_alpha(ink, 140),
                    (1.2 * unit).max(0.3),
                );
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    push_action(actions, main_window, CompanionAction::OpenNowPlaying);
                }
                let pill_radius = (18.0 * unit).min(pill.height() * 0.5);
                ui.painter()
                    .rect_filled(pill, pill_radius, Color32::from_rgb(15, 13, 11));
                ui.painter().rect_stroke(
                    pill,
                    pill_radius,
                    Stroke::new((1.0 * unit).max(0.5), with_alpha(palette.accent, 90)),
                    StrokeKind::Inside,
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(pill.shrink2(Vec2::new(10.0 * unit, 2.0 * unit))),
                    |ui| {
                        lyrics_toolbar(
                            ui,
                            &snapshot,
                            actions,
                            main_window,
                            palette,
                            toolbar_button,
                            unit,
                        );
                    },
                );
                body.min.y = header.bottom() + 8.0 * unit;
            } else {
                // The separate unlock puck sits in this strip; keep the lyric
                // lines below it.
                body.min.y = inner.top() + UNLOCK_PUCK_HEIGHT * scale;
            }
            body.max.y = inner.bottom() - 2.0 * scale;
            if body.bottom() <= body.top() {
                return;
            }

            // The whole lyric area can be dragged, like KuGou's overlay. The
            // toolbar lives in the header above, so this never steals its
            // clicks.
            let body_drag = ui.allocate_rect(body, Sense::drag());
            if body_drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if body_drag.double_clicked() {
                push_action(actions, main_window, CompanionAction::OpenNowPlaying);
            }

            let has_lyrics = snapshot
                .lyrics
                .iter()
                .any(|(_, line)| !line.trim().is_empty());
            let (main_line, sub_line, main_progress) = if has_lyrics {
                let (current, next) = lyric_pair(
                    &snapshot.lyrics,
                    snapshot.position,
                    snapshot.lyrics_offset_ms,
                );
                let display = |line: &str| -> String {
                    if snapshot.lyrics_translation {
                        line.to_owned()
                    } else {
                        library::lyric_original(line).to_owned()
                    }
                };
                let main = current
                    .and_then(|index| snapshot.lyrics.get(index))
                    .map(|(_, line)| display(line))
                    .unwrap_or_default();
                let sub = next
                    .and_then(|index| snapshot.lyrics.get(index))
                    .map(|(_, line)| display(line))
                    .unwrap_or_default();
                let progress = current
                    .map(|index| {
                        lyric_line_progress(
                            &snapshot.lyrics,
                            index,
                            snapshot.position,
                            snapshot.lyrics_offset_ms,
                        )
                    })
                    .unwrap_or(0.0);
                (main, sub, progress)
            } else {
                (
                    snapshot.title.clone(),
                    snapshot
                        .t("No lyrics for this track", "这首歌没有歌词")
                        .to_owned(),
                    0.0,
                )
            };

            if main_line.trim().is_empty() && sub_line.trim().is_empty() {
                return;
            }

            let (main_color, played_color, sub_color) = if has_lyrics {
                (
                    with_alpha(snapshot.desktop_lyrics_unplayed_color, alpha(235)),
                    with_alpha(snapshot.desktop_lyrics_played_color, alpha(255)),
                    with_alpha(snapshot.desktop_lyrics_unplayed_color, alpha(150)),
                )
            } else {
                (
                    with_alpha(ink, alpha(235)),
                    with_alpha(ink, alpha(235)),
                    with_alpha(ink, alpha(150)),
                )
            };

            let gap = 4.0 * scale;
            let mut main_base = if has_lyrics {
                active_size
            } else {
                active_size * 0.85
            };
            let mut sub_base = (active_size * 0.88).max(12.0);
            let mut main = lyric_galley(
                ui,
                &main_line,
                main_base,
                main_color,
                body.width(),
                body.height(),
            );
            let mut sub = if sub_line.trim().is_empty() {
                None
            } else {
                Some(lyric_galley(
                    ui,
                    &sub_line,
                    sub_base,
                    sub_color,
                    body.width(),
                    body.height(),
                ))
            };
            // A very long active line can shrink below the next line. Keep the
            // visual hierarchy even when the window is narrow.
            if let Some((sub_size, _)) = &sub {
                if *sub_size > main.0 * 0.94 {
                    sub_base = (main.0 * 0.94).max(1.0);
                    sub = Some(lyric_galley(
                        ui,
                        &sub_line,
                        sub_base,
                        sub_color,
                        body.width(),
                        body.height(),
                    ));
                }
            }

            let rendered_height = main.1.size().y
                + sub.as_ref().map_or(0.0, |(_, galley)| galley.size().y)
                + if sub.is_some() { gap } else { 0.0 };
            if rendered_height > body.height() {
                let factor = ((body.height() - if sub.is_some() { gap } else { 0.0 }).max(1.0)
                    / rendered_height)
                    .min(1.0);
                main_base = (main_base * factor).max(1.0);
                sub_base = (sub_base * factor).max(1.0);
                main = lyric_galley(
                    ui,
                    &main_line,
                    main_base,
                    main_color,
                    body.width(),
                    body.height(),
                );
                sub = if sub_line.trim().is_empty() {
                    None
                } else {
                    Some(lyric_galley(
                        ui,
                        &sub_line,
                        sub_base,
                        sub_color,
                        body.width(),
                        body.height(),
                    ))
                };
            }

            let main_position = body.left_top();
            paint_outlined_line(
                ui,
                &main_line,
                main.0,
                &main.1,
                main_position,
                main_color,
                outline,
                main_progress,
                played_color,
            );
            if let Some((sub_size, sub_galley)) = &sub {
                let position = egui::pos2(
                    body.right() - sub_galley.size().x,
                    body.bottom() - sub_galley.size().y,
                );
                paint_outlined_line(
                    ui, &sub_line, *sub_size, sub_galley, position, sub_color, outline, 0.0,
                    sub_color,
                );
            }
        });
    if snapshot.playing {
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn render_lyrics_unlock(
    ui: &mut egui::Ui,
    shared: &Arc<Mutex<Option<CompanionSnapshot>>>,
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    main_window: &Arc<AtomicIsize>,
) {
    let Some(snapshot) = shared.lock().map(|slot| slot.clone()).unwrap_or_default() else {
        return;
    };
    crate::desktop::configure_companion_window(
        LYRICS_UNLOCK_TITLE,
        crate::desktop::CompanionWindowKind::Unlock,
        false,
        1.0,
    );
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
        .show(ui, |ui| {
            let scale = (ui.max_rect().height() / UNLOCK_PUCK_HEIGHT).max(0.01);
            let rect = ui
                .max_rect()
                .shrink((1.0 * scale).min(ui.max_rect().width() * 0.1));
            let response = ui
                .allocate_rect(rect, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            // Press feedback: the pill alone answered hover, so clicking it felt
            // like nothing happened until the window chrome came back.
            let press = if crate::ui::motion::reduce_motion() {
                0.0
            } else {
                ui.ctx().animate_bool_with_time(
                    response.id.with("unlock-press"),
                    response.is_pointer_button_down_on(),
                    crate::ui::motion::PRESS_SECONDS,
                )
            };
            let rect = Rect::from_center_size(
                rect.center(),
                rect.size() * (1.0 - press * 0.06),
            );
            let background = if response.hovered() {
                Color32::from_rgba_unmultiplied(28, 24, 20, 245)
            } else {
                Color32::from_rgba_unmultiplied(12, 10, 9, 222)
            };
            let radius = rect.height() * 0.5;
            ui.painter().rect_filled(rect, radius, background);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(
                    (1.0 * scale).max(0.5),
                    with_alpha(
                        snapshot.palette.accent,
                        if response.hovered() || press > 0.01 { 170 } else { 100 },
                    ),
                ),
                StrokeKind::Inside,
            );
            let label = snapshot.t("Unlock", "解锁");
            let color = with_alpha(Color32::WHITE, 232);
            let galley = ui.painter().layout_no_wrap(
                label.to_owned(),
                FontId::proportional((12.5 * scale).max(1.0)),
                color,
            );
            let icon_size = (18.0 * scale).max(1.0);
            let gap = 7.0 * scale;
            let total = icon_size + gap + galley.size().x;
            let left = rect.center().x - total * 0.5;
            icons::paint(
                ui.painter(),
                Rect::from_min_size(
                    egui::pos2(left, rect.center().y - icon_size * 0.5),
                    Vec2::splat(icon_size),
                ),
                Icon::Unlock,
                color,
                (1.6 * scale).max(0.3),
            );
            ui.painter().galley(
                egui::pos2(
                    left + icon_size + gap,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                color,
            );
            if response.clicked() {
                push_action(actions, main_window, CompanionAction::ToggleLyricsLock);
            }
        });
}

fn render_mini(
    ui: &mut egui::Ui,
    shared: &Arc<Mutex<Option<CompanionSnapshot>>>,
    actions: &Arc<Mutex<Vec<CompanionAction>>>,
    memory: &Arc<Mutex<ViewportMemory>>,
    main_window: &Arc<AtomicIsize>,
) {
    let ctx = ui.ctx().clone();
    let Some(snapshot) = shared.lock().map(|slot| slot.clone()).unwrap_or_default() else {
        return;
    };
    crate::desktop::configure_companion_window(
        MINI_TITLE,
        crate::desktop::CompanionWindowKind::Mini,
        false,
        1.0,
    );
    handle_close(&ctx, actions, main_window, CompanionAction::CloseMini);
    remember_viewport(&ctx, memory, false);

    let palette = snapshot.palette;
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
        .show(ui, |ui| {
            let card = ui.max_rect().shrink2(Vec2::new(6.0, 5.0));
            draw_card(ui, card, &palette);
            let inner = card.shrink2(Vec2::new(14.0, 9.0));

            let header = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 20.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
                ui.horizontal(|ui| {
                    let drag_width = (ui.available_width() - 58.0).max(80.0);
                    let (drag_rect, drag) =
                        ui.allocate_exact_size(Vec2::new(drag_width, 20.0), Sense::drag());
                    icons::paint(
                        ui.painter(),
                        Rect::from_center_size(
                            egui::pos2(drag_rect.left() + 5.0, drag_rect.center().y),
                            Vec2::splat(11.0),
                        ),
                        Icon::Grip,
                        palette.faint,
                        1.1,
                    );
                    ui.painter().text(
                        egui::pos2(drag_rect.left() + 15.0, drag_rect.center().y),
                        Align2::LEFT_CENTER,
                        "LILT",
                        FontId::proportional(8.5),
                        palette.muted,
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag.double_clicked() {
                        push_action(actions, main_window, CompanionAction::ShowMain);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_button(
                            ui,
                            Icon::Close,
                            22.0,
                            palette.muted,
                            palette.surface_hi,
                            snapshot.t("Close mini player", "关闭迷你播放器"),
                        )
                        .clicked()
                        {
                            push_action(actions, main_window, CompanionAction::CloseMini);
                        }
                        if icons::icon_button(
                            ui,
                            Icon::Expand,
                            22.0,
                            palette.muted,
                            palette.surface_hi,
                            snapshot.t("Open full player", "打开完整播放器"),
                        )
                        .clicked()
                        {
                            push_action(actions, main_window, CompanionAction::ShowMain);
                        }
                    });
                });
            });

            let body = Rect::from_min_max(
                egui::pos2(inner.left(), header.bottom() + 5.0),
                egui::pos2(inner.right(), header.bottom() + 69.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                ui.horizontal(|ui| {
                    draw_cover(ui, &snapshot, 62.0, &palette);
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(&snapshot.title)
                                    .size(14.0)
                                    .strong()
                                    .color(palette.text),
                            )
                            .truncate()
                            .selectable(false),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&snapshot.artist)
                                    .size(10.5)
                                    .color(palette.muted),
                            )
                            .truncate()
                            .selectable(false),
                        );
                        if !snapshot.album.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&snapshot.album)
                                        .size(9.5)
                                        .color(palette.faint),
                                )
                                .truncate()
                                .selectable(false),
                            );
                        }
                    });
                });
            });

            let controls_top = body.bottom() + 1.0;
            let controls = Rect::from_min_size(
                egui::pos2(inner.left(), controls_top),
                Vec2::new(inner.width(), 34.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(controls), |ui| {
                ui.horizontal(|ui| {
                    let group = 158.0;
                    ui.add_space(((ui.available_width() - group) * 0.5).max(0.0));
                    let mode = PlaybackMode::from_settings(snapshot.shuffle, snapshot.repeat);
                    let (mode_icon, mode_color, mode_label) = match mode {
                        PlaybackMode::Sequential => (
                            Icon::PlaylistPlay,
                            palette.muted,
                            snapshot.t("Play in order", "顺序播放"),
                        ),
                        PlaybackMode::LoopAll => (
                            Icon::Repeat,
                            palette.accent,
                            snapshot.t("Repeat all", "列表循环"),
                        ),
                        PlaybackMode::RepeatOne => (
                            Icon::RepeatOne,
                            palette.accent,
                            snapshot.t("Repeat one", "单曲循环"),
                        ),
                        PlaybackMode::Shuffle => (
                            Icon::Shuffle,
                            palette.accent,
                            snapshot.t("Shuffle", "随机播放"),
                        ),
                    };
                    if icons::icon_button(
                        ui,
                        mode_icon,
                        24.0,
                        mode_color,
                        palette.surface_hi,
                        mode_label,
                    )
                    .clicked()
                    {
                        push_action(actions, main_window, CompanionAction::CyclePlaybackMode);
                    }
                    if icons::icon_button(
                        ui,
                        Icon::Prev,
                        27.0,
                        palette.text,
                        palette.surface_hi,
                        snapshot.t("Previous", "上一首"),
                    )
                    .clicked()
                    {
                        push_action(actions, main_window, CompanionAction::Previous);
                    }
                    if widgets::play_button(ui, 34.0, snapshot.playing, &palette).clicked() {
                        push_action(actions, main_window, CompanionAction::TogglePlay);
                    }
                    if icons::icon_button(
                        ui,
                        Icon::Next,
                        27.0,
                        palette.text,
                        palette.surface_hi,
                        snapshot.t("Next", "下一首"),
                    )
                    .clicked()
                    {
                        push_action(actions, main_window, CompanionAction::Next);
                    }
                    let heart_color = if snapshot.favorite {
                        FAVORITE_RED
                    } else if snapshot.has_song {
                        palette.text
                    } else {
                        palette.faint
                    };
                    let heart_label = if snapshot.favorite {
                        snapshot.t("Remove favorite", "取消收藏")
                    } else {
                        snapshot.t("Favorite", "添加到我喜欢")
                    };
                    if icons::icon_button_toggle(
                        ui,
                        Icon::Heart,
                        24.0,
                        heart_color,
                        palette.surface_hi,
                        heart_label,
                        snapshot.favorite,
                    )
                    .clicked()
                        && snapshot.has_song
                    {
                        push_action(actions, main_window, CompanionAction::ToggleFavorite);
                    }
                });
            });

            let progress = Rect::from_min_size(
                egui::pos2(inner.left(), controls.bottom() + 1.0),
                Vec2::new(inner.width(), 18.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(progress), |ui| {
                let position = snapshot.position.min(snapshot.duration);
                let fraction = if snapshot.duration > 0.0 {
                    position / snapshot.duration
                } else {
                    0.0
                };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format_duration(position))
                            .font(FontId::monospace(8.5))
                            .color(palette.faint),
                    );
                    let width = (ui.available_width() - 66.0).max(70.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 14.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let response = widgets::seek_bar(ui, fraction, &palette, 14.0);
                            if let Some(value) = response.changed {
                                push_action(
                                    actions,
                                    main_window,
                                    CompanionAction::Seek(value * snapshot.duration),
                                );
                            }
                        },
                    );
                    ui.label(
                        RichText::new(format_duration(snapshot.duration))
                            .font(FontId::monospace(8.5))
                            .color(palette.faint),
                    );
                });
            });

            let hint = if snapshot.volume <= 0.001 {
                snapshot.t("Muted", "静音")
            } else {
                ""
            };
            if !hint.is_empty() {
                ui.painter().text(
                    egui::pos2(card.right() - 18.0, card.bottom() - 10.0),
                    Align2::RIGHT_CENTER,
                    hint,
                    FontId::proportional(8.5),
                    palette.warn,
                );
            }
        });
    if snapshot.playing {
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

/// Used by the main window for the lyric header preview and for tests.
pub fn active_lyric(
    lyrics: &[(f64, String)],
    position: f64,
    offset_ms: i64,
) -> Option<(usize, String)> {
    let lyric_position = library::lyrics_position(position, offset_ms);
    lyrics
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (time, line))| *time <= lyric_position + 0.1 && !line.trim().is_empty())
        .map(|(index, (_, line))| (index, line.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_lyrics_hide_the_frame_and_controls() {
        assert!(lyrics_chrome_visible(false));
        assert!(!lyrics_chrome_visible(true));
    }

    #[test]
    fn font_size_shrinks_to_fit_width_and_height() {
        assert!((fit_font_size(40.0, 1000.0, 50.0, 500.0, 100.0) - 20.0).abs() < 0.01);
        assert!((fit_font_size(40.0, 200.0, 200.0, 500.0, 100.0) - 20.0).abs() < 0.01);
        assert!((fit_font_size(40.0, 200.0, 40.0, 500.0, 100.0) - 40.0).abs() < 0.01);
    }

    #[test]
    fn lyric_scale_follows_window_height_without_caps() {
        assert!((lyrics_scale(190.0) - 1.0).abs() < 0.001);
        assert!((lyrics_scale(285.0) - 1.5).abs() < 0.001);
        assert!((lyrics_scale(160.0) - 160.0 / 190.0).abs() < 0.001);
        assert!((lyrics_scale(10.0) - 10.0 / 190.0).abs() < 0.001);
        assert!((lyrics_scale(5000.0) - 5000.0 / 190.0).abs() < 0.001);
    }

    #[test]
    fn scroll_zooms_both_axes_by_one_factor_without_caps() {
        let size = Vec2::new(900.0, 190.0);
        let zoomed = zoomed_lyrics_size(size, 100.0).expect("wheel up should zoom");
        assert!(zoomed.x > size.x && zoomed.y > size.y);
        assert!((zoomed.x / zoomed.y - size.x / size.y).abs() < 0.001);

        let smaller = zoomed_lyrics_size(size, -100.0).expect("wheel down should zoom out");
        assert!(smaller.x < size.x && smaller.y < size.y);
        assert!((smaller.x / smaller.y - size.x / size.y).abs() < 0.001);

        let huge = zoomed_lyrics_size(Vec2::new(6000.0, 1200.0), 100.0)
            .expect("large windows should keep growing");
        assert!(huge.x > 6000.0 && huge.y > 1200.0);

        assert_eq!(zoomed_lyrics_size(size, 0.1), None);
        assert_eq!(
            zoomed_lyrics_size(Vec2::new(2.0, 2.0), -1000.0),
            Some(Vec2::new(1.0, 1.0))
        );
        assert_eq!(zoomed_lyrics_size(Vec2::new(1.0, 1.0), -1000.0), None);
    }

    #[test]
    fn lyric_pair_skips_blank_lines_and_keeps_next_line() {
        let lyrics = vec![
            (0.0, "intro".to_owned()),
            (2.0, "one".to_owned()),
            (4.0, String::new()),
            (6.0, "two".to_owned()),
        ];
        assert_eq!(lyric_pair(&lyrics, 3.0, 0), (Some(1), Some(3)));
        assert_eq!(lyric_pair(&lyrics, 7.0, 0), (Some(3), None));
        assert_eq!(lyric_pair(&lyrics, 0.5, 0), (Some(0), Some(1)));
    }

    #[test]
    fn lyric_pair_uses_the_first_line_before_its_timestamp() {
        let lyrics = vec![(2.0, "later".to_owned()), (4.0, "next".to_owned())];
        assert_eq!(lyric_pair(&lyrics, 0.5, 0), (Some(0), Some(1)));
    }

    #[test]
    fn lyric_progress_wipes_between_line_timestamps() {
        let lyrics = vec![
            (10.0, "first".to_owned()),
            (12.0, String::new()),
            (14.0, "second".to_owned()),
        ];
        assert!((lyric_line_progress(&lyrics, 0, 10.0, 0) - 0.0).abs() < 0.001);
        assert!((lyric_line_progress(&lyrics, 0, 12.0, 0) - 0.5).abs() < 0.001);
        assert!((lyric_line_progress(&lyrics, 0, 13.0, 1000) - 0.5).abs() < 0.001);
        assert!((lyric_line_progress(&lyrics, 0, 17.0, 0) - 1.0).abs() < 0.001);
        assert!((lyric_line_progress(&lyrics, 2, 16.0, 0) - (2.0 / 6.0)).abs() < 0.001);
    }

    #[test]
    fn lyric_progress_is_full_for_plain_lyrics_and_caps_long_gaps() {
        let plain = vec![(0.0, "one".to_owned()), (0.0, "two".to_owned())];
        assert!((lyric_line_progress(&plain, 0, 99.0, 0) - 1.0).abs() < 0.001);

        let long_gap = vec![(0.0, "one".to_owned()), (30.0, "two".to_owned())];
        assert!((lyric_line_progress(&long_gap, 0, 8.0, 0) - 1.0).abs() < 0.001);
        assert!((lyric_line_progress(&long_gap, 0, 4.0, 0) - 0.5).abs() < 0.001);
    }

    #[test]
    fn unlock_puck_only_appears_for_visible_locked_and_hovered_lyrics() {
        assert!(unlock_puck_visible(true, true, true));
        assert!(!unlock_puck_visible(true, true, false));
        assert!(!unlock_puck_visible(true, false, true));
        assert!(!unlock_puck_visible(false, true, true));
        assert!(!unlock_puck_visible(false, false, false));
    }

    #[test]
    fn active_line_uses_offset_and_skips_blank_lines() {
        let lyrics = vec![
            (0.0, String::new()),
            (2.0, "first".to_owned()),
            (4.0, "second".to_owned()),
        ];
        assert_eq!(
            active_lyric(&lyrics, 3.0, 0).map(|(_, line)| line),
            Some("first".to_owned())
        );
        assert_eq!(
            active_lyric(&lyrics, 4.0, 2000).map(|(_, line)| line),
            Some("first".to_owned())
        );
        assert_eq!(
            active_lyric(&lyrics, 6.0, 2000).map(|(_, line)| line),
            Some("second".to_owned())
        );
        assert_eq!(active_lyric(&lyrics, 0.5, 0).map(|(_, line)| line), None);
    }
}
