//! Full-window now-playing page.
//!
//! The lyrics are the main reading surface: the cover and song facts sit on
//! the left, the lyric sheet fills the right pane, and the transport lives in a
//! slim bar along the bottom. The sheet follows playback and keeps the current
//! line in the middle of its pane.

use crate::app::{AbLoop, LiltApp, LyricsStatus, Modal};
use crate::icons::{self, Icon};
use crate::library;
use crate::model::{format_duration, LyricsSource, Page, PlaybackMode, Song};
use crate::spectrum::BANDS;
use crate::theme::{mix, with_alpha, CoverPalette, Palette, FAVORITE_RED};
use crate::ui::motion;
use crate::ui::player_theme::{paint_gradient_text, player_spectrum, PlayerTheme};
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2,
};
use std::sync::Arc;

const MAX_CONTENT_WIDTH: f32 = 2200.0;
const OUTER_MARGIN: f32 = 24.0;
/// Content widths below this stack the page into one column. The two-column
/// page never lets the cover block go under 286 px, so under ~840 px the lyric
/// sheet loses the width it needs and wraps long lines into three rows.
const SINGLE_COLUMN_WIDTH: f32 = 840.0;
/// Compact header cover for the single-column page. The tall window variant is
/// only used when the lyric sheet still has room to breathe under it.
const COMPACT_COVER: f32 = 104.0;
const COMPACT_COVER_SHORT: f32 = 88.0;
/// Paint room above and below the cover so the theme's cover aura is not cut
/// off by the header row's clip rect.
const COMPACT_COVER_PAD: f32 = 24.0;

