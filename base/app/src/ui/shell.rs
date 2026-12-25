use crate::app::LiltApp;
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, mix, with_alpha, Palette};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Margin, Rect, Response, RichText, Sense, Stroke,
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
                top_bar(app, &ctx, ui, &palette, compact);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.left(), rect.bottom()),
                        egui::pos2(rect.right(), rect.bottom()),
                    ],
                    Stroke::new(1.0, palette.border),
                );
            });

        // 82 px R1 bottom bar spans the full window width (like `.r1-bottom-bar`).
        egui::Panel::bottom("player_bar")
            .exact_size(82.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::NONE
                    .fill(chrome(palette.surface))
                    .inner_margin(Margin::symmetric(0, 0)),
            )
            .show(ui, |ui| {
                player_bar(app, &ctx, ui, &palette);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.left(), rect.top()),
                        egui::pos2(rect.right(), rect.top()),
                    ],
                    Stroke::new(1.0, palette.border),
                );
            });

        // Left rail: 216 px expanded, 74 px compact.
        let rail_compact = app.rail_compact || screen.width() < 760.0;
        egui::Panel::left("sidebar")
            .exact_size(if rail_compact { 74.0 } else { 216.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::NONE
                    .fill(chrome(palette.sidebar))
                    .inner_margin(Margin::symmetric(
                        if rail_compact { 9 } else { 12 },
                        12,
                    )),
            )
            .show(ui, |ui| {
                sidebar(app, ui, &palette, rail_compact);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::pos2(rect.right(), rect.top()),
                        egui::pos2(rect.right(), rect.bottom()),
                    ],
                    Stroke::new(1.0, palette.border),
                );
            });

        let dock_rule_open = !matches!(app.page, Page::Settings | Page::Equalizer)
            || app.context_dock_force_open;
        if !app.now_playing && app.context_dock_open && dock_rule_open {
            egui::Panel::right("r1_context_dock")
                .exact_size(324.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::NONE
                        .fill(chrome(palette.surface))
                        .inner_margin(Margin::symmetric(0, 0)),
                )
                .show(ui, |ui| {
                    crate::ui::r1_dock::render(app, &ctx, ui, &palette);
                    let rect = ui.max_rect();
                    ui.painter().line_segment(
                        [
                            egui::pos2(rect.left(), rect.top()),
                            egui::pos2(rect.left(), rect.bottom()),
                        ],
                        Stroke::new(1.0, palette.border),
                    );
                });
        }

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
                            16
                        } else {
                            palette.density.content_pad.round() as i8
                        },
                        12,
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
    crate::ui::r1_popovers::r1_tools_popover(app, &ctx, &palette);
    crate::ui::r1_popovers::r1_lyrics_offset_popover(app, &ctx, &palette);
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

