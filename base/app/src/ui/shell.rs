use crate::app::LiltApp;
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, mix, with_alpha, Palette};
use crate::ui::common::{detail_parent, nav_page};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Margin, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2,
};

pub fn render(app: &mut LiltApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let palette = app.palette;
    let screen = ctx.content_rect();
    let compact = screen.width() < 900.0;

    // A Custom wallpaper is the window surface, not a page decoration: paint it
    // once across the whole client area first, then let every panel wash over
    // it. That removes the dark frame around the page and puts the same picture
    // behind the caption bar, the top bar, the navigation column and the player
    // bar.
    let has_wallpaper = crate::ui::skin::paint_window(
        &ctx,
        &palette,
        app.custom_theme.as_ref().map(|theme| &theme.texture),
    );
    let chrome = |base: Color32| crate::ui::skin::chrome_fill(&palette, has_wallpaper, base);

    crate::ui::title_bar::render(app, ui, &palette);

    // Once the now-playing overlay has finished its entrance cross-fade it
    // covers everything below the caption bar. Skip laying out and painting the
    // library shell underneath it; immediate-mode egui would otherwise pay for
    // both surfaces on every 60 fps player frame.
    let enter_done = crate::ui::motion::reduce_motion()
        || app.now_playing_since.is_some_and(|started| {
            started.elapsed().as_secs_f32() >= crate::ui::motion::PLAYER_ENTER_SECONDS
        });
    let player_only = app.now_playing && enter_done && app.screenshot.is_none();

    if !player_only {
        egui::Panel::top("top_bar")
            .exact_size(56.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::NONE
                    .fill(chrome(palette.bg))
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ui, |ui| {
                top_bar(app, ui, &palette, compact);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.left(), rect.bottom()),
                        egui::pos2(rect.right(), rect.bottom()),
                    ],
                    Stroke::new(1.0, mix(palette.bg, palette.text, 0.08)),
                );
            });

        egui::Panel::bottom("player_bar")
            .exact_size(64.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::NONE
                    .fill(chrome(palette.surface))
                    // Horizontal padding only: the 4 px progress strip and the
                    // 56 px transport row below it add up to the unchanged 64 px
                    // bar, so the transport stays on the panel centre line.
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ui, |ui| {
                player_bar(app, &ctx, ui, &palette, compact);
            });

        egui::Panel::left("sidebar")
            // Density changes spacing inside the page, but the navigation column
            // stays put across theme packs so switching themes never shifts the
            // content area sideways.
            .exact_size(if compact { 68.0 } else { 208.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::NONE
                    .fill(chrome(palette.sidebar))
                    .inner_margin(Margin::symmetric(if compact { 8 } else { 10 }, 10)),
            )
            .show(ui, |ui| {
                sidebar(app, ui, &palette, compact);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.right(), rect.top()),
                        egui::pos2(rect.right(), rect.bottom()),
                    ],
                    Stroke::new(1.0, mix(palette.sidebar, palette.text, 0.06)),
                );
            });

        if !app.now_playing {
            queue_overlay(app, &ctx, &palette, palette.surface, 62);
        }

        // Fade the new page contents in without covering them with a full-screen
        // scrim. The old light-theme transition washed the whole page with
        // `palette.bg` at high alpha, which read as a bright white flash.
        let page_opacity = if let Some(started) = app.page_transition_at {
            let t = (started.elapsed().as_secs_f32() / crate::ui::motion::PAGE_FADE_SECONDS)
                .clamp(0.0, 1.0);
            if t >= 1.0 || crate::ui::motion::reduce_motion() {
                app.page_transition_at = None;
                1.0
            } else {
                0.80 + 0.20 * crate::ui::motion::ease_out_cubic(t)
            }
        } else {
            1.0
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(crate::ui::skin::content_fill(&palette, has_wallpaper))
                    .inner_margin(Margin::symmetric(
                        if compact {
                            18
                        } else {
                            palette.density.content_pad.round() as i8
                        },
                        16,
                    )),
            )
            .show(ui, |ui| {
                ui.set_opacity(page_opacity);
                crate::ui::skin::paint_content(ui, &palette);
                crate::ui::library_onboarding::scan_feedback(app, ui, &palette);
                crate::ui::pages::render_page(app, ui, &palette, compact);
            });
    }

    if app.now_playing {
        crate::ui::dialogs::now_playing(app, &ctx);
        if ctx.content_rect().width() <= 980.0 {
            full_player_volume(app, &ctx, &palette);
        }
    }
    if app.modal.is_some() {
        crate::ui::dialogs::modals(app, &ctx);
    }
    draw_toast(app, &ctx, &palette);
    crate::ui::title_bar::handle_resize_edges(&ctx);
}

/// Recent-search panel shown under the focused empty search box on desktop.
/// Mirrors Android's search landing state: recent queries can be picked again
/// or cleared, with a short prompt when there is no history yet.
fn search_history_popup(app: &mut LiltApp, ctx: &egui::Context, palette: &Palette, anchor: Rect) {
    let mut pick: Option<String> = None;
    let mut clear = false;
    let width = anchor.width().max(300.0);
    egui::Area::new(egui::Id::new("search_history_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(anchor.left(), anchor.bottom() + 6.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(10.0)
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(width);
                    if app.state.recent_searches.is_empty() {
                        ui.label(
                            RichText::new(app.t(
                                "Type to search songs, albums, artists, folders and playlists.",
                                "输入关键词搜索歌曲、专辑、艺术家、文件夹和歌单。",
                            ))
                            .size(11.0)
                            .color(palette.muted),
                        );
                        return;
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(app.t("Recent searches", "最近搜索"))
                                .size(11.0)
                                .color(palette.muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::text_button(ui, app.t("Clear", "清空"), palette, true)
                                .clicked()
                            {
                                clear = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for value in &app.state.recent_searches {
                            if widgets::chip(ui, value, false, palette).clicked() {
                                pick = Some(value.clone());
                            }
                        }
                    });
                });
        });
    if clear {
        app.clear_search_history();
        app.search_focus = true;
    }
    if let Some(value) = pick {
        app.search = value;
        app.search_group = crate::app::SearchGroup::All;
        app.search_focus = true;
    }
}

