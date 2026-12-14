use crate::icons::{self, Icon};
use crate::model::{initials, PlaybackMode, Song, ThemePack};
use crate::theme::{cover_palette, mix, with_alpha, Palette, FAVORITE_RED};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Rect, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2,
};

pub fn section_label(ui: &mut Ui, text: &str, palette: &Palette) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .font(FontId::proportional(10.0))
            .color(palette.faint)
            .strong(),
    );
    ui.add_space(2.0);
}

pub fn nav_item(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    collapsed: bool,
    palette: &Palette,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    let hovered = response.hovered();
    if selected {
        ui.painter()
            .rect_filled(rect, 7.0, mix(palette.sidebar, palette.accent, 0.12));
        ui.painter().rect_filled(
            Rect::from_min_size(
                egui::pos2(rect.left(), rect.center().y - 8.0),
                Vec2::new(3.0, 16.0),
            ),
            2.0,
            palette.accent,
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, 7.0, mix(palette.sidebar, palette.text, 0.055));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            7.0,
            Stroke::new(1.5, with_alpha(palette.accent, 220)),
            StrokeKind::Inside,
        );
    }
    let icon_color = if selected {
        palette.accent
    } else if hovered {
        palette.text
    } else {
        palette.muted
    };
    if collapsed {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
            icon,
            icon_color,
            1.5,
        );
        response.on_hover_text(label)
    } else {
        icons::paint(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(rect.left() + 9.0, rect.center().y - 7.0),
                Vec2::splat(14.0),
            ),
            icon,
            icon_color,
            1.5,
        );
        ui.painter().text(
            egui::pos2(rect.left() + 31.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.0),
            if selected { palette.accent } else { icon_color },
        );
        response
    }
}

pub fn primary_button(ui: &mut Ui, label: &str, icon: Option<Icon>, palette: &Palette) -> Response {
    let font = FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, palette.on_accent);
    let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
    let size = Vec2::new(galley.size().x + icon_w + 24.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("primary-press"),
        response.is_pointer_button_down_on(),
        crate::ui::motion::PRESS_SECONDS,
    );
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - press * 0.035));
    let hover = response.hovered();
    let fill = if hover {
        mix(palette.accent, Color32::WHITE, 0.08)
    } else {
        palette.accent
    };
    ui.painter().rect_filled(draw, 8.0, palette.accent_lo);
    ui.painter().rect_filled(
        Rect::from_min_max(draw.min, egui::pos2(draw.right(), draw.center().y)),
        8.0,
        with_alpha(palette.accent_hi, 58),
    );
    ui.painter().rect_filled(draw.shrink(1.0), 7.0, fill);
    let text_pos = if icon.is_some() {
        egui::pos2(
            draw.left() + 13.0 + icon_w,
            draw.center().y - galley.size().y / 2.0,
        )
    } else {
        egui::pos2(
            draw.center().x - galley.size().x / 2.0,
            draw.center().y - galley.size().y / 2.0,
        )
    };
    if let Some(icon) = icon {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(draw.left() + 13.0 + 7.0, draw.center().y),
                Vec2::splat(14.0),
            ),
            icon,
            palette.on_accent,
            1.6,
        );
    }
    ui.painter().galley(text_pos, galley, palette.on_accent);
    if response.has_focus() {
        ui.painter().rect_stroke(
            draw.expand(3.0),
            10.0,
            Stroke::new(1.5, with_alpha(palette.accent_hi, 220)),
            StrokeKind::Inside,
        );
    }
    response
}

pub fn ghost_button(ui: &mut Ui, label: &str, icon: Option<Icon>, palette: &Palette) -> Response {
    ghost_button_active(ui, label, icon, palette, false)
}

