use crate::app::{
    filter_and_sort, sort_favorite_indices, sort_song_indices, LiltApp, Modal, SearchGroup,
};
use crate::audio::AudioEngine;
use crate::i18n::{albums, songs_lower, tracks};
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, with_alpha, Palette};
use crate::ui::common::{self, card_frame, page_header, setting_row};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

pub fn render_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    if app.songs.is_empty()
        && app.detail.is_none()
        && app.search.trim().is_empty()
        && matches!(
            app.page,
            Page::Folders | Page::Songs | Page::Albums | Page::Artists
        )
    {
        crate::ui::library_onboarding::empty_library(app, ui, palette);
        return;
    }
    if !app.search.trim().is_empty() {
        search_page(app, ui, palette);
        return;
    }
    if let Some(detail) = app.detail.clone() {
        match detail {
            DetailPage::Album(name) => common::album_detail(app, ui, palette, &name),
            DetailPage::Artist(name) => common::artist_detail(app, ui, palette, &name),
            DetailPage::Playlist(id) => playlist_detail(app, ui, palette, id),
            DetailPage::Queue(id) => queue_detail(app, ui, palette, id),
        }
        return;
    }
    match app.page {
        Page::Folders => folders_page(app, ui, palette),
        Page::Playlists => playlists_page(app, ui, palette),
        Page::Songs => songs_page(app, ui, palette),
        Page::Favorites => favorites_page(app, ui, palette),
        Page::Albums => albums_page(app, ui, palette),
        Page::Artists => artists_page(app, ui, palette),
        Page::Queues => queues_page(app, ui, palette),
        Page::MostPlayed => played_page(app, ui, palette, PlayedKind::Most),
        Page::Recent => played_page(app, ui, palette, PlayedKind::Recent),
        Page::History => played_page(app, ui, palette, PlayedKind::History),
        Page::Bookmarks => bookmarks_page(app, ui, palette),
        Page::Equalizer => equalizer_page(app, ui, palette),
        Page::Settings => settings_page(app, ui, palette, compact),
    }
}

fn tabs(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let labels = [
        (app.t("Folders", "文件夹"), app.home_tab == HomeTab::Folders),
        (
            app.t("Playlists", "歌单"),
            app.home_tab == HomeTab::Playlists,
        ),
    ];
    if let Some(index) = common::segmented(ui, palette, &labels) {
        if index == 0 {
            app.home_tab = HomeTab::Folders;
            app.page = Page::Folders;
            app.detail = None;
        } else {
            app.home_tab = HomeTab::Playlists;
            app.page = Page::Playlists;
            app.detail = None;
        }
    }
}

fn folders_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let title = app
        .folder_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| app.t("Folders", "文件夹").to_owned());
    let subtitle = app
        .t(
            "Music, exactly where you put it.",
            "按文件夹浏览，音乐在哪里，这里就在哪里。",
        )
        .to_owned();
    let current_path = app.folder_path.clone();
    let keys = current_path
        .as_ref()
        .map(|path| app.folder_song_keys(path))
        .unwrap_or_else(|| app.songs.iter().map(|s| s.key.clone()).collect());
    let play_name = title.clone();
    page_header(app, ui, palette, &title, &subtitle, |app, ui| {
        if widgets::primary_button(ui, app.t("Play all", "全部播放"), Some(Icon::Play), palette)
            .clicked()
            && !keys.is_empty()
        {
            app.play_context(keys.clone(), 0, &play_name);
        }
        if widgets::ghost_button(ui, app.t("Shuffle", "随机"), Some(Icon::Shuffle), palette)
            .clicked()
            && !keys.is_empty()
        {
            app.play_shuffled_context(keys.clone(), &play_name);
        }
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
    });
    tabs(app, ui, palette);
    ui.add_space(12.0);

    if app.home_tab == HomeTab::Playlists {
        playlists_home(app, ui, palette);
        return;
    }

    if app.folder_path.is_some() {
        common::breadcrumb(app, ui, palette);
    }

    if app.folder_path.is_none() {
        egui::ScrollArea::vertical()
            .id_salt("folders_scroll")
            .max_height(ui.available_height())
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let roots: Vec<std::path::PathBuf> = app
                    .state
                    .library_roots
                    .iter()
                    .map(|r| canonical_clean(&std::path::PathBuf::from(r)))
                    .filter(|p| app.folders.get(p).is_some() || p.is_dir())
                    .collect();
                if roots.is_empty() {
                    widgets::empty_state(
                        ui,
                        Icon::Folder,
                        app.t("No folders yet", "还没有文件夹"),
                        app.t(
                            "Add a folder to start building your library.",
                            "添加文件夹开始建立曲库。",
                        ),
                        palette,
                    );
                    if widgets::primary_button(
                        ui,
                        app.t("Add folder", "添加文件夹"),
                        Some(Icon::Plus),
                        palette,
                    )
                    .clicked()
                    {
                        app.add_library_folder();
                    }
                    return;
                }
                if !app.state.settings.folder_hierarchical {
                    let mut folders: Vec<std::path::PathBuf> = app
                        .folders
                        .folders
                        .values()
                        .filter(|info| !info.direct.is_empty())
                        .map(|info| info.path.clone())
                        .collect();
                    folders.sort_by_key(|p| pinyin_sort_key(&p.to_string_lossy()));
                    common::folder_grid(app, ui, palette, &folders);
                } else {
                    common::folder_grid(app, ui, palette, &roots);
                }
            });
        return;
    }

    let path = app.folder_path.clone().unwrap();
    let info = app.folders.get(&path).cloned();
    let children: Vec<std::path::PathBuf> = info
        .as_ref()
        .map(|i| i.children.clone())
        .unwrap_or_default();
    if !children.is_empty() {
        ui.label(
            RichText::new(app.t("Folders", "文件夹"))
                .font(display_font(16.0))
                .color(palette.text),
        );
        ui.add_space(8.0);
        // Sub-folders get a bounded scroll region so a folder with many
        // children still leaves room for the virtualised track table below.
        egui::ScrollArea::vertical()
            .id_salt("folder_children_scroll")
            .max_height((ui.available_height() * 0.34).clamp(90.0, 240.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                common::folder_grid(app, ui, palette, &children);
            });
        ui.add_space(6.0);
    }
    let direct: Vec<usize> = info.as_ref().map(|i| i.direct.clone()).unwrap_or_default();
    let all_under: Vec<usize> = app
        .songs
        .iter()
        .enumerate()
        .filter(|(_, s)| path_under(&s.path, &path))
        .map(|(i, _)| i)
        .collect();
    let rows = if !direct.is_empty() {
        direct.clone()
    } else {
        all_under.clone()
    };
    let rows = sort_song_indices(&app.songs, rows, app.sort, app.sort_desc);
    if rows.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("No audio files here", "这里没有音频文件"),
            app.t(
                "Try another folder or rescan.",
                "试试其他文件夹或重新扫描。",
            ),
            palette,
        );
    } else {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if direct.is_empty() {
                    app.t("All tracks here", "此文件夹中的全部歌曲")
                } else {
                    app.t("Tracks in this folder", "此文件夹中的歌曲")
                })
                .font(display_font(16.0))
                .color(palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                sort_menu(app, ui, palette, false);
            });
        });
        ui.add_space(6.0);
        let context_keys: Vec<String> = all_under
            .iter()
            .filter_map(|i| app.songs.get(*i).map(|s| s.key.clone()))
            .collect();
        common::selection_bar(app, ui, palette);
        common::song_table_list(
            app,
            ui,
            palette,
            "folder_tracks_scroll",
            &rows,
            &title,
            &context_keys,
            true,
            false,
            None,
            None,
            false,
        );
    }
}

fn playlists_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    page_header(
        app,
        ui,
        palette,
        app.t("Playlists", "歌单"),
        app.t(
            "Hand-built sets that stay on this device.",
            "保存在本机的自定义歌单。",
        ),
        |app, ui| {
            if widgets::primary_button(
                ui,
                app.t("New playlist", "新建歌单"),
                Some(Icon::Plus),
                palette,
            )
            .clicked()
            {
                app.modal = Some(Modal::NewPlaylist {
                    name: String::new(),
                    songs: app.selected_or_current_keys(),
                });
            }
            if widgets::ghost_button(
                ui,
                app.t("Import M3U", "导入 M3U"),
                Some(Icon::Upload),
                palette,
            )
            .clicked()
            {
                app.import_m3u();
            }
        },
    );
    tabs(app, ui, palette);
    ui.add_space(12.0);
    egui::ScrollArea::vertical()
        .id_salt("playlists_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            common::playlist_grid(app, ui, palette);
        });
}

fn playlists_home(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("Playlists", "歌单"))
                .font(display_font(17.0))
                .color(palette.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::ghost_button(
                ui,
                app.t("Import M3U", "导入 M3U"),
                Some(Icon::Upload),
                palette,
            )
            .clicked()
            {
                app.import_m3u();
            }
            if widgets::primary_button(
                ui,
                app.t("New playlist", "新建歌单"),
                Some(Icon::Plus),
                palette,
            )
            .clicked()
            {
                app.modal = Some(Modal::NewPlaylist {
                    name: String::new(),
                    songs: app.selected_or_current_keys(),
                });
            }
        });
    });
    ui.add_space(10.0);
    common::playlist_grid(app, ui, palette);
}

fn songs_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    song_collection_page(app, ui, palette, false);
}

fn favorites_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    song_collection_page(app, ui, palette, true);
}

fn song_collection_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, favorites: bool) {
    let (sort, desc) = if favorites {
        (app.favorite_sort, app.favorite_sort_desc)
    } else {
        (app.sort, app.sort_desc)
    };
    let indices = if favorites {
        let rows: Vec<usize> = app
            .songs
            .iter()
            .enumerate()
            .filter(|(_, song)| song.favorite)
            .map(|(index, _)| index)
            .collect();
        sort_favorite_indices(&app.songs, rows, sort, desc)
    } else {
        filter_and_sort(&app.songs, "", sort, desc, None, None)
    };
    let keys: Vec<String> = indices.iter().map(|i| app.songs[*i].key.clone()).collect();
    let count = indices.len();
    let total: f64 = indices.iter().map(|i| app.songs[*i].duration).sum();
    page_header(
        app,
        ui,
        palette,
        if favorites {
            app.t("Favorites", "我喜欢")
        } else {
            app.t("Songs", "歌曲")
        },
        &format!(
            "{}  ·  {}",
            tracks(app.lang(), count),
            crate::i18n::total_duration(app.lang(), total)
        ),
        |app, ui| {
            if widgets::primary_button(ui, app.t("Play all", "全部播放"), Some(Icon::Play), palette)
                .clicked()
                && !keys.is_empty()
            {
                let name = if favorites {
                    app.t("Favorites", "我喜欢").to_owned()
                } else {
                    app.t("All songs", "所有歌曲").to_owned()
                };
                app.play_context(keys.clone(), 0, &name);
            }
            if widgets::ghost_button(ui, app.t("Shuffle", "随机"), Some(Icon::Shuffle), palette)
                .clicked()
                && !keys.is_empty()
            {
                let name = if favorites {
                    app.t("Favorites", "我喜欢").to_owned()
                } else {
                    app.t("All songs", "所有歌曲").to_owned()
                };
                app.play_shuffled_context(keys.clone(), &name);
            }
            sort_menu(app, ui, palette, favorites);
        },
    );
    ui.horizontal(|ui| {
        if widgets::chip(ui, app.t("Select all", "全选"), false, palette).clicked() {
            let all: Vec<String> = indices.iter().map(|i| app.songs[*i].key.clone()).collect();
            app.select_all(all);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::chip(
                ui,
                app.t("Selection mode", "多选"),
                app.selection_mode,
                palette,
            )
            .clicked()
            {
                app.selection_mode = !app.selection_mode;
                if !app.selection_mode {
                    app.selected.clear();
                }
            }
        });
    });
    ui.add_space(6.0);
    common::selection_bar(app, ui, palette);
    if indices.is_empty() {
        if favorites {
            widgets::empty_state(
                ui,
                Icon::Heart,
                app.t("No favorites yet", "还没有喜欢的歌曲"),
                app.t(
                    "Tap the heart beside a song to save it here.",
                    "点击歌曲旁的心形即可收藏到这里。",
                ),
                palette,
            );
        } else {
            widgets::empty_state(
                ui,
                Icon::Music,
                app.t("Nothing here yet", "这里还没有歌曲"),
                app.t(
                    "Add a music folder in Settings, then rescan.",
                    "在设置中添加音乐文件夹，然后重新扫描。",
                ),
                palette,
            );
        }
        return;
    }

    let available_height = ui.available_height();
    // The A-Z rail follows the active sort: initials exist for title,
    // filename, artist and album. Duration/plays/date/track sorts have no
    // meaningful initial, so the rail is hidden instead of jumping to a title
    // position that does not match the visible order.
    let sort_has_index = common::sort_has_index(sort);
    ui.horizontal_top(|ui| {
        let rail_width = if sort_has_index { 20.0 } else { 0.0 };
        let rail_gap = if sort_has_index { 8.0 } else { 0.0 };
        let table_width = (ui.available_width() - rail_width - rail_gap).max(320.0);
        ui.allocate_ui_with_layout(
            Vec2::new(table_width, available_height),
            Layout::top_down(Align::Min),
            |ui| {
                common::song_table_list_with_sort(
                    app,
                    ui,
                    palette,
                    if favorites {
                        "favorites_scroll"
                    } else {
                        "songs_scroll"
                    },
                    &indices,
                    if favorites {
                        app.t("Favorites", "我喜欢")
                    } else {
                        app.t("Songs", "歌曲")
                    },
                    &keys,
                    true,
                    false,
                    None,
                    None,
                    false,
                    sort,
                );
            },
        );
        if !sort_has_index {
            return;
        }
        ui.add_space(4.0);
        ui.vertical(|ui| {
            let mut letters: Vec<char> = Vec::new();
            for index in &indices {
                if let Some(letter) = common::index_char_for(&app.songs[*index], sort) {
                    if !letters.contains(&letter) {
                        letters.push(letter);
                    }
                }
            }
            letters.sort();
            // Compress the rail so every initial fits the available column: a
            // 828-track library has 27 initials, which used to be cut off
            // mid-alphabet in short windows. The letters shrink with the step
            // instead of overflowing behind the player bar.
            ui.spacing_mut().item_spacing.y = 0.0;
            let rail_height = (available_height - 6.0).max(40.0);
            let step = (rail_height / letters.len().max(1) as f32).clamp(7.0, 20.0);
            let font_size = (step * 0.92).clamp(6.5, 9.0);
            for letter in letters {
                let active = app
                    .current_song()
                    .and_then(|song| common::index_char_for(song, sort))
                    == Some(letter);
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(18.0, step), Sense::click());
                // A 6.5–9 px letter is a small target; the hover pill and the
                // hand cursor tell you where the hit area is before you click.
                if response.hovered() {
                    ui.painter()
                        .rect_filled(rect, step * 0.5, with_alpha(palette.accent, 40));
                }
                let color = if active || response.hovered() {
                    palette.accent
                } else {
                    palette.muted
                };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    letter.to_string(),
                    FontId::proportional(font_size),
                    color,
                );
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked() {
                    app.jump_letter = Some(letter);
                }
            }
        });
    });
}

