use crate::app::{ConfirmAction, LiltApp, Modal, TagEditorState};
use crate::duplicates;
use crate::icons::{self, Icon};
use crate::lyrics_fetch;
use crate::model::*;
use crate::theme::{display_font, Palette};
use crate::update::{self, UpdateStatus};
use crate::widgets;
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

pub fn now_playing(app: &mut LiltApp, ctx: &egui::Context) {
    crate::ui::now_playing::now_playing(app, ctx);
}

fn open_folder_in_explorer(path: &std::path::Path) {
    let target = path.parent().unwrap_or(path);
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(target).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(target).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    }
}

enum ModalAction {
    CreatePlaylist(String, Vec<String>, bool),
    RenamePlaylist(u64, String),
    CreateQueue(String, Vec<String>),
    RenameQueue(u64, String),
    AddPlaylists(Vec<u64>, Vec<String>, bool),
    AddSongs(u64, Vec<String>),
    LoadQueue(u64, u64),
    Bookmark(String, String),
    Tags(TagEditorState),
    Lyrics(String, String),
    SearchLyrics(String, String),
    SelectLyricsHit(String, usize),
    UseLyricsHit(String, String, String),
    Sleep {
        hours: u32,
        minutes: u32,
        songs: u32,
        mode: crate::app::SleepMode,
        wait_till_end: bool,
        fade: bool,
    },
    SleepStop,
    Speed(f32),
    Confirm(ConfirmAction),
    DeleteSong(String, bool),
}