/// A frameless text button that still answers the pointer.
///
/// The app used `egui::Button::frame(false)` (or a transparent fill) for
/// breadcrumbs, the search clear glyph, the language switch and the search
/// result rows; egui paints no background for a frameless button in any state,
/// so those labels looked like static text. This paints a hover pill and sets
/// the pointing hand instead.
pub fn text_button(ui: &mut Ui, label: &str, palette: &Palette, emphasized: bool) -> Response {
    let font = FontId::proportional(12.0);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), palette.text);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(probe.size().x + 14.0, 24.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 7.0, mix(palette.bg, palette.text, 0.07));
    }
    let color = if emphasized {
        palette.text
    } else {
        palette.muted
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A [`ghost_button`] that stands for a state: when `active` it fills with the
/// accent tint and paints the label in the accent colour, so toggles such as
/// A-B loop, stop-after-this-song and desktop lyrics no longer have to append a
/// "✓" to their label (which also made the row reflow on every click).
pub fn ghost_button_active(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    palette: &Palette,
    active: bool,
) -> Response {
    let ink = if active { palette.accent } else { palette.text };
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let icon_w = if icon.is_some() { 19.0 } else { 0.0 };
    let size = Vec2::new(galley.size().x + icon_w + 22.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("ghost-press"),
        response.is_pointer_button_down_on(),
        crate::ui::motion::PRESS_SECONDS,
    );
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - press * 0.035));
    if active {
        ui.painter().rect_filled(draw, 8.0, palette.accent_soft);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(draw, 8.0, mix(palette.bg, palette.text, 0.06));
    }
    ui.painter().rect_stroke(
        draw,
        8.0,
        Stroke::new(
            1.0,
            if active {
                with_alpha(palette.accent, 160)
            } else {
                mix(palette.bg, palette.text, 0.13)
            },
        ),
        StrokeKind::Inside,
    );
    let text_pos = if icon.is_some() {
        egui::pos2(
            draw.left() + 12.0 + icon_w,
            draw.center().y - galley.size().y / 2.0,
        )
    } else {
        egui::pos2(
            draw.center().x - galley.size().x / 2.0,
            draw.center().y - galley.size().y / 2.0,
        )
    };
    if let Some(icon) = icon {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(draw.left() + 12.0 + 6.5, draw.center().y),
                Vec2::splat(13.0),
            ),
            icon,
            if active {
                palette.accent
            } else {
                palette.muted
            },
            1.5,
        );
    }
    ui.painter().galley(text_pos, galley, ink);
    if response.has_focus() {
        ui.painter().rect_stroke(
            draw.expand(3.0),
            10.0,
            Stroke::new(1.5, with_alpha(palette.accent, 220)),
            StrokeKind::Inside,
        );
    }
    response
}

pub fn chip(ui: &mut Ui, text: &str, selected: bool, palette: &Palette) -> Response {
    let font = FontId::proportional(11.5);
    let text_color = if selected {
        palette.accent
    } else {
        palette.muted
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, text_color);
    let size = Vec2::new(galley.size().x + 26.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("chip-press"),
        response.is_pointer_button_down_on(),
        crate::ui::motion::PRESS_SECONDS,
    );
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - press * 0.03));
    let fill = if selected {
        mix(palette.bg, palette.accent, 0.14)
    } else if response.hovered() {
        mix(palette.bg, palette.text, 0.06)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(draw, 14.0, fill);
    ui.painter().rect_stroke(
        draw,
        14.0,
        Stroke::new(
            1.0,
            if selected {
                mix(palette.bg, palette.accent, 0.38)
            } else {
                mix(palette.bg, palette.text, 0.10)
            },
        ),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(draw.center() - galley.size() / 2.0, galley, text_color);
    if response.has_focus() {
        ui.painter().rect_stroke(
            draw.expand(3.0),
            16.0,
            Stroke::new(1.5, with_alpha(palette.accent, 210)),
            StrokeKind::Inside,
        );
    }
    response
}

pub fn toggle_switch(ui: &mut Ui, value: &mut bool, palette: &Palette) -> Response {
    // The settings row's title area is not clickable, so the switch needs a
    // comfortable target: allocate 44×30 and paint the 34×19 pill inside it.
    let (outer, response) = ui.allocate_exact_size(Vec2::new(44.0, 30.0), Sense::click());
    let rect = Rect::from_center_size(outer.center(), Vec2::new(34.0, 19.0));
    if response.clicked() {
        *value = !*value;
    }
    let on = ui
        .ctx()
        .animate_bool_with_time(response.id.with("switch-on"), *value, 0.16);
    let fill = mix(
        with_alpha(palette.text, 34),
        with_alpha(palette.accent, 170),
        on,
    );
    ui.painter().rect_filled(rect, 10.0, fill);
    if response.hovered() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            11.0,
            Stroke::new(1.0, with_alpha(palette.accent, 120)),
            StrokeKind::Inside,
        );
    }
    let knob_x = egui::lerp((rect.left() + 9.5)..=(rect.right() - 9.5), on);
    ui.painter().circle_filled(
        egui::pos2(knob_x, rect.center().y),
        7.5,
        mix(with_alpha(palette.text, 200), palette.on_accent, on),
    );
    response
}

