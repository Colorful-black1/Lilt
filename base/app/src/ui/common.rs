use crate::app::{AlbumEntry, LiltApp};
use crate::i18n::{tr, tracks};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, mix, with_alpha, Palette, FAVORITE_RED};
use crate::widgets::{self, ghost_button, primary_button};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

pub fn page_header(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    title: &str,
    subtitle: &str,
    actions: impl FnOnce(&mut LiltApp, &mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .font(display_font(30.0))
                    .color(palette.text),
            );
            if !subtitle.is_empty() {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(subtitle)
                        .font(FontId::proportional(12.5))
                        .color(palette.muted),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            actions(app, ui);
        });
    });
    ui.add_space(14.0);
}

pub fn breadcrumb(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let chain = app.breadcrumb();
    let mut target: Option<Option<std::path::PathBuf>> = None;
    ui.horizontal_wrapped(|ui| {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(ui.cursor().min + Vec2::new(8.0, 8.0), Vec2::splat(14.0)),
            Icon::Home,
            palette.muted,
            1.4,
        );
        ui.add_space(18.0);
        for (index, (name, path)) in chain.iter().enumerate() {
            if index > 0 {
                ui.label(RichText::new("/").size(11.0).color(palette.faint));
            }
            let selected = index + 1 == chain.len();
            if widgets::text_button(ui, name, palette, selected).clicked() {
                if index == 0 {
                    target = Some(None);
                } else {
                    target = Some(path.clone());
                }
            }
        }
    });
    if let Some(Some(path)) = target {
        app.open_folder(path);
    } else if let Some(None) = target {
        app.folder_path = None;
    }
    ui.add_space(6.0);
}

pub fn selection_bar(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.selected.is_empty() {
        return;
    }
    let count = app.selected.len();
    let mut clear = false;
    egui::Frame::NONE
        .fill(palette.accent_dim)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(12, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", count, app.t("selected", "项已选择")))
                        .size(12.0)
                        .color(palette.text),
                );
                ui.add_space(6.0);
                if ghost_button(ui, app.t("Play", "播放"), Some(Icon::Play), palette).clicked() {
                    let keys = app.selection_or_current();
                    if let Some(first) = keys.first().cloned() {
                        let index = app.songs.iter().position(|s| s.key == first).unwrap_or(0);
                        let name = app.t("Selection", "所选歌曲").to_owned();
                        app.play_context(keys, index, &name);
                    }
                }
                if ghost_button(ui, app.t("Queue", "队列"), Some(Icon::Queue), palette).clicked()
                {
                    let keys = app.selection_or_current();
                    app.add_to_active_queue(keys);
                }
                if ghost_button(ui, app.t("Playlist", "歌单"), Some(Icon::Plus), palette).clicked()
                {
                    let keys = app.selection_or_current();
                    app.open_add_to_playlist(keys);
                }
                if ghost_button(ui, app.t("Tags", "标签"), Some(Icon::Tag), palette).clicked() {
                    app.open_tag_editor();
                }
                if ghost_button(ui, app.t("Clear", "清除"), Some(Icon::Close), palette).clicked()
                {
                    clear = true;
                }
            });
        });
    if clear {
        app.selected.clear();
    }
    ui.add_space(8.0);
}

/// Row height of the shared song table. Virtualised lists must use the same
/// value so scroll offsets, the locate-current jump and the A-Z rail agree.
pub const SONG_ROW_HEIGHT: f32 = 46.0;

/// The initial the A-Z rail offers for a song under the active sort order.
/// Sorts that have no alphabetical meaning (duration, plays, dates, track
/// number) return `None`, which hides the rail instead of jumping to a title
/// position that does not match the visible order.
pub fn index_char_for(song: &Song, sort: SortMode) -> Option<char> {
    if sort == SortMode::Filename {
        let file_name = song
            .path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        return Some(chars_for_index(&file_name));
    }
    let basis = match sort {
        SortMode::Title => song.display_title(),
        SortMode::Artist => song.display_artist(),
        SortMode::Album => song.display_album(),
        _ => return None,
    };
    Some(chars_for_index(basis))
}

/// Whether the active sort order maps onto alphabet initials. The A-Z rail is
/// only shown when this is true, so its jump always lands on a row that is near
/// the clicked letter in the visible order.
pub fn sort_has_index(sort: SortMode) -> bool {
    matches!(
        sort,
        SortMode::Title | SortMode::Filename | SortMode::Artist | SortMode::Album
    )
}

/// Column geometry shared by the fixed header and the virtualised rows. Build
/// it once per list; both paint functions then use the same x positions.
#[derive(Clone, Copy)]
pub struct SongTable {
    width: f32,
    title_x: f32,
    album_w: f32,
    more_w: f32,
    quick_w: f32,
    duration_w: f32,
    plays_w: f32,
    album_x: f32,
    duration_x: f32,
    plays_x: f32,
    show_album: bool,
    show_plays: bool,
}

impl SongTable {
    pub fn new(ui: &Ui, show_album: bool, show_plays: bool) -> Self {
        let width = (ui.available_width() - 40.0).max(220.0);
        let title_x = 76.0;
        let show_album = show_album && width > 650.0;
        let album_w = if show_album { 200.0 } else { 0.0 };
        let more_w = 30.0;
        let quick_w = 29.0;
        let duration_w = 54.0;
        let plays_w = if show_plays { 64.0 } else { 0.0 };
        let album_x = width - more_w - quick_w - duration_w - album_w - plays_w - 12.0;
        let duration_x = width - more_w - quick_w - duration_w - 4.0;
        let plays_x = width - more_w - quick_w - duration_w - plays_w - 12.0;
        Self {
            width,
            title_x,
            album_w,
            more_w,
            quick_w,
            duration_w,
            plays_w,
            album_x,
            duration_x,
            plays_x,
            show_album,
            show_plays,
        }
    }

