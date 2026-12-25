//! PC R1 Listening Room ("聆听室") — approved final design
//! (`DESIGN-SYSTEM.md` §4.4 item 1 and `pc-r1.js::listeningRoomR1`).
//!
//! - Right side is driven solely by `app.room_view`; lyrics are ALWAYS the
//!   default view and there is NO `歌词` tab button.
//! - Top-right has only `队列` and `详情` toggle buttons plus `✕` (only when a
//!   sub view is open). Clicking the active button or `✕` or blank background
//!   outside the right area / control bands returns to `RoomView::Lyrics`
//!   WITHOUT leaving the Listening Room. Popovers (`tools_pop`,
//!   `lyrics_offset_pop`) intercept Esc and outside clicks first.
//! - Leaving via top-left `⌄` or `Esc` calls `close_listening_room()`, which
//!   resets `room_view = Lyrics` so every entry starts on default lyrics.
//! - Right sheet has no background card, 0 border, 0 radius and 0 divider
//!   lines. Lyrics are horizontally centered with a text-hugging shallow pill
//!   on the active line and `.42 / .58 / .68 / 1` distance opacity tiers.

use crate::app::{LiltApp, LyricsStatus, Modal};
use crate::icons::{self, Icon};
use crate::library;
use crate::model::{
    format_duration, Page, PlaybackMode, RoomView, Song, ThemePack,
};
use crate::spectrum::BANDS;
use crate::theme::{display_font, mix, with_alpha, CoverPalette, Palette};
use crate::ui::motion;
use crate::ui::player_theme::{player_spectrum, PlayerTheme};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Response, RichText, ScrollArea, Sense,
    Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use std::sync::Arc;

/// Pure toggle rule for top-right `队列` / `详情` buttons: clicking the active
/// view returns to `Lyrics` (stays in room); never maps to an exit.
pub fn next_room_view_on_button(current: RoomView, clicked: RoomView) -> RoomView {
    if clicked == RoomView::Lyrics || current == clicked {
        RoomView::Lyrics
    } else {
        clicked
    }
}

/// Pure background click-to-close rule: returns `true` only when the press
/// landed outside the right pane and outside the protected control bands and
/// no popover is open.
pub fn room_click_outside_closes(
    pos: Pos2,
    right_rect: Option<Rect>,
    top_ctrls_rect: Option<Rect>,
    bottom_controls_rect: Option<Rect>,
    pop_open: bool,
) -> bool {
    if pop_open {
        return false;
    }
    for protected in [right_rect, top_ctrls_rect, bottom_controls_rect]
        .into_iter()
        .flatten()
    {
        if protected.contains(pos) {
            return false;
        }
    }
    true
}

/// Approved distance opacity tiers `.42 / .58 / .68 / 1` (plus legible plain
/// text opacity when lyrics are untimed).
pub fn room_lyric_opacity_tier(index: usize, active: Option<usize>) -> f32 {
    match active {
        None => 0.96,
        Some(a) if index == a => 1.0,
        Some(a) if index.abs_diff(a) == 1 => 0.68,
        Some(a) if index < a => 0.58,
        Some(_) => 0.42,
    }
}

/// Active & line font size formula matching prototype `--lyric-size`:
/// `lyrics_font_size + (compact ? 4 : 6)` (clamped 14–32 px for legibility).
/// Every line uses this size; active uses the heavier `display` face + pill,
/// neighbours use `proportional` at their tier alpha (same sizing model as the
/// approved HTML `lyricsLinesHtml`, where `--lyric-size` applies to all lines).
pub fn room_lyric_font_size(settings_size: f32, compact: bool) -> f32 {
    (settings_size.clamp(10.0, 24.0) + if compact { 4.0 } else { 6.0 }).clamp(14.0, 32.0)
}

/// Text-hugging pill rect around the active main lyric galley (`h_pad` 14 px,
/// `v_pad` 3 px like CSS `padding: 3px 14px`), never stretched to row width.
pub fn room_active_pill_rect(
    center_x: f32,
    main_top_y: f32,
    galley_size: Vec2,
    row_width: f32,
) -> Rect {
    let max_w = (row_width - 20.0).max(8.0);
    let w = (galley_size.x + 28.0).min(max_w);
    let h = galley_size.y + 6.0;
    Rect::from_center_size(
        egui::pos2(center_x, main_top_y + galley_size.y * 0.5),
        Vec2::new(w, h),
    )
}

fn child_ui<R>(
    ui: &mut Ui,
    rect: Rect,
    layout: Layout,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child)
}

fn paint_radial_glow(
    painter: &egui::Painter,
    center: Pos2,
    radius: Vec2,
    color: Color32,
) {
    let n = 40usize;
    let mut mesh = egui::Mesh::default();
    mesh.reserve_vertices(n + 1);
    mesh.reserve_triangles(n);
    mesh.colored_vertex(center, color);
    let edge = with_alpha(color, 0);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(
            egui::pos2(center.x + a.cos() * radius.x, center.y + a.sin() * radius.y),
            edge,
        );
    }
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, (i + 1) as u32, (next + 1) as u32);
    }
    painter.add(Shape::mesh(mesh));
}

#[allow(clippy::too_many_arguments)]
fn room_tool_btn(
    ui: &mut Ui,
    pal: &Palette,
    ink: Color32,
    icon: Icon,
    label: &str,
    active: bool,
    room_dark: bool,
) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(12.0),
        if active { pal.accent } else { ink },
    );
    let w = galley.size().x + 44.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let hover = response.hovered();
    let bg = if active || hover {
        pal.accent_soft
    } else if room_dark {
        Color32::from_white_alpha(18)
    } else {
        Color32::from_black_alpha(12)
    };
    ui.painter().rect_filled(rect, 11.0, bg);
    ui.painter().rect_stroke(
        rect,
        11.0,
        Stroke::new(
            1.0,
            if active || hover {
                with_alpha(pal.accent, 100)
            } else if room_dark {
                Color32::from_white_alpha(25)
            } else {
                Color32::from_black_alpha(22)
            },
        ),
        StrokeKind::Inside,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(rect.left() + 19.0, rect.center().y),
            Vec2::splat(15.0),
        ),
        icon,
        if active { pal.accent } else { ink },
        1.4,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 32.0, rect.center().y - galley.size().y * 0.5),
        galley,
        if active { pal.accent } else { ink },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn room_tag(ui: &mut Ui, text_color: Color32, text: &str, room_dark: bool) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(10.0),
        text_color,
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 14.0, 20.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        6.0,
        if room_dark {
            Color32::from_white_alpha(20)
        } else {
            Color32::from_black_alpha(10)
        },
    );
    ui.painter().rect_stroke(
        rect,
        6.0,
        Stroke::new(
            1.0,
            if room_dark {
                Color32::from_white_alpha(30)
            } else {
                Color32::from_black_alpha(24)
            },
        ),
        StrokeKind::Inside,
    );
    ui.painter().galley(rect.center() - galley.size() * 0.5, galley, text_color);
}

#[derive(Default)]
struct RoomActions {
    close_room: bool,
    toggle_play: bool,
    prev: bool,
    next: bool,
    cycle_mode: bool,
    favorite: bool,
    seek_frac: Option<f64>,
    open_search: bool,
    open_editor: bool,
    open_tags: bool,
    open_bookmark: bool,
    open_sleep: bool,
    open_speed: bool,
    goto_eq: bool,
    toggle_desktop: bool,
    jump_to: Option<f64>,
    toggle_tools_at: Option<Rect>,
    toggle_offset_at: Option<Rect>,
    open_eq_inline: bool,
}

enum RoomQueueEvent {
    Play(usize),
    Remove(String),
}

