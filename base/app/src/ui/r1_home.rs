//! R1 Home dashboard ("Lilt 声场" local-only landing page).
//!
//! Every number and shelf comes from real library/listening state. The page
//! lives inside the CentralPanel and manages its own single vertical scroll.

use crate::app::{AlbumEntry, LiltApp, SongListKind};
use crate::i18n::tracks;
use crate::icons::{self, Icon};
use crate::model::*;
use crate::theme::{composite_on, display_font, with_alpha, Palette};
use crate::ui::common::{self, paint_rounded_hgradient};
use crate::ui::pages::format_listen_time;
use crate::widgets;
use chrono::{Datelike, Duration as ChronoDuration, NaiveDate, Timelike};
use eframe::egui::{
    self, Align, Align2, FontId, Layout, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};
use std::collections::BTreeMap;

/// Returns `(today_seconds, week_since_monday_seconds, total_seconds)` for
/// `YYYY-MM-DD` keys. The week bucket starts on Monday (ISO week, matching
/// `model::listen_summary_for` and the existing listening stats card); entries
/// after `today` and unparseable keys are ignored for the week/today buckets.
pub fn r1_listen_totals_seconds(
    days: &BTreeMap<String, u64>,
    today: NaiveDate,
) -> (u64, u64, u64) {
    let week_start = today - ChronoDuration::days(today.weekday().num_days_from_monday() as i64);
    let (mut today_s, mut week_s, mut total_s) = (0u64, 0u64, 0u64);
    for (key, secs) in days {
        let Ok(date) = NaiveDate::parse_from_str(key, "%Y-%m-%d") else {
            continue;
        };
        total_s = total_s.saturating_add(*secs);
        if date == today {
            today_s = today_s.saturating_add(*secs);
        }
        if date >= week_start && date <= today {
            week_s = week_s.saturating_add(*secs);
        }
    }
    (today_s, week_s, total_s)
}

/// Local greeting pair `(en, zh)` by hour of day.
pub fn r1_greeting(hour: u32) -> (&'static str, &'static str) {
    match hour {
        5..=10 => ("Good morning", "早上好"),
        11..=12 => ("Good afternoon", "中午好"),
        13..=17 => ("Good afternoon", "下午好"),
        18..=22 => ("Good evening", "晚上好"),
        _ => ("Up late", "夜深了"),
    }
}

fn paint_cover_into(ui: &mut Ui, rect: Rect, texture: Option<&egui::TextureHandle>, seed: &str, palette: &Palette, radius: f32) {
    if let Some(texture) = texture {
        ui.put(
            rect,
            egui::Image::new(texture)
                .fit_to_exact_size(rect.size())
                .corner_radius(radius),
        );
    } else {
        widgets::draw_cover(ui.painter(), rect, seed, palette);
    }
}

#[allow(clippy::too_many_arguments)]
fn r1_music_card(
    ui: &mut Ui,
    palette: &Palette,
    width: f32,
    title: &str,
    subtitle: &str,
    seed: &str,
    texture: Option<egui::TextureHandle>,
) -> Response {
    let pad = 10.0_f32;
    let cover_s = (width - pad * 2.0).max(40.0);
    let height = cover_s + pad * 2.0 + 44.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), title)
    });
    let hover = response.hovered();
    ui.painter().rect_filled(rect, 16.0, palette.surface);
    if hover {
        ui.painter()
            .rect_filled(rect, 16.0, with_alpha(palette.accent, 8));
    }
    ui.painter().rect_stroke(
        rect,
        16.0,
        Stroke::new(
            1.0,
            if hover {
                with_alpha(palette.accent, 80)
            } else {
                palette.border
            },
        ),
        StrokeKind::Inside,
    );
    let art = Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::splat(cover_s));
    paint_cover_into(ui, art, texture.as_ref(), seed, palette, (palette.radius_card as f32 - 4.0).max(4.0));
    let text_rect = Rect::from_min_max(
        egui::pos2(rect.left() + pad, art.bottom() + 6.0),
        egui::pos2(rect.right() - pad, rect.bottom() - 4.0),
    );
    let clip = ui.painter().with_clip_rect(text_rect);
    clip.text(
        egui::pos2(text_rect.left(), text_rect.top() + 9.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.0),
        palette.text,
    );
    clip.text(
        egui::pos2(text_rect.left(), text_rect.top() + 28.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        palette.muted,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn shelf_header(
    ui: &mut Ui,
    palette: &Palette,
    title: &str,
    link: Option<&str>,
) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .size(16.0)
                .color(palette.text)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(label) = link {
                if widgets::text_button(ui, label, palette, false).clicked() {
                    clicked = true;
                }
            }
        });
    });
    ui.add_space(4.0);
    clicked
}