pub fn play_button(ui: &mut Ui, size: f32, playing: bool, palette: &Palette) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = response.hovered();
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("play-press"),
        response.is_pointer_button_down_on(),
        crate::ui::motion::PRESS_SECONDS,
    );
    let morph = ui
        .ctx()
        .animate_bool_with_time(response.id.with("play-morph"), playing, 0.24);
    let radius = size * 0.5 * (1.0 - press * 0.08);
    let center = rect.center();
    let shadow = with_alpha(Color32::BLACK, 74 - (press * 24.0) as u8);
    ui.painter()
        .circle_filled(center + Vec2::new(0.0, 5.0), radius, shadow);
    if hovered && press < 0.5 {
        ui.painter()
            .circle_filled(center, radius + 3.0, with_alpha(palette.accent, 24));
    }
    ui.painter()
        .circle_filled(center, radius, palette.accent_lo);
    ui.painter().circle_filled(
        center - Vec2::new(0.0, radius * 0.12),
        radius * 0.94,
        if hovered {
            mix(palette.accent, Color32::WHITE, 0.06)
        } else {
            palette.accent
        },
    );
    ui.painter().circle_filled(
        center - Vec2::new(radius * 0.20, radius * 0.30),
        radius * 0.62,
        with_alpha(palette.accent_hi, if hovered { 92 } else { 72 }),
    );

    let play_scale = 0.55 + 0.45 * (1.0 - morph);
    let pause_scale = 0.55 + 0.45 * morph;
    if morph < 0.999 {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(center, Vec2::splat(size * 0.46 * play_scale)),
            Icon::Play,
            with_alpha(palette.on_accent, ((1.0 - morph) * 255.0) as u8),
            2.0,
        );
    }
    if morph > 0.001 {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(center, Vec2::splat(size * 0.46 * pause_scale)),
            Icon::Pause,
            with_alpha(palette.on_accent, (morph * 255.0) as u8),
            2.0,
        );
    }
    if response.has_focus() {
        ui.painter().circle_stroke(
            center,
            radius + 5.0,
            Stroke::new(1.5, with_alpha(palette.accent_hi, 220)),
        );
    }
    response
}

#[derive(Default)]
pub struct TransportAction {
    pub cycle_mode: bool,
    pub previous: bool,
    pub play_pause: bool,
    pub next: bool,
    pub favorite: bool,
}

fn transport_metrics(play_size: f32) -> (f32, f32, f32, f32) {
    let edge = (play_size * 0.60).round();
    let skip = (play_size * 0.76).round();
    let gap = (play_size * 0.10).max(2.0);
    let width = edge * 2.0 + skip * 2.0 + play_size + gap * 4.0;
    (edge, skip, gap, width)
}

/// Extra vertical paint room around the shared transport row. The play
/// button's hover glow and focus ring extend past its 44 px hit area; without
/// this room the parent clip flattens the top and bottom of the circle.
pub const TRANSPORT_VERTICAL_PAD: f32 = 6.0;

pub fn transport_width(play_size: f32) -> f32 {
    transport_metrics(play_size).3
}

