//! PC R1 Settings page — 7 top category chips + live cross-category search +
//! full-width mapped group cards (`DESIGN-SYSTEM.md` §4.4 item 6, §6.2 map).
//!
//! Every item carries its localization keys and one shared render function
//! pointer (`fn(&mut LiltApp, &mut Ui, &Palette, &str, &str)`). Normal category
//! view and cross-category search view call the exact same render function, so
//! a searched item is always directly operable inline and never a duplicate
//! implementation. Items are wrapped in stable `ui.push_id(item.id, …)` ids.

use crate::app::{ConfirmAction, LiltApp, Modal};
use crate::audio::AudioEngine;
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{display_font, with_alpha, Palette};
use crate::ui::common;
use crate::ui::pages::{lyrics_color_preview, theme_pack_picker};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Margin, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

type ItemRenderFn = fn(&mut LiltApp, &mut Ui, &Palette, &str, &str);

struct R1SettingItem {
    id: &'static str,
    cat: SettingsTab,
    group_en: &'static str,
    group_zh: &'static str,
    title_en: &'static str,
    title_zh: &'static str,
    sub_en: &'static str,
    sub_zh: &'static str,
    kw: &'static str,
    render: ItemRenderFn,
}

/// Case-insensitive multi-token match across title and keyword/subtitle blob.
/// Every whitespace-separated query token must appear in `title` or `keywords`.
pub fn settings_item_matches(query: &str, title: &str, keywords: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let t = title.to_lowercase();
    let k = keywords.to_lowercase();
    q.split_whitespace()
        .all(|token| t.contains(token) || k.contains(token))
}

pub(crate) fn settings_tab_label(app: &LiltApp, tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => app.t("Appearance", "外观"),
        SettingsTab::PlaybackAudio => app.t("Playback & audio", "播放与音频"),
        SettingsTab::LibraryScan => app.t("Library & scan", "曲库与扫描"),
        SettingsTab::Lyrics => app.t("Lyrics", "歌词"),
        SettingsTab::System => app.t("System & integration", "系统与集成"),
        SettingsTab::Data => app.t("Data & backup", "数据与备份"),
        SettingsTab::About => app.t("About", "关于"),
    }
}

fn settings_tab_sub(app: &LiltApp, tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => {
            app.t("Themes, 6 accents, mode & language", "主题、6 强调色、明暗与语言")
        }
        SettingsTab::PlaybackAudio => app.t(
            "EQ, fades, queue behaviour",
            "均衡器、淡入淡出、队列行为",
        ),
        SettingsTab::LibraryScan => {
            app.t("Folders, scan & cleanup", "目录规则、重扫与重复/失效")
        }
        SettingsTab::Lyrics => {
            app.t("Display, translation & sources", "显示、翻译与在线来源")
        }
        SettingsTab::System => app.t(
            "Desktop, trays & global hotkeys",
            "托盘、桌面歌词、迷你窗与热键",
        ),
        SettingsTab::Data => {
            app.t("Backup, removed & developer", "备份恢复、已移除与开发者")
        }
        SettingsTab::About => {
            app.t("Version, updates & shortcuts", "版本、更新与快捷键")
        }
    }
}

fn settings_tab_icon(tab: SettingsTab) -> Icon {
    match tab {
        SettingsTab::Appearance => Icon::Theme,
        SettingsTab::PlaybackAudio => Icon::Sliders,
        SettingsTab::LibraryScan => Icon::Folder,
        SettingsTab::Lyrics => Icon::Music,
        SettingsTab::System => Icon::DesktopLyrics,
        SettingsTab::Data => Icon::Download,
        SettingsTab::About => Icon::Sparkle,
    }
}

fn child_top(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child);
}

/// Standard left label/sub + right control row; stacks vertically when narrow.
fn r1_row_shell(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    sub: &str,
    add_ctrl: impl FnOnce(&mut Ui),
) {
    let avail_w = ui.available_width();
    if avail_w < 700.0 {
        egui::Frame::NONE
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).size(13.0).color(pal.text));
                    if !sub.is_empty() {
                        ui.label(RichText::new(sub).size(11.0).color(pal.muted));
                    }
                    ui.add_space(6.0);
                    add_ctrl(ui);
                });
            });
        return;
    }
    let ctrl_max_w = (avail_w * 0.56).min(500.0).max(200.0);
    let text_w = (avail_w - ctrl_max_w - 28.0).max(120.0);
    let sub_galley = if sub.is_empty() {
        None
    } else {
        Some(ui.painter().layout(
            sub.to_owned(),
            FontId::proportional(11.0),
            pal.muted,
            text_w - 4.0,
        ))
    };
    let text_h = 20.0 + sub_galley.as_ref().map_or(0.0, |g| g.size().y + 2.0);
    let row_h = (text_h + 18.0).max(48.0);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(avail_w, row_h), Sense::hover());
    let text_rect = Rect::from_min_max(outer.left_top(), pos2_at(outer.left() + text_w, outer.bottom()));
    child_top(ui, text_rect, |ui| {
        ui.add_space(7.0);
        ui.label(RichText::new(title).size(13.0).color(pal.text));
        if !sub.is_empty() {
            ui.label(RichText::new(sub).size(11.0).color(pal.muted));
        }
    });
    let ctrl_rect = Rect::from_min_max(
        pos2_at(outer.right() - ctrl_max_w, outer.top()),
        outer.right_bottom(),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(ctrl_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    child.set_clip_rect(ctrl_rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.x = 6.0;
    add_ctrl(&mut child);
}

fn pos2_at(x: f32, y: f32) -> eframe::egui::Pos2 {
    eframe::egui::pos2(x, y)
}

/// Placer-independent R1 slider with visible rail, accent fill, thumb and value
/// pill. Safe inside `right_to_left` control slots (pure screen-rect math).
#[allow(clippy::too_many_arguments)]
fn r1_slider(
    ui: &mut Ui,
    pal: &Palette,
    width: f32,
    val: f64,
    min: f64,
    max: f64,
    step: f64,
    suffix: &str,
    decimals: usize,
) -> Option<f64> {
    let w = width.min(ui.available_width()).max(120.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click_and_drag());
    let pill_w = if w < 190.0 { 52.0 } else { 62.0 };
    let cy = rect.center().y;
    let rail_left = rect.left() + pill_w + 10.0;
    let rail_w = (rect.right() - rail_left).max(24.0);
    let frac = ((val - min) / (max - min).max(1e-9)).clamp(0.0, 1.0);
    // Inset thumb travel by thumb radius so 0% / 100% thumbs stay inside rail ends.
    let travel_x0 = rail_left + 7.5;
    let travel_w = (rail_w - 15.0).max(8.0);
    let thumb_x = travel_x0 + travel_w as f32 * frac as f32;

    let label_str = format!("{:.*}{}", decimals, val, suffix);
    ui.painter().rect_filled(
        Rect::from_min_max(pos2_at(rail_left, cy - 2.0), pos2_at(rail_left + rail_w, cy + 2.0)),
        2.0,
        with_alpha(pal.text, 38),
    );
    ui.painter().rect_filled(
        Rect::from_min_max(pos2_at(rail_left, cy - 2.0), pos2_at(thumb_x, cy + 2.0)),
        2.0,
        pal.accent,
    );
    ui.painter().circle_filled(pos2_at(thumb_x, cy), 7.5, pal.accent);
    ui.painter().circle_filled(pos2_at(thumb_x, cy), 2.8, pal.surface);

    let pill_rect = Rect::from_min_size(pos2_at(rect.left(), cy - 12.0), Vec2::new(pill_w, 24.0));
    ui.painter().rect_filled(pill_rect, 8.0, pal.surface_hi);
    ui.painter().text(
        pill_rect.center(),
        Align2::CENTER_CENTER,
        label_str,
        FontId::proportional(10.5),
        pal.text,
    );

    let mut out = None;
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let f = ((pos.x - travel_x0) / travel_w).clamp(0.0, 1.0) as f64;
            let raw = min + f * (max - min);
            let snapped = if step > 0.0 { (raw / step).round() * step } else { raw };
            let nv = snapped.clamp(min, max);
            if (nv - val).abs() > 1e-6 {
                out = Some(nv);
            }
        }
    }
    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out
}