pub fn now_playing(app: &mut LiltApp, ctx: &egui::Context) {
    // The custom caption bar stays above the immersive player, so the player
    // backdrop starts directly below it instead of covering the window chrome.
    let screen = crate::ui::title_bar::content_rect(ctx);
    let palette = app.palette;
    let (texture, target_palette) = app.prepare_now_playing_media(ctx);
    let current = app.current_song();
    let seed = current.map(|s| s.album.as_str()).unwrap_or("Lilt");
    let anim_seconds = if motion::reduce_motion() {
        0.0
    } else {
        motion::BACKDROP_SECONDS
    };
    let cp = CoverPalette {
        base: motion::animated_color(ctx, "np-base", target_palette.base, anim_seconds),
        deep: motion::animated_color(ctx, "np-deep", target_palette.deep, anim_seconds),
        tint: motion::animated_color(ctx, "np-tint", target_palette.tint, anim_seconds),
        glow: motion::animated_color(ctx, "np-glow", target_palette.glow, anim_seconds),
        ink: target_palette.ink,
        stripe: target_palette.stripe,
    };
    let mut theme = PlayerTheme::for_palette(&palette, &target_palette);
    if theme.pack == crate::model::ThemePack::Classic {
        // Classic keeps its cover-derived immersive backdrop; named packs use
        // their own signature surfaces so switching theme is felt on this page.
        theme.bg_top = mix(cp.base, Color32::BLACK, 0.58);
        theme.bg_bottom = mix(cp.deep, Color32::BLACK, 0.82);
        theme.halo_a = cp.tint;
        theme.halo_b = cp.glow;
        theme.cover_glow = cp.tint;
    }
    let custom_texture = if palette.pack == crate::model::ThemePack::Custom {
        app.custom_theme
            .as_ref()
            .map(|custom| custom.texture.clone())
    } else {
        None
    };
    let now = app.visual_time as f32;
    let reduce_motion = motion::reduce_motion();
    let breath_id = egui::Id::unique("now_playing_breath_energy");
    let mut breath_energy = ctx
        .data(|data| data.get_temp::<f32>(breath_id))
        .unwrap_or(0.0);
    let delta = ctx.input(|input| input.stable_dt).clamp(0.0, 0.1);
    let target_energy = if app.playing && !reduce_motion {
        1.0
    } else {
        0.0
    };
    breath_energy += (target_energy - breath_energy) * (delta * 2.3).clamp(0.0, 1.0);
    ctx.data_mut(|data| data.insert_temp(breath_id, breath_energy));
    let breath = if reduce_motion || !app.playing {
        1.0
    } else {
        1.0 + 0.012 * breath_energy * (now * std::f32::consts::TAU / 12.0).sin()
    };
    // Real low-band energy from the decoder tap. The slow sine stays as an
    // ambient drift, while the bass adds the visible pulse when the visualizer
    // is enabled. Without it the background simply keeps its old gentle motion.
    let spectrum_values = if app.state.settings.audio_visualizer {
        app.audio.as_ref().map(|audio| audio.spectrum())
    } else {
        None
    };
    let low_target = spectrum_values
        .map(|values| crate::spectrum::low_band_energy(&values))
        .unwrap_or(0.0);
    let low_id = egui::Id::unique("now_playing_low_energy");
    let mut low_energy = ctx.data(|data| data.get_temp::<f32>(low_id)).unwrap_or(0.0);
    let low_target = if app.playing && !reduce_motion {
        low_target
    } else {
        0.0
    };
    let low_rate = if low_target > low_energy { 14.0 } else { 3.5 };
    low_energy += (low_target - low_energy) * (delta * low_rate).clamp(0.0, 1.0);
    ctx.data_mut(|data| data.insert_temp(low_id, low_energy));
    let audio_pulse = if app.state.settings.audio_visualizer && app.playing {
        low_energy
    } else {
        0.0
    };
    // One-shot entrance for the overlay: the whole player cross-fades from the
    // page underneath while its content rises a few pixels. There is no opaque
    // backdrop scrim, so light packs cannot flash white on the first frame.
    let enter = if reduce_motion {
        1.0
    } else {
        app.now_playing_since
            .map(|started| {
                motion::ease_out_cubic(
                    started.elapsed().as_secs_f32() / motion::PLAYER_ENTER_SECONDS,
                )
            })
            .unwrap_or(0.0)
    };
    let lift = (1.0 - enter) * 12.0;
    let ink = theme.ink;
    let ink_muted = theme.muted;
    let op = theme.widget_palette();

    let duration = app.duration();
    let position = app.position().min(duration);
    let fraction = if duration > 0.0 {
        position / duration
    } else {
        0.0
    };
    let queue_next: Vec<(String, String, String)> = {
        app.active_queue()
            .map(|q| {
                q.songs
                    .iter()
                    .enumerate()
                    .skip(q.index + 1)
                    .take(8)
                    .filter_map(|(_, key)| {
                        app.song_by_key(key).map(|s| {
                            (
                                s.display_title().to_owned(),
                                s.display_artist().to_owned(),
                                s.album.clone(),
                            )
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let lyrics = app.lyrics.clone().unwrap_or_default();
    let lyrics_song_key = current.map(|song| song.key.clone());
    let lyrics_status = lyrics_song_key
        .as_deref()
        .map(|key| app.lyrics_status_for(key))
        .unwrap_or(LyricsStatus::Idle);
    let lyrics_source = lyrics_song_key
        .as_deref()
        .map(|key| app.lyrics_source_for(key))
        .unwrap_or(LyricsSource::Local);
    let mut lyrics_offset_ms = lyrics_song_key
        .as_deref()
        .map(|key| app.lyrics_offset_for(key))
        .unwrap_or(0);
    let mut show_lyrics = app.lyrics_open;
    // Debug screenshot hook next to the LILT_* hooks in app.rs: capture the
    // Details tab without a synthetic click.
    #[cfg(debug_assertions)]
    if std::env::var_os("LILT_PLAYER_DETAILS").is_some() {
        show_lyrics = false;
    }
    let lyrics_timed = lyrics.iter().any(|(time, _)| *time > 0.0);
    let lyrics_font_size = app.state.settings.lyrics_font_size.clamp(10.0, 24.0);
    let lyrics_opacity = app.state.settings.lyrics_opacity.clamp(30, 100) as f32 / 100.0;
    let lyric_colors = theme.lyric_colors(lyrics_opacity);
    let active_color = lyric_colors.active;
    let played_color = lyric_colors.played;
    let unplayed_color = lyric_colors.unplayed;
    let lyric_size = (lyrics_font_size * 1.55).clamp(18.0, 34.0);

    let mut close = false;
    let mut toggle_play = false;
    let mut next = false;
    let mut prev = false;
    let mut cycle_mode = false;
    let mut seek: Option<f64> = None;
    let mut toggle_fav = false;
    let mut open_queue = false;
    let mut open_playlist = false;
    let mut open_eq = false;
    let mut open_sleep = false;
    let mut open_tags = false;
    let mut open_speed = false;
    let mut open_lyrics_editor = false;
    let mut toggle_desktop = false;
    let mut locate_current = false;
    let mut delete_song = false;
    let mut toggle_ab = false;
    let mut toggle_stop_after = false;
    let mut lyric_actions = LyricActions::default();

    egui::Area::new(egui::Id::unique("now_playing_overlay"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            // Fade the whole player surface in from the page underneath. The
            // previous light-theme veil mixed the backdrop with white, which
            // produced a one-frame near-white flash when opening from a list.
            ui.set_opacity(enter);
            ui.set_min_size(screen.size());
            let rect = ui.max_rect();
            theme.paint_backdrop(
                ui,
                rect,
                now,
                app.playing,
                audio_pulse,
                custom_texture.as_ref(),
            );

            let content_width = (screen.width() - OUTER_MARGIN * 2.0)
                .min(MAX_CONTENT_WIDTH)
                .max(560.0);
            let bottom_h = 112.0;
            let single_column = content_width < SINGLE_COLUMN_WIDTH;

            ui.allocate_ui_with_layout(
                Vec2::new(screen.width(), screen.height()),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(6.0 + lift);

                    let mut header_actions = HeaderActions::default();
                    if single_column {
                        // Fold the window title row and the cover block into one
                        // compact row: the sheet is the page here, so the header
                        // keeps only the facts and the quick actions.
                        // Cover size follows the room under the header; the
                        // entrance lift is deliberately ignored so opening the
                        // page cannot resize the header between frames.
                        let room = screen.bottom() - 12.0 - bottom_h - 12.0;
                        let cover = if room >= 420.0 {
                            COMPACT_COVER
                        } else {
                            COMPACT_COVER_SHORT
                        };
                        let (header_rect, _) = ui.allocate_exact_size(
                            Vec2::new(content_width, cover + COMPACT_COVER_PAD),
                            Sense::hover(),
                        );
                        header_actions = child_ui(
                            ui,
                            header_rect.shrink2(Vec2::new(20.0, 0.0)),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                compact_header(
                                    ui,
                                    app,
                                    current,
                                    texture.as_ref(),
                                    seed,
                                    &theme,
                                    cover,
                                    audio_pulse,
                                    breath * (0.96 + 0.04 * enter),
                                    now,
                                )
                            },
                        );
                        ui.add_space(8.0);
                    } else {
                        let (header_rect, _) =
                            ui.allocate_exact_size(Vec2::new(content_width, 44.0), Sense::hover());
                        child_ui(
                            ui,
                            header_rect,
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                if icons::icon_button(
                                    ui,
                                    Icon::ChevronDown,
                                    34.0,
                                    with_alpha(ink, 210),
                                    with_alpha(theme.ink, 14),
                                    app.t("Collapse player", "收起播放页"),
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.add_space(1.0);
                                    ui.label(
                                        RichText::new(app.t("NOW PLAYING", "正在播放"))
                                            .font(theme.display_font(13.0))
                                            .color(ink),
                                    );
                                    let sub = current
                                        .as_ref()
                                        .map(|song| {
                                            format!(
                                                "{} · {} · {:.1} kHz",
                                                app.t("LOCAL", "本地"),
                                                song.format,
                                                song.sample_rate as f32 / 1000.0
                                            )
                                        })
                                        .unwrap_or_else(|| {
                                            app.t("LOCAL MUSIC", "本地音乐").to_owned()
                                        });
                                    ui.label(
                                        RichText::new(sub)
                                            .size(9.0)
                                            .color(with_alpha(ink, 105))
                                            .strong(),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let queue_count =
                                        app.active_queue().map(|q| q.songs.len()).unwrap_or(0);
                                    let queue = icons::icon_button(
                                        ui,
                                        Icon::Queue,
                                        34.0,
                                        if app.queue_drawer {
                                            app.palette.accent
                                        } else {
                                            with_alpha(ink, 200)
                                        },
                                        with_alpha(theme.ink, 14),
                                        app.t("Queue", "队列"),
                                    );
                                    if queue_count > 0 {
                                        let badge = Rect::from_center_size(
                                            queue.rect.right_top() + Vec2::new(-2.0, 6.0),
                                            Vec2::splat(13.0),
                                        );
                                        ui.painter().circle_filled(
                                            badge.center(),
                                            6.5,
                                            app.palette.accent,
                                        );
                                        ui.painter().text(
                                            badge.center(),
                                            Align2::CENTER_CENTER,
                                            queue_count.to_string(),
                                            FontId::monospace(8.0),
                                            app.palette.on_accent,
                                        );
                                    }
                                    if queue.clicked() {
                                        open_queue = true;
                                    }
                                    if screen.width() > 980.0 {
                                        ui.add_space(8.0);
                                        quality_chip(ui, &theme, current, app.playing, now);
                                    }
                                });
                            },
                        );
                        ui.add_space(4.0);
                    }

                    let body_top = ui.cursor().top();
                    let body_h = (screen.bottom() - 12.0 - bottom_h - body_top - 6.0)
                        .max(if single_column { 160.0 } else { 250.0 });

                    let (body_rect, _) =
                        ui.allocate_exact_size(Vec2::new(content_width, body_h), Sense::hover());
                    let (pane_rect, pane_pad) = if single_column {
                        // The sheet is the page here, so it takes every pixel the
                        // header and the transport bar leave behind.
                        (body_rect, Vec2::new(20.0, 12.0))
                    } else {
                        let left_w = (content_width * 0.31).clamp(286.0, 700.0);
                        let right_w = content_width - left_w - 16.0;
                        let left_rect =
                            Rect::from_min_size(body_rect.min, Vec2::new(left_w, body_h));
                        child_ui(
                            ui,
                            left_rect.shrink2(Vec2::new(18.0, 16.0)),
                            Layout::top_down(Align::Min),
                            |ui| {
                                left_column(
                                    ui,
                                    app,
                                    current,
                                    texture.as_ref(),
                                    seed,
                                    &theme,
                                    audio_pulse,
                                    spectrum_values,
                                    (left_w - 36.0).max(180.0),
                                    (body_h - 32.0).max(220.0),
                                    breath * (0.96 + 0.04 * enter),
                                    &mut toggle_fav,
                                    &mut open_queue,
                                    &mut open_playlist,
                                    &mut locate_current,
                                    &mut toggle_desktop,
                                    &mut delete_song,
                                );
                            },
                        );
                        (
                            Rect::from_min_size(
                                Pos2::new(body_rect.min.x + left_w + 16.0, body_rect.min.y),
                                Vec2::new(right_w, body_h),
                            ),
                            Vec2::new(20.0, 14.0),
                        )
                    };
                    // Both layouts feed the same sheet, so the current line's
                    // fill, the centred auto-scroll and click-to-seek are shared.
                    child_ui(
                        ui,
                        pane_rect.shrink2(pane_pad),
                        Layout::top_down(Align::Min),
                        |ui| {
                            right_pane(
                                ui,
                                app,
                                current,
                                &lyrics,
                                lyrics_timed,
                                lyrics_offset_ms,
                                lyrics_status.clone(),
                                lyrics_source,
                                &queue_next,
                                &op,
                                &theme,
                                ink,
                                ink_muted,
                                active_color,
                                played_color,
                                unplayed_color,
                                lyric_size,
                                &mut show_lyrics,
                                &mut lyrics_offset_ms,
                                &mut seek,
                                duration,
                                &mut open_lyrics_editor,
                                &mut toggle_desktop,
                                &mut lyric_actions,
                            );
                        },
                    );
                    if header_actions.collapse {
                        close = true;
                    }
                    if header_actions.favorite {
                        toggle_fav = true;
                    }
                    if header_actions.playlist {
                        open_playlist = true;
                    }
                    if header_actions.queue {
                        open_queue = true;
                    }
                    if header_actions.locate {
                        locate_current = true;
                    }
                    if header_actions.desktop_lyrics {
                        toggle_desktop = true;
                    }
                    if header_actions.delete {
                        delete_song = true;
                    }
                    // Fill the rest of the window so the 44 px transport row
                    // anchored to the screen bottom is never clipped. The
                    // controls float directly on the page: no dock card.
                    let bar_h = (screen.bottom() - ui.cursor().top()).max(bottom_h);
                    let (bar_rect, _) =
                        ui.allocate_exact_size(Vec2::new(screen.width(), bar_h), Sense::hover());
                    child_ui(ui, bar_rect, Layout::top_down(Align::Min), |ui| {
                        transport_bar(
                            ui,
                            app,
                            &op,
                            &theme,
                            ink,
                            ink_muted,
                            screen.width(),
                            content_width - 48.0,
                            fraction,
                            position,
                            duration,
                            &mut seek,
                            &mut cycle_mode,
                            &mut prev,
                            &mut toggle_play,
                            &mut next,
                            &mut toggle_ab,
                            &mut toggle_stop_after,
                            &mut open_eq,
                            &mut open_sleep,
                            &mut open_tags,
                            &mut open_speed,
                            &mut toggle_desktop,
                        );
                    });
                },
            );
        });

    crate::ui::shell::queue_overlay(
        app,
        ctx,
        &op,
        if theme.dark {
            mix(theme.bg_bottom, Color32::BLACK, 0.86)
        } else {
            theme.panel
        },
        62,
    );

    if close {
        app.now_playing = false;
    }
    if show_lyrics != app.lyrics_open {
        app.lyrics_open = show_lyrics;
    }
    if toggle_play {
        app.toggle_play();
    }
    if prev {
        app.prev_track();
    }
    if next {
        app.next_track(false);
    }
    if cycle_mode {
        app.cycle_playback_mode();
    }
    if let Some(value) = seek {
        app.seek_fraction(value);
    }
    if toggle_fav {
        if let Some(key) = app.current_key.clone() {
            app.toggle_favorite(&key);
        }
    }
    if open_playlist {
        if let Some(key) = app.current_key.clone() {
            app.open_add_to_playlist(vec![key]);
        }
    }
    if open_queue {
        app.toggle_queue_drawer();
    }
    if let Some(key) = &lyrics_song_key {
        if lyrics_offset_ms != app.lyrics_offset_for(key) {
            app.set_lyrics_offset(key, lyrics_offset_ms);
        }
        if lyric_actions.retry {
            app.retry_lyrics_for(key);
        }
        if lyric_actions.candidates {
            app.open_lyrics_search_cached(key);
        }
    }
    if open_eq {
        app.now_playing = false;
        app.navigate(Page::Equalizer);
    }
    if open_sleep {
        app.open_sleep_timer();
    }
    if open_tags {
        app.open_tag_editor();
    }
    if open_speed {
        app.modal = Some(Modal::Speed {
            value: app.state.settings.playback_speed,
        });
    }
    if open_lyrics_editor {
        app.open_lyrics_editor();
    }
    if toggle_desktop {
        app.toggle_desktop_lyrics();
    }
    if locate_current {
        app.locate_current_song();
    }
    if delete_song {
        if let Some(key) = app.current_key.clone() {
            app.modal = Some(Modal::DeleteSong {
                key,
                delete_file: false,
            });
        }
    }
    if toggle_ab {
        app.toggle_ab_loop();
    }
    if toggle_stop_after {
        app.toggle_stop_after_current();
    }
}

fn child_ui<R>(ui: &mut Ui, rect: Rect, layout: Layout, add: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child)
}

#[allow(clippy::too_many_arguments)]
fn left_column(
    ui: &mut Ui,
    app: &LiltApp,
    current: Option<&Song>,
    texture: Option<&egui::TextureHandle>,
    seed: &str,
    theme: &PlayerTheme,
    glow_energy: f32,
    spectrum: Option<[f32; BANDS]>,
    left_w: f32,
    body_h: f32,
    breath: f32,
    toggle_fav: &mut bool,
    open_queue: &mut bool,
    open_playlist: &mut bool,
    locate_current: &mut bool,
    toggle_desktop: &mut bool,
    delete_song: &mut bool,
) {
    let ink = theme.ink;
    let ink_muted = theme.muted;
    let compact = body_h < 460.0;
    // The 1180 px window is the design baseline. On maximized 1920–2560 px
    // screens the cover and typography grow with the now-wider left column
    // instead of staying pinned to their small-window size.
    let left_scale = (left_w / 352.0).clamp(1.0, 1.70);
    let text_scale = left_scale.min(1.35);
    let cover = if compact {
        (body_h * 0.36).clamp(112.0, 180.0 * text_scale).min(left_w)
    } else {
        (body_h - 292.0 * text_scale)
            .clamp(180.0 * text_scale, 292.0 * left_scale)
            .min(left_w)
    };
    let offset = if compact {
        0.0
    } else {
        ((body_h - (cover + 300.0 * text_scale)) * 0.35).clamp(0.0, 30.0 * text_scale)
    };
    ui.add_space(offset);
    let (cover_rect, _) = ui.allocate_exact_size(Vec2::splat(cover), Sense::hover());
    let display_rect = theme.paint_cover_aura(
        ui.painter(),
        cover_rect,
        glow_energy,
        breath,
        app.visual_time as f32,
    );
    let cover_radius = if theme.hard { 0.0 } else { theme.radius_l };
    if let Some(texture) = texture {
        ui.put(
            display_rect,
            egui::Image::new(texture)
                .fit_to_exact_size(display_rect.size())
                .corner_radius(cover_radius as u8),
        );
    } else {
        widgets::draw_cover(ui.painter(), display_rect, seed, &theme.base);
    }
    if theme.pack == crate::model::ThemePack::Genshin {
        // The score-sheet cover sits behind a thin double gold rule.
        ui.painter().rect_stroke(
            display_rect.shrink(0.5),
            egui::CornerRadius::same(cover_radius as u8),
            Stroke::new(1.0, with_alpha(theme.spectrum_high, 150)),
            StrokeKind::Inside,
        );
    }
    ui.add_space(if compact { 8.0 } else { 13.0 });
    ui.set_width(left_w);

    let title = current
        .map(|s| s.display_title().to_owned())
        .unwrap_or_else(|| app.t("Nothing playing", "暂无播放").to_owned());
    let title_size = if compact {
        (cover * 0.12).clamp(17.0 * text_scale, 22.0 * text_scale)
    } else {
        (cover * 0.09).clamp(20.0 * text_scale, 27.0 * text_scale)
    };
    let title_font = theme.display_font(title_size);
    let title_galley = ui
        .painter()
        .layout(title.clone(), title_font.clone(), ink, left_w);
    let (title_rect, title_response) = ui.allocate_exact_size(
        Vec2::new(left_w, title_galley.size().y.max(title_size)),
        Sense::click(),
    );
    let title_pos = Pos2::new(title_rect.left(), title_rect.top());
    if theme.hard {
        ui.painter().galley(title_pos, title_galley, ink);
    } else {
        paint_gradient_text(
            ui.painter(),
            title_pos,
            &title,
            title_font,
            title_gradient(theme),
        );
    }
    title_response.on_hover_text(title);
    ui.add_space(2.0);
    let artist = current
        .map(|s| s.display_artist().to_owned())
        .unwrap_or_else(|| "—".to_owned());
    ui.horizontal(|ui| {
        ui.add(
            egui::Label::new(
                RichText::new(artist.clone())
                    .size(13.0 * text_scale)
                    .color(with_alpha(ink, 208)),
            )
            .truncate(),
        )
        .on_hover_text(artist);
        if current.is_some() {
            let dot = ui.allocate_exact_size(Vec2::splat(4.0), Sense::hover()).0;
            ui.painter().circle_filled(dot.center(), 2.0, theme.accent);
        }
    });
    let meta = current
        .map(|s| {
            format!(
                "{}  ·  {}  ·  {}",
                s.display_album(),
                if s.year.is_empty() {
                    s.format.clone()
                } else {
                    format!("{}  ·  {}", s.year, s.format)
                },
                format_duration(s.duration)
            )
        })
        .unwrap_or_default();
    ui.add(
        egui::Label::new(
            RichText::new(meta.clone())
                .size(10.0 * text_scale)
                .color(ink_muted),
        )
        .truncate(),
    )
    .on_hover_text(meta);
    if !compact {
        if let Some(song) = current {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for text in [
                    song.format.clone(),
                    format!("{:.1} kHz", song.sample_rate as f32 / 1000.0),
                    format!("{} kb/s", song.bitrate),
                ] {
                    egui::Frame::NONE
                        .stroke(Stroke::new(1.0, with_alpha(theme.accent, 70)))
                        .corner_radius(if theme.hard { 0.0 } else { 5.0 })
                        .fill(if theme.dark {
                            with_alpha(theme.accent, 14)
                        } else {
                            with_alpha(theme.accent, 10)
                        })
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(text)
                                    .size(8.5 * text_scale)
                                    .color(with_alpha(ink, 170))
                                    .strong(),
                            );
                        });
                }
            });
        }
    }

    if app.state.settings.audio_visualizer {
        if let Some(values) = spectrum {
            ui.add_space(if compact { 4.0 } else { 10.0 });
            let (head_rect, _) =
                ui.allocate_exact_size(Vec2::new(left_w, 15.0 * text_scale), Sense::hover());
            ui.painter().text(
                Pos2::new(head_rect.left(), head_rect.center().y),
                Align2::LEFT_CENTER,
                app.t("LIVE SPECTRUM", "实时频谱"),
                FontId::proportional(8.5 * text_scale),
                with_alpha(ink, 120),
            );
            let label = if app.playing {
                app.t("LIVE", "实时")
            } else {
                app.t("PAUSED", "暂停")
            };
            let galley = ui.painter().layout_no_wrap(
                label.to_owned(),
                FontId::proportional(8.5 * text_scale),
                theme.accent,
            );
            let dot_x = head_rect.right() - galley.size().x - 13.0;
            if app.playing {
                ui.painter().circle_filled(
                    Pos2::new(dot_x, head_rect.center().y),
                    2.4,
                    theme.accent,
                );
                ui.painter().circle_filled(
                    Pos2::new(dot_x, head_rect.center().y),
                    5.2,
                    with_alpha(theme.accent, 28),
                );
            } else {
                ui.painter().circle_stroke(
                    Pos2::new(dot_x, head_rect.center().y),
                    2.2,
                    Stroke::new(1.0, with_alpha(theme.accent, 120)),
                );
            }
            ui.painter().galley(
                Pos2::new(
                    head_rect.right() - galley.size().x,
                    head_rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                theme.accent,
            );
            ui.add_space(if compact { 2.0 } else { 5.0 });
            let spectrum_h = if compact {
                38.0
            } else {
                (body_h * 0.14).clamp(52.0 * text_scale, 72.0 * text_scale)
            };
            player_spectrum(ui, &values, theme, app.playing, spectrum_h);
        }
    }
    ui.add_space(if compact { 4.0 } else { 9.0 });
    ui.horizontal(|ui| {
        if let Some(song) = current {
            if !app.is_remote_key(&song.key) {
                if icons::icon_button_toggle(
                    ui,
                    Icon::Heart,
                    30.0 * text_scale,
                    if song.favorite {
                        FAVORITE_RED
                    } else {
                        with_alpha(ink, 150)
                    },
                    with_alpha(ink, 18),
                    app.t("Favorite", "收藏"),
                    song.favorite,
                )
                .clicked()
                {
                    *toggle_fav = true;
                }
                if icons::icon_button(
                    ui,
                    Icon::PlaylistAdd,
                    30.0 * text_scale,
                    with_alpha(ink, 175),
                    with_alpha(ink, 18),
                    app.t("Add to playlist", "加入歌单"),
                )
                .clicked()
                {
                    *open_playlist = true;
                }
            }
        }
        let queue_tooltip = if app.queue_drawer {
            app.t("Close queue", "关闭队列").to_owned()
        } else {
            format!(
                "{} · {}",
                app.t("Queue", "队列"),
                app.active_queue().map(|q| q.songs.len()).unwrap_or(0)
            )
        };
        if icons::icon_button(
            ui,
            Icon::Queue,
            30.0,
            if app.queue_drawer {
                theme.accent
            } else {
                with_alpha(ink, 175)
            },
            with_alpha(ink, 18),
            &queue_tooltip,
        )
        .clicked()
        {
            *open_queue = true;
        }
        if icons::icon_button(
            ui,
            Icon::Locate,
            30.0,
            with_alpha(ink, 175),
            with_alpha(ink, 18),
            app.t("Locate", "定位"),
        )
        .clicked()
        {
            *locate_current = true;
        }
        if icons::icon_button(
            ui,
            Icon::DesktopLyrics,
            30.0,
            if app.state.settings.desktop_lyrics {
                theme.accent
            } else {
                with_alpha(ink, 175)
            },
            with_alpha(ink, 18),
            app.t("Desktop lyrics", "桌面歌词"),
        )
        .clicked()
        {
            *toggle_desktop = true;
        }
        if let Some(_song) = current {
            if icons::icon_button(
                ui,
                Icon::Trash,
                30.0,
                with_alpha(app.palette.danger, 190),
                with_alpha(ink, 18),
                app.t("Delete", "删除"),
            )
            .clicked()
            {
                *delete_song = true;
            }
        }
    });
}