pub fn room(app: &mut LiltApp, ctx: &egui::Context) {
    let screen = crate::ui::title_bar::content_rect(ctx);
    let palette = app.palette;
    let (texture, target_cp) = app.prepare_now_playing_media(ctx);
    let current = app.current_song().cloned();

    let room_dark = palette.dark;
    let pack = palette.pack;
    let (bg_top, bg_bot, ink) = match pack {
        ThemePack::Genshin if !room_dark => (
            Color32::from_rgb(0xF7, 0xF1, 0xE6),
            Color32::from_rgb(0xEC, 0xE2, 0xCF),
            Color32::from_rgb(0x4A, 0x3F, 0x33),
        ),
        ThemePack::Soft if !room_dark => (
            Color32::from_rgb(0xFB, 0xFA, 0xF7),
            Color32::from_rgb(0xF0, 0xEF, 0xE8),
            Color32::from_rgb(0x3C, 0x41, 0x49),
        ),
        ThemePack::Zzz if room_dark => (
            Color32::from_rgb(0x17, 0x17, 0x10),
            Color32::from_rgb(0x0A, 0x0A, 0x07),
            Color32::from_rgb(0xF4, 0xF2, 0xE6),
        ),
        ThemePack::Neon if room_dark => (
            Color32::from_rgb(0x1B, 0x10, 0x30),
            Color32::from_rgb(0x05, 0x03, 0x0C),
            Color32::from_rgb(0xF7, 0xF4, 0xFF),
        ),
        ThemePack::Custom if room_dark => (
            Color32::from_rgb(0x16, 0x22, 0x31),
            Color32::from_rgb(0x09, 0x0E, 0x15),
            Color32::from_rgb(0xF8, 0xF4, 0xEE),
        ),
        ThemePack::Classic if room_dark => (
            mix(target_cp.base, Color32::BLACK, 0.58),
            mix(target_cp.deep, Color32::BLACK, 0.82),
            Color32::from_rgb(0xF8, 0xF3, 0xEA),
        ),
        _ => (
            mix(palette.bg, target_cp.tint, 0.12),
            mix(palette.bg_alt, target_cp.deep, 0.08),
            Color32::from_rgb(0x1D, 0x20, 0x25),
        ),
    };
    let ink_muted = mix(ink, bg_bot, 0.28);
    let active_ink = if room_dark {
        Color32::from_rgb(0xFF, 0xFD, 0xF9)
    } else {
        palette.text
    };

    let mut room_pal = palette;
    room_pal.dark = room_dark;
    room_pal.bg = bg_bot;
    room_pal.bg_alt = bg_top;
    room_pal.text = ink;
    room_pal.muted = ink_muted;
    room_pal.faint = ink_muted;
    room_pal.surface = if room_dark {
        mix(bg_top, Color32::WHITE, 0.06)
    } else {
        mix(palette.surface, bg_top, 0.35)
    };
    room_pal.surface_hi = if room_dark {
        Color32::from_white_alpha(22)
    } else {
        Color32::from_black_alpha(16)
    };

    let cw = (screen.width() - 48.0).min(1480.0).max(280.0);
    let compact = cw < 840.0 || screen.height() < 560.0;
    let left_x = screen.center().x - cw * 0.5;
    let mut act = RoomActions::default();

    egui::Area::new(egui::Id::unique("now_playing_overlay"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            let bg_rect = Rect::from_min_size(screen.min, screen.size());
            let painter = ui.painter().with_clip_rect(bg_rect);
            widgets::vertical_gradient(&painter, bg_rect, bg_top, bg_bot);
            paint_radial_glow(
                &painter,
                egui::pos2(
                    bg_rect.left() + bg_rect.width() * 0.16,
                    bg_rect.top() + bg_rect.height() * 0.26,
                ),
                Vec2::new(bg_rect.width() * 0.48, bg_rect.height() * 0.56),
                with_alpha(target_cp.tint, if room_dark { 66 } else { 76 }),
            );
            paint_radial_glow(
                &painter,
                egui::pos2(
                    bg_rect.left() + bg_rect.width() * 0.88,
                    bg_rect.top() + bg_rect.height() * 0.80,
                ),
                Vec2::new(bg_rect.width() * 0.45, bg_rect.height() * 0.52),
                with_alpha(target_cp.glow, 46),
            );

            // ---- Top bar (54 px) ----
            let top_rect = Rect::from_min_size(Pos2::new(left_x, screen.top()), Vec2::new(cw, 54.0));
            child_ui(ui, top_rect, Layout::left_to_right(Align::Center), |ui| {
                if icons::icon_button(
                    ui,
                    Icon::ChevronDown,
                    34.0,
                    ink,
                    room_pal.surface_hi,
                    app.t("Collapse", "收起播放页"),
                )
                .clicked()
                {
                    act.close_room = true;
                }
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(app.t("Listening Room", "聆听室 · 正在播放"))
                            .size(12.5)
                            .color(ink)
                            .strong(),
                    );
                    let fmt = current
                        .as_ref()
                        .map(|s| s.format.to_uppercase())
                        .unwrap_or_else(|| "LOCAL".to_owned());
                    ui.label(
                        RichText::new(format!("Lilt Soundfield · {fmt}"))
                            .size(10.0)
                            .color(ink_muted),
                    );
                });
            });

            // Top-right switch: ONLY `队列` and `详情` + `✕` when sub view open.
            let sub_open = app.room_view != RoomView::Lyrics;
            let q_label = app.t("Queue", "队列");
            let d_label = app.t("Details", "详情");
            let q_w = (ui
                .painter()
                .layout_no_wrap(q_label.to_owned(), FontId::proportional(12.0), ink)
                .size()
                .x
                + 32.0)
                .max(66.0);
            let d_w = (ui
                .painter()
                .layout_no_wrap(d_label.to_owned(), FontId::proportional(12.0), ink)
                .size()
                .x
                + 32.0)
                .max(66.0);
            let seg_w = q_w + d_w + 10.0;
            let total_ctrl_w = seg_w + if sub_open { 40.0 } else { 0.0 };
            let ctrl_left = top_rect.right() - total_ctrl_w;
            let seg_rect = Rect::from_min_size(
                Pos2::new(ctrl_left, top_rect.center().y - 17.0),
                Vec2::new(seg_w, 34.0),
            );
            ui.painter().rect_filled(
                seg_rect,
                17.0,
                if room_dark {
                    Color32::from_white_alpha(15)
                } else {
                    Color32::from_black_alpha(14)
                },
            );
            ui.painter().rect_stroke(
                seg_rect,
                17.0,
                Stroke::new(
                    1.0,
                    if room_dark {
                        Color32::from_white_alpha(20)
                    } else {
                        Color32::from_black_alpha(18)
                    },
                ),
                StrokeKind::Inside,
            );
            let mut next_view_click: Option<RoomView> = None;
            for (label, w, view, x_off) in [
                (q_label, q_w, RoomView::Queue, 3.0_f32),
                (d_label, d_w, RoomView::Details, 3.0 + q_w + 4.0),
            ] {
                let btn_r = Rect::from_min_size(
                    Pos2::new(seg_rect.left() + x_off, seg_rect.top() + 3.0),
                    Vec2::new(w, 28.0),
                );
                let resp = ui.interact(
                    btn_r,
                    egui::Id::unique(("r1_room_top_switch", label)),
                    Sense::click(),
                );
                let selected = app.room_view == view;
                if selected {
                    ui.painter().rect_filled(btn_r, 14.0, palette.accent);
                } else if resp.hovered() {
                    ui.painter()
                        .rect_filled(btn_r, 14.0, with_alpha(palette.accent, 28));
                }
                ui.painter().text(
                    btn_r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(12.0),
                    if selected { palette.on_accent } else { ink },
                );
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    next_view_click = Some(view);
                }
            }
            if sub_open {
                let close_rect = Rect::from_center_size(
                    Pos2::new(seg_rect.right() + 20.0, seg_rect.center().y),
                    Vec2::splat(32.0),
                );
                let r = ui.interact(
                    close_rect,
                    egui::Id::unique("r1_room_panel_close"),
                    Sense::click(),
                );
                ui.painter().circle_filled(
                    close_rect.center(),
                    16.0,
                    if r.hovered() {
                        with_alpha(palette.accent, 36)
                    } else if room_dark {
                        Color32::from_white_alpha(20)
                    } else {
                        Color32::from_black_alpha(14)
                    },
                );
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(close_rect.center(), Vec2::splat(14.0)),
                    Icon::Close,
                    ink,
                    1.5,
                );
                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    next_view_click = Some(RoomView::Lyrics);
                    app.tools_pop = false;
                    app.lyrics_offset_pop = false;
                }
            }
            if let Some(v) = next_view_click {
                app.room_view = next_room_view_on_button(app.room_view, v);
            }
            app.room_top_ctrls_rect = Some(top_rect);

            // ---- Bottom pinned area ----
            let bottom_h = if compact { 108.0 } else { 116.0 };
            let bottom_rect = Rect::from_min_size(
                Pos2::new(left_x, screen.bottom() - bottom_h),
                Vec2::new(cw, bottom_h),
            );
            app.room_bottom_controls_rect = Some(bottom_rect);
            let duration = app.duration();
            let position = app.position().min(duration);
            let fraction = if duration > 0.0 {
                position / duration
            } else {
                0.0
            };
            let seek_row = Rect::from_min_size(bottom_rect.left_top(), Vec2::new(cw, 34.0));
            ui.painter().text(
                Pos2::new(seek_row.left(), seek_row.center().y),
                Align2::LEFT_CENTER,
                format_duration(position),
                FontId::monospace(11.0),
                ink_muted,
            );
            ui.painter().text(
                Pos2::new(seek_row.right(), seek_row.center().y),
                Align2::RIGHT_CENTER,
                format_duration(duration),
                FontId::monospace(11.0),
                ink_muted,
            );
            let seek_mid = Rect::from_min_max(
                Pos2::new(seek_row.left() + 46.0, seek_row.top()),
                Pos2::new(seek_row.right() - 46.0, seek_row.bottom()),
            );
            let seek_changed = child_ui(ui, seek_mid, Layout::top_down(Align::Center), |ui| {
                widgets::seek_bar_timed(ui, fraction, position, duration, &room_pal, 32.0).changed
            });
            if let Some(v) = seek_changed {
                act.seek_frac = Some(v);
            }

            let bar_row = Rect::from_min_size(
                Pos2::new(bottom_rect.left(), seek_row.bottom() + 2.0),
                Vec2::new(cw, (bottom_rect.bottom() - seek_row.bottom() - 2.0).max(48.0)),
            );
            let center_w = if compact { 250.0 } else { 300.0 };
            let (left_u, center_t, right_u) =
                crate::ui::shell::bottom_bar_column_rects(bar_row, center_w);

            child_ui(ui, left_u, Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let off_r = room_tool_btn(
                    ui,
                    &room_pal,
                    ink,
                    Icon::Sliders,
                    app.t("Offset", "偏移"),
                    app.lyrics_offset_pop,
                    room_dark,
                );
                if off_r.clicked() {
                    act.toggle_offset_at = Some(off_r.rect);
                }
                if app.room_view == RoomView::Lyrics {
                    if icons::icon_button(
                        ui,
                        Icon::List,
                        32.0,
                        ink,
                        room_pal.surface_hi,
                        app.t("Lyrics search", "歌词搜索"),
                    )
                    .clicked()
                    {
                        act.open_search = true;
                    }
                    let edit_resp = icons::icon_button(
                        ui,
                        Icon::Edit,
                        32.0,
                        if current.is_some() { ink } else { ink_muted },
                        room_pal.surface_hi,
                        app.t("Edit lyrics", "编辑歌词"),
                    );
                    if edit_resp.clicked() && current.is_some() {
                        act.open_editor = true;
                    }
                }
                if compact
                    && icons::icon_button(
                        ui,
                        Icon::Sliders,
                        34.0,
                        if app.state.settings.eq_enabled {
                            palette.accent
                        } else {
                            ink
                        },
                        room_pal.surface_hi,
                        app.t("Equalizer", "均衡器"),
                    )
                    .clicked()
                {
                    act.open_eq_inline = true;
                }
            });

            let mode = PlaybackMode::from_settings(app.shuffle, app.repeat);
            let favorite = current.as_ref().is_some_and(|s| s.favorite);
            let fav_label = if favorite {
                app.t("Remove favorite", "取消收藏")
            } else {
                app.t("Favorite", "收藏")
            };
            let labels = [
                app.t("Playback mode", "播放模式"),
                app.t("Previous", "上一首"),
                app.t("Play / pause", "播放 / 暂停"),
                app.t("Next", "下一首"),
                fav_label,
            ];
            let play_size = if compact { 50.0 } else { 56.0 };
            let side_size = if compact { 38.0 } else { 44.0 };
            let icon_size = if compact { 24.0 } else { 28.0 };
            let tp_w = if compact { 248.0 } else { 300.0 };
            let tp_actions = child_ui(ui, center_t, Layout::top_down(Align::Center), |ui| {
                widgets::centered_transport(
                    ui,
                    tp_w,
                    app.playing,
                    mode,
                    favorite,
                    &room_pal,
                    play_size,
                    side_size,
                    icon_size,
                    false,
                    labels,
                )
            });
            if tp_actions.cycle_mode {
                act.cycle_mode = true;
            }
            if tp_actions.previous {
                act.prev = true;
            }
            if tp_actions.play_pause {
                act.toggle_play = true;
            }
            if tp_actions.next {
                act.next = true;
            }
            if tp_actions.favorite {
                act.favorite = true;
            }

            // Right util buttons: volume & desktop lyrics inside a child rect
            // separated from the Tools trigger so `app` never co-borrows with a
            // volume slider pointer borrow.
            let narrow_right = compact || cw < 900.0;
            let right_vol_w = if narrow_right { 38.0 } else { 114.0 };
            let tools_btn_est_w = if compact { 96.0 } else { 128.0 };
            let desktop_w = 40.0_f32;
            let right_group_w = right_vol_w + tools_btn_est_w + desktop_w + 24.0;
            let right_group_rect = Rect::from_min_max(
                Pos2::new((right_u.right() - right_group_w).max(right_u.left()), right_u.top()),
                right_u.right_bottom(),
            );
            // Desktop lyrics + volume on inner child; tools button painted by
            // caller outside `room_volume_popup` to avoid `&mut app` overlap.
            let right_inner = Rect::from_min_max(
                right_group_rect.left_top(),
                Pos2::new(right_group_rect.right() - tools_btn_est_w - 8.0, right_group_rect.bottom()),
            );
            child_ui(ui, right_inner, Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if icons::icon_button_toggle(
                    ui,
                    Icon::DesktopLyrics,
                    36.0,
                    if app.state.settings.desktop_lyrics {
                        palette.accent
                    } else {
                        ink
                    },
                    room_pal.surface_hi,
                    app.t("Desktop lyrics switch", "桌面歌词开关"),
                    app.state.settings.desktop_lyrics,
                )
                .clicked()
                {
                    act.toggle_desktop = true;
                }
                if narrow_right {
                    // Draw icon here; open popup via fixed `Area` below so `app`
                    // mutable borrow stays outside `ui` painter closures.
                    let vol = app.state.settings.volume;
                    let icon = if vol <= 0.001 { Icon::VolumeMute } else { Icon::Volume };
                    if icons::icon_button(
                        ui,
                        icon,
                        34.0,
                        ink,
                        room_pal.surface_hi,
                        app.t("Volume", "音量"),
                    )
                    .clicked()
                    {
                        ui.data_mut(|d| {
                            d.insert_temp(egui::Id::unique("r1_room_vol_pop_open"), true)
                        });
                    }
                } else {
                    let vol = app.state.settings.volume;
                    let (vbox, _) =
                        ui.allocate_exact_size(Vec2::new(74.0, 32.0), Sense::hover());
                    let changed = child_ui(ui, vbox, Layout::top_down(Align::Center), |ui| {
                        widgets::volume_slider(ui, vol, &room_pal)
                    });
                    if let Some(v) = changed {
                        // Stash desired volume through temp data and apply below.
                        ui.data_mut(|d| {
                            d.insert_temp(egui::Id::unique("r1_room_vol_set"), v)
                        });
                    }
                }
            });
            if let Some(v) = ui.data_mut(|d| d.remove_temp::<f32>(egui::Id::unique("r1_room_vol_set"))) {
                app.set_volume(v);
            }
            if ui
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::unique("r1_room_vol_pop_open"))
                })
                .unwrap_or(false)
            {
                let cur = ui
                    .data(|d| d.get_temp::<bool>(egui::Id::unique("r1_room_vol_pop_show")))
                    .unwrap_or(false);
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::unique("r1_room_vol_pop_show"), !cur)
                });
            }
            render_room_volume_area(app, ui.ctx(), right_group_rect, &room_pal, ink);

            // Tools trigger sits right after inner group (left-to-right inside
            // remaining strip) anchored to its exact rect.
            let tools_rect = Rect::from_center_size(
                Pos2::new(
                    (right_group_rect.right() - tools_btn_est_w * 0.5 - 4.0)
                        .max(right_inner.right() + tools_btn_est_w * 0.5),
                    right_u.center().y,
                ),
                Vec2::new(tools_btn_est_w, 36.0),
            );
            let tools_r = child_ui(ui, tools_rect, Layout::left_to_right(Align::Center), |ui| {
                room_tool_btn(
                    ui,
                    &room_pal,
                    ink,
                    Icon::Sliders,
                    if compact {
                        app.t("Tools", "音效")
                    } else {
                        app.t("Sound & tools", "音效与工具")
                    },
                    app.tools_pop,
                    room_dark,
                )
            });
            if tools_r.clicked() {
                act.toggle_tools_at = Some(tools_r.rect);
            }

            if let Some(anchor) = act.toggle_offset_at.take() {
                app.lyrics_offset_pop = !app.lyrics_offset_pop;
                app.lyrics_offset_pop_anchor = Some(anchor);
                app.lyrics_offset_pop_rect = None;
                if app.lyrics_offset_pop {
                    app.tools_pop = false;
                    app.tools_pop_rect = None;
                }
            }
            if let Some(anchor) = act.toggle_tools_at.take() {
                app.tools_pop = !app.tools_pop;
                app.tools_pop_anchor_rect = Some(anchor);
                app.tools_pop_rect = None;
                if app.tools_pop {
                    app.lyrics_offset_pop = false;
                    app.lyrics_offset_pop_rect = None;
                }
            }

            // ---- Main body ----
            let body_top = top_rect.bottom() + 6.0;
            let body_bottom = bottom_rect.top() - 4.0;
            let body_rect = Rect::from_min_max(
                Pos2::new(left_x, body_top),
                Pos2::new(left_x + cw, body_bottom.max(body_top + 80.0)),
            );
            let right_rect = if compact {
                let head_h = 86.0_f32;
                let compact_head =
                    Rect::from_min_size(body_rect.left_top(), Vec2::new(cw, head_h));
                let cover_s = 72.0_f32;
                let art = Rect::from_min_size(
                    Pos2::new(compact_head.left(), compact_head.top() + 4.0),
                    Vec2::splat(cover_s),
                );
                if let Some(tex) = &texture {
                    ui.put(
                        art,
                        egui::Image::new(tex)
                            .fit_to_exact_size(art.size())
                            .corner_radius(14.0),
                    );
                } else {
                    widgets::draw_cover(
                        ui.painter(),
                        art,
                        current.as_ref().map(|s| s.album.as_str()).unwrap_or("Lilt"),
                        &room_pal,
                    );
                }
                let bm_center_x = compact_head.right() - 16.0;
                let text_left = art.right() + 14.0;
                let text_w = (bm_center_x - 20.0 - text_left).max(40.0);
                let tclip = ui.painter().with_clip_rect(Rect::from_min_max(
                    Pos2::new(text_left, compact_head.top()),
                    Pos2::new(text_left + text_w, compact_head.bottom()),
                ));
                if let Some(song) = &current {
                    tclip.text(
                        Pos2::new(text_left, art.top() + 20.0),
                        Align2::LEFT_CENTER,
                        song.display_title(),
                        display_font(20.0),
                        ink,
                    );
                    tclip.text(
                        Pos2::new(text_left, art.top() + 46.0),
                        Align2::LEFT_CENTER,
                        format!(
                            "{} · {} · {}",
                            song.display_artist(),
                            song.display_album(),
                            song.format.to_uppercase()
                        ),
                        FontId::proportional(12.0),
                        ink_muted,
                    );
                }
                let bm_rect = Rect::from_center_size(
                    Pos2::new(bm_center_x, art.center().y),
                    Vec2::splat(32.0),
                );
                let bm_resp =
                    ui.interact(bm_rect, egui::Id::unique("r1_room_compact_bm"), Sense::click());
                if bm_resp.hovered() {
                    ui.painter().rect_filled(bm_rect, 8.0, room_pal.surface_hi);
                }
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(bm_rect.center(), Vec2::splat(17.0)),
                    Icon::Bookmark,
                    ink,
                    1.4,
                );
                if bm_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    act.open_bookmark = true;
                }
                Rect::from_min_max(
                    Pos2::new(body_rect.left(), compact_head.bottom() + 4.0),
                    body_rect.right_bottom(),
                )
            } else {
                let mut left_w = (cw * 0.31).clamp(280.0, 420.0);
                if cw - left_w - 28.0 < 240.0 {
                    left_w = (cw - 28.0 - 240.0).max(160.0);
                }
                let left_rect =
                    Rect::from_min_size(body_rect.left_top(), Vec2::new(left_w, body_rect.height()));
                render_left_column(
                    ui,
                    app,
                    &room_pal,
                    left_rect,
                    ink,
                    ink_muted,
                    &target_cp,
                    texture.as_ref(),
                    current.as_ref(),
                    room_dark,
                    &mut act,
                );
                Rect::from_min_max(
                    Pos2::new(left_rect.right() + 28.0, body_rect.top()),
                    body_rect.right_bottom(),
                )
            };

            app.room_right_rect = Some(right_rect);

            match app.room_view {
                RoomView::Lyrics => {
                    render_room_lyrics(
                        ui,
                        app,
                        right_rect,
                        &room_pal,
                        ink,
                        active_ink,
                        bg_top,
                        bg_bot,
                        room_dark,
                        compact,
                        current.as_ref(),
                        &mut act,
                    );
                }
                RoomView::Queue => render_room_queue(app, ui, right_rect, &room_pal, room_dark),
                RoomView::Details => {
                    render_room_details(app, ui, right_rect, ink, ink_muted, &mut act)
                }
            }

            // Background click outside right pane & protected bands -> Lyrics.
            if app.room_view != RoomView::Lyrics {
                let view_key = egui::Id::unique("r1_room_prev_view");
                let prev_tag: Option<u8> = ctx.data(|d| d.get_temp(view_key));
                let cur_tag: u8 = match app.room_view {
                    RoomView::Lyrics => 0,
                    RoomView::Queue => 1,
                    RoomView::Details => 2,
                };
                ctx.data_mut(|d| d.insert_temp(view_key, cur_tag));
                let view_unchanged = prev_tag == Some(cur_tag);
                let press = ctx.input(|i| {
                    if i.pointer.primary_pressed() {
                        i.pointer.press_origin().or_else(|| i.pointer.interact_pos())
                    } else {
                        None
                    }
                });
                if let Some(pos) = press {
                    let pop_open = app.tools_pop
                        || app.lyrics_offset_pop
                        || app.tools_pop_rect.is_some_and(|r| r.contains(pos))
                        || app.lyrics_offset_pop_rect.is_some_and(|r| r.contains(pos));
                    if view_unchanged
                        && app.modal.is_none()
                        && room_click_outside_closes(
                            pos,
                            app.room_right_rect,
                            app.room_top_ctrls_rect,
                            app.room_bottom_controls_rect,
                            pop_open,
                        )
                    {
                        app.room_view = RoomView::Lyrics;
                    }
                }
            } else {
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::unique("r1_room_prev_view"), 0_u8)
                });
            }
        });

    // ---- Apply actions after Area closure ----
    if act.close_room {
        app.close_listening_room();
        return;
    }
    if let Some(v) = act.seek_frac {
        app.seek_fraction(v);
    }
    if act.toggle_play {
        app.toggle_play();
    }
    if act.prev {
        app.prev_track();
    }
    if act.next {
        app.next_track(false);
    }
    if act.cycle_mode {
        app.cycle_playback_mode();
    }
    if act.favorite {
        if let Some(key) = app.current_key.clone() {
            app.toggle_favorite(&key);
        }
    }
    if let Some(pos) = act.jump_to {
        app.seek_to(pos);
    }
    if act.open_eq_inline {
        app.navigate(Page::Equalizer);
    }
    if act.open_search {
        if let Some(key) = app.current_key.clone() {
            app.open_lyrics_search_cached(&key);
        }
    }
    if act.open_editor {
        app.open_lyrics_editor();
    }
    if act.open_tags {
        if let Some(key) = app.current_key.clone() {
            app.selected.clear();
            app.selected.insert(key);
            app.open_tag_editor();
            app.selected.clear();
        }
    }
    if act.open_bookmark {
        if let Some(key) = app.current_key.clone() {
            app.modal = Some(Modal::Bookmark {
                key,
                note: String::new(),
            });
        }
    }
    if act.open_speed {
        app.modal = Some(Modal::Speed {
            value: app.state.settings.playback_speed,
        });
    }
    if act.open_sleep {
        app.open_sleep_timer();
    }
    if act.goto_eq {
        app.navigate(Page::Equalizer);
    }
    if act.toggle_desktop {
        app.toggle_desktop_lyrics();
    }
}