fn top_bar(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    let height = ui.available_height();
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        |ui| {
            let right_reserve = (if compact { 236.0 } else { 330.0 }) + 38.0;
            let search_width = (ui.available_width() - right_reserve).clamp(180.0, 396.0);
            let (field_rect, _) =
                ui.allocate_exact_size(Vec2::new(search_width, 38.0), Sense::hover());
            let radius = 9.0;
            ui.painter()
                .rect_filled(field_rect, radius, mix(palette.bg, palette.text, 0.045));
            ui.painter().rect_stroke(
                field_rect,
                radius,
                Stroke::new(1.0, mix(palette.bg, palette.text, 0.09)),
                StrokeKind::Inside,
            );
            // Icon, input and clear button share one centered row. The old
            // layout positioned the icon with a manual pixel offset while the
            // text edit sized itself, so the placeholder drifted off-centre.
            let inner_rect = field_rect.shrink2(Vec2::new(11.0, 0.0));
            let mut field = ui.new_child(
                UiBuilder::new()
                    .max_rect(inner_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            field.spacing_mut().item_spacing.x = 0.0;
            let (icon_rect, _) = field.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
            icons::paint(field.painter(), icon_rect, Icon::Search, palette.muted, 1.5);
            field.add_space(8.0);
            let clear_slot = 24.0;
            let text_width = (inner_rect.width() - 15.0 - 8.0 - clear_slot).max(40.0);
            let hint = app.t("Search your library", "搜索曲库");
            let response = field.add(
                egui::TextEdit::singleline(&mut app.search)
                    .hint_text(hint)
                    .frame(egui::Frame::NONE)
                    .margin(Margin::symmetric(0, 0))
                    .desired_width(text_width)
                    // TextEdit defaults to LEFT_TOP even when the surrounding
                    // row is centered, which leaves the hint and caret near
                    // the top of the field. Fill the field height and align
                    // the text itself to the same centre line as the icon.
                    .min_size(Vec2::new(text_width, inner_rect.height()))
                    .align(Align2::LEFT_CENTER)
                    .text_color(palette.text),
            );
            if response.changed() {
                app.search_group = crate::app::SearchGroup::All;
            }
            if response.has_focus() && field.input(|i| i.key_pressed(egui::Key::Enter)) {
                let query = app.search.trim().to_owned();
                app.record_search(&query);
            }
            if app.search_focus {
                response.request_focus();
                app.search_focus = false;
            }
            let search_focused = response.has_focus();
            let search_rect = Some(field_rect);
            if app.search.is_empty() {
                field.add_space(clear_slot);
            } else if crate::widgets::text_button(&mut field, "×", palette, false).clicked() {
                app.search.clear();
            }
            if search_focused && app.search.trim().is_empty() {
                if let Some(anchor) = search_rect {
                    search_history_popup(app, field.ctx(), palette, anchor);
                }
            }

            ui.add_space(6.0);
            if icons::icon_button(
                ui,
                Icon::Link,
                30.0,
                palette.muted,
                palette.surface_hi,
                app.t("Get Quark netdisk link", "获取夸克网盘链接"),
            )
            .clicked()
            {
                app.open_quark_link_modal("");
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::icon_button(
                    ui,
                    Icon::Settings,
                    30.0,
                    palette.muted,
                    palette.surface_hi,
                    app.t("Settings", "设置"),
                )
                .clicked()
                {
                    app.navigate(Page::Settings);
                }
                // Discoverable theme switcher: the button shows the active
                // skin and opens every skin (plus the five Classic light/dark
                // modes) instead of silently cycling only the Classic modes.
                theme_menu(app, ui, palette, compact);
                let language_label = match app.lang() {
                    Language::En => "中文",
                    Language::Zh => "EN",
                };
                if crate::widgets::text_button(ui, language_label, palette, false).clicked() {
                    app.state.settings.language = match app.lang() {
                        Language::En => Language::Zh,
                        Language::Zh => Language::En,
                    };
                    app.mark_dirty();
                }
                if !compact {
                    ui.add_space(6.0);
                    egui::Frame::NONE
                        .fill(with_alpha(palette.good, 16))
                        .corner_radius(10.0)
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.painter().circle_filled(
                                    ui.cursor().min + Vec2::new(3.0, 8.0),
                                    2.5,
                                    palette.good,
                                );
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(app.t("LOCAL", "本地"))
                                        .size(8.5)
                                        .color(palette.good)
                                        .strong(),
                                );
                            });
                        });
                }
            });
        },
    );
}

fn theme_mode_label(app: &LiltApp, mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => app.t("Light", "浅色"),
        ThemeMode::Dark => app.t("Dark", "深色"),
        ThemeMode::Black => app.t("Black", "纯黑"),
        ThemeMode::DayNight => app.t("Day/Night", "昼夜"),
        ThemeMode::System => app.t("System", "跟随系统"),
    }
}