fn r1_block_shell(ui: &mut Ui, pal: &Palette, title: &str, sub: &str, add_body: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(13.0).color(pal.text).strong());
            if !sub.is_empty() {
                ui.label(RichText::new(sub).size(11.0).color(pal.muted));
            }
            ui.add_space(6.0);
            add_body(ui);
        });
}

fn bool_setting_item(
    app: &mut LiltApp,
    ui: &mut Ui,
    pal: &Palette,
    t: &str,
    s: &str,
    val: bool,
    apply: fn(&mut LiltApp, bool),
) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let mut v = val;
        if widgets::toggle_switch(ui, &mut v, pal).clicked() {
            apply(app, v);
        }
    });
}

// Plain `fn` items (non-capturing) for every setting group.

// ---- Appearance ----
fn r_theme_pack(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        if let Some(pack) = theme_pack_picker(ui, pal, app) {
            app.state.settings.theme_pack = pack;
            app.mark_dirty();
        }
    });
}

fn r_theme_mode(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let is_classic = app.state.settings.theme_pack == ThemePack::Classic;
    r1_row_shell(ui, pal, t, s, |ui| {
        ui.add_enabled_ui(is_classic, |ui| {
            let modes = [
                (ThemeMode::Light, app.t("Light", "浅色")),
                (ThemeMode::Dark, app.t("Dark", "深色")),
                (ThemeMode::Black, app.t("Black", "纯黑")),
                (ThemeMode::DayNight, app.t("Day/Night", "昼夜")),
                (ThemeMode::System, app.t("System", "跟随系统")),
            ];
            let labels: Vec<(&str, bool)> = modes
                .iter()
                .map(|(m, l)| (*l, app.state.settings.theme == *m))
                .collect();
            if let Some(index) = common::segmented(ui, pal, &labels) {
                app.state.settings.theme = modes[index].0;
                app.mark_dirty();
            }
        });
    });
}

fn r_accent(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for accent in Accent::ALL {
            let color = crate::theme::accent_color(accent, pal.dark);
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
            let selected = app.state.settings.accent == accent;
            ui.painter().circle_filled(rect.center(), 13.0, color);
            if selected {
                ui.painter().circle_stroke(
                    rect.center(),
                    14.0,
                    Stroke::new(2.0, pal.text),
                );
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(14.0)),
                    Icon::Check,
                    crate::theme::on_accent_ink(color),
                    2.0,
                );
            } else if response.hovered() {
                ui.painter()
                    .circle_stroke(rect.center(), 14.0, Stroke::new(1.5, pal.muted));
            }
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.state.settings.accent = accent;
                app.mark_dirty();
            }
        }
    });
}

fn r_wallpaper(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let has = app.state.settings.custom_theme_image.is_some();
    r1_row_shell(ui, pal, t, s, |ui| {
        if has && widgets::ghost_button(ui, app.t("Clear", "清除"), None, pal).clicked() {
            app.clear_custom_wallpaper(ui.ctx());
        }
        if widgets::ghost_button(ui, app.t("Choose wallpaper", "选择壁纸"), Some(Icon::Folder), pal)
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp"])
                .pick_file()
            {
                app.apply_custom_wallpaper(ui.ctx(), path);
            }
        }
    });
}

fn r_language(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let labels = [
            ("English", app.state.settings.language == Language::En),
            ("中文", app.state.settings.language == Language::Zh),
        ];
        if let Some(index) = common::segmented(ui, pal, &labels) {
            app.state.settings.language = if index == 0 {
                Language::En
            } else {
                Language::Zh
            };
            app.mark_dirty();
        }
    });
}

// ---- Playback & Audio ----
fn r_eq_entry(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        if widgets::ghost_button(ui, app.t("Open equalizer", "打开均衡器"), Some(Icon::Sliders), pal)
            .clicked()
        {
            app.navigate(Page::Equalizer);
        }
        let mut eq_on = app.state.settings.eq_enabled;
        if widgets::toggle_switch(ui, &mut eq_on, pal).clicked() {
            app.set_eq_enabled(eq_on);
        }
    });
}

fn r_output_device(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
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
    r1_row_shell(ui, pal, t, s, |ui| {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("sound_output_device_top")
                .selected_text(current_label.clone())
                .width(210.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen_device, String::new(), default_label.clone());
                    for device in &devices {
                        ui.selectable_value(&mut chosen_device, device.clone(), device.as_str());
                    }
                });
            if widgets::ghost_button(ui, app.t("Test", "试听"), Some(Icon::Volume), pal).clicked() {
                test_output = true;
            }
        });
    });
    if chosen_device != app.state.settings.output_device {
        app.set_output_device(chosen_device);
    }
    if test_output {
        app.test_audio_output();
    }
}

// ---- Macro-generated simple boolean items (plain fn items per field) ----
macro_rules! simple_bool_item {
    ($name:ident, $field:ident, $on_call:expr) => {
        fn $name(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
            let v = app.state.settings.$field;
            bool_setting_item(app, ui, pal, t, s, v, |app, nv| {
                app.state.settings.$field = nv;
                app.mark_dirty();
                if $on_call {
                    app.start_scan();
                }
            });
        }
    };
}

simple_bool_item!(r_gapless, gapless, false);
simple_bool_item!(r_normalize, normalize, false);
simple_bool_item!(r_eq_per_device, eq_per_device, false);
simple_bool_item!(r_audio_visualizer, audio_visualizer, false);
simple_bool_item!(r_scan_hidden, scan_hidden, true);
simple_bool_item!(r_scan_on_start, scan_on_start, false);
simple_bool_item!(r_only_included, only_included, true);
simple_bool_item!(r_scan_small_files, scan_small_files, true);
simple_bool_item!(r_lyrics_simplified, lyrics_simplified, false);
simple_bool_item!(r_lyrics_translation, lyrics_translation, false);
simple_bool_item!(r_online_lyrics, online_lyrics, false);
simple_bool_item!(r_close_to_tray, close_to_tray, false);
simple_bool_item!(r_minimize_to_tray, minimize_to_tray, false);
simple_bool_item!(r_desktop_lyrics, desktop_lyrics, false);
simple_bool_item!(r_desktop_lyrics_locked, desktop_lyrics_locked, false);
simple_bool_item!(r_resume_other_queues, resume_other_queues, false);
simple_bool_item!(r_jump_queues, jump_queues, false);

fn r_mini_player(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let v = app.state.settings.mini_player;
    r1_row_shell(ui, pal, t, s, |ui| {
        if widgets::ghost_button(ui, app.t("Show now", "立即预览"), Some(Icon::MiniPlayer), pal)
            .clicked()
        {
            app.state.settings.mini_player = true;
            app.mark_dirty();
        }
        let mut nv = v;
        if widgets::toggle_switch(ui, &mut nv, pal).clicked() {
            app.state.settings.mini_player = nv;
            app.mark_dirty();
        }
    });
}

fn r_previous_always(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let prev = app.state.settings.previous_always;
        let labels = [
            (app.t("Restart after 10s", "10 秒后重播"), !prev),
            (app.t("Always previous", "总是上一首"), prev),
        ];
        if let Some(index) = common::segmented(ui, pal, &labels) {
            app.state.settings.previous_always = index == 1;
            app.mark_dirty();
        }
    });
}

fn r_fade_in(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let v = app.state.settings.fade_in_ms;
        if let Some(nv) = r1_slider(ui, pal, 250.0, v as f64, 0.0, FADE_MAX_MS as f64, FADE_STEP_MS as f64, " ms", 0) {
            app.state.settings.fade_in_ms = nv.round() as u32;
            app.mark_dirty();
        }
    });
}