fn render_room_volume_area(
    app: &mut LiltApp,
    ctx: &egui::Context,
    right_group_rect: Rect,
    pal: &Palette,
    ink: Color32,
) {
    let show_id = egui::Id::unique("r1_room_vol_pop_show");
    let mut open = ctx.data(|d| d.get_temp::<bool>(show_id)).unwrap_or(false);
    if !open {
        return;
    }
    let vol = app.state.settings.volume;
    let mut changed = None;
    let mut close = false;
    let out_info = egui::Area::new(egui::Id::unique("r1_room_volume_popup_area"))
        .order(egui::Order::Tooltip)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(Pos2::new(right_group_rect.right() - 10.0, right_group_rect.top() - 8.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(pal.surface)
                .stroke(Stroke::new(1.0, pal.border_strong))
                .corner_radius(12.0)
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(180.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(app.t("Volume", "音量")).size(11.0).color(ink));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}%", (vol * 100.0).round() as u32))
                                    .size(10.5)
                                    .color(ink),
                            );
                        });
                    });
                    let r = ui.allocate_ui_with_layout(
                        Vec2::new(180.0, 24.0),
                        Layout::left_to_right(Align::Center),
                        |ui| widgets::volume_slider(ui, vol, pal),
                    );
                    changed = r.inner;
                    if widgets::text_button(ui, app.t("Close", "关闭"), pal, false).clicked() {
                        close = true;
                    }
                });
        });
    if let Some(v) = changed {
        app.set_volume(v);
    }
    if close {
        open = false;
    }
    let outside_press = ctx.input(|i| {
        if i.pointer.primary_pressed() {
            i.pointer.press_origin()
        } else {
            None
        }
    });
    let pop_rect = out_info.response.rect;
    if let Some(p) = outside_press {
        if !pop_rect.contains(p) && !right_group_rect.contains(p) {
            open = false;
        }
    }
    ctx.data_mut(|d| d.insert_temp(show_id, open));
}