/// Shared playback-mode / previous / play / next row used by both the full
/// player dock and the persistent player bar. One mode button keeps random,
/// list-loop, single-loop and in-order playback mutually exclusive, matching
/// the single control on Android. `favorite` is `None` on surfaces that already
/// expose the heart elsewhere.
pub fn transport_controls(
    ui: &mut Ui,
    playing: bool,
    mode: PlaybackMode,
    favorite: Option<bool>,
    palette: &Palette,
    play_size: f32,
    labels: [&str; 5],
    vertical_pad: f32,
) -> TransportAction {
    let (edge, skip, gap, width) = transport_metrics(play_size);
    let mut action = TransportAction::default();
    let row_h = play_size + vertical_pad.max(0.0) * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = gap;
    let (mode_icon, mode_color) = match mode {
        PlaybackMode::Sequential => (Icon::PlaylistPlay, palette.muted),
        PlaybackMode::LoopAll => (Icon::Repeat, palette.accent),
        PlaybackMode::RepeatOne => (Icon::RepeatOne, palette.accent),
        PlaybackMode::Shuffle => (Icon::Shuffle, palette.accent),
    };
    if icons::icon_button(
        &mut child,
        mode_icon,
        edge,
        mode_color,
        with_alpha(palette.text, 16),
        labels[0],
    )
    .clicked()
    {
        action.cycle_mode = true;
    }
    if icons::icon_button(
        &mut child,
        Icon::Prev,
        skip,
        palette.text,
        with_alpha(palette.text, 16),
        labels[1],
    )
    .clicked()
    {
        action.previous = true;
    }
    if play_button(&mut child, play_size, playing, palette)
        .on_hover_text(labels[2])
        .clicked()
    {
        action.play_pause = true;
    }
    if icons::icon_button(
        &mut child,
        Icon::Next,
        skip,
        palette.text,
        with_alpha(palette.text, 16),
        labels[3],
    )
    .clicked()
    {
        action.next = true;
    }
    if let Some(favorite) = favorite {
        if icons::icon_button_toggle(
            &mut child,
            Icon::Heart,
            edge,
            if favorite {
                FAVORITE_RED
            } else {
                palette.muted
            },
            with_alpha(palette.text, 16),
            labels[4],
            favorite,
        )
        .clicked()
        {
            action.favorite = true;
        }
    } else {
        // Keep the play button centred when the heart is shown elsewhere.
        child.add_space(edge);
    }
    action
}

/// A compact, low-cost spectrum strip. Values come from the audio source tap,
/// so a paused player leaves the last snapshot visible instead of animating.
pub fn spectrum_bars(
    ui: &mut Ui,
    values: &[f32],
    palette: &Palette,
    width: f32,
    height: f32,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width.max(20.0), height.max(18.0)), Sense::hover());
    let painter = ui.painter();
    let bottom = rect.bottom() - 3.0;
    painter.line_segment(
        [
            egui::pos2(rect.left(), bottom + 1.0),
            egui::pos2(rect.right(), bottom + 1.0),
        ],
        Stroke::new(1.0, with_alpha(palette.text, 20)),
    );
    let any_signal = values.iter().any(|value| *value > 0.03);
    if !any_signal {
        painter.line_segment(
            [
                egui::pos2(rect.left(), bottom),
                egui::pos2(rect.right(), bottom),
            ],
            Stroke::new(1.0, with_alpha(palette.accent, 42)),
        );
        return response;
    }
    let count = values.len().max(1);
    let gap = 3.0;
    let bar_w =
        ((rect.width() - gap * (count.saturating_sub(1)) as f32) / count as f32).clamp(1.0, 15.0);
    let usable = bottom - rect.top();
    for (index, value) in values.iter().enumerate() {
        // A gentle perceptual boost keeps quiet passages visible without
        // turning the meter into fake full-height bars.
        let level = (value.clamp(0.0, 1.0) * 1.08).powf(0.55).min(1.0);
        let h = (4.0 + usable * level).min(usable);
        let x = rect.left() + index as f32 * (bar_w + gap);
        let bar = Rect::from_min_size(egui::pos2(x, bottom - h), Vec2::new(bar_w, h));
        let colour = mix(palette.accent, Color32::WHITE, level * 0.28);
        painter.rect_filled(bar.expand(0.8), bar_w * 0.5, with_alpha(colour, 38));
        painter.rect_filled(bar, bar_w * 0.5, with_alpha(colour, 200));
    }
    response
}

pub fn cover_widget(ui: &mut Ui, size: f32, seed: &str, palette: &Palette) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw_cover(ui.painter(), rect, seed, palette);
    response
}