/// The top-bar theme control. The combo box names the active skin and lists
/// every skin; the five Classic light/dark modes live in the same popup so the
/// old one-click cycle is no longer the only way to change the theme. Using the
/// shared ComboBox keeps keyboard/mouse behaviour identical to the sort picker.
fn theme_menu(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    let pack = app.state.settings.theme_pack;
    let mut label = pack.label(app.lang()).to_owned();
    if pack == ThemePack::Classic && !compact {
        label.push_str("  ·  ");
        label.push_str(theme_mode_label(app, app.state.settings.theme));
    }
    let mut chosen_pack = None;
    let mut chosen_mode = None;
    egui::ComboBox::from_id_salt("top_bar_theme")
        .selected_text(RichText::new(label).size(11.0).color(palette.muted))
        .width(if compact { 104.0 } else { 196.0 })
        // Tall enough for all six skins plus the five Classic light/dark
        // modes without turning the picker into a scrolling list.
        .height(420.0)
        .show_ui(ui, |ui| {
            // Denser rows than the default menu so the full skin + mode list
            // fits a 720×540 window without scrolling.
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.spacing_mut().interact_size.y = 24.0;
            ui.set_min_width(196.0);
            for candidate in ThemePack::ALL {
                let selected = app.state.settings.theme_pack == candidate;
                if ui
                    .selectable_label(selected, candidate.label(app.lang()))
                    .clicked()
                {
                    chosen_pack = Some(candidate);
                }
            }
            ui.separator();
            ui.label(
                RichText::new(app.t("Classic light / dark", "原味明暗模式"))
                    .size(10.0)
                    .color(palette.faint),
            );
            for mode in [
                ThemeMode::Light,
                ThemeMode::Dark,
                ThemeMode::Black,
                ThemeMode::DayNight,
                ThemeMode::System,
            ] {
                let selected = app.state.settings.theme_pack == ThemePack::Classic
                    && app.state.settings.theme == mode;
                if ui
                    .selectable_label(selected, theme_mode_label(app, mode))
                    .clicked()
                {
                    chosen_mode = Some(mode);
                }
            }
        });
    #[cfg(debug_assertions)]
    if std::env::var_os("LILT_THEME_MENU").is_some() {
        // Screenshot automation: open the skin picker without a click. The
        // ComboBox stores its id as an `IdSalt` and hashes that salt again
        // when it creates the button id.
        let button_id = ui.make_persistent_id(egui::IdSalt::new("top_bar_theme"));
        egui::Popup::open_id(ui.ctx(), button_id.with("popup"));
    }
    if let Some(pack) = chosen_pack {
        app.state.settings.theme_pack = pack;
        app.mark_dirty();
        egui::Popup::close_all(ui.ctx());
    } else if let Some(mode) = chosen_mode {
        app.state.settings.theme_pack = ThemePack::Classic;
        app.state.settings.theme = mode;
        app.mark_dirty();
        egui::Popup::close_all(ui.ctx());
    }
}

