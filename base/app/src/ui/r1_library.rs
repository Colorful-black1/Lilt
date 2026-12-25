//! R1 Library hub (10 capsule tabs) and Queues hub for PC.
//!
//! `Page::Library` routes here with `app.library_tab` (default `Songs`); the
//! `Page::Playlists` route also renders here with the `Playlists` capsule forced
//! so legacy env hooks (`LILT_PAGE=playlists`, `LILT_START_PAGE=playlists`) land
//! on the Playlists capsule and highlight sidebar `歌单`.
//!
//! Capsule click rule (kept deterministic):
//! - `歌单` capsule: `app.navigate(Page::Playlists)` + `library_tab = Playlists`
//!   (sidebar `歌单` selected).
//! - Any other capsule: `app.navigate(Page::Library)` + `library_tab = tab`
//!   (sidebar `曲库` selected).
//! `navigate` resets detail / folder_path / search / selection, so switching
//! capsules never leaves stale detail pages open behind a tab.
//!
//! Layout rule: header + capsules sit in normal vertical flow at the top of
//! `ui` (NO outer ScrollArea); each inner tab body reuses the real page body
//! functions whose tables/grids bound their own ScrollArea to
//! `ui.available_height()`.

use crate::app::{ConfirmAction, LiltApp, Modal, SongListKind};
use crate::i18n::tracks;
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, mix, with_alpha, Palette};
use crate::ui::{common, pages};
use crate::widgets;
use eframe::egui::{
    self, Align, FontId, Layout, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2,
};

const LIBRARY_CAPS: [(Page, &str, &str); 10] = [
    (Page::Songs, "Songs", "歌曲"),
    (Page::Albums, "Albums", "专辑"),
    (Page::Artists, "Artists", "艺术家"),
    (Page::Favorites, "Favorites", "我喜欢"),
    (Page::Playlists, "Playlists", "歌单"),
    (Page::Folders, "Folders", "文件夹"),
    (Page::Recent, "Recently added", "最近添加"),
    (Page::MostPlayed, "Top played", "排行榜"),
    (Page::History, "History", "历史"),
    (Page::Bookmarks, "Bookmarks", "书签"),
];

fn is_valid_library_tab(page: Page) -> bool {
    LIBRARY_CAPS.iter().any(|(p, _, _)| *p == page)
}