pub fn draw_cover(painter: &egui::Painter, rect: Rect, seed: &str, palette: &Palette) {
    let cp = cover_palette(seed, palette.accent, palette.dark);
    let radius = (rect.width() * 0.075).clamp(4.0, 18.0);
    painter.rect_filled(rect, radius, cp.deep);
    let clip = painter.with_clip_rect(rect.shrink(0.5));
    let w = rect.width();
    let h = rect.height();
    let center = egui::pos2(rect.left() + w * 0.68, rect.top() + h * 0.30);
    clip.circle_filled(center, w * 0.38, with_alpha(cp.tint, 210));
    clip.circle_filled(
        egui::pos2(rect.left() + w * 0.77, rect.top() + h * 0.24),
        w * 0.16,
        with_alpha(cp.glow, 150),
    );
    clip.circle_stroke(
        egui::pos2(rect.left() + w * 0.24, rect.top() + h * 0.74),
        w * 0.27,
        Stroke::new(w * 0.012, with_alpha(cp.ink, 60)),
    );
    clip.line_segment(
        [
            egui::pos2(rect.left() + w * 0.12, rect.top() + h * 0.64),
            egui::pos2(rect.left() + w * 0.88, rect.top() + h * 0.64),
        ],
        Stroke::new(w * 0.008, with_alpha(cp.ink, 50)),
    );
    for i in 0..4 {
        for j in 0..3 {
            let x = rect.left() + w * (0.66 + i as f32 * 0.055);
            let y = rect.top() + h * (0.72 + j as f32 * 0.055);
            clip.circle_filled(
                egui::pos2(x, y),
                (w * 0.007).max(1.0),
                with_alpha(cp.ink, 90),
            );
        }
    }
    clip.text(
        egui::pos2(rect.left() + w * 0.10, rect.bottom() - h * 0.13),
        Align2::LEFT_BOTTOM,
        initials(seed),
        crate::theme::display_font((w * 0.17).clamp(9.0, 40.0)),
        with_alpha(cp.ink, 225),
    );
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, with_alpha(Color32::WHITE, 18)),
        StrokeKind::Inside,
    );
}

pub fn cover_from_texture(
    ui: &mut Ui,
    size: f32,
    texture: &egui::TextureHandle,
    palette: &Palette,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.put(
        rect,
        egui::Image::new(texture)
            .fit_to_exact_size(rect.size())
            .corner_radius(8.0),
    );
    ui.painter().rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, with_alpha(Color32::WHITE, 20)),
        StrokeKind::Inside,
    );
    let _ = palette;
    response
}

pub struct SeekResponse {
    pub response: Response,
    pub changed: Option<f64>,
}

pub fn seek_bar(ui: &mut Ui, fraction: f64, palette: &Palette, height: f32) -> SeekResponse {
    seek_bar_impl(ui, fraction, None, palette, height)
}

/// Seek bar with a live time bubble while dragging. The caller passes the
/// current position and duration in seconds; the bubble shows both the target
/// time and the remaining time without needing a second overlay layer.
pub fn seek_bar_timed(
    ui: &mut Ui,
    fraction: f64,
    position: f64,
    duration: f64,
    palette: &Palette,
    height: f32,
) -> SeekResponse {
    seek_bar_impl(ui, fraction, Some((position, duration)), palette, height)
}