pub fn home_page_r1(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let today = chrono::Local::now().date_naive();
    let hour = chrono::Local::now().hour();
    let (today_s, week_s, all_s) = r1_listen_totals_seconds(&app.state.listen_days, today);
    let unit = app.state.settings.stats_unit.clone();
    let lang = app.lang();

    egui::ScrollArea::vertical()
        .id_salt("r1_home_scroll")
        .max_height(ui.available_height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(1360.0));
            ui.add_space(4.0);

            // ---- Hero card ----
            let hero_left = composite_on(palette.accent_soft, palette.surface);
            let hero_right = palette.surface;
            egui::Frame::NONE
                .fill(hero_left)
                .stroke(Stroke::new(1.0, with_alpha(palette.accent, 60)))
                .corner_radius(22.0)
                .inner_margin(Margin::symmetric(24, 20))
                .show(ui, |ui| {
                    let inner = ui.max_rect();
                    let outer = Rect::from_min_max(
                        inner.min - Vec2::new(23.0, 19.0),
                        inner.max + Vec2::new(23.0, 19.0),
                    );
                    paint_rounded_hgradient(ui.painter(), outer, hero_left, hero_right, 22.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "LILT SOUNDFIELD · {}",
                                    app.t("Local listening data only", "仅使用本机听歌数据")
                                ))
                                .size(10.5)
                                .color(palette.accent)
                                .strong(),
                            );
                            let (en, zh) = r1_greeting(hour);
                            let greet = if lang == Language::Zh { zh } else { en };
                            let sep = if lang == Language::Zh { "，" } else { ", " };
                            let suffix = app.t("ready to listen", "继续你的音乐");
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("{greet}{sep}{suffix}"))
                                    .font(display_font(26.0))
                                    .color(palette.text)
                                    .strong(),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(app.t(
                                    "No accounts, no cloud recommendations — just your local library and listening history.",
                                    "没有账号与云端推荐，只有你的本地曲库与收听记录。",
                                ))
                                .size(12.5)
                                .color(palette.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::primary_button(
                                ui,
                                app.t("Resume listening", "继续聆听"),
                                Some(Icon::Play),
                                palette,
                            )
                            .clicked()
                            {
                                if app.current_song().is_some() {
                                    if !app.playing {
                                        app.toggle_play();
                                    }
                                    app.open_listening_room();
                                } else if !app.songs.is_empty() {
                                    let keys: Vec<String> =
                                        app.songs.iter().map(|s| s.key.clone()).collect();
                                    let name = app.t("All songs", "所有歌曲").to_owned();
                                    app.play_context(keys, 0, &name);
                                }
                            }
                        });
                    });

                    ui.add_space(14.0);
                    let stats_w = ui.available_width().clamp(90.0, 560.0);
                    let box_w = ((stats_w - 28.0) / 3.0).max(20.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        for (label, seconds) in [
                            (app.t("Today", "今日听歌"), today_s),
                            (app.t("Last 7 days", "近 7 天"), week_s),
                            (app.t("Total local record", "累计记录"), all_s),
                        ] {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(box_w, 56.0), Sense::hover());
                            ui.painter()
                                .rect_filled(rect, 14.0, palette.surface);
                            ui.painter().rect_stroke(
                                rect,
                                14.0,
                                Stroke::new(1.0, palette.border),
                                StrokeKind::Inside,
                            );
                            let clip = ui.painter().with_clip_rect(
                                rect.shrink2(Vec2::new(10.0, 4.0)),
                            );
                            clip.text(
                                egui::pos2(rect.left() + 10.0, rect.top() + 17.0),
                                Align2::LEFT_CENTER,
                                label,
                                FontId::proportional(11.0),
                                palette.muted,
                            );
                            clip.text(
                                egui::pos2(rect.left() + 10.0, rect.top() + 39.0),
                                Align2::LEFT_CENTER,
                                format_listen_time(seconds, &unit, lang),
                                display_font(18.0),
                                palette.text,
                            );
                        }
                    });
                });
            ui.add_space(16.0);

            // ---- 6 quick tiles (3 columns x 2 rows) ----
            let fav_count = app.songs.iter().filter(|s| s.favorite).count();
            let quark_open = std::cell::Cell::new(false);
            let target_tab = std::cell::Cell::new(None);
            let tiles: [(Icon, String, String, Option<Page>); 6] = [
                (
                    Icon::Heart,
                    app.t("Favorites", "我喜欢").to_owned(),
                    if lang == Language::Zh {
                        format!("{fav_count} 首收藏")
                    } else {
                        format!("{fav_count} songs")
                    },
                    Some(Page::Favorites),
                ),
                (
                    Icon::Clock,
                    app.t("Recently added", "最近添加").to_owned(),
                    app.t("Newest local files", "最新入库文件").to_owned(),
                    Some(Page::Recent),
                ),
                (
                    Icon::Gauge,
                    app.t("Top played", "排行榜").to_owned(),
                    app.t("By play count", "按播放次数").to_owned(),
                    Some(Page::MostPlayed),
                ),
                (
                    Icon::Refresh,
                    app.t("History", "播放历史").to_owned(),
                    app.t("Recent sessions", "收听轨迹").to_owned(),
                    Some(Page::History),
                ),
                (
                    Icon::Bookmark,
                    app.t("Bookmarks", "书签笔记").to_owned(),
                    app.t("Saved moments", "收藏的时间点").to_owned(),
                    Some(Page::Bookmarks),
                ),
                (
                    Icon::Link,
                    app.t("Quark links", "夸克链接").to_owned(),
                    app.t("Local decoder", "本地解析链接").to_owned(),
                    None,
                ),
            ];
            let avail = ui.available_width();
            let cols = if avail >= 680.0 {
                3
            } else if avail >= 440.0 {
                2
            } else {
                1
            };
            let gap = 12.0_f32;
            let tile_w = ((avail - gap * (cols - 1) as f32) / cols as f32).max(140.0);
            let mut index = 0usize;
            while index < tiles.len() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for _ in 0..cols {
                        if index >= tiles.len() {
                            break;
                        }
                        let (icon, title, sub, tab) = &tiles[index];
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(tile_w, 58.0), Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), title)
                        });
                        let hover = response.hovered();
                        ui.painter().rect_filled(rect, 14.0, palette.surface);
                        ui.painter().rect_stroke(
                            rect,
                            14.0,
                            Stroke::new(
                                1.0,
                                if hover {
                                    with_alpha(palette.accent, 100)
                                } else {
                                    palette.border
                                },
                            ),
                            StrokeKind::Inside,
                        );
                        let icon_box = Rect::from_center_size(
                            egui::pos2(rect.left() + 12.0 + 18.0, rect.center().y),
                            Vec2::splat(36.0),
                        );
                        ui.painter().rect_filled(icon_box, 11.0, palette.accent_soft);
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(icon_box.center(), Vec2::splat(18.0)),
                            *icon,
                            palette.accent,
                            1.5,
                        );
                        let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                            egui::pos2(icon_box.right() + 10.0, rect.top()),
                            egui::pos2(rect.right() - 8.0, rect.bottom()),
                        ));
                        clip.text(
                            egui::pos2(icon_box.right() + 10.0, rect.center().y - 10.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(12.5),
                            palette.text,
                        );
                        clip.text(
                            egui::pos2(icon_box.right() + 10.0, rect.center().y + 10.0),
                            Align2::LEFT_CENTER,
                            sub,
                            FontId::proportional(10.5),
                            palette.muted,
                        );
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            if let Some(tab) = tab {
                                target_tab.set(Some(*tab));
                            } else {
                                quark_open.set(true);
                            }
                        }
                        index += 1;
                    }
                });
                ui.add_space(gap);
            }
            if let Some(tab) = target_tab.get() {
                app.navigate(Page::Library);
                app.library_tab = tab;
            }
            if quark_open.get() {
                app.open_quark_link_modal("");
            }

            // ---- Recently played shelf ----
            let (hist_indices, _hk, _hl, _ht) =
                app.song_list_snapshot(SongListKind::History, SortMode::LastPlayed, true);
            let recent_songs: Vec<Song> = hist_indices
                .iter()
                .take(8)
                .filter_map(|i| app.songs.get(*i).cloned())
                .collect();
            if !recent_songs.is_empty() {
                ui.add_space(8.0);
                if shelf_header(
                    ui,
                    palette,
                    app.t("Recently played", "最近播放"),
                    Some(app.t("History →", "全部记录 →")),
                ) {
                    app.navigate(Page::Library);
                    app.library_tab = Page::History;
                }
                let context_keys: Vec<String> =
                    recent_songs.iter().map(|s| s.key.clone()).collect();
                let ctx_name = app.t("Recently played", "最近播放").to_owned();
                let mut textures = Vec::with_capacity(recent_songs.len());
                for song in &recent_songs {
                    textures.push(app.load_cover_texture(ui.ctx(), song));
                }
                let titles_subs: Vec<(String, String)> = recent_songs
                    .iter()
                    .map(|s| {
                        (
                            s.display_title().to_owned(),
                            format!("{} · {}", s.display_artist(), s.display_album()),
                        )
                    })
                    .collect();
                let seeds: Vec<String> =
                    recent_songs.iter().map(|s| s.album.clone()).collect();
                shelf_cards_custom(
                    ui,
                    palette,
                    &titles_subs,
                    &seeds,
                    textures,
                    |clicked| {
                        app.play_context(context_keys.clone(), clicked, &ctx_name);
                    },
                );
            }

            // ---- Your playlists shelf ----
            ui.add_space(8.0);
            if shelf_header(
                ui,
                palette,
                app.t("Your playlists", "你的歌单"),
                Some(app.t("All playlists →", "全部歌单 →")),
            ) {
                app.navigate(Page::Playlists);
            }
            let playlists: Vec<Playlist> = app.state.playlists.iter().take(4).cloned().collect();
            if !playlists.is_empty() {
                let mut titles_subs = Vec::new();
                let mut seeds = Vec::new();
                let mut textures = Vec::new();
                for p in &playlists {
                    let first_song = p
                        .songs
                        .first()
                        .and_then(|key| app.song_by_key(key).cloned());
                    textures.push(
                        first_song
                            .as_ref()
                            .and_then(|s| app.load_cover_texture(ui.ctx(), s)),
                    );
                    seeds.push(
                        first_song
                            .as_ref()
                            .map(|s| s.album.clone())
                            .unwrap_or_else(|| p.name.clone()),
                    );
                    titles_subs.push((
                        p.name.clone(),
                        format!(
                            "{} · {}",
                            tracks(lang, p.songs.len()),
                            app.t("Local playlist", "本机歌单")
                        ),
                    ));
                }
                let mut clicked_id = None;
                shelf_cards_custom(
                    ui,
                    palette,
                    &titles_subs,
                    &seeds,
                    textures,
                    |clicked| clicked_id = Some(playlists[clicked].id),
                );
                if let Some(id) = clicked_id {
                    app.navigate(Page::Playlists);
                    app.open_playlist(id);
                }
            }

            // ---- Albums to revisit shelf ----
            ui.add_space(8.0);
            if shelf_header(
                ui,
                palette,
                app.t("Albums to revisit", "专辑回顾"),
                Some(app.t("All albums →", "全部专辑 →")),
            ) {
                app.navigate(Page::Library);
                app.library_tab = Page::Albums;
            }
            let albums: Vec<AlbumEntry> = app.albums.iter().take(6).cloned().collect();
            if !albums.is_empty() {
                let mut titles_subs = Vec::new();
                let mut seeds = Vec::new();
                let mut textures = Vec::new();
                for a in &albums {
                    let first_song = a.songs.first().and_then(|i| app.songs.get(*i)).cloned();
                    textures.push(
                        first_song
                            .as_ref()
                            .and_then(|s| app.load_cover_texture(ui.ctx(), s)),
                    );
                    seeds.push(a.name.clone());
                    titles_subs.push((
                        a.name.clone(),
                        format!("{} · {}", a.artist, tracks(lang, a.songs.len())),
                    ));
                }
                let mut clicked_name: Option<String> = None;
                shelf_cards_custom(
                    ui,
                    palette,
                    &titles_subs,
                    &seeds,
                    textures,
                    |clicked| clicked_name = Some(albums[clicked].name.clone()),
                );
                if let Some(name) = clicked_name {
                    app.navigate(Page::Library);
                    app.library_tab = Page::Albums;
                    app.open_album(name);
                }
            }

            // ---- Most played rows (R1 SongTable) ----
            let (most_indices, _mk, _ml, _mt) =
                app.song_list_snapshot(SongListKind::Most, SortMode::Plays, true);
            if !most_indices.is_empty() {
                ui.add_space(8.0);
                let _ = shelf_header(ui, palette, app.t("Most played", "常听歌曲"), None);
                let top_indices: Vec<usize> =
                    most_indices.iter().take(8).copied().collect();
                let top_keys: Vec<String> = top_indices
                    .iter()
                    .filter_map(|i| app.songs.get(*i).map(|s| s.key.clone()))
                    .collect();
                let ctx_name = app.t("Most played", "常听歌曲").to_owned();
                common::song_table_inline(
                    app,
                    ui,
                    palette,
                    &top_indices,
                    &ctx_name,
                    &top_keys,
                    false,
                    true,
                    None,
                    None,
                    false,
                );
            }
            ui.add_space(16.0);
        });
}