#[allow(clippy::too_many_arguments)]
fn render_left_column(
    ui: &mut Ui,
    app: &LiltApp,
    pal: &Palette,
    left_rect: Rect,
    ink: Color32,
    ink_muted: Color32,
    cp: &CoverPalette,
    texture: Option<&egui::TextureHandle>,
    current: Option<&Song>,
    room_dark: bool,
    act: &mut RoomActions,
) {
    let cover_s = (left_rect.width() * 0.92)
        .min(284.0)
        .min((left_rect.height() - 158.0).max(112.0));
    let has_badges = (app.state.settings.playback_speed - 1.0).abs() > 0.001
        || app.ab_loop.is_some()
        || app.stop_after_current
        || app.sleep_remaining().is_some()
        || app.sleep_songs_left.is_some()
        || app.state.settings.eq_enabled;
    let content_h = cover_s
        + 14.0
        + 30.0
        + 22.0
        + 28.0
        + if app.state.settings.audio_visualizer { 64.0 } else { 0.0 }
        + if has_badges { 30.0 } else { 0.0 };
    let start_y = left_rect.top() + ((left_rect.height() - content_h) * 0.5).max(4.0);
    let col_rect = Rect::from_min_max(
        Pos2::new(left_rect.left(), start_y),
        Pos2::new(left_rect.right(), left_rect.bottom()),
    );
    child_ui(ui, col_rect, Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // Halo behind cover (soft vertex fan, zero blur).
        let art = Rect::from_min_size(
            Pos2::new(ui.cursor().min.x, start_y),
            Vec2::splat(cover_s),
        );
        paint_radial_glow(
            ui.painter(),
            art.center(),
            Vec2::splat(cover_s * 0.78),
            with_alpha(cp.tint, 72),
        );
        if let Some(tex) = texture {
            ui.painter().add(egui::Shape::image(
                tex.id(),
                art,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            ));
            // Rounded mask corners are subtle at radius_cover; draw stroke frame.
            ui.painter().rect_stroke(
                art,
                f32::from(pal.radius_cover),
                Stroke::new(1.0, with_alpha(ink, 24)),
                StrokeKind::Outside,
            );
        } else {
            widgets::draw_cover(
                ui.painter(),
                art,
                current.map(|s| s.album.as_str()).unwrap_or("Lilt"),
                pal,
            );
        }
        ui.add_space(cover_s + 12.0);

        let text_clip = ui.painter().with_clip_rect(Rect::from_min_max(
            Pos2::new(left_rect.left(), ui.cursor().min.y),
            Pos2::new(left_rect.right(), left_rect.bottom()),
        ));
        let title = current
            .map(|s| s.display_title().to_owned())
            .unwrap_or_else(|| app.t("Nothing playing", "暂无播放").to_owned());
        text_clip.text(
            Pos2::new(left_rect.left(), ui.cursor().min.y + 13.0),
            Align2::LEFT_CENTER,
            title,
            display_font(25.0),
            ink,
        );
        ui.add_space(30.0);
        let artist_album = current
            .map(|s| format!("{} · {}", s.display_artist(), s.display_album()))
            .unwrap_or_default();
        text_clip.text(
            Pos2::new(left_rect.left(), ui.cursor().min.y + 8.0),
            Align2::LEFT_CENTER,
            artist_album,
            FontId::proportional(14.0),
            ink_muted,
        );
        ui.add_space(22.0);

        if let Some(song) = current {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.spacing_mut().item_spacing.y = 5.0;
                room_tag(ui, ink, &song.format.to_uppercase(), room_dark);
                if song.sample_rate > 0 {
                    let sr = song.sample_rate as f32 / 1000.0;
                    room_tag(ui, ink, &format!("{sr:.1} kHz"), room_dark);
                }
                if song.bitrate > 0 {
                    room_tag(ui, ink, &format!("{} kb/s", song.bitrate), room_dark);
                }
                room_tag(ui, ink, app.t("LOCAL", "本地"), room_dark);
            });
        }
        ui.add_space(8.0);

        if app.state.settings.audio_visualizer {
            let values: [f32; BANDS] = app
                .audio
                .as_ref()
                .map(|a| a.spectrum())
                .unwrap_or([0.0; BANDS]);
            let mut spt = PlayerTheme::for_palette(pal, cp);
            spt.dark = room_dark;
            spt.ink = ink;
            spt.spectrum_low = pal.accent_lo;
            spt.spectrum_mid = pal.accent;
            spt.spectrum_high = pal.accent_hi;
            player_spectrum(ui, &values, &spt, app.playing, 42.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(app.t("SOUND LINES", "光丝频谱"))
                        .size(10.5)
                        .color(ink_muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let live = app.playing;
                    ui.label(
                        RichText::new(if live {
                            app.t("LIVE", "实时")
                        } else {
                            app.t("PAUSED", "PAUSED")
                        })
                        .size(10.5)
                        .color(if live { pal.accent } else { ink_muted }),
                    );
                });
            });
        }

        if has_badges {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.spacing_mut().item_spacing.y = 4.0;
                let speed = app.state.settings.playback_speed;
                if (speed - 1.0).abs() > 0.001 {
                    let label = format!("{speed:.2}×");
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(label).size(10.0).color(pal.accent),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(8.0)
                            .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .clicked()
                    {
                        act.open_speed = true;
                    }
                }
                if let Some(ab) = app.ab_loop {
                    let label = match ab.b {
                        Some(b) => format!(
                            "A-B {}–{}",
                            format_duration(ab.a),
                            format_duration(b)
                        ),
                        None => format!("A {}", format_duration(ab.a)),
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(label).size(10.0).color(pal.accent),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(8.0)
                            .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .clicked()
                    {
                        act.toggle_tools_at = Some(left_rect);
                    }
                }
                if app.stop_after_current {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(app.t("Stop after song", "本曲后停止"))
                                    .size(10.0)
                                    .color(pal.accent),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(8.0)
                            .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .clicked()
                    {
                        act.toggle_tools_at = Some(left_rect);
                    }
                }
                if app.sleep_remaining().is_some() || app.sleep_songs_left.is_some() {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(app.t("Sleep", "定时")).size(10.0).color(pal.accent),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(8.0)
                            .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .clicked()
                    {
                        act.open_sleep = true;
                    }
                }
                if app.state.settings.eq_enabled
                    && ui
                        .add(
                            egui::Button::new(
                                RichText::new("EQ").size(10.0).color(pal.accent),
                            )
                            .fill(pal.accent_soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(8.0)
                            .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .clicked()
                {
                    act.goto_eq = true;
                }
            });
        }
    });
}