pub fn modals(app: &mut LiltApp, ctx: &egui::Context) {
    let palette = app.palette;
    let Some(mut modal) = app.modal.take() else {
        return;
    };
    let mut close = false;
    let mut action: Option<ModalAction> = None;

    let target_width = modal_target_width(&modal, ctx.content_rect().width());
    let inner_width = (target_width - 44.0).max(180.0);
    let modal_response = egui::Modal::new(egui::Id::unique("modal_window"))
        .backdrop_color(Color32::from_black_alpha(150))
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border_strong))
                .corner_radius(palette.radius_l as f32)
                .inner_margin(Margin::symmetric(22, 18)),
        )
        .show(ctx, |ui| {
            ui.set_width(inner_width);
            match &mut modal {
                        Modal::NewPlaylist { name, songs } => {
                            modal_header(ui, &palette, app.t("New playlist", "新建歌单"), &mut close);
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Give the set a name. It stays on this device.",
                                    "给歌单起个名字，只保存在本机。",
                                ))
                                .size(11.0)
                                .color(palette.muted),
                            );
                            ui.add_space(8.0);
                            text_field(ui, &palette, app.t("Name", "名称"), name);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    songs.len(),
                                    app.t("songs selected", "首歌曲已选择")
                                ))
                                .size(10.0)
                                .color(palette.faint),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Create", "创建"),
                                    Some(Icon::Plus),
                                    &palette,
                                )
                                .clicked()
                                {
                                    action = Some(ModalAction::CreatePlaylist(
                                        name.clone(),
                                        songs.clone(),
                                        false,
                                    ));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette)
                                    .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::RenamePlaylist { id, name } => {
                            modal_header(ui, &palette, app.t("Rename playlist", "重命名歌单"), &mut close);
                            ui.add_space(8.0);
                            text_field(ui, &palette, app.t("Name", "名称"), name);
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Save", "保存"), None, &palette).clicked() {
                                    action = Some(ModalAction::RenamePlaylist(*id, name.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::NewQueue { name, songs } => {
                            modal_header(ui, &palette, app.t("New queue", "新建队列"), &mut close);
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Queues are temporary. Up to twenty live side by side.",
                                    "队列是临时的，最多可同时保存二十个。",
                                ))
                                .size(11.0)
                                .color(palette.muted),
                            );
                            ui.add_space(8.0);
                            text_field(ui, &palette, app.t("Name", "名称"), name);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    songs.len(),
                                    app.t("songs ready", "首歌曲待加入")
                                ))
                                .size(10.0)
                                .color(palette.faint),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Create", "创建"), Some(Icon::Plus), &palette).clicked() {
                                    action = Some(ModalAction::CreateQueue(name.clone(), songs.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::RenameQueue { id, name } => {
                            modal_header(ui, &palette, app.t("Rename queue", "重命名队列"), &mut close);
                            ui.add_space(8.0);
                            text_field(ui, &palette, app.t("Name", "名称"), name);
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Save", "保存"), None, &palette).clicked() {
                                    action = Some(ModalAction::RenameQueue(*id, name.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::AddToPlaylist {
                            keys,
                            selected,
                            favorite,
                            new_name,
                        } => {
                            modal_header(ui, &palette, app.t("Add to playlist", "添加到歌单"), &mut close);
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("{} {}", keys.len(), app.t("songs", "首歌曲")))
                                    .size(11.0)
                                    .color(palette.muted),
                            );
                            ui.add_space(6.0);
                            ui.checkbox(favorite, app.t("Favorites", "我喜欢"));
                            ui.add_space(6.0);
                            let playlists = app.state.playlists.clone();
                            if playlists.is_empty() {
                                ui.label(
                                    RichText::new(app.t(
                                        "No playlists yet. Name one below.",
                                        "还没有歌单，在下面创建一个。",
                                    ))
                                    .size(10.5)
                                    .color(palette.faint),
                                );
                            } else {
                                egui::ScrollArea::vertical()
                                    .id_salt("add_to_playlist_scroll")
                                    .max_height(250.0)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        for playlist in &playlists {
                                            ui.horizontal(|ui| {
                                                let (cover_rect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(26.0),
                                                    Sense::hover(),
                                                );
                                                widgets::draw_cover(
                                                    ui.painter(),
                                                    cover_rect,
                                                    &playlist.name,
                                                    &palette,
                                                );
                                                let mut checked = selected.contains(&playlist.id);
                                                let label = format!(
                                                    "{}  ·  {}",
                                                    playlist.name,
                                                    crate::i18n::tracks(
                                                        app.lang(),
                                                        playlist.songs.len()
                                                    )
                                                );
                                                if ui.checkbox(&mut checked, label).changed() {
                                                    if checked {
                                                        selected.push(playlist.id);
                                                    } else {
                                                        selected.retain(|id| *id != playlist.id);
                                                    }
                                                }
                                            });
                                        }
                                    });
                            }
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(app.t("Or make a new playlist", "或者新建歌单"))
                                    .size(10.5)
                                    .color(palette.faint),
                            );
                            ui.add_space(4.0);
                            text_field(ui, &palette, app.t("Name", "名称"), new_name);
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                let can_add = !selected.is_empty() || *favorite;
                                if widgets::primary_button(
                                    ui,
                                    app.t("Add to selected", "加入所选"),
                                    Some(Icon::Plus),
                                    &palette,
                                )
                                .clicked()
                                {
                                    if can_add {
                                        action = Some(ModalAction::AddPlaylists(
                                            selected.clone(),
                                            keys.clone(),
                                            *favorite,
                                        ));
                                        close = true;
                                    } else {
                                        app.notify(
                                            app.t(
                                                "Select a playlist or Favorites first",
                                                "请先选择歌单或“我喜欢”",
                                            )
                                            .to_owned(),
                                        );
                                    }
                                }
                                if widgets::primary_button(
                                    ui,
                                    app.t("Create and add", "新建并添加"),
                                    Some(Icon::Plus),
                                    &palette,
                                )
                                .clicked()
                                {
                                    if new_name.trim().is_empty() {
                                        app.notify(
                                            app.t(
                                                "Give the playlist a name",
                                                "请给歌单起个名字",
                                            )
                                            .to_owned(),
                                        );
                                    } else {
                                        action = Some(ModalAction::CreatePlaylist(
                                            new_name.clone(),
                                            keys.clone(),
                                            *favorite,
                                        ));
                                        close = true;
                                    }
                                }
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Cancel", "取消"),
                                    None,
                                    &palette,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::AddSongsToPlaylist {
                            playlist_id,
                            query,
                            selected,
                        } => {
                            let playlist = app.state.playlist_by_id(*playlist_id).cloned();
                            modal_header(ui, &palette, app.t("Add songs", "添加歌曲"), &mut close);
                            if let Some(playlist) = playlist {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "{}  ·  {}",
                                        playlist.name,
                                        crate::i18n::tracks(app.lang(), playlist.songs.len())
                                    ))
                                    .size(11.0)
                                    .color(palette.muted),
                                );
                                ui.add_space(8.0);
                                ui.add(
                                    egui::TextEdit::singleline(query)
                                        .hint_text(app.t(
                                            "Search title, artist or album",
                                            "搜索歌名、歌手或专辑",
                                        ))
                                        .desired_width(f32::INFINITY),
                                );
                                ui.add_space(8.0);
                                let needle = query.trim().to_lowercase();
                                let existing: std::collections::HashSet<&str> =
                                    playlist.songs.iter().map(String::as_str).collect();
                                let candidates: Vec<&Song> = app
                                    .songs
                                    .iter()
                                    .filter(|song| !existing.contains(song.key.as_str()))
                                    .filter(|song| {
                                        needle.is_empty()
                                            || song.display_title().to_lowercase().contains(&needle)
                                            || song.display_artist().to_lowercase().contains(&needle)
                                            || song.album.to_lowercase().contains(&needle)
                                    })
                                    .collect();
                                if candidates.is_empty() {
                                    ui.label(
                                        RichText::new(if !needle.is_empty() {
                                            app.t("No matching songs.", "没有匹配的歌曲。")
                                        } else if app.songs.is_empty() {
                                            app.t("The library is empty.", "曲库中没有歌曲。")
                                        } else {
                                            app.t(
                                                "Every song is already in this playlist.",
                                                "所有歌曲都已在歌单中。",
                                            )
                                        })
                                        .size(11.0)
                                        .color(palette.faint),
                                    );
                                } else {
                                    egui::ScrollArea::vertical()
                                        .id_salt("add_songs_scroll")
                                        .max_height(300.0)
                                        .auto_shrink([false, true])
                                        .show_rows(ui, 34.0, candidates.len(), |ui, range| {
                                            for index in range {
                                                let song = candidates[index];
                                                ui.horizontal(|ui| {
                                                    let mut checked =
                                                        selected.contains(&song.key);
                                                    if ui.checkbox(&mut checked, "").changed() {
                                                        if checked {
                                                            selected.push(song.key.clone());
                                                        } else {
                                                            selected.retain(|key| key != &song.key);
                                                        }
                                                    }
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(song.display_title())
                                                                .size(12.0)
                                                                .color(palette.text),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} · {}",
                                                                song.display_artist(),
                                                                song.album
                                                            ))
                                                            .size(10.0)
                                                            .color(palette.muted),
                                                        );
                                                    });
                                                });
                                            }
                                        });
                                }
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    let add_label = format!(
                                        "{} ({})",
                                        app.t("Add selected", "添加所选"),
                                        selected.len()
                                    );
                                    if widgets::primary_button(
                                        ui,
                                        &add_label,
                                        Some(Icon::Plus),
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        if selected.is_empty() {
                                            app.notify(
                                                app.t(
                                                    "Select at least one song",
                                                    "请至少选择一首歌曲",
                                                )
                                                .to_owned(),
                                            );
                                        } else {
                                            action = Some(ModalAction::AddSongs(
                                                *playlist_id,
                                                selected.clone(),
                                            ));
                                            close = true;
                                        }
                                    }
                                    if widgets::ghost_button(
                                        ui,
                                        app.t("Cancel", "取消"),
                                        None,
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        close = true;
                                    }
                                });
                            } else {
                                close = true;
                            }
                        }
                        Modal::LoadQueueFromPlaylist { queue_id } => {
                            modal_header(ui, &palette, app.t("Load a playlist", "装载歌单"), &mut close);
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "The queue's current name-conflict setting decides merge or replace.",
                                    "按设置中的同名策略合并或替换。",
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(8.0);
                            let playlists = app.state.playlists.clone();
                            if playlists.is_empty() {
                                ui.label(
                                    RichText::new(app.t("No playlists to load.", "没有可装载的歌单。"))
                                        .size(11.0)
                                        .color(palette.faint),
                                );
                            } else {
                                // Keep the picker bounded: a user with many
                                // playlists still sees the whole list inside its
                                // own scroll region instead of a modal taller
                                // than the screen.
                                let list_height =
                                    (ui.ctx().content_rect().height() * 0.45).clamp(140.0, 340.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("load_queue_playlist_scroll")
                                    .max_height(list_height)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        for playlist in playlists {
                                            if ui
                                                .button(format!(
                                                    "{}  ·  {}",
                                                    playlist.name,
                                                    crate::i18n::tracks(
                                                        app.lang(),
                                                        playlist.songs.len()
                                                    )
                                                ))
                                                .clicked()
                                            {
                                                action = Some(ModalAction::LoadQueue(
                                                    *queue_id,
                                                    playlist.id,
                                                ));
                                                close = true;
                                            }
                                        }
                                    });
                            }
                        }
                        Modal::Bookmark { key, note } => {
                            modal_header(ui, &palette, app.t("Bookmark or note", "书签或笔记"), &mut close);
                            ui.add_space(4.0);
                            let title = app
                                .song_by_key(key)
                                .map(|s| s.display_title().to_owned())
                                .unwrap_or_default();
                            ui.label(
                                RichText::new(title)
                                    .size(11.0)
                                    .color(palette.text),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Saved at the current moment, if this is the playing song.",
                                    "如果这是正在播放的歌曲，将记录当前时间点。",
                                ))
                                .size(10.0)
                                .color(palette.faint),
                            );
                            ui.add_space(6.0);
                            text_field(ui, &palette, app.t("Note", "笔记"), note);
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Save", "保存"), Some(Icon::Bookmark), &palette).clicked() {
                                    action = Some(ModalAction::Bookmark(key.clone(), note.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::TagEditor(state) => {
                            modal_header(ui, &palette, app.t("Edit tags", "编辑标签"), &mut close);
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    state.keys.len(),
                                    app.t(
                                        "song(s). Empty fields are left unchanged.",
                                        "首歌曲。留空的字段不会改动。"
                                    )
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(8.0);
                            egui::Grid::new("tag_editor_grid")
                                .num_columns(2)
                                .spacing([12.0, 8.0])
                                .show(ui, |ui| {
                                    field(ui, &palette, app.t("Title", "标题"), &mut state.title);
                                    ui.end_row();
                                    field(ui, &palette, app.t("Artist", "艺术家"), &mut state.artist);
                                    ui.end_row();
                                    field(ui, &palette, app.t("Album", "专辑"), &mut state.album);
                                    ui.end_row();
                                    field(ui, &palette, app.t("Genre", "流派"), &mut state.genre);
                                    ui.end_row();
                                    field(ui, &palette, app.t("Year", "年份"), &mut state.year);
                                    ui.end_row();
                                    field(ui, &palette, app.t("Track", "音轨号"), &mut state.track);
                                    ui.end_row();
                                });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t("Cover", "封面"))
                                        .size(11.0)
                                        .color(palette.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::ghost_button(ui, app.t("Choose image", "选择图片"), Some(Icon::Upload), &palette).clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
                                            .pick_file()
                                        {
                                            state.cover = Some(path.to_string_lossy().to_string());
                                        }
                                    }
                                    if state.cover.is_some() && widgets::ghost_button(ui, app.t("Clear", "清除"), None, &palette).clicked() {
                                        state.cover = None;
                                    }
                                });
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Save tags", "保存标签"), Some(Icon::Check), &palette).clicked() {
                                    action = Some(ModalAction::Tags(state.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::LyricsEditor { key, text } => {
                            modal_header(ui, &palette, app.t("Edit lyrics", "编辑歌词"), &mut close);
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Plain text or LRC with [mm:ss.xx] timestamps. Saved in the Lyrics subfolder beside the audio.",
                                    "支持纯文本或带 [mm:ss.xx] 时间轴的 LRC，保存到音频所在文件夹的 Lyrics 子目录。",
                                ))
                                .size(10.0)
                                .color(palette.muted),
                            );
                            ui.add_space(6.0);
                            egui::ScrollArea::vertical()
                                .id_salt("lyrics_editor_scroll")
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(text)
                                            .desired_rows(12)
                                            .desired_width(f32::INFINITY)
                                            .font(FontId::monospace(11.0))
                                            .text_color(palette.text),
                                    );
                                });
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Save lyrics", "保存歌词"), Some(Icon::Check), &palette).clicked() {
                                    action = Some(ModalAction::Lyrics(key.clone(), text.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::LyricsSearch {
                            key,
                            keyword,
                            hits,
                            statuses,
                            selected,
                            preview,
                            preview_for,
                            preview_error,
                            loading,
                            preview_loading,
                            ..
                        } => {
                            modal_header(
                                ui,
                                &palette,
                                app.t("Lyrics search", "歌词搜索"),
                                &mut close,
                            );
                            ui.add_space(4.0);
                            let two_col = lyrics_search_two_col(ui.available_width());
                            let mut submitted = false;
                            let hint_text = app.t("Title or artist", "歌名或歌手");
                            ui.horizontal(|ui| {
                                let edit_w = (ui.available_width() - 112.0).max(120.0);
                                let response = ui.add(
                                    egui::TextEdit::singleline(keyword)
                                        .desired_width(edit_w)
                                        .hint_text(hint_text),
                                );
                                submitted = response.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                                if widgets::primary_button(
                                    ui,
                                    app.t("Search", "搜索"),
                                    Some(Icon::Search),
                                    &palette,
                                )
                                .clicked()
                                {
                                    submitted = true;
                                }
                            });
                            if submitted {
                                action = Some(ModalAction::SearchLyrics(
                                    key.clone(),
                                    keyword.clone(),
                                ));
                            }
                            if !statuses.is_empty() {
                                let mut parts = Vec::new();
                                for status in statuses.iter() {
                                    let (source_en, source_zh) = status.label();
                                    let label = app.t(source_en, source_zh);
                                    match &status.error {
                                        Some(error) => parts.push(format!(
                                            "{label}: {}",
                                            error.chars().take(48).collect::<String>()
                                        )),
                                        None => parts.push(format!("{label} {}", status.hits)),
                                    }
                                }
                                let any_err = statuses.iter().any(|s| s.error.is_some());
                                ui.label(
                                    RichText::new(parts.join(" · "))
                                        .size(10.0)
                                        .color(if any_err { palette.danger } else { palette.muted }),
                                );
                            }
                            if *loading {
                                ui.horizontal(|ui| {
                                    ui.add(egui::Spinner::new().size(12.0));
                                    ui.label(
                                        RichText::new(app.t(
                                            "Searching NetEase, QQ and LRCLIB…",
                                            "正在搜索网易云、QQ 和 LRCLIB…",
                                        ))
                                        .size(10.5)
                                        .color(palette.muted),
                                    );
                                });
                            }
                            ui.add_space(4.0);

                            let mut pending_select: Option<usize> = None;
                            let list_h = if two_col { 300.0 } else { 280.0 };
                            let mut render_list = |ui: &mut egui::Ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("lyrics_search_results")
                                    .max_height(list_h)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        if hits.is_empty() && !*loading {
                                            ui.label(
                                                RichText::new(app.t(
                                                    "No results. Try a different keyword.",
                                                    "没有搜索结果，可以换一个关键词。",
                                                ))
                                                .size(11.0)
                                                .color(palette.muted),
                                            );
                                        }
                                        for (index, hit) in hits.iter().enumerate() {
                                            let (source_en, source_zh) = hit.provider_label();
                                            let src_label = if hit.provider == "local" {
                                                app.t("Local file", "本地歌词").to_owned()
                                            } else {
                                                app.t(source_en, source_zh).to_owned()
                                            };
                                            let sel = *selected == index;
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 48.0),
                                                Sense::click(),
                                            );
                                            ui.painter().rect_filled(
                                                rect,
                                                9.0,
                                                if sel {
                                                    palette.accent_soft
                                                } else if resp.hovered() {
                                                    palette.surface_hi
                                                } else {
                                                    palette.surface
                                                },
                                            );
                                            ui.painter().rect_stroke(
                                                rect,
                                                9.0,
                                                Stroke::new(
                                                    1.0,
                                                    if sel { palette.accent } else { palette.border },
                                                ),
                                                egui::StrokeKind::Inside,
                                            );
                                            let title_clip = ui.painter().with_clip_rect(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(rect.left() + 10.0, rect.top()),
                                                    egui::pos2(rect.right() - 8.0, rect.bottom()),
                                                ),
                                            );
                                            let fmt_tag = match hit.synced {
                                                Some(true) => " · LRC",
                                                Some(false) => app.t(" · text", " · 文本"),
                                                None => "",
                                            };
                                            title_clip.text(
                                                egui::pos2(rect.left() + 10.0, rect.top() + 16.0),
                                                egui::Align2::LEFT_CENTER,
                                                format!("{} · {}{}", src_label, hit.track_name, fmt_tag),
                                                FontId::proportional(12.0),
                                                palette.text,
                                            );
                                            title_clip.text(
                                                egui::pos2(rect.left() + 10.0, rect.top() + 34.0),
                                                egui::Align2::LEFT_CENTER,
                                                format!(
                                                    "{} · {} · {}",
                                                    hit.artist_name,
                                                    hit.album_name,
                                                    format_duration(hit.duration)
                                                ),
                                                FontId::proportional(10.5),
                                                palette.muted,
                                            );
                                            if resp.clicked() {
                                                pending_select = Some(index);
                                            }
                                            ui.add_space(5.0);
                                        }
                                    });
                            };
                            let render_preview = |ui: &mut egui::Ui| {
                                egui::Frame::NONE
                                    .fill(palette.bg)
                                    .stroke(Stroke::new(1.0, palette.border))
                                    .corner_radius(10.0)
                                    .inner_margin(Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        if *preview_loading {
                                            ui.horizontal(|ui| {
                                                ui.add(egui::Spinner::new().size(12.0));
                                                ui.label(
                                                    RichText::new(app.t(
                                                        "Loading this version…",
                                                        "正在获取这一版歌词…",
                                                    ))
                                                    .size(10.5)
                                                    .color(palette.muted),
                                                );
                                            });
                                        } else if !preview_error.is_empty() {
                                            ui.label(
                                                RichText::new(preview_error.as_str())
                                                    .size(11.0)
                                                    .color(palette.warn),
                                            );
                                        } else {
                                            egui::ScrollArea::vertical()
                                                .id_salt("lyrics_search_preview")
                                                .max_height(list_h - 30.0)
                                                .show(ui, |ui| {
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(if preview.is_empty() {
                                                                app.t(
                                                                    "Select a result to preview it.",
                                                                    "选择一个结果查看歌词预览。",
                                                                )
                                                            } else {
                                                                preview.as_str()
                                                            })
                                                            .font(FontId::monospace(11.0))
                                                            .color(palette.text),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                        }
                                    });
                            };

                            if two_col {
                                // L760 two-column candidates / preview side by side.
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;
                                    let left_w = ((ui.available_width() - 12.0) * 0.44).max(200.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(left_w, list_h + 14.0),
                                        Layout::top_down(Align::Min),
                                        |ui| render_list(ui),
                                    );
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(
                                            (ui.available_width()).max(120.0),
                                            list_h + 14.0,
                                        ),
                                        Layout::top_down(Align::Min),
                                        |ui| render_preview(ui),
                                    );
                                });
                            } else {
                                // Narrow fallback: `候选 / 预览` segmented toggle.
                                let tab_id = egui::Id::unique(("r1_ls_narrow_tab", key.as_str()));
                                let mut preview_tab: bool =
                                    ui.data(|d| d.get_temp(tab_id)).unwrap_or(false);
                                ui.horizontal(|ui| {
                                    if ui
                                        .button(if preview_tab {
                                            app.t("← 候选列表", "← Candidates")
                                        } else {
                                            app.t("查看预览 →", "Preview →")
                                        })
                                        .clicked()
                                    {
                                        preview_tab = !preview_tab;
                                    }
                                    ui.label(
                                        RichText::new(if preview_tab {
                                            app.t("Preview pane", "歌词预览")
                                        } else {
                                            app.t("Candidate list", "候选列表")
                                        })
                                        .size(11.0)
                                        .color(palette.muted),
                                    );
                                });
                                ui.add_space(4.0);
                                ui.data_mut(|d| d.insert_temp(tab_id, preview_tab));
                                if preview_tab {
                                    render_preview(ui);
                                } else {
                                    render_list(ui);
                                    if pending_select.is_some() {
                                        ui.data_mut(|d| d.insert_temp(tab_id, true));
                                    }
                                }
                            }
                            if let Some(index) = pending_select {
                                action = Some(ModalAction::SelectLyricsHit(key.clone(), index));
                            }

                            ui.add_space(10.0);
                            let current_text = app
                                .state
                                .extra(key)
                                .lyrics
                                .clone()
                                .unwrap_or_default();
                            let is_current =
                                !preview.is_empty() && current_text.trim() == preview.trim();
                            ui.horizontal(|ui| {
                                if is_current {
                                    ui.label(
                                        RichText::new(app.t("In use", "使用中"))
                                            .size(10.5)
                                            .color(palette.accent),
                                    );
                                }
                                let ready = !preview.is_empty()
                                    && *preview_for == Some(*selected)
                                    && !*preview_loading;
                                ui.add_enabled_ui(ready, |ui| {
                                    if widgets::primary_button(
                                        ui,
                                        app.t("Use this version", "使用这个版本"),
                                        Some(Icon::Check),
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        let provider = hits
                                            .get(*selected)
                                            .map(|hit| hit.provider.clone())
                                            .unwrap_or_default();
                                        action = Some(ModalAction::UseLyricsHit(
                                            key.clone(),
                                            preview.clone(),
                                            provider,
                                        ));
                                        close = true;
                                    }
                                });
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Cancel", "取消"),
                                    None,
                                    &palette,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::SleepTimer {
                            hours,
                            minutes,
                            songs,
                            mode,
                            wait_till_end,
                            fade,
                        } => {
                            modal_header(ui, &palette, app.t("Sleep timer", "睡眠定时"), &mut close);
                            ui.add_space(4.0);
                            if let Some(remaining) = app.sleep_remaining() {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        app.t("Time remaining:", "剩余时间："),
                                        format_duration(remaining as f64)
                                    ))
                                    .size(12.0)
                                    .color(palette.accent),
                                );
                            } else if let Some(left) = app.sleep_songs_left {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {left} {}",
                                        app.t("Stops after", "剩余"),
                                        app.t("songs", "首后停止")
                                    ))
                                    .size(12.0)
                                    .color(palette.accent),
                                );
                            } else {
                                ui.label(
                                    RichText::new(app.t(
                                        "The target remembers the last five times and song counts.",
                                        "目标版本会记住最近五次时长与歌曲数。",
                                    ))
                                    .size(11.0)
                                    .color(palette.muted),
                                );
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if widgets::chip(
                                    ui,
                                    app.t("After time", "按时长"),
                                    *mode == crate::app::SleepMode::AfterTime,
                                    &palette,
                                )
                                .clicked()
                                {
                                    *mode = crate::app::SleepMode::AfterTime;
                                }
                                if widgets::chip(
                                    ui,
                                    app.t("After N songs", "按歌曲数"),
                                    *mode == crate::app::SleepMode::AfterSongs,
                                    &palette,
                                )
                                .clicked()
                                {
                                    *mode = crate::app::SleepMode::AfterSongs;
                                }
                            });
                            ui.add_space(8.0);
                            if *mode == crate::app::SleepMode::AfterTime {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(app.t("Hours", "小时"))
                                            .size(11.0)
                                            .color(palette.text),
                                    );
                                    ui.add(egui::DragValue::new(hours).range(0..=23));
                                    ui.add_space(12.0);
                                    ui.label(
                                        RichText::new(app.t("Minutes", "分钟"))
                                            .size(11.0)
                                            .color(palette.text),
                                    );
                                    ui.add(egui::DragValue::new(minutes).range(0..=59));
                                    ui.label(
                                        RichText::new(app.t(
                                            "The target adds 1 second to the request.",
                                            "目标版本会额外加 1 秒。",
                                        ))
                                        .size(9.5)
                                        .color(palette.faint),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    let history = app.state.settings.sleep_history_hm.clone();
                                    for (h, m) in history {
                                        let label = format!("{h}:{m:02}");
                                        if widgets::chip(
                                            ui,
                                            &label,
                                            *hours == h && *minutes == m,
                                            &palette,
                                        )
                                        .clicked()
                                        {
                                            *hours = h;
                                            *minutes = m;
                                        }
                                    }
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(app.t("Songs", "歌曲数"))
                                            .size(11.0)
                                            .color(palette.text),
                                    );
                                    ui.add(egui::DragValue::new(songs).range(1..=99));
                                });
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    let history = app.state.settings.sleep_history_n.clone();
                                    for n in history {
                                        if widgets::chip(
                                            ui,
                                            &format!("N = {n}"),
                                            *songs == n,
                                            &palette,
                                        )
                                        .clicked()
                                        {
                                            *songs = n;
                                        }
                                    }
                                });
                            }
                            ui.add_space(8.0);
                            if *mode == crate::app::SleepMode::AfterTime {
                                ui.checkbox(
                                    wait_till_end,
                                    app.t(
                                        "Wait until the current song ends",
                                        "等待当前歌曲播完",
                                    ),
                                );
                            }
                            ui.checkbox(
                                fade,
                                app.t(
                                    "Gradually fade out the last song",
                                    "最后一首歌曲逐渐淡出",
                                ),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Start timer", "开始计时"),
                                    Some(Icon::Clock),
                                    &palette,
                                )
                                .clicked()
                                {
                                    action = Some(ModalAction::Sleep {
                                        hours: *hours,
                                        minutes: *minutes,
                                        songs: *songs,
                                        mode: *mode,
                                        wait_till_end: *wait_till_end,
                                        fade: *fade,
                                    });
                                    close = true;
                                }
                                if (app.sleep_deadline.is_some() || app.sleep_songs_left.is_some())
                                    && widgets::ghost_button(
                                        ui,
                                        app.t("Stop timer", "停止计时"),
                                        None,
                                        &palette,
                                    )
                                    .clicked()
                                {
                                    action = Some(ModalAction::SleepStop);
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette)
                                    .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::Speed { value } => {
                            modal_header(ui, &palette, app.t("Play speed", "播放速度"), &mut close);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Pitch follows the speed in this desktop build.",
                                    "此桌面版本中音调会随速度变化。",
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(8.0);
                            // `h71.onClick`: 0.50..=3.00 in 0.01 steps.
                            ui.add(
                                egui::Slider::new(value, 0.50..=3.00)
                                    .step_by(0.01)
                                    .suffix("×"),
                            );
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                // `h71.t`: 0.50, 0.75, 0.90, 1.00, 1.25, 1.50, 2.00.
                                for speed in [0.50f32, 0.75, 0.90, 1.0, 1.25, 1.50, 2.0] {
                                    if widgets::chip(
                                        ui,
                                        &format!("{speed:.2}×"),
                                        (*value - speed).abs() < 0.01,
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        *value = speed;
                                    }
                                }
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                // One-tap restore: dragging the 0.50–3.00 slider back
                                // to exactly 1.00 is fiddly, so make the reset explicit.
                                let normal = app.t("Reset to 1.00×", "恢复 1.00×");
                                if widgets::ghost_button(ui, normal, Some(Icon::Refresh), &palette).clicked() {
                                    action = Some(ModalAction::Speed(1.0));
                                    close = true;
                                }
                                if widgets::primary_button(ui, app.t("Apply", "应用"), Some(Icon::Check), &palette).clicked() {
                                    action = Some(ModalAction::Speed(*value));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::Confirm {
                            title,
                            body,
                            action: confirm_action,
                        } => {
                            modal_header(ui, &palette, title, &mut close);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(body.as_str())
                                    .size(11.5)
                                    .color(palette.muted),
                            );
                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(ui, app.t("Confirm", "确认"), Some(Icon::Check), &palette).clicked() {
                                    action = Some(ModalAction::Confirm(confirm_action.clone()));
                                    close = true;
                                }
                                if widgets::ghost_button(ui, app.t("Cancel", "取消"), None, &palette).clicked() {
                                    close = true;
                                }
                            });
                        }
                        Modal::DeleteSong { key, delete_file } => {
                            modal_header(ui, &palette, app.t("Delete song", "删除歌曲"), &mut close);
                            let song = app.songs.iter().find(|song| &song.key == key).cloned();
                            if let Some(song) = song {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(song.display_title())
                                        .size(12.5)
                                        .color(palette.text),
                                );
                                let meta = format!(
                                    "{} · {}",
                                    song.display_artist(),
                                    song.display_album()
                                );
                                ui.label(RichText::new(meta).size(10.5).color(palette.muted));
                                ui.add_space(10.0);
                                // Two mutually exclusive option cards bound to `delete_file`.
                                if delete_option_card(
                                    ui,
                                    &palette,
                                    !*delete_file,
                                    false,
                                    Icon::Folder,
                                    app.t("Keep file, remove from library", "保留文件，仅从曲库移除"),
                                    app.t(
                                        "File stays on disk; auto-scans skip it. Restore anytime in Settings → Data & backup.",
                                        "文件保留在磁盘上，自动扫描不会再次加入；可在「设置 → 数据与备份」恢复。",
                                    ),
                                )
                                .clicked()
                                {
                                    *delete_file = false;
                                }
                                ui.add_space(8.0);
                                if delete_option_card(
                                    ui,
                                    &palette,
                                    *delete_file,
                                    true,
                                    Icon::Trash,
                                    app.t("Delete local file permanently", "永久删除本地文件"),
                                    app.t(
                                        "The local file will be permanently deleted and cannot be recovered.",
                                        "将永久删除本地文件，无法恢复。",
                                    ),
                                )
                                .clicked()
                                {
                                    *delete_file = true;
                                }
                                ui.add_space(8.0);
                                let (note, color) = if *delete_file {
                                    (
                                        app.t(
                                            "The local file will be permanently deleted and cannot be recovered.",
                                            "将永久删除本地文件，无法恢复。",
                                        ),
                                        palette.danger,
                                    )
                                } else {
                                    (
                                        app.t(
                                            "The file stays on disk and automatic scans skip it; restore it in Settings → Data.",
                                            "文件保留在磁盘上，自动扫描不会再次加入，可在「设置 → 数据与备份」恢复。",
                                        ),
                                        palette.muted,
                                    )
                                };
                                ui.label(RichText::new(note).size(10.5).color(color));
                                ui.add_space(14.0);
                                ui.horizontal(|ui| {
                                    if *delete_file {
                                        let confirm_label =
                                            app.t("Delete local file", "删除本地文件");
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(confirm_label)
                                                        .size(12.5)
                                                        .color(Color32::WHITE)
                                                        .strong(),
                                                )
                                                .fill(palette.danger)
                                                .stroke(Stroke::NONE)
                                                .corner_radius(8.0)
                                                .min_size(Vec2::new(110.0, 30.0)),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            action = Some(ModalAction::DeleteSong(
                                                key.clone(),
                                                *delete_file,
                                            ));
                                            close = true;
                                        }
                                    } else if widgets::primary_button(
                                        ui,
                                        app.t("Remove from library", "从曲库移除"),
                                        Some(Icon::Trash),
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        action =
                                            Some(ModalAction::DeleteSong(key.clone(), *delete_file));
                                        close = true;
                                    }
                                    if widgets::ghost_button(
                                        ui,
                                        app.t("Cancel", "取消"),
                                        None,
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        close = true;
                                    }
                                });
                            } else {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(app.t(
                                        "This song is no longer in the library.",
                                        "这首歌已不在曲库中。",
                                    ))
                                    .size(11.0)
                                    .color(palette.muted),
                                );
                                ui.add_space(12.0);
                                if widgets::ghost_button(
                                    ui,
                                    app.t("Close", "关闭"),
                                    None,
                                    &palette,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            }
                        }
                        Modal::QuarkLink {
                            keyword,
                            input,
                            result,
                            error,
                            copied_at,
                        } => {
                            modal_header(ui, &palette, app.t("Quark netdisk links", "夸克网盘链接"), &mut close);
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(app.t(
                                        "1. Search in your browser and open the song's page.\n2. Right-click “下载歌曲” and copy its link, then paste it below (or paste a pan.quark.cn link directly).",
                                        "1. 在浏览器中搜索并进入歌曲详情页。\n2. 右键「下载歌曲」复制链接，粘贴到下方（也可直接粘贴 pan.quark.cn 分享链接）。",
                                    ))
                                    .size(11.0)
                                    .color(palette.muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            text_field(ui, &palette, app.t("Song name / artist", "歌名 / 歌手"), keyword);
                            ui.add_space(6.0);
                            let search_clicked = ui
                                .add_enabled_ui(!keyword.trim().is_empty(), |ui| {
                                    widgets::primary_button(
                                        ui,
                                        app.t("Search in browser", "在浏览器中搜索"),
                                        Some(Icon::Search),
                                        &palette,
                                    )
                                })
                                .inner
                                .clicked();
                            if search_clicked {
                                let url = crate::quark_link::quark_search_url(keyword);
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                            ui.add_space(10.0);
                            widgets::divider(ui, &palette);
                            ui.add_space(8.0);

                            let parse_paste = |raw: &str, result: &mut Option<crate::quark_link::QuarkLinkInfo>, error: &mut String| {
                                use crate::quark_link::{parse_quark_input, QuarkInputParse};
                                match parse_quark_input(raw) {
                                    QuarkInputParse::Found(info) => {
                                        *result = Some(info);
                                        error.clear();
                                    }
                                    QuarkInputParse::DetailPageOnly => {
                                        result.take();
                                        *error = app.t(
                                            "This is a song page URL. On that page right-click “下载歌曲” and copy its link (containing /dp/), then paste it here.",
                                            "这是歌曲详情页地址。请在该页右键「下载歌曲」按钮复制链接（含 /dp/ 的地址）后粘贴到这里。",
                                        )
                                        .to_owned();
                                    }
                                    QuarkInputParse::Unrecognized => {
                                        result.take();
                                        *error = app.t(
                                            "No Quark share link found in the pasted text.",
                                            "未能从粘贴内容中识别出夸克网盘链接。",
                                        )
                                        .to_owned();
                                    }
                                }
                            };

                            ui.label(
                                RichText::new(app.t(
                                    "Paste download or Quark link",
                                    "粘贴下载链接或夸克链接",
                                ))
                                .size(10.0)
                                .color(palette.faint),
                            );
                            let field_resp = ui.add(
                                egui::TextEdit::singleline(input)
                                    .hint_text(
                                        app.t(
                                            "https://www.gequbao.com/dp/… or https://pan.quark.cn/s/…",
                                            "https://www.gequbao.com/dp/… 或 https://pan.quark.cn/s/…",
                                        ),
                                    )
                                    .desired_width(f32::INFINITY)
                                    .text_color(palette.text),
                            );
                            let enter_pressed = field_resp.has_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if field_resp.changed() || enter_pressed {
                                *copied_at = None;
                                if input.trim().is_empty() {
                                    result.take();
                                    error.clear();
                                } else {
                                    parse_paste(input.as_str(), result, error);
                                }
                            }
                            if !error.is_empty() {
                                ui.add_space(6.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(error.as_str())
                                            .size(10.5)
                                            .color(palette.danger),
                                    )
                                    .wrap(),
                                );
                            }

                            if let Some(info) = result.as_ref() {
                                ui.add_space(10.0);
                                egui::Frame::NONE
                                    .fill(palette.surface_hi)
                                    .corner_radius(10.0)
                                    .inner_margin(Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(info.url.as_str())
                                                    .size(12.0)
                                                    .color(palette.text)
                                                    .strong(),
                                            )
                                            .wrap(),
                                        );
                                        if let Some(pwd) = info.pwd.as_deref() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}{pwd}",
                                                    app.t("Code: ", "提取码：")
                                                ))
                                                .size(11.0)
                                                .color(palette.muted),
                                            );
                                        }
                                        ui.add_space(6.0);
                                        ui.horizontal_wrapped(|ui| {
                                            let copied = copied_at.as_ref().is_some_and(|at| {
                                                at.elapsed() < std::time::Duration::from_secs(2)
                                            });
                                            if widgets::primary_button(
                                                ui,
                                                if copied {
                                                    app.t("Copied", "已复制")
                                                } else {
                                                    app.t("Copy link", "复制链接")
                                                },
                                                Some(if copied { Icon::Check } else { Icon::Link }),
                                                &palette,
                                            )
                                            .clicked()
                                            {
                                                ui.ctx().copy_text(info.url.clone());
                                                *copied_at = Some(std::time::Instant::now());
                                            }
                                            if let Some(pwd) = info.pwd.as_deref() {
                                                if widgets::ghost_button(
                                                    ui,
                                                    app.t("Copy code", "复制提取码"),
                                                    None,
                                                    &palette,
                                                )
                                                .clicked()
                                                {
                                                    ui.ctx().copy_text(pwd.to_owned());
                                                }
                                            }
                                            if widgets::ghost_button(
                                                ui,
                                                app.t("Open", "打开"),
                                                Some(Icon::Expand),
                                                &palette,
                                            )
                                            .clicked()
                                            {
                                                ui.ctx().open_url(egui::OpenUrl::new_tab(
                                                    info.url.clone(),
                                                ));
                                            }
                                        });
                                    });
                            }
                            if copied_at.as_ref().is_some_and(|at| {
                                at.elapsed() < std::time::Duration::from_secs(2)
                            }) {
                                ui.ctx().request_repaint_after(
                                    std::time::Duration::from_millis(300),
                                );
                            }
                            ui.add_space(12.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(app.t(
                                        "Links come from a third-party site. Download only music you have the right to access.",
                                        "链接来自第三方网站，请仅下载和使用自己有版权或已获授权的音乐。",
                                    ))
                                    .size(10.0)
                                    .color(palette.faint),
                                )
                                .wrap(),
                            );
                        }
                        Modal::Duplicates(groups) => {
                            modal_header(
                                ui,
                                &palette,
                                app.t("Duplicate songs", "重复歌曲"),
                                &mut close,
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Groups share a normalised title and artist with a similar length. The best copy is marked Keep. Lilt only reports duplicates; it never deletes files.",
                                    "分组依据是规范化后的标题、艺术家与相近时长。最佳副本标记为“保留”。Lilt 只报告重复，不会删除文件。",
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(10.0);
                            if groups.is_empty() {
                                ui.label(
                                    RichText::new(app.t(
                                        "No duplicate songs found.",
                                        "没有找到重复歌曲。",
                                    ))
                                    .size(11.5)
                                    .color(palette.text),
                                );
                            } else {
                                let group_count = groups.len();
                                let file_count = groups.iter().map(Vec::len).sum::<usize>();
                                let group_text = if group_count == 1 {
                                    format!("1 {}", app.t("duplicate group", "组重复"))
                                } else {
                                    format!(
                                        "{group_count} {}",
                                        app.t("duplicate groups", "组重复")
                                    )
                                };
                                let file_text = if file_count == 1 {
                                    format!("1 {}", app.t("file", "个文件"))
                                } else {
                                    format!("{file_count} {}", app.t("files", "个文件"))
                                };
                                ui.label(
                                    RichText::new(format!("{group_text} · {file_text}"))
                                        .size(10.5)
                                        .color(palette.muted),
                                );
                                ui.add_space(6.0);
                                ScrollArea::vertical()
                                    .id_salt("duplicate_groups_scroll")
                                    .max_height(350.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        for group in groups.iter() {
                                            let Some(first) = group.first() else {
                                                continue;
                                            };
                                            egui::Frame::NONE
                                                .fill(palette.surface_hi)
                                                .corner_radius(10.0)
                                                .inner_margin(Margin::symmetric(10, 8))
                                                .show(ui, |ui| {
                                                    ui.set_width(400.0);
                                                    ui.label(
                                                        RichText::new(first.display_title())
                                                            .size(12.0)
                                                            .color(palette.text)
                                                            .strong(),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {}",
                                                            first.artist, first.album
                                                        ))
                                                        .size(9.5)
                                                        .color(palette.muted),
                                                    );
                                                    ui.add_space(4.0);
                                                    let keys: Vec<String> =
                                                        group.iter().map(|s| s.key.clone()).collect();
                                                    let name =
                                                        app.t("Duplicate songs", "重复歌曲").to_owned();
                                                    for (index, song) in group.iter().enumerate() {
                                                        ui.horizontal(|ui| {
                                                            ui.vertical(|ui| {
                                                                ui.set_width(270.0);
                                                                ui.horizontal(|ui| {
                                                                    if index == 0 {
                                                                        ui.label(
                                                                            RichText::new(
                                                                                app.t("KEEP", "保留"),
                                                                            )
                                                                            .size(8.5)
                                                                            .color(palette.accent)
                                                                            .strong(),
                                                                        );
                                                                    }
                                                                    ui.label(
                                                                        RichText::new(
                                                                            song.display_title(),
                                                                        )
                                                                        .size(10.5)
                                                                        .color(palette.text),
                                                                    );
                                                                });
                                                                let format = if song
                                                                    .format
                                                                    .is_empty()
                                                                {
                                                                    app.t("Audio", "音频").to_owned()
                                                                } else {
                                                                    song.format.to_uppercase()
                                                                };
                                                                let bitrate = if song.bitrate > 0 {
                                                                    format!("{} kbps", song.bitrate)
                                                                } else {
                                                                    "—".to_owned()
                                                                };
                                                                ui.label(
                                                                    RichText::new(format!(
                                                                        "{} · {} · {} · {}",
                                                                        format,
                                                                        bitrate,
                                                                        duplicates::format_size(
                                                                            song.size
                                                                        ),
                                                                        format_duration(
                                                                            song.duration
                                                                        )
                                                                    ))
                                                                    .size(9.0)
                                                                    .color(palette.muted),
                                                                );
                                                                ui.label(
                                                                    RichText::new(
                                                                        song.path
                                                                            .to_string_lossy()
                                                                            .to_string(),
                                                                    )
                                                                    .size(8.5)
                                                                    .color(palette.faint),
                                                                );
                                                            });
                                                            ui.with_layout(
                                                                Layout::right_to_left(
                                                                    Align::Center,
                                                                ),
                                                                |ui| {
                                                                    if widgets::ghost_button(
                                                                        ui,
                                                                        app.t("Show", "打开"),
                                                                        Some(Icon::Folder),
                                                                        &palette,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        open_folder_in_explorer(
                                                                            &song.path,
                                                                        );
                                                                    }
                                                                    if widgets::ghost_button(
                                                                        ui,
                                                                        app.t("Play", "播放"),
                                                                        Some(Icon::Play),
                                                                        &palette,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        app.play_context(
                                                                            keys.clone(),
                                                                            index,
                                                                            &name,
                                                                        );
                                                                    }
                                                                },
                                                            );
                                                        });
                                                        if index + 1 < group.len() {
                                                            ui.add_space(4.0);
                                                        }
                                                    }
                                                });
                                            ui.add_space(6.0);
                                        }
                                    });
                            }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Close", "关闭"),
                                    Some(Icon::Check),
                                    &palette,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::MissingFiles(missing) => {
                            let mut refresh_missing = false;
                            modal_header(
                                ui,
                                &palette,
                                app.t("Missing files", "失效文件"),
                                &mut close,
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Playlists and saved song data keep their place when a file moves. Choose the new file to reconnect it; audio files are never changed.",
                                    "文件移动后，歌单和歌曲数据仍会保留。选择新文件即可重新关联；不会修改音频文件本身。",
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(10.0);
                            if missing.is_empty() {
                                ui.label(
                                    RichText::new(app.t(
                                        "No missing files. Everything in the library resolves.",
                                        "没有失效文件，曲库中的引用都能找到。",
                                    ))
                                    .size(11.5)
                                    .color(palette.text),
                                );
                            } else {
                                ScrollArea::vertical()
                                    .id_salt("missing_files_scroll")
                                    .max_height(330.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        for file in missing.iter() {
                                            egui::Frame::NONE
                                                .fill(palette.surface_hi)
                                                .corner_radius(10.0)
                                                .inner_margin(Margin::symmetric(10, 8))
                                                .show(ui, |ui| {
                                                    ui.set_width(400.0);
                                                    ui.horizontal(|ui| {
                                                        ui.vertical(|ui| {
                                                            ui.label(
                                                                RichText::new(&file.title)
                                                                    .size(12.0)
                                                                    .color(palette.text)
                                                                    .strong(),
                                                            );
                                                            ui.label(
                                                                RichText::new(&file.path)
                                                                    .size(9.0)
                                                                    .color(palette.faint),
                                                            );
                                                            let mut refs = Vec::new();
                                                            if !file.playlists.is_empty() {
                                                                refs.push(format!(
                                                                    "{}: {}",
                                                                    app.t("Playlists", "歌单"),
                                                                    file.playlists.join(", ")
                                                                ));
                                                            }
                                                            if !file.queues.is_empty() {
                                                                refs.push(format!(
                                                                    "{}: {}",
                                                                    app.t("Queues", "队列"),
                                                                    file.queues.join(", ")
                                                                ));
                                                            }
                                                            if file.favorite {
                                                                refs.push(
                                                                    app.t("Favourite", "收藏")
                                                                        .to_owned(),
                                                                );
                                                            }
                                                            if file.lyrics {
                                                                refs.push(
                                                                    app.t("Lyrics", "歌词")
                                                                        .to_owned(),
                                                                );
                                                            }
                                                            if file.bookmarks > 0 {
                                                                refs.push(format!(
                                                                    "{} {}",
                                                                    file.bookmarks,
                                                                    app.t("bookmarks", "个书签")
                                                                ));
                                                            }
                                                            if file.plays > 0 {
                                                                refs.push(format!(
                                                                    "{} {}",
                                                                    file.plays,
                                                                    app.t("plays", "次播放")
                                                                ));
                                                            }
                                                            if !refs.is_empty() {
                                                                ui.label(
                                                                    RichText::new(refs.join(" · "))
                                                                        .size(9.5)
                                                                        .color(palette.muted),
                                                                );
                                                            }
                                                        });
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                if widgets::ghost_button(
                                                                    ui,
                                                                    app.t("Locate…", "定位…"),
                                                                    Some(Icon::Locate),
                                                                    &palette,
                                                                )
                                                                .clicked()
                                                                {
                                                                    app.relink_missing_file(
                                                                        &file.key,
                                                                    );
                                                                    refresh_missing = true;
                                                                }
                                                            },
                                                        );
                                                    });
                                                });
                                            ui.add_space(6.0);
                                        }
                                    });
                            }
                            if refresh_missing {
                                *missing = app.missing_files();
                            }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Close", "关闭"),
                                    Some(Icon::Check),
                                    &palette,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            });
                        }
                        Modal::About => {
                            modal_header(ui, &palette, app.t("About Lilt", "关于 Lilt"), &mut close);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!("Lilt {}", APP_VERSION))
                                    .font(display_font(18.0))
                                    .color(palette.text),
                            );
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(app.t("Updates", "检查更新"))
                                    .font(display_font(14.0))
                                    .color(palette.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    app.t("Current version", "当前版本"),
                                    APP_VERSION
                                ))
                                .size(10.5)
                                .color(palette.muted),
                            );
                            ui.add_space(6.0);
                            let status = app.update_status.clone();
                            let active = status.active();
                            let mut start_check = false;
                            match status {
                                UpdateStatus::Idle => {}
                                UpdateStatus::Checking => {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Spinner::new().size(14.0));
                                        ui.label(
                                            RichText::new(app.t(
                                                "Checking GitHub Releases…",
                                                "正在检查 GitHub Releases…",
                                            ))
                                            .size(11.0)
                                            .color(palette.muted),
                                        );
                                    });
                                }
                                UpdateStatus::UpToDate { latest } => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} v{}",
                                            app.t(
                                                "You are up to date. Latest release:",
                                                "已是最新版本。最新发布："
                                            ),
                                            latest
                                        ))
                                        .size(11.0)
                                        .color(palette.text),
                                    );
                                }
                                UpdateStatus::Available {
                                    version,
                                    release_url,
                                    notes: _,
                                } => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} v{}",
                                            app.t(
                                                "A newer release is available, but it has no Windows package:",
                                                "发现新版本，但该版本没有 Windows 安装包："
                                            ),
                                            version
                                        ))
                                        .size(11.0)
                                        .color(palette.text),
                                    );
                                    ui.hyperlink(&release_url);
                                }
                                UpdateStatus::Downloading {
                                    version,
                                    received,
                                    total,
                                } => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} v{}",
                                            app.t("Downloading update", "正在下载更新"),
                                            version
                                        ))
                                        .size(11.0)
                                        .color(palette.text),
                                    );
                                    let fraction = total
                                        .map(|total| {
                                            (received as f64 / total.max(1) as f64)
                                                .clamp(0.0, 1.0) as f32
                                        })
                                        .unwrap_or(0.0);
                                    let label = match total {
                                        Some(total) => format!(
                                            "{:.1} / {:.1} MB",
                                            received as f64 / 1_048_576.0,
                                            total as f64 / 1_048_576.0
                                        ),
                                        None => {
                                            format!("{:.1} MB", received as f64 / 1_048_576.0)
                                        }
                                    };
                                    ui.add(
                                        egui::ProgressBar::new(fraction)
                                            .desired_width(360.0)
                                            .text(label),
                                    );
                                }
                                UpdateStatus::Downloaded {
                                    version,
                                    path,
                                    release_url,
                                } => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} v{}",
                                            app.t("Update downloaded", "更新已下载"),
                                            version
                                        ))
                                        .size(11.0)
                                        .color(palette.text),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(path.display().to_string())
                                                .size(9.5)
                                                .color(palette.muted),
                                        )
                                        .truncate(),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        if widgets::primary_button(
                                            ui,
                                            app.t("Open folder", "打开文件夹"),
                                            Some(Icon::Folder),
                                            &palette,
                                        )
                                        .clicked()
                                        {
                                            update::open_folder(&path);
                                        }
                                    });
                                    ui.hyperlink(&release_url);
                                }
                                UpdateStatus::NoRelease => {
                                    ui.label(
                                        RichText::new(app.t(
                                            "No release has been published yet.",
                                            "还没有已发布的版本。",
                                        ))
                                        .size(11.0)
                                        .color(palette.muted),
                                    );
                                }
                                UpdateStatus::Error(message) => {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {message}",
                                            app.t("Update check failed:", "检查更新失败：")
                                        ))
                                        .size(10.5)
                                        .color(Color32::from_rgb(0xF2, 0xB8, 0x6B)),
                                    );
                                }
                            }
                            if !active {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if widgets::primary_button(
                                        ui,
                                        app.t("Check for updates", "检查更新"),
                                        Some(Icon::Refresh),
                                        &palette,
                                    )
                                    .clicked()
                                    {
                                        start_check = true;
                                    }
                                    ui.hyperlink(update::RELEASES_URL);
                                });
                            }
                            if start_check {
                                app.start_update_check();
                            }
                        }
                        Modal::Shortcuts => {
                            modal_header(ui, &palette, app.t("Keyboard shortcuts", "键盘快捷键"), &mut close);
                            ui.add_space(8.0);
                            for (keys, label) in [
                                ("Space", app.t("Play / pause", "播放 / 暂停")),
                                ("Ctrl + →", app.t("Next track", "下一首")),
                                ("Ctrl + ←", app.t("Previous track", "上一首")),
                                ("Ctrl + F", app.t("Search", "搜索")),
                                ("Esc", app.t("Close a panel", "关闭面板")),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(keys)
                                            .font(FontId::monospace(10.5))
                                            .color(palette.accent),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(label)
                                                .size(11.0)
                                                .color(palette.text),
                                        );
                                    });
                                });
                                ui.add_space(3.0);
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(app.t(
                                    "Global shortcuts, also while Lilt is in the tray",
                                    "全局快捷键，Lilt 在托盘后台时同样有效",
                                ))
                                .size(10.0)
                                .color(palette.muted),
                            );
                            ui.add_space(4.0);
                            for (keys, label) in [
                                ("Ctrl + Alt + Space", app.t("Play / pause", "播放 / 暂停")),
                                ("Ctrl + Alt + →", app.t("Next track", "下一首")),
                                ("Ctrl + Alt + ←", app.t("Previous track", "上一首")),
                                ("Ctrl + Alt + ↑ / ↓", app.t("Volume ±5%", "音量 ±5%")),
                                ("Ctrl + Alt + L", app.t("Desktop lyrics", "桌面歌词")),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(keys)
                                            .font(FontId::monospace(10.5))
                                            .color(palette.accent),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(label)
                                                .size(11.0)
                                                .color(palette.text),
                                        );
                                    });
                                });
                                ui.add_space(3.0);
                            }
                        }
                    }
                });
    if modal_response.should_close() {
        close = true;
    }

    if !close {
        app.modal = Some(modal);
    }
    if let Some(action) = action {
        apply_modal_action(app, action);
    }
}

