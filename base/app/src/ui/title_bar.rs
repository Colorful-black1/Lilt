//! Theme-aware replacement for the native Windows caption bar.
//!
//! The main window is borderless so the caption bar can belong to the same
//! visual system as the rest of the app. The bar keeps the familiar window
//! controls (minimise / maximise / close), but paints them from the active
//! theme pack instead of using the system-drawn caption.

use crate::app::LiltApp;
use crate::icons::{self, Icon};
use crate::model::ThemePack;
use crate::theme::{cover_palette, display_font, mix, serif_font, with_alpha, Palette};
use crate::ui::player_theme::PlayerTheme;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub const HEIGHT: f32 = 34.0;
const CONTROL_W: f32 = 46.0;
const EDGE_RESIZE: f32 = 6.0;

#[derive(Clone, Copy)]
struct TitleStyle {
    pack: ThemePack,
    dark: bool,
    bg: Color32,
    ink: Color32,
    muted: Color32,
    accent: Color32,
    accent_hi: Color32,
    accent_lo: Color32,
    on_accent: Color32,
    border: Color32,
    danger: Color32,
}

impl TitleStyle {
    fn for_page(app: &LiltApp, palette: &Palette) -> Self {
        // When the full player is open its backdrop starts immediately below
        // this bar. Match the top colour of that backdrop so there is no light
        // system strip above the immersive player.
        if app.now_playing {
            let seed = app
                .current_song()
                .map(|song| song.album.clone())
                .unwrap_or_else(|| "Lilt".to_owned());
            let cover = cover_palette(&seed, palette.accent, true);
            let mut theme = PlayerTheme::for_palette(palette, &cover);
            if theme.pack == ThemePack::Classic {
                theme.bg_top = mix(cover.base, Color32::BLACK, 0.58);
                theme.bg_bottom = mix(cover.deep, Color32::BLACK, 0.82);
            }
            let border = with_alpha(theme.ink, if theme.dark { 24 } else { 20 });
            return Self {
                pack: palette.pack,
                dark: theme.dark,
                bg: theme.bg_top,
                ink: theme.ink,
                muted: theme.muted,
                accent: theme.accent,
                accent_hi: theme.accent_hi,
                accent_lo: theme.accent_lo,
                on_accent: theme.on_accent,
                border,
                danger: palette.danger,
            };
        }

        let border = mix(palette.sidebar, palette.text, 0.10);
        Self {
            pack: palette.pack,
            dark: palette.dark,
            bg: palette.sidebar,
            ink: palette.text,
            muted: palette.muted,
            accent: palette.accent,
            accent_hi: palette.accent_hi,
            accent_lo: palette.accent_lo,
            on_accent: palette.on_accent,
            border,
            danger: palette.danger,
        }
    }
}

enum Control {
    Minimize,
    Maximize,
    Close,
}

/// Client area below the custom caption bar. Full-window overlays use this
/// so the window controls stay reachable.
pub fn content_rect(ctx: &egui::Context) -> Rect {
    let screen = ctx.content_rect();
    Rect::from_min_max(Pos2::new(screen.left(), screen.top() + HEIGHT), screen.max)
}