struct R1LyricRow {
    y: f32,
    height: f32,
    main: Arc<egui::Galley>,
    main_active: Arc<egui::Galley>,
    sub: Option<Arc<egui::Galley>>,
}

struct R1LyricCache {
    source: Arc<Vec<(f64, String)>>,
    width: f32,
    fs_bits: u32,
    translation: bool,
    pad: f32,
    rows: Vec<R1LyricRow>,
    total_height: f32,
}

fn build_r1_lyric_cache(
    painter: &egui::Painter,
    source: Arc<Vec<(f64, String)>>,
    width: f32,
    fs: f32,
    translation: bool,
    compact: bool,
) -> Arc<R1LyricCache> {
    let sub_fs = (fs * 0.76).max(11.0);
    let wrap_width = (width - 64.0).max(80.0);
    let layout_one = |text: &str, font: FontId| {
        let mut job = egui::text::LayoutJob::simple(
            text.to_owned(),
            font,
            Color32::WHITE,
            wrap_width,
        );
        // Keep glyph positions origin-left inside galley so outer `row_center -
        // galley.size().x/2` math is exact (Center halign bakes wrap_width offset
        // into glyph vertices and breaks text-hugging pill centring).
        job.halign = Align::Min;
        painter.layout_job(job)
    };
    let mut rows = Vec::with_capacity(source.len());
    let mut y = 0.0_f32;
    let gap = if compact { 8.0 } else { 12.0 };
    for (_, line) in source.iter() {
        let display = if translation {
            line.as_str()
        } else {
            library::lyric_original(line)
        };
        let (original, tr) = match display.split_once('\n') {
            Some((orig, t)) if translation && !t.trim().is_empty() => (orig, Some(t)),
            _ => (display, None),
        };
        let main = layout_one(original, FontId::proportional(fs));
        let main_active = layout_one(original, display_font(fs));
        let sub = tr.map(|t| layout_one(t, FontId::proportional(sub_fs)));
        let text_h = main.size().y
            + sub.as_ref().map_or(0.0, |g| g.size().y + 3.0);
        let height = text_h + if compact { 12.0 } else { 16.0 };
        rows.push(R1LyricRow {
            y,
            height,
            main,
            main_active,
            sub,
        });
        y += height + gap;
    }
    let total_height = if rows.is_empty() {
        0.0
    } else {
        y - gap
    };
    Arc::new(R1LyricCache {
        source,
        width,
        fs_bits: fs.to_bits(),
        translation,
        pad: 0.0,
        rows,
        total_height,
    })
}