/// R1 modal width tiers (`DESIGN-SYSTEM.md` §4.5 table and `dialogs.js` sizes):
/// S = 420 px, M = 560 px, L = 760 px; clamped so narrow windows never overflow.
pub fn modal_target_width(modal: &Modal, screen_w: f32) -> f32 {
    let tier: f32 = match modal {
        Modal::NewPlaylist { .. }
        | Modal::RenamePlaylist { .. }
        | Modal::NewQueue { .. }
        | Modal::RenameQueue { .. }
        | Modal::Speed { .. }
        | Modal::SleepTimer { .. } => 420.0,
        Modal::LyricsSearch { .. }
        | Modal::Duplicates(_)
        | Modal::MissingFiles(_) => 760.0,
        _ => 560.0,
    };
    tier.min((screen_w - 48.0).max(200.0))
}

/// Two-column lyrics search threshold on modal inner content width.
pub fn lyrics_search_two_col(inner_width: f32) -> bool {
    inner_width >= 620.0
}

fn delete_option_card(
    ui: &mut Ui,
    palette: &Palette,
    selected: bool,
    danger: bool,
    icon: Icon,
    title: &str,
    desc: &str,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 76.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::RadioButton, ui.is_enabled(), title)
    });
    let fill = if selected {
        if danger {
            crate::theme::with_alpha(palette.danger, 22)
        } else {
            palette.accent_soft
        }
    } else {
        palette.surface_hi
    };
    ui.painter().rect_filled(rect, 12.0, fill);
    ui.painter().rect_stroke(
        rect,
        12.0,
        Stroke::new(
            if selected { 1.6 } else { 1.0 },
            if selected {
                if danger { palette.danger } else { palette.accent }
            } else {
                palette.border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let check_r = egui::Rect::from_center_size(
        eframe::egui::pos2(rect.left() + 13.0 + 9.5, rect.top() + 14.0 + 9.5),
        Vec2::splat(19.0),
    );
    if selected {
        let c = if danger { palette.danger } else { palette.accent };
        ui.painter().rect_filled(check_r, 6.0, c);
        icons::paint(
            ui.painter(),
            check_r.shrink(3.0),
            Icon::Check,
            if danger {
                Color32::WHITE
            } else {
                palette.on_accent
            },
            2.0,
        );
    } else {
        ui.painter().rect_stroke(
            check_r,
            6.0,
            Stroke::new(1.4, palette.border_strong),
            egui::StrokeKind::Inside,
        );
    }
    let text_left = check_r.right() + 11.0;
    icons::paint(
        ui.painter(),
        eframe::egui::Rect::from_center_size(
            eframe::egui::pos2(text_left + 8.0, rect.top() + 23.5),
            Vec2::splat(15.0),
        ),
        icon,
        if danger && selected {
            palette.danger
        } else {
            palette.text
        },
        1.4,
    );
    ui.painter().text(
        eframe::egui::pos2(text_left + 21.0, rect.top() + 23.5),
        eframe::egui::Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        if danger && selected {
            palette.danger
        } else {
            palette.text
        },
    );
    let desc_clip = ui.painter().with_clip_rect(eframe::egui::Rect::from_min_max(
        eframe::egui::pos2(text_left, rect.top() + 34.0),
        eframe::egui::pos2(rect.right() - 10.0, rect.bottom() - 4.0),
    ));
    let galley = ui.painter().layout(
        desc.to_owned(),
        FontId::proportional(11.5),
        palette.muted,
        (rect.right() - 10.0 - text_left).max(40.0),
    );
    desc_clip.galley(eframe::egui::pos2(text_left, rect.top() + 35.0), galley, palette.muted);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn modal_header(ui: &mut Ui, palette: &Palette, title: &str, close: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .font(display_font(20.0))
                .color(palette.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::icon_button(
                ui,
                Icon::Close,
                28.0,
                palette.muted,
                palette.surface_hi,
                "Close",
            )
            .clicked()
            {
                *close = true;
            }
        });
    });
    widgets::divider(ui, palette);
}