fn listen_stats_card(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, show_leaderboard: bool) {
    let (today, week, total) = crate::model::listen_summary(&app.state.listen_days);
    let unit = app.state.settings.stats_unit.clone();
    let lang = app.lang();
    let mut next_unit: Option<&'static str> = None;
    let mut open_leaderboard = false;
    common::card_frame(palette).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(app.t("LISTENING TIME", "听歌时长").to_uppercase())
                        .font(FontId::proportional(9.5))
                        .color(palette.faint)
                        .strong(),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format_listen_time(total, &unit, lang))
                        .font(display_font(24.0))
                        .color(palette.text),
                );
                ui.label(
                    RichText::new(app.t("All time", "累计"))
                        .size(10.0)
                        .color(palette.muted),
                );
            });
            ui.add_space(26.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(app.t("Today", "今日"))
                        .size(10.0)
                        .color(palette.muted),
                );
                ui.label(
                    RichText::new(format_listen_time(today, &unit, lang))
                        .font(display_font(16.0))
                        .color(palette.text),
                );
            });
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(app.t("This week", "本周"))
                        .size(10.0)
                        .color(palette.muted),
                );
                ui.label(
                    RichText::new(format_listen_time(week, &unit, lang))
                        .font(display_font(16.0))
                        .color(palette.text),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if show_leaderboard
                    && widgets::ghost_button(
                        ui,
                        app.t("Leaderboard", "排行榜"),
                        Some(Icon::Gauge),
                        palette,
                    )
                    .clicked()
                {
                    open_leaderboard = true;
                }
                // The row is right-to-left, so add the units in reverse order
                // to keep Auto / Minutes / Hours reading left to right.
                let labels = [
                    (app.t("Hours", "小时"), unit == "hours"),
                    (app.t("Minutes", "分钟"), unit == "minutes"),
                    (app.t("Auto", "自动"), unit == "auto"),
                ];
                if let Some(index) = common::segmented(ui, palette, &labels) {
                    next_unit = Some(["hours", "minutes", "auto"][index]);
                }
            });
        });
    });
    if let Some(unit) = next_unit {
        app.state.settings.stats_unit = unit.to_owned();
        app.mark_dirty();
    }
    if open_leaderboard {
        app.navigate(Page::MostPlayed);
    }
    ui.add_space(8.0);
}

fn format_listen_time(seconds: u64, unit: &str, lang: Language) -> String {
    let minutes = seconds / 60;
    let hours = minutes / 60;
    let rest = minutes % 60;
    match unit {
        "minutes" => {
            if seconds > 0 && minutes == 0 {
                if lang == Language::Zh {
                    "<1 分钟".to_owned()
                } else {
                    "<1 min".to_owned()
                }
            } else {
                format!(
                    "{minutes} {}",
                    if lang == Language::Zh {
                        "分钟"
                    } else {
                        "min"
                    }
                )
            }
        }
        "hours" => {
            if seconds > 0 && seconds < 360 {
                if lang == Language::Zh {
                    "<0.1 小时".to_owned()
                } else {
                    "<0.1 h".to_owned()
                }
            } else {
                format!(
                    "{:.1} {}",
                    seconds as f64 / 3600.0,
                    if lang == Language::Zh { "小时" } else { "h" }
                )
            }
        }
        _ => {
            if seconds > 0 && minutes == 0 {
                return if lang == Language::Zh {
                    "<1 分钟".to_owned()
                } else {
                    "<1 min".to_owned()
                };
            }
            if hours == 0 {
                format!(
                    "{minutes} {}",
                    if lang == Language::Zh {
                        "分钟"
                    } else {
                        "min"
                    }
                )
            } else if rest == 0 {
                format!(
                    "{hours} {}",
                    if lang == Language::Zh { "小时" } else { "h" }
                )
            } else {
                format!(
                    "{hours} {} {rest} {}",
                    if lang == Language::Zh { "小时" } else { "h" },
                    if lang == Language::Zh { "分" } else { "min" }
                )
            }
        }
    }
}

fn sort_menu(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, favorites: bool) {
    let (current_sort, current_desc) = if favorites {
        (app.favorite_sort, app.favorite_sort_desc)
    } else {
        (app.sort, app.sort_desc)
    };
    let label = sort_label(app, current_sort, favorites);
    let selected = format!("{label} {}", if current_desc { "↓" } else { "↑" });
    #[cfg(debug_assertions)]
    if std::env::var_os("LILT_SORT_MENU").is_some() {
        // Screenshot automation: open the sort picker without a click.
        let button_id = ui.make_persistent_id(egui::IdSalt::new("sort_combo"));
        egui::Popup::open_id(ui.ctx(), button_id.with("popup"));
    }
    egui::ComboBox::from_id_salt("sort_combo")
        .selected_text(RichText::new(selected).size(11.0).color(palette.muted))
        .width(130.0)
        .show_ui(ui, |ui| {
            for sort in SortMode::ALL {
                let active = current_sort == sort;
                let text = if active {
                    format!(
                        "{} {}",
                        sort_label(app, sort, favorites),
                        if current_desc { "↓" } else { "↑" }
                    )
                } else {
                    sort_label(app, sort, favorites).to_owned()
                };
                if ui.selectable_label(active, text).clicked() {
                    if active {
                        // Tapping the current field flips its direction and
                        // keeps the menu open so the next tap can flip back.
                        if favorites {
                            app.favorite_sort_desc = !current_desc;
                        } else {
                            app.sort_desc = !current_desc;
                        }
                    } else if favorites {
                        app.favorite_sort = sort;
                        app.favorite_sort_desc = sort.default_descending();
                        ui.close();
                    } else {
                        app.sort = sort;
                        app.sort_desc = sort.default_descending();
                        ui.close();
                    }
                    // A pending A-Z jump belongs to the previous order; the
                    // letters it names may not even exist after switching to a
                    // non-alphabetical sort.
                    app.jump_letter = None;
                }
            }
        });
}

fn sort_label(app: &LiltApp, sort: SortMode, favorites: bool) -> &'static str {
    match sort {
        SortMode::Title => app.t("Title", "标题"),
        SortMode::Artist => app.t("Artist", "艺术家"),
        SortMode::Album => app.t("Album", "专辑"),
        SortMode::Duration => app.t("Duration", "时长"),
        SortMode::DateAdded if favorites => app.t("Date favorited", "收藏时间"),
        SortMode::DateAdded => app.t("Date added", "添加时间"),
        SortMode::LastPlayed => app.t("Last played", "最近播放"),
        SortMode::Plays => app.t("Play count", "播放次数"),
        SortMode::Track => app.t("Track number", "音轨号"),
        SortMode::Filename => app.t("Filename", "文件名"),
    }
}

fn albums_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let album_count = app.albums.len();
    page_header(
        app,
        ui,
        palette,
        app.t("Albums", "专辑"),
        &format!(
            "{}  ·  {}",
            albums(app.lang(), album_count),
            app.t("Covers are drawn locally", "封面由本机生成")
        ),
        |_app, _ui| {},
    );
    egui::ScrollArea::vertical()
        .id_salt("albums_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let indices: Vec<usize> = (0..app.albums.len()).collect();
            common::album_grid(app, ui, palette, &indices);
            if app.albums.is_empty() {
                widgets::empty_state(
                    ui,
                    Icon::Disc,
                    app.t("No albums yet", "还没有专辑"),
                    app.t(
                        "Scan a folder with tagged music.",
                        "扫描带标签的音乐文件夹。",
                    ),
                    palette,
                );
            }
        });
}

fn artists_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    page_header(
        app,
        ui,
        palette,
        app.t("Artists", "艺术家"),
        &format!(
            "{}  ·  {}",
            app.artists.len(),
            app.t("Everything grouped by performer", "按表演者归类")
        ),
        |_app, _ui| {},
    );
    egui::ScrollArea::vertical()
        .id_salt("artists_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            common::artist_list(app, ui, palette);
        });
}

fn queues_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    page_header(
        app,
        ui,
        palette,
        app.t("Queues", "队列"),
        &format!(
            "{} / {}  ·  {}",
            app.state.queues.len(),
            MAX_QUEUES,
            app.t(
                "Each queue remembers its own place",
                "每个队列记住自己的播放位置"
            )
        ),
        |app, ui| {
            if widgets::primary_button(
                ui,
                app.t("New queue", "新建队列"),
                Some(Icon::Plus),
                palette,
            )
            .clicked()
            {
                app.new_queue_dialog();
            }
        },
    );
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
    let queues = app.state.queues.clone();
    egui::ScrollArea::vertical()
        .id_salt("queues_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for queue in queues {
                let active = queue.id == app.state.active_queue;
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 78.0), Sense::click());
                if active {
                    ui.painter()
                        .rect_filled(rect, 11.0, with_alpha(palette.accent, 12));
                } else if response.hovered() {
                    ui.painter().rect_filled(rect, 11.0, palette.surface_hi);
                }
                let art = Rect::from_min_size(
                    egui::pos2(rect.left() + 14.0, rect.center().y - 24.0),
                    Vec2::splat(48.0),
                );
                widgets::draw_cover(ui.painter(), art, &queue.name, palette);
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 74.0, rect.top() + 12.0),
                    egui::pos2(rect.right() - 220.0, rect.bottom() - 8.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 74.0, rect.top() + 27.0),
                    Align2::LEFT_CENTER,
                    &queue.name,
                    FontId::proportional(13.5),
                    palette.text,
                );
                let current_title = queue
                    .songs
                    .get(queue.index)
                    .and_then(|key| app.song_by_key(key))
                    .map(|s| s.display_title().to_owned())
                    .unwrap_or_else(|| app.t("Empty queue", "空队列").to_owned());
                clip.text(
                    egui::pos2(rect.left() + 74.0, rect.top() + 47.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{}  ·  {}  ·  {}",
                        tracks(app.lang(), queue.songs.len()),
                        current_title,
                        if active {
                            app.t("Active", "当前")
                        } else {
                            app.t("Saved", "已保存")
                        }
                    ),
                    FontId::proportional(10.0),
                    palette.muted,
                );
                let mut resume = false;
                let mut rename = false;
                let mut delete = false;
                let mut export = false;
                let mut load_playlist = false;
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(Rect::from_min_max(
                        egui::pos2(rect.right() - 200.0, rect.top() + 22.0),
                        egui::pos2(rect.right() - 14.0, rect.bottom() - 22.0),
                    )),
                    |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.menu_button("···", |ui| {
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
                            });
                            if widgets::ghost_button(
                                ui,
                                if active {
                                    app.t("Current", "当前")
                                } else {
                                    app.t("Resume", "继续")
                                },
                                Some(Icon::Play),
                                palette,
                            )
                            .clicked()
                            {
                                resume = true;
                            }
                        });
                    },
                );
                if response.clicked() {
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
                        action: crate::app::ConfirmAction::DeleteQueue(queue.id),
                    });
                }
                if export {
                    app.export_queue_m3u(queue.id);
                }
                if load_playlist {
                    app.modal = Some(Modal::LoadQueueFromPlaylist { queue_id: queue.id });
                }
                widgets::divider(ui, palette);
            }
        });
}