fn top_bar(app: &mut LiltApp, _ctx: &egui::Context, ui: &mut Ui, palette: &Palette, compact: bool) {
    let height = ui.available_height();
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // Rail toggle (Icon::Menu) and Back.
            if icons::icon_button(
                ui,
                Icon::Menu,
                32.0,
                palette.muted,
                palette.accent_soft,
                app.t("Toggle rail", "收起 / 展开侧栏"),
            )
            .clicked()
            {
                app.rail_compact = !app.rail_compact;
            }
            let can_back = app.can_go_back();
            if icons::icon_button(
                ui,
                Icon::ChevronLeft,
                30.0,
                if can_back { palette.text } else { palette.faint },
                palette.accent_soft,
                app.t("Back", "返回"),
            )
            .clicked()
                && can_back
            {
                app.go_back();
            }

            // Wide command search box (height 36, radius 12, Ctrl K badge).
            let right_reserve = if compact { 196.0 } else { 396.0 };
            let avail = ui.available_width();
            let search_width = (avail - right_reserve)
                .clamp(120.0, 580.0)
                .min((avail * 0.66).max(120.0));
            let (field_rect, _) =
                ui.allocate_exact_size(Vec2::new(search_width, 36.0), Sense::hover());
            let radius = 12.0;
            ui.painter().rect_filled(field_rect, radius, palette.surface);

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
            let clear_slot = if app.search.is_empty() { 46.0 } else { 24.0 };
            let text_width = (inner_rect.width() - 15.0 - 8.0 - clear_slot).max(30.0);
            let hint = app.t(
                "Search songs, artists, pinyin…",
                "搜索歌曲、艺术家、拼音…",
            );
            let response = field.add(
                egui::TextEdit::singleline(&mut app.search)
                    .hint_text(hint)
                    .frame(egui::Frame::NONE)
                    .margin(Margin::symmetric(0, 0))
                    .desired_width(text_width)
                    .min_size(Vec2::new(text_width, inner_rect.height()))
                    .align(Align2::LEFT_CENTER)
                    .font(FontId::proportional(12.5))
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
            let (slot_rect, _) = field.allocate_exact_size(Vec2::new(clear_slot, 22.0), Sense::hover());
            if app.search.is_empty() {
                // Ctrl K kbd badge (`.r1-cmd-kbd`).
                let badge_text = "Ctrl K";
                let galley = field.painter().layout_no_wrap(
                    badge_text.to_owned(),
                    FontId::monospace(10.0),
                    palette.faint,
                );
                let bw = galley.size().x + 10.0;
                let br = Rect::from_center_size(slot_rect.center(), Vec2::new(bw, 18.0));
                field
                    .painter()
                    .rect_filled(br, 5.0, palette.surface_hi);
                field.painter().galley(br.center() - galley.size() * 0.5, galley, palette.faint);
            } else if icons::icon_button(
                &mut field,
                Icon::Close,
                22.0,
                palette.muted,
                palette.surface_hi,
                app.t("Clear", "清除"),
            )
            .clicked()
            {
                app.search.clear();
            }

            ui.painter().rect_stroke(
                field_rect,
                radius,
                Stroke::new(
                    1.0,
                    if search_focused {
                        palette.accent
                    } else {
                        palette.border
                    },
                ),
                StrokeKind::Inside,
            );
            if search_focused {
                ui.painter().rect_stroke(
                    field_rect.expand(2.5),
                    14.0,
                    Stroke::new(2.0, with_alpha(palette.accent, 32)),
                    StrokeKind::Inside,
                );
            }
            if search_focused && app.search.trim().is_empty() {
                search_history_popup(app, ui, palette, field_rect);
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let dock_visible = app.context_dock_open
                    && (!matches!(app.page, Page::Settings | Page::Equalizer)
                        || app.context_dock_force_open);
                if icons::icon_button_toggle(
                    ui,
                    Icon::PanelRight,
                    32.0,
                    if dock_visible { palette.accent } else { palette.muted },
                    palette.accent_soft,
                    app.t("Context dock", "右侧上下文停靠栏"),
                    dock_visible,
                )
                .clicked()
                {
                    if matches!(app.page, Page::Settings | Page::Equalizer) {
                        app.context_dock_force_open = !app.context_dock_force_open;
                        if app.context_dock_force_open {
                            app.context_dock_open = true;
                        }
                    } else {
                        app.context_dock_open = !app.context_dock_open;
                        if !app.context_dock_open {
                            app.context_dock_force_open = false;
                        }
                    }
                }
                if icons::icon_button_toggle(
                    ui,
                    Icon::MiniPlayer,
                    32.0,
                    if app.state.settings.mini_player {
                        palette.accent
                    } else {
                        palette.muted
                    },
                    palette.accent_soft,
                    app.t("Mini player", "迷你播放器"),
                    app.state.settings.mini_player,
                )
                .clicked()
                {
                    app.toggle_mini_player();
                }
                if icons::icon_button_toggle(
                    ui,
                    Icon::DesktopLyrics,
                    32.0,
                    if app.state.settings.desktop_lyrics {
                        palette.accent
                    } else {
                        palette.muted
                    },
                    palette.accent_soft,
                    app.t("Desktop lyrics", "桌面歌词"),
                    app.state.settings.desktop_lyrics,
                )
                .clicked()
                {
                    app.toggle_desktop_lyrics();
                }
                let language_label = match app.lang() {
                    Language::En => "中",
                    Language::Zh => "EN",
                };
                let lang_btn = egui::Button::new(
                    RichText::new(language_label)
                        .size(11.5)
                        .color(palette.text),
                )
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(8.0)
                .min_size(Vec2::new(32.0, 30.0));
                if ui
                    .add(lang_btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.state.settings.language = match app.lang() {
                        Language::En => Language::Zh,
                        Language::Zh => Language::En,
                    };
                    app.mark_dirty();
                }

                theme_menu(app, ui, palette, compact);

                if !compact {
                    let (pill, _) = ui.allocate_exact_size(Vec2::new(58.0, 22.0), Sense::hover());
                    ui.painter()
                        .rect_filled(pill, 11.0, with_alpha(palette.good, 22));
                    ui.painter().circle_filled(
                        egui::pos2(pill.left() + 11.0, pill.center().y),
                        2.5,
                        palette.good,
                    );
                    ui.painter().text(
                        egui::pos2(pill.left() + 20.0, pill.center().y),
                        Align2::LEFT_CENTER,
                        app.t("LOCAL", "本地"),
                        FontId::proportional(10.0),
                        palette.good,
                    );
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
    let label = pack.label(app.lang()).to_owned();
    let max_w = if compact { 118.0 } else { 184.0 };
    let galley = ui.painter().layout_no_wrap(
        label,
        FontId::proportional(11.5),
        palette.text,
    );
    let pill_w = (galley.size().x + 48.0).clamp(86.0, max_w).min(ui.available_width().max(80.0));
    let (pill_rect, response) =
        ui.allocate_exact_size(Vec2::new(pill_w, 30.0), Sense::click());
    ui.painter().rect_filled(pill_rect, 15.0, palette.surface);
    ui.painter().rect_stroke(
        pill_rect,
        15.0,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );
    ui.painter().circle_filled(
        egui::pos2(pill_rect.left() + 14.0, pill_rect.center().y),
        5.0,
        palette.accent,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(pill_rect.right() - 15.0, pill_rect.center().y),
            Vec2::splat(12.0),
        ),
        Icon::ChevronDown,
        palette.muted,
        1.4,
    );
    let text_clip = ui.painter().with_clip_rect(Rect::from_min_max(
        egui::pos2(pill_rect.left() + 24.0, pill_rect.top()),
        egui::pos2(pill_rect.right() - 26.0, pill_rect.bottom()),
    ));
    text_clip.galley(
        egui::pos2(
            pill_rect.left() + 24.0,
            pill_rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        palette.text,
    );
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(app.t("Theme & skin", "主题与皮肤"));

    let popup_id = ui.make_persistent_id("r1_theme_menu_popup");
    let mut chosen_pack = None;
    let mut chosen_mode = None;
    egui::Popup::from_response(&response)
        .id(popup_id)
        .open_memory(response.clicked().then_some(egui::SetOpenCommand::Toggle))
        .align(egui::RectAlign::BOTTOM_END)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border_strong))
                .corner_radius(12.0)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.spacing_mut().interact_size.y = 25.0;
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
        });
    #[cfg(debug_assertions)]
    if std::env::var_os("LILT_THEME_MENU").is_some() {
        egui::Popup::open_id(ui.ctx(), popup_id);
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

#[allow(clippy::too_many_arguments)]
fn r1_nav_btn(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    badge: Option<&str>,
    selected: bool,
    compact: bool,
    id_tag: &str,
) -> Response {
    let full_w = ui.available_width();
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(full_w, 38.0), Sense::hover());
    let btn_w = if compact { 48.0 } else { full_w };
    let rect = Rect::from_center_size(row_rect.center(), Vec2::new(btn_w, 38.0));
    let response = ui.interact(
        rect,
        ui.scope_id().with("r1-nav-btn").with(id_tag),
        Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let hover = response.hovered();
    if selected {
        ui.painter().rect_filled(rect, 11.0, palette.accent_soft);
    } else if hover {
        ui.painter().rect_filled(rect, 11.0, palette.surface_hi);
    }
    let icon_color = if selected {
        palette.accent
    } else if hover {
        palette.text
    } else {
        palette.muted
    };
    if compact {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
            icon,
            icon_color,
            1.5,
        );
    } else {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(rect.left() + 12.0 + 9.0, rect.center().y),
                Vec2::splat(18.0),
            ),
            icon,
            icon_color,
            1.5,
        );
        let badge_reserve = if badge.is_some() { 34.0 } else { 12.0 };
        let clip = ui.painter().with_clip_rect(Rect::from_min_max(
            egui::pos2(rect.left() + 38.0, rect.top()),
            egui::pos2(rect.right() - badge_reserve, rect.bottom()),
        ));
        clip.text(
            egui::pos2(rect.left() + 41.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.5),
            if selected { palette.text } else { palette.muted },
        );
        if let Some(badge) = badge {
            ui.painter().text(
                egui::pos2(rect.right() - 12.0, rect.center().y),
                Align2::RIGHT_CENTER,
                badge,
                FontId::monospace(10.0),
                palette.faint,
            );
        }
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            11.0,
            Stroke::new(1.5, with_alpha(palette.accent, 180)),
            StrokeKind::Inside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn sidebar(app: &mut LiltApp, ui: &mut Ui, palette: &Palette, compact: bool) {
    ui.spacing_mut().item_spacing.y = 0.0;

    // Brand mark + wordmark.
    let (brand_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    let mark = Rect::from_center_size(
        egui::pos2(
            if compact {
                brand_rect.center().x
            } else {
                brand_rect.left() + 6.0 + 15.0
            },
            brand_rect.center().y - 2.0,
        ),
        Vec2::splat(30.0),
    );
    ui.painter().rect_filled(mark, 10.0, palette.accent);
    ui.painter().circle_filled(
        egui::pos2(mark.left() + 8.0, mark.top() + 7.0),
        9.0,
        with_alpha(palette.accent_hi, 70),
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(mark.center(), Vec2::splat(18.0)),
        Icon::Music,
        palette.on_accent,
        1.6,
    );
    if !compact {
        ui.painter().text(
            egui::pos2(mark.right() + 10.0, brand_rect.top() + 15.0),
            Align2::LEFT_CENTER,
            "Lilt 声场",
            FontId::proportional(14.0),
            palette.text,
        );
        ui.painter().text(
            egui::pos2(mark.right() + 10.0, brand_rect.top() + 31.0),
            Align2::LEFT_CENTER,
            "SOUNDFIELD",
            FontId::proportional(9.5),
            palette.faint,
        );
    }

    // Section caption ("音乐" or a tiny dot in compact rail).
    let (sec_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    ui.painter().text(
        egui::pos2(
            if compact { sec_rect.center().x } else { sec_rect.left() + 10.0 },
            sec_rect.center().y,
        ),
        if compact {
            Align2::CENTER_CENTER
        } else {
            Align2::LEFT_CENTER
        },
        if compact { "•" } else { app.t("Music", "音乐") },
        FontId::proportional(10.0),
        palette.faint,
    );

    // 4 primary navigation destinations.
    let home_sel = app.page == Page::Home && app.detail.is_none();
    if r1_nav_btn(
        ui,
        palette,
        Icon::Home,
        app.t("Home", "首页"),
        None,
        home_sel,
        compact,
        "home",
    )
    .on_hover_text(app.t("Home", "首页"))
    .clicked()
    {
        app.navigate(Page::Home);
    }
    ui.add_space(3.0);

    let lib_selected = match &app.detail {
        Some(DetailPage::Album(_) | DetailPage::Artist(_)) => true,
        Some(_) => false,
        None => matches!(
            app.page,
            Page::Library
                | Page::Folders
                | Page::Songs
                | Page::Favorites
                | Page::Albums
                | Page::Artists
                | Page::MostPlayed
                | Page::Recent
                | Page::History
                | Page::Bookmarks
        ),
    };
    if r1_nav_btn(
        ui,
        palette,
        Icon::Library,
        app.t("Library", "曲库"),
        None,
        lib_selected,
        compact,
        "library",
    )
    .on_hover_text(app.t("Library", "曲库"))
    .clicked()
    {
        // Keeps `app.library_tab` (defaults to `Page::Songs`).
        app.navigate(Page::Library);
    }
    ui.add_space(3.0);

    let pl_badge = app.state.playlists.len().to_string();
    let pl_selected = (app.page == Page::Playlists && app.detail.is_none())
        || matches!(app.detail, Some(DetailPage::Playlist(_)));
    if r1_nav_btn(
        ui,
        palette,
        Icon::List,
        app.t("Playlists", "歌单"),
        Some(&pl_badge),
        pl_selected,
        compact,
        "playlists",
    )
    .on_hover_text(app.t("Playlists", "歌单"))
    .clicked()
    {
        app.library_tab = Page::Playlists;
        app.navigate(Page::Playlists);
    }
    ui.add_space(3.0);

    let q_badge = app.state.queues.len().to_string();
    let q_selected = (app.page == Page::Queues && app.detail.is_none())
        || matches!(app.detail, Some(DetailPage::Queue(_)));
    if r1_nav_btn(
        ui,
        palette,
        Icon::Queue,
        app.t("Queues", "队列"),
        Some(&q_badge),
        q_selected,
        compact,
        "queues",
    )
    .on_hover_text(app.t("Queues", "队列"))
    .clicked()
    {
        app.navigate(Page::Queues);
    }

    // Bottom group anchored by an explicit flexible spacer.
    let bottom_reserve = if compact { 96.0 } else { 202.0 };
    let spacer_h = (ui.available_height() - bottom_reserve - 12.0).max(8.0);
    ui.add_space(spacer_h);

    if !compact {
        let card_w = (ui.available_width() - 8.0).max(100.0);
        let card_h = 94.0;
        let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), card_h + 10.0), Sense::hover());
        let card_rect = Rect::from_center_size(
            egui::pos2(outer.center().x, outer.top() + card_h * 0.5),
            Vec2::new(card_w, card_h),
        );
        let card_resp = ui.interact(
            card_rect,
            ui.scope_id().with("r1-side-now-card"),
            Sense::click(),
        );
        let song = app.current_song().cloned();
        let queues_len = app.state.queues.len();
        ui.painter().rect_filled(card_rect, 12.0, palette.surface);
        ui.painter().rect_stroke(
            card_rect,
            12.0,
            Stroke::new(
                1.0,
                if card_resp.hovered() {
                    with_alpha(palette.accent, 90)
                } else {
                    palette.border
                },
            ),
            StrokeKind::Inside,
        );
        ui.painter().text(
            egui::pos2(card_rect.left() + 11.0, card_rect.top() + 16.0),
            Align2::LEFT_CENTER,
            app.t("Now listening", "正在聆听"),
            FontId::proportional(11.0),
            palette.muted,
        );
        ui.painter().text(
            egui::pos2(card_rect.right() - 11.0, card_rect.top() + 16.0),
            Align2::RIGHT_CENTER,
            "↗",
            FontId::proportional(11.0),
            palette.accent,
        );
        let clip = ui.painter().with_clip_rect(Rect::from_min_max(
            egui::pos2(card_rect.left() + 11.0, card_rect.top() + 28.0),
            egui::pos2(card_rect.right() - 11.0, card_rect.bottom() - 4.0),
        ));
        clip.text(
            egui::pos2(card_rect.left() + 11.0, card_rect.top() + 39.0),
            Align2::LEFT_CENTER,
            song.as_ref()
                .map(|s| s.display_title())
                .unwrap_or("—"),
            FontId::proportional(12.0),
            palette.text,
        );
        clip.text(
            egui::pos2(card_rect.left() + 11.0, card_rect.top() + 72.0),
            Align2::LEFT_CENTER,
            format!(
                "{queues_len}/20 {}",
                app.t("named queues", "命名队列")
            ),
            FontId::proportional(10.0),
            palette.faint,
        );
        let format_label = song
            .as_ref()
            .map(|s| s.format.to_uppercase())
            .unwrap_or_default();
        ui.painter().text(
            egui::pos2(card_rect.right() - 11.0, card_rect.top() + 72.0),
            Align2::RIGHT_CENTER,
            format_label,
            FontId::monospace(10.0),
            palette.faint,
        );
        if card_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(app.t("Open Listening Room", "打开 Listening Room"))
            .clicked()
        {
            app.open_listening_room();
        }
        ui.add_space(4.0);
    }

    let eq_sel = app.page == Page::Equalizer && app.detail.is_none();
    if r1_nav_btn(
        ui,
        palette,
        Icon::Sliders,
        app.t("Equalizer", "均衡器"),
        None,
        eq_sel,
        compact,
        "equalizer",
    )
    .on_hover_text(app.t("Equalizer", "均衡器"))
    .clicked()
    {
        app.navigate(Page::Equalizer);
    }
    ui.add_space(3.0);

    let set_sel = app.page == Page::Settings && app.detail.is_none();
    if r1_nav_btn(
        ui,
        palette,
        Icon::Settings,
        app.t("Settings", "设置"),
        None,
        set_sel,
        compact,
        "settings",
    )
    .on_hover_text(app.t("Settings", "设置"))
    .clicked()
    {
        app.navigate(Page::Settings);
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

    let rail_h = 3.0_f32;
    let rail = Rect::from_min_max(
        egui::pos2(strip.left(), strip.top()),
        egui::pos2(strip.right(), strip.top() + rail_h),
    );
    ui.painter().rect_filled(rail, 0.0, palette.surface_hi);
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

/// Three-column `minmax(0,1fr) auto minmax(0,1fr)` geometry for the 82 px R1
/// player bar: equal-width left/right columns, centred middle column (so the
/// play button's geometric centre equals the bar content centre) and 16 px
/// gaps on each side of the centre column.
pub fn bottom_bar_column_rects(
    content: Rect,
    center_w: f32,
) -> (Rect, Rect, Rect) {
    let width = content.width().max(0.0);
    let cw = center_w.clamp(0.0, (width - 32.0).max(0.0));
    let side_w = (((width - cw) * 0.5) - 16.0).max(0.0);
    let left = Rect::from_min_size(
        egui::pos2(content.center().x - cw * 0.5 - 16.0 - side_w, content.top()),
        Vec2::new(side_w, content.height()),
    );
    let center = Rect::from_min_size(
        egui::pos2(content.center().x - cw * 0.5, content.top()),
        Vec2::new(cw, content.height()),
    );
    let right = Rect::from_min_size(
        egui::pos2(center.right() + 16.0, content.top()),
        Vec2::new(side_w, content.height()),
    );
    (left, center, right)
}

/// Fixed vertical geometry for centre status badges + transport inside an 82 px
/// player bar. Returns `(transport_rect, badges_rect)` where `transport_rect` has
/// exact `widgets::centered_transport` row height `max(play, side) + 4`, and the
/// whole badge+transport block is vertically centred inside `area` so neither
/// badges nor play circle can extend outside the bar.
fn bottom_bar_center_blocks(
    area: Rect,
    has_badges: bool,
    play_size: f32,
    side_size: f32,
) -> (Rect, Option<Rect>) {
    let row_h = play_size.max(side_size) + 4.0;
    let badge_h = 18.0;
    let block_h = row_h + if has_badges { badge_h + 2.0 } else { 0.0 };
    let block_top = area.center().y - block_h * 0.5;
    let tp_top = if has_badges { block_top + badge_h + 2.0 } else { block_top };
    let transport = Rect::from_min_size(
        egui::pos2(area.left(), tp_top),
        Vec2::new(area.width(), row_h),
    );
    let badges = has_badges.then(|| {
        Rect::from_min_size(
            egui::pos2(area.left(), block_top),
            Vec2::new(area.width(), badge_h),
        )
    });
    (transport, badges)
}

/// Horizontally centred equal-height chip rects with 5 px gaps inside `area`.
fn pb_badge_chip_rects(widths: &[f32], area: Rect) -> Vec<Rect> {
    let gap = 5.0;
    let total: f32 = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let mut x = area.center().x - total * 0.5;
    widths
        .iter()
        .map(|w| {
            let cw = w.max(1.0);
            let r = Rect::from_min_max(
                egui::pos2(x, area.top()),
                egui::pos2(x + cw, area.bottom()),
            );
            x += cw + gap;
            r
        })
        .collect()
}

#[cfg(test)]
mod r1_shell_tests {
    use super::*;

    #[test]
    fn bottom_bar_column_rects_symmetric_and_centred() {
        for (w, h, cw) in [
            (1200.0_f32, 70.0_f32, 300.0_f32),
            (704.0, 70.0, 281.6),
            (360.0, 66.0, 300.0),
            (40.0, 60.0, 300.0),
        ] {
            let content = Rect::from_min_size(egui::pos2(32.0, 90.0), Vec2::new(w, h));
            let (left, center, right) = bottom_bar_column_rects(content, cw);
            assert!(
                (left.width() - right.width()).abs() < 1e-4,
                "left {} != right {}",
                left.width(),
                right.width()
            );
            assert!((center.center().x - content.center().x).abs() < 0.001);
            assert!(left.right() <= center.left());
            assert!(center.right() <= right.left());
            assert!((left.left() - content.left()).abs() < 0.01);
            assert!((right.right() - content.right()).abs() < 0.01);
            assert!((left.top() - content.top()).abs() < 0.01);
        }
    }

    #[test]
    fn transport_play_rect_aligns_with_bottom_bar_centre() {
        let content = Rect::from_min_size(egui::pos2(240.0, 800.0), Vec2::new(1024.0, 70.0));
        let (_, center, _) = bottom_bar_column_rects(content, 300.0);
        let rects = widgets::centered_transport_rects(
            center,
            46.0,
            38.0,
            38.0,
            38.0,
            4.0,
        );
        assert!((rects[2].center().x - content.center().x).abs() < 0.01);
    }

    /// Renders `centered_transport` inside the fixed centre block `player_bar`
    /// uses and verifies BOTH horizontal centring and full vertical containment
    /// inside the 82 px bar (with and without status badges like EQ on).
    #[test]
    fn painted_play_circle_centered_and_inside_bar_with_and_without_badges() {
        let palette = Palette::for_pack(
            ThemePack::Classic,
            ThemeMode::Dark,
            crate::model::Accent::Ember,
            false,
            true,
        );
        let labels = ["Mode", "Prev", "Play", "Next", "Fav"];
        for (bar_w, cw) in [(1180.0_f32, 300.0_f32), (900.0, 280.0), (720.0, 180.0)] {
            for has_badges in [false, true] {
                let bar_rect = Rect::from_min_size(egui::pos2(0.0, 600.0), Vec2::new(bar_w, 82.0));
                let content = Rect::from_min_max(
                    egui::pos2(bar_rect.left() + 18.0, bar_rect.top() + 9.0),
                    egui::pos2(bar_rect.right() - 18.0, bar_rect.bottom() - 9.0),
                );
                let (_, center_col, _) = bottom_bar_column_rects(content, cw);
                let (tp_area, badge_area) = bottom_bar_center_blocks(
                    bar_rect,
                    has_badges,
                    46.0,
                    38.0,
                );
                let transport_rect = Rect::from_min_max(
                    egui::pos2(center_col.center().x - tp_area.width() * 0.5, tp_area.top()),
                    egui::pos2(center_col.center().x + tp_area.width() * 0.5, tp_area.bottom()),
                );
                assert!(transport_rect.top() >= bar_rect.top());
                assert!(transport_rect.bottom() <= bar_rect.bottom());
                if let Some(ba) = badge_area {
                    assert!(ba.top() >= bar_rect.top());
                    assert!(ba.bottom() <= transport_rect.top());
                    assert!(ba.bottom() <= bar_rect.bottom());
                }
                // Cover rect centred in left column stays inside bar
                let (left_col, _, _) = bottom_bar_column_rects(content, cw);
                let cover = Rect::from_center_size(
                    egui::pos2(left_col.left() + 26.0, left_col.center().y),
                    Vec2::splat(52.0),
                );
                assert!(cover.top() >= bar_rect.top() && cover.bottom() <= bar_rect.bottom());

                let mut output = ctx_default_run(&labels, &palette, transport_rect, bar_w);
                output.textures_delta.clear();
                let mut found_center = None;
                for clipped in &output.shapes {
                    if let egui::Shape::Circle(c) = &clipped.shape {
                        if (c.radius - 23.0).abs() < 0.6 {
                            found_center = Some(c.center);
                            break;
                        }
                    }
                }
                let center = found_center.expect("play button base circle painted");
                assert!(
                    (center.x - bar_rect.center().x).abs() < 0.05,
                    "painted play circle x {} != bar centre x {}",
                    center.x,
                    bar_rect.center().x
                );
                assert!(
                    center.y - 23.0 >= bar_rect.top() && center.y + 23.0 <= bar_rect.bottom(),
                    "play circle y={} r=23 outside bar {bar_rect:?} (badges={has_badges})",
                    center.y
                );
            }
        }
    }

    fn ctx_default_run(
        labels: &[&str; 5],
        palette: &Palette,
        transport_rect: Rect,
        bar_w: f32,
    ) -> egui::FullOutput {
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    ui.set_width(bar_w);
                    ui.set_min_height(700.0);
                    let mut child = ui.new_child(
                        UiBuilder::new()
                            .max_rect(transport_rect)
                            .layout(Layout::top_down(Align::Center)),
                    );
                    child.set_clip_rect(transport_rect);
                    widgets::centered_transport(
                        &mut child,
                        250.0,
                        false,
                        PlaybackMode::Sequential,
                        false,
                        palette,
                        46.0,
                        38.0,
                        22.0,
                        false,
                        *labels,
                    );
                });
        })
    }
}