pub fn render(app: &LiltApp, ui: &mut Ui, palette: &Palette) {
    let ctx = ui.ctx().clone();
    let style = TitleStyle::for_page(app, palette);
    let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
    // A Custom wallpaper is already painted across the whole window, including
    // this bar, so the caption only washes over it. The immersive player keeps
    // an opaque caption that matches its own backdrop.
    let over_wallpaper =
        style.pack == ThemePack::Custom && app.custom_theme.is_some() && !app.now_playing;
    let surface = if over_wallpaper {
        with_alpha(style.bg, crate::ui::skin::chrome_wash(style.dark))
    } else {
        style.bg
    };

    let mut minimize = false;
    let mut toggle_maximize = false;
    let mut close = false;

    egui::Panel::top("custom_title_bar")
        .exact_size(HEIGHT)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(surface))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            paint_surface(ui, rect, &style, app, over_wallpaper);

            // Leave the three caption buttons out of the drag surface so
            // pressing them never starts a window drag.
            let controls_left = rect.right() - CONTROL_W * 3.0;
            let drag_rect = Rect::from_min_max(rect.min, Pos2::new(controls_left, rect.bottom()));
            let drag = ui.interact(
                drag_rect,
                ui.scope_id().with("custom_title_bar_drag"),
                Sense::click_and_drag(),
            );
            if drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                toggle_maximize = true;
            }

            draw_brand(ui, rect, &style, app);

            for (index, control) in [Control::Minimize, Control::Maximize, Control::Close]
                .into_iter()
                .enumerate()
            {
                let control_rect = Rect::from_min_max(
                    Pos2::new(controls_left + index as f32 * CONTROL_W, rect.top()),
                    Pos2::new(
                        controls_left + (index + 1) as f32 * CONTROL_W,
                        rect.bottom(),
                    ),
                );
                let response = ui.interact(
                    control_rect,
                    ui.scope_id().with(("custom_title_bar_control", index)),
                    Sense::click(),
                );
                let hovered = response.hovered();
                let pressed = response.is_pointer_button_down_on();
                let is_close = matches!(control, Control::Close);
                let fill = if is_close && hovered {
                    style.danger
                } else if pressed {
                    with_alpha(style.ink, if style.dark { 24 } else { 16 })
                } else if hovered {
                    with_alpha(style.ink, if style.dark { 14 } else { 9 })
                } else {
                    Color32::TRANSPARENT
                };
                if fill.a() > 0 {
                    let radius = match style.pack {
                        ThemePack::Zzz => 0.0,
                        ThemePack::Genshin => 8.0,
                        ThemePack::Neon => 10.0,
                        _ => 7.0,
                    };
                    ui.painter().rect_filled(
                        control_rect.shrink2(Vec2::new(2.0, 3.0)),
                        radius,
                        fill,
                    );
                }
                let icon_color = if is_close && hovered {
                    Color32::WHITE
                } else if hovered {
                    style.ink
                } else {
                    style.muted
                };
                paint_control(ui.painter(), control_rect, &control, icon_color, maximized);
                if response.clicked() {
                    match control {
                        Control::Minimize => minimize = true,
                        Control::Maximize => toggle_maximize = true,
                        Control::Close => close = true,
                    }
                }
            }
        });

    if minimize {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
    if toggle_maximize {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        ctx.request_repaint();
    }
    if close {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn paint_surface(ui: &Ui, rect: Rect, style: &TitleStyle, app: &LiltApp, over_wallpaper: bool) {
    let painter = ui.painter().with_clip_rect(rect);

    // The panel frame already washed the wallpaper for the Custom pack; other
    // packs paint their solid caption colour here.
    if !over_wallpaper {
        painter.rect_filled(rect, 0.0, style.bg);
    } else {
        // A photograph can be bright exactly where the window buttons sit, so
        // the control cluster gets its own soft scrim. The rest of the caption
        // stays clear so the wallpaper still reads as one picture.
        let controls_left = rect.right() - CONTROL_W * 3.0 - 14.0;
        crate::ui::player_theme::horizontal_gradient(
            &painter,
            Rect::from_min_max(Pos2::new(controls_left, rect.top()), rect.right_bottom()),
            Color32::TRANSPARENT,
            with_alpha(style.bg, 214),
        );
    }

    match style.pack {
        ThemePack::Classic => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, style.border),
            );
        }
        ThemePack::Genshin => {
            // A warm parchment strip with a fine gold hairline.
            painter.line_segment(
                [
                    Pos2::new(rect.left() + 12.0, rect.bottom() - 0.5),
                    Pos2::new(rect.right() - 12.0, rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, with_alpha(style.accent_hi, 150)),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + 12.0, rect.top() + 6.0),
                    Pos2::new(rect.left() + 12.0, rect.top() + 15.0),
                ],
                Stroke::new(1.0, with_alpha(style.accent_hi, 105)),
            );
        }
        ThemePack::Zzz => {
            if app.now_playing {
                // The player backdrop starts with its own hazard strip right
                // below this bar; a second one here would read as a thick band.
                painter.line_segment(
                    [
                        Pos2::new(rect.left(), rect.bottom() - 0.5),
                        Pos2::new(rect.right(), rect.bottom() - 0.5),
                    ],
                    Stroke::new(1.0, style.border),
                );
            } else {
                hazard_strip(
                    &painter,
                    Rect::from_min_max(
                        Pos2::new(rect.left(), rect.bottom() - 4.0),
                        rect.right_bottom(),
                    ),
                    style.accent,
                    style.on_accent,
                );
            }
        }
        ThemePack::Neon => {
            // A thin cyan → violet → pink light line, plus a soft bloom
            // behind the wordmark on the left.
            painter.circle_filled(
                Pos2::new(rect.left() + 74.0, rect.center().y),
                30.0,
                with_alpha(style.accent, 10),
            );
            let line = Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - 2.0),
                rect.right_bottom(),
            );
            let steps = 64;
            for index in 0..steps {
                let t0 = index as f32 / steps as f32;
                let t1 = (index + 1) as f32 / steps as f32;
                let color = if t0 < 0.55 {
                    mix(style.accent_lo, style.accent, t0 / 0.55)
                } else {
                    mix(style.accent, style.accent_hi, (t0 - 0.55) / 0.45)
                };
                let slice = Rect::from_min_max(
                    Pos2::new(line.left() + line.width() * t0, line.top()),
                    Pos2::new(line.left() + line.width() * t1 + 0.5, line.bottom()),
                );
                painter.rect_filled(slice, 0.0, color);
            }
        }
        ThemePack::Soft => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, style.border),
            );
        }
        ThemePack::Custom => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, style.border),
            );
        }
    }
}