fn r_fade_out(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let v = app.state.settings.fade_out_ms;
        if let Some(nv) = r1_slider(ui, pal, 250.0, v as f64, 0.0, FADE_MAX_MS as f64, FADE_STEP_MS as f64, " ms", 0) {
            app.state.settings.fade_out_ms = nv.round() as u32;
            app.mark_dirty();
        }
    });
}

fn r_min_play_percent(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        for value in [10_u32, 30, 50, 90] {
            if widgets::chip(ui, &format!("{value}%"), app.state.settings.min_play_percent == value, pal)
                .clicked()
            {
                app.state.settings.min_play_percent = value;
                app.mark_dirty();
            }
        }
    });
}

fn r_queue_conflict(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let q = app.state.settings.queue_conflict;
        let labels = [
            (app.t("Replace", "替换"), q == ConflictPolicy::Replace),
            (app.t("Merge", "合并"), q == ConflictPolicy::Merge),
        ];
        if let Some(index) = common::segmented(ui, pal, &labels) {
            app.state.settings.queue_conflict = if index == 0 {
                ConflictPolicy::Replace
            } else {
                ConflictPolicy::Merge
            };
            app.mark_dirty();
        }
    });
}

// ---- Library & scan ----
fn r_roots(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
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
                    Rect::from_center_size(ui.cursor().min + Vec2::new(8.0, 9.0), Vec2::splat(15.0)),
                    Icon::Folder,
                    pal.muted,
                    1.4,
                );
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).size(11.5).color(pal.text));
                    ui.label(RichText::new(root).size(9.5).color(pal.faint));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(
                        ui,
                        Icon::Trash,
                        24.0,
                        pal.danger,
                        pal.surface_hi,
                        app.t("Remove folder", "移除文件夹"),
                    )
                    .clicked()
                    {
                        app.modal = Some(Modal::Confirm {
                            title: app.t("Remove this folder?", "移除此文件夹？").to_owned(),
                            body: app
                                .t(
                                    "The files stay on disk. They leave the library view.",
                                    "文件仍在磁盘上，只会从曲库视图中移除。",
                                )
                                .to_owned(),
                            action: ConfirmAction::RemoveLibraryRoot(root.clone()),
                        });
                    }
                });
            });
        }
        ui.horizontal_wrapped(|ui| {
            if widgets::ghost_button(ui, app.t("Add folder", "添加文件夹"), Some(Icon::Plus), pal).clicked()
            {
                app.add_library_folder();
            }
            if widgets::ghost_button(ui, app.t("Rescan now", "立即重扫"), Some(Icon::Refresh), pal).clicked()
            {
                app.start_scan();
            }
        });
    });
}

fn r_folder_hierarchical(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let h = app.state.settings.folder_hierarchical;
        let labels = [(app.t("Hierarchical", "层级"), h), (app.t("Linear", "平铺"), !h)];
        if let Some(index) = common::segmented(ui, pal, &labels) {
            app.state.settings.folder_hierarchical = index == 0;
            app.mark_dirty();
        }
    });
}

fn r_excluded_rules(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        let excluded = app.state.excluded.clone();
        let mut remove: Option<String> = None;
        for path in excluded {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(RichText::new(&path).size(10.5).color(pal.muted)).truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, Icon::Close, 20.0, pal.danger, pal.surface_hi, app.t("Remove", "移除"))
                        .clicked()
                    {
                        remove = Some(path.clone());
                    }
                });
            });
        }
        if let Some(path) = remove {
            app.state.excluded.retain(|p| p != &path);
            app.start_scan();
        }
        if widgets::ghost_button(ui, app.t("Exclude a folder", "排除文件夹"), Some(Icon::Close), pal).clicked() {
            app.add_excluded_folder();
        }
    });
}

fn r_included_rules(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        let included = app.state.included.clone();
        let mut remove: Option<String> = None;
        for path in included {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(RichText::new(&path).size(10.5).color(pal.muted)).truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, Icon::Close, 20.0, pal.danger, pal.surface_hi, app.t("Remove", "移除"))
                        .clicked()
                    {
                        remove = Some(path.clone());
                    }
                });
            });
        }
        if let Some(path) = remove {
            app.state.included.retain(|p| p != &path);
            app.start_scan();
        }
        if widgets::ghost_button(ui, app.t("Include a folder", "包含文件夹"), Some(Icon::Plus), pal).clicked() {
            app.add_included_folder();
        }
    });
}

fn r_min_duration(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let before = app.state.settings.min_duration_seconds;
        let response = ui.add(
            egui::DragValue::new(&mut app.state.settings.min_duration_seconds)
                .range(0..=120)
                .suffix(" s"),
        );
        if response.changed() && before != app.state.settings.min_duration_seconds {
            app.mark_dirty();
            app.start_scan();
        }
    });
}

fn r_missing_duplicates(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let missing = app.missing_file_count();
    r1_block_shell(ui, pal, t, s, |ui| {
        ui.horizontal_wrapped(|ui| {
            if widgets::ghost_button(
                ui,
                app.t("Review missing files", "查看失效文件"),
                Some(Icon::Locate),
                pal,
            )
            .clicked()
            {
                app.open_missing_files();
            }
            ui.label(
                RichText::new(format!("{} {}", missing, app.t("missing", "个失效")))
                    .size(10.5)
                    .color(if missing > 0 { pal.danger } else { pal.muted }),
            );
            if widgets::ghost_button(
                ui,
                app.t("Find duplicate songs", "查找重复歌曲"),
                Some(Icon::Search),
                pal,
            )
            .clicked()
            {
                app.open_duplicates();
            }
        });
    });
}

// ---- Lyrics ----
fn r_lyrics_font_size(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let fs = app.state.settings.lyrics_font_size;
        if let Some(nv) = r1_slider(ui, pal, 250.0, fs as f64, 10.0, 24.0, 0.5, " px", 1) {
            app.state.settings.lyrics_font_size = nv as f32;
            app.mark_dirty();
        }
    });
}

fn r_lyrics_opacity(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let op = app.state.settings.lyrics_opacity;
        if let Some(nv) = r1_slider(ui, pal, 250.0, op as f64, 30.0, 100.0, 1.0, " %", 0) {
            app.state.settings.lyrics_opacity = nv.round() as u8;
            app.mark_dirty();
        }
    });
}

fn r_lyrics_preview(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        if widgets::ghost_button(ui, app.t("Restore defaults", "恢复默认"), Some(Icon::Refresh), pal)
            .clicked()
        {
            app.reset_lyrics_appearance();
        }
        ui.add_space(6.0);
        let font_size = app.state.settings.lyrics_font_size;
        let alpha = ((app.state.settings.lyrics_opacity as f32 / 100.0) * 255.0).round() as u8;
        ui.label(
            RichText::new(app.t("Glass horizon, open wide", "玻璃地平线，向远处展开"))
                .size(font_size + 1.5)
                .color(with_alpha(pal.accent, alpha)),
        );
        ui.label(
            RichText::new(app.t("A steady pulse beneath the floor", "地板下稳定的脉搏"))
                .size(font_size)
                .color(with_alpha(pal.text, alpha)),
        );
    });
}

fn r_lyrics_provider(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        let current = app.state.settings.lyrics_provider.clone();
        let options = [
            ("auto", app.t("Automatic (Netease → QQ → LRCLIB)", "自动（网易云 → QQ → LRCLIB）")),
            ("netease", app.t("Netease Cloud Music", "网易云音乐")),
            ("qq", app.t("QQ Music", "QQ音乐")),
            ("lrclib", "LRCLIB"),
        ];
        let mut chosen: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (value, label) in options {
                if widgets::chip(ui, label, current == value, pal).clicked() {
                    chosen = Some(value.to_owned());
                }
            }
        });
        if let Some(value) = chosen {
            if value != current {
                app.state.settings.lyrics_provider = value;
                app.lyrics_fetch_cache.clear();
                app.lyrics_search_hits.clear();
                app.lyrics_status.clear();
                app.mark_dirty();
            }
        }
    });
}