fn player_bar(
    app: &mut LiltApp,
    ctx: &egui::Context,
    ui: &mut Ui,
    palette: &Palette,
) {
    // Fixed 82px bar geometry computed BEFORE any cursor allocation. CSS
    // `.r1-bottom-bar` is an 82px grid (`align-items:center; padding:0 18px`) and
    // `.r1-pb-progress` is `position:absolute; top:0; height:3px` (zero flow height).
    let bar_rect = ui.available_rect_before_wrap();
    let seek_rect = Rect::from_min_max(
        bar_rect.min,
        egui::pos2(bar_rect.right(), bar_rect.top() + 4.0),
    );
    let mut seek_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(seek_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    player_bar_seek(app, ctx, &mut seek_ui, palette);

    // Content band centred on bar midpoint (T+41), top >= seek hit bottom (T+9).
    let content = Rect::from_min_max(
        egui::pos2(bar_rect.left() + 18.0, bar_rect.top() + 9.0),
        egui::pos2(bar_rect.right() - 18.0, bar_rect.bottom() - 9.0),
    );
    let center_w = 300.0_f32.min(content.width() * 0.4);
    let (left_rect, center_rect, right_rect) = bottom_bar_column_rects(content, center_w);

    let current = app.current_song().cloned();
    let mode = PlaybackMode::from_settings(app.shuffle, app.repeat);
    let favorite = current.as_ref().is_some_and(|song| song.favorite);
    let speed = app.state.settings.playback_speed;
    let ab_loop = app.ab_loop;
    let sleep_secs = app.sleep_remaining();
    let sleep_songs = app.sleep_songs_left;
    let eq_on = app.state.settings.eq_enabled;

    // ---- Left: 52 px cover + title + artist/format subtitle (opens room) ----
    let left_resp = ui.interact(
        left_rect,
        ui.make_persistent_id("r1_pb_left_open"),
        Sense::click(),
    );
    if left_resp.hovered() {
        ui.painter().rect_filled(left_rect, 12.0, with_alpha(palette.accent, 8));
    }
    let cover_rect = Rect::from_center_size(
        egui::pos2(left_rect.left() + 26.0, left_rect.center().y),
        Vec2::splat(52.0),
    );
    let texture = current
        .as_ref()
        .and_then(|song| app.load_cover_texture(ctx, song));
    if let Some(tex) = &texture {
        ui.put(
            cover_rect,
            egui::Image::new(tex)
                .fit_to_exact_size(cover_rect.size())
                .corner_radius(12.0),
        );
    } else {
        widgets::draw_cover(
            ui.painter(),
            cover_rect,
            current.as_ref().map(|s| s.album.as_str()).unwrap_or("Lilt"),
            palette,
        );
    }
    let tx = cover_rect.right() + 12.0;
    let text_clip = ui.painter().with_clip_rect(Rect::from_min_max(
        egui::pos2(tx, left_rect.top()),
        egui::pos2(left_rect.right() - 4.0, left_rect.bottom()),
    ));
    let title = current
        .as_ref()
        .map(|s| s.display_title().to_owned())
        .unwrap_or_else(|| app.t("Nothing playing", "暂无播放").to_owned());
    let subtitle = current
        .as_ref()
        .map(|s| format!("{} · {}", s.display_artist(), s.format.to_uppercase()))
        .unwrap_or_else(|| app.t("Your local library", "你的本地曲库").to_owned());
    text_clip.text(
        egui::pos2(tx, left_rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.0),
        palette.text,
    );
    text_clip.text(
        egui::pos2(tx, left_rect.center().y + 11.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        palette.muted,
    );
    if left_resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(app.t("Open Listening Room", "打开 Listening Room"))
        .clicked()
    {
        app.open_listening_room();
    }

    // ---- Centre: optional status badges + R1 centred transport ----
    let favorite_label = if favorite {
        app.t("Remove favorite", "取消收藏")
    } else {
        app.t("Favorite", "收藏")
    };
    let labels = [
        app.t("Playback mode", "播放模式"),
        app.t("Previous", "上一首"),
        app.t("Play / pause", "播放 / 暂停"),
        app.t("Next", "下一首"),
        favorite_label,
    ];
    let mut goto_eq = false;
    let mut open_speed_modal = false;
    let mut open_sleep_modal = false;
    let mut ab_chip_clicked = false;
    let mut ab_chip_rect = None;
    let has_badges = (speed - 1.0).abs() > 0.001
        || ab_loop.is_some()
        || sleep_secs.is_some()
        || sleep_songs.is_some()
        || eq_on;

    // Fixed centre band across full 82px bar height (transport + optional badges
    // block centred on bar midpoint — badges never push transport out of bar).
    let center_band = Rect::from_min_max(
        egui::pos2(center_rect.left(), bar_rect.top()),
        egui::pos2(center_rect.right(), bar_rect.bottom()),
    );
    let (tp_rect, badge_area) = bottom_bar_center_blocks(center_band, has_badges, 46.0, 38.0);

    if let Some(ba) = badge_area {
        // Compact CSS-style pill chips: exact 18px height, hugging label width.
        let mut items: Vec<(u8, String)> = Vec::new();
        if (speed - 1.0).abs() > 0.001 {
            items.push((0, format!("{speed:.2}×")));
        }
        if let Some(ab) = ab_loop {
            let label = match ab.b {
                Some(b) => format!("A-B {}–{}", format_duration(ab.a), format_duration(b)),
                None => format!("A {}", format_duration(ab.a)),
            };
            items.push((1, label));
        }
        if sleep_secs.is_some() || sleep_songs.is_some() {
            let label = if let Some(s) = sleep_secs {
                format!("{}m", (s + 59) / 60)
            } else {
                format!("{} {}", sleep_songs.unwrap_or(1), app.t("songs", "首"))
            };
            items.push((2, label));
        }
        if eq_on {
            items.push((3, "EQ".to_owned()));
        }
        let widths: Vec<f32> = items
            .iter()
            .map(|(_, label)| {
                ui.painter()
                    .layout_no_wrap(label.clone(), FontId::proportional(10.0), palette.accent)
                    .size()
                    .x
                    + 16.0
            })
            .collect();
        for ((tag, label), r) in items.into_iter().zip(pb_badge_chip_rects(&widths, ba)) {
            let resp = ui.interact(r, ui.make_persistent_id(("r1_pb_badge", tag)), Sense::click());
            ui.painter().rect_filled(
                r,
                9.0,
                if resp.hovered() { palette.surface_hi } else { palette.accent_soft },
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(10.0),
                palette.accent,
            );
            if resp.clicked() {
                match tag {
                    0 => open_speed_modal = true,
                    1 => {
                        ab_chip_clicked = true;
                        ab_chip_rect = Some(r);
                    }
                    2 => open_sleep_modal = true,
                    _ => goto_eq = true,
                }
            }
        }
    }

    let mut center_child = ui.new_child(
        UiBuilder::new()
            .max_rect(tp_rect)
            .layout(Layout::top_down(Align::Center)),
    );
    center_child.set_clip_rect(bar_rect);
    center_child.spacing_mut().item_spacing = Vec2::ZERO;
    let actions = widgets::centered_transport(
        &mut center_child,
        250.0,
        app.playing,
        mode,
        favorite,
        palette,
        46.0,
        38.0,
        22.0,
        false,
        labels,
    );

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
    if open_speed_modal {
        app.modal = Some(crate::app::Modal::Speed { value: speed });
    }
    if open_sleep_modal {
        app.open_sleep_timer();
    }
    if goto_eq {
        app.navigate(Page::Equalizer);
    }
    if ab_chip_clicked {
        app.tools_pop = !app.tools_pop;
        app.tools_pop_anchor_rect = ab_chip_rect;
        if !app.tools_pop {
            app.tools_pop_rect = None;
        }
    }

    // ---- Right: volume, Sound & tools, expand to Listening Room ----
    let narrow_vol = ctx.content_rect().width() <= 960.0 || right_rect.width() < 285.0;
    let mut tools_anchor_rect = None;
    let mut toggle_tools = false;
    let right_band = Rect::from_center_size(
        egui::pos2(right_rect.center().x, bar_rect.center().y),
        Vec2::new(right_rect.width(), 42.0),
    );
    let mut right_child = ui.new_child(
        UiBuilder::new()
            .max_rect(right_band)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right_child.set_clip_rect(right_rect);
    right_child.spacing_mut().item_spacing.x = 6.0;

    if icons::icon_button(
        &mut right_child,
        Icon::ChevronUp,
        34.0,
        palette.text,
        palette.accent_soft,
        app.t("Listening Room", "全窗聆听室"),
    )
    .clicked()
    {
        app.open_listening_room();
    }

    let non_default_tools = (speed - 1.0).abs() > 0.001
        || ab_loop.is_some()
        || sleep_secs.is_some()
        || sleep_songs.is_some()
        || app.stop_after_current
        || eq_on;
    if right_rect.width() >= 235.0 {
        let tools_resp = widgets::ghost_button(
            &mut right_child,
            app.t("Tools", "音效与工具"),
            Some(Icon::Sliders),
            palette,
        );
        if non_default_tools {
            right_child.painter().circle_filled(
                egui::pos2(tools_resp.rect.right() - 7.0, tools_resp.rect.top() + 7.0),
                2.5,
                palette.accent,
            );
        }
        tools_anchor_rect = Some(tools_resp.rect);
        if tools_resp.clicked() {
            toggle_tools = true;
        }
    } else if icons::icon_button_toggle(
        &mut right_child,
        Icon::Sliders,
        32.0,
        if app.tools_pop || non_default_tools {
            palette.accent
        } else {
            palette.muted
        },
        palette.accent_soft,
        app.t("Sound & tools", "音效与工具"),
        app.tools_pop,
    )
    .clicked()
    {
        tools_anchor_rect = Some(Rect::from_center_size(
            egui::pos2(right_rect.right() - 40.0, right_rect.center().y),
            Vec2::splat(32.0),
        ));
        toggle_tools = true;
    }

    if narrow_vol {
        volume_popup_button(
            &mut right_child,
            app,
            palette,
            "player_bar_volume",
            palette.muted,
            palette.surface_hi,
        );
    } else {
        let vol = app.state.settings.volume;
        let icon = if vol <= 0.001 { Icon::VolumeMute } else { Icon::Volume };
        if icons::icon_button(
            &mut right_child,
            icon,
            26.0,
            palette.muted,
            palette.accent_soft,
            app.t("Mute / unmute", "静音 / 取消静音"),
        )
        .clicked()
        {
            app.set_volume(if vol <= 0.001 { 0.8 } else { 0.0 });
        }
        let slider_w = (right_rect.width() - 190.0).clamp(48.0, 104.0);
        let response = right_child.allocate_ui_with_layout(
            Vec2::new(slider_w, 20.0),
            Layout::left_to_right(Align::Center),
            |ui| widgets::volume_slider(ui, vol, palette),
        );
        if let Some(value) = response.inner {
            app.set_volume(value);
        }
    }

    if toggle_tools {
        app.tools_pop = !app.tools_pop;
        app.tools_pop_anchor_rect = tools_anchor_rect;
        if !app.tools_pop {
            app.tools_pop_rect = None;
        }
    }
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
                            app.switch_queue(queue_id, false);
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
    if crate::widgets::ghost_button(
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