    /// Fixed column header, drawn outside the scrolling row region.
    pub fn header(&self, app: &LiltApp, ui: &mut Ui, palette: &Palette) {
        let (header_rect, _) = ui.allocate_exact_size(Vec2::new(self.width, 24.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            header_rect.left_center() + Vec2::new(self.title_x, 0.0),
            Align2::LEFT_CENTER,
            app.t("TITLE", "标题"),
            FontId::proportional(9.5),
            palette.faint,
        );
        if self.show_album {
            painter.text(
                egui::pos2(header_rect.left() + self.album_x, header_rect.center().y),
                Align2::LEFT_CENTER,
                app.t("ALBUM", "专辑"),
                FontId::proportional(9.5),
                palette.faint,
            );
        }
        if self.show_plays {
            painter.text(
                egui::pos2(header_rect.left() + self.plays_x, header_rect.center().y),
                Align2::RIGHT_CENTER,
                app.t("PLAYS", "播放"),
                FontId::proportional(9.5),
                palette.faint,
            );
        }
        painter.text(
            egui::pos2(
                header_rect.left() + self.duration_x + self.duration_w - 10.0,
                header_rect.center().y,
            ),
            Align2::RIGHT_CENTER,
            app.t("TIME", "时长"),
            FontId::proportional(9.5),
            palette.faint,
        );
        widgets::divider(ui, palette);
    }

    /// Draws only `range` of `indices`. The caller renders this inside
    /// `ScrollArea::show_rows`, so a large library only pays for visible rows.
    #[allow(clippy::too_many_arguments)]
    pub fn rows(
        &self,
        app: &mut LiltApp,
        ui: &mut Ui,
        palette: &Palette,
        indices: &[usize],
        range: std::ops::Range<usize>,
        context_name: &str,
        context_keys: &[String],
        playlist_id: Option<u64>,
        queue_id: Option<u64>,
        allow_reorder: bool,
        sort: SortMode,
    ) {
        let mut pending_actions: Vec<MenuAction> = Vec::new();
        let mut consume_scroll_to_current = false;
        let mut consume_jump_letter = false;
        for position in range {
            let Some(song_index) = indices.get(position).copied() else {
                continue;
            };
            let Some(song) = app.songs.get(song_index) else {
                continue;
            };
            let is_current = app.current_key.as_deref() == Some(song.key.as_str());
            let selected = app.selected.contains(&song.key);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(self.width, SONG_ROW_HEIGHT), Sense::click());
            let hovered = response.hovered();
            if is_current && app.scroll_to_current {
                ui.scroll_to_rect(rect, Some(Align::Center));
                consume_scroll_to_current = true;
            }
            if selected {
                ui.painter()
                    .rect_filled(rect, 7.0, mix(palette.bg, palette.accent, 0.14));
            } else if is_current {
                ui.painter()
                    .rect_filled(rect, 7.0, mix(palette.bg, palette.accent, 0.09));
            } else if hovered {
                ui.painter()
                    .rect_filled(rect, 7.0, mix(palette.bg, palette.text, 0.045));
            }

            if app.selection_mode {
                let check_rect = Rect::from_center_size(
                    egui::pos2(rect.left() + 16.0, rect.center().y),
                    Vec2::splat(16.0),
                );
                if selected {
                    ui.painter()
                        .rect_filled(check_rect, 5.0, palette.accent);
                    icons::paint(
                        ui.painter(),
                        check_rect.shrink(3.5),
                        Icon::Check,
                        palette.on_accent,
                        1.8,
                    );
                } else {
                    ui.painter().rect_stroke(
                        check_rect,
                        5.0,
                        Stroke::new(1.3, palette.border_strong),
                        StrokeKind::Inside,
                    );
                }
            }

            let cover_rect = Rect::from_center_size(
                egui::pos2(rect.left() + 54.0, rect.center().y),
                Vec2::splat(34.0),
            );
            if is_current {
                ui.painter()
                    .rect_filled(cover_rect.expand(2.0), 6.0, palette.accent);
            }
            widgets::draw_cover(ui.painter(), cover_rect, &song.album, palette);
            if is_current {
                let bars = Rect::from_min_size(
                    egui::pos2(cover_rect.left() + 4.0, cover_rect.bottom() - 10.0),
                    Vec2::new(14.0, 8.0),
                );
                for i in 0..3 {
                    let h = if app.playing {
                        4.0 + i as f32 * 1.7
                    } else {
                        3.0 + i as f32
                    };
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            egui::pos2(bars.left() + i as f32 * 4.0, bars.bottom() - h),
                            Vec2::new(2.0, h),
                        ),
                        1.0,
                        palette.on_accent,
                    );
                }
            }

            let title_rect = Rect::from_min_max(
                egui::pos2(rect.left() + self.title_x, rect.top() + 6.0),
                egui::pos2(rect.left() + self.album_x - 8.0, rect.bottom() - 4.0),
            );
            let clip = ui.painter().with_clip_rect(title_rect);
            clip.text(
                egui::pos2(title_rect.left(), title_rect.top() + 7.0),
                Align2::LEFT_CENTER,
                song.display_title(),
                FontId::proportional(12.5),
                if is_current {
                    palette.accent
                } else {
                    palette.text
                },
            );
            clip.text(
                egui::pos2(title_rect.left(), title_rect.bottom() - 7.0),
                Align2::LEFT_CENTER,
                format!(
                    "{}{}{}",
                    song.display_artist(),
                    if song.year.is_empty() { "" } else { "  ·  " },
                    song.year
                ),
                FontId::proportional(10.0),
                palette.faint,
            );
            if self.show_album {
                let album_rect = Rect::from_min_max(
                    egui::pos2(rect.left() + self.album_x, rect.top() + 6.0),
                    egui::pos2(
                        rect.left() + self.album_x + self.album_w - 12.0,
                        rect.bottom() - 4.0,
                    ),
                );
                let clip = ui.painter().with_clip_rect(album_rect);
                clip.text(
                    egui::pos2(album_rect.left(), album_rect.center().y),
                    Align2::LEFT_CENTER,
                    song.display_album(),
                    FontId::proportional(11.0),
                    palette.faint,
                );
            }
            if self.show_plays {
                ui.painter().text(
                    egui::pos2(rect.left() + self.plays_x, rect.center().y),
                    Align2::RIGHT_CENTER,
                    song.play_count.to_string(),
                    FontId::monospace(10.5),
                    palette.faint,
                );
            }
            ui.painter().text(
                egui::pos2(
                    rect.left() + self.duration_x + self.duration_w - 10.0,
                    rect.center().y,
                ),
                Align2::RIGHT_CENTER,
                format_duration(song.duration),
                FontId::monospace(10.5),
                palette.faint,
            );

            // R1 row tail: heart (FAVORITE_RED when liked) in the former quick
            // slot, then `···` more menu. Row-click exclusion below covers both.
            if !app.selection_mode {
                let heart_rect = Rect::from_center_size(
                    egui::pos2(
                        rect.right() - self.more_w - self.quick_w * 0.5,
                        rect.center().y,
                    ),
                    Vec2::splat(28.0),
                );
                let heart_id = ui
                    .scope_id()
                    .with("r1-row-heart")
                    .with(&song.key);
                let heart_response = ui.interact(heart_rect, heart_id, Sense::click());
                if heart_response.hovered() {
                    ui.painter().circle_filled(
                        heart_rect.center(),
                        14.0,
                        with_alpha(palette.accent, 22),
                    );
                }
                let heart_color = if song.favorite {
                    FAVORITE_RED
                } else if heart_response.hovered() {
                    palette.text
                } else {
                    palette.muted
                };
                widgets::paint_heart(
                    ui.painter(),
                    Rect::from_center_size(heart_rect.center(), Vec2::splat(17.0)),
                    song.favorite,
                    heart_color,
                );
                let heart_tip = if song.favorite {
                    app.t("Remove favorite", "取消收藏")
                } else {
                    app.t("Favorite", "收藏")
                };
                let heart_response = heart_response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(heart_tip);
                if heart_response.clicked() {
                    pending_actions.push(MenuAction::Favorite(song.key.clone()));
                }
            }