fn r_lyrics_cache(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let count = app.lyrics_fetch_cache.len();
    r1_row_shell(ui, pal, t, s, |ui| {
        ui.label(
            RichText::new(if app.lang() == Language::Zh {
                format!("{count} 条获取缓存")
            } else {
                format!("{count} cached lookup(s)")
            })
            .size(11.0)
            .color(pal.muted),
        );
        if widgets::ghost_button(ui, app.t("Clear cache", "清理缓存"), Some(Icon::Trash), pal).clicked() {
            app.clear_lyrics_fetch_cache();
        }
    });
}

// ---- System & integration ----
fn r_global_hotkeys(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        let mut gh = app.state.settings.global_hotkeys;
        ui.horizontal(|ui| {
            if widgets::ghost_button(ui, app.t("Keyboard shortcuts", "键盘快捷键"), None, pal).clicked() {
                app.modal = Some(Modal::Shortcuts);
            }
            let mut v = gh;
            if widgets::toggle_switch(ui, &mut v, pal).clicked() {
                gh = v;
                app.state.settings.global_hotkeys = gh;
                app.mark_dirty();
            }
        });
        if cfg!(target_os = "windows") {
            for (keys, label) in [
                ("Ctrl + Alt + Space", app.t("Play / pause", "播放 / 暂停")),
                ("Ctrl + Alt + ←", app.t("Previous track", "上一首")),
                ("Ctrl + Alt + →", app.t("Next track", "下一首")),
                ("Ctrl + Alt + ↑ / ↓", app.t("Volume ±5%", "音量 ±5%")),
                ("Ctrl + Alt + L", app.t("Desktop lyrics", "桌面歌词")),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(keys).font(FontId::monospace(10.5)).color(pal.accent));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(label).size(11.0).color(pal.text));
                    });
                });
            }
        }
        for (prefix, err) in [
            (app.t("Desktop integration unavailable:", "桌面集成不可用："), app.desktop_error.clone()),
            (app.t("Some shortcuts could not be registered:", "部分快捷键注册失败："), app.hotkey_error.clone()),
            (app.t("Windows media controls unavailable:", "Windows 媒体控制不可用："), app.media_error.clone()),
        ] {
            if let Some(error) = err {
                ui.label(RichText::new(format!("{prefix} {error}")).size(10.5).color(pal.warn));
            }
        }
    });
}

fn r_desktop_font_size(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let mut desktop_font = app.state.settings.desktop_lyrics_font_size;
        let mut changed = false;
        let _ = ui.allocate_ui_with_layout(
            Vec2::new(300.0, 32.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui.small_button("A−").on_hover_text(app.t("Smaller", "缩小")).clicked() {
                    desktop_font = (desktop_font - 2.0).max(18.0);
                    changed = true;
                }
                if let Some(nv) = r1_slider(ui, pal, 190.0, desktop_font as f64, 18.0, 56.0, 1.0, " px", 0) {
                    desktop_font = nv as f32;
                    changed = true;
                }
                if ui.small_button("A+").on_hover_text(app.t("Larger", "放大")).clicked() {
                    desktop_font = (desktop_font + 2.0).min(56.0);
                    changed = true;
                }
            },
        );
        if changed {
            app.state.settings.desktop_lyrics_font_size = desktop_font;
            app.mark_dirty();
        }
    });
}

fn r_desktop_lyrics_colors(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        let [dr, dg, db] = DEFAULT_DESKTOP_LYRIC_PLAYED_COLOR;
        let [ur, ug, ub] = DEFAULT_DESKTOP_LYRIC_UNPLAYED_COLOR;
        let default_played = Color32::from_rgb(dr, dg, db);
        let default_unplayed = Color32::from_rgb(ur, ug, ub);
        let mut played = app
            .state
            .settings
            .desktop_lyrics_played_color
            .map(|[r, g, b]| Color32::from_rgb(r, g, b))
            .unwrap_or(default_played);
        let mut unplayed = app
            .state
            .settings
            .desktop_lyrics_unplayed_color
            .map(|[r, g, b]| Color32::from_rgb(r, g, b))
            .unwrap_or(default_unplayed);
        common::setting_row(ui, pal, app.t("Played lyric color", "已播放歌词颜色"), |ui| {
            if ui.color_edit_button_srgba(&mut played).changed() {
                app.state.settings.desktop_lyrics_played_color =
                    Some([played.r(), played.g(), played.b()]);
                app.mark_dirty();
            }
            if app.state.settings.desktop_lyrics_played_color.is_some()
                && ui.small_button("↺").on_hover_text(app.t("Restore default", "恢复默认颜色")).clicked()
            {
                app.state.settings.desktop_lyrics_played_color = None;
                app.mark_dirty();
            }
        });
        common::setting_row(ui, pal, app.t("Remaining lyric color", "未播放歌词颜色"), |ui| {
            if ui.color_edit_button_srgba(&mut unplayed).changed() {
                app.state.settings.desktop_lyrics_unplayed_color =
                    Some([unplayed.r(), unplayed.g(), unplayed.b()]);
                app.mark_dirty();
            }
            if app.state.settings.desktop_lyrics_unplayed_color.is_some()
                && ui.small_button("↺").on_hover_text(app.t("Restore default", "恢复默认颜色")).clicked()
            {
                app.state.settings.desktop_lyrics_unplayed_color = None;
                app.mark_dirty();
            }
        });
        played = app
            .state
            .settings
            .desktop_lyrics_played_color
            .map(|[r, g, b]| Color32::from_rgb(r, g, b))
            .unwrap_or(default_played);
        unplayed = app
            .state
            .settings
            .desktop_lyrics_unplayed_color
            .map(|[r, g, b]| Color32::from_rgb(r, g, b))
            .unwrap_or(default_unplayed);
        let preview = app.t("Played part / remaining part", "已播放部分 / 未播放部分").to_owned();
        lyrics_color_preview(ui, &preview, played, unplayed, 18.0);
    });
}

// ---- Data & backup ----
fn r_removed_songs(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    let count = app.state.removed_songs.len();
    r1_row_shell(ui, pal, t, s, |ui| {
        ui.label(
            RichText::new(format!("{count} {}", app.t("removed", "首已移除")))
                .size(11.0)
                .color(pal.muted),
        );
        if widgets::ghost_button(ui, app.t("Restore", "恢复"), Some(Icon::Refresh), pal).clicked() {
            app.restore_removed_songs();
        }
    });
}

fn r_export_backup(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        if widgets::primary_button(ui, app.t("Export backup", "导出备份"), Some(Icon::Download), pal)
            .clicked()
        {
            app.export_backup();
        }
    });
}

fn r_restore_backup(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        if widgets::ghost_button(ui, app.t("Restore backup", "恢复备份"), Some(Icon::Upload), pal)
            .clicked()
        {
            app.choose_backup_to_restore();
        }
    });
}

fn r_developer_mode(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        let mut dm = app.state.settings.developer_mode;
        if widgets::toggle_switch(ui, &mut dm, pal).clicked() {
            app.state.settings.developer_mode = dm;
            crate::console::set_enabled(dm);
            crate::console::log(if dm {
                "Developer console enabled"
            } else {
                "Developer console disabled"
            });
            app.mark_dirty();
        }
    });
}

// ---- About ----
fn r_about_card(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_block_shell(ui, pal, t, s, |ui| {
        ui.label(
            RichText::new(format!("Lilt {}", APP_VERSION))
                .font(display_font(17.0))
                .color(pal.text),
        );
        ui.label(
            RichText::new(app.t(
                "A local music player. Audio stays on this device; online lyrics are optional and can be turned off.",
                "本地音乐播放器。音频只保存在本机；在线歌词可选，可随时关闭。",
            ))
            .size(11.5)
            .color(pal.muted),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if widgets::primary_button(ui, app.t("Check for updates", "检查更新"), Some(Icon::Refresh), pal)
                .clicked()
            {
                if !app.update_status.active() {
                    app.start_update_check();
                }
                app.modal = Some(Modal::About);
            }
            if widgets::ghost_button(ui, app.t("About this build", "关于此版本"), Some(Icon::Sparkle), pal)
                .clicked()
            {
                app.modal = Some(Modal::About);
            }
        });
    });
}