fn queue_detail(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, id: u64) {
    let Some(queue) = app.state.queue_by_id(id).cloned() else {
        widgets::empty_state(ui, Icon::Queue, "Queue not found", "", palette);
        return;
    };
    let keys: Vec<String> = queue.songs.clone();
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
            RichText::new(format!(
                "{} {} / {}",
                app.t("Queue", "队列"),
                app.state
                    .queues
                    .iter()
                    .position(|q| q.id == id)
                    .unwrap_or(0)
                    + 1,
                app.state.queues.len()
            ))
            .size(10.5)
            .color(palette.faint),
        );
    });
    if back {
        app.detail = None;
        app.page = Page::Queues;
        return;
    }
    ui.add_space(4.0);
    page_header(
        app,
        ui,
        palette,
        &queue.name,
        &format!(
            "{}  ·  {}",
            tracks(app.lang(), queue.songs.len()),
            if queue.id == app.state.active_queue {
                app.t("Currently selected", "当前选中")
            } else {
                app.t("Saved for later", "稍后播放")
            }
        ),
        |app, ui| {
            if widgets::primary_button(ui, app.t("Resume", "继续播放"), Some(Icon::Play), palette)
                .clicked()
            {
                app.switch_queue(queue.id, true);
            }
            if widgets::ghost_button(
                ui,
                app.t("Export M3U", "导出 M3U"),
                Some(Icon::Download),
                palette,
            )
            .clicked()
            {
                app.export_queue_m3u(queue.id);
            }
            if icons::icon_button(
                ui,
                Icon::Edit,
                30.0,
                palette.muted,
                palette.surface_hi,
                app.t("Rename", "重命名"),
            )
            .clicked()
            {
                app.modal = Some(Modal::RenameQueue {
                    id: queue.id,
                    name: queue.name.clone(),
                });
            }
        },
    );
    if keys.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Queue,
            app.t("This queue is empty", "这个队列是空的"),
            app.t(
                "Tap the queue icon on any song row to add a track.",
                "在任意歌曲行点队列图标即可加入。",
            ),
            palette,
        );
        return;
    }
    let rows: Vec<usize> = queue
        .songs
        .iter()
        .filter_map(|key| app.songs.iter().position(|s| &s.key == key))
        .collect();
    common::song_table_list(
        app,
        ui,
        palette,
        "queue_detail_scroll",
        &rows,
        &queue.name,
        &keys,
        true,
        false,
        None,
        Some(queue.id),
        true,
    );
}

fn playlist_detail(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, id: u64) {
    let Some(playlist) = app.state.playlist_by_id(id).cloned() else {
        widgets::empty_state(ui, Icon::List, "Playlist not found", "", palette);
        return;
    };
    let keys: Vec<String> = playlist.songs.clone();
    let rows: Vec<usize> = playlist
        .songs
        .iter()
        .filter_map(|key| app.songs.iter().position(|s| &s.key == key))
        .collect();
    let playable_keys: Vec<String> = rows
        .iter()
        .map(|index| app.songs[*index].key.clone())
        .collect();
    let missing = keys.len().saturating_sub(rows.len());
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
            RichText::new(app.t("Playlists", "歌单"))
                .size(10.5)
                .color(palette.faint),
        );
    });
    if back {
        app.detail = None;
        app.page = Page::Playlists;
        return;
    }
    let size = (ui.available_width() * 0.19).clamp(120.0, 180.0);
    ui.horizontal(|ui| {
        widgets::draw_cover(
            ui.painter(),
            Rect::from_min_size(ui.cursor().min, Vec2::splat(size)),
            &playlist.name,
            palette,
        );
        ui.allocate_space(Vec2::splat(size));
        ui.add_space(22.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(app.t("PLAYLIST", "歌单"))
                    .size(9.5)
                    .color(palette.faint)
                    .strong(),
            );
            ui.label(
                RichText::new(&playlist.name)
                    .font(display_font(30.0))
                    .color(palette.text),
            );
            ui.label(
                RichText::new(if missing > 0 {
                    format!(
                        "{}  ·  {}  ·  {} {}",
                        tracks(app.lang(), rows.len()),
                        crate::i18n::total_duration(
                            app.lang(),
                            rows.iter().map(|i| app.songs[*i].duration).sum(),
                        ),
                        missing,
                        app.t("missing", "首失效")
                    )
                } else {
                    format!(
                        "{}  ·  {}",
                        tracks(app.lang(), rows.len()),
                        crate::i18n::total_duration(
                            app.lang(),
                            rows.iter().map(|i| app.songs[*i].duration).sum(),
                        )
                    )
                })
                .size(11.5)
                .color(palette.muted),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, app.t("Play", "播放"), Some(Icon::Play), palette)
                    .clicked()
                    && !keys.is_empty()
                {
                    let name = playlist.name.clone();
                    app.play_context(keys.clone(), 0, &name);
                }
                if widgets::ghost_button(
                    ui,
                    app.t("Add songs", "添加歌曲"),
                    Some(Icon::Plus),
                    palette,
                )
                .clicked()
                {
                    app.open_add_songs_to_playlist(playlist.id);
                }
                if missing > 0
                    && widgets::ghost_button(
                        ui,
                        app.t("Locate missing", "定位失效文件"),
                        Some(Icon::Locate),
                        palette,
                    )
                    .clicked()
                {
                    app.open_missing_files();
                }
                if widgets::ghost_button(ui, app.t("Export", "导出"), Some(Icon::Download), palette)
                    .clicked()
                {
                    app.export_playlist_m3u(playlist.id);
                }
                if icons::icon_button(
                    ui,
                    Icon::Edit,
                    30.0,
                    palette.muted,
                    palette.surface_hi,
                    app.t("Rename", "重命名"),
                )
                .clicked()
                {
                    app.modal = Some(Modal::RenamePlaylist {
                        id: playlist.id,
                        name: playlist.name.clone(),
                    });
                }
                if icons::icon_button(
                    ui,
                    Icon::Trash,
                    30.0,
                    palette.danger,
                    palette.surface_hi,
                    app.t("Delete", "删除"),
                )
                .clicked()
                {
                    app.modal = Some(Modal::Confirm {
                        title: app.t("Delete playlist?", "删除歌单？").to_owned(),
                        body: app
                            .t("Songs stay in your library.", "歌曲仍会保留在曲库中。")
                            .to_owned(),
                        action: crate::app::ConfirmAction::DeletePlaylist(playlist.id),
                    });
                }
            });
        });
    });
    ui.add_space(14.0);
    if rows.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("This playlist is empty", "这个歌单是空的"),
            app.t(
                "Use Add songs above to build this playlist.",
                "点击上方「添加歌曲」把歌曲加入这个歌单。",
            ),
            palette,
        );
    } else {
        common::song_table_list(
            app,
            ui,
            palette,
            "playlist_detail_scroll",
            &rows,
            &playlist.name,
            &playable_keys,
            missing == 0,
            false,
            Some(playlist.id),
            None,
            true,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PlayedKind {
    Most,
    Recent,
    History,
}

fn played_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, kind: PlayedKind) {
    let (title, subtitle) = match kind {
        PlayedKind::Most => (
            app.t("Leaderboard", "排行榜"),
            app.t(
                "Ranked by how many times you played each song.",
                "按歌曲播放次数排名。",
            ),
        ),
        PlayedKind::Recent => (
            app.t("Recently added", "最近添加"),
            app.t("Newest files in the library.", "曲库中最新加入的文件。"),
        ),
        PlayedKind::History => (
            app.t("History", "播放历史"),
            app.t(
                "A local record of what you played.",
                "仅保存在本机的播放记录。",
            ),
        ),
    };
    let (sort, desc) = match kind {
        PlayedKind::Most => (SortMode::Plays, true),
        PlayedKind::Recent => (SortMode::DateAdded, true),
        PlayedKind::History => (SortMode::LastPlayed, true),
    };
    let mut indices = filter_and_sort(&app.songs, "", sort, desc, None, None);
    if kind == PlayedKind::History {
        indices.retain(|i| app.songs[*i].last_played.is_some());
    }
    if kind == PlayedKind::Most {
        indices.retain(|i| app.songs[*i].play_count > 0);
    }
    let keys: Vec<String> = indices.iter().map(|i| app.songs[*i].key.clone()).collect();
    let count = indices.len();
    page_header(
        app,
        ui,
        palette,
        title,
        &format!("{}  ·  {}", tracks(app.lang(), count), subtitle),
        |app, ui| {
            if kind == PlayedKind::Most {
                if widgets::ghost_button(
                    ui,
                    app.t("Export CSV", "导出 CSV"),
                    Some(Icon::Download),
                    palette,
                )
                .clicked()
                {
                    app.export_most_played_csv();
                }
            }
            if kind == PlayedKind::History {
                if widgets::ghost_button(
                    ui,
                    app.t("Clear history", "清除历史"),
                    Some(Icon::Trash),
                    palette,
                )
                .clicked()
                {
                    app.modal = Some(Modal::Confirm {
                        title: app
                            .t("Clear playback history?", "清除播放历史？")
                            .to_owned(),
                        body: app
                            .t(
                                "Play counts and last positions will be reset.",
                                "播放次数和上次位置将被清空。",
                            )
                            .to_owned(),
                        action: crate::app::ConfirmAction::ClearHistory,
                    });
                }
            }
        },
    );
    if kind == PlayedKind::Most {
        listen_stats_card(app, ui, palette, false);
    }
    if indices.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Gauge,
            app.t("Not enough listening yet", "还没有足够的播放记录"),
            app.t("Play a few songs and come back.", "播放几首歌后再来看看。"),
            palette,
        );
        return;
    }
    common::song_table_list(
        app,
        ui,
        palette,
        format!("played_scroll_{:?}", kind),
        &indices,
        title,
        &keys,
        true,
        kind == PlayedKind::Most,
        None,
        None,
        false,
    );
}

fn bookmarks_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    struct Entry {
        key: String,
        title: String,
        artist: String,
        position: f64,
        note: String,
        created: u64,
    }
    let mut entries: Vec<Entry> = Vec::new();
    for song in &app.songs {
        if let Some(extra) = app.state.songs.get(&song.key) {
            for bookmark in &extra.bookmarks {
                entries.push(Entry {
                    key: song.key.clone(),
                    title: song.display_title().to_owned(),
                    artist: song.display_artist().to_owned(),
                    position: bookmark.position,
                    note: bookmark.note.clone(),
                    created: bookmark.created,
                });
            }
        }
    }
    entries.sort_by(|a, b| b.created.cmp(&a.created));
    page_header(
        app,
        ui,
        palette,
        app.t("Bookmarks & notes", "书签与笔记"),
        &format!("{} saved moments", entries.len()),
        |_app, _ui| {},
    );
    if entries.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Bookmark,
            app.t("No bookmarks yet", "还没有书签"),
            app.t(
                "Use the ··· menu on a song to leave a note at a moment.",
                "在歌曲的 ··· 菜单里记录一段笔记。",
            ),
            palette,
        );
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("bookmarks_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in entries {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 9.0, palette.surface_hi);
                }
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(rect.left() + 24.0, rect.center().y),
                        Vec2::splat(18.0),
                    ),
                    Icon::Bookmark,
                    palette.accent,
                    1.5,
                );
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 48.0, rect.top() + 8.0),
                    egui::pos2(rect.right() - 70.0, rect.bottom() - 4.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 48.0, rect.top() + 20.0),
                    Align2::LEFT_CENTER,
                    format!("{} — {}", entry.title, entry.artist),
                    FontId::proportional(12.0),
                    palette.text,
                );
                let note_text = if entry.note.is_empty() {
                    app.t("No note", "无笔记")
                } else {
                    entry.note.as_str()
                };
                clip.text(
                    egui::pos2(rect.left() + 48.0, rect.top() + 39.0),
                    Align2::LEFT_CENTER,
                    format!("{}  ·  {}", format_duration(entry.position), note_text),
                    FontId::proportional(10.5),
                    palette.muted,
                );
                ui.painter().text(
                    egui::pos2(rect.right() - 16.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    format_duration(entry.position),
                    FontId::monospace(10.0),
                    palette.faint,
                );
                if response.clicked() {
                    app.jump_to_bookmark(&entry.key, entry.position);
                }
                widgets::divider(ui, palette);
            }
        });
}