#[allow(clippy::too_many_arguments)]
fn render_room_lyrics(
    ui: &mut Ui,
    app: &LiltApp,
    rect: Rect,
    pal: &Palette,
    ink: Color32,
    active_ink: Color32,
    bg_top: Color32,
    bg_bot: Color32,
    room_dark: bool,
    compact: bool,
    current: Option<&Song>,
    act: &mut RoomActions,
) {
    let list_h = rect.height().max(60.0);
    let ctx = ui.ctx().clone();
    let lyrics = app
        .lyrics
        .clone()
        .unwrap_or_else(|| Arc::new(Vec::new()));
    let non_empty = lyrics.iter().any(|(_, l)| !l.trim().is_empty());
    let song_key = current.map(|s| s.key.clone());

    if !non_empty || current.is_none() {
        // Honest centered empty/fetch state + real search / edit actions.
        let status = song_key
            .as_deref()
            .map(|k| app.lyrics_status_for(k))
            .unwrap_or(LyricsStatus::Idle);
        let title = match &status {
            LyricsStatus::NotFound => app
                .t("No verified lyrics match was found.", "没有找到可靠的歌词匹配。")
                .to_owned(),
            LyricsStatus::Fetching => app.t("Fetching lyrics…", "正在获取歌词…").to_owned(),
            LyricsStatus::Instrumental => {
                app.t("Instrumental track", "纯音乐，请欣赏").to_owned()
            }
            LyricsStatus::Error(e) => e.clone(),
            LyricsStatus::Ambiguous(n) => {
                if app.lang() == crate::model::Language::Zh {
                    format!("找到 {n} 个候选版本，点击搜索歌词选择")
                } else {
                    format!("{n} candidates found — open lyrics search")
                }
            }
            _ if !app.state.settings.online_lyrics => {
                app.t("Online lyrics are off", "在线歌词已关闭").to_owned()
            }
            _ => app.t("No lyrics for this track yet", "这首歌还没有歌词").to_owned(),
        };
        let show_note = !matches!(status, LyricsStatus::Idle) || !app.state.settings.online_lyrics;
        let sub_text = if !app.state.settings.online_lyrics {
            app.t(
                "You can still write/import lyrics locally, or search manually.",
                "仍可本地编辑/导入歌词，或手动搜索歌词。",
            )
        } else {
            ""
        };
        child_ui(
            ui,
            Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 200.0)),
            Layout::top_down(Align::Center),
            |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("♪")
                            .font(display_font(28.0))
                            .color(pal.accent),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(title).size(15.0).color(ink).strong());
                    if show_note && !sub_text.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(sub_text).size(11.5).color(mix(ink, bg_bot, 0.35)));
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if current.is_some()
                            && widgets::primary_button(
                                ui,
                                app.t("Search lyrics", "搜索歌词"),
                                Some(Icon::Search),
                                pal,
                            )
                            .clicked()
                        {
                            act.open_search = true;
                        }
                        if current.is_some()
                            && widgets::ghost_button(
                                ui,
                                app.t("Write or import", "编辑或导入"),
                                Some(Icon::Edit),
                                pal,
                            )
                            .clicked()
                        {
                            act.open_editor = true;
                        }
                    });
                });
            },
        );
        return;
    }

    let lyrics_timed = lyrics.iter().any(|(time, _)| *time > 0.0);
    let offset_ms = song_key
        .as_deref()
        .map(|k| app.lyrics_offset_for(k))
        .unwrap_or(0);
    let active_line = if lyrics_timed {
        let pos = library::lyrics_position(app.position(), offset_ms);
        lyrics
            .partition_point(|(time, _)| *time <= pos + 0.1)
            .checked_sub(1)
    } else {
        None
    };

    let fs = room_lyric_font_size(app.state.settings.lyrics_font_size, compact);
    let translation = app.state.settings.lyrics_translation;
    let user_alpha = app.state.settings.lyrics_opacity.clamp(30, 100) as f32 / 100.0;

    // Cache galley layout by (Arc ptr, width, fs, translation, pad) so playback
    // frames allocate zero new strings or text layouts.
    let layout_id = egui::Id::unique(("r1_room_lyrics_cache", song_key.as_deref().unwrap_or("")));
    let cached: Option<Arc<R1LyricCache>> = ui.data(|d| d.get_temp(layout_id));
    let pad = if lyrics_timed {
        (list_h * 0.40).max(40.0)
    } else {
        12.0
    };
    let cache = match cached {
        Some(c)
            if Arc::ptr_eq(&c.source, &lyrics)
                && (c.width - rect.width()).abs() < 0.5
                && c.fs_bits == fs.to_bits()
                && c.translation == translation
                && (c.pad - pad).abs() < 0.5 =>
        {
            c
        }
        _ => {
            let c = build_r1_lyric_cache_with_pad(
                &ui.painter(),
                lyrics.clone(),
                rect.width(),
                fs,
                translation,
                compact,
                pad,
            );
            ui.data_mut(|d| d.insert_temp(layout_id, c.clone()));
            c
        }
    };

    let last_info_id = egui::Id::unique(("r1_room_last_active", song_key.as_deref().unwrap_or("")));
    let last_info: Option<(Option<usize>, bool)> = ui.data(|d| d.get_temp(last_info_id));
    let was_first = last_info.map(|(_, first_done)| first_done).unwrap_or(false);
    let last_active = last_info.map(|(a, _)| a).flatten();

    let target_row = active_line.and_then(|i| cache.rows.get(i));
    let should_center = active_line.is_some()
        && target_row.is_some()
        && (!was_first
            || (active_line != last_active && (app.playing || motion::reduce_motion())));
    let target_offset = target_row
        .map(|row| (pad + row.y + row.height * 0.5 - list_h * 0.5).max(0.0));

    // Smooth scroll animation while playing; stop overriding once settled so
    // manual wheel scrolling is never fought.
    let anim_id = egui::Id::unique(("r1_room_scroll_anim", song_key.as_deref().unwrap_or("")));
    let animated_now = ctx.animate_value_with_time(
        anim_id,
        target_offset.unwrap_or(0.0),
        if motion::reduce_motion() || !app.playing {
            0.0
        } else {
            0.22
        },
    );
    let anim_done_id = egui::Id::unique(("r1_room_scroll_done", song_key.as_deref().unwrap_or("")));
    let prev_anim: f32 = ui.data(|d| d.get_temp(anim_done_id)).unwrap_or(animated_now);
    let anim_moving = (animated_now - prev_anim).abs() > 0.05;
    let just_triggered = should_center && (animated_now - prev_anim).abs() < 0.05;
    ui.data_mut(|d| d.insert_temp(anim_done_id, animated_now));
    ui.data_mut(|d| d.insert_temp(last_info_id, (active_line, true)));

    let mut scroll = ScrollArea::vertical()
        .id_salt(("r1_room_lyrics_scroll", song_key.as_deref().unwrap_or("")))
        .max_height(list_h)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden);
    if (should_center || anim_moving || just_triggered) && target_offset.is_some() {
        scroll = scroll.vertical_scroll_offset(animated_now);
    }

    let position = app.position();
    // CSS-style text alpha mask at top/bottom edges (fade the TEXT itself, never
    // paint background-coloured rectangles over the cover-derived radial glows).
    let fade_h = (list_h * 0.11).clamp(12.0, 80.0);
    // Constrain ScrollArea to the right-pane rect BEFORE show_viewport; otherwise
    // inner ui.max_rect() inherits the outer full-window Ui and lyrics draw over
    // the left cover column while fade masks draw on the right pane.
    let list_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), list_h));
    child_ui(ui, list_rect, Layout::top_down(Align::Min), |scroll_ui| {
    scroll.show_viewport(scroll_ui, |ui, viewport| {
        ui.set_height(cache.total_height + pad * 2.0);
        let width = rect.width();
        let base_top = ui.max_rect().top();
        let left = ui.max_rect().left();
        let min_y = viewport.min.y - base_top - 80.0;
        let max_y = viewport.max.y - base_top + 80.0;
        let first = cache
            .rows
            .partition_point(|row| row.y + row.height + pad < min_y);
        let last = cache
            .rows
            .partition_point(|row| row.y + pad <= max_y)
            .min(cache.rows.len());

        for index in first..last {
            let row = &cache.rows[index];
            let y_top = base_top + pad + row.y;
            let row_rect = Rect::from_min_size(Pos2::new(left, y_top), Vec2::new(width, row.height));
            if row_rect.bottom() < viewport.min.y - 80.0 || row_rect.top() > viewport.max.y + 80.0 {
                continue;
            }
            let row_id = egui::Id::unique(("r1_room_lyric_row", song_key.as_deref().unwrap_or(""), index));
            let response = ui.interact(row_rect, row_id, Sense::click());
            let active = Some(index) == active_line && lyrics_timed;
            let tier = room_lyric_opacity_tier(index, active_line);
            let main_g = if active {
                row.main_active.clone()
            } else {
                row.main.clone()
            };
            let main_pos = Pos2::new(
                row_rect.center().x - main_g.size().x * 0.5,
                row_rect.top() + (row.height - (row.sub.as_ref().map_or(0.0, |s| s.size().y + 3.0) + main_g.size().y)) * 0.5,
            );
            let row_cy = row_rect.center().y;
            let fade_top = ((row_cy - rect.top()) / fade_h).clamp(0.0, 1.0);
            let fade_bot = ((rect.bottom() - row_cy) / fade_h).clamp(0.0, 1.0);
            let fade_alpha = fade_top.min(fade_bot);
            if active {
                let pill = room_active_pill_rect(
                    row_rect.center().x,
                    main_pos.y,
                    main_g.size(),
                    width,
                );
                ui.painter().rect_filled(
                    pill,
                    10.0,
                    if room_dark {
                        Color32::from_white_alpha((23.0 * fade_alpha) as u8)
                    } else {
                        Color32::from_black_alpha((15.0 * fade_alpha) as u8)
                    },
                );
            } else if response.hovered() {
                ui.painter().rect_filled(
                    row_rect.shrink2(Vec2::new(24.0, 2.0)),
                    10.0,
                    with_alpha(ink, 10),
                );
            }
            let main_color = if active {
                with_alpha(active_ink, (user_alpha * fade_alpha * 255.0).round() as u8)
            } else {
                with_alpha(ink, (tier * user_alpha * fade_alpha * 255.0).round() as u8)
            };
            ui.painter()
                .galley_with_override_text_color(main_pos, main_g.clone(), main_color);
            if let Some(sub) = &row.sub {
                let sub_pos = Pos2::new(
                    row_rect.center().x - sub.size().x * 0.5,
                    main_pos.y + main_g.size().y + 3.0,
                );
                let sub_color = with_alpha(
                    ink,
                    (tier * 0.68 * user_alpha * fade_alpha * 255.0).round() as u8,
                );
                ui.painter()
                    .galley_with_override_text_color(sub_pos, sub.clone(), sub_color);
            }

            let mut ctx_search = false;
            response.context_menu(|ui| {
                if ui.button(app.t("Lyrics search…", "歌词搜索…")).clicked() {
                    ctx_search = true;
                    ui.close();
                }
            });
            if ctx_search {
                act.open_search = true;
            }
            if response.clicked() && lyrics_timed {
                let time = cache.source[index].0;
                let duration = app.duration();
                act.seek_frac = Some(
                    (library::lyrics_seek_time(time, offset_ms) / duration.max(1.0))
                        .clamp(0.0, 1.0),
                );
            }
            // Keep `position` read meaningful for parity with playback frames.
            let _ = position;
        }
    });
    });

}