#[derive(Default)]
struct LyricActions {
    retry: bool,
    candidates: bool,
}

/// Actions collected by the single-column header. They feed the same flags the
/// two-column cover block writes, so the page keeps one set of actions.
#[derive(Default)]
struct HeaderActions {
    collapse: bool,
    favorite: bool,
    playlist: bool,
    queue: bool,
    locate: bool,
    desktop_lyrics: bool,
    delete: bool,
}

/// The now-playing title's gradient follows the active pack's accent ramp.
fn title_gradient(theme: &PlayerTheme) -> [Color32; 3] {
    if theme.dark {
        [
            theme.ink,
            mix(theme.accent_hi, Color32::WHITE, 0.28),
            theme.accent_hi,
        ]
    } else {
        [theme.ink, theme.accent, theme.accent_lo]
    }
}

/// Lay out a single line that ends in an ellipsis instead of wrapping, so a long
/// title can never grow the compact header past its fixed height.
fn elided_line(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::text::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(24.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

/// Single-column header: the compact cover, the song facts and the quick
/// actions share one row. Everything that is not the lyric sheet lives here, so
/// the sheet below can use the full content width.
#[allow(clippy::too_many_arguments)]
fn compact_header(
    ui: &mut Ui,
    app: &LiltApp,
    current: Option<&Song>,
    texture: Option<&egui::TextureHandle>,
    seed: &str,
    theme: &PlayerTheme,
    cover: f32,
    glow_energy: f32,
    breath: f32,
    now: f32,
) -> HeaderActions {
    let ink = theme.ink;
    let ink_muted = theme.muted;
    let mut actions = HeaderActions::default();
    let width = ui.available_width();

    // Collapse stays top-left, the same corner the wide page keeps it in.
    if icons::icon_button(
        ui,
        Icon::ChevronDown,
        32.0,
        with_alpha(ink, 210),
        with_alpha(theme.ink, 14),
        app.t("Collapse player", "收起播放页"),
    )
    .clicked()
    {
        actions.collapse = true;
    }
    ui.add_space(14.0);

    let (cover_rect, _) = ui.allocate_exact_size(Vec2::splat(cover), Sense::hover());
    let display_rect = theme.paint_cover_aura(ui.painter(), cover_rect, glow_energy, breath, now);
    // The wide cover uses the pack radius as-is; scale it with the smaller art
    // so the rounding keeps the same visual weight at 88–104 px.
    let cover_radius = if theme.hard {
        0.0
    } else {
        (theme.radius_l * cover / 280.0).max(8.0)
    };
    if let Some(texture) = texture {
        ui.put(
            display_rect,
            egui::Image::new(texture)
                .fit_to_exact_size(display_rect.size())
                .corner_radius(cover_radius as u8),
        );
    } else {
        widgets::draw_cover(ui.painter(), display_rect, seed, &theme.base);
    }
    if theme.pack == crate::model::ThemePack::Genshin {
        ui.painter().rect_stroke(
            display_rect.shrink(0.5),
            egui::CornerRadius::same(cover_radius as u8),
            Stroke::new(1.0, with_alpha(theme.spectrum_high, 150)),
            StrokeKind::Inside,
        );
    }
    ui.add_space(14.0);

    // Quick actions hug the right edge, like the row under the wide cover.
    let action = 30.0;
    let gap = 6.0;
    let remote_song = current.is_some_and(|song| app.is_remote_key(&song.key));
    let action_count = if current.is_some() && !remote_song {
        5.0
    } else {
        3.0
    };
    let actions_w = action_count * action + (action_count - 1.0) * gap;
    let text_w = (width - 32.0 - 14.0 - cover - 14.0 - actions_w - 12.0).max(140.0);

    let title = current
        .map(|song| song.display_title().to_owned())
        .unwrap_or_else(|| app.t("Nothing playing", "暂无播放").to_owned());
    let title_size = (cover * 0.24).clamp(19.0, 24.0);
    let title_font = theme.display_font(title_size);
    let title_galley = elided_line(ui, &title, title_font.clone(), ink, text_w);
    let title_h = title_galley.size().y.max(title_size);
    let artist = current
        .map(|song| song.display_artist().to_owned())
        .unwrap_or_else(|| "—".to_owned());
    let meta = current
        .map(|song| {
            format!(
                "{}  ·  {}  ·  {}",
                song.display_album(),
                if song.year.is_empty() {
                    song.format.clone()
                } else {
                    format!("{}  ·  {}", song.year, song.format)
                },
                format_duration(song.duration)
            )
        })
        .unwrap_or_default();
    let text_h = title_h + 3.0 + 16.0 + 2.0 + 12.0;

    let (text_rect, _) = ui.allocate_exact_size(Vec2::new(text_w, cover), Sense::hover());
    child_ui(ui, text_rect, Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(((cover - text_h) * 0.5).max(0.0));
        let (title_rect, title_response) =
            ui.allocate_exact_size(Vec2::new(text_w, title_h), Sense::click());
        let title_pos = Pos2::new(
            title_rect.left(),
            title_rect.top() + (title_h - title_galley.size().y) * 0.5,
        );
        if theme.hard || title_galley.elided {
            ui.painter().galley(title_pos, title_galley, ink);
        } else {
            paint_gradient_text(
                ui.painter(),
                title_pos,
                &title,
                title_font.clone(),
                title_gradient(theme),
            );
        }
        title_response.on_hover_text(title.clone());
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(artist.clone())
                        .size(13.0)
                        .color(with_alpha(ink, 208)),
                )
                .truncate(),
            )
            .on_hover_text(artist.clone());
            if current.is_some() {
                let dot = ui.allocate_exact_size(Vec2::splat(4.0), Sense::hover()).0;
                ui.painter().circle_filled(dot.center(), 2.0, theme.accent);
            }
        });
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(RichText::new(meta.clone()).size(10.0).color(ink_muted)).truncate(),
        )
        .on_hover_text(meta);
    });

    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        // Right-to-left lays out from the right edge, so the desktop-lyrics
        // button is added first to end up rightmost.
        if icons::icon_button(
            ui,
            Icon::DesktopLyrics,
            action,
            if app.state.settings.desktop_lyrics {
                theme.accent
            } else {
                with_alpha(ink, 175)
            },
            with_alpha(ink, 18),
            app.t("Desktop lyrics", "桌面歌词"),
        )
        .clicked()
        {
            actions.desktop_lyrics = true;
        }
        if icons::icon_button(
            ui,
            Icon::Locate,
            action,
            with_alpha(ink, 175),
            with_alpha(ink, 18),
            app.t("Locate", "定位"),
        )
        .clicked()
        {
            actions.locate = true;
        }
        let queue_tooltip = if app.queue_drawer {
            app.t("Close queue", "关闭队列").to_owned()
        } else {
            format!(
                "{} · {}",
                app.t("Queue", "队列"),
                app.active_queue().map(|q| q.songs.len()).unwrap_or(0)
            )
        };
        if icons::icon_button(
            ui,
            Icon::Queue,
            action,
            if app.queue_drawer {
                theme.accent
            } else {
                with_alpha(ink, 175)
            },
            with_alpha(ink, 18),
            &queue_tooltip,
        )
        .clicked()
        {
            actions.queue = true;
        }
        if let Some(song) = current {
            if !app.is_remote_key(&song.key) {
                if icons::icon_button(
                    ui,
                    Icon::PlaylistAdd,
                    action,
                    with_alpha(ink, 175),
                    with_alpha(ink, 18),
                    app.t("Add to playlist", "加入歌单"),
                )
                .clicked()
                {
                    actions.playlist = true;
                }
                if icons::icon_button_toggle(
                    ui,
                    Icon::Heart,
                    action,
                    if song.favorite {
                        FAVORITE_RED
                    } else {
                        with_alpha(ink, 150)
                    },
                    with_alpha(ink, 18),
                    app.t("Favorite", "收藏"),
                    song.favorite,
                )
                .clicked()
                {
                    actions.favorite = true;
                }
                if icons::icon_button(
                    ui,
                    Icon::Trash,
                    action,
                    with_alpha(app.palette.danger, 190),
                    with_alpha(ink, 18),
                    app.t("Delete", "删除"),
                )
                .clicked()
                {
                    actions.delete = true;
                }
            }
        }
    });
    actions
}