            // More menu
            let more_rect = Rect::from_center_size(
                egui::pos2(rect.right() - 17.0, rect.center().y),
                Vec2::splat(26.0),
            );
            let mut menu_action: Option<MenuAction> = None;
            ui.scope_builder(egui::UiBuilder::new().max_rect(more_rect), |ui| {
                ui.with_layout(
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        ui.menu_button(
                            RichText::new("···").size(14.0).color(palette.muted),
                            |ui| {
                                ui.set_min_width(190.0);
                                if ui.button(app.t("Play now", "立即播放")).clicked() {
                                    let index = context_keys
                                        .iter()
                                        .position(|k| k == &song.key)
                                        .unwrap_or(position);
                                    menu_action = Some(MenuAction::PlayNow(index));
                                    ui.close();
                                }
                                if ui.button(app.t("Play next", "下一首播放")).clicked() {
                                    menu_action = Some(MenuAction::PlayNext(song.key.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Add to queue", "加入队列")).clicked() {
                                    menu_action = Some(MenuAction::Queue(song.key.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Add to playlist", "加入歌单")).clicked() {
                                    menu_action = Some(MenuAction::Playlist(song.key.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Edit tags", "编辑标签")).clicked() {
                                    menu_action = Some(MenuAction::Tags(song.key.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Add bookmark", "添加书签")).clicked() {
                                    menu_action = Some(MenuAction::Bookmark(song.key.clone()));
                                    ui.close();
                                }
                                if ui
                                    .button(if song.favorite {
                                        app.t("Remove favorite", "取消收藏")
                                    } else {
                                        app.t("Favorite", "收藏")
                                    })
                                    .clicked()
                                {
                                    menu_action = Some(MenuAction::Favorite(song.key.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Go to album", "查看专辑")).clicked() {
                                    menu_action = Some(MenuAction::Album(song.album.clone()));
                                    ui.close();
                                }
                                if ui.button(app.t("Go to folder", "查看文件夹")).clicked() {
                                    menu_action =
                                        Some(MenuAction::Folder(song.folder().to_path_buf()));
                                    ui.close();
                                }
                                if let Some(id) = playlist_id {
                                    if ui
                                        .button(app.t("Remove from playlist", "从歌单移除"))
                                        .clicked()
                                    {
                                        menu_action =
                                            Some(MenuAction::RemovePlaylist(id, song.key.clone()));
                                        ui.close();
                                    }
                                }
                                if let Some(id) = queue_id {
                                    if ui
                                        .button(app.t("Remove from queue", "从队列移除"))
                                        .clicked()
                                    {
                                        menu_action =
                                            Some(MenuAction::RemoveQueue(id, song.key.clone()));
                                        ui.close();
                                    }
                                }
                                ui.separator();
                                if ui.button(app.t("Delete", "删除")).clicked() {
                                    menu_action = Some(MenuAction::DeleteSong(song.key.clone()));
                                    ui.close();
                                }
                                if allow_reorder {
                                    ui.separator();
                                    if ui.button(app.t("Move up", "上移")).clicked() {
                                        menu_action = Some(MenuAction::MoveUp(position));
                                        ui.close();
                                    }
                                    if ui.button(app.t("Move down", "下移")).clicked() {
                                        menu_action = Some(MenuAction::MoveDown(position));
                                        ui.close();
                                    }
                                }
                            },
                        );
                    },
                );
            });

            if let Some(action) = menu_action {
                pending_actions.push(action);
            }
            if response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if app.selection_mode {
                        pending_actions.push(MenuAction::ToggleSelect(song.key.clone()));
                    } else if pos.x > rect.right() - self.more_w - self.quick_w {
                        // Queue quick button and the more menu are handled above.
                    } else {
                        let index = context_keys
                            .iter()
                            .position(|k| k == &song.key)
                            .unwrap_or(position);
                        pending_actions.push(MenuAction::PlayNow(index));
                    }
                }
            }
            if let Some(letter) = app.jump_letter {
                if index_char_for(song, sort) == Some(letter) {
                    ui.scroll_to_rect(rect, Some(Align::TOP));
                    consume_jump_letter = true;
                }
            }
        }
        if consume_scroll_to_current {
            app.scroll_to_current = false;
        }
        if consume_jump_letter {
            app.jump_letter = None;
        }
        for action in pending_actions {
            apply_row_action(
                app,
                action,
                context_name,
                context_keys,
                playlist_id,
                queue_id,
            );
        }
    }
}

/// Resolves the one-shot "locate current song" / A-Z jump into a scroll offset
/// for a virtualised table. `show_rows` only paints visible rows, so scrolling
/// is expressed as an offset rather than waiting for the target row to appear.
pub fn song_table_jump_offset(
    app: &mut LiltApp,
    ui: &Ui,
    indices: &[usize],
    viewport_height: f32,
    sort: SortMode,
) -> Option<f32> {
    let row_step = SONG_ROW_HEIGHT + ui.spacing().item_spacing.y;
    let mut target = None;
    let mut align_top = false;
    if app.scroll_to_current {
        if let Some(key) = app.current_key.as_deref() {
            target = indices
                .iter()
                .position(|index| app.songs.get(*index).is_some_and(|song| song.key == key));
            if target.is_some() {
                app.scroll_to_current = false;
            }
        }
    }
    if target.is_none() {
        if let Some(letter) = app.jump_letter {
            target = indices.iter().position(|index| {
                app.songs
                    .get(*index)
                    .and_then(|song| index_char_for(song, sort))
                    == Some(letter)
            });
            if target.is_some() {
                app.jump_letter = None;
                align_top = true;
            }
        }
    }
    let row = target?;
    let row_top = row as f32 * row_step;
    let centered = (viewport_height - SONG_ROW_HEIGHT) * 0.5;
    let offset = if align_top {
        row_top
    } else {
        (row_top - centered.max(0.0)).max(0.0)
    };
    Some(offset.max(0.0))
}

/// Standard song list: fixed header plus a `show_rows` body. Every caller that
/// shows a long song list goes through this helper so no page falls back to
/// painting every row.
#[allow(clippy::too_many_arguments)]
pub fn song_table_list(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    indices: &[usize],
    context_name: &str,
    context_keys: &[String],
    show_album: bool,
    show_plays: bool,
    playlist_id: Option<u64>,
    queue_id: Option<u64>,
    allow_reorder: bool,
) {
    let sort = app.sort;
    song_table_list_with_sort(
        app,
        ui,
        palette,
        id_salt,
        indices,
        context_name,
        context_keys,
        show_album,
        show_plays,
        playlist_id,
        queue_id,
        allow_reorder,
        sort,
    );
}

/// Same table, but with an explicit sort for lists such as Favorites whose
/// A-Z rail and jump target follow their own order rather than the library's.
#[allow(clippy::too_many_arguments)]
pub fn song_table_list_with_sort(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    indices: &[usize],
    context_name: &str,
    context_keys: &[String],
    show_album: bool,
    show_plays: bool,
    playlist_id: Option<u64>,
    queue_id: Option<u64>,
    allow_reorder: bool,
    sort: SortMode,
) {
    if indices.is_empty() {
        return;
    }
    // Capture the list viewport and a stable id before the scroll area consumes
    // `id_salt`, so the floating action overlay can anchor to the bottom-right
    // of this list and remember its scroll state across frames.
    let viewport = ui.available_rect_before_wrap();
    let area_id = egui::Id::unique(&id_salt);
    let jump_top_id = area_id.with("fab-jump-top");
    let jump_top = ui
        .data_mut(|d| d.get_temp::<bool>(jump_top_id))
        .unwrap_or(false);

    let table = SongTable::new(ui, show_album, show_plays);
    table.header(app, ui, palette);
    let height = ui.available_height();
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .max_height(height)
        .auto_shrink([false, false]);
    if let Some(offset) = song_table_jump_offset(app, ui, indices, height, sort) {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    if jump_top {
        // The back-to-top FAB asked for the very top. Clear the one-shot flag
        // and force the offset for this frame; `vertical_scroll_offset` is
        // applied by the scroll area before it lays the rows out.
        ui.data_mut(|d| d.remove::<bool>(jump_top_id));
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    let out = scroll.show_rows(ui, SONG_ROW_HEIGHT, indices.len(), |ui, range| {
        table.rows(
            app,
            ui,
            palette,
            indices,
            range,
            context_name,
            context_keys,
            playlist_id,
            queue_id,
            allow_reorder,
            sort,
        );
    });
    // Draw the floating buttons after the rows so they paint on top. The offset
    // is the value the scroll area actually settled on this frame.
    song_list_fab_overlay(
        app,
        ui,
        palette,
        area_id,
        viewport,
        out.state.unclamped_offset().y,
    );
}

/// A round floating action button with a soft shadow and hover tint. `fade`
/// (0..=1) scales the whole control's alpha so the overlay can slide/fade in and
/// out; reduced motion simply snaps it.
fn floating_round_button(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    palette: &Palette,
    fade: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
    let fade = fade.clamp(0.0, 1.0);
    let fill = if response.hovered() {
        mix(palette.surface_hi, palette.text, 0.06)
    } else {
        palette.surface_hi
    };
    let alpha = (255.0 * fade) as u8;
    let painter = ui.painter();
    // Soft drop shadow: the same rounded plate nudged down, barely visible.
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 1.5)),
        18.0,
        with_alpha(Color32::BLACK, (26.0 * fade) as u8),
    );
    painter.rect_filled(rect, 18.0, with_alpha(fill, alpha));
    icons::paint(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(19.0)),
        icon,
        with_alpha(palette.text, alpha),
        1.7,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Floating "back to top" / "locate current song" pair anchored to the
/// bottom-right of a song-list viewport. Hidden until the list scrolls, then it
/// lingers for five seconds after the last scroll before fading out.
fn song_list_fab_overlay(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    area_id: egui::Id,
    viewport: Rect,
    offset_y: f32,
) {
    let now = ui.input(|i| i.time);
    let prev_offset_id = area_id.with("fab-last-offset");
    let last_scroll_id = area_id.with("fab-last-scroll");

    let prev_offset = ui.data_mut(|d| d.get_temp::<f32>(prev_offset_id));
    let mut last_scroll = ui
        .data_mut(|d| d.get_temp::<f64>(last_scroll_id))
        .unwrap_or(f64::NEG_INFINITY);

    let mut scrolled = match prev_offset {
        Some(previous) => (offset_y - previous).abs() > 0.5,
        None => false,
    };
    // Wheel input over the list also counts as scrolling, so the buttons appear
    // even when the list is already pinned at the top and cannot move.
    let wheel = ui.rect_contains_pointer(viewport)
        && ui.input(|i| i.smooth_scroll_delta.y != 0.0 || i.is_scrolling());
    if wheel {
        scrolled = true;
    }

    ui.data_mut(|d| d.insert_temp(prev_offset_id, offset_y));
    if scrolled {
        last_scroll = now;
        ui.data_mut(|d| d.insert_temp(last_scroll_id, now));
    }

    let visible = now - last_scroll <= 5.0;
    // Keep animating the fade-out and the 5s timer without busy repainting.
    if now - last_scroll <= 5.3 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    }

    let t = if crate::ui::motion::reduce_motion() {
        if visible {
            1.0
        } else {
            0.0
        }
    } else {
        ui.ctx()
            .animate_bool_with_time(area_id.with("fab-fade"), visible, 0.18)
    };
    if t <= 0.01 {
        return;
    }

    let show_top = offset_y > 2.0;
    let show_locate = app.current_song().is_some();
    if !show_top && !show_locate {
        return;
    }

    let diameter = 36.0;
    let gap = 8.0;
    let right_pad = 10.0;
    let bottom_pad = 12.0;
    let stack_min_y = viewport.bottom() - bottom_pad - 80.0;
    // Keep the buttons bottom-anchored: when the top button is absent the locate
    // button drops into the lower slot rather than floating too high.
    let both = show_top && show_locate;
    let (stack_h, shift) = if both {
        (diameter * 2.0 + gap, 0.0)
    } else {
        // A lone button drops into the lower slot so the pair stays anchored to
        // the bottom instead of floating higher when only one is visible.
        (diameter, diameter + gap)
    };
    let stack_rect = Rect::from_min_size(
        egui::pos2(viewport.right() - right_pad - diameter, stack_min_y + shift),
        Vec2::new(diameter, stack_h),
    );
    // Small upward slide paired with the fade.
    let stack_rect = stack_rect.translate(Vec2::new(0.0, (1.0 - t) * 6.0));

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(stack_rect)
            .layout(Layout::top_down(Align::Center)),
    );
    child.set_clip_rect(stack_rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.y = gap;

    if show_top {
        let response = floating_round_button(
            &mut child,
            Icon::ToTop,
            app.t("Back to top", "置顶"),
            palette,
            t,
        );
        if response.clicked() {
            ui.data_mut(|d| d.insert_temp(area_id.with("fab-jump-top"), true));
        }
    }
    if show_locate {
        let response = floating_round_button(
            &mut child,
            Icon::Locate,
            app.t("Locate current song", "定位当前歌曲"),
            palette,
            t,
        );
        if response.clicked() {
            // One-shot flag consumed by `song_table_jump_offset` next frame; we
            // only scroll within this list rather than navigating pages.
            app.scroll_to_current = true;
        }
    }
}

/// Non-virtualised variant for short, bounded lists that live inside a page's
/// own scroll region (the search results cap at twelve songs). It still uses
/// the split header/rows API, so the row painter is the single implementation.
#[allow(clippy::too_many_arguments)]
pub fn song_table_inline(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    indices: &[usize],
    context_name: &str,
    context_keys: &[String],
    show_album: bool,
    show_plays: bool,
    playlist_id: Option<u64>,
    queue_id: Option<u64>,
    allow_reorder: bool,
) {
    if indices.is_empty() {
        return;
    }
    let table = SongTable::new(ui, show_album, show_plays);
    table.header(app, ui, palette);
    let sort = app.sort;
    table.rows(
        app,
        ui,
        palette,
        indices,
        0..indices.len(),
        context_name,
        context_keys,
        playlist_id,
        queue_id,
        allow_reorder,
        sort,
    );
}

enum MenuAction {
    PlayNow(usize),
    PlayNext(String),
    DeleteSong(String),
    Queue(String),
    Playlist(String),
    Tags(String),
    Bookmark(String),
    Favorite(String),
    Album(String),
    Folder(std::path::PathBuf),
    RemovePlaylist(u64, String),
    RemoveQueue(u64, String),
    MoveUp(usize),
    MoveDown(usize),
    ToggleSelect(String),
}

fn apply_row_action(
    app: &mut LiltApp,
    action: MenuAction,
    context_name: &str,
    context_keys: &[String],
    playlist_id: Option<u64>,
    queue_id: Option<u64>,
) {
    match action {
        MenuAction::PlayNow(index) => {
            app.play_context(context_keys.to_vec(), index, context_name);
        }
        MenuAction::PlayNext(key) => {
            app.play_next(&key);
        }
        MenuAction::DeleteSong(key) => {
            app.modal = Some(crate::app::Modal::DeleteSong {
                key,
                delete_file: false,
            });
        }
        MenuAction::Queue(key) => {
            app.add_to_active_queue(vec![key]);
        }
        MenuAction::Playlist(key) => {
            app.open_add_to_playlist(vec![key]);
        }
        MenuAction::Tags(key) => {
            app.selected.clear();
            app.selected.insert(key);
            app.open_tag_editor();
        }
        MenuAction::Bookmark(key) => {
            app.modal = Some(crate::app::Modal::Bookmark {
                key,
                note: String::new(),
            });
        }
        MenuAction::Favorite(key) => app.toggle_favorite(&key),
        MenuAction::Album(name) => {
            app.page = Page::Albums;
            app.open_album(name);
        }
        MenuAction::Folder(path) => app.open_folder(path),
        MenuAction::RemovePlaylist(id, key) => app.remove_from_playlist(id, &key),
        MenuAction::RemoveQueue(id, key) => app.remove_from_queue(id, &key),
        MenuAction::MoveUp(position) => {
            if let Some(id) = playlist_id {
                if position > 0 {
                    app.move_in_playlist(id, position, position - 1);
                }
            }
            if let Some(id) = queue_id {
                if position > 0 {
                    app.move_in_queue(id, position, position - 1);
                }
            }
        }
        MenuAction::MoveDown(position) => {
            if let Some(id) = playlist_id {
                app.move_in_playlist(id, position, position + 1);
            }
            if let Some(id) = queue_id {
                app.move_in_queue(id, position, position + 1);
            }
        }
        MenuAction::ToggleSelect(key) => app.toggle_selected(&key),
    }
}

pub fn album_grid(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, indices: &[usize]) {
    if indices.is_empty() {
        return;
    }
    let mut clicked_album: Option<String> = None;
    let available = ui.available_width();
    let columns = if available > 840.0 {
        4
    } else if available > 600.0 {
        3
    } else {
        2
    };
    let gap = 14.0;
    let card_w = ((available - gap * (columns - 1) as f32) / columns as f32).max(110.0);
    let mut index = 0;
    while index < indices.len() {
        ui.horizontal(|ui| {
            for _ in 0..columns {
                if index >= indices.len() {
                    break;
                }
                let Some(album) = indices.get(index).and_then(|slot| app.albums.get(*slot)) else {
                    index += 1;
                    continue;
                };
                let card_h = card_w + 48.0;
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(
                        rect.expand(3.0),
                        12.0,
                        with_alpha(palette.accent, 12),
                    );
                }
                // A card is one big target; 2 % shrink on press is the only
                // in-place acknowledgement it can give while the page stays put.
                let press = if crate::ui::motion::reduce_motion() {
                    0.0
                } else {
                    ui.ctx().animate_bool_with_time(
                        response.id.with("album-press"),
                        response.is_pointer_button_down_on(),
                        crate::ui::motion::PRESS_SECONDS,
                    )
                };
                let rect =
                    Rect::from_center_size(rect.center(), rect.size() * (1.0 - press * 0.02));
                let art = Rect::from_min_size(rect.min, Vec2::splat(card_w));
                widgets::draw_cover(ui.painter(), art, &album.name, palette);
                let clip = ui.painter().with_clip_rect(Rect::from_min_size(
                    egui::pos2(rect.left(), rect.top() + card_w + 2.0),
                    Vec2::new(card_w, 44.0),
                ));
                clip.text(
                    egui::pos2(rect.left(), rect.top() + card_w + 15.0),
                    Align2::LEFT_CENTER,
                    &album.name,
                    FontId::proportional(12.5),
                    palette.text,
                );
                clip.text(
                    egui::pos2(rect.left(), rect.top() + card_w + 32.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{}  ·  {}",
                        album.artist,
                        tracks(app.lang(), album.songs.len())
                    ),
                    FontId::proportional(10.5),
                    palette.muted,
                );
                if response.clicked() {
                    clicked_album = Some(album.name.clone());
                }
                ui.add_space(gap);
                index += 1;
            }
        });
        ui.add_space(gap);
    }
    if let Some(name) = clicked_album {
        app.page = Page::Albums;
        app.open_album(name);
    }
}

pub fn album_detail(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, name: &str) {
    let Some(album) = app
        .albums
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(name))
        .cloned()
    else {
        widgets::empty_state(ui, Icon::Disc, "Album not found", "", palette);
        return;
    };
    let keys: Vec<String> = album
        .songs
        .iter()
        .filter_map(|i| app.songs.get(*i).map(|s| s.key.clone()))
        .collect();
    let mut back = false;
    ui.horizontal(|ui| {
        if icons::icon_button(
            ui,
            Icon::ChevronLeft,
            30.0,
            palette.muted,
            palette.surface_hi,
            app.t("Back", "返回"),
        )
        .clicked()
        {
            back = true;
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(app.t("Albums", "专辑"))
                .size(11.0)
                .color(palette.faint),
        );
    });
    if back {
        app.go_back();
        return;
    }
    ui.add_space(4.0);
    let first_song = album
        .songs
        .first()
        .and_then(|i| app.songs.get(*i))
        .cloned();
    let cover_tex = first_song
        .as_ref()
        .and_then(|song| app.load_cover_texture(ui.ctx(), song));
    let size = (ui.available_width() * 0.18).clamp(96.0, 136.0);
    r1_hero_container(ui, palette, &album.name, |ui| {
        ui.horizontal_wrapped(|ui| {
            let (cover_rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            if let Some(texture) = &cover_tex {
                ui.put(
                    cover_rect,
                    egui::Image::new(texture)
                        .fit_to_exact_size(cover_rect.size())
                        .corner_radius(palette.radius_cover),
                );
            } else {
                widgets::draw_cover(ui.painter(), cover_rect, &album.name, palette);
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_min_width((ui.available_width() - 30.0).min(360.0).max(200.0));
                ui.label(
                    RichText::new(app.t("ALBUM", "专辑"))
                        .size(10.5)
                        .color(palette.accent)
                        .strong(),
                );
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&album.name)
                            .font(display_font(28.0))
                            .color(palette.text)
                            .strong(),
                    )
                    .truncate(),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{}  ·  {}  ·  {}",
                        album.artist,
                        tracks(app.lang(), album.songs.len()),
                        crate::i18n::total_duration(app.lang(), album.duration)
                    ))
                    .size(12.5)
                    .color(palette.muted),
                );
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(
                        ui,
                        app.t("Play album", "播放专辑"),
                        Some(Icon::Play),
                        palette,
                    )
                    .clicked()
                    {
                        let name = album.name.clone();
                        app.play_context(keys.clone(), 0, &name);
                    }
                    if ghost_button(ui, app.t("Shuffle", "随机"), Some(Icon::Shuffle), palette)
                        .clicked()
                    {
                        let name = album.name.clone();
                        app.play_shuffled_context(keys.clone(), &name);
                    }
                    if ghost_button(ui, app.t("Queue", "队列"), Some(Icon::Queue), palette).clicked()
                    {
                        app.add_to_active_queue(keys.clone());
                    }
                });
            });
        });
    });
    if keys.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("No tracks here", "这里没有歌曲"),
            app.t("Add a folder in Settings.", "请在设置中添加文件夹。"),
            palette,
        );
    } else {
        song_table_list(
            app,
            ui,
            palette,
            "album_detail_scroll",
            &album.songs,
            &album.name,
            &keys,
            false,
            false,
            None,
            None,
            false,
        );
    }
}