fn sidebar(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    let current_page = match &app.detail {
        Some(detail) => Some(detail_parent(detail)),
        None => Some(app.page),
    };
    let nav_height = (ui.available_height() - if compact { 100.0 } else { 105.0 }).max(140.0);
    egui::ScrollArea::vertical()
        .id_salt("sidebar_scroll")
        .max_height(nav_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            if compact {
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Folder,
                    "Folders",
                    "文件夹",
                    Page::Folders,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::List,
                    "Playlists",
                    "歌单",
                    Page::Playlists,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Music,
                    "Songs",
                    "歌曲",
                    Page::Songs,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Disc,
                    "Albums",
                    "专辑",
                    Page::Albums,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Sparkle,
                    "Artists",
                    "艺术家",
                    Page::Artists,
                    current_page,
                    true,
                );
                ui.add_space(8.0);
                widgets::divider(ui, palette);
                ui.add_space(8.0);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Heart,
                    "Favorites",
                    "我喜欢",
                    Page::Favorites,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Gauge,
                    "Leaderboard",
                    "排行榜",
                    Page::MostPlayed,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Clock,
                    "Recently added",
                    "最近添加",
                    Page::Recent,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Refresh,
                    "History",
                    "历史",
                    Page::History,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Bookmark,
                    "Bookmarks",
                    "书签",
                    Page::Bookmarks,
                    current_page,
                    true,
                );
                ui.add_space(8.0);
                widgets::divider(ui, palette);
                ui.add_space(8.0);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Link,
                    "Phone",
                    "手机",
                    Page::PhoneLibrary,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Queue,
                    "Queues",
                    "队列",
                    Page::Queues,
                    current_page,
                    true,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Gauge,
                    "Equalizer",
                    "均衡器",
                    Page::Equalizer,
                    current_page,
                    true,
                );
            } else {
                widgets::section_label(ui, app.t("Library", "曲库"), palette);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Folder,
                    app.t("Folders", "文件夹"),
                    app.t("Folders", "文件夹"),
                    Page::Folders,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::List,
                    app.t("Playlists", "歌单"),
                    app.t("Playlists", "歌单"),
                    Page::Playlists,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Music,
                    app.t("Songs", "歌曲"),
                    app.t("Songs", "歌曲"),
                    Page::Songs,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Disc,
                    app.t("Albums", "专辑"),
                    app.t("Albums", "专辑"),
                    Page::Albums,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Sparkle,
                    app.t("Artists", "艺术家"),
                    app.t("Artists", "艺术家"),
                    Page::Artists,
                    current_page,
                    false,
                );
                ui.add_space(10.0);
                widgets::section_label(ui, app.t("Collections", "收藏"), palette);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Heart,
                    app.t("Favorites", "我喜欢"),
                    app.t("Favorites", "我喜欢"),
                    Page::Favorites,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Gauge,
                    app.t("Leaderboard", "排行榜"),
                    app.t("Leaderboard", "排行榜"),
                    Page::MostPlayed,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Clock,
                    app.t("Recently added", "最近添加"),
                    app.t("Recently added", "最近添加"),
                    Page::Recent,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Refresh,
                    app.t("History", "播放历史"),
                    app.t("History", "播放历史"),
                    Page::History,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Bookmark,
                    app.t("Bookmarks", "书签"),
                    app.t("Bookmarks", "书签"),
                    Page::Bookmarks,
                    current_page,
                    false,
                );
                ui.add_space(12.0);
                widgets::section_label(ui, app.t("Devices", "设备"), palette);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Link,
                    app.t("Phone library", "手机曲库"),
                    app.t("Phone library", "手机曲库"),
                    Page::PhoneLibrary,
                    current_page,
                    false,
                );
                ui.add_space(10.0);
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Queue,
                    app.t("Queues", "队列"),
                    app.t("Queues", "队列"),
                    Page::Queues,
                    current_page,
                    false,
                );
                nav_item(
                    app,
                    ui,
                    palette,
                    Icon::Gauge,
                    app.t("Equalizer", "均衡器"),
                    app.t("Equalizer", "均衡器"),
                    Page::Equalizer,
                    current_page,
                    false,
                );
            }
        });

    if compact {
        ui.vertical_centered(|ui| {
            if icons::icon_button(
                ui,
                Icon::Settings,
                34.0,
                palette.muted,
                palette.surface_hi,
                app.t("Settings", "设置"),
            )
            .clicked()
            {
                app.navigate(Page::Settings);
            }
            if icons::icon_button(
                ui,
                Icon::Refresh,
                34.0,
                if app.scanning && !app.scan_silent {
                    palette.accent
                } else {
                    palette.muted
                },
                palette.surface_hi,
                app.t("Rescan library", "重新扫描"),
            )
            .clicked()
            {
                app.start_scan();
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(app.songs.len().to_string())
                    .size(10.0)
                    .color(palette.faint),
            );
        });
        return;
    }

    ui.vertical(|ui| {
        egui::Frame::NONE
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(palette.radius_l as f32)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(app.t("LIBRARY", "曲库"))
                            .size(8.5)
                            .color(palette.faint)
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_button(
                            ui,
                            Icon::Refresh,
                            24.0,
                            if app.scanning && !app.scan_silent {
                                palette.accent
                            } else {
                                palette.muted
                            },
                            palette.surface_hi,
                            app.t("Rescan library", "重新扫描"),
                        )
                        .clicked()
                        {
                            app.start_scan();
                        }
                    });
                });
                ui.add_space(2.0);
                let total: f64 = app.songs.iter().map(|s| s.duration).sum();
                ui.label(
                    RichText::new(format!(
                        "{}  ·  {}",
                        crate::i18n::tracks(app.lang(), app.songs.len()),
                        crate::i18n::albums(app.lang(), app.albums.len())
                    ))
                    .font(display_font(13.5))
                    .color(palette.text),
                );
                ui.label(
                    RichText::new(match app.last_scan {
                        Some(ts) => format!(
                            "{}  ·  {}",
                            crate::i18n::total_duration(app.lang(), total),
                            crate::i18n::when(app.lang(), Some(ts))
                        ),
                        None => crate::i18n::total_duration(app.lang(), total),
                    })
                    .size(9.0)
                    .color(palette.faint),
                );
                if app.scanning && !app.scan_silent {
                    let response = ui.label(
                        RichText::new(format!(
                            "{} {}",
                            app.t("Scanning", "正在扫描"),
                            app.scan_seen
                        ))
                        .size(9.5)
                        .color(palette.accent),
                    );
                    response.on_hover_text(&app.scan_path);
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn nav_item(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    tooltip: &str,
    page: Page,
    current: Option<Page>,
    compact: bool,
) {
    let selected = current == Some(nav_page(page));
    if widgets::nav_item(ui, icon, label, selected, compact, palette)
        .on_hover_text(tooltip)
        .clicked()
    {
        app.navigate(page);
        if page == Page::Folders {
            app.folder_path = None;
        }
    }
}

/// Progress line and seek handle for the persistent player bar. The line is
/// 2–3 px tall, but the interactive strip is taller so grabbing it is easy.
/// Dragging previews the target time in a bubble and only seeks on release;
/// a plain click seeks immediately. With no loaded track the strip stays inert.
fn player_bar_seek(app: &mut LiltApp, ctx: &egui::Context, ui: &mut Ui, palette: &Palette) {
    let width = ui.available_width();
    let (strip, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
    let duration = app.duration();
    let seekable = app.current_song().is_some() && duration > 0.05;
    let hit = Rect::from_min_max(strip.min, egui::pos2(strip.right(), strip.top() + 9.0));
    let id = ui.scope_id().with("player_bar_seek");
    let response = ui.interact(
        hit,
        id,
        if seekable {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        },
    );
    let hovered = seekable && response.hovered();
    let dragged = seekable && response.dragged();
    let pointer_fraction = response
        .interact_pointer_pos()
        .map(|pos| ((pos.x - strip.left()) / strip.width().max(1.0)).clamp(0.0, 1.0) as f64);
    let progress = if duration > 0.0 {
        (app.position() / duration).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut preview = None;
    if dragged {
        preview = pointer_fraction;
        if let Some(value) = preview {
            // Remember the last previewed fraction: on the release frame egui
            // no longer reports an interaction pointer position.
            ui.data_mut(|data| data.insert_temp(id.with("preview"), value));
        }
    }
    #[cfg(debug_assertions)]
    if preview.is_none() {
        // Screenshot automation: render the drag bubble at a fixed position.
        preview = std::env::var("LILT_SEEK_PREVIEW")
            .ok()
            .and_then(|value| value.parse::<f64>().ok())
            .map(|value| value.clamp(0.0, 1.0));
    }
    let shown = preview.unwrap_or(progress);

    let rail_h = if hovered || dragged { 3.0 } else { 2.0 };
    let rail = Rect::from_min_max(
        egui::pos2(strip.left(), strip.center().y - rail_h * 0.5),
        egui::pos2(strip.right(), strip.center().y + rail_h * 0.5),
    );
    ui.painter().rect_filled(
        rail,
        rail_h * 0.5,
        with_alpha(palette.text, if hovered || dragged { 48 } else { 26 }),
    );
    let fill = Rect::from_min_size(
        rail.min,
        Vec2::new(rail.width() * shown as f32, rail.height()),
    );
    if shown > 0.0 {
        let color = if seekable {
            palette.accent
        } else {
            with_alpha(palette.accent, 90)
        };
        ui.painter().rect_filled(fill, rail_h * 0.5, color);
    }
    if hovered || dragged {
        let thumb = egui::pos2(rail.left() + rail.width() * shown as f32, rail.center().y);
        ui.painter()
            .circle_filled(thumb, if dragged { 4.5 } else { 3.5 }, palette.accent);
    }

    let mut target = None;
    if response.clicked() {
        target = pointer_fraction;
    }
    if response.drag_stopped() {
        target = ui
            .data(|data| data.get_temp::<f64>(id.with("preview")))
            .or(pointer_fraction);
    }
    if let Some(fraction) = target {
        app.seek_fraction(fraction);
    }

    // Hover hints at the current position; dragging previews the seek target.
    // Both use the same bubble so the bar never grows a second overlay row.
    let hover_fraction = response
        .hover_pos()
        .map(|pos| ((pos.x - strip.left()) / strip.width().max(1.0)).clamp(0.0, 1.0) as f64);
    let bubble = if let Some(fraction) = preview {
        Some((
            fraction,
            format!(
                "{} / {}",
                format_duration(duration * fraction),
                format_duration(duration)
            ),
        ))
    } else if hovered {
        hover_fraction.map(|fraction| {
            (
                fraction,
                format!(
                    "{} / {}",
                    format_duration(app.position()),
                    format_duration(duration)
                ),
            )
        })
    } else {
        None
    };
    if let Some((fraction, label)) = bubble {
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("player_bar_seek_bubble"),
        ));
        let galley = painter.layout_no_wrap(label, FontId::monospace(10.5), palette.text);
        let bubble_w = galley.size().x + 18.0;
        let screen = ctx.content_rect();
        let anchor_x = rail.left() + rail.width() * fraction as f32;
        let bubble = Rect::from_min_size(
            egui::pos2(
                (anchor_x - bubble_w * 0.5)
                    .clamp(screen.left() + 4.0, screen.right() - bubble_w - 4.0),
                (strip.top() - 29.0).max(screen.top() + 4.0),
            ),
            Vec2::new(bubble_w, 22.0),
        );
        painter.rect_filled(bubble, 8.0, palette.surface);
        painter.rect_stroke(
            bubble,
            8.0,
            Stroke::new(1.0, palette.border_strong),
            egui::StrokeKind::Inside,
        );
        painter.galley(bubble.center() - galley.size() * 0.5, galley, palette.text);
    }
}

/// Compact volume entry: an icon button that opens a small popup slider. Used
/// wherever the inline slider does not fit (narrow player bar, narrow full
/// player) so volume is never unreachable.
fn volume_popup_button(
    ui: &mut Ui,
    app: &mut LiltApp,
    palette: &Palette,
    id_salt: &str,
    fg: Color32,
    bg: Color32,
) {
    let volume = app.state.settings.volume;
    let icon = if volume <= 0.001 {
        Icon::VolumeMute
    } else {
        Icon::Volume
    };
    let response = icons::icon_button(ui, icon, 26.0, fg, bg, app.t("Volume", "音量"));
    let popup_id = ui.make_persistent_id(id_salt);
    #[cfg(debug_assertions)]
    if std::env::var_os("LILT_VOLUME_POPUP").is_some() {
        // Screenshot automation: show the compact volume slider without a click.
        egui::Popup::open_id(ui.ctx(), popup_id);
    }
    let mut changed = None;
    egui::Popup::from_response(&response)
        .id(popup_id)
        .open_memory(response.clicked().then_some(egui::SetOpenCommand::Toggle))
        .align(egui::RectAlign::TOP_START)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(154.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(app.t("Volume", "音量"))
                        .size(10.5)
                        .color(palette.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}%", (volume * 100.0).round() as u32))
                            .size(10.5)
                            .color(palette.muted),
                    );
                });
            });
            ui.add_space(2.0);
            let response = ui.allocate_ui_with_layout(
                Vec2::new(154.0, 20.0),
                Layout::left_to_right(Align::Center),
                |ui| widgets::volume_slider(ui, volume, palette),
            );
            if let Some(value) = response.inner {
                changed = Some(value);
            }
        });
    if let Some(value) = changed {
        app.set_volume(value);
    }
}

