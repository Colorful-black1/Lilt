//! R1 floating popovers (`音效与工具` tools popover and lyrics offset popover).
//!
//! Non-modal, `Order::Tooltip` layer so they float above normal pages and the
//! Listening Room alike. Outside-click closes on subsequent frames without
//! blocking the underlying click (standard non-modal popover behaviour), and
//! never closes on the opening click itself or on clicks on the trigger anchor.

use crate::app::{LiltApp, Modal};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::Palette;
use crate::widgets;
use eframe::egui::{
    self, Align, FontId, Layout, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

fn pop_chip(ui: &mut Ui, pal: &Palette, text: &str, selected: bool, enabled: bool) -> Response {
    let color = if !enabled {
        pal.faint
    } else if selected {
        pal.accent
    } else {
        pal.text
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(10.5), color);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(galley.size().x + 16.0, 25.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    ui.painter().rect_filled(
        rect,
        8.0,
        if selected { pal.accent_soft } else { pal.surface_hi },
    );
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() * 0.5, galley, color);
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

fn sep_line(ui: &Ui, pal: &Palette) {
    let rect = ui.max_rect();
    let y = ui.cursor().min.y;
    ui.painter().line_segment(
        [
            egui::pos2(rect.left() - 12.0, y),
            egui::pos2(rect.right() + 12.0, y),
        ],
        Stroke::new(1.0, pal.border),
    );
}

fn open_tag_editor_for(app: &mut LiltApp, key: &str) {
    app.selected.clear();
    app.selected.insert(key.to_owned());
    app.open_tag_editor();
    app.selected.clear();
}

pub(crate) fn r1_tools_popover(app: &mut LiltApp, ctx: &egui::Context, palette: &Palette) {
    if !app.tools_pop || app.modal.is_some() {
        if app.modal.is_some() {
            app.tools_pop = false;
        }
        app.tools_pop_rect = None;
        return;
    }
    let pal = *palette;
    let screen = crate::ui::title_bar::content_rect(ctx);
    let pop_w = 360.0_f32;
    let anchor = app.tools_pop_anchor_rect;
    let bottom_y = match anchor {
        Some(r) => (r.top() - 8.0).max(screen.top() + 200.0),
        _ => (screen.bottom() - 96.0).max(screen.top() + 260.0),
    };
    let mut right_x = match anchor {
        Some(r) => r.right(),
        None => screen.right() - 20.0,
    };
    let min_right = (screen.left() + pop_w + 8.0).min(screen.right() - 2.0);
    if right_x < min_right {
        right_x = min_right;
    }
    if right_x > screen.right() - 8.0 {
        right_x = (screen.right() - 8.0).max(min_right);
    }
    let max_scroll_h = ((bottom_y - screen.top()) - 56.0).clamp(180.0, 560.0);
    let prev_rect = app.tools_pop_rect;

    let out = egui::Area::new(egui::Id::unique("r1_tools_popover"))
        .order(egui::Order::Tooltip)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(egui::pos2(right_x, bottom_y))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(pal.surface)
                .stroke(Stroke::new(1.0, pal.border_strong))
                .corner_radius(f32::from(pal.radius_panel).max(12.0))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(pop_w - 24.0);
                    egui::ScrollArea::vertical()
                        .id_salt("r1_tools_pop_scroll")
                        .max_height(max_scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(pop_w - 24.0 - 8.0);
                            ui.spacing_mut().item_spacing.y = 6.0;

                            // Header
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Sound & tools", "音效与工具"))
                                        .size(13.5)
                                        .color(pal.text)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new(
                                        app.t("All playback tools in one place", "原分散工具集中管理"),
                                    )
                                    .size(10.5)
                                    .color(pal.muted),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icons::icon_button(
                                        ui,
                                        Icon::Close,
                                        26.0,
                                        pal.muted,
                                        pal.surface_hi,
                                        app.t("Close", "关闭"),
                                    )
                                    .clicked()
                                    {
                                        app.tools_pop = false;
                                    }
                                });
                            });
                            ui.add_space(2.0);
                            sep_line(ui, &pal);

                            // Equalizer
                            ui.horizontal(|ui| {
                                icons::paint(
                                    ui.painter(),
                                    Rect::from_center_size(
                                        ui.cursor().min + Vec2::new(8.0, 8.0),
                                        Vec2::splat(16.0),
                                    ),
                                    Icon::Sliders,
                                    pal.accent,
                                    1.5,
                                );
                                ui.add_space(18.0);
                                ui.label(
                                    RichText::new(app.t("Equalizer", "均衡器"))
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::ghost_button(
                                        ui,
                                        app.t("Open", "打开"),
                                        None,
                                        &pal,
                                    )
                                    .clicked()
                                    {
                                        app.navigate(Page::Equalizer);
                                        app.tools_pop = false;
                                    }
                                    let mut eq_on = app.state.settings.eq_enabled;
                                    if widgets::toggle_switch(ui, &mut eq_on, &pal).clicked() {
                                        app.set_eq_enabled(eq_on);
                                    }
                                });
                            });
                            widgets::eq_curve(
                                ui,
                                &app.active_eq.gains,
                                app.state.settings.eq_enabled,
                                &pal,
                                58.0,
                            );
                            ui.add_space(4.0);
                            sep_line(ui, &pal);

                            // Playback speed
                            let mut speed = app.state.settings.playback_speed;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Speed", "播放速度"))
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{speed:.2}×"))
                                            .font(FontId::monospace(11.5))
                                            .color(pal.accent)
                                            .strong(),
                                    );
                                });
                            });
                            ui.horizontal(|ui| {
                                let resp = ui.add(
                                    egui::Slider::new(&mut speed, 0.5..=3.0)
                                        .step_by(0.01)
                                        .show_value(false),
                                );
                                if resp.changed() {
                                    app.set_speed(speed);
                                }
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Fine", "精细"),
                                    None,
                                    &pal,
                                )
                                .clicked()
                                {
                                    app.modal = Some(Modal::Speed {
                                        value: app.state.settings.playback_speed,
                                    });
                                    app.tools_pop = false;
                                }
                            });
                            ui.add_space(4.0);
                            sep_line(ui, &pal);

                            // A-B loop
                            let ab_text = match app.ab_loop {
                                None => app.t("Off", "关闭").to_owned(),
                                Some(ab) => match ab.b {
                                    Some(b) => format!(
                                        "{} – {}",
                                        format_duration(ab.a),
                                        format_duration(b)
                                    ),
                                    None => format!("A {}", format_duration(ab.a)),
                                },
                            };
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(app.t("A-B loop", "A-B 循环"))
                                            .size(12.0)
                                            .color(pal.text),
                                    );
                                    ui.label(
                                        RichText::new(ab_text)
                                            .font(FontId::monospace(10.5))
                                            .color(pal.muted),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let label = match app.ab_loop {
                                        None => app.t("Set A", "设 A"),
                                        Some(ab) if ab.b.is_none() => app.t("Set B", "设 B"),
                                        Some(_) => app.t("Clear", "清除"),
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(label)
                                                    .size(11.0)
                                                    .color(pal.accent),
                                            )
                                            .fill(pal.accent_soft)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(8.0)
                                            .min_size(Vec2::new(0.0, 26.0)),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        app.toggle_ab_loop();
                                    }
                                    if app.ab_loop.is_some()
                                        && widgets::ghost_button(ui, app.t("Reset", "清除"), None, &pal)
                                            .clicked()
                                    {
                                        app.clear_ab_loop();
                                    }
                                });
                            });
                            ui.add_space(2.0);

                            // Stop after this song
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Stop after this song", "本曲结束后停止"))
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let mut stop = app.stop_after_current;
                                    if widgets::toggle_switch(ui, &mut stop, &pal).clicked() {
                                        app.toggle_stop_after_current();
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            sep_line(ui, &pal);

                            // Sleep timer
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Sleep timer", "睡眠定时"))
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                if let Some(remaining) = app.sleep_remaining() {
                                    ui.label(
                                        RichText::new(format!("{}m", (remaining + 59) / 60))
                                            .size(10.5)
                                            .color(pal.accent),
                                    );
                                } else if let Some(left) = app.sleep_songs_left {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}",
                                            left,
                                            app.t("songs", "首后")
                                        ))
                                        .size(10.5)
                                        .color(pal.accent),
                                    );
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let active = app.sleep_deadline.is_some()
                                        || app.sleep_songs_left.is_some();
                                    if active
                                        && widgets::ghost_button(
                                            ui,
                                            app.t("Stop", "停止"),
                                            None,
                                            &pal,
                                        )
                                        .clicked()
                                    {
                                        app.stop_sleep_timer();
                                    }
                                });
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.spacing_mut().item_spacing.y = 5.0;
                                for m in [15_u32, 30, 45, 60] {
                                    if pop_chip(ui, &pal, &format!("{m}m"), false, true).clicked() {
                                        let wait = app.state.settings.sleep_wait_till_end;
                                        let fade = app.state.settings.sleep_fade;
                                        app.set_sleep_time(0, m, wait, fade);
                                    }
                                }
                                if pop_chip(ui, &pal, app.t("This track", "本曲后"), false, true).clicked() {
                                    let wait = app.state.settings.sleep_wait_till_end;
                                    let fade = app.state.settings.sleep_fade;
                                    app.set_sleep_songs(1, wait, fade);
                                }
                                if pop_chip(ui, &pal, app.t("Custom…", "自定义…"), false, true).clicked() {
                                    app.open_sleep_timer();
                                    app.tools_pop = false;
                                }
                            });
                            ui.add_space(4.0);
                            sep_line(ui, &pal);

                            // Lyrics offset inline controls
                            let key_opt = app.current_key.clone();
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Lyrics offset", "歌词偏移校准"))
                                        .size(12.0)
                                        .color(pal.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let off = key_opt
                                        .as_deref()
                                        .map(|k| app.lyrics_offset_for(k))
                                        .unwrap_or(0);
                                    ui.label(
                                        RichText::new(format!("{off:+} ms"))
                                            .font(FontId::monospace(11.0))
                                            .color(pal.accent),
                                    );
                                });
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.spacing_mut().item_spacing.y = 5.0;
                                for delta in [-500_i64, -100, 100, 500] {
                                    let label = if delta > 0 {
                                        format!("+{delta}")
                                    } else {
                                        format!("{delta}")
                                    };
                                    if pop_chip(ui, &pal, &label, false, key_opt.is_some()).clicked() {
                                        if let Some(key) = &key_opt {
                                            let cur = app.lyrics_offset_for(key);
                                            app.set_lyrics_offset(key, cur + delta);
                                        }
                                    }
                                }
                                if pop_chip(ui, &pal, app.t("Reset", "重置"), false, key_opt.is_some()).clicked()
                                {
                                    if let Some(key) = &key_opt {
                                        app.set_lyrics_offset(key, 0);
                                    }
                                }
                            });
                            ui.add_space(4.0);
                            sep_line(ui, &pal);

                            // Quick shortcuts to real modals
                            ui.label(
                                RichText::new(app.t("Library shortcuts", "快捷入口"))
                                    .size(11.0)
                                    .color(pal.muted)
                                    .strong(),
                            );
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.spacing_mut().item_spacing.y = 6.0;
                                let has_track = app.current_key.is_some();
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Save queue", "存为命名队列"),
                                    None,
                                    &pal,
                                )
                                .clicked()
                                {
                                    let keys = app
                                        .active_queue()
                                        .map(|q| q.songs.clone())
                                        .unwrap_or_default();
                                    app.modal = Some(Modal::NewQueue {
                                        name: String::new(),
                                        songs: keys,
                                    });
                                    app.tools_pop = false;
                                }
                                if has_track
                                    && widgets::ghost_button(
                                        ui,
                                        app.t("Add to playlist", "加入歌单"),
                                        None,
                                        &pal,
                                    )
                                    .clicked()
                                {
                                    if let Some(key) = app.current_key.clone() {
                                        app.open_add_to_playlist(vec![key]);
                                    }
                                    app.tools_pop = false;
                                }
                                if has_track
                                    && widgets::ghost_button(
                                        ui,
                                        app.t("Edit tags", "编辑标签"),
                                        None,
                                        &pal,
                                    )
                                    .clicked()
                                {
                                    if let Some(key) = app.current_key.clone() {
                                        open_tag_editor_for(app, &key);
                                    }
                                    app.tools_pop = false;
                                }
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Quark link", "夸克链接"),
                                    None,
                                    &pal,
                                )
                                .clicked()
                                {
                                    app.open_quark_link_modal("");
                                    app.tools_pop = false;
                                }
                                if has_track
                                    && widgets::ghost_button(
                                        ui,
                                        app.t("Delete song", "删除歌曲"),
                                        None,
                                        &pal,
                                    )
                                    .clicked()
                                {
                                    if let Some(key) = app.current_key.clone() {
                                        app.modal = Some(Modal::DeleteSong {
                                            key,
                                            delete_file: false,
                                        });
                                    }
                                    app.tools_pop = false;
                                }
                            });
                        });
                });
        });

    let rect = out.response.rect;
    if app.tools_pop {
        app.tools_pop_rect = Some(rect);
        if let Some(prev) = prev_rect {
            // Only after at least one frame with a recorded popover rect.
            let press = ctx.input(|i| {
                if i.pointer.primary_pressed() {
                    i.pointer.press_origin().or_else(|| i.pointer.interact_pos())
                } else {
                    None
                }
            });
            if let Some(pos) = press {
                let inside_pop = rect.contains(pos) || prev.contains(pos);
                let inside_anchor = app.tools_pop_anchor_rect.is_some_and(|r| r.contains(pos));
                if !inside_pop && !inside_anchor {
                    app.tools_pop = false;
                    app.tools_pop_rect = None;
                }
            }
        }
    } else {
        app.tools_pop_rect = None;
    }
}