pub fn artist_list(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.artists.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("No artists yet", "还没有艺术家"),
            app.t("Your artists appear after a scan.", "扫描后会显示艺术家。"),
            palette,
        );
        return;
    }
    let mut clicked_artist: Option<String> = None;
    let artist_count = app.artists.len();
    egui::ScrollArea::vertical()
        .id_salt("artists_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show_rows(ui, 62.0, artist_count, |ui, range| {
            for index in range {
                let artist = &app.artists[index];
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 9.0, palette.surface_hi);
                }
                let avatar = Rect::from_center_size(
                    egui::pos2(rect.left() + 28.0, rect.center().y),
                    Vec2::splat(40.0),
                );
                ui.painter()
                    .circle_filled(avatar.center(), 20.0, with_alpha(palette.accent, 26));
                ui.painter().text(
                    avatar.center(),
                    Align2::CENTER_CENTER,
                    initials(&artist.name),
                    FontId::proportional(14.0),
                    palette.accent,
                );
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 58.0, rect.top() + 8.0),
                    egui::pos2(rect.right() - 40.0, rect.bottom() - 4.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 58.0, rect.top() + 22.0),
                    Align2::LEFT_CENTER,
                    &artist.name,
                    FontId::proportional(14.0),
                    palette.text,
                );
                clip.text(
                    egui::pos2(rect.left() + 58.0, rect.top() + 41.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{}  ·  {}",
                        crate::i18n::albums(app.lang(), artist.album_count),
                        tracks(app.lang(), artist.songs.len())
                    ),
                    FontId::proportional(10.5),
                    palette.muted,
                );
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(rect.right() - 20.0, rect.center().y),
                        Vec2::splat(13.0),
                    ),
                    Icon::ChevronRight,
                    palette.faint,
                    1.4,
                );
                if response.clicked() {
                    clicked_artist = Some(artist.name.clone());
                }
                widgets::divider(ui, palette);
            }
        });
    if let Some(name) = clicked_artist {
        app.page = Page::Artists;
        app.open_artist(name);
    }
}