fn seek_bar_impl(
    ui: &mut Ui,
    fraction: f64,
    times: Option<(f64, f64)>,
    palette: &Palette,
    height: f32,
) -> SeekResponse {
    let width = ui.available_width().max(10.0);
    let bar_height = height.max(if times.is_some() { 30.0 } else { 12.0 });
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, bar_height), Sense::click_and_drag());
    let hovered = response.hovered();
    let dragged = response.dragged();
    let pointer_fraction = response
        .interact_pointer_pos()
        .map(|pos| ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0));
    let shown_fraction = if dragged {
        pointer_fraction.unwrap_or(fraction.clamp(0.0, 1.0) as f32) as f64
    } else {
        fraction.clamp(0.0, 1.0)
    };
    let hard = palette.pack == ThemePack::Zzz;
    let soft = palette.pack == ThemePack::Soft;
    let neon = palette.pack == ThemePack::Neon;
    let genshin = palette.pack == ThemePack::Genshin;
    let rail_h = if dragged {
        if hard {
            10.0
        } else {
            6.0
        }
    } else if hovered {
        if hard {
            9.0
        } else {
            5.0
        }
    } else if hard {
        8.0
    } else if soft {
        2.0
    } else {
        3.0
    };
    let rail_y = if times.is_some() {
        // Keep enough room below the rail for the thumb's hover glow; the old
        // bottom - 7 placement clipped its lower arc against the row edge.
        rect.bottom() - 12.0
    } else {
        rect.center().y
    };
    let rail = Rect::from_min_size(
        egui::pos2(rect.left(), rail_y - rail_h / 2.0),
        Vec2::new(rect.width(), rail_h),
    );
    let rail_radius = if hard { 0.0 } else { rail_h / 2.0 };
    let rail_alpha = if dragged {
        54
    } else if hovered {
        42
    } else {
        32
    };
    ui.painter()
        .rect_filled(rail, rail_radius, with_alpha(palette.text, rail_alpha));
    let filled = Rect::from_min_size(
        rail.min,
        Vec2::new(rail.width() * shown_fraction as f32, rail.height()),
    );
    if neon && filled.width() > 0.5 {
        ui.painter().rect_filled(
            filled.expand(2.0),
            rail_radius,
            with_alpha(palette.accent, 34),
        );
    }
    if genshin && filled.width() > 0.5 {
        // Wind-teal → gold gradient; 18 slices are enough for a 3 px rail.
        let slices = 18;
        for index in 0..slices {
            let t0 = index as f32 / slices as f32;
            let t1 = (index + 1) as f32 / slices as f32;
            let color = if t0 < 0.55 {
                crate::theme::mix(palette.accent_lo, palette.accent, t0 / 0.55)
            } else {
                crate::theme::mix(palette.accent, palette.accent_hi, (t0 - 0.55) / 0.45)
            };
            let slice = Rect::from_min_max(
                egui::pos2(filled.left() + filled.width() * t0, filled.top()),
                egui::pos2(filled.left() + filled.width() * t1 + 0.5, filled.bottom()),
            );
            ui.painter().rect_filled(slice, 0.0, color);
        }
    } else {
        ui.painter()
            .rect_filled(filled, rail_radius, palette.accent);
    }
    if hard && filled.width() > 0.5 {
        let clip = ui.painter().with_clip_rect(filled);
        let step = 10.0;
        let mut x = filled.left() - filled.height();
        while x < filled.right() + filled.height() {
            clip.line_segment(
                [
                    egui::pos2(x, filled.bottom()),
                    egui::pos2(x + filled.height(), filled.top()),
                ],
                Stroke::new(filled.height() * 0.38, palette.on_accent),
            );
            x += step;
        }
    }
    if hovered || dragged {
        for tick in [0.27_f32, 0.545, 0.79] {
            let x = rect.left() + rect.width() * tick;
            ui.painter().line_segment(
                [
                    egui::pos2(x, rail.center().y - 4.5),
                    egui::pos2(x, rail.center().y + 4.5),
                ],
                Stroke::new(1.0, with_alpha(palette.text, 56)),
            );
        }
    }
    let thumb = egui::pos2(
        rect.left() + rect.width() * shown_fraction as f32,
        rail.center().y,
    );
    let thumb_radius: f32 = if dragged {
        7.0
    } else if hovered {
        6.5
    } else {
        5.5
    };
    if hovered || dragged {
        let halo: f32 = (thumb_radius + if dragged { 7.0 } else { 5.0 })
            .min((rect.bottom() - thumb.y).max(thumb_radius));
        ui.painter().circle_filled(
            thumb,
            halo,
            with_alpha(palette.accent, if dragged { 46 } else { 34 }),
        );
    }
    if hard {
        let square = Rect::from_center_size(thumb, Vec2::splat(thumb_radius * 1.5));
        ui.painter().rect_filled(square, 0.0, palette.accent);
        ui.painter().rect_stroke(
            square,
            0.0,
            Stroke::new(1.0, palette.on_accent),
            StrokeKind::Inside,
        );
    } else {
        if neon {
            ui.painter()
                .circle_filled(thumb, thumb_radius * 2.2, with_alpha(palette.accent, 30));
        }
        ui.painter()
            .circle_filled(thumb, thumb_radius, palette.accent);
        ui.painter()
            .circle_filled(thumb, (thumb_radius * 0.38).max(1.5), palette.on_accent);
    }

    if let Some((position, duration)) = times {
        if dragged {
            let preview = duration * shown_fraction;
            let left = format_clock(duration - preview);
            let label = format!("{}  -{}", format_clock(preview), left);
            let galley = ui
                .painter()
                .layout_no_wrap(label, FontId::monospace(10.0), palette.text);
            let bubble_w = galley.size().x + 18.0;
            let bubble = Rect::from_min_size(
                egui::pos2(
                    (thumb.x - bubble_w / 2.0)
                        .clamp(rect.left(), (rect.right() - bubble_w).max(rect.left())),
                    (rail.top() - 30.0).max(rect.top()),
                ),
                Vec2::new(bubble_w, 23.0),
            );
            ui.painter()
                .rect_filled(bubble, 9.0, Color32::from_rgb(0x17, 0x13, 0x11));
            ui.painter().rect_stroke(
                bubble,
                9.0,
                Stroke::new(1.0, with_alpha(palette.text, 28)),
                StrokeKind::Inside,
            );
            ui.painter()
                .galley(bubble.center() - galley.size() / 2.0, galley, palette.text);
        } else {
            let _ = (position, duration);
        }
    }

    let mut changed = None;
    if response.clicked() || response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            let value = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
            changed = Some(value);
        }
    }
    SeekResponse { response, changed }
}