/// Standalone lyrics-offset popover for surfaces that toggle `lyrics_offset_pop`.
pub(crate) fn r1_lyrics_offset_popover(
    app: &mut LiltApp,
    ctx: &egui::Context,
    palette: &Palette,
) {
    let seen_id = egui::Id::unique("r1_lyrics_offset_pop_seen");
    if !app.lyrics_offset_pop || app.modal.is_some() {
        if app.modal.is_some() {
            app.lyrics_offset_pop = false;
        }
        ctx.data_mut(|d| d.insert_temp(seen_id, false));
        app.lyrics_offset_pop_rect = None;
        return;
    }
    let already_shown_once =
        ctx.data(|d| d.get_temp::<bool>(seen_id)).unwrap_or(false);
    let pal = *palette;
    let screen = crate::ui::title_bar::content_rect(ctx);
    let anchor = app.lyrics_offset_pop_anchor;
    let pos = match anchor {
        Some(a) => {
            let left = (a.left()).clamp(screen.left() + 12.0, (screen.right() - 360.0).max(screen.left() + 12.0));
            egui::pos2(left, (a.top() - 8.0).max(screen.top() + 160.0))
        }
        None => egui::pos2(screen.left() + 32.0, screen.bottom() - 116.0),
    };
    let out = egui::Area::new(egui::Id::unique("r1_lyrics_offset_popover"))
        .order(egui::Order::Tooltip)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(pal.surface)
                .stroke(Stroke::new(1.0, pal.border_strong))
                .corner_radius(14.0)
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(320.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(app.t("Lyrics offset", "歌词偏移校准"))
                                .size(12.0)
                                .color(pal.text)
                                .strong(),
                        );
                        if icons::icon_button(
                            ui,
                            Icon::Close,
                            24.0,
                            pal.muted,
                            pal.surface_hi,
                            app.t("Close", "关闭"),
                        )
                        .clicked()
                        {
                            app.lyrics_offset_pop = false;
                        }
                    });
                    if let Some(key) = app.current_key.clone() {
                        ui.label(
                            RichText::new(format!("{:+} ms", app.lyrics_offset_for(&key)))
                                .font(FontId::monospace(12.0))
                                .color(pal.accent),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for delta in [-500_i64, -100, 100, 500] {
                                let label = if delta > 0 {
                                    format!("+{delta}")
                                } else {
                                    format!("{delta}")
                                };
                                if pop_chip(ui, &pal, &label, false, true).clicked() {
                                    let cur = app.lyrics_offset_for(&key);
                                    app.set_lyrics_offset(&key, cur + delta);
                                }
                            }
                            if pop_chip(ui, &pal, app.t("Reset", "重置"), false, true).clicked() {
                                app.set_lyrics_offset(&key, 0);
                            }
                        });
                    } else {
                        ui.label(
                            RichText::new(app.t("No song playing", "暂无播放歌曲"))
                                .size(11.0)
                                .color(pal.muted),
                        );
                    }
                });
        });
    if app.lyrics_offset_pop {
        app.lyrics_offset_pop_rect = Some(out.response.rect);
        ctx.data_mut(|d| d.insert_temp(seen_id, true));
        if already_shown_once {
            let rect = out.response.rect;
            let press = ctx.input(|i| {
                if i.pointer.primary_pressed() {
                    i.pointer.press_origin().or_else(|| i.pointer.interact_pos())
                } else {
                    None
                }
            });
            if let Some(pos) = press {
                let in_anchor = app.lyrics_offset_pop_anchor.is_some_and(|r| r.contains(pos));
                if !rect.contains(pos) && !in_anchor {
                    app.lyrics_offset_pop = false;
                    app.lyrics_offset_pop_rect = None;
                    ctx.data_mut(|d| d.insert_temp(seen_id, false));
                }
            }
        }
    } else {
        app.lyrics_offset_pop_rect = None;
    }
}