#[allow(clippy::too_many_arguments)]
fn right_pane(
    ui: &mut Ui,
    app: &LiltApp,
    current: Option<&Song>,
    lyrics: &Arc<Vec<(f64, String)>>,
    lyrics_timed: bool,
    lyrics_offset_ms: i64,
    lyrics_status: LyricsStatus,
    lyrics_source: LyricsSource,
    queue_next: &[(String, String, String)],
    op: &Palette,
    theme: &PlayerTheme,
    ink: Color32,
    ink_muted: Color32,
    active_color: Color32,
    played_color: Color32,
    unplayed_color: Color32,
    lyric_size: f32,
    show_lyrics: &mut bool,
    lyrics_offset_ms_out: &mut i64,
    seek: &mut Option<f64>,
    duration: f64,
    open_lyrics_editor: &mut bool,
    toggle_desktop: &mut bool,
    actions: &mut LyricActions,
) {
    let provider = current
        .map(|song| app.lyrics_provider_for(&song.key))
        .unwrap_or_default();
    ui.horizontal(|ui| {
        if pane_tab(ui, app.t("Lyrics", "歌词"), *show_lyrics, theme).clicked() {
            *show_lyrics = true;
        }
        if pane_tab(ui, app.t("Details", "详情"), !*show_lyrics, theme).clicked() {
            *show_lyrics = false;
        }
        if *show_lyrics && !lyrics.is_empty() {
            ui.add_space(8.0);
            let label = if provider.is_empty() {
                app.t(lyrics_source.label_en(), lyrics_source.label_zh())
            } else {
                let (en, zh) = crate::lyrics_fetch::provider_label(&provider);
                app.t(en, zh)
            };
            let mut label = label.to_owned();
            if let Some(count) = current
                .and_then(|song| app.lyrics_search_hits.get(&song.key))
                .map(Vec::len)
                .filter(|count| *count > 1)
            {
                label.push_str(&format!(" · {count} {}", app.t("versions", "个版本")));
            }
            ui.add(
                egui::Label::new(RichText::new(label).size(9.0).color(with_alpha(ink, 105)))
                    .truncate(),
            );
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if *show_lyrics {
                let remote_lyrics = current.is_some_and(|song| app.is_remote_key(&song.key));
                if !remote_lyrics
                    && icons::icon_button(
                        ui,
                        Icon::Edit,
                        28.0,
                        with_alpha(ink, 175),
                        with_alpha(ink, 18),
                        app.t("Edit lyrics", "编辑歌词"),
                    )
                    .clicked()
                {
                    *open_lyrics_editor = true;
                }
                if !remote_lyrics && app.state.settings.online_lyrics && current.is_some() {
                    let searching = current
                        .map(|song| app.lyrics_inflight.contains(&song.key))
                        .unwrap_or(false);
                    if searching {
                        ui.add(egui::Spinner::new().size(14.0));
                    } else if icons::icon_button(
                        ui,
                        Icon::List,
                        28.0,
                        with_alpha(ink, 175),
                        with_alpha(ink, 18),
                        app.t("Lyrics search", "歌词搜索"),
                    )
                    .clicked()
                    {
                        actions.candidates = true;
                    }
                }
                if icons::icon_button(
                    ui,
                    Icon::DesktopLyrics,
                    28.0,
                    if app.state.settings.desktop_lyrics {
                        app.palette.accent
                    } else {
                        with_alpha(ink, 175)
                    },
                    with_alpha(ink, 18),
                    app.t("Desktop lyrics", "桌面歌词"),
                )
                .clicked()
                {
                    *toggle_desktop = true;
                }
            }
        });
    });
    ui.add_space(4.0);

    if *show_lyrics && lyrics_timed {
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {:+} ms",
                    app.t("Offset", "偏移"),
                    lyrics_offset_ms
                ))
                .size(10.0)
                .color(ink_muted),
            );
            for delta in [-500i64, -100, 100, 500] {
                if widgets::chip(ui, &format!("{delta:+}"), false, op).clicked() {
                    *lyrics_offset_ms_out =
                        library::clamp_lyrics_offset(*lyrics_offset_ms_out + delta);
                }
            }
            if *lyrics_offset_ms_out != 0
                && widgets::chip(ui, app.t("Reset", "重置"), false, op).clicked()
            {
                *lyrics_offset_ms_out = 0;
            }
        });
    }

    let list_h = ui.available_height().max(80.0);
    if !*show_lyrics {
        ScrollArea::vertical()
            .id_salt("now_playing_details")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                details_body(ui, app, current, queue_next, op, theme, ink, ink_muted);
            });
        return;
    }

    if lyrics.is_empty() {
        ScrollArea::vertical()
            .id_salt("now_playing_lyrics_empty")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(6.0);
                empty_lyrics(ui, app, op, ink_muted, &lyrics_status, actions);
            });
        return;
    }

    let active_line = if lyrics_timed {
        let lyric_position = library::lyrics_position(app.position(), *lyrics_offset_ms_out);
        lyrics
            .partition_point(|(time, _)| *time <= lyric_position + 0.1)
            .checked_sub(1)
    } else {
        None
    };
    let auto_id = egui::Id::unique((
        "now_playing_lyric_auto",
        current.map(|song| song.key.as_str()),
    ));
    let last_active: Option<usize> = ui.data(|data| data.get_temp(auto_id));

    let width = ui.available_width().max(120.0);
    let pad = (list_h * 0.36).clamp(28.0, 180.0);
    let gap = ui.spacing().item_spacing.y;
    let translation_enabled = app.state.settings.lyrics_translation;
    let layout_id = egui::Id::unique("now_playing_lyrics_layout_v1");
    let cached = ui.data(|data| data.get_temp::<Arc<LyricsLayoutCache>>(layout_id));
    let cache = match cached {
        Some(cache)
            if Arc::ptr_eq(&cache.source, lyrics)
                && cache.width == width
                && cache.lyric_size == lyric_size
                && cache.translation == translation_enabled
                && cache.gap == gap
                && cache.pad == pad
                && cache.active_size == lyric_size + 3.0 =>
        {
            cache
        }
        _ => {
            let cache = Arc::new(build_lyrics_layout(
                ui,
                lyrics.clone(),
                width,
                lyric_size,
                translation_enabled,
                gap,
                pad,
            ));
            ui.data_mut(|data| data.insert_temp(layout_id, cache.clone()));
            cache
        }
    };

    let target_offset = (last_active != active_line)
        .then(|| {
            active_line.and_then(|index| {
                cache
                    .rows
                    .get(index)
                    .map(|row| (row.y + row.height * 0.5 - list_h * 0.5).max(0.0))
            })
        })
        .flatten();

    let scroll_area = ScrollArea::vertical()
        .id_salt(("now_playing_lyrics", current.map(|song| song.key.as_str())))
        .max_height(list_h)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden);
    let scroll_area = if let Some(offset) = target_offset {
        scroll_area.vertical_scroll_offset(offset)
    } else {
        scroll_area
    };

    let position = app.position();
    let reduce_motion = motion::reduce_motion();
    let auto_id_copy = auto_id;
    scroll_area.show_viewport(ui, |ui, viewport| {
        ui.set_height(cache.total_height);
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = cache.width;
        let min_y = viewport.min.y - 96.0;
        let max_y = viewport.max.y + 96.0;
        let first = cache.rows.partition_point(|row| row.y + row.height < min_y);
        let last = cache.rows.partition_point(|row| row.y <= max_y);
        if first < last {
            let base_top = ui.max_rect().top();
            let left = ui.max_rect().left();
            let start_y = cache.rows[first].y;
            let end_row = &cache.rows[last - 1];
            let end_y = end_row.y + end_row.height;
            let visible_rect = Rect::from_min_max(
                Pos2::new(left, base_top + start_y),
                Pos2::new(left + width, base_top + end_y),
            );
            child_ui(ui, visible_rect, Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for index in first..last {
                    let row = &cache.rows[index];
                    let (time, _) = &lyrics[index];
                    let active = Some(index) == active_line;
                    let played = active_line.is_some_and(|current| index < current);
                    let animate_line = active || Some(index) == last_active;
                    let base_color = if active {
                        // The active line starts in the unplayed ink and is filled
                        // with the accent colour as its timestamp advances.
                        unplayed_color
                    } else if played {
                        played_color
                    } else {
                        unplayed_color
                    };
                    let emphasis = if reduce_motion {
                        1.0
                    } else if animate_line {
                        let emphasis_id = egui::Id::unique((
                            "now_playing_lyric_emphasis",
                            current.map(|song| song.key.as_str()),
                            index,
                        ));
                        ui.ctx().animate_value_with_time(
                            emphasis_id,
                            if active { 1.0 } else { 0.76 },
                            motion::FAST_SECONDS,
                        )
                    } else if active {
                        1.0
                    } else {
                        0.76
                    };
                    let color = with_alpha(
                        base_color,
                        (base_color.a() as f32 * emphasis).clamp(0.0, 255.0) as u8,
                    );
                    let progress = if active && lyrics_timed {
                        library::lyric_line_progress(
                            lyrics.as_slice(),
                            index,
                            position,
                            *lyrics_offset_ms_out,
                        )
                    } else if played {
                        1.0
                    } else {
                        0.0
                    };
                    let progress_color = if active { active_color } else { color };
                    let response = paint_lyric_line(
                        ui,
                        width,
                        row,
                        color,
                        active,
                        progress,
                        progress_color,
                        theme,
                    );
                    response.context_menu(|ui| {
                        if ui.button(app.t("Lyrics search…", "歌词搜索…")).clicked() {
                            actions.candidates = true;
                            ui.close();
                        }
                    });
                    if response.clicked() && lyrics_timed {
                        *seek = Some(
                            (library::lyrics_seek_time(*time, *lyrics_offset_ms_out)
                                / duration.max(1.0))
                            .clamp(0.0, 1.0),
                        );
                    }
                    if index + 1 < last {
                        ui.add_space(cache.gap);
                    }
                }
            });
        }
        ui.data_mut(|data| data.insert_temp(auto_id_copy, active_line));
    });
}