fn r_shortcuts_entry(app: &mut LiltApp, ui: &mut Ui, pal: &Palette, t: &str, s: &str) {
    r1_row_shell(ui, pal, t, s, |ui| {
        if widgets::ghost_button(ui, app.t("Keyboard shortcuts", "键盘快捷键"), Some(Icon::Gauge), pal)
            .clicked()
        {
            app.modal = Some(Modal::Shortcuts);
        }
    });
}

fn catalog(has_removed_songs: bool) -> Vec<R1SettingItem> {
    let mut v = Vec::with_capacity(56);
    let mut add = |id: &'static str,
                  cat: SettingsTab,
                  group: (&'static str, &'static str),
                  title: (&'static str, &'static str),
                  sub: (&'static str, &'static str),
                  kw: &'static str,
                  f: ItemRenderFn| {
        v.push(R1SettingItem {
            id,
            cat,
            group_en: group.0,
            group_zh: group.1,
            title_en: title.0,
            title_zh: title.1,
            sub_en: sub.0,
            sub_zh: sub.1,
            kw,
            render: f,
        });
    };

    let app_g = ("Appearance", "外观");
    add("theme_pack", SettingsTab::Appearance, app_g, ("Theme pack", "主题皮肤"), ("Six skins with local colour swatches", "6 套皮肤全部保留"), "theme skin pack genshin zzz neon soft custom classic 皮肤 主题 提瓦特 霓虹 壁纸", r_theme_pack);
    add("theme_mode", SettingsTab::Appearance, app_g, ("Theme mode", "主题模式"), ("Classic supports Light/Dark/Black/Day-Night/System", "Classic 支持浅色/深色/纯黑/昼夜/跟随系统"), "theme dark light black day night system 明暗 深色 浅色 纯黑 昼夜 跟随系统", r_theme_mode);
    add("accent", SettingsTab::Appearance, app_g, ("Accent", "强调色"), ("6 unified accents on both ends (Gold + Violet)", "两端统一 6 色（保留琥珀金与暮紫）"), "accent color ember sage cobalt rose gold violet 强调色 琥珀金 暮紫 鼠尾草 玫瑰 钴蓝", r_accent);
    add("wallpaper", SettingsTab::Appearance, app_g, ("Custom wallpaper", "自定义壁纸"), ("Pick a local image to tint the shell", "选择本地壁纸图片自动取色"), "wallpaper image custom background 壁纸 取色 自定义", r_wallpaper);
    add("language", SettingsTab::Appearance, app_g, ("Language", "语言"), ("Interface language", "界面显示语言"), "language english chinese zh en 中文 英文 语言", r_language);

    add("eq_enabled", SettingsTab::PlaybackAudio, ("Equalizer", "均衡器"), ("Equalizer & open EQ page", "均衡器开关与设置"), ("Toggle the 10-band equalizer or open the EQ page", "开关十段均衡器或进入均衡器页面"), "eq equalizer 均衡器 开关 页面", r_eq_entry);
    add("output_device", SettingsTab::PlaybackAudio, ("Sound output", "声音输出"), ("Output device & test", "输出设备与试听"), ("Choose speaker or DAC and test audio", "选择扬声器或 USB DAC 并点击试听"), "output device speaker dac audio test volume sound 输出设备 扬声器 试听 声音 耳机", r_output_device);
    add("gapless", SettingsTab::PlaybackAudio, ("Playback", "播放"), ("Gapless playback", "无缝播放"), ("Play consecutive tracks without gaps", "连续播放歌曲时消除间隙"), "gapless 无缝 播放 间隙", r_gapless);
    add("previous_always", SettingsTab::PlaybackAudio, ("Playback", "播放"), ("Previous button behaviour", "上一首按钮行为"), ("Restart after 10s or always previous", "10 秒后重播或总是上一首"), "previous 上一首 重播 restart", r_previous_always);
    add("fade_in_ms", SettingsTab::PlaybackAudio, ("Playback", "播放"), ("Fade in on play", "播放时淡入"), ("Fade-in duration in ms (step 250)", "播放开始音量渐强毫秒数（步进 250）"), "fade in 淡入 ms", r_fade_in);
    add("fade_out_ms", SettingsTab::PlaybackAudio, ("Playback", "播放"), ("Fade out on pause", "暂停时淡出"), ("Fade-out duration in ms (step 250)", "暂停时音量渐弱毫秒数（步进 250）"), "fade out 淡出 ms", r_fade_out);
    add("min_play_percent", SettingsTab::PlaybackAudio, ("Playback", "播放"), ("Play count threshold", "计入播放的阈值"), ("Minimum percent of track counted as a play", "播放达到该比例才计入播放次数"), "min play percent count 10 30 50 90 播放次数 阈值", r_min_play_percent);
    add("queue_conflict", SettingsTab::PlaybackAudio, ("Queues", "队列行为"), ("Queue name conflict", "队列同名时"), ("Replace or merge same-name queues", "同名队列替换或合并"), "queue conflict replace merge 队列 同名 替换 合并", r_queue_conflict);
    add("resume_other_queues", SettingsTab::PlaybackAudio, ("Queues", "队列行为"), ("Remember queue positions", "记住队列位置"), ("Resume named queues from their saved position", "切换命名队列时恢复上次播放位置"), "resume remember position queue 记住 队列位置 续播", r_resume_other_queues);
    add("jump_queues", SettingsTab::PlaybackAudio, ("Queues", "队列行为"), ("Jump to the next queue", "跳转到下一个队列"), ("Move to next named queue when one ends", "队列播放结束后跳转到下一个命名队列"), "jump queues next 队列 跳转", r_jump_queues);
    add("normalize", SettingsTab::PlaybackAudio, ("Audio", "音频"), ("ReplayGain volume", "ReplayGain 音量"), ("Normalize loudness using ReplayGain tags", "根据 ReplayGain 标签均衡音量"), "replaygain normalize 音量 均衡", r_normalize);
    add("eq_per_device", SettingsTab::PlaybackAudio, ("Audio", "音频"), ("Equalizer per device", "按设备保存均衡器"), ("Keep separate EQ profiles per output device", "为不同输出设备分别保存均衡器配置"), "equalizer per device 按设备 均衡器", r_eq_per_device);
    add("audio_visualizer", SettingsTab::PlaybackAudio, ("Audio", "音频"), ("Audio visualizer", "音频可视化"), ("Spectrum lines animate while playing and stay still when paused", "光丝频谱播放时律动，暂停时静止"), "visualizer spectrum animation 频谱 可视化 光丝", r_audio_visualizer);

    let ls = ("Scan & folders", "扫描与文件夹");
    add("roots", SettingsTab::LibraryScan, ls, ("Library folders", "曲库根目录"), ("Library root folders, add and rescan", "曲库根目录列表、添加文件夹与立即重扫"), "library roots folders scan add rescan 曲库 目录 文件夹 扫描 重扫", r_roots);
    add("folder_hierarchical", SettingsTab::LibraryScan, ls, ("Folder structure", "文件夹结构"), ("Hierarchical tree or flat list", "按层级树形浏览或平铺显示"), "folder structure hierarchical flat 文件夹 层级 平铺", r_folder_hierarchical);
    add("scan_hidden", SettingsTab::LibraryScan, ls, ("Scan hidden folders", "扫描隐藏文件夹"), ("Include hidden directories in scans", "扫描时包含隐藏目录"), "scan hidden 隐藏 文件夹 扫描", r_scan_hidden);
    add("scan_on_start", SettingsTab::LibraryScan, ls, ("Scan on start", "启动时扫描"), ("Refresh library automatically at launch", "启动应用时自动扫描曲库"), "scan start startup launch 启动 扫描", r_scan_on_start);
    add("only_included", SettingsTab::LibraryScan, ls, ("Scan only chosen folders", "仅扫描指定文件夹"), ("Restrict scans to included folders list", "只扫描下方包含列表中的文件夹"), "only included folders 仅扫描 指定 包含", r_only_included);
    add("scan_small_files", SettingsTab::LibraryScan, ls, ("Include short audio files", "也包含短音频文件"), ("Include short clips even when a minimum duration is set", "开启后不按最短时长过滤短音频"), "small files short duration 短音频 小文件 最短时长", r_scan_small_files);
    add("min_duration_seconds", SettingsTab::LibraryScan, ls, ("Minimum duration", "忽略短于"), ("Skip audio files shorter than N seconds", "忽略短于指定秒数的音频文件"), "duration seconds short min 时长 秒数 忽略", r_min_duration);
    add("excluded_rules", SettingsTab::LibraryScan, ("Folder rules", "文件夹规则"), ("Excluded folders", "排除文件夹"), ("Folders never scanned into library", "扫描时排除的文件夹列表"), "exclude excluded folder rules 排除 文件夹 规则", r_excluded_rules);
    add("included_rules", SettingsTab::LibraryScan, ("Folder rules", "文件夹规则"), ("Included folders", "包含文件夹"), ("Folders explicitly included in scans", "显式包含的文件夹列表"), "include included folder rules 包含 文件夹 规则", r_included_rules);
    add("missing_duplicates", SettingsTab::LibraryScan, ("Maintenance", "曲库维护"), ("Missing & duplicate songs", "失效与重复歌曲"), ("Review missing files and report duplicates (never deletes audio)", "查看可重定位的失效文件、查找重复歌曲（只报告不删除）"), "missing duplicates relink cleanup 失效 重复 查找 维护", r_missing_duplicates);

    let l_disp = ("Lyrics display", "歌词显示");
    add("lyrics_font_size", SettingsTab::Lyrics, l_disp, ("Lyric font size", "歌词字号"), ("Room lyric font size in px (10–24)", "聆听室歌词基础字号（像素，10–24）"), "font size lyrics px 字号 歌词 大小", r_lyrics_font_size);
    add("lyrics_opacity", SettingsTab::Lyrics, l_disp, ("Lyric opacity", "歌词透明度"), ("Overall lyric text opacity percent (30–100)", "歌词文字整体不透明度（30%–100%）"), "opacity alpha lyrics 透明度 不透明度", r_lyrics_opacity);
    add("lyrics_preview", SettingsTab::Lyrics, l_disp, ("Preview & defaults", "实时预览与默认"), ("Live preview and restore lyric appearance defaults", "字号与透明度实时预览、恢复默认歌词外观"), "preview default reset lyrics 预览 默认 恢复", r_lyrics_preview);

    let l_on = ("Online lyrics", "在线歌词");
    add("online_lyrics", SettingsTab::Lyrics, l_on, ("Fetch lyrics while playing", "播放时获取歌词"), ("Only title, artist, album and duration are sent; audio stays on this device.", "只发送歌名、艺术家、专辑和时长；音频文件和路径不会上传。"), "online lyrics fetch auto 在线歌词 自动 获取 播放时", r_online_lyrics);
    add("lyrics_provider", SettingsTab::Lyrics, l_on, ("Preferred source", "首选歌词源"), ("Auto chain, Netease, QQ Music or LRCLIB", "自动（网易云 → QQ → LRCLIB）、网易云音乐、QQ音乐、LRCLIB"), "provider source netease qq lrclib auto 歌词源 首选 网易云 qq lrclib", r_lyrics_provider);
    add("lyrics_simplified", SettingsTab::Lyrics, l_on, ("Convert to Simplified Chinese", "转换为简体中文"), ("Traditional characters from services or LRCLIB are converted before saving; timestamps untouched.", "把国内源或 LRCLIB 返回的繁体字转成简体后再保存，时间轴不变。"), "simplified traditional chinese convert 简体 繁体 转换", r_lyrics_simplified);
    add("lyrics_translation", SettingsTab::Lyrics, l_on, ("Show translation", "显示翻译"), ("Show service translation lines under original lines (split by newline).", "外语歌曲会在每行下方显示歌词源提供的中文翻译（按换行拆分译文行）。"), "translation show lyrics 翻译 显示 双语", r_lyrics_translation);
    add("lyrics_cache", SettingsTab::Lyrics, ("Lyrics cache", "歌词缓存"), ("Lyrics fetch cache", "歌词获取缓存"), ("Clear cached network lyric lookups and retry fresh", "清理在线歌词获取缓存，下次播放重新请求"), "cache clear lyrics fetch 缓存 清理 歌词", r_lyrics_cache);

    let sys_tray = ("Tray & hotkeys", "托盘与全局热键");
    add("close_to_tray", SettingsTab::System, sys_tray, ("Close to tray", "关闭到托盘"), ("Keep Lilt in notification area when closing window", "关闭主窗口时最小化到系统托盘继续播放"), "close tray notification 关闭 托盘", r_close_to_tray);
    add("minimize_to_tray", SettingsTab::System, sys_tray, ("Minimize to tray", "最小化到托盘"), ("Hide window from taskbar when minimized", "最小化窗口时隐藏任务栏图标并驻留托盘"), "minimize tray taskbar 最小化 托盘 任务栏", r_minimize_to_tray);
    add("global_hotkeys", SettingsTab::System, sys_tray, ("Global hotkeys", "全局热键"), ("Media keys working while Lilt is in background", "Lilt 在托盘后台时仍可用的全局快捷键"), "hotkey global shortcuts keyboard 热键 快捷键 全局", r_global_hotkeys);

    let sys_dl = ("Desktop lyrics & mini player", "桌面歌词与迷你播放器");
    add("desktop_lyrics", SettingsTab::System, sys_dl, ("Desktop lyrics", "桌面歌词"), ("Always-on-top desktop lyric overlay", "桌面置顶歌词悬浮窗开关"), "desktop lyrics overlay floating 桌面歌词 悬浮窗", r_desktop_lyrics);
    add("desktop_lyrics_locked", SettingsTab::System, sys_dl, ("Lock desktop lyrics", "锁定桌面歌词"), ("Click-through locked lyrics with hover unlock puck", "锁定后鼠标穿透歌词，悬停浮出解锁按钮"), "lock locked desktop lyrics click through 锁定 桌面歌词 穿透", r_desktop_lyrics_locked);
    add("desktop_lyrics_font_size", SettingsTab::System, sys_dl, ("Desktop lyric size", "桌面歌词字号"), ("Desktop lyric font size 18–56 px", "桌面歌词字号（18–56 像素）"), "desktop font size A+ A- 桌面歌词 字号 大小", r_desktop_font_size);
    add("desktop_lyrics_colors", SettingsTab::System, sys_dl, ("Desktop lyric colours", "桌面歌词颜色"), ("Played & remaining lyric colours with live preview", "桌面歌词已播放与未播放颜色及双色预览"), "color colour played remaining desktop lyrics 颜色 已播放 未播放 色板", r_desktop_lyrics_colors);
    add("mini_player", SettingsTab::System, sys_dl, ("Mini player", "迷你播放器"), ("Compact always-on-top mini player card", "置顶迷你播放器卡片开关与预览"), "mini player compact window 迷你 播放器 小窗", r_mini_player);

    let data_g = ("Backup & data", "数据与备份");
    if has_removed_songs {
        add("removed_songs", SettingsTab::Data, data_g, ("Removed songs", "已移除的歌曲"), ("Songs removed from library that can be restored", "从曲库移除但保留在磁盘上的歌曲可恢复"), "removed songs restore deleted library 已移除 恢复 歌曲", r_removed_songs);
    }
    add("export_backup", SettingsTab::Data, data_g, ("Export backup", "导出备份"), ("Save library state, playlists, queues and settings as JSON", "将曲库记录、歌单、队列与设置导出为 JSON 备份"), "export backup json 导出 备份", r_export_backup);
    add("restore_backup", SettingsTab::Data, data_g, ("Restore backup", "恢复备份"), ("Import a JSON backup (confirmation before applying)", "选择 JSON 备份文件恢复（导入前确认）"), "restore backup import json 恢复 导入 备份", r_restore_backup);
    add("developer_mode", SettingsTab::Data, ("Developer", "开发者"), ("Developer mode", "开发者模式"), ("Local diagnostics and developer console output", "启用本地诊断日志与开发者控制台"), "developer console debug 开发者 调试 控制台", r_developer_mode);

    let about_g = ("About", "关于");
    add("about_version", SettingsTab::About, about_g, ("Version & updates", "版本与更新"), ("App version, check for updates and build info", "版本信息、检查更新与关于此版本"), "version update about lilt 版本 更新 关于", r_about_card);
    add("shortcuts_modal", SettingsTab::About, ("Shortcuts", "快捷键"), ("Keyboard shortcuts", "键盘快捷键"), ("View all global and in-app keyboard shortcuts", "查看全部全局热键与应用内快捷键说明"), "shortcuts keyboard help hotkey 快捷键 帮助", r_shortcuts_entry);

    v
}

