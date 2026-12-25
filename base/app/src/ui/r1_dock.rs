//! R1 right context dock (324 px): Now / Queue / Details tabs.

use crate::app::{LiltApp, Modal};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, FAVORITE_RED, Palette};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, FontId, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

fn tag_chip(ui: &mut Ui, palette: &Palette, text: &str, accent: bool) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(10.0),
        if accent { palette.accent } else { palette.muted },
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 14.0, 21.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        7.0,
        if accent { palette.accent_soft } else { palette.surface_hi },
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        if accent { palette.accent } else { palette.muted },
    );
}

fn kv_row(ui: &mut Ui, palette: &Palette, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(palette.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let avail = (ui.available_width() - 74.0).max(80.0);
            ui.allocate_ui_with_layout(
                Vec2::new(avail, 20.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(value).size(11.0).color(palette.text))
                            .truncate(),
                    );
                },
            );
        });
    });
    ui.add_space(4.0);
    widgets::divider(ui, palette);
    ui.add_space(4.0);
}

pub fn render(app: &mut LiltApp, ctx: &egui::Context, ui: &mut Ui, palette: &Palette) {
    ui.set_width(ui.available_width());
    let tab = app.context_dock_tab;

    // ---- Head segmented tabs + close ----
    let head = egui::Frame::NONE
        .inner_margin(Margin::symmetric(10, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let seg_labels = [
                    (app.t("Playing", "正在播放"), tab == ContextDockTab::Now),
                    (app.t("Queue", "队列"), tab == ContextDockTab::Queue),
                    (app.t("Details", "详情"), tab == ContextDockTab::Details),
                ];
                let mut next_tab = None;
                for (i, (label, selected)) in seg_labels.iter().enumerate() {
                    let fill = if *selected {
                        palette.accent_soft
                    } else {
                        palette.surface_hi
                    };
                    let r = ui.add(
                        egui::Button::new(
                            RichText::new(*label)
                                .size(11.5)
                                .color(if *selected { palette.accent } else { palette.muted }),
                        )
                        .fill(fill)
                        .stroke(Stroke::NONE)
                        .corner_radius(8.0)
                        .min_size(Vec2::new(0.0, 26.0)),
                    );
                    if r.clicked() {
                        next_tab = Some(match i {
                            0 => ContextDockTab::Now,
                            1 => ContextDockTab::Queue,
                            _ => ContextDockTab::Details,
                        });
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(
                        ui,
                        Icon::Close,
                        26.0,
                        palette.muted,
                        palette.surface_hi,
                        app.t("Close dock", "收起停靠栏"),
                    )
                    .clicked()
                    {
                        app.context_dock_open = false;
                        app.context_dock_force_open = false;
                    }
                });
                if let Some(t) = next_tab {
                    app.context_dock_tab = t;
                }
            });
        });
    ui.painter().line_segment(
        [
            egui::pos2(head.response.rect.left(), head.response.rect.bottom()),
            egui::pos2(head.response.rect.right(), head.response.rect.bottom()),
        ],
        Stroke::new(1.0, palette.border),
    );

    let salt = match app.context_dock_tab {
        ContextDockTab::Now => "now",
        ContextDockTab::Queue => "queue",
        ContextDockTab::Details => "details",
    };
    egui::ScrollArea::vertical()
        .id_salt(("r1_dock_body", salt))
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::NONE
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 6.0;
                    match app.context_dock_tab {
                        ContextDockTab::Now => now_tab(app, ctx, ui, palette),
                        ContextDockTab::Queue => queue_tab(app, ctx, ui, palette),
                        ContextDockTab::Details => details_tab(app, ui, palette),
                    }
                });
        });
}