fn format_clock(seconds: f64) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn volume_slider(ui: &mut Ui, value: f32, palette: &Palette) -> Option<f32> {
    let width = ui.available_width().clamp(60.0, 130.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click_and_drag());
    let rail_left = rect.left() + 22.0;
    let rail_w = (rect.width() - 28.0).max(8.0);
    let drag = response.dragged();
    let hover = response.hovered();
    let rail_h = if drag {
        5.0
    } else if hover {
        4.0
    } else {
        3.0
    };
    let rail = Rect::from_min_size(
        egui::pos2(rail_left, rect.center().y - rail_h / 2.0),
        Vec2::new(rail_w, rail_h),
    );
    ui.painter()
        .rect_filled(rail, rail_h / 2.0, with_alpha(palette.text, 34));
    let filled = Rect::from_min_size(
        rail.min,
        Vec2::new(rail.width() * value.clamp(0.0, 1.0), rail.height()),
    );
    ui.painter().rect_filled(
        filled,
        rail_h / 2.0,
        if drag {
            palette.accent
        } else {
            with_alpha(palette.text, 140)
        },
    );
    let thumb_x = rail.left() + rail.width() * value.clamp(0.0, 1.0);
    if hover || drag {
        ui.painter().circle_filled(
            egui::pos2(thumb_x, rail.center().y),
            if drag { 5.0 } else { 4.5 },
            palette.text,
        );
    }
    let icon = if value <= 0.001 {
        Icon::VolumeMute
    } else {
        Icon::Volume
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(rect.left() + 8.0, rect.center().y),
            Vec2::splat(15.0),
        ),
        icon,
        if hover || drag {
            palette.text
        } else {
            palette.muted
        },
        1.4,
    );
    if drag || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            return Some(((pos.x - rail.left()) / rail.width()).clamp(0.0, 1.0));
        }
    }
    None
}

pub fn vertical_fader(ui: &mut Ui, value: &mut f32, palette: &Palette, height: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(26.0, height), Sense::click_and_drag());
    let track = Rect::from_min_size(
        egui::pos2(rect.center().x - 1.5, rect.top() + 8.0),
        Vec2::new(3.0, rect.height() - 16.0),
    );
    ui.painter()
        .rect_filled(track, 2.0, with_alpha(palette.text, 26));
    // The target's fallback band range is -1500..+1500 millibels = ±15 dB.
    let frac = ((*value + 15.0) / 30.0).clamp(0.0, 1.0);
    let y = track.bottom() - track.height() * frac;
    let zero = track.bottom() - track.height() * 0.5;
    ui.painter().line_segment(
        [
            egui::pos2(track.center().x, y),
            egui::pos2(track.center().x, zero),
        ],
        Stroke::new(3.0, with_alpha(palette.accent, 150)),
    );
    ui.painter().line_segment(
        [
            egui::pos2(track.left() - 2.0, zero),
            egui::pos2(track.right() + 2.0, zero),
        ],
        Stroke::new(1.0, palette.border_strong),
    );
    let thumb = egui::pos2(track.center().x, y);
    ui.painter().circle_filled(
        thumb,
        if response.hovered() || response.dragged() {
            6.0
        } else {
            5.0
        },
        palette.accent,
    );
    let mut changed = false;
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let frac = ((track.bottom() - pos.y) / track.height()).clamp(0.0, 1.0);
            let new_value = (frac as f32 * 30.0 - 15.0).clamp(-15.0, 15.0);
            if (new_value - *value).abs() > 0.01 {
                *value = new_value;
                changed = true;
            }
        }
    }
    changed
}