fn quality_chip(ui: &mut Ui, theme: &PlayerTheme, current: Option<&Song>, playing: bool, now: f32) {
    let label = current
        .map(|song| {
            if song.sample_rate == 0 {
                "PHONE · LAN".to_owned()
            } else {
                format!(
                    "{:.1} kHz · {} kb/s",
                    song.sample_rate as f32 / 1000.0,
                    song.bitrate
                )
            }
        })
        .unwrap_or_else(|| "LOCAL · LOSSLESS".to_owned());
    let galley =
        ui.painter()
            .layout_no_wrap(label, FontId::proportional(9.5), with_alpha(theme.ink, 150));
    let width = galley.size().x + 57.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        15.0,
        with_alpha(theme.ink, if theme.dark { 16 } else { 10 }),
    );
    ui.painter().rect_stroke(
        rect,
        15.0,
        Stroke::new(1.0, with_alpha(theme.ink, 22)),
        StrokeKind::Inside,
    );
    // Four live mini-bars echo the big spectrum without competing with it.
    for index in 0..4 {
        let phase = now * 2.6 + index as f32 * 1.35;
        let level = if playing {
            0.30 + 0.70 * (phase.sin() * 0.5 + 0.5)
        } else {
            0.22
        };
        let h = 3.0 + level * 9.0;
        let x = rect.left() + 12.0 + index as f32 * 3.0;
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(x, rect.center().y + 6.0 - h),
                Pos2::new(x + 1.8, rect.center().y + 6.0),
            ),
            1.0,
            with_alpha(theme.accent, 210),
        );
    }
    ui.painter().galley(
        Pos2::new(rect.left() + 33.0, rect.center().y - galley.size().y / 2.0),
        galley,
        with_alpha(theme.ink, 150),
    );
}