fn equalizer_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let mut profile = app.active_eq.clone();
    let mut changed = false;
    let mut enabled = app.state.settings.eq_enabled;
    page_header(
        app,
        ui,
        palette,
        app.t("Equalizer", "均衡器"),
        app.t(
            "Ten bands, shaped in real time. Profiles follow the output device.",
            "十段实时调整，按输出设备保存。",
        ),
        |app, ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if enabled {
                        app.t("On", "开")
                    } else {
                        app.t("Off", "关")
                    })
                    .size(11.0)
                    .color(if enabled {
                        palette.accent
                    } else {
                        palette.muted
                    }),
                );
                if widgets::toggle_switch(ui, &mut enabled, palette).clicked() {
                    app.set_eq_enabled(enabled);
                    changed = true;
                }
            });
        },
    );
    let wide_devices = ui.available_width() >= 620.0;
    if wide_devices {
        ui.horizontal(|ui| {
            for device in DeviceProfile::ALL {
                let selected = app.state.settings.eq_device == device;
                if widgets::chip(ui, device.label_en(), selected, palette).clicked() {
                    app.switch_eq_device(device);
                    profile = app.active_eq.clone();
                    enabled = app.state.settings.eq_enabled;
                    changed = true;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::ghost_button(ui, app.t("Reset", "重置"), Some(Icon::Refresh), palette)
                    .clicked()
                {
                    profile.apply_preset("Flat");
                    profile.preamp_mode = PreampMode::Off;
                    profile.headroom_db = 6.0;
                    profile.boost_db = 2.0;
                    profile.bass = 0.0;
                    profile.virtualizer = 0.0;
                    profile.balance = 100.0;
                    changed = true;
                }
            });
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            for device in DeviceProfile::ALL {
                let selected = app.state.settings.eq_device == device;
                if widgets::chip(ui, device.label_en(), selected, palette).clicked() {
                    app.switch_eq_device(device);
                    profile = app.active_eq.clone();
                    enabled = app.state.settings.eq_enabled;
                    changed = true;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::ghost_button(ui, app.t("Reset", "重置"), Some(Icon::Refresh), palette)
                    .clicked()
                {
                    profile.apply_preset("Flat");
                    profile.preamp_mode = PreampMode::Off;
                    profile.headroom_db = 6.0;
                    profile.boost_db = 2.0;
                    profile.bass = 0.0;
                    profile.virtualizer = 0.0;
                    profile.balance = 100.0;
                    changed = true;
                }
            });
        });
    }
    ui.add_space(10.0);
    egui::ScrollArea::vertical()
        .id_salt("equalizer_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::symmetric(18, 16))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(app.t("Response", "响应曲线"))
                                .font(display_font(15.0))
                                .color(palette.text),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = format!(
                                "{}  {:+.1} dB",
                                app.t("Preamp", "前级"),
                                profile.preamp_db()
                            );
                            ui.label(RichText::new(label).size(10.0).color(palette.muted));
                        });
                    });
                    ui.add_space(4.0);
                    widgets::eq_curve(ui, &profile.gains, enabled, palette, 64.0);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(app.t("PRESETS", "预设"))
                            .size(9.0)
                            .color(palette.faint)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        // The target's 22 ten-band presets from `c50.<clinit>`.
                        for preset in EQ_PRESETS {
                            let selected = profile.preset == preset;
                            if widgets::chip(ui, preset, selected, palette).clicked() {
                                profile.apply_preset(preset);
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let group_width = 520.0;
                        ui.add_space(((ui.available_width() - group_width) / 2.0).max(0.0));
                        for band in 0..EQ_BANDS {
                            ui.vertical(|ui| {
                                ui.set_width(46.0);
                                ui.label(
                                    RichText::new(format!("{:+.1}", profile.gains[band]))
                                        .size(8.5)
                                        .color(palette.muted),
                                );
                                if widgets::vertical_fader(
                                    ui,
                                    &mut profile.gains[band],
                                    palette,
                                    72.0,
                                ) {
                                    profile.preset = "Custom".to_owned();
                                    changed = true;
                                }
                                let freq = EQ_FREQUENCIES[band];
                                let label = if freq >= 1000.0 {
                                    format!("{:.0}k", freq / 1000.0)
                                } else if (freq.fract()).abs() > 0.01 {
                                    format!("{freq:.1}")
                                } else {
                                    format!("{freq:.0}")
                                };
                                ui.label(RichText::new(label).size(8.0).color(palette.faint));
                            });
                            ui.add_space(6.0);
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().slider_width = if ui.available_width() < 620.0 {
                            70.0
                        } else {
                            110.0
                        };
                        ui.vertical(|ui| {
                            ui.set_width(if wide_devices { 200.0 } else { 160.0 });
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(
                                RichText::new(app.t("Preamp", "前级增益"))
                                    .size(11.0)
                                    .color(palette.text),
                            );
                            ui.horizontal_wrapped(|ui| {
                                if widgets::chip(
                                    ui,
                                    app.t("Off", "关闭"),
                                    profile.preamp_mode == PreampMode::Off,
                                    palette,
                                )
                                .clicked()
                                {
                                    profile.preamp_mode = PreampMode::Off;
                                    changed = true;
                                }
                                if widgets::chip(
                                    ui,
                                    app.t("Headroom", "余量"),
                                    profile.preamp_mode == PreampMode::Headroom,
                                    palette,
                                )
                                .clicked()
                                {
                                    profile.preamp_mode = PreampMode::Headroom;
                                    changed = true;
                                }
                                if widgets::chip(
                                    ui,
                                    app.t("Boost", "提升"),
                                    profile.preamp_mode == PreampMode::Boost,
                                    palette,
                                )
                                .clicked()
                                {
                                    profile.preamp_mode = PreampMode::Boost;
                                    changed = true;
                                }
                            });
                            match profile.preamp_mode {
                                PreampMode::Off => {}
                                PreampMode::Headroom => {
                                    // k_i_hdrmg_: 1..=30 dB, default 6.
                                    let mut headroom = profile.headroom_db;
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut headroom, 1.0..=30.0)
                                                .custom_formatter(|v, _| format!("-{v:.0} dB"))
                                                .show_value(true),
                                        )
                                        .changed()
                                    {
                                        profile.headroom_db = headroom;
                                        changed = true;
                                    }
                                }
                                PreampMode::Boost => {
                                    // k_i_vbg_: 1..=9 dB, default 2.
                                    let mut boost = profile.boost_db;
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut boost, 1.0..=9.0)
                                                .custom_formatter(|v, _| format!("+{v:.0} dB"))
                                                .show_value(true),
                                        )
                                        .changed()
                                    {
                                        profile.boost_db = boost;
                                        changed = true;
                                    }
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width(130.0);
                            ui.label(
                                RichText::new(app.t("Bass boost", "低音增强"))
                                    .size(11.0)
                                    .color(palette.text),
                            );
                            let response = ui.add(
                                egui::Slider::new(&mut profile.bass, 0.0..=1.0)
                                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                    .show_value(true),
                            );
                            if response.changed() {
                                changed = true;
                            }
                        });
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width(130.0);
                            ui.label(
                                RichText::new(app.t("Virtualizer", "虚拟环绕"))
                                    .size(11.0)
                                    .color(palette.text),
                            );
                            let response = ui.add(
                                egui::Slider::new(&mut profile.virtualizer, 0.0..=1.0)
                                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                    .show_value(true),
                            );
                            if response.changed() {
                                changed = true;
                            }
                        });
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width(130.0);
                            ui.label(
                                RichText::new(app.t("Balance", "左右平衡"))
                                    .size(11.0)
                                    .color(palette.text),
                            );
                            let response = ui.add(
                                egui::Slider::new(&mut profile.balance, 0.0..=200.0)
                                    .custom_formatter(|v, _| {
                                        let v = v.round() as i32;
                                        match v {
                                            100 => "Center".to_owned(),
                                            v if v < 100 => format!("L {v}"),
                                            v => format!("R {}", v - 100),
                                        }
                                    })
                                    .show_value(true),
                            );
                            if response.changed() {
                                changed = true;
                            }
                        });
                    });
                    if let Some(suggested) = profile.suggested_headroom_db() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} -{suggested:.0} dB ({})",
                                    app.t("Suggested headroom", "建议余量"),
                                    app.t("to keep peaks at +6 dB", "峰值保持在 +6 dB 以内")
                                ))
                                .size(10.0)
                                .color(palette.muted),
                            );
                            if widgets::ghost_button(
                                ui,
                                app.t("Use", "使用"),
                                Some(Icon::Check),
                                palette,
                            )
                            .clicked()
                            {
                                profile.preamp_mode = PreampMode::Headroom;
                                profile.headroom_db = suggested.clamp(1.0, 30.0);
                                changed = true;
                            }
                        });
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let color = if app.playing && enabled {
                            palette.good
                        } else {
                            palette.faint
                        };
                        ui.painter().circle_filled(
                            ui.cursor().min + Vec2::new(4.0, 8.0),
                            3.0,
                            color,
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(if app.playing && enabled {
                                app.t("Applied to the current output", "已应用到当前输出")
                            } else {
                                app.t("Changes are remembered for this device", "改动会按设备保存")
                            })
                            .size(10.0)
                            .color(color),
                        );
                    });
                });
        });
    if changed {
        app.set_eq_profile(profile);
    }
}

fn online_lyrics_card(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    card_frame(palette).show(ui, |ui| {
        common::section_title(
            ui,
            palette,
            app.t("Online lyrics", "在线歌词"),
            app.t(
                "When a song starts without lyrics, the domestic services (NetEase, QQ Music) are queried first and LRCLIB is the fallback. The AI fallback only runs from the button in the lyrics panel.",
                "歌曲开始播放且没有歌词时，优先查询国内源（网易云音乐、QQ音乐），找不到时回退 LRCLIB。AI 兜底只在歌词面板点击按钮时请求。",
            ),
        );
        ui.add_space(6.0);
        let mut online = app.state.settings.online_lyrics;
        setting_row(
            ui,
            palette,
            app.t("Fetch lyrics while playing", "播放时获取歌词"),
            app.t(
                "Only the title, artist, album and duration are sent. Audio files and paths stay on this device.",
                "只发送歌名、艺术家、专辑和时长；音频文件和路径不会上传。",
            ),
            |ui| {
                if widgets::toggle_switch(ui, &mut online, palette).clicked() {
                    app.state.settings.online_lyrics = online;
                    app.mark_dirty();
                }
            },
        );
        ui.add_space(8.0);
        let mut provider_pref = app.state.settings.lyrics_provider.clone();
        let provider_label = match provider_pref.as_str() {
            "netease" => app.t("Netease Cloud Music", "网易云音乐"),
            "qq" => app.t("QQ Music", "QQ音乐"),
            "lrclib" => "LRCLIB",
            _ => app.t(
                "Automatic (Netease → QQ → LRCLIB)",
                "自动（网易云 → QQ → LRCLIB）",
            ),
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.t("Preferred source", "首选歌词源"))
                    .size(10.5)
                    .color(palette.muted),
            );
            egui::ComboBox::from_id_salt("lyrics_provider")
                .selected_text(provider_label)
                .width(240.0)
                .show_ui(ui, |ui| {
                    for (value, en, zh) in [
                        (
                            "auto",
                            "Automatic (Netease → QQ → LRCLIB)",
                            "自动（网易云 → QQ → LRCLIB）",
                        ),
                        ("netease", "Netease Cloud Music", "网易云音乐"),
                        ("qq", "QQ Music", "QQ音乐"),
                        ("lrclib", "LRCLIB", "LRCLIB"),
                    ] {
                        if ui
                            .selectable_label(provider_pref == value, app.t(en, zh))
                            .clicked()
                        {
                            provider_pref = value.to_owned();
                        }
                    }
                });
        });
        if provider_pref != app.state.settings.lyrics_provider {
            app.state.settings.lyrics_provider = provider_pref;
            // A cached miss from the previous source must not hide the new one.
            app.lyrics_fetch_cache.clear();
            app.lyrics_search_hits.clear();
            app.lyrics_status.clear();
            app.mark_dirty();
        }
        ui.add_space(6.0);
        let mut simplified = app.state.settings.lyrics_simplified;
        setting_row(
            ui,
            palette,
            app.t("Convert to Simplified Chinese", "转换为简体中文"),
            app.t(
                "Traditional characters from a service or from LRCLIB are converted before saving. Timestamps are untouched.",
                "把国内源或 LRCLIB 返回的繁体字转成简体后再保存，时间轴不变。",
            ),
            |ui| {
                if widgets::toggle_switch(ui, &mut simplified, palette).clicked() {
                    app.state.settings.lyrics_simplified = simplified;
                    app.mark_dirty();
                }
            },
        );
        ui.add_space(6.0);
        let mut translation = app.state.settings.lyrics_translation;
        setting_row(
            ui,
            palette,
            app.t("Show translation", "显示翻译"),
            app.t(
                "Foreign songs get the service's Chinese translation under each line.",
                "外语歌曲会在每行下方显示歌词源提供的中文翻译。",
            ),
            |ui| {
                if widgets::toggle_switch(ui, &mut translation, palette).clicked() {
                    app.state.settings.lyrics_translation = translation;
                    app.mark_dirty();
                }
            },
        );
        ui.add_space(8.0);
        widgets::divider(ui, palette);
        ui.add_space(8.0);
        ui.label(
            RichText::new(app.t("AI fallback (manual)", "AI 兜底（手动）"))
                .size(11.0)
                .color(palette.text)
                .strong(),
        );
        ui.label(
            RichText::new(app.t(
                "OpenAI-compatible providers. The provider only sees the track metadata and the prompt; results are previewed before saving.",
                "OpenAI 兼容供应商，只发送歌曲元数据和提示词；结果先预览，确认后保存。",
            ))
            .size(10.0)
            .color(palette.muted),
        );
        ui.add_space(8.0);
        let provider = app.state.settings.ai_provider.clone();
        let preset = crate::lyrics_fetch::find_ai_provider(&provider);
        let mut chosen_provider: Option<String> = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.t("Provider", "供应商"))
                    .size(10.5)
                    .color(palette.muted),
            );
            egui::ComboBox::from_id_salt("ai_provider")
                .selected_text(preset.name)
                .width(240.0)
                .show_ui(ui, |ui| {
                    for option in crate::lyrics_fetch::AI_PROVIDERS {
                        if ui
                            .selectable_label(option.id == provider, option.name)
                            .clicked()
                        {
                            chosen_provider = Some(option.id.to_owned());
                        }
                    }
                });
        });
        if let Some(id) = chosen_provider {
            app.choose_ai_provider(&id);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(app.t("Base URL", "接口地址"))
                .size(10.5)
                .color(palette.muted),
        );
        let base_response = ui.add(
            egui::TextEdit::singleline(&mut app.state.settings.ai_base_url)
                .desired_width(f32::INFINITY)
                .hint_text("https://api.deepseek.com/v1")
                .text_color(palette.text),
        );
        if base_response.changed() {
            app.mark_dirty();
        }
        ui.label(
            RichText::new(app.t(
                "The app adds /v1 when the path has no version segment. Remote HTTP is rejected.",
                "路径缺少版本号时会自动补 /v1；远程 HTTP 地址会被拒绝。",
            ))
            .size(9.5)
            .color(palette.faint),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.t("Model", "模型"))
                    .size(10.5)
                    .color(palette.muted),
            );
            let model_response = ui.add(
                egui::TextEdit::singleline(&mut app.state.settings.ai_model)
                    .desired_width(260.0)
                    .hint_text("deepseek-v4-pro")
                    .text_color(palette.text),
            );
            if model_response.changed() {
                app.mark_dirty();
            }
            if widgets::ghost_button(
                ui,
                app.t("Fetch models", "获取模型"),
                Some(Icon::Refresh),
                palette,
            )
            .clicked()
            {
                app.fetch_ai_models();
            }
            if app.ai_models_loading {
                ui.add(egui::Spinner::new().size(12.0));
            }
        });
        if !app.ai_models.is_empty() {
            let mut chosen_model: Option<String> = None;
            egui::ComboBox::from_id_salt("ai_model_choices")
                .selected_text(app.state.settings.ai_model.clone())
                .width(320.0)
                .show_ui(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(220.0)
                        .show(ui, |ui| {
                            for model in &app.ai_models {
                                if ui
                                    .selectable_label(
                                        app.state.settings.ai_model == *model,
                                        model,
                                    )
                                    .clicked()
                                {
                                    chosen_model = Some(model.clone());
                                }
                            }
                        });
                });
            if let Some(model) = chosen_model {
                app.state.settings.ai_model = model;
                app.mark_dirty();
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(app.t("API Key", "API Key"))
                    .size(10.5)
                    .color(palette.muted),
            );
            let hint = if app.ai_key_saved {
                app.t("Saved; leave empty to keep it", "已加密保存；留空表示不修改")
            } else {
                app.t("Paste the provider key", "粘贴供应商的 API Key")
            };
            ui.add(
                egui::TextEdit::singleline(&mut app.ai_key_input)
                    .password(true)
                    .desired_width(220.0)
                    .hint_text(hint)
                    .text_color(palette.text),
            );
            if widgets::ghost_button(ui, app.t("Save key", "保存 Key"), Some(Icon::Check), palette)
                .clicked()
            {
                app.save_ai_key();
            }
            if app.ai_key_saved
                && widgets::ghost_button(
                    ui,
                    app.t("Remove", "移除"),
                    Some(Icon::Trash),
                    palette,
                )
                .clicked()
            {
                app.clear_ai_key();
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if widgets::ghost_button(
                ui,
                app.t("Test connection", "测试连接"),
                Some(Icon::Sparkle),
                palette,
            )
            .clicked()
            {
                app.test_ai_connection();
            }
            if app.ai_testing {
                ui.add(egui::Spinner::new().size(12.0));
            }
            if let Some((ok, message)) = &app.ai_status {
                ui.label(
                    RichText::new(message)
                        .size(10.0)
                        .color(if *ok { palette.accent } else { palette.warn }),
                );
            }
        });
        ui.add_space(8.0);
        widgets::divider(ui, palette);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    app.lyrics_fetch_cache.len(),
                    app.t("cached lookup(s)", "条获取缓存")
                ))
                .size(10.0)
                .color(palette.muted),
            );
            if widgets::ghost_button(
                ui,
                app.t("Clear cache", "清理缓存"),
                Some(Icon::Trash),
                palette,
            )
            .clicked()
            {
                app.clear_lyrics_fetch_cache();
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(app.t(
                "The AI provider may charge for requests. Model coverage varies; if one model cannot find the track, try another model. Use the preview before saving.",
                "AI 请求可能产生费用。不同模型的歌词覆盖不同；某个模型找不到时可换一个模型，结果请先预览再保存。",
            ))
            .size(9.5)
            .color(palette.faint),
        );
    });
}