fn now_tab(app: &mut LiltApp, ctx: &egui::Context, ui: &mut Ui, palette: &Palette) {
    let Some(song) = app.current_song().cloned() else {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("Nothing playing", "暂无播放"),
            app.t("Play a song to see details here.", "播放歌曲后在此查看详情。"),
            palette,
        );
        return;
    };
    let key = song.key.clone();

    // Cover (max ~248 px square, centered, radius_cover).
    let side = (ui.available_width() - 6.0).min(248.0);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(side, side + 8.0), Sense::hover());
    let art = Rect::from_center_size(
        egui::pos2(outer.center().x, outer.top() + side * 0.5),
        Vec2::splat(side),
    );
    let texture = app.load_cover_texture(ctx, &song);
    if let Some(tex) = &texture {
        ui.put(
            art,
            egui::Image::new(tex)
                .fit_to_exact_size(art.size())
                .corner_radius(palette.radius_cover),
        );
    } else {
        widgets::draw_cover(ui.painter(), art, &song.album, palette);
    }

    // Title + heart row.
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let heart_rect = Rect::from_center_size(
        egui::pos2(row_rect.right() - 16.0, row_rect.center().y),
        Vec2::splat(32.0),
    );
    let heart_resp = ui.interact(
        heart_rect,
        ui.scope_id().with("r1-dock-heart").with(&key),
        Sense::click(),
    );
    if heart_resp.hovered() {
        ui.painter()
            .circle_filled(heart_rect.center(), 15.0, palette.accent_soft);
    }
    widgets::paint_heart(
        ui.painter(),
        Rect::from_center_size(heart_rect.center(), Vec2::splat(20.0)),
        song.favorite,
        if song.favorite { FAVORITE_RED } else { palette.muted },
    );
    let title_clip = ui.painter().with_clip_rect(Rect::from_min_max(
        row_rect.min,
        egui::pos2(heart_rect.left() - 4.0, row_rect.bottom()),
    ));
    title_clip.text(
        egui::pos2(row_rect.left(), row_rect.center().y),
        Align2::LEFT_CENTER,
        song.display_title(),
        FontId::proportional(15.0),
        palette.text,
    );
    if heart_resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.toggle_favorite(&key);
    }

    ui.add(
        egui::Label::new(
            RichText::new(format!("{} · {}", song.display_artist(), song.display_album()))
                .size(12.0)
                .color(palette.muted),
        )
        .truncate(),
    );
    ui.add_space(2.0);

    let sr = song.sample_rate as f32 / 1000.0;
    let sr_text = if (sr - sr.round()).abs() < 0.05 {
        format!("{sr:.0} kHz")
    } else {
        format!("{sr:.1} kHz")
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        tag_chip(ui, palette, &song.format.to_uppercase(), true);
        tag_chip(ui, palette, &sr_text, false);
        if song.bitrate > 0 {
            tag_chip(ui, palette, &format!("{} kb/s", song.bitrate), false);
        }
    });

    // Lyric preview card (current + next line, real LRC lines + per-song offset).
    let lyrics = app.lyrics.clone();
    let offset_ms = app.lyrics_offset_for(&key);
    let adjusted_pos = crate::library::lyrics_position(app.position(), offset_ms);
    let (cur_l, next_l) = if let Some(lines) = &lyrics {
        let idx = lines
            .partition_point(|(time, _)| *time <= adjusted_pos + 0.1)
            .saturating_sub(1);
        let c = lines.get(idx).map(|l| l.1.trim()).unwrap_or("");
        let n = lines
            .iter()
            .skip(idx + 1)
            .map(|l| l.1.trim())
            .find(|s| !s.is_empty())
            .unwrap_or("");
        (
            if c.is_empty() {
                app.t("Listening to local audio", "正在播放本机音乐").to_owned()
            } else {
                c.to_owned()
            },
            n.to_owned(),
        )
    } else {
        (
            app.t("No synced lyrics", "暂无歌词").to_owned(),
            String::new(),
        )
    };
    let card_rect = Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(ui.available_width(), 66.0),
    );
    let (_, card_resp) = ui.allocate_exact_size(card_rect.size(), Sense::click());
    ui.painter()
        .rect_filled(card_rect, palette.radius_m, palette.bg);
    ui.painter().rect_filled(
        Rect::from_min_size(card_rect.min, Vec2::new(3.0, card_rect.height())),
        1.5,
        palette.accent,
    );
    let lclip = ui.painter().with_clip_rect(Rect::from_min_max(
        card_rect.min + Vec2::new(10.0, 4.0),
        card_rect.max - Vec2::new(8.0, 4.0),
    ));
    lclip.text(
        egui::pos2(card_rect.left() + 13.0, card_rect.top() + 21.0),
        Align2::LEFT_CENTER,
        cur_l,
        FontId::proportional(13.0),
        palette.text,
    );
    lclip.text(
        egui::pos2(card_rect.left() + 13.0, card_rect.top() + 45.0),
        Align2::LEFT_CENTER,
        if next_l.is_empty() {
            app.t(
                "Open Listening Room for full lyrics",
                "点击展开完整歌词",
            )
        } else {
            next_l.as_str()
        },
        FontId::proportional(11.0),
        palette.muted,
    );
    if card_resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.open_listening_room();
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if icons::icon_button(
            ui,
            Icon::PlaylistAdd,
            32.0,
            palette.muted,
            palette.accent_soft,
            app.t("Add to playlist", "加入歌单"),
        )
        .clicked()
        {
            app.open_add_to_playlist(vec![key.clone()]);
        }
        if icons::icon_button(
            ui,
            Icon::Bookmark,
            32.0,
            palette.muted,
            palette.accent_soft,
            app.t("Add bookmark", "添加书签"),
        )
        .clicked()
        {
            app.modal = Some(Modal::Bookmark {
                key: key.clone(),
                note: String::new(),
            });
        }
        if icons::icon_button(
            ui,
            Icon::Sliders,
            32.0,
            if app.state.settings.eq_enabled {
                palette.accent
            } else {
                palette.muted
            },
            palette.accent_soft,
            app.t("Equalizer", "均衡器"),
        )
        .clicked()
        {
            app.navigate(Page::Equalizer);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(app.t("Listening Room", "全窗播放"))
                            .size(11.5)
                            .color(palette.accent)
                            .strong(),
                    )
                    .fill(palette.accent_soft)
                    .stroke(Stroke::NONE)
                    .corner_radius(9.0)
                    .min_size(Vec2::new(86.0, 32.0)),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.open_listening_room();
            }
        });
    });
}