fn draw_brand(ui: &Ui, rect: Rect, style: &TitleStyle, app: &LiltApp) {
    let painter = ui.painter();
    let logo_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 25.0, rect.center().y),
        Vec2::splat(20.0),
    );
    let logo_radius = if style.pack == ThemePack::Zzz {
        0.0
    } else {
        6.0
    };
    painter.rect_filled(logo_rect, logo_radius, style.accent_lo);
    painter.rect_filled(
        Rect::from_min_max(
            logo_rect.min,
            Pos2::new(logo_rect.right(), logo_rect.center().y),
        ),
        logo_radius,
        with_alpha(style.accent_hi, 68),
    );
    painter.rect_filled(
        logo_rect.shrink(1.0),
        (logo_radius - 1.0).max(0.0),
        style.accent,
    );
    icons::paint(
        painter,
        logo_rect.shrink(5.0),
        Icon::Music,
        style.on_accent,
        1.4,
    );

    let title_font = if style.pack == ThemePack::Genshin {
        serif_font(13.5)
    } else {
        display_font(13.0)
    };
    let text_x = logo_rect.right() + 9.0;
    painter.text(
        Pos2::new(text_x, rect.center().y - 6.0),
        Align2::LEFT_CENTER,
        "Lilt",
        title_font,
        style.ink,
    );
    painter.text(
        Pos2::new(text_x + 1.0, rect.center().y + 7.0),
        Align2::LEFT_CENTER,
        app.t("LOCAL MUSIC", "本地音乐"),
        FontId::proportional(8.0),
        with_alpha(style.muted, 190),
    );
}

fn paint_control(
    painter: &egui::Painter,
    rect: Rect,
    control: &Control,
    color: Color32,
    maximized: bool,
) {
    let center = rect.center();
    let stroke = Stroke::new(1.25, color);
    match control {
        Control::Minimize => {
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.5, center.y),
                    Pos2::new(center.x + 4.5, center.y),
                ],
                stroke,
            );
        }
        Control::Maximize if maximized => {
            let back = Rect::from_center_size(center + Vec2::new(1.0, -1.0), Vec2::splat(7.0));
            let front = Rect::from_center_size(center + Vec2::new(-1.0, 1.0), Vec2::splat(7.0));
            painter.rect_stroke(back, 0.5, stroke, StrokeKind::Inside);
            painter.rect_stroke(front, 0.5, stroke, StrokeKind::Inside);
        }
        Control::Maximize => {
            let square = Rect::from_center_size(center, Vec2::splat(8.0));
            painter.rect_stroke(square, 0.5, stroke, StrokeKind::Inside);
        }
        Control::Close => {
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.0, center.y - 4.0),
                    Pos2::new(center.x + 4.0, center.y + 4.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + 4.0, center.y - 4.0),
                    Pos2::new(center.x - 4.0, center.y + 4.0),
                ],
                stroke,
            );
        }
    }
}

fn hazard_strip(painter: &egui::Painter, rect: Rect, accent: Color32, ink: Color32) {
    painter.rect_filled(rect, 0.0, accent);
    let clip = painter.with_clip_rect(rect);
    let mut x = rect.left() - rect.height();
    while x < rect.right() + rect.height() {
        let points = vec![
            Pos2::new(x, rect.bottom()),
            Pos2::new(x + rect.height() * 0.72, rect.top()),
            Pos2::new(x + rect.height() * 1.42, rect.top()),
            Pos2::new(x + rect.height() * 0.70, rect.bottom()),
        ];
        clip.add(egui::Shape::convex_polygon(points, ink, Stroke::NONE));
        x += rect.height() * 1.72;
    }
}

/// Invisible resize grips for the borderless window. The normal egui panels
/// use their own drag handles for split views, so this only reacts in the
/// outer few pixels of the viewport.
pub fn handle_resize_edges(ctx: &egui::Context) {
    if ctx.input(|input| input.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.input(|input| input.pointer.hover_pos()) else {
        return;
    };
    let rect = ctx.content_rect();
    let left = pos.x <= rect.left() + EDGE_RESIZE;
    let right = pos.x >= rect.right() - EDGE_RESIZE;
    let top = pos.y <= rect.top() + EDGE_RESIZE;
    let bottom = pos.y >= rect.bottom() - EDGE_RESIZE;
    if !(left || right || top || bottom) {
        return;
    }

    use egui::viewport::ResizeDirection;
    let direction = match (left, right, top, bottom) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, _, _, _) => ResizeDirection::West,
        (_, true, _, _) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        (_, _, _, true) => ResizeDirection::South,
        _ => return,
    };
    ctx.set_cursor_icon(match direction {
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        ResizeDirection::West | ResizeDirection::East => CursorIcon::ResizeHorizontal,
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
    });
    if ctx.input(|input| input.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
    }
}