fn settings_tab_label(app: &LiltApp, tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::General => app.t("General", "通用"),
        SettingsTab::Library => app.t("Library", "曲库"),
        SettingsTab::Lyrics => app.t("Lyrics", "歌词"),
        SettingsTab::Desktop => app.t("Desktop", "桌面"),
        SettingsTab::Data => app.t("Data", "数据"),
        SettingsTab::About => app.t("About", "关于"),
    }
}

fn settings_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    page_header(
        app,
        ui,
        palette,
        app.t("Settings", "设置"),
        app.t(
            "Small choices, kept on this device.",
            "所有偏好都保存在本机。",
        ),
        |_app, _ui| {},
    );
    let mut selected_tab = app.settings_tab;
    ui.horizontal_wrapped(|ui| {
        for tab in SettingsTab::ALL {
            if widgets::chip(
                ui,
                settings_tab_label(app, tab),
                selected_tab == tab,
                palette,
            )
            .clicked()
            {
                selected_tab = tab;
            }
        }
    });
    app.settings_tab = selected_tab;
    ui.add_space(10.0);
    let active_tab = app.settings_tab;
    let mut rescan = false;
    let screenshot_offset = std::env::var("LILT_SETTINGS_SCROLL")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());
    let mut settings_scroll = egui::ScrollArea::vertical()
        .id_salt(("settings_scroll", active_tab as u8))
        .max_height(ui.available_height())
        .auto_shrink([false, false]);
    if let Some(offset) = screenshot_offset {
        settings_scroll = settings_scroll.vertical_scroll_offset(offset);
    }
    settings_scroll
        .show(ui, |ui| {
            if active_tab == SettingsTab::General {
            card_frame(palette).show(ui, |ui| {
                common::section_title(ui, palette, app.t("Appearance", "外观"), "");
                ui.add_space(8.0);
                if let Some(pack) = theme_pack_picker(ui, palette, app) {
                    app.state.settings.theme_pack = pack;
                    app.mark_dirty();
                }
                ui.add_space(12.0);
                if app.state.settings.theme_pack == ThemePack::Classic {
                    // `option_base_theme` order: Light, Dark, Black, Day/Night, Follow system.
                    let theme_labels = [
                        (
                            app.t("Light", "浅色"),
                            app.state.settings.theme == ThemeMode::Light,
                        ),
                        (
                            app.t("Dark", "深色"),
                            app.state.settings.theme == ThemeMode::Dark,
                        ),
                        (
                            app.t("Black", "纯黑"),
                            app.state.settings.theme == ThemeMode::Black,
                        ),
                        (
                            app.t("Day/Night", "昼夜"),
                            app.state.settings.theme == ThemeMode::DayNight,
                        ),
                        (
                            app.t("System", "跟随系统"),
                            app.state.settings.theme == ThemeMode::System,
                        ),
                    ];
                    if let Some(index) = common::segmented(ui, palette, &theme_labels) {
                        app.state.settings.theme = [
                            ThemeMode::Light,
                            ThemeMode::Dark,
                            ThemeMode::Black,
                            ThemeMode::DayNight,
                            ThemeMode::System,
                        ][index];
                        app.mark_dirty();
                    }
                    ui.add_space(10.0);
                    setting_row(
                        ui,
                        palette,
                        app.t("Accent", "强调色"),
                        app.t(
                            "Used for highlights, controls and cover art.",
                            "用于高亮、控件和封面。",
                        ),
                        |ui| {
                            for accent in Accent::ALL.into_iter().rev() {
                                let color = crate::theme::accent_color(accent, palette.dark);
                                let (rect, response) =
                                    ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                                if app.state.settings.accent == accent {
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        11.0,
                                        Stroke::new(1.5, palette.text),
                                    );
                                }
                                // 24 px targets with an 8 px dot barely answered
                                // the pointer; the dot grows on hover.
                                let dot = if response.hovered() { 9.5 } else { 8.0 };
                                ui.painter().circle_filled(rect.center(), dot, color);
                                if response.clicked() {
                                    app.state.settings.accent = accent;
                                    app.mark_dirty();
                                }
                            }
                        },
                    );
                } else {
                    ui.label(
                        RichText::new(app.t(
                            "This theme carries its own light/dark palette; the Classic mode and accent picker apply to Lilt Classic only.",
                            "该主题自带固定明暗配色；明暗模式与强调色选择只对「Lilt 原味」生效。",
                        ))
                        .size(11.0)
                        .color(palette.muted),
                    );
                    if app.state.settings.theme_pack == ThemePack::Custom {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui
                                .button(app.t("Choose wallpaper", "选择壁纸"))
                                .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp"])
                                    .pick_file()
                                {
                                    app.apply_custom_wallpaper(ui.ctx(), path);
                                }
                            }
                            if app.state.settings.custom_theme_image.is_some()
                                && ui.button(app.t("Clear", "清除")).clicked()
                            {
                                app.clear_custom_wallpaper(ui.ctx());
                            }
                            if let Some(path) = app.state.settings.custom_theme_image.as_deref() {
                                let name = std::path::Path::new(path)
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or(path);
                                ui.label(
                                    RichText::new(name).size(11.0).color(palette.muted),
                                );
                            }
                        });
                    }
                }
                setting_row(
                    ui,
                    palette,
                    app.t("Language", "语言"),
                    app.t("Switch all interface copy.", "切换全部界面文案。"),
                    |ui| {
                        let labels = [
                            ("English", app.state.settings.language == Language::En),
                            ("中文", app.state.settings.language == Language::Zh),
                        ];
                        if let Some(index) = common::segmented(ui, palette, &labels) {
                            app.state.settings.language = if index == 0 {
                                Language::En
                            } else {
                                Language::Zh
                            };
                            app.mark_dirty();
                        }
                    },
                );
            });
            ui.add_space(12.0);
            sound_output_card(app, ui, palette);
            }
            if active_tab == SettingsTab::Library {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(
                    ui,
                    palette,
                    app.t("Library", "曲库"),
                    app.t(
                        "Where Lilt looks for audio files.",
                        "Lilt 从哪里查找音频文件。",
                    ),
                );
                ui.add_space(8.0);
                let roots = app.state.library_roots.clone();
                for root in &roots {
                    let path = std::path::PathBuf::from(root);
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| root.clone());
                    ui.horizontal(|ui| {
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(
                                ui.cursor().min + Vec2::new(8.0, 9.0),
                                Vec2::splat(15.0),
                            ),
                            Icon::Folder,
                            palette.muted,
                            1.4,
                        );
                        ui.add_space(22.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).size(11.5).color(palette.text));
                            ui.label(RichText::new(root).size(9.0).color(palette.faint));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::icon_button(
                                ui,
                                Icon::Trash,
                                24.0,
                                palette.danger,
                                palette.surface_hi,
                                app.t("Remove folder", "移除文件夹"),
                            )
                            .clicked()
                            {
                                app.modal = Some(Modal::Confirm {
                                    title: app
                                        .t("Remove this folder?", "移除此文件夹？")
                                        .to_owned(),
                                    body: app
                                        .t(
                                            "The files stay on disk. They leave the library view.",
                                            "文件仍在磁盘上，只会从曲库视图中移除。",
                                        )
                                        .to_owned(),
                                    action: crate::app::ConfirmAction::RemoveLibraryRoot(
                                        root.clone(),
                                    ),
                                });
                            }
                        });
                    });
                    widgets::divider(ui, palette);
                }
                ui.horizontal(|ui| {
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
                    if widgets::ghost_button(
                        ui,
                        app.t("Rescan now", "立即重扫"),
                        Some(Icon::Refresh),
                        palette,
                    )
                    .clicked()
                    {
                        rescan = true;
                    }
                });
                ui.add_space(8.0);
                let mut hierarchical = app.state.settings.folder_hierarchical;
                let before = hierarchical;
                setting_row(
                    ui,
                    palette,
                    app.t("Folder structure", "文件夹结构"),
                    app.t(
                        "Hierarchical shows folders within folders.",
                        "层级模式显示子文件夹。",
                    ),
                    |ui| {
                        let labels = [
                            (app.t("Hierarchical", "层级"), hierarchical),
                            (app.t("Linear", "平铺"), !hierarchical),
                        ];
                        if let Some(index) = common::segmented(ui, palette, &labels) {
                            hierarchical = index == 0;
                        }
                    },
                );
                if hierarchical != before {
                    app.state.settings.folder_hierarchical = hierarchical;
                    app.mark_dirty();
                }
                let mut hidden = app.state.settings.scan_hidden;
                let before = hidden;
                setting_row(
                    ui,
                    palette,
                    app.t("Scan hidden folders", "扫描隐藏文件夹"),
                    app.t(
                        "Include folders whose names start with a dot.",
                        "包括名称以点开头的文件夹。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut hidden, palette).clicked() {
                            rescan = true;
                        }
                    },
                );
                if hidden != before {
                    app.state.settings.scan_hidden = hidden;
                    app.mark_dirty();
                }
                let mut autoscan = app.state.settings.scan_on_start;
                setting_row(
                    ui,
                    palette,
                    app.t("Scan on start", "启动时扫描"),
                    app.t(
                        "Refresh the library when the app opens.",
                        "打开应用时刷新曲库。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut autoscan, palette).clicked() {
                            app.state.settings.scan_on_start = autoscan;
                            app.mark_dirty();
                        }
                    },
                );
                let mut only_included = app.state.settings.only_included;
                let before = only_included;
                setting_row(
                    ui,
                    palette,
                    app.t("Scan only chosen folders", "仅扫描指定文件夹"),
                    app.t(
                        "When on, only the include list is scanned.",
                        "开启后只扫描包含列表。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut only_included, palette).clicked() {
                            rescan = true;
                        }
                    },
                );
                if only_included != before {
                    app.state.settings.only_included = only_included;
                    app.mark_dirty();
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(app.t("Excluded folders", "排除文件夹"))
                        .size(11.0)
                        .color(palette.text)
                        .strong(),
                );
                let excluded = app.state.excluded.clone();
                for path in excluded {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&path).size(9.5).color(palette.muted));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::icon_button(
                                ui,
                                Icon::Close,
                                20.0,
                                palette.danger,
                                palette.surface_hi,
                                app.t("Remove", "移除"),
                            )
                            .clicked()
                            {
                                app.state.excluded.retain(|p| p != &path);
                                rescan = true;
                            }
                        });
                    });
                }
                if widgets::ghost_button(
                    ui,
                    app.t("Exclude a folder", "排除文件夹"),
                    Some(Icon::Close),
                    palette,
                )
                .clicked()
                {
                    app.add_excluded_folder();
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new(app.t("Included folders", "包含文件夹"))
                        .size(11.0)
                        .color(palette.text)
                        .strong(),
                );
                let included = app.state.included.clone();
                for path in included {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&path).size(9.5).color(palette.muted));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::icon_button(
                                ui,
                                Icon::Close,
                                20.0,
                                palette.danger,
                                palette.surface_hi,
                                app.t("Remove", "移除"),
                            )
                            .clicked()
                            {
                                app.state.included.retain(|p| p != &path);
                                rescan = true;
                            }
                        });
                    });
                }
                if widgets::ghost_button(
                    ui,
                    app.t("Include a folder", "包含文件夹"),
                    Some(Icon::Plus),
                    palette,
                )
                .clicked()
                {
                    app.add_included_folder();
                }
                ui.add_space(8.0);
                let missing = app.missing_file_count();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            missing,
                            app.t("missing file(s)", "个失效文件")
                        ))
                        .size(11.0)
                        .color(if missing > 0 {
                            palette.danger
                        } else {
                            palette.muted
                        }),
                    );
                    if widgets::ghost_button(
                        ui,
                        app.t("Review missing files", "查看失效文件"),
                        Some(Icon::Locate),
                        palette,
                    )
                    .clicked()
                    {
                        app.open_missing_files();
                    }
                });
                ui.horizontal(|ui| {
                    if widgets::ghost_button(
                        ui,
                        app.t("Find duplicate songs", "查找重复歌曲"),
                        Some(Icon::Search),
                        palette,
                    )
                    .on_hover_text(app.t(
                        "Matches normalised title and artist with a similar length.",
                        "按规范化标题、艺术家与相近时长匹配。",
                    ))
                    .clicked()
                    {
                        app.open_duplicates();
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let before = app.state.settings.min_duration_seconds;
                    ui.label(
                        RichText::new(app.t("Skip files shorter than", "忽略短于"))
                            .size(11.0)
                            .color(palette.text),
                    );
                    let response = ui.add(
                        egui::DragValue::new(&mut app.state.settings.min_duration_seconds)
                            .range(0..=120)
                            .suffix(" s"),
                    );
                    if response.changed() && before != app.state.settings.min_duration_seconds {
                        app.mark_dirty();
                        rescan = true;
                    }
                });
            });
            }
            if active_tab == SettingsTab::General {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(ui, palette, app.t("Playback", "播放"), "");
                ui.add_space(6.0);
                let mut gapless = app.state.settings.gapless;
                setting_row(
                    ui,
                    palette,
                    app.t("Gapless playback", "无缝播放"),
                    app.t(
                        "Queue the next file before this one ends.",
                        "在当前歌曲结束前预载下一首。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut gapless, palette).clicked() {
                            app.state.settings.gapless = gapless;
                            app.mark_dirty();
                        }
                    },
                );
                let mut prev_always = app.state.settings.previous_always;
                setting_row(
                    ui,
                    palette,
                    app.t("Previous button", "上一首按钮"),
                    app.t(
                        "Always go back, or restart after 10 seconds.",
                        "总是上一首，或播放超过 10 秒后重播。",
                    ),
                    |ui| {
                        let labels = [
                            (app.t("Restart after 10s", "10 秒后重播"), !prev_always),
                            (app.t("Always previous", "总是上一首"), prev_always),
                        ];
                        if let Some(index) = common::segmented(ui, palette, &labels) {
                            prev_always = index == 1;
                            app.state.settings.previous_always = prev_always;
                            app.mark_dirty();
                        }
                    },
                );
                let mut fade_in = app.state.settings.fade_in_ms;
                setting_row(
                    ui,
                    palette,
                    app.t("Fade in on play", "播放时淡入"),
                    app.t(
                        "Off. The original's default is 0 ms.",
                        "关闭。原应用默认 0 毫秒。",
                    ),
                    |ui| {
                        let response = ui.add(
                            egui::Slider::new(&mut fade_in, 0..=FADE_MAX_MS)
                                .step_by(FADE_STEP_MS as f64)
                                .suffix(" ms"),
                        );
                        if response.changed() {
                            app.state.settings.fade_in_ms = fade_in;
                            app.mark_dirty();
                        }
                    },
                );
                let mut fade_out = app.state.settings.fade_out_ms;
                setting_row(
                    ui,
                    palette,
                    app.t("Fade out on pause", "暂停时淡出"),
                    app.t(
                        "Off. The original's default is 0 ms.",
                        "关闭。原应用默认 0 毫秒。",
                    ),
                    |ui| {
                        let response = ui.add(
                            egui::Slider::new(&mut fade_out, 0..=FADE_MAX_MS)
                                .step_by(FADE_STEP_MS as f64)
                                .suffix(" ms"),
                        );
                        if response.changed() {
                            app.state.settings.fade_out_ms = fade_out;
                            app.mark_dirty();
                        }
                    },
                );
                let mut queue_policy = app.state.settings.queue_conflict;
                setting_row(
                    ui,
                    palette,
                    app.t("Queue name conflict", "队列同名时"),
                    app.t(
                        "When creating a queue with an existing name.",
                        "新建同名队列时的处理方式。",
                    ),
                    |ui| {
                        // `jl1.i1()`: value 0 = Replace, value 1 = Merge.
                        let labels = [
                            (
                                app.t("Replace", "替换"),
                                queue_policy == ConflictPolicy::Replace,
                            ),
                            (
                                app.t("Merge", "合并"),
                                queue_policy == ConflictPolicy::Merge,
                            ),
                        ];
                        if let Some(index) = common::segmented(ui, palette, &labels) {
                            queue_policy = if index == 0 {
                                ConflictPolicy::Replace
                            } else {
                                ConflictPolicy::Merge
                            };
                            app.state.settings.queue_conflict = queue_policy;
                            app.mark_dirty();
                        }
                    },
                );
                setting_row(
                    ui,
                    palette,
                    app.t("Play counts after", "计入播放的阈值"),
                    app.t(
                        "A play is counted after this much of a track.",
                        "播放到该比例后计入一次播放。",
                    ),
                    |ui| {
                        for value in [10u32, 30, 50, 90] {
                            if widgets::chip(
                                ui,
                                &format!("{value}%"),
                                app.state.settings.min_play_percent == value,
                                palette,
                            )
                            .clicked()
                            {
                                app.state.settings.min_play_percent = value;
                                app.mark_dirty();
                            }
                        }
                    },
                );
                let mut resume = app.state.settings.resume_other_queues;
                setting_row(
                    ui,
                    palette,
                    app.t("Remember queue positions", "记住队列位置"),
                    app.t(
                        "Return to each queue where you left it.",
                        "切换队列时回到上次播放位置。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut resume, palette).clicked() {
                            app.state.settings.resume_other_queues = resume;
                            app.mark_dirty();
                        }
                    },
                );
                let mut jump = app.state.settings.jump_queues;
                setting_row(
                    ui,
                    palette,
                    app.t("Jump to the next queue", "跳转到下一个队列"),
                    app.t(
                        "When one queue ends, continue into the next.",
                        "一个队列结束后继续播放下一个。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut jump, palette).clicked() {
                            app.state.settings.jump_queues = jump;
                            app.mark_dirty();
                        }
                    },
                );
            });
            }
            if active_tab == SettingsTab::Lyrics {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(
                    ui,
                    palette,
                    app.t("Lyrics", "歌词"),
                    app.t(
                        "Timed lyrics in the now-playing panel. Each song keeps its own offset.",
                        "正在播放页的同步歌词。每首歌单独保存偏移。",
                    ),
                );
                ui.add_space(6.0);
                let mut font_size = app.state.settings.lyrics_font_size;
                setting_row(
                    ui,
                    palette,
                    app.t("Font size", "字号"),
                    app.t(
                        "Base size for lyric lines; the active line is slightly larger.",
                        "歌词基础字号；当前行略大。",
                    ),
                    |ui| {
                        let response = ui.add(
                            egui::Slider::new(&mut font_size, 10.0..=24.0)
                                .step_by(0.5)
                                .suffix(" px"),
                        );
                        if response.changed() {
                            app.state.settings.lyrics_font_size = font_size;
                            app.mark_dirty();
                        }
                    },
                );
                let mut opacity = app.state.settings.lyrics_opacity;
                setting_row(
                    ui,
                    palette,
                    app.t("Opacity", "透明度"),
                    app.t("Text opacity for lyric lines.", "歌词文字的透明度。"),
                    |ui| {
                        let response =
                            ui.add(egui::Slider::new(&mut opacity, 30..=100).suffix(" %"));
                        if response.changed() {
                            app.state.settings.lyrics_opacity = opacity;
                            app.mark_dirty();
                        }
                    },
                );
                ui.add_space(2.0);
                let alpha = ((opacity as f32 / 100.0) * 255.0).round() as u8;
                ui.label(
                    RichText::new(app.t("Glass horizon, open wide", "玻璃地平线，向远处展开"))
                        .size(font_size + 1.5)
                        .color(with_alpha(palette.accent, alpha)),
                );
                ui.label(
                    RichText::new(app.t("A steady pulse beneath the floor", "地板下稳定的脉搏"))
                        .size(font_size)
                        .color(with_alpha(palette.text, alpha)),
                );
            });
            ui.add_space(12.0);
            online_lyrics_card(app, ui, palette);
            }
            if active_tab == SettingsTab::General {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(ui, palette, app.t("Audio", "音频"), "");
                ui.add_space(6.0);
                let mut normalize = app.state.settings.normalize;
                setting_row(
                    ui,
                    palette,
                    app.t("ReplayGain volume", "ReplayGain 音量"),
                    app.t(
                        "Use embedded track gain tags when present.",
                        "读取文件中的音量标签。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut normalize, palette).clicked() {
                            app.state.settings.normalize = normalize;
                            app.mark_dirty();
                        }
                    },
                );
                let mut per_device = app.state.settings.eq_per_device;
                setting_row(
                    ui,
                    palette,
                    app.t("Equalizer per device", "按设备保存均衡器"),
                    app.t(
                        "Keep separate curves for speakers and headphones.",
                        "为扬声器和耳机保存不同的曲线。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut per_device, palette).clicked() {
                            app.state.settings.eq_per_device = per_device;
                            app.mark_dirty();
                        }
                    },
                );
                let mut visualizer = app.state.settings.audio_visualizer;
                setting_row(
                    ui,
                    palette,
                    app.t("Audio visualizer", "音频可视化"),
                    app.t(
                        "Show a 16-band spectrum measured from the decoded signal. Paused playback freezes it.",
                        "显示来自解码音频的 16 段频谱。暂停时冻结。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut visualizer, palette).clicked() {
                            app.state.settings.audio_visualizer = visualizer;
                            app.mark_dirty();
                        }
                    },
                );
            });
            }
            if active_tab == SettingsTab::Desktop {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(
                    ui,
                    palette,
                    app.t("Desktop integration", "桌面集成"),
                    app.t(
                        "Tray icon and system-wide shortcuts for the Windows build.",
                        "Windows 版的托盘图标与系统级快捷键。",
                    ),
                );
                ui.add_space(6.0);
                let mut close_to_tray = app.state.settings.close_to_tray;
                setting_row(
                    ui,
                    palette,
                    app.t("Close to tray", "关闭到托盘"),
                    app.t(
                        "The close button hides the window and playback keeps running.",
                        "点击关闭按钮后隐藏窗口，音乐继续播放。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut close_to_tray, palette).clicked() {
                            app.state.settings.close_to_tray = close_to_tray;
                            app.mark_dirty();
                        }
                    },
                );
                let mut minimize_to_tray = app.state.settings.minimize_to_tray;
                setting_row(
                    ui,
                    palette,
                    app.t("Minimize to tray", "最小化到托盘"),
                    app.t(
                        "Minimizing also removes the taskbar button.",
                        "最小化时同时隐藏任务栏按钮。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut minimize_to_tray, palette).clicked() {
                            app.state.settings.minimize_to_tray = minimize_to_tray;
                            app.mark_dirty();
                        }
                    },
                );
                let mut global_hotkeys = app.state.settings.global_hotkeys;
                setting_row(
                    ui,
                    palette,
                    app.t("Global hotkeys", "全局热键"),
                    app.t(
                        "Control playback while another app is focused.",
                        "在其他应用获得焦点时控制播放。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut global_hotkeys, palette).clicked() {
                            app.state.settings.global_hotkeys = global_hotkeys;
                            app.mark_dirty();
                        }
                    },
                );
                let mut desktop_lyrics = app.state.settings.desktop_lyrics;
                setting_row(
                    ui,
                    palette,
                    app.t("Desktop lyrics", "桌面歌词"),
                    app.t(
                        "A borderless always-on-top overlay: current line on the left, next line on the right. Unlocked, resize the window or scroll over it to scale the lyrics and controls together, with no fixed minimum or maximum; long lines still shrink to show in full.",
                        "无边框置顶歌词浮窗：当前行靠左、下一行靠右。解锁后可拖大/拖小窗口或滚动滚轮，歌词和按钮会一起缩放，不设固定最小或最大尺寸；长歌词仍会自动缩小以完整显示。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut desktop_lyrics, palette).clicked() {
                            app.state.settings.desktop_lyrics = desktop_lyrics;
                            app.mark_dirty();
                        }
                    },
                );
                let mut lyrics_locked = app.state.settings.desktop_lyrics_locked;
                setting_row(
                    ui,
                    palette,
                    app.t("Lock desktop lyrics", "锁定桌面歌词"),
                    app.t(
                        "Hide the card, frame and toolbar, prevent dragging and let clicks pass through. Hover the lyrics and click the small lock pill that appears, or use the tray menu or this switch, to unlock.",
                        "隐藏卡片、边框和工具栏、禁止拖动，并让鼠标点击穿透窗口。将鼠标移到歌词上会出现小锁按钮，点击它、使用托盘菜单或此开关解锁。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut lyrics_locked, palette).clicked() {
                            app.state.settings.desktop_lyrics_locked = lyrics_locked;
                            app.mark_dirty();
                        }
                    },
                );
                let mut desktop_font = app.state.settings.desktop_lyrics_font_size;
                setting_row(
                    ui,
                    palette,
                    app.t("Desktop lyric size", "桌面歌词字号"),
                    app.t(
                        "Size of the active line at 900×190; resizing or scrolling the unlocked window scales the lyrics and buttons together, and long lines still shrink to fit.",
                        "900×190 窗口下的当前行字号；缩放解锁窗口会让歌词和按钮一起放大或缩小，长歌词仍会缩小以完整显示。",
                    ),
                    |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .small_button("A−")
                                .on_hover_text(app.t("Smaller", "缩小"))
                                .clicked()
                            {
                                desktop_font = (desktop_font - 2.0).max(18.0);
                                app.state.settings.desktop_lyrics_font_size = desktop_font;
                                app.mark_dirty();
                            }
                            let response = ui.add(
                                egui::Slider::new(&mut desktop_font, 18.0..=56.0)
                                    .step_by(1.0)
                                    .suffix(" px"),
                            );
                            if response.changed() {
                                app.state.settings.desktop_lyrics_font_size = desktop_font;
                                app.mark_dirty();
                            }
                            if ui
                                .small_button("A+")
                                .on_hover_text(app.t("Larger", "放大"))
                                .clicked()
                            {
                                desktop_font = (desktop_font + 2.0).min(56.0);
                                app.state.settings.desktop_lyrics_font_size = desktop_font;
                                app.mark_dirty();
                            }
                        });
                    },
                );
                let default_unplayed = Color32::from_rgb(0xF8, 0xF3, 0xEA);
                let mut played = app
                    .state
                    .settings
                    .desktop_lyrics_played_color
                    .map(|[r, g, b]| Color32::from_rgb(r, g, b))
                    .unwrap_or(palette.accent);
                let mut unplayed = app
                    .state
                    .settings
                    .desktop_lyrics_unplayed_color
                    .map(|[r, g, b]| Color32::from_rgb(r, g, b))
                    .unwrap_or(default_unplayed);
                setting_row(
                    ui,
                    palette,
                    app.t("Played lyric color", "已播放歌词颜色"),
                    app.t(
                        "The sung part of the active line. Follows the theme accent until you pick a colour.",
                        "当前行已经唱过的部分；未自定义前跟随主题强调色。",
                    ),
                    |ui| {
                        if ui.color_edit_button_srgba(&mut played).changed() {
                            played = Color32::from_rgb(played.r(), played.g(), played.b());
                            app.state.settings.desktop_lyrics_played_color =
                                Some([played.r(), played.g(), played.b()]);
                            app.mark_dirty();
                        }
                        if app.state.settings.desktop_lyrics_played_color.is_some()
                            && ui
                                .small_button("↺")
                                .on_hover_text(app.t(
                                    "Follow the theme accent",
                                    "恢复跟随主题强调色",
                                ))
                                .clicked()
                        {
                            app.state.settings.desktop_lyrics_played_color = None;
                            app.mark_dirty();
                        }
                    },
                );
                setting_row(
                    ui,
                    palette,
                    app.t("Remaining lyric color", "未播放歌词颜色"),
                    app.t(
                        "The part still to sing and the next line.",
                        "当前行还没唱到的部分，以及下一行。",
                    ),
                    |ui| {
                        if ui.color_edit_button_srgba(&mut unplayed).changed() {
                            unplayed = Color32::from_rgb(unplayed.r(), unplayed.g(), unplayed.b());
                            app.state.settings.desktop_lyrics_unplayed_color =
                                Some([unplayed.r(), unplayed.g(), unplayed.b()]);
                            app.mark_dirty();
                        }
                        if app.state.settings.desktop_lyrics_unplayed_color.is_some()
                            && ui
                                .small_button("↺")
                                .on_hover_text(app.t("Use warm white", "恢复暖白色"))
                                .clicked()
                        {
                            app.state.settings.desktop_lyrics_unplayed_color = None;
                            app.mark_dirty();
                        }
                    },
                );
                ui.add_space(2.0);
                let preview = app
                    .t("Played part / remaining part", "已播放部分 / 未播放部分")
                    .to_owned();
                lyrics_color_preview(ui, &preview, played, unplayed, 18.0);
                ui.add_space(2.0);
                let mut mini_player = app.state.settings.mini_player;
                setting_row(
                    ui,
                    palette,
                    app.t("Mini player", "迷你播放器"),
                    app.t(
                        "A small always-on-top window with transport and seek.",
                        "带播放控制和进度条的小型置顶窗口。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut mini_player, palette).clicked() {
                            app.state.settings.mini_player = mini_player;
                            app.mark_dirty();
                        }
                    },
                );
                if cfg!(target_os = "windows") {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(app.t(
                            "Available even when Lilt is in the tray:",
                            "Lilt 在托盘后台时同样生效：",
                        ))
                        .size(10.5)
                        .color(palette.muted),
                    );
                    ui.add_space(2.0);
                    for (keys, label) in [
                        ("Ctrl + Alt + Space", app.t("Play / pause", "播放 / 暂停")),
                        ("Ctrl + Alt + ←", app.t("Previous track", "上一首")),
                        ("Ctrl + Alt + →", app.t("Next track", "下一首")),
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
                                ui.label(RichText::new(label).size(11.0).color(palette.text));
                            });
                        });
                    }
                } else {
                    ui.label(
                        RichText::new(app.t(
                            "Tray integration is available in the Windows build.",
                            "托盘集成仅在 Windows 版提供。",
                        ))
                        .size(10.5)
                        .color(palette.muted),
                    );
                }
                if let Some(error) = &app.desktop_error {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} {error}",
                                app.t("Desktop integration unavailable:", "桌面集成不可用：")
                            ))
                            .size(10.5)
                            .color(palette.warn),
                        )
                        .wrap(),
                    );
                }
                if let Some(error) = &app.hotkey_error {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} {error}",
                                app.t("Some shortcuts could not be registered:", "部分快捷键注册失败：")
                            ))
                            .size(10.5)
                            .color(palette.warn),
                        )
                        .wrap(),
                    );
                }
                if let Some(error) = &app.media_error {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} {error}",
                                app.t("Windows media controls unavailable:", "Windows 媒体控制不可用：")
                            ))
                            .size(10.5)
                            .color(palette.warn),
                        )
                        .wrap(),
                    );
                }
            });
            }
            if active_tab == SettingsTab::Data {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(
                    ui,
                    palette,
                    app.t("Backup & restore", "备份与恢复"),
                    app.t(
                        "One local JSON file with playlists, queues, favourites, lyrics, bookmarks and settings.",
                        "一个本地 JSON 文件，包含歌单、队列、收藏、歌词、书签与设置。",
                    ),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(app.t(
                        "The backup never includes audio files or the scanned library index. Restoring replaces the user data on this device and rescans the folders.",
                        "备份不包含音频文件和扫描索引。恢复会替换本机的用户数据，并重新扫描文件夹。",
                    ))
                    .size(10.5)
                    .color(palette.muted),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::primary_button(
                        ui,
                        app.t("Export backup", "导出备份"),
                        Some(Icon::Download),
                        palette,
                    )
                    .clicked()
                    {
                        app.export_backup();
                    }
                    if widgets::ghost_button(
                        ui,
                        app.t("Restore backup", "恢复备份"),
                        Some(Icon::Refresh),
                        palette,
                    )
                    .clicked()
                    {
                        app.choose_backup_to_restore();
                    }
                });
            });
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(
                    ui,
                    palette,
                    app.t("Developer", "开发者"),
                    app.t(
                        "Diagnostics. Leave this off for normal use.",
                        "诊断选项，正常使用时保持关闭。",
                    ),
                );
                ui.add_space(6.0);
                let mut developer_mode = app.state.settings.developer_mode;
                setting_row(
                    ui,
                    palette,
                    app.t("Developer mode", "开发者模式"),
                    app.t(
                        "Show a console window for diagnostics. Closing it does not stop playback.",
                        "显示用于诊断的控制台窗口。关闭控制台不会停止播放。",
                    ),
                    |ui| {
                        if widgets::toggle_switch(ui, &mut developer_mode, palette).clicked() {
                            app.state.settings.developer_mode = developer_mode;
                            if developer_mode {
                                crate::console::set_enabled(true);
                                crate::console::log("Developer console enabled");
                            } else {
                                crate::console::log("Developer console disabled");
                                crate::console::set_enabled(false);
                            }
                            app.mark_dirty();
                        }
                    },
                );
            });
            }
            if active_tab == SettingsTab::About {
            ui.add_space(12.0);
            card_frame(palette).show(ui, |ui| {
                common::section_title(ui, palette, app.t("About", "关于"), "");
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("Lilt {}", APP_VERSION))
                        .font(display_font(15.0))
                        .color(palette.text),
                );
                ui.label(
                    RichText::new(app.t(
                        "A local music player. Audio stays on this device; online lyrics are optional and can be turned off.",
                        "本地音乐播放器。音频只保存在本机；在线歌词可选，可随时关闭。",
                    ))
                    .size(11.0)
                    .color(palette.muted),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if widgets::primary_button(
                        ui,
                        app.t("Check for updates", "检查更新"),
                        Some(Icon::Refresh),
                        palette,
                    )
                    .clicked()
                    {
                        if !app.update_status.active() {
                            app.start_update_check();
                        }
                        app.modal = Some(Modal::About);
                    }
                    if widgets::ghost_button(
                        ui,
                        app.t("Keyboard shortcuts", "键盘快捷键"),
                        Some(Icon::Gauge),
                        palette,
                    )
                    .clicked()
                    {
                        app.modal = Some(Modal::Shortcuts);
                    }
                    if widgets::ghost_button(
                        ui,
                        app.t("About this build", "关于此版本"),
                        Some(Icon::Sparkle),
                        palette,
                    )
                    .clicked()
                    {
                        app.modal = Some(Modal::About);
                    }
                });
                let _ = compact;
            });
            }
        });
    if rescan {
        app.start_scan();
    }
}