fn r1_capsule(ui: &mut Ui, palette: &Palette, text: &str, selected: bool) -> Response {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, palette.text);
    let width = galley.size().x + 26.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 31.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    let fill = if selected {
        palette.accent_soft
    } else if response.hovered() {
        palette.surface_hi
    } else {
        palette.surface
    };
    ui.painter().rect_filled(rect, 16.0, fill);
    ui.painter().rect_stroke(
        rect,
        16.0,
        Stroke::new(
            1.0,
            if selected {
                with_alpha(palette.accent, 90)
            } else {
                palette.border
            },
        ),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        if selected { palette.accent } else { palette.muted },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn library_hub_page_r1(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.page == Page::Playlists {
        app.library_tab = Page::Playlists;
    } else if !is_valid_library_tab(app.library_tab) {
        app.library_tab = Page::Songs;
    }
    let tab = if app.page == Page::Playlists {
        Page::Playlists
    } else {
        app.library_tab
    };

    // Song context for Play all / Shuffle on song-based tabs (real snapshot keys).
    let song_keys_for_play = match tab {
        Page::Songs => Some(
            app.song_list_snapshot(SongListKind::Songs, app.sort, app.sort_desc)
                .1
                .to_vec(),
        ),
        Page::Favorites => Some(
            app.song_list_snapshot(
                SongListKind::Favorites,
                app.favorite_sort,
                app.favorite_sort_desc,
            )
            .1
            .to_vec(),
        ),
        Page::Recent => Some(
            app.song_list_snapshot(SongListKind::Recent, SortMode::DateAdded, true)
                .1
                .to_vec(),
        ),
        Page::MostPlayed => Some(
            app.song_list_snapshot(SongListKind::Most, SortMode::Plays, true)
                .1
                .to_vec(),
        ),
        Page::History => Some(
            app.song_list_snapshot(SongListKind::History, SortMode::LastPlayed, true)
                .1
                .to_vec(),
        ),
        _ => None,
    };
    let folder_keys_for_play = if tab == Page::Folders {
        app.folder_path
            .as_ref()
            .map(|path| app.folder_song_keys(path))
    } else {
        None
    };

    // ---- Fixed page head ----
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(if tab == Page::Playlists {
                    "PLAYLISTS"
                } else {
                    "LILT LIBRARY"
                })
                .size(10.5)
                .color(palette.accent)
                .strong(),
            );
            ui.label(
                RichText::new(app.t("Library", "曲库"))
                    .font(display_font(28.0))
                    .color(palette.text)
                    .strong(),
            );
            ui.label(
                RichText::new(format!(
                    "{} · {} · {}",
                    crate::i18n::tracks(app.lang(), app.songs.len()),
                    crate::i18n::albums(app.lang(), app.albums.len()),
                    app.t("all data stays local", "全部数据本地")
                ))
                .size(12.0)
                .color(palette.muted),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if tab == Page::Folders {
                if widgets::ghost_button(
                    ui,
                    app.t("Add folder", "添加文件夹"),
                    Some(Icon::Plus),
                    palette,
                )
                .clicked()
                {
                    app.add_library_folder();
                }
            }
            if let Some(keys) = song_keys_for_play.or(folder_keys_for_play).filter(|k| !k.is_empty()) {
                let play_name = app.t("Library", "曲库").to_owned();
                if widgets::primary_button(ui, app.t("Play all", "全部播放"), Some(Icon::Play), palette)
                    .clicked()
                {
                    app.play_context(keys.clone(), 0, &play_name);
                }
                if widgets::ghost_button(ui, app.t("Shuffle", "随机"), Some(Icon::Shuffle), palette)
                    .clicked()
                {
                    app.play_shuffled_context(keys, &play_name);
                }
            }
        });
    });
    ui.add_space(12.0);

    // ---- Capsule filter bar ----
    let mut chosen_tab: Option<Page> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.spacing_mut().item_spacing.y = 8.0;
        for (page, en, zh) in LIBRARY_CAPS {
            let label = app.t(en, zh);
            if r1_capsule(ui, palette, label, tab == page).clicked() {
                chosen_tab = Some(page);
            }
        }
    });
    if let Some(target) = chosen_tab {
        if target == Page::Playlists {
            app.navigate(Page::Playlists);
            app.library_tab = Page::Playlists;
        } else {
            app.navigate(Page::Library);
            app.library_tab = target;
        }
    }
    ui.add_space(10.0);

    // ---- Inner body in remaining bounded height ----
    match tab {
        Page::Songs => pages::song_collection_page_impl(app, ui, palette, false, true),
        Page::Favorites => pages::song_collection_page_impl(app, ui, palette, true, true),
        Page::Albums => pages::albums_page_impl(app, ui, palette, true),
        Page::Artists => pages::artists_page_impl(app, ui, palette, true),
        Page::Playlists => pages::playlists_page_impl(app, ui, palette, true),
        Page::Folders => pages::folders_page_impl(app, ui, palette, true),
        Page::Recent => pages::played_page_impl(app, ui, palette, pages::PlayedKind::Recent, true),
        Page::MostPlayed => {
            pages::played_page_impl(app, ui, palette, pages::PlayedKind::Most, true)
        }
        Page::History => {
            pages::played_page_impl(app, ui, palette, pages::PlayedKind::History, true)
        }
        Page::Bookmarks => pages::bookmarks_page_impl(app, ui, palette, true),
        _ => pages::song_collection_page_impl(app, ui, palette, false, true),
    }
}