fn pane_tab(ui: &mut Ui, label: &str, active: bool, theme: &PlayerTheme) -> egui::Response {
    let font = FontId::proportional(11.5);
    let color = if active { theme.ink } else { theme.muted };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 22.0, 28.0), Sense::click());
    if active {
        ui.painter().rect_filled(
            rect,
            14.0,
            with_alpha(theme.accent, if theme.dark { 34 } else { 22 }),
        );
        ui.painter().rect_stroke(
            rect,
            14.0,
            Stroke::new(1.0, with_alpha(theme.accent, 110)),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, 14.0, with_alpha(theme.ink, 10));
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

struct LyricRowLayout {
    y: f32,
    height: f32,
    main: Arc<egui::Galley>,
    main_active: Arc<egui::Galley>,
    translated: Option<Arc<egui::Galley>>,
    translated_active: Option<Arc<egui::Galley>>,
}

struct LyricsLayoutCache {
    source: Arc<Vec<(f64, String)>>,
    width: f32,
    lyric_size: f32,
    active_size: f32,
    translation: bool,
    gap: f32,
    pad: f32,
    rows: Vec<LyricRowLayout>,
    total_height: f32,
}

fn build_lyrics_layout(
    ui: &Ui,
    source: Arc<Vec<(f64, String)>>,
    width: f32,
    lyric_size: f32,
    translation: bool,
    gap: f32,
    pad: f32,
) -> LyricsLayoutCache {
    let wrap_width = (width - 28.0).max(80.0);
    let active_size = lyric_size + 3.0;
    let painter = ui.painter();
    let layout_one = |text: &str, size: f32| {
        painter.layout(
            text.to_owned(),
            FontId::proportional(size),
            Color32::WHITE,
            wrap_width,
        )
    };
    let mut rows = Vec::with_capacity(source.len());
    let mut y = pad;
    for (_, line) in source.iter() {
        let display = if translation {
            line.as_str()
        } else {
            library::lyric_original(line)
        };
        let (original, translated) = match display.split_once('\n') {
            Some((original, translation)) if !translation.trim().is_empty() => {
                (original, Some(translation))
            }
            _ => (display, None),
        };
        let main = layout_one(original, lyric_size);
        let main_active = layout_one(original, active_size);
        let sub_size = (lyric_size * 0.72).max(10.0);
        let sub_active_size = (active_size * 0.72).max(10.0);
        let translated_galley = translated.map(|text| layout_one(text, sub_size));
        let translated_active = translated.map(|text| layout_one(text, sub_active_size));
        let text_height = main.size().y
            + translated_galley
                .as_ref()
                .map(|galley| galley.size().y + 2.0)
                .unwrap_or(0.0);
        let height = (text_height + lyric_size * 0.95).max(24.0);
        rows.push(LyricRowLayout {
            y,
            height,
            main,
            main_active,
            translated: translated_galley,
            translated_active,
        });
        y += height + gap;
    }
    let total_height = (y - gap).max(0.0) + pad;
    LyricsLayoutCache {
        source,
        width,
        lyric_size,
        active_size,
        translation,
        gap,
        pad,
        rows,
        total_height,
    }
}

fn paint_lyric_line(
    ui: &mut Ui,
    width: f32,
    row: &LyricRowLayout,
    color: Color32,
    active: bool,
    progress: f32,
    progress_color: Color32,
    theme: &PlayerTheme,
) -> egui::Response {
    let height = row.height;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let main = if active { &row.main_active } else { &row.main };
    let translated = if active {
        row.translated_active.as_ref()
    } else {
        row.translated.as_ref()
    };
    let gap = 2.0;
    let text_height = main.size().y
        + translated
            .map(|galley| galley.size().y + gap)
            .unwrap_or(0.0);
    if active {
        let highlight_w = (main.size().x + 58.0).min(width - 28.0).max(140.0);
        ui.painter().rect_filled(
            Rect::from_center_size(rect.center(), Vec2::new(highlight_w, height - 4.0)),
            if theme.hard { 0.0 } else { 14.0 },
            with_alpha(progress_color, if theme.dark { 16 } else { 12 }),
        );
    }
    if !active && response.hovered() {
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(8.0, 2.0)),
            9.0,
            with_alpha(theme.ink, 16),
        );
    }
    let mut y = rect.center().y - text_height * 0.5;
    let main_position = Pos2::new(rect.center().x - main.size().x * 0.5, y);
    if active {
        let underline_y = y + main.size().y + 2.0;
        let half = (main.size().x * 0.32).min(110.0);
        ui.painter().line_segment(
            [
                Pos2::new(rect.center().x - half, underline_y),
                Pos2::new(rect.center().x + half, underline_y),
            ],
            Stroke::new(2.0, progress_color),
        );
    }
    ui.painter()
        .galley_with_override_text_color(main_position, main.clone(), color);
    if active {
        let progress = progress.clamp(0.0, 1.0);
        if progress > 0.0 && progress_color != color {
            if progress >= 1.0 {
                ui.painter().galley_with_override_text_color(
                    main_position,
                    main.clone(),
                    progress_color,
                );
            } else {
                let clip = Rect::from_min_max(
                    main_position,
                    Pos2::new(
                        main_position.x + main.size().x * progress,
                        main_position.y + main.size().y,
                    ),
                )
                .intersect(ui.clip_rect());
                ui.painter()
                    .with_clip_rect(clip)
                    .galley_with_override_text_color(main_position, main.clone(), progress_color);
            }
        }
    }
    if let Some(galley) = translated {
        y += text_height - galley.size().y;
        let position = Pos2::new(rect.center().x - galley.size().x * 0.5, y);
        let muted = with_alpha(color, (color.a() as f32 * 0.66) as u8);
        ui.painter()
            .galley_with_override_text_color(position, galley.clone(), muted);
    }
    response
}