fn sound_output_card(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    card_frame(palette).show(ui, |ui| {
        common::section_title(
            ui,
            palette,
            app.t("Sound output", "声音输出"),
            app.t(
                "Pick the speaker or headphones that should make sound.",
                "选择真正发声的扬声器或耳机。",
            ),
        );
        ui.add_space(8.0);
        let mut chosen_device = app.state.settings.output_device.clone();
        let default_name = AudioEngine::default_output_device_name()
            .unwrap_or_else(|| app.t("System default", "系统默认").to_owned());
        let default_label = format!("{} ({default_name})", app.t("System default", "系统默认"));
        let current_label = if chosen_device.is_empty() {
            default_label.clone()
        } else {
            chosen_device.clone()
        };
        let mut test_output = false;
        let devices = app.output_devices.clone();
        setting_row(
            ui,
            palette,
            app.t("Device", "输出设备"),
            app.t(
                "If music is silent, choose another device and press Test.",
                "如果没有声音，换一个设备再点“试听”。",
            ),
            |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("sound_output_device_top")
                        .selected_text(current_label.clone())
                        .width(210.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut chosen_device,
                                String::new(),
                                default_label.clone(),
                            );
                            for device in &devices {
                                ui.selectable_value(
                                    &mut chosen_device,
                                    device.clone(),
                                    device.as_str(),
                                );
                            }
                        });
                    if widgets::ghost_button(ui, app.t("Test", "试听"), Some(Icon::Volume), palette)
                        .clicked()
                    {
                        test_output = true;
                    }
                });
            },
        );
        if chosen_device != app.state.settings.output_device {
            app.set_output_device(chosen_device);
        }
        if test_output {
            app.test_audio_output();
        }
    });
}