pub fn artist_detail(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, name: &str) {
    let Some(artist) = app
        .artists
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(name))
        .cloned()
    else {
        widgets::empty_state(ui, Icon::Music, "Artist not found", "", palette);
        return;
    };
    let keys: Vec<String> = artist
        .songs
        .iter()
        .filter_map(|i| app.songs.get(*i).map(|s| s.key.clone()))
        .collect();
    let mut back = false;
    ui.horizontal(|ui| {
        if icons::icon_button(
            ui,
            Icon::ChevronLeft,
            30.0,
            palette.muted,
            palette.surface_hi,
            app.t("Back", "返回"),
        )
        .clicked()
        {
            back = true;
        }
        ui.label(
            RichText::new(app.t("Artists", "艺术家"))
                .size(11.0)
                .color(palette.faint),
        );
    });
    if back {
        app.go_back();
        return;
    }
    ui.add_space(4.0);
    r1_hero_container(ui, palette, &artist.name, |ui| {
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 48.0, palette.accent_soft);
            ui.painter().circle_stroke(
                rect.center(),
                48.0,
                Stroke::new(1.5, with_alpha(palette.accent, 110)),
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                initials(&artist.name),
                display_font(32.0),
                palette.accent,
            );
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_min_width((ui.available_width() - 30.0).min(360.0).max(200.0));
                ui.label(
                    RichText::new(app.t("ARTIST", "艺术家"))
                        .size(10.5)
                        .color(palette.accent)
                        .strong(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(&artist.name)
                            .font(display_font(28.0))
                            .color(palette.text)
                            .strong(),
                    )
                    .truncate(),
                );
                ui.label(
                    RichText::new(format!(
                        "{}  ·  {}",
                        crate::i18n::albums(app.lang(), artist.album_count),
                        tracks(app.lang(), artist.songs.len())
                    ))
                    .size(12.5)
                    .color(palette.muted),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(
                        ui,
                        app.t("Play artist", "播放艺术家"),
                        Some(Icon::Play),
                        palette,
                    )
                    .clicked()
                    {
                        let name = artist.name.clone();
                        app.play_context(keys.clone(), 0, &name);
                    }
                    if ghost_button(ui, app.t("Shuffle", "随机"), Some(Icon::Shuffle), palette)
                        .clicked()
                    {
                        let name = artist.name.clone();
                        app.play_shuffled_context(keys.clone(), &name);
                    }
                });
            });
        });
    });
    let album_names: Vec<String> = {
        let mut names: Vec<String> = Vec::new();
        for index in &artist.songs {
            if let Some(song) = app.songs.get(*index) {
                if !names.contains(&song.album) {
                    names.push(song.album.clone());
                }
            }
        }
        names
    };
    for album_name in album_names {
        ui.label(
            RichText::new(album_name.clone())
                .font(display_font(16.0))
                .color(palette.text),
        );
        let album_indices: Vec<usize> = app
            .albums
            .iter()
            .position(|a| a.name == album_name)
            .map(|i| vec![i])
            .unwrap_or_default();
        album_grid(app, ui, palette, &album_indices);
    }
    song_table_list(
        app,
        ui,
        palette,
        "artist_detail_scroll",
        &artist.songs,
        &artist.name,
        &keys,
        false,
        false,
        None,
        None,
        false,
    );
}