fn build_r1_lyric_cache_with_pad(
    painter: &egui::Painter,
    source: Arc<Vec<(f64, String)>>,
    width: f32,
    fs: f32,
    translation: bool,
    compact: bool,
    pad: f32,
) -> Arc<R1LyricCache> {
    let mut c = build_r1_lyric_cache(painter, source, width, fs, translation, compact);
    Arc::get_mut(&mut c).map(|inner| inner.pad = pad);
    c
}

fn render_room_queue(
    app: &mut LiltApp,
    ui: &mut Ui,
    rect: Rect,
    pal: &Palette,
    room_dark: bool,
) {
    let q_info = app
        .active_queue()
        .map(|q| (q.id, q.index, q.songs.clone()))
        .unwrap_or((0, 0, Vec::new()));
    let (queue_id, cur_index, keys) = q_info;
    let total = keys.len();

    let head_h = 38.0_f32;
    let head_rect = Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), head_h));
    ui.painter().text(
        Pos2::new(head_rect.left() + 4.0, head_rect.center().y),
        Align2::LEFT_CENTER,
        if app.lang() == crate::model::Language::Zh {
            format!("当前队列 · {total} 首")
        } else {
            format!("Queue · {total} tracks")
        },
        FontId::proportional(12.5),
        pal.text,
    );

    let mut scroll_to_current = app.room_queue_scroll_to_current;
    app.room_queue_scroll_to_current = false;
    let list_h = (rect.bottom() - (head_rect.bottom() + 4.0)).max(60.0);
    let row_h = 58.0_f32;

    // Right-aligned header buttons (`定位当前`, `存为队列`) with explicit widths.
    let locate_label = app.t("Locate current", "定位当前");
    let save_label = app.t("Save queue", "存为队列");
    let lw = (ui
        .painter()
        .layout_no_wrap(locate_label.to_owned(), FontId::proportional(11.5), pal.text)
        .size()
        .x
        + 22.0)
        .max(76.0);
    let sw = (ui
        .painter()
        .layout_no_wrap(save_label.to_owned(), FontId::proportional(11.5), pal.on_accent)
        .size()
        .x
        + 22.0)
        .max(76.0);
    let sw_rect = Rect::from_center_size(
        Pos2::new(head_rect.right() - sw * 0.5, head_rect.center().y),
        Vec2::new(sw, 28.0),
    );
    let lw_rect = Rect::from_center_size(
        Pos2::new(sw_rect.left() - 6.0 - lw * 0.5, head_rect.center().y),
        Vec2::new(lw, 28.0),
    );
    let lw_resp = ui.interact(lw_rect, egui::Id::unique("r1_room_q_locate"), Sense::click());
    ui.painter().rect_filled(
        lw_rect,
        8.0,
        if lw_resp.hovered() {
            pal.surface_hi
        } else if room_dark {
            Color32::from_white_alpha(16)
        } else {
            Color32::from_black_alpha(10)
        },
    );
    ui.painter().rect_stroke(lw_rect, 8.0, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    ui.painter().text(
        lw_rect.center(),
        Align2::CENTER_CENTER,
        locate_label,
        FontId::proportional(11.5),
        pal.text,
    );
    let sw_resp = ui.interact(sw_rect, egui::Id::unique("r1_room_q_save"), Sense::click());
    ui.painter().rect_filled(
        sw_rect,
        8.0,
        if sw_resp.hovered() {
            mix(pal.accent_soft, pal.accent, 0.12)
        } else {
            pal.accent_soft
        },
    );
    ui.painter().text(
        sw_rect.center(),
        Align2::CENTER_CENTER,
        save_label,
        FontId::proportional(11.5),
        pal.accent,
    );
    if lw_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        scroll_to_current = true;
    }
    if sw_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        app.modal = Some(Modal::NewQueue {
            name: String::new(),
            songs: keys.clone(),
        });
        return;
    }

    let list_rect = Rect::from_min_max(
        Pos2::new(rect.left(), head_rect.bottom() + 4.0),
        Pos2::new(rect.right(), head_rect.bottom() + 4.0 + list_h),
    );
    if total == 0 {
        child_ui(ui, list_rect, Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
            widgets::empty_state(
                ui,
                Icon::Queue,
                app.t("Queue is empty", "队列是空的"),
                "",
                pal,
            );
        });
        return;
    }

    // Compute exact target offset before ScrollArea builder so `定位当前`
    // deterministically centres the current row in this room list.
    let mut offset_override: Option<f32> = None;
    if scroll_to_current {
        let idx = app
            .current_key
            .as_deref()
            .and_then(|ck| keys.iter().position(|k| k == ck))
            .unwrap_or(cur_index);
        offset_override = Some(((idx as f32 * row_h + row_h * 0.5) - list_h * 0.5).max(0.0));
    }

    let mut scroll = ScrollArea::vertical()
        .id_salt("r1_room_queue_list")
        .max_height(list_rect.height())
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::VisibleWhenNeeded);
    if let Some(y) = offset_override {
        scroll = scroll.vertical_scroll_offset(y);
    }

    let mut events: Vec<RoomQueueEvent> = Vec::new();
    child_ui(ui, list_rect, Layout::top_down(Align::Min), |ui| {
        scroll.show_rows(ui, row_h, total, |ui, range| {
            for index in range {
                let Some(key) = keys.get(index).cloned() else { continue };
                let Some(song) = app.song_by_key(&key).cloned() else {
                    continue;
                };
                let texture = app.load_cover_texture(ui.ctx(), &song);
                let (row_rect, row_resp) =
                    ui.allocate_exact_size(Vec2::new(list_rect.width() - 6.0, row_h), Sense::click());
                let is_cur = index == cur_index;
                let close_rect = Rect::from_center_size(
                    Pos2::new(row_rect.right() - 18.0, row_rect.center().y),
                    Vec2::splat(28.0),
                );
                let close_resp = ui.interact(
                    close_rect,
                    ui.scope_id().with("room-q-close").with(queue_id).with(index),
                    Sense::click(),
                );

                if is_cur {
                    ui.painter()
                        .rect_filled(row_rect, 12.0, with_alpha(pal.accent, if room_dark { 34 } else { 26 }));
                } else if row_resp.hovered() {
                    ui.painter()
                        .rect_filled(row_rect, 12.0, with_alpha(pal.text, 12));
                }
                if close_resp.hovered() {
                    ui.painter()
                        .rect_filled(close_rect, 8.0, pal.surface_hi);
                }

                let art = Rect::from_center_size(
                    Pos2::new(row_rect.left() + 14.0 + 20.0, row_rect.center().y),
                    Vec2::splat(40.0),
                );
                if let Some(tex) = &texture {
                    ui.put(
                        art,
                        egui::Image::new(tex)
                            .fit_to_exact_size(art.size())
                            .corner_radius(10.0),
                    );
                } else {
                    widgets::draw_cover(ui.painter(), art, &song.album, pal);
                }
                let dur_w = 46.0;
                let text_left = art.right() + 10.0;
                let text_right = close_rect.left() - dur_w - 12.0;
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    Pos2::new(text_left, row_rect.top()),
                    Pos2::new(text_right.max(text_left + 10.0), row_rect.bottom()),
                ));
                clip.text(
                    Pos2::new(text_left, row_rect.center().y - 10.0),
                    Align2::LEFT_CENTER,
                    song.display_title(),
                    FontId::proportional(13.0),
                    if is_cur { pal.accent } else { pal.text },
                );
                clip.text(
                    Pos2::new(text_left, row_rect.center().y + 11.0),
                    Align2::LEFT_CENTER,
                    format!("{} · {}", song.display_artist(), song.display_album()),
                    FontId::proportional(11.0),
                    pal.muted,
                );
                ui.painter().text(
                    Pos2::new(close_rect.left() - 8.0, row_rect.center().y),
                    Align2::RIGHT_CENTER,
                    format_duration(song.duration),
                    FontId::monospace(11.0),
                    pal.muted,
                );
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(close_rect.center(), Vec2::splat(13.0)),
                    Icon::Close,
                    if close_resp.hovered() { pal.accent } else { pal.muted },
                    1.3,
                );

                if close_resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    events.push(RoomQueueEvent::Remove(key.clone()));
                } else if row_resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    events.push(RoomQueueEvent::Play(index));
                }
            }
        });
    });

    for ev in events {
        match ev {
            RoomQueueEvent::Play(index) => {
                app.switch_queue(queue_id, false);
                app.play_active_queue_at(index);
            }
            RoomQueueEvent::Remove(key) => {
                app.remove_from_queue(queue_id, &key);
            }
        }
    }
}