fn search_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let results = app.search_results();
    let query = app.search.clone();
    page_header(
        app,
        ui,
        palette,
        &format!("“{}”", query),
        &format!(
            "{}  ·  {}  ·  {}",
            songs_lower(app.lang(), results.songs.len()),
            albums(app.lang(), results.albums.len()),
            app.t("from the local library", "来自本地曲库")
        ),
        |_app, _ui| {},
    );
    if results.songs.is_empty()
        && results.albums.is_empty()
        && results.artists.is_empty()
        && results.folders.is_empty()
        && results.playlists.is_empty()
    {
        widgets::empty_state(
            ui,
            Icon::Search,
            app.t("No matches", "没有匹配项"),
            app.t(
                "Check spelling, try an artist, file name or pinyin, or browse your folders.",
                "检查拼写，试试歌手名、文件名或拼音，也可以清空搜索浏览文件夹。",
            ),
            palette,
        );
        if widgets::text_button(ui, app.t("Clear search", "清空搜索"), palette, true).clicked()
        {
            app.search.clear();
        }
        if widgets::text_button(ui, app.t("Browse folders", "浏览文件夹"), palette, true).clicked()
        {
            app.navigate(Page::Folders);
        }
        return;
    }
    let groups = [
        (
            SearchGroup::All,
            app.t("All", "全部"),
            results.songs.len()
                + results.albums.len()
                + results.artists.len()
                + results.folders.len()
                + results.playlists.len(),
        ),
        (
            SearchGroup::Songs,
            app.t("Songs", "歌曲"),
            results.songs.len(),
        ),
        (
            SearchGroup::Albums,
            app.t("Albums", "专辑"),
            results.albums.len(),
        ),
        (
            SearchGroup::Artists,
            app.t("Artists", "艺术家"),
            results.artists.len(),
        ),
        (
            SearchGroup::Folders,
            app.t("Folders", "文件夹"),
            results.folders.len(),
        ),
        (
            SearchGroup::Playlists,
            app.t("Playlists", "歌单"),
            results.playlists.len(),
        ),
    ];
    ui.horizontal_wrapped(|ui| {
        for (group, label, count) in groups {
            if count > 0
                && ui
                    .selectable_label(app.search_group == group, format!("{label} ({count})"))
                    .clicked()
            {
                app.search_group = group;
            }
        }
    });
    ui.add_space(8.0);
    let selected = app.search_group;
    let keys: Vec<String> = results
        .songs
        .iter()
        .map(|i| app.songs[*i].key.clone())
        .collect();
    if selected == SearchGroup::Songs {
        common::song_table_list(
            app,
            ui,
            palette,
            ("search_songs", &query),
            &results.songs,
            app.t("Search results", "搜索结果"),
            &keys,
            true,
            false,
            None,
            None,
            false,
        );
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt(("search_scroll", &query, format!("{selected:?}")))
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if !results.songs.is_empty()
                && (selected == SearchGroup::All || selected == SearchGroup::Songs)
            {
                common::section_title(
                    ui,
                    palette,
                    app.t("Songs", "歌曲"),
                    &results.songs.len().to_string(),
                );
                if selected == SearchGroup::All
                    && results.songs.len() > 12
                    && widgets::text_button(ui, app.t("View all", "查看全部"), palette, true)
                        .clicked()
                {
                    app.search_group = SearchGroup::Songs;
                }
                ui.add_space(5.0);
                let indices: Vec<usize> = results.songs.iter().take(12).copied().collect();
                // Playback keeps the full result set, including rows outside the overview.
                // Search results are capped at twelve rows and already live
                // inside the page scroll, so the split header/row painter runs
                // inline instead of nesting a second scroll area.
                common::song_table_inline(
                    app,
                    ui,
                    palette,
                    &indices,
                    app.t("Search results", "搜索结果"),
                    &keys,
                    true,
                    false,
                    None,
                    None,
                    false,
                );
                ui.add_space(12.0);
            }
            if !results.albums.is_empty()
                && (selected == SearchGroup::All || selected == SearchGroup::Albums)
            {
                common::section_title(
                    ui,
                    palette,
                    app.t("Albums", "专辑"),
                    &results.albums.len().to_string(),
                );
                if selected == SearchGroup::All
                    && results.albums.len() > 8
                    && widgets::text_button(ui, app.t("View all", "查看全部"), palette, true)
                        .clicked()
                {
                    app.search_group = SearchGroup::Albums;
                }
                ui.add_space(5.0);
                let albums = app.albums.clone();
                for index in results.albums.iter().take(if selected == SearchGroup::All {
                    8
                } else {
                    usize::MAX
                }) {
                    let album = &albums[*index];
                    let (rect, response) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::click());
                    if response.hovered() {
                        ui.painter().rect_filled(rect, 9.0, palette.surface_hi);
                    }
                    let art = Rect::from_center_size(
                        egui::pos2(rect.left() + 26.0, rect.center().y),
                        Vec2::splat(40.0),
                    );
                    widgets::draw_cover(ui.painter(), art, &album.name, palette);
                    let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                        egui::pos2(rect.left() + 54.0, rect.top() + 6.0),
                        egui::pos2(rect.right() - 14.0, rect.bottom() - 4.0),
                    ));
                    clip.text(
                        egui::pos2(rect.left() + 54.0, rect.top() + 21.0),
                        Align2::LEFT_CENTER,
                        &album.name,
                        FontId::proportional(12.5),
                        palette.text,
                    );
                    clip.text(
                        egui::pos2(rect.left() + 54.0, rect.top() + 39.0),
                        Align2::LEFT_CENTER,
                        format!(
                            "{}  ·  {}",
                            album.artist,
                            tracks(app.lang(), album.songs.len())
                        ),
                        FontId::proportional(10.0),
                        palette.muted,
                    );
                    if response.clicked() {
                        app.record_search(&query);
                        app.page = Page::Albums;
                        app.open_album(album.name.clone());
                        app.search.clear();
                    }
                }
                ui.add_space(8.0);
            }
            if !results.artists.is_empty()
                && (selected == SearchGroup::All || selected == SearchGroup::Artists)
            {
                common::section_title(
                    ui,
                    palette,
                    app.t("Artists", "艺术家"),
                    &results.artists.len().to_string(),
                );
                if selected == SearchGroup::All
                    && results.artists.len() > 8
                    && widgets::text_button(ui, app.t("View all", "查看全部"), palette, true)
                        .clicked()
                {
                    app.search_group = SearchGroup::Artists;
                }
                ui.add_space(4.0);
                let artists = app.artists.clone();
                for index in results
                    .artists
                    .iter()
                    .take(if selected == SearchGroup::All {
                        8
                    } else {
                        usize::MAX
                    })
                {
                    let artist = &artists[*index];
                    let artist_label = format!(
                        "{}  ·  {}",
                        artist.name,
                        tracks(app.lang(), artist.songs.len())
                    );
                    if crate::widgets::text_button(ui, &artist_label, palette, true).clicked() {
                        app.record_search(&query);
                        app.page = Page::Artists;
                        app.open_artist(artist.name.clone());
                        app.search.clear();
                    }
                }
                ui.add_space(8.0);
            }
            if !results.folders.is_empty()
                && (selected == SearchGroup::All || selected == SearchGroup::Folders)
            {
                common::section_title(
                    ui,
                    palette,
                    app.t("Folders", "文件夹"),
                    &results.folders.len().to_string(),
                );
                if selected == SearchGroup::All
                    && results.folders.len() > 8
                    && widgets::text_button(ui, app.t("View all", "查看全部"), palette, true)
                        .clicked()
                {
                    app.search_group = SearchGroup::Folders;
                }
                ui.add_space(4.0);
                let folders = results.folders.clone();
                for path in folders.iter().take(if selected == SearchGroup::All {
                    8
                } else {
                    usize::MAX
                }) {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.to_string_lossy().to_string());
                    if crate::widgets::text_button(ui, &name, palette, true).clicked() {
                        app.record_search(&query);
                        app.open_folder(path.clone());
                        app.search.clear();
                    }
                }
                ui.add_space(8.0);
            }
            if !results.playlists.is_empty()
                && (selected == SearchGroup::All || selected == SearchGroup::Playlists)
            {
                common::section_title(
                    ui,
                    palette,
                    app.t("Playlists", "歌单"),
                    &results.playlists.len().to_string(),
                );
                if selected == SearchGroup::All
                    && results.playlists.len() > 8
                    && widgets::text_button(ui, app.t("View all", "查看全部"), palette, true)
                        .clicked()
                {
                    app.search_group = SearchGroup::Playlists;
                }
                ui.add_space(4.0);
                let playlists = app.state.playlists.clone();
                for id in results
                    .playlists
                    .iter()
                    .take(if selected == SearchGroup::All {
                        8
                    } else {
                        usize::MAX
                    })
                {
                    if let Some(playlist) = playlists.iter().find(|p| p.id == *id) {
                        let playlist_label = format!(
                            "{}  ·  {}",
                            playlist.name,
                            tracks(app.lang(), playlist.songs.len())
                        );
                        if crate::widgets::text_button(ui, &playlist_label, palette, true).clicked()
                        {
                            app.record_search(&query);
                            app.page = Page::Playlists;
                            app.open_playlist(playlist.id);
                            app.search.clear();
                        }
                    }
                }
            }
        });
}