pub fn playlist_grid(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.state.playlists.is_empty() {
        widgets::empty_state(
            ui,
            Icon::List,
            app.t("No playlists yet", "还没有歌单"),
            app.t(
                "Make one for a mood, a trip, or a favourite set.",
                "按心情或场景创建一个歌单。",
            ),
            palette,
        );
        return;
    }
    let available = ui.available_width();
    let columns = if available > 840.0 {
        3
    } else if available > 560.0 {
        2
    } else {
        1
    };
    let gap = 14.0;
    let card_w = ((available - gap * (columns - 1) as f32) / columns as f32).max(200.0);
    let mut index = 0;
    let mut clicked_playlist: Option<u64> = None;
    let playlists = &app.state.playlists;
    while index < playlists.len() {
        ui.horizontal(|ui| {
            for _ in 0..columns {
                if index >= playlists.len() {
                    break;
                }
                let playlist = &playlists[index];
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(card_w, 84.0), Sense::click());
                ui.painter().rect_filled(rect, 11.0, palette.surface);
                ui.painter().rect_stroke(
                    rect,
                    11.0,
                    Stroke::new(
                        1.0,
                        if response.hovered() {
                            palette.border_strong
                        } else {
                            palette.border
                        },
                    ),
                    StrokeKind::Inside,
                );
                if response.hovered() {
                    ui.painter()
                        .rect_filled(rect, 11.0, with_alpha(palette.accent, 8));
                }
                let art = Rect::from_min_size(
                    egui::pos2(rect.left() + 10.0, rect.center().y - 28.0),
                    Vec2::splat(56.0),
                );
                let seeds: Vec<String> = playlist
                    .songs
                    .iter()
                    .take(4)
                    .filter_map(|key| app.song_by_key(key).map(|s| s.album.clone()))
                    .collect();
                if seeds.is_empty() {
                    widgets::draw_cover(ui.painter(), art, &playlist.name, palette);
                } else {
                    for (i, seed) in seeds.iter().enumerate() {
                        let size = 27.0;
                        let sub = Rect::from_min_size(
                            egui::pos2(
                                art.left() + if i % 2 == 0 { 0.0 } else { 28.0 },
                                art.top() + if i < 2 { 0.0 } else { 28.0 },
                            ),
                            Vec2::splat(size),
                        );
                        widgets::draw_cover(ui.painter(), sub, seed, palette);
                    }
                }
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 78.0, rect.top() + 12.0),
                    egui::pos2(rect.right() - 16.0, rect.bottom() - 8.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 78.0, rect.top() + 28.0),
                    Align2::LEFT_CENTER,
                    &playlist.name,
                    FontId::proportional(13.5),
                    palette.text,
                );
                clip.text(
                    egui::pos2(rect.left() + 78.0, rect.top() + 48.0),
                    Align2::LEFT_CENTER,
                    tracks(app.lang(), playlist.songs.len()),
                    FontId::proportional(10.5),
                    palette.muted,
                );
                if response.clicked() {
                    clicked_playlist = Some(playlist.id);
                }
                ui.add_space(gap);
                index += 1;
            }
        });
        ui.add_space(gap);
    }
    if let Some(id) = clicked_playlist {
        app.open_playlist(id);
        app.page = Page::Playlists;
    }
}