pub fn queues_hub_page_r1(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("NAMED QUEUES")
                    .size(10.5)
                    .color(palette.accent)
                    .strong(),
            );
            ui.label(
                RichText::new(app.t("Queues", "队列"))
                    .font(display_font(28.0))
                    .color(palette.text)
                    .strong(),
            );
            let conflict = match app.state.settings.queue_conflict {
                ConflictPolicy::Merge => app.t("merge", "合并"),
                ConflictPolicy::Replace => app.t("replace", "替换"),
            };
            let sub = if app.lang() == Language::Zh {
                format!("最多同时保存 20 个命名队列；同名策略：{conflict}")
            } else {
                format!("Up to 20 named queues side by side; conflict policy: {conflict}")
            };
            ui.label(RichText::new(sub).size(12.0).color(palette.muted));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::primary_button(ui, app.t("New queue", "新建队列"), Some(Icon::Plus), palette)
                .clicked()
            {
                app.new_queue_dialog();
            }
        });
    });
    ui.add_space(14.0);

    egui::ScrollArea::vertical()
        .id_salt("r1_queues_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Live queue banner card (queuesR1Pc).
            let queue_info = app
                .active_queue()
                .map(|q| (q.id, q.name.clone(), q.songs.clone(), q.songs.len()));
            let current_title = app
                .current_song()
                .map(|s| s.display_title().to_owned());
            common::card_frame(palette).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    let (icon_box, _) =
                        ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                    ui.painter().rect_filled(icon_box, 13.0, palette.accent_soft);
                    icons::paint(
                        ui.painter(),
                        Rect::from_center_size(icon_box.center(), Vec2::splat(22.0)),
                        Icon::Queue,
                        palette.accent,
                        1.5,
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(app.t("Current playback queue", "当前播放队列"))
                                    .size(13.5)
                                    .color(palette.text)
                                    .strong(),
                            );
                            if let Some((_, _, _, count)) = &queue_info {
                                let tag = format!(
                                    "{} {}",
                                    count,
                                    app.t("tracks", "首")
                                );
                                ui.label(
                                    RichText::new(tag)
                                        .size(10.5)
                                        .color(palette.accent),
                                );
                            }
                        });
                        ui.label(
                            RichText::new(match &current_title {
                                Some(title) => format!(
                                    "{} · {}",
                                    app.t("Playing", "正在播放"),
                                    title
                                ),
                                None => app.t("Idle", "空闲").to_owned(),
                            })
                            .size(12.0)
                            .color(palette.muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some((_, _, keys, _)) = &queue_info {
                            if widgets::primary_button(
                                ui,
                                app.t("Save as named queue", "存为命名队列"),
                                None,
                                palette,
                            )
                            .clicked()
                            {
                                app.modal = Some(Modal::NewQueue {
                                    name: String::new(),
                                    songs: keys.clone(),
                                });
                            }
                        }
                        if widgets::ghost_button(
                            ui,
                            app.t("Open queue tab", "在播放页查看"),
                            None,
                            palette,
                        )
                        .clicked()
                        {
                            app.open_listening_room();
                            app.room_view = RoomView::Queue;
                        }
                    });
                });
            });
            ui.add_space(16.0);

            let named_count = app.state.queues.len();
            ui.label(
                RichText::new(format!(
                    "{} ({}/20)",
                    app.t("Named queues", "命名队列"),
                    named_count
                ))
                .size(16.0)
                .color(palette.text)
                .strong(),
            );
            ui.add_space(10.0);

            if app.state.queues.is_empty() {
                widgets::empty_state(
                    ui,
                    Icon::Queue,
                    app.t("No queues yet", "还没有队列"),
                    app.t(
                        "Play an album, folder or playlist to start one.",
                        "播放专辑、文件夹或歌单即可创建。",
                    ),
                    palette,
                );
                return;
            }

            let queues: Vec<Queue> = app.state.queues.clone();
            let avail = ui.available_width();
            let columns = (avail / 260.0).floor().clamp(1.0, 4.0) as usize;
            let gap = 12.0_f32;
            let card_w = ((avail - gap * (columns - 1) as f32) / columns as f32).max(40.0);
            let card_h = 166.0_f32;
            let mut index = 0usize;
            while index < queues.len() {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for _ in 0..columns {
                        if index >= queues.len() {
                            break;
                        }
                        let queue = queues[index].clone();
                        let active = queue.id == app.state.active_queue;
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                ui.is_enabled(),
                                &queue.name,
                            )
                        });
                        let fill = if response.hovered() {
                            mix(palette.surface, palette.accent, 0.04)
                        } else {
                            palette.surface
                        };
                        ui.painter().rect_filled(rect, palette.radius_card, fill);
                        ui.painter().rect_stroke(
                            rect,
                            palette.radius_card,
                            Stroke::new(
                                if active { 1.5 } else { 1.0 },
                                if active { palette.accent } else { palette.border },
                            ),
                            StrokeKind::Inside,
                        );

                        // Card content lives in a child Ui so inner buttons and
                        // menus never advance the grid's outer layout cursor.
                        let inner = rect.shrink2(Vec2::new(14.0, 12.0));
                        let mut card_ui = ui.new_child(
                            UiBuilder::new()
                                .max_rect(inner)
                                .layout(Layout::top_down(Align::Min)),
                        );
                        card_ui.spacing_mut().item_spacing.y = 6.0;

                        let mut rename = false;
                        let mut delete = false;
                        let mut export = false;
                        let mut load_playlist = false;
                        card_ui.horizontal(|ui| {
                            let tag_label = if active {
                                app.t("Active", "当前使用")
                            } else {
                                app.t("Saved", "已保存")
                            };
                            let galley = ui.painter().layout_no_wrap(
                                tag_label.to_owned(),
                                FontId::proportional(10.0),
                                if active { palette.accent } else { palette.muted },
                            );
                            let (tag_rect, _) = ui.allocate_exact_size(
                                Vec2::new(galley.size().x + 14.0, 20.0),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                tag_rect,
                                6.0,
                                if active {
                                    palette.accent_soft
                                } else {
                                    palette.surface_hi
                                },
                            );
                            ui.painter().galley(
                                tag_rect.center() - galley.size() * 0.5,
                                galley,
                                if active { palette.accent } else { palette.muted },
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.menu_button(
                                    RichText::new("···")
                                        .size(13.0)
                                        .color(palette.muted),
                                    |ui| {
                                        ui.set_min_width(170.0);
                                        if ui.button(app.t("Rename queue", "重命名队列")).clicked() {
                                            rename = true;
                                            ui.close();
                                        }
                                        if ui.button(app.t("Export M3U", "导出 M3U")).clicked() {
                                            export = true;
                                            ui.close();
                                        }
                                        if ui.button(app.t("Load a playlist", "装载歌单")).clicked() {
                                            load_playlist = true;
                                            ui.close();
                                        }
                                        if ui.button(app.t("Delete queue", "删除队列")).clicked() {
                                            delete = true;
                                            ui.close();
                                        }
                                    },
                                );
                            });
                        });
                        card_ui.add(
                            egui::Label::new(
                                RichText::new(&queue.name)
                                    .size(13.5)
                                    .color(palette.text)
                                    .strong(),
                            )
                            .truncate(),
                        );
                        let pos_str = format_duration(queue.position);
                        card_ui.label(
                            RichText::new(format!(
                                "{} · {} {}",
                                tracks(app.lang(), queue.songs.len()),
                                app.t("resume", "续播"),
                                pos_str
                            ))
                            .size(11.0)
                            .color(palette.muted),
                        );
                        card_ui.add_space(2.0);
                        let mut resume = false;
                        card_ui.horizontal(|ui| {
                            if widgets::primary_button(
                                ui,
                                if active {
                                    app.t("Resume", "续播")
                                } else {
                                    app.t("Play", "播放")
                                },
                                Some(Icon::Play),
                                palette,
                            )
                            .clicked()
                            {
                                resume = true;
                            }
                            if widgets::ghost_button(ui, app.t("Load", "装载"), None, palette).clicked()
                            {
                                load_playlist = true;
                            }
                        });

                        if response.clicked() && !rename && !delete {
                            app.open_queue(queue.id);
                        }
                        if resume {
                            app.switch_queue(queue.id, true);
                        }
                        if rename {
                            app.modal = Some(Modal::RenameQueue {
                                id: queue.id,
                                name: queue.name.clone(),
                            });
                        }
                        if delete {
                            app.modal = Some(Modal::Confirm {
                                title: app.t("Delete queue?", "删除队列？").to_owned(),
                                body: app
                                    .t(
                                        "This only removes the queue, not your music.",
                                        "只会删除队列，不会删除音乐。",
                                    )
                                    .to_owned(),
                                action: ConfirmAction::DeleteQueue(queue.id),
                            });
                        }
                        if export {
                            app.export_queue_m3u(queue.id);
                        }
                        if load_playlist {
                            app.modal = Some(Modal::LoadQueueFromPlaylist { queue_id: queue.id });
                        }
                        index += 1;
                    }
                });
                ui.add_space(gap);
            }
            ui.add_space(16.0);
        });
}