fn queue_tab(app: &mut LiltApp, ctx: &egui::Context, ui: &mut Ui, palette: &Palette) {
    let Some((queue_id, cur_index, keys)) = app
        .active_queue()
        .map(|q| (q.id, q.index, q.songs.clone()))
    else {
        widgets::empty_state(ui, Icon::Queue, app.t("No queue", "没有队列"), "", palette);
        if widgets::primary_button(ui, app.t("New queue", "新建队列"), Some(Icon::Plus), palette)
            .clicked()
        {
            app.new_queue_dialog();
        }
        return;
    };

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if app.lang() == Language::Zh {
                format!("队列中 {} 首", keys.len())
            } else {
                format!("{} tracks in queue", keys.len())
            })
            .size(11.5)
            .color(palette.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::text_button(ui, app.t("Save", "存为队列"), palette, true).clicked() {
                app.modal = Some(Modal::NewQueue {
                    name: String::new(),
                    songs: keys.clone(),
                });
            }
        });
    });
    ui.add_space(4.0);

    for (index, key) in keys.iter().enumerate() {
        let Some(song) = app.song_by_key(key).cloned() else {
            continue;
        };
        let texture = app.load_cover_texture(ctx, &song);
        let row_w = ui.available_width();
        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(row_w, 48.0), Sense::hover());
        let row_resp = ui.interact(
            row_rect,
            ui.scope_id()
                .with("r1-dock-qrow")
                .with(queue_id)
                .with(index),
            Sense::click(),
        );
        let close_rect = Rect::from_center_size(
            egui::pos2(row_rect.right() - 14.0, row_rect.center().y),
            Vec2::splat(26.0),
        );
        let close_resp = ui.interact(
            close_rect,
            ui.scope_id()
                .with("r1-dock-qclose")
                .with(queue_id)
                .with(index),
            Sense::click(),
        );

        let is_current = index == cur_index;
        if is_current {
            ui.painter()
                .rect_filled(row_rect, palette.radius_m, palette.accent_soft);
        } else if row_resp.hovered() {
            ui.painter()
                .rect_filled(row_rect, palette.radius_m, palette.surface_hi);
        }
        if close_resp.hovered() {
            ui.painter()
                .rect_filled(close_rect, 7.0, with_alpha_ui(palette.accent, 40));
        }

        let art = Rect::from_center_size(
            egui::pos2(row_rect.left() + 6.0 + 17.0, row_rect.center().y),
            Vec2::splat(34.0),
        );
        if let Some(tex) = &texture {
            ui.put(
                art,
                egui::Image::new(tex)
                    .fit_to_exact_size(art.size())
                    .corner_radius(8.0),
            );
        } else {
            widgets::draw_cover(ui.painter(), art, &song.album, palette);
        }
        let clip = ui.painter().with_clip_rect(Rect::from_min_max(
            egui::pos2(art.right() + 9.0, row_rect.top()),
            egui::pos2(close_rect.left() - 4.0, row_rect.bottom()),
        ));
        clip.text(
            egui::pos2(art.right() + 9.0, row_rect.top() + 17.0),
            Align2::LEFT_CENTER,
            song.display_title(),
            FontId::proportional(11.5),
            if is_current { palette.accent } else { palette.text },
        );
        clip.text(
            egui::pos2(art.right() + 9.0, row_rect.top() + 34.0),
            Align2::LEFT_CENTER,
            song.display_artist(),
            FontId::proportional(10.0),
            palette.muted,
        );
        icons::paint(
            ui.painter(),
            Rect::from_center_size(close_rect.center(), Vec2::splat(11.0)),
            Icon::Close,
            if close_resp.hovered() {
                palette.accent
            } else {
                palette.faint
            },
            1.3,
        );

        if close_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            app.remove_from_queue(queue_id, key);
            continue;
        }
        if row_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            app.switch_queue(queue_id, false);
            app.play_active_queue_at(index);
        }
    }

    ui.add_space(6.0);
    if widgets::ghost_button(
        ui,
        app.t("All named queues (20 max)", "全部命名队列 (最多 20)"),
        Some(Icon::Queue),
        palette,
    )
    .clicked()
    {
        app.navigate(Page::Queues);
    }
}