fn theme_pack_picker(ui: &mut Ui, palette: &Palette, app: &LiltApp) -> Option<ThemePack> {
    let mut chosen = None;
    let language = app.state.settings.language;
    ui.horizontal_wrapped(|ui| {
        for pack in ThemePack::ALL {
            let preview = Palette::for_pack(
                pack,
                app.state.settings.theme,
                app.state.settings.accent,
                false,
                true,
            );
            let (rect, response) = ui.allocate_exact_size(Vec2::new(112.0, 64.0), Sense::click());
            let selected = app.state.settings.theme_pack == pack;
            let painter = ui.painter();
            painter.rect_filled(rect, 9.0, preview.bg);
            if response.hovered() {
                painter.rect_filled(rect, 9.0, with_alpha(preview.accent, 12));
            }
            painter.rect_stroke(
                rect,
                9.0,
                Stroke::new(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        palette.accent
                    } else {
                        palette.border
                    },
                ),
                egui::StrokeKind::Inside,
            );
            // Four swatches: paper, surface, accent, text.
            let swatch = Rect::from_min_size(
                egui::pos2(rect.left() + 10.0, rect.top() + 10.0),
                Vec2::new(92.0, 22.0),
            );
            let cell = swatch.width() / 4.0;
            for (index, color) in [preview.bg, preview.surface, preview.accent, preview.text]
                .into_iter()
                .enumerate()
            {
                painter.rect_filled(
                    Rect::from_min_size(
                        egui::pos2(swatch.left() + cell * index as f32, swatch.top()),
                        Vec2::new(cell + 0.5, swatch.height()),
                    ),
                    0.0,
                    color,
                );
            }
            painter.text(
                egui::pos2(rect.left() + 10.0, rect.bottom() - 9.0),
                Align2::LEFT_BOTTOM,
                pack.label(language),
                FontId::proportional(11.5),
                preview.text,
            );
            if response.clicked() {
                chosen = Some(pack);
            }
        }
    });
    chosen
}

fn lyrics_color_preview(ui: &mut Ui, text: &str, played: Color32, unplayed: Color32, size: f32) {
    let base = ui
        .painter()
        .layout_no_wrap(text.to_owned(), display_font(size), unplayed);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), base.size().y + 8.0),
        Sense::hover(),
    );
    let position = egui::pos2(rect.left(), rect.center().y - base.size().y * 0.5);
    let played_galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), display_font(size), played);
    ui.painter().galley(position, base, unplayed);
    let clip = Rect::from_min_max(
        position,
        egui::pos2(
            position.x + played_galley.size().x * 0.55,
            position.y + played_galley.size().y,
        ),
    )
    .intersect(ui.clip_rect());
    ui.painter()
        .with_clip_rect(clip)
        .galley(position, played_galley, played);
}