fn render_room_details(
    app: &LiltApp,
    ui: &mut Ui,
    rect: Rect,
    ink: Color32,
    ink_muted: Color32,
    act: &mut RoomActions,
) {
    let inner_w = (rect.width() - 12.0).max(120.0);
    let detail_pal = room_details_pal(app, ink, ink_muted);
    child_ui(ui, rect, Layout::top_down(Align::Min), |ui| {
        ScrollArea::vertical()
            .id_salt("r1_room_details_scroll")
            .max_height(rect.height())
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(song) = app.current_song() {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(app.t("Edit tags", "编辑标签"))
                                        .size(11.5)
                                        .color(detail_pal.accent),
                                )
                                .fill(detail_pal.accent_soft)
                                .stroke(Stroke::NONE)
                                .corner_radius(8.0)
                                .min_size(Vec2::new(88.0, 28.0)),
                            )
                            .clicked()
                        {
                            act.open_tags = true;
                        }
                        if widgets::ghost_button(
                            ui,
                            app.t("Add bookmark", "添加书签"),
                            None,
                            &detail_pal,
                        )
                        .clicked()
                        {
                            act.open_bookmark = true;
                        }
                    });
                    ui.add_space(12.0);

                    let kv = |ui: &mut Ui, label: &str, value: &str| {
                        // Plain key/value row — NO bottom divider line (approved rule).
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(inner_w, 26.0),
                            Sense::hover(),
                        );
                        let label_w = (inner_w * 0.3).min(112.0);
                        ui.painter().text(
                            Pos2::new(r.left(), r.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(12.5),
                            ink_muted,
                        );
                        let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                            Pos2::new(r.left() + label_w, r.top()),
                            Pos2::new(r.right(), r.bottom()),
                        ));
                        let galley = ui.painter().layout(
                            value.to_owned(),
                            FontId::proportional(12.5),
                            ink,
                            (r.width() - label_w).max(40.0),
                        );
                        clip.galley(
                            Pos2::new(
                                r.right() - galley.size().x,
                                r.center().y - galley.size().y * 0.5,
                            ),
                            galley,
                            ink,
                        );
                    };

                    kv(ui, app.t("Title", "标题"), song.display_title());
                    kv(ui, app.t("Artist", "艺术家"), song.display_artist());
                    kv(ui, app.t("Album", "专辑"), song.display_album());
                    let genre = if song.genre.trim().is_empty() { "—" } else { &song.genre };
                    kv(ui, app.t("Genre", "流派"), genre);
                    kv(
                        ui,
                        app.t("Year / Track", "年份 / 音轨号"),
                        &format!(
                            "{} / {}",
                            if song.year.is_empty() { "—" } else { &song.year },
                            if song.track > 0 {
                                song.track.to_string()
                            } else {
                                "—".to_owned()
                            }
                        ),
                    );
                    kv(
                        ui,
                        app.t("Format", "音频格式"),
                        &format!(
                            "{} · {} Hz · {} ch · {} kb/s",
                            song.format.to_uppercase(),
                            song.sample_rate,
                            song.channels,
                            song.bitrate
                        ),
                    );
                    kv(
                        ui,
                        app.t("Duration", "时长"),
                        &format_duration(song.duration),
                    );
                    kv(
                        ui,
                        app.t("Size", "文件大小"),
                        &format!("{:.2} MB", song.size as f64 / 1_048_576.0),
                    );
                    let lyric_src = match app.lang() {
                        crate::model::Language::Zh => song.lyrics_source.label_zh(),
                        crate::model::Language::En => song.lyrics_source.label_en(),
                    };
                    kv(ui, app.t("Lyrics", "歌词来源"), lyric_src);

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(song.path.display().to_string())
                            .font(FontId::monospace(10.5))
                            .color(ink_muted),
                    );

                    if !song.bookmarks.is_empty() {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(app.t("Bookmarks", "书签"))
                                .size(12.5)
                                .color(ink)
                                .strong(),
                        );
                        for b in &song.bookmarks {
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(if b.note.is_empty() {
                                            app.t("Bookmark", "书签")
                                        } else {
                                            b.note.as_str()
                                        })
                                        .size(12.0)
                                        .color(ink),
                                    )
                                    .truncate(),
                                );
                                if widgets::text_button(
                                    ui,
                                    &format_duration(b.position),
                                    &detail_pal,
                                    true,
                                )
                                .clicked()
                                {
                                    act.jump_to = Some(b.position);
                                }
                            });
                        }
                    }
                } else {
                    ui.label(
                        RichText::new(app.t("Nothing playing", "暂无播放"))
                            .size(13.0)
                            .color(ink_muted),
                    );
                }
            });
    });
}

fn room_details_pal(app: &LiltApp, ink: Color32, muted: Color32) -> Palette {
    let mut p = app.palette;
    p.text = ink;
    p.muted = muted;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_view_button_toggle_returns_to_lyrics_without_exiting() {
        assert_eq!(
            next_room_view_on_button(RoomView::Lyrics, RoomView::Queue),
            RoomView::Queue
        );
        assert_eq!(
            next_room_view_on_button(RoomView::Queue, RoomView::Queue),
            RoomView::Lyrics
        );
        assert_eq!(
            next_room_view_on_button(RoomView::Details, RoomView::Details),
            RoomView::Lyrics
        );
        assert_eq!(
            next_room_view_on_button(RoomView::Queue, RoomView::Details),
            RoomView::Details
        );
        assert_eq!(
            next_room_view_on_button(RoomView::Lyrics, RoomView::Lyrics),
            RoomView::Lyrics
        );
    }

    #[test]
    fn room_outside_click_closes_respects_rects_and_popovers() {
        let right = Some(Rect::from_min_max(Pos2::new(420.0, 100.0), Pos2::new(1100.0, 600.0)));
        let top = Some(Rect::from_min_max(Pos2::new(40.0, 34.0), Pos2::new(1140.0, 88.0)));
        let bottom = Some(Rect::from_min_max(Pos2::new(40.0, 640.0), Pos2::new(1140.0, 756.0)));
        // Click inside right sheet never closes.
        assert!(!room_click_outside_closes(
            Pos2::new(700.0, 300.0),
            right,
            top,
            bottom,
            false
        ));
        // Click on top / bottom controls never closes.
        assert!(!room_click_outside_closes(
            Pos2::new(200.0, 50.0),
            right,
            top,
            bottom,
            false
        ));
        assert!(!room_click_outside_closes(
            Pos2::new(500.0, 700.0),
            right,
            top,
            bottom,
            false
        ));
        // Click on left cover/blank area outside right & bands closes to Lyrics.
        assert!(room_click_outside_closes(
            Pos2::new(180.0, 300.0),
            right,
            top,
            bottom,
            false
        ));
        // Popover open blocks background close.
        assert!(!room_click_outside_closes(
            Pos2::new(180.0, 300.0),
            right,
            top,
            bottom,
            true
        ));
    }

    #[test]
    fn lyric_opacity_tiers_match_approved_values() {
        let active = Some(4);
        assert_eq!(room_lyric_opacity_tier(4, active), 1.0);
        assert_eq!(room_lyric_opacity_tier(3, active), 0.68);
        assert_eq!(room_lyric_opacity_tier(5, active), 0.68);
        assert_eq!(room_lyric_opacity_tier(2, active), 0.58);
        assert_eq!(room_lyric_opacity_tier(3, active), 0.68);
        assert!((room_lyric_opacity_tier(6, active) - 0.42).abs() < 1e-6);
        assert!((room_lyric_opacity_tier(0, active) - 0.58).abs() < 1e-6);
    }

    #[test]
    fn active_pill_hugs_text_width_and_font_formula_scales() {
        let row_w = 600.0;
        let pill = room_active_pill_rect(300.0, 100.0, Vec2::new(180.0, 24.0), row_w);
        assert!((pill.width() - (180.0 + 28.0)).abs() < 1e-3);
        assert!(pill.width() < row_w * 0.5);
        assert!((pill.center().x - 300.0).abs() < 1e-3);
        // Narrow long line still capped below row width.
        let wide_pill = room_active_pill_rect(300.0, 100.0, Vec2::new(590.0, 24.0), row_w);
        assert!(wide_pill.width() <= row_w - 19.9);
        assert!((room_lyric_font_size(16.0, false) - 22.0).abs() < 1e-4);
        assert!((room_lyric_font_size(16.0, true) - 20.0).abs() < 1e-4);
    }
}