fn details_tab(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let Some(song) = app.current_song().cloned() else {
        widgets::empty_state(ui, Icon::Music, app.t("Nothing playing", "暂无播放"), "", palette);
        return;
    };
    let key = song.key.clone();
    ui.label(
        RichText::new(app.t("File & tags", "文件与标签"))
            .font(display_font(13.5))
            .color(palette.text)
            .strong(),
    );
    ui.add_space(4.0);
    kv_row(ui, palette, app.t("Title", "标题"), song.display_title());
    kv_row(ui, palette, app.t("Artist", "艺术家"), song.display_artist());
    kv_row(ui, palette, app.t("Album", "专辑"), song.display_album());
    let fmt = format!(
        "{} · {:.1} kHz · {} kb/s",
        song.format.to_uppercase(),
        song.sample_rate as f32 / 1000.0,
        song.bitrate
    );
    kv_row(ui, palette, app.t("Format", "格式"), &fmt);
    kv_row(
        ui,
        palette,
        app.t("Duration", "时长"),
        &format_duration(song.duration),
    );
    let lyric_src = if !song.lyrics_provider.is_empty() {
        song.lyrics_provider.clone()
    } else if song.lyrics_override.is_some() {
        app.t("Local / override", "本地歌词").to_owned()
    } else {
        app.t("None loaded", "未加载").to_owned()
    };
    kv_row(ui, palette, app.t("Lyrics", "歌词来源"), &lyric_src);

    ui.label(
        RichText::new(song.path.display().to_string())
            .size(9.5)
            .color(palette.faint),
    );
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        if widgets::ghost_button(ui, app.t("Edit tags", "编辑标签"), Some(Icon::Tag), palette).clicked()
        {
            app.selected.clear();
            app.selected.insert(key.clone());
            app.open_tag_editor();
            app.selected.clear();
        }
        if widgets::ghost_button(ui, app.t("Lyrics search", "歌词搜索"), None, palette).clicked() {
            app.open_lyrics_search(&key);
        }
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("Lyrics offset", "歌词偏移"))
                .size(12.0)
                .color(palette.text)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{:+} ms", app.lyrics_offset_for(&key)))
                    .font(FontId::monospace(11.0))
                    .color(palette.accent),
            );
        });
    });
    ui.horizontal_wrapped(|ui| {
        for delta in [-100_i64, -10, 10, 100] {
            let label = if delta > 0 {
                format!("+{delta}")
            } else {
                format!("{delta}")
            };
            if widgets::chip(ui, &label, false, palette).clicked() {
                let cur = app.lyrics_offset_for(&key);
                app.set_lyrics_offset(&key, cur + delta);
            }
        }
        if app.lyrics_offset_for(&key) != 0
            && widgets::chip(ui, app.t("Reset", "重置"), false, palette).clicked()
        {
            app.set_lyrics_offset(&key, 0);
        }
    });
}

fn with_alpha_ui(c: egui::Color32, a: u8) -> egui::Color32 {
    crate::theme::with_alpha(c, a)
}