fn r1_cat_chip(ui: &mut Ui, pal: &Palette, icon: Icon, label: &str, selected: bool) -> bool {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        font,
        if selected { pal.accent } else { pal.muted },
    );
    let w = galley.size().x + 42.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 35.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    ui.painter().rect_filled(
        rect,
        18.0,
        if selected { pal.accent_soft } else { pal.surface },
    );
    ui.painter().rect_stroke(
        rect,
        18.0,
        Stroke::new(
            1.0,
            if selected {
                with_alpha(pal.accent, 96)
            } else {
                pal.border
            },
        ),
        StrokeKind::Inside,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2_at(rect.left() + 18.0, rect.center().y), Vec2::splat(14.0)),
        icon,
        if selected { pal.accent } else { pal.muted },
        1.4,
    );
    ui.painter().galley(
        pos2_at(rect.left() + 29.0, rect.center().y - galley.size().y * 0.5),
        galley,
        if selected { pal.accent } else { pal.muted },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn r1_search_box(ui: &mut Ui, app: &mut LiltApp, pal: &Palette, width: f32) {
    let w = width.min(ui.available_width().max(120.0));
    let (field_rect, _) = ui.allocate_exact_size(Vec2::new(w, 35.0), Sense::hover());
    let focused = ui.data(|d| {
        d.get_temp::<bool>(egui::Id::unique("r1_settings_search_focus"))
            .unwrap_or(false)
    });
    ui.painter().rect_filled(field_rect, 18.0, pal.surface);
    ui.painter().rect_stroke(
        field_rect,
        18.0,
        Stroke::new(1.0, if focused { pal.accent } else { pal.border }),
        StrokeKind::Inside,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2_at(field_rect.left() + 19.0, field_rect.center().y), Vec2::splat(14.0)),
        Icon::Search,
        pal.muted,
        1.4,
    );
    let clear_w = if app.settings_search.is_empty() { 6.0 } else { 30.0 };
    let inner_w = (field_rect.width() - 30.0 - clear_w).max(50.0);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(
                pos2_at(field_rect.left() + 30.0, field_rect.top()),
                Vec2::new(inner_w + clear_w, field_rect.height()),
            ))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let edit_id = egui::Id::unique("r1_settings_search_input");
    let hint = app.t("Search settings…", "搜索设置…");
    let resp = child.add(
        egui::TextEdit::singleline(&mut app.settings_search)
            .id(edit_id)
            .hint_text(hint)
            .frame(egui::Frame::NONE)
            .desired_width(inner_w)
            .font(FontId::proportional(12.0))
            .text_color(pal.text),
    );
    // Compute has_focus BEFORE data_mut: Response::has_focus calls ctx.input which
    // acquires the Context write lock and would deadlock inside data_mut's lock.
    let has_focus = resp.has_focus();
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("r1_settings_search_focus"), has_focus));
    if !app.settings_search.is_empty() {
        let clear_r = Rect::from_center_size(
            pos2_at(field_rect.right() - 17.0, field_rect.center().y),
            Vec2::splat(22.0),
        );
        let cr = ui.interact(clear_r, egui::Id::unique("r1_settings_search_clear"), Sense::click());
        if cr.hovered() {
            ui.painter().circle_filled(clear_r.center(), 10.0, pal.surface_hi);
        }
        icons::paint(ui.painter(), Rect::from_center_size(clear_r.center(), Vec2::splat(12.0)), Icon::Close, pal.muted, 1.3);
        if cr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.settings_search.clear();
        }
    }
}