pub fn eq_curve(
    ui: &mut Ui,
    gains: &[f32],
    enabled: bool,
    palette: &Palette,
    height: f32,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let bg = Rect::from_min_size(rect.min, rect.size());
    ui.painter().rect_filled(bg, 12.0, palette.surface_hi);
    let clip = ui.painter().with_clip_rect(bg);
    for i in 0..=4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        clip.line_segment(
            [
                egui::pos2(rect.left() + 16.0, y),
                egui::pos2(rect.right() - 16.0, y),
            ],
            Stroke::new(1.0, with_alpha(palette.text, 14)),
        );
    }
    let zero_y = rect.center().y;
    clip.line_segment(
        [
            egui::pos2(rect.left() + 16.0, zero_y),
            egui::pos2(rect.right() - 16.0, zero_y),
        ],
        Stroke::new(1.0, with_alpha(palette.text, 34)),
    );
    let inner = rect.shrink2(Vec2::new(20.0, 16.0));
    if gains.len() >= 2 {
        let mut points = Vec::new();
        for (index, gain) in gains.iter().enumerate() {
            let x = inner.left() + inner.width() * index as f32 / (gains.len() - 1) as f32;
            let y = inner.center().y - (gain / 15.0) * inner.height() * 0.48;
            points.push(egui::pos2(x, y));
        }
        let color = if enabled {
            palette.accent
        } else {
            palette.faint
        };
        clip.add(Shape::line(points.clone(), Stroke::new(2.0, color)));
        for (index, point) in points.iter().enumerate() {
            clip.circle_filled(*point, if index % 2 == 0 { 3.0 } else { 2.0 }, color);
        }
    }
    response
}

pub fn top_progress(ui: &mut Ui, value: f32, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 3.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 2.0, with_alpha(palette.text, 18));
    let fill = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width() * value.clamp(0.0, 1.0), rect.height()),
    );
    ui.painter().rect_filled(fill, 2.0, palette.accent);
}

pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, body: &str, palette: &Palette) {
    ui.add_space(26.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 100.0), Sense::hover());
    let center = egui::pos2(rect.center().x, rect.top() + 28.0);
    ui.painter()
        .circle_filled(center, 26.0, with_alpha(palette.accent, 18));
    icons::paint(
        ui.painter(),
        Rect::from_center_size(center, Vec2::splat(24.0)),
        icon,
        palette.accent,
        1.5,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.top() + 72.0),
        Align2::CENTER_CENTER,
        title,
        crate::theme::display_font(16.0),
        palette.text,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.top() + 92.0),
        Align2::CENTER_CENTER,
        body,
        FontId::proportional(12.0),
        palette.muted,
    );
    ui.add_space(24.0);
}

pub fn album_label(ui: &mut Ui, song: &Song, palette: &Palette) {
    let _ = ui;
    let _ = song;
    let _ = palette;
}

pub fn muted_text(text: &str, size: f32, palette: &Palette) -> RichText {
    RichText::new(text).size(size).color(palette.muted)
}

pub fn pill_text(text: &str, palette: &Palette, fill: Color32, color: Color32) -> RichText {
    let _ = (palette, fill);
    RichText::new(text).size(10.5).color(color).strong()
}

pub fn divider(ui: &mut Ui, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, palette.border),
    );
}

pub fn set_tooltip(response: Response, text: &str) -> Response {
    if text.is_empty() {
        response
    } else {
        response.on_hover_text(text)
    }
}

pub fn gradient_background(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    vertical_gradient(painter, rect, top, bottom);
}

pub fn vertical_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}