pub fn folder_grid(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    paths: &[std::path::PathBuf],
) {
    if paths.is_empty() {
        return;
    }
    let available = ui.available_width();
    let columns = if available > 900.0 {
        3
    } else if available > 560.0 {
        2
    } else {
        1
    };
    let gap = 12.0;
    let card_w = ((available - gap * (columns - 1) as f32) / columns as f32).max(210.0);
    let mut index = 0;
    let mut clicked_folder: Option<std::path::PathBuf> = None;
    while index < paths.len() {
        ui.horizontal(|ui| {
            for _ in 0..columns {
                if index >= paths.len() {
                    break;
                }
                let path = &paths[index];
                let info = app.folders.get(path);
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                let count = info.map(|i| i.total_songs).unwrap_or(0);
                let duration = info.map(|i| i.total_duration).unwrap_or(0.0);
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(card_w, 78.0), Sense::click());
                let hovered = response.hovered();
                ui.painter().rect_filled(
                    rect,
                    12.0,
                    if hovered {
                        palette.surface_hi
                    } else {
                        palette.surface
                    },
                );
                ui.painter().rect_stroke(
                    rect,
                    12.0,
                    Stroke::new(
                        1.0,
                        if hovered {
                            palette.border_strong
                        } else {
                            palette.border
                        },
                    ),
                    StrokeKind::Inside,
                );
                let art = Rect::from_min_size(
                    egui::pos2(rect.left() + 12.0, rect.center().y - 24.0),
                    Vec2::splat(48.0),
                );
                widgets::draw_cover(ui.painter(), art, &name, palette);
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(art.center(), Vec2::splat(19.0)),
                    Icon::Folder,
                    with_alpha(palette.text, 190),
                    1.5,
                );
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 72.0, rect.top() + 8.0),
                    egui::pos2(rect.right() - 28.0, rect.bottom() - 6.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 72.0, rect.top() + 26.0),
                    Align2::LEFT_CENTER,
                    &name,
                    FontId::proportional(13.5),
                    palette.text,
                );
                clip.text(
                    egui::pos2(rect.left() + 72.0, rect.top() + 45.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{}  ·  {}",
                        tracks(app.lang(), count),
                        crate::i18n::total_duration(app.lang(), duration)
                    ),
                    FontId::proportional(10.5),
                    palette.muted,
                );
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(rect.right() - 20.0, rect.center().y),
                        Vec2::splat(13.0),
                    ),
                    Icon::ChevronRight,
                    palette.faint,
                    1.4,
                );
                if response.clicked() {
                    clicked_folder = Some(path.clone());
                }
                ui.add_space(gap);
                index += 1;
            }
        });
        ui.add_space(gap);
    }
    if let Some(path) = clicked_folder {
        app.open_folder(path);
    }
}