/// Narrow full-player pages cover the persistent player bar, so they get their
/// own volume entry anchored in the free space left of the queue button. The
/// immersive player paints its own backdrop, so the icon uses that surface's
/// ink instead of the page palette (a light Classic theme would otherwise draw
/// a dark icon on the dark player backdrop).
fn full_player_volume(app: &mut LiltApp, ctx: &egui::Context, palette: &Palette) {
    let seed = app
        .current_song()
        .map(|song| song.album.clone())
        .unwrap_or_else(|| "Lilt".to_owned());
    let cover = crate::theme::cover_palette(&seed, palette.accent, true);
    let player_theme = crate::ui::player_theme::PlayerTheme::for_palette(palette, &cover);
    let ink = player_theme.ink;
    let screen = crate::ui::title_bar::content_rect(ctx);
    let position = egui::pos2(screen.right() - 96.0, screen.top() + 11.0);
    egui::Area::new(egui::Id::unique("full_player_volume"))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            volume_popup_button(
                ui,
                app,
                palette,
                "full_player_volume_popup",
                with_alpha(ink, 220),
                with_alpha(ink, 20),
            );
        });
}

fn player_bar(
    app: &mut LiltApp,
    ctx: &egui::Context,
    ui: &mut Ui,
    palette: &Palette,
    compact: bool,
) {
    // A 4 px strip along the very top of the bar carries the progress line and
    // its enlarged hit area. It is allocated before the 56 px row so the bar
    // keeps its 64 px height and the transport keeps the panel centre.
    player_bar_seek(app, ctx, ui, palette);
    let current = app.current_song().cloned();
    let width = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let center_w = 330.0;
    let side_w = ((width - center_w - gap * 2.0) / 2.0).max(120.0);
    let mode = PlaybackMode::from_settings(app.shuffle, app.repeat);
    let remote_current = current
        .as_ref()
        .is_some_and(|song| app.is_remote_key(&song.key));
    let favorite = current.as_ref().is_some_and(|song| song.favorite);
    let favorite_label = if favorite {
        app.t("Remove favorite", "取消收藏")
    } else {
        app.t("Favorite", "收藏")
    };
    ui.allocate_ui_with_layout(
        Vec2::new(width, 56.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            // Left: artwork + title. A fixed-width column keeps the centre
            // transport independent of the title/artist length.
            ui.allocate_ui_with_layout(
                Vec2::new(side_w, 56.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(side_w);
                    let cover_size = 40.0;
                    let texture = current
                        .as_ref()
                        .and_then(|song| app.load_cover_texture(ctx, song));
                    let (cover_rect, cover_response) =
                        ui.allocate_exact_size(Vec2::splat(cover_size), Sense::click());
                    if let Some(texture) = &texture {
                        ui.put(
                            cover_rect,
                            egui::Image::new(texture)
                                .fit_to_exact_size(cover_rect.size())
                                .corner_radius(7.0),
                        );
                    } else {
                        widgets::draw_cover(
                            ui.painter(),
                            cover_rect,
                            current.as_ref().map(|s| s.album.as_str()).unwrap_or("Lilt"),
                            palette,
                        );
                    }
                    if cover_response.hovered() {
                        // A bare picture silently doubling as a button: give it
                        // a ring, the hand cursor and a tooltip.
                        ui.painter().rect_stroke(
                            cover_rect,
                            7.0,
                            Stroke::new(1.0, with_alpha(palette.accent, 150)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let cover_response = cover_response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(app.t("Open player", "打开播放页"));
                    if cover_response.clicked() {
                        app.now_playing = true;
                    }
                    ui.add_space(10.0);
                    let text_width = (side_w - 80.0).max(90.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_width, 42.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.add_space(2.0);
                            let title = current
                                .as_ref()
                                .map(|s| s.display_title().to_owned())
                                .unwrap_or_else(|| app.t("Choose a song", "选择一首歌").to_owned());
                            let title_response = ui.add(
                                egui::Label::new(
                                    RichText::new(title.clone())
                                        .size(12.0)
                                        .color(palette.text)
                                        .strong(),
                                )
                                .truncate()
                                .sense(Sense::click()),
                            );
                            if title_response.hovered() {
                                ui.painter().line_segment(
                                    [
                                        egui::pos2(
                                            title_response.rect.left(),
                                            title_response.rect.bottom() + 1.0,
                                        ),
                                        egui::pos2(
                                            title_response.rect.right(),
                                            title_response.rect.bottom() + 1.0,
                                        ),
                                    ],
                                    Stroke::new(1.0, with_alpha(palette.accent, 180)),
                                );
                            }
                            let title_response = title_response
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(app.t("Open player", "打开播放页"));
                            if title_response.clicked() {
                                app.now_playing = true;
                            }
                            let subtitle = current
                                .as_ref()
                                .map(|s| s.display_artist().to_owned())
                                .unwrap_or_else(|| {
                                    app.t("Your local library", "你的本地曲库").to_owned()
                                });
                            ui.label(RichText::new(subtitle).size(10.0).color(palette.faint));
                        },
                    );
                },
            );

            // Center: the same shared transport component as the full player.
            let actions = ui
                .allocate_ui_with_layout(
                    Vec2::new(center_w, 56.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.set_width(center_w);
                        widgets::transport_controls(
                            ui,
                            app.playing,
                            mode,
                            if remote_current { None } else { Some(favorite) },
                            palette,
                            44.0,
                            [
                                app.t("Playback mode", "播放模式"),
                                app.t("Previous", "上一首"),
                                app.t("Play / pause", "播放 / 暂停"),
                                app.t("Next", "下一首"),
                                favorite_label,
                            ],
                            0.0,
                        )
                    },
                )
                .inner;
            if actions.cycle_mode {
                app.cycle_playback_mode();
            }
            if actions.previous {
                app.prev_track();
            }
            if actions.play_pause {
                app.toggle_play();
            }
            if actions.next {
                app.next_track(false);
            }
            if actions.favorite {
                if let Some(key) = app.current_key.clone() {
                    app.toggle_favorite(&key);
                }
            }

            // Right: volume, sleep, queue, expand
            ui.allocate_ui_with_layout(
                Vec2::new(side_w, 56.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.set_width(side_w);
                    if icons::icon_button(
                        ui,
                        Icon::Expand,
                        26.0,
                        palette.muted,
                        palette.surface_hi,
                        app.t("Open player", "打开播放页"),
                    )
                    .clicked()
                    {
                        app.now_playing = true;
                    }
                    if icons::icon_button_toggle(
                        ui,
                        Icon::MiniPlayer,
                        26.0,
                        if app.state.settings.mini_player {
                            palette.accent
                        } else {
                            palette.muted
                        },
                        palette.surface_hi,
                        app.t("Mini player", "迷你播放器"),
                        app.state.settings.mini_player,
                    )
                    .clicked()
                    {
                        app.toggle_mini_player();
                    }
                    let queue_count = app.active_queue().map(|q| q.songs.len()).unwrap_or(0);
                    let queue_response = icons::icon_button_toggle(
                        ui,
                        Icon::Queue,
                        26.0,
                        if app.queue_drawer {
                            palette.accent
                        } else {
                            palette.muted
                        },
                        palette.surface_hi,
                        app.t("Queue", "队列"),
                        app.queue_drawer,
                    );
                    if queue_count > 0 {
                        let badge = Rect::from_center_size(
                            queue_response.rect.right_top() + Vec2::new(-3.0, 5.0),
                            Vec2::splat(13.0),
                        );
                        ui.painter()
                            .circle_filled(badge.center(), 6.5, palette.accent);
                        ui.painter().text(
                            badge.center(),
                            Align2::CENTER_CENTER,
                            queue_count.to_string(),
                            FontId::monospace(8.0),
                            palette.on_accent,
                        );
                    }
                    if queue_response.clicked() {
                        app.toggle_queue_drawer();
                    }
                    if let Some(remaining) = app.sleep_remaining() {
                        let minutes = (remaining + 59) / 60;
                        if icons::icon_button(
                            ui,
                            Icon::Clock,
                            26.0,
                            palette.accent,
                            palette.surface_hi,
                            app.t("Sleep timer", "睡眠定时"),
                        )
                        .clicked()
                        {
                            app.open_sleep_timer();
                        }
                        if !compact {
                            ui.label(
                                RichText::new(format!("{minutes}m"))
                                    .size(9.5)
                                    .color(palette.accent),
                            );
                        }
                    } else if icons::icon_button(
                        ui,
                        Icon::Clock,
                        26.0,
                        palette.muted,
                        palette.surface_hi,
                        app.t("Sleep timer", "睡眠定时"),
                    )
                    .clicked()
                    {
                        app.open_sleep_timer();
                    }
                    // The threshold is the window width, not the inner row
                    // width, so a 980 px window gets the compact entry and a
                    // 981 px window keeps the inline slider.
                    let narrow = ctx.content_rect().width() <= 980.0;
                    if !narrow {
                        ui.add_space(4.0);
                        let volume = app.state.settings.volume;
                        let response = ui.allocate_ui_with_layout(
                            Vec2::new(104.0, 18.0),
                            Layout::left_to_right(Align::Center),
                            |ui| widgets::volume_slider(ui, volume, palette),
                        );
                        if let Some(value) = response.inner {
                            app.set_volume(value);
                        }
                    } else {
                        // Narrow windows keep a working volume entry: the icon
                        // opens a small popup slider instead of the inline one.
                        volume_popup_button(
                            ui,
                            app,
                            palette,
                            "player_bar_volume",
                            palette.muted,
                            palette.surface_hi,
                        );
                    }
                },
            );
        },
    );
}

/// Shared right-side queue drawer for the main window and the now-playing
/// overlay. The panel slides in from the right edge, dims the page behind it
/// and closes when the scrim is clicked outside the panel.
pub(crate) fn queue_overlay(
    app: &mut LiltApp,
    ctx: &egui::Context,
    palette: &Palette,
    panel_fill: Color32,
    dim_alpha: u8,
) {
    // Dialogs own the screen while they are open. Hiding the drawer avoids a
    // tooltip-layer scrim sitting above the dialog backdrop; the drawer comes
    // back unchanged once the dialog closes.
    if app.modal.is_some() {
        return;
    }
    let screen = crate::ui::title_bar::content_rect(ctx);
    let progress =
        crate::ui::motion::drawer_progress(ctx, "queue_drawer_progress", app.queue_drawer);
    if !app.queue_drawer && progress <= 0.001 {
        return;
    }
    let eased = crate::ui::motion::ease_out_cubic(progress);
    let margin = 16.0;
    let panel_w = 306.0_f32.min((screen.width() - margin * 2.0).max(1.0));
    // At zero the panel sits just beyond the right edge; at one it leaves the
    // usual margin. Easing is applied to the travel, not the width, so the
    // list itself never stretches.
    let left = screen.right() - (panel_w + margin) * eased;
    let (top_margin, bottom_margin) = if app.now_playing {
        (56.0, 104.0)
    } else {
        (68.0, 86.0)
    };
    let panel = Rect::from_min_max(
        egui::pos2(left, screen.top() + top_margin),
        egui::pos2(left + panel_w, screen.bottom() - bottom_margin),
    );
    egui::Area::new(egui::Id::unique("queue_drawer_overlay"))
        .fixed_pos(screen.min)
        .order(egui::Order::Tooltip)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            let (scrim_rect, scrim) = ui.allocate_exact_size(screen.size(), Sense::click());
            let alpha = (dim_alpha as f32 * eased).round() as u8;
            ui.painter()
                .rect_filled(scrim_rect, 0.0, Color32::from_black_alpha(alpha));
            let clicked_outside = scrim.clicked()
                && scrim
                    .interact_pointer_pos()
                    .is_none_or(|pos| !panel.contains(pos));
            if clicked_outside {
                app.queue_drawer = false;
            }
            ui.painter().rect_filled(
                panel.expand(3.0),
                19.0,
                Color32::from_black_alpha((90.0 * eased).round() as u8),
            );
            ui.painter().rect(
                panel,
                16.0,
                panel_fill,
                Stroke::new(1.0, mix(panel_fill, palette.text, 0.09)),
                egui::StrokeKind::Inside,
            );
            let inner = panel.shrink2(Vec2::new(14.0, 12.0));
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(inner)
                    .layout(Layout::top_down(Align::Min)),
            );
            child.set_clip_rect(inner.intersect(ui.clip_rect()));
            queue_drawer(app, &mut child, palette, panel_fill);
        });
}