fn render_item_row(
    app: &mut LiltApp,
    ui: &mut Ui,
    pal: &Palette,
    item: &R1SettingItem,
    is_last: bool,
) {
    let title = app.t(item.title_en, item.title_zh);
    let sub = app.t(item.sub_en, item.sub_zh);
    ui.push_id(item.id, |ui| {
        (item.render)(app, ui, pal, title, sub);
    });
    if !is_last {
        let rect = ui.max_rect();
        let y = ui.cursor().min.y;
        ui.painter().line_segment(
            [
                eframe::egui::pos2(rect.left() + 14.0, y),
                eframe::egui::pos2(rect.right() - 14.0, y),
            ],
            Stroke::new(1.0, pal.border),
        );
    }
}

pub(crate) fn settings_page_r1(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    _compact: bool,
) {
    let pal = *palette;
    // Header: eyebrow + title + R1 subtitle (no UI-only text).
    ui.label(RichText::new("SETTINGS").size(10.5).color(pal.accent).strong());
    ui.label(
        RichText::new(app.t("Settings", "设置"))
            .font(display_font(28.0))
            .color(pal.text)
            .strong(),
    );
    ui.label(
        RichText::new(app.t(
            "7 unified categories · every original setting preserved · full-text search",
            "7 个统一分类 · 完整保留全部原设置项 · 支持全文搜索",
        ))
        .size(12.0)
        .color(pal.muted),
    );
    ui.add_space(10.0);

    // Top tool row: 7 chips on left, search input on right (CSS `.r1-set-topbar`
    // `margin-left:auto`, `.r1-set-top-search` flex min 160 max 250). Measure chips
    // with exact `r1_cat_chip` rule so 1180x780 puts all chips + search on ONE row.
    let mut chosen_tab = None;
    let avail_row_w = ui.available_width();
    let chip_font = FontId::proportional(12.0);
    let chips_w: f32 = SettingsTab::ALL
        .iter()
        .map(|tab| {
            ui.painter()
                .layout_no_wrap(settings_tab_label(app, *tab).to_owned(), chip_font.clone(), pal.muted)
                .size()
                .x
                + 42.0
        })
        .sum::<f32>()
        + 5.0 * (SettingsTab::ALL.len() as f32 - 1.0);
    if avail_row_w >= chips_w + 12.0 + 160.0 {
        let search_w = (avail_row_w - chips_w - 12.0).clamp(160.0, 250.0);
        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_row_w, 35.0), Sense::hover());
        let chips_rect = Rect::from_min_max(
            row_rect.left_top(),
            pos2_at(row_rect.left() + chips_w, row_rect.bottom()),
        );
        let search_rect = Rect::from_min_max(
            pos2_at(row_rect.right() - search_w, row_rect.top()),
            row_rect.right_bottom(),
        );
        child_top(ui, chips_rect, |ui| {
            let mut chips_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(chips_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            chips_ui.spacing_mut().item_spacing.x = 5.0;
            for tab in SettingsTab::ALL {
                let label = settings_tab_label(app, tab);
                let sel = app.settings_search.trim().is_empty() && app.settings_tab == tab;
                if r1_cat_chip(&mut chips_ui, &pal, settings_tab_icon(tab), label, sel) {
                    chosen_tab = Some(tab);
                }
            }
        });
        let mut search_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(search_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        r1_search_box(&mut search_ui, app, &pal, search_w);
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.spacing_mut().item_spacing.y = 6.0;
            for tab in SettingsTab::ALL {
                let label = settings_tab_label(app, tab);
                let sel = app.settings_search.trim().is_empty() && app.settings_tab == tab;
                if r1_cat_chip(ui, &pal, settings_tab_icon(tab), label, sel) {
                    chosen_tab = Some(tab);
                }
            }
        });
        ui.add_space(6.0);
        r1_search_box(ui, app, &pal, 280.0);
    }
    if let Some(tab) = chosen_tab {
        app.settings_tab = tab;
        app.settings_search.clear();
    }
    ui.add_space(12.0);

    let items = catalog(!app.state.removed_songs.is_empty());
    let query = app.settings_search.clone();
    let searching = !query.trim().is_empty();
    let screenshot_offset = std::env::var("LILT_SETTINGS_SCROLL")
        .ok()
        .and_then(|value| value.parse::<f32>().ok());

    let mut scroll = ScrollArea::vertical()
        .id_salt(("r1_settings_scroll", searching, app.settings_tab as u8))
        .max_height(ui.available_height())
        .auto_shrink([false, false]);
    if let Some(offset) = screenshot_offset {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    scroll.show(ui, |ui| {
        ui.set_width(ui.available_width().min(1440.0));
        ui.spacing_mut().item_spacing.y = 12.0;

        if searching {
            let mut matched = Vec::new();
            for item in &items {
                let title = app.t(item.title_en, item.title_zh);
                let sub = app.t(item.sub_en, item.sub_zh);
                let blob = format!(
                    "{} {} {} {} {}",
                    sub,
                    app.t(item.group_en, item.group_zh),
                    settings_tab_label(app, item.cat),
                    item.title_en,
                    item.kw
                );
                if settings_item_matches(&query, title, &blob) {
                    matched.push(item);
                }
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if app.lang() == Language::Zh {
                        format!("跨 7 个分类找到 {} 项匹配设置", matched.len())
                    } else {
                        format!("{} matching settings across all 7 categories", matched.len())
                    })
                    .size(12.0)
                    .color(pal.muted),
                );
                if widgets::text_button(ui, app.t("Clear search", "清除搜索"), &pal, true).clicked() {
                    app.settings_search.clear();
                }
            });
            ui.add_space(4.0);
            if matched.is_empty() {
                widgets::empty_state(
                    ui,
                    Icon::Search,
                    app.t("No matching settings", "没有找到匹配的设置"),
                    app.t("Try another keyword or clear search.", "换个关键词试试，或清除搜索。"),
                    &pal,
                );
                return;
            }
            for cat in SettingsTab::ALL {
                let cat_items: Vec<&R1SettingItem> =
                    matched.iter().copied().filter(|i| i.cat == cat).collect();
                if cat_items.is_empty() {
                    continue;
                }
                // Group consecutive items sharing a group label within this category.
                let mut runs: Vec<(String, Vec<&R1SettingItem>)> = Vec::new();
                for item in cat_items {
                    let g_label = format!(
                        "{} · {}",
                        settings_tab_label(app, cat),
                        app.t(item.group_en, item.group_zh)
                    );
                    if let Some(last) = runs.last_mut() {
                        if last.0 == g_label {
                            last.1.push(item);
                            continue;
                        }
                    }
                    runs.push((g_label, vec![item]));
                }
                for (g_header, group_items) in runs {
                    render_group_block(app, ui, &pal, &g_header, &group_items);
                }
            }
            return;
        }

        // Normal category view: full-width group cards for active_tab.
        let cat_items: Vec<&R1SettingItem> =
            items.iter().filter(|i| i.cat == app.settings_tab).collect();
        let sub = settings_tab_sub(app, app.settings_tab);
        ui.label(RichText::new(sub).size(11.0).color(pal.faint));
        ui.add_space(6.0);
        let mut runs: Vec<(&'static str, &'static str, Vec<&R1SettingItem>)> = Vec::new();
        for item in cat_items {
            if let Some(last) = runs.last_mut() {
                if last.0 == item.group_en {
                    last.2.push(item);
                    continue;
                }
            }
            runs.push((item.group_en, item.group_zh, vec![item]));
        }
        for (ge, gz, group_items) in runs {
            let header = app.t(ge, gz).to_owned();
            render_group_block(app, ui, &pal, &header, &group_items);
        }
        ui.add_space(12.0);
    });
}