fn empty_lyrics(
    ui: &mut Ui,
    app: &LiltApp,
    op: &Palette,
    ink_muted: Color32,
    status: &LyricsStatus,
    actions: &mut LyricActions,
) {
    let amber = Color32::from_rgb(0xF2, 0xB8, 0x6B);
    let mut spinner = |label: &str| {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(13.0));
            ui.label(RichText::new(label).size(12.0).color(ink_muted));
        });
    };
    match status {
        LyricsStatus::Fetching => spinner(app.t("Looking up lyrics…", "正在获取歌词…")),
        LyricsStatus::NotFound => {
            ui.label(
                RichText::new(app.t(
                    "No verified lyrics match was found for this track.",
                    "没有找到可靠的歌词匹配。",
                ))
                .size(12.0)
                .color(ink_muted),
            );
            online_actions(ui, app, op, false, actions);
        }
        LyricsStatus::Instrumental => {
            ui.label(
                RichText::new(app.t(
                    "This track is listed as instrumental.",
                    "这首歌被标记为纯音乐。",
                ))
                .size(12.0)
                .color(ink_muted),
            );
            online_actions(ui, app, op, false, actions);
        }
        LyricsStatus::Ambiguous(count) => {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    app.t("Found several lyrics versions:", "找到多个歌词版本："),
                    count
                ))
                .size(12.0)
                .color(ink_muted),
            );
            online_actions(ui, app, op, true, actions);
        }
        LyricsStatus::Error(message) => {
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "{} {}",
                        app.t("Could not fetch lyrics:", "获取歌词失败："),
                        message
                    ))
                    .size(11.0)
                    .color(with_alpha(amber, 220)),
                )
                .wrap(),
            );
            if widgets::ghost_button(ui, app.t("Retry", "重试"), Some(Icon::Refresh), op).clicked()
            {
                actions.retry = true;
            }
        }
        LyricsStatus::Idle => {
            let remote_song = app
                .current_song()
                .is_some_and(|song| app.is_remote_key(&song.key));
            if remote_song {
                ui.label(
                    RichText::new(app.t(
                        "No lyrics are saved for this song on the phone.",
                        "手机上没有保存这首歌的歌词。",
                    ))
                    .size(12.0)
                    .color(ink_muted),
                );
            } else {
                ui.label(
                    RichText::new(app.t(
                        "No lyrics found for this track. Add a .lrc file to the Lyrics subfolder or write them here.",
                        "这首歌没有歌词。可以把 .lrc 文件放进 Lyrics 子目录，或直接编辑。",
                    ))
                    .size(12.0)
                    .color(ink_muted),
                );
                online_actions(ui, app, op, false, actions);
            }
        }
    }
    let remote_song = app
        .current_song()
        .is_some_and(|song| app.is_remote_key(&song.key));
    if !remote_song && !app.state.settings.online_lyrics {
        ui.add_space(4.0);
        ui.label(
            RichText::new(app.t(
                "Online lyrics are off. Enable them in Settings.",
                "在线歌词已关闭，可在设置中开启。",
            ))
            .size(10.0)
            .color(ink_muted),
        );
    }
}

fn online_actions(
    ui: &mut Ui,
    app: &LiltApp,
    op: &Palette,
    can_choose: bool,
    actions: &mut LyricActions,
) {
    if !app.state.settings.online_lyrics {
        return;
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if can_choose
            && widgets::ghost_button(
                ui,
                app.t("Choose version", "选择版本"),
                Some(Icon::List),
                op,
            )
            .clicked()
        {
            actions.candidates = true;
        }
        if widgets::ghost_button(
            ui,
            app.t("Search again", "重新搜索"),
            Some(Icon::Refresh),
            op,
        )
        .clicked()
        {
            actions.retry = true;
        }
    });
}

fn details_body(
    ui: &mut Ui,
    app: &LiltApp,
    current: Option<&Song>,
    queue_next: &[(String, String, String)],
    op: &Palette,
    theme: &PlayerTheme,
    ink: Color32,
    ink_muted: Color32,
) {
    ui.label(
        RichText::new(app.t("Up next", "接下来"))
            .font(theme.display_font(16.0))
            .color(ink),
    );
    if queue_next.is_empty() {
        ui.label(
            RichText::new(app.t(
                "The queue is empty. Play a list to fill it.",
                "队列是空的。播放一个列表来填充。",
            ))
            .size(11.0)
            .color(ink_muted),
        );
    } else {
        for (title, artist, album) in queue_next {
            ui.horizontal(|ui| {
                let (cover, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                widgets::draw_cover(ui.painter(), cover, album, &theme.base);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(title).size(11.5).color(ink)).truncate());
                    ui.add(
                        egui::Label::new(RichText::new(artist).size(9.5).color(ink_muted))
                            .truncate(),
                    );
                });
            });
            ui.add_space(7.0);
        }
    }
    ui.add_space(14.0);
    ui.label(
        RichText::new(app.t("FILE", "文件"))
            .size(8.5)
            .color(ink_muted)
            .strong(),
    );
    if let Some(song) = current {
        ui.label(
            RichText::new(format!(
                "{}  ·  {:.1} kHz  ·  {}  ·  {} kb/s",
                song.format,
                song.sample_rate as f32 / 1000.0,
                if song.channels == 2 { "stereo" } else { "mono" },
                song.bitrate
            ))
            .size(10.0)
            .color(ink),
        );
        ui.add(
            egui::Label::new(
                RichText::new(song.path.to_string_lossy())
                    .size(9.0)
                    .color(ink_muted),
            )
            .truncate(),
        );
        ui.add_space(8.0);
        if widgets::ghost_button(
            ui,
            app.t("Show in folder", "打开所在文件夹"),
            Some(Icon::Folder),
            op,
        )
        .clicked()
        {
            open_folder_in_explorer(song.path.as_path());
        }
    }
}