pub(crate) fn queue_drawer(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, panel_fill: Color32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(app.t("Play queue", "播放队列"))
                .font(display_font(14.0))
                .color(palette.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::icon_button(
                ui,
                Icon::Close,
                26.0,
                palette.muted,
                palette.surface_hi,
                app.t("Close", "关闭"),
            )
            .clicked()
            {
                app.queue_drawer = false;
            }
        });
    });
    let queue_info = app
        .active_queue()
        .map(|q| (q.id, q.name.clone(), q.index, q.songs.len()));
    let Some((queue_id, queue_name, current_index, total)) = queue_info else {
        widgets::empty_state(
            ui,
            Icon::Queue,
            app.t("No queue", "没有队列"),
            app.t("Play something to start one.", "播放歌曲即可创建队列。"),
            palette,
        );
        if crate::widgets::primary_button(
            ui,
            app.t("New queue", "新建队列"),
            Some(Icon::Plus),
            palette,
        )
        .clicked()
        {
            app.new_queue_dialog();
        }
        return;
    };
    ui.add_space(2.0);
    ui.label(
        RichText::new(format!(
            "{}  ·  {} / {}",
            queue_name,
            if total == 0 { 0 } else { current_index + 1 },
            total
        ))
        .size(10.5)
        .color(palette.muted),
    );
    ui.add_space(8.0);
    let keys = app
        .state
        .queue_by_id(queue_id)
        .map(|q| q.songs.clone())
        .unwrap_or_default();
    let scroll_height = (ui.available_height() - 90.0).max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("queue_drawer_scroll")
        .max_height(scroll_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (index, key) in keys.iter().enumerate() {
                let Some(song) = app.song_by_key(key).cloned() else {
                    continue;
                };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
                let is_current = index == current_index;
                if is_current && app.queue_scroll_to_current {
                    ui.scroll_to_rect(rect, Some(Align::Center));
                    app.queue_scroll_to_current = false;
                }
                if is_current {
                    ui.painter()
                        .rect_filled(rect, 8.0, mix(panel_fill, palette.accent, 0.10));
                } else if response.hovered() {
                    ui.painter()
                        .rect_filled(rect, 8.0, mix(panel_fill, palette.text, 0.05));
                }
                let art = Rect::from_center_size(
                    egui::pos2(rect.left() + 22.0, rect.center().y),
                    Vec2::splat(32.0),
                );
                widgets::draw_cover(ui.painter(), art, &song.album, palette);
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    egui::pos2(rect.left() + 44.0, rect.top() + 5.0),
                    egui::pos2(rect.right() - 32.0, rect.bottom() - 3.0),
                ));
                clip.text(
                    egui::pos2(rect.left() + 44.0, rect.top() + 19.0),
                    Align2::LEFT_CENTER,
                    song.display_title(),
                    FontId::proportional(11.5),
                    if is_current {
                        palette.accent
                    } else {
                        palette.text
                    },
                );
                clip.text(
                    egui::pos2(rect.left() + 44.0, rect.top() + 35.0),
                    Align2::LEFT_CENTER,
                    song.display_artist(),
                    FontId::proportional(9.5),
                    palette.muted,
                );
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if pos.x > rect.right() - 30.0 {
                            app.remove_from_queue(queue_id, key);
                        } else {
                            if queue_id != crate::lan::LAN_QUEUE_ID {
                                app.switch_queue(queue_id, false);
                            }
                            app.play_active_queue_at(index);
                        }
                    }
                }
                // The right 30 px removes the song. Paint the zone's own state
                // so the destructive hit area is visible before it is pressed.
                let over_close = response
                    .hover_pos()
                    .is_some_and(|pos| pos.x > rect.right() - 30.0);
                if over_close {
                    ui.painter().rect_filled(
                        Rect::from_center_size(
                            egui::pos2(rect.right() - 16.0, rect.center().y),
                            Vec2::splat(20.0),
                        ),
                        6.0,
                        with_alpha(palette.accent, 34),
                    );
                }
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(
                        egui::pos2(rect.right() - 16.0, rect.center().y),
                        Vec2::splat(11.0),
                    ),
                    Icon::Close,
                    if over_close {
                        palette.accent
                    } else {
                        with_alpha(palette.muted, 110)
                    },
                    1.2,
                );
            }
        });
    ui.add_space(6.0);
    if crate::widgets::ghost_button(
        ui,
        app.t("All queues", "全部队列"),
        Some(Icon::Queue),
        palette,
    )
    .clicked()
    {
        app.queue_drawer = false;
        app.navigate(Page::Queues);
    }
    if queue_id != crate::lan::LAN_QUEUE_ID
        && crate::widgets::ghost_button(
            ui,
            app.t("New queue", "新建队列"),
            Some(Icon::Plus),
            palette,
        )
        .clicked()
    {
        app.new_queue_dialog();
    }
}