fn render_group_block(
    app: &mut LiltApp,
    ui: &mut Ui,
    pal: &Palette,
    header: &str,
    group_items: &[&R1SettingItem],
) {
    if group_items.is_empty() {
        return;
    }
    egui::Frame::NONE
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(16.0)
        .inner_margin(Margin::symmetric(0, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Group eyebrow padded to match row 14px inset.
            let (hrect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
            ui.painter().text(
                pos2_at(hrect.left() + 14.0, hrect.center().y + 2.0),
                Align2::LEFT_CENTER,
                header,
                FontId::proportional(11.5),
                pal.accent,
            );
            for (index, item) in group_items.iter().enumerate() {
                render_item_row(app, ui, pal, item, index + 1 == group_items.len());
            }
        });
    ui.add_space(10.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_search_matching_is_case_insensitive_multitoken_and_bilingual() {
        assert!(settings_item_matches("", "任何", "title"));
        assert!(settings_item_matches(
            "gapless 无缝",
            "Gapless playback 无缝播放",
            "播放"
        ));
        assert!(settings_item_matches(
            "REPLAYGAIN",
            "ReplayGain volume",
            "音量 均衡"
        ));
        assert!(settings_item_matches("简体", "转换", "转换为简体中文 convert"));
        assert!(!settings_item_matches("gapless", "无缝播放", "播放"));
        assert!(!settings_item_matches("asdfqwer", "无缝播放", "gapless"));
    }

    #[test]
    fn r1_catalog_covers_all_required_pc_setting_fields_and_categories() {
        let items = catalog(true);
        let ids: Vec<&'static str> = items.iter().map(|i| i.id).collect();
        for required in [
            "theme_pack",
            "theme_mode",
            "accent",
            "wallpaper",
            "language",
            "eq_enabled",
            "output_device",
            "gapless",
            "previous_always",
            "fade_in_ms",
            "fade_out_ms",
            "min_play_percent",
            "queue_conflict",
            "resume_other_queues",
            "jump_queues",
            "normalize",
            "eq_per_device",
            "audio_visualizer",
            "roots",
            "folder_hierarchical",
            "scan_hidden",
            "scan_on_start",
            "only_included",
            "scan_small_files",
            "min_duration_seconds",
            "excluded_rules",
            "included_rules",
            "missing_duplicates",
            "lyrics_font_size",
            "lyrics_opacity",
            "online_lyrics",
            "lyrics_provider",
            "lyrics_simplified",
            "lyrics_translation",
            "lyrics_cache",
            "close_to_tray",
            "minimize_to_tray",
            "global_hotkeys",
            "desktop_lyrics",
            "desktop_lyrics_locked",
            "desktop_lyrics_font_size",
            "desktop_lyrics_colors",
            "mini_player",
            "export_backup",
            "restore_backup",
            "developer_mode",
            "about_version",
            "shortcuts_modal",
            "removed_songs",
        ] {
            assert!(ids.contains(&required), "missing settings item {required}");
        }
        assert!(!catalog(false).iter().any(|i| i.id == "removed_songs"));
        for tab in SettingsTab::ALL {
            assert!(
                items.iter().any(|i| i.cat == tab),
                "category {tab:?} has no items"
            );
        }
        // Cross-category search finds items belonging to non-active tabs too.
        assert!(
            items
                .iter()
                .any(|i| i.cat != SettingsTab::Appearance && settings_item_matches("gapless", "无缝播放", i.kw)),
            "gapless item must be cross-category searchable"
        );
    }
}