fn transport_bar(
    ui: &mut Ui,
    app: &LiltApp,
    op: &Palette,
    theme: &PlayerTheme,
    ink: Color32,
    ink_muted: Color32,
    screen_width: f32,
    width: f32,
    fraction: f64,
    position: f64,
    duration: f64,
    seek: &mut Option<f64>,
    cycle_mode: &mut bool,
    prev: &mut bool,
    toggle_play: &mut bool,
    next: &mut bool,
    toggle_ab: &mut bool,
    toggle_stop_after: &mut bool,
    open_eq: &mut bool,
    open_sleep: &mut bool,
    open_tags: &mut bool,
    open_speed: &mut bool,
    toggle_desktop: &mut bool,
) {
    ui.spacing_mut().item_spacing.y = 0.0;

    let outer_pad = ((screen_width - width) / 2.0).max(16.0);
    let content_rect = Rect::from_min_max(
        Pos2::new(ui.cursor().left() + outer_pad, ui.cursor().top() + 8.0),
        Pos2::new(
            ui.cursor().left() + screen_width - outer_pad,
            (ui.max_rect().bottom() - 9.0).max(ui.cursor().top()),
        ),
    );
    if theme.hard {
        let paint = ui.painter();
        paint.line_segment(
            [
                Pos2::new(content_rect.left(), content_rect.top()),
                Pos2::new(content_rect.left() + 14.0, content_rect.top()),
            ],
            Stroke::new(2.0, theme.accent),
        );
        paint.line_segment(
            [
                Pos2::new(content_rect.left(), content_rect.top()),
                Pos2::new(content_rect.left(), content_rect.top() + 8.0),
            ],
            Stroke::new(2.0, theme.accent),
        );
    }
    child_ui(ui, content_rect, Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // The timed seek bar's thumb and hover halo need more than the old
        // 26 px row; give them real paint room instead of clipping the top and
        // bottom of the thumb.
        let seek_row_h = 34.0;
        let (seek_row, _) = ui.allocate_exact_size(Vec2::new(width, seek_row_h), Sense::hover());
        ui.painter().text(
            Pos2::new(seek_row.left(), seek_row.center().y),
            Align2::LEFT_CENTER,
            format_duration(position),
            FontId::monospace(10.0),
            ink_muted,
        );
        ui.painter().text(
            Pos2::new(seek_row.right(), seek_row.center().y),
            Align2::RIGHT_CENTER,
            format_duration(duration),
            FontId::monospace(10.0),
            ink_muted,
        );
        let seek_rect = Rect::from_min_max(
            Pos2::new(seek_row.left() + 46.0, seek_row.top()),
            Pos2::new(seek_row.right() - 46.0, seek_row.bottom()),
        );
        child_ui(ui, seek_rect, Layout::top_down(Align::Min), |ui| {
            if let Some(value) =
                widgets::seek_bar_timed(ui, fraction, position, duration, op, seek_row_h).changed
            {
                *seek = Some(value);
            }
        });
        ui.add_space(2.0);

        let play_size = 44.0;
        let row_h = play_size + widgets::TRANSPORT_VERTICAL_PAD * 2.0;
        let transport_w = widgets::transport_width(play_size);
        let side_w = ((width - transport_w) / 2.0).max(0.0);
        let full = side_w >= 420.0;
        let compact = !full && side_w >= 340.0;

        let ab_label = match app.ab_loop {
            Some(AbLoop { a, b: Some(b) }) => {
                format!("A-B {} – {}", format_duration(a), format_duration(b))
            }
            Some(AbLoop { a, b: None }) => format!(
                "{} {} · {}",
                app.t("A", "A"),
                format_duration(a),
                app.t("set B", "设置 B")
            ),
            None => app.t("A-B loop", "A-B 循环").to_owned(),
        };
        // Toggles show their state in the button styling now, so the labels no
        // longer carry a "✓" that reflowed the row on every click.
        let stop_label = app.t("Stop after this song", "本曲结束后停止").to_owned();
        let desktop_label = app.t("Desktop lyrics", "桌面歌词").to_owned();
        let speed_label = format!(
            "{} {:.2}×",
            app.t("Speed", "速度"),
            app.state.settings.playback_speed
        );
        let compact_ab = "A-B".to_owned();
        let compact_stop = app.t("Stop after", "本曲后停止").to_owned();
        let compact_desktop = app.t("Desktop", "桌面").to_owned();
        let compact_speed = format!("{:.2}×", app.state.settings.playback_speed);

        // Anchor the visual 44 px play/pause button to the same screen-bottom
        // baseline as the mini player: switching surfaces must not move it.
        // The row itself is taller so its hover glow and focus ring can paint
        // beyond the circular button instead of being clipped flat.
        let screen_bottom = ui.ctx().content_rect().bottom();
        let row_top = (screen_bottom - 17.0 - play_size - widgets::TRANSPORT_VERTICAL_PAD)
            .max(ui.cursor().top());
        let row_rect = Rect::from_min_size(
            Pos2::new(ui.cursor().left(), row_top),
            Vec2::new(width, row_h),
        );
        child_ui(ui, row_rect, Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(Vec2::new(width, row_h));
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(side_w, row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_size(Vec2::new(side_w, row_h));
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if full {
                        if widgets::ghost_button_active(
                            ui,
                            &ab_label,
                            Some(Icon::Repeat),
                            op,
                            app.ab_loop.is_some(),
                        )
                        .on_hover_text(app.t(
                            "Tap once for A, again for B, once more to clear.",
                            "按一次设 A，再按设 B，再按关闭。",
                        ))
                        .clicked()
                        {
                            *toggle_ab = true;
                        }
                        if widgets::ghost_button_active(
                            ui,
                            &stop_label,
                            Some(Icon::Pause),
                            op,
                            app.stop_after_current,
                        )
                        .on_hover_text(app.t(
                            "Pause when the current track ends instead of playing the next one.",
                            "当前歌曲播完后暂停，不播放下一首。",
                        ))
                        .clicked()
                        {
                            *toggle_stop_after = true;
                        }
                        if widgets::ghost_button(
                            ui,
                            app.t("Equalizer", "均衡器"),
                            Some(Icon::Gauge),
                            op,
                        )
                        .clicked()
                        {
                            *open_eq = true;
                        }
                    } else if compact {
                        if widgets::ghost_button_active(
                            ui,
                            &compact_ab,
                            Some(Icon::Repeat),
                            op,
                            app.ab_loop.is_some(),
                        )
                        .on_hover_text(ab_label.as_str())
                        .clicked()
                        {
                            *toggle_ab = true;
                        }
                        if widgets::ghost_button_active(
                            ui,
                            &compact_stop,
                            Some(Icon::Pause),
                            op,
                            app.stop_after_current,
                        )
                        .on_hover_text(stop_label.as_str())
                        .clicked()
                        {
                            *toggle_stop_after = true;
                        }
                        if widgets::ghost_button(ui, app.t("EQ", "均衡"), Some(Icon::Gauge), op)
                            .on_hover_text(app.t("Equalizer", "均衡器"))
                            .clicked()
                        {
                            *open_eq = true;
                        }
                    } else {
                        if icons::icon_button_toggle(
                            ui,
                            Icon::Repeat,
                            32.0,
                            if app.ab_loop.is_some() {
                                app.palette.accent
                            } else {
                                with_alpha(ink, 165)
                            },
                            with_alpha(ink, 18),
                            &ab_label,
                            app.ab_loop.is_some(),
                        )
                        .clicked()
                        {
                            *toggle_ab = true;
                        }
                        if icons::icon_button_toggle(
                            ui,
                            Icon::Pause,
                            32.0,
                            if app.stop_after_current {
                                app.palette.accent
                            } else {
                                with_alpha(ink, 165)
                            },
                            with_alpha(ink, 18),
                            &stop_label,
                            app.stop_after_current,
                        )
                        .clicked()
                        {
                            *toggle_stop_after = true;
                        }
                        if icons::icon_button(
                            ui,
                            Icon::Gauge,
                            32.0,
                            with_alpha(ink, 165),
                            with_alpha(ink, 18),
                            app.t("Equalizer", "均衡器"),
                        )
                        .clicked()
                        {
                            *open_eq = true;
                        }
                    }
                },
            );

            let actions = ui
                .allocate_ui_with_layout(
                    Vec2::new(transport_w, row_h),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.set_min_size(Vec2::new(transport_w, row_h));
                        widgets::transport_controls(
                            ui,
                            app.playing,
                            PlaybackMode::from_settings(app.shuffle, app.repeat),
                            // The heart lives beside the cover on this page.
                            None,
                            op,
                            play_size,
                            [
                                app.t("Playback mode", "播放模式"),
                                app.t("Previous", "上一首"),
                                app.t("Play / pause", "播放 / 暂停"),
                                app.t("Next", "下一首"),
                                app.t("Favorite", "收藏"),
                            ],
                            widgets::TRANSPORT_VERTICAL_PAD,
                        )
                    },
                )
                .inner;
            if actions.cycle_mode {
                *cycle_mode = true;
            }
            if actions.previous {
                *prev = true;
            }
            if actions.play_pause {
                *toggle_play = true;
            }
            if actions.next {
                *next = true;
            }

            ui.allocate_ui_with_layout(
                Vec2::new(side_w, row_h),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.set_min_size(Vec2::new(side_w, row_h));
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if full {
                        if widgets::ghost_button_active(
                            ui,
                            &speed_label,
                            Some(Icon::Gauge),
                            op,
                            (app.state.settings.playback_speed - 1.0).abs() > 0.001,
                        )
                        .clicked()
                        {
                            *open_speed = true;
                        }
                        if widgets::ghost_button(ui, app.t("Tags", "标签"), Some(Icon::Tag), op)
                            .clicked()
                        {
                            *open_tags = true;
                        }
                        if widgets::ghost_button_active(
                            ui,
                            &desktop_label,
                            Some(Icon::DesktopLyrics),
                            op,
                            app.state.settings.desktop_lyrics,
                        )
                        .on_hover_text(app.t(
                            "Show or hide desktop lyrics. Size, opacity and lock are in Settings.",
                            "显示或隐藏桌面歌词；字号、透明度和锁定在设置中调整。",
                        ))
                        .clicked()
                        {
                            *toggle_desktop = true;
                        }
                        if widgets::ghost_button(
                            ui,
                            app.t("Sleep timer", "睡眠定时"),
                            Some(Icon::Clock),
                            op,
                        )
                        .clicked()
                        {
                            *open_sleep = true;
                        }
                    } else if compact {
                        if widgets::ghost_button_active(
                            ui,
                            &compact_speed,
                            Some(Icon::Gauge),
                            op,
                            (app.state.settings.playback_speed - 1.0).abs() > 0.001,
                        )
                        .on_hover_text(speed_label.as_str())
                        .clicked()
                        {
                            *open_speed = true;
                        }
                        if widgets::ghost_button(ui, app.t("Tags", "标签"), Some(Icon::Tag), op)
                            .clicked()
                        {
                            *open_tags = true;
                        }
                        if widgets::ghost_button_active(
                            ui,
                            &compact_desktop,
                            Some(Icon::DesktopLyrics),
                            op,
                            app.state.settings.desktop_lyrics,
                        )
                        .on_hover_text(desktop_label)
                        .clicked()
                        {
                            *toggle_desktop = true;
                        }
                        if widgets::ghost_button(ui, app.t("Sleep", "定时"), Some(Icon::Clock), op)
                            .on_hover_text(app.t("Sleep timer", "睡眠定时"))
                            .clicked()
                        {
                            *open_sleep = true;
                        }
                    } else {
                        if icons::icon_button_toggle(
                            ui,
                            Icon::Gauge,
                            32.0,
                            if (app.state.settings.playback_speed - 1.0).abs() > 0.001 {
                                app.palette.accent
                            } else {
                                with_alpha(ink, 165)
                            },
                            with_alpha(ink, 18),
                            &speed_label,
                            (app.state.settings.playback_speed - 1.0).abs() > 0.001,
                        )
                        .clicked()
                        {
                            *open_speed = true;
                        }
                        if icons::icon_button(
                            ui,
                            Icon::Tag,
                            32.0,
                            with_alpha(ink, 165),
                            with_alpha(ink, 18),
                            app.t("Tags", "标签"),
                        )
                        .clicked()
                        {
                            *open_tags = true;
                        }
                        if icons::icon_button_toggle(
                            ui,
                            Icon::DesktopLyrics,
                            32.0,
                            if app.state.settings.desktop_lyrics {
                                app.palette.accent
                            } else {
                                with_alpha(ink, 165)
                            },
                            with_alpha(ink, 18),
                            &desktop_label,
                            app.state.settings.desktop_lyrics,
                        )
                        .clicked()
                        {
                            *toggle_desktop = true;
                        }
                        if icons::icon_button(
                            ui,
                            Icon::Clock,
                            32.0,
                            with_alpha(ink, 165),
                            with_alpha(ink, 18),
                            app.t("Sleep timer", "睡眠定时"),
                        )
                        .clicked()
                        {
                            *open_sleep = true;
                        }
                    }
                },
            );
        });
    });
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