fn draw_toast(app: &mut LiltApp, ctx: &egui::Context, palette: &Palette) {
    let Some(toast) = &app.toast else { return };
    let text = toast.text.clone();
    let elapsed = toast.born.elapsed().as_secs_f32();
    let enter = (elapsed / crate::ui::motion::TOAST_SECONDS).clamp(0.0, 1.0);
    let exit = ((1.9 - elapsed) / crate::ui::motion::TOAST_SECONDS).clamp(0.0, 1.0);
    let alpha = crate::ui::motion::ease_out_cubic(enter.min(exit));
    let rise = (1.0 - crate::ui::motion::ease_out_cubic(enter)) * 10.0;
    let fill = mix(palette.surface, palette.text, 0.04);
    egui::Area::new(egui::Id::unique("toast"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -116.0 + rise])
        .order(egui::Order::Tooltip)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_opacity(alpha);
            egui::Frame::NONE
                .fill(fill)
                .stroke(Stroke::new(1.0, mix(fill, palette.text, 0.10)))
                .corner_radius(11.0)
                .inner_margin(Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.set_max_width(400.0);
                    ui.horizontal(|ui| {
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(
                                ui.cursor().min + Vec2::new(7.0, 8.0),
                                Vec2::splat(13.0),
                            ),
                            Icon::Check,
                            palette.good,
                            1.5,
                        );
                        ui.add_space(20.0);
                        ui.label(RichText::new(text).size(11.5).color(palette.text));
                    });
                });
        });
    if elapsed < 1.9 {
        ctx.request_repaint();
    }
}