fn shelf_cards_custom(
    ui: &mut Ui,
    palette: &Palette,
    titles_subs: &[(String, String)],
    seeds: &[String],
    textures: Vec<Option<egui::TextureHandle>>,
    mut on_click: impl FnMut(usize),
) {
    if titles_subs.is_empty() {
        return;
    }
    let avail = ui.available_width();
    let columns = (avail / 168.0).floor().clamp(2.0, 6.0) as usize;
    let gap = 12.0_f32;
    let card_w = ((avail - gap * (columns - 1) as f32) / columns as f32).clamp(120.0, 210.0);
    let mut index = 0usize;
    while index < titles_subs.len() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for _ in 0..columns {
                if index >= titles_subs.len() {
                    break;
                }
                let (title, sub) = &titles_subs[index];
                let seed = seeds.get(index).map(String::as_str).unwrap_or(title);
                let texture = textures.get(index).cloned().flatten();
                let clicked = r1_music_card(ui, palette, card_w, title, sub, seed, texture).clicked();
                if clicked {
                    on_click(index);
                }
                index += 1;
            }
        });
        ui.add_space(gap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Weekday;

    #[test]
    fn r1_listen_totals_monday_week_and_today_math() {
        // 2026-11-25 is a Wednesday; its ISO Monday is 2026-11-23.
        let today = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        assert_eq!(today.weekday(), Weekday::Wed);
        let mut days = BTreeMap::new();
        days.insert("2026-11-01".to_owned(), 50u64); // older
        days.insert("2026-11-22".to_owned(), 100u64); // previous Sunday (excluded from week)
        days.insert("2026-11-23".to_owned(), 200u64); // Monday
        days.insert("2026-11-24".to_owned(), 300u64); // Tuesday
        days.insert("2026-11-25".to_owned(), 400u64); // Wednesday (today)
        days.insert("2026-11-26".to_owned(), 500u64); // tomorrow (excluded from week/today)
        days.insert("not-a-date".to_owned(), 9999u64); // malformed ignored everywhere

        let (today_s, week_s, total_s) = r1_listen_totals_seconds(&days, today);
        assert_eq!(today_s, 400);
        assert_eq!(week_s, 200 + 300 + 400);
        assert_eq!(total_s, 50 + 100 + 200 + 300 + 400 + 500);

        // On Monday itself the week equals just Monday; on Sunday it includes the full week.
        let monday = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let (t0, w0, _) = r1_listen_totals_seconds(&days, monday);
        assert_eq!((t0, w0), (200, 200));
        let sunday = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let (_, w_sun, _) = r1_listen_totals_seconds(&days, sunday);
        assert_eq!(w_sun, 200 + 300 + 400 + 500);
    }

    #[test]
    fn greeting_hours_map_to_expected_periods() {
        assert_eq!(r1_greeting(7).1, "早上好");
        assert_eq!(r1_greeting(12).1, "中午好");
        assert_eq!(r1_greeting(15).1, "下午好");
        assert_eq!(r1_greeting(20).1, "晚上好");
        assert_eq!(r1_greeting(2).1, "夜深了");
    }
}