fn text_field(ui: &mut Ui, palette: &Palette, label: &str, value: &mut String) {
    ui.label(RichText::new(label).size(10.0).color(palette.faint));
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .text_color(palette.text),
    );
}

fn field(ui: &mut Ui, palette: &Palette, label: &str, value: &mut String) {
    ui.label(RichText::new(label).size(10.5).color(palette.muted));
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(280.0)
            .text_color(palette.text),
    );
}

#[cfg(test)]
mod r1_dialog_tests {
    use super::*;

    #[test]
    fn modal_width_tiers_match_s_m_l_table_and_clamp_narrow_windows() {
        let new_pl = Modal::NewPlaylist { name: String::new(), songs: Vec::new() };
        let ren_q = Modal::RenameQueue { id: 1, name: String::new() };
        let speed = Modal::Speed { value: 1.0 };
        assert_eq!(modal_target_width(&new_pl, 1280.0), 420.0);
        assert_eq!(modal_target_width(&ren_q, 1280.0), 420.0);
        assert_eq!(modal_target_width(&speed, 1280.0), 420.0);

        let add_pl = Modal::AddToPlaylist {
            keys: Vec::new(),
            selected: Vec::new(),
            favorite: false,
            new_name: String::new(),
        };
        let add_songs = Modal::AddSongsToPlaylist {
            playlist_id: 1,
            query: String::new(),
            selected: Vec::new(),
        };
        let del = Modal::DeleteSong { key: "k".to_owned(), delete_file: false };
        assert_eq!(modal_target_width(&add_pl, 1280.0), 560.0);
        assert_eq!(modal_target_width(&add_songs, 1280.0), 560.0);
        assert_eq!(modal_target_width(&del, 1280.0), 560.0);

        let ls = Modal::LyricsSearch {
            key: "k".to_owned(),
            keyword: String::new(),
            hits: Vec::new(),
            statuses: Vec::new(),
            selected: 0,
            preview: String::new(),
            preview_for: None,
            preview_error: String::new(),
            loading: false,
            preview_loading: false,
            auto_preview: false,
            preview_tries: 0,
            seq: 1,
        };
        assert_eq!(modal_target_width(&ls, 1280.0), 760.0);

        // Narrow window clamp stays strictly below screen_w - 32.
        for screen_w in [600.0_f32, 500.0, 420.0] {
            let w = modal_target_width(&ls, screen_w);
            assert!(w < screen_w - 32.0, "w={w} screen_w={screen_w}");
        }
        assert!(lyrics_search_two_col(620.0));
        assert!(!lyrics_search_two_col(619.9));
    }
}