pub fn segmented(ui: &mut Ui, palette: &Palette, labels: &[(&str, bool)]) -> Option<usize> {
    let mut clicked = None;
    egui::Frame::NONE
        .fill(palette.surface_hi)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            // Force left-to-right placement: callers inside `right_to_left` control
            // slots must still render segments in declared order (leftmost first).
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (index, (label, selected)) in labels.iter().enumerate() {
                    // The selected segment keeps its plate; the others use the
                    // shared text button so they finally answer hover.
                    let response = if *selected {
                        ui.add(
                            egui::Button::new(RichText::new(*label).size(12.0).color(palette.text))
                                .fill(palette.surface)
                                .stroke(Stroke::new(1.0, palette.border))
                                .corner_radius(8.0)
                                .min_size(Vec2::new(0.0, 26.0)),
                        )
                    } else {
                        widgets::text_button(ui, label, palette, false)
                    };
                    if response.clicked() {
                        clicked = Some(index);
                    }
                }
            });
        });
    clicked
}

pub fn setting_row(ui: &mut Ui, palette: &Palette, title: &str, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let control_width = 260.0;
        let text_width = (ui.available_width() - control_width).max(150.0);
        ui.allocate_ui_with_layout(
            Vec2::new(text_width, 34.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.add_space(2.0);
                ui.label(RichText::new(title).size(12.8).color(palette.text).strong());
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            control(ui);
        });
    });
    ui.add_space(3.0);
    widgets::divider(ui, palette);
    ui.add_space(3.0);
}

pub fn card_frame(palette: &Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(palette.radius_l as f32)
        .inner_margin(egui::Margin::symmetric(16, 14))
}

/// Paints a rounded horizontal gradient with per-vertex interpolated colours
/// over a rounded-rectangle fan (no square corners poking past the radius, no
/// blur shaders).
pub fn paint_rounded_hgradient(
    painter: &egui::Painter,
    rect: Rect,
    left_color: Color32,
    right_color: Color32,
    radius: f32,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let r = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    let mut outline = Vec::with_capacity(40);
    let corners = [
        (egui::pos2(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2),
        (egui::pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (egui::pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2),
        (egui::pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI),
    ];
    let steps = 8usize;
    for (center, start_angle) in corners {
        for i in 0..=steps {
            let a = start_angle + (i as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
            outline.push(egui::pos2(center.x + a.cos() * r, center.y + a.sin() * r));
        }
    }
    let mut mesh = egui::Mesh::default();
    let n = outline.len();
    mesh.reserve_vertices(n + 1);
    mesh.reserve_triangles(n);
    let color_at = |x: f32| {
        let t = ((x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        mix(left_color, right_color, t)
    };
    mesh.colored_vertex(rect.center(), color_at(rect.center().x));
    for p in &outline {
        mesh.colored_vertex(*p, color_at(p.x));
    }
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, (i + 1) as u32, (next + 1) as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// R1 detail Hero container: cover-tinted rounded gradient that keeps
/// `palette.text` / `palette.muted` contrast high on both dark and light packs.
pub fn r1_hero_container(
    ui: &mut Ui,
    palette: &Palette,
    seed: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    let cover = crate::theme::cover_palette(seed, palette.accent, palette.dark);
    let (c_left, c_right) = if palette.dark {
        (
            mix(cover.base, palette.bg, 0.22),
            mix(cover.deep, palette.bg, 0.42),
        )
    } else {
        (
            mix(cover.tint, palette.surface, 0.38),
            mix(cover.base, palette.surface, 0.80),
        )
    };
    let pad_x = 22.0_f32;
    let pad_y = 20.0_f32;
    let radius = 22.0_f32.max(f32::from(palette.radius_l) - 2.0);
    egui::Frame::NONE
        .fill(c_left)
        .stroke(Stroke::new(1.0, with_alpha(palette.accent, 38)))
        .corner_radius(radius)
        .inner_margin(egui::Margin::symmetric(pad_x as i8, pad_y as i8))
        .show(ui, |ui| {
            let inner = ui.max_rect();
            let outer = Rect::from_min_max(
                inner.min - Vec2::new(pad_x - 1.0, pad_y - 1.0),
                inner.max + Vec2::new(pad_x - 1.0, pad_y - 1.0),
            );
            paint_rounded_hgradient(ui.painter(), outer, c_left, c_right, radius);
            add_contents(ui);
        });
    ui.add_space(14.0);
}

pub fn section_title(ui: &mut Ui, palette: &Palette, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .font(display_font(17.0))
            .color(palette.text),
    );
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(11.0).color(palette.muted));
    }
}

pub fn nav_page(page: Page) -> Page {
    match page {
        Page::Home => Page::Home,
        Page::Library => Page::Library,
        Page::Folders => Page::Folders,
        Page::Playlists => Page::Playlists,
        Page::Songs => Page::Songs,
        Page::Favorites => Page::Favorites,
        Page::Albums => Page::Albums,
        Page::Artists => Page::Artists,
        Page::Queues => Page::Queues,
        Page::MostPlayed => Page::MostPlayed,
        Page::Recent => Page::Recent,
        Page::History => Page::History,
        Page::Bookmarks => Page::Bookmarks,
        Page::Equalizer => Page::Equalizer,
        Page::Settings => Page::Settings,
    }
}

pub fn detail_parent(detail: &DetailPage) -> Page {
    match detail {
        DetailPage::Album(_) => Page::Albums,
        DetailPage::Artist(_) => Page::Artists,
        DetailPage::Playlist(_) => Page::Playlists,
        DetailPage::Queue(_) => Page::Queues,
    }
}

pub fn title_for_page(app: &LiltApp, page: Page) -> String {
    match page {
        Page::Home => app.t("Home", "首页").to_owned(),
        Page::Library => app.t("Library", "曲库").to_owned(),
        Page::Folders => app.t("Folders", "文件夹").to_owned(),
        Page::Playlists => app.t("Playlists", "歌单").to_owned(),
        Page::Songs => app.t("Songs", "歌曲").to_owned(),
        Page::Favorites => app.t("Favorites", "我喜欢").to_owned(),
        Page::Albums => app.t("Albums", "专辑").to_owned(),
        Page::Artists => app.t("Artists", "艺术家").to_owned(),
        Page::Queues => app.t("Queues", "队列").to_owned(),
        Page::MostPlayed => app.t("Leaderboard", "排行榜").to_owned(),
        Page::Recent => app.t("Recently added", "最近添加").to_owned(),
        Page::History => app.t("History", "播放历史").to_owned(),
        Page::Bookmarks => app.t("Bookmarks & notes", "书签与笔记").to_owned(),
        Page::Equalizer => app.t("Equalizer", "均衡器").to_owned(),
        Page::Settings => app.t("Settings", "设置").to_owned(),
    }
}

pub fn tag_line(song: &Song, lang: Language) -> String {
    let album = song.display_album();
    let genre = if song.genre.is_empty() {
        tr(lang, "", "")
    } else {
        &song.genre
    };
    if genre.is_empty() {
        album.to_owned()
    } else {
        format!("{album}  ·  {genre}")
    }
}

pub fn time_align(ui: &Ui, palette: &Palette, text: &str) {
    let _ = ui;
    let _ = palette;
    let _ = text;
}

pub fn mix_accent(palette: &Palette) -> Color32 {
    mix(palette.accent, palette.text, 0.30)
}