fn apply_modal_action(app: &mut LiltApp, action: ModalAction) {
    match action {
        ModalAction::CreatePlaylist(name, songs, favorite) => {
            if name.trim().is_empty() {
                app.notify(
                    app.t("Give the playlist a name", "请给歌单起个名字")
                        .to_owned(),
                );
                return;
            }
            if favorite {
                app.set_favorite_keys(&songs, true);
            }
            app.create_playlist(name, songs);
        }
        ModalAction::RenamePlaylist(id, name) => app.rename_playlist(id, name),
        ModalAction::CreateQueue(name, songs) => {
            let name = if name.trim().is_empty() {
                app.t("New queue", "新队列").to_owned()
            } else {
                name
            };
            let policy = app.state.settings.queue_conflict;
            let id = app.create_or_replace_queue(&name, songs, policy);
            app.state.active_queue = id;
            app.notify(app.t("Queue ready", "队列已就绪").to_owned());
        }
        ModalAction::RenameQueue(id, name) => app.rename_queue(id, name),
        ModalAction::AddPlaylists(ids, keys, favorite) => {
            if favorite {
                app.set_favorite_keys(&keys, true);
            }
            let mut added = 0;
            for id in ids {
                added += app.add_to_playlist(id, keys.clone());
            }
            if added > 0 {
                app.notify(format!(
                    "{} {}",
                    added,
                    app.t("songs added", "首歌曲已加入")
                ));
            } else if favorite {
                app.notify(app.t("Added to favorites", "已加入收藏").to_owned());
            } else {
                app.notify(
                    app.t("Already in the selected playlists", "已在所选歌单中")
                        .to_owned(),
                );
            }
        }
        ModalAction::AddSongs(playlist_id, keys) => {
            let added = app.add_to_playlist(playlist_id, keys);
            if added > 0 {
                app.notify(format!(
                    "{} {}",
                    added,
                    app.t("songs added", "首歌曲已加入")
                ));
            } else {
                app.notify(app.t("Already in the playlist", "已在歌单中").to_owned());
            }
        }
        ModalAction::LoadQueue(queue_id, playlist_id) => {
            app.load_playlist_into_queue(queue_id, playlist_id);
        }
        ModalAction::Bookmark(key, note) => app.set_bookmark(&key, note),
        ModalAction::Tags(state) => app.set_tags(state.keys.clone(), state),
        ModalAction::Lyrics(key, text) => app.save_lyrics_for(&key, text),
        ModalAction::SearchLyrics(key, keyword) => {
            app.search_lyrics_again(&key, &keyword);
        }
        ModalAction::SelectLyricsHit(key, index) => {
            app.select_lyrics_hit(&key, index);
        }
        ModalAction::UseLyricsHit(key, text, provider) => {
            app.save_fetched_lyrics(&key, &text, LyricsSource::Lrclib, &provider, true);
            app.notify(app.t("Lyrics saved", "歌词已保存").to_owned());
        }
        ModalAction::Sleep {
            hours,
            minutes,
            songs,
            mode,
            wait_till_end,
            fade,
        } => {
            app.state.settings.sleep_wait_till_end = wait_till_end;
            app.state.settings.sleep_fade = fade;
            match mode {
                crate::app::SleepMode::AfterTime => {
                    app.set_sleep_time(hours, minutes, wait_till_end, fade)
                }
                crate::app::SleepMode::AfterSongs => {
                    app.set_sleep_songs(songs, wait_till_end, fade)
                }
            }
        }
        ModalAction::SleepStop => app.stop_sleep_timer(),
        ModalAction::Speed(value) => app.set_speed(value),
        ModalAction::DeleteSong(key, delete_file) => app.delete_song(&key, delete_file),
        ModalAction::Confirm(action) => match action {
            ConfirmAction::DeletePlaylist(id) => app.delete_playlist(id),
            ConfirmAction::DeleteQueue(id) => app.delete_queue(id),
            ConfirmAction::ClearQueue(id) => {
                if let Some(queue) = app.state.queues.iter_mut().find(|q| q.id == id) {
                    queue.songs.clear();
                    queue.index = 0;
                    queue.position = 0.0;
                }
                app.mark_dirty();
            }
            ConfirmAction::RemoveLibraryRoot(path) => {
                app.state.library_roots.retain(|p| p != &path);
                app.mark_dirty();
                app.start_scan();
            }
            ConfirmAction::RemoveExcluded(path) => {
                app.state.excluded.retain(|p| p != &path);
                app.mark_dirty();
                app.start_scan();
            }
            ConfirmAction::RemoveIncluded(path) => {
                app.state.included.retain(|p| p != &path);
                app.mark_dirty();
                app.start_scan();
            }
            ConfirmAction::ClearHistory => {
                for extra in app.state.songs.values_mut() {
                    extra.play_count = 0;
                    extra.last_played = None;
                    extra.last_position = 0.0;
                }
                for song in &mut app.songs {
                    song.play_count = 0;
                    song.last_played = None;
                    song.last_position = 0.0;
                }
                app.touch_song_display_rev();
                app.counted_current = false;
                app.mark_dirty();
                app.save_now();
                app.notify(
                    app.t("Playback history cleared", "播放历史已清除")
                        .to_owned(),
                );
            }
            ConfirmAction::RestoreBackup(path) => app.restore_backup(&path),
            ConfirmAction::ResetStarter => {
                app.notify(
                    app.t("Starter library already present", "初始曲库已存在")
                        .to_owned(),
                );
            }
        },
    }
}
